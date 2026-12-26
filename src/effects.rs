//! Petals, sparks, floating words and rings of light. None of it touches the rules.
use crate::art::{tone, GARDENERS, GOLD};
use crate::game::{PegKind, W};
use crate::num::Rng;
use crate::stage::{Petal, Spark};
use crate::ui::{rgb, rgba, Side, Ui, Weight};
use std::f64::consts::{PI, TAU};

pub struct Word { pub x: f64, pub y: f64, pub s: String, pub size: f64, pub col: u32, pub t: f64, pub life: f64 }
pub struct Ring { pub x: f64, pub y: f64, pub t: f64, pub col: u32, pub big: bool }

/// A puff of sparks. Unset parts take the usual look.
#[derive(Clone, Copy)]
pub struct Puff<'a> { /** direction, or all around */ pub dir: Option<f64>, pub wide: f64, pub sp: f64, /** start this far out */ pub from: f64, /** scatter the start */ pub over: f64, /** towards the middle */ pub pull: bool, pub g: f64, pub drag: f64, pub s: f64, pub star: f64, pub life: f64, pub col: &'a [u32] }
pub const PUFF: Puff<'static> = Puff { dir: None, wide: 0.7, sp: 70., from: 0., over: 0., pull: false, g: -14., drag: 1.8, s: 6., star: 0., life: 0.9, col: &[0xffffff] };
pub const UP: Option<f64> = Some(-PI / 2.);
pub const DOWN: Option<f64> = Some(PI / 2.);

pub struct Effects {
    pub petals: Vec<Petal>, pub sparks: Vec<Spark>, pub words: Vec<Word>, pub rings: Vec<Ring>, pub shake: f64, pub r: Rng,
    /// Less of everything: the light setting, or a computer that is struggling.
    pub light: bool, pub slow: bool, pub calm: bool,
}
impl Effects {
    pub fn new(seed: i64) -> Effects { Effects { petals: vec![], sparks: vec![], words: vec![], rings: vec![], shake: 0., r: Rng::new(seed), light: false, slow: false, calm: false } }
    pub fn clear(&mut self) { self.petals.clear(); self.sparks.clear(); self.words.clear(); self.rings.clear(); self.shake = 0.; }
    pub fn n(&mut self) -> f64 { self.r.next() }
    pub fn jolt(&mut self, k: f64) { if !self.calm { self.shake = self.shake.max(k); } }
    pub fn ring(&mut self, x: f64, y: f64, t: f64, col: u32, big: bool) { self.rings.push(Ring { x, y, t, col, big }); }
    pub fn text(&mut self, x: f64, mut y: f64, s: &str, size: f64, col: u32, life: f64) {
        let half = (s.chars().count() as f64 * size * 0.3).max(26.);
        if size > 17. { for _ in 0..4 { if !self.words.iter().any(|q| q.size > 17. && q.t < q.life * 0.7 && (q.x - x).abs() < 90. && (q.y - q.t / q.life * 18. - y).abs() < 24.) { break; } y -= 26.; } }
        self.words.push(Word { x: if half > 190. { 200. } else { x.min(394. - half).max(half + 6.) }, y, s: s.into(), size, col, t: 0., life });
        if self.words.len() > 60 { self.words.remove(0); }
    }
    /// Petals of a bud's colours.
    pub fn burst(&mut self, x: f64, y: f64, kind: PegKind, n: usize, sp: f64) { let t = tone(kind); self.scatter(x, y, [t.a, t.b], n, sp); }
    pub fn ice(&mut self, x: f64, y: f64) { self.scatter(x, y, [0xffffff, 0xbfe6ff], 8, if self.light { 70. } else { 75. }); }
    fn scatter(&mut self, x: f64, y: f64, col: [u32; 2], n: usize, sp: f64) {
        let n = if self.calm { n.div_ceil(3) } else { n };
        for _ in 0..n {
            if self.petals.len() >= if self.light { 120 } else { 260 } { break; }
            let (a, v) = (self.n() * TAU, sp * (0.4 + self.n()));
            let q = Petal { x, y, vx: a.cos() * v, vy: a.sin() * v - 40., z: 4. + self.n() as f32 * 10., vz: (self.n() as f32 - 0.25) * 150., r: self.n() * 6., w: (self.n() - 0.5) * 9., s: 2.6 + self.n() * 3., col: col[(self.n() < 0.5) as usize], t: 0., life: 0.8 + self.n() * 0.9 };
            self.petals.push(q);
        }
    }
    pub fn puff(&mut self, x: f64, y: f64, n: f64, o: Puff) {
        let (share, room) = if self.calm { (0.2, 40) } else if self.light { (0.35, 110) } else if self.slow { (0.6, 190) } else { (1., 420) };
        let n = n * share;
        let n = n.floor() as usize + (self.n() < n % 1.) as usize;
        for _ in 0..n {
            if self.sparks.len() >= room { break; }
            let a = match o.dir { None => self.n() * TAU, Some(d) => d + (self.n() - 0.5) * o.wide };
            let v = o.sp * (0.35 + self.n() * 0.8) * if o.pull { -1. } else { 1. };
            let q = Spark { x: x + a.cos() * o.from + (self.n() - 0.5) * o.over, y: y + a.sin() * o.from, vx: a.cos() * v, vy: a.sin() * v, g: o.g, drag: o.drag, s: o.s * (0.6 + self.n() * 0.8), col: o.col[(self.n() * o.col.len() as f64) as usize], star: self.n() < o.star, t: 0., w: (self.n() - 0.5) * 5., r: self.n() * TAU, p: self.n() * TAU, life: o.life * (0.6 + self.n() * 0.7) };
            self.sparks.push(q);
        }
    }
    /// Each gardener's power has its own burst.
    pub fn flourish(&mut self, g: usize, x: f64, y: f64) {
        let col = &GARDENERS[g].tint[..];
        let p = Puff { col, ..PUFF };
        match g {
            0 => for s in [-1., 1.] { self.puff(x, y, 22., Puff { dir: Some(-PI / 2. + s * 0.95), wide: 0.35, sp: 260., g: 300., drag: 0.9, s: 9., life: 1., star: 0.3, ..p }); }, // honey thrown to both sides
            1 => { self.puff(x, y, 46., Puff { from: 120., sp: 150., pull: true, g: 0., drag: 0.5, s: 8., star: 0.5, life: 0.95, ..p }); for t in [0., -0.14, -0.28] { self.ring(x, y, t, 0xd8b8ff, true); } } // light falls inwards
            2 => { self.puff(x, y, 40., Puff { sp: 210., g: 520., drag: 0.7, s: 9., life: 0.9, ..p }); self.jolt(5.); } // grit and a thud
            3 => for i in 0..9 { self.puff(24. + i as f64 * 44., 636., 6., Puff { dir: UP, wide: 0.25, sp: 330. - (i as f64 - 4.).abs() * 38., g: 420., drag: 0.5, s: 7., life: 1.2, ..p }); }, // jets along the lily pad
            4 => { self.burst(x, y, PegKind::Coral, if self.light { 18 } else { 40 }, 240.); self.puff(x, y, 34., Puff { sp: 300., drag: 3.2, g: 0., star: 0.8, s: 11., life: 0.8, ..p }); self.ring(x, y, -0.08, 0xffc0d0, true); self.jolt(3.); }
            5 => self.puff(x, y + 30., 44., Puff { over: 70., dir: UP, wide: 0.2, sp: 380., g: -60., drag: 1., s: 7., life: 1., star: 0.2, ..p }), // a gust from below
            6 => for d in [0., PI] { self.puff(x, y, 34., Puff { dir: Some(d), wide: 0.12, sp: 430., g: -30., drag: 1.1, s: 8., life: 1.1, star: 0.15, ..p }); }, // a wave each way
            7 => { self.puff(x, y, 46., Puff { from: 14., sp: 240., g: 260., drag: 1.4, s: 10., life: 1., star: 0.15, ..p }); self.ring(x, y, -0.1, 0xbfeaff, true); }
            8 => { self.puff(200., 84., 60., Puff { over: 380., dir: DOWN, wide: 0.3, sp: 60., g: 90., drag: 0.6, s: 12., life: 1.1, ..p }); self.puff(x, y, 20., Puff { sp: 150., drag: 2.4, s: 8., life: 0.8, ..p }); } // a cloudburst under the leaves
            9 => { for t in [0., -0.12, -0.24, -0.36] { self.ring(x, y, t, 0xc8a0ff, true); } self.puff(x, y, 30., Puff { from: 18., sp: 190., g: 0., drag: 2.6, star: 0.4, s: 9., life: 0.9, ..p }); } // rings of sound
            _ => for i in 0..3 { self.puff(x, y, 18., Puff { dir: Some(-PI / 2. + (i as f64 - 1.) * 0.7), wide: 0.18, sp: 380., g: 420., drag: 0.8, s: 8., life: 1.1, star: 0.7, ..p }); }, // three fuses spit sparks
        }
    }
    /// The garden rains petals and gold when the points multiply.
    pub fn shower(&mut self) {
        for i in 0..9 { let y = 110. + self.n() * 40.; self.burst(20. + i as f64 * 45., y, [PegKind::Coral, PegKind::Bonus, PegKind::Sky][i % 3], if self.light { 1 } else { 3 }, 40.); }
        self.puff(200., 118., 34., Puff { over: 380., dir: DOWN, wide: 1., sp: 60., g: 40., drag: 0.8, star: 0.6, s: 8., life: 1.6, col: &GOLD, ..PUFF });
    }
    pub fn confetti(&mut self) { let (x, y, k) = (self.n() * W, self.n() * 300., (self.n() * 4.) as usize); self.burst(x, y, [PegKind::Coral, PegKind::Bonus, PegKind::Power, PegKind::Sky][k], 2, 60.); }

    /// Moves everything on: `d` in real seconds, `dv` in the garden's own time, which slow motion stretches.
    pub fn step(&mut self, d: f64, dv: f64) {
        self.shake = (self.shake - d * 9.).max(0.);
        for p in &mut self.sparks { p.t += dv; let k = (1. - p.drag * dv).max(0.); p.vx *= k; p.vy = p.vy * k + p.g * dv; p.x += (p.vx + (p.p + p.t * 3.).sin() * 7.) * dv; p.y += p.vy * dv; p.r += p.w * dv; }
        self.sparks.retain(|p| p.t < p.life);
        for p in &mut self.petals { p.t += dv; p.vy += 130. * dv; p.vx *= 1. - 1.4 * dv; p.vy *= 1. - 1.1 * dv; p.x += p.vx * dv; p.y += p.vy * dv; p.r += p.w * dv; }
        self.petals.retain(|p| p.t < p.life);
        for q in &mut self.words { q.t += d; } self.words.retain(|q| q.t < q.life);
        for q in &mut self.rings { q.t += d; } self.rings.retain(|q| q.t < 0.6);
    }
    pub fn draw_rings(&self, ui: &mut Ui) {
        for r in &self.rings { if r.t < 0. { continue; } let k = (10. + r.t * if r.big { 170. } else { 55. }) as f32; ui.ring(r.x as f32, r.y as f32, k, k, 0., 3., rgba(r.col, (1. - r.t / 0.6).max(0.) as f32)); }
    }
    pub fn draw_words(&self, ui: &mut Ui) {
        for t in &self.words {
            if t.t < 0. { continue; }
            let u = t.t / t.life;
            ui.alpha = ((1. - u) * 3.).min(1.) as f32;
            ui.label(&t.s, t.x as f32, (t.y - u * 18.) as f32, (t.size * if u < 0.12 { 0.6 + u * 3.6 } else { 1. }) as f32, Weight::Heavy, rgb(t.col), Side::Middle);
        }
        ui.alpha = 1.;
    }
}
