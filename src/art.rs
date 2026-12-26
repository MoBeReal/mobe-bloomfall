//! Names, colours and small facts about the gardens, the gardeners and the drops.
use crate::game::PegKind;
use glam::Vec3;

/// A web colour as the light it stands for.
pub fn hex(c: u32) -> Vec3 {
    let f = |v: u32| { let v = (v & 255) as f32 / 255.; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    Vec3::new(f(c >> 16), f(c >> 8), f(c))
}
pub fn hsl(h: f32, s: f32, l: f32) -> Vec3 {
    let f = |n: f32| { let k = (n + h.rem_euclid(1.) * 12.) % 12.; l - s * l.min(1. - l) * (k - 3.).min(9. - k).clamp(-1., 1.) };
    let to = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    hex(to(f(0.)) << 16 | to(f(8.)) << 8 | to(f(4.)))
}

pub struct Tone { pub tip: u32, pub base: u32, /** petal colours */ pub a: u32, pub b: u32, pub glow: [u32; 3], pub name: &'static str }
pub fn tone(k: PegKind) -> &'static Tone {
    match k {
        PegKind::Sky => &Tone { tip: 0xdcf6ff, base: 0x4aa9f0, a: 0xa9dcf0, b: 0x5fa9d6, glow: [0xa8e0ff, 0x5abcff, 0xeefaff], name: "sky" },
        PegKind::Coral => &Tone { tip: 0xffb27a, base: 0xff3d2e, a: 0xff8a62, b: 0xf2413a, glow: [0xffb070, 0xff6a40, 0xfff0c8], name: "coral" },
        PegKind::Power => &Tone { tip: 0xf0ff9a, base: 0x7ccb1f, a: 0xd9f26a, b: 0x7fc02c, glow: [0xd8ff70, 0x90dd30, 0xf8ffe0], name: "power" },
        PegKind::Bonus => &Tone { tip: 0xffd1ff, base: 0xb44be8, a: 0xf3b6ff, b: 0xb461e0, glow: [0xeca8ff, 0xc060ff, 0xffe9ff], name: "bonus" },
    }
}
pub const GOLD: [u32; 3] = [0xffe07a, 0xffb52a, 0xfff3c4];

pub struct Drop { pub name: &'static str, /** flowers that open it */ pub at: usize, /** or field notes */ pub notes: usize, pub prism: bool, pub col: u32, pub glow: u32, pub edge: u32, pub trail: u32, pub sparks: Option<PegKind> }
const fn drop(name: &'static str, at: usize, notes: usize, prism: bool, col: u32, glow: u32, edge: u32, trail: u32, sparks: Option<PegKind>) -> Drop { Drop { name, at, notes, prism, col, glow, edge, trail, sparks } }
pub static DROPS: [Drop; 9] = [
    drop("Dew", 0, 0, false, 0xe4f8ff, 0x7fd4ff, 0x0a55b8, 0xdff6ff, None),
    drop("Honey", 5, 0, false, 0xffe08a, 0xff9a1c, 0xa04a00, 0xffd36a, None),
    drop("Berry", 12, 0, false, 0xffc0e8, 0xe0309a, 0x7a0a5c, 0xff9ad8, None),
    drop("Mint", 20, 0, false, 0xd8ffe0, 0x2fd08a, 0x0a6a4a, 0xa8ffd0, None),
    drop("Ember", 30, 0, false, 0xfff0c0, 0xff5a1c, 0x8a1200, 0xffb06a, Some(PegKind::Coral)),
    drop("Midnight", 40, 0, false, 0xb8b0ff, 0x4a3ae0, 0x0a0838, 0xb0a8ff, Some(PegKind::Sky)),
    drop("Prism", 50, 0, true, 0xffffff, 0xffffff, 0x6a4ae0, 0xffffff, Some(PegKind::Bonus)),
    drop("Lantern", 0, 6, false, 0xfdffc0, 0xc8e020, 0x4a5a00, 0xf0ff8a, Some(PegKind::Power)),
    drop("Aurora", 0, 12, false, 0xc8fff0, 0x18c8c0, 0x5a1a9a, 0x8affd8, Some(PegKind::Bonus)),
];

/// Garden names with the main colour of each.
pub const WORLDS: [(&str, u32); 11] = [("The glasshouse", 0x2f7f90), ("The lily pond", 0x156890), ("The dusk meadow", 0x6b3164), ("The moon orchard", 0x34377d), ("The mushroom hollow", 0x2d6247), ("The winter garden", 0x3a55a0), ("The tide garden", 0x1b5a94), ("The canyon garden", 0x74446a), ("The cloud terrace", 0x7a6cc0), ("The crystal cave", 0x35206e), ("The blossom court", 0x5a9a94)];

pub struct Gardener { pub name: &'static str, pub power: &'static str, pub text: &'static str, /** the colour of their light */ pub light: u32, pub tint: [u32; 3] }
const fn who(name: &'static str, power: &'static str, text: &'static str, light: u32, tint: [u32; 3]) -> Gardener { Gardener { name, power, text, light, tint } }
pub static GARDENERS: [Gardener; 11] = [
    who("Zuzu", "Twin drop", "splits your drop in two", 0xffd23f, [0xffd23f, 0xff9d1a, 0xffe98a]),
    who("Nim", "Moon pull", "draws the drop towards coral buds", 0xd8b0ff, [0xc89aff, 0x9a68ff, 0xf0dcff]),
    who("Bram", "Stone seed", "ploughs straight through ten buds", 0xffb060, [0xa8876e, 0x6e5a58, 0xd8bfa4]),
    who("Odo", "Lily spring", "bounces the drop back up three times", 0xa8ff70, [0x58e08a, 0x8fe8ff, 0xd8fff0]),
    who("Pim", "Petal pop", "blooms every bud close by", 0xff7aa0, [0xff6a86, 0xffa8c0, 0xff3d52]),
    who("Wren", "Second wind", "carries the drop back to the top", 0x8fd8ff, [0xbfe6ff, 0xffffff, 0xffc88a]),
    who("Coco", "Ripple", "blooms a whole row at once", 0x7ff5ff, [0x38e0f0, 0x9af4ff, 0xe8ffff]),
    who("Fenn", "Big drop", "swells your drop to double size", 0xffd890, [0x4ab4ff, 0xa8dcff, 0xffd06a]),
    who("Tilly", "Rain shower", "rains on seven more buds", 0xa8d8ff, [0xa8d8ff, 0xffffff, 0x78b0ff]),
    who("Kiko", "Echo", "wakes a second bud with each of the next six", 0xc8a0ff, [0xc8a0ff, 0x8af4ff, 0xffb0f0]),
    who("Bao", "Firecrackers", "makes the next three buds you hit go off with a bang", 0xff9a5a, [0xffd84a, 0xff6a3c, 0xfff4c0]),
];
