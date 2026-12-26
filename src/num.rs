//! Number helpers. The maths functions come from `libm`, so a shot plays out the same on every
//! computer, and the same as in the browser version (see `tests/browser.rs`).

pub use libm::{atan2, cos, pow, sin};
pub use std::f64::consts::PI;

/// Rounds halves up.
pub fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// The length of (x, y), computed the way browsers do it so replays match.
pub fn hypot(x: f64, y: f64) -> f64 {
    let max = x.abs().max(y.abs());
    if max == 0. {
        return 0.;
    }
    let (mut sum, mut comp) = (0., 0.);
    for v in [x.abs(), y.abs()] {
        let n = v / max;
        let part = n * n - comp;
        let next: f64 = sum + part;
        comp = (next - sum) - part;
        sum = next;
    }
    sum.sqrt() * max
}

/// A small seeded random generator (mulberry32).
#[derive(Clone, Debug)]
pub struct Rng(i32);

impl Rng {
    pub fn new(seed: i64) -> Rng {
        Rng(seed as i32)
    }
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let s = self.0 as u32;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.
    }
}
