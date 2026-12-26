// How often each field note's event happens for a decent player. args: games
const fs=require('fs'),path=require('path');const C=require('../core.js');const Notes=new Function(fs.readFileSync(path.join(__dirname,'../notes.js'),'utf8')+';return Notes')();
const clone=g=>{const o=Object.create(C.Game.prototype);Object.assign(o,g);o.pegs=g.pegs.map(p=>({...p}));o.tally={...g.tally};o.balls=[];o.events=[];return o};
const N=+process.argv[2]||48,hits={},store={},first={};let shots=0;
const shoot=(g,a,see)=>{g.fire(a);let n=0;while(g.phase==='fly'&&n++<21600){g.step();if(see)for(const e of g.events){for(const q of Notes.LIST)if(q.on&&q.on(e,g))hits[q.id]=(hits[q.id]||0)+1;for(const q of Notes.see(store,e,g))first[q.id]=see}g.events=[]}};
for(let i=0;i<N;i++){const l=C.LEVELS[i%24],g=new C.Game(l,l.world,i*31+5);while(g.phase==='aim'){let ba=0,bs=-1;for(let j=0;j<4;j++){const a=(Math.random()*2-1)*1.35,c=clone(g);shoot(c,a);const s=(g.coralLeft-c.coralLeft)*10+c.chain+(c.drops>=g.drops?12:0)+(c.finale?500:0);if(s>bs){bs=s;ba=a}}shots++;shoot(g,ba+(Math.random()-.5)*.04,i+1)}}
console.log('games',N,'shots',shots);for(const q of Notes.LIST)console.log(q.name.padEnd(18),'events',String(hits[q.id]||0).padStart(5),' done in game',first[q.id]||'-');
