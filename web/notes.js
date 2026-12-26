// Field notes: twenty-two first-time feats. `on` returns how much an event adds; `n` is how much is needed (1 when left out).
const Notes = (() => {
  const skill = name => e => e.type === 'skill' && e.name === name, won = f => (e, g) => e.type === 'end' && g.phase === 'won' && f(g);
  const LIST = [
    { id: 'buds', name: 'Green fingers', text: 'Wake 1,000 buds', n: 1000, on: e => e.type === 'hit' },
    { id: 'long', name: 'Long fall', text: 'Hit a coral bud after a long free fall', on: e => e.type === 'long' },
    { id: 'sides', name: 'Side to side', text: 'Touch both side walls, then a coral bud', on: skill('Side to side') },
    { id: 'trio', name: 'Coral trio', text: 'Hit three coral buds in a row', on: skill('Coral trio') },
    { id: 'rim', name: 'Rim shot', text: 'Bounce off the rim of the pot and in', on: skill('Rim shot') },
    { id: 'fly', name: 'Night light', text: 'Catch 10 fireflies', n: 10, on: e => e.type === 'firefly' },
    { id: 'run', name: 'Cloudburst', text: 'Wake 20 buds with one drop', on: e => e.type === 'end' && e.chain >= 20 },
    { id: 'big', name: 'Big splash', text: 'Score 100,000 with one drop', on: e => e.type === 'end' && e.shot >= 100000 },
    { id: 'snail', name: 'Best of friends', text: 'Have the snail catch 25 drops', n: 25, on: e => e.type === 'catch' },
    { id: 'three', name: 'Safe hands', text: 'Get three catches in one garden', on: (e, g) => e.type === 'catch' && g.tally.catch >= 3 },
    { id: 'last', name: 'Down to the dew', text: 'Win with no drops left', on: won(g => g.dropsLeft === 0) },
    { id: 'spare', name: 'Plenty to spare', text: 'Win with 5 drops left', on: won(g => g.dropsLeft >= 5) },
    { id: 'sweep', name: 'Clean sweep', text: 'Wake every single bud in a garden', on: won(g => g.full) },
    { id: 'all', name: 'Full company', text: 'Use the power of all 11 gardeners', n: 11, each: e => e.type === 'power' ? e.g : null },
    { id: 'days', name: 'Early riser', text: 'Finish the daily garden on 5 days', n: 5, each: (e, g) => e.type === 'end' && g.phase === 'won' && g.level.daily && !g.level.wild && !g.level.dare ? g.level.daily : null },
    { id: 'wild', name: 'Off the path', text: 'Clear 10 gardens in Endless', n: 10, on: won(g => !!g.level.wild) },
    { id: 'ride', name: 'Frequent flyer', text: 'Ride 15 clouds', n: 15, on: e => e.type === 'ride' },
    { id: 'split', name: 'Rainbow maker', text: 'Split 15 drops on crystals', n: 15, on: e => e.type === 'split' },
    { id: 'air', name: 'No hurry', text: 'Keep one drop in the air for 20 seconds', on: (e, g) => e.type === 'end' && g.tally.air >= 20 },
    { id: 'make', name: 'Head gardener', text: 'Make a garden of your own and clear it', on: won(g => !!g.level.own) },
    { id: 'string', name: 'Well strung', text: 'Hit 4 swinging strings with one drop', on: (e, g) => e.type === 'end' && g.tally.strings >= 4 },
    { id: 'boom', name: 'Small thunder', text: 'Wake 10 buds with firecrackers in one shot', on: (e, g) => e.type === 'end' && g.tally.booms >= 10 }
  ];
  const have = (s, q) => { const v = s?.[q.id]; return Math.min(q.n || 1, Array.isArray(v) ? v.length : v || 0); }, done = (s, q) => have(s, q) >= (q.n || 1);
  // adds one event to the saved notes and returns the ones it completed
  function see(s, e, g) {
    const out = [];
    for (const q of LIST) { if (done(s, q)) continue;
      if (q.each) { const v = q.each(e, g); if (v === null) continue; const a = s[q.id] ||= []; if (a.includes(v)) continue; a.push(v); }
      else if (q.on(e, g)) s[q.id] = (s[q.id] || 0) + 1; else continue;
      if (done(s, q)) out.push(q); }
    return out;
  }
  return { LIST, have, done, see, count: s => LIST.filter(q => done(s, q)).length };
})();
