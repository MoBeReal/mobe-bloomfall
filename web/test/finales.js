// Every finale: the page wins it through the real rules, and stills go to the folder given. finales.js out [ids]
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright'), { spawn } = require('child_process'), out = process.argv[2] || '/tmp', ids = (process.argv[3] || '0,1,2,3,4,5,6,7,8,9,10').split(',');
(async () => {
  const port = 8170 + +ids[0], srv = spawn('python3', ['-m', 'http.server', String(port)], { cwd: __dirname + '/..', stdio: 'ignore' }); await new Promise(r => setTimeout(r, 500));
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] }), p = await b.newPage({ viewport: { width: 390, height: 700 } }), errs = []; p.on('pageerror', e => errs.push(e.message)); p.setDefaultTimeout(90000);
  await p.goto(`http://localhost:${port}/`); await p.waitForFunction(() => window.bloomfall?.gl); await p.evaluate(() => { bloomfall.store.all = true; bloomfall.menu(); }); const T = () => p.evaluate(() => document.querySelector('#dlg').innerText.replace(/\n+/g, ' | '));
  if (ids[0] === '0') { await p.evaluate(() => document.querySelector('.fin').scrollIntoView({ block: 'end' })); await p.waitForTimeout(900); await p.screenshot({ path: out + '/fmenu.jpg' }); }
  for (const id of ids) {
    await p.evaluate(id => { bloomfall.intro('f' + id); }, id); console.log(await T()); await p.click('#d-go'); await p.waitForTimeout(1400); await p.screenshot({ path: `${out}/f${id}.jpg` });
    const r = await p.evaluate(() => { const B = bloomfall, g = B.game, n = g.level.boss.n; g.tally.boss = n - 1; let k = 0, shots = 0; while (g.phase !== 'won' && k++ < 900) { if (g.phase === 'aim') { g.drops = 5; const q = g.bossAt; g.fire(Core.aimAt(q.x, q.y) + (Math.random() - .5) * .3); shots++; } B.tick(20); if (g.tally.boss === n) break; } B.tick(3); return [g.phase, g.tally.boss, shots]; });
    await p.screenshot({ path: `${out}/f${id}w.jpg` }); const end = await p.evaluate(() => { let k = 0; while (!bloomfall.state.doneShown && k++ < 900) bloomfall.tick(20); return bloomfall.game.phase; }); await p.waitForTimeout(500); console.log(id, r.join(), end, await T()); if (id === '0') await p.screenshot({ path: `${out}/f${id}r.jpg` });
  }
  console.log('errors', errs); await b.close(); srv.kill();
})();
