// Soft focus: the scenery is drawn small, blurred and lit with a glow, then shown full size behind the play field.
struct Post { px: vec2f, glow: f32, wake: f32, hi: vec4f, lo: vec4f, sky: vec4f }
@group(0) @binding(0) var<uniform> p: Post;
@group(0) @binding(1) var a: texture_2d<f32>;
@group(0) @binding(2) var b: texture_2d<f32>;
@group(0) @binding(3) var s: sampler;
struct Out { @builtin(position) at: vec4f, @location(0) u: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out { let q = vec2f(f32(i & 1u) * 4. - 1., f32(i >> 1u) * 4. - 1.); return Out(vec4f(q, 0., 1.), vec2f(q.x, -q.y) * .5 + .5); }
fn tap(u: vec2f) -> vec3f { return min(textureSampleLevel(a, s, u, 0.).rgb, vec3f(6.)); }
fn ring(u: vec2f, n: i32, r: f32, off: f32) -> vec3f { var c = vec3f(0.); for (var i = 0; i < n; i++) { let t = (f32(i) + off) / f32(n) * 6.2831853; c += tap(u + vec2f(cos(t), sin(t)) * r * p.px); } return c; }
@fragment fn blur(i: Out) -> @location(0) vec4f { return vec4f((tap(i.u) + ring(i.u, 4, 1.5, .5) + ring(i.u, 6, 2.6, 0.) * .7) / 9.2, 1.); }
@fragment fn bright(i: Out) -> @location(0) vec4f { let c = ring(i.u, 4, 2., .5) / 4.; return vec4f(c * smoothstep(.55, 1.15, max(c.r, max(c.g, c.b))), 1.); }
@fragment fn wide(i: Out) -> @location(0) vec4f { return vec4f((tap(i.u) + ring(i.u, 6, 2.2, 0.) + ring(i.u, 8, 4.6, .5) * .7 + ring(i.u, 8, 7.5, 0.) * .4) / 15.8, 1.); }
fn neutral(x: vec3f) -> vec3f {
  var c = x * 1.08; let lo = min(c.r, min(c.g, c.b)); c -= select(.04, lo - 6.25 * lo * lo, lo < .08);
  let peak = max(c.r, max(c.g, c.b)); if (peak < .76) { return c; }
  let d = .24; let top = 1. - d * d / (peak + d - .76); return mix(vec3f(top), c * top / peak, 1. / (.15 * (peak - top) + 1.));
}
// The lightest graphics: the finished picture of the scenery, moved with the camera (px, glow, wake) and waking up with the garden (hi).
@fragment fn lay(i: Out) -> @location(0) vec4f {
  let c = textureSampleLevel(a, s, i.u * vec2f(p.glow, p.wake) + p.px, 0.).rgb;
  return vec4f(mix(vec3f(dot(c, vec3f(.25, .62, .13))) * vec3f(.95, .97, 1.04), c, p.hi.x) * p.hi.y, 1.);
}
@fragment fn show(i: Out) -> @location(0) vec4f {
  let grey = vec3f(.25, .62, .13); let shade = vec3f(.2541, .2384, .4793);
  var c = textureSampleLevel(a, s, i.u, 0.).rgb + textureSampleLevel(b, s, i.u, 0.).rgb * p.glow; c = mix(c, c * shade, smoothstep(.28, .78, length((i.u - .5) * vec2f(1.05, .95))) * .6);
  c = max(vec3f(0.), mix(vec3f(dot(c, grey)) * vec3f(.9, .94, 1.08), c, p.wake)) * (.62 + .38 * min(p.wake, 1.)); let y = 1. - i.u.y;
  c *= mix(p.lo.rgb, p.hi.rgb, smoothstep(.15, .85, y)); let q = (y - .68) / .19; let l = dot(c, grey); c = mix(c, l * 1.08 * p.sky.rgb, p.sky.a * exp(-q * q) * smoothstep(.1, .5, l));
  c = neutral(c); c = select(1.055 * pow(max(c, vec3f(0.)), vec3f(1. / 2.4)) - .055, c * 12.92, c <= vec3f(.0031308));
  return vec4f(c + (fract(sin(dot(i.at.xy, vec2f(12.9898, 78.233))) * 43758.5453) - .5) / 160., 1.);
}
