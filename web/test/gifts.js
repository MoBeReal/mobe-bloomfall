// Gifts between endless gardens: the offer stays the same after a reload, each gift does what it says, and stills go to the folder given.
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright'), { spawn } = require('child_process'), out = process.argv[2] || '/tmp';
const Core = require('../core.js'), ok = (s, v) => console.log(v ? 'ok  ' : 'FAIL', s);
{ // rules
  const l = Core.wildLevel(5, 3), count = (gifts, k) => new Core.Game(l, 0, 9, gifts).pegs.filter(p => p.kind === k).length, game = gifts => new Core.Game(l, 0, 9, gifts);
  ok('green', count({ green: 2 }, 'power') === count({}, 'power') + 2); ok('purple', count({ purple: 1 }, 'bonus') === 2); ok('sleep', game({ sleep: 2 }).coralTotal === game().coralTotal - 4);
  ok('pot', game({ pot: 3 }).potHalf === 49); const g = game({ net: 1, pot: 1 }), h = Core.Game.load(l, JSON.parse(JSON.stringify(g.save()))); ok('saved', h.net === 1 && h.gifts.pot === 1);
  const falls = gifts => { let n = 0, lost = 0; for (let i = 0; i < 40; i++) { const q = game(gifts); q.fire((i / 20 - 1) * 1.3); let k = 0; while (q.phase === 'fly' && k++ < 9600) q.step(); n += q.events.some(e => e.type === 'net'); lost += q.events.some(e => e.type === 'catch'); } return [n, lost]; };
  const a = falls({}), b = falls({ net: 1 }), c = falls({ pot: 3 }); ok(`moss ${a} ${b}`, !a[0] && b[0] > 5); ok(`pot catches ${a[1]} then ${c[1]}`, c[1] > a[1]);
  const have = {}; let n = 0; for (; n < 60; n++) { const o = Core.offer(77, n, have, 0, [0, 1, 2]); if (!o.ids.length || new Set(o.ids).size !== o.ids.length || o.ids.some(k => (have[k] || 0) >= Core.GIFTS.find(q => q.id === k).max) || o.ids.includes('guest') && !o.guest) break; have[o.ids[0]] = (have[o.ids[0]] || 0) + 1; } ok('60 offers', n === 60);
}
(async () => {
  const srv = spawn('python3', ['-m', 'http.server', '8163'], { cwd: __dirname + '/..', stdio: 'ignore' }); await new Promise(r => setTimeout(r, 500));
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] }), p = await b.newPage({ viewport: { width: 390, height: 780 } }), errs = []; p.on('pageerror', e => errs.push(e.message));
  p.setDefaultTimeout(60000); await p.goto('http://localhost:8163/'); await p.waitForFunction(() => window.bloomfall?.gl); const T = () => p.evaluate(() => document.querySelector('#dlg').innerText.replace(/\n+/g, ' | '));
  await p.evaluate(() => { bloomfall.store.all = true; bloomfall.store.run = { seed: 4242, n: 0, total: 0, drops: 10, g: 0 }; bloomfall.intro('w0'); bloomfall.begin(); });
  const win = () => p.evaluate(() => { const B = bloomfall, g = B.game; g.pegs.filter(q => q.kind === 'coral').slice(1).forEach(q => q.lit = q.gone = true); let n = 0; while (!B.state.doneShown && n++ < 900) { if (g.phase === 'aim') { g.drops = Math.max(g.drops, 5); g.fire(Math.random() * 2 - 1); } B.tick(20); } });
  await win(); const first = await T(); console.log(first); await p.waitForTimeout(600); await p.screenshot({ path: out + '/gift1.jpg' });
  await p.reload(); await p.waitForFunction(() => window.bloomfall?.gl); await p.click('#play'); const again = await T(); console.log(again); ok('same gifts after a reload', first.split('road')[1].split(' | Gardens')[0].trim() === again.split('road')[1].split(' | Gardens')[0].trim());
  await p.waitForTimeout(600); await p.screenshot({ path: out + '/gift2.jpg' }); await p.click('[data-gift]'); console.log(await T(), await p.evaluate(() => JSON.stringify([bloomfall.store.run.gifts, bloomfall.store.run.drops, bloomfall.store.run.g])));
  await p.evaluate(() => { const R = bloomfall.store.run; R.gifts = { pot: 3, green: 2, glow: 1, gold: 2, purple: 1, sleep: 1, net: 1 }; bloomfall.intro('w1'); }); await p.waitForTimeout(600); await p.screenshot({ path: out + '/gift3.jpg' });
  await p.click('#d-go'); await p.waitForTimeout(1500); await p.screenshot({ path: out + '/gift4.jpg' });
  await win(); await p.waitForTimeout(600); await p.setViewportSize({ width: 360, height: 600 }); await p.waitForTimeout(600); await p.screenshot({ path: out + '/gift5.jpg' });
  console.log('errors', errs); await b.close(); srv.kill();
})();
