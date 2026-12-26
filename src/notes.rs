//! Field notes: twenty-two first-time feats.
use crate::game::{Event, Game, Phase};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What an event adds to a note.
enum Adds { Nothing, One, /** something new to collect */ Kind(i64) }
pub struct Note { pub id: &'static str, pub name: &'static str, pub text: &'static str, pub n: i64, on: fn(&Event, &Game) -> Adds }
const fn note(id: &'static str, name: &'static str, text: &'static str, n: i64, on: fn(&Event, &Game) -> Adds) -> Note { Note { id, name, text, n, on } }
fn yes(b: bool) -> Adds { if b { Adds::One } else { Adds::Nothing } }
fn skill(e: &Event, name: &str) -> Adds { yes(matches!(e, Event::Skill { name: n, .. } if *n == name)) }
fn won(e: &Event, g: &Game, f: impl Fn(&Game) -> bool) -> Adds { yes(matches!(e, Event::End { .. }) && g.phase == Phase::Won && f(g)) }

pub static LIST: [Note; 22] = [
    note("buds", "Green fingers", "Wake 1,000 buds", 1000, |e, _| yes(matches!(e, Event::Hit { .. }))),
    note("long", "Long fall", "Hit a coral bud after a long free fall", 1, |e, _| yes(matches!(e, Event::Long { .. }))),
    note("sides", "Side to side", "Touch both side walls, then a coral bud", 1, |e, _| skill(e, "Side to side")),
    note("trio", "Coral trio", "Hit three coral buds in a row", 1, |e, _| skill(e, "Coral trio")),
    note("rim", "Rim shot", "Bounce off the rim of the pot and in", 1, |e, _| skill(e, "Rim shot")),
    note("fly", "Night light", "Catch 10 fireflies", 10, |e, _| yes(matches!(e, Event::Firefly { .. }))),
    note("run", "Cloudburst", "Wake 20 buds with one drop", 1, |e, _| yes(matches!(e, Event::End { chain, .. } if *chain >= 20))),
    note("big", "Big splash", "Score 100,000 with one drop", 1, |e, _| yes(matches!(e, Event::End { shot, .. } if *shot >= 100000))),
    note("snail", "Best of friends", "Have the snail catch 25 drops", 25, |e, _| yes(matches!(e, Event::Catch { .. }))),
    note("three", "Safe hands", "Get three catches in one garden", 1, |e, g| yes(matches!(e, Event::Catch { .. }) && g.tally.catch >= 3)),
    note("last", "Down to the dew", "Win with no drops left", 1, |e, g| won(e, g, |g| g.drops_left == 0)),
    note("spare", "Plenty to spare", "Win with 5 drops left", 1, |e, g| won(e, g, |g| g.drops_left >= 5)),
    note("sweep", "Clean sweep", "Wake every single bud in a garden", 1, |e, g| won(e, g, |g| g.full)),
    note("all", "Full company", "Use the power of all 11 gardeners", 11, |e, _| if let Event::Power { g, .. } = e { Adds::Kind(*g as i64) } else { Adds::Nothing }),
    note("days", "Early riser", "Finish the daily garden on 5 days", 5, |e, g| match g.level.daily { Some(d) if g.level.wild == 0 && g.level.dare.is_none() && matches!(e, Event::End { .. }) && g.phase == Phase::Won => Adds::Kind(d), _ => Adds::Nothing }),
    note("wild", "Off the path", "Clear 10 gardens in Endless", 10, |e, g| won(e, g, |g| g.level.wild > 0)),
    note("ride", "Frequent flyer", "Ride 15 clouds", 15, |e, _| yes(matches!(e, Event::Ride { .. }))),
    note("split", "Rainbow maker", "Split 15 drops on crystals", 15, |e, _| yes(matches!(e, Event::Split { .. }))),
    note("air", "No hurry", "Keep one drop in the air for 20 seconds", 1, |e, g| yes(matches!(e, Event::End { .. }) && g.tally.air >= 20)),
    note("make", "Head gardener", "Make a garden of your own and clear it", 1, |e, g| won(e, g, |g| g.level.own)),
    note("string", "Well strung", "Hit 4 swinging strings with one drop", 1, |e, g| yes(matches!(e, Event::End { .. }) && g.tally.strings >= 4)),
    note("boom", "Small thunder", "Wake 10 buds with firecrackers in one shot", 1, |e, g| yes(matches!(e, Event::End { .. }) && g.tally.booms >= 10)),
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
enum Count { Many(i64), Kinds(Vec<i64>) }
/// The player's notebook.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(transparent)]
pub struct Notebook(BTreeMap<String, Count>);
impl Notebook {
    pub fn have(&self, q: &Note) -> i64 { match self.0.get(q.id) { Some(Count::Many(n)) => (*n).min(q.n), Some(Count::Kinds(k)) => (k.len() as i64).min(q.n), None => 0 } }
    pub fn done(&self, q: &Note) -> bool { self.have(q) >= q.n }
    pub fn count(&self) -> usize { LIST.iter().filter(|q| self.done(q)).count() }
    /// What a collecting note has so far.
    pub fn kinds(&self, id: &str) -> &[i64] { match self.0.get(id) { Some(Count::Kinds(v)) => v, _ => &[] } }
    pub fn add_kinds(&mut self, id: &str, new: impl Iterator<Item = i64>) {
        let mut all = self.kinds(id).to_vec();
        for k in new { if !all.contains(&k) { all.push(k); } }
        if !all.is_empty() { self.0.insert(id.into(), Count::Kinds(all)); }
    }
    /// Brings a counting note up to `n`, never down.
    pub fn at_least(&mut self, q: &Note, n: i64) { let n = n.min(q.n).max(self.have(q)); if n > 0 { self.0.insert(q.id.into(), Count::Many(n)); } }
    /// Adds one event and returns the notes it completed.
    pub fn see(&mut self, e: &Event, g: &Game) -> Vec<&'static Note> {
        let mut out = vec![];
        for q in &LIST {
            if self.done(q) { continue; }
            match (q.on)(e, g) {
                Adds::Nothing => continue,
                Adds::One => match self.0.entry(q.id.into()).or_insert(Count::Many(0)) { Count::Many(n) => *n += 1, c => *c = Count::Many(1) },
                Adds::Kind(k) => match self.0.entry(q.id.into()).or_insert(Count::Kinds(vec![])) { Count::Kinds(v) => { if v.contains(&k) { continue; } v.push(k); } c => *c = Count::Kinds(vec![k]) },
            }
            if self.done(q) { out.push(q); }
        }
        out
    }
}
