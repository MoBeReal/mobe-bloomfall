//! The title page with its shelves, and the cards that come up before, during and after a garden.
use crate::art::{DROPS, GARDENERS, WORLDS};
use crate::game::{offer, Game, Gifts, PegKind, Phase, GIFTS};
use crate::carry;
use crate::levels::{Dare, Goal, Level, FINALES, LEVELS, LEVEL_COUNT, TRIALS};
use crate::mine::{Plot, HEART, LEAST};
use crate::notes;
use crate::play::{count, fmt, App, Duel, Key, Screen, Wish};
use crate::save::{day, needs, Id, Record, Resume, Run, SLOTS, SLOT_NAMES};
use crate::stage::{Face, Stage};
use crate::ui::{rect, rgb, rgba, Icon, Ink, Pic, Rect, Side, Ui, Weight, CORAL, CREAM, GOLD, INK, WHITE};
use crate::update::{self, State, HERE, VERSION};
use std::collections::HashMap;
use Weight::*;

const DARK: Ink = rgb(0x2b0a0c);
const BEIGE: Ink = rgb(0xecd9bd);
const DIM: Ink = rgba(0xfff4df, 0.16);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Menu, Close, Start, Intro(Id), Resume, Edit(usize), Share(usize), ToRemove(usize), Remove(usize), NewRun, CarryOn, Plant(usize), Paste, Copy, Sound, Music, Restart, Pause, Gift(usize), Update, Page, /** type a friend's challenge */ Friend, TakeOn, /** start the first turn of two players */ Turns, /** share the score just made */ Send, Result, /** the code that carries progress away, and the card to bring one in */ MoveOut, MoveIn, Unpack }
#[derive(Clone, PartialEq, Debug)]
pub enum Part {
    Title(String), Text(String), /** heavier */ Bold(String), /** the same, with room above */ Lead(String), /** a small piece of advice under a line */ Advice(String),
    Big(String, f32), /** counts up to the score */ Score(f64), Goals([(bool, String); 3]), /** a gardener's face next to some words */ Who(usize, String),
    /** the gardeners to choose from */ Pick, /** what the chosen one does */ Power, /** buttons; the last one on a card is the main one */ Row(Vec<(Act, String)>), Code, Say, Toggles, /** how much of a new version is here */ Bar,
    /** the gifts to choose from: which, how many the player has, and who offers to take over */ Gifts(Vec<usize>, Gifts, Option<usize>), /** the gifts collected so far */ Have(Gifts),
}
/// A card. `main` says whether its last button is the big one.
pub struct Dialog { parts: Vec<Part>, main: bool, crown: Option<Face>, win: bool, age: f64, popped: usize, /** the gardener chosen, and for which garden */ pick: (usize, Option<Id>), pub code: String, say: String, typing: bool, read_only: bool, /** a card about a new version, and which step of it */ news: Option<u8> }
impl Dialog {
    pub fn new(parts: Vec<Part>) -> Dialog { Dialog { parts, main: true, crown: None, win: false, age: 0., popped: 0, pick: (0, None), code: String::new(), say: String::new(), typing: false, read_only: false, news: None } }
    fn crowned(mut self, f: Face) -> Dialog { self.crown = Some(f); self }
}
/// "December 26"
fn date(d: i64) -> String { format!("{} {}", ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"][((d / 100 % 100 - 1).clamp(0, 11)) as usize], d % 100) }
fn row(b: &[(Act, &str)]) -> Part { Part::Row(b.iter().map(|q| (q.0, q.1.to_string())).collect()) }

#[derive(Default)]
pub struct Menu { pub scroll: f32, to: f32, tall: f32, /** window size in page units */ vw: f32, vh: f32, trials_at: f32, mine_at: f32, age: f64, /** covered by the screen's edges, in page units */ pad: [f32; 2], /** height of the main buttons */ foot: f32, /** a finger on the page: where it began, and the page's place then */ grab: Option<[f32; 2]>, sliding: bool, speed: f32, trace: Vec<(f64, f32)>, maps: HashMap<String, Vec<Dot>>, focus: Option<usize>, drag: Option<f32> }
#[derive(Clone, Copy)]
struct Dot { x: f32, y: f32, rx: f32, ry: f32, a: f32, c: Ink }

impl Menu {
    fn top(&self) -> f32 { self.vh.min(820.) }
    fn head(&self) -> f32 { (self.vh * 0.05).clamp(20., 52.) + self.pad[0] }
    fn title(&self) -> f32 { (self.vw * 0.16).clamp(46., 92.) }
    fn hero_box(&self) -> Rect { let y = self.head() + self.title() * 1.16 + 34.6; let low = self.top() - 26. - self.foot.max(48.); let w = self.vw.min(620.); rect(self.vw / 2. - w / 2., y - self.scroll, w, low - y) }
    pub fn hero_low(&self, u: f32) -> f32 { self.hero_box().low() * u }
    /// The foot of the title picture in the window, and its scale. It leaves a little faster than the page, so nobody sees it from below.
    pub fn hero(&self, u: f32) -> [f32; 3] { let b = self.hero_box(); [b.cx() * u, (b.low() - b.h * 0.07 - self.scroll * 0.6) * u,  (b.w / 356.).min(b.h / 262.) * u] }
}

impl Menu {
    /// Moves the page along with a finger, and lets it glide on after a flick.
    fn slide(&mut self, ui: &mut Ui, u: f32, d: f64, most: f32) {
        let i = ui.input.clone();
        let y = i.mouse[1] / u;
        if i.pressed { // a touch on a gliding page only stops it
            self.sliding = self.speed.abs() > 60.; if self.sliding { ui.let_go(); }
            self.grab = Some([y, self.scroll]); self.to = self.scroll; self.speed = 0.; self.trace.clear();
        }
        if let Some([from, at]) = self.grab {
            if i.down || i.released {
                if !self.sliding && (y - from).abs() > 9. { self.sliding = true; self.grab = Some([y, at]); ui.let_go(); }
                else if self.sliding { self.to = (at + from - y).clamp(0., most); self.scroll = self.to; }
                let now = self.age; self.trace.push((now, y)); self.trace.retain(|t| now - t.0 < 0.1);
            }
            if !i.down {
                if let (true, Some(a), Some(b)) = (self.sliding && i.released, self.trace.first(), self.trace.last()) { if b.0 - a.0 > 0.01 { self.speed = ((a.1 - b.1) as f64 / (b.0 - a.0)).clamp(-5000., 5000.) as f32; } }
                self.grab = None; self.sliding = false;
            }
        } else if self.speed != 0. {
            self.to = (self.to + self.speed * d as f32).clamp(0., most); self.scroll = self.to;
            self.speed *= (-d as f32 * 2.4).exp();
            if self.speed.abs() < 12. || self.to <= 0. || self.to >= most { self.speed = 0.; }
        }
    }
}

const ADVICE: [&str; 6] = ["Aim at the lowest coral buds first. The drop clears others on its way down.", "Bounce off a side wall to reach buds tucked behind others.", "Wait for the snail to come your way before you let go.", "Save the green star buds for a crowded spot.", "The score multiplier climbs as coral buds wake, so big shots late on pay best.", "A different gardener can turn a tricky garden around."];

/// A small map of where the buds sit, for the level cards.
fn plan(l: Level) -> Vec<Dot> {
    let g = Game::new(l, 0, 7);
    let ys = || g.pegs.iter().map(|p| p.p.y).chain(g.caps.iter().map(|c| c.p.y)).chain(g.clouds.iter().map(|c| c.y - 8.));
    let (top, low) = (ys().fold(f64::MAX, f64::min), g.pegs.iter().map(|p| p.p.y).fold(0., f64::max));
    let z = (100. / 390.0f64).min(70. / (low - top + 16.));
    let mut out = vec![];
    let mut dot = |x: f64, y: f64, a: f64, rx: f64, ry: f64, c: u32| out.push(Dot { x: (50. + (x - 200.) * z) as f32, y: (39. + (y - (top + low) / 2.) * z) as f32, rx: (rx * z) as f32, ry: (ry * z) as f32, a: a as f32, c: rgb(c) });
    for q in &g.prisms { dot(q.x, q.y, 0., 16., 16., 0xa88cf0); }
    for q in &g.clouds { for (d, k) in [(-14., -1.), (0., 4.), (14., -1.)] { dot(q.x + d, q.y, 0., 11. + k, 11. + k, 0xb8c4f0); } }
    for q in &g.caps { dot(q.p.x, q.p.y, 0., q.r + 1.5, q.r + 1.5, 0xb277e6); }
    for q in &g.holes { dot(q.x, q.y, 0., 18., 18., 0x5a4a80); }
    for p in &g.pegs { let c = match p.kind { PegKind::Coral => 0xf4502f, PegKind::Power => 0x5fae1c, PegKind::Bonus => 0xa24be0, PegKind::Sky => 0x3f93dc }; if p.h > 0. { dot(p.p.x, p.p.y, p.p.a, p.h + 1., 7.5, c); } else { dot(p.p.x, p.p.y, 0., 11., 11., c); } }
    out
}
fn draw_map(ui: &mut Ui, dots: &[Dot], r: Rect, off: bool) {
    ui.fill(r, 10., if off { rgba(0xfff4df, 0.07) } else { rgba(0x2a1c33, 0.07) });
    let k = r.w / 100.;
    for d in dots { ui.oval(r.x + d.x * k, r.y + d.y * k, d.rx * k, d.ry * k, d.a, if off { rgba(0xfff4df, 0.42) } else { d.c }); }
}
fn flower(ui: &mut Ui, on: bool, r: Rect, c: Ink) { if on { ui.icon(Icon::Flower, r, WHITE); } else { ui.icon(Icon::NoFlower, r, c.fade(0.45)); } }
/// Lines of text from `y` down. Returns the height they take.
#[allow(clippy::too_many_arguments)]
fn lines(ui: &mut Ui, s: &str, x: f32, y: f32, wide: f32, size: f32, high: f32, w: Weight, c: Ink) -> f32 { let l = ui.wrap(s, size, w, wide, false); for (i, t) in l.iter().enumerate() { let at = y + i as f32 * high + ui.stand(size, high); ui.text(t, x, at, size, w, c, Side::Left); } l.len() as f32 * high }

impl App {
    // ---------- the title page ----------
    pub(crate) fn open_menu(&mut self) {
        if self.screen == Screen::Game { self.wipe_now(); }
        self.screen = Screen::Menu; self.editing = None; self.paused = true; self.game = None; self.dialog = None; self.hint("", 0.); self.fx.clear(); self.done_shown = false;
        self.sound.hush(false); self.sound.level(0);
        self.world = LEVELS[self.next_level()].world;
        let m = &mut self.menu; m.scroll = 0.; m.to = 0.; m.age = 0.; m.speed = 0.; m.grab = None;
    }
    fn next_level(&self) -> usize { (0..LEVEL_COUNT).find(|i| self.store.open(*i) && self.store.stars(Id::Stock(*i)) & 1 == 0).unwrap_or(0) }
    pub(crate) fn menu_step(&mut self, d: f64) {
        let m = &mut self.menu;
        m.age += d;
        let (size, u) = (self.ui.size, self.u);
        m.vw = size[0] / u; m.vh = size[1] / u; m.pad = self.safe.map(|s| s / u);
        if self.dialog.is_none() { m.to -= self.ui.input.wheel * 90.; }
        let most = (m.tall - m.vh).max(0.);
        if self.touch { if self.dialog.is_none() { m.slide(&mut self.ui, u, d, most); } else { (m.grab, m.speed) = (None, 0.); } }
        m.to = m.to.clamp(0., most);
        m.scroll += (m.to - m.scroll) * (1. - (-d as f32 * if self.calm { 60. } else { 14. }).exp());
        if (m.to - m.scroll).abs() < 0.3 { m.scroll = m.to; }
        m.scroll = m.scroll.min(most);
    }
    fn map(&mut self, key: String, l: impl FnOnce() -> Level) -> Vec<Dot> { self.menu.maps.entry(key).or_insert_with(|| plan(l())).clone() }

    pub(crate) fn draw_menu(&mut self, _stage: &mut Stage) {
        let (vw, vh, y0) = (self.menu.vw, self.menu.vh, -self.menu.scroll);
        let top = self.menu.top();
        let mut act = None;
        let mut goto = None;
        let mut wish = None;
        let side = 16f32.max(vw / 2. - 460.);
        let wide = vw - side * 2.;
        // ---- title, and the main buttons
        { let (age, calm, size) = (self.menu.age, self.calm, self.menu.title());
          let y = y0 + self.menu.head() + size * 0.08 + self.ui.stand(size, size);
          if y > -40. { self.ui.letters("Bloomfall", vw / 2., y, size, 0.2, |i| {
              if calm { return Some((1., 0.)); }
              let t = (age - 0.1 - i as f64 * 0.05) / 0.6;
              if t <= 0. { return None; }
              let u = t.min(1.); let k = 1. + 2.7 * (u - 1.).powi(3) + 1.7 * (u - 1.).powi(2);
              Some(((0.2 + 0.8 * k) as f32, size * ((0.7 * (1. - k)) - 0.0225 * (1. - ((age - i as f64 * 0.22) * std::f64::consts::TAU / 4.5).cos())) as f32))
          }); }
          let (n, all) = (self.store.flowers(), LEVEL_COUNT * 3 + TRIALS.len());
          let s = if n > 0 { format!("{n} of {all} flowers grown") } else { "Drop the dew. Wake every coral bud.".into() };
          let y = y0 + self.menu.head() + size * 1.16 + 8. + self.ui.stand(19., 26.6);
          self.ui.shaded(&s, vw / 2., y, 19., Bold, CREAM, Side::Middle);
        }
        let today = day(0);
        let streak = self.store.streak.filter(|s| s.last >= day(1)).map_or(0, |s| s.n);
        let done = self.store.best(Id::Day(today)).is_some();
        let daily = if streak > 1 { format!("Today, day {}", if done { streak } else { streak + 1 }) } else if done { "Today, done".into() } else { "Today".into() };
        let main = if self.store.resume.is_some() { "Continue" } else { "Play" };
        let names = [main, &daily, "Endless", "Trials", "My gardens"];
        let widths: Vec<f32> = names.iter().enumerate().map(|(i, s)| if i == 0 { (self.ui.width(s, 22., Heavy) + 40.).max(190.) } else { self.ui.width(s, 17., Bold) + 40. }).collect();
        // side by side, or on a narrow screen the big one above two rows of two
        let total = widths.iter().sum::<f32>() + 48.;
        let narrow = total > vw - 32.;
        self.menu.foot = if narrow { 168. } else { 48. };
        let (mut x, half) = (vw / 2. - total / 2., (wide.min(480.) - 12.) / 2.);
        for (i, s) in names.iter().enumerate() {
            let r = if !narrow { rect(x, y0 + top - 74., widths[i], 48.) } else if i == 0 { rect(vw / 2. - half - 6., y0 + top - 194., half * 2. + 12., 48.) } else { rect(vw / 2. + if i % 2 == 1 { -half - 6. } else { 6. }, y0 + top - 134. + ((i - 1) / 2) as f32 * 60., half, 48.) };
            let hit = if i == 0 { self.ui.button(r, s, 22., Heavy, CORAL, DARK, false) } else { self.ui.button(r, s, 17., Bold, CREAM, INK, false) };
            if hit { match i { 0 => act = Some(Act::Resume), 1 => act = Some(Act::Intro(Id::Day(today))), 2 => act = Some(Act::NewRun), 3 => goto = Some(self.menu.trials_at), _ => goto = Some(self.menu.mine_at) } }
            x += widths[i] + 12.;
        }
        self.ui.shaded(VERSION, 12., y0 + top - 9., 13., Medium, CREAM.fade(0.8), Side::Left);
        // ---- the gardens
        let mut y = y0 + top;
        let cw = (wide - 24.) / 3.;
        let map_h = (cw - 16.) * 0.78;
        let card_h = 8. + map_h + 7. + 34. + 7. + 22. + 11.;
        for (n, (name, mid)) in WORLDS.iter().enumerate() {
            let about = self.ui.wrap(&format!("{} {}", GARDENERS[n].name, GARDENERS[n].text), 17., Bold, wide - 78., false);
            let more = (32.8 + about.len() as f32 * 23.8 - 61.).max(0.);
            let card_h = card_h + (0..3).map(|j| self.extra(LEVELS[n * 3 + j].name, "", cw)).fold(0., f32::max);
            // the finale has a card of its own below the three levels
            let (f, ready) = (&FINALES[n], self.store.finale_open(n));
            let told = if ready { f.text.to_string() } else { format!("The finale. Clear {} to open it.", LEVELS[n * 3 + 2].name) };
            let room = wide - 28. - 46. - 30. - 24.;
            let text_h = 18.7 + self.ui.wrap(&told, 14., Medium, room, false).len() as f32 * 17.5;
            let last_h = text_h.max(46.) + 19.;
            let h = 26. + 66. + more + 16. + card_h + 12. + last_h + 30.;
            let r = rect(0., y, vw, h);
            let mid = rgb(*mid);
            self.ui.fill(r, 0., mid); self.ui.view(n, r);
            self.ui.slope(rect(0., y, vw, h * 0.48), 0., mid.fade(0.72), mid.fade(0.19)); self.ui.slope(rect(0., y + h * 0.48, vw, h * 0.52), 0., mid.fade(0.19), mid.fade(0.56));
            self.ui.image(Pic::Face(n, Face::Calm), rect(side, y + 26., 66., 66.), [0., 0., 1., 1.], 0., WHITE, 0.);
            let ty = y + 26. + 5.;
            let (a, b) = (self.ui.stand(28., 30.8), self.ui.stand(17., 23.8));
            self.ui.shaded(name, side + 78., ty + a, 28., Heavy, CREAM, Side::Left);
            for (i, s) in about.iter().enumerate() { self.ui.shaded(s, side + 78., ty + 32.8 + b + i as f32 * 23.8, 17., Bold, CREAM, Side::Left); }
            for j in 0..3 {
                let i = n * 3 + j;
                let (id, open) = (Id::Stock(i), self.store.open(i));
                let r = rect(side + j as f32 * (cw + 12.), y + 108. + more, cw, card_h);
                let dots = self.map(i.to_string(), || Level::stock(i));
                let best = self.store.best(id);
                let note = best.map_or(if open { "Ready".into() } else { "Locked".to_string() }, |b| fmt(b.score as f64));
                if self.card(r, &dots, map_h, LEVELS[i].name, &note, open, Some(best.map_or(0, |b| b.stars))) { act = Some(Act::Intro(id)); }
            }
            let r = rect(side, y + 108. + more + card_h + 12., wide, last_h);
            let (hit, dy) = self.ui.plate(r, 16., if ready { rgb(0xffe3a0) } else { rgba(0x180e38, 0.62) }, ready, !ready);
            let c = if ready { INK } else { CREAM };
            let (pic, dim) = (rect(r.x + 14., r.cy() - 23. + dy, 46., 46.), WHITE.fade(if ready { 1. } else { 0.4 }));
            match f.who { Some(g) => self.ui.image(Pic::Face(g, Face::Calm), pic, [0., 0., 1., 1.], 0., dim, 0.), None => self.ui.icon(Icon::Jinx, pic, dim) }
            let (ty, a) = (r.cy() - text_h / 2. + dy, self.ui.stand(17., 18.7));
            self.ui.text(f.name, r.x + 72., ty + a, 17., Bold, c, Side::Left);
            lines(&mut self.ui, &told, r.x + 72., ty + 18.7, room, 14., 17.5, Medium, c);
            flower(&mut self.ui, self.store.best(Id::Finale(n)).is_some(), rect(r.x + r.w - 44., r.cy() - 15. + dy, 30., 30.), c);
            if hit { act = Some(Act::Intro(Id::Finale(n))); }
            y += h;
        }
        // ---- the player's own
        let made: Vec<Option<Plot>> = (0..SLOTS).map(|s| self.store.plot(s)).collect();
        let first = made.iter().position(|m| m.is_none());
        let words = "Plant your own, then play it. The coral buds hide somewhere new each time.";
        let more = self.more(words, wide);
        let small = card_h - 29. + if made.iter().any(|m| m.is_some()) || first == Some(0) { self.extra("Second patch", "An example to change", cw) } else { 0. };
        let example = first == Some(0) && made.iter().all(|m| m.is_none());
        let mut cards: Vec<(usize, bool)> = made.iter().enumerate().filter(|(i, m)| m.is_some() || Some(*i) == first).map(|(i, m)| (i, m.is_some())).collect();
        if example { cards.push((SLOTS, true)); }
        let rows = cards.len().div_ceil(3) as f32;
        let h = 26. + 30.8 + 4. + 23.8 + 16. + rows * (small + 12.) - 12. + more + if first.is_some() { 64. } else { 0. } + 30.;
        self.menu.mine_at = y - y0;
        self.head(rect(0., y, vw, h), 0x2f6b45, side, "My gardens", words);
        for (k, (slot, full)) in cards.into_iter().enumerate() {
            let r = rect(side + (k % 3) as f32 * (cw + 12.), y + 100.6 + more + (k / 3) as f32 * (small + 12.), cw, small);
            if !full {
                let (hit, dy) = self.ui.plate(r, 16., CREAM, true, false);
                self.ui.text("+", r.cx(), r.cy() + dy, 44., Heavy, INK, Side::Middle);
                self.ui.text("New garden", r.cx(), r.cy() + dy + 26., 17., Bold, INK, Side::Middle); let z = 14f32.min(14. * (cw - 10.) / self.ui.width("Plant it yourself", 14., Medium)); self.ui.text("Plant it yourself", r.cx(), r.cy() + dy + 44., z, Medium, INK, Side::Middle);
                if hit { act = Some(Act::Edit(slot)); }
                continue;
            }
            let heart = slot == SLOTS;
            let plot = if heart { Plot::decode(HEART).unwrap() } else { made[slot].clone().unwrap() };
            let ready = plot.buds() >= LEAST;
            let (name, note) = if heart { ("Heart", "An example to change".into()) } else { (SLOT_NAMES[slot], self.store.best(Id::Mine(slot)).map_or(if ready { "Ready".into() } else { "Not finished".to_string() }, |b| fmt(b.score as f64))) };
            let dots = self.map(plot.encode(), || plot.level(""));
            if self.card(r, &dots, map_h, name, &note, true, None) {
                if heart { self.store.mine[0] = HEART.into(); self.store.keep(); act = Some(Act::Intro(Id::Mine(0))); } else { act = Some(if ready { Act::Intro(Id::Mine(slot)) } else { Act::Edit(slot) }); }
            }
        }
        if let Some(s) = first { if self.pill(side, y + h - 78., "Plant from a code") > 0. { act = Some(Act::Plant(s)); } }
        y += h;
        // ---- drops to choose
        let (flowers, notes_done) = (self.store.flowers(), self.store.notes.count());
        let per = ((wide + 10.) / 102.).floor().max(1.);
        let dw = (wide - (per - 1.) * 10.) / per;
        let h = 26. + 30.8 + 4. + 23.8 + 16. + (DROPS.len() as f32 / per).ceil() * 119. - 10. + 30.;
        let note = match DROPS.iter().find(|q| q.at > flowers) { Some(q) => format!("{} more {} {}.", q.at - flowers, if q.at - flowers == 1 { "flower opens" } else { "flowers open" }, q.name), None if notes_done < 12 => "Field notes open the rest.".into(), None => "You have opened every one.".into() };
        let more = self.more(&note, wide);
        let h = h + more;
        self.head(rect(0., y, vw, h), 0x1d5a6e, side, "Your drop", &note);
        for (i, q) in DROPS.iter().enumerate() {
            let r = rect(side + (i as f32 % per) * (dw + 10.), y + 100.6 + more + (i as f32 / per).floor() * 119., dw, 109.);
            let (open, used) = (self.store.drop_open(i), i == self.store.drop);
            let (hit, dy) = self.ui.plate(r, 16., if used { GOLD } else if open { CREAM } else { rgba(0xfff4df, 0.14) }, open, !open);
            let c = if open { INK } else { CREAM };
            if open { self.ui.glow(r.cx(), r.y + 33. + dy, 34., rgb(q.glow).fade(0.9), rgb(q.glow).fade(0.35)); }
            self.ui.icon_grey(Icon::Drop(i), rect(r.cx() - 21., r.y + 12. + dy, 42., 42.), if open { WHITE } else { WHITE.fade(0.6) }, if open { 0. } else { 0.75 });
            self.ui.text(q.name, r.cx(), r.y + 75. + dy, 17., Bold, c, Side::Middle);
            let s = if open { if used { "In use".into() } else { "Use".into() } } else if q.notes > 0 { format!("{} notes", q.notes) } else { format!("{} flowers", q.at) };
            self.ui.text(&s, r.cx(), r.y + 96. + dy, 14., Medium, c, Side::Middle);
            if hit { self.store.drop = i; self.store.keep(); self.sound.pop(i as i64); }
        }
        y += h;
        // ---- trials
        let per = ((wide + 10.) / 270.).floor().max(1.) as usize;
        let tw = (wide - (per as f32 - 1.) * 10.) / per as f32;
        self.menu.trials_at = y - y0;
        let words: Vec<(bool, String)> = TRIALS.iter().enumerate().map(|(k, t)| { let ok = self.store.trial_open(k); (ok, if ok { t.text.into() } else { format!("Opens at {} flowers", needs(k)) }) }).collect();
        let room = tw - 28. - 46. - 30. - 24.;
        let tall: Vec<f32> = words.chunks(per).map(|r| r.iter().map(|q| 18.7 + self.ui.wrap(&q.1, 14., Medium, room, false).len() as f32 * 17.5).fold(46., f32::max) + 19.).collect();
        let h = 100.6 + tall.iter().map(|t| t + 10.).sum::<f32>() - 10. + 30.;
        let note = format!("Familiar gardens, stranger rules. Flowers open them, and you have {flowers}.");
        let more = self.more(&note, wide);
        let h = h + more;
        self.head(rect(0., y, vw, h), 0x7a3328, side, "Trials", &note);
        let mut ry = y + 100.6 + more;
        for (k, (ok, s)) in words.iter().enumerate() {
            let t = &TRIALS[k];
            let r = rect(side + (k % per) as f32 * (tw + 10.), ry, tw, tall[k / per]);
            let (hit, dy) = self.ui.plate(r, 16., if *ok { CREAM } else { rgba(0xfff4df, 0.14) }, *ok, !*ok);
            let c = if *ok { INK } else { CREAM };
            self.ui.image(Pic::Face(t.g, Face::Calm), rect(r.x + 14., r.cy() - 23. + dy, 46., 46.), [0., 0., 1., 1.], 0., WHITE.fade(if *ok { 1. } else { 0.35 }), 0.);
            let ty = r.cy() - (18.7 + self.ui.wrap(s, 14., Medium, room, false).len() as f32 * 17.5) / 2. + dy;
            let a = self.ui.stand(17., 18.7);
            self.ui.text(t.name, r.x + 72., ty + a, 17., Bold, c, Side::Left);
            lines(&mut self.ui, s, r.x + 72., ty + 18.7, room, 14., 17.5, Medium, c);
            flower(&mut self.ui, self.store.best(Id::Trial(k)).is_some(), rect(r.x + r.w - 44., r.cy() - 15. + dy, 30., 30.), c);
            if hit { act = Some(Act::Intro(Id::Trial(k))); }
            if k % per == per - 1 { ry += tall[k / per] + 10.; }
        }
        y += h;
        // ---- field notes
        let room = tw - 28. - 46.;
        let state: Vec<(bool, i64)> = notes::LIST.iter().map(|q| (self.store.notes.done(q), self.store.notes.have(q))).collect();
        let size = |ui: &Ui, i: usize| { let q = &notes::LIST[i]; 21.25 + ui.wrap(q.text, 17., Medium, room, false).len() as f32 * 21.25 + if q.n > 1 && !state[i].0 { 35.5 } else { 0. } };
        let tall: Vec<f32> = (0..notes::LIST.len()).collect::<Vec<_>>().chunks(per).map(|r| r.iter().map(|i| size(&self.ui, *i)).fold(34., f32::max) + 22.).collect();
        let h = 100.6 + tall.iter().map(|t| t + 10.).sum::<f32>() - 10. + 30.;
        let note = format!("{notes_done} of {} written. Six and twelve notes each open a new drop.", notes::LIST.len());
        let more = self.more(&note, wide);
        let h = h + more;
        self.head(rect(0., y, vw, h), 0x4a3a78, side, "Field notes", &note);
        let mut ry = y + 100.6 + more;
        for (i, q) in notes::LIST.iter().enumerate() {
            let (ok, have) = state[i];
            let r = rect(side + (i % per) as f32 * (tw + 10.), ry, tw, tall[i / per]);
            self.ui.fill(r, 16., if ok { CREAM } else { rgba(0xfff4df, 0.12) });
            let c = if ok { INK } else { CREAM };
            flower(&mut self.ui, ok, rect(r.x + 14., r.cy() - 17., 34., 34.), c);
            let mut ty = r.cy() - size(&self.ui, i) / 2. + 1.;
            let a = self.ui.stand(17., 21.25);
            let x = r.x + 60.;
            let nw = self.ui.text(q.name, x, ty + a, 17., Heavy, c, Side::Left);
            if self.store.fresh.iter().any(|f| f == q.id) { let w = self.ui.width("New", 13., Heavy); self.ui.fill(rect(x + nw + 8., ty + 1., w + 14., 19.), 8., GOLD); self.ui.text("New", x + nw + 15., ty + a - 1., 13., Heavy, INK, Side::Left); }
            ty += 21.25;
            ty += lines(&mut self.ui, q.text, x, ty, room, 17., 21.25, Medium, c);
            if q.n > 1 && !ok {
                self.ui.fill(rect(x, ty + 7., room, 7.), 4., rgba(0x0a0528, 0.4));
                if have > 0 { self.ui.fill(rect(x, ty + 7., (room * have as f32 / q.n as f32).max(7.), 7.), 4., GOLD); }
                self.ui.text(&format!("{} of {}", fmt(have as f64), fmt(q.n as f64)), x, ty + 31., 14., Medium, c, Side::Left);
            }
            if i % per == per - 1 { ry += tall[i / per] + 10.; }
        }
        y += h;
        // ---- settings
        let set = [format!("Sound {}", on(self.store.sfx)), format!("Music {}", on(self.store.music)), format!("Graphics {}", if self.store.bare { "lightest" } else if self.store.light { "light" } else { "full" }), format!("Full screen {}", on(self.store.full)), format!("Coral rings {}", on(self.store.marks)), if self.store.all { "All levels open".into() } else { "Levels open in order".into() },
            match self.update.state() { State::Unknown => "Check for updates".into(), State::Checking => "Checking for updates".into(), State::Silent => "No answer, check again".into(), State::Newest => "Up to date".into(), State::New(r) | State::Fetching(r, _) | State::Fetched(r, _) | State::Failed(r, _) => format!("Update to {}", r.version) }, "Move progress".to_string(), "Quit".to_string()];
        let widths: Vec<f32> = set.iter().map(|s| self.ui.width(s, 17., Bold) + 40.).collect();
        let mut rows: Vec<(f32, Vec<usize>)> = vec![(-12., vec![])];
        for (i, w) in widths.iter().enumerate().filter(|(i, _)| match i { 3 | 8 => !self.touch, 6 => HERE, _ => true }) { if rows.last().unwrap().0 + w + 12. > vw - 32. { rows.push((-12., vec![])); } let l = rows.last_mut().unwrap(); l.0 += w + 12.; l.1.push(i); }
        let h = 26. + rows.len() as f32 * 60. - 12. + 66. + self.menu.pad[1];
        self.ui.fill(rect(0., y, vw, h.max(vh - y)), 0., rgb(0x1b1a47));
        let mut pressed = None;
        for (k, (w, items)) in rows.iter().enumerate() {
            let mut x = vw / 2. - w / 2.;
            for i in items { let fresh = *i == 6 && matches!(self.update.state(), State::New(_)); if self.ui.button(rect(x, y + 26. + k as f32 * 60., widths[*i], 48.), &set[*i], 17., Bold, if fresh { GOLD } else { DIM }, if fresh { INK } else { CREAM }, true) { pressed = Some(*i); } x += widths[*i] + 12.; }
        }
        let a = self.ui.stand(14., 18.);
        self.ui.text(&format!("Bloomfall {VERSION}"), vw / 2., y + 26. + rows.len() as f32 * 60. + 2. + a, 14., Medium, CREAM.fade(0.6), Side::Middle);
        y += h;
        self.menu.tall = y - y0;
        match pressed {
            Some(0) => self.flip(false), Some(1) => self.flip(true),
            Some(2) => { (self.store.light, self.store.bare) = (!self.store.bare, self.store.light && !self.store.bare); self.store.pace = 0; self.store.keep(); self.new_detail = true; }
            Some(3) => wish = Some(Wish::FullScreen), Some(4) => { self.store.marks = !self.store.marks; self.store.keep(); }
            Some(5) => { self.store.all = !self.store.all; self.store.keep(); }
            Some(6) => if matches!(self.update.state(), State::New(_)) { self.tell_news(); } else { self.asked = true; self.update.look(true); },
            Some(7) => act = Some(Act::MoveOut), Some(_) => wish = Some(Wish::Quit), None => {}
        }
        self.wishes.extend(wish);
        // ---- a slim scroll bar, and following the keyboard
        let ratio = vh / self.menu.tall.max(1.);
        if ratio < 1. {
            let (bar, most) = ((vh * ratio).max(48.), self.menu.tall - vh);
            let at = self.menu.scroll / most * (vh - bar);
            let m = self.ui.at.back(self.ui.input.mouse);
            if self.ui.input.pressed && !self.touch && m[0] > vw - 16. && self.dialog.is_none() { self.menu.drag = Some(if (at..at + bar).contains(&m[1]) { m[1] - at } else { bar / 2. }); }
            if !self.ui.input.down { self.menu.drag = None; }
            if let Some(d) = self.menu.drag { self.menu.to = ((m[1] - d) / (vh - bar)).clamp(0., 1.) * most; self.menu.scroll = self.menu.to; }
            let over = !self.touch && m[0] > vw - 16. || self.menu.drag.is_some();
            self.ui.fill(rect(vw - if over { 11. } else { 8. }, at + 3., if over { 8. } else { 5. }, bar - 6.), 4., rgba(0xfff4df, if over { 0.75 } else { 0.4 }));
        }
        if self.ui.focus != self.menu.focus {
            self.menu.focus = self.ui.focus;
            if let Some(r) = self.ui.focus_at.filter(|_| self.dialog.is_none()) { let (u, m) = (self.u, &mut self.menu); let (a, b) = (r.y / u, r.low() / u); if a < 20. || b > vh - 20. { m.to = (m.scroll + a - (vh - (b - a)) / 2.).max(0.); } }
        }
        if let Some(y) = goto { self.menu.to = y; }
        if let Some(a) = act { self.act(a); }
    }
    fn head(&mut self, r: Rect, c: u32, side: f32, title: &str, note: &str) {
        self.ui.fill(rect(r.x, r.y, r.w, r.h + 1.), 0., rgb(c));
        let (a, b) = (self.ui.stand(28., 30.8), self.ui.stand(17., 23.8));
        self.ui.text(title, side, r.y + 26. + a, 28., Heavy, CREAM, Side::Left);
        for (i, s) in self.ui.wrap(note, 17., Medium, r.w - side * 2., false).iter().enumerate() { self.ui.text(s, side, r.y + 60.8 + b + i as f32 * 23.8, 17., Medium, CREAM, Side::Left); }
    }
    /// The room that further lines of a section's note take.
    fn more(&self, note: &str, wide: f32) -> f32 { (self.ui.wrap(note, 17., Medium, wide, false).len() as f32 - 1.) * 23.8 }
    /// A card's name and note, broken into lines that fit, with the size of the name.
    fn words(&self, name: &str, note: &str, cw: f32) -> (f32, Vec<String>, Vec<String>) { let room = cw - 20.; let z = self.ui.fit(name, 17., Bold, room); (z, self.ui.wrap(name, z, Bold, room, false), self.ui.wrap(note, 14., Medium, room, false)) }
    /// How much taller a card has to be for those lines.
    fn extra(&self, name: &str, note: &str, cw: f32) -> f32 { let (_, a, b) = self.words(name, note, cw); (a.len() as f32 - 1.) * 18.7 + (b.len() as f32 - 1.) * 15.4 }
    /// A quiet button. Returns its width when clicked, 0 otherwise.
    fn pill(&mut self, x: f32, y: f32, s: &str) -> f32 { let w = self.ui.width(s, 17., Bold) + 40.; if self.ui.button(rect(x, y, w, 48.), s, 17., Bold, DIM, CREAM, true) { w } else { 0. } }
    #[allow(clippy::too_many_arguments)]
    fn card(&mut self, r: Rect, dots: &[Dot], map_h: f32, name: &str, note: &str, open: bool, stars: Option<u8>) -> bool {
        if r.low() < -20. || r.y > self.menu.vh + 20. { return self.ui.press(r, open).0; }
        let (hit, dy) = self.ui.plate(r, 16., if open { CREAM } else { rgba(0x180e38, 0.62) }, open, !open);
        let c = if open { INK } else { CREAM };
        draw_map(&mut self.ui, dots, rect(r.x + 8., r.y + 8. + dy, r.w - 16., map_h), !open);
        let y = r.y + 15. + map_h + dy;
        let (a, b) = (self.ui.stand(17., 18.7), self.ui.stand(14., 15.4));
        let (z, name, note) = self.words(name, note, r.w);
        for (i, s) in name.iter().enumerate() { self.ui.text(s, r.x + 11., y + a + i as f32 * 18.7, z, Bold, c, Side::Left); }
        for (i, s) in note.iter().enumerate() { self.ui.text(s, r.x + 11., y + name.len() as f32 * 18.7 + b + i as f32 * 15.4, 14., Medium, c, Side::Left); }
        if let Some(s) = stars { for i in 0..3 { flower(&mut self.ui, s >> i & 1 == 1, rect(r.x + 11. + i as f32 * 25., r.low() - 33. + dy, 22., 22.), c); } }
        hit
    }
    fn flip(&mut self, music: bool) { if music { self.store.music = !self.store.music; } else { self.store.sfx = !self.store.sfx; } self.store.keep(); self.sound.on(self.store.sfx, self.store.music); }

    // ---------- cards ----------
    pub(crate) fn open(&mut self, d: Dialog) { self.dialog = Some(d); self.paused = true; self.ui.focus = None; }
    pub(crate) fn intro(&mut self, id: Id) {
        let l = self.store.level(id);
        let mut g = if l.trial.is_some() { l.trial.unwrap().g } else { self.store.pick.get(&String::from(id)).copied().unwrap_or(l.world) };
        if l.trial.is_none() && !self.store.gardener_open(g) { g = 0; }
        let seed = self.seed();
        let mut game = Game::new(l.clone(), g, seed);
        self.shown = 0.;
        let title = Part::Title(l.name.clone());
        let start = row(&[(Act::Menu, "Gardens"), (Act::Start, "Start")]);
        let pick = self.store.gardener_open(1);
        let mut d;
        if l.wild > 0 {
            let r = self.store.run.clone().expect("a run is on");
            game = Game::gifted(l.clone(), r.g, seed, r.gifts);
            game.drops = r.drops;
            d = if r.owed { // left before choosing a gift
                let pick = self.gift_parts(&r);
                Dialog::new(vec![Part::Title("Welcome back".into()), Part::Text(format!("{} cleared. You carry {} drops.", count(r.n, "garden", "gardens"), r.drops)), pick.0, pick.1, row(&[(Act::Menu, "Gardens")])])
            } else { Dialog::new(vec![title, Part::Text(format!("{} coral buds, {} drops", game.coral_total, game.drops)), Part::Big(fmt(r.total as f64), 46.), Part::Have(r.gifts), start]) };
            d.main = !r.owed;
        } else if let Some(t) = l.trial {
            let q = &GARDENERS[t.g];
            d = Dialog::new(vec![title, Part::Big(t.text.into(), 25.), Part::Who(t.g, format!("{} {}. You have {} drops.{}", q.name, q.text, t.drops, if t.no_snail { " The snail has the day off." } else { "" })), start]);
        } else if l.duel {
            let mut p = vec![Part::Title("Two players".into()), Part::Text(format!("Take turns in {}, a drop at a time, and pass the game on. You both get the same buds and {} drops. The higher score wins.", l.name, game.drops))];
            if pick { p.push(Part::Pick); }
            p.extend([Part::Power, row(&[(Act::Menu, "Gardens"), (Act::Turns, "Start")])]);
            d = Dialog::new(p); d.pick = (g, None);
            self.duel = Some(Duel { who: 0, other: Game::new(l.clone(), g, seed) });
        } else if let Some(q) = l.dare {
            let mut p = vec![Part::Title("A friend's challenge".into()), Part::Text(format!("The garden of {}, with {} coral buds. The score to beat:", date(q.day), game.coral_total)), Part::Big(fmt(q.score as f64), 46.)];
            if pick { p.push(Part::Pick); }
            p.extend([Part::Power, start]);
            d = Dialog::new(p); d.pick = (g, None);
        } else if let Id::Mine(s) = id {
            let mut p = vec![title, Part::Text(format!("{} coral buds among {}. They hide somewhere new each time.", game.coral_total, game.pegs.len()))];
            if pick { p.push(Part::Pick); }
            p.extend([Part::Power, row(&[(Act::Edit(s), "Change it"), (Act::Share(s), "Share"), (Act::ToRemove(s), "Remove")]), start]);
            d = Dialog::new(p); d.pick = (g, Some(id));
        } else {
            if id == Id::Stock(0) && self.store.best(id).is_none() && !self.store.tips.contains_key("aim") { self.show(id, game); return self.begin(); } // the very first game starts right away
            let b = self.store.stars(id);
            let help = l.daily.is_none() && self.store.fails.get(&String::from(id)).copied().unwrap_or(0) >= 2;
            if help { game.drops += 2; }
            let mut p = vec![title, Part::Goals([(b & 1 > 0, format!("Bloom all {} coral buds", game.coral_total)), (b & 2 > 0, "Finish with 3 drops to spare".into()), (b & 4 > 0, format!("Score {}", fmt(l.points as f64)))])];
            if help { p.push(Part::Bold("Two extra drops this time. You are close.".into())); }
            if pick { p.push(Part::Pick); }
            p.push(Part::Power);
            if l.daily.is_some() { p.push(row(&[(Act::Friend, "I have a friend's code")])); } else if let Id::Stock(i) = id { p.push(row(&[(Act::Intro(Id::Duel(i)), "Two players")])); }
            p.push(start);
            d = Dialog::new(p); d.pick = (g, Some(id));
        }
        self.show(id, game); self.open(d);
    }
    fn wild_intro(&mut self) {
        let g = if self.store.gardener_open(self.store.wild_g) { self.store.wild_g } else { 0 };
        let on = self.store.run.as_ref().filter(|r| r.s.is_some() || r.n > 0).map(|r| r.n);
        let mut p = vec![Part::Title("Endless".into()), Part::Text("Every garden is new, and each is harder than the last. Drops you save come with you, plus five more, and you pick a gift after each one.".into())];
        if let Some(w) = self.store.wild { p.push(Part::Bold(format!("Best run: {}, {}", count(w.n, "garden", "gardens"), fmt(w.score as f64)))); }
        if self.store.gardener_open(1) { p.push(Part::Pick); }
        p.push(Part::Power);
        match on { Some(n) => p.extend([row(&[(Act::Close, "Back"), (Act::Restart, "New run")]), Part::Row(vec![(Act::CarryOn, format!("Carry on, garden {}", n + 1))])]), None => p.push(row(&[(Act::Close, "Back"), (Act::Restart, "Start")])) }
        let mut d = Dialog::new(p); d.pick = (g, None);
        self.open(d);
    }
    pub(crate) fn pause(&mut self) {
        if self.editing.is_some() || self.dialog.is_some() || self.screen != Screen::Game || matches!(self.g().phase, Phase::Won | Phase::Lost) { return; }
        let wild = self.g().level.wild > 0;
        self.open(Dialog::new(vec![Part::Title("Paused".into()), Part::Toggles, row(&[(Act::Menu, "Gardens"), (Act::Pause, if wild { "New run" } else { "Restart" })]), row(&[(Act::Start, "Keep playing")])]));
    }
    /// The card at the end of a garden.
    pub(crate) fn result(&mut self) {
        let g = self.game.as_ref().unwrap();
        let (won, score, left) = (g.phase == Phase::Won, g.score as f64, g.coral_left() as i64);
        let (full, trial, wild, tally, drops) = (g.full, g.trial, g.level.wild > 0, g.tally, g.drops_left as i64);
        let (points, own) = (g.level.points as f64, g.level.daily.is_some() || g.level.mine);
        if !won { self.sound.chime(false); }
        if g.level.duel {
            if self.waiting() { return self.pass_on(); }
            let Some(d) = &self.duel else { return };
            let (a, b) = if d.who == 1 { (d.other.score, g.score) } else { (g.score, d.other.score) };
            let title = match a.cmp(&b) { std::cmp::Ordering::Equal => "A perfect tie!", std::cmp::Ordering::Greater => "Player 1 wins!", _ => "Player 2 wins!" };
            return self.open(Dialog::new(vec![Part::Title(title.into()), Part::Big(fmt(a.max(b) as f64), 46.), Part::Text(format!("Player 1: {}. Player 2: {}.", fmt(a as f64), fmt(b as f64))), row(&[(Act::Menu, "Gardens"), (Act::Intro(self.id), "Play again")])]).crowned(Face::Glad));
        }
        if let Some(q) = g.level.dare {
            let by = g.score - q.score;
            let text = if by == 0 { "The very same score as your friend.".into() } else { format!("{} {} your friend's {}.", fmt(by.abs() as f64), if by > 0 { "more than" } else { "short of" }, fmt(q.score as f64)) };
            let mut p = vec![Part::Title(match by { 1.. => "You beat them!", 0 => "A perfect tie!", _ => "Not this time" }.into()), Part::Big(fmt(score), 46.), Part::Text(text)];
            if won { p.push(row(&[(Act::Send, "Send your score back")])); }
            p.push(row(&[(Act::Menu, "Gardens"), (Act::Intro(self.id), if by > 0 { "Again" } else { "Try again" })]));
            return self.open(Dialog::new(p).crowned(if by < 0 { Face::Low } else { Face::Glad }));
        }
        if let (Id::Finale(k), Some(f)) = (self.id, g.level.boss) {
            let next = won && k + 1 < FINALES.len();
            let text = match f.who {
                Some(g) if won => format!("{} is back with the others.", GARDENERS[g].name),
                Some(_) => "The brambles have grown back. Aim straight for the cage.".into(),
                None if won && next => "Jinx dropped the key and flew off. This garden is safe.".into(),
                None if won => "Jinx has given everything back, and all eleven gardens are safe.".into(),
                None => "Watch which way Jinx turns, and drop a little ahead.".into(),
            };
            let mut b = vec![(Act::Menu, "Gardens"), (Act::Intro(self.id), if won { "Again" } else { "Try again" })];
            if next { b.push((Act::Intro(Id::Stock(k * 3 + 3)), "Next garden")); }
            let big = if won { Part::Big(fmt(score), 46.) } else { Part::Big(format!("{} of {} hits", tally.boss, f.n), 25.) };
            return self.open(Dialog::new(vec![Part::Title(if won { f.done } else { "Not this time" }.into()), big, Part::Text(text), row(&b)]).crowned(if won { Face::Glad } else { Face::Low }));
        }
        if let Some(t) = trial {
            let Id::Trial(k) = self.id else { return };
            let next = won && k + 1 < TRIALS.len() && self.store.trial_open(k + 1);
            let got = if t.goal == Goal::Clear { format!("{} still asleep", count(left, "coral bud", "coral buds")) } else { format!("{}: {} of {}", if t.goal == Goal::Catch { "Caught" } else { "Best drop" }, fmt(tally.get(t.goal) as f64), fmt(t.n as f64)) };
            let mut p = vec![Part::Title(if won { "Trial passed!" } else { "Not this time" }.into()), Part::Text(t.text.into()), Part::Big(if won && t.goal == Goal::Clear { fmt(score) } else { got }, 25.)];
            if won && !self.repeat { p.push(Part::Text("A new flower for your garden.".into())); }
            if won { p.extend(self.opened()); }
            p.push(if next { row(&[(Act::Menu, "Gardens"), (Act::Intro(self.id), "Again"), (Act::Intro(Id::Trial(k + 1)), "Next trial")]) } else { row(&[(Act::Menu, "Gardens"), (Act::Intro(self.id), if won { "Again" } else { "Try again" })]) });
            return self.open(Dialog::new(p).crowned(if won { Face::Glad } else { Face::Low }));
        }
        if wild {
            let mut r = self.store.run.take().expect("a run is on");
            r.total += g.score;
            let total = Part::Big(fmt(r.total as f64), 46.);
            if won {
                r.n += 1; r.s = None; r.drops = (drops as i32 + 5).min(15); r.owed = true;
                let id = Id::Wild(r.n);
                let text = format!("{} cleared. You carry {} drops.", count(r.n, "garden", "gardens"), r.drops);
                let pick = self.gift_parts(&r);
                self.store.run = Some(r); self.store.resume = Some(Resume { id, s: None }); self.store.keep();
                return self.open(Dialog::new(vec![Part::Title(if full { "Every last bud!" } else { "Onwards!" }.into()), total, Part::Text(text), pick.0, pick.1]).crowned(Face::Glad));
            }
            let old = self.store.wild.unwrap_or_default();
            let best = r.total > old.score;
            self.store.wild = Some(Record { score: old.score.max(r.total), n: old.n.max(r.n) }); self.store.resume = None; self.store.wild_g = r.g; self.store.keep();
            let mut d = Dialog::new(vec![Part::Title(if best && old.score > 0 { "Your best run yet" } else { "The run ends here" }.into()), total, Part::Text(format!("{} cleared", count(r.n, "garden", "gardens"))), Part::Have(r.gifts), row(&[(Act::Menu, "Gardens"), (Act::Restart, "New run")])]).crowned(if best { Face::Glad } else { Face::Low });
            d.pick.0 = r.g;
            return self.open(d);
        }
        if won {
            let last = self.id == Id::Stock(LEVEL_COUNT - 1);
            let mut p = vec![Part::Title(if full { "Every last bud!" } else if last { "The whole garden is awake" } else { "Full bloom!" }.into()), Part::Score(score), Part::Text(format!("{}{} left{}", if self.record { "Your new best. " } else { "" }, count(drops, "drop", "drops"), if full { ", plus 50,000 for a clean sweep" } else { "" }))];
            p.extend(self.opened());
            let s = self.stars;
            p.push(Part::Goals([(s & 1 > 0, "All coral buds bloomed".into()), (s & 2 > 0, "3 drops to spare".into()), (s & 4 > 0, format!("Score {}", fmt(points)))]));
            if g.level.daily.is_some() { p.push(row(&[(Act::Send, "Challenge a friend")])); }
            let mut b = vec![(Act::Menu, "Gardens"), (Act::Intro(self.id), "Again")];
            let next = matches!(self.id, Id::Stock(_)) && !own;
            if let (Id::Stock(i), true) = (self.id, next) { b.push(if i % 3 == 2 { (Act::Intro(Id::Finale(i / 3)), "To the finale") } else { (Act::Intro(Id::Stock(i + 1)), "Next garden") }); }
            p.push(row(&b));
            let mut d = Dialog::new(p).crowned(Face::Glad); d.win = true; d.main = next;
            self.open(d);
        } else {
            self.store.advice = (self.store.advice + 1) % ADVICE.len();
            let tip = ADVICE[self.store.advice];
            self.open(Dialog::new(vec![Part::Title(if left <= 3 { "So close!" } else { "Out of drops" }.into()), Part::Text(format!("{} still asleep", count(left, "coral bud", "coral buds"))), Part::Big(fmt(score), 46.), Part::Advice(tip.into()), row(&[(Act::Menu, "Gardens"), (Act::Intro(self.id), "Try again")])]).crowned(Face::Low));
        }
    }
    /// The gifts on offer after the garden just cleared.
    fn offer(&self, r: &Run) -> (Vec<usize>, Option<usize>) { let ready: Vec<usize> = (0..GARDENERS.len()).filter(|g| self.store.gardener_open(*g)).collect(); offer(r.seed, r.n, &r.gifts, r.g, &ready) }
    fn gift_parts(&self, r: &Run) -> (Part, Part) { let (ids, guest) = self.offer(r); (Part::Lead("Pick a gift for the road".into()), Part::Gifts(ids, r.gifts, guest)) }
    fn take(&mut self, k: usize) {
        let Some(mut r) = self.store.run.clone().filter(|r| r.owed) else { return };
        let (ids, guest) = self.offer(&r);
        if !ids.contains(&k) { return; }
        r.owed = false;
        match k { Gifts::DROPS => r.drops += 3, Gifts::GUEST => r.g = guest.unwrap_or(r.g), _ => r.gifts.0[k] += 1 }
        let id = Id::Wild(r.n);
        self.store.run = Some(r); self.store.keep(); self.sound.pop(5); self.intro(id);
    }
    /// Anything the new flowers unlocked.
    fn opened(&self) -> Option<Part> {
        let (b, n) = (self.flowers_before, self.store.flowers());
        let mut a: Vec<String> = DROPS.iter().filter(|q| q.at > b && q.at <= n).map(|q| format!("the {} drop", q.name)).collect();
        a.extend(TRIALS.iter().enumerate().filter(|(k, _)| needs(*k) > b && needs(*k) <= n).map(|(_, t)| format!("the {} trial", t.name)));
        let last = a.pop()?;
        Some(Part::Bold(format!("You opened {}.", if a.is_empty() { last } else { format!("{} and {last}", a.join(", ")) })))
    }
    fn code(&mut self, slot: usize, blank: bool) {
        let say = if blank { "Paste the code of a garden someone made." } else { "Send this code to a friend. They can paste it under My gardens." };
        let b = if blank { row(&[(Act::Close, "Back"), (Act::Paste, "Paste"), (Act::Plant(slot), "Plant it")]) } else { row(&[(Act::Intro(Id::Mine(slot)), "Back"), (Act::Copy, "Copy")]) };
        let mut d = Dialog::new(vec![Part::Title(if blank { "Plant from a code" } else { "Share this garden" }.into()), Part::Text(say.into()), Part::Code, Part::Say, b]);
        d.typing = blank; d.read_only = !blank;
        if !blank { d.code = self.store.mine[slot].clone(); }
        self.open(d);
    }
    /// A code to send, or a line to paste one into: the daily garden with a score to beat.
    fn dare(&mut self, send: bool) {
        let (title, say, b, code) = if send {
            let g = self.g(); let q = Dare { day: g.level.daily.unwrap_or(0), score: g.score };
            ("Challenge a friend", format!("Send this code to a friend. They play the garden of {} and try to beat your {}. They can enter it under Today.", date(q.day), fmt(q.score as f64)), row(&[(Act::Result, "Back"), (Act::Copy, "Copy")]), q.code())
        } else { ("A friend's challenge", "Paste the code a friend sent you to play the same garden and beat their score.".into(), row(&[(Act::Intro(Id::Day(day(0))), "Back"), (Act::Paste, "Paste"), (Act::TakeOn, "Take it on")]), String::new()) };
        let mut d = Dialog::new(vec![Part::Title(title.into()), Part::Text(say), Part::Code, Part::Say, b]);
        d.typing = !send; d.read_only = send; d.code = code;
        self.open(d);
    }
    /// One code carries the flowers, scores and field notes to another phone, PC or browser.
    fn carry(&mut self, out: bool) {
        let (title, say) = if out { ("Move your progress", "This code holds your flowers, scores and field notes. Enter it in Bloomfall on another phone, PC or browser.") } else { ("Bring your progress here", "Paste the code from your other device. What you have here stays, and the better score always counts.") };
        let mut p = vec![Part::Title(title.into()), Part::Text(say.into()), Part::Code, Part::Say];
        if out { p.extend([row(&[(Act::MoveIn, "I have a code")]), row(&[(Act::Close, "Back"), (Act::Copy, "Copy")])]); } else { p.push(row(&[(Act::Close, "Back"), (Act::Paste, "Paste"), (Act::Unpack, "Bring it in")])); }
        let mut d = Dialog::new(p);
        d.typing = !out; d.read_only = out; if out { d.code = carry::pack(&self.store); }
        self.open(d);
    }
    /// Escape: the harmless way out of a card.
    pub(crate) fn escape(&mut self) {
        let d = self.dialog.as_ref().unwrap();
        let acts = |p: &Part| if let Part::Row(b) = p { b.iter().map(|q| q.0).collect() } else { vec![] };
        let all: Vec<Act> = d.parts.iter().flat_map(acts).collect();
        let a = if all.contains(&Act::Close) { Act::Close } else if all.contains(&Act::Result) { Act::Result } else if all.contains(&Act::Pause) { Act::Start } else if d.read_only || matches!(all.first(), Some(Act::Remove(_))) { *all.iter().find(|a| matches!(a, Act::Intro(_))).unwrap_or(&Act::Menu) } else { Act::Menu };
        self.act(a);
    }
    pub(crate) fn act(&mut self, a: Act) {
        match a {
            Act::Menu => self.open_menu(),
            Act::Close => { if self.dialog.as_ref().is_some_and(|d| d.news.is_some()) { self.update.stop(); } self.dialog = None; }
            Act::Update => if let Some(to) = update::place() { self.update.fetch(to); },
            Act::Page => self.wishes.push(Wish::Page(update::PAGE)),
            Act::Start => self.begin(),
            Act::Intro(id) => self.intro(id),
            Act::Resume => { if let Some(r) = self.store.resume.clone() { if self.resume(r) { return; } } let n = self.next_level(); self.intro(Id::Stock(n)); }
            Act::Edit(s) => self.edit(s),
            Act::Share(s) => self.code(s, false),
            Act::ToRemove(s) => self.open(Dialog::new(vec![Part::Title("Remove this garden?".into()), Part::Text("It cannot be brought back unless you kept its code.".into()), row(&[(Act::Remove(s), "Remove"), (Act::Intro(Id::Mine(s)), "Keep it")])])),
            Act::Remove(s) => { self.store.mine[s].clear(); self.forget(Id::Mine(s)); self.store.keep(); self.open_menu(); let at = self.menu.mine_at; self.menu.to = at; self.menu.scroll = at; }
            Act::NewRun => self.wild_intro(),
            Act::Restart => { let (seed, g) = (self.seed(), self.dialog.as_ref().map_or(0, |d| d.pick.0)); self.store.run = Some(Run { seed, n: 0, total: 0, drops: 10, g, s: None, gifts: Gifts::default(), owed: false }); self.store.resume = None; self.store.keep(); self.intro(Id::Wild(0)); }
            Act::CarryOn => { let Some(r) = self.store.run.clone() else { return }; let id = Id::Wild(r.n); if r.s.is_none() || !self.resume(Resume { id, s: r.s }) { self.intro(id); } }
            Act::Pause => { self.store.resume = None; self.store.keep(); if self.g().level.wild > 0 { self.open_menu(); self.wild_intro(); } else { self.intro(self.id); } }
            Act::Gift(k) => self.take(k),
            Act::Turns => { self.begin(); self.call(); }
            Act::MoveOut => self.carry(true),
            Act::MoveIn => self.carry(false),
            Act::Unpack => {
                let Some(d) = self.dialog.as_mut() else { return };
                let Some(q) = carry::unpack(&d.code) else { d.say = "That is not a progress code. Check that all of it was copied.".into(); return };
                carry::merge(&mut self.store, &q); self.store.keep(); self.open_menu();
                let n = self.store.flowers() as i64;
                self.open(Dialog::new(vec![Part::Title("Welcome back".into()), Part::Text(format!("You now have {} and {} field notes here.", count(n, "flower", "flowers"), self.store.notes.count())), row(&[(Act::Close, "Gardens")])]));
            }
            Act::Friend => self.dare(false),
            Act::Send => self.dare(true),
            Act::Result => self.result(),
            Act::TakeOn => { let Some(d) = self.dialog.as_mut() else { return }; match Dare::read(&d.code) { Some(q) => self.intro(Id::Dare(q)), None => d.say = "That is not a challenge code. Check that all of it was copied.".into() } }
            Act::Sound => self.flip(false),
            Act::Music => self.flip(true),
            Act::Paste => self.typed(&Key::Paste),
            Act::Copy => self.typed(&Key::Copy),
            Act::Plant(s) => {
                let Some(d) = self.dialog.as_mut().filter(|d| d.typing) else { return self.code(s, true) };
                match Plot::decode(&d.code).filter(|p| p.buds() >= LEAST && p.sound()) { Some(p) => { self.store.mine[s] = p.encode(); self.store.keep(); self.intro(Id::Mine(s)); } None => d.say = "That is not a garden code. Check that all of it was copied.".into() }
            }
        }
    }
    /// The card about a new version, for the step the update has reached.
    fn tell_news(&mut self) {
        let mb = |r: &update::Release| (r.size as f64 / 1e6).ceil();
        let phone = cfg!(target_os = "android");
        let (step, parts) = match self.update.state() {
            State::New(r) => (0, vec![Part::Title(format!("Bloomfall {} is here", r.version)), Part::Text(format!("You have {VERSION}. The download is {} MB. {} Your progress stays.", mb(&r), if phone { "Android then asks you to confirm and closes the game. Open it again afterwards." } else { "The game then closes and starts again by itself." })), row(&[(Act::Close, "Later"), (Act::Update, "Update")])]),
            State::Fetching(r, _) => (1, vec![Part::Title(format!("Getting {}", r.version)), Part::Bar, row(&[(Act::Close, "Cancel")])]),
            State::Failed(_, why) => (2, vec![Part::Title("The update didn't work".into()), Part::Text(format!("{why} You can keep playing this version.")), row(&[(Act::Close, "Later"), (Act::Page, "Download page")]), row(&[(Act::Update, "Try again")])]),
            _ => return,
        };
        let mut d = Dialog::new(parts);
        d.main = step != 1; d.news = Some(step);
        if let Some(q) = &self.dialog { d.age = q.age; }
        self.open(d);
    }
    /// Follows the update on the title page: tells about each new version once, and keeps its card in step.
    pub(crate) fn news(&mut self) {
        let state = self.update.state();
        let step = match &state { State::New(_) => 0, State::Fetching(..) => 1, State::Failed(..) => 2, State::Fetched(_, p) => { self.wishes.push(Wish::Install(p.clone())); self.update.stop(); return; } _ => return };
        match &self.dialog {
            Some(d) => if d.news.is_some_and(|n| n != step) { self.tell_news(); },
            None => if let State::New(r) = state {
                let k = format!("update {}", r.version);
                if std::mem::take(&mut self.asked) || self.menu.age > 0.6 && !self.store.tips.contains_key(&k) { self.store.tips.insert(k, 1); self.store.keep(); self.tell_news(); }
            }
        }
    }
    /// Typing and the clipboard, for garden codes.
    pub(crate) fn typed(&mut self, k: &Key) {
        let Some(d) = &mut self.dialog else { return };
        match k {
            #[cfg(target_os = "android")]
            Key::Copy if d.read_only => { d.say = "Copied.".into(); let s = d.code.clone(); self.wishes.push(Wish::Copy(s)); }
            #[cfg(target_os = "android")]
            Key::Paste if d.typing => self.wishes.push(Wish::Paste),
            #[cfg(not(target_os = "android"))]
            Key::Copy if d.read_only => { let ok = arboard::Clipboard::new().and_then(|mut c| c.set_text(d.code.clone())).is_ok(); d.say = if ok { "Copied." } else { "The clipboard is busy. Try again." }.into(); }
            #[cfg(not(target_os = "android"))]
            Key::Paste if d.typing => { let t = arboard::Clipboard::new().and_then(|mut c| c.get_text()).ok(); self.pasted(t); }
            Key::Letter(c) if d.typing && c.is_ascii_alphanumeric() && d.code.len() < 1300 => { d.code.push(*c); d.say.clear(); }
            Key::Erase if d.typing => { d.code.pop(); d.say.clear(); }
            _ => {}
        }
    }

    /// The text that was on the clipboard, for a garden code.
    pub fn pasted(&mut self, text: Option<String>) {
        let Some(d) = self.dialog.as_mut().filter(|d| d.typing) else { return };
        match text.filter(|t| !t.is_empty()) { Some(t) => { d.code = t.chars().filter(|c| c.is_ascii_graphic()).take(1300).collect(); d.say.clear(); } None => d.say = "There is no text to paste.".into() }
    }

    pub(crate) fn draw_dialog(&mut self, stage: &mut Stage, real: f64) {
        let mut d = self.dialog.take().unwrap();
        d.age += real;
        let crown = d.crown.map(|f| (self.game.as_ref().map_or(0, |g| g.gardener), f));
        if let Some((g, f)) = crown { let p = Pic::Face(g, f); if !self.ui.has(p) { let t = stage.portrait(g, f, 256); self.ui.hold(&stage.gpu, p, &t.create_view(&Default::default())); } }
        let page = self.page();
        let (vw, vh) = (self.ui.size[0] / page.k, self.ui.size[1] / page.k);
        self.ui.fill(rect(0., 0., vw, vh), 0., rgba(0x12081f, 0.55));
        let wide = 400f32.min(vw - 28.);
        let tall = crown.is_some() && vh > 620.;
        let heights: Vec<f32> = d.parts.iter().map(|p| self.part(p, &d, wide - 40., None).0).collect();
        let h = heights.iter().sum::<f32>() + 44. + if tall { 28. } else { 0. };
        // springs up from just below its place
        let u = if self.calm { 1. } else { (d.age / 0.34).min(1.) as f32 };
        let k = 1. + 2.2 * (u - 1.).powi(3) + 1.2 * (u - 1.).powi(2);
        let z = 0.94 + 0.06 * k;
        let (cx, cy) = (vw / 2., vh / 2. + if tall { 32. } else { 0. } + (1. - k) * 26.);
        self.ui.at = crate::ui::Place { k: page.k * z, x: page.x + (cx - cx * z) * page.k, y: page.y + (cy - cy * z) * page.k };
        self.ui.alpha = (u * 2.).min(1.);
        let r = rect(cx - wide / 2., cy - h / 2., wide, h);
        self.ui.fill(rect(r.x, r.y + 8., r.w, r.h), 26., rgba(0x14051e, 0.4)); self.ui.fill(r, 26., CREAM);
        if let Some((g, f)) = crown.filter(|_| tall) { // the gardener looks over the top of the card
            let t = (d.age * if self.calm { 0. } else { 1. }) as f32;
            let dy = match f { Face::Glad => -17. * (t / 1.1 * std::f32::consts::PI).sin().abs(), Face::Low => 5. + 1.5 * (1. - (t / 3.4 * std::f32::consts::TAU).cos()), _ => 0. };
            let b = rect(cx - 62., r.y - 74. + dy, 124., 124.);
            self.ui.image(Pic::Face(g, f), rect(b.x, b.y + 5., b.w, b.h), [0., 0., 1., 1.], 0., Ink([0., 0., 0., 0.22]), 0.);
            self.ui.image(Pic::Face(g, f), b, [0., 0., 1., 1.], 0., WHITE, 0.);
        }
        let mut y = r.y + 24. + if tall { 28. } else { 0. };
        let mut act = None;
        for (p, h) in d.parts.iter().zip(heights) { let a = self.part(p, &d, wide - 40., Some((r.x + 20., y))).1; act = act.or(a); y += h; }
        self.ui.alpha = 1.;
        // flowers pop in one by one after a win
        if d.win { while d.popped < 3 && d.age > 0.52 + d.popped as f64 * 0.26 { if self.stars >> d.popped & 1 == 1 { self.sound.pop(d.popped as i64 * 2 + 1); } d.popped += 1; } }
        if act.is_none() && self.ui.input.enter && self.ui.focus.is_none() { if let Some(Part::Row(b)) = d.parts.iter().rev().find(|p| matches!(p, Part::Row(_))) { act = b.last().map(|q| Pressed::Act(q.0)); } }
        match act {
            Some(Pressed::Gardener(g)) => {
                if let (Id::Duel(_), Some(q)) = (self.id, &mut self.duel) { q.other.gardener = g; }
                d.pick.0 = g;
                match d.pick.1 { Some(id) => { self.store.pick.insert(id.into(), g); if let Some(q) = &mut self.game { q.gardener = g; } } None => if let Some(q) = &mut self.game { q.gardener = g; } else { self.store.wild_g = g } }
                self.store.keep(); self.dialog = Some(d);
            }
            Some(Pressed::Act(a)) => { self.dialog = Some(d); self.act(a); }
            None => self.dialog = Some(d),
        }
    }
    /// Measures one part of a card and, given a place, draws it.
    fn part(&mut self, p: &Part, d: &Dialog, w: f32, at: Option<(f32, f32)>) -> (f32, Option<Pressed>) {
        let ui = &mut self.ui;
        let mut hit = None;
        let block = |ui: &mut Ui, s: &str, size: f32, high: f32, gap: f32, weight: Weight, even: bool| {
            let l = ui.wrap(s, size, weight, w, even);
            if let Some((x, y)) = at { for (i, t) in l.iter().enumerate() { let y = y + gap + i as f32 * high + ui.stand(size, high); ui.text(t, x + w / 2., y, size, weight, INK, Side::Middle); } }
            gap + l.len() as f32 * high
        };
        let h = match p {
            Part::Title(s) => block(ui, s, 32., 33.6, 0., Heavy, true),
            Part::Text(s) => block(ui, s, 17., 23.8, 6., Medium, false),
            Part::Lead(s) => block(ui, s, 17., 23.8, 14., Bold, false),
            Part::Bold(s) => block(ui, s, 17., 23.8, 6., Bold, false),
            Part::Advice(s) => { if let Some((x, y)) = at { ui.fill(rect(x, y + 12., w, 2.), 0., rgba(0x2a1c33, 0.14)); } block(ui, s, 17., 23.8, 26., Medium, true) }
            Part::Big(s, size) => block(ui, s, *size, size * 1.1, 10., Heavy, true),
            Part::Score(n) => { let u = if self.calm || *n < 100. { 1. } else { (d.age / 0.9).min(1.) }; block(ui, &fmt(n * (1. - (1. - u).powi(3))), 46., 50.6, 10., Heavy, false) }
            Part::Goals(g) => {
                if let Some((x, y)) = at { for (i, (on, s)) in g.iter().enumerate() {
                    let cy = y + 16. + i as f32 * 36. + 14.;
                    let u = if d.win && !self.calm { ((d.age - 0.5 - i as f64 * 0.26) / 0.42).clamp(0., 1.) as f32 } else { 1. };
                    let k = if u <= 0. { 0. } else { 1. + 2.7 * (u - 1.).powi(3) + 1.7 * (u - 1.).powi(2) };
                    flower(ui, *on, rect(x + 14. - 14. * k, cy - 14. * k, 28. * k, 28. * k), INK);
                    ui.text(s, x + 38., cy - 11.9 + ui.stand(17., 23.8), 17., Medium, INK, Side::Left);
                } }
                132.
            }
            Part::Who(g, s) => {
                let l = ui.wrap(s, 17., Medium, w - 74., false);
                let h = (l.len() as f32 * 23.8).max(64.);
                if let Some((x, y)) = at { ui.image(Pic::Face(*g, Face::Calm), rect(x, y + 16. + h / 2. - 32., 64., 64.), [0., 0., 1., 1.], 0., WHITE, 0.); let ty = y + 16. + (h - l.len() as f32 * 23.8) / 2. + ui.stand(17., 23.8); for (i, t) in l.iter().enumerate() { ui.text(t, x + 74., ty + i as f32 * 23.8, 17., Medium, INK, Side::Left); } }
                h + 32.
            }
            Part::Pick => {
                let c = (w - 20.) / 6.;
                let k = (c - 4.).min(56.);
                let h = k + 14. + 15.4;
                if let Some((x, y)) = at { for (i, q) in GARDENERS.iter().enumerate() {
                    let on = self.store.gardener_open(i);
                    let r = rect(x + (i % 6) as f32 * (c + 4.), y + 14. + (i / 6) as f32 * (h + 4.), c, h);
                    let old = ui.alpha; if !on { ui.alpha *= 0.4; }
                    let (press, dy) = ui.plate(r, 12., if d.pick.0 == i { GOLD } else { BEIGE }, on, false);
                    ui.image(Pic::Face(i, Face::Calm), rect(r.cx() - k / 2., r.y + 6. + dy, k, k), [0., 0., 1., 1.], 0., WHITE, 0.);
                    let b = ui.stand(14., 15.4);
                    ui.text(q.name, r.cx(), r.y + 6. + k + b + dy, 14., Bold, INK, Side::Middle);
                    ui.alpha = old;
                    if press { hit = Some(Pressed::Gardener(i)); }
                } }
                14. + 2. * h + 4.
            }
            Part::Power => { let q = &GARDENERS[d.pick.0]; block(ui, &format!("Hit a green star bud: {} {}.", q.name, q.text), 17., 23.8, 10., Medium, false).max(58.) }
            Part::Toggles => { let (a, b) = (format!("Sound {}", on(self.store.sfx)), format!("Music {}", on(self.store.music))); let q = row(&[(Act::Sound, &a), (Act::Music, &b)]); return self.buttons(&q, false, w, at); }
            Part::Row(_) => { let last = d.main && d.parts.last() == Some(p); return self.buttons(p, last, w, at); }
            Part::Code => {
                if let Some((x, y)) = at {
                    let r = rect(x, y + 12., w, 156.);
                    ui.fill(r, 12., rgb(0xc9b18f)); ui.fill(r.inset(2.), 10., rgb(0xfffaf0));
                    let mut rows = vec![String::new()];
                    for c in d.code.chars() { let l = rows.last_mut().unwrap(); l.push(c); if ui.width(l, 14., Medium) > w - 30. { rows.push(String::new()); } }
                    if d.typing && d.age % 1. < 0.55 { rows.last_mut().unwrap().push('|'); }
                    let skip = rows.len().saturating_sub(7);
                    ui.within(r.inset(4.), |ui| for (i, t) in rows.iter().skip(if d.typing { skip } else { 0 }).enumerate() { let y = r.y + 10. + i as f32 * 19. + ui.stand(14., 19.); ui.text(t, r.x + 12., y, 14., Medium, INK, Side::Left); });
                }
                168.
            }
            Part::Gifts(ids, have, guest) => {
                let mut y = 10.;
                for &k in ids {
                    let (name, text) = match guest.filter(|_| k == Gifts::GUEST) { Some(g) => (format!("{} takes over", GARDENERS[g].name), format!("{} {}", GARDENERS[g].name, GARDENERS[g].text)), None => (GIFTS[k].name.to_string(), GIFTS[k].text.to_string()) };
                    let (l, n) = (ui.wrap(&text, 17., Medium, w - 82., false), have.0[k]);
                    let words = 21.3 * (1. + l.len() as f32) + if n > 0 { 17.7 } else { 0. };
                    let high = (words + 16.).max(64.);
                    if let Some((x, top)) = at {
                        let r = rect(x, top + y, w, high);
                        let (press, dy) = ui.plate(r, 14., BEIGE, true, false);
                        let q = rect(r.x + 10., r.y + high / 2. - 23. + dy, 46., 46.);
                        match guest.filter(|_| k == Gifts::GUEST) { Some(g) => ui.image(Pic::Face(g, Face::Calm), q, [0., 0., 1., 1.], 0., WHITE, 0.), None => ui.icon(Icon::Gift(k), q, WHITE) }
                        let (tx, mut ty) = (r.x + 68., r.y + (high - words) / 2. + dy);
                        ui.text(&name, tx, ty + ui.stand(17., 21.3), 17., Heavy, INK, Side::Left);
                        for t in &l { ty += 21.3; ui.text(t, tx, ty + ui.stand(17., 21.3), 17., Medium, INK, Side::Left); }
                        if n > 0 { ui.text(&format!("You have {n}"), tx, ty + 21.3 + ui.stand(14., 17.7), 14., Medium, INK.fade(0.75), Side::Left); }
                        if press { hit = Some(Pressed::Act(Act::Gift(k))); }
                    }
                    y += high + 8.;
                }
                y
            }
            Part::Have(have) => {
                let all: Vec<(usize, String)> = (0..GIFTS.len()).filter(|i| have.0[*i] > 0).map(|i| (i, if have.0[i] > 1 { format!("×{}", have.0[i]) } else { String::new() })).collect();
                if all.is_empty() { return (0., None); }
                let wide = |ui: &Ui, s: &str| 26. + if s.is_empty() { 0. } else { 3. + ui.width(s, 17., Bold) };
                let mut rows: Vec<(f32, Vec<usize>)> = vec![(-12., vec![])];
                for (i, q) in all.iter().enumerate() { let n = wide(ui, &q.1) + 12.; if rows.last().unwrap().0 + n > w { rows.push((-12., vec![])); } let l = rows.last_mut().unwrap(); l.0 += n; l.1.push(i); }
                if let Some((x, y)) = at { for (j, (total, row)) in rows.iter().enumerate() {
                    let (mut x, y) = (x + (w - total) / 2., y + 12. + j as f32 * 30.);
                    for &i in row { let (k, s) = &all[i]; ui.icon(Icon::Gift(*k), rect(x, y, 26., 26.), WHITE); ui.text(s, x + 29., y + 1. + ui.stand(17., 23.8), 17., Bold, INK, Side::Left); x += wide(ui, s) + 12.; }
                } }
                12. + rows.len() as f32 * 30. - 4.
            }
            Part::Bar => {
                let u = if let State::Fetching(_, u) = self.update.state() { u } else { 1. };
                if let Some((x, y)) = at { ui.fill(rect(x, y + 20., w, 14.), 7., rgba(0x2a1c33, 0.16)); ui.fill(rect(x, y + 20., (w * u).max(14.), 14.), 7., CORAL); ui.text(&format!("{:.0}%", u * 100.), x + w / 2., y + 40. + ui.stand(17., 23.8), 17., Bold, INK, Side::Middle); }
                66.
            }
            Part::Say => block(ui, &d.say, 17., 23.8, 6., Bold, false),
        };
        (h, hit)
    }
    /// A row of buttons, each at least as wide as its words.
    fn buttons(&mut self, p: &Part, main: bool, w: f32, at: Option<(f32, f32)>) -> (f32, Option<Pressed>) {
        let Part::Row(b) = p else { return (0., None) };
        let n = b.len();
        let style = |i: usize| if main && i == n - 1 { (22., Heavy, CORAL, DARK) } else { (17., Bold, BEIGE, INK) };
        let pad = if n > 2 { 8. } else { 20. };
        let need: Vec<f32> = b.iter().enumerate().map(|(i, q)| self.ui.width(&q.1, style(i).0, style(i).1) + pad * 2.).collect();
        let room = w - 10. * (n as f32 - 1.);
        let even = room / n as f32;
        // give every button the same width, unless one needs more
        let mut widths = vec![even; n];
        if need.iter().any(|q| *q > even) { let total: f32 = need.iter().sum(); for i in 0..n { widths[i] = need[i] + (room - total) / n as f32; } }
        let mut hit = None;
        if need.iter().sum::<f32>() > room + 1. { // too narrow for one row: the last button gets its own
            let (first, last) = b.split_at(n - 1);
            let (h, a) = self.buttons(&Part::Row(first.to_vec()), false, w, at);
            let (size, weight, c, ink) = style(n - 1);
            if let Some((x, y)) = at { if self.ui.button(rect(x, y + h + 10., w, 48.), &last[0].1, size, weight, c, ink, false) { hit = Some(Pressed::Act(last[0].0)); } }
            return (h + 58., a.or(hit));
        }
        if let Some((mut x, y)) = at { for (i, q) in b.iter().enumerate() { let (size, weight, c, ink) = style(i); if self.ui.button(rect(x, y + 14., widths[i], 48.), &q.1, size, weight, c, ink, false) { hit = Some(Pressed::Act(q.0)); } x += widths[i] + 10.; } }
        (62., hit)
    }
}
enum Pressed { Act(Act), Gardener(usize) }
fn on(b: bool) -> &'static str { if b { "on" } else { "off" } }
