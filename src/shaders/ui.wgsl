// Everything flat: buttons, text, icons and pictures. One quad per piece; its shape is worked out from distances.
struct Screen { size: vec2f, spread: f32, em: f32 }
@group(0) @binding(0) var<uniform> screen: Screen;
@group(0) @binding(1) var font: texture_2d<f32>;
@group(0) @binding(2) var smooth_: sampler;
@group(1) @binding(0) var picture: texture_2d<f32>;
struct In { @location(0) at: vec4f, @location(1) uv: vec4f, @location(2) form: vec4f, @location(3) line: vec4f, @location(4) c0: vec4f, @location(5) c1: vec4f, @location(6) clip: vec4f }
struct Out { @builtin(position) pos: vec4f, @location(0) p: vec2f, @location(1) uv: vec2f, @location(2) @interpolate(flat) half: vec2f, @location(3) @interpolate(flat) form: vec4f, @location(4) @interpolate(flat) line: vec4f, @location(5) @interpolate(flat) c0: vec4f, @location(6) @interpolate(flat) c1: vec4f, @location(7) @interpolate(flat) clip: vec4f, @location(8) @interpolate(flat) box: vec4f }
@vertex fn vs(@builtin(vertex_index) i: u32, q: In) -> Out {
  let corner = vec2f(f32(i & 1u), f32(i >> 1u)) * 2. - 1.; let kind = i32(q.form.z);
  var room = 0.; if (kind < 2) { room = q.line.x * .5 + q.line.y + 1.5; }
  let p = corner * (q.at.zw + room); let c = q.form.x; let s = q.form.y;
  let w = q.at.xy + vec2f(p.x * c - p.y * s, p.x * s + p.y * c);
  var o: Out; o.pos = vec4f(w.x / screen.size.x * 2. - 1., 1. - w.y / screen.size.y * 2., 0., 1.); o.p = p; o.uv = mix(q.uv.xy, q.uv.zw, corner * .5 + .5);
  o.half = q.at.zw; o.form = q.form; o.line = q.line; o.c0 = q.c0; o.c1 = q.c1; o.clip = q.clip; o.box = q.uv; return o;
}
fn round_box(p: vec2f, b: vec2f, r: f32) -> f32 { let q = abs(p) - b + r; return min(max(q.x, q.y), 0.) + length(max(q, vec2f(0.))) - r; }
fn oval(p: vec2f, b: vec2f) -> f32 { if (abs(b.x - b.y) < .01) { return length(p) - b.x; } let k = length(p / b); return k * (k - 1.) / max(length(p / (b * b)), 1e-5); }
fn cover(d: f32, line: vec4f) -> f32 { var e = d; if (line.x > 0.) { e = abs(d) - line.x * .5; } return smoothstep(0., 1., .5 - e / (1. + line.y)); }
fn gold(y: f32) -> vec3f { let u = clamp((y + .75) / .85, 0., 1.); let a = vec3f(1., .992, .949); let b = vec3f(1., .914, .69); return select(mix(b, vec3f(1., .753, .29), (u - .55) / .45), mix(a, b, u / .55), u < .55); }
@fragment fn fs(o: Out) -> @location(0) vec4f {
  let kind = i32(o.form.z); let r = o.form.w; var c = o.c0; var a = 1.;
  let dx = dpdx(o.uv); let dy = dpdy(o.uv);
  if (any(o.pos.xy < o.clip.xy) || any(o.pos.xy > o.clip.zw)) { discard; }
  if (kind == 0) {
    let d = round_box(o.p, o.half, min(r, min(o.half.x, o.half.y))); a = cover(d, o.line);
    if (o.line.z > 0.) { c = mix(o.c0, o.c1, cover(-round_box(o.p - vec2f(0., o.line.z), o.half, min(r, o.half.y)), vec4f(0.)) ); } else { c = mix(o.c0, o.c1, clamp(o.p.y / o.half.y * .5 + .5, 0., 1.)); }
  } else if (kind == 1) { a = cover(oval(o.p, o.half), o.line); }
  else if (kind == 2) {
    let d = (.5 - textureSampleGrad(font, smooth_, o.uv, dx, dy).r) * 2. * screen.spread / screen.em * r - o.line.x * .5; // pixels outside the letter
    a = smoothstep(0., 1., .5 - d / (1. + o.line.y)); if (o.line.w > 0.) { c = vec4f(gold(o.line.z + o.p.y / r), c.a); }
  } else if (kind == 3 && r < 0.) { return vec4f(textureSampleLevel(picture, smooth_, o.uv, 0.).rgb, 1.); } // the 3D picture
  else if (kind == 3) {
    // a picture shown about as large as it is needs one look, a shrunken one an average
    let dots = vec2f(textureDimensions(picture)); var t = textureSampleLevel(picture, smooth_, o.uv, 0.);
    if (max(length(dx * dots), length(dy * dots)) > 1.3) { t = vec4f(0.); for (var i = 0; i < 16; i++) { t += textureSampleLevel(picture, smooth_, o.uv + dx * (f32(i & 3) - 1.5) * .25 + dy * (f32(i >> 2u) - 1.5) * .25, 0.); } t /= 16.; }
    if (o.line.w > 0.) { t = vec4f(mix(t.rgb, vec3f(dot(t.rgb, vec3f(.21, .72, .07))), o.line.w), t.a); }
    a = o.c0.a; if (r > 0.) { a *= cover(round_box(o.p, o.half, r), vec4f(0.)); } return vec4f(t.rgb * o.c0.rgb * a, t.a * a);
  } else if (kind == 4) { // everything outside the spotlight falls into shade
    let u = clamp((distance(o.pos.xy, o.box.xy) - r) / max(o.line.x - r, 1.), 0., 1.); a = select(mix(.3, .72, (u - .3) / .7), u, u < .3);
  } else { // a soft flash
    let u = clamp(length(o.p) / o.half.x, 0., 1.); if (u < .5) { c = mix(o.c0, o.c1, u * 2.); } else { c = vec4f(o.c1.rgb, o.c1.a * (2. - u * 2.)); }
  }
  a *= c.a; return vec4f(c.rgb * a, a);
}
