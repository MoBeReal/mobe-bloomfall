//! Puts the whole 3D picture together: the garden, the play field on the plane z = 0, and the title picture.
//! The camera looks at the field through an off-centre window, so aiming stays exact while the scenery shifts behind it.
use crate::art::{hex, hsl, tone, Drop, GARDENERS, WORLDS};
use crate::game::{Game, PegKind, Phase, ORIGIN};
use crate::garden::{emit, place, Garden, How, Seen, AS_IS};
use crate::gpu::{lens, look_at, ortho, Eye, Gpu, Item, List, Mood, Paint};
use crate::levels::Kind;
use crate::num::Rng;
use crate::pack::{Pack, STRIDE};
use crate::surface::Surface;
use glam::{Mat4, Vec3, Vec4};
use std::f32::consts::{PI, TAU};

const SPLIT: [f32; 11] = [-70., -170., -140., -128., -150., -215., -100., -150., -150., -150., -150.];
const D: f32 = 820.;
/// Three times of day, so the levels of one garden don't look alike: sky tint, ground tint, sunlight, brightness.
const HOURS: [([f32; 3], [f32; 3], [f32; 3], f32); 3] = [([1.; 3], [1.; 3], [1.; 3], 1.), ([1.06, 0.97, 0.93], [1.1, 1., 0.84], [1.12, 0.9, 0.66], 1.05), ([0.66, 0.7, 1.02], [0.72, 0.78, 1.06], [0.78, 0.84, 1.12], 0.84)];
/// The glow along the horizon: peach at golden hour, violet in the evening; faint where there is no open sky.
const DUSK: [[f32; 4]; 3] = [[1., 1., 1., 0.], [1.62, 0.86, 0.4, 0.72], [1.12, 0.7, 1.4, 0.45]];
/// How dark the air behind the play field is, by day, at golden hour and in the evening.
const VEIL: [f32; 3] = [0.8, 0.78, 0.74];
const OPEN: [f32; 11] = [0.7, 1., 0.8, 0.5, 0.45, 0.8, 0.3, 1., 0.8, 0.25, 0.9];
const TAIL: usize = 34;

/// Where a point of the field stands in the 3D world.
fn v(x: f64, y: f64, z: f32) -> [f32; 3] { [(x - 200.) as f32, (350. - y) as f32, z] }
fn all(s: f32) -> [f32; 3] { [s; 3] }
/// 0 to 1 with a little overshoot on the way.
fn spring(u: f32, a: f32) -> f32 { let u = u.clamp(0., 1.); if u <= 0. { 0.001 } else { 1. + (a + 1.) * (u - 1.).powi(3) + a * (u - 1.).powi(2) } }
/// How far to move towards a goal this frame, for a rate given per 1/60 second.
fn ease(rate: f32, dt: f32) -> f32 { 1. - (1. - rate).powf(dt * 60.) }

/// When things in the field were last touched, for wobbles and flashes. Times are on the view's clock; `NEVER` = not yet.
pub const NEVER: f64 = -9.;
#[derive(Default, Clone)]
pub struct Marks { pub peg: Vec<f64>, pub wave: Vec<f64>, pub cap: Vec<f64>, pub hole: Vec<f64>, pub prism: Vec<f64>, pub cloud: Vec<f64>, pub pots: Option<f64>, pub pot: [f64; 5], pub born: Option<f64>, pub bloom: Option<f64> }
impl Marks {
    pub fn of(g: &Game) -> Marks { Marks { peg: vec![NEVER; g.pegs.len()], wave: vec![f64::MAX; g.pegs.len()], cap: vec![NEVER; g.caps.len()], hole: vec![NEVER; g.holes.len()], prism: vec![NEVER; g.prisms.len()], cloud: vec![NEVER; g.clouds.len()], pots: None, pot: [f64::MAX; 5], born: None, bloom: None } }
}
#[derive(Clone, Copy)] pub struct Hit { pub x: f64, pub y: f64, pub kind: PegKind, pub at: f64 }
#[derive(Clone, Copy)] pub struct Petal { pub x: f64, pub y: f64, pub vx: f64, pub vy: f64, pub z: f32, pub vz: f32, pub r: f64, pub w: f64, pub s: f64, pub col: u32, pub t: f64, pub life: f64 }
#[derive(Clone, Copy)] pub struct Spark { pub x: f64, pub y: f64, pub vx: f64, pub vy: f64, pub g: f64, pub drag: f64, pub s: f64, pub col: u32, pub star: bool, pub t: f64, pub w: f64, pub r: f64, pub p: f64, pub life: f64 }
#[derive(Clone, Copy)] pub struct Power { pub g: usize, pub x: f64, pub y: f64, pub at: f64 }

/// Everything the picture needs to know about this moment.
pub struct View<'a> {
    pub game: Option<&'a Game>, pub marks: &'a Marks, pub world: usize, pub hour: usize, pub clock: f64, pub dt: f32,
    pub cam: [f64; 3], pub jolt: [f64; 2], pub angle: f64, pub kick: f32, pub cheer: f32, pub squash: f32, pub gloom: bool, pub snub: bool, pub tilt: f32, pub powered: Option<Power>, pub hit: Option<Hit>,
    pub petals: &'a [Petal], pub sparks: &'a [Spark], pub pops: &'a [usize], pub drop: &'a Drop, pub calm: bool,
    /// The title picture: where its foot is in the window, and its scale. None hides it.
    pub hero: Option<[f32; 3]>, pub grown: &'a [(usize, usize)],
}

struct Splash { x: f32, y: f32, at: f64, vx: f32, vy: f32, vz: f32, s: f32, l: f32 }
#[derive(Default)] struct Ribbon { ball: Option<u32>, pts: Vec<(f32, f32, f64)> }
#[derive(Clone, Copy, Default)] struct Wobble { id: u32, vx: f64, vy: f64, hit: f64 }

struct Parts { /** the finales: brambles, and the magpie with its key */ cage: usize, jinx: usize, jinx_wings: Vec<usize>, key: usize, snail: usize, body: usize, face: usize, stalks: Vec<usize>, lids: Vec<usize>, posy: Vec<usize>, folk: Vec<usize>, menu: usize, hero: usize, hero_body: usize, hero_stalks: Vec<usize>, hero_lids: Vec<usize>, bouquet: usize, sides: Vec<usize>, bug: usize, bug_wings: Vec<usize>, ferry: usize, shut: usize, open: usize, cord: usize, string: usize, pots: Vec<usize>, prism: usize }

pub struct Stage {
    pub gpu: Gpu, actors: Pack, at: Parts, garden: Option<Garden>, waiting: Option<std::sync::mpsc::Receiver<Garden>>, flat: [usize; 7],
    pub width: f32, pub height: f32, pub scale: f32, pub ox: f32, pub oy: f32,
    ex: f32, ey: f32, r: Rng, motes: Vec<[f32; 5]>, crowd: Vec<[f32; 5]>, spots: Vec<[f32; 4]>,
    seen: Seen, droop: f32, reach: f32, sulk: f32, look: [f32; 2], posy: [f32; 7], bug: [f32; 3], freed: Option<f32>, wobbles: Vec<Wobble>, ribbons: Vec<Ribbon>, splash: Vec<Splash>, pulses: Vec<Hit>, jolt: Option<Hit>, crown: Option<(f32, f32, f64)>,
    odd: bool, fresh: bool, rest: [f32; 5], awake: f32, last_game: usize, glows: Vec<(Mat4, Vec3)>, shades: Vec<Mat4>, tail_bytes: Vec<u8>, pub soft: f32,
    /** the lightest graphics: the scenery is painted once and kept */ pub bare: bool, /** what the kept scenery shows: garden, time of day, in play */ kept: Option<(usize, usize, bool)>,
}

/// Flat squares for glows, and strips for the ribbons of light behind the drops.
fn flat() -> Pack {
    let corner = |x: f32, y: f32| { let mut b = Vec::new(); for v in [x, y, 0f32] { b.extend(v.to_le_bytes()); } b.extend([0u8; 4]); b.extend([255u8; 4]); b };
    let mut vertices: Vec<u8> = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].iter().flat_map(|q| corner(q.0, q.1)).collect();
    let mut indices = vec![0, 1, 2, 0, 2, 3];
    let mut meshes = vec![crate::pack::Mesh::plain(0, 6, 0)];
    for k in 0..6 {
        let first = indices.len() as u32;
        for i in 0..TAIL as u32 - 1 { for s in 0..2 { let a = i * 3 + s; indices.extend([a, a + 3, a + 1, a + 1, a + 3, a + 4]); } }
        meshes.push(crate::pack::Mesh::plain(first, indices.len() as u32 - first, 4 + (k * TAIL * 3) as i32));
    }
    vertices.resize(vertices.len() + 6 * TAIL * 3 * STRIDE, 0);
    Pack { look: None, nodes: vec![], mats: vec![], meshes, vertices, indices }
}

const ACTORS: usize = 0;
const FLAT: usize = 1;
const GARDEN: usize = 2;

fn wiggle(p: &mut Pack, body: usize, stalks: &[usize], lids: &[usize], t: f32) {
    for (i, &k) in stalks.iter().enumerate() { let i = i as f32; p.nodes[k].rot.z = (t * 2.2 + i * 1.3).sin() * 0.13; p.nodes[k].rot.x = (t * 1.7 + i).cos() * 0.1; }
    for &l in lids { p.nodes[l].shown = blinking(t, 9.); }
    p.nodes[body].scale.x = 1. + (t * 6.).sin() * 0.018;
}
fn blinking(t: f32, seed: f32) -> bool { let u = (t + seed * 1.37) % (3.1 + seed % 3. * 0.7); u < 0.13 || (seed % 2. == 1. && u > 0.24 && u < 0.34) }
fn move_gardener(p: &mut Pack, g: usize, i: usize, t: f32, cheer: f32) {
    let lid = p.part(g, "lid");
    p.nodes[lid].shown = blinking(t, i as f32) && t > 0.5;
    for w in p.parts(g, "wing") { let a = p.nodes[w].anims[0].clone(); let Some([speed, far, rest]) = a.flap else { continue };
        if a.group { p.nodes[w].rot.y = -a.s * ((t * speed).sin() * far + 0.15); } else { p.nodes[w].rot = Vec3::new(0., a.s * (t * speed).sin() * far, a.s * (rest + (t * speed).sin() * 0.12)); } }
    p.nodes[g].rot = Vec3::new((t * 1.7).sin() * 0.06, (t * 1.1).sin() * 0.28 + cheer * (t * 13.).sin() * 0.4, (t * 2.1).sin() * 0.05);
}

impl Stage {
    pub fn new(mut gpu: Gpu) -> Stage {
        let mut actors = Pack::load(include_bytes!("../assets/actors.pack"));
        for m in &mut actors.mats { if m.paint == "dew" { m.vc = false; } }
        gpu.shape(&actors, None);
        gpu.shape(&flat(), None);
        let flat = [gpu.surface(Surface::glow("glow", true)), gpu.surface(Surface::glow("glow", false)), gpu.surface(Surface::glow("glint", false)), gpu.surface(Surface::glow("ring", true)),
            gpu.surface(Surface { paint: "tail".into(), ..Surface::glow("", false) }), gpu.surface(Surface { paint: "rays".into(), ..Surface::glow("", false) }), gpu.surface(Surface { paint: "veil".into(), ..Surface::glow("", false) })];
        let a = &actors;
        let (snail, menu, bug, ferry, cord) = (a.find("snail"), a.find("menu"), a.find("firefly"), a.find("ferry"), a.find("cord"));
        let hero = a.part(menu, "hero");
        let (cage, jinx) = (a.find("cage"), a.find("jinx"));
        let at = Parts { cage, jinx, jinx_wings: a.parts(jinx, "wing"), key: a.part(jinx, "key"), snail, body: a.part(snail, "body"), face: a.part(snail, "face"), stalks: a.parts(snail, "stalk"), lids: a.parts(snail, "lid"), posy: a.parts(snail, "posy"), folk: (0..11).map(|i| a.find(&format!("gardener{i}"))).collect(),
            menu, hero, hero_body: a.part(hero, "body"), hero_stalks: a.parts(hero, "stalk"), hero_lids: a.parts(hero, "lid"), bouquet: a.part(hero, "bouquet"), sides: a.parts(menu, "side"), bug, bug_wings: a.parts(bug, "wing"), ferry, shut: a.part(ferry, "shut"), open: a.part(ferry, "open"), cord, string: a.part(cord, "string"), pots: (0..5).map(|i| a.find(&format!("pot{i}"))).collect(), prism: a.find("prism") };
        let mut r = Rng::new(20);
        let mut n = move || r.next() as f32;
        let motes = (0..34).map(|_| [n(), n() * 640. - 310., -45. + n() * 145., n() * 9., 5. + n() * 9.]).collect();
        let crowd = (0..64).map(|k| { let (i, j) = (k / 16, k % 16); [(j as f32 + i as f32 / 4. + 0.1) / 16. * 2. - 1., -34. - n() * 105., 0.92 + n() * 1.25, n() * 0.7, n() * 6.] }).collect();
        // one small flower on the mound for every flower won, always in the same spot
        let mut r = Rng::new(77);
        let spots = (0..124).map(|_| { let (mut x, mut z); loop { x = (r.next() * 2. - 1.) * 158.; z = -58. + r.next() * 128.; if !((x / 172.).powi(2) + (z / 88.).powi(2) > 0.86 || (x > -120. && x < 118. && z > -40. && z < 47.)) { break; } } [x as f32, z as f32, 0.5 + (r.next() * 0.28) as f32, r.next() as f32] }).collect();
        Stage { gpu, actors, at, garden: None, waiting: None, flat, width: 1., height: 1., scale: 1., ox: 0., oy: 0., ex: 0., ey: 0., r: Rng::new(3), motes, crowd, spots, seen: Seen::default(), droop: 0., reach: 0., sulk: 0., look: [0.; 2], posy: [0.; 7], bug: [0.; 3], freed: None, wobbles: vec![Wobble::default(); 6], ribbons: (0..6).map(|_| Ribbon::default()).collect(), splash: vec![], pulses: vec![], jolt: None, crown: None,
            odd: false, fresh: true, rest: [1e9; 5], awake: 1., last_game: 0, glows: vec![], shades: vec![], tail_bytes: vec![0; 6 * TAIL * 3 * STRIDE], soft: 0.5, bare: false, kept: None }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        (self.width, self.height) = (w as f32, h as f32);
        self.scale = (self.width / 400.).min(self.height / 700.);
        self.ox = (self.width - 400. * self.scale) / 2.; self.oy = (self.height - 700. * self.scale) / 2.;
        self.gpu.resize(w, h, self.soft);
        self.fresh = true;
        if let Some(g) = &mut self.garden { g.fit(200. + self.ox / self.scale, 350. + self.oy / self.scale); }
    }
    fn edge(&self) -> f32 { 200. + self.ox / self.scale }

    /// Brings a garden in. It is read in the background when `wait` is false; until it is ready the old one stays.
    pub fn visit(&mut self, world: usize, wait: bool) -> bool {
        if self.garden.as_ref().is_some_and(|g| g.world == world) { self.waiting = None; return true; }
        let ready = match (&self.waiting, wait) {
            (None, false) => { let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || { let _ = tx.send(Garden::load(world)); }); self.waiting = Some(rx); None }
            (None, true) => Some(Garden::load(world)),
            (Some(rx), false) => rx.try_recv().ok(),
            (Some(rx), true) => rx.recv().ok(),
        };
        let Some(mut g) = ready else { return false };
        self.waiting = None;
        if g.world != world { return self.visit(world, wait); }
        g.send(&mut self.gpu, GARDEN);
        g.fit(self.edge(), 350. + self.oy / self.scale);
        self.gpu.prepare();
        self.garden = Some(g); self.fresh = true;
        true
    }

    /// What the animals in the scenery notice, all eased so nothing snaps.
    fn watch(&mut self, w: &View) {
        let (s, d) = (&mut self.seen, w.dt.min(0.1));
        let k = 1. - (-d * 7.).exp();
        let b = w.game.and_then(|g| g.balls.first());
        s.t = w.clock as f32; s.hour = w.hour;
        if let Some(b) = b { let p = v(b.x, b.y, 0.); s.x += (p[0] - s.x) * k; s.y += (p[1] - s.y) * k; }
        s.fly += (b.is_some() as u8 as f32 - s.fly) * k;
        let joy = if w.game.is_some() && !w.calm { w.cheer.min(1.) } else { 0. };
        s.joy += (joy - s.joy) * k;
        s.wind += d * (1. + s.joy * 5. + w.game.filter(|_| !w.calm).map_or(0., |g| (g.chain as f32 * 0.12).min(3.) * s.fly));
        s.won = if w.game.is_some_and(|g| g.phase == Phase::Won) { s.won + d } else { 0. };
    }

    fn halo(&mut self, p: [f32; 3], size: f32, c: Vec3, a: f32) { if self.glows.len() < 180 { self.glows.push((place(p, all(0.), all(size)), c * a)); } }

    pub fn draw(&mut self, w: &View, target: &wgpu::TextureView) {
        self.visit(w.world, false);
        if self.garden.is_none() { self.visit(w.world, true); }
        self.watch(w);
        let (mut list, t) = (List::default(), w.clock as f32);
        let paints = list.paint(Paint::plain(Vec3::ONE, 1.)) + 1;
        for p in self.gpu.shapes[ACTORS].paints.clone() { list.paint(p); }
        self.glows.clear(); self.shades.clear();
        let mut garden = self.garden.take().unwrap();
        let bare = self.bare;
        let scenery = (w.world, w.hour, w.game.is_some());
        let repaint = bare && (self.fresh || self.kept != Some(scenery) || !self.gpu.has_scenery());
        // the scenery goes into a list of its own when it is painted only now and then
        let mut behind = List::default();
        if repaint { behind.paint(Paint::plain(Vec3::ONE, 1.)); }
        if !bare || repaint { garden.draw(if bare { &mut behind } else { &mut list }, &self.gpu, &self.seen, w.game.is_some() && self.edge() > 222.); }

        // camera
        let (c, sway) = match w.game { Some(_) => (w.cam, w.angle as f32 * 0.5), None => ([200., 350., 1.], w.tilt) };
        let jolt = if w.game.is_some() { w.jolt } else { [0.; 2] };
        let z = c[2] as f32;
        let (hw, hh, cx, cy) = (self.width / 2. / self.scale / z, self.height / 2. / self.scale / z, (c[0] - 200. + jolt[0]) as f32, (350. - c[1] + jolt[1]) as f32);
        let k = ease(0.06, w.dt);
        self.ex += (sway * -90. + (t * 0.23).sin() * 26. + (z - 1.) * 300. - self.ex) * k;
        self.ey += (95. + (t * 0.31).sin() * 10. + (z - 1.) * 60. - self.ey) * k;
        if bare { (self.ex, self.ey) = (0., 95.); } // the kept scenery is seen from one place
        let d = D / z.powf(0.6);
        let cam = Vec3::new(cx + self.ex, cy + self.ey, d);
        let (ex, ey) = (self.ex, self.ey);
        let window = move |n: f32, f: f32| Mat4::from_cols(Vec4::new(d / hw, 0., 0., 0.), Vec4::new(0., d / hh, 0., 0.), Vec4::new(-ex / hw, -ey / hh, f / (n - f), -1.), Vec4::new(0., 0., n * f / (n - f), 0.)) * Mat4::from_translation(-cam);

        let edge = self.edge();
        let rim = garden.look().rim;
        if !bare { for m in self.motes.clone() {
            let y = if w.world == 5 { 370. - (m[1] + t * 34. + 320.) % 720. } else { (m[1] + t * 7. + 320.) % 700. - 330. };
            self.halo([(m[0] * 2. - 1.) * edge * 1.1 + (t * 0.6 + m[3]).sin() * 14., y, m[2]], m[4], if w.world == 3 { hex(0xffe08a) } else { rim }, 0.55 * (0.5 + 0.5 * (t * 1.6 + m[3]).sin()));
        } }
        let mut spark = (Vec3::ZERO, Vec3::ZERO);
        if let Some(g) = w.game { self.field(&mut list, paints, w, g, t); if let Some(h) = w.hit { spark = (v(h.x, h.y, 34.).into(), hex(tone(h.kind).tip) * (1. - (w.clock - h.at) as f32 / 0.35).max(0.) * 900.); } }
        else { self.splash.clear(); self.pulses.clear(); self.title(&mut list, paints, w, t); }
        self.loose(&mut list, w);

        // light
        let look = garden.look().clone();
        self.garden = Some(garden);
        let (hi, lo, sun, bright) = HOURS[w.hour];
        let low = Vec3::from(lo);
        let sky = look.hemi[0] * low;
        let strength = if w.world == 3 { 1.35 } else { 1.15 };
        let key_at = if w.hour == 1 { Vec3::new(420., 330., 620.) } else { Vec3::new(-260., 420., 620.) };
        let q = (edge + 190.).min(620.);
        let shadow = ortho(q, 430., 100., 1500.) * look_at(key_at, Vec3::ZERO);
        let cut = SPLIT[w.world];
        let far = Eye { view: window(d - cut, 2400.), cam, time: t, sharp: false, wet: false, size: [self.width, self.height], sky: sky * strength, ground: look.hemi[1] * strength, key_at, key: look.key * Vec3::from(sun) * 2.5 * bright, rim_at: Vec3::new(300., 260., -300.), rim: look.rim * 1.1, spark_at: spark.0, spark: spark.1,
            fog: look.fog, fog_from: D + 90., fog_to: D + 1150., room: 0.62, edge: look.rim.lerp(Vec3::ONE, 0.35), shadow };
        let near = Eye { view: window(60., d - cut), sharp: true, wet: true, ..far };

        // The soft scenery is redrawn every other frame while the camera rests, and shadows refresh on the frames in between.
        self.odd = !self.odd;
        let now = [cam.x, cam.y, cam.z, d / hw * 200., self.ex / hw * 200.];
        let still = !self.fresh && now.iter().zip(&self.rest).map(|(a, b)| (a - b).abs()).sum::<f32>() < 0.6;
        let reuse = still && self.odd;
        if !reuse { self.rest = now; }
        // the garden starts a little sleepy and gains colour and light with every coral bud that wakes
        let (want, pop, since) = match w.game {
            Some(g) => (0.9 + 0.22 * (1. - g.coral_left() as f32 / g.coral_total.max(1) as f32) + if g.finale || g.phase == Phase::Won { 0.12 } else { 0. }, w.hit.filter(|h| h.kind == PegKind::Coral).map_or(0., |h| (1. - (w.clock - h.at) as f32 / 0.6).max(0.)), w.marks.bloom.map_or(99., |b| (w.clock - b).max(0.) as f32)),
            None => (1.05, 0., 99.) };
        let same = w.game.map_or(1, |g| g as *const Game as usize);
        if self.last_game != same { self.last_game = same; self.awake = want; }
        self.awake += (want - self.awake) * ease(0.03, w.dt);
        let dusk = DUSK[w.hour];
        let mood = Mood { glow: 0.5 + pop * 0.3 + 1.5 * (-since * 1.3).exp() * (since * 6.).min(1.), wake: self.awake, hi: hi.into(), lo: low, sky: Vec4::new(dusk[0], dusk[1], dusk[2], dusk[3] * OPEN[w.world]) };
        if bare {
            // seen from the middle, without zoom: what the camera does later only moves the finished picture
            let (hw0, hh0) = (self.width / 2. / self.scale, self.height / 2. / self.scale);
            if repaint {
                if w.game.is_some() { self.veil(&mut behind, w); }
                let cam = Vec3::new(0., 95., D);
                let window = |n: f32, f: f32| Mat4::from_cols(Vec4::new(D / hw0, 0., 0., 0.), Vec4::new(0., D / hh0, 0., 0.), Vec4::new(0., -95. / hh0, f / (n - f), -1.), Vec4::new(0., 0., n * f / (n - f), 0.)) * Mat4::from_translation(-cam);
                let far = Eye { view: window(D - cut, 2400.), cam, ..far };
                let near = Eye { view: window(60., D - cut), sharp: true, wet: true, ..far };
                self.gpu.scenery(&mut behind, &far, &near, cut, &Mood { glow: 0.5, wake: 1., ..mood });
                self.kept = Some(scenery);
            }
            let (w0, h0) = (hw / hw0, hh / hh0);
            let part = [0.5 + cx / hw0 / 2. - w0 / 2., 0.5 - cy / hh0 / 2. - h0 / 2., w0, h0];
            let light = 0.62 + 0.38 * self.awake.min(1.) + pop * 0.06 + 0.3 * (-since * 1.3).exp() * (since * 6.).min(1.);
            self.gpu.quick(target, &mut list, &Eye { view: window(60., 2400.), spark: Vec3::ZERO, ..near }, part, [self.awake, light]);
            self.fresh = false;
            return;
        }
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        self.gpu.paint(&mut enc, target, &mut list, &far, &near, cut, &mood, self.fresh || self.odd, reuse);
        self.gpu.queue.submit([enc.finish()]);
        self.fresh = false;
    }

    fn actor(&self, list: &mut List, paints: u32, node: usize, at: Mat4) { emit(list, &self.gpu, &self.actors, ACTORS, paints, node, at, &AS_IS); }
    /// One model, drawn sharp and without a shadow of its own.
    fn thing(&self, list: &mut List, paints: u32, name: &str, at: Mat4) { emit(list, &self.gpu, &self.actors, ACTORS, paints, self.actors.find(name), at, &How { cast: Some(false), recv: Some(false), paint: None, layer: Some(2) }); }
    fn solid(&self, list: &mut List, paints: u32, name: &str, at: Mat4) { emit(list, &self.gpu, &self.actors, ACTORS, paints, self.actors.find(name), at, &How { cast: Some(true), recv: Some(false), paint: None, layer: Some(0) }); }

    fn bud(&mut self, list: &mut List, paints: u32, w: &View, g: &Game, i: usize, lit: Option<f64>, hot: bool) {
        let (p, t, id) = (&g.pegs[i], w.clock as f32, i as f32);
        let kind = tone(p.kind);
        let grow = match w.marks.born { Some(b) if lit.is_none() => spring((t - b as f32 - (p.p.y as f32 - 150.) / 900.) / 0.38, 1.2), _ => 1. };
        let (mut k, mut z, mut spin, mut fold) = (1f32, 0., 0., 1.);
        if let Some(at) = lit {
            let age = (w.clock - at) as f32;
            let u = (age / 0.32).min(1.);
            k = 0.7 + 0.3 * u + (u * PI).sin() * 0.4; z = (u * PI).sin() * 18.; spin = (1. - u) * -2.2;
            let f = (age / 0.5).min(1.);
            fold = if f >= 1. { 1. } else { 1. - (1. - f).powi(3) + (f * PI).sin() * 0.16 };
        }
        let (mut jx, mut jy) = (0., 0.);
        if let Some(j) = self.jolt.filter(|_| !lit.is_some_and(|a| w.clock - a < 0.3)) {
            let (dx, dy) = ((p.p.x - j.x) as f32, (p.p.y - j.y) as f32);
            let d = dx.hypot(dy);
            if d < 78. && d > 1. { let u = (w.clock - j.at) as f32 - d / 420.; if u > 0. && u < 0.6 { let q = (u * 32.).sin() * (-u * 8.).exp() * 3.4 * (1. - d / 78.) / d; jx = dx * q; jy = dy * q; } }
        }
        let at = v(p.p.x + jx as f64, p.p.y + jy as f64, z);
        let h = p.h as f32;
        let (rot, size);
        if p.h > 0. { k *= grow; rot = [0., 0., -p.p.a as f32]; size = [k * (h + 5.) / 17., k, k]; }
        else {
            if lit.is_none() { k = 1.12 * if p.kind == PegKind::Sky { 1. } else { 1.03 + (t * 3. + id).sin() * 0.05 }; }
            rot = [(t * 0.9 + id).sin() * 0.16, (t * 0.7 + id * 2.1).sin() * 0.2, if lit.is_some() { spin + t * 0.25 } else if p.kind == PegKind::Bonus { t * 0.6 } else { 0. }];
            size = all(k * grow);
        }
        let node = self.actors.find(&format!("{}{}-{}", if p.h > 0. { "pod" } else if lit.is_some() { "flower" } else { "bud" }, if p.h > 0. && lit.is_some() { "flower" } else { "" }, kind.name));
        let n = &self.actors.nodes[node];
        list.put(&self.gpu, ACTORS, n.mesh.unwrap(), self.gpu.shapes[ACTORS].surfaces[n.mat], &Item { at: place(at, rot, size), tint: Vec3::ONE, own: fold, paint: paints + n.mat as u32, cast: false, recv: false, layer: 2, order: 0, ghost: false });
        self.shades.push(if p.h > 0. { place(at, rot, [k * (h + 5.) / 9., k * 0.6, k * 0.6]) } else { place(at, rot, size.map(|s| s * if lit.is_some() { 1.45 } else { 1. })) });
        if lit.is_some() { self.halo(v(p.p.x, p.p.y, 4.), if p.h > 0. { 58. } else { 50. }, hex(kind.base), if p.kind == PegKind::Sky { 0.3 } else { 0.5 }); }
        else if p.kind != PegKind::Sky { self.halo(v(p.p.x, p.p.y, -6.), (40. + (t * 3. + id).sin() * 5.) * grow, hex(kind.base), if hot { 0.75 } else { 0.42 }); }
    }

    /// Water thrown up by a hit, and a pulse of light.
    fn effects(&mut self, list: &mut List, paints: u32, w: &View) {
        if let Some(h) = w.hit { if self.jolt.is_none_or(|j| j.at != h.at || j.x != h.x || j.y != h.y) {
            self.jolt = Some(h);
            if w.clock - h.at < 0.2 {
                self.pulses.push(h); if self.pulses.len() > 16 { self.pulses.remove(0); }
                if !w.calm { for _ in 0..if h.kind == PegKind::Sky { 5 } else { 9 } { if self.splash.len() >= 90 { break; } let mut n = || self.r.next() as f32; let (a, s) = (n() * 6.3, 60. + n() * 110.); let p = v(h.x, h.y, 0.); self.splash.push(Splash { x: p[0], y: p[1], at: h.at, vx: a.cos() * s, vy: a.sin() * s + 50., vz: n() * 120., s: 1. + n() * 1.7, l: 0.4 + n() * 0.4 }); } }
            }
        } }
        self.splash.retain(|q| w.clock >= q.at && w.clock - q.at < q.l as f64);
        for q in &self.splash {
            let u = (w.clock - q.at) as f32;
            let vy = q.vy - 420. * u;
            let (f, s) = ((q.vx.hypot(vy) / 500.).min(0.5), q.s * ((q.l - u) * 6.).min(1.));
            self.thing(list, paints, "spray", place([q.x + q.vx * u, q.y + q.vy * u - 210. * u * u, 6. + q.vz * u], [0., 0., vy.atan2(q.vx)], [s * (1. + f), s * (1. - f * 0.4), s]));
        }
        self.pulses.retain(|q| w.clock >= q.at && w.clock - q.at < 0.45);
        let white = list.paint(Paint::plain(Vec3::ONE, 1.));
        for q in &self.pulses {
            let u = ((w.clock - q.at) / 0.45) as f32;
            let size = 24. + (1. - (1. - u).powi(3)) * if q.kind == PegKind::Sky { 58. } else { 104. };
            list.put(&self.gpu, FLAT, 0, self.flat[3], &Item { at: place(v(q.x, q.y, -9.), all(0.), all(size)), tint: hex(tone(q.kind).base).lerp(Vec3::ONE, 0.35) * (1. - u) * 0.36, own: 2., paint: white, cast: false, recv: false, layer: 2, order: 0, ghost: false });
        }
    }

    /// A ribbon of light behind every drop, rebuilt from where the drop has been.
    fn tails(&mut self, list: &mut List, w: &View, g: &Game) {
        for q in &mut self.ribbons { if q.ball.is_some_and(|id| !g.balls.iter().any(|b| b.id == id)) { q.ball = None; } if g.balls.is_empty() && g.phase == Phase::Aim { q.pts.clear(); } }
        for b in &g.balls { if !self.ribbons.iter().any(|q| q.ball == Some(b.id)) { if let Some(q) = self.ribbons.iter_mut().find(|q| q.ball.is_none()) { q.ball = Some(b.id); q.pts.clear(); } } }
        let c = if g.glowing { hex(0xffb52a) } else if w.drop.prism { hsl(w.clock as f32 * 0.8, 1., 0.6) } else { hex(w.drop.glow) };
        let (mut any, t) = (false, w.clock);
        let tint = list.paint(Paint::plain(Vec3::ONE, 1.));
        for (k, q) in self.ribbons.iter_mut().enumerate() {
            if let Some(b) = q.ball.and_then(|id| g.balls.iter().find(|b| b.id == id)) {
                let p = v(b.x, b.y, 0.);
                let far = q.pts.first().map(|l| (l.0 - p[0]).hypot(l.1 - p[1]));
                if far.is_some_and(|d| d > 90.) { q.pts.clear(); } // a burrow: start afresh
                if far.is_none_or(|d| d > 1.5) { q.pts.insert(0, (p[0], p[1], t)); }
            }
            while q.pts.last().is_some_and(|p| t - p.2 > 0.5) || q.pts.len() > TAIL { q.pts.pop(); }
            let n = q.pts.len();
            if n <= 2 || w.calm { continue; }
            any = true;
            let enc = |v: f32| ((if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }).clamp(0., 1.) * 255.) as u8;
            for i in 0..TAIL {
                let j = i.min(n - 1);
                let (a, b, p) = (q.pts[j.saturating_sub(1)], q.pts[(j + 1).min(n - 1)], q.pts[j]);
                let d = (a.0 - b.0).hypot(a.1 - b.1).max(1e-3);
                let u = if i < n { (1. - (t - p.2) as f32 / 0.5).max(0.) * (1. - j as f32 / (TAIL + 2) as f32) } else { 0. };
                let (wide, h) = (11. * u.sqrt(), 0.25 + u * 0.5);
                let (nx, ny, mid) = (-(a.1 - b.1) / d * wide, (a.0 - b.0) / d * wide, c.lerp(Vec3::ONE, h));
                for (s, (x, y, c, alpha)) in [(p.0 + nx, p.1 + ny, c, 0.), (p.0, p.1, mid, u.powf(0.8)), (p.0 - nx, p.1 - ny, c, 0.)].into_iter().enumerate() {
                    let o = ((k * TAIL + i) * 3 + s) * STRIDE;
                    for (f, v) in [x, y, -3f32].iter().enumerate() { self.tail_bytes[o + f * 4..o + f * 4 + 4].copy_from_slice(&v.to_le_bytes()); }
                    self.tail_bytes[o + 16..o + 20].copy_from_slice(&[enc(c.x), enc(c.y), enc(c.z), (alpha * 255.) as u8]);
                }
            }
            list.put(&self.gpu, FLAT, k + 1, self.flat[4], &Item { at: Mat4::from_translation(Vec3::ZERO), tint: Vec3::ONE, own: 1., paint: tint, cast: false, recv: false, layer: 2, order: 0, ghost: false });
        }
        if any { self.gpu.rewrite(FLAT, 4 * STRIDE as u64, &self.tail_bytes); }
    }

    /// Rays that fan out behind a gardener at work.
    fn shine(&self, list: &mut List, x: f32, y: f32, c: u32, turn: f32, a: f32, size: f32) {
        let mut p = Paint::plain(hex(c), a);
        p.extra[0] = turn;
        let p = list.paint(p);
        list.put(&self.gpu, FLAT, 0, self.flat[5], &Item { at: place([x, y, -13.], all(0.), all(size * 2.)) , tint: Vec3::ONE, own: 2., paint: p, cast: false, recv: false, layer: 2, order: 0, ghost: false });
    }

    fn field(&mut self, list: &mut List, paints: u32, w: &View, g: &Game, t: f32) {
        let since = |at: f64| (w.clock - at) as f32;
        let arrive = |y: f64| w.marks.born.map_or(1., |b| ((since(b) - (y as f32 - 150.) / 900.) / 0.38).clamp(0.001, 1.));
        let up = w.marks.born.map_or(1., |b| (since(b) / 0.5).clamp(0.001, 1.));
        self.effects(list, paints, w);
        // strings that swinging buds hang from, each from its own blossom
        let mut strings: Vec<(f64, f64, f64, f64)> = vec![];
        for p in g.pegs.iter().filter(|p| !p.gone) { if let Some(m) = p.p.m.filter(|m| m.kind == Kind::Swing) {
            let d = (p.p.x - m.cx).hypot(p.p.y - m.cy);
            match strings.iter_mut().find(|s| s.0 == m.cx && s.1 == m.cy) { Some(s) => s.3 = s.3.max(d), None => strings.push((m.cx, m.cy, -m.amp * (m.w * g.t).sin(), d)) }
        } }
        for s in strings { self.actors.nodes[self.at.string].scale.y = s.3 as f32; self.actor(list, paints, self.at.cord, place(v(s.0, s.1, -3.), [0., 0., s.2 as f32], all(1.))); }
        self.tails(list, w, g);
        // the garden bursts into flower when the last coral bud wakes
        if let Some(b) = w.marks.bloom.filter(|_| !self.bare) {
            let (u0, e) = (since(b), self.edge() * 1.12);
            for (i, c) in self.crowd.clone().into_iter().enumerate() {
                let k = spring((u0 - 0.25 - c[0].abs() * 1.1 - c[3]) / 0.75, 1.6) * c[2];
                emit(list, &self.gpu, &self.actors, ACTORS, paints, self.actors.find(["crowd-coral", "crowd-bonus", "crowd-power", "crowd-sky"][i / 16]), place([c[0] * e, -328., c[1]], [0., c[4].sin() * 0.4, (t * 2. + c[4]).sin() * 0.05], all(k)), &How { cast: Some(false), recv: Some(false), paint: None, layer: None });
            }
        }
        let hot = g.coral_left() == 1;
        for i in 0..g.pegs.len() { if !g.pegs[i].gone {
            let lit = if g.pegs[i].lit { Some(w.marks.peg[i]) } else if w.clock > w.marks.wave[i] { Some(w.marks.wave[i]) } else { None };
            self.bud(list, paints, w, g, i, lit, hot);
        } }
        for &i in w.pops { self.bud(list, paints, w, g, i, Some(w.marks.peg[i]), false); }
        for (i, c) in g.caps.iter().enumerate() {
            let (u, f) = ((1. - since(w.marks.cap[i]) / 0.35).max(0.), i as f32);
            let s = c.r as f32 / 20. * (1. + (u * TAU).sin() * 0.22 * u);
            let p = v(c.p.x, c.p.y, 0.);
            if c.p.m.is_some() { self.solid(list, paints, "tumbleweed", place(p, [0.3, 0., (-(c.p.x - 200.) / c.r) as f32], [s, s, s * (1. - u * 0.3)])); }
            else { self.solid(list, paints, "mushroom", place(p, [(t + f).sin() * 0.1, (t * 0.8 + f).sin() * 0.14, f], [s, s, s * (1. - u * 0.3)])); }
            if u > 0. { self.halo(v(c.p.x, c.p.y, 8.), c.r as f32 * 5., hex(0xffb0e0), u * 0.8); }
        }
        for (i, h) in g.holes.iter().enumerate() {
            let u = (1. - since(w.marks.hole[i]) / 0.4).max(0.);
            self.thing(list, paints, ["burrow0", "burrow1"][h.pair], place(v(h.x, h.y, -5.), all(0.), all(1. + (u * PI).sin() * 0.25)));
            self.halo(v(h.x, h.y, 2.), 62. + u * 50., hex([0x4aa8ff, 0xff9030][h.pair]), 0.3 + u * 0.7);
        }
        for (i, c) in g.prisms.iter().enumerate() {
            let (u, f) = ((1. - since(w.marks.prism[i]) / 0.6).max(0.), i as f32);
            let p = v(c.x, c.y + ((t * 1.6 + f).sin() * 2.) as f64, 2.);
            let mat = self.actors.nodes[self.at.prism].mat;
            let mut glow = self.gpu.shapes[ACTORS].paints[mat];
            let e = self.actors.mats[mat].emissive * (0.12 + u * 1.2);
            glow.glow[..3].copy_from_slice(&[e.x, e.y, e.z]);
            let glow = list.paint(glow);
            let kids = self.actors.nodes[self.at.prism].kids.is_empty();
            emit(list, &self.gpu, &self.actors, ACTORS, paints, self.at.prism, place(p, [0.12, t * 0.7 + f + u * u * 7., (t * 0.8 + f).sin() * 0.08], all(up * (1.12 + (u * PI).sin() * 0.35))), &How { paint: kids.then_some(glow), ..AS_IS });
            self.halo([p[0], p[1], -14.], 88. + u * 70., hex(0xb080ff), 0.6 + u * 0.4);
        }
        for (i, c) in g.clouds.iter().enumerate() {
            let (on, rode) = (g.balls.iter().any(|b| b.on == i + 1), g.balls.iter().any(|b| b.rode >> i & 1 == 1));
            let (u, f) = ((1. - since(w.marks.cloud[i]) / 0.5).max(0.), i as f32);
            let p = v(c.x, c.y + 3. + ((u * TAU).sin() * u * 5.) as f64, 0.);
            let wide = 1. + (u * PI * 3.).sin() * u * 0.16;
            let awake = on || rode && u > 0.;
            self.actors.nodes[self.at.open].shown = awake; self.actors.nodes[self.at.shut].shown = !awake;
            self.actor(list, paints, self.at.ferry, place(p, [0.1, (c.vx as f32 / 320.).clamp(-0.35, 0.35), (t * 1.3 + f).sin() * 0.04], [wide * up, (2. - wide) * up, up]));
            self.halo([p[0], p[1] - 4., -16.], 92., hex(0xa8b8ff), if on { 0.4 } else { 0.12 });
        }
        for q in g.rain.iter().take(24) { self.thing(list, paints, "rain", place(v(q.x, q.y, 6.), all(0.), all(1.))); self.halo(v(q.x, q.y, -4.), 34., hex(0x6fc8ff), 0.5); }
        for (i, p) in g.pegs.iter().enumerate() { if p.frost && !p.gone { let (q, h, i) = (arrive(p.p.y), p.h as f32, i as f32); let long = p.h > 0.;
            self.thing(list, paints, "ice", place(v(p.p.x, p.p.y, 1.), if long { [0., 0., -p.p.a as f32] } else { [i, 0., i * 1.7] }, [q * if long { (h + 8.) / 11. } else { 1. }, q * if long { 0.85 } else { 1. }, q])); } }
        for s in &g.streams {
            let up = s.fy != 0.;
            let (long, across, d) = if up { (s.h as f32, s.w as f32, s.fy.signum() as f32) } else { (s.w as f32, s.h as f32, s.fx.signum() as f32) };
            for i in 0..40 {
                let f = i as f32;
                let h = (f * 12.99).sin() * 43758.5;
                let u = ((h - h.floor()) * 7. + t * (0.32 + (i % 5) as f32 * 0.05)) % 1.;
                let (q, e, along, sway) = (((f * 0.618) % 1. - 0.5) * across * 0.92, (u * PI).sin(), d * (u - 0.5) * long, (t * 3. + f).sin() * 3.);
                let mut p = v(s.x + (if up { q + sway } else { along }) as f64, s.y + (if up { along } else { q + sway }) as f64, -10. + (i % 4) as f32 * 5.);
                if w.world == 7 { p[0] += (u * 14. + f).sin() * 7.; self.halo(p, 5. + (i % 5) as f32 * 3., hex(if i % 3 > 0 { 0xffe2a0 } else { 0xfff4d8 }), 0.5 * e); continue; } // warm air: dust, not bubbles
                self.thing(list, paints, "bubble", place(p, all(0.), all(((2. + (i % 6) as f32 * 1.05) * (e * 3.).min(1.)).max(0.01))));
            }
        }
        // a dark veil between the scenery and the buds, so that every piece stands out
        if !self.bare { self.veil(list, w); }
        self.snail(list, paints, w, g, t);
        self.gardener(list, paints, w, g, t);
        let bell = v(ORIGIN.0, ORIGIN.1, 0.);
        let (sin, cos) = (w.angle as f32).sin_cos();
        self.actor(list, paints, self.actors.find("bell"), place([bell[0] - sin * w.kick * 6., bell[1] + cos * w.kick * 6., 0.], [0., t.sin() * 0.1, w.angle as f32], [1. + w.kick * 0.12, 1. - w.kick * 0.14, 1. + w.kick * 0.12]));
        self.actor(list, paints, self.actors.find("vine"), Mat4::IDENTITY);
        self.drops(list, paints, w, g, t);
        self.boss(list, paints, g, t);
        self.firefly(list, paints, w, g, t);
        if g.pad > 0 { let n = self.actors.find("pad"); self.actors.nodes[n].rot.x = 0.12; self.actor(list, paints, n, Mat4::from_translation(Vec3::new(0., -290., 0.))); }
        if g.finale { for i in 0..5 {
            let u = (w.marks.pots.map_or(0., since) * 1.8).min(1.);
            let e = 1. - (1. - u).powi(3) + (u * PI).sin() * 0.12;
            let p = v(i as f64 * 80. + 40., 648. + ((1. - e) * 70.) as f64, 0.);
            let age = if w.marks.pot[i] < f64::MAX { since(w.marks.pot[i]) } else { -1. };
            let j = if (0. ..0.9).contains(&age) { (age * 20.).cos() * (-age * 5.).exp() * 0.22 } else { 0. };
            let pot = self.at.pots[i];
            let f = self.actors.part(pot, "flower");
            let k = (age / 0.55).min(1.);
            let n = &mut self.actors.nodes[f];
            n.shown = age > 0.02;
            if n.shown { n.scale = Vec3::splat(1. - (1. - k).powi(3) + (k * PI).sin() * 0.28); n.rot.z = (t * 2.2 + i as f32).sin() * 0.05 + (age.min(1.) * 14.).sin() * 0.16 * (-age * 3.).exp(); self.halo([p[0], p[1] + 70., -6.], 130. + 40. * (k * PI).sin(), hex(if i == 2 { 0xffd060 } else { 0xfff0c0 }), 0.5 * (-age * 0.9).exp()); }
            self.actor(list, paints, pot, place(p, all(0.), [1. + j, 1. - j, 1. + j]));
        } }
        if self.bare { return; }
        // buds throw their shadows through a simple stand-in, which is never drawn itself
        let ball = &self.actors.nodes[self.actors.find("shade")];
        for m in &self.shades { list.put(&self.gpu, ACTORS, ball.mesh.unwrap(), 0, &Item { at: *m, tint: Vec3::ONE, own: 1., paint: 0, cast: true, recv: false, layer: 0, order: 0, ghost: true }); }
    }

    fn veil(&self, list: &mut List, w: &View) {
        let veil = list.paint(Paint::plain(Vec3::ONE, VEIL[w.hour]));
        let dark = hex(WORLDS[w.world].1).lerp(hex(0x0a0f2c), 0.7);
        list.put(&self.gpu, FLAT, 0, self.flat[6], &Item { at: place([0., 0., -20.], all(0.), [470., 2400., 1.]), tint: dark, own: 1., paint: veil, cast: false, recv: false, layer: 2, order: -1, ghost: false });
    }

    fn snail(&mut self, list: &mut List, paints: u32, w: &View, g: &Game, t: f32) {
        if g.finale || g.no_snail() { return; }
        let speed = g.snail_v() as f32;
        let turn = (speed * 5.).clamp(-1., 1.);
        let (face, on, squash) = (if turn < 0. { -1. } else { 1. }, turn.abs(), w.squash);
        wiggle(&mut self.actors, self.at.body, &self.at.stalks, &self.at.lids, g.t as f32);
        let y = (1. - on) * PI / 2.;
        self.actors.nodes[self.at.face].rot.y = y;
        // eyes stretch for a falling drop and sink when it lands beside the pot
        let near = g.balls.iter().find(|b| b.y > 400. && b.vy > 0. && b.on == 0).map_or(0., |b| ((b.y as f32 - 400.) / 160.).min(1.));
        self.reach += (near - self.reach) * ease(0.16, w.dt); self.sulk += (w.snub as u8 as f32 - self.sulk) * ease(0.1, w.dt);
        let eye = g.balls.first().map_or(200. + w.angle.sin() * 160., |b| b.x);
        for (i, &k) in self.at.stalks.iter().enumerate() {
            let n = &mut self.actors.nodes[k];
            n.rot.y = y; n.scale.y = 1. + self.reach * 0.42 - self.sulk * 0.34;
            n.rot.z += self.sulk * if i > 0 { -0.55 } else { 0.5 } - ((eye - g.snail_x()) as f32 / 420.).clamp(-0.4, 0.4) * if speed >= 0. { 1. } else { -1. };
        }
        if self.sulk > 0.5 { for &l in &self.at.lids { self.actors.nodes[l].shown = (t * 5.).sin() > -0.4; } }
        for (i, &m) in self.at.posy.iter().enumerate() {
            let q = &mut self.posy[i];
            *q += (((i as i64) < g.tally.catch) as u8 as f32 - *q) * ease(0.09, w.dt);
            let n = &mut self.actors.nodes[m];
            n.shown = *q > 0.02;
            n.scale = Vec3::splat(n.anims[0].s * *q * (1. + (q.min(1.) * PI).sin() * 0.35));
            n.rot = Vec3::new(-0.12, 0., n.anims[0].a + (t * 2.3 + i as f32 * 1.9).sin() * 0.06 - speed * 0.08);
        }
        // it turns by way of the player, so its face always shows
        let mut p = v(g.snail_x(), 677., 0.);
        p[1] += (squash.min(1.) * PI).sin() * 9.;
        let wide = g.pot_wide() as f32;
        self.actor(list, paints, self.at.snail, place(p, [0., -face * ((1. - on) * PI / 2. + on * 0.12), 0.], [face * (1. + squash * 0.1) * wide, 1. - squash * 0.15, (1. + squash * 0.1) * wide]));
    }

    fn gardener(&mut self, list: &mut List, paints: u32, w: &View, g: &Game, t: f32) {
        self.droop += (w.gloom as u8 as f32 - self.droop) * ease(0.07, w.dt);
        let (f, ch, droop) = (self.at.folk[g.gardener], w.cheer.min(1.), self.droop);
        move_gardener(&mut self.actors, f, g.gardener, t, ch);
        let (ex, ey) = g.balls.first().map_or((200. + w.angle.sin() * 160., 260.), |b| (b.x, b.y));
        self.look[0] += (((ex - 246.) as f32 / 260.).clamp(-0.75, 0.75) - self.look[0]) * ease(0.12, w.dt);
        self.look[1] += (((ey - 30.) as f32 / 1000.).clamp(-0.1, 0.5) - self.look[1]) * ease(0.12, w.dt);
        if droop > 0.4 && ch == 0. { let l = self.actors.part(f, "lid"); self.actors.nodes[l].shown = true; }
        let mut rot = self.actors.nodes[f].rot + Vec3::new(self.look[1] + droop * 0.42, self.look[0] * (1. - droop), droop * (t * 2.4).sin() * 0.1); // everyone watches the drop
        let mut p = v(247., 31., 14.);
        p[1] += (t * 3.).sin() * 1.4 + ch * (t * 12.).sin().abs() * 9. - droop * 3.;
        let mut size = Vec3::new(0.86 + ch * 0.1 + droop * 0.04, 0.86 + ch * 0.1 - droop * 0.09, 0.86 + ch * 0.1);
        if !g.finale { self.crown = None; } else if let (None, Some(h)) = (self.crown, w.hit) { let q = v(h.x, h.y, 0.); self.crown = Some((q[0], q[1], w.clock)); } // the last coral bud gets a crown of light
        if let Some((x, y, at)) = self.crown.filter(|_| !w.calm) { let u = (w.clock - at) as f32 / 1.6; if (0. ..1.).contains(&u) { self.shine(list, x, y, 0xffc93c, t * 0.5, (u * 9.).min(1.) * ((1. - u) * 1.8).min(1.), 60. + 200. * (1. - (1. - (u * 2.).min(1.)).powi(3))); } }
        if let Some(pw) = w.powered { let u = (w.clock - pw.at) as f32 / 1.25; if (0. ..1.).contains(&u) && !w.calm {
            // the gardener darts over to the green bud, gives it a twirl and flies home
            let go = if u < 0.24 { 1. - (1. - u / 0.24).powi(3) } else if u < 0.62 { 1. } else { let q = (u - 0.62) / 0.38; 1. - q * q * (3. - 2. * q) };
            let q = v(pw.x, pw.y - 24., 0.);
            p[0] += (q[0] - p[0]) * go; p[1] += (q[1] - p[1]) * go + (go * PI).sin() * 26.; p[2] = 14. + go * 30.;
            rot.y += ((u - 0.2) / 0.4).clamp(0., 1.) * TAU; size = Vec3::splat(0.86 + go * 0.3);
            let c = GARDENERS[pw.g].light;
            for i in 0..22 { let (a, k) = (i as f32 * 2.4 + u * 7., (u * 1.6).min(1.)); let d = (18. + (i % 6) as f32 * 13.) * (1. - (1. - k).powi(3)); self.halo([q[0] + a.cos() * d, q[1] + 24. + a.sin() * d, 10.], (7. + (i % 4 * 3) as f32) * (1. - u), hex(c), 0.95 * (1. - u)); }
            self.halo([q[0], q[1] + 24., -8.], 60. + u * 170., hex(c), 0.7 * (1. - u));
            self.shine(list, q[0], q[1] + 6., c, t * 0.55, (u * 7.).min(1.) * ((1. - u) * 2.2).min(1.) * 0.95, 150. * (1. - (1. - (u * 3.).min(1.)).powi(3)) + u * 24. + 1.);
        } }
        self.actors.nodes[f].rot = Vec3::ZERO;
        self.actor(list, paints, f, place(p, rot.into(), size.into()));
    }

    /// The paint of a drop of dew in the chosen look.
    fn dew(&self, look: &Drop, t: f32) -> Paint {
        let mut p = self.gpu.shapes[ACTORS].paints[self.actors.nodes[self.actors.find("dew")].mat];
        let (c, e) = if look.prism { (hsl(t * 0.5, 1., 0.78), hsl(t * 0.5 + 0.1, 1., 0.5)) } else { (hex(look.col), hex(look.glow)) };
        p.color = c.extend(1.).into(); p.glow = (e * 0.12).extend(0.04).into();
        p
    }

    fn drops(&mut self, list: &mut List, paints: u32, w: &View, g: &Game, t: f32) {
        let load = g.balls.is_empty() && g.phase == Phase::Aim;
        if load { let p = v(ORIGIN.0 + w.angle.sin() * 18., ORIGIN.1 + w.angle.cos() * 18., 0.); let paint = list.paint(self.dew(w.drop, t));
            emit(list, &self.gpu, &self.actors, ACTORS, paints, self.actors.find("dew"), place(p, all(0.), all(1.)), &How { recv: Some(false), paint: Some(paint), ..AS_IS }); self.halo([p[0], p[1], -8.], 44., hex(w.drop.glow), 0.42); }
        for (i, b) in g.balls.iter().take(6).enumerate() {
            let q = &mut self.wobbles[i];
            if q.id != b.id { *q = Wobble { id: b.id, hit: NEVER, ..*q }; } else if (b.vx - q.vx).hypot(b.vy - q.vy) > 150. && w.clock - q.hit > 0.06 { q.hit = w.clock; } // a bounce sets it wobbling
            (q.vx, q.vy) = (b.vx, b.vy);
            let (stone, pull) = (b.stone > 0, b.pull > 0.);
            let u = if w.calm || stone { 9. } else { (w.clock - q.hit) as f32 };
            let wob = if u < 0.6 { (u * 34.).cos() * (-u * 6.5).exp() * -0.26 } else { 0. };
            let (fast, br) = ((b.vx.hypot(b.vy) as f32 / 3400.).min(0.22), b.radius() as f32 / 6.5);
            let p = v(b.x, b.y, 0.);
            let mut paint = self.dew(w.drop, t);
            if stone { paint.color = hex(0x9a8f94).extend(1.).into(); paint.glow = (hex(0x3a2a30) * 0.12).extend(0.8).into(); } else if pull { paint.color = hex(0xe0b8ff).extend(1.).into(); paint.glow = (hex(0xa050ff) * 0.12).extend(0.04).into(); }
            let paint = list.paint(paint);
            let at = place(p, [0., 0., (-b.vy).atan2(b.vx) as f32], [(1. + fast + wob) * br, (1. - fast * 0.6 - wob * 0.8) * br, br]) * Mat4::from_rotation_x(if stone { t * 3. } else { 0. });
            emit(list, &self.gpu, &self.actors, ACTORS, paints, self.actors.find(if stone { "rock" } else { "dew" }), at, &How { recv: Some(false), paint: Some(paint), ..AS_IS });
            if pull { for k in 0..6 { let a = t * 5. + k as f32 * 1.047; self.halo([p[0] + a.cos() * 17., p[1] + a.sin() * 17. * (t * 2.).cos(), 6. + a.sin() * 8.], 8., hex(0xe0b8ff), 0.9); } }
            self.halo([p[0], p[1], -8.], if pull { 78. } else { 44. }, hex(if pull { 0xc080ff } else if stone { 0x806070 } else { w.drop.glow }), 0.42);
        }
    }

    /// The finales: a gardener behind brambles, or Jinx with the garden key.
    fn boss(&mut self, list: &mut List, paints: u32, g: &Game, t: f32) {
        let (Some(f), Some(b)) = (g.level.boss, g.boss) else { self.freed = None; return };
        let ((x, y), up) = (g.boss_at(), g.boss_up());
        let u = ((g.t - b.at) as f32 / 0.5).clamp(0., 1.);
        let knock = (1. - u) * (u * 26.).sin();
        if up { self.freed = None; } else if self.freed.is_none() { self.freed = Some(t); }
        let s = self.freed.map_or(0., |f| t - f);
        let out = (s * 2.).min(1.); // on the way out of the cage
        if let Some(who) = f.who {
            let node = self.at.folk[who];
            move_gardener(&mut self.actors, node, who, t + 3., if up { 0. } else { 1. });
            let mut rot = self.actors.nodes[node].rot;
            let mut p = v(x, y, if up { 0. } else { 20. });
            p[1] += if up { (t * 2.).sin() * 1.2 } else { out * 14. + (t * 5.).sin().abs() * 8. };
            if !up { rot.y += (1. - s).max(0.) * 9.; }
            self.actors.nodes[node].rot = Vec3::ZERO;
            self.actor(list, paints, node, place(p, rot.into(), all(0.78 + if up { 0. } else { out * 0.4 })));
            if s < 0.45 { self.actor(list, paints, self.at.cage, place(v(x, y, 2.), [0., (t * 0.6).sin() * 0.25 + knock * 0.3, knock * 0.22], all(1.02 + s * 2.2 + knock.abs() * 0.1))); }
            self.halo(v(x, y, -16.), 120., hex(if up { 0xffb070 } else { 0xffe27a }), 0.55);
        } else {
            let away = s * s * 240.;
            if away >= 700. { return; }
            let mut p = v(x + s as f64 * 90., y - 6. - away as f64, 26.);
            p[1] += (t * 5.).sin() * 3.;
            let turn = (b.u.cos() * b.dir) as f32;
            for &n in &self.at.jinx_wings { let q = &mut self.actors.nodes[n]; let s = q.anims[0].s; q.rot = Vec3::new(0., s * -0.25, s * (0.25 + (t * if up { 9. } else { 22. }).sin() * 0.75)); }
            self.actors.nodes[self.at.key].shown = up;
            self.actor(list, paints, self.at.jinx, place(p, [0.05, turn * 0.7 + knock * 1.2, -turn * 0.18 + knock * 0.3], all(1.06 + knock.abs() * 0.1)));
            self.halo([p[0], p[1], 4.], 110., hex(0xffd23a), 0.45);
        }
    }

    /// The firefly drifts about, then rides along with the drop that caught it.
    fn firefly(&mut self, list: &mut List, paints: u32, w: &View, g: &Game, t: f32) {
        let ride = g.glowing && g.phase == Phase::Fly;
        let q = match g.balls.first() { Some(b) if ride => (b.x + ((t * 7.).cos() * 21.) as f64, b.y - 6. + ((t * 7.).sin() * 9.) as f64), _ => g.firefly_at() };
        let q = [q.0 as f32, q.1 as f32];
        if self.bug[2] < 0.02 { (self.bug[0], self.bug[1]) = (q[0], q[1]); }
        self.bug[2] += ((g.firefly() || ride) as u8 as f32 - self.bug[2]) * ease(0.1, w.dt);
        let (f, was) = (if ride { ease(0.3, w.dt) } else { 1. }, self.bug[0]);
        self.bug[0] += (q[0] - was) * f; self.bug[1] += (q[1] - self.bug[1]) * f;
        let ([x, y, k], step) = (self.bug, (self.bug[0] - was) / (w.dt * 60.).max(0.1));
        if k <= 0.02 { return; }
        for &n in &self.at.bug_wings { let s = self.actors.nodes[n].anims[0].s; self.actors.nodes[n].rot = Vec3::new(0., s * (t * 46.).sin() * 0.5, s * -1.15); }
        let p = [x - 200., 350. - y + (t * 4.).sin() * 2., if ride { 12. + (t * 7.).sin() * 14. } else { 30. }];
        self.actor(list, paints, self.at.bug, place(p, [0.1, (step * 0.8).clamp(-0.7, 0.7), (-step * 0.25).clamp(-0.4, 0.4)], all(if ride { 1.25 } else { 1.75 } * k)));
        let a = 0.75 + 0.25 * (t * 5.).sin();
        self.halo([p[0], p[1] - 4., 2.], if ride { 72. } else { 120. } * k, hex(0xffc23a), 0.95 * a);
        self.halo([p[0], p[1] - 7., 38.], 34. * k, hex(0xfff0a0), 0.75 * a);
    }

    fn title(&mut self, list: &mut List, paints: u32, w: &View, t: f32) {
        let Some([hx, hy, hk]) = w.hero else { return };
        let root = place([(hx - self.ox) / self.scale - 200., 350. - (hy - self.oy) / self.scale, 30.], all(0.), all(hk / self.scale));
        wiggle(&mut self.actors, self.at.hero_body, &self.at.hero_stalks, &self.at.hero_lids, t * 0.5);
        self.actors.nodes[self.at.hero].rot.y = -0.16 + (t * 0.5).sin() * 0.07 + w.tilt * 0.4;
        self.actors.nodes[self.at.bouquet].rot.z = (t * 1.3).sin() * 0.035;
        for (i, &s) in self.at.sides.iter().enumerate() { self.actors.nodes[s].rot.z = (t * 1.1 + i as f32 * 2.).sin() * 0.035; }
        self.actor(list, paints, self.at.menu, root);
        let bee = self.at.folk[0];
        move_gardener(&mut self.actors, bee, 0, t, 0.);
        let rot = std::mem::take(&mut self.actors.nodes[bee].rot);
        self.actor(list, paints, bee, root * place([82. + (t * 0.9).sin() * 14., 176. + (t * 1.4).cos() * 8., 34.], rot.into(), all(1.35)));
        for &(i, k) in w.grown { let [x, z, s, a] = self.spots[i.min(123)]; let y = (1. - (x / 176.).powi(2) - (z / 92.).powi(2)).max(0.).sqrt() * 18. - 19.;
            emit(list, &self.gpu, &self.actors, ACTORS, paints, self.actors.find(["bed-sky", "bed-coral", "bed-power", "bed-bonus"][k]), root * place([x, y, z], [0., (a - 0.5) * 0.9, 0.], all(s)), &How { cast: Some(true), recv: Some(false), ..AS_IS }); }
        let dew = list.paint(self.dew(w.drop, t));
        for (i, x) in [-78., 52., -146., 146.].into_iter().enumerate() { let u = (t * 0.35 + i as f32 * 0.27) % 1.; if u < 0.97 {
            emit(list, &self.gpu, &self.actors, ACTORS, paints, self.actors.find("dew"), root * place([x, 236. - u * u * 205., 30. + i as f32 * 6.], all(0.), [1., 1. + u * 0.25, 1.]), &How { cast: Some(false), recv: Some(false), paint: Some(dew), layer: None }); } }
    }

    /// Petals, glints and glows, which belong to no model.
    fn loose(&mut self, list: &mut List, w: &View) {
        let white = list.paint(Paint::plain(Vec3::ONE, 1.));
        let soft = list.paint(Paint::plain(Vec3::ONE, 0.95));
        let petal = &self.actors.nodes[self.actors.find("petal")];
        for p in w.petals.iter().take(270) {
            let (u, r) = (p.t as f32, p.r as f32);
            list.put(&self.gpu, ACTORS, petal.mesh.unwrap(), self.gpu.shapes[ACTORS].surfaces[petal.mat], &Item { at: place(v(p.x, p.y, p.z + p.vz * u * (-u).exp()), [r, r * 0.7 + p.w as f32, r * 0.4], all((p.s * 1.9 * ((p.life - p.t) * 3.).min(1.)) as f32)), tint: hex(p.col), own: 1., paint: petal.mat as u32 + 1, cast: false, recv: false, layer: 2, order: 0, ghost: false });
        }
        let picture = |at, tint, paint, order| Item { at, tint, own: 2., paint, cast: false, recv: false, layer: 2, order, ghost: false };
        for (at, c) in &self.glows { list.put(&self.gpu, FLAT, 0, self.flat[0], &picture(*at, *c, white, 5)); }
        for star in [false, true] { for p in w.sparks.iter().filter(|p| p.star == star).take(420) {
            let u = (p.t * 16.).min(1.) * ((p.life - p.t) * 2.8).min(1.);
            let s = (p.s * u * if star { (0.75 + 0.25 * (p.p + p.t * 17.).sin()) * 1.15 } else { 1.9 }).max(0.001) as f32;
            list.put(&self.gpu, FLAT, 0, self.flat[if star { 2 } else { 1 }], &picture(place(v(p.x, p.y, 20.), [0., 0., p.r as f32], all(s)), hex(p.col), if star { white } else { soft }, 6));
        } }
    }

    /// A small picture of a gardener, for buttons and cards.
    pub fn portrait(&mut self, i: usize, mood: Face, size: u32) -> wgpu::Texture {
        let (node, mut list) = (self.at.folk[i], List::default());
        let paints = list.paint(Paint::plain(Vec3::ONE, 1.)) + 1;
        for p in self.gpu.shapes[ACTORS].paints.clone() { list.paint(p); }
        move_gardener(&mut self.actors, node, i, if mood == Face::Glad { 0.62 } else { 0.35 }, 0.);
        self.actors.nodes[node].rot = Vec3::ZERO;
        if mood == Face::Low { let l = self.actors.part(node, "lid"); self.actors.nodes[l].shown = true; }
        let rot = match mood { Face::Calm => [0.04, -0.22, 0.], Face::Glad => [0.04, 0., -0.07], Face::Low => [0.24, 0., 0.1] };
        self.actor(&mut list, paints, node, place(all(0.), rot, all(1.)));
        let cam = Vec3::new(0., 4., 116.);
        let view = lens(26f32.to_radians(), 10., 400.) * look_at(cam, Vec3::Y);
        let eye = Eye { view, cam, time: 0., sharp: true, wet: false, size: [size as f32; 2], sky: Vec3::splat(1.6), ground: hex(0x8a7a90) * 1.6, key_at: Vec3::new(-40., 70., 90.), key: hex(0xfff4e0) * 2.2, rim_at: Vec3::Y, rim: Vec3::ZERO, spark_at: Vec3::ZERO, spark: Vec3::ZERO, fog: Vec3::ZERO, fog_from: 1e6, fog_to: 2e6, room: 0.7, edge: Vec3::ONE, shadow: Mat4::from_translation(Vec3::new(9., 9., 0.)) };
        self.gpu.still(&mut list, &eye, size)
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face { Calm, Glad, Low }
