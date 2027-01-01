//! The game around the rules: aiming, slow motion, sounds and words, and drawing a garden in play.
use crate::art::{tone, DROPS, GARDENERS, GOLD};
use crate::editor::Editing;
use crate::effects::{Effects, Puff, DOWN, PUFF, UP};
use crate::game::{aim_at, Ball, Event, Game, PegKind, Phase, Trace, DT, EXTRA_AT, H, MAX_AIM, ORIGIN, POTS, RIM_Y, W};
use crate::levels::Goal;
use crate::save::{day, Best, Id, Resume, Store, Streak};
use crate::screens::{Dialog, Menu};
use crate::sound::Sound;
use crate::stage::{Face, Hit, Marks, Power, Stage, View};
use crate::update::Update;
use crate::ui::{rect, rgb, rgba, Icon, Input, Pic, Place, Rect, Side, Ui, Weight, CREAM, WHITE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen { Menu, Game }
/// Keys pressed since the last frame.
#[derive(Clone, PartialEq, Debug)]
pub enum Key { Drop, Pause, Undo, Copy, Paste, Letter(char), Erase, Left, Right }
#[derive(Default, Clone, Debug)]
pub struct Keys { pub hit: Vec<Key>, pub left: bool, pub right: bool, pub fine: bool }
/// What the window should do.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Wish { FullScreen, Quit, /** put this on the clipboard */ Copy(String), /** hand the clipboard to `App::pasted` */ Paste, /** put this downloaded version in place */ Install(std::path::PathBuf), /** open a web page */ Page(&'static str) }

struct Rocket { t: f64, x: f64, y: f64, i: usize, pts: f64, col: Vec<u32> }
struct Headline { s: String, t: f64, life: f64, y: f64, size: f64 }
/// How fast time runs, and where the camera looks.
struct Shot { rate: f64, want: f64, fx: f64, fy: f64, k: f64, at: Option<(f64, f64)>, quick: bool }
struct Hold { k: f64, x: f64, y: f64 }

/// Two players on one screen: the same garden for each, a drop at a time.
pub(crate) struct Duel { pub who: usize, /** the garden of whoever is waiting */ pub other: Game }
pub(crate) fn over(g: &Game) -> bool { matches!(g.phase, Phase::Won | Phase::Lost) }

pub struct App {
    pub(crate) duel: Option<Duel>,
    pub store: Store, pub sound: Sound, pub ui: Ui, pub wishes: Vec<Wish>, pub calm: bool, pub update: Update,
    /** played with a finger, on a phone or tablet */ pub touch: bool, /** screen dots per unit of a page, on a touch screen */ density: f32, /** what cameras and rounded corners cover at the top and the bottom, in dots */ pub(crate) safe: [f32; 2],
    pub screen: Screen, pub paused: bool, pub game: Option<Game>, pub id: Id, pub(crate) dialog: Option<Dialog>, /** the player asked for a newer version */ pub(crate) asked: bool, pub(crate) menu: Menu, pub(crate) editing: Option<Editing>,
    pub(crate) fx: Effects, pub clock: f64, pub(crate) cam: [f64; 3], pub angle: f64, pub(crate) shown: f64,
    pub(crate) world: usize, /** the picture's part of the window */ pub(crate) area: Rect, /** size of menus, in pixels per unit */ pub(crate) u: f32, scene: Option<(wgpu::TextureView, [u32; 4])>, resting: u32,
    marks: Marks, pops: Vec<(usize, usize, f64)>, kick: f64, pub(crate) cheer: f64, slow: f64, focus: (f64, f64), banner: Option<(f64, &'static str)>, done_at: f64, pub done_shown: bool, squash: f64, gloom: f64, snub: f64, powered: Option<Power>, hit: Option<Hit>,
    aiming: bool, fast: bool, moved: bool, preview: Option<(f64, Trace)>, still: Option<(f64, f64, f64)>, fine: Option<(f64, f64, f64)>, held: f64,
    hint: (String, f64, f32), headline: Option<Headline>, hold: Hold, fired_at: f64, pass_t: f64, fall_t: f64, bud_near: bool, sighed: bool, foresee: Option<f64>, seen: u32, bell: i64, bell_at: f64, flow: f64, last_mult: i64, bloom_show: f64, rockets: Vec<Rocket>, owed: f64,
    noted: Vec<String>, note: (String, f64), acc: f64, before: Vec<(u32, f64, f64)>, wipe: f64, /** result of the garden just finished */ pub(crate) stars: u8, pub(crate) record: bool, pub(crate) repeat: bool, pub(crate) flowers_before: usize,
    ratio: f32, step: u32, spent: f64, frames: u32, pub hud: bool, /** the shake, the drops and the mouse as last shown */ jolted: [f64; 2], shown_balls: Vec<Ball>, last_mouse: [f32; 2], pub(crate) new_detail: bool, last_event: String,
}
const PACE: [(f32, f32, u32); 5] = [(1., 0.5, 2048), (1., 0.4, 2048), (0.8, 0.4, 1024), (0.65, 0.4, 1024), (0.5, 0.4, 0)];

pub fn fmt(n: f64) -> String {
    let s = (n.round() as i64).abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); } out.push(c); }
    if n <= -0.5 { format!("-{out}") } else { out }
}
pub fn count(n: i64, one: &str, many: &str) -> String { format!("{n} {}", if n == 1 { one } else { many }) }

impl App {
    pub fn new(stage: &mut Stage, store: Store, sound: Sound, calm: bool) -> App {
        let mut ui = Ui::new(&stage.gpu);
        ui.views(&stage.gpu);
        for i in 0..11 { let t = stage.portrait(i, Face::Calm, 256); ui.hold(&stage.gpu, Pic::Face(i, Face::Calm), &t.create_view(&Default::default())); }
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as i64);
        sound.on(store.sfx, store.music);
        let mut fx = Effects::new(seed); fx.calm = calm;
        let mut a = App { duel: None, store, sound, ui, wishes: vec![], calm, update: Update::default(), touch: false, density: 1., safe: [0.; 2], screen: Screen::Menu, paused: true, game: None, id: Id::Stock(0), dialog: None, asked: false, menu: Menu::default(), editing: None, fx, clock: 0., cam: [200., 350., 1.], angle: 0., shown: 0., world: 0, area: rect(0., 0., 1., 1.), u: 1., scene: None, resting: 0,
            marks: Marks::default(), pops: vec![], kick: 0., cheer: 0., slow: 0., focus: (0., 0.), banner: None, done_at: 0., done_shown: false, squash: 0., gloom: 0., snub: 0., powered: None, hit: None, aiming: false, fast: false, moved: false, preview: None, still: None, fine: None, held: 0.,
            hint: (String::new(), 0., 0.), headline: None, hold: Hold { k: 0., x: 200., y: 350. }, fired_at: 0., pass_t: 0., fall_t: 0., bud_near: false, sighed: false, foresee: None, seen: 0, bell: 0, bell_at: 0., flow: 1., last_mult: 1, bloom_show: 0., rockets: vec![], owed: 0.,
            noted: vec![], note: (String::new(), 0.), acc: 0., before: vec![], wipe: 0., stars: 0, record: false, repeat: false, flowers_before: 0, ratio: 1., step: 0, spent: 0., frames: 0, hud: true, jolted: [0.; 2], shown_balls: vec![], last_mouse: [0.; 2], new_detail: false, last_event: String::new() };
        a.step = a.store.pace.saturating_sub(1).min(4); // a notch better than last time, in case it was a passing slowdown
        a.detail(stage);
        a.open_menu();
        a.wipe = 0.;
        a
    }
    /// Turns the game into its phone version: page sizes follow the screen's density, and hints talk about fingers.
    pub fn handheld(&mut self, density: f32, safe: [f32; 2]) { self.touch = true; self.density = density.max(0.5); self.safe = safe; }
    /// How finely the 3D picture is drawn. Phone screens have more dots than anyone can see.
    fn sharp(&self) -> f32 {
        let k = self.ratio * if self.touch { (2.2 / self.density).min(1.) } else { 1. };
        if self.store.bare { k.min(600. / self.area.w.min(self.area.h).max(1.)) } else { k }
    }
    /// The most dots the short side of the screen needs. Android then draws fewer and lets the screen enlarge them, which costs nothing.
    pub fn enough(&self) -> f32 { if self.store.bare { 720. } else { f32::MAX } }
    pub(crate) fn random(&mut self) -> f64 { self.fx.n() }
    pub(crate) fn seed(&mut self) -> i64 { (self.fx.n() * 1e8) as i64 }
    pub fn g(&self) -> &Game { self.game.as_ref().expect("a garden is open") }

    // ---------- speed ----------
    pub(crate) fn detail(&mut self, stage: &mut Stage) {
        let (ratio, soft, shadow) = if self.store.bare { (1., 0.5, 1024) } else if self.store.light { (0.7, 0.35, 0) } else { PACE[self.step as usize] };
        self.ratio = ratio; stage.soft = soft; stage.gpu.shadows(shadow); stage.bare = self.store.bare; stage.gpu.plain = self.store.bare; self.scene = None;
        self.fx.light = self.store.light; self.fx.slow = self.step > 1;
    }
    /// Steps the detail down when a computer can't keep up.
    fn pace(&mut self, stage: &mut Stage, real: f64) {
        if real > 0.5 { return; }
        self.spent += real; self.frames += 1;
        if self.frames < 90 && self.spent < 3. { return; }
        let ms = self.spent / self.frames as f64 * 1000.;
        self.spent = 0.; self.frames = 0;
        if ms < 21. || self.store.bare { return; }
        if self.step > 3 || self.store.light {
            if ms < 28. { return; } // the scenery only stands still where nothing else helps
            (self.store.light, self.store.bare, self.store.pace, self.step) = (true, true, 0, 0);
            self.noted.push("Graphics are now lightest, to keep the game quick".into());
        } else { self.step = (self.step + if ms > 50. { 2 } else { 1 }).min(4); self.store.pace = self.step; }
        self.store.keep(); self.detail(stage);
    }

    // ---------- hints ----------
    pub(crate) fn hint(&mut self, s: &str, secs: f64) { if s.is_empty() { self.hint.1 = 0.; return; }
        let s = if self.touch { s.replace("Move the mouse to aim, click to drop", "Drag to aim, let go to drop").replace("the mouse button", "the screen").replace("Click", "Tap").replace("click", "tap") } else { s.into() };
        self.hint = (s, secs, self.hint.2);
     }
    /// Short tips, each shown once ever, one per shot, while the player is lining up the next drop.
    fn tip(&mut self, k: &str, s: &str) -> bool { if self.tipped(k) > 0 { return false; } self.store.tips.insert(k.into(), 1); self.store.keep(); self.hint(s, 6.); true }
    fn tipped(&self, k: &str) -> u32 { self.store.tips.get(k).copied().unwrap_or(0) }
    fn teach(&mut self) {
        let g = self.g();
        let (left, fly, shots, who) = (g.coral_left(), g.firefly(), g.shots, &GARDENERS[g.gardener]);
        let has = |k| g.pegs.iter().any(|p| p.kind == k && !p.gone);
        let (power, bonus) = (has(PegKind::Power), has(PegKind::Bonus));
        let _ = self.tip("goal", &format!("Coral buds are the ones to wake. {left} to go.")) || self.tip("snail", "The snail never stops. Land in its pot and you keep the drop.")
            || fly && self.tip("firefly", "A firefly! Send your drop through it and the whole shot scores double.") || power && self.tip("green", &format!("Green star buds call {}, who {}.", who.name, who.text)) || bonus && self.tip("purple", "The purple bud is worth the most. It moves after every shot.")
            || shots > 2 && self.tip("skill", "Touch both side walls before a coral bud for a Side to side bonus.") || self.tip("hold", "In a hurry? Hold the mouse button while the drop falls.") || self.tip("bar", "One big shot can fill the bar and win you an extra drop.");
    }
    pub(crate) fn wipe_now(&mut self) { self.wipe = 0.45; }
    fn say(&mut self, s: &str, life: f64) { self.headline = Some(Headline { s: s.into(), t: 0., life, y: 205., size: 44. }); }

    // ---------- opening and leaving a garden ----------
    /// Puts a garden on the table, before it starts.
    pub(crate) fn show(&mut self, id: Id, g: Game) {
        self.marks = Marks::of(&g); self.world = g.level.world; self.game = Some(g);
        self.wipe = 0.45; self.powered = None; self.hit = None; self.gloom = 0.; self.snub = 0.; self.rockets.clear(); self.owed = 0.; self.id = id; self.editing = None; self.screen = Screen::Game; self.paused = true; self.dialog = None;
        self.fx.clear(); self.pops.clear(); self.headline = None; self.hold.k = 0.; self.flow = 1.; self.bloom_show = 0.; self.banner = None; self.done_at = 0.; self.done_shown = false; self.slow = 0.; self.cheer = 0.; self.acc = 0.; self.before.clear(); self.cam = [200., 350., 1.]; self.angle = 0.; self.preview = None; self.moved = false; self.hint("", 0.);
        self.stars = 0; self.record = false;
        let night = id.hour() == 2 && [0, 1, 7, 8, 10].contains(&self.world);
        self.sound.world(self.world, night); self.sound.hush(false);
    }
    /// Opens a garden's first card, and starts it (for the pictures in `examples/tour.rs`).
    pub fn visit(&mut self, id: Id) { self.intro(id); }
    pub fn start(&mut self) { self.begin(); }
    /// Swaps the garden for a changed one without starting over (while planting).
    pub(crate) fn put_down(&mut self, g: Game) { if g.level.world != self.world { self.wipe = 0.45; } self.world = g.level.world; self.marks = Marks::of(&g); self.game = Some(g); }
    pub(crate) fn begin(&mut self) {
        self.dialog = None; self.paused = false; self.aiming = false; self.fast = false;
        if self.g().shots > 0 { return; }
        if self.marks.born.is_none() && !self.calm { self.marks.born = Some(self.clock); self.cam[2] = 1.14; }
        let Id::Stock(i) = self.id else { return };
        let (s, secs) = match i {
            0 => ("Move the mouse to aim, click to drop. Wake every coral bud.", if self.tipped("aim") > 0 { 6. } else { 99. }),
            12 => ("Mushrooms throw the drop back out.", 5.), 15 => ("Frosted buds need two hits: one to crack the ice, one to bloom.", 6.), 16 => ("Burrows carry the drop to the matching colour.", 6.), 18 => ("Bubbles carry the drop along with them.", 5.),
            21 => ("Tumbleweeds roll about and bounce the drop back.", 5.), 22 => ("Warm air lifts the drop.", 5.), 24 => ("Clouds carry the drop. Click to let it fall.", 5.), 27 => ("Send the drop through a crystal and it splits in three.", 5.), _ => return };
        self.hint(s, secs);
    }
    /// The other player still has drops to play.
    pub(crate) fn waiting(&self) -> bool { self.g().level.duel && self.duel.as_ref().is_some_and(|d| !over(&d.other)) }
    /// Says whose turn it is.
    pub(crate) fn call(&mut self) { if let Some(d) = &self.duel { self.headline = Some(Headline { s: format!("Player {}", d.who + 1), y: 300., t: 0., life: 1.5, size: 44. }); } }
    /// Brings up the other player's garden.
    pub(crate) fn pass_on(&mut self) {
        let (Some(d), Some(g)) = (self.duel.take(), self.game.take()) else { return };
        self.shown = d.other.score as f64; self.show(self.id, d.other);
        self.duel = Some(Duel { who: 1 - d.who, other: g }); self.begin(); self.call();
    }
    /// Carries on with a garden left half-way.
    pub(crate) fn resume(&mut self, r: Resume) -> bool {
        let Some(s) = r.s else { if self.store.run.is_none() { return false; } self.intro(r.id); return true };
        if matches!(r.id, Id::Wild(_)) && self.store.run.is_none() { self.store.resume = None; return false; }
        match Game::load(self.store.level(r.id), &s) {
            Some(g) => { self.shown = g.score as f64; self.show(r.id, g); self.begin(); true }
            None => { self.store.resume = None; self.store.keep(); false }
        }
    }
    fn save(&mut self) {
        if self.g().phase != Phase::Aim || self.g().level.duel { return; }
        let s = self.g().save();
        if let (Id::Wild(_), Some(r)) = (self.id, &mut self.store.run) { r.s = Some(s.clone()); }
        self.store.resume = Some(Resume { id: self.id, s: Some(s) }); self.store.keep();
    }
    /// Writes a win into the save.
    fn note_win(&mut self) {
        if self.g().level.duel { return; }
        self.store.resume = None;
        let g = self.game.as_ref().unwrap();
        if g.level.wild > 0 || g.level.dare.is_some() { self.store.keep(); return; }
        let key = String::from(self.id);
        let old = self.store.best.get(&key).copied().unwrap_or_default();
        self.flowers_before = self.store.flowers();
        if let Some(d) = g.level.daily { let s = self.store.streak.unwrap_or_default(); if s.last != d { self.store.streak = Some(Streak { last: d, n: if s.last == day(1) { s.n + 1 } else { 1 } }); } }
        self.stars = if g.trial.is_some() { 1 } else { 1 | (g.drops_left >= 3) as u8 * 2 | (g.score >= g.level.points as i64) as u8 * 4 };
        self.record = g.trial.is_none() && g.score > old.score && old.score > 0;
        self.store.fails.remove(&key);
        self.store.best.insert(key, Best { score: old.score.max(g.score), stars: old.stars | self.stars });
        self.store.keep();
    }

    // ---------- the held breath: slow motion for the last drop and the last coral bud ----------
    fn last_drop(&self) -> bool { let g = self.g(); g.phase == Phase::Fly && !g.finale && g.drops == 0 && g.trial.is_none_or(|t| t.drops != 1) }
    /// Plays the real rules a moment ahead: seconds until the drop wakes this bud.
    fn will_wake(&self, i: usize) -> Option<f64> {
        let mut g = self.g().clone(); g.events.clear();
        for k in 1..=110 { if g.phase != Phase::Fly { break; } g.step(); if g.pegs[i].lit { return Some(k as f64 / 240.); } }
        None
    }
    fn staging(&mut self, real: f64) -> Option<Shot> {
        if self.slow > 0. { let u = 2.4 - self.slow; return Some(Shot { rate: if u < 0.55 { 0.07 } else { (0.07 + (u - 0.55) * 0.3).min(0.5) }, want: 2.05 - (u - 0.7).max(0.) * 0.35, fx: self.focus.0, fy: self.focus.1, k: (1. - u / 1.5).max(0.), at: None, quick: false }); }
        let g = self.g();
        if g.finale { return None; }
        let sleeping = |p: &crate::game::Peg| p.kind == PegKind::Coral && !p.lit && !p.gone;
        if g.coral_left() == 1 && g.boss.is_none() { if let Some(i) = g.pegs.iter().position(sleeping) {
            let p = g.pegs[i];
            let dist = |b: &Ball| (p.p.x - b.x).hypot(p.p.y - b.y) - p.h;
            let near = g.balls.iter().find(|b| dist(b) < 135.).copied();
            if let Some(near) = near {
                let look = self.foresee.is_some() || { self.seen += 1; (self.seen - 1) % 4 == 0 };
                if look { let w = self.will_wake(i); if w.is_some() && self.foresee.is_none() { self.bell = 0; self.bell_at = self.clock; } self.foresee = w; }
                if let Some(w) = self.foresee {
                    if self.clock > self.bell_at { self.sound.rise(self.bell); self.bell += 1; self.bell_at = self.clock + 0.15; }
                    if self.random() < real * 60. { self.fx.puff(p.p.x, p.p.y, 2., Puff { from: 62., sp: 95., pull: true, g: 0., drag: 0.4, life: 0.55, s: 6., star: 0.4, col: &GOLD, ..PUFF }); }
                    return Some(Shot { rate: (w * 1.5).clamp(0.09, 0.5), want: 2.05, fx: (p.p.x * 2. + near.x) / 3., fy: (p.p.y * 2. + near.y) / 3., k: 1., at: Some((p.p.x, p.p.y)), quick: false });
                }
                if dist(&near) < 58. && (p.p.x - near.x) * near.vx + (p.p.y - near.y) * near.vy > 0. { self.bud_near = true; return Some(Shot { rate: 0.3, want: 1.75, fx: p.p.x, fy: p.p.y, k: 0.8, at: Some((p.p.x, p.p.y)), quick: false }); }
            } else { self.foresee = None; self.seen = 0; }
            if self.bud_near && !self.sighed && self.foresee.is_none() && near.is_none_or(|b| dist(&b) > 95.) { self.sighed = true; self.say("So close!", 1.3); self.sound.sigh(); }
        } }
        if !self.last_drop() { return None; }
        let (g, since) = (self.game.as_ref().unwrap(), self.clock - self.fired_at);
        let b = g.balls.first().copied();
        let wide = |b: Option<Ball>, rate, quick| Some(Shot { rate, want: 1., fx: 200., fy: 350., k: 0.3, at: b.map(|b| (b.x, b.y)), quick });
        let Some(b) = b.filter(|_| !self.fast) else { return wide(b, 1., true) };
        let at = Some((b.x, b.y));
        if since < 1.25 { let u = since / 1.25; return Some(Shot { rate: 0.2 + 0.8 * u.powi(3), want: 1.65 - 0.5 * u * u, fx: b.x, fy: b.y + 30., k: 1. - since * 0.5, at, quick: false }); }
        if b.y > 555. && b.vy > 0. && !g.no_snail() && g.pad < 1 && self.fall_t < 1.7 { self.fall_t += real; return Some(Shot { rate: 0.24, want: 1.7, fx: (b.x + g.snail_x()) / 2., fy: 640., k: 1., at, quick: false }); }
        if self.pass_t < 2.2 && g.pegs.iter().any(|p| sleeping(p) && !p.frost && (p.p.x - b.x).hypot(p.p.y - b.y) < 40. + p.h && (p.p.x - b.x) * b.vx + (p.p.y - b.y) * b.vy > 0.) { self.pass_t += real; return Some(Shot { rate: 0.32, want: 1.4, fx: b.x, fy: b.y, k: 0.75, at, quick: false }); }
        wide(Some(b), 0.9, false)
    }

    // ---------- the end of a garden ----------
    /// Drops left over go up as fireworks, each paying out its points as it opens.
    fn salute(&mut self) {
        let left = self.g().drops_left;
        let n = left.clamp(0, 12) as usize;
        self.owed = left.max(0) as f64 * 10000.;
        for i in 0..n {
            let col: Vec<u32> = match i % 5 { 0 => GOLD.to_vec(), k => tone([PegKind::Coral, PegKind::Sky, PegKind::Bonus, PegKind::Power][k - 1]).glow.to_vec() };
            self.rockets.push(Rocket { t: -0.5 - i as f64 * 0.21, x: [70., 262., 148., 322., 228., 92., 330., 176., 112., 292., 206., 134.][i], y: if i % 2 == 1 { 305 + i * 37 % 70 } else { 135 + i * 29 % 50 } as f64, i, pts: self.owed / n as f64, col });
        }
        if n > 0 { self.done_at = self.done_at.max(self.clock + 1.7 + n as f64 * 0.21); }
    }
    fn launch(&mut self, d: f64) {
        for q in &mut self.rockets {
            let was = q.t; q.t += d;
            if q.t < 0. { continue; }
            if was < 0. { self.sound.whoosh(q.i); }
            let u = (q.t / 0.55).min(1.);
            let (y, x) = (640. + (q.y - 640.) * (1. - (1. - u) * (1. - u)), q.x + (1. - u) * if q.i % 2 == 1 { 26. } else { -26. });
            if !self.calm { self.fx.puff(x, y, 2., Puff { over: 3., sp: 14., g: 60., s: 5., life: 0.5, col: &q.col, ..PUFF }); }
            if u >= 1. {
                self.owed = (self.owed - q.pts).max(0.); self.sound.bang(q.i as i64);
                self.fx.text(q.x, q.y, &format!("+{}", fmt(q.pts)), 20., 0xffe9a0, 1.1); self.fx.ring(q.x, q.y, 0., q.col[0], true);
                self.fx.puff(q.x, q.y, 54., Puff { from: 6., sp: 270., g: 80., drag: 2., star: 0.5, s: 11., life: 1.2, col: &q.col, ..PUFF });
            }
        }
        self.rockets.retain(|q| q.t < 0.55);
    }
    fn field_notes(&mut self, e: &Event) {
        let was = self.store.notes.count();
        let new = self.store.notes.see(e, self.game.as_ref().unwrap());
        if new.is_empty() { return; }
        let now = was + new.len();
        for q in &new { self.noted.push(format!("Field note: {}", q.name)); self.store.fresh.push(q.id.into()); }
        for q in DROPS.iter().filter(|q| q.notes > was && q.notes <= now) { self.noted.push(format!("You opened the {} drop", q.name)); }
        self.store.keep();
    }

    // ---------- answering what happens in the rules ----------
    pub fn seen_event(&mut self, name: &str) -> bool { std::mem::take(&mut self.last_event).starts_with(name) }
    fn react(&mut self, e: Event) {
        if cfg!(debug_assertions) || self.sound.is_silent() { let s = format!("{e:?}"); if !s.starts_with("Bump") && !s.starts_with("Wall") { self.last_event = s; } }
        self.field_notes(&e);
        let sky = &tone(PegKind::Sky).glow[..];
        let (p, clock) = (PUFF, self.clock);
        let tint = |g: usize| &GARDENERS[g].tint[..];
        let light = self.fx.light;
        macro_rules! g { () => { self.game.as_ref().unwrap() } }
        match e {
            Event::Fire => {
                if self.tipped("aim") == 0 { self.store.tips.insert("aim".into(), 1); self.store.keep(); }
                self.sound.fire(); self.kick = 1.; self.hint("", 0.); self.fired_at = clock; self.pass_t = 0.; self.fall_t = 0.; self.bud_near = false; self.sighed = false; self.foresee = None; self.last_mult = g!().mult();
                let a = self.angle;
                self.fx.puff(ORIGIN.0 + a.sin() * 20., ORIGIN.1 + a.cos() * 20., 16., Puff { dir: Some(std::f64::consts::FRAC_PI_2 - a), wide: 0.9, sp: 150., drag: 3., g: 60., s: 6., life: 0.6, col: sky, ..p });
                if self.last_drop() {
                    self.headline = Some(Headline { s: "Last drop!".into(), y: 520., t: 0., life: if self.calm { 1.2 } else { 1.7 }, size: 44. });
                    if !self.calm { self.sound.breath(); }
                    self.fx.puff(ORIGIN.0, ORIGIN.1 + 16., 26., Puff { sp: 120., star: 0.6, col: &GOLD, s: 9., ..p });
                }
            }
            Event::Hit { p: i, pts, chain } => {
                let q = g!().pegs[i]; let (x, y, coral, blue) = (q.p.x, q.p.y, q.kind == PegKind::Coral, q.kind == PegKind::Sky);
                self.marks.peg[i] = clock; self.hit = Some(Hit { x, y, kind: q.kind, at: clock });
                let mult = g!().mult();
                self.sound.hit(chain, coral); self.sound.level(match mult { 1 => 0, 2 => 1, 3 => 2, _ => 3 });
                let glow = &tone(q.kind).glow;
                self.fx.burst(x, y, q.kind, if blue { 4 } else { 10 }, 90.);
                self.fx.puff(x, y, if blue { 5. } else { 11. }, Puff { over: q.h * 1.6, sp: 46., g: -26., life: 1.3, s: 6., col: glow, ..p });
                if !blue { self.fx.puff(x, y, 9., Puff { sp: 150., drag: 3.4, g: 0., star: 1., s: 10., life: 0.65, col: glow, ..p }); }
                if chain > 7 { self.fx.puff(x, y, (chain as f64 / 3.).min(9.), Puff { sp: 110., star: 0.7, g: 70., s: 8., life: 0.9, col: &GOLD, ..p }); } // a long run turns to gold
                if mult > self.last_mult {
                    self.last_mult = mult;
                    if self.headline.is_none() && !g!().finale && g!().trial.is_none_or(|t| t.goal == Goal::Clear) { self.headline = Some(Headline { s: format!("Points ×{mult}"), t: 0., life: 1.15, y: 205., size: 36. }); }
                    self.fx.shower();
                }
                self.fx.text(x, if q.kind == PegKind::Power { y + 34. } else { y - 14. }, &format!("+{}", fmt(pts as f64)), match q.kind { PegKind::Coral => 16., PegKind::Bonus => 22., _ => 12. }, if coral { 0xffe3a0 } else { 0xffffff }, 0.9);
                if coral { self.fx.ring(x, y, 0., 0xffd0a8, false); }
                if [10, 15, 20, 30].contains(&chain) { self.cheer = 1.2; self.fx.text(200., 158., &format!("{chain} in a row!"), 26., 0xffe27a, 1.4); }
            }
            Event::Bump { p: i, v } => { if clock - self.marks.peg[i] > 0.3 { self.marks.peg[i] = clock - 0.16; } self.sound.tap(v); }
            Event::Skill { name, pts, x, y } => { self.fx.text(x, y - 34., &format!("{name} +{}", fmt(pts as f64)), 18., 0xffe27a, 1.5); self.sound.skill(); self.cheer = self.cheer.max(1.); self.fx.puff(x, y, 18., Puff { sp: 150., drag: 2.4, star: 0.8, g: 20., s: 9., life: 0.9, col: &GOLD, ..p }); }
            Event::Firefly { x, y } => { self.fx.text(x, y - 30., "Firefly! Double score", 20., 0xffe27a, 1.7); self.sound.firefly(); self.cheer = 1.2; self.fx.puff(x, y, 34., Puff { sp: 190., drag: 2.4, star: 0.5, g: -10., s: 9., life: 1.2, col: &GOLD, ..p }); self.fx.ring(x, y, 0., 0xffe27a, true); }
            Event::Long { x, y, pts } => { self.fx.text(x, y - 34., &format!("Long fall +{}", fmt(pts as f64)), 18., 0xffe27a, 1.4); self.cheer = 1.; }
            Event::Wall { x, y, v } => if v > 120. { self.sound.tap(v); self.fx.puff(x, y, 4., Puff { sp: 60., s: 4.5, life: 0.45, col: sky, ..p }); },
            Event::Power { x, y, g } => {
                self.powered = Some(Power { g, x, y, at: clock }); self.fx.text(x, (y - 64.).max(130.), &format!("{}!", GARDENERS[g].power), 24., 0xe8ff9a, 1.5); self.fx.ring(x, y, 0., 0xe8ff9a, true); self.sound.power(g); self.cheer = 1.5;
                self.fx.puff(x, y, 10., Puff { sp: 150., drag: 2.6, star: 0.6, s: 8., g: 0., col: &tone(PegKind::Power).glow, ..p }); self.fx.flourish(g, x, y);
            }
            Event::Extra => { self.fx.text(200., 160., "Extra drop!", 26., 0xaee9ff, 1.5); self.sound.chime(true); let x = 12. + g!().drops.min(10) as f64 * 13.5; self.fx.puff(x, 50., 16., Puff { sp: 80., star: 0.6, g: 30., col: sky, ..p }); }
            Event::Catch { x } => {
                let saved = clock - self.fired_at > 0.1 && g!().drops == 1 && g!().balls.is_empty();
                if saved { self.cheer = 2.; self.fx.puff(x, RIM_Y, 40., Puff { dir: UP, wide: 1.5, sp: 300., g: 330., drag: 0.9, star: 0.7, s: 10., life: 1.3, col: &GOLD, ..p }); }
                self.fx.puff(x, RIM_Y, 24., Puff { dir: UP, wide: 1.1, sp: 230., g: 340., drag: 0.8, s: 7., life: 1., col: sky, ..p });
                if saved { self.say("Saved! One more", 1.9); } else { self.fx.text(x, RIM_Y - 34., "Caught! Drop back", 20., 0xaee9ff, 1.4); }
                self.fx.burst(x, RIM_Y, PegKind::Sky, 14, 90.); self.sound.chime(true); self.squash = 1.;
            }
            Event::Mercy => self.fx.text(200., 330., "Missed everything. Have that one back.", 17., 0xffffff, 2.),
            Event::Lost { x } => { self.sound.lost(); if (x - g!().snail_x()).abs() < 74. && !g!().no_snail() { self.snub = 1.5; } }
            Event::Crack { p: i } => { let q = g!().pegs[i].p; self.sound.crack(); self.fx.ice(q.x, q.y); self.fx.text(q.x, q.y - 14., "Crack", 12., 0xdff4ff, 0.6); }
            Event::Hop { from, to } => { self.sound.hop(); for i in [from, to] { self.marks.hole[i] = clock; let (x, y) = (g!().holes[i].x, g!().holes[i].y); self.fx.ice(x, y); } }
            Event::Split { x, y, c } => { self.marks.prism[c] = clock; self.sound.split(); self.fx.text(x, y - 30., "Split!", 20., 0xe8d8ff, 1.); self.fx.ring(x, y, 0., 0xd8c0ff, true); self.fx.puff(x, y, 40., Puff { from: 8., sp: 230., g: 30., drag: 2.2, star: 0.5, s: 9., life: 1., col: &[0xff8ab0, 0xffd070, 0xa8f090, 0x70e4f0, 0xa0a8ff, 0xe098ff], ..p }); }
            Event::Bang { x, y, left } => { self.sound.bang(3 - left as i64); self.fx.jolt(4.); self.fx.puff(x, y, 34., Puff { from: 6., sp: 290., g: 60., drag: 2.4, star: 0.6, s: 10., life: 0.9, col: tint(10), ..p }); self.fx.burst(x, y, PegKind::Coral, if light { 4 } else { 12 }, 170.); for t in [0., -0.08] { self.fx.ring(x, y, t, 0xffe08a, true); } }
            Event::Echo { from, to } => {
                self.sound.echo(g!().chain);
                let (a, b) = (g!().pegs[from].p, g!().pegs[to].p);
                for i in 0..=7 { let u = i as f64 / 7.; self.fx.puff(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u, 2., Puff { sp: 12., g: 0., s: 7., life: 0.55 + i as f64 * 0.04, col: tint(9), ..p }); }
                self.fx.ring(b.x, b.y, -0.06, 0xc8a0ff, false);
            }
            Event::Ride { x, y, c } => { self.marks.cloud[c] = clock; self.sound.ride(); self.fx.puff(x, y + 4., 16., Puff { over: 40., sp: 60., g: -10., drag: 2., s: 9., life: 0.8, col: tint(8), ..p }); let n = self.tipped("rides"); if n < 3 { self.store.tips.insert("rides".into(), n + 1); self.hint("Click to let the drop fall", 3.); } }
            Event::Leave { x, y, c } => { self.marks.cloud[c] = clock; self.sound.leave(); self.hint("", 0.); self.fx.puff(x, y + 6., 12., Puff { over: 20., dir: DOWN, wide: 0.7, sp: 80., g: 60., drag: 1.6, s: 7., life: 0.7, col: tint(8), ..p }); }
            Event::Plip { x, y } => { self.sound.plip((x / 54.) as i64); self.fx.puff(x, y, 9., Puff { dir: UP, wide: 1.2, sp: 120., g: 300., s: 6., life: 0.6, col: tint(8), ..p }); }
            Event::Ripple { y } => for i in 0..10 { let x = 20. + i as f64 * 40.; self.fx.ring(x, y, -(x - 200.).abs() / 900., 0x9ff5ff, false); },
            Event::Bounce { x, y, c } => { self.marks.cap[c] = clock; self.sound.boing(); self.fx.burst(x, y, PegKind::Bonus, 5, 90.); self.fx.puff(x, y, 10., Puff { sp: 120., drag: 3., star: 0.4, s: 7., life: 0.7, col: &tone(PegKind::Bonus).glow, ..p }); }
            Event::Net { x } => { self.sound.boing(); self.fx.text(x, 640., "Springy moss!", 20., 0xc8ff8a, 1.4); self.fx.burst(x, 680., PegKind::Power, 12, 90.); self.fx.puff(x, 684., 26., Puff { over: 40., dir: UP, wide: 1.4, sp: 210., g: 160., col: &tone(PegKind::Power).glow, ..p }); }
            Event::Boss { x, y, .. } | Event::Free { x, y } => {
                let f = g!().level.boss.expect("a finale is on"); let left = f.n - g!().tally.boss;
                self.sound.boing(); self.sound.crack(); self.fx.jolt(3.); self.cheer = self.cheer.max(1.);
                self.fx.text(x, y - 50., &if left > 0 { format!("{left} to go") } else { f.done.into() }, if left > 0 { 18. } else { 26. }, 0xffe27a, 1.3);
                self.fx.puff(x, y, 26., Puff { from: 20., sp: 190., g: 120., drag: 1.6, star: 0.3, s: 8., life: 0.9, col: if f.who.is_some() { &[0xa06a44, 0xf0c8a0, 0x9bd860] } else { &[0x4a6ad0, 0xfdf8f0, 0xffd23a] }, ..p });
                if left == 0 {
                    self.sound.finale(); self.cheer = 5.; for t in [0., -0.12, -0.24] { self.fx.ring(x, y, t, 0xffe0a0, true); }
                    self.fx.puff(x, y, 80., Puff { sp: 320., drag: 2.2, g: 20., star: 0.7, s: 12., life: 1.6, col: &[GOLD, tone(PegKind::Coral).glow].concat(), ..p }); self.fx.burst(x, y, PegKind::Coral, if light { 20 } else { 50 }, 220.);
                }
            }
            Event::Pad { x } => { self.sound.boing(); self.fx.burst(x, 632., PegKind::Power, 8, 90.); self.fx.puff(x, 632., 12., Puff { dir: UP, wide: 2., sp: 130., g: 120., col: &tone(PegKind::Power).glow, ..p }); }
            Event::Clear { p: i } => { let q = g!().pegs[i]; self.fx.burst(q.p.x, q.p.y, q.kind, 5, 90.); self.sound.pop(0); }
            Event::Finale { p: i } => {
                let q = g!().pegs[i].p; let (x, y) = (q.x, q.y);
                self.marks.bloom = Some(clock); self.marks.pots = Some(clock); self.slow = if self.calm { 0.2 } else { 2.4 }; self.focus = (x, y); self.hold.k = if self.calm { 0. } else { 1. }; self.bloom_show = 3.4; self.banner = Some((if self.calm { -0.5 } else { -1. }, "Full bloom!"));
                self.sound.finale(); self.sound.duck(4.6); self.fx.jolt(5.); self.cheer = 6.; self.fx.ring(x, y, 0., 0xffffff, true); self.fx.burst(x, y, PegKind::Coral, if light { 34 } else { 80 }, 230.);
                self.fx.puff(x, y, 90., Puff { sp: 330., drag: 2.4, g: 10., star: 0.75, s: 12., life: 1.7, col: &[GOLD, tone(PegKind::Coral).glow].concat(), ..p }); for t in [-0.12, -0.26] { self.fx.ring(x, y, t, 0xffe0a0, true); }
            }
            Event::Pot { i, x, pts } => { self.marks.pot[i] = clock; self.fx.text(x, RIM_Y - 30., &format!("+{}", fmt(pts as f64)), 26., 0xffe27a, 2.); self.fx.burst(x, RIM_Y, PegKind::Bonus, 30, 150.); self.fx.puff(x, RIM_Y, 46., Puff { dir: UP, wide: 0.8, sp: 380., g: 380., drag: 0.7, star: 0.7, s: 10., life: 1.5, col: &[GOLD, tone(PegKind::Bonus).glow].concat(), ..p }); self.sound.chime(true); }
            Event::End { chain, shot, mut cleared } => {
                let phase = g!().phase;
                if chain == 0 || phase == Phase::Lost { self.gloom = if phase == Phase::Lost { 9. } else { 1.8 }; }
                cleared.sort_by(|a, b| self.marks.peg[*a].total_cmp(&self.marks.peg[*b]));
                let gap = 0.045f64.min(1.1 / cleared.len().max(1) as f64);
                self.pops.extend(cleared.iter().enumerate().map(|(i, p)| (*p, i, 0.12 + i as f64 * gap)));
                if chain >= 5 && phase == Phase::Aim { self.fx.text(200., 112., &format!("Shot {}", fmt(shot as f64)), 20., 0xfff4df, 1.6); }
                match phase {
                    Phase::Won => {
                        let g = self.game.as_ref().unwrap();
                        for (i, q) in g.pegs.iter().enumerate() { if !q.gone { self.marks.wave[i] = clock + 0.3 + (H - q.p.y) / 700. + (q.p.x - 200.).abs() / 900.; } }
                        let (finale, trial, wild, boss) = (g.finale, g.trial.is_some(), g.level.wild > 0, g.level.boss);
                        self.done_at = clock + if finale { 2.6 } else { 1.8 };
                        if finale && !wild { self.salute(); }
                        self.repeat = self.store.best(self.id).is_some();
                        if trial && !finale { self.banner = Some((0., boss.map_or("Nice drop!", |f| f.done))); if boss.is_none() { self.sound.finale(); } self.cheer = 4.; }
                        self.note_win();
                    }
                    Phase::Lost => {
                        let g = self.game.as_ref().unwrap();
                        self.done_at = clock + if g.trial.is_some() { 1.3 } else { 2.3 };
                        if g.trial.is_none() { for (i, q) in g.pegs.iter().filter(|q| q.kind == PegKind::Coral && !q.gone).take(14).enumerate() {
                            self.fx.ring(q.p.x, q.p.y, i as f64 * -0.06, 0xffd0a8, true);
                            for k in 0..3 { let f = k as f64; self.fx.text(q.p.x + 9. + f * 6., q.p.y - 11. - f * 9., "z", 13. + f * 3., 0xe8f0ff, 1.5); if let Some(w) = self.fx.words.last_mut() { w.t = i as f64 * -0.05 - f * 0.28; } }
                        } }
                        if !g.level.duel { self.store.resume = None; *self.store.fails.entry(self.id.into()).or_insert(0) += 1; self.store.keep(); }
                    }
                    _ if self.waiting() => self.done_at = clock + 1.,
                    _ => { self.save(); if self.g().drops == 1 { if self.headline.is_none() { self.hint("Last drop", 2.); } } else if self.g().trial.is_none() { self.teach(); } }
                }
            }
        }
    }

    /// What the powers leave in the air while they last.
    fn linger(&mut self, dv: f64) {
        for b in self.g().balls.clone() {
            let p = PUFF;
            let tint = |g: usize| &GARDENERS[g].tint[..];
            if b.pull > 0. && self.random() < dv * 40. {
                let near = self.g().pegs.iter().filter(|p| p.kind == PegKind::Coral && !p.lit && !p.gone).map(|p| ((p.p.x - b.x).hypot(p.p.y - b.y), p.p)).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((n, q)) = near { self.fx.puff(q.x, q.y, 1., Puff { dir: Some((b.y - q.y).atan2(b.x - q.x)), wide: 0.2, sp: (n * 1.4).min(260.), g: 0., drag: 0.3, s: 7., star: 0.5, life: 0.7, col: tint(1), ..p }); }
            }
            if b.stone > 0 && self.random() < dv * 34. { self.fx.puff(b.x, b.y, 1., Puff { over: 9., sp: 30., g: 240., s: 6., life: 0.6, col: tint(2), ..p }); }
            if b.bang > 0 && self.random() < dv * 60. { self.fx.puff(b.x, b.y - 6., 1., Puff { over: 4., dir: UP, wide: 1.6, sp: 120., g: 160., s: 5., star: 0.7, life: 0.45, col: tint(10), ..p }); }
            if b.lift && self.random() < dv * 70. { self.fx.puff(b.x, b.y + 12., 1., Puff { over: 26., dir: DOWN, wide: 0.5, sp: 150., g: -40., s: 7., star: 0.25, life: 0.7, col: tint(5), ..p }); }
            if b.big > 0. && self.random() < dv * 40. { self.fx.puff(b.x, b.y, 1., Puff { from: 14., over: 8., sp: 30., g: 190., s: 7., life: 0.7, col: tint(7), ..p }); }
        }
    }

    /// Moves the garden on by `real` seconds.
    pub fn advance(&mut self, real: f64) {
        let shot = if !self.calm && (self.g().phase == Phase::Fly || self.slow > 0.) { self.staging(real) } else { None };
        let mut rate = if self.fast && !self.g().finale { 2.6 } else { 1. };
        let (mut want, mut fx, mut fy, mut k) = (1., 200., 350., 0.);
        if let Some(s) = &shot { (want, fx, fy, k) = (s.want, s.fx, s.fy, s.k); if !s.quick { rate = s.rate; } (self.hold.x, self.hold.y) = s.at.unwrap_or((fx, fy)); }
        self.hold.k += (k - self.hold.k) * (1. - (-real * 8.).exp());
        self.flow += (rate.clamp(0.24, 1.) - self.flow) * (1. - (-real * 14.).exp());
        if rate >= 1. { self.flow = self.flow.max(0.8); }
        self.slow = (self.slow - real).max(0.); self.clock += real;
        let (e, hw, hh) = (1. - (-real * 7.).exp(), 200. / want, 350. / want);
        let c = &mut self.cam;
        c[2] += (want - c[2]) * e; c[0] += (fx.min(W - hw).max(hw) - c[0]) * e; c[1] += (fy.min(H - hh).max(hh) - c[1]) * e;
        self.acc = (self.acc + real * rate).min(0.15);
        self.sound.hush(rate < 0.6);
        while self.acc >= DT {
            self.acc -= DT;
            let g = self.game.as_mut().unwrap();
            self.before.clear(); self.before.extend(g.balls.iter().map(|b| (b.id, b.x, b.y)));
            g.step();
            for e in std::mem::take(&mut g.events) { self.react(e); }
        }
        let (d, dv, skin) = (real, real * self.flow, &DROPS[self.store.drop]);
        let (balls, last) = (self.g().balls.clone(), self.last_drop());
        if let (Some(s), Some(b)) = (skin.sparks, balls.first()) { if self.random() < real * 16. { self.fx.burst(b.x, b.y, s, 1, 18.); } }
        let down = |v: &mut f64, by: f64| *v = (*v - by).max(0.);
        down(&mut self.kick, d * 6.); down(&mut self.cheer, d); down(&mut self.gloom, d); down(&mut self.snub, d); down(&mut self.squash, d * 4.);
        if !self.rockets.is_empty() { self.launch(d); }
        let due = self.g().score as f64 - self.owed;
        self.shown += (due - self.shown) * (d * 9.).min(1.);
        if (due - self.shown).abs() < 1. { self.shown = due; }
        if !self.calm {
            for b in &balls { if self.random() < dv * if last { 60. } else { 34. } { let c = [skin.trail, 0xffffff]; let gold = last || self.g().glowing; self.fx.puff(b.x, b.y, 1., Puff { over: 6., sp: 16., g: 34., s: if last { 6. } else { 4.4 }, life: 0.7, star: if last { 0.5 } else { 0. }, col: if gold { &GOLD } else { &c }, ..PUFF }); } }
            self.linger(dv);
        }
        self.bloom_show -= real;
        if self.bloom_show > 0. && self.g().finale && self.random() < real * 26. { let x = self.random() * W; self.fx.puff(x, 660., 2., Puff { over: 60., dir: UP, wide: 0.5, sp: 120., g: -16., drag: 0.5, s: 7., star: 0.35, life: 2.4, col: &[GOLD, tone(PegKind::Power).glow].concat(), ..PUFF }); } // fireflies leave the grass
        self.fx.step(d, dv);
        for i in 0..self.pops.len() { self.pops[i].2 -= d; let (p, n, t) = self.pops[i]; if t <= 0. { let q = self.g().pegs[p]; self.fx.burst(q.p.x, q.p.y, q.kind, 5, 70.); self.fx.puff(q.p.x, q.p.y, 5., Puff { sp: 60., g: -50., life: 1., star: 0.3, col: &tone(q.kind).glow, ..PUFF }); self.sound.pop(n as i64); } }
        self.pops.retain(|q| q.2 > 0.);
        if let Some(h) = &mut self.headline { h.t += d; if h.t >= h.life { self.headline = None; } }
        if let Some(b) = &mut self.banner { b.0 += d; }
        if self.g().phase == Phase::Won && self.random() < 30. * d { self.fx.confetti(); }
        if self.done_at > 0. && self.clock >= self.done_at { self.done_at = 0.; self.done_shown = true; self.result(); }
    }

    // ---------- one frame ----------
    /// The field's place in the window, without the camera.
    pub(crate) fn field(&self) -> Place { let s = (self.area.w / 400.).min(self.area.h / 700.); Place { k: s, x: self.area.x + (self.area.w - 400. * s) / 2., y: self.area.y + (self.area.h - 700. * s) / 2. } }
    fn through_camera(&self, jolt: [f64; 2]) -> Place { let (f, [x, y, z]) = (self.field(), self.cam); let s = f.k as f64; Place { k: (s * z) as f32, x: f.x + ((200. - x * z + jolt[0]) * s) as f32, y: f.y + ((350. - y * z + jolt[1]) * s) as f32 } }
    /// Menus and cards: units like a web page's, scaled with the window.
    pub(crate) fn page(&self) -> Place { Place { k: self.u, x: 0., y: 0. } }

    pub fn frame(&mut self, stage: &mut Stage, w: u32, h: u32, mut input: Input, keys: &Keys, real: f64, target: &wgpu::TextureView) {
        if std::mem::take(&mut self.new_detail) { self.step = 0; (self.spent, self.frames) = (0., 0); self.detail(stage); }
        self.pace(stage, real);
        let real = real.min(0.05);
        let (wf, hf) = (w as f32, h as f32);
        self.u = if self.touch { self.density.min(wf / 340.).min(hf / 600.) } else { (wf / 1000.).min(hf / 720.).max(0.7) };
        // on a computer, a window that is much taller than wide gets a frame of colour above and below
        let tall = if self.touch { hf } else { hf.min(wf * 0.95) };
        self.area = rect(0., ((hf - tall) / 2.).round(), wf, tall.round());
        self.wipe = (self.wipe - real).max(0.);
        let clear = self.dialog.is_none();
        self.keys(keys, real);
        // a click made just before a card opened isn't meant for the card
        if clear && self.dialog.is_some() { (input.pressed, input.released) = (false, false); }
        let mouse = input.mouse;
        self.ui.begin(wf, hf, input);
        self.mouse(mouse);
        self.tell(real);
        match self.screen {
            Screen::Menu => { self.clock = if self.calm { 1. } else { self.clock + real }; self.menu_step(real); self.news(); }
            Screen::Game => {
                if self.editing.is_some() { self.clock += real; self.fx.step(real, real); self.cam[1] = 350. + self.edit_lift(); }
                if !self.paused || self.done_shown && self.g().phase == Phase::Won { self.advance(real); }
            }
        }
        self.scene(stage, real);
        let shade = crate::art::WORLDS[self.world].1;
        self.ui.at = Place { k: 1., x: 0., y: 0. };
        if self.area.y > 0. { self.ui.fill(rect(0., 0., wf, hf), 0., rgb(shade).mix(rgb(0x0e1230), 0.6)); }
        self.ui.image(Pic::Scene, self.area, [0., 0., 1., 1.], -1., WHITE, 0.);
        if self.screen == Screen::Game && self.hud { self.overlay(); }
        self.ui.at = self.page();
        match self.screen { Screen::Menu => { self.ui.muted = self.dialog.is_some(); self.draw_menu(stage); self.ui.muted = false; } Screen::Game => { if self.editing.is_some() { self.ui.muted = self.dialog.is_some(); self.draw_tools(); self.ui.muted = false; } } }
        self.ui.at = self.page();
        self.draw_hint();
        self.ui.at = self.page();
        if self.dialog.is_some() { self.draw_dialog(stage, real); }
        self.draw_note();
        if self.wipe > 0. && !self.calm { self.ui.at = Place { k: 1., x: 0., y: 0. }; let u = (self.wipe / 0.45) as f32; self.ui.fill(rect(0., 0., wf, hf), 0., rgba(0x0e2f3a, u * u)); }
        self.ui.end(&stage.gpu, target);
    }
    /// The 3D picture, drawn less often when nothing is moving.
    fn scene(&mut self, stage: &mut Stage, real: f64) {
        let size = [self.area.w, self.area.h].map(|v| ((v * self.sharp()).round() as u32).max(8));
        let key = [size[0], size[1], self.step, self.store.light as u32 + self.store.bare as u32];
        if self.scene.as_ref().is_none_or(|s| s.1 != key) {
            let t = crate::gpu::texture(&stage.gpu.device, size[0], size[1], stage.gpu.format, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
            let v = t.create_view(&Default::default());
            self.ui.hold(&stage.gpu, Pic::Scene, &v); self.scene = Some((v, key)); stage.resize(size[0], size[1]); self.resting = 0;
        }
        let covered = self.screen == Screen::Menu && self.menu.hero_low(self.u) < -40.;
        let idle = self.screen == Screen::Game && self.paused && self.editing.is_none() && !(self.done_shown && self.g().phase == Phase::Won);
        self.resting = if covered || idle { self.resting + 1 } else { 0 };
        if self.resting > 3 && (covered || self.resting % 6 != 0) { return; }
        // between two steps of the rules a drop is shown part of the way, so it glides on any screen
        let saved = self.game.as_mut().map(|g| {
            let u = self.acc / DT; let old = g.balls.clone();
            for b in &mut g.balls { if let Some(q) = self.before.iter().find(|q| q.0 == b.id) { if (q.1 - b.x).hypot(q.2 - b.y) < 12. { b.x = q.1 + (b.x - q.1) * u; b.y = q.2 + (b.y - q.2) * u; } } }
            old });
        let menu = self.screen == Screen::Menu;
        let jolt = std::array::from_fn(|_| (self.fx.n() - 0.5) * self.fx.shake);
        self.jolted = jolt;
        let pops: Vec<usize> = self.pops.iter().map(|q| q.0).collect();
        let grown = if menu { self.store.grown() } else { vec![] };
        let tilt = if self.calm || self.ui.input.mouse[0] < 0. { 0. } else { self.ui.input.mouse[0] / self.area.w.max(1.) * 2. - 1. };
        let hero = menu.then(|| self.menu.hero(self.u).map(|v| v * self.sharp())).map(|h| [h[0], h[1] - self.area.y * self.sharp(), h[2]]);
        stage.draw(&View { game: self.game.as_ref().filter(|_| !menu), marks: &self.marks, world: self.world, hour: if menu { 0 } else { self.id.hour() }, clock: self.clock, dt: (real * if idle { 6. } else { 1. }) as f32, cam: self.cam, jolt, angle: self.angle, kick: self.kick as f32, cheer: self.cheer as f32, squash: self.squash as f32, gloom: self.gloom > 0., snub: self.snub > 0., tilt, powered: self.powered, hit: self.hit,
            petals: &self.fx.petals, sparks: &self.fx.sparks, pops: &pops, drop: &DROPS[self.store.drop], calm: self.calm, hero, grown: &grown }, &self.scene.as_ref().unwrap().0);
        self.shown_balls = self.game.as_ref().map_or(vec![], |g| g.balls.clone());
        if let (Some(g), Some(b)) = (&mut self.game, saved) { g.balls = b; }
    }

    // ---------- controls ----------
    fn aim(&mut self, p: [f32; 2]) {
        let (x, y) = (p[0] as f64, p[1] as f64);
        if y <= ORIGIN.1 + 6. { return; }
        if let Some((fx, fy, a)) = self.fine { if (x - fx).hypot(y - fy) < 85. { self.angle = (a + (x - fx) * 0.0016).clamp(-MAX_AIM, MAX_AIM); return; } self.fine = None; self.still = None; }
        if self.still.is_none_or(|s| (x - s.0).hypot(y - s.1) > 5.) { self.still = Some((x, y, self.clock)); }
        self.angle = aim_at(x, y);
    }
    /// Hold still for a moment and aiming turns fine: small moves then turn the flower a quarter as much, until the mouse travels far.
    fn steady(&mut self) {
        let Some((x, y, at)) = self.still.filter(|_| self.aiming && self.fine.is_none()) else { return };
        if self.clock - at <= 0.45 { return; }
        self.fine = Some((x, y, self.angle)); self.sound.tap(500.);
        let n = self.tipped("fine");
        if n < 2 { self.store.tips.insert("fine".into(), n + 1); self.store.keep(); self.hint("Fine aim: small moves now turn it gently", 2.6); }
    }
    fn mouse(&mut self, at: [f32; 2]) {
        let i = self.ui.input.clone();
        if self.screen != Screen::Game { return; }
        let p = self.field().back(at);
        if self.editing.is_some() { let p = self.through_camera([0.; 2]).back(at); if self.dialog.is_none() { self.edit_mouse(p, &i); } return; }
        if self.paused || self.dialog.is_some() { self.aiming = false; self.fast = false; self.last_mouse = at; return; }
        let phase = self.g().phase;
        let on_pause = self.pause_box().holds(p);
        let moved = (at[0] - self.last_mouse[0]).hypot(at[1] - self.last_mouse[1]) > 0.5;
        self.last_mouse = at;
        if phase == Phase::Aim && moved { self.moved = true; self.aim(p); }
        if i.wheel != 0. && phase == Phase::Aim { self.moved = true; self.angle = (self.angle + i.wheel as f64 * 0.004).clamp(-MAX_AIM, MAX_AIM); }
        if i.pressed && !on_pause {
            if phase == Phase::Aim { self.aiming = true; self.moved = true; self.fine = None; self.still = None; self.aim(p); }
            else if phase == Phase::Won && !self.rockets.is_empty() { self.rockets.clear(); self.owed = 0.; self.done_at = self.clock; }
            else if !self.game.as_mut().unwrap().let_go() { self.fast = true; }
        }
        if i.released {
            self.fast = false;
            if self.aiming { self.aiming = false; if phase == Phase::Aim && self.done_at == 0. && p[1] as f64 > ORIGIN.1 + 6. { self.fine = None; self.still = None; let a = self.angle; self.game.as_mut().unwrap().fire(a); } }
        }
        if !i.down { self.aiming = false; self.fast = false; } // also when a touch is taken away by the system
        self.steady();
    }
    fn keys(&mut self, k: &Keys, real: f64) {
        for key in &k.hit { match key {
            Key::Pause => { if self.dialog.is_some() { self.escape(); } else if self.editing.is_some() { self.finish_edit(); } else if self.screen == Screen::Game { self.pause(); } }
            Key::Undo if self.editing.is_some() && self.dialog.is_none() => self.undo(),
            Key::Copy | Key::Paste | Key::Letter(_) | Key::Erase => self.typed(key),
            Key::Drop if self.screen == Screen::Game && !self.paused && self.dialog.is_none() => { let (a, free) = (self.angle, self.done_at == 0.); let g = self.game.as_mut().unwrap(); if !g.let_go() && free && g.phase == Phase::Aim { g.fire(a); } }
            Key::Left | Key::Right if self.can_aim() => { self.held = 0.; self.turn(if *key == Key::Left { -1. } else { 1. } * if k.fine { 0.003 } else { 0.02 }); }
            _ => {}
        } }
        let way = k.right as i32 - k.left as i32;
        self.held = if way == 0 { 0. } else { self.held + real };
        if self.held > 0.25 && self.can_aim() { self.turn(way as f64 * real * if k.fine { 0.09 } else { 0.6 }); }
    }
    fn can_aim(&self) -> bool { self.screen == Screen::Game && !self.paused && self.editing.is_none() && self.dialog.is_none() && self.g().phase == Phase::Aim }
    fn turn(&mut self, by: f64) { self.moved = true; self.angle = (self.angle + by).clamp(-MAX_AIM, MAX_AIM); }
    /// Back on a phone: out of a card, a garden or the planting. False on the title page, where there is nothing left to leave but the game.
    pub fn back(&mut self) -> bool {
        if self.dialog.is_none() && self.screen == Screen::Menu { return false; }
        self.keys(&Keys { hit: vec![Key::Pause], ..Default::default() }, 0.);
        true
    }
    /// The window lost or regained the player's attention.
    pub fn attend(&mut self, here: bool) { self.sound.sleep(!here); if here { self.update.look(false); } if !here && self.screen == Screen::Game { self.pause(); } }

    // ---------- drawing over the garden ----------
    fn pause_box(&self) -> Rect { if self.touch { rect(350., 5., 44., 44.) } else { rect(356., 8., 38., 38.) } }
    fn tell(&mut self, d: f64) {
        self.hint.1 -= d;
        self.hint.2 = (self.hint.2 + if self.hint.1 > 0. { 1. } else { -1. } * d as f32 * 4.).clamp(0., 1.);
        self.note.1 -= d;
        if self.note.1 <= -0.3 && !self.noted.is_empty() { self.note = (self.noted.remove(0), 3.2); self.sound.pop(6); }
    }
    fn draw_hint(&mut self) {
        let (u, f) = (self.u, self.field());
        let ui = &mut self.ui;
        let vw = ui.size[0] / u;
        ui.at = Place { k: u, x: 0., y: 0. };
        if self.hint.2 > 0. && self.screen == Screen::Game {
            ui.alpha = self.hint.2;
            let lines = ui.wrap(&self.hint.0, 17., Weight::Bold, 284., true);
            let wide = lines.iter().map(|l| ui.width(l, 17., Weight::Bold)).fold(0., f32::max) + 36.;
            let r = rect(vw / 2. - wide / 2., (f.y + 556. * f.k) / u, wide, lines.len() as f32 * 23.8 + 18.);
            ui.fill(r, 16., CREAM);
            for (i, l) in lines.iter().enumerate() { let y = r.y + 10. + i as f32 * 23.8 + ui.stand(17., 23.8); ui.text(l, vw / 2., y, 17., Weight::Bold, crate::ui::INK, Side::Middle); }
        }
        ui.alpha = 1.;
    }
    fn draw_note(&mut self) {
        let (u, t, low) = (self.u, self.note.1 as f32, self.safe[1] / self.u);
        let ui = &mut self.ui;
        let (vw, vh) = (ui.size[0] / u, ui.size[1] / u);
        ui.at = Place { k: u, x: 0., y: 0. };
        if t > 0. {
            let k = ((3.2 - t) / 0.35).min(t / 0.35).clamp(0., 1.);
            ui.alpha = k;
            let wide = ui.width(&self.note.0, 17., Weight::Heavy) + 36.;
            let r = rect(vw / 2. - wide / 2., vh - 54. - low + (1. - k) * 80., wide, 40.);
            ui.fill(r, 16., crate::ui::GOLD);
            let y = r.y + 9. + ui.stand(17., 23.8);
            ui.text(&self.note.0, vw / 2., y, 17., Weight::Heavy, crate::ui::INK, Side::Middle);
        }
        ui.alpha = 1.;
    }
    /// Big words that spring up letter by letter, then ripple.
    fn letters(ui: &mut Ui, s: &str, y: f64, size: f64, t: f64) {
        ui.letters(s, 200., y as f32, size as f32, 0.22, |i| {
            let u = (t - i as f64 * 0.045) / 0.42;
            if u <= 0. { return None; }
            let k = if u >= 1. { 1. } else { 1. + 2.2 * (u - 1.).powi(3) + 1.2 * (u - 1.).powi(2) };
            Some((k as f32, if u >= 1. { -(t * 5. - i as f64 * 0.5).sin().max(0.) * 5. } else { (1. - k) * 34. } as f32))
        });
    }
    fn overlay(&mut self) {
        let (field, view) = (self.field(), self.through_camera(self.jolted));
        let (clock, z) = (self.clock, self.cam[2]);
        self.ui.at = view;
        let phase = self.g().phase;
        // the first shot ever: a ghost of the mouse shows how
        let demo = phase == Phase::Aim && !self.paused && self.g().shots == 0 && self.tipped("aim") == 0 && self.id == Id::Stock(0) && !self.moved && self.editing.is_none();
        if demo {
            let u = clock * 0.28 % 1.;
            let e = if u < 0.7 { (1. - ((u / 0.55).min(1.) * std::f64::consts::PI).cos()) / 2. } else { 1. };
            let (x, y) = (110. + e * 175., 470. - (e * std::f64::consts::PI).sin() * 26.);
            let a = (u * 8.).min((1. - u) * 6.).clamp(0., 1.) as f32;
            if u > 0.06 && u < 0.7 { self.angle = aim_at(x, y); }
            for p in &self.game.as_ref().unwrap().pegs { if p.kind == PegKind::Coral { let q = (clock * 0.9 + p.p.x / 400.) % 1.; let r = (10. + q * 12.) as f32; self.ui.ring(p.p.x as f32, p.p.y as f32, r, r, 0., 2.2, rgba(0xffffff, (1. - q) as f32 * 0.9)); } }
            let c = ((u - 0.7) / 0.2) as f32;
            if (0. ..1.).contains(&c) { self.ui.ring(x as f32, y as f32, 6. + c * 20., 6. + c * 20., 0., 3., rgba(0xffffff, 1. - c)); }
            self.ui.icon(Icon::Pointer, rect(x as f32 - 7., y as f32 - 4., 40., 40.), rgba(0xffffff, a));
        }
        let g = self.game.as_ref().unwrap();
        if self.store.marks && self.editing.is_none() { for p in g.pegs.iter().filter(|p| p.kind == PegKind::Coral && !p.gone && !p.lit) { for (c, w) in [(rgba(0x1e0e2e, 0.8), 4.2), (WHITE, 2.)] { let h = p.h as f32; self.ui.ring(p.p.x as f32, p.p.y as f32, if h > 0. { h + 7. } else { 14. }, if h > 0. { 9.5 } else { 14. }, p.p.a as f32, w, c); } } }
        if phase == Phase::Aim && !self.paused && self.editing.is_none() { // where the drop will go
            let still = |p: &crate::game::Place| p.m.is_none();
            let fixed = g.pegs.iter().all(|p| still(&p.p)) && g.caps.iter().all(|c| still(&c.p)) && g.clouds.is_empty() && g.prisms.iter().all(still);
            if !fixed || self.preview.as_ref().is_none_or(|p| p.0 != self.angle) { self.preview = Some((self.angle, g.trace(self.angle, 260., if matches!(self.id, Id::Stock(0..=2)) { 70. } else { 0. }))); }
            let (slide, ink) = (if self.calm { 0. } else { (clock * 5. % 1.) as f32 }, if self.fine.is_some() { rgb(0xffe27a) } else { WHITE });
            let t = &self.preview.as_ref().unwrap().1;
            let n = t.pts.len();
            for i in 3..n.saturating_sub(1) {
                let ((x0, y0), (x1, y1), f) = (t.pts[i], t.pts[i + 1], i as f32 / n as f32);
                let (x, y, k) = (x0 as f32 + (x1 - x0) as f32 * slide, y0 as f32 + (y1 - y0) as f32 * slide, 1. - f * 0.3);
                self.ui.alpha = (0.98 - f * 0.45) * if i == 3 { slide } else { 1. };
                self.ui.oval(x, y, 3.7 * k, 3.7 * k, 0., rgba(0x14143c, 0.5)); self.ui.oval(x, y, 2.5 * k, 2.5 * k, 0., ink);
            }
            self.ui.alpha = 1.;
            if let Some(i) = t.hit { let (x, y) = (t.pts[i].0 as f32, t.pts[i].1 as f32); self.ui.ring(x, y, 6.5, 6.5, 0., 3.4, rgba(0x14143c, 0.5)); self.ui.ring(x, y, 6.5, 6.5, 0., 1.7, ink); if !self.calm { let u = (clock * 1.3 % 1.) as f32; self.ui.ring(x, y, 6.5 + u * 9., 6.5 + u * 9., 0., 1.4, ink.fade(1. - u)); } }
        }
        if g.pad > 0 { self.ui.label(&format!("×{}", g.pad), 200., 642., 14., Weight::Heavy, WHITE, Side::Middle); }
        if let Some(q) = self.duel.as_ref().filter(|_| g.level.duel && z < 1.05) { self.ui.label(&format!("Player {}", q.who + 1), 322., 78., 16., Weight::Bold, rgb(0xffe27a), Side::Middle); self.ui.label(&format!("Player {}: {}", 2 - q.who, fmt(q.other.score as f64)), 322., 95., 13., Weight::Bold, WHITE, Side::Middle); }
        if let Some(q) = g.level.dare.filter(|_| z < 1.05) { self.ui.label(&format!("Beat {}", fmt(q.score as f64)), 322., 78., 15., Weight::Bold, rgb(0xffe27a), Side::Middle); }
        if let Some(t) = g.trial.filter(|t| z < 1.05 && t.goal != Goal::Clear) {
            let n = if phase == Phase::Fly || matches!(t.goal, Goal::Catch | Goal::Boss) { g.live().get(t.goal) } else { g.tally.get(t.goal).min(t.n) };
            self.ui.label(&format!("{} of {}", fmt(n as f64), fmt(t.n as f64)), 314., 58., 15., Weight::Bold, rgb(0xffe27a), Side::Middle);
        }
        if let Some(f) = g.level.boss.filter(|_| g.boss_up() && z < 1.05) { // the hits still needed, as beads over the target
            let ((x, y), left) = (g.boss_at(), f.n - g.tally.boss);
            for i in 0..f.n { let (x, y) = (x as f32 + (i as f32 - (f.n - 1) as f32 / 2.) * 11., (y as f32 - 45.).max(128.)); self.ui.oval(x, y, 5., 5., 0., rgba(0x140828, 0.75)); self.ui.oval(x, y, 3.4, 3.4, 0., if i < left { rgb(0xff8a5a) } else { rgba(0xfff4df, 0.27) }); }
        }
        if g.finale { let u = ((clock - self.marks.pots.unwrap_or(clock)) * 2.).min(1.) as f32; for (i, v) in POTS.iter().enumerate() { self.ui.alpha = u; self.ui.label(&format!("{}k", v / 1000), i as f32 * 80. + 40., 672., 17., Weight::Heavy, WHITE, Side::Middle); } self.ui.alpha = 1.; }
        // everything but the drop or the bud falls into shade
        if self.hold.k > 0.01 { self.ui.spotlight(self.hold.x as f32, self.hold.y as f32, 34., 250., rgba(0x0c0628, self.hold.k as f32)); }
        if let Some(b) = self.marks.bloom.filter(|_| !self.calm) { let u = ((clock - b) / 0.5) as f32; if u < 1. { self.ui.glow(self.focus.0 as f32, self.focus.1 as f32, 40. + u * 210., rgba(0xfffae1, 0.85 * (1. - u)), rgba(0xffcd8c, 0.4 * (1. - u))); } }
        // a thin ring keeps the drop easy to follow over any garden; close up, the bead speaks for itself
        let ringed = (1. - ((z - 1.12) / 0.4).clamp(0., 1.)) as f32;
        for b in &self.shown_balls { let r = b.radius() as f32 + 1.1; self.ui.alpha = ringed.max(0.4); self.ui.ring(b.x as f32, b.y as f32, r, r, 0., 3.2 * ringed + 0.01, rgba(0x101854, 0.5)); self.ui.ring(b.x as f32, b.y as f32, r, r, 0., 0.7 + 0.8 * ringed, WHITE); }
        self.ui.alpha = 1.;
        self.fx.draw_rings(&mut self.ui); self.fx.draw_words(&mut self.ui);

        // the score and the pause button sit above the camera
        if self.editing.is_some() { self.draw_edit(); return; }
        self.ui.at = field;
        if z < 1.05 {
            let (g, ui) = (self.game.as_ref().unwrap(), &mut self.ui);
            ui.label(&fmt(self.shown), 14., 32., 25., Weight::Heavy, CREAM, Side::Left);
            let n = if phase == Phase::Won && g.level.wild == 0 { self.rockets.iter().filter(|q| q.t < 0.).count() as i32 } else { g.drops };
            for i in 0..n.min(10) { ui.icon(Icon::Dew, rect(13. + i as f32 * 13.5, 43., 14., 14.), WHITE); }
            if n > 10 { ui.label(&format!("+{}", n - 10), 156., 55., 14., Weight::Heavy, WHITE, Side::Left); }
            if n == 0 && phase == Phase::Fly { ui.label("Last drop", 14., 55., 14., Weight::Bold, WHITE, Side::Left); }
            if phase == Phase::Fly && !g.finale && g.chain > 0 { // running total and the way to an extra drop
                let w = ui.label(&fmt(g.shot as f64), 14., 78., 15., Weight::Heavy, rgb(0xffe27a), Side::Left);
                ui.label(&format!("{}{}", count(g.chain, "bud", "buds"), if g.glowing { ", double" } else { "" }), 20. + w, 78., 13., Weight::Bold, WHITE, Side::Left);
                if let Some(to) = EXTRA_AT.get(g.extra) {
                    let from = if g.extra > 0 { EXTRA_AT[g.extra - 1] } else { 0 };
                    ui.fill(rect(14., 84., 104., 6.), 3., rgba(0x140828, 0.4));
                    ui.fill(rect(14., 84., (104. * ((g.shot - from) as f32 / (to - from) as f32).clamp(0., 1.)).max(6.), 6.), 3., rgb(0x7fdcff));
                    ui.icon(Icon::Dew, rect(120.5, 80.5, 13., 13.), WHITE);
                }
            }
            ui.icon(Icon::Bud, rect(282., 6., 40., 40.), WHITE);
            ui.label(&g.coral_left().to_string(), 314., 33., 21., Weight::Heavy, CREAM, Side::Left);
            if g.mult() > 1 && g.trial.is_none_or(|t| t.goal == Goal::Clear) { ui.label(&format!("×{}", g.mult()), 314., 58., 19., Weight::Heavy, rgb(0xffe27a), Side::Left); }
        }
        let b = self.pause_box();
        self.ui.muted = self.dialog.is_some();
        let (hit, dy) = self.ui.plate(b, 14., rgba(0x0a0a28, 0.35), true, true);
        for x in [-5., 5.] { self.ui.fill(rect(b.cx() + x - 1.9, b.cy() - 8. + dy, 3.8, 16.), 1.9, CREAM); }
        self.ui.muted = false;
        if !self.paused {
            if let Some(h) = &self.headline { self.ui.alpha = ((1. - h.t / h.life) * 4.).min(1.) as f32; if self.calm { self.ui.label(&h.s, 200., h.y as f32, 40., Weight::Heavy, rgb(0xffe7a0), Side::Middle); } else { Self::letters(&mut self.ui, &h.s, h.y, h.size, h.t * 1.3); } self.ui.alpha = 1.; }
        }
        if let Some((t, s)) = self.banner.filter(|b| b.0 > 0. && !self.done_shown) { if self.calm { self.ui.label(s, 200., 250., 58., Weight::Heavy, CREAM, Side::Middle); } else { Self::letters(&mut self.ui, s, 250., 56., t); } }
        if hit { self.pause(); }
    }
}
