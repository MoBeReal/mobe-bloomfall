// Progress from one browser to another by code. carry.js out-folder
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright'), { spawn } = require('child_process'), out = process.argv[2] || '/tmp', code = require('../../tests/carry.json').code;
(async () => {
  const srv = spawn('python3', ['-m', 'http.server', '8191'], { cwd: __dirname + '/..', stdio: 'ignore' }); await new Promise(r => setTimeout(r, 500));
  const b = await chromium.launch(), p = await b.newPage({ viewport: { width: 390, height: 700 } }), errs = []; p.on('pageerror', e => errs.push(e.message)); p.setDefaultTimeout(20000);
  await p.goto('http://localhost:8191/'); await p.waitForFunction(() => window.bloomfall); await p.evaluate(() => { bloomfall.store.best[0] = { score: 9e6, stars: 2 }; bloomfall.store.mine = ['', '', '']; bloomfall.store.sfx = false; bloomfall.menu(); });
  const T = () => p.evaluate(() => document.querySelector('#dlg').innerText.replace(/\n+/g, ' | '));
  await p.click('#m-move'); console.log(await T()); await p.waitForTimeout(500); await p.screenshot({ path: out + '/out.jpg' }); const own = await p.inputValue('#d-text');
  await p.click('#d-in'); await p.fill('#d-text', code.slice(5)); await p.click('#d-go'); console.log(await T()); await p.fill('#d-text', code.toUpperCase().match(/.{1,40}/g).join('\n')); await p.click('#d-go'); console.log(await T()); await p.click('#d-go');
  console.log(await p.evaluate(() => [document.querySelector('#tag').textContent, bloomfall.store.best[0], bloomfall.store.sfx, bloomfall.store.wild, document.querySelectorAll('.lv button:not([disabled])').length].map(x => JSON.stringify(x)).join(' ')));
  await p.reload(); await p.waitForFunction(() => window.bloomfall); await p.click('#m-move'); const two = await p.inputValue('#d-text'); console.log('kept after reload', two !== own && two.length === code.length); await p.click('#d-back'); await p.waitForTimeout(400); await p.screenshot({ path: out + '/after.jpg' });
  console.log('errors', errs); await b.close(); srv.kill();
})();
