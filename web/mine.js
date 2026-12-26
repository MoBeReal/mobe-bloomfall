// Gardens the player makes. A garden is a short code: "1", the scenery (0-9, a), then six characters per piece:
// kind, x (two, base 36), y (two, base 36), turn (one, steps of 5 degrees). Anything that is not exactly that is refused.
const Mine = (() => {
  const TOP = 128, LOW = 604, STEP = Math.PI / 36, CAPS = { b: 110, l: 60, c: 6, p: 3, h: 4, t: 4, k: 2, s: 4 }, LEAST = 14;
  const two = n => Math.round(n).toString(36).padStart(2, '0');
  const turn = a => ((Math.round(a / STEP) % 36) + 36) % 36;
  const encode = m => '1' + m.w.toString(36) + m.items.map(q => q.k + two(q.x) + two(q.y) + turn(q.a || 0).toString(36)).join('');
  function decode(s) {
    s = String(s || '').replace(/\s+/g, '').toLowerCase(); if (s.length > 1200 || !/^1[0-9a](?:[blcphtks][0-9a-z]{5})*$/.test(s)) return null;
    const items = [], n = {}; for (let i = 2; i < s.length; i += 6) { const k = s[i], x = parseInt(s.slice(i + 1, i + 3), 36), y = parseInt(s.slice(i + 3, i + 5), 36), a = parseInt(s[i + 5], 36) * STEP; n[k] = (n[k] || 0) + 1; if (x < 14 || x > 386 || y < TOP || y > LOW || n[k] > CAPS[k]) return null; items.push({ k, x, y, a }); }
    return (n.h || 0) % 2 ? null : { w: parseInt(s[1], 36), items };
  }
  // Tumbleweeds and clouds go to and fro: how far, kept clear of the walls. Pieces on the right start the other way, so a mirrored pair moves as one.
  const roams = q => q.k === 't' || q.k === 'k', reach = q => roams(q) ? Math.max(0, Math.min(70, q.x - 30, 370 - q.x)) : 0, way = q => ({ k: 'slide', cx: 0, ax: reach(q) * (q.x > 200 ? -1 : 1), w: q.k === 't' ? .95 : .8 });
  const inWay = (q, e) => Math.abs(q.y - e.y) < (q.k === 'k' ? 32 : 38) && Math.abs(q.x - e.x) < reach(q) + 40;
  // A string hangs five buds from its hook and sways; all strings sway together. `swept` says whether a spot is within pad of where it swings.
  const DROP = 134, SWAY = .3, swept = (s, x, y, pad) => { const down = y - s.y; return down > -pad && down < DROP + pad && Math.abs(x - s.x) < SWAY * Math.max(0, down) + pad; };
  const touches = (s, e) => e.k === 's' ? Math.abs(s.x - e.x) < 46 && Math.abs(s.y - e.y) < DROP + 30 : e.k === 'b' || e.k === 'l' ? swept(s, e.x, e.y, e.k === 'b' ? 22 : 27) : [-1, -.5, 0, .5, 1].some(f => swept(s, e.x + f * reach(e), e.y, 38));
  const make = m => b => { let half = null; for (const q of m.items) { if (q.k === 'b') b.dot(q.x, q.y); else if (q.k === 'l') b.leaf(q.x, q.y, q.a, 12); else if (q.k === 'c') b.cap(q.x, q.y, 20); else if (q.k === 't') b.cap(q.x, q.y, 18, way(q)); else if (q.k === 'k') b.cloud(q.x, q.y, way(q)); else if (q.k === 'p') b.prism(q.x, q.y); else if (q.k === 's') { const sway = { k: 'swing', cx: q.x, cy: q.y, w: .95, amp: SWAY }; for (let i = 0; i < 5; i++) b.dot(q.x, q.y + 26 + i * 27, sway); } else if (half) { b.burrow(half.x, half.y, q.x, q.y); half = null; } else half = q; } };
  const buds = m => m.items.reduce((n, q) => n + (q.k === 's' ? 5 : q.k === 'b' || q.k === 'l' ? 1 : 0), 0);
  function level(code, name = 'My garden') { const m = decode(code) || { w: 0, items: [] }, n = buds(m); return { name, mine: true, own: code !== HEART, world: m.w, coral: Math.max(4, Math.min(24, Math.round(n * .3))), points: Math.max(20000, Math.round(n * 1500 / 5000) * 5000), make: make(m) }; }
  // Would these pieces fit? Every bud must survive the game's own overlap check, and the special pieces keep their distance.
  function fits(m) {
    const n = {}; for (const q of m.items) { n[q.k] = (n[q.k] || 0) + 1; if (n[q.k] > CAPS[q.k] || q.x < 14 || q.x > 386 || q.y < TOP || q.y > LOW || q.k === 's' && (q.x < 56 || q.x > 344 || q.y > LOW - DROP)) return false; }
    const hung = m.items.filter(q => q.k === 's'); if (hung.some((s, i) => m.items.some(e => e !== s && !(e.k === 's' && hung.indexOf(e) < i) && touches(s, e)))) return false;
    const big = m.items.filter(q => q.k !== 'b' && q.k !== 'l' && q.k !== 's'); for (let i = 0; i < big.length; i++) for (let j = 0; j < i; j++) if (Math.abs(big[i].y - big[j].y) < 50 && Math.abs(big[i].x - big[j].x) < 56 + reach(big[i]) + reach(big[j]) || Math.hypot(big[i].x - big[j].x, big[i].y - big[j].y) < 56) return false;
    if (big.some(q => roams(q) && m.items.some(e => (e.k === 'b' || e.k === 'l') && inWay(q, e)))) return false;
    return new Core.Game({ name: '', world: m.w, coral: 0, points: 0, make: make(m) }, 0, 1).dropped === 0;
  }
  const flip = q => ({ ...q, x: 400 - q.x, a: Math.PI - (q.a || 0) });
  // Adds a piece (and its mirror image). Returns the new list, or null when it does not fit.
  function add(m, q, mirror) {
    q = { ...q, x: Math.round(q.x), y: Math.round(q.y), a: turn(q.a || 0) * STEP }; if (q.k === 's') { q.x = Math.max(56, Math.min(344, q.x)); q.y = Math.min(LOW - DROP, q.y); } const mid = Math.abs(q.x - 200);
    if (mirror && mid < (q.k === 's' ? 24 : 13) && q.k !== 'h') { q.x = 200; if (q.k === 'l') q.a = turn(q.a) > 9 && turn(q.a) < 27 ? Math.PI / 2 : 0; }
    let set = [q]; if (q.k === 'h' ? true : mirror && q.x !== 200) { const f = flip(q); f.a = turn(f.a) * STEP; set.push(f); }
    let items = m.items; if (q.k !== 'b' && q.k !== 'l') items = items.filter(e => e.k !== 'b' && e.k !== 'l' || set.every(z => Math.hypot(z.x - e.x, z.y - e.y) > 42 && !(roams(z) && inWay(z, e)) && !(z.k === 's' && touches(z, e)))); // a big piece pushes buds aside
    const out = { w: m.w, items: [...items, ...set] }; return fits(out) ? out : null;
  }
  function erase(m, x, y, mirror) {
    const near = (px, py) => { let best = null, d = 22; for (const q of m.items) { const e = Math.hypot(q.x - px, q.k === 's' ? Math.max(0, q.y - py, py - q.y - DROP) : q.y - py) - (q.k === 'b' || q.k === 'l' ? 0 : 8); if (e < d) { d = e; best = q; } } return best; }, gone = new Set([near(x, y)]); if (mirror) gone.add(near(400 - x, y)); gone.delete(null);
    for (const q of [...gone]) if (q.k === 'h') { const h = m.items.filter(e => e.k === 'h'), i = h.indexOf(q); gone.add(h[i ^ 1]); } // burrows go in pairs
    return gone.size ? { w: m.w, items: m.items.filter(q => !gone.has(q)) } : null;
  }
  const HEART = '12b5k7v0b5k730b6f6g0b4p6g0b7a630b3u630b8a660b2u660b956q0b1z6q0b9o7m0b1g7m0b9o8n0b1g8n0b959o0b1z9o0b8aam0b2uam0b7abh0b3ubh0b6fca0b4pca0b5kcy0b5kdg0b6q7g0b4e7g0b7k7u0b3k7u0b7v8o0b398o0b7g9l0b3o9l0b6lae0b4jae0b5kb30b5kbj0p5k960b14eg0ba0eg0b20f00b94f00b2wfg0b88fg0b3sfs0b7cfs0l14g92la0g9yb0u4q0baa4q0b1o460b9g460'; // an example to play and change
  return { HEART, reach, encode, decode, level, add, erase, buds, turn, STEP, LEAST, TOP, LOW, CAPS };
})();
if (typeof module !== 'undefined') module.exports = Mine;
