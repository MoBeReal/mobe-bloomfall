// Field notes on screen: the pop-up in play and the page in the menu.
const {chromium}=require(process.env.PLAYWRIGHT||'playwright');const http=require('http'),fs=require('fs'),path=require('path');const root=path.join(__dirname,'..'),out=process.argv[2]||'/tmp/n';fs.mkdirSync(out,{recursive:true});
const T={'.js':'text/javascript','.css':'text/css','.html':'text/html'};const errs=[];
const srv=http.createServer((q,r)=>fs.readFile(path.join(root,q.url==='/'?'index.html':q.url.split('?')[0]),(e,d)=>{r.writeHead(e?404:200,{'content-type':T[path.extname(q.url)]||(q.url==='/'?'text/html':'application/octet-stream')});r.end(d)})).listen(0,async()=>{
const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']}),p=await(await b.newContext({viewport:{width:390,height:780},deviceScaleFactor:1.5,hasTouch:true,isMobile:true})).newPage();
p.on('pageerror',e=>errs.push(e.message));p.on('console',m=>m.type()==='error'&&!/ERR_|404/.test(m.text())&&errs.push(m.text()));
await p.addInitScript(()=>{window.requestAnimationFrame=f=>setTimeout(()=>f(performance.now()),120)});
await p.goto('http://localhost:'+srv.address().port+'/');await p.waitForFunction(()=>window.bloomfall?.gl,null,{timeout:40000});
await p.evaluate(()=>{const s=bloomfall.store;for(let i=0;i<6;i++)s.best[i]={score:90000,stars:7};s.notes={buds:640,fly:4,long:1,trio:1,rim:1,run:1,last:1,snail:9,all:[0,2,3]};s.tips={aim:1,firefly:1,skill:1,snail:1};bloomfall.intro(4);bloomfall.begin();bloomfall.game.emit('skill',{name:'Side to side',pts:3000,x:200,y:300});bloomfall.game.emit('power',{x:200,y:300,g:1});bloomfall.tick(2)});
await p.waitForFunction(()=>document.getElementById('note').classList.contains('on'),null,{timeout:20000});await p.waitForTimeout(900);await p.screenshot({path:out+'/pop.jpg',type:'jpeg'});console.log('first:',await p.textContent('#note'));
await p.evaluate(()=>{window.keepR=bloomfall.gl.render;bloomfall.gl.render=()=>{}});await p.waitForFunction(()=>/opened/.test(document.getElementById('note').textContent),null,{timeout:40000});console.log('then:',await p.textContent('#note'));
await p.evaluate(()=>{bloomfall.gl.render=keepR;bloomfall.menu();document.getElementById('notes').scrollIntoView()});await p.waitForTimeout(600);await p.screenshot({path:out+'/page.jpg',type:'jpeg'});
await p.evaluate(()=>document.getElementById('drops').scrollIntoView());await p.waitForTimeout(400);await p.screenshot({path:out+'/drops.jpg',type:'jpeg'});
console.log('saved:',await p.evaluate(()=>JSON.stringify(JSON.parse(localStorage.bloomfall).notes)),'errors',JSON.stringify(errs));await b.close();srv.close()});
