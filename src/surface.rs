//! Every kind of surface in the game, written as short pieces of GPU code that are placed into `shaders/scene.wgsl`.
use crate::pack::{Mat, Shade};

/// What sets one GPU program apart from another; everything else is a number in the material table.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Surface { pub shade: Shade, pub skin: String, pub paint: String, pub tex: String, pub flat: bool, pub leaf: bool, pub sway: bool, pub sky: bool, pub aurora: bool, pub fog: bool, pub clear: bool, pub add: bool, pub zwrite: bool, pub both: bool, pub tone: bool }

impl Surface {
    pub fn of(m: &Mat) -> Surface {
        Surface { shade: m.kind, skin: m.skin.clone(), paint: m.paint.clone(), tex: m.tex.clone(), flat: m.flat, leaf: m.leaf, sway: m.sway != 0., sky: m.sky.is_some(), aurora: m.aurora.is_some(), fog: !m.nofog, clear: m.clear, add: m.add, zwrite: !m.nozw, both: m.both, tone: true }
    }
    /// A flat picture that always faces the player: glows, glints and rings of light.
    pub fn glow(tex: &str, add: bool) -> Surface {
        Surface { shade: Shade::Basic, skin: String::new(), paint: String::new(), tex: tex.into(), flat: false, leaf: false, sway: false, sky: false, aurora: false, fog: false, clear: true, add, zwrite: false, both: true, tone: false }
    }

    /// The GPU code. `plain` is the version for slow graphics chips: no shadows, a simple sum in place of the reflected studio, and less noise.
    pub fn code(&self, plain: bool) -> String {
        let (mut bend, mut color, mut light, mut gloss) = (String::new(), String::new(), String::new(), "");
        if self.sway { bend += "let k = sin(t * 1.4 + i.tint.a) + .4 * sin(t * 3.1 + i.tint.a * 2.); p.x += k * m.more.z * i.pos.y * i.pos.y * .02; p.z += k * m.more.z * .4 * i.pos.y;"; }
        if self.aurora { bend += "p.y += sin(i.pos.x * .009 * m.extra.x + t * .35 + m.extra.y * 2.) * 46. + sin(i.pos.x * .023 + t * .6) * 12.;"; }
        if self.leaf {
            color += "let ax = abs(vO.x); let vy = vO.y - ax * .85; var side = 1. - smoothstep(.0, .13, abs(fract(vy / 9.5) - .5) * (1. + ax * .03)); let fine = n2(vO.xy * vec2f(.5, .9)); side *= smoothstep(1.5, 5., ax) * (1. - smoothstep(12., 26., ax));
                d *= .86 + .24 * fine; d *= 1. + .1 * sin(vy * .661); d = mix(d, d * 1.5 + .03, side * .55);";
            light += "out += d * d * (.25 + .75 * smoothstep(8., 24., abs(vO.x))) * .6 * (.4 + .6 * smoothstep(10., 95., vO.y));";
        }
        if self.sky { color += "d = m.color.rgb * linear(mix(m.glow.rgb, m.extra.rgb, saturate((.5 - vO.y / 1700.) / m.extra.a)));"; }
        color += match self.tex.as_str() {
            "sky-glow" | "glow" | "ring" | "glint" => "let q = vO.xy * i.own; let r = length(q);", _ => "" };
        color += match self.tex.as_str() {
            "sky-glow" => "alpha *= select(select(max(0., .1 * (1. - r) / .35), mix(.42, .1, (r - .3) / .35), r < .65), mix(1., .42, r / .3), r < .3);",
            "glow" => "alpha *= select(max(0., .42 * (1. - r) / .65), mix(1., .42, r / .35), r < .35);",
            "ring" => "let u = (r * 64. - 46.) / 17.; alpha *= select(select(saturate((1. - u) / .14), mix(.55, 1., (u - .7) / .16), u < .86), max(0., u) / .7 * .55, u < .7);",
            // five round petals, the way a small paper flower would be cut
            "glint" => "let a = atan2(q.y, q.x) / 1.2566; let w = (a - round(a)) * 1.2566; let e = vec2f(cos(w), sin(w)) * r * 32. - vec2f(12., 0.); let k = length(e / vec2f(13., 4.4)); alpha *= max(1. - smoothstep(.92, 1.08, k), .35 * exp(-max(0., k - 1.) * 3.)) * (1. - smoothstep(.9, 1., r));",
            _ => "" };
        let painted: String = match self.paint.as_str() {
            "" | "petals" | "dew" | "tail" | "rays" | "veil" => "".into(),
            "field" => "let a = n2(vW.xy * vec2f(.016, .034) + vW.z); let b = n2(vW.xy * vec2f(.06, .13) + vW.z * 2.); let k = smoothstep(.35, .7, a * .7 + b * .3); d *= .82 + .36 * k; d = mix(d, d * vec3f(1.12, 1.1, .82), k * .5);".into(),
            "tide" => "let q = vW.xz * .045 + vec2f(0., vW.y * .02); let c1 = abs(sin(q.x * 2.1 + sin(q.y * 1.7 + t * .8) * 1.4 + t * .5)); let c2 = abs(sin(q.y * 2.6 + sin(q.x * 1.9 - t * .7) * 1.5 - t * .4)); d *= 1. + .75 * pow(1. - min(c1, c2), 7.) * smoothstep(-342., -334., vW.y);".into(),
            "strata" => "let w = vW.y + sin(vW.x * .02) * 7. + n2(vW.xy * .05) * 7.; let s1 = smoothstep(.35, .65, sin(w * .11) * .5 + .5); let s2 = smoothstep(.6, .8, sin(w * .31 + 1.) * .5 + .5); d *= mix(.8, 1.1, s1); d = mix(d, d * vec3f(1.18, 1.05, .92) + .03, s2 * .7);".into(),
            "tile" => "var q = vec2f(vW.x / 34., (vW.y + 226.) / 19.); let odd = floor(q.y) - 2. * floor(floor(q.y) / 2.); q.x += step(1., odd) * .5; let c = fract(q); let g = smoothstep(.0, .06, c.x) * (1. - smoothstep(.94, 1., c.x)) * smoothstep(.0, .1, c.y) * (1. - smoothstep(.9, 1., c.y)); let h = fract(sin(dot(floor(q), vec2f(12.99, 78.2))) * 43758.5); d *= mix(.62, .9 + .3 * h, g); d = mix(d, vec3f(.85, .62, .36), g * step(.93, h) * .6);".into(),
            "pond" => "let far = clamp((-vW.z - 70.) / 330., 0., 1.); let q = vW.xz * vec2f(.022, .06); let w1 = n2(q + vec2f(t * .25, t * .5)); let w2 = n2(q * 2.3 - vec2f(t * .3, -t * .4)); let w = w1 * .6 + w2 * .4;
                d = mix(vec3f(.012, .16, .30), vec3f(.10, .50, .60), far * .8 + (w - .5) * .55); let so = (vW.x - 105.) / 70.; let sun = exp(-so * so); let gl = smoothstep(.60, .74, n2(vW.xz * vec2f(.05, .30) + vec2f(0., t * 1.1))); d += vec3f(1., .95, .75) * gl * (.12 + sun * 1.1) * (.4 + far);".into(),
            "cavelake" => "let w = n2(vW.xz * vec2f(.02, .07) + vec2f(t * .12, t * .2)); let gl = n2(vW.xz * vec2f(.05, .3) + vec2f(0., t * .7)); d = mix(vec3f(.03, .10, .26), vec3f(.12, .62, .70), w * .8); d += mix(vec3f(.9, .4, 1.), vec3f(.4, 1., 1.), smoothstep(-120., 120., vW.x)) * smoothstep(.62, .76, gl) * .55;".into(),
            soil => { let mut c = String::from("d *= .88 + .26 * n2(vW.xz * vec2f(.05, .07) + vW.y * .05); let dp = -332. - vW.y; let l = vW.y + sin(vW.x * .035) * 3. + n2(vW.xy * vec2f(.04, .1)) * 7.; var deep = d * (.86 + .3 * smoothstep(-.2, .5, sin(l * .36))); deep += .05 * step(.86, n2(vW.xy * .42));");
                c += match soil {
                    "soils" => "let dr = n2(vW.xz * vec2f(.03, .09) + 3.); let sp = n2(vW.xz * vec2f(1.6, 1.2)); d *= mix(vec3f(.8, .87, 1.), vec3f(1.05), smoothstep(.25, .75, dr)); let tw = n2(vW.xz * .4 + t * .35); d += vec3f(.9) * step(.93, sp) * smoothstep(.55, .8, tw);",
                    "soild" => "let ri = sin(vW.z * .55 + vW.x * .05 + n2(vW.xz * .045) * 7.); d *= .93 + .09 * ri; d *= .9 + .2 * n2(vW.xz * .5);",
                    _ => "let bl = n2(vW.xz * vec2f(.75, .16) + vW.y * .1); let tu = n2(vW.xz * vec2f(.11, .16) + 9.); d *= .8 + .34 * bl; d = mix(d, d * vec3f(1.22, 1.18, .7), smoothstep(.45, .8, tu) * .6); d *= mix(.72, 1., smoothstep(-333.5, -328., vW.y + bl * 2.));" };
                if soil == "soill" { c += "let da = n2(vW.xz * vec2f(.035, .06) + vec2f(t * .09, t * .05)) * .6 + n2(vW.xz * vec2f(.075, .12) - vec2f(t * .13, 0.)) * .4; d *= mix(vec3f(.66, .74, .72), vec3f(1.3, 1.24, 1.02), smoothstep(.42, .6, da));"; }
                c + "d = select(d, deep, dp > 0.);" }
        };
        color += &painted;
        // the petals start folded forward and swing open; fine veins, a darker throat, and light glowing through the edges
        if self.paint == "petals" {
            bend += "let rr = length(p.xy); let fa = (1. - i.tint.a) * 1.35 * smoothstep(1.5, 5., rr); p = vec3f(p.xy * cos(fa), p.z + rr * sin(fa));";
            color += "let rr = length(vO.xy); let an = atan2(vO.y, vO.x); let vein = pow(abs(cos(an * 17.)), 12.) * smoothstep(3.6, 6., rr) * (1. - smoothstep(9., 14.5, rr)); d *= 1. - .2 * vein; d *= mix(.66, 1., smoothstep(3.4, 7.5, rr) + step(rr, 3.4));";
            light += "let thru = smoothstep(8.5, 14.5, rr); out += d * (.1 + .3 * thru) * (.5 + .5 * abs(N.x)) + vec3f(.16, .14, .1) * thru;";
        }
        // the drop bends the garden behind it like a real bead of water
        if self.paint == "dew" {
            light += "let base = m.color.rgb; let ed = 1. - saturate(N.z); let spot = i.at.xy / f.size.xy - N.xy * vec2f(1., -1.) * (.05 + .16 * ed); let back = textureSampleLevel(behind, clamped, saturate(spot), 0.).rgb * base; let low = 1. - smoothstep(-.9, .3, N.y + N.x * .3);
                let body = mix(back, m.glow.rgb * 2. + base * vec3f(.25, .55, .95), .5); var wet = mix(body * (1.05 + low * 1.5), vec3f(.02, .2, .62) * (.4 + base), smoothstep(.28, .8, ed) * .85) + smoothstep(.45, 1., -N.y + N.x * .25) * (1. - ed) * vec3f(.7, .9, 1.) + shine_direct * 1.6 + shine_around * 1.3;
                wet += smoothstep(.955, .975, dot(N, normalize(vec3f(-.38, .5, .78)))); out = mix(out, wet, f.size.w);";
        }
        if self.paint == "tail" { color += "alpha = i.color.a * (2. - i.color.a) * .92;"; }
        // the quiet, darker air behind the play field: full strength inside, gone by the vines and the ground
        if self.paint == "veil" { color += "let e = vec2f(230. - abs(vW.x), vW.y + 345.); alpha *= smoothstep(0., 20., e.x) * smoothstep(0., 70., e.y);"; }
        if self.paint == "rays" { color += "let r = length(vO.xy) * 2.; let a = atan2(vO.y, vO.x); let w = cos((a + m.extra.x) * 11.); let v = cos((a - m.extra.x * 1.7) * 7. + 1.); let s = smoothstep(-.15, .45, w) * .75 + smoothstep(.2, .8, v) * .4; let g = pow(max(0., 1. - r), 1.5);
            d = mix(m.color.rgb, vec3f(1.), .55 * (1. - r)); alpha = min(1., s * g * 1.5 + pow(max(0., 1. - r * 1.6), 2.) * .7) * m.color.a;"; }
        let (c, l) = match self.skin.as_str() {
            "fur" => ("let lum = dot(d, vec3f(.33)); let furry = (1. - smoothstep(.8, .93, lum)) * smoothstep(.02, .07, lum); let hair = n3(vec3f(vO.x * 1.5, vO.y * .42, vO.z * 1.5) + n3(vO * .5) * 1.4); d *= 1. + (hair - .5) * .42 * furry;", "out += d * pow(1. - saturate(dot(N, V)), 1.7) * .5 * (.6 + .8 * hair);"),
            "terra" => ("let sp = n3(vO * 1.7); let big = n3(vO * .16 + 3.); d *= .93 + .16 * big + .045 * sin(vO.y * 3.3 + big * 3.); d = mix(d, d * .66, smoothstep(.8, .88, sp) * .55); d = mix(d, vec3f(1., .84, .7), smoothstep(-2.6, -.2, vO.y) * (1. - smoothstep(-.4, .6, vO.y)) * (.12 + .24 * sp));", ""),
            "gloss" => ("", "let hl = dot(N, normalize(vec3f(-.42, .62, .72))); out += smoothstep(.93, .965, hl) * .5 + smoothstep(.985, .992, dot(N, normalize(vec3f(.5, .42, .78)))) * .3; out += d * (1. - smoothstep(-.95, -.35, N.y)) * .35;"),
            "damp" => ("let mo = n3(vO * .28 + 7.); d *= .93 + .15 * mo; d *= 1. - .1 * smoothstep(.66, .74, n3(vO * .62));", "out += smoothstep(.95, .985, dot(N, normalize(vec3f(-.4, .6, .72)))) * .28; let vf = 1. - saturate(dot(N, V)); out += d * vec3f(1.1, .8, .62) * vf * vf * .35;"),
            "bell" => ("let an = atan2(vO.z, vO.x); let down = 1. - smoothstep(-17., 14., vO.y); if (vO.y < 12.) { d *= 1. - .2 * pow(abs(cos(an * 2.5)), 26.) - .09 * pow(abs(cos(an * 12.5 + n3(vO * .2) * 1.5)), 9.) * down; d = mix(d, vec3f(1., .9, .96), .35 * (1. - smoothstep(-18., -14.5, vO.y))); }", "let vf = 1. - saturate(abs(dot(N, V))); out += d * (.1 + .5 * vf * vf);"),
            _ => ("", "") };
        color += c; light += l;
        if self.shade != Shade::Basic {
            let extra = std::mem::take(&mut light);
            light = "out = m.glow.rgb; var shine_direct = vec3f(0.); var shine_around = vec3f(0.); var e = mix(f.ground.rgb, f.sky.rgb, N.y * .5 + .5); ".into();
            light += if plain { "let key = 1.;" } else { "let key = select(1., shade(vW, N), (i.which.y & 1u) != 0u);" };
            if self.shade == Shade::Standard {
                gloss = "let h = normalize(dir + V); let a = rough * rough; let a2 = a * a; let nv = saturate(dot(N, V)); let nh = saturate(dot(N, h)); let vh = saturate(dot(V, h)); let q = nh * nh * (a2 - 1.) + 1.; let D = .3183099 * a2 / (q * q); let G = .5 / max(nl * sqrt(a2 + (1. - a2) * nv * nv) + nv * sqrt(a2 + (1. - a2) * nl * nl), 1e-6); let F = f0 + (1. - f0) * exp2((-5.55473 * vh - 6.98316) * vh); o.shine = e * D * G * F;";
                light += if plain { "let rough = max(m.glow.a, .1);" } else { "let grain = max(abs(dpdx(N)), abs(dpdy(N))); let rough = min(1., max(m.glow.a, .0525) + max(grain.x, max(grain.y, grain.z)));" };
                light += " let f0 = mix(vec3f(.04), d, m.more.x); let dd = d * (1. - m.more.x);"
            } else { light += "let rough = 1.; let f0 = vec3f(0.); let dd = d;"; }
            light += if plain { "let L1 = lit(f.key_dir.xyz, f.key.rgb, N, V, dd, f0, rough); shine_direct = L1.shine; out += L1.diffuse + (saturate(dot(N, f.rim_dir.xyz)) * f.rim.rgb + e) * dd * .3183099;" } else { "let L1 = lit(f.key_dir.xyz, f.key.rgb * key, N, V, dd, f0, rough); let L2 = lit(f.rim_dir.xyz, f.rim.rgb, N, V, dd, f0, rough); let sv = f.spark_at.xyz - vW; let sd = length(sv); let near = saturate(1. - pow(sd / 260., 4.)); let L3 = lit(sv / sd, f.spark.rgb * near * near / max(pow(sd, 1.4), .01), N, V, dd, f0, rough);
                shine_direct = L1.shine + L2.shine + L3.shine; out += L1.diffuse + L2.diffuse + L3.diffuse + e * dd * .3183099;" };
            if self.shade == Shade::Standard {
                light += "let nv = saturate(dot(N, V)); let r = rough * vec4f(-1., -.0275, -.572, .022) + vec4f(1., .0425, 1.04, -.04); let a4 = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y; let fab = vec2f(-1.04, 1.04) * a4 + r.zw; let single = f0 * fab.x + fab.y; let ems = 1. - fab.x - fab.y; let multi = single * (f0 + (1. - f0) * .047619) / (1. - ems * (f0 + (1. - f0) * .047619)) * ems;
                    ";
                light += if plain { "let calm = calm_studio(N) * f.more.y; let mirror = calm_studio(normalize(mix(reflect(-V, N), N, rough * rough))) * f.more.y;" } else { "let calm = studio(N, 6.) * f.more.y; let mirror = studio(normalize(mix(reflect(-V, N), N, rough * rough)), rough * 5.) * f.more.y;" };
                light += "let both = single + multi; shine_around = mirror * single + multi * calm; out += dd * (1. - max(both.r, max(both.g, both.b))) * calm + shine_direct + shine_around;";
            }
            light += &extra;
            // a thin bright edge on every rounded thing, like light wrapping round a clay model
            if self.shade == Shade::Standard { light += "let fr = 1. - saturate(dot(N, V)); out += f.edge.rgb * fr * fr * fr * (.45 + .55 * saturate(N.y + .35)) * m.more.y * (.35 + d);"; }
        }
        let base = include_str!("shaders/scene.wgsl");
        let base = if plain { base.replace("fn n3(", "fn n3_full(").replace("//@plain", "fn n3(x: vec3f) -> f32 { return textureSampleLevel(noise, smooth_, (x.xy + x.z * vec2f(.73, .41)) / 64., 0.).r; }") } else { base.into() };
        base.replace("//@bend", &bend).replace("//@color", &color).replace("//@light", &light).replace("//@gloss", gloss)
            .replace("//@flat", if self.flat { "N = normalize(cross(dpdx(vW), dpdy(vW))); if (dot(N, V) < 0.) { N = -N; }" } else { "" })
            .replace("//@tone", if self.tone { "" } else { "&& false" })
            .replace("//@fog", if self.fog { "let fd = smoothstep(f.fog.a, f.more.x, f.cam.z - vW.z); out = mix(out, select(f.fog.rgb, srgb(f.fog.rgb), f.size.z > .5), fd);" } else { "" })
    }
}
