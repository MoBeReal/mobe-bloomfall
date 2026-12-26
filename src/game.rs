//! The rules and the physics. Nothing here draws or makes a sound: `step` moves the game on by
//! 1/240 s and leaves `events` for the rest of the program to react to.

use crate::levels::*;
use crate::num::*;
use serde::{Deserialize, Serialize};

pub const W: f64 = 400.;
pub const H: f64 = 700.;
/// The drop's radius.
pub const R: f64 = 6.5;
pub const DT: f64 = 1. / 240.;
const G: f64 = 420.;
const SPEED: f64 = 430.;
pub const ORIGIN: (f64, f64) = (200., 72.);
pub const BUD: f64 = 8.5;
const LEAF: f64 = 5.;
pub const RIM_Y: f64 = 646.;
const POT_HALF: f64 = 31.;
pub const MAX_AIM: f64 = 1.5;
pub const POTS: [i64; 5] = [10000, 25000, 50000, 25000, 10000];
const START_DROPS: i32 = 10;
/// Shot scores that win an extra drop.
pub const EXTRA_AT: [i64; 3] = [25000, 75000, 150000];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PegKind {
    Sky,
    Coral,
    Power,
    Bonus,
}
impl PegKind {
    fn points(self) -> i64 {
        match self {
            PegKind::Coral => 100,
            PegKind::Bonus => 500,
            _ => 10,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Aim,
    Fly,
    Won,
    Lost,
}

/// Anything that may move along a `Motion`.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub a: f64,
    pub vx: f64,
    pub vy: f64,
    x0: f64,
    y0: f64,
    a0: f64,
    pub m: Option<Motion>,
}
impl Place {
    fn new(x: f64, y: f64, a: f64, m: Option<Motion>) -> Place {
        Place { x, y, a, vx: 0., vy: 0., x0: x, y0: y, a0: a, m }
    }
    fn at(&mut self, t: f64) {
        let Some(m) = self.m else { return };
        if m.kind == Kind::Slide {
            self.x = self.x0 + m.ax * sin(m.w * t);
            self.vx = m.ax * m.w * cos(m.w * t);
            return;
        }
        let swings = m.kind == Kind::Swing;
        let a = if swings { m.amp * sin(m.w * t) } else { m.w * t };
        let v = if swings { m.amp * m.w * cos(m.w * t) } else { m.w };
        let (c, s, dx, dy) = (cos(a), sin(a), self.x0 - m.cx, self.y0 - m.cy);
        self.x = m.cx + dx * c - dy * s;
        self.y = m.cy + dx * s + dy * c;
        self.a = self.a0 + a;
        self.vx = -v * (self.y - m.cy);
        self.vy = v * (self.x - m.cx);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Peg {
    pub p: Place,
    /// Half length of a petal, 0 for a round bud.
    pub h: f64,
    pub kind: PegKind,
    pub lit: bool,
    pub gone: bool,
    pub frost: bool,
    /// Until this moment a bud whose ice just broke can't be woken.
    thaw: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Cap {
    pub p: Place,
    pub r: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Ball {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// Its radius, when swollen. 0 = the usual `R`.
    pub r: f64,
    /// Buds left to plough through.
    pub stone: i32,
    /// Seconds of moon pull left.
    pub pull: f64,
    pub big: f64,
    pub lift: bool,
    pub echo: i32,
    pub bang: i32,
    /// The cloud it rides, from 1. 0 = none.
    pub on: usize,
    ride_t: f64,
    /// Bit per cloud that has carried it.
    pub rode: u32,
    split: u32,
    sides: u8,
    hop: f64,
    hops: i32,
    rim: bool,
    dead: bool,
    sx: f64,
    sy: f64,
    st: f64,
    /// How far it has fallen since it last touched a bud.
    free: f64,
}
impl Ball {
    pub fn radius(&self) -> f64 {
        if self.r > 0. {
            self.r
        } else {
            R
        }
    }
}

/// The best of a garden so far, which is what trials ask for.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tally {
    pub chain: i64,
    pub shot: i64,
    pub caps: i64,
    pub catch: i64,
    pub hops: i64,
    pub rides: i64,
    pub splits: i64,
    pub banks: i64,
    pub air: i64,
    pub strings: i64,
    pub booms: i64,
    pub boss: i64,
}
impl Tally {
    pub fn get(&self, g: Goal) -> i64 {
        match g {
            Goal::Clear => 0,
            Goal::Chain => self.chain,
            Goal::Shot => self.shot,
            Goal::Caps => self.caps,
            Goal::Catch => self.catch,
            Goal::Hops => self.hops,
            Goal::Rides => self.rides,
            Goal::Splits => self.splits,
            Goal::Banks => self.banks,
            Goal::Air => self.air,
            Goal::Strings => self.strings,
            Goal::Booms => self.booms,
            Goal::Boss => self.boss,
        }
    }
}

/// What happened, for sounds, sparkles and field notes. Numbers called `p` index `Game::pegs`.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Fire,
    Hit { p: usize, pts: i64, chain: i64 },
    Bump { p: usize, v: f64 },
    Skill { name: &'static str, pts: i64, x: f64, y: f64 },
    Long { x: f64, y: f64, pts: i64 },
    Firefly { x: f64, y: f64 },
    Wall { x: f64, y: f64, v: f64 },
    Power { x: f64, y: f64, g: usize },
    Ripple { y: f64 },
    Extra,
    Catch { x: f64 },
    Mercy,
    Lost { x: f64 },
    Crack { p: usize },
    Hop { from: usize, to: usize },
    Split { x: f64, y: f64, c: usize },
    Bang { x: f64, y: f64, left: i32 },
    Echo { from: usize, to: usize },
    Ride { x: f64, y: f64, c: usize },
    Leave { x: f64, y: f64, c: usize },
    Plip { x: f64, y: f64 },
    Bounce { x: f64, y: f64, c: usize },
    Pad { x: f64 },
    /// The moss threw a missed drop back up.
    Net { x: f64 },
    /// A hit on the cage or on Jinx, with `left` still to go.
    Boss { x: f64, y: f64, left: i64 },
    /// The last of them.
    Free { x: f64, y: f64 },
    Clear { p: usize },
    Finale { p: usize },
    Pot { i: usize, x: f64, pts: i64 },
    End { chain: i64, shot: i64, cleared: Vec<usize> },
}

/// What a finale keeps track of: how far along its path Jinx is, which way it flies, and when it was last hit.
#[derive(Clone, Copy, Debug)]
pub struct Boss {
    pub u: f64,
    pub dir: f64,
    pub at: f64,
}
pub const BOSS_R: f64 = 25.;

#[derive(Clone)]
pub struct Game {
    pub level: std::rc::Rc<Level>,
    pub gardener: usize,
    pub seed: i64,
    pub t: f64,
    pub score: i64,
    pub drops: i32,
    pub balls: Vec<Ball>,
    pub rain: Vec<Ball>,
    pub phase: Phase,
    pub events: Vec<Event>,
    pub chain: i64,
    pub shot: i64,
    mercy: bool,
    pub shots: i64,
    pub finale: bool,
    pub extra: usize,
    /// Bounces left on the lily pad.
    pub pad: i32,
    pub longest: i64,
    pub trial: Option<Trial>,
    pub boss: Option<Boss>,
    pub tally: Tally,
    pub pegs: Vec<Peg>,
    pub caps: Vec<Cap>,
    pub holes: Vec<Hole>,
    pub streams: Vec<Stream>,
    pub clouds: Vec<Place>,
    pub prisms: Vec<Place>,
    /// Buds left out because they overlapped something.
    pub dropped: usize,
    pub coral_total: usize,
    pub drops_left: i32,
    /// Every bud woke, coral or not.
    pub full: bool,
    pub glowing: bool,
    pub shot_t: f64,
    pub gifts: Gifts,
    /// Missed drops the moss will still throw back.
    net: i64,
    r: Rng,
    ids: u32,
    trio: i32,
    cap_hits: i64,
    hops: i64,
    rides: i64,
    splits: i64,
    banks: i64,
    booms: i64,
    cracks: i64,
    strung: Vec<f64>,
    bulk: bool,
}

/// After each garden of an endless run the player picks one of three gifts, which lasts for the rest of the run.
pub struct Gift { pub id: &'static str, pub name: &'static str, pub text: &'static str, pub max: i64 }
const fn gift(id: &'static str, name: &'static str, text: &'static str, max: i64) -> Gift { Gift { id, name, text, max } }
pub const GIFTS: [Gift; 9] = [
    gift("drops", "Full can", "3 more drops, right now", 99),
    gift("pot", "Wide pot", "The snail carries a wider pot", 3),
    gift("green", "Green thumb", "One more green star bud in every garden", 3),
    gift("glow", "Firefly friend", "The firefly comes every second drop", 1),
    gift("gold", "Golden hour", "Buds are worth a quarter more", 4),
    gift("purple", "Purple patch", "One more purple bud at a time", 2),
    gift("sleep", "Light sleepers", "Two fewer coral buds to wake", 3),
    gift("net", "Springy moss", "One missed drop per garden bounces back up", 2),
    gift("guest", "A new face", "", 99), // another gardener takes over
];
/// How many of each gift the player has, in the order of `GIFTS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gifts(pub [i64; GIFTS.len()]);
impl Gifts {
    pub const DROPS: usize = 0;
    pub const GUEST: usize = 8;
    fn pot(&self) -> i64 { self.0[1] }
    fn green(&self) -> i64 { self.0[2] }
    fn glow(&self) -> bool { self.0[3] > 0 }
    fn gold(&self) -> i64 { self.0[4] }
    fn purple(&self) -> i64 { self.0[5] }
    fn sleep(&self) -> i64 { self.0[6] }
    fn net(&self) -> i64 { self.0[7] }
}
/// The three on offer after garden n, and the gardener who offers to take over. The same run always offers the same ones.
pub fn offer(seed: i64, n: i64, have: &Gifts, gardener: usize, ready: &[usize]) -> (Vec<usize>, Option<usize>) {
    let mut r = Rng::new((seed as i32 ^ (n * 7907 + 77) as i32) as i64);
    let others: Vec<usize> = ready.iter().copied().filter(|g| *g != gardener).collect();
    let mut pool: Vec<usize> = (0..GIFTS.len()).filter(|&i| have.0[i] < GIFTS[i].max && (i != Gifts::GUEST || !others.is_empty())).collect();
    let mut out = vec![];
    while out.len() < 3 && !pool.is_empty() {
        out.push(pool.remove((r.next() * pool.len() as f64) as usize));
    }
    let guest = out.contains(&Gifts::GUEST).then(|| others[(r.next() * others.len() as f64) as usize]);
    (out, guest)
}

fn thick_peg(h: f64) -> f64 {
    if h > 0. {
        LEAF
    } else {
        BUD
    }
}

fn nearest(p: &Place, h: f64, x: f64, y: f64) -> (f64, f64) {
    if h == 0. {
        return (p.x, p.y);
    }
    let (c, s) = (cos(p.a), sin(p.a));
    let d = ((x - p.x) * c + (y - p.y) * s).min(h).max(-h);
    (p.x + c * d, p.y + s * d)
}

fn touches(b: &Ball, p: &Place, h: f64, thick: f64) -> Option<(f64, f64, f64)> {
    let reach = b.radius() + thick;
    let (qx, qy, far) = (b.x - p.x, b.y - p.y, reach + h);
    if qx * qx + qy * qy > far * far {
        return None;
    }
    let (x, y) = nearest(p, h, b.x, b.y);
    let d = hypot(b.x - x, b.y - y);
    (d < reach).then_some((x, y, d))
}

/// Bounces the ball off a piece. Returns true on contact.
fn collide(b: &mut Ball, p: &Place, h: f64, thick: f64, bounce: f64) -> bool {
    let Some((x0, y0, mut d)) = touches(b, p, h, thick) else { return false };
    let reach = b.radius() + thick;
    let (mut nx, mut ny) = (b.x - x0, b.y - y0);
    if d < 1e-6 {
        (nx, ny, d) = (0., -1., 1.);
    }
    nx /= d;
    ny /= d;
    b.x = x0 + nx * reach;
    b.y = y0 + ny * reach;
    let vn = (b.vx - p.vx) * nx + (b.vy - p.vy) * ny;
    if vn < 0. {
        b.vx -= (1. + bounce) * vn * nx;
        b.vy -= (1. + bounce) * vn * ny;
    }
    true
}

fn push(b: &mut Ball, streams: &[Stream]) {
    for s in streams {
        if (b.x - s.x).abs() < s.w / 2. && (b.y - s.y).abs() < s.h / 2. {
            b.vx += s.fx * DT;
            b.vy += s.fy * DT;
            if s.fy < 0. && b.vy < -330. {
                b.vy = -330.;
            }
            if b.vx.abs() > 420. {
                b.vx *= 0.995;
            }
        }
    }
}

fn walls(b: &mut Ball) -> bool {
    let (mut hit, r) = (false, b.radius());
    if b.x < r {
        b.x = r;
        b.vx = b.vx.abs() * 0.85;
        hit = true;
    }
    if b.x > W - r {
        b.x = W - r;
        b.vx = -b.vx.abs() * 0.85;
        hit = true;
    }
    if b.y < r {
        b.y = r;
        b.vy = b.vy.abs() * 0.6;
        hit = true;
    }
    hit
}

/// Angle (0 = straight down, + = right) whose arc passes through a point.
pub fn aim_at(x: f64, y: f64) -> f64 {
    let (dx, dy) = ((x - ORIGIN.0).abs(), y - ORIGIN.1);
    if dx < 0.5 {
        return 0.;
    }
    let k = G * dx * dx / (2. * SPEED * SPEED);
    let disc = dx * dx - 4. * k * (k - dy);
    let u = if disc < 0. { 0. } else { (-dx + disc.sqrt()) / (2. * k) };
    (x - ORIGIN.0).signum() * (PI / 2. - libm::atan(u)).clamp(0., MAX_AIM)
}

fn in_cloud(b: &Ball, q: &Place) -> bool {
    let (u, v) = ((b.x - q.x) / 33., (b.y - q.y) / 18.);
    u * u + v * v < 1.
}

/// The path the drop will take, for the aim guide.
pub struct Trace {
    pub pts: Vec<(f64, f64)>,
    /// Index of the first contact.
    pub hit: Option<usize>,
}

impl Game {
    pub fn new(level: Level, gardener: usize, seed: i64) -> Game { Game::gifted(level, gardener, seed, Gifts::default()) }
    pub fn gifted(level: Level, gardener: usize, seed: i64, gifts: Gifts) -> Game {
        let bed = level.make();
        let holes = bed.holes;
        let caps: Vec<Cap> = bed.caps.iter().map(|c| Cap { p: Place::new(c.x, c.y, 0., c.m), r: c.r }).collect();
        let movers = |v: &[Piece]| v.iter().map(|c| Place::new(c.x, c.y, 0., c.m)).collect::<Vec<_>>();
        let (clouds, prisms) = (movers(&bed.clouds), movers(&bed.prisms));
        let (mut pegs, mut dropped): (Vec<Peg>, usize) = (vec![], 0);
        let roam = |m: &Option<Motion>| m.map_or(0., |m| m.ax.abs());
        let cage = level.boss.filter(|f| f.who.is_some());
        for s in &bed.p {
            let near_big = cage.is_some_and(|f| hypot(f.x - s.x, f.y - s.y) < BOSS_R + 18. + s.h * 0.5)
                || holes.iter().any(|q| hypot(q.x - s.x, q.y - s.y) < 27. + s.h * 0.5)
                || caps.iter().any(|q| hypot(q.p.x - s.x, q.p.y - s.y) < q.r + BUD + s.h * 0.3)
                || prisms.iter().any(|q| (q.y - s.y).abs() < 31. && (q.x - s.x).abs() < 31. + s.h * 0.4 + roam(&q.m))
                || clouds.iter().any(|q| (q.y - s.y).abs() < 25. && (q.x - s.x).abs() < roam(&q.m) + 34.);
            let overlaps = || {
                pegs.iter().filter(|q| q.p.m.is_none()).any(|q| {
                    let ends: &[f64] = if s.h > 0. { &[-1., 0., 1.] } else { &[0.] };
                    ends.iter().any(|e| {
                        let (x, y) = (s.x + cos(s.a) * s.h * e, s.y + sin(s.a) * s.h * e);
                        let (nx, ny) = nearest(&q.p, q.h, x, y);
                        hypot(x - nx, y - ny) < thick_peg(s.h) + thick_peg(q.h) - 1.5
                    })
                })
            };
            if near_big || (s.m.is_none() && overlaps()) || s.x < 12. || s.x > 388. {
                dropped += 1;
                continue;
            }
            pegs.push(Peg { p: Place::new(s.x, s.y, s.a, s.m), h: s.h, kind: PegKind::Sky, lit: false, gone: false, frost: false, thaw: -1. });
        }
        let mut r = Rng::new(level.daily.map_or(seed, |d| d + 7));
        let n = pegs.len();
        let mut ids: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = (r.next() * (i + 1) as f64) as usize;
            ids.swap(i, j);
        }
        let want = if level.share > 0. { round(n as f64 * level.share) as usize } else { level.coral };
        let mut coral_total = want.min(n.saturating_sub(6));
        if gifts.sleep() > 0 {
            coral_total = coral_total.saturating_sub(2 * gifts.sleep() as usize).max(5);
        }
        for &i in &ids[..coral_total] {
            pegs[i].kind = PegKind::Coral;
        }
        for i in ids[coral_total..].iter().copied().filter(|&i| pegs[i].p.y > 230.).take(2 + gifts.green() as usize).collect::<Vec<_>>() {
            pegs[i].kind = PegKind::Power;
        }
        if level.frost > 0. {
            for p in &mut pegs {
                p.frost = p.kind != PegKind::Power && r.next() < level.frost;
            }
        }
        let trial = level.trial;
        let boss = level.boss.map(|_| Boss { u: 0., dir: 1., at: -9. });
        let mut g = Game {
            level: level.into(),
            gardener,
            seed,
            t: 0.,
            score: 0,
            drops: trial.map_or(START_DROPS, |t| t.drops),
            balls: vec![],
            rain: vec![],
            phase: Phase::Aim,
            events: vec![],
            chain: 0,
            shot: 0,
            mercy: true,
            shots: 0,
            finale: false,
            extra: 0,
            pad: 0,
            longest: 0,
            trial,
            boss,
            tally: Tally::default(),
            pegs,
            caps,
            holes,
            streams: bed.streams,
            clouds,
            prisms,
            dropped,
            coral_total,
            drops_left: 0,
            full: false,
            glowing: false,
            shot_t: 0.,
            gifts,
            net: gifts.net(),
            r,
            ids: 0,
            trio: 0,
            cap_hits: 0,
            hops: 0,
            rides: 0,
            splits: 0,
            banks: 0,
            booms: 0,
            cracks: 0,
            strung: vec![],
            bulk: false,
        };
        g.move_bonus();
        g
    }

    pub fn coral_left(&self) -> usize {
        self.pegs.iter().filter(|p| p.kind == PegKind::Coral && !p.lit && !p.gone).count()
    }
    /// Where the cage or Jinx is.
    pub fn boss_at(&self) -> (f64, f64) {
        let (Some(f), Some(b)) = (self.level.boss, self.boss) else { return (0., 0.) };
        if f.ax > 0. { (f.x + f.ax * sin(b.u), f.y + f.ay * sin(b.u * 1.6 + 0.6)) } else { (f.x, f.y) }
    }
    /// The finale's goal is still to be reached.
    pub fn boss_up(&self) -> bool {
        self.level.boss.is_some_and(|f| self.tally.boss < f.n)
    }
    pub fn mult(&self) -> i64 {
        let f = 1. - self.coral_left() as f64 / self.coral_total as f64;
        match f {
            f if f >= 0.92 => 10,
            f if f >= 0.8 => 5,
            f if f >= 0.6 => 3,
            f if f >= 0.4 => 2,
            _ => 1,
        }
    }
    pub fn pot_half(&self) -> f64 {
        POT_HALF + 6. * self.gifts.pot() as f64
    }
    /// How much wider than usual the pot is.
    pub fn pot_wide(&self) -> f64 {
        self.pot_half() / POT_HALF
    }
    pub fn snail_x(&self) -> f64 {
        200. + 135. * sin(self.t * 0.95)
    }
    pub fn snail_v(&self) -> f64 {
        cos(self.t * 0.95)
    }
    pub fn no_snail(&self) -> bool {
        self.trial.is_some_and(|t| t.no_snail)
    }
    fn move_bonus(&mut self) {
        for p in &mut self.pegs {
            if p.kind == PegKind::Bonus && !p.gone {
                p.kind = PegKind::Sky;
            }
        }
        let mut s: Vec<usize> = (0..self.pegs.len()).filter(|&i| self.pegs[i].kind == PegKind::Sky && !self.pegs[i].gone).collect();
        for _ in 0..=self.gifts.purple() {
            if s.is_empty() {
                break;
            }
            let i = s.remove((self.r.next() * s.len() as f64) as usize);
            self.pegs[i].kind = PegKind::Bonus;
        }
    }
    fn ball(&mut self, x: f64, y: f64, vx: f64, vy: f64) -> Ball {
        self.ids += 1;
        Ball { id: self.ids, x, y, vx, vy, sx: x, sy: y, ..Ball::default() }
    }

    pub fn fire(&mut self, a: f64) -> bool {
        if self.phase != Phase::Aim || self.drops < 1 {
            return false;
        }
        self.drops -= 1;
        self.shots += 1;
        self.chain = 0;
        self.shot = 0;
        self.extra = 0;
        self.shot_t = 0.;
        self.trio = 0;
        self.glowing = false;
        self.pad = 0;
        self.cap_hits = 0;
        self.hops = 0;
        self.rides = 0;
        self.splits = 0;
        self.banks = 0;
        self.booms = 0;
        self.cracks = 0;
        self.strung.clear();
        self.rain.clear();
        let b = self.ball(ORIGIN.0, ORIGIN.1, sin(a) * SPEED, cos(a) * SPEED);
        self.balls = vec![b];
        self.phase = Phase::Fly;
        self.events.push(Event::Fire);
        true
    }

    fn add(&mut self, n: i64) {
        self.score += n;
        self.shot += n;
        if !self.finale {
            while self.extra < EXTRA_AT.len() && self.shot >= EXTRA_AT[self.extra] {
                self.extra += 1;
                self.drops += 1;
                self.events.push(Event::Extra);
            }
        }
    }
    fn skill(&mut self, name: &'static str, pts: i64, x: f64, y: f64) {
        self.add(pts);
        self.events.push(Event::Skill { name, pts, x, y });
    }

    fn light(&mut self, i: usize, b: &mut Ball) {
        if self.pegs[i].lit || self.pegs[i].gone {
            return;
        }
        let m = self.mult();
        self.pegs[i].lit = true;
        self.pegs[i].frost = false;
        self.chain += 1;
        self.longest = self.longest.max(self.chain);
        let p = self.pegs[i];
        let (x, y, coral) = (p.p.x, p.p.y, p.kind == PegKind::Coral);
        let pts = p.kind.points() * self.chain * m * if self.glowing { 2 } else { 1 } * (4 + self.gifts.gold()) / 4;
        self.add(pts);
        self.events.push(Event::Hit { p: i, pts, chain: self.chain });
        if !self.bulk {
            self.trio = if coral { self.trio + 1 } else { 0 };
            if self.trio == 3 {
                self.skill("Coral trio", 2000 * m, x, y);
            }
            if coral && b.sides == 3 {
                b.sides = 0;
                self.skill("Side to side", 3000 * m, x, y);
            }
        }
        if coral && b.free > 330. && self.chain > 1 {
            self.add(2500 * m);
            self.events.push(Event::Long { x, y, pts: 2500 * m });
        }
        b.free = 0.;
        if p.kind == PegKind::Power {
            self.bulk = true;
            self.unleash(b);
            self.bulk = false;
        }
        if b.echo > 0 && !self.bulk && p.kind != PegKind::Power {
            let (mut best, mut n) = (None, 130.);
            for (j, o) in self.pegs.iter().enumerate() {
                if !o.lit && !o.gone {
                    let d = hypot(o.p.x - x, o.p.y - y);
                    if d < n {
                        n = d;
                        best = Some(j);
                    }
                }
            }
            if let Some(j) = best {
                b.echo -= 1;
                self.events.push(Event::Echo { from: i, to: j });
                self.bulk = true;
                self.light(j, b);
                self.bulk = false;
            }
        }
        if let Some(m) = p.p.m {
            if m.kind == Kind::Swing && !self.bulk && !self.strung.contains(&m.cx) {
                self.strung.push(m.cx);
            }
        }
        if b.bang > 0 && !self.bulk && p.kind != PegKind::Power {
            b.bang -= 1;
            self.events.push(Event::Bang { x, y, left: b.bang });
            self.bulk = true;
            for j in 0..self.pegs.len() {
                let o = &self.pegs[j];
                if !o.lit && !o.gone && hypot(o.p.x - x, o.p.y - y) < 56. {
                    self.light(j, b);
                    self.booms += 1;
                }
            }
            self.bulk = false;
        }
        if coral && !self.finale && self.boss.is_none() && self.coral_left() == 0 {
            self.finale = true;
            self.pad = 0;
            self.events.push(Event::Finale { p: i });
        }
    }

    /// The firefly visits before every third drop, once past the first garden. A drop that touches
    /// it scores double until it lands.
    pub fn firefly(&self) -> bool {
        let flying = self.phase == Phase::Fly;
        self.trial.is_none()
            && !self.finale
            && !self.glowing
            && (self.level.world > 0 || self.level.daily.is_some() || self.level.wild > 0)
            && if self.gifts.glow() { self.shots % 2 == !flying as i64 } else { self.shots % 3 == if flying { 2 } else { 1 } }
            && (flying || self.phase == Phase::Aim)
    }
    pub fn firefly_at(&self) -> (f64, f64) {
        let t = self.t + self.shots as f64 * 7.;
        (200. + 128. * sin(t * 0.52 + 1.), 335. + 115. * sin(t * 0.77))
    }

    fn unleash(&mut self, b: &mut Ball) {
        let g = self.gardener;
        self.events.push(Event::Power { x: b.x, y: b.y, g });
        match g {
            0 => {
                let vx = if b.vx != 0. { -b.vx } else { 60. };
                let twin = self.ball(b.x, b.y - 2., vx, -b.vy.abs() * 0.8 - 60.);
                self.balls.push(twin);
            }
            1 => b.pull = 5.,
            2 => b.stone += 10,
            3 if !self.finale => self.pad = 3,
            4 => {
                for i in 0..self.pegs.len() {
                    let p = &self.pegs[i];
                    if !p.lit && !p.gone && hypot(p.p.x - b.x, p.p.y - b.y) < 78. {
                        self.light(i, b);
                    }
                }
            }
            5 => b.lift = true,
            6 => {
                let y = b.y;
                for i in 0..self.pegs.len() {
                    let p = &self.pegs[i];
                    if !p.lit && !p.gone && (p.p.y - y).abs() < 24. {
                        self.light(i, b);
                    }
                }
                self.events.push(Event::Ripple { y });
            }
            7 => b.big = 4.,
            8 if !self.finale => {
                for i in 0..7 {
                    let x = (38 + i * 54) as f64 + (self.r.next() - 0.5) * 34.;
                    let y = 96. - self.r.next() * 70.;
                    self.rain.push(Ball { x, y, vy: 330., ..Ball::default() });
                }
            }
            9 => b.echo = 6,
            10 => b.bang = 3,
            _ => {}
        }
    }

    /// Drops everything the clouds are holding.
    pub fn let_go(&mut self) -> bool {
        let mut any = false;
        for b in self.balls.iter_mut().filter(|b| b.on > 0) {
            b.ride_t = 0.;
            any = true;
        }
        any
    }

    /// Each raindrop blooms the first sleeping bud it lands on.
    fn shower(&mut self) {
        self.bulk = true;
        let mut rain = std::mem::take(&mut self.rain);
        rain.retain_mut(|q| {
            q.y += q.vy * DT;
            let hit = self.pegs.iter().position(|p| {
                !p.lit && !p.gone && {
                    let (x, y) = nearest(&p.p, p.h, q.x, q.y);
                    hypot(x - q.x, y - q.y) < 13.
                }
            });
            if let Some(i) = hit {
                self.events.push(Event::Plip { x: q.x, y: q.y });
                self.light(i, q);
            }
            !(hit.is_some() || q.y > 640. || self.finale)
        });
        rain.append(&mut self.rain); // a raindrop may wake a bud that calls more rain
        self.rain = rain;
        self.bulk = false;
    }

    pub fn step(&mut self) {
        self.t += DT;
        let t = self.t;
        self.pegs.iter_mut().filter(|p| !p.gone).for_each(|p| p.p.at(t));
        self.caps.iter_mut().for_each(|c| c.p.at(t));
        if self.boss_up() {
            if let (Some(f), Some(b)) = (self.level.boss, &mut self.boss) {
                b.u += DT * f.w * b.dir;
            }
        }
        self.clouds.iter_mut().for_each(|c| c.at(t));
        self.prisms.iter_mut().for_each(|c| c.at(t));
        if self.phase != Phase::Fly {
            return;
        }
        self.shot_t += DT;
        if !self.rain.is_empty() {
            self.shower();
        }
        for id in self.balls.iter().map(|b| b.id).collect::<Vec<_>>() {
            let k = self.balls.iter().position(|b| b.id == id).unwrap();
            let mut b = self.balls[k];
            self.fly(&mut b);
            if b.dead {
                self.balls.remove(k);
            } else {
                self.balls[k] = b;
            }
        }
        if self.balls.is_empty() && self.rain.is_empty() {
            self.end();
        }
    }

    fn fly(&mut self, b: &mut Ball) {
        if b.on > 0 {
            let q = self.clouds[b.on - 1];
            b.x = q.x;
            b.y = q.y - 7.;
            b.ride_t -= DT;
            b.free = 0.;
            (b.st, b.sx, b.sy) = (0., b.x, b.y);
            if b.ride_t <= 0. || self.finale {
                let c = b.on - 1;
                b.on = 0;
                b.y = q.y + 8.;
                b.vx = q.vx * 0.8;
                b.vy = 40.;
                self.events.push(Event::Leave { x: b.x, y: b.y, c });
            }
            return;
        }
        b.vy += G * DT;
        push(b, &self.streams);
        if b.big > 0. {
            // swells, then shrinks back
            b.big -= DT;
            b.r = R * (1. + 1.3 * f64::min(1., (4. - b.big) * 5.).min(b.big * 3.));
            if b.big <= 0. {
                b.r = 0.;
            }
        }
        if b.pull > 0. {
            b.pull -= DT;
            let (mut best, mut bd) = (None, 1e9);
            for p in self.pegs.iter().filter(|p| p.kind == PegKind::Coral && !p.lit && !p.gone) {
                let d = hypot(p.p.x - b.x, p.p.y - b.y);
                if d < bd {
                    bd = d;
                    best = Some((p.p.x, p.p.y));
                }
            }
            if let Some((x, y)) = best {
                b.vx += (x - b.x) / bd * 1000. * DT;
                b.vy += (y - b.y) / bd * 1000. * DT;
            }
        }
        let v = hypot(b.vx, b.vy);
        if v > 850. {
            b.vx *= 850. / v;
            b.vy *= 850. / v;
        }
        b.x += b.vx * DT;
        b.y += b.vy * DT;
        b.free += v * DT;
        if b.lift {
            b.vy = -560.;
            b.vx *= 0.985;
            b.free = 0.;
            if b.y < 118. {
                b.lift = false;
                b.vy = -40.;
                b.vx = if b.x < 200. { 150. } else { -150. };
            }
            walls(b);
            (b.st, b.sx, b.sy) = (0., b.x, b.y);
            return;
        }
        b.hop -= DT;
        if b.hop <= 0. && b.hops < 4 {
            if let Some(from) = self.holes.iter().position(|h| hypot(h.x - b.x, h.y - b.y) < 13.) {
                let to = self.holes[from].to;
                self.hops += 1;
                self.events.push(Event::Hop { from, to });
                (b.x, b.y) = (self.holes[to].x, self.holes[to].y);
                b.hop = 0.4;
                b.hops += 1;
                (b.st, b.sx, b.sy) = (0., b.x, b.y);
            }
        }
        if walls(b) {
            if b.vx.abs() > 30. {
                self.banks += 1;
            }
            b.sides |= if b.x < 200. { 1 } else { 2 };
            self.events.push(Event::Wall { x: b.x, y: b.y, v });
        }
        if self.firefly() {
            let (x, y) = self.firefly_at();
            if hypot(x - b.x, y - b.y) < 22. + b.radius() {
                self.glowing = true;
                self.events.push(Event::Firefly { x, y });
            }
        }
        if !self.finale && !b.lift {
            // each cloud carries a drop once
            if let Some(c) = (0..self.clouds.len()).find(|&i| b.rode >> i & 1 == 0 && in_cloud(b, &self.clouds[i])) {
                b.on = c + 1;
                b.rode |= 1 << c;
                b.ride_t = 3.2;
                b.vx = 0.;
                b.vy = 0.;
                self.rides += 1;
                self.events.push(Event::Ride { x: b.x, y: b.y, c });
                return;
            }
        }
        if !self.finale {
            // each crystal splits a drop once
            if let Some(c) = (0..self.prisms.len()).find(|&i| b.split >> i & 1 == 0 && hypot(b.x - self.prisms[i].x, b.y - self.prisms[i].y) < 19.) {
                b.split |= 1 << c;
                let (k, a) = (hypot(b.vx, b.vy).max(240.), atan2(b.vy, b.vx));
                b.vx = cos(a) * k;
                b.vy = sin(a) * k;
                for d in [-0.62, 0.62] {
                    if self.balls.len() < 6 {
                        let o = self.ball(b.x, b.y, cos(a + d) * k, sin(a + d) * k);
                        self.balls.push(Ball { split: b.split, rode: b.rode, ..o });
                    }
                }
                self.splits += 1;
                self.events.push(Event::Split { x: b.x, y: b.y, c });
            }
        }
        for i in 0..self.pegs.len() {
            let p = self.pegs[i];
            if p.gone || (p.lit && b.stone > 0) {
                continue;
            }
            let pass = b.stone > 0;
            let hit = if pass { touches(b, &p.p, p.h, thick_peg(p.h)).is_some() } else { collide(b, &p.p, p.h, thick_peg(p.h), 0.76) };
            if !hit {
                continue;
            }
            if p.lit {
                b.free = 0.;
                if v > 90. {
                    self.events.push(Event::Bump { p: i, v });
                }
            } else if p.frost && !pass {
                self.pegs[i].frost = false;
                self.pegs[i].thaw = self.t + 0.12;
                self.cracks += 1;
                self.add(10);
                self.events.push(Event::Crack { p: i });
            } else if p.thaw <= self.t {
                if pass {
                    b.stone -= 1;
                }
                self.light(i, b);
            }
        }
        for c in 0..self.caps.len() {
            let q = self.caps[c];
            if !collide(b, &q.p, 0., q.r, 0.9) {
                continue;
            }
            // mushrooms always throw the drop back out
            let d = hypot(b.x - q.p.x, b.y - q.p.y);
            let (nx, ny) = ((b.x - q.p.x) / d, (b.y - q.p.y) / d);
            let vn = b.vx * nx + b.vy * ny;
            let push = if self.shot_t > 30. { 0. } else { 400. }; // a tired mushroom lets go in the end
            if vn < push {
                b.vx += (push - vn) * nx;
                b.vy += (push - vn) * ny;
            }
            if b.vx.abs() < 9. {
                // never straight up and down for ever
                b.vx += if self.cap_hits % 2 == 1 { -1. } else { 1. } * (16 + self.cap_hits % 5 * 6) as f64;
            }
            self.cap_hits += 1;
            self.events.push(Event::Bounce { x: b.x, y: b.y, c });
        }
        if self.boss_up() && self.shot_t < 25. {
            self.knock(b);
        }
        self.floor(b);
        if b.dead {
            return;
        }
        b.st += DT;
        if b.st > 0.9 {
            // resting drops clear whatever blooms are holding them up
            if hypot(b.x - b.sx, b.y - b.sy) < 16. || self.shot_t > 22. {
                for (i, p) in self.pegs.iter_mut().enumerate() {
                    if p.lit && !p.gone && hypot(p.p.x - b.x, p.p.y - b.y) < 34. + p.h {
                        p.gone = true;
                        self.events.push(Event::Clear { p: i });
                    }
                }
            }
            (b.st, b.sx, b.sy) = (0., b.x, b.y);
        }
    }

    /// A drop against the cage or Jinx. One bounce counts once.
    fn knock(&mut self, b: &mut Ball) {
        let (x, y) = self.boss_at();
        if !collide(b, &Place::new(x, y, 0., None), 0., BOSS_R, 0.9) {
            return;
        }
        let d = hypot(b.x - x, b.y - y);
        let (nx, ny) = ((b.x - x) / d, (b.y - y) / d);
        let vn = b.vx * nx + b.vy * ny;
        if vn < 300. {
            b.vx += (300. - vn) * nx;
            b.vy += (300. - vn) * ny;
        }
        if b.vx.abs() < 9. {
            b.vx += if self.tally.boss % 2 == 1 { -24. } else { 24. };
        }
        let Some(q) = self.boss.as_mut().filter(|q| self.t - q.at > 0.35) else { return };
        q.at = self.t;
        q.dir = -q.dir;
        self.tally.boss += 1;
        self.add(2000);
        let left = self.level.boss.map_or(0, |f| f.n) - self.tally.boss;
        self.events.push(if left > 0 { Event::Boss { x, y, left } } else { Event::Free { x, y } });
    }

    fn floor(&mut self, b: &mut Ball) {
        if self.finale {
            for i in 1..5 {
                collide(b, &Place::new(i as f64 * 80., RIM_Y + 4., 0., None), 0., BUD, 0.6);
            }
            if b.y > RIM_Y + 14. {
                let i = (b.x / 80.).floor().clamp(0., 4.) as usize;
                b.dead = true;
                self.add(POTS[i]);
                self.events.push(Event::Pot { i, x: i as f64 * 80. + 40., pts: POTS[i] });
            }
            return;
        }
        if self.pad > 0 && b.y > 628. && b.vy > 0. {
            self.pad -= 1;
            b.vy = -f64::max(430., b.vy * 0.8);
            b.vx += (200. - b.x) * 0.3;
            self.events.push(Event::Pad { x: b.x });
            return;
        }
        let x = self.snail_x();
        if !self.no_snail() {
            for s in [-1., 1.] {
                if collide(b, &Place::new(x + s * (self.pot_half() + 4.), RIM_Y + 2., 0., None), 0., BUD, 0.7) {
                    b.rim = true;
                    self.events.push(Event::Wall { x: b.x, y: b.y, v: 200. });
                }
            }
            if b.y > RIM_Y + 4. && b.y < RIM_Y + 24. && (b.x - x).abs() < self.pot_half() {
                b.dead = true;
                self.drops += 1;
                self.tally.catch += 1;
                self.events.push(Event::Catch { x });
                if b.rim {
                    self.skill("Rim shot", 5000, x, RIM_Y - 60.);
                }
                return;
            }
        }
        if self.net > 0 && b.y > H - 12. && b.vy > 0. && !self.no_snail() {
            self.net -= 1;
            b.vy = -640.;
            b.vx = b.vx * 0.5 + (200. - b.x) * 0.3;
            self.events.push(Event::Net { x: b.x });
        } else if b.y > H + 20. {
            b.dead = true;
            self.events.push(Event::Lost { x: b.x });
        }
    }

    /// The numbers trials count, for the drop now in play.
    pub fn live(&self) -> Tally {
        Tally {
            chain: self.chain,
            shot: self.shot,
            caps: self.cap_hits,
            catch: self.tally.catch,
            hops: self.hops,
            rides: self.rides,
            splits: self.splits,
            banks: self.banks,
            air: self.shot_t.floor() as i64,
            strings: self.strung.len() as i64,
            booms: self.booms,
            boss: self.tally.boss,
        }
    }

    fn end(&mut self) {
        let mut cleared = vec![];
        for (i, p) in self.pegs.iter_mut().enumerate() {
            if p.lit && !p.gone {
                p.gone = true;
                cleared.push(i);
            }
        }
        if self.chain == 0 && self.cracks == 0 && self.mercy {
            self.mercy = false;
            self.drops += 1;
            self.events.push(Event::Mercy);
        }
        let (a, b) = (self.tally, self.live());
        self.tally = Tally {
            chain: a.chain.max(b.chain),
            shot: a.shot.max(b.shot),
            caps: a.caps.max(b.caps),
            catch: a.catch,
            hops: a.hops.max(b.hops),
            rides: a.rides.max(b.rides),
            splits: a.splits.max(b.splits),
            banks: a.banks.max(b.banks),
            air: a.air.max(b.air),
            strings: a.strings.max(b.strings),
            booms: a.booms.max(b.booms),
            boss: a.boss,
        };
        self.drops_left = self.drops;
        self.full = false;
        self.phase = match self.trial {
            Some(q) if q.goal != Goal::Clear => {
                if self.tally.get(q.goal) >= q.n {
                    Phase::Won
                } else if self.finale || self.drops < 1 {
                    Phase::Lost
                } else {
                    Phase::Aim
                }
            }
            _ if self.finale => {
                self.full = self.pegs.iter().all(|p| p.gone);
                self.score += self.drops as i64 * 10000 + if self.full { 50000 } else { 0 };
                Phase::Won
            }
            _ if self.drops > 0 => Phase::Aim,
            _ => Phase::Lost,
        };
        if self.phase == Phase::Aim {
            self.move_bonus();
        }
        self.events.push(Event::End { chain: self.chain, shot: self.shot, cleared });
    }

    /// Aim guide: the real physics, up to the first contact, or a little past it when `after` > 0.
    pub fn trace(&self, a: f64, mut max: f64, after: f64) -> Trace {
        let mut b = Ball { x: ORIGIN.0, y: ORIGIN.1, vx: sin(a) * SPEED, vy: cos(a) * SPEED, ..Ball::default() };
        let live: Vec<(Place, f64, f64, f64)> = self
            .pegs
            .iter()
            .filter(|p| !p.gone)
            .map(|p| (p.p, p.h, thick_peg(p.h), 0.76))
            .chain(self.caps.iter().map(|c| (c.p, 0., c.r, 0.9)))
            .collect();
        let mut out = Trace { pts: vec![], hit: None };
        let (mut since, mut hop, mut len) = (99, 0, 0.);
        for i in 0..400 {
            b.vy += G * DT;
            push(&mut b, &self.streams);
            b.x += b.vx * DT;
            b.y += b.vy * DT;
            len += hypot(b.vx, b.vy) * DT;
            walls(&mut b);
            let ready = hop < 0;
            hop -= 1;
            if ready {
                if let Some(h) = self.holes.iter().find(|h| hypot(h.x - b.x, h.y - b.y) < 13.) {
                    (b.x, b.y) = (self.holes[h.to].x, self.holes[h.to].y);
                    hop = 96;
                }
            }
            if i % 5 == 0 {
                out.pts.push((b.x, b.y));
            }
            if self.prisms.iter().any(|q| hypot(b.x - q.x, b.y - q.y) < 19.) || self.clouds.iter().any(|q| in_cloud(&b, q)) {
                out.pts.push((b.x, b.y));
                out.hit = out.hit.or(Some(out.pts.len() - 1));
                break;
            }
            since += 1;
            if let Some((p, h, thick, bounce)) = live.iter().find(|(p, h, thick, _)| touches(&b, p, *h, *thick).is_some()) {
                if since < 14 {
                    collide(&mut b, p, *h, *thick, 0.76);
                } else {
                    out.pts.push((b.x, b.y));
                    if out.hit.is_some() || after == 0. {
                        out.hit = out.hit.or(Some(out.pts.len() - 1));
                        break;
                    }
                    out.hit = Some(out.pts.len() - 1);
                    collide(&mut b, p, *h, *thick, *bounce);
                    max = len + after;
                    since = 0;
                }
            }
            if len > max || b.y > 640. {
                break;
            }
        }
        out
    }

    pub fn save(&self) -> Saved {
        let flags = |f: fn(&Peg) -> bool| self.pegs.iter().map(|p| if f(p) { '1' } else { '0' }).collect();
        Saved {
            n: self.shots,
            g: self.gardener,
            seed: self.seed,
            t: self.t,
            score: self.score,
            drops: self.drops,
            mercy: self.mercy,
            longest: self.longest,
            tally: self.tally,
            k: self
                .pegs
                .iter()
                .map(|p| match p.kind {
                    PegKind::Sky => 's',
                    PegKind::Coral => 'c',
                    PegKind::Bonus => 'b',
                    PegKind::Power => 'p',
                })
                .collect(),
            x: flags(|p| p.gone),
            f: flags(|p| p.frost),
            gifts: self.gifts,
            net: self.net,
            boss: self.boss.map(|b| [b.u, b.dir]),
        }
    }
    /// Moving things catch up on the next step.
    pub fn load(level: Level, s: &Saved) -> Option<Game> {
        let mut g = Game::gifted(level, s.g, s.seed, s.gifts);
        g.net = s.net;
        if let (Some(b), Some([u, dir])) = (&mut g.boss, s.boss) {
            (b.u, b.dir) = (u, dir);
        }
        if s.k.len() != g.pegs.len() || s.x.len() != s.k.len() || s.f.len() != s.k.len() {
            return None;
        }
        for (i, p) in g.pegs.iter_mut().enumerate() {
            p.kind = match s.k.as_bytes()[i] {
                b'c' => PegKind::Coral,
                b'b' => PegKind::Bonus,
                b'p' => PegKind::Power,
                _ => PegKind::Sky,
            };
            p.gone = s.x.as_bytes()[i] == b'1';
            p.lit = p.gone;
            p.frost = s.f.as_bytes()[i] == b'1';
        }
        g.coral_total = g.pegs.iter().filter(|p| p.kind == PegKind::Coral).count();
        g.shots = s.n;
        g.t = s.t;
        g.score = s.score;
        g.drops = s.drops;
        g.mercy = s.mercy;
        g.longest = s.longest;
        g.tally = s.tally;
        Some(g)
    }
}

/// A garden left half-way.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Saved {
    n: i64,
    g: usize,
    seed: i64,
    t: f64,
    score: i64,
    drops: i32,
    mercy: bool,
    longest: i64,
    tally: Tally,
    k: String,
    x: String,
    f: String,
    #[serde(default)]
    gifts: Gifts,
    #[serde(default)]
    net: i64,
    #[serde(default)]
    boss: Option<[f64; 2]>,
}
