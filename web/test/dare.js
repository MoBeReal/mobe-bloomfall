// A challenge from start to end: win the daily garden, share it, enter the code, beat it, lose to it. dare.js out-folder
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright'), { spawn } = require('child_process'), out = process.argv[2] || '/tmp';
(async () => {
  const srv = spawn('python3', ['-m', 'http.server', '8190'], { cwd: __dirname + '/..', stdio: 'ignore' }); await new Promise(r => setTimeout(r, 500));
  const b = await chromium.launch(), p = await b.newPage({ viewport: { width: 390, height: 700 } }), errs = []; p.on('pageerror', e => errs.push(e.message)); p.setDefaultTimeout(20000);
  await p.goto('http://localhost:8190/'); await p.waitForFunction(() => window.bloomfall); await p.evaluate(() => { bloomfall.store.tips = { aim: 1 }; });
  const T = () => p.evaluate(() => document.querySelector('#dlg').innerText.replace(/\n+/g, ' | ')), end = score => p.evaluate(score => { const B = bloomfall, g = B.game; g.pegs.forEach(q => { if (q.kind === 'coral') q.gone = q.lit = true; }); if (score) { g.finale = true; g.score = score; } else g.drops = 1; g.fire(.3); let k = 0; while (!B.state.doneShown && k++ < 900) B.tick(20); return [g.phase, g.score]; }, score);
  await p.click('#daily'); console.log(await T()); await p.click('#d-go'); console.log(await end(90000), await T()); await p.click('#d-send'); console.log(await T()); const code = await p.inputValue('#d-text'); console.log(code); await p.waitForTimeout(500); await p.screenshot({ path: out + '/send.jpg' });
  await p.click('#d-back'); console.log('back to:', (await T()).slice(0, 20)); await p.click('#d-menu'); const streak = await p.evaluate(() => JSON.stringify([bloomfall.store.streak, Object.keys(bloomfall.store.best)]));
  await p.click('#daily'); await p.click('#d-dare'); await p.fill('#d-text', 'nonsense'); await p.click('#d-go'); console.log(await T()); await p.fill('#d-text', ' ' + code.toUpperCase()); await p.click('#d-go'); console.log(await T()); await p.waitForTimeout(500); await p.screenshot({ path: out + '/dare.jpg' });
  await p.click('#d-go'); await p.waitForTimeout(300); await p.screenshot({ path: out + '/play.jpg' }); console.log(await end(300000), await T()); await p.waitForTimeout(400); await p.screenshot({ path: out + '/beat.jpg' });
  await p.click('#d-go'); await p.click('#d-go'); console.log(await end(1000), await T()); console.log('streak and records untouched', streak === await p.evaluate(() => JSON.stringify([bloomfall.store.streak, Object.keys(bloomfall.store.best)])));
  await p.click('#d-go'); await p.click('#d-go'); await p.evaluate(() => { bloomfall.game.fire(.2); let k = 0; while (bloomfall.game.phase !== 'aim' && k++ < 900) bloomfall.tick(20); }); await p.reload(); await p.waitForFunction(() => window.bloomfall); await p.click('#play'); console.log('resumed', await p.evaluate(() => [bloomfall.game.level.dare?.score, bloomfall.game.shots]));
  console.log('errors', errs); await b.close(); srv.kill();
})();
