// Lit clay, painted leaves and water. The lines marked @ are filled in for each kind of surface (see surface.rs).
struct Frame {
  view: mat4x4f, shadow: mat4x4f,
  cam: vec4f,      // where the camera is, and the time
  size: vec4f,     // picture size, 1 when drawing the sharp pass, 1 when the drop may bend the scenery
  sky: vec4f, ground: vec4f, key_dir: vec4f, key: vec4f, rim_dir: vec4f, rim: vec4f,
  spark_at: vec4f, spark: vec4f,
  fog: vec4f,      // colour, start
  more: vec4f,     // fog end, reflections, shadow texel
  edge: vec4f,
}
struct Mat { color: vec4f, glow: vec4f, more: vec4f, extra: vec4f } // glow.a = roughness; more = metal, edge light, sway, own number
@group(0) @binding(0) var<uniform> f: Frame;
@group(0) @binding(1) var<storage, read> mats: array<Mat>;
@group(0) @binding(2) var noise: texture_2d<f32>;
@group(0) @binding(3) var around: texture_2d<f32>;
@group(0) @binding(4) var smooth_: sampler;
@group(0) @binding(5) var clamped: sampler;
@group(1) @binding(0) var shadows: texture_depth_2d;
@group(1) @binding(1) var shadowed: sampler_comparison;
@group(1) @binding(2) var behind: texture_2d<f32>;

struct In {
  @location(0) pos: vec3f, @location(1) oct: vec2f, @location(2) color: vec4f,
  @location(3) r0: vec4f, @location(4) r1: vec4f, @location(5) r2: vec4f, @location(6) tint: vec4f, @location(7) which: vec2u,
}
struct Out {
  @builtin(position) at: vec4f,
  @location(0) world: vec3f, @location(1) normal: vec3f, @location(2) color: vec4f, @location(3) obj: vec3f,
  @location(4) @interpolate(flat) which: vec2u, @location(5) @interpolate(flat) own: f32,
}
fn linear(c: vec3f) -> vec3f { return select(pow((c + .055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(.04045)); }
fn srgb(c: vec3f) -> vec3f { return select(1.055 * pow(max(c, vec3f(0.)), vec3f(1. / 2.4)) - .055, c * 12.92, c <= vec3f(.0031308)); }

@vertex fn vs(i: In) -> Out {
  let m = mats[i.which.x]; let t = f.cam.w; var p = i.pos; var n = vec3f(i.oct, 1. - abs(i.oct.x) - abs(i.oct.y));
  if (n.z < 0.) { n = vec3f((1. - abs(n.yx)) * select(vec2f(-1.), vec2f(1.), n.xy >= vec2f(0.)), n.z); }
  //@bend
  let row = mat3x4f(i.r0, i.r1, i.r2); let q = vec4f(p, 1.) * row;
  let a = vec3f(i.r0.x, i.r1.x, i.r2.x); let b = vec3f(i.r0.y, i.r1.y, i.r2.y); let c = vec3f(i.r0.z, i.r1.z, i.r2.z);
  let turn = select(1., -1., (i.which.y & 2u) != 0u);
  var o: Out; o.world = q; o.at = f.view * vec4f(q, 1.); o.normal = turn * (n.x * cross(b, c) + n.y * cross(c, a) + n.z * cross(a, b));
  o.color = vec4f(linear(i.color.rgb) * i.tint.rgb, i.color.a); o.obj = i.pos; o.which = i.which; o.own = i.tint.a; return o;
}

fn n2(p: vec2f) -> f32 { return textureSample(noise, smooth_, p / 64.).r; }
fn h3(q: vec3f) -> f32 { var p = fract(q * .3183 + .1); p *= 17.; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
fn n3(x: vec3f) -> f32 {
  let i = floor(x); var u = fract(x); u = u * u * (3. - 2. * u); let e = vec2f(0., 1.);
  return mix(mix(mix(h3(i), h3(i + e.yxx), u.x), mix(h3(i + e.xyx), h3(i + e.yyx), u.x), u.y), mix(mix(h3(i + e.xxy), h3(i + e.yxy), u.x), mix(h3(i + e.xyy), h3(i + e.yyy), u.x), u.y), u.z);
}
//@plain
// the light of the studio from each side, as a simple sum that comes close to its blurriest picture
fn calm_studio(d: vec3f) -> vec3f { return max(vec3f(0.), vec3f(.522, .547, .573) - .016 * d.x + vec3f(.396, .381, .364) * d.y + .08 * d.z); }
// the studio the clay reflects: seven pictures of it stacked in one, each blurrier than the last
fn studio(d: vec3f, blur: f32) -> vec3f {
  let u = atan2(d.z, d.x) * .1591549 + .5; let v = clamp(acos(clamp(d.y, -1., 1.)) * .3183099, .004, .996); let k = min(floor(blur), 5.);
  return mix(textureSampleLevel(around, smooth_, vec2f(u, (v + k) / 7.), 0.).rgb, textureSampleLevel(around, smooth_, vec2f(u, (v + k + 1.) / 7.), 0.).rgb, blur - k);
}
fn neutral(x: vec3f) -> vec3f {
  var c = x * 1.08; let lo = min(c.r, min(c.g, c.b)); c -= select(.04, lo - 6.25 * lo * lo, lo < .08);
  let peak = max(c.r, max(c.g, c.b)); if (peak < .76) { return c; }
  let d = .24; let top = 1. - d * d / (peak + d - .76); return mix(vec3f(top), c * top / peak, 1. / (.15 * (peak - top) + 1.));
}
struct Light { diffuse: vec3f, shine: vec3f }
fn lit(dir: vec3f, light: vec3f, N: vec3f, V: vec3f, d: vec3f, f0: vec3f, rough: f32) -> Light {
  let nl = saturate(dot(N, dir)); let e = nl * light; var o: Light; o.diffuse = e * d * .3183099; o.shine = vec3f(0.);
  //@gloss
  return o;
}
fn shade(world: vec3f, n: vec3f) -> f32 {
  let p = f.shadow * vec4f(world + n * 1.2, 1.); let uv = p.xy * vec2f(.5, -.5) + .5; var s = 0.;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { s += textureSampleCompareLevel(shadows, shadowed, uv + vec2f(f32(x), f32(y)) * f.more.z, p.z - .0006); } }
  return select(s / 9., 1., any(uv < vec2f(0.)) || any(uv > vec2f(1.)) || p.z > 1.);
}

@fragment fn fs(i: Out, @builtin(front_facing) front: bool) -> @location(0) vec4f {
  let m = mats[i.which.x]; let t = f.cam.w; let vO = i.obj; let vW = i.world; var alpha = m.color.a * i.color.a; var d = m.color.rgb * i.color.rgb;
  let V = normalize(f.cam.xyz - vW); var N = normalize(i.normal) * select(-1., 1., front != ((i.which.y & 2u) != 0u));
  //@flat
  //@color
  var out = d;
  //@light
  if (f.size.z > .5 //@tone
  ) { out = neutral(out); }
  if (f.size.z > .5) { out = srgb(out); }
  //@fog
  return vec4f(out, alpha);
}
