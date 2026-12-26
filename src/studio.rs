//! The studio that shiny things reflect, and soft noise for painted ground.
use crate::num::Rng;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

fn linear(c: u32) -> Vec3 { let f = |v: u32| { let v = (v & 255) as f32 / 255.; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; Vec3::new(f(c >> 16), f(c >> 8), f(c)) }

/// A round room, dark below and white above, with two bright panels.
fn room(d: Vec3) -> Vec3 {
    let sky = linear(0x5a6a78).lerp(Vec3::ONE, ((50. * d.y + 30.) / 80.).clamp(0., 1.));
    for (at, w, h, k) in [(Vec3::new(-18., 22., 24.), 16., 12., 5.), (Vec3::new(24., 10., 20.), 7., 20., 2.4)] {
        let (far, n) = (at.length(), at.normalize());
        let c = d.dot(n);
        if c <= 0. { continue; }
        let (p, side) = (d * (far / c) - at, Vec3::Y.cross(n).normalize());
        let (x, y) = (p.dot(side).abs() - w / 2., p.dot(n.cross(side)).abs() - h / 2.);
        let soft = |v: f32| (0.5 - v / 2.4).clamp(0., 1.);
        let a = soft(x) * soft(y);
        if a > 0. { return sky.lerp(Vec3::splat(k), a); }
    }
    sky
}

pub const WIDE: usize = 256;
pub const TALL: usize = 128;
/// The studio as the graphics card takes it. Working it out takes a slow phone seconds, so `examples/studio.rs` did that beforehand.
pub fn ready() -> Vec<u8> {
    let mut out = Vec::with_capacity(WIDE * TALL * 7 * 8);
    std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(&include_bytes!("../assets/studio.z")[..]), &mut out).expect("a sound picture");
    out
}
/// Seven pictures of the room, one above the other: sharp, then ever blurrier, and last the plain light from each side.
pub fn studio() -> Vec<f32> {
    const N: usize = 160;
    let mut out = vec![0f32; WIDE * TALL * 7 * 4];
    std::thread::scope(|s| for (row, line) in out.chunks_mut(WIDE * 4 * TALL / 4).enumerate() {
        s.spawn(move || for (i, px) in line.chunks_mut(4).enumerate() {
            let y = row * TALL / 4 + i / WIDE;
            let (level, v, u) = (y / TALL, ((y % TALL) as f32 + 0.5) / TALL as f32 * PI, ((i % WIDE) as f32 + 0.5) / WIDE as f32 * TAU - PI);
            let n = Vec3::new(u.cos() * v.sin(), v.cos(), u.sin() * v.sin());
            let c = if level == 0 { room(n) } else {
                let side = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }.cross(n).normalize();
                let up = n.cross(side);
                let a = (level as f32 / 5.).powi(2);
                let (mut sum, mut weight) = (Vec3::ZERO, 0.);
                for k in 0..N {
                    let (e, turn) = ((k as f32 + 0.5) / N as f32, k as f32 * 2.399_963);
                    let cos = if level == 6 { (1. - e).sqrt() } else { ((1. - e) / (1. + (a * a - 1.) * e)).sqrt() };
                    let sin = (1. - cos * cos).max(0.).sqrt();
                    let h = side * (turn.cos() * sin) + up * (turn.sin() * sin) + n * cos;
                    if level == 6 { sum += room(h); weight += 1.; continue; }
                    let l = h * (2. * cos) - n;
                    let w = l.dot(n);
                    if w > 0. { sum += room(l) * w; weight += w; }
                }
                sum / weight
            };
            px.copy_from_slice(&[c.x, c.y, c.z, 1.]);
        });
    });
    out
}

pub const GRAIN: usize = 384;
/// Soft repeating noise, with smaller copies for things far away.
pub fn noise() -> Vec<Vec<u8>> {
    let (n, k) = (64, GRAIN / 64);
    let mut r = Rng::new(5);
    let v: Vec<f32> = (0..n * n).map(|_| r.next() as f32).collect();
    let at = |x: usize, y: usize| v[(y % n) * n + x % n];
    let ease = |t: f32| t * t * (3. - 2. * t);
    let mut levels = vec![(0..GRAIN * GRAIN).map(|i| {
        let (x, y) = (i % GRAIN, i / GRAIN);
        let (a, b, f, g) = (x / k, y / k, ease((x % k) as f32 / k as f32), ease((y % k) as f32 / k as f32));
        let q = (at(a, b) * (1. - f) + at(a + 1, b) * f) * (1. - g) + (at(a, b + 1) * (1. - f) + at(a + 1, b + 1) * f) * g;
        (q * 255.).round() as u8
    }).collect::<Vec<u8>>()];
    let mut size = GRAIN;
    while size > 6 {
        let (last, half) = (levels.last().unwrap(), size / 2);
        let next = (0..half * half).map(|i| { let (x, y) = (i % half * 2, i / half * 2); ((last[y * size + x] as u32 + last[y * size + x + 1] as u32 + last[(y + 1) * size + x] as u32 + last[(y + 1) * size + x + 1] as u32 + 2) / 4) as u8 }).collect();
        levels.push(next);
        size = half;
    }
    levels
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_packed_studio_is_up_to_date() {
        let (a, b) = (super::ready(), crate::gpu::halves(&super::studio()));
        assert_eq!(a.len(), b.len());
        // neighbouring numbers in this form differ by one, and processors may round differently
        for (x, y) in a.chunks(2).zip(b.chunks(2)) { let n = |q: &[u8]| i16::from_le_bytes([q[0], q[1]]) as i32; assert!((n(x) - n(y)).abs() <= 2, "run: cargo run --release --example studio"); }
    }
}
