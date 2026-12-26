//! "My gardens": planting a garden of your own.
use crate::art::WORLDS;
use crate::game::{Game, PegKind};
use crate::mine::{reach, Item, Plot, Tool, LEAST, LOW, TOP};
use crate::play::App;
use crate::save::Id;
use crate::screens::{Act, Dialog, Part};
use crate::ui::{rect, rgb, rgba, Icon, Input, Side, Weight, CORAL, CREAM, GOLD, INK, WHITE};
use std::f64::consts::PI;

pub struct Editing { slot: usize, plot: Plot, undo: Vec<Plot>, /** None rubs out */ tool: Option<Tool>, mirror: bool, /** the garden before this stroke */ from: Option<Plot>, last: Option<(f64, f64)>, drew: bool, coral: usize }
const TOOLS: [(Option<Tool>, &str); 9] = [(Some(Tool::Bud), "Bud"), (Some(Tool::Petal), "Petal"), (Some(Tool::Mushroom), "Mushroom"), (Some(Tool::Crystal), "Crystal"), (Some(Tool::Burrow), "Burrows"), (Some(Tool::Tumbler), "Tumbler"), (Some(Tool::Cloud), "Cloud"), (Some(Tool::String), "String"), (None, "Rub out")];

impl App {
    pub(crate) fn edit(&mut self, slot: usize) {
        let plot = self.store.plot(slot).unwrap_or(Plot { w: slot * 3 % 10, items: vec![] });
        let empty = plot.items.is_empty();
        let id = Id::Mine(slot);
        self.show(id, Game::new(plot.level(""), 0, 1));
        self.editing = Some(Editing { slot, plot, undo: vec![], tool: Some(Tool::Bud), mirror: true, from: None, last: None, drew: false, coral: 0 });
        self.board();
        if empty { self.hint("Click to plant a bud, or draw a line of them.", 5.); }
    }
    /// Lays the garden out afresh after a change.
    fn board(&mut self) {
        let e = self.editing.as_mut().unwrap();
        let mut g = Game::new(e.plot.level(""), 0, 1);
        e.coral = g.coral_total;
        for p in &mut g.pegs { p.kind = PegKind::Sky; }
        self.put_down(g);
    }
    fn put(&mut self, k: Tool, x: f64, y: f64, a: f64) -> bool {
        let e = self.editing.as_mut().unwrap();
        let Some(n) = e.plot.add(Item { k, x, y, a }, e.mirror) else { return false };
        let buds = n.buds() as i64;
        e.plot = n; self.board(); self.sound.pop(buds % 8);
        true
    }
    fn rub(&mut self, x: f64, y: f64) { let e = self.editing.as_mut().unwrap(); if let Some(n) = e.plot.erase(x, y, e.mirror) { e.plot = n; self.board(); self.sound.tap(320.); } }

    pub(crate) fn edit_mouse(&mut self, p: [f32; 2], i: &Input) {
        let (x, y) = (p[0] as f64, p[1] as f64);
        if i.pressed && !self.on_tools() && (0. ..400.).contains(&x) && y > TOP - 10. && y < LOW + 14. { self.touch(x, y); }
        if i.down || i.released { self.pull(x, y); } // a quick stroke can end before the next picture
        if i.released || !i.down && self.editing.as_ref().is_some_and(|e| e.last.is_some()) { self.lift(); }
    }
    /// On an upright phone the tools lie across the foot of the screen. Their height, in page units.
    fn tray(&self) -> Option<f32> { (self.touch && self.ui.size[0] < 700. * self.u).then(|| 8. + 2. * 54. + 52. + 10. + self.safe[1] / self.u) }
    fn on_tools(&self) -> bool { self.tray().is_some_and(|h| self.ui.input.mouse[1] > self.ui.size[1] - h * self.u) }
    /// How far the garden moves up so the tools don't cover it.
    pub(crate) fn edit_lift(&self) -> f64 { let f = self.field(); self.tray().map_or(0., |h| ((f.y + (LOW as f32 + 14.) * f.k - (self.ui.size[1] - h * self.u)) / f.k).clamp(0., 112.) as f64) }
    fn touch(&mut self, x: f64, y: f64) {
        self.hint("", 0.);
        let e = self.editing.as_mut().unwrap();
        e.from = Some(e.plot.clone()); e.last = Some((x, y)); e.drew = false;
        let Some(k) = e.tool else { return self.rub(x, y) };
        let full = e.plot.count(k) >= k.most();
        if k != Tool::Petal && !self.put(k, x, y, 0.) && k != Tool::Bud { self.fx.text(x, y - 20., if full { "That is all of those" } else { "No room there" }, 17., 0xffe0d0, 1.); self.sound.tap(200.); }
    }
    fn pull(&mut self, x: f64, y: f64) {
        for _ in 0..20 {
            let e = self.editing.as_mut().unwrap();
            let Some((lx, ly)) = e.last else { return };
            let gap = match e.tool { None => return self.rub(x, y), Some(Tool::Bud) => 25., Some(Tool::Petal) => 27., _ => return };
            let (dx, dy) = (x - lx, y - ly); let d = dx.hypot(dy);
            if d < gap { return; }
            let to = (lx + dx / d * gap, ly + dy / d * gap);
            e.last = Some(to); e.drew = true;
            if e.tool == Some(Tool::Bud) { self.put(Tool::Bud, to.0, to.1, 0.); } else { self.put(Tool::Petal, (lx + to.0) / 2., (ly + to.1) / 2., dy.atan2(dx)); }
        }
    }
    fn lift(&mut self) {
        let e = self.editing.as_mut().unwrap();
        if let Some((x, y)) = e.last.filter(|_| e.tool == Some(Tool::Petal) && !e.drew) { // a click: turn the petal under the mouse, or plant a level one
            let far = |q: &Item| (q.x - x).hypot(q.y - y);
            match e.plot.items.iter().filter(|q| q.k == Tool::Petal && far(q) < 18.).min_by(|a, b| far(a).total_cmp(&far(b))).copied() {
                Some(q) => if let Some(less) = e.plot.erase(q.x, q.y, e.mirror) {
                    if let Some(n) = (1..8).find_map(|i| less.add(Item { a: q.a + i as f64 * PI / 8., ..q }, e.mirror)) { e.plot = n; self.board(); self.sound.tap(620.); }
                },
                None => { self.put(Tool::Petal, x, y, 0.); }
            }
        }
        let e = self.editing.as_mut().unwrap();
        e.last = None;
        if let Some(f) = e.from.take().filter(|f| *f != e.plot) { e.undo.push(f); if e.undo.len() > 60 { e.undo.remove(0); } self.save_plot(); }
    }
    fn save_plot(&mut self) {
        let e = self.editing.as_ref().unwrap();
        let id = Id::Mine(e.slot);
        self.store.mine[e.slot] = if e.plot.items.is_empty() { String::new() } else { e.plot.encode() };
        self.forget(id); self.store.keep();
    }
    pub(crate) fn forget(&mut self, id: Id) { if self.store.resume.as_ref().is_some_and(|r| r.id == id) { self.store.resume = None; } self.store.best.remove(&String::from(id)); }
    pub(crate) fn undo(&mut self) {
        let e = self.editing.as_mut().unwrap();
        let Some(p) = e.undo.pop() else { return };
        e.plot = p; self.save_plot(); self.board(); self.sound.tap(420.);
    }
    pub(crate) fn finish_edit(&mut self) {
        let e = self.editing.as_ref().unwrap();
        if e.plot.buds() >= LEAST { let id = Id::Mine(e.slot); self.intro(id); }
        else if e.plot.items.is_empty() { self.open_menu(); }
        else { self.open(Dialog::new(vec![Part::Title("A few more buds".into()), Part::Text(format!("A garden needs at least {LEAST} to play. It is saved, so you can finish it later.")), Part::Row(vec![(Act::Menu, "Gardens".into()), (Act::Close, "Keep planting".into())])])); }
    }

    /// Lines that help while planting. Drawn in the field's own units.
    pub(crate) fn draw_edit(&mut self) {
        let e = self.editing.as_ref().unwrap();
        let ui = &mut self.ui;
        let (t, l) = (TOP as f32, LOW as f32);
        if e.mirror { ui.dashes([200., t - 8.], [200., l + 6.], 5., 7., 1.6, rgba(0xffffff, 0.5)); }
        let c = rgba(0xffffff, 0.32);
        for (a, b) in [([14., t - 12.], [386., t - 12.]), ([14., l + 12.], [386., l + 12.]), ([5., t - 4.], [5., l + 4.]), ([395., t - 4.], [395., l + 4.])] { ui.dashes(a, b, 5., 7., 1.6, c); }
        for q in &e.plot.items { let a = reach(q) as f32; if a > 0. { let (x, y) = (q.x as f32, q.y as f32 + 24.); ui.dashes([x - a, y], [x + a, y], 2.4, 6.6, 2.4, rgba(0xffffff, 0.8)); } }
        let n = e.plot.buds();
        ui.label("Your garden", 14., 34., 24., Weight::Heavy, CREAM, Side::Left);
        ui.label(&if n < LEAST { format!("{n} of {LEAST} buds") } else { format!("{n} buds, {} coral", e.coral) }, 14., 56., 15., Weight::Bold, WHITE, Side::Left);
    }
    pub(crate) fn draw_tools(&mut self) {
        let (f, u) = (self.field(), self.u);
        let (vw, vh) = (self.ui.size[0] / u, self.ui.size[1] / u);
        let side = vw - (f.x + 400. * f.k) / u;
        let wide = 210f32.min(side - 20.);
        let x = (vw - 14f32.max(vw / 2. - 480.) - wide).max(vw - side + 10.);
        let (cw, tall) = ((wide - 8.) / 2., 5. * 62. + 2. * 52. - 8.);
        let y = (vh - tall) / 2.;
        let tray = self.tray();
        let (row, left) = (440f32.min(vw - 16.), (vw - 440f32.min(vw - 16.)) / 2.);
        let place = |i: usize| match tray { // two rows of tools and one of buttons, or a column beside the garden
            Some(h) => { let w = (row - 16.) / 5.; rect(left + (i % 5) as f32 * (w + 4.), vh - h + 8. + (i / 5) as f32 * 54., w, 50.) }
            None => rect(x + (i % 2) as f32 * (cw + 8.), y + (i / 2) as f32 * 62., cw, 54.),
        };
        let b = |i: usize| match tray {
            Some(h) => { let w = (row - 18.) / 4.; rect(left + i as f32 * (w + 6.), vh - h + 118., w, 44.) }
            None => rect(x + (i % 2) as f32 * (cw + 8.), y + 5. * 62. + (i / 2) as f32 * 52., cw, 44.),
        };
        let e = self.editing.as_ref().unwrap();
        let (tool, mirror, can_undo) = (e.tool, e.mirror, !e.undo.is_empty());
        let mut pick = None;
        for (i, (t, name)) in TOOLS.iter().enumerate() {
            let r = place(i);
            let (hit, dy) = self.ui.plate(r, 12., if *t == tool { GOLD } else { CREAM }, true, false);
            self.ui.icon(Icon::Tool(i), rect(r.cx() - 13., r.y + 4. + dy, 26., 26.), WHITE);
            self.ui.text(name, r.cx(), r.low() - 7. + dy, 13., Weight::Bold, INK, Side::Middle);
            if hit { pick = Some(*t); }
        }
        let mirror_hit = self.ui.button(b(0), "Mirror", 16., Weight::Bold, if mirror { GOLD } else { CREAM }, INK, false);
        if !can_undo { self.ui.alpha = 0.55; }
        let undo_hit = self.ui.button(b(1), "Undo", 16., Weight::Bold, CREAM, INK, false) && can_undo;
        self.ui.alpha = 1.;
        let scene_hit = self.ui.button(b(2), "Scenery", 16., Weight::Bold, CREAM, INK, false);
        let done_hit = self.ui.button(b(3), "Done", 19., Weight::Heavy, CORAL, rgb(0x2b0a0c), false);
        if let Some(t) = pick {
            self.editing.as_mut().unwrap().tool = t; self.sound.tap(500.);
            match t {
                Some(Tool::Petal) => self.hint("Draw to lay petals along a line. Click one to turn it.", 3.5), Some(Tool::Tumbler) => self.hint("It rolls to and fro along the dotted line.", 3.5), Some(Tool::Cloud) => self.hint("It carries the drop along until you click.", 3.5),
                Some(Tool::String) => self.hint("Five buds on a string that swings.", 3.5), Some(Tool::Burrow) => self.hint("A drop that falls in one burrow comes out of the other.", 3.5), _ => {}
            }
        }
        if mirror_hit { let e = self.editing.as_mut().unwrap(); e.mirror = !e.mirror; self.sound.tap(500.); }
        if undo_hit { self.undo(); }
        if scene_hit { let e = self.editing.as_mut().unwrap(); e.undo.push(e.plot.clone()); e.plot.w = (e.plot.w + 1) % WORLDS.len(); let w = e.plot.w; self.save_plot(); self.board(); self.sound.world(w, false); }
        if done_hit { self.finish_edit(); }
    }
}
