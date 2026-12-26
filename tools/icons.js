// Draws the small icons (flowers, editor tools, drops) into assets/icons.png with the browser version's own art.
// Needs Playwright: node tools/icons.js web
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright'), fs = require('fs'), path = require('path');
(async () => {
  const web = process.argv[2], src = fs.readFileSync(path.join(web, 'game.js'), 'utf8');
  const icon = eval('(' + src.match(/const ICON = (\{.*?\});\n/s)[1] + ')');
  const gift = eval('(' + src.match(/const GIFT = (\{.*?\});\n?/s)[1] + ')');
  const jinx = eval(src.match(/const JINX = ('.*?');/)[1]);
  const star = on => `<svg viewBox="0 0 24 24"><g fill="${on ? '#f2413a' : 'none'}" stroke="${on ? '#f2413a' : '#fff'}" stroke-width="1.6">${[0, 72, 144, 216, 288].map(a => `<ellipse cx="12" cy="6.6" rx="3.5" ry="4.6" transform="rotate(${a} 12 12)"/>`).join('')}</g><circle cx="12" cy="12" r="3" fill="${on ? '#ffd75e' : 'none'}"/></svg>`;
  const pointer = '<svg viewBox="0 0 24 24"><path d="M5 2.5v16.6l4.4-4 3 6.6 3.4-1.5-3-6.4h6z" fill="#fff4df" stroke="#1e0e2e" stroke-width="1.6" stroke-linejoin="round"/></svg>';
  const b = await chromium.launch(), p = await b.newPage({ viewport: { width: 1024, height: 512 } });
  await p.setContent('<body style="margin:0;background:transparent"></body>');
  await p.addScriptTag({ path: path.join(web, 'art.js') });
  await p.evaluate(({ svgs, gifts }) => {
    const css = document.createElement('style'); css.textContent = 'body{display:grid;grid-template-columns:repeat(8,128px)}div{width:128px;height:128px;padding:8px;box-sizing:border-box}svg,i,canvas{display:block;width:112px;height:112px}i{border-radius:50%;background:radial-gradient(circle at 34% 28%,#fff 0 9%,var(--c) 26%,var(--g) 66%,var(--e))}'; document.head.append(css);
    const add = h => { const d = document.createElement('div'); d.innerHTML = h; document.body.append(d); return d; };
    svgs.forEach(add);
    Art.DROPS.forEach(q => add(`<i style="--c:${q.col};--g:${q.glow};--e:${q.edge};${q.prism ? 'background:radial-gradient(circle at 34% 28%,#fff 0 9%,transparent 34%),conic-gradient(#ff6a6a,#ffd75e,#7fe08a,#7fd4ff,#b48aff,#ff6a6a)' : ''}"></i>`));
    const draw = (r, f) => { const c = add('<canvas width="112" height="112"></canvas>').firstChild.getContext('2d'); c.translate(56, 56); c.scale(56 / r, 56 / r); f(c); };
    draw(7, c => Art.drop(c, 0, 0, 5, 0)); draw(20, c => Art.bud(c, 'coral', false)); gifts.forEach(add);
  }, { svgs: [star(1), star(0), ...['b', 'l', 'c', 'p', 'h', 't', 'k', 's', 'x'].map(k => `<svg viewBox="0 0 24 24">${icon[k]}</svg>`), pointer], gifts: [...Object.values(gift).filter(q => q), jinx].map(q => `<svg viewBox="0 0 24 24">${q}</svg>`) });
  await p.screenshot({ path: 'assets/icons.png', omitBackground: true }); await b.close();
})();
