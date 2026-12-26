// Writes a progress code with the browser version's code, for the test in src/carry.rs.
// node tools/carry.js web
const fs = require('fs'), path = require('path'), dir = path.resolve(process.argv[2]), load = (f, name) => new Function(fs.readFileSync(path.join(dir, f), 'utf8') + ';return ' + name)();
global.Core = require(path.join(dir, 'core.js')); global.Notes = load('notes.js', 'Notes'); global.Carry = load('carry.js', 'Carry');
const best = {}, r = Core.rng(5), notes = { buds: 740, long: 1, trio: 1, fly: 10, snail: 24, all: [0, 1, 2, 4, 9, 10], days: [20261224, 20261225, 20261226] };
for (let i = 0; i < 20; i++) best[i] = { score: Math.floor(r() * 400000), stars: 1 | Math.floor(r() * 8) };
for (const k of ['t0', 't3', 't23', 'f0', 'f10']) best[k] = { score: k === 't3' ? 0 : Math.floor(r() * 90000), stars: 1 };
const store = { best, notes, wild: { score: 812400, n: 7 } }, code = Carry.pack(store), back = {}; Carry.merge(back, Carry.unpack(code));
if (Carry.pack(back) !== code) throw Error('the code does not survive a round trip');
const ones = n => n.toString(2).replace(/0/g, '').length;
fs.writeFileSync('tests/carry.json', JSON.stringify({ code, best: back.best, notes: back.notes, flowers: Core.LEVELS.reduce((n, _, i) => n + ones(best[i]?.stars || 0), 0) + 3, done: Notes.count(notes) }, null, 1) + '\n'); console.log(code.length, 'letters');
