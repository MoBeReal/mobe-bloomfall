// The picture gardens: buds kept and left out, win rate, and a drawing of each (needs PIL). node pictures.js out.png
const C=require('../core.js');const clone=g=>{const o=Object.create(C.Game.prototype);Object.assign(o,g);o.pegs=g.pegs.map(p=>({...p}));o.tally={...g.tally};o.balls=[];o.events=[];return o};const shoot=(g,a)=>{g.fire(a);let n=0;while(g.phase==='fly'&&n++<21600)g.step();g.events=[]};
const out=[];C.PICTURES.forEach(([name,make],k)=>{const l={name,world:k%4,coral:18,points:130000,share:.215,make};let w=0,g;const N=12;for(let i=0;i<N;i++){g=new C.Game(l,(i*2)%9,i);if(!i)out.push(g.pegs.map(p=>[p.x,p.y,p.h,p.a]));while(g.phase==='aim'){let ba=0,bs=-1;for(let j=0;j<4;j++){const a=(Math.random()*2-1)*1.35,c=clone(g);shoot(c,a);const v=(g.coralLeft-c.coralLeft)*10+c.chain+(c.drops>=g.drops?12:0)+(c.finale?500:0);if(v>bs){bs=v;ba=a}}shoot(g,ba+(Math.random()-.5)*.04)}w+=g.phase==='won'}console.log(name.padEnd(18),'buds',out[k].length,'left out',g.dropped,'wins',w+'/'+N)});
require('fs').writeFileSync('/tmp/pictures.json',JSON.stringify(out));if(process.argv[2])require('child_process').execFileSync('python3',['-c',`
import json,math
from PIL import Image,ImageDraw
D=json.load(open('/tmp/pictures.json'));o=Image.new('RGB',(4*300,2*525),'#223');d=ImageDraw.Draw(o)
for i,L in enumerate(D):
  X,Y=i%4*300,i//4*525
  d.rectangle([X,Y,X+298,Y+523],outline='#556')
  for x,y,h,a in L:
    x=X+x*.75;y=Y+y*.75
    if h: d.line([x-math.cos(a)*h*.75,y-math.sin(a)*h*.75,x+math.cos(a)*h*.75,y+math.sin(a)*h*.75],fill='#ff9',width=9)
    else: d.ellipse([x-7,y-7,x+7,y+7],fill='#8cf')
o.save('${process.argv[2]}')`]);
