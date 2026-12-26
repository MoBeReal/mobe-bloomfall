//! The scenery: loads one garden and brings it to life. Mills turn, ducks swim, a train crosses the canyon,
//! and the animals watch the drop and hop when things go well.
use crate::art::hex;
use crate::gpu::{Gpu, Item, List, Paint};
use crate::pack::{Anim, Look, Pack};
use glam::{EulerRot, Mat4, Quat, Vec3};
use std::f32::consts::PI;

const FILES: [&[u8]; 11] = [
    include_bytes!("../assets/garden0.pack"), include_bytes!("../assets/garden1.pack"), include_bytes!("../assets/garden2.pack"), include_bytes!("../assets/garden3.pack"), include_bytes!("../assets/garden4.pack"), include_bytes!("../assets/garden5.pack"),
    include_bytes!("../assets/garden6.pack"), include_bytes!("../assets/garden7.pack"), include_bytes!("../assets/garden8.pack"), include_bytes!("../assets/garden9.pack"), include_bytes!("../assets/garden10.pack")];
const GY: f32 = -327.; // ground level
const RAIL: f32 = -186.; // the canyon railway

/// What the animals notice: the drop in flight, and how happy everyone is.
#[derive(Default, Clone, Copy)]
pub struct Seen { pub t: f32, pub x: f32, pub y: f32, pub fly: f32, pub joy: f32, pub wind: f32, pub won: f32, pub hour: usize }

pub struct Garden { pub pack: Pack, pub world: usize, anims: Vec<(usize, Anim)>, shape: usize, edges: Vec<(usize, Vec<Mat4>)> }

pub fn place(p: [f32; 3], r: [f32; 3], s: [f32; 3]) -> Mat4 { Mat4::from_scale_rotation_translation(s.into(), Quat::from_euler(EulerRot::XYZ, r[0], r[1], r[2]), p.into()) }
fn at(x: f32, y: f32, z: f32, ry: f32, rz: f32, s: f32) -> Mat4 { place([x, y, z], [0., ry, rz], [s; 3]) }
fn sin(v: f32) -> f32 { v.sin() }

/// Adds a model and everything attached to it to the picture.
pub struct How { pub cast: Option<bool>, pub recv: Option<bool>, pub paint: Option<u32>, pub layer: Option<u8> }
pub const AS_IS: How = How { cast: None, recv: None, paint: None, layer: None };
#[allow(clippy::too_many_arguments)]
pub fn emit(list: &mut List, g: &Gpu, p: &Pack, shape: usize, paints: u32, node: usize, over: Mat4, how: &How) {
    let n = &p.nodes[node];
    if !n.shown { return; }
    let here = over * n.local();
    if let Some(mesh) = n.mesh {
        let m = &p.mats[n.mat];
        let mut it = Item { at: here, tint: Vec3::ONE, own: if m.tex.is_empty() { 1. } else { std::f32::consts::SQRT_2 / p.meshes[mesh].r }, paint: how.paint.unwrap_or(paints + n.mat as u32), cast: how.cast.unwrap_or(n.cast), recv: how.recv.unwrap_or(n.recv), layer: how.layer.unwrap_or(n.layer), order: n.order, ghost: false };
        let surface = g.shapes[shape].surfaces[n.mat];
        if m.sway != 0. { it.own = 0.; }
        match &n.copies {
            None => list.put(g, shape, mesh, surface, &it),
            Some(all) => for (i, c) in all.iter().enumerate() {
                it.at = here * *c;
                if let Some(t) = n.tints.get(i) { it.tint = *t; }
                if m.sway != 0. { it.own = c.w_axis.x * 0.021 + c.w_axis.z * 0.03; }
                list.put(g, shape, mesh, surface, &it);
            }
        }
    }
    for &k in &n.kids { emit(list, g, p, shape, paints, k, here, how); }
}

impl Garden {
    pub fn load(world: usize) -> Garden {
        let mut pack = Pack::load(FILES[world]);
        // grass and flowers lean well over in the wind, tall reeds and kelp a little less
        for n in &pack.nodes { if let Some(m) = n.mesh { let (tall, m) = (pack.meshes[m].at.y + pack.meshes[m].r, &mut pack.mats[n.mat]); if m.sway != 0. && !m.leaf { m.sway = (900. / (tall * tall)).min(0.1); } } }
        let anims: Vec<(usize, Anim)> = pack.nodes.iter().enumerate().flat_map(|(i, n)| n.anims.iter().map(move |a| (i, a.clone()))).collect();
        let edges = anims.iter().filter(|a| a.1.k == "edge").map(|a| (a.0, pack.nodes[a.0].copies.clone().unwrap())).collect();
        Garden { pack, world, anims, shape: 0, edges }
    }
    pub fn send(&mut self, g: &mut Gpu, slot: usize) { self.shape = g.shape(&self.pack, Some(slot)); }
    pub fn look(&self) -> &Look { self.pack.look.as_ref().unwrap() }

    /// Moves the leaves that lean in from both sides to where the window ends.
    pub fn fit(&mut self, edge: f32, top: f32) {
        let k = ((edge - 200.) / 260. + 0.8).clamp(0.8, 1.7) / 1.7;
        for (n, all) in &self.edges {
            self.pack.nodes[*n].copies = Some(all.iter().map(|m| {
                let p = m.w_axis;
                Mat4::from_translation(Vec3::new(p.x.signum() * (edge + 26.), if p.y > 0. { p.y + top - 350. } else { p.y }, p.z)) * Mat4::from_scale(Vec3::splat(k)) * Mat4::from_mat3(glam::Mat3::from_mat4(*m))
            }).collect());
        }
    }

    pub fn draw(&mut self, list: &mut List, g: &Gpu, s: &Seen, walls: bool) {
        let first = list.paint(Paint::plain(Vec3::ONE, 1.)) + 1;
        for p in &g.shapes[self.shape].paints { list.paint(*p); }
        for i in 0..self.anims.len() { let (n, a) = self.anims[i].clone(); self.move_part(n, &a, s, walls, list, first); }
        emit(list, g, &self.pack, self.shape, first, 0, Mat4::IDENTITY, &AS_IS);
    }

    fn move_part(&mut self, i: usize, a: &Anim, s: &Seen, walls: bool, list: &mut List, first: u32) {
        let (t, joy) = (s.t, s.joy);
        let bright = matches!(self.world, 0 | 1 | 7 | 8 | 10);
        let night = bright && s.hour == 2;
        let dark = night as u8 as f32;
        let mat = self.pack.nodes[i].mat;
        let emissive = self.pack.mats[mat].emissive;
        let mut glow = |k: f32| { let p = list.paint_mut(first + mat as u32); let c = emissive * k; p.glow[..3].copy_from_slice(&[c.x, c.y, c.z]); };
        let parts = |p: &Pack, name: &str| p.part(i, name);
        let k = a.i as f32;
        let wrap = |x: f32, l: f32| (x + l).rem_euclid(2. * l) - l;
        match a.k.as_str() {
            "trellis" => self.pack.nodes[i].shown = walls,
            "shaft" => list.paint_mut(first + mat as u32).color[3] = a.a * (1. - 0.75 * dark) * (0.7 + 0.4 * sin(t * 0.5 + k * 1.9)),
            "drift" => self.pack.nodes[i].pos.x = wrap(a.x + t * a.v, a.wide * 1.5 + 120.),
            "flutter" => {
                let mut all = Vec::with_capacity(a.n * 2);
                for i in 0..a.n {
                    let p = i as f32 * 2.4 + a.y;
                    let (z, half) = (a.z + sin(p * 3.) * 10., (i as f32 / 2.).ceil());
                    let side = if i % 2 == 1 { -1. } else { 1. };
                    let (body, beat) = if a.bird {
                        let l = a.span * 1.5;
                        (place([wrap(t * a.v + side * half * 3. - half * 24. + a.y * 7., l), a.y - side * half * 11. + sin(t * 0.7 + p) * 6., z], [0.; 3], [a.s; 3]), 0.15 + sin(t * 7. + p) * 0.55)
                    } else {
                        let q = t * a.v + p * 2.;
                        (place([sin(q * 0.7 + p) * a.span.min(330.) * 0.55 + sin(q * 1.9) * 26., a.y + sin(q * 1.3 + p) * 60. + sin(t * 5. + p) * 4., z], [-0.5, (q * 0.7 + p).cos() * 0.7, sin(q * 1.1) * 0.4], [a.s * 1.45; 3]), 0.75 + sin(t * 15. + p) * 0.7)
                    };
                    all.push(body * Mat4::from_rotation_y(-beat));
                    all.push(body * Mat4::from_rotation_y(beat) * Mat4::from_scale(Vec3::new(-1., 1., 1.)));
                }
                self.pack.nodes[i].copies = Some(all);
            }
            "leaves" => self.pack.nodes[i].copies = Some(a.list.iter().enumerate().map(|(i, l)| { let (u, y, z, p, v) = (l[0], l[1], l[2], l[3], l[4]);
                place([u * a.wide + sin(t * 0.8 + p) * 26., 400. - (y + t * v) % 760., z], [t * 0.9 + p, t * 0.5 + p, sin(t * 0.8 + p) * 0.9], [0.8 + (i % 4) as f32 * 0.15; 3]) }).collect()),
            "shooting-star" => {
                let (n, u) = ((t / 6.5).floor(), (t % 6.5) / 0.9);
                let (q, d) = (&mut self.pack.nodes[i], u * 420.);
                q.shown = u < 1.;
                q.rot.z = -0.45 - (n % 3.) * 0.12;
                q.pos = Vec3::new((n * 197.) % 300. - 330. + q.rot.z.cos() * d, 330. - (n * 71.) % 90. + sin(q.rot.z) * d, -600.);
                list.paint_mut(first + mat as u32).color[3] = sin(u.min(1.) * PI);
            }
            "rain-rings" => self.pack.nodes[i].copies = Some((0..7).map(|i| {
                let c = t / 2.6 + i as f32 / 7.;
                let (k, u) = (c.floor(), c.fract());
                let e = ((k as f64 * 91.7 + i as f64 * 37.3).sin() * 43758.5) as f32;
                let w = e - e.floor();
                at((w * 2. - 1.) * a.wide.min(260.), GY + 9.4, -66. - (w * 13.).fract() * 210., 0., 0., if u < 0.7 { 3. + u * 34. } else { 0.001 })
            }).collect()),
            "critter" => {
                let q = t + a.seed * 9.;
                let look = (3. * (sin(q * 0.4) + 0.5 * sin(q * 0.17))).tanh() * 0.5;
                let to = ((s.x - a.x) / 240.).clamp(-1., 1.) - a.idle;
                let h = sin(q * 6.5).abs() * joy;
                let (head, eyes) = (parts(&self.pack, "head"), parts(&self.pack, "eyes"));
                self.pack.nodes[head].rot = Vec3::new(0.04 * sin(q * 1.3) - ((s.y - GY - a.neck) / 640.).clamp(0., 0.65) * s.fly, look + (to - look) * s.fly, 0.09 * sin(q * 0.33));
                self.pack.nodes[eyes].scale.y = if q % 3.9 < 0.15 { 0.1 } else { 1. };
                let n = &mut self.pack.nodes[i];
                n.pos.y = GY - 1. + h * 13.;
                n.scale = Vec3::new(1. + 0.06 * (joy - h), 1. + 0.05 * h + 0.012 * sin(q * 2.2), 1.) * a.s;
            }
            "bulbs" => glow(1.6 + dark * 1.4),
            "warm" => self.pack.nodes[i].shown = night,
            "lotus" => self.pack.nodes[i].pos.y = sin(t * 1.2) * 1.2,
            "boat" => { let n = &mut self.pack.nodes[i]; n.pos.y = GY + 18. + sin(t * 0.9) * 1.4; n.rot.z = sin(t * 0.7) * 0.035; }
            "duck" => {
                let w = a.wide.min(330.) * 2. + 160.;
                let hop = sin(t * 6. + k * 0.9).abs() * joy;
                let n = &mut self.pack.nodes[i];
                n.pos.x = (t * 9. + w * 0.5 + 40.) % w - w / 2. - [0., 34., 54., 73.][a.i] + sin(t * 0.8 + k) * 2.;
                n.pos.y = GY + 8. + sin(t * 2. + k * 1.3) * 0.8 + hop * if a.i > 0 { 11. } else { 8. };
                n.rot.z = sin(t * 2.2 + k) * 0.04 + hop * 0.3;
            }
            "mill" => self.pack.nodes[i].rot.z = -s.wind * a.v,
            "owl" => {
                let yaw = ((sin(t * 0.45) + 0.5 * sin(t * 0.17)) * 3.).tanh() * 0.75 + 0.15;
                let (head, eyes) = (parts(&self.pack, "head"), parts(&self.pack, "eyes"));
                self.pack.nodes[head].rot = Vec3::new(-((s.y - GY - 135.) / 420.).clamp(-0.5, 0.6) * s.fly, yaw + (((s.x + 158.) / 260.).min(1.1) - yaw) * s.fly, 0.12 * sin(t * 0.31));
                self.pack.nodes[eyes].scale.y = if t % 4.3 < 0.16 || t % 11. < 0.14 { 0.12 } else { 1. };
                let n = &mut self.pack.nodes[i];
                n.pos.y = GY + 109. + sin(t * 7.).abs() * 7. * joy;
                n.rot.z = sin(t * 7.) * 0.14 * joy;
            }
            "lamp" => self.pack.nodes[i].scale = Vec3::splat(1. + 0.04 * sin(t * 5. + k * 2.)),
            "snowman" => { let n = &mut self.pack.nodes[i]; n.rot = Vec3::new(n.rot.x, 0.3 + s.x / 420. * s.fly, sin(t * 6.) * 0.13 * joy); let q = sin(t * 12.) * joy; n.scale = Vec3::new(1. + 0.05 * q, 1. - 0.06 * q, 1.); }
            "hut" => glow(0.42 + 0.1 * sin(t * 3.1) * sin(t * 7.3)),
            "turtle" => {
                let l = a.wide.min(420.) + 120.;
                let u = (t * 15. + l * 0.75) % (4. * l);
                let back = u > 2. * l;
                let f = sin(t * 1.9);
                for q in 0..4 { let fin = parts(&self.pack, &format!("fin{q}")); self.pack.nodes[fin].rot.x = if q % 2 == 1 { -1. } else { 1. } * if q < 2 { f * 0.55 } else { -f * 0.3 }; }
                let n = &mut self.pack.nodes[i];
                n.pos = Vec3::new(if back { 3. * l - u } else { u - l }, 20. + sin(t * 0.33) * 40., -260.);
                n.rot = Vec3::new(0.45, if back { PI } else { 0. }, sin(t * 0.33 + 1.6) * 0.16 + joy * 0.5 * sin(t * 3.));
            }
            "school" => { let l = a.wide * 1.3; self.pack.nodes[i].copies = Some(a.off.iter().map(|o| { let (dx, dy, dz, p, k) = (o[0], o[1], o[2], o[3], o[4]);
                at((t * a.v * a.d + dx + l).rem_euclid(2. * l) - l, a.y + dy + sin(t * 1.3 + p) * 7., a.z + dz, sin(t * 7. + p) * 0.16 + if a.d < 0. { PI } else { 0. }, (t * 1.3 + p).cos() * 0.1 * a.d, k * 1.25) }).collect()); }
            "jelly" => { let (x, y, z, m, q) = (a.b[0], a.b[1], a.b[2], a.b[3], sin(t * 1.5 + k * 2.)); let n = &mut self.pack.nodes[i];
                n.pos = Vec3::new(x + sin(t * 0.2 + k) * 24., y + sin(t * 0.35 + k) * 26. + q * 4., z); n.scale = Vec3::new(1. - q * 0.07, 1. + q * 0.09, 1. - q * 0.07) * m; }
            "train" => { let l = a.wide.min(420.) + 250.; let n = &mut self.pack.nodes[i]; n.pos.x = (t * 14. + s.wind * 8. + l * 1.02) % (2. * l + 60.) - l; n.pos.y = RAIL + 1. + sin(t * 5.).abs() * 0.8 + joy * sin(t * 9.).abs() * 4.; }
            "steam" => { let l = a.wide.min(420.) + 250.; let x = (t * 14. + s.wind * 8. + l * 1.02) % (2. * l + 60.) - l; let (y, z) = (RAIL, -232.);
                self.pack.nodes[i].copies = Some((0..9).map(|i| { let i = i as f32; let u = (t * 0.45 + i / 9.) % 1.; at(x + 29. - u * 74., y + 76. + u * 50. + sin(i * 2.4 + t) * 3., z, 0., 0., (5. + u * 14.) * ((1. - u) * 3.).min(1.)) }).collect()); }
            "balloon" => { let n = &mut self.pack.nodes[i]; n.pos.y = a.y + sin(t * 0.5 + k * 2.) * 9.; n.rot.y = t * 0.15 + k; }
            "tumbleweeds" => self.pack.nodes[i].copies = Some((0..2).map(|i| { let i = i as f32; let l = a.wide + 80.; let x = (t * (26. + i * 11.) + i * 300.) % (2. * l) - l; at(x, GY + 13. + sin(t * 2.6 + i).abs() * 10., -58. - i * 26., 0., -x / 15., 1. - i * 0.2) }).collect()),
            "sails" => self.pack.nodes[i].rot.z = -s.wind * 0.7,
            "sea" => self.pack.nodes[i].pos.x = (t * a.v).rem_euclid(a.st) - a.st / 2.,
            "isle" => self.pack.nodes[i].pos.y = a.y + sin(t * 0.45 + k * 1.7) * 6.,
            "waterfall" => self.pack.nodes[i].scale.x = 1. + 0.07 * sin(t * 5.),
            "kite" => { let n = &mut self.pack.nodes[i]; n.pos.x = a.x + sin(t * 0.6 + k * 2.) * 20.; n.pos.y = a.y + sin(t * 0.9 + k) * 10.; n.rot.z = sin(t * 0.8 + k) * 0.35; }
            "worms" => glow(1.4 + joy * 1.6 + 0.5 * sin(t * 1.3)),
            "crystal" => glow(0.68 + 0.2 * sin(t * 0.9 + k * 1.7)),
            "lamp-glow" => list.paint_mut(first + mat as u32).color[3] = [0., 0.35, 1.][s.hour] * 0.5 + joy * 0.2,
            "lanterns" => {
                glow(0.45 + [0., 0.35, 1.][s.hour] * 0.75 + joy * 0.7 + 0.06 * sin(t * 3.));
                let row = a.list.iter().map(|q| at(q[0], q[1], q[2], 0., sin(t * 1.3 + q[0] * 0.02 + k) * 0.1, q[3])).collect();
                self.pack.nodes[i].copies = Some(row);
            }
            "flame" => glow(1.4 + 0.3 * sin(t * 9.) + joy),
            // evenings: a darker sky with stars, fireflies, and sky lanterns when the last coral bud blooms
            "haze" => if bright { list.paint_mut(first + mat as u32).color[3] = a.o * if night { 0.3 } else { 1. } },
            "sky" => if night { if let Some(c) = &a.eve { let c = hex(u32::from_str_radix(&c[1..], 16).unwrap()); list.paint_mut(first + mat as u32).color[..3].copy_from_slice(&[c.x, c.y, c.z]); } },
            "rainbow" => self.pack.nodes[i].shown = !night,
            "eve-stars" => { let n = &mut self.pack.nodes[i]; n.shown = night; if night { n.copies = Some(a.list.iter().map(|l| at(l[0], l[1], -700., 0., 0., l[2] * (0.8 + 0.35 * sin(t * 1.6 + l[3] * 3.)))).collect()); } }
            "eve-flies" => { let n = &mut self.pack.nodes[i]; n.shown = night; if night {
                let b: Vec<f32> = a.list.iter().map(|l| sin(t * l[4] * 1.7 + l[3]).max(0.)).collect();
                n.copies = Some(a.list.iter().zip(&b).map(|(l, b)| at(l[0] + sin(t * l[4] * 0.6 + l[3]) * 26., l[1] + sin(t * l[4] + l[3] * 2.) * 13., l[2], 0., 0., 0.7 + b * 0.6)).collect());
                n.tints = b.iter().map(|b| Vec3::splat(0.12 + b * 1.5)).collect(); } }
            "eve-lanterns" | "eve-aura" => { let aura = a.k == "eve-aura"; let n = &mut self.pack.nodes[i]; n.shown = night && s.won > 0.; if n.shown { n.copies = Some(a.list.iter().map(|l| { let (x, start, v, z, k, q) = (l[0], l[1], l[2], l[3], l[4], l[5]); let u = (s.won - start).max(0.);
                let (px, py) = (x + sin(u * 0.9 + q) * 16., if u > 0. { GY - 40. + u * v } else { -2000. }); if aura { at(px, py - 2., z + 4., 0., 0., k * 2.3) } else { at(px, py, z, q, sin(u * 1.3 + q) * 0.12, k) } }).collect()); } }
            _ => {}
        }
    }
}
