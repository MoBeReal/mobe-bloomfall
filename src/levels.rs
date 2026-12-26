//! The gardens: 33 levels, 24 trials, the daily garden and the endless run.
//! Coordinates are the play field's: 400 wide, 700 high, y points down.

use crate::num::*;

pub const LEVEL_COUNT: usize = 33;
pub const WORLDS: usize = 11;

/// How a piece moves on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Spin,
    Slide,
    Swing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub kind: Kind,
    pub cx: f64,
    pub cy: f64,
    pub ax: f64,
    pub w: f64,
    pub amp: f64,
}

pub fn spin(cx: f64, cy: f64, w: f64) -> Motion {
    Motion { kind: Kind::Spin, cx, cy, ax: 0., w, amp: 0. }
}
pub fn slide(ax: f64, w: f64) -> Motion {
    Motion { kind: Kind::Slide, cx: 0., cy: 0., ax, w, amp: 0. }
}
/// Hangs from cx,cy and sways.
pub fn swing(cx: f64, cy: f64, w: f64, amp: f64) -> Motion {
    Motion { kind: Kind::Swing, cx, cy, ax: 0., w, amp }
}

/// A bud (h = 0) or a petal (h = half its length) before the game has given it a colour.
#[derive(Clone, Copy, Debug)]
pub struct Seed {
    pub x: f64,
    pub y: f64,
    pub a: f64,
    pub h: f64,
    pub m: Option<Motion>,
}
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub m: Option<Motion>,
}
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub x: f64,
    pub y: f64,
    pub to: usize,
    pub pair: usize,
}
/// A current that pushes the drop.
#[derive(Clone, Copy, Debug)]
pub struct Stream {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub fx: f64,
    pub fy: f64,
}

#[derive(Default, Clone, Debug)]
pub struct Bed {
    pub p: Vec<Seed>,
    pub caps: Vec<Piece>,
    pub holes: Vec<Hole>,
    pub streams: Vec<Stream>,
    pub clouds: Vec<Piece>,
    pub prisms: Vec<Piece>,
}

const NO: Option<Motion> = None;
const T: f64 = PI * 2.;
const P: f64 = PI;

impl Bed {
    /// Splits the drop in three.
    pub fn prism(&mut self, x: f64, y: f64, m: Option<Motion>) {
        self.prisms.push(Piece { x, y, r: 0., m });
    }
    /// Catches the drop and carries it until it is tapped off.
    pub fn cloud(&mut self, x: f64, y: f64, m: Option<Motion>) {
        self.clouds.push(Piece { x, y, r: 0., m });
    }
    pub fn stream(&mut self, x: f64, y: f64, w: f64, h: f64, fx: f64, fy: f64) {
        self.streams.push(Stream { x, y, w, h, fx, fy });
    }
    pub fn burrow(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        let n = self.holes.len();
        self.holes.push(Hole { x: x0, y: y0, to: n + 1, pair: n >> 1 });
        self.holes.push(Hole { x: x1, y: y1, to: n, pair: n >> 1 });
    }
    /// A mushroom, or a tumbleweed when it moves.
    pub fn cap(&mut self, x: f64, y: f64, r: f64, m: Option<Motion>) {
        self.caps.push(Piece { x, y, r, m });
    }
    pub fn dot(&mut self, x: f64, y: f64) {
        self.dot_m(x, y, NO);
    }
    pub fn dot_m(&mut self, x: f64, y: f64, m: Option<Motion>) {
        self.p.push(Seed { x, y, a: 0., h: 0., m });
    }
    pub fn dots(&mut self, list: &[(f64, f64)]) {
        for &(x, y) in list {
            self.dot(x, y);
        }
    }
    pub fn leaf(&mut self, x: f64, y: f64, a: f64, h: f64) {
        self.leaf_m(x, y, a, h, NO);
    }
    pub fn leaf_m(&mut self, x: f64, y: f64, a: f64, h: f64, m: Option<Motion>) {
        self.p.push(Seed { x, y, a, h, m });
    }
    pub fn arc(&mut self, cx: f64, cy: f64, r: f64, a0: f64, a1: f64, n: usize, leaf: f64) {
        self.arc_m(cx, cy, r, a0, a1, n, leaf, NO, r);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn arc_m(&mut self, cx: f64, cy: f64, r: f64, a0: f64, a1: f64, n: usize, leaf: f64, m: Option<Motion>, ry: f64) {
        let full = (a1 - a0).abs() > 6.28;
        for i in 0..n {
            let f = if full {
                i as f64 / n as f64
            } else if n > 1 {
                i as f64 / (n - 1) as f64
            } else {
                0.5
            };
            let a = a0 + (a1 - a0) * f;
            let (x, y) = (cx + cos(a) * r, cy + sin(a) * ry);
            if leaf > 0. {
                self.leaf_m(x, y, atan2(cos(a) * ry, -sin(a) * r), leaf, m);
            } else {
                self.dot_m(x, y, m);
            }
        }
    }
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, n: usize, leaf: f64) {
        self.line_m(x0, y0, x1, y1, n, leaf, NO);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn line_m(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, n: usize, leaf: f64, m: Option<Motion>) {
        let a = atan2(y1 - y0, x1 - x0);
        for i in 0..n {
            let f = if n > 1 { i as f64 / (n - 1) as f64 } else { 0. };
            let (x, y) = (x0 + (x1 - x0) * f, y0 + (y1 - y0) * f);
            if leaf > 0. {
                self.leaf_m(x, y, a, leaf, m);
            } else {
                self.dot_m(x, y, m);
            }
        }
    }
    /// Plants what `f` plants, and its mirror image.
    pub fn both(&mut self, f: impl FnOnce(&mut Bed)) {
        let s = self.p.len();
        f(self);
        for i in s..self.p.len() {
            let q = self.p[i];
            if (q.x - 200.).abs() > 2. || q.m.is_some() {
                self.p.push(Seed { x: 400. - q.x, a: PI - q.a, m: q.m.map(|m| Motion { cx: 400. - m.cx, w: -m.w, ax: -m.ax, ..m }), ..q });
            }
        }
    }
    /// Walks along a line and sets buds (or petals) at even steps.
    fn ink(&mut self, pts: &[(f64, f64)], step: f64, leaf: f64, closed: bool) {
        let mut line = pts.to_vec();
        if closed {
            line.push(pts[0]);
        }
        let total: f64 = line.windows(2).fold(0., |t, w| t + hypot(w[1].0 - w[0].0, w[1].1 - w[0].1));
        let n = round(total / step).max(1.);
        let gap = total / n;
        let mut want = if leaf > 0. { gap / 2. } else { 0. };
        let mut gone = 0.;
        let mut left = if leaf > 0. || closed { n as i32 } else { n as i32 + 1 };
        for w in line.windows(2) {
            if left == 0 {
                break;
            }
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let d = hypot(x1 - x0, y1 - y0);
            while left > 0 && want <= gone + d + 0.01 {
                let f = if d != 0. { (want - gone) / d } else { 0. };
                let (x, y) = (x0 + (x1 - x0) * f, y0 + (y1 - y0) * f);
                if leaf > 0. {
                    self.leaf(x, y, atan2(y1 - y0, x1 - x0), leaf);
                } else {
                    self.dot(x, y);
                }
                want += gap;
                left -= 1;
            }
            gone += d;
        }
    }
}

fn curve(cx: f64, cy: f64, rx: f64, ry: f64, a0: f64, a1: f64, n: usize) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (cx + cos(a) * rx, cy + sin(a) * ry)
        })
        .collect()
}

pub struct Stock {
    pub name: &'static str,
    pub world: usize,
    pub coral: usize,
    pub points: u32,
    pub frost: f64,
    make: fn(&mut Bed),
}

const fn lv(name: &'static str, world: usize, coral: usize, points: u32, frost: f64, make: fn(&mut Bed)) -> Stock {
    Stock { name, world, coral, points, frost, make }
}

pub static LEVELS: [Stock; LEVEL_COUNT] = [
    lv("First sprouts", 0, 8, 80000, 0., |b| {
        for r in 0..7 {
            let n = if r % 2 == 1 { 7 } else { 8 };
            for i in 0..n {
                let x = 200. + (i as f64 - (n - 1) as f64 / 2.) * 46.;
                b.dot(x, 185. + (r * 58) as f64 + sin(x / 50.) * 9.);
            }
        }
    }),
    lv("Garden gate", 0, 7, 85000, 0., |b| {
        b.arc(200., 350., 150., P, T, 15, 12.);
        b.arc(200., 350., 100., P, T, 9, 0.);
        b.arc(200., 350., 52., P, T, 5, 0.);
        b.both(|b| {
            b.line(50., 385., 50., 545., 5, 0.);
            b.line(100., 395., 100., 545., 4, 0.);
            b.dots(&[(60., 170.), (28., 215.), (110., 165.), (152., 430.), (152., 495.)]);
        });
        b.line(70., 590., 330., 590., 7, 0.);
        b.dots(&[(200., 395.), (200., 462.), (200., 530.)]);
    }),
    lv("Trellis", 0, 15, 110000, 0., |b| {
        for r in 0..5 {
            for c in 0..4 {
                let (x, y) = ((65 + c * 90) as f64, (205 + r * 88) as f64);
                b.leaf(x - 22., y, -0.9, 13.);
                b.leaf(x + 22., y, 0.9, 13.);
                if r < 4 {
                    b.dot(x, y + 44.);
                }
                if c < 3 {
                    b.dot(x + 45., y + 44. * (r % 2) as f64 - 18.);
                }
            }
        }
    }),
    lv("Lily rings", 1, 15, 110000, 0., |b| {
        b.arc(200., 255., 66., 0., T, 13, 0.);
        b.arc(200., 255., 30., 0., T, 5, 0.);
        b.both(|b| {
            b.arc(98., 435., 66., 0., T, 13, 0.);
            b.arc(98., 435., 30., 0., T, 5, 0.);
            b.dots(&[(60., 200.), (38., 270.), (75., 315.)]);
        });
        b.line(200., 380., 200., 580., 5, 0.);
        b.both(|b| b.line(50., 580., 150., 580., 3, 0.));
    }),
    lv("Ripples", 1, 17, 110000, 0., |b| {
        for (r, n, l) in [(56., 5, 0.), (110., 9, 13.), (164., 13, 0.)] {
            b.arc(200., 400., r, P + 0.15, T - 0.15, n, l);
        }
        for (r, n, l) in [(62., 5, 0.), (112., 9, 0.), (164., 12, 13.)] {
            b.arc(200., 430., r, 0.35, P - 0.35, n, l);
        }
        b.dot(200., 416.);
        b.both(|b| b.dots(&[(40., 200.), (85., 175.), (30., 260.)]));
    }),
    lv("Water wheel", 1, 17, 100000, 0., |b| {
        let m = Some(spin(200., 370., 0.5));
        b.arc_m(200., 370., 112., 0., T, 16, 0., m, 112.);
        b.arc_m(200., 370., 62., 0., T, 8, 12., m, 62.);
        b.dot(200., 370.);
        b.both(|b| {
            b.arc(200., 370., 168., P * 0.72, P * 1.28, 8, 13.);
            b.line(50., 175., 160., 195., 4, 0.);
            b.line(40., 545., 160., 595., 5, 0.);
            b.dot(32., 215.);
        });
        b.dot(200., 545.);
    }),
    lv("Swallowtail", 2, 12, 85000, 0., |b| {
        b.line(200., 215., 200., 545., 7, 0.);
        b.both(|b| {
            b.arc_m(110., 275., 76., 0., T, 10, 0., NO, 84.);
            b.arc_m(110., 275., 34., 0., T, 5, 0., NO, 40.);
            b.arc_m(122., 470., 58., 0.3, T + 0.3, 8, 11., NO, 72.);
            b.arc(122., 470., 24., 0., T, 4, 0.);
            b.dots(&[(170., 165.), (40., 590.), (36., 400.)]);
        });
    }),
    lv("Windmills", 2, 14, 95000, 0., |b| {
        for (cx, cy, w) in [(105., 285., 0.9), (295., 285., -0.9), (200., 480., 0.7)] {
            let m = Some(spin(cx, cy, w));
            for i in 0..4 {
                for j in 1..=3 {
                    let a = i as f64 * P / 2.;
                    let d = (j * 28 - 6) as f64;
                    b.leaf_m(cx + cos(a) * d, cy + sin(a) * d, a, 9., m);
                }
            }
            b.dot(cx, cy);
        }
        b.both(|b| {
            b.line(30., 400., 90., 470., 4, 0.);
            b.line(30., 480., 95., 585., 5, 0.);
            b.dots(&[(60., 172.), (140., 172.)]);
            b.line(135., 595., 170., 605., 2, 0.);
        });
        b.dots(&[(200., 190.), (200., 345.)]);
    }),
    lv("Hillside steps", 2, 21, 130000, 0., |b| {
        for i in 0..5 {
            let (y, left) = ((200 + i * 88) as f64, i % 2 == 0);
            let (x0, x1) = if left { (26., 270.) } else { (374., 130.) };
            b.line(x0, y, x1, y + 34., 8, 12.);
            b.line(x0 + if left { 22. } else { -22. }, y - 34., x1, y - 4., 6, 0.);
            b.dot(if left { 340. } else { 60. }, y + 18.);
        }
    }),
    lv("Crescent", 3, 15, 85000, 0., |b| {
        b.arc(190., 370., 150., 0.6, T - 0.8, 22, 12.);
        b.arc(222., 366., 104., 0.95, T - 1.1, 13, 0.);
        b.arc(280., 340., 34., 0., T, 6, 0.);
        b.dots(&[(280., 340.), (330., 425.), (345., 480.), (285., 435.), (215., 385.), (205., 330.)]);
        b.both(|b| b.dots(&[(40., 180.), (85., 195.), (30., 550.), (80., 575.)]));
        b.line(140., 595., 260., 595., 4, 0.);
    }),
    lv("Orchard rows", 3, 22, 130000, 0., |b| {
        for r in 0..7 {
            for i in 0..9 {
                let petal = r % 3 == 1;
                if petal && i % 2 == 1 {
                    continue;
                }
                let (x, y) = (200. + (i as f64 - 4.) * 36., (185 + r * 66) as f64);
                if petal {
                    b.leaf_m(x, y, 0., 13., Some(slide(26., if r % 2 == 1 { 1. } else { -1. })));
                } else {
                    b.dot_m(x, y, Some(slide(24., if r % 2 == 1 { 1.1 } else { -0.9 })));
                }
            }
        }
    }),
    lv("The old oak", 3, 20, 110000, 0., |b| {
        b.arc_m(200., 300., 150., P * 0.92, P * 2.08, 11, 12., NO, 128.);
        let m = Some(spin(200., 300., -0.45));
        b.arc_m(200., 300., 88., 0., T, 13, 0., m, 88.);
        b.arc_m(200., 300., 46., 0., T, 7, 9., m, 46.);
        b.dot(200., 300.);
        b.both(|b| {
            b.line(178., 425., 172., 545., 5, 12.);
            b.line(160., 575., 60., 605., 4, 12.);
            b.line(40., 380., 130., 430., 4, 0.);
            b.line(30., 455., 125., 500., 4, 0.);
            b.line(40., 540., 110., 545., 3, 0.);
        });
        b.line(200., 430., 200., 520., 3, 0.);
    }),
    lv("Toadstool ring", 4, 18, 110000, 0., |b| {
        b.cap(200., 365., 25., NO);
        b.arc(200., 365., 72., 0., T, 14, 0.);
        b.arc(200., 365., 124., 0., T, 20, 12.);
        for x in [52., 348.] {
            b.cap(x, 205., 18., NO);
            b.cap(x, 550., 20., NO);
        }
        b.both(|b| {
            b.dots(&[(105., 185.), (150., 205.), (30., 290.), (28., 370.), (30., 450.)]);
            b.line(100., 575., 160., 595., 3, 0.);
        });
        b.dots(&[(200., 180.), (200., 545.)]);
    }),
    lv("Bouncy hollow", 4, 20, 120000, 0., |b| {
        b.cap(110., 590., 23., NO);
        b.cap(290., 590., 23., NO);
        b.cap(200., 250., 20., NO);
        b.arc(200., 330., 165., 0.25, P - 0.25, 17, 12.);
        b.arc(200., 300., 125., 0.2, P - 0.2, 12, 0.);
        b.arc_m(200., 280., 80., 0.15, P - 0.15, 7, 0., Some(spin(200., 280., 0.5)), 80.);
        b.both(|b| {
            b.line(28., 190., 128., 215., 4, 0.);
            b.line(32., 255., 32., 300., 2, 0.);
            b.dots(&[(28., 520.), (48., 600.)]);
        });
        b.line(170., 560., 230., 560., 3, 0.);
        b.dot(200., 180.);
    }),
    lv("The deep wood", 4, 21, 125000, 0., |b| {
        for (x, y, q) in [(110., 300., 19.), (290., 300., 19.), (200., 430., 21.), (60., 500., 18.), (340., 500., 18.)] {
            b.cap(x, y, q, NO);
        }
        b.both(|b| {
            b.line(65., 205., 65., 420., 7, 12.);
            b.line(155., 215., 155., 370., 5, 12.);
            b.line(110., 210., 110., 262., 2, 0.);
            b.line(110., 345., 110., 560., 6, 0.);
            b.dots(&[(28., 230.), (28., 330.), (28., 430.)]);
            b.line(30., 595., 90., 595., 3, 0.);
        });
        b.line_m(200., 200., 200., 385., 5, 0., Some(slide(18., 1.3)));
        b.line_m(160., 500., 240., 500., 3, 12., Some(slide(40., 0.9)));
        b.line_m(150., 560., 250., 560., 4, 0., Some(slide(30., -1.)));
    }),
    lv("First frost", 5, 9, 70000, 0.09, |b| {
        for i in 0..6 {
            let a = i as f64 / 6. * T + P / 6.;
            let (c, s) = (cos(a), sin(a));
            let at = |r: f64, w: f64| (200. + c * r - s * w, 370. + s * r + c * w);
            for r in [38., 122., 158.] {
                let (x, y) = at(r, 0.);
                b.dot(x, y);
            }
            for (r, w, turn, h) in [(68., 0., 0., 12.), (96., 17., 0.7, 11.), (96., -17., -0.7, 11.)] {
                let (x, y) = at(r, w);
                b.leaf(x, y, a + turn, h);
            }
        }
        b.dot(200., 370.);
        b.both(|b| {
            b.line(35., 185., 120., 175., 3, 0.);
            b.dots(&[(32., 255.), (30., 500.)]);
            b.line(40., 575., 130., 600., 4, 0.);
        });
        b.dot(200., 180.);
    }),
    lv("Down the burrow", 5, 9, 75000, 0.14, |b| {
        b.burrow(48., 555., 335., 195.);
        b.burrow(352., 555., 65., 195.);
        b.arc(200., 640., 190., P * 1.22, P * 1.78, 13, 12.);
        b.arc(200., 430., 78., 0., T, 13, 0.);
        b.arc_m(200., 430., 36., 0., T, 6, 0., Some(spin(200., 430., 0.8)), 36.);
        b.both(|b| {
            b.line(30., 270., 150., 300., 5, 12.);
            b.line(45., 330., 45., 490., 5, 0.);
            b.line(88., 345., 88., 470., 4, 0.);
            b.dots(&[(115., 195.), (150., 235.)]);
        });
        b.line(170., 190., 230., 190., 3, 0.);
        b.line(150., 575., 250., 575., 4, 0.);
    }),
    lv("Midwinter", 5, 11, 75000, 0.2, |b| {
        b.burrow(200., 365., 200., 165.);
        let m = Some(spin(200., 365., 0.4));
        b.arc_m(200., 365., 58., 0., T, 9, 13., m, 58.);
        b.arc_m(200., 365., 100., 0., T, 14, 0., m, 100.);
        b.arc(200., 365., 145., 0., T, 22, 12.);
        b.both(|b| {
            b.dots(&[(35., 185.), (80., 200.), (125., 180.), (28., 270.), (28., 455.)]);
            b.line(35., 535., 150., 590., 5, 12.);
            b.line(45., 595., 110., 610., 3, 0.);
        });
        b.dot(200., 560.);
    }),
    lv("Bubble lift", 6, 19, 120000, 0., |b| {
        b.stream(200., 440., 70., 330., 0., -760.);
        b.arc(200., 215., 48., P, T, 5, 12.);
        b.both(|b| {
            b.line(148., 300., 148., 560., 6, 12.);
            for r in 0..5 {
                let y = (230 + r * 72) as f64;
                b.line((30 + r % 2 * 18) as f64, y, 112., y, 3, 0.);
            }
            b.line(40., 590., 150., 610., 4, 12.);
            b.dots(&[(60., 178.), (125., 190.)]);
        });
        for y in [330, 400, 470, 540] {
            b.dot(200. + if y % 140 != 0 { 14. } else { -14. }, y as f64);
        }
    }),
    lv("Crosscurrent", 6, 18, 120000, 0., |b| {
        b.stream(200., 270., 380., 62., 620., 0.);
        b.stream(200., 450., 380., 62., -620., 0.);
        for (y, l) in [(200., 12.), (340., 0.), (385., 12.), (520., 0.)] {
            b.line(35., y, 365., y, 9, l);
        }
        for y in [270., 450.] {
            b.line(70., y, 330., y, 5, 0.);
        }
        b.line_m(60., 575., 340., 575., 7, 0., Some(slide(26., 0.9)));
        b.cap(200., 160., 14., NO);
    }),
    lv("The great shell", 6, 21, 140000, 0., |b| {
        for i in 0..34 {
            let (a, q) = (-P / 2. + i as f64 * 0.42, 168. - i as f64 * 4.1);
            let (x, y) = (200. + cos(a) * q, 380. + sin(a) * q);
            if i % 3 != 0 {
                b.dot(x, y);
            } else {
                b.leaf(x, y, a + P / 2. + 0.08, 9.);
            }
        }
        b.stream(38., 420., 56., 330., 0., -700.);
        b.stream(362., 420., 56., 330., 0., -700.);
        b.dot(200., 380.);
        b.both(|b| {
            b.dots(&[(40., 185.), (85., 200.), (130., 175.), (24., 330.), (24., 480.)]);
            b.line(75., 575., 165., 600., 4, 0.);
        });
        b.dot(200., 590.);
    }),
    lv("Tumbleweed trail", 7, 16, 115000, 0., |b| {
        b.cap(200., 318., 21., Some(slide(125., 0.8)));
        b.cap(200., 492., 21., Some(slide(125., -0.95)));
        b.arc(200., 60., 175., 0.62, P - 0.62, 11, 12.);
        b.arc(200., 90., 175., 0.55, P - 0.55, 10, 0.);
        b.line(40., 375., 360., 375., 9, 0.);
        b.line(60., 408., 340., 408., 8, 12.);
        b.line(40., 440., 360., 440., 9, 0.);
        b.both(|b| {
            b.line(35., 550., 165., 575., 5, 12.);
            b.line(45., 595., 150., 610., 4, 0.);
            b.dots(&[(40., 185.), (30., 235.), (60., 262.)]);
        });
        b.dot(200., 560.);
    }),
    lv("Warm air", 7, 17, 120000, 0., |b| {
        b.stream(105., 430., 62., 330., 0., -740.);
        b.stream(295., 430., 62., 330., 0., -740.);
        b.arc_m(200., 330., 62., 0., T, 11, 0., Some(spin(200., 330., 0.55)), 62.);
        b.arc(200., 330., 30., 0., T, 5, 0.);
        b.arc(200., 330., 0., 0., 1., 1, 0.);
        b.both(|b| {
            b.line(52., 280., 52., 580., 7, 12.);
            b.line(105., 330., 105., 550., 4, 0.);
            b.line(22., 250., 22., 560., 6, 0.);
            b.dots(&[(60., 185.), (110., 205.)]);
            b.arc(105., 262., 30., P, T, 3, 11.);
        });
        b.line(155., 455., 245., 455., 4, 12.);
        b.line(150., 500., 250., 500., 4, 0.);
        b.line(155., 545., 245., 545., 4, 12.);
        b.line(140., 595., 260., 595., 5, 0.);
        b.line(165., 200., 235., 200., 3, 0.);
    }),
    lv("The great canyon", 7, 17, 100000, 0., |b| {
        let m = Some(spin(200., 300., -0.45));
        b.cap(200., 300., 20., NO);
        b.arc_m(200., 300., 52., 0., T, 9, 0., m, 52.);
        for i in 0..6 {
            let a = i as f64 / 6. * T;
            b.leaf_m(200. + cos(a) * 84., 300. + sin(a) * 84., a, 13., m);
        }
        b.cap(200., 545., 19., Some(slide(80., 1.05)));
        b.both(|b| {
            b.line(40., 225., 72., 330., 4, 12.);
            b.line(72., 360., 72., 430., 3, 12.);
            b.line(80., 465., 130., 490., 3, 12.);
            b.line(28., 250., 28., 600., 8, 0.);
            b.line(118., 400., 175., 440., 3, 0.);
            b.line(60., 505., 60., 595., 3, 0.);
            b.dots(&[(60., 180.), (105., 195.), (150., 178.)]);
        });
        b.dot(200., 178.);
        b.line(120., 605., 280., 605., 6, 0.);
    }),
    lv("Cloud ferry", 8, 20, 115000, 0., |b| {
        b.cloud(200., 232., Some(slide(140., 0.75)));
        b.both(|b| b.line(30., 178., 130., 178., 3, 12.));
        for k in 0..4 {
            let (x, d) = ((65 + k * 90) as f64, (k % 2 * 22) as f64);
            b.line(x - 20., 300. + d, x + 20., 300. + d, 2, 0.);
            b.line(x, 335. + d, x, 470. + d, 5, if k % 2 == 1 { 0. } else { 12. });
            b.dot(x - 24., 500. + d);
            b.dot(x + 24., 500. + d);
        }
        b.line(40., 590., 360., 590., 9, 12.);
    }),
    lv("Over the rainbow", 8, 21, 125000, 0., |b| {
        b.arc(200., 420., 165., P + 0.1, T - 0.1, 15, 12.);
        b.arc(200., 420., 135., P + 0.12, T - 0.12, 13, 0.);
        b.arc(200., 420., 72., P + 0.1, T - 0.1, 7, 12.);
        b.cloud(200., 480., Some(slide(135., -0.9)));
        b.cloud(200., 208., Some(slide(95., 0.7)));
        b.both(|b| {
            b.line(30., 535., 160., 555., 5, 12.);
            b.dots(&[(30., 235.), (55., 205.), (30., 300.)]);
            b.line(50., 590., 160., 605., 4, 0.);
        });
        b.line(150., 405., 250., 405., 4, 0.);
        b.dot(200., 575.);
    }),
    lv("Castle in the air", 8, 21, 130000, 0., |b| {
        b.cloud(200., 190., Some(slide(150., 0.8)));
        b.cloud(200., 385., Some(slide(60., -1.1)));
        b.both(|b| {
            b.line(40., 250., 40., 560., 8, 12.);
            b.line(100., 250., 100., 560., 8, 12.);
            b.arc(70., 238., 26., P, T, 3, 0.);
            b.line(70., 290., 70., 540., 5, 0.);
            b.line(24., 600., 150., 600., 5, 0.);
            b.line(140., 270., 140., 330., 2, 0.);
        });
        b.arc(200., 330., 50., P, T, 5, 11.);
        b.line(150., 450., 250., 450., 4, 0.);
        b.line(130., 500., 270., 500., 5, 12.);
        b.line(150., 550., 250., 550., 4, 0.);
        b.arc(200., 290., 0., 0., 1., 1, 0.);
    }),
    lv("Glow-worm hall", 9, 26, 145000, 0., |b| {
        b.prism(200., 262., NO);
        b.both(|b| {
            b.line(36., 180., 128., 215., 4, 12.);
            b.line(36., 250., 36., 420., 6, 0.);
            for k in 0..3 {
                let x = (82 + k * 36) as f64;
                b.line(x, (300 + k * 34) as f64, x, (420 + k * 20) as f64, 4, if k % 2 == 1 { 12. } else { 0. });
            }
            b.line(34., 470., 150., 530., 5, 12.);
            b.line(50., 590., 170., 590., 5, 0.);
        });
        b.dots(&[(200., 350.), (200., 390.)]);
        b.arc(200., 480., 34., 0., T, 7, 0.);
    }),
    lv("Geode", 9, 23, 135000, 0., |b| {
        b.prism(200., 375., NO);
        b.arc(200., 375., 142., -P / 2. + 0.28, P * 1.5 - 0.28, 21, 14.);
        b.arc(200., 375., 104., -P / 2. + 0.5, P * 1.5 - 0.5, 17, 0.);
        b.arc(200., 375., 66., -P / 2. + 0.7, P * 1.5 - 0.7, 9, 11.);
        b.both(|b| {
            b.dots(&[(34., 185.), (76., 172.), (118., 190.), (30., 235.), (28., 540.), (56., 578.)]);
            b.line(90., 600., 172., 600., 4, 0.);
        });
    }),
    lv("The crystal heart", 9, 26, 190000, 0., |b| {
        for (q, n, leaf) in [(10.4, 30, 12.), (7., 20, 0.)] {
            for i in 0..n {
                let at = |u: f64| (200. + q * 16. * pow(sin(u), 3.), 352. - q * (13. * cos(u) - 5. * cos(2. * u) - 2. * cos(3. * u) - cos(4. * u)));
                let u = (i as f64 + 0.5) / n as f64 * T;
                let ((x, y), (x1, y1)) = (at(u), at(u + 0.05));
                if leaf > 0. {
                    b.leaf(x, y, atan2(y1 - y, x1 - x), leaf);
                } else {
                    b.dot(x, y);
                }
            }
        }
        b.prism(200., 352., Some(slide(26., 1.)));
        b.prism(62., 560., NO);
        b.prism(338., 560., NO);
        b.both(|b| {
            b.dots(&[(24., 200.), (24., 440.), (52., 480.), (24., 500.)]);
            b.line(112., 545., 112., 605., 3, 0.);
            b.line(150., 590., 180., 590., 2, 0.);
        });
        b.dots(&[(200., 180.), (200., 550.)]);
    }),
    // The blossom court: strings of buds hang from the trees and swing.
    lv("Lantern strings", 10, 21, 120000, 0., |b| {
        b.both(|b| {
            b.arc(84., 480., 56., P + 0.3, T - 0.3, 5, 12.);
            b.line(30., 560., 150., 590., 5, 0.);
            b.dots(&[(30., 170.), (148., 180.), (30., 430.)]);
        });
        for (x, n) in [(84., 4), (200., 6), (316., 4)] {
            let m = Some(swing(x, 150., 0.9, 0.3));
            for i in 0..n {
                b.dot_m(x, 176. + (i * 27) as f64, m);
            }
            b.arc_m(x, 176. + (n * 27) as f64 + 24., 25., -P / 2. + P / 6., P * 1.5 + P / 6. - T / 6., 6, 0., m, 25.);
        }
        b.arc(200., 520., 44., 0., T, 9, 0.);
        b.dot(200., 520.);
    }),
    lv("The moon gate", 10, 19, 120000, 0., |b| {
        b.arc(200., 372., 156., P * 0.72, P * 2.28, 24, 12.);
        b.arc(200., 372., 112., P * 0.8, P * 2.2, 19, 0.);
        let m = Some(swing(200., 285., 1.1, 0.55));
        for i in 0..4 {
            b.dot_m(200., (305 + i * 27) as f64, m);
        }
        b.both(|b| b.leaf_m(184., 428., -0.9, 11., m));
        b.dot_m(200., 446., m);
        b.both(|b| {
            b.line(28., 180., 28., 300., 4, 0.);
            b.line(66., 170., 128., 190., 3, 12.);
            b.line(28., 540., 122., 540., 4, 12.);
            b.line(40., 580., 150., 596., 5, 0.);
        });
        b.line(170., 540., 230., 540., 3, 0.);
        b.dot(200., 180.);
    }),
    lv("Festival night", 10, 22, 130000, 0., |b| {
        for (x, n) in [(52., 3), (126., 5), (200., 7), (274., 5), (348., 3)] {
            let m = Some(swing(x, 150., 0.95, 0.3));
            for i in 0..n {
                b.dot_m(x, (176 + i * 27) as f64, m);
            }
            b.leaf_m(x, (176 + n * 27) as f64, P / 2., 12., m);
        }
        b.both(|b| {
            b.arc(74., 430., 44., 0., T, 8, 0.);
            b.dot(74., 430.);
            b.line(28., 530., 156., 562., 4, 12.);
            b.line(34., 572., 148., 600., 5, 0.);
        });
        b.arc(200., 500., 40., P, T, 4, 12.);
        b.dots(&[(200., 500.), (200., 590.)]);
    }),
];

/// What a trial counts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    Clear,
    Chain,
    Shot,
    Caps,
    Catch,
    Hops,
    Rides,
    Splits,
    Banks,
    Air,
    Strings,
    Booms,
    Boss,
}

/// Trials reuse a garden with different rules.
#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub name: &'static str,
    pub on: usize,
    pub g: usize,
    pub drops: i32,
    pub goal: Goal,
    pub n: i64,
    pub no_snail: bool,
    pub text: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn tr(name: &'static str, on: usize, g: usize, drops: i32, goal: Goal, n: i64, no_snail: bool, text: &'static str) -> Trial {
    Trial { name, on, g, drops, goal, n, no_snail, text }
}

/// A daily garden with a friend's score to beat. It travels as 14 letters: "c", the day (5, base 36), the score (6)
/// and a check (2). `web/core.js` reads and writes the same.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Dare {
    pub day: i64,
    pub score: i64,
}
impl Dare {
    fn seal(s: &str) -> i64 {
        s.bytes().fold(7, |h, c| (h * 31 + c as i64) % 1296)
    }
    fn base36(mut n: i64, wide: usize) -> String {
        let mut out = vec![b'0'; wide];
        for c in out.iter_mut().rev() {
            *c = b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize];
            n /= 36;
        }
        String::from_utf8(out).unwrap()
    }
    pub fn code(self) -> String {
        let s = format!("c{}{}", Dare::base36(self.day, 5), Dare::base36(self.score, 6));
        let end = Dare::base36(Dare::seal(&s), 2);
        s + &end
    }
    pub fn read(s: &str) -> Option<Dare> {
        let s: String = s.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
        if s.len() != 14 || !s.starts_with('c') || Dare::base36(Dare::seal(&s[..12]), 2) != s[12..] {
            return None;
        }
        let n = |a: usize, b: usize| i64::from_str_radix(&s[a..b], 36).ok();
        let (day, score) = (n(1, 6)?, n(6, 12)?);
        let (m, d) = (day / 100 % 100, day % 100);
        ((20250001..21000000).contains(&day) && (1..13).contains(&m) && (1..32).contains(&d) && (1..100_000_000).contains(&score)).then_some(Dare { day, score })
    }
}

/// One last level for each garden: a gardener in a cage of brambles that has to be knocked open, or Jinx the
/// magpie, who flies about with the garden key and has to be hit.
#[derive(Clone, Copy, Debug)]
pub struct Finale {
    pub name: &'static str,
    /// The level it borrows.
    pub on: usize,
    pub g: usize,
    pub drops: i32,
    /// Hits needed.
    pub n: i64,
    pub x: f64,
    pub y: f64,
    /// How far Jinx flies to either side, and how fast. 0 for a cage.
    pub ax: f64,
    pub ay: f64,
    pub w: f64,
    /// Who sits in the cage.
    pub who: Option<usize>,
    pub done: &'static str,
    pub text: &'static str,
}

#[rustfmt::skip]
pub static FINALES: [Finale; 11] = [
    Finale { name: "Stop, thief!", on: 1, g: 0, drops: 9, n: 3, x: 200., y: 300., ax: 120., ay: 60., w: 0.7, who: None, done: "Got the key!", text: "Hit Jinx the magpie 3 times to win back the garden key" },
    Finale { name: "Free Nim", on: 5, g: 0, drops: 9, n: 4, x: 200., y: 370., ax: 0., ay: 0., w: 0., who: Some(1), done: "Nim is free!", text: "Knock the bramble cage 4 times to break it open" },
    Finale { name: "Magpie over the meadow", on: 8, g: 2, drops: 9, n: 4, x: 200., y: 330., ax: 130., ay: 80., w: 0.8, who: None, done: "Got the key!", text: "Hit Jinx the magpie 4 times to win back the garden key" },
    Finale { name: "Free Odo", on: 11, g: 2, drops: 9, n: 5, x: 200., y: 300., ax: 0., ay: 0., w: 0., who: Some(3), done: "Odo is free!", text: "Knock the bramble cage 5 times to break it open" },
    Finale { name: "Hide and peck", on: 13, g: 4, drops: 9, n: 6, x: 200., y: 340., ax: 130., ay: 90., w: 0.8, who: None, done: "Got the key!", text: "Hit Jinx the magpie 6 times to win back the garden key" },
    Finale { name: "Free Wren", on: 15, g: 4, drops: 9, n: 5, x: 200., y: 370., ax: 0., ay: 0., w: 0., who: Some(5), done: "Wren is free!", text: "Knock the bramble cage 5 times to break it open" },
    Finale { name: "High tide, low bird", on: 19, g: 6, drops: 9, n: 6, x: 200., y: 360., ax: 140., ay: 100., w: 0.85, who: None, done: "Got the key!", text: "Hit Jinx the magpie 6 times to win back the garden key" },
    Finale { name: "Free Fenn", on: 22, g: 6, drops: 9, n: 8, x: 200., y: 330., ax: 0., ay: 0., w: 0., who: Some(7), done: "Fenn is free!", text: "Knock the bramble cage 8 times to break it open" },
    Finale { name: "Head in the clouds", on: 24, g: 8, drops: 9, n: 6, x: 200., y: 360., ax: 140., ay: 100., w: 0.9, who: None, done: "Got the key!", text: "Hit Jinx the magpie 6 times to win back the garden key" },
    Finale { name: "Free Kiko", on: 27, g: 8, drops: 9, n: 8, x: 200., y: 400., ax: 0., ay: 0., w: 0., who: Some(9), done: "Kiko is free!", text: "Knock the bramble cage 8 times to break it open" },
    Finale { name: "Jinx's last trick", on: 31, g: 10, drops: 10, n: 6, x: 200., y: 350., ax: 145., ay: 110., w: 1., who: None, done: "Garden saved!", text: "Hit Jinx the magpie 6 times to win back the garden key" },
];

pub static TRIALS: [Trial; 24] = [
    tr("Chain reaction", 0, 0, 5, Goal::Chain, 12, false, "Bloom 12 buds with one drop"),
    tr("Snail mail", 1, 0, 7, Goal::Catch, 2, false, "Land in the pot twice"),
    tr("Dry spell", 0, 0, 7, Goal::Clear, 0, false, "Clear the garden with 7 drops"),
    tr("Big splash", 5, 1, 5, Goal::Shot, 12000, false, "Score 12,000 with one drop"),
    tr("No safety net", 2, 1, 10, Goal::Clear, 0, true, "Clear it without the snail"),
    tr("Rock garden", 8, 2, 4, Goal::Chain, 22, false, "Bloom 22 buds with one drop"),
    tr("Mushroom pinball", 12, 4, 5, Goal::Caps, 6, false, "Bounce off mushrooms 6 times with one drop"),
    tr("Moonstruck", 9, 1, 9, Goal::Clear, 0, false, "Clear the crescent with 9 drops"),
    tr("Express post", 13, 3, 7, Goal::Catch, 3, false, "Land in the pot 3 times"),
    tr("Frog march", 10, 3, 8, Goal::Clear, 0, false, "Clear the orchard with 8 drops"),
    tr("Cloudburst", 14, 4, 6, Goal::Shot, 18000, false, "Score 18,000 with one drop"),
    tr("Master gardener", 11, 2, 12, Goal::Clear, 0, true, "Clear the old oak without the snail"),
    tr("Rabbit run", 16, 5, 6, Goal::Hops, 2, false, "Go through 2 burrows with one drop"),
    tr("Upstream", 19, 6, 8, Goal::Clear, 0, false, "Clear the crosscurrent with 8 drops"),
    tr("Tumble dry", 21, 7, 5, Goal::Caps, 5, false, "Bounce off tumbleweeds 5 times with one drop"),
    tr("Change here", 25, 8, 3, Goal::Rides, 2, false, "Ride both clouds with one drop"),
    tr("Heavy weather", 26, 8, 5, Goal::Shot, 20000, false, "Score 20,000 with one drop"),
    tr("Grand tour", 23, 7, 13, Goal::Clear, 0, true, "Clear the great canyon without the snail"),
    tr("Light show", 29, 9, 5, Goal::Splits, 2, false, "Split on two crystals in one shot"),
    tr("Echo chamber", 28, 9, 6, Goal::Chain, 26, false, "Bloom 26 buds with one drop"),
    tr("Wall to wall", 5, 3, 5, Goal::Banks, 8, false, "Bounce off the walls 8 times with one drop"),
    tr("Hang time", 4, 1, 5, Goal::Air, 16, false, "Keep one drop in the air for 16 seconds"),
    tr("Pull strings", 32, 6, 5, Goal::Strings, 4, false, "Hit buds on 4 of the 5 strings with one drop"),
    tr("Loud and clear", 30, 10, 5, Goal::Booms, 7, false, "Bloom 7 buds with firecrackers in one shot"),
];

/// Picture days: the whole garden is one drawing.
static PICTURES: [(&str, fn(&mut Bed)); 8] = [
    ("The fish", |b| {
        b.ink(&curve(170., 370., 128., 96., 0.35, T - 0.35, 40), 36., 12., false);
        b.ink(&[(290., 337.), (362., 270.), (342., 370.), (362., 470.), (290., 403.)], 28., 0., false);
        b.dot(95., 340.);
        b.ink(&curve(140., 370., 56., 70., -0.95, 0.95, 40), 27., 0., false);
        b.ink(&curve(200., 370., 44., 60., -0.9, 0.9, 40), 27., 0., false);
        b.ink(&[(120., 255.), (170., 215.), (235., 262.)], 27., 0., false);
        b.ink(&[(130., 484.), (180., 520.), (225., 478.)], 27., 0., false);
        b.dots(&[(50., 200.), (32., 240.), (66., 160.), (320., 180.), (350., 215.), (60., 560.), (120., 590.), (200., 575.), (280., 590.), (340., 560.)]);
    }),
    ("The star", |b| {
        let s: Vec<_> = (0..10)
            .map(|i| {
                let a = i as f64 / 10. * T - P / 2.;
                let q = if i % 2 == 1 { 78. } else { 178. };
                (200. + cos(a) * q, 385. + sin(a) * q)
            })
            .collect();
        b.ink(&s, 36., 12., true);
        b.arc_m(200., 385., 44., 0., T, 9, 0., Some(spin(200., 385., 0.5)), 44.);
        b.dot(200., 385.);
        b.both(|b| b.dots(&[(40., 200.), (80., 240.), (120., 200.), (40., 280.), (30., 470.), (60., 520.), (30., 570.), (110., 585.)]));
        b.line(150., 590., 250., 590., 4, 0.);
    }),
    ("The apple tree", |b| {
        b.ink(&curve(200., 300., 142., 112., P * 0.82, P * 2.18, 40), 36., 12., false);
        b.both(|b| {
            b.ink(&[(70., 366.), (120., 390.), (168., 388.)], 36., 12., false);
            b.ink(&[(172., 408.), (172., 520.), (140., 566.)], 27., 0., false);
            b.dots(&[(110., 290.), (150., 340.), (150., 250.), (36., 180.), (36., 460.), (80., 500.), (36., 560.), (84., 590.)]);
        });
        b.arc(200., 290., 26., 0., T, 6, 0.);
        b.dots(&[(200., 350.), (200., 225.)]);
    }),
    ("The sailing boat", |b| {
        b.ink(&[(52., 478.), (100., 552.), (300., 552.), (348., 478.)], 36., 12., false);
        b.ink(&[(52., 478.), (348., 478.)], 28., 0., false);
        b.ink(&[(200., 455.), (200., 180.)], 28., 0., false);
        b.ink(&[(226., 205.), (322., 440.), (286., 440.)], 36., 12., false);
        b.ink(&[(172., 232.), (92., 440.), (126., 440.)], 36., 12., false);
        b.ink(&[(236., 330.), (262., 400.)], 27., 0., false);
        b.dot(150., 400.);
        for (i, x) in [30., 90., 150., 250., 310., 370.].into_iter().enumerate() {
            b.dot(x, 602. + (i % 2 * 12) as f64);
        }
        b.dots(&[(50., 190.), (84., 170.), (330., 180.), (362., 210.), (40., 330.), (362., 340.)]);
    }),
    ("The snail", |b| {
        let s: Vec<_> = (0..60)
            .map(|i| {
                let (a, q) = (i as f64 / 59. * 4.6 * P + 0.5, 16. + i as f64 * 1.95);
                (226. + cos(a) * q, 345. + sin(a) * q)
            })
            .collect();
        b.ink(&s, 27., 0., false);
        b.ink(&[(356., 520.), (250., 500.), (130., 500.), (72., 470.), (56., 400.), (80., 372.)], 36., 12., false);
        b.ink(&[(72., 350.), (52., 290.)], 27., 0., false);
        b.ink(&[(98., 356.), (104., 296.)], 27., 0., false);
        b.dots(&[(48., 264.), (108., 270.)]);
        b.ink(&[(40., 548.), (360., 548.)], 40., 0., false);
        b.both(|b| b.dots(&[(40., 180.), (90., 200.), (140., 175.)]));
    }),
    ("The umbrella", |b| {
        b.ink(&curve(200., 372., 160., 180., P, T, 40), 36., 12., false);
        for x in [80., 160., 240., 320.] {
            b.ink(&curve(x, 374., 38., 26., P + 0.3, T - 0.3, 40), 26., 0., false);
        }
        let mut handle = vec![(200., 396.), (200., 540.)];
        handle.extend(curve(172., 540., 28., 34., 0., P, 14));
        b.ink(&handle, 26., 0., false);
        b.ink(&[(200., 218.), (200., 340.)], 30., 0., false);
        b.both(|b| {
            b.ink(&curve(200., 372., 80., 170., P, P * 1.42, 40), 30., 0., false);
            b.dots(&[(40., 180.), (80., 210.), (36., 440.), (76., 480.), (36., 520.), (76., 560.), (36., 600.)]);
        });
    }),
    ("The balloon", |b| {
        let mut skin = curve(200., 295., 118., 118., P * 0.82, P * 2.18, 40);
        skin.extend([(226., 470.), (174., 470.)]);
        b.ink(&skin, 36., 12., true);
        b.both(|b| {
            b.ink(&curve(200., 295., 56., 116., P * 0.78, P * 1.5, 40), 29., 0., false);
            b.dots(&[(40., 200.), (32., 300.), (60., 400.), (36., 480.), (90., 470.), (60., 560.), (110., 600.)]);
        });
        b.ink(&[(168., 508.), (176., 556.), (224., 556.), (232., 508.)], 36., 11., true);
        b.ink(&[(200., 200.), (200., 440.)], 34., 0., false);
    }),
    ("The crown", |b| {
        b.ink(&[(66., 500.), (48., 290.), (124., 390.), (200., 240.), (276., 390.), (352., 290.), (334., 500.)], 36., 12., true);
        b.dots(&[(48., 262.), (200., 210.), (352., 262.)]);
        b.ink(&[(90., 462.), (310., 462.)], 27., 0., false);
        b.arc_m(200., 380., 30., 0., T, 7, 0., Some(spin(200., 380., 0.8)), 30.);
        b.dot(200., 380.);
        b.both(|b| b.dots(&[(104., 420.), (40., 180.), (100., 200.), (120., 270.), (36., 550.), (90., 545.), (140., 580.)]));
        b.dot(200., 550.);
    }),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Layout {
    Stock(usize),
    /// Seeded by the date (yyyymmdd). `at` is the garden, when an endless run has already chosen it.
    Daily { seed: i64, at: Option<usize> },
    Wild { seed: i64, n: i64 },
    Mine(crate::mine::Plot),
}

#[derive(Clone, Debug)]
pub struct Level {
    pub name: String,
    pub world: usize,
    pub coral: usize,
    pub points: u32,
    pub frost: f64,
    /// When above 0, the part of the buds that are coral (instead of `coral`).
    pub share: f64,
    pub daily: Option<i64>,
    /// Endless: which garden of the run this is, from 1. 0 elsewhere.
    pub wild: i64,
    pub trial: Option<Trial>,
    pub boss: Option<&'static Finale>,
    pub dare: Option<Dare>,
    /// Two players take turns.
    pub duel: bool,
    pub mine: bool,
    /// Made by the player, and not the example garden.
    pub own: bool,
    pub layout: Layout,
}

impl Level {
    pub fn stock(i: usize) -> Level {
        let l = &LEVELS[i];
        Level { name: l.name.into(), world: l.world, coral: l.coral, points: l.points, frost: l.frost, share: 0., daily: None, wild: 0, trial: None, boss: None, dare: None, duel: false, mine: false, own: false, layout: Layout::Stock(i) }
    }
    pub fn trial(k: usize) -> Level {
        let t = TRIALS[k];
        Level { name: t.name.into(), trial: Some(t), ..Level::stock(t.on) }
    }
    pub fn dare(q: Dare) -> Level {
        Level { dare: Some(q), ..Level::daily(q.day, None) }
    }
    pub fn duel(i: usize) -> Level {
        Level { duel: true, ..Level::stock(i) }
    }
    pub fn finale(k: usize) -> Level {
        let f = &FINALES[k];
        Level { name: f.name.into(), boss: Some(f), trial: Some(tr(f.name, f.on, f.g, f.drops, Goal::Boss, f.n, false, f.text)), ..Level::stock(f.on) }
    }
    pub fn daily(seed: i64, at: Option<usize>) -> Level {
        let (rich, world, art) = daily_plan(seed, at);
        let name = match (art, at) {
            (Some(k), None) => format!("Today: {}", PICTURES[k].0.to_lowercase()),
            _ => "Today's garden".into(),
        };
        let share = match (rich, world == 5, art.is_some()) {
            (false, ..) => 0.,
            (_, true, true) => 0.145,
            (_, true, false) => 0.17,
            _ => 0.215,
        };
        Level { name, world, coral: 18, points: 130000, frost: if rich && world == 5 { 0.12 } else { 0. }, share, daily: Some(seed), wild: 0, trial: None, boss: None, dare: None, duel: false, mine: false, own: false, layout: Layout::Daily { seed, at } }
    }
    /// One stop on an endless run: denser and frostier the further you get.
    pub fn wild(seed: i64, n: i64) -> Level {
        Level {
            name: format!("Endless garden {}", n + 1),
            world: ((seed + n) % 11) as usize,
            coral: (11 + n * 2).min(25) as usize,
            points: 0,
            frost: if n < 3 { 0. } else { (n as f64 * 0.05).min(0.35) },
            share: 0.,
            daily: None,
            wild: n + 1,
            trial: None,
            boss: None,
            dare: None,
            duel: false,
            mine: false,
            own: false,
            layout: Layout::Wild { seed, n },
        }
    }
    pub fn make(&self) -> Bed {
        let mut b = Bed::default();
        match &self.layout {
            Layout::Stock(i) => (LEVELS[*i].make)(&mut b),
            Layout::Daily { seed, at } => daily_bed(&mut b, *seed, *at),
            Layout::Wild { seed, n } => {
                let mut r = Rng::new((*seed as i32 ^ (*n * 131) as i32) as i64);
                let world = ((seed + n) % 11) as usize;
                if *n > 0 && r.next() < 0.6 {
                    let y = 300. + r.next() * 160.;
                    b.cap(34., y, 18., NO);
                    b.cap(366., y, 18., NO);
                }
                if *n > 1 && world != 5 && r.next() < 0.5 {
                    side_burrow(&mut b, r.next() < 0.5);
                }
                daily_bed(&mut b, seed + n * 7919 + 1, Some(world));
                if *n > 0 && b.clouds.is_empty() && r.next() < 0.25 {
                    let ax = 60. + r.next() * 45.;
                    b.cloud(200., 310., Some(slide(ax, if r.next() < 0.5 { 0.8 } else { -0.95 })));
                }
            }
            Layout::Mine(m) => m.plant(&mut b),
        }
        b
    }
}

fn side_burrow(b: &mut Bed, left: bool) {
    if left {
        b.burrow(60., 610., 340., 160.);
    } else {
        b.burrow(340., 610., 60., 160.);
    }
}

/// Days since 1970-01-01 of a yyyymmdd date.
fn day_number(seed: i64) -> i64 {
    let (y, m, d) = (seed / 10000, seed / 100 % 100, seed % 100);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

fn daily_plan(seed: i64, at: Option<usize>) -> (bool, usize, Option<usize>) {
    let rich = seed != 20261224 && seed != 20261225; // two early days keep their first pattern
    let world = at.unwrap_or_else(|| if rich { (Rng::new(seed + 3).next() * 11.) as usize } else { (seed % 4) as usize });
    let art = if !rich {
        None
    } else if at.is_none() {
        // every third day, each picture in turn
        let turn = day_number(seed);
        (turn % 3 == 0).then(|| (turn / 3) as usize % PICTURES.len())
    } else {
        let mut q = Rng::new(seed + 11);
        (q.next() < 0.35).then(|| (q.next() * PICTURES.len() as f64) as usize)
    };
    (rich, world, art)
}

type Motif = fn(&mut Bed, &mut Rng, f64);

static MOTIFS: [Motif; 13] = [
    |b, r, y| {
        let m = (r.next() < 0.5).then(|| spin(200., y, 0.6));
        b.arc_m(200., y, 58., 0., T, 11, 0., m, 58.);
        b.arc_m(200., y, 24., 0., T, 4, 0., m, 24.);
        b.both(|b| b.line(35., y - 40., 105., y + 40., 4, 12.));
    },
    |b, r, y| {
        b.both(|b| {
            b.arc(100., y, 56., 0., T, 10, if r.next() < 0.5 { 12. } else { 0. });
            b.dots(&[(100., y), (185., y - 25.), (185., y + 25.)]);
        })
    },
    |b, _, y| {
        for k in [-1., 0., 1.] {
            for i in 0..8 {
                let i = i as f64;
                b.dot(200. + (i - 3.5) * 45. + if k != 0. { 0. } else { 20. }, y + k * 42. + sin(i * 1.3) * 8.);
            }
        }
    },
    |b, _, y| {
        b.arc_m(200., y + 45., 150., P + 0.1, T - 0.1, 14, 12., NO, 90.);
        b.arc_m(200., y + 45., 90., P + 0.2, T - 0.2, 7, 0., NO, 50.);
    },
    |b, _, y| {
        for k in [-1., 0., 1.] {
            let (leaf, w) = if k != 0. { (0., 1.) } else { (12., -1.2) };
            b.line_m(60., y + k * 45., 340., y + k * 45., 8, leaf, Some(slide(28., w)));
        }
    },
    |b, _, y| {
        b.both(|b| {
            b.line(30., y - 50., 170., y + 30., 6, 12.);
            b.line(40., y + 10., 140., y + 62., 4, 0.);
            b.dots(&[(120., y - 45.), (170., y - 45.)]);
        })
    },
    // a wheel between two daisies
    |b, r, y| {
        let m = Some(spin(200., y, if r.next() < 0.5 { 0.5 } else { -0.5 }));
        for i in 0..6 {
            let a = i as f64 / 6. * T;
            b.leaf_m(200. + cos(a) * 34., y + sin(a) * 34., a, 12., m);
            b.dot_m(200. + cos(a) * 58., y + sin(a) * 58., m);
        }
        b.both(|b| {
            b.arc(70., y, 38., 0., T, 7, 0.);
            b.dot(70., y);
        });
    },
    // a ribbon
    |b, _, y| {
        for i in 0..13 {
            let (x, w) = ((32 + i * 28) as f64, sin(i as f64 * 0.9) * 34.);
            b.dot(x, y + w - 14.);
            b.dot(x, y + w + 20.);
        }
    },
    // hills and hollows
    |b, _, y| {
        for k in 0..4 {
            for i in 0..=k {
                b.dot(200. + (i as f64 - k as f64 / 2.) * 38., y - 54. + (k * 34) as f64);
            }
        }
        b.both(|b| {
            for k in 0..3 {
                for i in 0..=k {
                    b.dot(66. + (i as f64 - k as f64 / 2.) * 36., y + 48. - (k * 34) as f64);
                }
            }
        });
    },
    // two bridges
    |b, _, y| {
        b.both(|b| {
            b.arc(110., y + 10., 62., P, T, 6, 12.);
            b.arc(110., y + 10., 32., P, T, 4, 0.);
            b.line(48., y + 45., 172., y + 45., 5, 0.);
        })
    },
    // a colonnade
    |b, _, y| {
        b.both(|b| {
            b.line(40., y - 52., 40., y + 52., 4, 12.);
            b.line(84., y - 40., 84., y + 40., 3, 0.);
            b.line(126., y - 52., 126., y + 52., 4, 12.);
        });
        b.line(166., y - 34., 234., y - 34., 3, 0.);
        b.line(166., y + 34., 234., y + 34., 3, 0.);
        b.dot(200., y);
    },
    // a flattened spiral
    |b, _, y| {
        for i in 0..22 {
            let (a, q) = (i as f64 * 0.55, 12. + i as f64 * 5.6);
            b.dot(200. + cos(a) * q * 1.35, y + sin(a) * q * 0.5);
        }
    },
    |b, _, y| {
        b.line_m(50., y - 46., 350., y - 46., 8, 0., Some(slide(24., 1.1)));
        b.both(|b| {
            b.line(36., y, 150., y + 44., 5, 12.);
            b.dot(170., y);
        });
        b.dot(200., y + 46.);
    },
];

fn daily_bed(b: &mut Bed, seed: i64, at: Option<usize>) {
    let (rich, world, art) = daily_plan(seed, at);
    let mut r = Rng::new(seed);
    let mut motifs: Vec<Motif> = MOTIFS[..if rich { 13 } else { 6 }].to_vec();
    if rich && r.next() < 0.75 {
        // now and then the garden brings its own trick along
        let up = if r.next() < 0.5 { 310. } else { 460. };
        match world {
            4 => {
                b.cap(34., up, 18., NO);
                b.cap(366., up, 18., NO);
            }
            5 => side_burrow(b, r.next() < 0.5),
            6 => b.stream(200., 400., 56., 300., 0., -700.),
            7 => b.cap(200., up, 17., Some(slide(110., 0.9))),
            9 => b.prism(200., up, NO),
            8 => b.cloud(200., 310., Some(slide(90., 0.85))),
            _ => {}
        }
    }
    if let Some(k) = art {
        return (PICTURES[k].1)(b);
    }
    for y in [235., 385., 535.] {
        let i = (r.next() * motifs.len() as f64) as usize;
        let f = motifs.remove(i);
        f(b, &mut r, y);
    }
    b.both(|b| b.dot(60. + r.next() * 60., 165.));
}
