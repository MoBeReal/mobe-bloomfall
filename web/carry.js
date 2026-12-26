// Moves progress to another phone, PC or browser as one line of text: "p1", then the levels, trials, finales and field
// notes (each list starts with its length), the daily gardens finished, the best endless run and a check. All numbers are
// base 36. The Windows and Android version reads and writes the same (src/carry.rs).
const Carry = (() => {
  const put = (n, wide) => Math.max(0, Math.min(36 ** wide - 1, Math.round(n || 0))).toString(36).padStart(wide, '0');
  const seal = s => { let h = 7; for (const c of s) h = (h * 31 + c.charCodeAt(0)) % 1679616; return put(h, 4); };
  const lists = () => [Core.LEVELS.map((_, i) => i), Core.TRIALS.map((_, i) => 't' + i), Core.FINALES.map((_, i) => 'f' + i)];
  function pack(store) {
    const [levels, ...rest] = lists(), best = store.best || {}, notes = store.notes || {};
    let s = 'p1' + put(levels.length, 2) + levels.map(k => put((best[k]?.stars || 0) & 7, 1) + put(best[k]?.score, 5)).join('');
    for (const l of rest) s += put(l.length, 2) + l.map(k => put(best[k] ? best[k].score + 1 : 0, 5)).join(''); // 0 means not won
    s += put(Notes.LIST.length, 2) + Notes.LIST.map(q => put(q.id === 'all' ? (notes.all || []).reduce((n, g) => n | 1 << g, 0) : Notes.have(notes, q), 3)).join('');
    s += Array.from({ length: 5 }, (_, i) => put(notes.days?.[i], 5)).join('') + put(store.wild?.score, 6) + put(store.wild?.n, 2);
    return s + seal(s);
  }
  // What a code holds, or null when it is not one.
  function unpack(text) {
    const s = String(text || '').replace(/[^0-9a-z]/gi, '').toLowerCase(); if (!/^p1[0-9a-z]{20,1200}$/.test(s) || seal(s.slice(0, -4)) !== s.slice(-4)) return null;
    let at = 2; const get = wide => { const v = parseInt(s.slice(at, at + wide), 36); at += wide; return v; }, many = f => Array.from({ length: get(2) }, f);
    const out = { levels: many(() => ({ stars: get(1), score: get(5) })), trials: many(() => get(5)), finales: many(() => get(5)), notes: many(() => get(3)), days: Array.from({ length: 5 }, () => get(5)).filter(Boolean), wild: { score: get(6), n: get(2) } };
    return at === s.length - 4 ? out : null;
  }
  // Adds it to what is here. The better of the two always stays, so nothing is ever lost.
  function merge(store, q) {
    const best = store.best ||= {}, notes = store.notes ||= {}, [levels, trials, finales] = lists(), add = (k, stars, score) => { const o = best[k] || { score: 0, stars: 0 }; best[k] = { score: Math.max(o.score, score), stars: o.stars | stars }; };
    levels.forEach((k, i) => { const v = q.levels[i]; if (v?.stars) add(k, v.stars & 7, v.score); });
    trials.forEach((k, i) => { if (q.trials[i]) add(k, 1, q.trials[i] - 1); }); finales.forEach((k, i) => { if (q.finales[i]) add(k, 1, q.finales[i] - 1); });
    Notes.LIST.forEach((n, i) => { const v = q.notes[i]; if (!v || n.id === 'days') return; if (n.id === 'all') { const a = notes.all ||= []; for (let g = 0; g < 11; g++) if (v >> g & 1 && !a.includes(g)) a.push(g); } else notes[n.id] = Math.max(notes[n.id] || 0, Math.min(v, n.n || 1)); });
    if (q.days.length) { const a = notes.days ||= []; for (const d of q.days) if (!a.includes(d)) a.push(d); }
    if (q.wild.score || q.wild.n) store.wild = { score: Math.max(store.wild?.score || 0, q.wild.score), n: Math.max(store.wild?.n || 0, q.wild.n) };
  }
  return { pack, unpack, merge };
})();
