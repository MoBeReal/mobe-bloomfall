// Two players from the level card to the end card. duel.js out-folder
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright'), { spawn } = require('child_process'), out = process.argv[2] || '/tmp';
(async () => {
  const srv = spawn('python3', ['-m', 'http.server', '8192'], { cwd: __dirname + '/..', stdio: 'ignore' }); await new Promise(r => setTimeout(r, 500));
  const b = await chromium.launch(), p = await b.newPage({ viewport: { width: 390, height: 700 } }), errs = []; p.on('pageerror', e => errs.push(e.message)); p.setDefaultTimeout(20000);
  await p.goto('http://localhost:8192/'); await p.waitForFunction(() => window.bloomfall); await p.evaluate(() => { bloomfall.store.all = true; bloomfall.store.tips = { aim: 1 }; bloomfall.intro(1); });
  const T = () => p.evaluate(() => document.querySelector('#dlg').innerText.replace(/\n+/g, ' | ')); const was = await p.evaluate(() => JSON.stringify([bloomfall.store.best, bloomfall.store.resume, bloomfall.store.fails]));
  await p.click('#d-two'); console.log(await T()); await p.click('[data-g="3"]'); await p.click('#d-go'); await p.waitForTimeout(500); await p.screenshot({ path: out + '/t1.jpg' });
  const log = await p.evaluate(() => { const B = bloomfall, r = Core.rng(4), log = []; let same = B.game.pegs.map(q => q.kind).join(), k = 0, last = null; while (document.querySelector('#veil').hidden && k++ < 4000) { const g = B.game; if (g.phase === 'aim' && g !== last) { if (log.length === 1) log.push(['same buds', same === g.pegs.map(q => q.kind).join(), g.gardener]); g.fire((r() * 2 - 1) * 1.2); log.push([g.shots, g.score, g.drops]); last = g; } else if (g.phase === 'aim') { B.tick(5); if (B.game === g && g.phase === 'aim' && B.game.shots === last.shots) { let n = 0; while (B.game === g && n++ < 30) B.tick(5); if (B.game === g) { last = null; } } } else B.tick(20); if (log.length === 7) log.push('…'); } return [log.length, log.slice(0, 8), log.slice(-3)]; });
  console.log(JSON.stringify(log)); console.log(await T()); await p.waitForTimeout(500); await p.screenshot({ path: out + '/t2.jpg' });
  console.log('saves untouched', was === await p.evaluate(() => JSON.stringify([bloomfall.store.best, bloomfall.store.resume, bloomfall.store.fails])));
  await p.click('#d-go'); await p.click('#d-go'); await p.evaluate(() => { bloomfall.game.fire(.5); let k = 0; const g = bloomfall.game; while (bloomfall.game === g && k++ < 900) bloomfall.tick(5); }); await p.waitForTimeout(400); await p.screenshot({ path: out + '/t3.jpg' });
  console.log('errors', errs); await b.close(); srv.kill();
})();
