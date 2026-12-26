const C=require('../core.js');
const clone=g=>{const o=Object.create(C.Game.prototype);Object.assign(o,g);o.pegs=g.pegs.map(p=>({...p}));o.balls=[];o.events=[];return o};
function shoot(g,a){g.fire(a);let n=0;while(g.phase==='fly'){g.step();if(++n>240*90)throw Error('stuck '+g.level.name)}g.events=[];return n}
function play(l,ga,tries,noise,seed){const g=new C.Game(l,ga,seed);let T=0,best1=0;while(g.phase==='aim'){let ba=0,bs=-1;for(let i=0;i<tries;i++){const a=(Math.random()*2-1)*1.35,c=clone(g),c0=c.coralLeft;shoot(c,a);const s=(c0-c.coralLeft)*10+c.chain+(c.drops>=g.drops?12:0)+(c.finale?500:0);if(s>bs){bs=s;ba=a}}
 const before=g.score;T+=shoot(g,ba+(Math.random()-.5)*noise);best1=Math.max(best1,g.shot)}return{g,T}}
const N=+process.argv[2]||16;
const all=[...C.LEVELS,C.dailyLevel(20261224),C.dailyLevel(20261225),C.dailyLevel(20261226)];
const[A,B]=(process.argv[3]||'0-99').split('-').map(Number);for(const l of all.slice(A,B+1)){const r=[];for(const[tr,no]of[[1,0],[4,.05],[10,.03]]){let w=0,sc=[],dl=0,sh=0;for(let i=0;i<N;i++){const{g,T}=play(l,i%8,tr,no,i*77+1);if(g.phase==='won'){w++;sc.push(g.score);dl+=g.dropsLeft>=3}sh+=T/g.shots/240}sc.sort((a,b)=>a-b);r.push(`win ${(w/N*100).toFixed(0)}% med ${((sc[sc.length>>1]||0)/1000).toFixed(0)}k 3left ${dl} ${(sh/N).toFixed(1)}s`)}
const g=new C.Game(l,0,1);console.log(l.name.padEnd(16),'pegs',g.pegs.length,'dropped',g.dropped,'|',r.join(' | '))}
