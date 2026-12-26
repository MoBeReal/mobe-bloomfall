// Takes the 3D view away the way a phone does, mid-shot, five times, and checks that it comes back. node lost.js out.jpg
const {chromium}=require(process.env.PLAYWRIGHT||'playwright');const http=require('http'),fs=require('fs'),path=require('path');const root=path.join(__dirname,'..');
const T={'.js':'text/javascript','.css':'text/css','.html':'text/html','.jpg':'image/jpeg'};
const srv=http.createServer((q,r)=>{const f=path.join(root,q.url==='/'?'index.html':q.url.split('?')[0]);fs.readFile(f,(e,d)=>{r.writeHead(e?404:200,{'content-type':T[path.extname(f)]||'text/plain'});r.end(d)})}).listen(0,async()=>{
const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']}),errs=[];const p=await b.newPage({viewport:{width:390,height:780}});
p.on('pageerror',e=>errs.push(e.message));p.on('console',m=>m.type()==='error'&&errs.push(m.text()));
await p.addInitScript(()=>{window.requestAnimationFrame=f=>setTimeout(()=>f(performance.now()),400)});
await p.goto('http://localhost:'+srv.address().port+'/');await p.waitForFunction(()=>window.bloomfall?.gl,null,{timeout:30000});
await p.evaluate(()=>{const B=bloomfall;B.store.marks=true;B.store.best[0]={score:1,stars:1};B.intro(7);B.begin();B.game.fire(.3);B.tick(40)});
const kill=()=>p.evaluate(()=>document.getElementById('gl').getContext('webgl2').getExtension('WEBGL_lose_context').loseContext());
for(let i=1;i<=5;i++){await kill();await p.waitForTimeout(i>4?3000:300);const flat=await p.evaluate(()=>!bloomfall.gl);const back=i>4?await p.evaluate(()=>!!bloomfall.gl):await p.waitForFunction(()=>window.bloomfall.gl,null,{timeout:20000}).then(()=>true,()=>false);console.log('loss',i,'went flat',flat,'3D back',back,'canvases',await p.evaluate(()=>document.querySelectorAll('canvas#gl').length));if(i===2){await p.evaluate(()=>bloomfall.tick(20));await p.screenshot({path:process.argv[2],type:'jpeg',quality:85})}}
console.log('still playing',await p.evaluate(()=>{for(let i=0;i<60&&bloomfall.game.phase==='fly';i++)bloomfall.tick(60);return bloomfall.game.phase}),'errors',errs);await b.close();srv.close()});
