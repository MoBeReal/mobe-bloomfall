// Plays games with the browser version's rules and writes the results, for tests/browser.rs.
// node tools/replays.js web > tests/browser.json
require('./fdlibm.js');
const path = require('path'), dir = path.resolve(process.argv[2]);
global.Core = require(dir + '/core.js'); const Mine = require(dir + '/mine.js');
const games = [], play = (what, level, g, seed, gifts) => {
  const q = new Core.Game(level, g, seed, gifts), r = Core.rng(seed + 5), first = [q.pegs.length, q.dropped, q.coralTotal, q.pegs.map(p => p.kind[0]).join(''), q.pegs.reduce((n, p) => n + p.x * 3 + p.y + p.a, 0)], shots = [];
  while (q.phase === 'aim' && q.shots < 40) {
    const a = (r() * 2 - 1) * 1.35, tr = q.trace(a, 260, 70); q.fire(a); let n = 0;
    while (q.phase === 'fly' && n++ < 24000) { q.step(); if (n % 700 === 0) q.letGo(); }
    shots.push([q.score, q.drops, q.chain, q.t, tr.length, tr.hit ?? -1, tr.at(-1)[0]]); if (q.phase === 'fly') break;
  }
  games.push({ what, g, seed, gifts, first, shots, phase: q.phase, tally: q.tally });
};
for (let i = 0; i < Core.LEVELS.length; i++) for (let k = 0; k < 4; k++) play(['stock', i], Core.LEVELS[i], (i + k * 3) % 11, i * 71 + k);
for (let i = 0; i < Core.TRIALS.length; i++) play(['trial', i], Core.trialLevel(i), Core.TRIALS[i].g, i * 13 + 3);
for (let m = 1; m <= 12; m++) for (const d of [1, 6, 11, 17, 24, 25, 28]) play(['daily', 20260000 + m * 100 + d], Core.dailyLevel(20260000 + m * 100 + d), (m + d) % 11, m * d);
for (let s = 1; s < 5; s++) for (let n = 0; n < 12; n++) play(['wild', s * 7654321, n], Core.wildLevel(s * 7654321, n), (s + n) % 11, s * n + 1);
for (let i = 0; i < Core.FINALES.length; i++) for (let k = 0; k < 4; k++) play(['finale', i], Core.finaleLevel(i), Core.FINALES[i].g, i * 17 + k);
// runs with gifts, chosen from the same offers the player sees
for (let s = 1; s < 8; s++) for (let n = 0, have = {}; n < 9; n++) { const o = Core.offer(s * 7654321, n, have, s, [0, 2, 5, s, 10]); play(['wild', s * 7654321, n, o.ids, o.guest], Core.wildLevel(s * 7654321, n), (s + n) % 11, s * n + 1, { ...have }); const k = o.ids[(s + n) % o.ids.length]; have[k] = (have[k] || 0) + 1; }
play(['mine', Mine.HEART], Mine.level(Mine.HEART), 0, 9);
console.log('[\n' + games.map(g => JSON.stringify(g)).join(',\n') + '\n]');
