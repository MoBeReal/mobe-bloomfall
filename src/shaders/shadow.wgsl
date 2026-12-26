struct Frame { view: mat4x4f, shadow: mat4x4f }
@group(0) @binding(0) var<uniform> f: Frame;
@vertex fn vs(@location(0) p: vec3f, @location(3) r0: vec4f, @location(4) r1: vec4f, @location(5) r2: vec4f) -> @builtin(position) vec4f { return f.shadow * vec4f(vec4f(p, 1.) * mat3x4f(r0, r1, r2), 1.); }
