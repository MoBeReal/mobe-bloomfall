// Stills of the menus and dialogs. node screens.js out.jpg
const {chromium}=require(process.env.PLAYWRIGHT||'playwright');const http=require('http'),fs=require('fs'),path=require('path'),root=path.join(__dirname,'..');
const T={'.js':'text/javascript','.css':'text/css','.html':'text/html','.jpg':'image/jpeg'};
const srv=http.createServer((q,r)=>{const f=path.join(root,q.url==='/'?'index.html':q.url.split('?')[0]);fs.readFile(f,(e,d)=>{r.writeHead(e?404:200,{'content-type':T[path.extname(f)]||'text/plain'});r.end(d)})}).listen(0,async()=>{
const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']}),x=await b.newContext({viewport:{width:390,height:780},deviceScaleFactor:1.5}),p=await x.newPage();p.on('pageerror',e=>console.log('ERR',e.message));
await p.addInitScript(()=>{window.requestAnimationFrame=f=>{window.__f=f;return 1}});await p.goto('http://localhost:'+srv.address().port+'/');await p.waitForFunction(()=>window.bloomfall?.gl,null,{timeout:20000});await p.addStyleTag({content:'*{animation-duration:.01s!important;animation-delay:0s!important;animation-iteration-count:1!important}'});
let i=0;const fs2=[],snap=async()=>{await p.evaluate(()=>{const f=window.__f;f&&f(performance.now())});await p.waitForTimeout(150);const f=`/tmp/sc-${i++}.jpg`;await p.screenshot({path:f,type:'jpeg',quality:88});fs2.push(f)};
await p.evaluate(()=>{const B=bloomfall;for(let k=0;k<14;k++)B.store.best[k]={score:60000+k*9000,stars:[7,3,5,1][k%4]};B.menu()});await snap();
for(const y of [640,1300]){await p.evaluate(y=>{document.getElementById('menu').scrollTop=y},y);await snap()}
await p.evaluate(()=>{document.getElementById('menu').scrollTop=0;bloomfall.intro(9)});await snap();
await p.evaluate(()=>{const B=bloomfall;B.begin();const g=B.game,r=B.gl.render;B.gl.render=()=>{};g.score=95000;g.pegs.filter(q=>q.kind==='coral').slice(1).forEach(q=>q.lit=q.gone=true);const c=g.pegs.find(q=>q.kind==='coral'&&!q.lit);c.x=200;c.y=230;g.pegs.forEach(q=>{if(q!==c&&Math.abs(q.x-200)<34&&q.y<320)q.gone=true});g.fire(0);let n=0;while(!B.state.doneShown&&n++<4000)B.tick(1);B.gl.render=r;B.tick(150)});await p.waitForTimeout(1800);await snap();
await p.evaluate(()=>{const B=bloomfall;B.intro(3);B.begin();const g=B.game,r=B.gl.render;B.gl.render=()=>{};g.drops=1;g.mercy=false;g.fire(1.5);let n=0;while(!B.state.doneShown&&n++<4000)B.tick(1);B.gl.render=r;B.tick(2)});await snap();
require('child_process').execSync(`montage ${fs2.join(' ')} -tile 6x1 -geometry +5+5 ${process.argv[2]}`);await b.close();srv.close()});
