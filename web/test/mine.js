// The garden format: round trips, refusals, mirroring, and a random garden that can be played to the end.
global.Core = require('../core.js'); const M = require('../mine.js'), ok = (n, v) => console.log(v ? 'ok  ' : 'FAIL', n);
let m = { w: 3, items: [] }; const r = Core.rng(5); let tries = 0, no = 0; while (M.buds(m) < 70 && tries++ < 900) { const n = M.add(m, { k: r() < .7 ? 'b' : 'l', x: 14 + r() * 372, y: 130 + r() * 470, a: r() * 3 }, true); if (n) m = n; else no++; }
for (const k of ['c', 'p', 'h']) { const n = M.add(m, { k, x: 90, y: { c: 200, p: 330, h: 470 }[k] }, true); if (n) m = n; }
for (const [k, x, y] of [['t', 100, 260], ['k', 200, 560]]) { const n = M.add(m, { k, x, y }, true); ok('add ' + k, !!n); if (n) m = n; }
const s = M.encode(m), back = M.decode(s); ok('round trip', M.encode(back) === s); ok('pieces ' + m.items.length + ', code ' + s.length, s.length === 2 + m.items.length * 6);
ok('refuses junk', [null, '', 'x', '1', '2' + s.slice(1), s.slice(0, -1), s + '<b>', '10b0000z', '10h5050' + '0'].slice(1).every(q => q === '1' ? !M.decode(q) : !M.decode(q)));
ok('too many mushrooms', !M.decode('10' + 'c5a5a0'.repeat(7))); const g = new Core.Game(M.level(s), 0, 9); ok('nothing dropped', g.dropped === 0); ok('burrows and all', g.holes.length === 2 && g.caps.filter(c => !c.m).length === 2 && g.caps.filter(c => c.m).length === 2 && g.clouds.length === 1 && g.prisms.length === 2);
const e = M.erase(m, 90, 470, false); ok('burrows go in pairs', e && !e.items.some(q => q.k === 'h'));
for (let i = 0; i < 400 && g.phase !== 'won' && g.phase !== 'lost'; i++) { g.fire((r() - .5) * 2.4); for (let k = 0; k < 240 * 60 && g.phase === 'fly'; k++) g.step(); g.events.length = 0; } ok('plays to the end: ' + g.phase + ' ' + g.score, g.phase !== 'aim' && g.phase !== 'fly');

{ let q = { w: 10, items: [] }; for (let i = 0; i < 30; i++) q = M.add(q, { k: 'b', x: 30 + i % 10 * 38, y: 200 + (i / 10 | 0) * 120 }, false) || q; const n0 = q.items.length; const a = M.add(q, { k: 's', x: 90, y: 150 }, true); ok('strings, mirrored', a && a.items.filter(e => e.k === 's').length === 2 && a.items.length < n0 + 2);
  ok('no string on a string', !M.add(a, { k: 's', x: 110, y: 160 }, false)); ok('no bud in the way', !M.add(a, { k: 'b', x: 70, y: 260 }, false)); ok('no mushroom in the way', !M.add(a, { k: 'c', x: 100, y: 250 }, false));
  ok('scenery a', M.decode(M.encode(a))?.w === 10); const c = M.erase(a, 90, 260, false); ok('rub out by any bud', c && c.items.filter(e => e.k === 's').length === 1);
  const g = new Core.Game(M.level(M.encode(a)), 0, 2); let least = 1e9; let far = 0; for (let t = 0; t < 1600; t++) { g.step(); for (const p of g.pegs) if (p.m) far = Math.max(far, Math.abs(p.x - p.x0)); for (const p of g.pegs) if (p.m) for (const o of g.pegs) if (!o.m) least = Math.min(least, Math.hypot(p.x - o.x, p.y - o.y)); } ok('swings clear of other buds, nearest ' + least.toFixed(0), least > 18 && far > 30); }
