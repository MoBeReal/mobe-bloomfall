//! What the game remembers between visits: one small file in the player's own app folder.
use crate::art::{DROPS, WORLDS};
use crate::game::{Gifts, Saved};
use crate::levels::{Dare, Level, FINALES, LEVELS, LEVEL_COUNT, TRIALS};
use crate::mine::Plot;
use crate::notes::Notebook;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const SLOTS: usize = 6;
pub const SLOT_NAMES: [&str; SLOTS] = ["First patch", "Second patch", "Third patch", "Fourth patch", "Fifth patch", "Sixth patch"];

/// Which garden is being played.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum Id { Stock(usize), Trial(usize), Wild(i64), Mine(usize), Day(i64), /** the last level of a garden */ Finale(usize), /** a friend's score to beat */ Dare(Dare), /** two players in this garden */ Duel(usize) }
impl From<Id> for String { fn from(i: Id) -> String { match i { Id::Stock(n) => n.to_string(), Id::Trial(n) => format!("t{n}"), Id::Wild(n) => format!("w{n}"), Id::Mine(n) => format!("m{n}"), Id::Day(n) => n.to_string(), Id::Finale(n) => format!("f{n}"), Id::Dare(q) => q.code(), Id::Duel(n) => format!("d{n}") } } }
impl TryFrom<String> for Id {
    type Error = String;
    fn try_from(s: String) -> Result<Id, String> {
        let n = |s: &str| s.parse::<usize>().ok();
        let id = match s.as_bytes().first() { Some(b'd') => n(&s[1..]).filter(|k| *k < LEVEL_COUNT).map(Id::Duel), Some(b'c') => Dare::read(&s).map(Id::Dare), Some(b't') => n(&s[1..]).filter(|k| *k < TRIALS.len()).map(Id::Trial), Some(b'f') => n(&s[1..]).filter(|k| *k < FINALES.len()).map(Id::Finale), Some(b'w') => n(&s[1..]).map(|k| Id::Wild(k as i64)), Some(b'm') => n(&s[1..]).filter(|k| *k < SLOTS).map(Id::Mine), _ => n(&s).and_then(|k| if k < LEVEL_COUNT { Some(Id::Stock(k)) } else if k > 9999 { Some(Id::Day(k as i64)) } else { None }) };
        id.ok_or(s)
    }
}
impl Id {
    /// Morning, golden hour or evening.
    pub fn hour(self) -> usize { match self { Id::Finale(_) => 2, Id::Dare(q) => (q.day % 3) as usize, Id::Stock(n) | Id::Trial(n) | Id::Mine(n) | Id::Duel(n) => n % 3, Id::Wild(n) | Id::Day(n) => (n % 3) as usize } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Best { pub score: i64, /** one bit per flower */ pub stars: u8 }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Resume { pub id: Id, /** None: the garden has not been started yet */ pub s: Option<Saved> }
/// An endless run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run { pub seed: i64, pub n: i64, pub total: i64, pub drops: i32, pub g: usize, pub s: Option<Saved>, #[serde(default)] pub gifts: Gifts, /** a gift is still to be chosen */ #[serde(default)] pub owed: bool }
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Streak { pub last: i64, pub n: i64 }
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Record { pub score: i64, pub n: i64 }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub best: BTreeMap<String, Best>, pub sfx: bool, pub music: bool, pub resume: Option<Resume>, pub all: bool, pub light: bool, /** with `light`: the lightest graphics */ pub bare: bool, pub marks: bool, pub full: bool, pub drop: usize, pub pace: u32,
    pub tips: BTreeMap<String, u32>, pub pick: BTreeMap<String, usize>, pub fails: BTreeMap<String, u32>, pub notes: Notebook, pub fresh: Vec<String>, pub mine: Vec<String>, pub run: Option<Run>, pub wild: Option<Record>, pub wild_g: usize, pub streak: Option<Streak>, pub advice: usize,
    #[serde(skip)] path: Option<PathBuf>,
}
impl Default for Store {
    fn default() -> Store { Store { best: BTreeMap::new(), sfx: true, music: true, resume: None, all: false, light: false, bare: false, marks: false, full: false, drop: 0, pace: 0, tips: BTreeMap::new(), pick: BTreeMap::new(), fails: BTreeMap::new(), notes: Notebook::default(), fresh: vec![], mine: vec![String::new(); SLOTS], run: None, wild: None, wild_g: 0, streak: None, advice: 0, path: None } }
}

/// Flowers needed to open a trial.
pub fn needs(k: usize) -> usize { k * 3 + 2 }
/// Today as yyyymmdd, or a number of days earlier.
pub fn day(back: u64) -> i64 { use chrono::Datelike; let d = chrono::Local::now().date_naive() - chrono::Days::new(back); d.year() as i64 * 10000 + d.month() as i64 * 100 + d.day() as i64 }

impl Store {
    /// The folder is `%APPDATA%\Bloomfall`, or whatever BLOOMFALL_DIR says.
    pub fn folder() -> Option<PathBuf> {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        var("BLOOMFALL_DIR").or_else(|| var("APPDATA").map(|p| p.join("Bloomfall"))).or_else(|| var("XDG_DATA_HOME").map(|p| p.join("bloomfall"))).or_else(|| var("HOME").map(|p| p.join(".local/share/bloomfall")))
    }
    pub fn load() -> Store { Store::load_from(Store::folder().map(|p| p.join("save.json"))) }
    pub fn load_from(path: Option<PathBuf>) -> Store {
        let mut s = Store::default();
        if let Some(p) = &path { if let Ok(text) = std::fs::read(p) { match serde_json::from_slice(&text) { Ok(q) => s = q, Err(_) => { let _ = std::fs::rename(p, p.with_extension("damaged.json")); } } } }
        s.mine.resize(SLOTS, String::new());
        s.drop = s.drop.min(DROPS.len() - 1); s.wild_g = s.wild_g.min(WORLDS.len() - 1);
        s.pick.retain(|_, g| *g < WORLDS.len());
        if s.run.as_ref().is_some_and(|r| r.g >= WORLDS.len()) { s.run = None; }
        s.path = path;
        s
    }
    /// Writes to a second file first, so a power cut can't damage the save.
    pub fn keep(&self) {
        let Some(p) = &self.path else { return };
        let Ok(text) = serde_json::to_vec(self) else { return };
        if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
        let new = p.with_extension("new");
        if std::fs::write(&new, text).is_ok() { let _ = std::fs::rename(new, p); }
    }

    pub fn best(&self, id: Id) -> Option<Best> { self.best.get(&String::from(id)).copied() }
    pub fn stars(&self, id: Id) -> u8 { self.best(id).map_or(0, |b| b.stars) }
    pub fn open(&self, i: usize) -> bool { self.all || i == 0 || self.stars(Id::Stock(i - 1)) & 1 == 1 }
    pub fn gardener_open(&self, g: usize) -> bool { self.open(g * 3) }
    pub fn trial_open(&self, k: usize) -> bool { self.all || self.flowers() >= needs(k) || self.best(Id::Trial(k)).is_some() }
    /// Winning a garden's third level opens its finale.
    pub fn finale_open(&self, w: usize) -> bool { self.all || self.stars(Id::Stock(w * 3 + 2)) & 1 == 1 || self.best(Id::Finale(w)).is_some() }
    pub fn flowers(&self) -> usize { (0..LEVEL_COUNT).map(|i| self.stars(Id::Stock(i)).count_ones() as usize).sum::<usize>() + (0..TRIALS.len()).filter(|k| self.best(Id::Trial(*k)).is_some()).count() }
    pub fn drop_open(&self, i: usize) -> bool { let q = &DROPS[i]; if q.notes > 0 { self.notes.count() >= q.notes } else { self.flowers() >= q.at } }
    pub fn plot(&self, slot: usize) -> Option<Plot> { Plot::decode(&self.mine[slot]) }
    /// The flowers on the title picture: which spot, which colour.
    pub fn grown(&self) -> Vec<(usize, usize)> {
        let mut out = vec![];
        for (i, l) in LEVELS.iter().enumerate() { for b in 0..3 { if self.stars(Id::Stock(i)) >> b & 1 == 1 { out.push((i * 3 + b + if i > 29 { 22 } else if i > 26 { 18 } else if i > 14 { 12 } else { 0 }, (l.world + b) % 4)); } } }
        for k in 0..TRIALS.len() { if self.best(Id::Trial(k)).is_some() { out.push((if k > 21 { 99 + k } else if k < 12 { 45 + k } else if k < 18 { 81 + k } else { 90 + k }, 1)); } }
        out
    }
    pub fn level(&self, id: Id) -> Level {
        match id {
            Id::Stock(i) => Level::stock(i), Id::Trial(k) => Level::trial(k), Id::Finale(k) => Level::finale(k), Id::Dare(q) => Level::dare(q), Id::Duel(i) => Level::duel(i), Id::Day(d) => Level::daily(d, None),
            Id::Wild(n) => Level::wild(self.run.as_ref().map_or(1, |r| r.seed), n),
            Id::Mine(s) => self.plot(s).unwrap_or_default().level(SLOT_NAMES[s]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_survive_the_save_file() {
        for id in [Id::Stock(0), Id::Stock(32), Id::Trial(23), Id::Finale(10), Id::Duel(7), Id::Dare(Dare { day: 20261226, score: 151000 }), Id::Wild(40), Id::Mine(5), Id::Day(20261225)] { assert_eq!(Id::try_from(String::from(id)), Ok(id)); }
        assert_eq!(Dare { day: 20261226, score: 151000 }.code(), "cc29nu0038igmw", "the browser writes the same code");
        for bad in ["", "t99", "cc29nu0038igmx", "f11", "m9", "500", "x"] { assert!(Id::try_from(bad.to_string()).is_err()); }
    }
    #[test]
    fn a_damaged_save_is_set_aside() {
        let d = std::env::temp_dir().join("bloomfall-save-test");
        let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        let p = d.join("save.json");
        std::fs::write(&p, "{oops").unwrap();
        let mut s = Store::load_from(Some(p.clone()));
        assert!(d.join("save.damaged.json").exists() && s.sfx);
        s.best.insert(Id::Stock(4).into(), Best { score: 5, stars: 3 }); s.keep();
        let q = Store::load_from(Some(p));
        assert_eq!((q.stars(Id::Stock(4)), q.flowers(), q.open(5), q.open(4)), (3, 2, true, false));
    }
}
