// Soft-focus scenery: the garden behind the play field is drawn small, blurred and lit with a glow,
// then the field is drawn sharp on top. It looks deeper, keeps buds easy to read, and costs less than full size.
import * as THREE from './vendor/three.module.min.js';
const VS = 'varying vec2 u; void main(){ u=position.xy*.5+.5; gl_Position=vec4(position.xy,0.,1.); }';
const pass = (fs, uniforms, tone = false) => new THREE.ShaderMaterial({ vertexShader: VS, fragmentShader: 'varying vec2 u;\n' + fs, uniforms, depthTest: false, depthWrite: false, toneMapped: tone });
const ring = (n, r, off = 0) => Array.from({ length: n }, (_, i) => { const a = (i + off) / n * Math.PI * 2; return `vec2(${(Math.cos(a) * r).toFixed(4)},${(Math.sin(a) * r).toFixed(4)})`; });
const taps = (pts, w = 1) => pts.map(p => `s+=min(texture2D(t,u+${p}*px),vec4(6.)).rgb*${w.toFixed(2)};`).join('');

export function softFocus(R) {
  if (!R.extensions.has('EXT_color_buffer_float') && !R.extensions.has('EXT_color_buffer_half_float')) return null;
  const target = depth => new THREE.WebGLRenderTarget(4, 4, { type: THREE.HalfFloatType, depthBuffer: depth, generateMipmaps: false });
  const far = target(true), mid = target(false), soft = target(false), g1 = target(false), g2 = target(false), px = (k = 1) => ({ value: new THREE.Vector2(k, k) });
  const blur = pass(`uniform sampler2D t; uniform vec2 px; void main(){ vec3 s=min(texture2D(t,u),vec4(6.)).rgb; ${taps(ring(4, 1.5, .5))}${taps(ring(6, 2.6), .7)} gl_FragColor=vec4(s/9.2,1.); }`, { t: { value: far.texture }, px: px() });
  const bright = pass(`uniform sampler2D t; uniform vec2 px; void main(){ vec3 s=vec3(0.); ${taps(ring(4, 2, .5))} s/=4.; float l=max(s.r,max(s.g,s.b)); gl_FragColor=vec4(s*smoothstep(.55,1.15,l),1.); }`, { t: { value: soft.texture }, px: px() });
  const wide = pass(`uniform sampler2D t; uniform vec2 px; void main(){ vec3 s=texture2D(t,u).rgb; ${taps(ring(6, 2.2))}${taps(ring(8, 4.6, .5), .7)}${taps(ring(8, 7.5), .4)} gl_FragColor=vec4(s/15.8,1.); }`, { t: { value: g1.texture }, px: px() });
  const show = pass(`uniform sampler2D t,g; uniform float glow,dim,wake; uniform vec3 shade,hi,lo; uniform vec4 sky;
    float h(vec2 p){ return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453); }
    void main(){ vec3 c=texture2D(t,u).rgb+texture2D(g,u).rgb*glow; vec2 q=u-.5; float v=smoothstep(.28,.78,length(q*vec2(1.05,.95))); c=mix(c,c*shade,v*dim); c=max(vec3(0.),mix(vec3(dot(c,vec3(.25,.62,.13)))*vec3(.9,.94,1.08),c,wake))*(.62+.38*min(wake,1.));
      c*=mix(lo,hi,smoothstep(.15,.85,u.y)); float b=(u.y-.68)/.19, l=dot(c,vec3(.25,.62,.13)); c=mix(c,l*1.08*sky.rgb,sky.a*exp(-b*b)*smoothstep(.1,.5,l)); gl_FragColor=vec4(c,1.);
      #include <tonemapping_fragment>
      #include <colorspace_fragment>
      gl_FragColor.rgb+=(h(gl_FragCoord.xy)-.5)/160.; }`, { t: { value: soft.texture }, g: { value: g2.texture }, glow: { value: .5 }, dim: { value: .6 }, wake: { value: 1 }, hi: { value: new THREE.Color(1, 1, 1) }, lo: { value: new THREE.Color(1, 1, 1) }, sky: { value: new THREE.Vector4(1, 1, 1, 0) }, shade: { value: new THREE.Color('#8a86b8') } }, true);
  const scene = new THREE.Scene(), cam = new THREE.Camera(), tri = new THREE.BufferGeometry(); tri.setAttribute('position', new THREE.Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3));
  const quad = new THREE.Mesh(tri, blur); quad.frustumCulled = false; scene.add(quad);
  const run = (m, to) => { quad.material = m; R.setRenderTarget(to); R.render(scene, cam); };
  return {
    far, uniforms: show.uniforms,
    size(w, h) { const a = Math.max(2, Math.round(w)), b = Math.max(2, Math.round(h)), s = (t, k) => t.setSize(Math.max(2, Math.round(a * k)), Math.max(2, Math.round(b * k))); s(far, 1); s(mid, 1); s(soft, 1); s(g1, .25); s(g2, .25); blur.uniforms.px.value.set(1 / a, 1 / b); bright.uniforms.px.value.set(1 / a, 1 / b); wide.uniforms.px.value.set(4 / a, 4 / b); },
    // draws the scenery already held in `far` to the screen
    finish(reuse) { if (reuse) return run(show, null); blur.uniforms.t.value = far.texture; run(blur, mid); blur.uniforms.t.value = mid.texture; run(blur, soft); run(bright, g1); run(wide, g2); run(show, null); }
  };
}

// A thin bright edge on every rounded thing, like light wrapping round a clay model.
export function edgeLight(m, k = .5) {
  const old = m.onBeforeCompile; m.onBeforeCompile = (s, r) => { old?.call(m, s, r); s.uniforms.uEdge = edge; s.fragmentShader = 'uniform vec3 uEdge;\n' + s.fragmentShader.replace('#include <opaque_fragment>', `float fr=1.-clamp(dot(normalize(normal),normalize(vViewPosition)),0.,1.); outgoingLight+=uEdge*(fr*fr*fr)*(.45+.55*clamp(normal.y+.35,0.,1.))*${k.toFixed(3)}*(.35+diffuseColor.rgb);\n#include <opaque_fragment>`); };
  m.customProgramCacheKey = () => 'edge' + k + (m.userData.sway || ''); return m;
}
export const edge = { value: new THREE.Color('#ffffff') };
