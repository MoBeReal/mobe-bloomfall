{
const { W, H, DT, ORIGIN, RIM_Y, LEVELS, POTS, Game } = Core, $ = id => document.getElementById(id);
const cv = $('cv'), c = cv.getContext('2d'), calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const FONT = 'Grandstander,"Baloo 2","Trebuchet MS",sans-serif', TAU = Math.PI * 2;

// ---------- saved progress ----------
let store = { best: {}, sfx: true, music: true, resume: null };
try { store = { ...store, ...JSON.parse(localStorage.getItem('bloomfall') || '{}') }; } catch {}
const keep = () => { try { localStorage.setItem('bloomfall', JSON.stringify(store)); } catch {} };
const day = (back = 0) => { const d = new Date(); d.setDate(d.getDate() - back); return d.getFullYear() * 10000 + (d.getMonth() + 1) * 100 + d.getDate(); };
const SLOTS = 6, NAMES = ['First patch', 'Second patch', 'Third patch', 'Fourth patch', 'Fifth patch', 'Sixth patch'], mineLevel = id => Mine.level(store.mine?.[+id.slice(1)], NAMES[+id.slice(1)]);
const levelOf = id => typeof id === 'string' && id[0] === 'd' ? { ...LEVELS[+id.slice(1)], duel: true } : typeof id === 'string' && id[0] === 'c' ? Core.dareLevel(id) : typeof id === 'string' && id[0] === 'm' ? mineLevel(id) : typeof id === 'string' && id[0] === 't' ? Core.trialLevel(+id.slice(1)) : typeof id === 'string' && id[0] === 'f' ? Core.finaleLevel(+id.slice(1)) : typeof id === 'string' && id[0] === 'w' ? Core.wildLevel(store.run.seed, +id.slice(1)) : typeof id === 'number' && id < 100 ? LEVELS[id] : Core.dailyLevel(+id);
const open = i => store.all || (i === 0 || !!((store.best[i - 1]?.stars || 0) & 1));
const bits = m => (m & 1) + (m >> 1 & 1) + (m >> 2 & 1), flowers = () => LEVELS.reduce((n, _, i) => n + bits(store.best[i]?.stars || 0), 0) + Core.TRIALS.reduce((n, _, k) => n + (store.best['t' + k] ? 1 : 0), 0);
const needs = k => k * 3 + 2; // flowers that open trial k
const gardenerOpen = g => open(g * 3);
Object.assign(Sound.on, { sfx: store.sfx, music: store.music });

// ---------- view ----------
let gl = null, glWait = true, ratio = 2, tilt = 0, lastHit = null, glWorld = 0;
let vw, vh, dpr, S, ox, oy, bg, bgWorld = -1, sprites = {};
let game = null, levelId = 0, screen = 'menu', paused = true;
function resize() {
  vw = innerWidth; vh = innerHeight; dpr = Math.min(devicePixelRatio || 1, 2.5);
  cv.width = vw * dpr; cv.height = vh * dpr; S = Math.min(vw / W, vh / H); ox = (vw - W * S) / 2; oy = (vh - H * S) / 2; gl?.resize({ vw, vh, S, ox, oy, ratio });
  sprites = {}; bgWorld = -1; const b = $('pause').style; b.left = (S < .8 && ox > 76 ? ox + W * S + 16 : Math.min(ox + 374 * S - 22, vw - 50)) + 'px'; /* sideways, there is room beyond the vine */ b.top = Math.max(6, oy + 28 * S - 22) + 'px';
  $('hint').style.top = oy + 556 * S + 'px'; hero();
}
function backdrop(w) {
  glWorld = w; document.body.style.background = Art.WORLDS[w].sky[1]; if (gl || bgWorld === w) return; bgWorld = w;
  bg = document.createElement('canvas'); bg.width = cv.width; bg.height = cv.height; const g = bg.getContext('2d');
  g.setTransform(S * dpr, 0, 0, S * dpr, ox * dpr, oy * dpr); Art.scene(g, w, -ox / S, -oy / S, W + ox / S, H + oy / S);
}
function sprite(kind, lit, h) {
  const key = kind + lit + h; if (sprites[key]) return sprites[key];
  const r = h + 20, k = S * dpr * 1.25, s = document.createElement('canvas'); s.width = s.height = Math.ceil(r * 2 * k); s.r = r;
  const g = s.getContext('2d'); g.scale(k, k); g.translate(r, r); h ? Art.leafBud(g, kind, lit, h) : Art.bud(g, kind, lit); return sprites[key] = s;
}

// ---------- effects ----------
let petals = [], texts = [], rings = [], pops = [], clock = 0, shake = 0, kick = 0, cheer = 0, slow = 0, focus = null, cam = { x: 200, y: 350, z: 1 }, banner = null, doneAt = 0, trail = [], shown = 0, squash = 0;
let gloom = 0, snub = 0, powered = null, angle = 0, aiming = false, fast = false, preview = [], previewA = null, hintT = 0;
const text = (x, y, s, size = 14, col = '#fff4df', life = .9) => { const hw = Math.max(26, s.length * size * .3); if (size > 17) for (let i = 0; i < 4 && texts.some(q => q.size > 17 && q.t < q.life * .7 && Math.abs(q.x - x) < 90 && Math.abs(q.y - q.t / q.life * 18 - y) < 24); i++) y -= 26; texts.push({ x: hw > 190 ? 200 : Math.max(hw + 6, Math.min(394 - hw, x)), y, s, size, col, t: 0, life }); if (texts.length > 60) texts.shift(); };
function burst(x, y, kind, n, sp = 90) {
  if (calm) n = Math.ceil(n / 3);
  for (let i = 0; i < n && petals.length < (store.light ? 120 : 260); i++) { const a = Math.random() * TAU, v = sp * (.4 + Math.random()); petals.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v - 40, r: Math.random() * 6, w: (Math.random() - .5) * 9, s: 2.6 + Math.random() * 3, col: kind === 'ice' ? (Math.random() < .5 ? '#ffffff' : '#bfe6ff') : Math.random() < .5 ? Art.KIND[kind].a : Art.KIND[kind].b, t: 0, life: .8 + Math.random() * .9 }); }
}
// Light particles: dew mist, pollen and glints. Fewer in light graphics or on a phone that is struggling.
let sparks = [];
const room = () => calm ? 40 : store.light ? 110 : step > 1 ? 190 : 420, share = () => calm ? .2 : store.light ? .35 : step > 1 ? .6 : 1;
function puff(x, y, n, o = {}) {
  n = n * share(); n = Math.floor(n) + (Math.random() < n % 1);
  for (let i = 0; i < n && sparks.length < room(); i++) {
    const a = o.dir == null ? Math.random() * TAU : o.dir + (Math.random() - .5) * (o.wide ?? .7), v = (o.sp ?? 70) * (.35 + Math.random() * .8), cs = o.col || ['#fff'];
    sparks.push({ x: x + Math.cos(a) * (o.from || 0) + (Math.random() - .5) * (o.over || 0), y: y + Math.sin(a) * (o.from || 0), vx: Math.cos(a) * v * (o.pull ? -1 : 1), vy: Math.sin(a) * v * (o.pull ? -1 : 1), g: o.g ?? -14, drag: o.drag ?? 1.8, s: (o.s ?? 6) * (.6 + Math.random() * .8), col: cs[Math.floor(Math.random() * cs.length)], star: Math.random() < (o.star ?? 0), t: 0, w: (Math.random() - .5) * 5, r: Math.random() * TAU, p: Math.random() * TAU, life: (o.life ?? .9) * (.6 + Math.random() * .7) });
  }
}
const GLOW = { sky: ['#a8e0ff', '#5abcff', '#eefaff'], coral: ['#ffb070', '#ff6a40', '#fff0c8'], power: ['#d8ff70', '#90dd30', '#f8ffe0'], bonus: ['#eca8ff', '#c060ff', '#ffe9ff'] }, GOLD = ['#ffe07a', '#ffb52a', '#fff3c4'];
// ---------- the held breath: slow motion for the last drop and the last coral bud ----------
// Each gardener's power has its own burst, and its own trail for as long as it lasts.
const TINT = [['#ffd23f', '#ff9d1a', '#ffe98a'], ['#c89aff', '#9a68ff', '#f0dcff'], ['#a8876e', '#6e5a58', '#d8bfa4'], ['#58e08a', '#8fe8ff', '#d8fff0'], ['#ff6a86', '#ffa8c0', '#ff3d52'], ['#bfe6ff', '#ffffff', '#ffc88a'], ['#38e0f0', '#9af4ff', '#e8ffff'], ['#4ab4ff', '#a8dcff', '#ffd06a'], ['#a8d8ff', '#ffffff', '#78b0ff'], ['#c8a0ff', '#8af4ff', '#ffb0f0'], ['#ffd84a', '#ff6a3c', '#fff4c0']];
const FLOURISH = [
  (x, y, col) => { for (const s of [-1, 1]) puff(x, y, 22, { dir: -Math.PI / 2 + s * .95, wide: .35, sp: 260, g: 300, drag: .9, s: 9, life: 1, star: .3, col }); }, // honey thrown to both sides
  (x, y, col) => { puff(x, y, 46, { from: 120, sp: 150, pull: true, g: 0, drag: .5, s: 8, star: .5, life: .95, col }); for (const t of [0, -.14, -.28]) rings.push({ x, y, t, col: '#d8b8ff', big: 1 }); }, // light falls inwards
  (x, y, col) => { puff(x, y, 40, { sp: 210, g: 520, drag: .7, s: 9, life: .9, col }); shake = calm ? 0 : 5; }, // grit and a thud
  (x, y, col) => { for (let i = 0; i < 9; i++) puff(24 + i * 44, 636, 6, { dir: -Math.PI / 2, wide: .25, sp: 330 - Math.abs(i - 4) * 38, g: 420, drag: .5, s: 7, life: 1.2, col }); }, // jets along the lily pad
  (x, y, col) => { burst(x, y, 'coral', store.light ? 18 : 40, 240); puff(x, y, 34, { sp: 300, drag: 3.2, g: 0, star: .8, s: 11, life: .8, col }); rings.push({ x, y, t: -.08, col: '#ffc0d0', big: 1 }); shake = calm ? 0 : 3; },
  (x, y, col) => { puff(x, y + 30, 44, { over: 70, dir: -Math.PI / 2, wide: .2, sp: 380, g: -60, drag: 1, s: 7, life: 1, star: .2, col }); }, // a gust from below
  (x, y, col) => { for (const d of [0, Math.PI]) puff(x, y, 34, { dir: d, wide: .12, sp: 430, g: -30, drag: 1.1, s: 8, life: 1.1, star: .15, col }); }, // a wave each way
  (x, y, col) => { puff(x, y, 46, { from: 14, sp: 240, g: 260, drag: 1.4, s: 10, life: 1, star: .15, col }); rings.push({ x, y, t: -.1, col: '#bfeaff', big: 1 }); },
  (x, y, col) => { puff(200, 84, 60, { over: 380, dir: Math.PI / 2, wide: .3, sp: 60, g: 90, drag: .6, s: 12, life: 1.1, col }); puff(x, y, 20, { sp: 150, drag: 2.4, s: 8, life: .8, col }); }, // a cloudburst under the leaves
  (x, y, col) => { for (const t of [0, -.12, -.24, -.36]) rings.push({ x, y, t, col: '#c8a0ff', big: 1 }); puff(x, y, 30, { from: 18, sp: 190, g: 0, drag: 2.6, star: .4, s: 9, life: .9, col }); } // rings of sound
  ,(x, y, col) => { for (let i = 0; i < 3; i++) puff(x, y, 18, { dir: -Math.PI / 2 + (i - 1) * .7, wide: .18, sp: 380, g: 420, drag: .8, s: 8, life: 1.1, star: .7, col }); } // three fuses spit sparks
];
function linger(dv) { // what the powers leave in the air while they last
  for (const b of game.balls) {
    if (b.pull > 0 && Math.random() < dv * 40) { let q, n = 1e9; for (const p of game.pegs) if (p.kind === 'coral' && !p.lit && !p.gone) { const d = Math.hypot(p.x - b.x, p.y - b.y); if (d < n) { n = d; q = p; } } if (q) puff(q.x, q.y, 1, { dir: Math.atan2(b.y - q.y, b.x - q.x), wide: .2, sp: Math.min(260, n * 1.4), g: 0, drag: .3, s: 7, star: .5, life: .7, col: TINT[1] }); }
    if (b.stone > 0 && Math.random() < dv * 34) puff(b.x, b.y, 1, { over: 9, sp: 30, g: 240, s: 6, life: .6, col: TINT[2] });
    if (b.bang > 0 && Math.random() < dv * 60) puff(b.x, b.y - 6, 1, { over: 4, dir: -Math.PI / 2, wide: 1.6, sp: 120, g: 160, s: 5, star: .7, life: .45, col: TINT[10] });
    if (b.lift && Math.random() < dv * 70) puff(b.x, b.y + 12, 1, { over: 26, dir: Math.PI / 2, wide: .5, sp: 150, g: -40, s: 7, star: .25, life: .7, col: TINT[5] });
    if (b.big > 0 && Math.random() < dv * 40) puff(b.x, b.y, 1, { from: 14, over: 8, sp: 30, g: 190, s: 7, life: .7, col: TINT[7] });
  }
}
let headline = null, hold = { k: 0, x: 200, y: 350, at: 0 }, firedAt = 0, passT = 0, fallT = 0, budNear = false, sighed = false, foresee = null, seeN = 0, bell = 0, bellAt = 0, flow = 1, lastMult = 1, bloomShow = 0;
const lastDrop = () => game.phase === 'fly' && !game.finale && game.drops === 0 && game.trial?.drops !== 1;
function willWake(p) { // plays the real rules a moment ahead: seconds until the drop wakes this bud, or null
  const g = Object.create(Core.Game.prototype); Object.assign(g, game); g.pegs = game.pegs.map(q => ({ ...q })); g.caps = game.caps.map(q => ({ ...q })); g.clouds = game.clouds.map(q => ({ ...q })); g.prisms = game.prisms.map(q => ({ ...q })); g.rain = game.rain.map(q => ({ ...q })); g.balls = game.balls.map(b => ({ ...b })); g.tally = { ...game.tally }; g.events = []; g.r = Math.random;
  const q = g.pegs[game.pegs.indexOf(p)]; for (let i = 1; i <= 110 && g.phase === 'fly'; i++) { g.step(); if (q.lit) return i / 240; } return null;
}
// Decides how fast time runs and where the camera looks. Returns { rate, want, fx, fy, k } or null.
function staging(real) {
  if (slow > 0) { const u = 2.4 - slow; return { rate: u < .55 ? .07 : Math.min(.5, .07 + (u - .55) * .3), want: 2.05 - Math.max(0, u - .7) * .35, fx: focus.x, fy: focus.y, k: Math.max(0, 1 - u / 1.5) }; }
  if (game.finale) return null;
  if (game.coralLeft === 1 && !game.boss) {
    const p = game.pegs.find(p => p.kind === 'coral' && !p.lit && !p.gone), dist = b => Math.hypot(p.x - b.x, p.y - b.y) - p.h, near = game.balls.find(b => dist(b) < 135);
    if (near) {
      if (foresee == null ? seeN++ % 4 === 0 : true) { const w = willWake(p); if (w != null && foresee == null) { bell = 0; bellAt = clock; } foresee = w; }
      if (foresee != null) { if (clock > bellAt) { Sound.rise(bell++); bellAt = clock + .15; } if (Math.random() < real * 60) puff(p.x, p.y, 2, { from: 62, sp: 95, pull: true, g: 0, drag: .4, life: .55, s: 6, star: .4, col: GOLD }); return { rate: Math.max(.09, Math.min(.5, foresee * 1.5)), want: 2.05, fx: (p.x * 2 + near.x) / 3, fy: (p.y * 2 + near.y) / 3, k: 1, x: p.x, y: p.y }; }
      if (dist(near) < 58 && (p.x - near.x) * near.vx + (p.y - near.y) * near.vy > 0) { budNear = true; return { rate: .3, want: 1.75, fx: p.x, fy: p.y, k: .8, x: p.x, y: p.y }; }
    } else { foresee = null; seeN = 0; }
    if (budNear && !sighed && foresee == null && (!near || dist(near) > 95)) { sighed = true; headline = { s: 'So close!', t: 0, life: 1.3 }; Sound.sigh(); }
  }
  if (!lastDrop()) return null;
  const b = game.balls[0], since = clock - firedAt; if (!b || fast) return { rate: 1, want: 1, fx: 200, fy: 350, k: .3, x: b?.x, y: b?.y, quick: true };
  if (since < 1.25) return { rate: .2 + .8 * Math.pow(since / 1.25, 3), want: 1.65 - .5 * Math.pow(since / 1.25, 2), fx: b.x, fy: b.y + 30, k: 1 - since * .5, x: b.x, y: b.y };
  if (b.y > 555 && b.vy > 0 && !game.trial?.noSnail && game.pad < 1 && fallT < 1.7) { fallT += real; return { rate: .24, want: 1.7, fx: (b.x + game.snailX) / 2, fy: 640, k: 1, x: b.x, y: b.y }; }
  const c = passT < 2.2 && game.pegs.find(p => p.kind === 'coral' && !p.lit && !p.gone && !p.frost && (p.held ?? -9) !== game.shots && Math.hypot(p.x - b.x, p.y - b.y) < 40 + p.h && (p.x - b.x) * b.vx + (p.y - b.y) * b.vy > 0);
  if (c) { passT += real; return { rate: .32, want: 1.4, fx: b.x, fy: b.y, k: .75, x: b.x, y: b.y }; }
  return { rate: .9, want: 1, fx: 200, fy: 350, k: .3, x: b.x, y: b.y };
}
function spotlight() { // everything but the drop or the bud falls into shade
  if (hold.k > .01) { c.save(); const t = c.getTransform(), x = t.a * hold.x + t.e, y = t.d * hold.y + t.f, q = t.a, g = c.createRadialGradient(x, y, q * 34, x, y, q * 250); g.addColorStop(0, 'rgba(12,6,40,0)'); g.addColorStop(.3, `rgba(12,6,40,${.3 * hold.k})`); g.addColorStop(1, `rgba(12,6,40,${.72 * hold.k})`); c.setTransform(1, 0, 0, 1, 0, 0); c.fillStyle = g; c.fillRect(0, 0, cv.width, cv.height); c.restore(); }
  const u = game.bloomAt == null || calm ? 1 : (clock - game.bloomAt) / .5; if (u < 1) { const p = focus, g = c.createRadialGradient(p.x, p.y, 0, p.x, p.y, 40 + u * 210); g.addColorStop(0, `rgba(255,250,225,${.85 * (1 - u)})`); g.addColorStop(.5, `rgba(255,205,140,${.4 * (1 - u)})`); g.addColorStop(1, 'rgba(255,190,120,0)'); c.fillStyle = g; c.fillRect(p.x - 260, p.y - 260, 520, 520); }
}
const buzz = ms => { try { store.sfx && navigator.vibrate?.(ms); } catch {} };
function hint(s, secs = 4) { const h = $('hint'); h.textContent = s || h.textContent; h.classList.toggle('on', !!s); hintT = s ? secs : 0; }
// Short tips, each shown once ever, one per shot, while the player is lining up the next drop.
function tip(k, s, secs = 6) { if (store.tips?.[k]) return false; (store.tips ??= {})[k] = 1; keep(); hint(s, secs); return true; }
function teach() {
  const g = Art.GARDENERS[game.gardener], has = k => game.pegs.some(p => p.kind === k && !p.gone);
  tip('goal', `Coral buds are the ones to wake. ${game.coralLeft} to go.`) || tip('snail', 'The snail never stops. Land in its pot and you keep the drop.')
    || game.firefly && tip('firefly', 'A firefly! Send your drop through it and the whole shot scores double.') || has('power') && tip('green', `Green star buds call ${g.name}, who ${g.text}.`) || has('bonus') && tip('purple', 'The purple bud is worth the most. It moves after every shot.')
    || game.shots > 2 && tip('skill', 'Touch both side walls before a coral bud for a Side to side bonus.') || tip('hold', 'In a hurry? Hold the screen while the drop falls.') || tip('bar', 'One big shot can fill the bar and win you an extra drop.');
}
const fmt = n => Math.round(n).toLocaleString('en-US');

// Drops left over at the end go up as fireworks, each paying out its points as it opens.
let rockets = [], owed = 0;
function salute() { const n = Math.min(12, game.dropsLeft); owed = n ? game.dropsLeft * 10000 : 0; if (!n) return; for (let i = 0; i < n; i++) rockets.push({ t: -.5 - i * .21, x: [70, 262, 148, 322, 228, 92, 330, 176, 112, 292, 206, 134][i], y: i % 2 ? 305 + (i * 37) % 70 : 135 + (i * 29) % 50, i, pts: game.dropsLeft * 10000 / n, col: [[...GOLD], GLOW.coral, GLOW.sky, GLOW.bonus, GLOW.power][i % 5] }); doneAt = Math.max(doneAt, clock + 1.7 + n * .21); }
function launch(d) {
  for (const q of rockets) { const was = q.t; q.t += d; if (q.t < 0) continue; if (was < 0) Sound.whoosh(q.i);
    const u = Math.min(1, q.t / .55), y = 640 + (q.y - 640) * (1 - (1 - u) * (1 - u)), x = q.x + (1 - u) * (q.i % 2 ? 26 : -26); if (!calm) puff(x, y, 2, { over: 3, sp: 14, g: 60, s: 5, life: .5, col: q.col });
    if (u >= 1) { q.done = 1; owed = Math.max(0, owed - q.pts); Sound.bang(q.i); text(q.x, q.y, '+' + fmt(q.pts), 20, '#ffe9a0', 1.1); rings.push({ x: q.x, y: q.y, t: 0, col: q.col[0], big: 1 }); puff(q.x, q.y, 54, { from: 6, sp: 270, g: 80, drag: 2, star: .5, s: 11, life: 1.2, col: q.col }); buzz(6); } }
  rockets = rockets.filter(q => !q.done);
}
const noted = []; let noteT = 0; // field notes waiting to be shown
function field(e) { const a = Notes.see(store.notes ||= {}, e, game); if (!a.length) return; const was = Notes.count(store.notes) - a.length; noted.push(...a.map(q => `Field note: ${q.name}`), ...Art.DROPS.filter(q => q.notes > was && q.notes <= was + a.length).map(q => `You opened the ${q.name} drop`)); (store.fresh ||= []).push(...a.map(q => q.id)); keep(); }
function noteTick(d) { if (noteT > 0) { noteT -= d; if (noteT < .4) $('note').classList.remove('on'); } else if (noted.length) { $('note').querySelector('b').textContent = noted.shift(); $('note').classList.add('on'); noteT = 3.2; Sound.pop(6); } }
function react(e) {
  field(e);
  if (e.type === 'fire') { if (!store.tips?.aim) { (store.tips ??= {}).aim = 1; keep(); } Sound.fire(); kick = 1; trail = []; hint(''); firedAt = clock; passT = fallT = 0; budNear = sighed = false; foresee = null; lastMult = game.mult;
    puff(Core.ORIGIN.x + Math.sin(angle) * 20, Core.ORIGIN.y + Math.cos(angle) * 20, 16, { dir: Math.PI / 2 - angle, wide: .9, sp: 150, drag: 3, g: 60, s: 6, life: .6, col: GLOW.sky });
    if (lastDrop()) { headline = { s: 'Last drop!', y: 520, t: 0, life: calm ? 1.2 : 1.7 }; if (!calm) Sound.breath(); puff(Core.ORIGIN.x, Core.ORIGIN.y + 16, 26, { sp: 120, star: .6, col: GOLD, s: 9 }); } }
  if (e.type === 'hit') {
    const p = e.p; p.at = clock; lastHit = { x: p.x, y: p.y, kind: p.kind, at: clock }; Sound.hit(e.chain, p.kind); Sound.level({ 1: 0, 2: 1, 3: 2, 5: 3, 10: 3 }[game.mult]); burst(p.x, p.y, p.kind, p.kind === 'sky' ? 4 : 10);
    puff(p.x, p.y, p.kind === 'sky' ? 5 : 11, { over: p.h * 1.6, sp: 46, g: -26, life: 1.3, s: 6, col: GLOW[p.kind] }); if (p.kind !== 'sky') puff(p.x, p.y, 9, { sp: 150, drag: 3.4, g: 0, star: 1, s: 10, life: .65, col: GLOW[p.kind] });
    if (e.chain > 7) puff(p.x, p.y, Math.min(9, e.chain / 3), { sp: 110, star: .7, g: 70, s: 8, life: .9, col: GOLD }); // a long run turns to gold
    if (game.mult > lastMult) { lastMult = game.mult; if (!headline && !game.finale && (!game.trial || game.trial.goal === 'clear')) headline = { s: `Points ×${game.mult}`, t: 0, life: 1.15, size: 36 }; for (let i = 0; i < 9; i++) burst(20 + i * 45, 110 + Math.random() * 40, ['coral', 'bonus', 'sky'][i % 3], store.light ? 1 : 3, 40); puff(200, 118, 34, { over: 380, dir: Math.PI / 2, wide: 1, sp: 60, g: 40, drag: .8, star: .6, s: 8, life: 1.6, col: GOLD }); }
    text(p.x, p.kind === 'power' && gl ? p.y + 34 : p.y - 14, '+' + fmt(e.pts), p.kind === 'coral' ? 16 : p.kind === 'bonus' ? 22 : 12, p.kind === 'coral' ? '#ffe3a0' : '#fff');
    if (p.kind === 'coral') { rings.push({ x: p.x, y: p.y, t: 0, col: '#ffd0a8' }); buzz(8); }
    if ([10, 15, 20, 30].includes(e.chain)) { cheer = 1.2; text(200, 158, e.chain + ' in a row!', 26, '#ffe27a', 1.4); }
  }
  if (e.type === 'bump') { if (clock - e.p.at > .3) e.p.at = clock - .16; Sound.tap(e.v); }
  if (e.type === 'skill') { text(e.x, e.y - 34, `${e.name} +${fmt(e.pts)}`, 18, '#ffe27a', 1.5); Sound.skill(); cheer = Math.max(cheer, 1); puff(e.x, e.y, 18, { sp: 150, drag: 2.4, star: .8, g: 20, s: 9, life: .9, col: GOLD }); }
  if (e.type === 'firefly') { text(e.x, e.y - 30, 'Firefly! Double score', 20, '#ffe27a', 1.7); Sound.firefly(); buzz(20); cheer = 1.2; puff(e.x, e.y, 34, { sp: 190, drag: 2.4, star: .5, g: -10, s: 9, life: 1.2, col: GOLD }); rings.push({ x: e.x, y: e.y, t: 0, col: '#ffe27a', big: 1 }); }
  if (e.type === 'long') { text(e.x, e.y - 34, 'Long fall +' + fmt(e.pts), 18, '#ffe27a', 1.4); cheer = 1; }
  if (e.type === 'wall' && e.v > 120) { Sound.tap(e.v); puff(e.x, e.y, 4, { sp: 60, s: 4.5, life: .45, col: GLOW.sky }); }
  if (e.type === 'power') { const g = Art.GARDENERS[e.g]; powered = { g: e.g, x: e.x, y: e.y, at: clock }; text(e.x, Math.max(130, e.y - 64), g.power + '!', 24, '#e8ff9a', 1.5); rings.push({ x: e.x, y: e.y, t: 0, col: '#e8ff9a', big: 1 }); Sound.power(e.g); cheer = 1.5; puff(e.x, e.y, 10, { sp: 150, drag: 2.6, star: .6, s: 8, g: 0, col: GLOW.power }); FLOURISH[e.g](e.x, e.y, TINT[e.g]); }
  if (e.type === 'extra') { text(200, 160, 'Extra drop!', 26, '#aee9ff', 1.5); Sound.chime(); puff(12 + Math.min(10, game.drops) * 13.5, 50, 16, { sp: 80, star: .6, g: 30, col: GLOW.sky }); }
  if (e.type === 'catch') { const saved = clock - firedAt > .1 && game.drops === 1 && !game.balls.length; if (saved) { cheer = 2; puff(e.x, RIM_Y, 40, { dir: -Math.PI / 2, wide: 1.5, sp: 300, g: 330, drag: .9, star: .7, s: 10, life: 1.3, col: GOLD }); } puff(e.x, RIM_Y, 24, { dir: -Math.PI / 2, wide: 1.1, sp: 230, g: 340, drag: .8, s: 7, life: 1, col: GLOW.sky }); if (saved) headline = { s: 'Saved! One more', t: 0, life: 1.9 }; else text(e.x, RIM_Y - 34, 'Caught! Drop back', 20, '#aee9ff', 1.4); burst(e.x, RIM_Y, 'sky', 14); Sound.chime(); squash = 1; buzz(15); }
  if (e.type === 'mercy') text(200, 330, 'Missed everything. Have that one back.', 17, '#fff', 2);
  if (e.type === 'lost') { Sound.lost(); if (Math.abs(e.x - game.snailX) < 74 && !game.trial?.noSnail) snub = 1.5; }
  if (e.type === 'crack') { Sound.crack(); burst(e.p.x, e.p.y, 'ice', 8, 70); text(e.p.x, e.p.y - 14, 'Crack', 12, '#dff4ff', .6); }
  if (e.type === 'hop') { Sound.hop(); trail = []; for (const h of [e.from, e.to]) { h.at = clock; burst(h.x, h.y, 'ice', 8, 80); } }
  if (e.type === 'split') { e.c.at = clock; Sound.split(); buzz(12); text(e.x, e.y - 30, 'Split!', 20, '#e8d8ff', 1); rings.push({ x: e.x, y: e.y, t: 0, col: '#d8c0ff', big: 1 }); puff(e.x, e.y, 40, { from: 8, sp: 230, g: 30, drag: 2.2, star: .5, s: 9, life: 1, col: ['#ff8ab0', '#ffd070', '#a8f090', '#70e4f0', '#a0a8ff', '#e098ff'] }); }
  if (e.type === 'bang') { Sound.bang(3 - e.left); shake = calm ? 0 : Math.max(shake, 4); puff(e.x, e.y, 34, { from: 6, sp: 290, g: 60, drag: 2.4, star: .6, s: 10, life: .9, col: TINT[10] }); burst(e.x, e.y, 'coral', store.light ? 4 : 12, 170); for (const t of [0, -.08]) rings.push({ x: e.x, y: e.y, t, col: '#ffe08a', big: 1 }); }
  if (e.type === 'echo') { Sound.echo(game.chain); const n = 7; for (let i = 0; i <= n; i++) puff(e.from.x + (e.to.x - e.from.x) * i / n, e.from.y + (e.to.y - e.from.y) * i / n, 2, { sp: 12, g: 0, s: 7, life: .55 + i * .04, col: TINT[9] }); rings.push({ x: e.to.x, y: e.to.y, t: -.06, col: '#c8a0ff' }); }
  if (e.type === 'ride') { e.c.at = clock; Sound.ride(); trail = []; puff(e.x, e.y + 4, 16, { over: 40, sp: 60, g: -10, drag: 2, s: 9, life: .8, col: TINT[8] }); if (!store.tips?.ride) { (store.tips ??= {}).ride = 1; keep(); } if (!(store.tips.rides > 2)) { store.tips.rides = (store.tips.rides || 0) + 1; hint('Tap to let the drop fall', 3); } }
  if (e.type === 'leave') { e.c.at = clock; Sound.leave(); hint(''); puff(e.x, e.y + 6, 12, { over: 20, dir: Math.PI / 2, wide: .7, sp: 80, g: 60, drag: 1.6, s: 7, life: .7, col: TINT[8] }); }
  if (e.type === 'plip') { Sound.plip(Math.floor(e.x / 54)); puff(e.x, e.y, 9, { dir: -Math.PI / 2, wide: 1.2, sp: 120, g: 300, s: 6, life: .6, col: TINT[8] }); }
  if (e.type === 'ripple') for (let x = 20; x < 400; x += 40) { rings.push({ x, y: e.y, t: -Math.abs(x - 200) / 900, col: '#9ff5ff' }); }
  if (e.type === 'cap') { e.c.at = clock; Sound.boing(); burst(e.x, e.y, 'bonus', 5); puff(e.x, e.y, 10, { sp: 120, drag: 3, star: .4, s: 7, life: .7, col: GLOW.bonus }); }
  if (e.type === 'boss' || e.type === 'free') { Sound.boing(); Sound.crack(); buzz(18); shake = calm ? 0 : Math.max(shake, 3); text(e.x, e.y - 50, e.left ? `${e.left} to go` : game.level.boss.done, e.left ? 18 : 26, '#ffe27a', 1.3); puff(e.x, e.y, 26, { from: 20, sp: 190, g: 120, drag: 1.6, star: .3, s: 8, life: .9, col: game.level.boss.who != null ? ['#a06a44', '#f0c8a0', '#9bd860'] : ['#4a6ad0', '#fdf8f0', '#ffd23a'] }); cheer = Math.max(cheer, 1); }
  if (e.type === 'free') { Sound.finale(); cheer = 5; buzz(40); for (const t of [0, -.12, -.24]) rings.push({ x: e.x, y: e.y, t, col: '#ffe0a0', big: 1 }); puff(e.x, e.y, 80, { sp: 320, drag: 2.2, g: 20, star: .7, s: 12, life: 1.6, col: [...GOLD, ...GLOW.coral] }); burst(e.x, e.y, 'coral', store.light ? 20 : 50, 220); }
  if (e.type === 'net') { Sound.boing(); text(e.x, 640, 'Springy moss!', 20, '#c8ff8a', 1.4); burst(e.x, 680, 'power', 12); puff(e.x, 684, 26, { over: 40, dir: -Math.PI / 2, wide: 1.4, sp: 210, g: 160, col: GLOW.power }); buzz(12); }
  if (e.type === 'pad') { Sound.boing(); burst(e.x, 632, 'power', 8); puff(e.x, 632, 12, { dir: -Math.PI / 2, wide: 2, sp: 130, g: 120, col: GLOW.power }); }
  if (e.type === 'clear') { burst(e.p.x, e.p.y, e.p.kind, 5); Sound.pop(0); }
  if (e.type === 'finale') { game.bloomAt = clock; slow = calm ? .2 : 2.4; focus = e.p; hold.k = calm ? 0 : 1; bloomShow = 3.4; banner = { t: calm ? -.5 : -1, s: 'Full bloom!' }; Sound.finale(); Sound.duck(4.6); shake = calm ? 0 : 5; cheer = 6; buzz(40); rings.push({ x: e.p.x, y: e.p.y, t: 0, col: '#fff', big: 1 }); burst(e.p.x, e.p.y, 'coral', store.light ? 34 : 80, 230); puff(e.p.x, e.p.y, 90, { sp: 330, drag: 2.4, g: 10, star: .75, s: 12, life: 1.7, col: [...GOLD, ...GLOW.coral] }); for (const t of [-.12, -.26]) rings.push({ x: e.p.x, y: e.p.y, t, col: '#ffe0a0', big: 1 }); }
  if (e.type === 'pot') { (game.potAt ??= [])[e.i] = clock; text(e.x, RIM_Y - 30, '+' + fmt(e.pts), 26, '#ffe27a', 2); burst(e.x, RIM_Y, 'bonus', 30, 150); puff(e.x, RIM_Y, 46, { dir: -Math.PI / 2, wide: .8, sp: 380, g: 380, drag: .7, star: .7, s: 10, life: 1.5, col: [...GOLD, ...GLOW.bonus] }); Sound.chime(); }
  if (e.type === 'end') {
    if (!e.chain || game.phase === 'lost') gloom = game.phase === 'lost' ? 9 : 1.8;
    game.cleared.sort((a, b) => a.at - b.at).forEach((p, i, a) => pops.push({ p, i, t: .12 + i * Math.min(.045, 1.1 / a.length) }));
    if (e.chain >= 5 && game.phase === 'aim') text(200, 112, 'Shot ' + fmt(e.shot), 20, '#fff4df', 1.6);
    if (game.phase === 'won') { game.pegs.filter(p => !p.gone).forEach((p, i) => { p.waveAt = clock + .3 + (H - p.y) / 700 + Math.abs(p.x - 200) / 900; }); doneAt = clock + (game.finale ? 2.6 : 1.8); if (game.finale && !game.level.wild) salute(); game.repeat = !!store.best[levelId]; if (game.trial && !game.finale) { banner = { t: 0, s: game.level.boss?.done || 'Nice drop!' }; if (!game.boss) Sound.finale(); cheer = 4; } record(); }
    else if (game.phase === 'lost') { doneAt = clock + (game.trial ? 1.3 : 2.3); if (!game.trial) game.pegs.filter(p => p.kind === 'coral' && !p.gone).slice(0, 14).forEach((p, i) => { rings.push({ x: p.x, y: p.y, t: -i * .06, col: '#ffd0a8', big: 1 }); for (let k = 0; k < 3; k++) { text(p.x + 9 + k * 6, p.y - 11 - k * 9, 'z', 13 + k * 3, '#e8f0ff', 1.5); texts[texts.length - 1].t = -i * .05 - k * .28; } }); if (!game.level.duel) { store.resume = null; (store.fails ??= {})[levelId] = (store.fails[levelId] || 0) + 1; keep(); } }
    else { save(); if (game.level.duel && !over(duel.other)) { doneAt = clock + 1; return; } if (game.drops === 1) { if (!headline) hint('Last drop', 2); } else if (!game.trial) teach(); }
  }
}
function save() { if (game?.level.duel) return; if (game?.phase === 'aim') { store.resume = { id: levelId, s: game.save() }; if (game.level.wild) store.run.s = store.resume.s; keep(); } }
function record() {
  if (game.level.duel) return;
  if (game.level.wild) { store.resume = null; keep(); return; }
  if (game.level.dare) { store.resume = null; keep(); return; }
  const old = store.best[levelId] || { score: 0, stars: 0 }; game.before = flowers();
  if (game.level.daily) { const s = store.streak || { last: 0, n: 0 }, yd = day(1); if (s.last !== levelId) store.streak = { last: levelId, n: s.last === yd ? s.n + 1 : 1 }; }
  if (game.trial) { game.stars = 1; store.best[levelId] = { score: Math.max(old.score, game.score), stars: 1 }; store.resume = null; keep(); return; }
  game.stars = 1 | (game.dropsLeft >= 3 ? 2 : 0) | (game.score >= game.level.points ? 4 : 0); game.record = game.score > old.score && old.score > 0;
  if (store.fails) delete store.fails[levelId]; store.best[levelId] = { score: Math.max(old.score, game.score), stars: old.stars | game.stars }; store.resume = null; keep();
}

// ---------- drawing ----------
function letters(s, y, size, t) { // big words that spring up letter by letter, then ripple
  c.save(); c.font = `800 ${size}px ${FONT}`; c.textAlign = 'center'; c.lineJoin = 'round'; const w = [...s].map((ch, i) => c.measureText(s.slice(0, i + 1)).width), x0 = 200 - w.at(-1) / 2, g = c.createLinearGradient(0, -size * .75, 0, size * .1); g.addColorStop(0, '#fffdf2'); g.addColorStop(.55, '#ffe9b0'); g.addColorStop(1, '#ffc04a');
  for (const pass of [0, 1, 2]) [...s].forEach((ch, i) => { const u = (t - i * .045) / .42; if (u <= 0 || ch === ' ') return; const k = u >= 1 ? 1 : 1 + 2.2 * Math.pow(u - 1, 3) + 1.2 * Math.pow(u - 1, 2), dy = u >= 1 ? -Math.max(0, Math.sin(t * 5 - i * .5)) * 5 : (1 - k) * 34; c.save(); c.translate(x0 + ((w[i - 1] || 0) + w[i]) / 2, y + dy + (pass ? 0 : 4)); c.scale(Math.max(.01, k), Math.max(.01, k)); if (pass < 2) { c.strokeStyle = pass ? '#5a2f6e' : '#2e1640'; c.lineWidth = size * .22; c.strokeText(ch, 0, 0); } else { c.fillStyle = g; c.fillText(ch, 0, 0); } c.restore(); });
  c.restore();
}
function label(s, x, y, size, col, align = 'left', weight = 800) { c.font = `${weight} ${size}px ${FONT}`; c.textAlign = align; c.lineJoin = 'round'; c.strokeStyle = size > 30 ? '#4a2a5c' : 'rgba(20,8,40,.55)'; c.lineWidth = size * .2; c.strokeText(s, x, y); c.fillStyle = col; c.fillText(s, x, y); }
function drawPeg(p, lit, at) {
  const s = sprite(p.kind, lit, p.h); let k = 1; if (lit && at != null) { const u = Math.min(1, (clock - at) / .28); k = .55 + .45 * u + Math.sin(u * Math.PI) * .35; }
  c.save(); c.translate(p.x, p.y); if (p.h) c.rotate(p.a); else if (!lit && p.kind !== 'sky') { k = 1 + Math.sin(clock * 3 + p.id) * .04; } c.scale(k, k); c.drawImage(s, -s.r, -s.r, s.r * 2, s.r * 2); c.restore();
}
function draw() {
  c.setTransform(1, 0, 0, 1, 0, 0); if (gl) { c.clearRect(0, 0, cv.width, cv.height); render3d(); } else c.drawImage(bg, 0, 0);
  if (!game || screen === 'menu') return;
  const k = S * dpr, z = cam.z, sx = (Math.random() - .5) * shake, sy = (Math.random() - .5) * shake;
  if (z > 1.002 && !gl) { // re-project the scenery with the camera
    c.setTransform(z, 0, 0, z, (ox + 200 * S) * dpr - z * (ox + cam.x * S) * dpr, (oy + 350 * S) * dpr - z * (oy + cam.y * S) * dpr); c.drawImage(bg, 0, 0);
  }
  c.setTransform(k * z, 0, 0, k * z, (ox + (200 - cam.x * z + sx) * S) * dpr, (oy + (350 - cam.y * z + sy) * S) * dpr);

  const demo = game.phase === 'aim' && !paused && !game.shots && !store.tips?.aim && levelId === 0 && !aiming; // first ever shot: a ghost finger shows how
  if (demo) { const u = (clock * .28) % 1, e = u < .7 ? (1 - Math.cos(Math.min(1, u / .55) * Math.PI)) / 2 : 1, x = 110 + e * 175, y = 470 - Math.sin(e * Math.PI) * 26, a = Math.min(1, u * 8, (1 - u) * 6), down = u > .06 && u < .7; if (down) angle = Core.aimAt(x, y);
    for (const p of game.pegs) if (p.kind === 'coral') { const q = (clock * .9 + p.x / 400) % 1; c.globalAlpha = (1 - q) * .9; c.strokeStyle = '#fff'; c.lineWidth = 2.2; Art.el(c, p.x, p.y, 10 + q * 12, 10 + q * 12); c.stroke(); }
    c.globalAlpha = a; if (down) { c.fillStyle = 'rgba(255,255,255,.3)'; Art.el(c, x, y, 21, 21); c.fill(); } c.save(); c.translate(x, y); c.rotate(-.28); c.scale(down ? .94 : 1.05, down ? .94 : 1.05); c.fillStyle = '#fff4df'; c.strokeStyle = 'rgba(30,14,46,.75)'; c.lineWidth = 2.4; c.lineJoin = 'round'; c.beginPath(); c.moveTo(-6, 0); c.arc(0, 0, 6, Math.PI, 0); c.lineTo(6, 17); c.lineTo(17, 20); c.quadraticCurveTo(23, 22, 22, 29); c.lineTo(19, 44); c.lineTo(-7, 44); c.quadraticCurveTo(-10, 36, -17, 27); c.quadraticCurveTo(-17, 20, -11, 22); c.lineTo(-6, 27); c.closePath(); c.stroke(); c.fill(); c.restore(); c.globalAlpha = 1; }
  if (store.marks) for (const p of game.pegs) if (p.kind === 'coral' && !p.gone && !p.lit) mark(p);
  if (game.phase === 'aim' && !paused) { // aim guide
    if (previewA !== angle || game.pegs.some(p => p.m) || game.caps.some(q => q.m) || game.clouds.length || game.prisms.some(q => q.m)) { preview = game.trace(angle, 260, typeof levelId === 'number' && levelId < 3 ? 70 : 0); previewA = angle; }
    steady(); const slide = calm ? 0 : clock * 5 % 1, tone = fine ? '#ffe27a' : '#fff';
    for (let i = 3; i < preview.length - 1; i++) { const [x0, y0] = preview[i], [x1, y1] = preview[i + 1], x = x0 + (x1 - x0) * slide, y = y0 + (y1 - y0) * slide, k = 1 - i / preview.length * .3; c.globalAlpha = (.98 - i / preview.length * .45) * (i === 3 ? slide : 1); c.fillStyle = 'rgba(20,20,60,.5)'; Art.el(c, x, y, 3.7 * k, 3.7 * k); c.fill(); c.fillStyle = tone; Art.el(c, x, y, 2.5 * k, 2.5 * k); c.fill(); } c.globalAlpha = 1;
    if (preview.hit) { const [x, y] = preview[preview.hit]; Art.el(c, x, y, 6.5, 6.5); c.strokeStyle = 'rgba(20,20,60,.5)'; c.lineWidth = 3.4; c.stroke(); c.strokeStyle = tone; c.lineWidth = 1.7; c.stroke(); if (!calm) { const u = clock * 1.3 % 1; c.globalAlpha = 1 - u; Art.el(c, x, y, 6.5 + u * 9, 6.5 + u * 9); c.lineWidth = 1.4; c.stroke(); c.globalAlpha = 1; } }
  }
  if (!gl) { for (const s of game.streams) { c.fillStyle = 'rgba(190,245,255,.2)'; c.fillRect(s.x - s.w / 2, s.y - s.h / 2, s.w, s.h); }
  for (const q of game.holes) { c.fillStyle = q.pair ? '#ffb27a' : '#9fd8ff'; Art.el(c, q.x, q.y, 18, 18); c.fill(); c.fillStyle = '#1a1640'; Art.el(c, q.x, q.y, 13, 13); c.fill(); }
  for (const q of game.prisms) { c.fillStyle = '#c8a8ff'; c.beginPath(); c.moveTo(q.x, q.y - 17); c.lineTo(q.x + 14, q.y - 3); c.lineTo(q.x, q.y + 19); c.lineTo(q.x - 14, q.y - 3); c.fill(); c.fillStyle = '#8af0ff'; c.beginPath(); c.moveTo(q.x, q.y - 17); c.lineTo(q.x + 5, q.y - 3); c.lineTo(q.x, q.y + 19); c.lineTo(q.x - 5, q.y - 3); c.fill(); }
  for (const q of game.clouds) { c.fillStyle = 'rgba(255,255,255,.92)'; for (const [x, y, k] of [[0, 0, 15], [-15, 4, 11], [15, 4, 11], [-26, 7, 7], [26, 7, 7]]) { Art.el(c, q.x + x, q.y + y, k, k * .8); c.fill(); } } for (const q of game.rain) { c.fillStyle = '#7fd0ff'; Art.el(c, q.x, q.y, 2.6, 6); c.fill(); }
  for (const q of game.caps) { c.fillStyle = '#ffb9d8'; Art.el(c, q.x, q.y, q.r, q.r); c.fill(); c.fillStyle = '#fff3d6'; Art.el(c, q.x, q.y - 1, q.r * .86, q.r * .86); c.fill(); c.fillStyle = '#a65be0'; Art.el(c, q.x, q.y, q.r * .3, q.r * .3); c.fill(); }
  for (const p of game.pegs) if (!p.gone) p.lit ? drawPeg(p, true, p.at) : p.waveAt && clock > p.waveAt ? drawPeg(p, true, p.waveAt) : drawPeg(p, false);
  for (const p of game.pegs) if (p.frost) { c.save(); c.translate(p.x, p.y); c.rotate(p.a || 0); c.globalAlpha = .5; c.fillStyle = '#e8f8ff'; Art.el(c, 0, 0, 11 + p.h, 11); c.fill(); c.restore(); } c.globalAlpha = 1;
  for (const q of pops) drawPeg(q.p, true, q.p.at);
  if (game.firefly) { const q = game.fireflyAt; c.fillStyle = 'rgba(255,205,70,.35)'; Art.el(c, q.x, q.y, 20, 20); c.fill(); c.fillStyle = '#ffd95c'; Art.el(c, q.x, q.y + 3, 6, 8); c.fill(); c.fillStyle = '#4a3458'; Art.el(c, q.x, q.y - 6, 5, 5); c.fill(); }
  if (game.pad > 0) { c.fillStyle = '#4aa86b'; Art.el(c, 200, 640, 205, 9); c.fill(); c.fillStyle = '#8bdc7d'; Art.el(c, 200, 637, 202, 7); c.fill(); }
  }
  if (game.pad > 0) label('×' + game.pad, 200, 642, 14, '#fff', 'center');

  if (game.level.duel && z < 1.05) { label(`Player ${duel.who + 1}`, 322, 78, 16, '#ffe27a', 'center', 700); label(`Player ${2 - duel.who}: ${fmt(duel.other.score)}`, 322, 95, 13, '#fff', 'center', 700); }
  if (game.level.dare && z < 1.05) label(`Beat ${fmt(game.level.dare.score)}`, 322, 78, 15, '#ffe27a', 'center', 700);
  if (game.trial && z < 1.05) { const t = game.trial, live = { chain: game.chain, shot: game.shot, caps: game.capHits || 0, hops: game.hops || 0, rides: game.rides || 0, splits: game.splits || 0, banks: game.banks || 0, strings: game.strung?.size || 0, booms: game.booms || 0, air: Math.floor(game.shotT || 0), catch: game.tally.catch, boss: game.tally.boss }[t.goal]; if (t.goal !== 'clear') label(`${fmt(game.phase === 'fly' || t.goal === 'catch' || t.goal === 'boss' ? live : Math.min(t.n, game.tally[t.goal]))} of ${fmt(t.n)}`, 314, 58, 15, '#ffe27a', 'center', 700); }
  if (game.boss && z < 1.05) bossMarks();
  if (game.finale) POTS.forEach((v, i) => { const x = i * 80 + 40, u = Math.min(1, (clock - (game.potsAt ??= clock)) * 2), y = RIM_Y + (1 - u) * 60; if (gl) { c.globalAlpha = u; label(v / 1000 + 'k', x, 672, 17, '#fff', 'center'); c.globalAlpha = 1; return; } const col = ['#5fa9d6', '#b461e0', '#ff6a4d', '#b461e0', '#5fa9d6'][i];
    c.fillStyle = col; c.beginPath(); c.moveTo(x - 36, y + 8); c.lineTo(x + 36, y + 8); c.lineTo(x + 28, y + 40); c.lineTo(x - 28, y + 40); c.fill(); c.fillStyle = 'rgba(255,255,255,.3)'; c.beginPath(); c.roundRect(x - 39, y, 78, 11, 5); c.fill(); c.fillStyle = col; c.globalAlpha = .6; c.fill(); c.globalAlpha = 1; label(v / 1000 + 'k', x, y + 32, 17, '#fff', 'center'); });
  else if (!gl && !game.trial?.noSnail) { c.save(); c.translate(game.snailX, 677); c.scale((1 + squash * .1) * potWide(), 1 - squash * .14); Art.snail(c, game.t, game.snailV >= 0 ? 1 : -1, squash); c.restore(); }

  spotlight();
  if (!gl) trail.forEach((q, i) => { c.globalAlpha = i / trail.length * .35; c.fillStyle = Art.DROPS[store.drop || 0].prism ? `hsl(${(clock * 260 + i * 22) % 360} 100% 78%)` : Art.DROPS[store.drop || 0].trail; Art.el(c, q[0], q[1], 5.5 * i / trail.length, 5.5 * i / trail.length); c.fill(); }); c.globalAlpha = 1;
  const ringed = 1 - Math.max(0, Math.min(1, (cam.z - 1.12) / .4)); if (gl) for (const b of game.balls) { c.globalAlpha = Math.max(.4, ringed); Art.el(c, b.x, b.y, (b.r || 6.5) + 1.1, (b.r || 6.5) + 1.1); c.strokeStyle = 'rgba(16,24,84,.5)'; c.lineWidth = 3.2 * ringed + .01; c.stroke(); c.strokeStyle = '#fff'; c.lineWidth = .7 + .8 * ringed; c.stroke(); c.globalAlpha = 1; } // keeps the drop easy to follow over any garden; close up, the bead speaks for itself
  if (!gl) for (const b of game.balls) Art.drop(c, b.x, b.y, b.r || 6.5, b.stone > 0 ? 2 : b.pull > 0 ? 1 : 0);
  for (const r of rings) { if (r.t < 0) continue; c.globalAlpha = Math.max(0, 1 - r.t / .6); c.strokeStyle = r.col; c.lineWidth = 3; Art.el(c, r.x, r.y, 10 + r.t * (r.big ? 170 : 55), 10 + r.t * (r.big ? 170 : 55)); c.stroke(); } c.globalAlpha = 1;
  if (!gl) { for (const p of sparks) { c.globalAlpha = Math.min(1, (p.life - p.t) * 2.5, p.t * 14) * .85; c.fillStyle = p.col; Art.el(c, p.x, p.y, p.s * .3, p.s * .3); c.fill(); } c.globalAlpha = 1; }
  if (!gl) for (const p of petals) { c.save(); c.globalAlpha = Math.min(1, (p.life - p.t) * 2.5); c.translate(p.x, p.y); c.rotate(p.r); c.fillStyle = p.col; Art.el(c, 0, 0, p.s, p.s * .55); c.fill(); c.restore(); }
  for (const t of texts) { if (t.t < 0) continue; const u = t.t / t.life; c.globalAlpha = Math.min(1, (1 - u) * 3); label(t.s, t.x, t.y - u * 18, t.size * (u < .12 ? .6 + u * 3.6 : 1), t.col, 'center'); } c.globalAlpha = 1;

  // launcher, gardener and score sit above the camera
  c.setTransform(k, 0, 0, k, ox * dpr, oy * dpr);
  if (editing) drawEdit(); else if (z < 1.05) {
    if (!gl) {
    c.strokeStyle = '#4c9b4a'; c.lineWidth = 5; c.lineCap = 'round'; c.beginPath(); c.moveTo(150, -oy / S - 6); c.quadraticCurveTo(205, 8, 200, ORIGIN.y - 14); c.stroke();
    Art.bigLeaf(c, 184, 18, 2.7, 30, 9, '#3f8a45', 'rgba(255,255,255,.2)'); Art.bigLeaf(c, 200, 45, -.08, 66, 9, '#5cae55', 'rgba(255,255,255,.2)');
    c.save(); c.translate(ORIGIN.x, ORIGIN.y); Art.launcher(c, angle, game.phase === 'aim', kick); c.restore();
    c.save(); c.translate(245, 25); c.scale(.88, .88); Art.gardener(c, game.gardener, clock, Math.min(1, cheer)); c.restore();
    }
    label(fmt(shown), 14, 32, 25, '#fff4df');
    const n = game.phase === 'won' && !game.level.wild ? rockets.filter(q => q.t < 0).length : game.drops; for (let i = 0; i < Math.min(n, 10); i++) Art.drop(c, 20 + i * 13.5, 50, 5, 0); if (n > 10) label('+' + (n - 10), 156, 55, 14, '#fff');
    if (!n && game.phase === 'fly') label('Last drop', 14, 55, 14, '#fff', 'left', 700);
    if (game.phase === 'fly' && !game.finale && game.chain > 0) { // running total and the way to an extra drop
      const from = [0, ...Core.EXTRA_AT][game.extra], to = Core.EXTRA_AT[game.extra];
      label(fmt(game.shot), 14, 78, 15, '#ffe27a'); const w = c.measureText(fmt(game.shot)).width; label(game.chain + (game.chain === 1 ? ' bud' : ' buds') + (game.glowing ? ', double' : ''), 20 + w, 78, 13, '#fff', 'left', 700);
      if (to) { c.fillStyle = 'rgba(20,8,40,.4)'; c.beginPath(); c.roundRect(14, 84, 104, 6, 3); c.fill(); c.fillStyle = '#7fdcff'; c.beginPath(); c.roundRect(14, 84, Math.max(6, 104 * Math.min(1, (game.shot - from) / (to - from))), 6, 3); c.fill(); Art.drop(c, 127, 87, 4.6, 0); }
    }
    const b = sprite('coral', false, 0); c.drawImage(b, 302 - b.r, 26 - b.r, b.r * 2, b.r * 2); label(game.coralLeft, 314, 33, 21, '#fff4df');
    if (game.mult > 1 && !(game.trial && game.trial.goal !== 'clear')) label('×' + game.mult, 314, 58, 19, '#ffe27a');
  }
  if (headline && !paused) { const h = headline, u = h.t / h.life; if (u >= 1) headline = null; else { c.globalAlpha = Math.min(1, (1 - u) * 4); if (calm) label(h.s, 200, h.y || 205, 40, '#ffe7a0', 'center'); else letters(h.s, h.y || 205, h.size || 44, h.t * 1.3); c.globalAlpha = 1; } }
  if (banner && banner.t > 0 && !doneShown) { const u = Math.min(1, banner.t * 3); if (calm) label(banner.s, 200, 250, 58, '#fff4df', 'center'); else letters(banner.s, 250, 56, banner.t); }
}
let doneShown = false;
function bossMarks() { // how many hits are done, as beads over the target; the target itself only when there is no 3D
  const F = game.level.boss, q = game.bossAt, n = F.n, left = n - game.tally.boss; if (!game.bossUp) return;
  if (!gl) { const lit = game.t - game.boss.at < .2; c.save(); c.translate(q.x, q.y); if (F.who != null) { c.scale(.8, .8); Art.gardener(c, F.who, clock); c.scale(1.25, 1.25); c.lineWidth = 3; c.strokeStyle = lit ? '#ffd0a0' : '#7a4a30'; for (const w of [25, 14, 4]) { Art.el(c, 0, 0, w, 25); c.stroke(); } Art.el(c, 0, 0, 25, 9); c.stroke(); } else { c.fillStyle = lit ? '#8aa8ff' : '#2a3870'; Art.el(c, -17, 0, 13, 6, .5); c.fill(); Art.el(c, 17, 0, 13, 6, -.5); c.fill(); Art.el(c, 0, 0, 14, 20); c.fill(); c.fillStyle = '#fdf8f0'; Art.el(c, 0, 6, 9, 9); c.fill(); for (const s of [-5, 5]) { c.fillStyle = '#fff'; Art.el(c, s, -8, 4, 4); c.fill(); c.fillStyle = '#1a1030'; Art.el(c, s, -8, 2, 2); c.fill(); } c.fillStyle = '#ffb02e'; Art.el(c, 0, -2, 3, 5); c.fill(); } c.restore(); }
  const y = Math.max(128, q.y - 45); for (let i = 0; i < n; i++) { const x = q.x + (i - (n - 1) / 2) * 11; c.fillStyle = 'rgba(20,8,40,.75)'; Art.el(c, x, y, 5, 5); c.fill(); c.fillStyle = i < left ? '#ff8a5a' : '#fff4df44'; Art.el(c, x, y, 3.4, 3.4); c.fill(); }
}
const potWide = () => game.potHalf / Core.POT_HALF; // the wide pot gift

// ---------- 3D ----------
let idle = 0, grown = [];
const hourOf = id => id[0] === 'c' ? Core.readDare(id).day % 3 : id[0] === 'f' ? 2 : typeof id === 'number' ? id % 3 : (+id.slice(1)) % 3; // morning, golden hour, evening

function render3d() {
  const b = hc.getBoundingClientRect();
  if (screen === 'menu' && b.bottom < -60 || paused && !editing && screen === 'game' && !(doneShown && game.phase === 'won') && idle++ % 6) return; // nothing is moving, save the battery
  gl.render({ screen, game, world: glWorld, hour: screen === 'menu' ? 0 : hourOf(levelId), cam, sx: calm ? 0 : (Math.random() - .5) * shake, sy: calm ? 0 : (Math.random() - .5) * shake, clock, powered, angle, kick, cheer, squash, gloom, snub, petals, sparks, pops, lastHit, tilt: calm ? 0 : tilt, grown, skin: Art.DROPS[store.drop || 0], calm,
    hero: { on: b.bottom > 0, x: b.left + b.width / 2, y: b.bottom - b.height * .07, k: Math.min(b.width / 356, b.height / 262) } });
}
// Steps the detail down when a device can't keep up.
let slowest = 0, frames = 0, seen = 0, step = 0;
function pace(ts) {
  const d = ts - seen; seen = ts; if (d > 200 || document.hidden) return; slowest += d; if (++frames < 50) return;
  const ms = slowest / frames; frames = slowest = 0; if (ms < 21 || step > 3 || store.look) return;
  settle(step + 1); store.pace = step; keep();
}
function settle(n) { step = n; if (n > 0) ratio = Math.min(ratio, 1.5); if (n > 2) ratio = Math.min(ratio, 1.1); if (n > 1) gl.shadows(n > 3 ? 0 : 1024); gl.setRatio(ratio); }
function detail() { // the light setting trades shadows and sharpness for speed
  if (!gl) return; step = store.light ? 9 : 0; ratio = store.light ? 1 : Math.min(devicePixelRatio || 1, 2); gl.shadows(store.light ? 0 : 2048); gl.plain(store.light); gl.setRatio(ratio);
  if (store.light) delete store.pace; else if (store.pace > 1) settle(store.pace - 1); // start one notch better than last time, in case it was a passing slowdown
}
function mark(p) { // optional: a white ring on a dark one, so coral buds can be told apart without colour
  c.save(); c.translate(p.x, p.y); if (p.h) c.rotate(p.a); for (const [col, w] of [['rgba(30,14,46,.8)', 4.2], ['#fff', 2]]) { c.strokeStyle = col; c.lineWidth = w; Art.el(c, 0, 0, p.h ? p.h + 7 : 14, p.h ? 9.5 : 14); c.stroke(); } c.restore();
}
let glMake = null, glLost = 0, lostAt = 0;
function revive() { // phones drop the 3D view of a page left in the background: build it again on a fresh canvas
  if (gl || !glLost || glLost > 4 || document.hidden || !glMake) return;
  const old = $('gl'), n = old.cloneNode(false); n.hidden = false; old.replaceWith(n); glWait = true; window.glReady(glMake);
}
window.glReady = make => {
  if (!glWait) return; glWait = false; glMake = make;
  if (make && store.look !== '2d') try {
    ratio = Math.min(devicePixelRatio || 1, 2); gl = make($('gl')); resize(); if (store.light || store.pace) detail(); backdrop(glWorld); render3d(); h2.clearRect(0, 0, hc.width, hc.height); setTimeout(() => gl?.warm(), 400);
    const mine = $('gl'); mine.addEventListener('webglcontextlost', () => { if (mine !== $('gl') || !gl) return; gl = null; if (performance.now() - lostAt > 60000) glLost = 0; lostAt = performance.now(); glLost++; mine.hidden = true; bgWorld = -1; backdrop(glWorld); setTimeout(revive, 700); }); if (screen === 'menu') menu();
  } catch (e) { console.warn('3D unavailable, drawing in 2D', e); gl = null; $('gl').hidden = true; }
};
setTimeout(() => window.glReady(null), 12000);

// ---------- loop ----------
let last = 0, acc = 0;
function advance(real) {
  let rate = fast && !game.finale ? 2.6 : 1, want = 1, fx = 200, fy = 350; const g0 = game.phase === 'fly' && !calm || slow > 0 && !calm ? staging(real) : null;
  if (g0) { ({ want, fx, fy } = g0); if (!g0.quick) rate = g0.rate; if (g0.x != null) { hold.x = g0.x; hold.y = g0.y; } else { hold.x = fx; hold.y = fy; } }
  hold.k += ((g0?.k || 0) - hold.k) * (1 - Math.exp(-real * 8)); flow += (Math.max(.24, Math.min(1, rate)) - flow) * (1 - Math.exp(-real * 14)); if (rate >= 1) flow = Math.max(flow, .8);
  slow = Math.max(0, slow - real); clock += real;
  const e = 1 - Math.exp(-real * 7), hw = 200 / want, hh = 350 / want;
  cam.z += (want - cam.z) * e; cam.x += (Math.max(hw, Math.min(W - hw, fx)) - cam.x) * e; cam.y += (Math.max(hh, Math.min(H - hh, fy)) - cam.y) * e;
  acc = Math.min(acc + real * rate, .15);
  Sound.hush(rate < .6);
  while (acc >= DT) { acc -= DT; game.step(); if (game.events.length) game.events.splice(0).forEach(react); }
  if (game.balls[0]) { trail.push([game.balls[0].x, game.balls[0].y]); if (trail.length > 14) trail.shift(); } else trail = [];
  const d = real, dv = real * flow, sk = Art.DROPS[store.drop || 0].sparks;
  if (sk && game.balls[0] && Math.random() < real * 16) burst(game.balls[0].x, game.balls[0].y, sk, 1, 18);
  kick = Math.max(0, kick - d * 6); shake = Math.max(0, shake - d * 9); cheer = Math.max(0, cheer - d); gloom = Math.max(0, gloom - d); snub = Math.max(0, snub - d); squash = Math.max(0, squash - d * 4);
  if (rockets.length) launch(d); const due = game.score - owed; shown += (due - shown) * Math.min(1, d * 9); if (Math.abs(due - shown) < 1) shown = due;
  if (game.balls.length && !calm) for (const b of game.balls) if (Math.random() < dv * (lastDrop() ? 60 : 34)) puff(b.x, b.y, 1, { over: 6, sp: 16, g: 34, s: lastDrop() ? 6 : 4.4, life: .7, star: lastDrop() ? .5 : 0, col: lastDrop() || game.glowing ? GOLD : [Art.DROPS[store.drop || 0].trail, '#fff'] });
  if (game.balls.length && !calm) linger(dv);
  if ((bloomShow -= real) > 0 && game.finale && Math.random() < real * 26) puff(Math.random() * W, 660, 2, { over: 60, dir: -Math.PI / 2, wide: .5, sp: 120, g: -16, drag: .5, s: 7, star: .35, life: 2.4, col: [...GOLD, ...GLOW.power] }); // fireflies leave the grass
  for (const p of sparks) { p.t += dv; const k = Math.max(0, 1 - p.drag * dv); p.vx *= k; p.vy = p.vy * k + p.g * dv; p.x += (p.vx + Math.sin(p.p + p.t * 3) * 7) * dv; p.y += p.vy * dv; p.r += p.w * dv; } sparks = sparks.filter(p => p.t < p.life);
  for (const p of petals) { p.t += dv; p.vy += 130 * dv; p.vx *= 1 - 1.4 * dv; p.vy *= 1 - 1.1 * dv; p.x += p.vx * dv; p.y += p.vy * dv; p.r += p.w * dv; } petals = petals.filter(p => p.t < p.life);
  for (const t of texts) t.t += d; texts = texts.filter(t => t.t < t.life); for (const r of rings) r.t += d; rings = rings.filter(r => r.t < .6);
  for (const q of pops) { q.t -= d; if (q.t <= 0) { burst(q.p.x, q.p.y, q.p.kind, 5, 70); puff(q.p.x, q.p.y, 5, { sp: 60, g: -50, life: 1, star: .3, col: GLOW[q.p.kind] }); Sound.pop(q.i); } } pops = pops.filter(q => q.t > 0);
  if (headline) headline.t += d; if (banner) banner.t += d; if (game.phase === 'won' && Math.random() < .5) burst(Math.random() * W, Math.random() * 300, ['coral', 'bonus', 'power', 'sky'][Math.floor(Math.random() * 4)], 2, 60);
  if (hintT > 0 && (hintT -= d) <= 0) hint('');
  if (doneAt && clock >= doneAt) { doneAt = 0; doneShown = true; result(); }
}
function frame(ts) {
  const real = Math.min(.05, (ts - last) / 1000 || 0); last = ts; noteTick(real);
  if (gl) pace(ts);
  if (screen === 'menu') { if (gl) { clock = calm ? 1 : clock + real; if (petals.length) petals = []; if (sparks.length) sparks = []; render3d(); } else if (!glWait) drawHero(ts / 1000); }
  else { if (editing) { clock += real; for (const t of texts) t.t += real; texts = texts.filter(t => t.t < t.life); if (hintT > 0 && (hintT -= real) <= 0) hint(''); } if (!paused || (doneShown && game.phase === 'won')) advance(real); draw(); }
  requestAnimationFrame(frame);
}

// ---------- screens ----------
const star = on => `<svg viewBox="0 0 24 24" aria-hidden="true"><g fill="${on ? '#f2413a' : 'none'}" stroke="${on ? '#f2413a' : 'currentColor'}" stroke-width="1.6" opacity="${on ? 1 : .45}">${[0, 72, 144, 216, 288].map(a => `<ellipse cx="12" cy="6.6" rx="3.5" ry="4.6" transform="rotate(${a} 12 12)"/>`).join('')}</g><circle cx="12" cy="12" r="3" fill="${on ? '#ffd75e' : 'none'}"/></svg>`;
const starRow = m => `<span class="stars" role="img" aria-label="${[1, 2, 4].filter(b => m & b).length} of 3 flowers">${[1, 2, 4].map(b => star(m & b)).join('')}</span>`;
function portrait(el, g, mood) { if (gl) return gl.portrait(el, g, mood); el.width = el.height = 160; const x = el.getContext('2d'); x.translate(80, 84); x.scale(3, 3); Art.gardener(x, g, .3); }
function toggles() { $('m-sfx').textContent = 'Sound ' + (store.sfx ? 'on' : 'off'); $('m-mus').textContent = 'Music ' + (store.music ? 'on' : 'off'); $('m-det').textContent = 'Graphics ' + (store.light ? 'light' : 'full'); $('m-det').hidden = !gl; $('m-mark').textContent = 'Coral rings ' + (store.marks ? 'on' : 'off'); $('m-all').textContent = store.all ? 'All levels open' : 'Levels open in order'; }
const flip = k => { store[k] = !store[k]; Sound.on[k] = store[k]; Sound.init(); Sound.apply(); keep(); toggles(); };

// a small map of where the buds sit, for the level cards
const maps = {};
function plan(i, off, l = LEVELS[i], key = i + (off ? 'x' : '')) {
  if (maps[key]) return maps[key]; const k = 3, e = document.createElement('canvas'); e.width = 100 * k; e.height = 78 * k; const x = e.getContext('2d'), g = new Game(l, 0, 7), ys = g.pegs.map(p => p.y), top = Math.min(...ys, ...g.caps.map(q => q.y), ...g.clouds.map(q => q.y - 8)), low = Math.max(...ys), z = Math.min(100 / 390, 70 / (low - top + 16)) * k;
  x.translate(50 * k, 39 * k); x.scale(z, z); x.translate(-200, -(top + low) / 2);
  const dot = (p, col, grow) => { x.fillStyle = col; x.save(); x.translate(p.x, p.y); x.rotate(p.a || 0); x.beginPath(); x.ellipse(0, 0, p.h ? p.h + 1 + grow : 11 + grow, p.h ? 7.5 + grow : 11 + grow, 0, 0, 7); x.fill(); x.restore(); };
  for (const q of g.prisms) dot({ x: q.x, y: q.y }, off ? 'rgba(255,244,223,.3)' : '#a88cf0', 5);
  for (const q of g.clouds) for (const [d, k] of [[-14, -1], [0, 4], [14, -1]]) dot({ x: q.x + d, y: q.y }, off ? 'rgba(255,244,223,.3)' : '#b8c4f0', k);
  for (const q of g.caps) dot({ x: q.x, y: q.y }, off ? 'rgba(255,244,223,.3)' : '#b277e6', q.r - 9.5); for (const q of g.holes) dot(q, off ? 'rgba(255,244,223,.3)' : '#5a4a80', 7);
  for (const p of g.pegs) dot(p, off ? 'rgba(255,244,223,.42)' : p.kind === 'coral' ? '#f4502f' : p.kind === 'power' ? '#5fae1c' : p.kind === 'bonus' ? '#a24be0' : '#3f93dc', 0);
  return maps[key] = e;
}
const JINX = '<path d="M3 13c2-6 5-7 9-5l4 7-6 2z" fill="#2f4594"/><path d="M21 13c-2-6-5-7-9-5l-4 7 6 2z" fill="#2f4594"/><ellipse cx="12" cy="13" rx="5.5" ry="7" fill="#26336e"/><ellipse cx="12" cy="16" rx="3.8" ry="3.8" fill="#fdf8f0"/><circle cx="12" cy="7" r="5" fill="#26336e"/><circle cx="10" cy="6.5" r="1.7" fill="#fff"/><circle cx="14" cy="6.5" r="1.7" fill="#fff"/><circle cx="10.2" cy="6.7" r=".8" fill="#1a1030"/><circle cx="13.8" cy="6.7" r=".8" fill="#1a1030"/><path d="M10.800 8.500h2.400L12 11.500z" fill="#ffb02e"/><circle cx="12" cy="20.5" r="1.8" fill="none" stroke="#ffc020" stroke-width="1.2"/><path d="M12 22v2" stroke="#ffc020" stroke-width="1.2"/>';
const finaleOpen = w => store.all || !!((store.best[w * 3 + 2]?.stars || 0) & 1) || !!store.best['f' + w];
function finaleCard(w) { const f = Core.FINALES[w], ok = finaleOpen(w), done = !!store.best['f' + w]; return `<button class="fin" data-f="${w}" ${ok ? '' : 'disabled'}>${f.who != null ? '<canvas></canvas>' : `<svg viewBox="0 0 24 24" aria-hidden="true">${JINX}</svg>`}<span>${f.name}<small>${ok ? Core.finaleLevel(w).trial.text : `The finale. Clear ${LEVELS[w * 3 + 2].name} to open it.`}</small></span>${star(done)}</button>`; }
function finaleResult() {
  const w = +levelId.slice(1), won = game.phase === 'won', f = Core.FINALES[w], next = w < 10; if (!won) Sound.chime(false);
  dialog(`${CROWN}<h2>${won ? f.done : 'Not this time'}</h2><p class="big">${won ? fmt(game.score) : `${game.tally.boss} of ${f.n} hits`}</p><p>${won ? (f.who != null ? `${Art.GARDENERS[f.who].name} is back with the others.` : w === 10 ? 'Jinx has given everything back, and all eleven gardens are safe.' : 'Jinx dropped the key and flew off. This garden is safe.') : f.who != null ? 'The brambles have grown back. Aim straight for the cage.' : 'Watch which way Jinx turns, and drop a little ahead.'}</p><div class="row${next && won ? ' three' : ''}"><button id="d-menu">Gardens</button>${won && next ? '<button id="d-re">Again</button><button id="d-go" class="go">Next garden</button>' : `<button id="d-go" class="go">${won ? 'Again' : 'Try again'}</button>`}</div>`, { 'd-menu': menu, 'd-go': () => intro(won && next ? w * 3 + 3 : levelId), ...(won && next ? { 'd-re': () => intro(levelId) } : {}) }); crown(won ? 'glad' : 'low');
}
function menu() {
  if (screen === 'game') wipe();
  screen = 'menu'; stopEdit(); paused = true; game = null; fast = aiming = false; shake = 0; $('menu').hidden = false; $('pause').hidden = true; $('veil').hidden = true; hint('');
  const next = Math.max(0, LEVELS.findIndex((_, i) => open(i) && !((store.best[i]?.stars || 0) & 1))); backdrop(LEVELS[next].world); draw(); toggles();
  $('play').textContent = store.resume ? 'Continue' : 'Play'; $('play').onclick = () => { Sound.init(); if (store.resume) { if (resume(store.resume)) return; } intro(next); };
  const d = day(), bd = store.best[d]; const sk = store.streak && store.streak.last >= day(1) ? store.streak.n : 0; $('daily').textContent = sk > 1 ? `Today, day ${bd ? sk : sk + 1}` : bd ? 'Today ✓' : 'Today';
  $('wild').onclick = () => { Sound.init(); wildIntro(); }; $('daily').onclick = () => { Sound.init(); intro(day()); };
  $('worlds').innerHTML = Art.WORLDS.map((w, n) => `<section class="world pic" style="background-color:${w.mid};background-image:linear-gradient(180deg,${w.mid}b8,${w.mid}30 48%,${w.mid}90),url(img/g${n}.jpg)"><div class="who"><canvas></canvas><div><h2>${w.name}</h2><p>${Art.GARDENERS[n].name} ${Art.GARDENERS[n].text}</p></div></div><div class="lv">${[0, 1, 2].map(j => { const i = n * 3 + j, b = store.best[i]; return `<button data-i="${i}" ${open(i) ? '' : 'disabled'}><canvas class="map" aria-hidden="true"></canvas><span>${LEVELS[i].name}<small>${b ? fmt(b.score) : open(i) ? 'Ready' : 'Locked'}</small></span>${starRow(b?.stars || 0)}</button>`; }).join('')}</div>${finaleCard(n)}</section>`).join('');
  document.querySelectorAll('[data-f]').forEach(q => { const f = Core.FINALES[+q.dataset.f], e = q.querySelector('canvas'); if (e) portrait(e, f.who); q.onclick = () => { Sound.init(); intro('f' + q.dataset.f); }; });
  const n = flowers(), total = LEVELS.length * 3 + Core.TRIALS.length; $('tag').textContent = n ? `${n} of ${total} flowers grown` : 'Drop the dew. Wake every coral bud.';
  grown = []; LEVELS.forEach((l, i) => { for (let b = 0; b < 3; b++) if ((store.best[i]?.stars || 0) >> b & 1) grown.push([i * 3 + b + (i > 29 ? 22 : i > 26 ? 18 : i > 14 ? 12 : 0), (l.world + b) % 4]); }); Core.TRIALS.forEach((_, k) => { if (store.best['t' + k]) grown.push([k > 21 ? 99 + k : k < 12 ? 45 + k : k < 18 ? 81 + k : 90 + k, 1]); });
  $('t-note').textContent = `Familiar gardens, stranger rules. Flowers open them, and you have ${n}.`;
  $('trials').querySelector('.tr').innerHTML = Core.TRIALS.map((t, k) => { const ok = store.all || n >= needs(k) || store.best['t' + k]; return `<button data-t="${k}" ${ok ? '' : 'disabled'}><canvas></canvas><span>${t.name}<small>${ok ? t.text : 'Opens at ' + needs(k) + ' flowers'}</small></span>${star(!!store.best['t' + k])}</button>`; }).join('');
  document.querySelectorAll('.tr canvas').forEach((q, k) => portrait(q, Core.TRIALS[k].g)); document.querySelectorAll('[data-t]').forEach(q => q.onclick = () => { Sound.init(); intro('t' + q.dataset.t); });
  const nc = Notes.count(store.notes), has = q => q.notes ? nc >= q.notes : n >= q.at, fresh = store.fresh || [];
  $('n-note').textContent = `${nc} of ${Notes.LIST.length} written. Six and twelve notes each open a new drop.`;
  $('notes').querySelector('.nt').innerHTML = Notes.LIST.map(q => { const ok = Notes.done(store.notes, q), v = Notes.have(store.notes, q); return `<li class="${ok ? 'ok' : ''}">${star(ok)}<span><b>${q.name}${fresh.includes(q.id) ? ' <em>New</em>' : ''}</b>${q.text}${q.n && !ok ? `<i class="bar" style="--v:${v / q.n}"></i><small>${fmt(v)} of ${fmt(q.n)}</small>` : ''}</span></li>`; }).join('');
  if (fresh.length) { store.fresh = []; keep(); }
  const drops = () => { $('drops').querySelector('.dr').innerHTML = Art.DROPS.map((q, i) => `<button data-d="${i}" ${has(q) ? '' : 'disabled'} aria-pressed="${i === (store.drop || 0)}"><i style="--c:${q.col};--g:${q.glow};--e:${q.edge};${q.prism ? 'background:radial-gradient(circle at 34% 28%,#fff 0 9%,transparent 34%),conic-gradient(#ff6a6a,#ffd75e,#7fe08a,#7fd4ff,#b48aff,#ff6a6a)' : ''}"></i>${q.name}<small>${has(q) ? (i === (store.drop || 0) ? 'In use' : 'Use') : q.notes ? q.notes + ' notes' : q.at + ' flowers'}</small></button>`).join(''); document.querySelectorAll('[data-d]').forEach(q => q.onclick = () => { store.drop = +q.dataset.d; keep(); Sound.init(); Sound.pop(store.drop); drops(); $('drops').querySelector('[aria-pressed=true]').focus({ preventScroll: true }); }); }; drops();
  const nd = Art.DROPS.find(q => q.at > n); $('d-note').textContent = nd ? `${nd.at - n} more ${nd.at - n === 1 ? 'flower opens' : 'flowers open'} ${nd.name}.` : nc < 12 ? 'Field notes open the rest.' : 'You have opened every one.';
  patches(); $('to-mine').onclick = () => $('mine').scrollIntoView({ behavior: calm ? 'auto' : 'smooth' });
  $('to-trials').onclick = () => $('trials').scrollIntoView({ behavior: calm ? 'auto' : 'smooth' });
  document.querySelectorAll('.who canvas').forEach((q, i) => portrait(q, i)); document.querySelectorAll('#worlds .lv button').forEach(q => { const m = plan(+q.dataset.i, q.disabled), e = q.querySelector('.map'); e.width = m.width; e.height = m.height; e.getContext('2d').drawImage(m, 0, 0); }); document.querySelectorAll('[data-i]').forEach(b => b.onclick = () => { Sound.init(); intro(+b.dataset.i); });
  $('menu').scrollTop = 0; hero();
}
function wipe() { if (calm) return; const w = $('wipe'); w.classList.remove('on'); void w.offsetWidth; w.classList.add('on'); } // a soft fade into the new scene
function countUp(el, n) { if (calm || !el || n < 100) return; const t0 = performance.now(), go = t => { if (!el.isConnected) return; const u = Math.max(0, Math.min(1, (t - t0) / 900)); el.textContent = fmt(n * (1 - Math.pow(1 - u, 3))); if (u < 1) requestAnimationFrame(go); }; requestAnimationFrame(go); }
function dialog(html, acts) { $('dlg').innerHTML = html; $('dlg').classList.remove('in', 'win', 'tall'); void $('dlg').offsetWidth; $('dlg').classList.add('in'); $('veil').hidden = false; for (const [id, f] of Object.entries(acts)) $(id).onclick = f; paused = true; aiming = fast = false; $('dlg').querySelector('.go')?.focus({ preventScroll: true }); }
function show(id) {
  wipe(); powered = null; idle = 0; gloom = snub = 0; rockets = []; owed = 0; levelId = id; stopEdit(); screen = 'game'; $('menu').hidden = true; $('pause').hidden = false; petals = []; texts = []; rings = []; pops = []; trail = []; sparks = []; headline = null; hold.k = 0; flow = 1; bloomShow = 0; banner = null; doneAt = 0; doneShown = false; slow = shake = cheer = acc = 0; cam = { x: 200, y: 350, z: 1 }; angle = 0; previewA = null; hint('');
  backdrop(game.level.world); Sound.world(game.level.world, hourOf(id) === 2 && [0, 1, 7, 8, 10].includes(game.level.world)); Sound.hush(false);
}
function begin() { $('veil').hidden = true; paused = false; cv.focus({ preventScroll: true }); if (!game.shots && !game.born && !calm) { game.born = clock; cam.z = 1.14; } if (game.shots === 0 && levelId === 15) hint('Frosted buds need two hits: one to crack the ice, one to bloom.', 6); if (game.shots === 0 && levelId === 18) hint('Bubbles carry the drop along with them.', 5); if (game.shots === 0 && levelId === 16) hint('Burrows carry the drop to the matching colour.', 6); if (game.shots === 0 && levelId === 21) hint('Tumbleweeds roll about and bounce the drop back.', 5); if (game.shots === 0 && levelId === 22) hint('Warm air lifts the drop.', 5); if (game.shots === 0 && levelId === 27) hint('Send the drop through a crystal and it splits in three.', 5); if (game.shots === 0 && levelId === 24) hint('Clouds carry the drop. Tap to let it fall.', 5); if (game.shots === 0 && levelId === 12) hint('Mushrooms throw the drop back out.', 5); if (game.shots === 0 && levelId === 0) hint(store.tips?.aim ? 'Drag to aim, let go to drop. Bloom all the coral buds.' : 'Drag to aim, then let go. Wake every coral bud.', store.tips?.aim ? 6 : 99); }
function resume(r) {
  if (r.fresh) { if (!store.run) return false; intro(r.id); return true; }
  try { const g = Game.load(levelOf(r.id), r.s); if (!g) throw 0; game = g; } catch { store.resume = null; keep(); return false; }
  shown = game.score; show(r.id); begin(); return true;
}
function intro(id) {
  const l = levelOf(id); let g = l.trial ? l.gardener : store.pick?.[id] ?? l.world; if (!l.trial && !gardenerOpen(g)) g = 0;
  if (l.wild && store.run.owed) return giftCard(id); // left before choosing
  const make = () => { game = new Game(l, l.wild ? store.run.g : g, undefined, l.wild ? { ...store.run.gifts } : {}); shown = 0; show(id); }; make();
  if (l.wild) { game.drops = store.run.drops; return dialog(`<h2>${l.name}</h2><p>${game.coralTotal} coral buds, ${game.drops} drops</p><p class="big">${fmt(store.run.total)}</p>${carried(store.run.gifts)}<div class="row"><button id="d-back">Gardens</button><button id="d-go" class="go">Start</button></div>`, { 'd-back': menu, 'd-go': begin }); }
  if (l.duel) return duelIntro(id, l, g);
  if (l.dare) return dareIntro(id, l, g);
  if (l.trial) return trialIntro(id, l); if (l.mine) return mineIntro(id, l, g);
  if (id === 0 && !store.best[0] && !store.tips?.aim) return begin(); // the very first game starts right away
  const b = store.best[id]?.stars || 0, help = !l.daily && (store.fails?.[id] || 0) >= 2; // the daily garden is the same for everyone if (help) game.drops += 2;
  dialog(`<h2>${l.name}</h2><ul><li>${star(b & 1)}Bloom all ${game.coralTotal} coral buds</li><li>${star(b & 2)}Finish with 3 drops to spare</li><li>${star(b & 4)}Score ${fmt(l.points)}</li></ul>${help ? '<p style="font-weight:700">Two extra drops this time. You are close.</p>' : ''}${PICK()}<div class="row">${l.daily ? '<button id="d-dare">I have a friend\'s code</button>' : '<button id="d-two">Two players</button>'}</div><div class="row"><button id="d-back">Gardens</button><button id="d-go" class="go">Start</button></div>`, { 'd-back': menu, 'd-go': begin, ...(l.daily ? { 'd-dare': () => dareEntry(id) } : { 'd-two': () => intro('d' + id) }) });
  picker(g, i => { g = i; (store.pick ??= {})[id] = g; keep(); game.gardener = g; });
}
const PICK = () => `<div class="pick"${gardenerOpen(1) ? '' : ' hidden'}>${Art.GARDENERS.map((q, i) => `<button data-g="${i}" ${gardenerOpen(i) ? '' : 'disabled'}><canvas></canvas>${q.name}</button>`).join('')}</div><p class="pow"></p>`;
function picker(g, chose) {
  const mark = () => { document.querySelectorAll('[data-g]').forEach(x => x.setAttribute('aria-pressed', +x.dataset.g === g)); $('dlg').querySelector('.pow').textContent = `Hit a green star bud: ${Art.GARDENERS[g].name} ${Art.GARDENERS[g].text}.`; };
  document.querySelectorAll('.pick canvas').forEach(portrait); document.querySelectorAll('[data-g]').forEach(x => x.onclick = () => { g = +x.dataset.g; chose(g); mark(); }); mark();
}
function wildIntro() {
  const w = store.wild; let g = gardenerOpen(store.wildG || 0) ? store.wildG || 0 : 0;
  const on = store.run && (store.run.s || store.run.n) ? store.run : null;
  dialog(`<h2>Endless</h2><p>Every garden is new, and each is harder than the last. Drops you save come with you, plus five more, and you pick a gift after each one.</p>${w ? `<p style="font-weight:700">Best run: ${w.n} ${w.n === 1 ? 'garden' : 'gardens'}, ${fmt(w.score)}</p>` : ''}${PICK()}<div class="row"><button id="d-back">Back</button><button id="${on ? 'd-new' : 'd-go'}" ${on ? '' : 'class="go"'}>${on ? 'New run' : 'Start'}</button></div>${on ? `<div class="row"><button id="d-go" class="go">Carry on, garden ${on.n + 1}</button></div>` : ''}`,
    { 'd-back': () => { $('veil').hidden = true; }, [on ? 'd-new' : 'd-go']: () => { store.run = { seed: (Math.random() * 1e8) | 0, n: 0, total: 0, drops: 10, g }; store.resume = null; keep(); intro('w0'); }, ...(on ? { 'd-go': () => { const id = 'w' + on.n; if (!on.s || !resume({ id, s: on.s })) intro(id); } } : {}) }); picker(g, i => { g = i; store.wildG = i; keep(); });
}
// Gifts for the road: one of three after every garden of an endless run.
const GIFT = {
  drops: '<path d="M8 3c4 5 5.5 7.5 5.5 10a5.5 5.5 0 01-11 0C2.5 10.5 4 8 8 3z" fill="#4ab4ff"/><path d="M17 9c3 3.7 4 5.4 4 7.2a4 4 0 01-8 0C13 14.4 14 12.7 17 9z" fill="#1f7fd0"/>',
  pot: '<path d="M4 9h16l-2.5 11.5h-11z" fill="#d8703a"/><rect x="1.5" y="5" width="21" height="5" rx="2" fill="#f0935a"/>',
  green: '<path d="M12 2l3 6.5 7 .8-5.2 4.8 1.4 7L12 17.6l-6.2 3.5 1.4-7L2 9.3l7-.8z" fill="#5fae1c"/><circle cx="12" cy="12" r="3" fill="#e8ff9a"/>',
  glow: '<circle cx="12" cy="13" r="10" fill="#ffd75e" opacity=".45"/><ellipse cx="8" cy="8" rx="5" ry="3" fill="#a9c6e8" transform="rotate(35 8 8)"/><ellipse cx="16" cy="8" rx="5" ry="3" fill="#a9c6e8" transform="rotate(-35 16 8)"/><ellipse cx="12" cy="13" rx="3.6" ry="6" fill="#4a3a2a"/><ellipse cx="12" cy="16" rx="3.2" ry="3.6" fill="#ffc21a"/>',
  gold: '<g stroke="#ff9d1a" stroke-width="2.4" stroke-linecap="round"><path d="M12 1.5v3M12 19.5v3M1.5 12h3M19.5 12h3M4.6 4.6l2.1 2.1M17.3 17.3l2.1 2.1M4.6 19.4l2.1-2.1M17.3 6.7l2.1-2.1"/></g><circle cx="12" cy="12" r="5.6" fill="#ffc21a"/>',
  purple: '<circle cx="8.5" cy="9.5" r="6.5" fill="#a24be0"/><circle cx="16.5" cy="16" r="5.5" fill="#c98af5"/><circle cx="7" cy="7.5" r="1.8" fill="#fff" opacity=".7"/>',
  sleep: '<circle cx="9.5" cy="14" r="8" fill="#f4502f"/><path d="M5.5 13.5q1.5 1.8 3 0M10.5 13.5q1.5 1.8 3 0" fill="none" stroke="#5a1408" stroke-width="1.5" stroke-linecap="round"/><path d="M15.5 2.5h5.5l-5.5 6h5.5" fill="none" stroke="#6a4a90" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>',
  net: '<path d="M1.5 21c0-4 3-6 5.5-4.5C8 13 16 13 17 16.5c2.5-1.5 5.5.5 5.5 4.5z" fill="#4c9b4a"/><path d="M12 12V3M8.5 6.5L12 3l3.5 3.5" fill="none" stroke="#1f7fd0" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>',
  guest: ''
};
const giftIcon = k => `<svg viewBox="0 0 24 24" aria-hidden="true">${GIFT[k]}</svg>`;
const giftsOf = R => Core.offer(R.seed, R.n, R.gifts || {}, R.g, Art.GARDENERS.map((_, i) => i).filter(gardenerOpen));
function giftRow(R) {
  const o = giftsOf(R);
  return `<p style="font-weight:700;margin-top:14px">Pick a gift for the road</p><div class="gifts">${o.ids.map(k => { const q = Core.GIFTS.find(q => q.id === k), G = Art.GARDENERS[o.guest], has = R.gifts?.[k]; return `<button data-gift="${k}">${k === 'guest' ? '<canvas></canvas>' : giftIcon(k)}<span><b>${k === 'guest' ? `${G.name} takes over` : q.name}</b>${k === 'guest' ? `${G.name} ${G.text}` : q.text}${has ? `<small>You have ${has}</small>` : ''}</span></button>`; }).join('')}</div>`;
}
function giftPick(id) {
  const R = store.run, o = giftsOf(R), face = $('dlg').querySelector('.gifts canvas'); if (face) { portrait(face, o.guest); idle = 0; if (gl) render3d(); }
  document.querySelectorAll('[data-gift]').forEach(b => b.onclick = () => {
    const k = b.dataset.gift; if (!R.owed) return; R.owed = false;
    if (k === 'drops') R.drops += 3; else if (k === 'guest') R.g = o.guest; else R.gifts = { ...R.gifts, [k]: (R.gifts?.[k] || 0) + 1 };
    keep(); Sound.pop(5); intro(id);
  });
}
function giftCard(id) { // back from a break, with the gift still to choose
  const R = store.run; game = new Game(levelOf(id), R.g, undefined, { ...R.gifts }); shown = 0; show(id);
  dialog(`<h2>Welcome back</h2><p>${R.n} ${R.n === 1 ? 'garden' : 'gardens'} cleared. You carry ${R.drops} drops.</p>${giftRow(R)}<div class="row"><button id="d-menu">Gardens</button></div>`, { 'd-menu': menu }); giftPick(id);
}
function carried(have) { // the gifts collected so far, as a row of small pictures
  const a = Core.GIFTS.filter(q => have?.[q.id]); return a.length ? `<div class="have" role="img" aria-label="Your gifts: ${a.map(q => q.name + (have[q.id] > 1 ? ' times ' + have[q.id] : '')).join(', ')}">${a.map(q => `<span>${giftIcon(q.id)}${have[q.id] > 1 ? '×' + have[q.id] : ''}</span>`).join('')}</div>` : '';
}
function wildResult() {
  const R = store.run, won = game.phase === 'won'; R.total += game.score;
  if (won) { R.n++; R.s = null; R.drops = Math.min(15, game.dropsLeft + 5); R.owed = true; store.resume = { id: 'w' + R.n, fresh: true }; keep(); dialog(`${CROWN}<h2>${game.full ? 'Every last bud!' : 'Onwards!'}</h2><p class="big">${fmt(R.total)}</p><p>${R.n} ${R.n === 1 ? 'garden' : 'gardens'} cleared. You carry ${R.drops} drops.</p>${giftRow(R)}`, {}); crown('glad'); giftPick('w' + R.n); return; }
  Sound.chime(false); const o = store.wild || { score: 0, n: 0 }, best = R.total > o.score; store.wild = { score: Math.max(o.score, R.total), n: Math.max(o.n, R.n) }; store.run = store.resume = null; keep();
  dialog(`${CROWN}<h2>${best && o.score ? 'Your best run yet' : 'The run ends here'}</h2><p class="big">${fmt(R.total)}</p><p>${R.n} ${R.n === 1 ? 'garden' : 'gardens'} cleared</p>${carried(R.gifts)}<div class="row"><button id="d-menu">Gardens</button><button id="d-go" class="go">New run</button></div>`, { 'd-menu': menu, 'd-go': () => { store.run = { seed: (Math.random() * 1e8) | 0, n: 0, total: 0, drops: 10, g: R.g }; intro('w0'); } }); crown(best ? 'glad' : 'low');
}
function trialIntro(id, l) {
  const t = l.trial, q = Art.GARDENERS[t.g];
  dialog(`<h2>${t.name}</h2><p class="big" style="font-size:25px;text-wrap:balance">${t.text}</p><ul><li><canvas id="d-face" style="width:64px;height:64px;flex:none"></canvas><span>${q.name} ${q.text}. You have ${t.drops} drops.${t.noSnail ? ' The snail has the day off.' : ''}</span></li></ul><div class="row"><button id="d-back">Gardens</button><button id="d-go" class="go">Start</button></div>`, { 'd-back': menu, 'd-go': begin }); portrait($('d-face'), t.g);
}
function opened() { // anything the new flowers unlocked
  const n = flowers(), b = game.before ?? n, a = [...Art.DROPS.filter(q => q.at > b && q.at <= n).map(q => `the ${q.name} drop`), ...Core.TRIALS.filter((_, k) => needs(k) > b && needs(k) <= n).map(t => `the ${t.name} trial`)];
  return a.length ? `<p style="font-weight:700">You opened ${a.length > 1 ? a.slice(0, -1).join(', ') + ' and ' + a.at(-1) : a[0]}.</p>` : '';
}
function trialResult() {
  const t = game.trial, k = +levelId.slice(1), won = game.phase === 'won', T = game.tally, next = k + 1 < Core.TRIALS.length && (store.all || flowers() >= needs(k + 1) || store.best['t' + (k + 1)]);
  if (!won) Sound.chime(false); const got = t.goal === 'clear' ? (won ? '' : `${game.coralLeft} coral ${game.coralLeft === 1 ? 'bud' : 'buds'} still asleep`) : `${t.goal === 'catch' ? 'Caught' : 'Best drop'}: ${fmt(T[t.goal])} of ${fmt(t.n)}`;
  dialog(`${CROWN}<h2>${won ? 'Trial passed!' : 'Not this time'}</h2><p style="margin-top:12px">${t.text}</p><p class="big" style="font-size:25px">${won && t.goal === 'clear' ? fmt(game.score) : got}</p>${won && !game.repeat ? '<p>A new flower for your garden.</p>' : ''}${won ? opened() : ''}<div class="row"><button id="d-menu">Gardens</button>${won && next ? '<button id="d-re">Again</button><button id="d-go" class="go">Next trial</button>' : `<button id="d-go" class="go">${won ? 'Again' : 'Try again'}</button>`}</div>`, { 'd-menu': menu, 'd-go': () => intro(won && next ? 't' + (k + 1) : levelId), ...(won && next ? { 'd-re': () => intro(levelId) } : {}) }); crown(won ? 'glad' : 'low');
}
function pause() {
  if (editing || screen !== 'game' || !$('veil').hidden || game.phase === 'won' || game.phase === 'lost') return;
  dialog(`<h2>Paused</h2><div class="row"><button id="d-sfx"></button><button id="d-mus"></button></div><div class="row"><button id="d-menu">Gardens</button><button id="d-re">Restart</button></div><div class="row"><button id="d-go" class="go">Keep playing</button></div>`,
    { 'd-sfx': () => { flip('sfx'); names(); }, 'd-mus': () => { flip('music'); names(); }, 'd-menu': menu, 'd-re': () => { store.resume = null; keep(); if (game.level.wild) { menu(); wildIntro(); } else intro(levelId); }, 'd-go': () => { Sound.init(); begin(); } });
  if (game.level.wild) $('d-re').textContent = 'New run';
  const names = () => { $('d-sfx').textContent = 'Sound ' + (store.sfx ? 'on' : 'off'); $('d-mus').textContent = 'Music ' + (store.music ? 'on' : 'off'); }; names();
}
const ADVICE = ['Aim at the lowest coral buds first. The drop clears others on its way down.', 'Bounce off a side wall to reach buds tucked behind others.', 'Wait for the snail to come your way before you let go.', 'Save the green star buds for a crowded spot.', 'The score multiplier climbs as coral buds wake, so big shots late on pay best.', 'A different gardener can turn a tricky garden around.'];
const CROWN = '<canvas class="crown" aria-hidden="true"></canvas>'; // the gardener looks over the top of the card
function crown(mood) { const q = $('dlg').querySelector('.crown'); if (!q) return; $('dlg').classList.add('tall'); q.classList.add(mood); portrait(q, game.gardener, mood); idle = 0; if (gl) render3d(); /* the portrait used the main canvas, so repaint it at once */ }
function result() {
  if (game.level.duel) return duelResult();
  if (game.level.dare) return dareResult();
  if (game.boss) return finaleResult();
  if (game.trial) return trialResult();
  if (game.level.wild) return wildResult();
  const l = game.level, daily = !!l.daily || !!l.mine;
  if (game.phase === 'won') {
    const s = game.stars, last = levelId === LEVELS.length - 1, fin = !daily && levelId % 3 === 2; // the third level leads to the finale
    dialog(`${CROWN}<h2>${game.full ? 'Every last bud!' : last ? 'The whole garden is awake' : 'Full bloom!'}</h2><p class="big">${fmt(game.score)}</p><p>${game.record ? 'Your new best. ' : ''}${game.dropsLeft} ${game.dropsLeft === 1 ? 'drop' : 'drops'} left${game.full ? ', plus 50,000 for a clean sweep' : ''}</p>${opened()}<ul><li>${star(s & 1)}All coral buds bloomed</li><li>${star(s & 2)}3 drops to spare</li><li>${star(s & 4)}Score ${fmt(l.points)}</li></ul>${l.daily ? '<div class="row"><button id="d-send">Challenge a friend</button></div>' : ''}<div class="row"><button id="d-menu">Gardens</button><button id="d-re">Again</button>${daily ? '' : `<button id="d-go" class="go">${fin ? 'To the finale' : 'Next garden'}</button>`}</div>`,
      { 'd-menu': menu, 'd-re': () => intro(levelId), ...(l.daily ? { 'd-send': dareSend } : {}), ...(daily ? {} : { 'd-go': () => intro(fin ? 'f' + (levelId - 2) / 3 : levelId + 1) }) });
    crown('glad'); $('dlg').classList.add('win'); countUp($('dlg').querySelector('.big'), game.score); if (!calm) [1, 2, 4].forEach((b, i) => s & b && setTimeout(() => doneShown && Sound.pop(i * 2 + 1), 520 + i * 260));
  } else {
    const n = game.coralLeft; Sound.chime(false);
    dialog(`${CROWN}<h2>${n <= 3 ? 'So close!' : 'Out of drops'}</h2><p>${n} coral ${n === 1 ? 'bud' : 'buds'} still asleep</p><p class="big">${fmt(game.score)}</p><p class="adv">${ADVICE[(store.adv = (store.adv || 0) + 1) % ADVICE.length]}</p><div class="row"><button id="d-menu">Gardens</button><button id="d-go" class="go">Try again</button></div>`, { 'd-menu': menu, 'd-go': () => intro(levelId) }); crown('low');
  }
}

// ---------- my garden: the player's own ----------
let editing = null; // { slot, m, undo, tool, mirror, last, turnTo, was }
const TOOLS = [['b', 'Bud'], ['l', 'Petal'], ['c', 'Mushroom'], ['p', 'Crystal'], ['h', 'Burrows'], ['t', 'Tumbler'], ['k', 'Cloud'], ['s', 'String'], ['x', 'Rub out']];
const ICON = { s: '<path d="M12 2v20" stroke="#c8485a" stroke-width="1.8"/><circle cx="12" cy="3.4" r="3" fill="#d08af0"/><g fill="#3f93dc"><circle cx="12" cy="10" r="3"/><circle cx="12" cy="16" r="3"/><circle cx="12" cy="21.4" r="2.6"/></g>', b: '<circle cx="12" cy="12" r="7" fill="#3f93dc"/>', l: '<ellipse cx="12" cy="12" rx="10" ry="5" fill="#3f93dc" transform="rotate(-24 12 12)"/>', c: '<circle cx="12" cy="12" r="9" fill="#fff" stroke="#b79ac8" stroke-width="1.5"/><g fill="#8a3fc0"><circle cx="12" cy="12" r="2.6"/><circle cx="7" cy="9" r="1.6"/><circle cx="17" cy="9" r="1.6"/><circle cx="8" cy="16.5" r="1.6"/><circle cx="16" cy="16.5" r="1.6"/></g>', t: '<g fill="none" stroke="#b8782c" stroke-width="1.8"><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(40 12 12)"/><ellipse cx="12" cy="12" rx="9" ry="4" transform="rotate(-35 12 12)"/><ellipse cx="12" cy="12" rx="4" ry="9"/></g>', k: '<path d="M6 18a4.5 4.5 0 01.5-9 6 6 0 0111-1 5 5 0 01.5 10z" fill="#c8d4ff" stroke="#7c8cd0" stroke-width="1.4"/>', p: '<path d="M12 2l7 10-7 10-7-10z" fill="#a060e0"/><path d="M12 2l3 10-3 10-3-10z" fill="#e0a0ff"/>', h: '<circle cx="12" cy="12" r="7" fill="#2a2a78" stroke="#8fc4ff" stroke-width="4"/>', x: '<path d="M4 15l8-9 8 7-6 7H8z" fill="#ff9aa8"/><path d="M4 15l4-4.5 8 7L14 20H8z" fill="#fff"/>' };
function stopEdit() { editing = null; $('edit').hidden = true; }
// Slides the board up when the tools would cover its lower rows.
function seat() { if (!editing) return; const r = $('edit').getBoundingClientRect(), over = r.left < ox + 400 * S && r.right > ox ? (oy + (Mine.LOW + 14) * S - r.top) / S : 0; cam = { x: 200, y: 350 + Math.max(0, Math.min(112, over)), z: 1 }; }
function board() { game = new Game(Mine.level(Mine.encode(editing.m)), 0, 1); game.pegs.forEach(p => p.kind = 'sky'); const n = Mine.buds(editing.m); $('e-n').textContent = n < Mine.LEAST ? `${n} of ${Mine.LEAST} buds` : `${n} buds, ${game.coralTotal} coral`; $('e-undo').disabled = !editing.undo.length; }
function edit(slot) {
  const m = Mine.decode(store.mine?.[slot]) || { w: slot * 3 % 10, items: [] }; levelId = 'm' + slot; game = new Game(Mine.level(Mine.encode(m)), 0, 1); show(levelId); $('veil').hidden = true; $('pause').hidden = true; paused = true;
  editing = { slot, m, undo: [], tool: 'b', mirror: true, last: null, was: Mine.encode(m) }; $('edit').hidden = false; tools(); board(); seat(); if (!m.items.length) hint('Tap to plant a bud, or draw a line of them.', 5);
}
function tools() {
  $('e-tools').innerHTML = TOOLS.map(([k, n]) => `<button data-e="${k}" aria-pressed="${editing.tool === k}"><svg viewBox="0 0 24 24" width="26" height="26" aria-hidden="true">${ICON[k]}</svg>${n}</button>`).join('');
  $('e-tools').querySelectorAll('button').forEach(q => q.onclick = () => { editing.tool = q.dataset.e; tools(); Sound.tap(500); if (editing.tool === 'l') hint('Draw to lay petals along a line. Tap one to turn it.', 3.5); if (editing.tool === 't') hint('It rolls to and fro along the dotted line.', 3.5); if (editing.tool === 'k') hint('It carries the drop along until you tap.', 3.5); if (editing.tool === 's') hint('Five buds on a string that swings.', 3.5); if (editing.tool === 'h') hint('A drop that falls in one burrow comes out of the other.', 3.5); });
  $('e-mir').setAttribute('aria-pressed', editing.mirror);
}
const put = q => { const n = Mine.add(editing.m, q, editing.mirror); if (!n) return false; editing.m = n; board(); Sound.pop(Mine.buds(n) % 8); return true; };
function touch(p) {
  const E = editing; hint(''); E.from = E.m; E.last = p; E.drew = false; if (p.y < Mine.TOP - 10 || p.y > Mine.LOW + 14) { E.last = null; return; }
  if (E.tool === 'x') return rub(p); if (E.tool === 'l') return; if (!put({ k: E.tool, x: p.x, y: p.y }) && E.tool !== 'b') { text(p.x, p.y - 20, E.m.items.filter(q => q.k === E.tool).length >= Mine.CAPS[E.tool] ? 'That is all of those' : 'No room there', 17, '#ffe0d0', 1); Sound.tap(200); }
}
function rub(p) { const n = Mine.erase(editing.m, p.x, p.y, editing.mirror); if (n) { editing.m = n; board(); Sound.tap(320); } }
function pull(p) {
  const E = editing; if (!E.last) return; if (E.tool === 'x') return rub(p); if (E.tool !== 'b' && E.tool !== 'l') return;
  const gap = E.tool === 'b' ? 25 : 27; for (let i = 0; i < 20; i++) { const dx = p.x - E.last.x, dy = p.y - E.last.y, d = Math.hypot(dx, dy); if (d < gap) return; const to = { x: E.last.x + dx / d * gap, y: E.last.y + dy / d * gap }; put(E.tool === 'b' ? { k: 'b', ...to } : { k: 'l', x: (E.last.x + to.x) / 2, y: (E.last.y + to.y) / 2, a: Math.atan2(dy, dx) }); E.last = to; E.drew = true; }
}
function lift() {
  const E = editing; if (E.last && E.tool === 'l' && !E.drew) { // a tap: turn the petal under the finger, or plant a level one
    const p = E.last, q = E.m.items.filter(e => e.k === 'l').sort((a, b) => Math.hypot(a.x - p.x, a.y - p.y) - Math.hypot(b.x - p.x, b.y - p.y))[0];
    if (q && Math.hypot(q.x - p.x, q.y - p.y) < 18) { const less = Mine.erase(E.m, q.x, q.y, E.mirror); for (let i = 1; less && i < 8; i++) { const n = Mine.add(less, { ...q, a: q.a + i * Math.PI / 8 }, E.mirror); if (n) { E.m = n; board(); Sound.tap(620); break; } } } else put({ k: 'l', x: p.x, y: p.y, a: 0 });
  }
  E.last = null; if (E.from && E.from !== E.m) { E.undo.push(E.from); if (E.undo.length > 60) E.undo.shift(); saveMine(); board(); } E.from = null;
}
function saveMine() { (store.mine ??= [])[editing.slot] = editing.m.items.length ? Mine.encode(editing.m) : ''; if (store.resume?.id === levelId) store.resume = null; if (store.best[levelId]) delete store.best[levelId]; keep(); }
function change(m) { editing.undo.push(editing.m); editing.m = m; saveMine(); board(); }
function drawEdit() {
  c.save(); c.translate(0, 350 - cam.y); c.strokeStyle = 'rgba(255,255,255,.5)'; c.lineWidth = 1.6; c.setLineDash([5, 7]); if (editing.mirror) { c.beginPath(); c.moveTo(200, Mine.TOP - 8); c.lineTo(200, Mine.LOW + 6); c.stroke(); }
  c.strokeStyle = 'rgba(255,255,255,.32)'; c.beginPath(); c.roundRect(5, Mine.TOP - 12, 390, Mine.LOW - Mine.TOP + 24, 16); c.stroke(); c.restore();
  c.save(); c.translate(0, 350 - cam.y); c.strokeStyle = 'rgba(255,255,255,.8)'; c.lineWidth = 2.4; c.lineCap = 'round'; c.setLineDash([1, 8]); for (const q of editing.m.items) { const a = Mine.reach(q); if (a) { c.beginPath(); c.moveTo(q.x - a, q.y + 24); c.lineTo(q.x + a, q.y + 24); c.stroke(); } } c.restore();
  label('Your garden', 14, 34, 24, '#fff4df'); label($('e-n').textContent, 14, 56, 15, '#fff', 'left', 700);
}
$('e-mir').onclick = () => { editing.mirror = !editing.mirror; tools(); Sound.tap(500); };
$('e-undo').onclick = () => { const m = editing.undo.pop(); if (!m) return; const w = m.w !== editing.m.w; editing.m = m; saveMine(); board(); if (w) backdrop(m.w); Sound.tap(420); };
$('e-scene').onclick = () => { change({ ...editing.m, w: (editing.m.w + 1) % Art.WORLDS.length }); wipe(); backdrop(editing.m.w); Sound.world(editing.m.w); };
$('e-done').onclick = () => { Sound.init(); if (Mine.buds(editing.m) >= Mine.LEAST) intro(levelId); else if (!editing.m.items.length) menu(); else dialog(`<h2>A few more buds</h2><p>A garden needs at least ${Mine.LEAST} to play. It is saved, so you can finish it later.</p><div class="row"><button id="d-menu">Gardens</button><button id="d-go" class="go">Keep planting</button></div>`, { 'd-menu': menu, 'd-go': () => { $('veil').hidden = true; } }); };
function mineIntro(id, l, g) {
  const slot = +id.slice(1);
  dialog(`<h2>${l.name}</h2><p>${game.coralTotal} coral buds among ${game.pegs.length}. They hide somewhere new each time.</p>${PICK()}<div class="row three"><button id="d-edit">Change it</button><button id="d-code">Share</button><button id="d-rid">Remove</button></div><div class="row"><button id="d-back">Gardens</button><button id="d-go" class="go">Start</button></div>`, { 'd-back': menu, 'd-go': begin, 'd-edit': () => edit(slot), 'd-code': () => code(slot), 'd-rid': () => dialog(`<h2>Remove this garden?</h2><p>It cannot be brought back unless you kept its code.</p><div class="row"><button id="d-yes">Remove</button><button id="d-go" class="go">Keep it</button></div>`, { 'd-go': () => intro(id), 'd-yes': () => { store.mine[slot] = ''; delete store.best[id]; if (store.resume?.id === id) store.resume = null; keep(); menu(); $('mine').scrollIntoView(); } }) });
  picker(g, i => { g = i; (store.pick ??= {})[id] = g; keep(); game.gardener = g; });
}
async function copy(s) { $('d-text').select(); let ok = false; try { await navigator.clipboard.writeText(s); ok = true; } catch { try { ok = document.execCommand('copy'); } catch {} } if ($('d-say')) $('d-say').textContent = ok ? 'Copied.' : 'Press and hold the code to copy it.'; }
// One code carries the flowers, scores and field notes to another phone, PC or browser.
function moveOut() {
  const s = Carry.pack(store), shut = () => { $('veil').hidden = true; };
  dialog(`<h2>Move your progress</h2><p>This code holds your flowers, scores and field notes. Enter it in Bloomfall on another phone, PC or browser.</p><textarea id="d-text" rows="5" spellcheck="false" aria-label="Progress code" readonly></textarea><p id="d-say" role="status"></p><div class="row"><button id="d-in">I have a code</button></div><div class="row"><button id="d-back">Back</button><button id="d-go" class="go">Copy</button></div>`, { 'd-back': shut, 'd-in': moveIn, 'd-go': () => copy(s) }); $('d-text').value = s;
}
function moveIn() {
  dialog(`<h2>Bring your progress here</h2><p>Paste the code from your other device. What you have here stays, and the better score always counts.</p><textarea id="d-text" rows="5" spellcheck="false" autocapitalize="off" aria-label="Progress code"></textarea><p id="d-say" role="status"></p><div class="row"><button id="d-back">Back</button><button id="d-go" class="go">Bring it in</button></div>`, { 'd-back': moveOut, 'd-go': () => {
    const q = Carry.unpack($('d-text').value); if (!q) { $('d-say').textContent = 'That is not a progress code. Check that all of it was copied.'; return; }
    Carry.merge(store, q); keep(); menu(); const n = flowers(); dialog(`<h2>Welcome back</h2><p>You now have ${n} ${n === 1 ? 'flower' : 'flowers'} and ${Notes.count(store.notes)} field notes here.</p><div class="row"><button id="d-go" class="go">Gardens</button></div>`, { 'd-go': menu }); } }); $('d-text').focus();
}
// Two players on one screen: the same garden for each, a drop at a time. `duel.other` is the garden of whoever is waiting.
let duel = null;
const over = g => g.phase === 'won' || g.phase === 'lost', drop = () => { if (!(doneAt && game.phase === 'aim')) game.fire(angle); }; // not while the other player's garden is on its way
function duelIntro(id, l, g) {
  duel = { who: 0, other: new Game(l, g, game.seed) };
  dialog(`<h2>Two players</h2><p>Take turns in ${l.name}, a drop at a time, and pass the game on. You both get the same buds and ${game.drops} drops. The higher score wins.</p>${PICK()}<div class="row"><button id="d-back">Gardens</button><button id="d-go" class="go">Start</button></div>`, { 'd-back': menu, 'd-go': () => { begin(); turn(); } }); picker(g, i => { game.gardener = duel.other.gardener = i; });
}
const turn = () => { headline = { s: `Player ${duel.who + 1}`, y: 300, t: 0, life: 1.5, size: 44 }; };
function duelResult() {
  if (!over(duel.other)) { const g = duel.other; duel.other = game; duel.who = 1 - duel.who; game = g; shown = g.score; show(levelId); begin(); return turn(); }
  const [a, b] = duel.who ? [duel.other.score, game.score] : [game.score, duel.other.score];
  dialog(`${CROWN}<h2>${a === b ? 'A perfect tie!' : `Player ${a > b ? 1 : 2} wins!`}</h2><p class="big">${fmt(Math.max(a, b))}</p><p>Player 1: ${fmt(a)}. Player 2: ${fmt(b)}.</p><div class="row"><button id="d-menu">Gardens</button><button id="d-go" class="go">Play again</button></div>`, { 'd-menu': menu, 'd-go': () => intro(levelId) }); crown('glad');
}
// A challenge: the daily garden with a friend's score to beat. Its id is the code itself.
const theDay = d => new Date(Math.floor(d / 10000), Math.floor(d / 100) % 100 - 1, d % 100).toLocaleDateString('en-US', { day: 'numeric', month: 'long' });
function dareSend() {
  const l = game.level, s = Core.dareCode(l.daily, game.score);
  dialog(`<h2>Challenge a friend</h2><p>Send this code to a friend. They play the garden of ${theDay(l.daily)} and try to beat your ${fmt(game.score)}. They can enter it under Today.</p><textarea id="d-text" rows="1" spellcheck="false" aria-label="Challenge code" readonly></textarea><p id="d-say" role="status"></p><div class="row"><button id="d-back">Back</button><button id="d-go" class="go">Copy</button></div>`, { 'd-back': result, 'd-go': () => copy(s) }); $('d-text').value = s;
}
function dareEntry(id) {
  dialog(`<h2>A friend's challenge</h2><p>Paste the code a friend sent you to play the same garden and beat their score.</p><textarea id="d-text" rows="1" spellcheck="false" autocapitalize="off" aria-label="Challenge code"></textarea><p id="d-say" role="status"></p><div class="row"><button id="d-back">Back</button><button id="d-go" class="go">Take it on</button></div>`, { 'd-back': () => intro(id), 'd-go': () => { const q = Core.readDare($('d-text').value); if (q) intro(q.code); else $('d-say').textContent = 'That is not a challenge code. Check that all of it was copied.'; } }); $('d-text').focus();
}
function dareIntro(id, l, g) {
  dialog(`<h2>A friend's challenge</h2><p>The garden of ${theDay(l.daily)}, with ${game.coralTotal} coral buds. The score to beat:</p><p class="big">${fmt(l.dare.score)}</p>${PICK()}<div class="row"><button id="d-back">Gardens</button><button id="d-go" class="go">Start</button></div>`, { 'd-back': menu, 'd-go': begin }); picker(g, i => { game.gardener = i; });
}
function dareResult() {
  const q = game.level.dare, won = game.phase === 'won', by = game.score - q.score, over = by > 0; if (!over) Sound.chime(false);
  dialog(`${CROWN}<h2>${over ? 'You beat them!' : by === 0 ? 'A perfect tie!' : 'Not this time'}</h2><p class="big">${fmt(game.score)}</p><p>${by === 0 ? 'The very same score as your friend.' : `${fmt(Math.abs(by))} ${over ? 'more than' : 'short of'} your friend's ${fmt(q.score)}.`}</p>${won ? '<div class="row"><button id="d-send">Send your score back</button></div>' : ''}<div class="row"><button id="d-menu">Gardens</button><button id="d-go" class="go">${over ? 'Again' : 'Try again'}</button></div>`, { 'd-menu': menu, 'd-go': () => intro(levelId), ...(won ? { 'd-send': dareSend } : {}) }); crown(by < 0 ? 'low' : 'glad');
}
function code(slot, blank) { // swap gardens with a friend as a line of text
  const own = store.mine?.[slot] || '', back = () => blank ? menu() : intro('m' + slot);
  dialog(`<h2>${blank ? 'Plant from a code' : 'Share this garden'}</h2><p>${blank ? 'Paste the code of a garden someone made.' : 'Send this code to a friend. They can paste it under My gardens.'}</p><textarea id="d-text" rows="7" spellcheck="false" autocapitalize="off" aria-label="Garden code"${blank ? '' : ' readonly'}></textarea><p id="d-say" role="status"></p><div class="row"><button id="d-back">Back</button><button id="d-go" class="go">${blank ? 'Plant it' : 'Copy'}</button></div>`, { 'd-back': back, 'd-go': async () => {
    const t = $('d-text'); if (blank) { const m = Mine.decode(t.value); if (!m || Mine.buds(m) < Mine.LEAST || new Game(Mine.level(Mine.encode(m)), 0, 1).dropped) { $('d-say').textContent = 'That is not a garden code. Check that all of it was copied.'; return; } (store.mine ??= [])[slot] = Mine.encode(m); keep(); return intro('m' + slot); }
    copy(own); } });
  $('d-text').value = blank ? '' : own; if (blank) $('d-text').focus();
}
function patches() { // the shelf on the title page
  const all = Array.from({ length: SLOTS }, (_, i) => store.mine?.[i] || ''), first = all.indexOf('');
  $('mine').querySelector('.lv').innerHTML = all.map((s, i) => { const m = s && Mine.decode(s); return m ? `<button data-m="${i}"><canvas class="map" aria-hidden="true"></canvas><span>${NAMES[i]}<small>${store.best['m' + i] ? fmt(store.best['m' + i].score) : Mine.buds(m) < Mine.LEAST ? 'Not finished' : 'Ready'}</small></span></button>` : i === first ? `<button data-m="${i}" class="new"><b aria-hidden="true">+</b><span>New garden<small>Plant it yourself</small></span></button>` : ''; }).join('') + (first === 0 && !all.some(Boolean) ? '<button id="m-ex"><canvas class="map" aria-hidden="true"></canvas><span>Heart<small>An example to change</small></span></button>' : '');
  if ($('m-ex')) { const m = plan(0, false, Mine.level(Mine.HEART), 'mheart'), e = $('m-ex').querySelector('.map'); e.width = m.width; e.height = m.height; e.getContext('2d').drawImage(m, 0, 0); $('m-ex').onclick = () => { Sound.init(); (store.mine ??= [])[0] = Mine.HEART; keep(); intro('m0'); }; }
  $('mine').querySelectorAll('[data-m]').forEach(q => { const i = +q.dataset.m, s = all[i]; if (s) { const l = Mine.level(s), m = plan(0, false, l, 'm' + s), e = q.querySelector('.map'); e.width = m.width; e.height = m.height; e.getContext('2d').drawImage(m, 0, 0); } q.onclick = () => { Sound.init(); s && Mine.buds(Mine.decode(s)) >= Mine.LEAST ? intro('m' + i) : edit(i); }; });
  $('m-code').hidden = first < 0; $('m-code').onclick = () => { Sound.init(); code(first, true); };
}

// ---------- title picture ----------
{ const t = document.querySelector('h1'), w = t.textContent; t.setAttribute('aria-label', w); const at = i => `style="animation-delay:${.1 + i * .05}s,${.8 + i * .22}s"`; t.innerHTML = ['back', 'front'].map(k => `<b class="${k}" aria-hidden="true">${[...w].map((ch, i) => `<span ${at(i)}>${ch}</span>`).join('')}</b>`).join(''); }
const hc = $('hero'), h2 = hc.getContext('2d'); let hw = 0, hh = 0;
function hero() { hw = hc.clientWidth; hh = hc.clientHeight; hc.width = hw * dpr; hc.height = hh * dpr; }
function drawHero(t) {
  if (!hw) return; if (calm) t = 1; const x = h2, k = Math.min(hw / 356, hh / 250);
  x.setTransform(dpr, 0, 0, dpr, 0, 0); x.clearRect(0, 0, hw, hh); x.translate(hw / 2, hh - 14 * k); x.scale(k, k);
  const K = Art.KIND, sway = Math.sin(t * 1.3) * .05;
  x.fillStyle = 'rgba(5,45,50,.55)'; Art.el(x, 0, 2, 158, 13); x.fill();
  for (const [bx, by, r, kind, n, s] of [[-128, -96, 25, 'sky', 5, 1], [128, -118, 28, 'bonus', 8, -1]]) { x.strokeStyle = '#4c9b4a'; x.lineWidth = 6; x.lineCap = 'round'; const qx = bx + sway * 60; x.beginPath(); x.moveTo(bx * .92, 0); x.quadraticCurveTo(bx * 1.08, by * .5, qx, by); x.stroke(); Art.bigLeaf(x, bx * .96, -26, s > 0 ? -2.5 : -.6, 46, 13, '#3f8a45', 'rgba(255,255,255,.2)'); Art.bigLeaf(x, bx * .98, -44, s > 0 ? -.7 : -2.4, 38, 11, '#5cae55', 'rgba(255,255,255,.2)'); Art.flower(x, qx, by, r * 1.35, n, K[kind], t * .1); }
  x.save(); x.translate(-10, 0); x.scale(2.15, 2.15);
  for (const [a, l, kind, n, r] of [[-.42, 40, 'power', 6, 13], [.42, 38, 'sky', 5, 13], [0, 54, 'coral', 7, 21]]) { x.save(); x.translate(0, -28); x.rotate(a + sway); x.strokeStyle = '#4c9b4a'; x.lineWidth = 3.4; x.beginPath(); x.moveTo(0, 0); x.lineTo(0, -l); x.stroke(); Art.bigLeaf(x, 0, -8, -1 + a, 20, 6, '#5cae55', 'rgba(255,255,255,.2)'); x.translate(0, -l); Art.flower(x, 0, 0, r, n, K[kind], sway * 2); x.restore(); }
  Art.snail(x, calm ? 0 : t * .4, 1, .6); x.restore();
  x.save(); x.translate(82 + Math.sin(t * .9) * 12, -172 + Math.cos(t * 1.4) * 7); x.scale(1.25, 1.25); Art.gardener(x, 0, t); x.restore();
  for (let i = 0; i < 4; i++) { const u = (t * .35 + i * .27) % 1, dx = [-78, 52, -150, 150][i]; x.globalAlpha = Math.min(1, (1 - u) * 5); Art.drop(x, dx, -230 + u * u * 215, 6, 0); } x.globalAlpha = 1;
}

// ---------- input ----------
const point = e => ({ x: (e.clientX - ox) / S, y: (e.clientY - oy) / S + (editing ? cam.y - 350 : 0) });
// Hold the finger still for a moment and aiming turns fine: small moves then turn the flower a quarter as much, until it travels far.
let fine = null, still = null;
const aim = e => { const p = point(e); if (p.y <= ORIGIN.y + 6) return;
  if (fine) { if (Math.hypot(p.x - fine.x, p.y - fine.y) < 85) { angle = Math.max(-1.5, Math.min(1.5, fine.a + (p.x - fine.x) * .0016)); return; } fine = null; still = null; }
  if (!still || Math.hypot(p.x - still.x, p.y - still.y) > 5) still = { x: p.x, y: p.y, at: clock }; angle = Core.aimAt(p.x, p.y); };
const steady = () => { if (aiming && still && !fine && clock - still.at > .45) { fine = { x: still.x, y: still.y, a: angle }; buzz(12); Sound.tap(500); if (!(store.tips?.fine > 1)) { (store.tips ??= {}).fine = (store.tips.fine || 0) + 1; keep(); hint('Fine aim: small moves now turn it gently', 2.6); } } };
cv.addEventListener('pointerdown', e => { Sound.init(); if (editing && e.button < 1) { try { cv.setPointerCapture(e.pointerId); } catch {} return touch(point(e)); } if (paused || !game || e.button > 0) return; try { cv.setPointerCapture(e.pointerId); } catch {} if (game.phase === 'aim') { aiming = true; fine = still = null; aim(e); } else if (game.phase === 'won' && rockets.length) { rockets = []; owed = 0; doneAt = clock; } else if (!game.letGo()) fast = true; });
cv.addEventListener('pointermove', e => { if (editing) return pull(point(e)); if (!paused && game?.phase === 'aim' && (aiming || e.pointerType === 'mouse')) aim(e); });
cv.addEventListener('pointerup', e => { if (editing) return lift(); fast = false; if (!aiming) return; aiming = false; if (!paused && point(e).y > ORIGIN.y + 6) { aim(e); fine = still = null; drop(); } });
cv.addEventListener('pointercancel', () => { if (editing) lift(); aiming = fast = false; });
cv.addEventListener('contextmenu', e => e.preventDefault());
addEventListener('keydown', e => {
  if (screen !== 'game') return; if (editing) { if (e.key === 'Escape') $('e-done').click(); else if ((e.ctrlKey || e.metaKey) && e.key === 'z') $('e-undo').click(); return; }
  if (e.key === 'Escape' || e.key === 'p' || e.key === 'P') { if ($('veil').hidden) pause(); else $('d-go')?.click(); e.preventDefault(); return; }
  if (!paused && !e.repeat && (e.key === ' ' || e.key === 'Enter') && game.letGo()) { e.preventDefault(); return; }
  if (paused || game.phase !== 'aim') return; const s = e.shiftKey ? .003 : .02;
  if (e.key === 'ArrowLeft') angle = Math.max(-1.5, angle - s); else if (e.key === 'ArrowRight') angle = Math.min(1.5, angle + s); else if ((e.key === ' ' || e.key === 'Enter') && !e.repeat) { Sound.init(); drop(); } else return; e.preventDefault();
});
$('pause').onclick = pause; $('m-sfx').onclick = () => flip('sfx'); $('m-move').onclick = () => { Sound.init(); moveOut(); }; $('m-mus').onclick = () => flip('music'); $('m-all').onclick = () => { store.all = !store.all; keep(); const y = $('menu').scrollTop; menu(); $('menu').scrollTop = y; }; $('m-mark').onclick = () => { store.marks = !store.marks; keep(); toggles(); }; $('m-det').onclick = () => { store.light = !store.light; keep(); detail(); toggles(); };
document.addEventListener('visibilitychange', () => { Sound.sleep(document.hidden); if (document.hidden) pause(); else setTimeout(revive, 300); });
addEventListener('pointermove', e => tilt = e.clientX / vw * 2 - 1);
addEventListener('resize', () => { resize(); seat(); backdrop(game ? game.level.world : glWorld); if (screen === 'menu') draw(); });

// ---------- start ----------
window.claude?.hot?.snapshot?.(() => ({ playing: screen === 'game', resume: store.resume }));
const start = d => { resize(); menu(); if (d?.playing && d.resume) resume(d.resume); requestAnimationFrame(frame); };
window.claude?.hot?.ready ? window.claude.hot.ready(start) : start(window.claude?.hot?.data ?? {});
window.bloomfall = { get game() { return game; }, set angle(a) { angle = a; }, get angle() { return angle; }, get gl() { return gl; }, set preset(f) { gl && (gl.render = f); }, get state() { return { screen, paused, cam, doneShown, sparks: sparks.length, petals: petals.length }; }, intro, begin, store, menu, edit, get editing() { return editing; }, tick: n => { for (let i = 0; i < n; i++) advance(1 / 60); draw(); } };
}
