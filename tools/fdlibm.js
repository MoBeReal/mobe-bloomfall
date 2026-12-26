// Node's own Math.sin and Math.cos may differ from the game's in the last digit, which is enough to send a long
// shot another way. For the recorded replays both sides use the same textbook versions (fdlibm).
const f = new Float64Array(1), u = new Uint32Array(f.buffer), hi = x => (f[0] = x, u[1]);
const S = [-1.66666666666666324348e-01, 8.33333333332248946124e-03, -1.98412698298579493134e-04, 2.75573137070700676789e-06, -2.50507602534068634195e-08, 1.58969099521155010221e-10];
const C = [4.16666666666666019037e-02, -1.38888888888741095749e-03, 2.48015872894767294178e-05, -2.75573143513906633035e-07, 2.08757232129817482790e-09, -1.13596475577881948265e-11];
const ksin = (x, y, iy) => { const z = x * x, w = z * z, r = S[1] + z * (S[2] + z * S[3]) + z * w * (S[4] + z * S[5]), v = z * x; return iy ? x - ((z * (.5 * y - v * r) - y) - v * S[0]) : x + v * (S[0] + z * r); };
const kcos = (x, y) => { const z = x * x, w = z * z, r = z * (C[0] + z * (C[1] + z * C[2])) + w * w * (C[3] + z * (C[4] + z * C[5])), h = .5 * z, q = 1 - h; return q + (((1 - q) - h) + (z * r - x * y)); };
const P1 = 1.57079632673412561417e+00, T1 = 6.07710050650619224932e-11, P2 = 6.07710050630396597660e-11, T2 = 2.02226624879595063154e-21, P3 = 2.02226624871116645580e-21, T3 = 8.47842766036889956997e-32, INV = 6.36619772367581382433e-01;
const rint = x => { const t = 6755399441055744; return x + t - t; };
function reduce(x) {
  const neg = x < 0, ix = hi(x) & 0x7fffffff, small = n => { const z = neg ? x + n * P1 : x - n * P1, s = neg ? 1 : -1, y0 = z + s * n * T1; return [neg ? -n : n, y0, (z - y0) + s * n * T1]; };
  if (ix <= 0x400f6a7a && (ix & 0xfffff) !== 0x921fb) return small(ix <= 0x4002d97c ? 1 : 2);
  if (ix > 0x400f6a7a && ix <= 0x401c463b) { if (ix <= 0x4015fdbc) { if (ix !== 0x4012d97c) return small(3); } else if (ix !== 0x401921fb) return small(4); }
  if (ix >= 0x413921fb) throw Error('too big: ' + x);
  const n = rint(x * INV); let r = x - n * P1, w = n * T1, y = r - w; const ex = ix >> 20;
  if (ex - (hi(y) >> 20 & 0x7ff) > 16) { let t = r; w = n * P2; r = t - w; w = n * T2 - ((t - r) - w); y = r - w; if (ex - (hi(y) >> 20 & 0x7ff) > 49) { t = r; w = n * P3; r = t - w; w = n * T3 - ((t - r) - w); y = r - w; } }
  return [n, y, (r - y) - w];
}
Math.sin = x => { if (Math.abs(x) < .7853981633974483) return Math.abs(x) < 1.4901161193847656e-8 ? x : ksin(x, 0, 0); const [n, a, b] = reduce(x); return [() => ksin(a, b, 1), () => kcos(a, b), () => -ksin(a, b, 1), () => -kcos(a, b)][n & 3](); };
Math.cos = x => { if (Math.abs(x) < .7853981633974483) return kcos(x, 0); const [n, a, b] = reduce(x); return [() => kcos(a, b), () => -ksin(a, b, 1), () => -kcos(a, b), () => ksin(a, b, 1)][n & 3](); };
