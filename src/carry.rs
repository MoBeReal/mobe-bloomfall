//! Moves progress to another phone, PC or browser as one line of text. `web/carry.js` explains the code and reads and
//! writes the same one.
use crate::levels::{FINALES, LEVEL_COUNT, TRIALS};
use crate::notes;
use crate::save::{Best, Id, Record, Store};

fn put(out: &mut String, n: i64, wide: u32) {
    let mut n = n.clamp(0, 36i64.pow(wide) - 1);
    let mut s = vec![b'0'; wide as usize];
    for c in s.iter_mut().rev() {
        *c = b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize];
        n /= 36;
    }
    out.push_str(std::str::from_utf8(&s).unwrap());
}
fn seal(s: &str) -> String {
    let mut out = String::new();
    put(&mut out, s.bytes().fold(7, |h, c| (h * 31 + c as i64) % 1679616), 4);
    out
}

/// What a code holds.
pub struct Load {
    levels: Vec<(u8, i64)>,
    trials: Vec<i64>,
    finales: Vec<i64>,
    notes: Vec<i64>,
    days: Vec<i64>,
    wild: Record,
}

pub fn pack(store: &Store) -> String {
    let mut s = String::from("p1");
    put(&mut s, LEVEL_COUNT as i64, 2);
    for i in 0..LEVEL_COUNT {
        let b = store.best(Id::Stock(i)).unwrap_or_default();
        put(&mut s, (b.stars & 7) as i64, 1);
        put(&mut s, b.score, 5);
    }
    // 0 means not won
    let won = |s: &mut String, id: Id| put(s, store.best(id).map_or(0, |b| b.score + 1), 5);
    put(&mut s, TRIALS.len() as i64, 2);
    (0..TRIALS.len()).for_each(|k| won(&mut s, Id::Trial(k)));
    put(&mut s, FINALES.len() as i64, 2);
    (0..FINALES.len()).for_each(|k| won(&mut s, Id::Finale(k)));
    put(&mut s, notes::LIST.len() as i64, 2);
    for q in &notes::LIST {
        let n = if q.id == "all" { store.notes.kinds("all").iter().fold(0, |n, g| n | 1 << (*g).clamp(0, 15)) } else { store.notes.have(q) };
        put(&mut s, n, 3);
    }
    let days = store.notes.kinds("days");
    (0..5).for_each(|i| put(&mut s, days.get(i).copied().unwrap_or(0), 5));
    let wild = store.wild.unwrap_or_default();
    put(&mut s, wild.score, 6);
    put(&mut s, wild.n, 2);
    let end = seal(&s);
    s + &end
}

/// Reads a code. None when it is not one, or not all of it.
pub fn unpack(text: &str) -> Option<Load> {
    let s: String = text.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    if !(22..1210).contains(&s.len()) || !s.starts_with("p1") || seal(&s[..s.len() - 4]) != s[s.len() - 4..] {
        return None;
    }
    let (s, mut at) = (&s[..s.len() - 4], 2);
    let mut get = |wide: usize| {
        let v = i64::from_str_radix(s.get(at..at + wide)?, 36).ok();
        at += wide;
        v
    };
    let mut levels = vec![];
    for _ in 0..get(2)? {
        levels.push((get(1)? as u8 & 7, get(5)?));
    }
    let mut list = |wide: usize| -> Option<Vec<i64>> { (0..get(2)?).map(|_| get(wide)).collect() };
    let (trials, finales, notes) = (list(5)?, list(5)?, list(3)?);
    let days = (0..5).map(|_| get(5)).collect::<Option<Vec<_>>>()?.into_iter().filter(|d| *d > 0).collect();
    let wild = Record { score: get(6)?, n: get(2)? };
    (at == s.len()).then_some(Load { levels, trials, finales, notes, days, wild })
}

/// Adds it to what is here. The better of the two always stays, so nothing is ever lost.
pub fn merge(store: &mut Store, q: &Load) {
    let mut add = |id: Id, stars: u8, score: i64| {
        let old = store.best(id).unwrap_or_default();
        store.best.insert(id.into(), Best { score: old.score.max(score), stars: old.stars | stars });
    };
    q.levels.iter().take(LEVEL_COUNT).enumerate().filter(|(_, v)| v.0 > 0).for_each(|(i, v)| add(Id::Stock(i), v.0, v.1));
    q.trials.iter().take(TRIALS.len()).enumerate().filter(|(_, v)| **v > 0).for_each(|(k, v)| add(Id::Trial(k), 1, v - 1));
    q.finales.iter().take(FINALES.len()).enumerate().filter(|(_, v)| **v > 0).for_each(|(k, v)| add(Id::Finale(k), 1, v - 1));
    for (n, v) in notes::LIST.iter().zip(&q.notes) {
        match n.id {
            "days" => {}
            "all" => store.notes.add_kinds("all", (0..11).filter(|g| v >> g & 1 == 1)),
            _ => store.notes.at_least(n, *v),
        }
    }
    store.notes.add_kinds("days", q.days.iter().copied());
    if q.wild.score > 0 || q.wild.n > 0 {
        let old = store.wild.unwrap_or_default();
        store.wild = Some(Record { score: old.score.max(q.wild.score), n: old.n.max(q.wild.n) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Written by `node tools/carry.js web`, with the browser version's own code.
    #[test]
    fn a_code_from_the_browser_comes_through_whole() {
        let v: serde_json::Value = serde_json::from_str(include_str!("../tests/carry.json")).unwrap();
        let code = v["code"].as_str().unwrap();
        let mut s = Store::default();
        merge(&mut s, &unpack(&format!(" {}\n", code.to_uppercase())).unwrap());
        assert_eq!(pack(&s), code);
        assert_eq!(serde_json::to_value(&s.best).unwrap(), v["best"]);
        assert_eq!(serde_json::to_value(&s.notes).unwrap(), v["notes"]);
        assert_eq!((s.flowers() as i64, s.notes.count() as i64), (v["flowers"].as_i64().unwrap(), v["done"].as_i64().unwrap()));
        // the better of the two stays
        let mut mine = Store::default();
        mine.best.insert("0".into(), Best { score: 9_000_000, stars: 2 });
        merge(&mut mine, &unpack(code).unwrap());
        assert_eq!((mine.best(Id::Stock(0)).unwrap().score, mine.stars(Id::Stock(0)) & 2), (9_000_000, 2));
        for bad in ["", "p1", &code[1..], &code[..code.len() - 1], &code.replacen('1', "2", 2)] {
            assert!(unpack(bad).is_none());
        }
        assert!(unpack(&pack(&Store::default())).is_some());
    }
}
