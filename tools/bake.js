// Builds every garden and character with the browser version's own model code and saves them as assets/*.pack,
// which the game loads. Run it again after changing models.js or gardens.js in the browser version:
//   node tools/bake.js web
// A pack is a deflated file: u32 length, JSON (nodes, materials, meshes), then the vertex and index data.
const fs = require('fs'), path = require('path'), os = require('os'), zlib = require('zlib');
const src = path.resolve(process.argv[2]), out = path.join(__dirname, '../assets'), tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'bake-'));
fs.mkdirSync(out, { recursive: true }); fs.cpSync(src + '/vendor', tmp + '/vendor', { recursive: true }); fs.writeFileSync(tmp + '/package.json', '{"type":"module"}');
global.Core = require(src + '/core.js');
const ctx = new Proxy({}, { get: (_, k) => k === 'createRadialGradient' || k === 'createLinearGradient' ? () => ({ addColorStop() {} }) : () => {}, set: () => true });
global.document = { createElement: () => ({ getContext: () => ctx, width: 0, height: 0 }) }; global.window = {};

// The code changes below only add notes about what moves and how each surface is painted; shapes stay as they are.
const edit = (file, list) => { let s = fs.readFileSync(src + '/' + file, 'utf8'); for (const [a, b] of list) { if (s.split(a).length !== 2) throw Error(`${file}: expected one of: ${a}`); s = s.replace(a, () => b); } fs.writeFileSync(tmp + '/' + file, s); };
const NOTE = 'const A = (o, k, p = {}) => { (o.userData.anims ??= []).push({ k, ...p }); return o; };\n';
edit('lens.js', [["const old = m.onBeforeCompile;", "m.userData.edge = k; const old = m.onBeforeCompile;"]]);
edit('models.js', [["const [col, light] = SKIN[kind];", "m.userData.skin = kind; const [col, light] = SKIN[kind];"], ["const g = G(body, face, pot, ...stalks);", "body.name = 'body'; face.name = 'face'; stalks.forEach(s => { s.name = 'stalk'; s.userData.lid.name = 'lid'; }); const g = G(body, face, pot, ...stalks);"],
  ["g.userData = u; return g;", "u.lid.name = 'lid'; (u.wings || []).forEach(w => { w.name = 'wing'; w.userData.anims = [{ k: 'wing', s: w.userData.s, group: !!w.isGroup, flap: u.flap }]; }); g.userData = u; return g;"],
  ["o.userData = { shut, open };", "shut.name = 'shut'; open.name = 'open'; o.userData = { shut, open };"], ["w.position.set(s * 2, 4, -3); w.userData.s = s;", "w.position.set(s * 2, 4, -3); w.userData.s = s; w.name = 'wing'; w.userData.anims = [{ k: 'wing', s }];"]]);
edit('gardens.js', [
  ["const TAU = Math.PI * 2, GY", NOTE + "const TAU = Math.PI * 2, GY"],
  ["m.onBeforeCompile = s => { s.uniforms.uT = uTime; s.uniforms.uN = uN; s.vertexShader = 'uniform float uT;", "m.userData.sway = amp; m.userData.leaf = !!leaf; m.onBeforeCompile = s => { s.uniforms.uT = uTime; s.uniforms.uN = uN; s.vertexShader = 'uniform float uT;"],
  ["m.onBeforeCompile = s => { s.uniforms.uT = uTime; s.uniforms.uN = uN; s.vertexShader = 'varying vec3 vW;", "m.userData.paint = key; m.onBeforeCompile = s => { s.uniforms.uT = uTime; s.uniforms.uN = uN; s.vertexShader = 'varying vec3 vW;"],
  ["m.position.set(x, y, -700); g.add(m); return m; }", "m.position.set(x, y, -700); m.material.userData.tex = 'sky-glow'; g.add(m); return m; }"],
  ["g.add(scatter(bigLeaf(100, 25, ...col), swayMat(.004, { roughness: .42, leaf: true }), lf, true));", "g.add(A(scatter(bigLeaf(100, 25, ...col), swayMat(.004, { roughness: .42, leaf: true }), lf, true), 'edge', { E }));"],
  ["g.children.slice(plain).forEach(o => o.name = 'trellis');", "g.children.slice(plain).forEach(o => A(o, 'trellis'));"],
  ["m.rotation.z = -.42; g.add(m); list.push(m);", "m.rotation.z = -.42; A(m, 'shaft', { a, i }); g.add(m); list.push(m);"],
  ["c.userData.v = v; g.add(c); }", "c.userData.v = v; A(c, 'drift', { v, X, x: c.position.x }); g.add(c); }"],
  ["o.layers.set(q.bird ? 1 : 2); g.add(o);", "o.layers.set(q.bird ? 1 : 2); A(o, 'flutter', { n: q.n, y: q.y, z: q.z, s: q.s, v: q.v, bird: !!q.bird, wide }); g.add(o);"],
  ["o.frustumCulled = false; g.add(o);\n  return t => { L.forEach(([u, y, z, p, v], i)", "o.frustumCulled = false; A(o, 'leaves', { X, L }); g.add(o);\n  return t => { L.forEach(([u, y, z, p, v], i)"],
  ["blending: THREE.AdditiveBlending, depthWrite: false, fog: false })); g.add(m); return t => { const k = Math.floor(t / 6.5)", "blending: THREE.AdditiveBlending, depthWrite: false, fog: false })); A(m, 'shooting-star'); g.add(m); return t => { const k = Math.floor(t / 6.5)"],
  ["opacity: .5, depthWrite: false }), n); o.frustumCulled = false; g.add(o);", "opacity: .5, depthWrite: false }), n); o.frustumCulled = false; A(o, 'rain-rings', { X }); g.add(o);"],
  ["G.rotation.y = idle; g.add(G);", "G.rotation.y = idle; A(G, 'critter', { x, z, s: k, idle, seed, neck: neck[1] }); head.name = 'head'; eyes.name = 'eyes'; g.add(G);"],
  // glasshouse
  ["g.add(mesh(merge(wire), clay(), false), scatter(sph(4.4, 12, 10), lit, bulbs));", "g.add(mesh(merge(wire), clay(), false), A(scatter(sph(4.4, 12, 10), lit, bulbs), 'bulbs'));"],
  ["g.add(warm);\n", "A(warm, 'warm'); g.add(warm);\n"],
  // pond
  ["return (t, s) => { life(t); lot.position.y", "A(lot, 'lotus'); A(boat, 'boat'); fam.forEach((q, i) => A(q, 'duck', { i, X })); return (t, s) => { life(t); lot.position.y"],
  // meadow
  ["return (t, s) => { life(t); mills.forEach", "mills.forEach(([q, v]) => A(q, 'mill', { v })); return (t, s) => { life(t); mills.forEach"],
  // orchard
  ["const star = shootingStar(g, X), fl = flutter(g, [{ n: 3, y: -90", "A(owl, 'owl'); head.name = 'head'; eyes.name = 'eyes'; lamps.forEach((m, i) => A(m, 'lamp', { i })); const star = shootingStar(g, X), fl = flutter(g, [{ n: 3, y: -90"],
  // winter
  ["m.position.set(0, y, -600 - i * 20); g.add(m);", "m.position.set(0, y, -600 - i * 20); m.material.userData.aurora = [d, i]; g.add(m);"],
  ["const star = shootingStar(g, X); return (t, s) => { star(t); sm.rotation.z", "A(sm, 'snowman'); A(bx, 'hut'); const star = shootingStar(g, X); return (t, s) => { star(t); sm.rotation.z"],
  // tide
  ["return (t, s) => { sh(t); { const L = Math.min(X, 420) + 120", "A(tur, 'turtle', { X }); fins.forEach((q, i) => { q.name = 'fin' + i; }); schools.forEach(s => A(s.o, 'school', { X, y: s.y, z: s.z, v: s.v, d: s.d, off: s.off })); jl.forEach((m, i) => A(m, 'jelly', { i, b: m.userData.b })); return (t, s) => { sh(t); { const L = Math.min(X, 420) + 120"],
  // canyon
  ["return (t, s) => { { const L = Math.min(X, 420) + 250", "A(trn, 'train', { X }); A(steam, 'steam', { X }); bl.forEach(([m], i) => A(m, 'balloon', { i, y: m.userData.y })); A(wd, 'tumbleweeds', { X }); return (t, s) => { { const L = Math.min(X, 420) + 250"],
  // clouds
  ["return (t, s) => { bun(t, s); birds(t); high(t);", "A(sails, 'sails'); sea.forEach(([o, v, st]) => A(o, 'sea', { v, st })); isles.forEach((m, i) => A(m, 'isle', { i, y: m.userData.y })); A(fm, 'waterfall'); kite.forEach((m, i) => A(m, 'kite', { i, x: m.userData.h[0], y: m.userData.h[1] })); return (t, s) => { bun(t, s); birds(t); high(t);"],
  // cave
  ["return (t, s) => { mole(t, s); sh(t); bats(t);", "A(worms, 'worms'); big.forEach((m, i) => { m.material = m.material.clone(); m.material.userData = { ...m.material.userData }; A(m, 'crystal', { i }); }); return (t, s) => { mole(t, s); sh(t); bats(t);"],
  // blossom court
  ["o.position.set(x, y - 15, z + 14); g.add(o); }", "o.position.set(x, y - 15, z + 14); A(o, 'lamp-glow'); g.add(o); }"],
  ["return (t, s) => { petals(t); fl(t); rows.forEach", "rows.forEach((o, k) => A(o, 'lanterns', { i: k, L: o.userData.L.map(q => [q[0], q[1], q[2], q[6]]) })); A(flame, 'flame'); return (t, s) => { petals(t); fl(t); rows.forEach"],
  // evenings
  ["haze.forEach(m => m.userData.o = m.material.opacity);", "haze.forEach(m => { m.userData.o = m.material.opacity; A(m, 'haze', { o: m.userData.o }); }); A(sky, 'sky', { eve: EVE[w] }); if (bow) A(bow, 'rainbow');"],
  ["let now = -1;\n  return (t, s) => {", "let now = -1;\n  A(stars, 'eve-stars', { L }); A(flies, 'eve-flies', { L: F }); A(kites, 'eve-lanterns', { L: K }); A(aura, 'eve-aura', { L: K }); return (t, s) => {"],
  ["g.add(sky);\n", "sky.material.userData.sky = [L.top, L.low, L.mid ? .52 : 1]; g.add(sky);\n"],
]);

(async () => {
  const load = f => import('file://' + tmp + '/' + f), THREE = await load('vendor/three.module.min.js'), M = await load('models.js'), { garden } = await load('gardens.js');
  const srgb = v => { v = Math.max(0, Math.min(1, v)); return Math.round(255 * (v <= .0031308 ? v * 12.92 : 1.055 * Math.pow(v, 1 / 2.4) - .055)); }, num = v => +v.toFixed(5), hex = c => [num(c.r), num(c.g), num(c.b)];

  function pack(file, roots, look) {
    const nodes = [], mats = [], matAt = new Map(), meshes = [], meshAt = new Map(), blobs = []; let size = 0;
    const blob = a => { const b = Buffer.from(a.buffer, a.byteOffset, a.byteLength), at = size; blobs.push(b); size += b.length; if (size % 4) { const p = Buffer.alloc(4 - size % 4); blobs.push(p); size += p.length; } return at; };
    const mat = m => {
      if (matAt.has(m)) return matAt.get(m); const u = m.userData, o = { kind: m.isMeshStandardMaterial ? 'standard' : m.isMeshLambertMaterial ? 'lambert' : 'basic', color: hex(m.color), vc: !!m.vertexColors };
      if (m.roughness != null) Object.assign(o, { rough: m.roughness, metal: m.metalness, env: m.envMapIntensity }); if (m.emissive) Object.assign(o, { emissive: hex(m.emissive), glow: m.emissiveIntensity });
      if (m.transparent) o.clear = true; if (m.opacity !== 1) o.opacity = m.opacity; if (m.blending === THREE.AdditiveBlending) o.add = true; if (!m.depthWrite) o.nozw = true; if (m.side === THREE.DoubleSide) o.both = true; if (m.side === THREE.BackSide) throw Error('back side'); if (m.fog === false) o.nofog = true; if (m.flatShading) o.flat = true;
      if (typeof u.sway === 'number') o.sway = u.sway; for (const k of ['skin', 'edge', 'leaf', 'paint', 'tex', 'aurora']) if (u[k]) o[k] = u[k]; if (u.sky) o.sky = [hex(M.C(u.sky[0])), hex(M.C(u.sky[1])), [u.sky[2], 0, 0]]; if (m.map && !u.tex && !u.sky) { if (m.blending !== THREE.AdditiveBlending) throw Error('unknown texture'); o.tex = 'sky-glow'; }
      mats.push(o); matAt.set(m, mats.length - 1); return mats.length - 1;
    };
    const mesh = g => {
      if (meshAt.has(g)) return meshAt.get(g); const p = g.attributes.position, n = g.attributes.normal, c = g.attributes.color, N = p.count, V = new Uint8Array(N * 20), d = new DataView(V.buffer);
      let big = 0; for (const v of p.array) big = Math.max(big, Math.abs(v)); const step = Math.pow(2, Math.ceil(Math.log2(big || 1)) - 16); // positions on a fine grid compress far better
      for (let i = 0; i < N; i++) {
        const at = i * 20; [p.getX(i), p.getY(i), p.getZ(i)].forEach((v, k) => d.setFloat32(at + k * 4, Math.round(v / step) * step, true));
        let x = n ? n.getX(i) : 0, y = n ? n.getY(i) : 0, z = n ? n.getZ(i) : 1; const s = Math.abs(x) + Math.abs(y) + Math.abs(z) || 1; x /= s; y /= s; z /= s; if (z < 0) [x, y] = [(1 - Math.abs(y)) * (x < 0 ? -1 : 1), (1 - Math.abs(x)) * (y < 0 ? -1 : 1)];
        const q = v => Math.round(v * 2047) * 16; d.setInt16(at + 12, q(x), true); d.setInt16(at + 14, q(y), true);
        V.set(c ? [srgb(c.getX(i)), srgb(c.getY(i)), srgb(c.getZ(i)), c.itemSize === 4 ? Math.round(c.getW(i) * 255) : 255] : [255, 255, 255, 255], at + 16);
      }
      const I = g.index ? Uint32Array.from(g.index.array) : Uint32Array.from({ length: N }, (_, i) => i); g.computeBoundingSphere(); const s = g.boundingSphere;
      meshes.push({ v: blob(V), n: N, i: blob(I), m: I.length, at: s.center.toArray().map(num), r: num(s.radius) }); meshAt.set(g, meshes.length - 1); return meshes.length - 1;
    };
    const walk = (o, parent) => {
      if (o.isLight) return; const e = o.rotation, q = { p: parent, pos: o.position.toArray().map(num), rot: [num(e.x), num(e.y), num(e.z)], scale: o.scale.toArray().map(num) }; if (e.order === 'YXZ') q.yxz = true; else if (e.order !== 'XYZ') throw Error('rotation order');
      if (o.name) q.name = o.name; if (!o.visible) q.hidden = true; if (o.userData.anims) q.anims = o.userData.anims; const id = nodes.push(q) - 1;
      if (o.isMesh) { q.mesh = mesh(o.geometry); q.mat = mat(o.material); if (o.castShadow) q.cast = true; if (o.receiveShadow) q.recv = true; const l = o.layers.mask === 1 ? 0 : o.layers.mask === 2 ? 1 : 2; if (l) q.layer = l; if (o.renderOrder) q.order = o.renderOrder;
        if (o.isInstancedMesh) { const a = new Float32Array(o.count * 12); for (let i = 0; i < o.count; i++) for (let r = 0; r < 3; r++) for (let c = 0; c < 4; c++) a[i * 12 + r * 4 + c] = Math.round(o.instanceMatrix.array[i * 16 + c * 4 + r] * 4096) / 4096; q.inst = [blob(a), o.count]; if (o.instanceColor) q.tints = Array.from({ length: o.count }, (_, i) => Array.from(o.instanceColor.array.slice(i * 3, i * 3 + 3)).map(num)); } }
      for (const c of o.children) walk(c, id);
    };
    roots.forEach(r => walk(r, -1));
    const json = Buffer.from(JSON.stringify({ look, nodes, mats, meshes })), len = Buffer.alloc(4); len.writeUInt32LE(json.length); const all = Buffer.concat([len, json, Buffer.alloc((4 - json.length % 4) % 4), ...blobs]);
    const z = zlib.deflateRawSync(all, { level: 9 }); fs.writeFileSync(path.join(out, file), z); console.log(file, nodes.length + ' nodes', mats.length + ' materials', meshes.length + ' meshes', (all.length / 1e6).toFixed(1) + ' MB, packed', (z.length / 1e6).toFixed(2));
  }

  // gardens, wide enough for a 21:9 screen
  const EDGE = 700; for (let w = 0; w < 11; w++) { const G = garden(w, EDGE * 1.75, EDGE, 350, -350), L = G.look; pack(`garden${w}.pack`, [G.group], { fog: hex(M.C(L.fog)), hemi: L.hemi.map(c => hex(M.C(c))), key: hex(M.C(L.key)), rim: hex(M.C(L.rim)), ground: hex(M.C(L.ground)) }); }

  // characters and everything on the play field; each root is found by its name
  const S = [], put = (name, o) => { o.name = name; S.push(o); return o; }, shape = (name, g, m) => put(name, M.mesh(g, m)), std = o => new THREE.MeshStandardMaterial({ vertexColors: true, ...o }), cream = M.two({ roughness: .5 });
  for (const k of ['sky', 'coral', 'power', 'bonus']) {
    const c = M.KIND[k], bud = std({ side: THREE.DoubleSide, roughness: .26, emissive: c.base, emissiveIntensity: k === 'sky' ? .06 : .2 }), open = std({ side: THREE.DoubleSide, roughness: .42, emissive: c.base, emissiveIntensity: .34 }); bud.userData.edge = .9; open.userData.paint = 'petals';
    shape(`bud-${k}`, M.budGeo(k), bud); shape(`flower-${k}`, M.flowerGeo(c, 14.5, { sky: 5, coral: 6, power: 5, bonus: 8 }[k]), open); shape(`pod-${k}`, M.podGeo(k, false), bud); shape(`podflower-${k}`, M.podGeo(k, true), open);
    shape(`crowd-${k}`, M.plant(k, 77, 18, { coral: 7, bonus: 8, power: 6, sky: 5 }[k], 5), cream); shape(`bed-${k}`, M.plant(k, 46, 15, k === 'bonus' ? 8 : 6, 3), cream);
  }
  shape('shade', M.sph(9, 10, 6), std({})); shape('mushroom', M.mushroom(20), M.clay({ roughness: .3 })); shape('tumbleweed', M.tumbleweed(20), M.clay({ roughness: .9 }));
  shape('ice', M.iceGeo(), std({ transparent: true, opacity: .45, roughness: .08, metalness: .1, flatShading: true, emissive: '#7fc4ff', emissiveIntensity: .16, depthWrite: false }));
  ['#5ab8ff', '#ffa04a'].forEach((c, i) => shape('burrow' + i, M.burrowGeo(c), M.clay({ roughness: .7 })));
  shape('bubble', M.paint(M.sph(1, 14, 10), (x, y, z) => M.mix('#5ad0ff', '#ffffff', z * .5 + y * .6)), std({ transparent: true, opacity: .72, roughness: .05, emissive: '#8fe8ff', emissiveIntensity: .35, depthWrite: false }));
  shape('petal', M.petalGeo(), new THREE.MeshStandardMaterial({ side: THREE.DoubleSide, roughness: .5, emissive: '#fff', emissiveIntensity: .08 }));
  shape('dew', M.sph(6.5, 28, 20), std({ color: '#e4f8ff', roughness: .04, metalness: .1, emissive: '#7fd4ff', emissiveIntensity: .12, envMapIntensity: 2.2, userData: { paint: 'dew' } }));
  shape('rock', M.paint(new THREE.IcosahedronGeometry(6.9, 1), '#ffffff'), std({ roughness: .8, metalness: .1, flatShading: true, emissiveIntensity: .12, userData: { paint: 'dew' } }));
  shape('rain', M.paint(M.put(M.sph(1, 10, 8), 0, 0, 0, 0, 0, 0, 2.6, 6, 2.6), (x, y) => M.mix('#ffffff', '#4ab0ff', (y + 6) / 9)), std({ roughness: .05, emissive: '#6fc8ff', emissiveIntensity: .5 }));
  shape('spray', M.paint(M.sph(1, 10, 8), (x, y, z) => M.mix('#5ab8ff', '#ffffff', z * .6 + y * .5)), std({ roughness: .05, emissive: '#8fdcff', emissiveIntensity: .4 }));
  const pts = [[-60, 420, -20], [-28, 368, -8], [-4, 342, 0], [0, 306, 0], [0, 294, 0]];
  shape('vine', M.merge([M.paint(M.taper(pts, [5, 4, 3.4, 2.8, 3], 26, 9), '#4fa84e'), M.put(M.blade(72, 11, { curl: .1, cup: .3, tip: '#9be070', base: '#3a9048', rib: '#d5f5a0' }), -1, 312, 2, -.5, 0, -1.42), M.put(M.blade(34, 8, { curl: .3, tip: '#7fce5e', base: '#3a9048', rib: '#d5f5a0' }), -6, 338, 2, .1, 0, 1.35)]), cream);
  shape('pad', M.paint(new THREE.LatheGeometry([[0, 0], [.15, .1], [.35, .15], [.55, .15], [.75, .2], [.88, .35], [.95, .8], [.985, 1.7], [1, 1.5], [.97, .3], [.8, -.9], [0, -1.2]].map(p => new THREE.Vector2(...p)), 84), (x, y, z) => { const d = Math.hypot(x, z), vein = Math.abs(Math.sin(Math.atan2(z, x) * 7)) < .11; return y > 1.2 ? M.mix('#d86a8a', '#ffb0a8', y - 1) : M.mix('#b8f484', '#279058', d * .95).lerp(M.C('#e4ffb8'), vein && d < .9 ? .55 : 0); }), M.two({ roughness: .35 })).scale.set(206, 6, 46);
  ['#4f9fe0', '#a857e6', '#ff5a3c', '#a857e6', '#4f9fe0'].forEach((c, i) => { const m = shape('pot' + i, M.potGeo(37, 32, M.mix(c, '#fff', .15), M.mix(c, '#200030', .3), false), M.two({ roughness: .5, skin: 'terra' })), k = 2 - Math.abs(i - 2), f = M.mesh(M.plant(['sky', 'bonus', 'coral', 'bonus', 'sky'][i], 74 + k * 16, 25 + k * 4, 7), cream, false); f.position.set(0, -6, 0); f.name = 'flower'; m.add(f); });
  const snail = put('snail', M.snail()); [['bonus', 0, -9, 0, 1], ['sky', -14, -7, .3, .86], ['cream', 13, -8, -.3, .9], ['power', -7, -13, .14, 1.1], ['coral', 21, -5, -.46, .74], ['sky', 6, -14, -.12, 1.16], ['bonus', -22, -5, .48, .72]].forEach(([k, x, z, a, s]) => { const m = M.mesh(M.plant(k, 27, 8.5, 6), cream, false); m.position.set(x, 23, z); m.name = 'posy'; m.userData.anims = [{ k: 'posy', a, s }]; snail.add(m); });
  put('bell', M.bellflower()); for (let i = 0; i < 11; i++) put('gardener' + i, M.gardener(i)); put('prism', M.prism()); put('ferry', M.ferry()); const bug = put('firefly', M.firefly()); put('cage', M.cage()); put('jinx', M.magpie()).userData.wings.forEach(w => { w.userData.anims = [{ k: 'wing', s: w.userData.s }]; });
  const cord = new THREE.Group(), c = M.mesh(M.paint(new THREE.CylinderGeometry(1.1, 1.1, 1, 6).translate(0, -.5, 0), '#c8485a'), M.clay({ roughness: .8 })), f = M.mesh(M.flowerGeo(M.KIND.bonus, 13, 6, 2), cream); f.position.z = 3; c.name = 'string'; cord.add(c, f); put('cord', cord);
  // the title picture
  const menu = put('menu', new THREE.Group()), hs = M.snail(); hs.name = 'hero'; hs.scale.setScalar(2.15); hs.position.set(-12, 0, 0); const bouquet = new THREE.Group(); bouquet.name = 'bouquet';
  for (const [k, h, r, n, l, z] of [['coral', 62, 23, 7, 0, 6], ['power', 40, 14, 6, -20, 10], ['sky', 38, 14, 5, 20, 12], ['bonus', 50, 12, 8, -9, -8]]) { const f = M.mesh(M.plant(k, h, r, n, l), M.two({ roughness: .45 })); f.position.set(l * .2, 20, z); bouquet.add(f); } hs.add(bouquet);
  for (const [k, h, r, n, x, z] of [['sky', 104, 33, 5, -126, -22], ['bonus', 122, 36, 8, 124, -34]]) { const f = M.mesh(M.plant(k, h, r, n, x > 0 ? 6 : -6), M.two({ roughness: .45 })); f.position.set(x, -2, z); f.name = 'side'; menu.add(f); }
  menu.add(M.mesh(M.paint(M.put(M.sph(1, 48, 20), 0, -17, 0, 0, 0, 0, 176, 18, 92), (x, y) => M.mix('#3d7a3c', '#a4d65a', (y + 20) / 20)), M.clay({ roughness: .9 })), hs);
  pack('actors.pack', S, null); fs.rmSync(tmp, { recursive: true });
})().catch(e => { console.error(e); process.exit(1); });
