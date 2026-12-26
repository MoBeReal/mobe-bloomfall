// 3D models for Bloomfall, all built from code. Units match the game field; y points up.
import * as THREE from './vendor/three.module.min.js';
import { edgeLight } from './lens.js';
const { Color, Vector3 } = THREE, TAU = Math.PI * 2;
export const C = h => new Color(h);
export const mix = (a, b, t) => C(a).lerp(C(b), Math.max(0, Math.min(1, t)));

// ---------- geometry tools ----------
export function paint(g, f) {
  const p = g.attributes.position, a = new Float32Array(p.count * 3), k = typeof f === 'function' ? f : null, s = k ? null : C(f);
  for (let i = 0; i < p.count; i++) (k ? k(p.getX(i), p.getY(i), p.getZ(i), i) : s).toArray(a, i * 3);
  g.setAttribute('color', new THREE.BufferAttribute(a, 3)); return g;
}
export function put(g, x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, sx = 1, sy = sx, sz = sx) {
  return g.applyMatrix4(new THREE.Matrix4().compose(new Vector3(x, y, z), new THREE.Quaternion().setFromEuler(new THREE.Euler(rx, ry, rz)), new Vector3(sx, sy, sz)));
}
export function merge(list) { // position + normal + colour, indexed
  let n = 0, m = 0; for (const g of list) { n += g.attributes.position.count; m += g.index ? g.index.count : g.attributes.position.count; }
  const P = new Float32Array(n * 3), N = new Float32Array(n * 3), K = new Float32Array(n * 3), I = new Uint32Array(m); let v = 0, i = 0;
  for (const g of list) {
    const c = g.attributes.position.count; P.set(g.attributes.position.array, v * 3); N.set(g.attributes.normal.array, v * 3);
    g.attributes.color ? K.set(g.attributes.color.array, v * 3) : K.fill(1, v * 3, (v + c) * 3);
    if (g.index) for (let q = 0; q < g.index.count; q++) I[i++] = g.index.array[q] + v; else for (let q = 0; q < c; q++) I[i++] = q + v;
    v += c;
  }
  const o = new THREE.BufferGeometry(); o.setAttribute('position', new THREE.BufferAttribute(P, 3)); o.setAttribute('normal', new THREE.BufferAttribute(N, 3)); o.setAttribute('color', new THREE.BufferAttribute(K, 3)); o.setIndex(new THREE.BufferAttribute(I, 1)); return o;
}
export const sph = (r = 1, a = 20, b = 14) => new THREE.SphereGeometry(r, a, b);
function seam(g, w, h) { // smooth the join of a wrapped grid
  g.computeVertexNormals(); const n = g.attributes.normal;
  for (let j = 0; j <= h; j++) { const a = j * (w + 1), b = a + w, v = new Vector3(n.getX(a) + n.getX(b), n.getY(a) + n.getY(b), n.getZ(a) + n.getZ(b)).normalize(); n.setXYZ(a, v.x, v.y, v.z); n.setXYZ(b, v.x, v.y, v.z); }
  return g;
}
// Tube along points with its own radius at each end or point.
export function taper(pts, radii, seg = 20, rad = 10, flat = 1) {
  const curve = new THREE.CatmullRomCurve3(pts.map(p => new Vector3(...p))), F = curve.computeFrenetFrames(seg), pos = [], idx = [];
  const R = t => { const f = t * (radii.length - 1), i = Math.min(radii.length - 2, Math.floor(f)); return radii[i] + (radii[i + 1] - radii[i]) * (f - i); };
  for (let i = 0; i <= seg; i++) { const p = curve.getPointAt(i / seg), r = R(i / seg); for (let j = 0; j <= rad; j++) { const a = j / rad * TAU, c = Math.cos(a) * r, s = Math.sin(a) * r * flat, N = F.normals[i], B = F.binormals[i]; pos.push(p.x + N.x * c + B.x * s, p.y + N.y * c + B.y * s, p.z + N.z * c + B.z * s); } }
  for (let i = 0; i < seg; i++) for (let j = 0; j < rad; j++) { const a = i * (rad + 1) + j, b = a + rad + 1; idx.push(a, a + 1, b, b, a + 1, b + 1); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setIndex(idx); seam(g, rad, seg);
  const e = curve.getPointAt(1), r = radii.at(-1), s0 = curve.getPointAt(0), caps = []; if (r > .3) caps.push(put(sph(r, 10, 8), e.x, e.y, e.z)); if (radii[0] > .3) caps.push(put(sph(radii[0], 10, 8), s0.x, s0.y, s0.z));
  return caps.length ? merge([g, ...caps]) : g;
}
// Curved sheet: petal or leaf. Grows along +y, faces +z.
export function blade(len, wid, { curl = .3, cup = .25, point = .6, round = .8, nu = 10, nv = 6, tip = '#fff', base = '#888', rib = null } = {}) {
  const pos = [], col = [], idx = [], c = new Color(), T = C(tip), B = C(base), Q = rib && C(rib);
  for (let i = 0; i <= nu; i++) for (let j = 0; j <= nv; j++) {
    const u = i / nu, v = j / nv * 2 - 1, w = wid * Math.pow(Math.sin(Math.PI * Math.pow(u, point)), round) + (i === 0 ? wid * .12 : 0);
    pos.push(v * w, u * len * (1 - curl * .25 * u), curl * len * u * u - cup * w * (1 - v * v) * .9);
    c.copy(B).lerp(T, u * .85 + Math.abs(v) * .15); if (Q && Math.abs(v) < .2) c.lerp(Q, .7); c.toArray(col, col.length);
  }
  for (let i = 0; i < nu; i++) for (let j = 0; j < nv; j++) { const a = i * (nv + 1) + j, b = a + nv + 1; idx.push(a, a + 1, b, b, a + 1, b + 1); }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setAttribute('color', new THREE.Float32BufferAttribute(col, 3)); g.setIndex(idx); g.computeVertexNormals(); return g;
}
const mats = {};
// Surfaces painted by the GPU from the model's own shape: fur, fired clay, lacquered shell, damp skin, petal.
const NOISE = 'varying vec3 vO; float h3(vec3 p){p=fract(p*.3183+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));} float n3(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+vec3(1,1,1)),f.x),f.y),f.z);}\n';
const SKIN = {
  fur: ['float lum=dot(diffuseColor.rgb,vec3(.33)); float isF=smoothstep(.93,.8,lum)*smoothstep(.02,.07,lum); float hair=n3(vec3(vO.x*1.5,vO.y*.42,vO.z*1.5)+n3(vO*.5)*1.4); diffuseColor.rgb*=1.+(hair-.5)*.42*isF;', 'float vf=1.-clamp(dot(normalize(normal),normalize(vViewPosition)),0.,1.); outgoingLight+=diffuseColor.rgb*pow(vf,1.7)*.5*(.6+.8*hair);'],
  terra: ['float sp=n3(vO*1.7),big=n3(vO*.16+3.); diffuseColor.rgb*=.93+.16*big+.045*sin(vO.y*3.3+big*3.); diffuseColor.rgb=mix(diffuseColor.rgb,diffuseColor.rgb*.66,smoothstep(.8,.88,sp)*.55); diffuseColor.rgb=mix(diffuseColor.rgb,vec3(1.,.84,.7),smoothstep(-2.6,-.2,vO.y)*smoothstep(.6,-.4,vO.y)*(.12+.24*sp));', ''],
  gloss: ['', 'vec3 nv=normalize(normal); float hl=dot(nv,normalize(vec3(-.42,.62,.72))); outgoingLight+=vec3(1.)*(smoothstep(.93,.965,hl)*.5+smoothstep(.985,.992,dot(nv,normalize(vec3(.5,.42,.78))))*.3); outgoingLight+=diffuseColor.rgb*smoothstep(-.35,-.95,nv.y)*.35;'],
  damp: ['float mo=n3(vO*.28+7.); diffuseColor.rgb*=.93+.15*mo; diffuseColor.rgb*=1.-.1*smoothstep(.66,.74,n3(vO*.62));', 'vec3 nv=normalize(normal); outgoingLight+=vec3(1.)*smoothstep(.95,.985,dot(nv,normalize(vec3(-.4,.6,.72))))*.28; float vf=1.-clamp(dot(nv,normalize(vViewPosition)),0.,1.); outgoingLight+=diffuseColor.rgb*vec3(1.1,.8,.62)*vf*vf*.35;'],
  bell: ['float an=atan(vO.z,vO.x); float down=smoothstep(14.,-17.,vO.y); if(vO.y<12.){ diffuseColor.rgb*=1.-.2*pow(abs(cos(an*2.5)),26.)-.09*pow(abs(cos(an*12.5+n3(vO*.2)*1.5)),9.)*down; diffuseColor.rgb=mix(diffuseColor.rgb,vec3(1.,.9,.96),.35*smoothstep(-14.5,-18.,vO.y)); }', 'float vf=1.-clamp(abs(dot(normalize(normal),normalize(vViewPosition))),0.,1.); outgoingLight+=diffuseColor.rgb*(.1+.5*vf*vf);']
};
function surface(m, kind) {
  const [col, light] = SKIN[kind]; m.onBeforeCompile = s => { s.vertexShader = 'varying vec3 vO;\n' + s.vertexShader.replace('#include <begin_vertex>', '#include <begin_vertex>\n vO=position;'); s.fragmentShader = NOISE + s.fragmentShader.replace('#include <color_fragment>', '#include <color_fragment>\n' + col).replace('#include <opaque_fragment>', light + '\n#include <opaque_fragment>'); };
  m.userData.sway = (m.userData.sway || '') + kind; return m;
}
export function clay({ skin, ...o } = {}) { const k = JSON.stringify([skin, o]); return mats[k] ??= edgeLight((q => skin ? surface(q, skin) : q)(new THREE.MeshStandardMaterial({ vertexColors: true, roughness: .55, metalness: 0, userData: { shared: true }, ...o })), .55); }
export const two = o => clay({ side: THREE.DoubleSide, ...o });
export function mesh(g, m = clay(), cast = true, recv = true) { const o = new THREE.Mesh(g, m); o.castShadow = cast; o.receiveShadow = recv; return o; }

// ---------- buds ----------
export const KIND = {
  sky: { tip: '#dcf6ff', base: '#4aa9f0', deep: '#2a72c8', rim: '#e9f8ff', core: '#ffe58a', n: 5, tw: .9, gr: .16 },
  coral: { tip: '#ffb27a', base: '#ff3d2e', deep: '#b3131f', rim: '#fff0d2', core: '#ffd23f', n: 3, tw: 1.5, gr: .3 },
  power: { tip: '#f0ff9a', base: '#7ccb1f', deep: '#3f7d10', rim: '#faffd2', core: '#ffffff', n: 5, tw: 0, gr: .14 },
  bonus: { tip: '#ffd1ff', base: '#b44be8', deep: '#6a1da6', rim: '#ffe9ff', core: '#ffd95c', n: 8, tw: 0, gr: .18 },
  cream: { tip: '#fff6dc', base: '#f0c0a8', deep: '#a8607a', rim: '#ffffff', core: '#ffb84a', n: 5, tw: .9, gr: .16 } // scenery only, so no backdrop flower looks like a coral bud
};
export function budGeo(kind) {
  const k = KIND[kind], W = 22, H = 10, g = new THREE.SphereGeometry(8, W, H, 0, TAU, 0, Math.PI * .62) /* the back is never seen */; g.rotateX(Math.PI / 2); const p = g.attributes.position, sh = [];
  for (let i = 0; i < p.count; i++) {
    const x = p.getX(i), y = p.getY(i), z = p.getZ(i), th = Math.acos(Math.max(-1, Math.min(1, z / 8))), ph = Math.atan2(y, x), s = Math.abs(Math.cos(k.n * (ph + k.tw * th) / 2)), v = Math.pow(1 - s, 2.2) * Math.sin(th), q = 1 - k.gr * v;
    p.setXYZ(i, x * q, y * q, z * (kind === 'coral' ? 1.12 : 1) * q); sh.push([th, v]);
  }
  seam(g, W, H); paint(g, (x, y, z, i) => mix(k.tip, k.base, sh[i][0] / 1.15).lerp(C(k.deep), Math.min(.8, sh[i][1] * 1.1)));
  const parts = [g, paint(put(new THREE.TorusGeometry(7.9, 1.25, 5, 22), 0, 0, -1), k.rim)];
  for (let i = 0; i < 5; i++) parts.push(put(blade(6.5, 2.6, { curl: -.25, tip: '#86cf5a', base: '#3b8a3c', nu: 5, nv: 2 }), Math.sin(i / 5 * TAU) * 5, Math.cos(i / 5 * TAU) * 5, -5, 0, 0, -i / 5 * TAU));
  if (kind === 'power') { const s = new THREE.Shape(); for (let i = 0; i < 10; i++) { const a = i / 10 * TAU + Math.PI / 2, r = i % 2 ? 2.2 : 5; s[i ? 'lineTo' : 'moveTo'](Math.cos(a) * r, Math.sin(a) * r); } parts.push(paint(put(new THREE.ExtrudeGeometry(s, { depth: 1.6, bevelSize: .5, bevelThickness: .6, bevelSegments: 2 }), 0, 0, 6.4), '#ffffff')); }
  if (kind === 'bonus') parts.push(paint(put(new THREE.OctahedronGeometry(3.6), 0, 0, 7.6, 0, 0, 0, 1, 1.15, .8), '#ffd23f'));
  return merge(parts);
}
export function flowerGeo(k, r = 15, n = 6, layers = 2) {
  const fine = r > 18 ? 1 : 0;
  const parts = [];
  for (let l = 0; l < layers; l++) for (let i = 0; i < n; i++) {
    const a = (i + l * .5) / n * TAU, L = r * (1 - l * .3);
    parts.push(put(blade(L, L * (2.3 / n + .06), { curl: .16 + l * .3, cup: .35, point: 1.5, round: .5, tip: k.tip, base: l ? k.base : mix(k.base, k.deep, .3), nu: 7 + fine * 11, nv: 3 + fine * 5 }), 0, 0, l * 1.6 * r / 15, 0, 0, -a));
  }
  parts.push(paint(put(sph(r * .24, 10 + fine * 6, 6 + fine * 4), 0, 0, r * .16, 0, 0, 0, 1, 1, .8), (x, y) => mix(k.core, '#e58a1c', Math.hypot(x, y) / (r * .24) * .75)));
  for (let i = 0; i < 9; i++) parts.push(paint(put(sph(r * .042, 5 + fine, 3 + fine * 2), Math.cos(i / 9 * TAU) * r * .27, Math.sin(i / 9 * TAU) * r * .27, r * .3), k.core));
  return merge(parts);
}
export function podGeo(kind, lit) { // built for half-length 17; stretched per instance
  const k = KIND[kind], g = sph(1, 22, 10), bump = kind === 'coral' ? .16 : .04; g.rotateZ(Math.PI / 2); const p = g.attributes.position;
  for (let i = 0; i < p.count; i++) { const x = p.getX(i), w = 5.6 * Math.pow(Math.max(0, 1 - x * x), .28) * (1 + bump * Math.cos(x * 9.4)) * (1 - .35 * Math.pow(Math.abs(x), 5)); p.setXYZ(i, x * 16.6, p.getY(i) * w, p.getZ(i) * w); }
  g.computeVertexNormals(); paint(g, (x, y, z) => mix(k.tip, k.base, (6 - y) / 9).lerp(C(k.deep), Math.abs(y) < .9 && z > 0 && Math.abs(x) < 14 ? .5 : 0));
  const parts = [g, paint(put(sph(1, 20, 6), 0, 0, -1.5, 0, 0, 0, 18, 6.6, 1.6), k.rim)];
  if (!lit) for (const e of [-1, 1]) for (const [a, l, w] of [[0, 8.5, 2.6], [.62, 6.6, 2], [-.62, 6.6, 2]]) parts.push(put(blade(l, w, { curl: -.12, cup: .5, tip: '#a4de6a', base: '#3b8a3c', nu: 4, nv: 2 }), e * 19.5, 0, 1.2, 0, 0, e * Math.PI / 2 + a * e));
  if (lit) for (const s of [-1, 1]) parts.push(put(flowerGeo(k, 9, 5, 2), s * 8, 0, 5, 0, 0, s * .5));
  else if (kind === 'power' || kind === 'bonus') parts.push(paint(put(new THREE.OctahedronGeometry(3), 0, 0, 5.5), kind === 'power' ? '#fff' : '#ffd23f'));
  return merge(parts);
}
export const petalGeo = () => blade(1.9, .75, { curl: .35, tip: '#fff', base: '#fff', nu: 4, nv: 2 }).translate(0, -.9, 0);

// ---------- characters ----------
const blob = (col, x, y, z, sx, sy = sx, sz = sx, rz = 0, a = 22, b = 16) => paint(put(sph(1, a, b), x, y, z, 0, 0, rz, sx, sy, sz), col);
// a flat round spot lying on an egg-shaped body: centre y, radii, then the spot's place and size
const dab = (col, cy, a, b, d, x, y, r, k = 1) => { const q = Math.sqrt(Math.max(.02, 1 - (x / a) ** 2 - ((y - cy) / b) ** 2)), n = new Vector3(x / a / a, (y - cy) / b / b, q / d).normalize(), g = paint(sph(1, 16, 8), col); g.scale(r, r * k, r * .2); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new Vector3(0, 0, 1), n)); return g.translate(x, y, q * d); };
const eyes = (x, y, z, r, look = .15) => [blob('#ffffff', x, y, z, r, r * 1.08, r * .8), blob('#241a30', x + r * look, y - r * .05, z + r * .5, r * .56, r * .66, r * .45), blob('#ffffff', x + r * (look - .22), y + r * .28, z + r * .92, r * .2, r * .2, r * .12, 0, 8, 6)];
const smile = (x, y, z, r, col = '#241a30') => paint(put(new THREE.TorusGeometry(r, r * .15, 6, 14, Math.PI * .8), x, y, z, 0, 0, Math.PI * 1.1), col);
const G = (...ms) => { const g = new THREE.Group(); g.add(...ms); return g; };
const lathe = (pts, seg = 36) => new THREE.LatheGeometry(pts.map(p => new THREE.Vector2(...p)), seg);

export function potGeo(R, H, c1, c2, band = true) { // rim at y=0, open top
  const g = lathe([[0, -H], [R * .62, -H], [R * .66, -H + 1], [R * .84, -H * .34], [R * .84, -H * .32], [R, -H * .32], [R + 1.4, -H * .25], [R + 1.4, -1.4], [R, 0], [R - 3, -.6], [R - 5, -H * .3], [R * .7, -H * .5], [0, -H * .5]]);
  paint(g, (x, y) => y > -H * .33 ? C(c1) : mix(c2, c1, (y + H) / H)); const parts = [g];
  if (band) for (let i = 0; i < 18; i++) { const a = i / 18 * TAU, q = i % 2; parts.push(paint(put(sph(R * (q ? .06 : .1), 12, 8), Math.sin(a) * R * .755, -H * .64, Math.cos(a) * R * .755, 0, a, 0, 1, 1, .3), q ? '#ffd23f' : '#fff0d6')); }
  return merge(parts);
}
// closed eyelids, shown for a moment now and then
export function lids(list, col) { return mesh(merge(list.flatMap(([x, y, z, q]) => [blob(col, x, y, z, q * 1.12, q * 1.16, q * 1.04), paint(put(new THREE.TorusGeometry(q * .62, q * .12, 6, 12, Math.PI * .8), x, y + q * .22, z + q * 1.12, 0, 0, Math.PI * 1.1), '#2a1c30')])), clay({ roughness: .35 }), false, false); }
const LIDS = [[5.6, 2.5, 12.2, 4.6, '#ffcf45'], [4, 5.6, 9.4, 3.8, '#fff3e0'], [5, 7.5, 10.5, 4.2, '#31528c'], [8.5, 8.8, 5.4, 5, '#8fd454'], [4.6, 8.6, 11, 4, '#573048'], [5.4, 4, 11.6, 4, '#96745c'], [6.5, 11, 5, 4.6, '#ff8f62'], [5.6, 1.5, 11.4, 4.2, '#f4b87c'], [4.8, .5, 11.2, 4, '#f6d8c4'], [5.2, 2.5, 11.8, 4.4, '#7a62b0'], [5.7, 1.9, 12, 4.1, '#2a2838']];
export const blinking = (t, seed) => { const u = (t + seed * 1.37) % (3.1 + seed % 3 * .7); return u < .13 || (seed % 2 === 1 && u > .24 && u < .34); };
export function snail() {
  const skin = (x, y) => mix('#f2a65a', '#ffe0a8', (y + 4) / 34);
  const foot = paint(taper([[-48, 2.5, 0], [-30, 5, 0], [0, 6, 0], [24, 6, 0], [38, 9, 0], [44, 20, 0], [47, 28, 0]], [1, 5.5, 8, 8.5, 9.5, 9, 9.5], 34, 16, 1.25), skin);
  const p = foot.attributes.position; for (let i = 0; i < p.count; i++) if (p.getY(i) < 0) p.setY(i, 0); foot.computeVertexNormals();
  const frill = []; for (let i = 0; i < 26; i++) { const u = i / 25, w = Math.sin(Math.PI * Math.min(1, u * 1.15 + .02)); for (const s of [-1, 1]) frill.push(blob(i % 2 ? '#ffd08c' : '#f3a968', -40 + u * 78, 1.7, s * (3 + 7.6 * Math.pow(Math.max(0, w), .5)), 2.5, 1.7, 2.3, 0, 8, 6)); }
  const mug = [...[[52, 33.5, 5, 1.1], [48.5, 35.5, 5.4, .8], [44, 34, 7.2, 1]].map(([x, y, z, q]) => blob('#f0a860', x, y, z, q, q, q * .5, 0, 8, 6)), blob('#ff9e85', 53, 23, 8, 2.8, 2, 1.4), blob('#ff9e85', 41, 23, 10, 2.8, 2, 1.4), smile(48, 23.5, 10.4, 4)].map(q => q.translate(-47, -27, 0)), head = [...frill, blob('#ffdfa6', 47, 27, 0, 11.5, 11, 11)];
  const body = mesh(merge([foot, ...head]), clay({ roughness: .38, skin: 'damp' })), pot = mesh(potGeo(34, 26, '#ff8a55', '#c24a30'), clay({ roughness: .7, side: THREE.DoubleSide, skin: 'terra' })); pot.position.y = 31;
  const stalks = [-5, 7].map((dx, i) => { const s = G(mesh(merge([paint(taper([[0, 0, 0], [dx * .2, 8, 0], [dx * .45, 15, 0]], [2.4, 1.7, 1.7], 8, 8), '#ffd79a'), ...eyes(dx * .45, 18, 1, 5, .3)]), clay({ roughness: .25 }))); const lid = lids([[dx * .45, 18, 1, 5]], '#ffd79a'); lid.visible = false; s.add(lid); s.userData.lid = lid; s.position.set(46 + dx * .7, 33, i ? 3 : -1); return s; });
  const face = mesh(merge(mug), clay({ roughness: .4 }), false); face.position.set(47, 27, 0); // turns on its own, so it can keep looking at the player
  const g = G(body, face, pot, ...stalks); g.userData = { stalks, pot, body, face }; return g;
}
const wing = (len, wid, tip, base, o = {}) => mesh(blade(len, wid, { curl: .1, cup: .1, point: 1.2, tip, base, nu: 8, nv: 4 }), two({ roughness: .2, transparent: true, opacity: .82, ...o }), false, false);
export function gardener(i) {
  let g; const u = {};
  if (i === 0) {
    const b = sph(1, 40, 44); put(b, 0, -2, 0, 0, 0, 0, 16, 14.5, 14.5); paint(b, (x, y) => y < -11.5 || (y < -5 && y > -8.6) ? C('#4f2d1e') : mix('#ffb21f', '#ffe06a', (y + 6) / 16));
    const ruff = []; for (let i = 0; i < 22; i++) { const a = i / 22 * TAU; ruff.push(blob(i % 2 ? '#fff0c0' : '#ffdf80', Math.sin(a) * 9.4, 8.6 + Math.cos(i * 2.3) * .5, Math.cos(a) * 8.6, 2.5, 2.1, 2.5, 0, 8, 6)); }
    g = G(mesh(merge([b, ...ruff, blob('#4f2d1e', 0, -16.6, 0, 2, 2.4, 2), ...eyes(-5.6, 2.5, 12.2, 4.6), ...eyes(5.6, 2.5, 12.2, 4.6), smile(0, -1.2, 14.4, 2.7), blob('#ff8f6a', -10.5, -1.5, 10.5, 2.4, 1.6, 1), blob('#ff8f6a', 10.5, -1.5, 10.5, 2.4, 1.6, 1),
      ...[-1, 1].flatMap(s => [paint(taper([[s * 4.5, 11, 3], [s * 6, 17, 4], [s * 11, 19, 5]], [.9, .9, .9], 8, 6), '#4f2d1e'), blob('#ff4c3c', s * 11.5, 19.3, 5, 2.6)])]), clay({ roughness: .5, skin: 'fur' })));
    u.wings = [-1, 1].map(s => { const w = wing(23, 9, '#ffffff', '#bfe9ff'); w.position.set(s * 8, 8, -5); w.userData.s = s; g.add(w); return w; }); u.flap = [38, .35, -1.05];
  } else if (i === 1) {
    g = G(mesh(merge([blob('#fff3e0', 0, -7, 0, 7.5, 12.5, 7.5), blob('#fffaf0', 0, 5, 2, 10, 9, 9), ...[0, 1, 2, 3, 4, 5, 6].map(k => blob('#ffe3c4', Math.cos(k / 7 * TAU) * 6.5, -2, Math.sin(k / 7 * TAU) * 6.5, 3.6)), ...eyes(-4, 5.6, 9.4, 3.8), ...eyes(4, 5.6, 9.4, 3.8), smile(0, 2.4, 10.8, 2), ...[-1, 1].map(s => put(blade(13, 3, { tip: '#cdb0f5', base: '#8f6bd0', curl: .3, nu: 6, nv: 2 }), s * 3, 12, 2, 0, 0, -s * .7)), ...[-1, 1].map(s => blob('#ffb0c0', s * 7.4, 2.6, 8.4, 1.9, 1.3, .8)), ...[-11, -15].map(y => paint(put(new THREE.TorusGeometry(y < -12 ? 5.4 : 7, .7, 6, 22), 0, y, 0, Math.PI / 2), '#e8c8a0'))]), two({ roughness: .8, skin: 'fur' })));
    u.wings = [-1, 1].map(s => { const w = G(...[[25, 12, -.95], [18, 9, -2.05]].map(([l, d, a]) => { const m = wing(l, d, '#efe2ff', '#a27fe6', { opacity: 1, transparent: false, roughness: .6 }); m.rotation.z = a; return m; }), mesh(merge([blob('#6d46b8', 14, 9, 1.3, 4, 4, .8), blob('#ffe08a', 14, 9, 1.9, 2, 2, .8), ...[[19, 14, 1.5], [21, 9.5, 1.3], [19.5, 5, 1.2], [10, -8, 1.6], [13, -11, 1.1]].map(([x, y, q]) => blob('#fff4ff', x, y, 1.6, q, q, .5, 0, 8, 6))]), clay(), false)); w.scale.x = s; w.position.set(s * 4, 0, -3); w.userData.s = s; g.add(w); return w; }); u.flap = [5, .55, 0];
  } else if (i === 2) {
    const sh = sph(1, 28, 20); put(sh, 0, -5, 0, 0, 0, 0, 16, 14.5, 13); paint(sh, (x, y, z) => Math.abs(x) < .8 && z > 0 ? C('#12305e') : mix('#1f58b8', '#5fd2f0', (y + 8) / 16));
    g = G(mesh(merge([sh, ...[-1, 1].flatMap(s => [[6.5, 1], [10.5, -4], [7.5, -9.5]].map(([x, y], k) => dab('#ffd76a', -5, 16, 14.5, 13, s * x, y, 1.9 - k * .25))), blob('#1a3158', 0, 7, 3, 11.5, 9, 9.5), ...eyes(-5, 7.5, 10.5, 4.2), ...eyes(5, 7.5, 10.5, 4.2), smile(0, 3.4, 12, 2.4, '#ffffff'), paint(taper([[0, 13, 5], [1, 19, 8], [6, 25, 9]], [3.4, 2.4, .5], 10, 10), '#ffbd3a'), ...[-1, 1].flatMap(s => [-3, -9, -14].map((y, k) => paint(taper([[s * 13, y, 4], [s * 19, y + 1 - k, 5], [s * 22, y - 5, 6]], [1.5, 1.3, 1], 6, 6), '#1a3158')))]), clay({ roughness: .18, metalness: .15, skin: 'gloss' })));
  } else if (i === 3) {
    const f = (x, y) => mix('#3f9a34', '#a8e65a', (y + 14) / 26);
    g = G(mesh(merge([blob(f, 0, -5, 0, 17, 12.5, 13), blob('#eefac4', 0, -9, 6, 11.5, 7.5, 8.5), ...[-1, 1].flatMap(s => [blob(f, s * 14, -13, 3, 8, 5, 8), blob(f, s * 8.5, 8, 1, 7.4), ...eyes(s * 8.5, 8.8, 5.4, 5), blob('#ff9a86', s * 12, -3, 10, 2.7, 1.8, 1)]), smile(0, -1, 12.7, 6.4), ...[[-3.6, 3.2, 2.2], [2.6, 4.4, 1.6], [6.6, 1.6, 1.5], [-8.6, .2, 1.4]].map(([x, y, q]) => dab('#3f9a3c', -5, 17, 12.5, 13, x, y, q)), blob('#2c6a2c', -1.5, -.4, 12.4, .5, .4, .4, 0, 6, 5), blob('#2c6a2c', 1.5, -.4, 12.4, .5, .4, .4, 0, 6, 5), ...[-1, 1].flatMap(s => [-1, 0, 1].map(k => blob('#c8f07c', s * 14 + k * 3.6, -16.4, 9, 1.9, 1.5, 2, 0, 8, 6)))]), clay({ roughness: .22, skin: 'damp' })));
  } else if (i === 6) { // Coco the crab
    const f = (x, y) => mix('#e84a34', '#ffb27a', (y + 14) / 20);
    g = G(mesh(merge([blob(f, 0, -5, 0, 17, 10.5, 12), ...[-1, 1].flatMap(s => [paint(taper([[s * 6, 2, 4], [s * 6.5, 9, 5]], [1.6, 1.5], 5, 8), '#ff9a68'), ...eyes(s * 6.5, 11, 5, 4.6), blob('#ff7a8a', s * 10.5, -5.5, 9, 2.6, 1.7, 1), ...[0, 1, 2].map(k => paint(taper([[s * 13, -9, 2 - k * 3], [s * 19, -8 - k * 2, 2 - k * 3], [s * 21, -16, 3 - k * 3]], [1.7, 1.5, .8], 6, 6), '#e85a3c'))]), smile(0, -3.6, 11.6, 5), ...[[-3, 2.6, 1.7], [3.4, 2.9, 1.3], [-8.6, .6, 1.4], [9.6, -.4, 1.6], [.4, 4.4, 1]].map(([x, y, q]) => dab('#ffe2c0', -5, 17, 10.5, 12, x, y, q))]), clay({ roughness: .25, skin: 'gloss' })));
    u.wings = [-1, 1].map(s => { const w = mesh(merge([paint(taper([[0, 0, 0], [s * 6, 4, 2], [s * 7, 10, 3]], [2, 1.8, 2], 6, 8), '#ff8a5c'), put(blob('#ff6a48', 0, 0, 0, 5.4, 6.6, 4.2), s * 7, 14, 3), put(blob('#ffb890', 0, 0, 0, 2.4, 4.6, 2.6), s * 3, 18, 3.4, 0, 0, s * .5)])); w.position.set(s * 14, -4, 2); w.userData.s = s; g.add(w); return w; }); u.flap = [4, .12, -.05];
  } else if (i === 7) { // Fenn the fennec fox
    const f = (x, y) => mix('#d98a4c', '#ffd09a', (y + 14) / 26), ear = s => [put(blade(25, 9.5, { curl: .12, cup: .55, point: .75, tip: '#e89a58', base: '#ffc48c', nu: 10, nv: 6 }), s * 7, 6, -1, -.08, 0, -s * .62), put(blade(20, 6.4, { curl: .12, cup: .5, point: .75, tip: '#ffb8a0', base: '#ffe4d4', nu: 8, nv: 4 }), s * 7.4, 7.5, 1.6, -.08, 0, -s * .62)];
    g = G(mesh(merge([blob(f, 0, -3, 0, 15, 13, 13), blob('#fff3e2', 0, -7.5, 6.5, 8.6, 6, 7.4), blob('#fff3e2', -9, -4.5, 7, 4.6, 4.4, 4), blob('#fff3e2', 9, -4.5, 7, 4.6, 4.4, 4), blob('#3a2430', 0, -4, 14.2, 2.2, 1.6, 1.3), ...eyes(-5.6, 1.5, 11.4, 4.2), ...eyes(5.6, 1.5, 11.4, 4.2), smile(0, -6.4, 13.8, 2.3), blob('#ff9a86', -11, -3, 9, 2.2, 1.5, .8), blob('#ff9a86', 11, -3, 9, 2.2, 1.5, .8), ...[-1, 1].flatMap(ear), ...[-1, 1].map(s => blob('#fff3e2', s * 6, -15.5, 6, 3.6, 2.6, 4.4)), ...[-.4, 0, .4].map(a => put(blade(7.5, 2, { tip: '#ffe8c8', base: '#e8a468', curl: -.3, nu: 5, nv: 2 }), 0, 8.4, 4, .35, 0, a)), ...[-1, 1].map(s => paint(taper([[s * 3.2, 6.4, 11.4], [s * 5.8, 7.5, 10.6], [s * 8, 6.6, 9.6]], [.5, .7, .4], 6, 5), '#b8703c'))]), two({ roughness: .75, skin: 'fur' })));
    u.wings = [1].map(s => { const w = mesh(merge([paint(taper([[0, 0, 0], [9, 2, -2], [16, 9, -3], [17, 18, -2]], [2.4, 5, 6, 1.4], 14, 12), (x, y) => y > 12 ? C('#fff3e2') : mix('#d98a4c', '#ffc890', y / 12))]), clay({ roughness: .75, skin: 'fur' })); w.position.set(9, -11, -6); w.userData.s = s; g.add(w); return w; }); u.flap = [5, .3, 0];
  } else if (i === 10) { // Bao the panda, with a bamboo sprig
    const ink = (x, y) => mix('#1c1a2a', '#4a4860', (y + 16) / 30);
    g = G(mesh(merge([blob((x, y) => mix('#d8d4e0', '#ffffff', (y + 12) / 18), 0, 0, 0, 16, 13.6, 13, 0, 40, 30), blob('#ffffff', 0, -5, 7, 9, 6.6, 7), ...[-1, 1].flatMap(s => [blob(ink, s * 11.5, 11.5, -1, 5.6, 5.6, 3.6), blob('#6a6480', s * 11.5, 11.2, 1.8, 3, 3, 1.4), put(blob('#2a2838', 0, 0, 0, 4.9, 6, 2.8), s * 6.2, 1.4, 10.4, 0, s * .4, s * .5), ...eyes(s * 5.7, 1.9, 12, 3.7), blob('#ffb0bc', s * 10.4, -4.4, 9, 2.4, 1.6, .9), blob(ink, s * 9, -14, 5, 5.4, 3.8, 5.6), blob('#ff9ab0', s * 9, -14.4, 10, 2, 1.5, .8)]), blob('#1c1a2a', 0, -2.6, 14, 2.3, 1.6, 1.3), smile(0, -5.2, 13.6, 2.6)]), two({ roughness: .8, skin: 'fur' })));
    u.wings = [1].map(s => { const w = mesh(merge([paint(taper([[0, -4, 0], [3, 8, 0], [5, 20, -1]], [1.7, 1.5, 1.2], 8, 8), (x, y) => Math.abs(y % 8) < 1 ? C('#3a8a3a') : mix('#5aa83e', '#b8e86a', (y + 4) / 22)), ...[[4, 14, -.9], [5, 19, .5], [3.4, 9, -1.5]].map(([x, y, a]) => put(blade(12, 3, { curl: .3, tip: '#c8f07a', base: '#4aa04a', nu: 6, nv: 2 }), x, y, 0, 0, 0, a)), blob('#26243a', 0, -4, 1, 4.4, 4, 4)]), two({ roughness: .6 })); w.position.set(14, -6, 7); w.userData.s = s; g.add(w); return w; }); u.flap = [3, .16, 0];
  } else if (i === 9) { // Kiko the bat
    const f = (x, y) => mix('#5a4494', '#a890e0', (y + 14) / 26), ear = s => [put(blade(17, 6.6, { curl: .15, cup: .5, point: .9, tip: '#6a52a8', base: '#8f78cc', nu: 8, nv: 5 }), s * 6.5, 8, 0, -.05, 0, -s * .38), put(blade(13, 4.2, { curl: .15, cup: .45, point: .9, tip: '#ff9ec0', base: '#ffc8d8', nu: 7, nv: 3 }), s * 6.7, 9, 1.7, -.05, 0, -s * .38)];
    g = G(mesh(merge([blob(f, 0, -2, 0, 14, 13.5, 12.5, 0, 40, 30), blob('#e8dcff', 0, -8, 5.6, 8.4, 6.4, 7.4), ...eyes(-5.2, 2.5, 11.8, 4.4), ...eyes(5.2, 2.5, 11.8, 4.4), blob('#ff8fb0', 0, -1.4, 12.8, 1.7, 1.3, 1), smile(0, -4, 12.4, 2.6), ...[-1, 1].map(s => paint(put(new THREE.ConeGeometry(.8, 2.2, 6), s * 1.6, -6.6, 13, Math.PI), '#ffffff')), blob('#ff9ec0', -9, -2.5, 8.8, 2.2, 1.5, .8), blob('#ff9ec0', 9, -2.5, 8.8, 2.2, 1.5, .8), ...[-1, 1].flatMap(ear), ...[-1, 1].map(s => blob('#4a3680', s * 4, -15, 4, 2.4, 2, 3.4)), ...[-.35, 0, .35].map(a => put(blade(7, 2.2, { tip: '#c8b4f4', base: '#8a72c8', curl: -.3, nu: 5, nv: 2 }), 0, 10, 4, .3, 0, a))]), two({ roughness: .78, skin: 'fur' })));
    u.wings = [-1, 1].map(s => { const sh = new THREE.Shape(); sh.moveTo(0, 5); sh.quadraticCurveTo(9, 15, 23, 13); sh.quadraticCurveTo(20, 7, 21, 1); sh.quadraticCurveTo(16, 3, 14, -3); sh.quadraticCurveTo(9, 1, 6, -6); sh.quadraticCurveTo(3, -4, 0, -5); const m = mesh(merge([paint(new THREE.ShapeGeometry(sh, 8), (x, y) => mix('#ff9ec8', '#7458b8', x / 20)), ...[[23, 13], [21, 1], [14, -3]].map(([x, y]) => paint(taper([[0, 4, .4], [x * .5, y * .5 + 5, .8], [x, y, .3]], [1.1, .9, .4], 10, 6), '#5a4494'))]), two({ roughness: .6 }), false), w = G(m); w.scale.x = s; w.position.set(s * 10, 0, -2); w.userData.s = s; g.add(w); return w; }); u.flap = [9, .5, 0];
  } else if (i === 8) { // Tilly the lamb
    const f = (x, y) => mix('#e8b8a0', '#ffe8d8', (y + 12) / 20), curl = []; for (let k = 0; k < 46; k++) { const y = 1 - 2 * (k + .5) / 46, q = Math.sqrt(1 - y * y), a = k * 2.4, x = Math.cos(a) * q, z = Math.sin(a) * q; if (z > .3 && y < .52) continue; curl.push(blob((u, v) => mix('#c8b8e8', '#ffffff', (v + 14) / 22), x * 12.5, 1 + y * 12.5, z * 10 - 2, 5.2 + k % 3 * .7, 4.8 + k % 2 * .6, 4.8, 0, 12, 9)); }
    g = G(mesh(merge([...curl, blob('#fffaf4', 0, 0, -2, 14, 13, 11), blob(f, 0, -2.5, 3, 11, 10.5, 9.6), blob('#fff2ea', 0, -7, 9, 5.8, 4.4, 4.6), ...eyes(-4.8, .5, 11.2, 4), ...eyes(4.8, .5, 11.2, 4), blob('#d87a86', 0, -5.2, 13.4, 1.7, 1.1, .8), smile(0, -7.2, 13, 2), blob('#ff9e9a', -8.2, -4, 9, 2.2, 1.5, .8), blob('#ff9e9a', 8.2, -4, 9, 2.2, 1.5, .8), ...[[-5, 12.5, 7, 4.4], [0, 14.5, 8, 5], [5, 12.5, 7, 4.4], [-1.5, 10.6, 10.4, 3.6], [3, 10.4, 10, 3.2]].map(([x, y, z, q]) => blob((u, v) => mix('#ddd0f4', '#ffffff', (v - 6) / 8), x, y, z, q, q * .92, q, 0, 12, 9)), ...[-1, 1].map(s => blob('#6a5060', s * 5.5, -15, 5, 2.6, 2.8, 3))]), clay({ roughness: .85 })));
    u.wings = [-1, 1].map(s => { const w = mesh(merge([blade(12, 4.4, { curl: .3, cup: .4, point: .8, tip: '#f0c8b4', base: '#ffe8dc', nu: 7, nv: 4 }), put(blade(9, 2.6, { curl: .3, cup: .4, point: .8, tip: '#ff9e9a', base: '#ffc4b8', nu: 6, nv: 3 }), 0, 1, .7)]), two({ roughness: .8 }), false); w.position.set(s * 10, 3, 4); w.userData.s = s; g.add(w); return w; }); u.flap = [3, .15, -1.9];
  } else if (i === 5) { // Wren the robin
    const f = (x, y, z) => Math.hypot(x, y + 5) < 11.5 && z > 2 ? mix('#ff5a2c', '#ffa25a', (y + 14) / 20) : mix('#6a4a3a', '#a98468', (y + 14) / 30);
    g = G(mesh(merge([blob(f, 0, -2, 0, 15.5, 15.5, 14.5, 0, 52, 44), ...[-1, 1].map(s => blob('#ffb0a0', s * 9.6, -.6, 10.6, 2.2, 1.5, .8)), blob('#fff3e0', 0, -13, 4, 9, 5, 9), ...eyes(-5.4, 4, 11.6, 4), ...eyes(5.4, 4, 11.6, 4), paint(put(new THREE.ConeGeometry(2.8, 7, 12), 0, .4, 16.5, Math.PI / 2 + .15), '#ffc23a'), ...[-1, 1].map(s => paint(taper([[s * 5, -15, 3], [s * 5, -20, 3], [s * 6, -21, 8]], [1, 1, 1], 6, 6), '#e8963a')), ...[-.35, 0, .35].map(a => put(blade(9, 2.4, { tip: '#b89478', base: '#6a4a3a', curl: -.4, nu: 5, nv: 2 }), 0, 12, 0, 0, 0, a))]), two({ roughness: .8, skin: 'fur' })));
    u.wings = [-1, 1].map(s => { const w = mesh(merge([blade(20, 8, { curl: .15, cup: .3, point: .8, tip: '#5a3d30', base: '#8f6a54', nu: 8, nv: 4 }), ...[-.42, 0, .42].map((a, k) => put(blade(12 - Math.abs(a) * 5, 2.8, { curl: .15, cup: .35, point: .7, tip: '#d8b090', base: '#8f6a54', nu: 6, nv: 2 }), a * 5, 3, 1.4, 0, 0, -a * .8))]), two({ roughness: .75, skin: 'fur' }), false); w.position.set(s * 12, 4, -1); w.userData.s = s; g.add(w); return w; }); u.flap = [9, .25, -2.2];
  } else { // Pim the ladybird
    const sh = sph(1, 30, 22); put(sh, 0, -4, 0, 0, 0, 0, 16.5, 14.5, 13.5); paint(sh, (x, y, z) => Math.abs(x) < .8 && z > 0 ? C('#2b1626') : mix('#d42a4f', '#ff7d8c', (y + 8) / 18));
    g = G(mesh(merge([sh, ...[-1, 1].flatMap(s => [[8.4, .6, 3], [6, -9.4, 2.7], [12.8, -7, 2.2]].map(([x, y, q]) => dab('#2b1626', -4, 16.5, 14.5, 13.5, s * x, y, q))), ...[-1, 1].map(s => dab('#fff0e0', 8, 10.5, 8.5, 9, s * 7.4, 11.4, 1.7)), blob('#2b1626', 0, 8, 4, 10.5, 8.5, 9), ...eyes(-4.6, 8.6, 11, 4), ...eyes(4.6, 8.6, 11, 4), smile(0, 4.6, 12.6, 2.3, '#ffffff'), ...[-1, 1].flatMap(s => [paint(taper([[s * 4, 14, 4], [s * 6, 20, 5], [s * 10, 22, 6]], [.9, .8, .8], 8, 6), '#2b1626'), blob('#ffd95c', s * 10.5, 22.4, 6, 2.4)])]), clay({ roughness: .2, skin: 'gloss' })));
  }
  const [lx, ly, lz, lr, lc] = LIDS[i]; u.lid = lids([[-lx, ly, lz, lr], [lx, ly, lz, lr]], lc); u.lid.visible = false; u.seed = i + 1; g.add(u.lid);
  g.userData = u; return g;
}
const facet = (g, col) => { const q = (g.index ? g.toNonIndexed() : g); q.computeVertexNormals(); return paint(q, col); };
// a clump of six-sided crystals, base at 0
export function crystals(a, b, r, n = 5) { const L = []; for (let i = 0; i < n; i++) { const h = i ? 26 + r() * 40 : 84, w = i ? 6 + r() * 5 : 12, t = i ? (i % 2 ? 1 : -1) * (.18 + r() * .5) : (r() - .5) * .16, x = i ? (i % 2 ? 1 : -1) * (5 + r() * 14) : 0; for (const q of [facet(new THREE.CylinderGeometry(w * .86, w, h, 6).translate(0, h / 2, 0), (u, v) => mix(b, a, v / 90)), facet(new THREE.ConeGeometry(w * .86, w * 1.5, 6).translate(0, h + w * .75, 0), (u, v) => mix(a, '#ffffff', .25 + (v - h) / (w * 4)))]) L.push(put(q, x, -4, (i % 3 - 1) * 6, (r() - .5) * .3, r(), -t)); } return merge(L.map(q => { q.deleteAttribute('uv'); return q; })); }
export function prism() { // the gem that splits a drop in three
  const hue = ['#ff3a78', '#ff9a1a', '#7ad830', '#10c0d8', '#4a62ff', '#c040ff'], g = facet(new THREE.LatheGeometry([[0, -20], [12.5, -5], [12.5, 5], [0, 20]].map(p => new THREE.Vector2(...p)), 6), (x, y, z) => { const a = (Math.atan2(z, x) / TAU + 1) % 1 * 6; return mix(hue[Math.floor(a) % 6], '#ffffff', .04 + Math.max(0, y) / 60); });
  return mesh(g, new THREE.MeshStandardMaterial({ vertexColors: true, flatShading: true, roughness: .3, transparent: true, opacity: .94, emissive: '#8a70ff', emissiveIntensity: .3, envMapIntensity: .35 }), false, false);
}
export function ferry() { // a small sleepy cloud that carries drops; it opens its eyes for a passenger
  const w = (x, y) => mix('#a8b8f0', '#ffffff', (y + 15) / 17), g = mesh(merge([[0, -2, 0, 17, 13, 12], [-16, -5, 0, 12, 9.5, 10], [16, -5, 0, 12, 9.5, 10], [-27, -8, 0, 7.5, 6, 7], [27, -8, 0, 7.5, 6, 7], [-8, 4, -4, 10, 8, 8], [9, 3, -4, 9, 7.5, 8], [0, -10, 2, 24, 5.5, 9]].map(([x, y, z, a, b, c]) => blob(w, x, y, z, a, b, c, 0, 18, 12)).concat([blob('#ffb0b8', -11, -7, 10.5, 3, 1.9, 1), blob('#ffb0b8', 11, -7, 10.5, 3, 1.9, 1), smile(0, -5.6, 12.4, 2.4, '#4a4a80')])), clay({ roughness: .95, emissive: '#8898e0', emissiveIntensity: .18 }));
  const shut = mesh(merge([-6, 6].map(x => paint(put(new THREE.TorusGeometry(2.4, .55, 6, 12, Math.PI * .8), x, -2, 12, 0, 0, Math.PI * 1.1), '#4a4a80'))), clay(), false, false), open = mesh(merge([...eyes(-6, -2, 10.6, 3.2, 0), ...eyes(6, -2, 10.6, 3.2, 0)]), clay({ roughness: .3 }), false, false);
  const o = G(g, shut, open); o.userData = { shut, open }; return o;
}
export function firefly() { // a visitor with a lantern for a tail
  const body = mesh(merge([blob('#4a3458', 0, 2.5, 0, 4.2, 4.6, 4.2), blob('#6a4a78', 0, 7, 1, 4.6, 4.2, 4.2), ...eyes(-2.1, 7.4, 4.3, 2.1), ...eyes(2.1, 7.4, 4.3, 2.1), ...[-1, 1].flatMap(s => [paint(taper([[s * 1.5, 10, 1], [s * 2.6, 13.5, 2], [s * 5, 14.5, 2]], [.45, .4, .4], 6, 5), '#4a3458'), blob('#ffe07a', s * 5.2, 14.6, 2, 1.1)])]), clay({ roughness: .4 }), false);
  const lamp = mesh(paint(put(sph(1, 20, 16), 0, -4, 0, 0, 0, 0, 4.8, 6, 4.8), (x, y) => mix('#ffae2a', '#fff6b8', (y + 9) / 8)), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: .3, emissive: '#ffc02a', emissiveIntensity: 1.1 }), false, false);
  const g = G(body, lamp); g.userData.wings = [-1, 1].map(s => { const w = wing(15, 5.5, '#ffffff', '#fff0b0'); w.position.set(s * 2, 4, -3); w.userData.s = s; g.add(w); return w; }); return g;
}
export function cage() { // a ball of brambles, about 50 across, with a gardener inside
  const p = [], bark = ['#8a5a3c', '#6e4430', '#a06a44'], at = new THREE.Vector3(); let q = 11; const R = () => (q = (q * 16807) % 2147483647) / 2147483647;
  for (const [x, y, z, r] of [[0, .3, 0, 24], [0, 1.35, .1, 24.4], [0, 2.4, -.1, 23.6], [1.571, 0, 0, 24.2], [1.25, 0, .4, 23.8]]) {
    p.push(paint(put(new THREE.TorusGeometry(r, 1.7, 7, 44), 0, 0, 0, x, y, z), bark[p.length % 3])); const e = new THREE.Euler(x, y, z);
    for (let i = 0; i < 9; i++) { const a = i / 9 * TAU + R(), out = at.set(Math.cos(a), Math.sin(a), 0).applyEuler(e).clone(), g = new THREE.ConeGeometry(1.5, 6, 6).translate(0, 3, 0).applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), out)); p.push(paint(put(g, out.x * r, out.y * r, out.z * r), '#f0c8a0')); }
  }
  for (let i = 0; i < 7; i++) { const a = i / 7 * TAU + .3; p.push(put(blade(9, 3, { curl: .3, tip: '#9bd860', base: '#3a8a44', nu: 5, nv: 2 }), Math.cos(a) * 24, Math.sin(a) * 24, 4, .3, 0, a - 1)); }
  return G(mesh(merge(p), clay({ roughness: .8 }), true, false));
}
export function magpie() { // Jinx, who has flown off with the garden key
  const ink = (x, y) => mix('#1c2450', '#4a6ad0', (y + 12) / 34), g = new THREE.Group();
  const body = mesh(merge([blob(ink, 0, 0, 0, 13, 14, 12), blob('#fdf8f0', 0, -4, 3.4, 10.4, 9.5, 9.8), blob(ink, 0, 14, 2, 11, 10, 10.5), ...eyes(-4.4, 15.4, 10.4, 3.4), ...eyes(4.4, 15.4, 10.4, 3.4),
    paint(put(new THREE.ConeGeometry(2.8, 9, 10), 0, 11.4, 15.5, 1.45), '#ffb02e'), ...[-1, 0, 1].map(s => blob(ink, s * 4.5, -9 - Math.abs(s) * -2, -13, 2.6, 13, 2, 0, 12, 8)), ...[-1, 1].map(s => paint(taper([[s * 3.5, -12, 3], [s * 3, -17, 5], [s * 1, -20, 6]], [1, .9, .8], 6, 5), '#ffb02e')), ...[-1, 0, 1].map(s => paint(put(new THREE.ConeGeometry(1.3, 6, 6), s * 2.4, 25 - Math.abs(s), 0, -.3, 0, -s * .4), '#3a54b0'))]), clay({ roughness: .45 }));
  const key = mesh(merge([paint(put(new THREE.TorusGeometry(4.6, 1.5, 8, 20), 0, -23, 7), '#ffd23a'), paint(put(new THREE.CylinderGeometry(1.3, 1.3, 14, 8), 0, -34, 7), '#ffc020'), paint(put(new THREE.BoxGeometry(5, 2.2, 2), 2.6, -39.5, 7), '#ffc020'), paint(put(new THREE.BoxGeometry(4, 2.2, 2), 2.2, -35.5, 7), '#ffc020')]), clay({ roughness: .25, emissive: '#ff9a00', emissiveIntensity: .35 }));
  key.name = 'key'; g.add(body, key); g.userData.wings = [-1, 1].map(s => { const w = mesh(merge([blob(ink, s * 11, 0, 0, 12, 7, 2, 0, 16, 10), blob('#fdf8f0', s * 17, -1, .6, 7, 4.6, 2, 0, 14, 8), blob('#4a8af0', s * 8, -4, 1, 7, 2.4, 1.8, 0, 12, 8)]), clay({ roughness: .5 })); w.position.set(s * 9, 4, -2); w.userData.s = s; w.name = 'wing'; g.add(w); return w; }); return g;
}
export function moveGardener(g, t, cheer = 0) {
  const u = g.userData; u.lid.visible = blinking(t, u.seed) && t > .5; if (u.wings) for (const w of u.wings) { const [sp, am, rest] = u.flap; if (w.isGroup) w.rotation.y = -w.userData.s * (Math.sin(t * sp) * am + .15); else w.rotation.set(0, w.userData.s * Math.sin(t * sp) * am, w.userData.s * (rest + Math.sin(t * sp) * .12)); }
  g.rotation.set(Math.sin(t * 1.7) * .06, Math.sin(t * 1.1) * .28 + cheer * Math.sin(t * 13) * .4, Math.sin(t * 2.1) * .05);
}
export function bellflower() {
  const g = lathe([[4.5, 14], [8, 12], [9.5, 6], [9.5, -2], [11, -9], [16.5, -17], [15.5, -17], [9.5, -8], [7.5, 0], [7, 8]], 40), p = g.attributes.position;
  for (let i = 0; i < p.count; i++) { const x = p.getX(i), y = p.getY(i), z = p.getZ(i), a = Math.atan2(z, x), m = Math.max(0, (-y - 4) / 13); p.setXYZ(i, x * (1 + m * .1 * Math.cos(a * 5)), y - m * 1.6 * Math.cos(a * 5), z * (1 + m * .1 * Math.cos(a * 5))); }
  g.computeVertexNormals(); paint(g, (x, y) => mix('#d868ac', '#fff0f8', (y + 17) / 24));
  const cal = [0, 1, 2, 3, 4].map(i => put(blade(13, 3.2, { curl: .2, tip: '#8ed65e', base: '#3b8a3c', nu: 6, nv: 2 }).rotateX(Math.PI * .86), Math.sin(i / 5 * TAU) * 3, 15, Math.cos(i / 5 * TAU) * 3, 0, i / 5 * TAU, 0));
  const st = [0, 1, 2, 3, 4].flatMap(i => { const a = i / 5 * TAU + .4, x = Math.sin(a) * 4.2, z = Math.cos(a) * 4.2; return [paint(taper([[x * .5, -2, z * .5], [x, -12, z], [x * 1.7, -20.5, z * 1.7]], [.55, .5, .45], 6, 5), '#ffeec0'), blob('#ffc83a', x * 1.75, -21, z * 1.75, 1.5, 1.1, 1.5, 0, 8, 6)]; });
  return G(mesh(merge([g, ...cal, ...st]), two({ roughness: .4, skin: 'bell' })));
}
export function plant(kind, h, r, n = 6, lean = 0) { // a standing flower, base at 0
  const k = KIND[kind], top = [lean, h, 4], f = put(flowerGeo(k, r, n), top[0], top[1], top[2] + 3, -.15, 0, 0);
  return merge([paint(taper([[0, 0, 0], [lean * .1, h * .5, -1], top], [2.6, 2, 1.7].map(v => v * Math.max(.6, r / 24)), r > 18 ? 14 : 7, r > 18 ? 8 : 6), (x, y) => mix('#2f7a3a', '#7cc95a', y / h)), f, ...[[-1, .22], [1, .38]].map(([s, y]) => put(blade(h * .42, h * .12, { curl: .35, tip: '#8ed65e', base: '#2f7d3a', rib: '#c8f08c' }), lean * .15, h * y, 0, .2, 0, -s * 1))]);
}
export function daisy(kind, h, r, lean = 0) { // a small, cheap flower for lawns and tubs: about 250 triangles
  const k = KIND[kind], parts = [paint(taper([[0, 0, 0], [lean * .1, h * .5, -1], [lean, h, 4]], [1.5, 1.1], 5, 5), (x, y) => mix('#2f7a3a', '#7cc95a', y / h))];
  for (let i = 0; i < 9; i++) parts.push(put(blade(r, r * .42, { curl: .2 + i % 2 * .16, cup: .3, point: 1.5, round: .5, tip: k.tip, base: mix(k.base, k.deep, .2), nu: 4, nv: 2 }), lean, h, 7 + i % 2 * .8, -.15, 0, i / 9 * TAU));
  parts.push(paint(put(sph(r * .27, 9, 6), lean, h, 8.6, 0, 0, 0, 1, 1, .8), (x, y) => mix('#e58a1c', k.core, (y - h) / r * 2 + .6)));
  for (const [s, y] of [[-1, .12], [1, .26]]) parts.push(put(blade(h * .42, h * .13, { curl: .35, tip: '#8ed65e', base: '#2f7d3a', nu: 4, nv: 2 }), lean * .15, h * y, 0, .2, 0, -s)); return merge(parts);
}
export function mushroom(r, cap = '#fff3d6', spot = '#a65be0') { // cap centred on 0,0 facing the player like a drum
  const parts = [], g = sph(1, 32, 18); g.rotateX(Math.PI / 2); put(g, 0, 0, 0, 0, 0, 0, r, r, r * .62); paint(g, (x, y, z) => mix('#ffffff', cap, 1 - z / (r * .62)).lerp(C('#e8b48a'), z < 0 ? .5 : 0)); parts.push(g);
  parts.push(paint(put(new THREE.TorusGeometry(r * .93, r * .1, 8, 36), 0, 0, -1), '#ffb9d8'));
  for (let i = 0; i < 6; i++) { const a = i / 6 * TAU + .3, q = r * .62, z = Math.sqrt(1 - .62 * .62) * r * .62; parts.push(paint(put(sph(1, 12, 8), Math.cos(a) * q, Math.sin(a) * q, z - .6, 0, 0, 0, r * .17, r * .17, r * .1), spot)); }
  parts.push(paint(put(sph(1, 14, 10), 0, 0, r * .56, 0, 0, 0, r * .27, r * .27, r * .12), spot)); return merge(parts);
}
export const iceGeo = () => paint(new THREE.IcosahedronGeometry(11.4, 1), (x, y) => mix('#a8d8ff', '#ffffff', (y + 8) / 16));
export function burrowGeo(ring) { // a snowy tunnel mouth facing the player
  const p = [paint(put(new THREE.TorusGeometry(16, 4.6, 12, 34), 0, 0, 0), (x, y) => mix(ring, '#ffffff', .15 + (y + 14) / 34)), paint(new THREE.CircleGeometry(16, 34), (x, y) => mix('#0c0a2c', '#4a3f9c', Math.hypot(x, y) / 17))];
  for (let i = 0; i < 9; i++) { const a = i / 9 * TAU; p.push(paint(put(sph(1, 10, 8), Math.cos(a) * 19, Math.sin(a) * 19, -2, 0, 0, 0, 5 + i % 3, 5 + i % 2, 5), '#f4f9ff')); }
  p[1].translate(0, 0, -1); return merge(p);
}
export function pine(h, r) { // snow-dusted tree, base at 0
  const p = [paint(put(new THREE.CylinderGeometry(r * .13, r * .18, h * .25, 10), 0, h * .1, 0), '#6a5068')];
  for (let i = 0; i < 4; i++) { const k = 1 - i * .21, y = h * (.3 + i * .19), g = new THREE.ConeGeometry(r * k, h * .34, 18, 4), q = g.attributes.position; for (let j = 0; j < q.count; j++) { const a = Math.atan2(q.getZ(j), q.getX(j)), low = q.getY(j) < -h * .12 ? 1 : 0; q.setXYZ(j, q.getX(j) * (1 + low * .1 * Math.cos(a * 7)), q.getY(j) - low * 3 * Math.cos(a * 7), q.getZ(j) * (1 + low * .1 * Math.cos(a * 7))); } g.computeVertexNormals(); put(g, 0, y, 0); p.push(paint(g, (x, yy) => mix('#2f6a8a', '#f2f8ff', (yy - y + h * .1) / (h * .2)))); }
  return merge(p);
}
export function reefCoral(kind, c1, c2, r) { // three shapes of coral, about 90 tall
  const p = [], shade = (x, y) => mix(c2, c1, y / 95);
  if (kind === 0) (function grow(x, y, z, a, len, w, d) { const x2 = x + Math.sin(a) * len, y2 = y + Math.cos(a) * len, z2 = z + (r() - .5) * 12; p.push(paint(taper([[x, y, z], [(x + x2) / 2 + r() * 2, (y + y2) / 2, z], [x2, y2, z2]], [w, w * .85, w * .75], 6, 9), shade)); if (d) for (const s of [-1, 1]) grow(x2, y2, z2, a + s * (.32 + r() * .28), len * .74, w * .75, d - 1); })(0, -4, 0, 0, 34, 6.5, 3);
  if (kind === 1) for (let i = 0; i < 9; i++) { const x = (i - 4) * 8 + r() * 5, h = 26 + r() * 52 * (1 - Math.abs(i - 4) / 7), z = (r() - .5) * 20; p.push(paint(taper([[x, -3, z], [x * 1.12, h * .5, z], [x * 1.25, h, z]], [6.5, 6, 7.5], 8, 11), shade), paint(put(sph(4.6, 10, 8), x * 1.25, h + 6.4, z, 0, 0, 0, 1, .5, 1), c2)); }
  if (kind === 2) { const g = sph(1, 40, 24), q = g.attributes.position; for (let i = 0; i < q.count; i++) { const x = q.getX(i), y = q.getY(i), z = q.getZ(i), k = 1 + .07 * Math.sin(x * 17 + Math.sin(y * 9) * 2) * Math.cos(z * 9); q.setXYZ(i, x * 42 * k, y * 34 * k + 14, z * 32 * k); } g.computeVertexNormals(); p.push(paint(g, (x, y) => mix(c2, c1, y / 50))); }
  return merge(p);
}
export function tumbleweed(r) { // a loose ball of twigs
  const p = [paint(sph(r * .62, 14, 10), '#8a5a34')]; let q = 5; const R = () => (q = (q * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < 24; i++) { const g = new THREE.TorusGeometry(r * (.8 + R() * .16), r * .045, 4, 14, 4 + R() * 2); p.push(paint(put(g, (R() - .5) * r * .14, (R() - .5) * r * .14, 0, R() * 6, R() * 6, R() * 6), ['#e8c07a', '#c8924e', '#a8703c', '#f4d898'][i % 4])); } return merge(p);
}
export function saguaro(h, r, k = 1) { // ribbed cactus with two arms and a flower crown, base at 0
  const rib = g => { const n = g.attributes.normal; return paint(g, (x, y, z, i) => mix('#2f7a5c', '#8fd090', .5 + .5 * Math.sin(Math.atan2(n.getZ(i), n.getX(i)) * 9)).lerp(C('#c8f0a0'), Math.max(0, y / h - .7) * .8)); }, arm = (s, y, w) => rib(taper([[0, y, 0], [s * w * .7, y + 2, 1], [s * w, y + 10, 1], [s * w, y + h * .32, 1]], [r * .5, r * .55, r * .58, r * .5], 8 + 6 * k, 9 + 11 * k));
  return merge([rib(taper([[0, -4, 0], [0, h * .5, 0], [0, h, 0]], [r * .9, r, r * .82], 6, 12 + 22 * k)), arm(1, h * .42, r * 2.5), arm(-1, h * .3, r * 2.3), ...[[0, h + r * .6, 0], [r * 2.5, h * .74 + r * .5, 1], [-r * 2.3, h * .62 + r * .5, 1]].map(([x, y, z], i) => put(flowerGeo(KIND[i ? 'coral' : 'bonus'], r * .9, 6, 2), x, y, z + r * .3, -.7, 0, 0))]);
}
export function balloon(c1, c2) { // striped hot-air balloon, about 60 tall
  const g = sph(1, 32, 20), p = g.attributes.position; for (let i = 0; i < p.count; i++) { const y = p.getY(i), k = y < 0 ? 1 - .5 * y * y : 1; p.setXYZ(i, p.getX(i) * 22 * k, y * (y < 0 ? 30 : 23), p.getZ(i) * 22 * k); } g.computeVertexNormals();
  return merge([paint(g, (x, y, z) => Math.sin(Math.atan2(z, x) * 6) > 0 ? C(c1) : C(c2)), paint(put(new THREE.CylinderGeometry(4.6, 3.8, 7, 12), 0, -41, 0), '#8a5a34'), ...[-1, 1].flatMap(s => [-1, 1].map(q => paint(taper([[s * 3.6, -38, q * 3], [s * 8, -26, q * 6]], [.5, .5], 2, 4), '#6a4028')))]);
}
export function fishGeo(c1, c2) { // swims towards +x
  const g = put(sph(1, 20, 14), 0, 0, 0, 0, 0, 0, 11, 7, 4.2); paint(g, (x, y) => Math.abs(x + 1) < 1.6 || Math.abs(x - 5) < 1 ? C('#ffffff') : mix(c2, c1, (y + 5) / 10));
  return merge([g, put(blade(9, 6, { point: 1.6, tip: c1, base: c2, nu: 5, nv: 3 }), -9, 0, 0, 0, 0, Math.PI / 2), put(blade(6, 4, { tip: c1, base: c2, nu: 4, nv: 2 }), -1, 5, 0, 0, 0, .5), ...[-1, 1].flatMap(s => [paint(put(sph(1.5, 8, 6), 7, 1.6, s * 3), '#ffffff'), paint(put(sph(.9, 8, 6), 7.5, 1.6, s * 4), '#201830')])]);
}
export function toadstool(r, h, cap, spot) { // standing scenery mushroom, base at 0
  const cg = sph(1, 28, 16); const p = cg.attributes.position; for (let i = 0; i < p.count; i++) if (p.getY(i) < -.05) p.setY(i, -.05 - .1 * (1 - Math.hypot(p.getX(i), p.getZ(i)))); put(cg, 0, h, 0, 0, 0, 0, r, r * .75, r); cg.computeVertexNormals(); paint(cg, (x, y) => y < h ? C('#f7dcc0') : mix(cap, '#ffffff', (y - h) / r * .35));
  const parts = [cg, paint(taper([[0, 0, 0], [r * .05, h * .5, 0], [0, h, 0]], [r * .34, r * .24, r * .2], 10, 12), '#f3e3cc')];
  for (const [a, b] of [[0, .5], [1.1, .95], [2.3, .6], [3.3, 1], [4.4, .7], [5.4, 1.05]]) { const s = Math.sin(b), y = Math.cos(b); parts.push(paint(put(sph(1, 10, 8), Math.cos(a) * s * r * .98, h + y * r * .73, Math.sin(a) * s * r * .98, 0, 0, 0, r * .14, r * .1, r * .14), spot)); }
  return merge(parts);
}
