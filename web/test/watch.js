// The animals in the scenery: before a shot, while the drop flies, and at the last bud. node watch.js out.jpg level
const {chromium}=require(process.env.PLAYWRIGHT||'playwright');const {spawn}=require('child_process');const [,,out='/tmp/watch.jpg',lv='10']=process.argv;const srv=spawn('python3',['-m','http.server','8176'],{cwd:__dirname+'/..',stdio:'ignore'});(async()=>{await new Promise(r=>setTimeout(r,500));const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']}),p=await(await b.newContext({viewport:{width:390,height:780},hasTouch:true,isMobile:true})).newPage();p.on('pageerror',e=>console.log('ERR',e.message));await p.addInitScript(()=>{window.requestAnimationFrame=()=>1});await p.goto('http://localhost:8176/');await p.waitForFunction(()=>window.bloomfall?.gl);
const shot=async i=>{await p.waitForTimeout(900);await p.screenshot({path:`/tmp/w${i}.jpg`,type:'jpeg',clip:{x:0,y:430,width:390,height:300}})};
await p.evaluate(l=>{const B=bloomfall;B.store.tips={aim:1,fine:2};B.intro(l-1);B.begin();for(let i=0;i<8;i++)B.tick(20)},+lv);await shot(0);
await p.evaluate(()=>{bloomfall.game.fire(.9);for(let i=0;i<12;i++)bloomfall.tick(5)});await shot(1);
console.log(await p.evaluate(()=>{const B=bloomfall,g=B.game;for(let i=0;i<90&&g.phase!=='aim';i++)B.tick(20);const c=g.pegs.filter(q=>q.kind==='coral'&&!q.gone);const q=c[0];c.slice(1).forEach(z=>z.gone=true);for(let k=0;k<14&&g.phase!=='won'&&!g.finale;k++){g.drops=5;g.fire(Math.atan2(q.x-200,q.y-60)*(.8+k*.03));for(let i=0;i<90&&g.phase!=='aim'&&!g.finale;i++)B.tick(20)}for(let i=0;i<10;i++)B.tick(8);return g.phase+' '+g.finale}));await shot(2);await b.close();srv.kill();
require('child_process').execFileSync('python3',['-c',`from PIL import Image
o=Image.new('RGB',(1170,300))
for i in range(3):o.paste(Image.open('/tmp/w%d.jpg'%i).resize((390,300)),(390*i,0))
o.save('${out}')`])})()
