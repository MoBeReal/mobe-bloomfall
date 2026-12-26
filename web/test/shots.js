const {chromium}=require(process.env.PLAYWRIGHT||'playwright');const http=require('http'),fs=require('fs'),path=require('path');
const root=path.join(__dirname,'..'),out='/tmp/shots';fs.mkdirSync(out,{recursive:true});
const T={'.js':'text/javascript','.css':'text/css','.html':'text/html'};
const srv=http.createServer((q,r)=>{const f=path.join(root,q.url==='/'?'index.html':q.url.split('?')[0]);fs.readFile(f,(e,d)=>{r.writeHead(e?404:200,{'content-type':T[path.extname(f)]||'text/plain'});r.end(d)})}).listen(0,async()=>{
const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']}),url='http://localhost:'+srv.address().port+'/';const errs=[];
const pg=async(w,h,touch)=>{const x=await b.newContext({viewport:{width:w,height:h},deviceScaleFactor:1.5,hasTouch:touch,isMobile:touch});const p=await x.newPage();await p.addInitScript(()=>{const raf=f=>setTimeout(()=>f(performance.now()),100);window.requestAnimationFrame=raf;const t=setInterval(()=>{if(window.bloomfall?.gl){bloomfall.gl.render=()=>{};clearInterval(t)}},20)});p.on('pageerror',e=>errs.push(e.message));p.on('console',m=>m.type()==='error'&&errs.push(m.text()));await p.goto(url,{waitUntil:'load'});await p.waitForFunction(()=>window.bloomfall?.gl,null,{timeout:30000});return p};
const snap=(p,n)=>p.screenshot({path:`${out}/${n}.jpg`,type:'jpeg',quality:80});
await Promise.all([(async()=>{const p=await pg(390,780,true);await snap(p,'menu');
 await p.tap('#play');await p.waitForTimeout(200);await snap(p,'intro');console.log('first game starts without a dialog:',await p.evaluate(()=>bloomfall.game.phase));await p.waitForTimeout(200);
 // real touch drag then release
 const cd=await p.context().newCDPSession(p);await cd.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:120,y:500}]});await cd.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:270,y:420}]});await p.waitForTimeout(150);await snap(p,'aim');
 await cd.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});console.log('fired by touch:',await p.evaluate(()=>bloomfall.game.phase));
 await p.evaluate(()=>bloomfall.tick(70));await snap(p,'flight');
 // finish the shot, reload, continue
 await p.evaluate(()=>{for(let i=0;i<60&&bloomfall.game.phase==='fly';i++)bloomfall.tick(60)});const a=await p.evaluate(()=>[bloomfall.game.score,bloomfall.game.drops,bloomfall.game.coralLeft]);await p.reload();await p.waitForTimeout(400);console.log('button',await p.textContent('#play'));await p.tap('#play');console.log('resume same:',JSON.stringify(a)===JSON.stringify(await p.evaluate(()=>[bloomfall.game.score,bloomfall.game.drops,bloomfall.game.coralLeft])));
 // win
 await p.evaluate(()=>{const g=bloomfall.game;g.pegs.filter(q=>q.kind==='coral'&&!q.gone).slice(1).forEach(q=>q.gone=q.lit=true);const t=g.pegs.find(q=>q.kind==='coral'&&!q.gone);t.x=200;t.y=230;g.pegs.forEach(q=>{if(q!==t&&Math.abs(q.x-200)<30&&q.y<300)q.gone=true});g.fire(0);bloomfall.tick(26)});await snap(p,'slowmo');
 await p.evaluate(()=>{let i=0;while(!bloomfall.game.finale&&i++<400)bloomfall.tick(1);bloomfall.tick(130)});await snap(p,'finale');
 await p.evaluate(()=>{let i=0;while(!bloomfall.state.doneShown&&i++<4000)bloomfall.tick(1);bloomfall.tick(1)});await p.waitForTimeout(100);await snap(p,'won');
 await p.tap('#d-go');console.log('next:',await p.textContent('#dlg h2'));
 await p.tap('#d-go');await p.evaluate(()=>{const g=bloomfall.game;g.drops=1;g.mercy=false;g.fire(1.5);let i=0;while(!bloomfall.state.doneShown&&i++<6000)bloomfall.tick(1)});await snap(p,'lost');
 await p.tap('#d-menu');await p.evaluate(()=>{document.getElementById('menu').scrollTop=620});await p.waitForTimeout(150);await snap(p,'menu2');})(),
 (async()=>{const p=await pg(390,700,true);for(let i=0;i<(process.env.ALL?15:0);i++){await p.evaluate(i=>{for(let k=0;k<33;k++)bloomfall.store.best[k]={score:1,stars:1};bloomfall.intro(i);bloomfall.game.gardener=i%4;bloomfall.begin();bloomfall.angle=.3},i);await p.waitForTimeout(120);await snap(p,'L'+(i+1))}})(),
 (async()=>{const p=await pg(1280,760,false);await snap(p,'desk-menu');await p.evaluate(()=>{bloomfall.intro(20261224);bloomfall.begin()});await p.waitForTimeout(100);await p.mouse.move(700,500);await p.waitForTimeout(100);await snap(p,'desk-play');await p.keyboard.press('p');await p.waitForTimeout(100);await snap(p,'desk-pause')})()]);
console.log('errors',errs);await b.close();srv.close()});
