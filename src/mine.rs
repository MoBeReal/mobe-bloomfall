//! Gardens the player makes. A garden is a short code: "1", the scenery (0-9, a), then six
//! characters per piece: kind, x (two, base 36), y (two, base 36), turn (one, steps of 5 degrees).
//! The browser version uses the same codes.

use crate::game::Game;
use crate::levels::*;
use crate::num::*;

pub const TOP: f64 = 128.;
pub const LOW: f64 = 604.;
const STEP: f64 = PI / 36.;
/// The fewest buds a garden needs before it can be played.
pub const LEAST: usize = 14;
/// How far down a string of buds hangs.
const DROP: f64 = 134.;
const SWAY: f64 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Bud,
    Petal,
    Mushroom,
    Crystal,
    Burrow,
    Tumbler,
    Cloud,
    String,
}
use Tool::*;
impl Tool {
    pub const ALL: [Tool; 8] = [Bud, Petal, Mushroom, Crystal, Burrow, Tumbler, Cloud, String];
    fn code(self) -> char {
        ['b', 'l', 'c', 'p', 'h', 't', 'k', 's'][self as usize]
    }
    fn from(c: char) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| t.code() == c)
    }
    /// The most a garden can hold.
    pub fn most(self) -> usize {
        [110, 60, 6, 3, 4, 4, 2, 4][self as usize]
    }
    fn small(self) -> bool {
        matches!(self, Bud | Petal)
    }
    fn roams(self) -> bool {
        matches!(self, Tumbler | Cloud)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Item {
    pub k: Tool,
    pub x: f64,
    pub y: f64,
    pub a: f64,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Plot {
    pub w: usize,
    pub items: Vec<Item>,
}

fn turn(a: f64) -> i64 {
    (round(a / STEP) as i64).rem_euclid(36)
}
fn digit(n: u32) -> char {
    char::from_digit(n, 36).unwrap()
}

/// How far a tumbler or a cloud goes to each side, kept clear of the walls.
pub fn reach(q: &Item) -> f64 {
    if q.k.roams() {
        f64::min(70., q.x - 30.).min(370. - q.x).max(0.)
    } else {
        0.
    }
}
/// Pieces on the right start the other way, so a mirrored pair moves as one.
fn way(q: &Item) -> Motion {
    slide(reach(q) * if q.x > 200. { -1. } else { 1. }, if q.k == Tumbler { 0.95 } else { 0.8 })
}
fn in_way(q: &Item, e: &Item) -> bool {
    (q.y - e.y).abs() < if q.k == Cloud { 32. } else { 38. } && (q.x - e.x).abs() < reach(q) + 40.
}
/// Whether a spot is within `pad` of where a string swings.
fn swept(s: &Item, x: f64, y: f64, pad: f64) -> bool {
    let down = y - s.y;
    down > -pad && down < DROP + pad && (x - s.x).abs() < SWAY * down.max(0.) + pad
}
fn touches(s: &Item, e: &Item) -> bool {
    match e.k {
        String => (s.x - e.x).abs() < 46. && (s.y - e.y).abs() < DROP + 30.,
        Bud => swept(s, e.x, e.y, 22.),
        Petal => swept(s, e.x, e.y, 27.),
        _ => [-1., -0.5, 0., 0.5, 1.].iter().any(|f| swept(s, e.x + f * reach(e), e.y, 38.)),
    }
}
fn flip(q: &Item) -> Item {
    Item { x: 400. - q.x, a: turn(PI - q.a) as f64 * STEP, ..*q }
}

impl Plot {
    pub fn encode(&self) -> std::string::String {
        let mut s = format!("1{}", digit(self.w as u32));
        for q in &self.items {
            s.push(q.k.code());
            for v in [q.x, q.y] {
                let v = round(v) as u32;
                s.push(digit(v / 36));
                s.push(digit(v % 36));
            }
            s.push(digit(turn(q.a) as u32));
        }
        s
    }
    /// Anything that is not exactly a garden code is refused.
    pub fn decode(s: &str) -> Option<Plot> {
        let s: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect();
        if s.len() > 1200 || s.len() < 2 || (s.len() - 2) % 6 != 0 || s[0] != '1' || !matches!(s[1], '0'..='9' | 'a') {
            return None;
        }
        let two = |a: &[char]| Some((a[0].to_digit(36)? * 36 + a[1].to_digit(36)?) as f64);
        let mut m = Plot { w: s[1].to_digit(36)? as usize, items: vec![] };
        for c in s[2..].chunks(6) {
            let (k, x, y) = (Tool::from(c[0])?, two(&c[1..3])?, two(&c[3..5])?);
            if !(14. ..=386.).contains(&x) || !(TOP..=LOW).contains(&y) || m.count(k) >= k.most() {
                return None;
            }
            m.items.push(Item { k, x, y, a: c[5].to_digit(36)? as f64 * STEP });
        }
        (m.count(Burrow) % 2 == 0).then_some(m)
    }
    pub fn count(&self, k: Tool) -> usize {
        self.items.iter().filter(|q| q.k == k).count()
    }
    pub fn buds(&self) -> usize {
        self.items.iter().map(|q| if q.k == String { 5 } else { q.k.small() as usize }).sum()
    }
    pub fn plant(&self, b: &mut Bed) {
        let mut half: Option<&Item> = None;
        for q in &self.items {
            match q.k {
                Bud => b.dot(q.x, q.y),
                Petal => b.leaf(q.x, q.y, q.a, 12.),
                Mushroom => b.cap(q.x, q.y, 20., None),
                Tumbler => b.cap(q.x, q.y, 18., Some(way(q))),
                Cloud => b.cloud(q.x, q.y, Some(way(q))),
                Crystal => b.prism(q.x, q.y, None),
                String => (0..5).for_each(|i| b.dot_m(q.x, q.y + 26. + (i * 27) as f64, Some(swing(q.x, q.y, 0.95, SWAY)))),
                Burrow => match half.take() {
                    Some(h) => b.burrow(h.x, h.y, q.x, q.y),
                    None => half = Some(q),
                },
            }
        }
    }
    pub fn level(&self, name: &str) -> Level {
        let n = self.buds() as f64;
        Level {
            name: name.into(),
            world: self.w,
            coral: round(n * 0.3).clamp(4., 24.) as usize,
            points: (round(n * 1500. / 5000.) * 5000.).max(20000.) as u32,
            frost: 0.,
            share: 0.,
            daily: None,
            wild: 0,
            trial: None,
            boss: None,
            dare: None,
            duel: false,
            mine: true,
            own: self.encode() != HEART,
            layout: Layout::Mine(self.clone()),
        }
    }
    /// Every bud must survive the game's own overlap check, and the special pieces keep their distance.
    fn fits(&self) -> bool {
        let off = |q: &Item| q.x < 14. || q.x > 386. || q.y < TOP || q.y > LOW || (q.k == String && (q.x < 56. || q.x > 344. || q.y > LOW - DROP));
        if Tool::ALL.iter().any(|&k| self.count(k) > k.most()) || self.items.iter().any(off) {
            return false;
        }
        for (i, s) in self.items.iter().enumerate().filter(|(_, s)| s.k == String) {
            if self.items.iter().enumerate().any(|(j, e)| j != i && !(e.k == String && j < i) && touches(s, e)) {
                return false;
            }
        }
        let big: Vec<&Item> = self.items.iter().filter(|q| !q.k.small() && q.k != String).collect();
        for (i, a) in big.iter().enumerate() {
            for b in &big[..i] {
                if ((a.y - b.y).abs() < 50. && (a.x - b.x).abs() < 56. + reach(a) + reach(b)) || hypot(a.x - b.x, a.y - b.y) < 56. {
                    return false;
                }
            }
            if a.k.roams() && self.items.iter().any(|e| e.k.small() && in_way(a, e)) {
                return false;
            }
        }
        self.sound()
    }
    /// Whether the game would keep every bud.
    pub fn sound(&self) -> bool {
        Game::new(self.level(""), 0, 1).dropped == 0
    }
    /// Adds a piece (and its mirror image). Returns the new garden, or None when it does not fit.
    pub fn add(&self, mut q: Item, mirror: bool) -> Option<Plot> {
        q = Item { x: round(q.x), y: round(q.y), a: turn(q.a) as f64 * STEP, ..q };
        if q.k == String {
            q.x = q.x.clamp(56., 344.);
            q.y = q.y.min(LOW - DROP);
        }
        if mirror && (q.x - 200.).abs() < if q.k == String { 24. } else { 13. } && q.k != Burrow {
            q.x = 200.;
            if q.k == Petal {
                q.a = if (10..27).contains(&turn(q.a)) { PI / 2. } else { 0. };
            }
        }
        let mut set = vec![q];
        if q.k == Burrow || (mirror && q.x != 200.) {
            set.push(flip(&q));
        }
        let mut items = self.items.clone();
        if !q.k.small() {
            // a big piece pushes buds aside
            items.retain(|e| {
                !e.k.small() || set.iter().all(|z| hypot(z.x - e.x, z.y - e.y) > 42. && !(z.k.roams() && in_way(z, e)) && !(z.k == String && touches(z, e)))
            });
        }
        items.extend(set);
        let out = Plot { w: self.w, items };
        out.fits().then_some(out)
    }
    pub fn erase(&self, x: f64, y: f64, mirror: bool) -> Option<Plot> {
        let near = |px: f64, py: f64| {
            let (mut best, mut d) = (None, 22.);
            for (i, q) in self.items.iter().enumerate() {
                let down = if q.k == String { f64::max(0., q.y - py).max(py - q.y - DROP) } else { q.y - py };
                let e = hypot(q.x - px, down) - if q.k.small() { 0. } else { 8. };
                if e < d {
                    d = e;
                    best = Some(i);
                }
            }
            best
        };
        let mut gone: Vec<usize> = near(x, y).into_iter().collect();
        if mirror {
            gone.extend(near(400. - x, y));
        }
        // burrows go in pairs
        let holes: Vec<usize> = (0..self.items.len()).filter(|&i| self.items[i].k == Burrow).collect();
        for i in gone.clone() {
            if let Some(h) = holes.iter().position(|&j| j == i) {
                gone.push(holes[h ^ 1]);
            }
        }
        if gone.is_empty() {
            return None;
        }
        Some(Plot { w: self.w, items: self.items.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, q)| *q).collect() })
    }
}

/// An example to play and change.
pub const HEART: &str = "12b5k7v0b5k730b6f6g0b4p6g0b7a630b3u630b8a660b2u660b956q0b1z6q0b9o7m0b1g7m0b9o8n0b1g8n0b959o0b1z9o0b8aam0b2uam0b7abh0b3ubh0b6fca0b4pca0b5kcy0b5kdg0b6q7g0b4e7g0b7k7u0b3k7u0b7v8o0b398o0b7g9l0b3o9l0b6lae0b4jae0b5kb30b5kbj0p5k960b14eg0ba0eg0b20f00b94f00b2wfg0b88fg0b3sfs0b7cfs0l14g92la0g9yb0u4q0baa4q0b1o460b9g460";
