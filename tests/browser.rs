//! Replays games made with the browser version's rules and expects the same result, shot by shot.
//! `tools/replays.js` writes the file. If a rule changes on purpose, write it again.

use bloomfall::{game::*, levels::*, mine::Plot};
use serde_json::Value;

#[test]
fn same_games_as_the_browser_version() {
    let games: Vec<Value> = serde_json::from_str(include_str!("browser.json")).unwrap();
    let mut wrong = vec![];
    for g in &games {
        let what = g["what"].as_array().unwrap();
        let n = |i: usize| what[i].as_i64().unwrap();
        let level = match what[0].as_str().unwrap() {
            "stock" => Level::stock(n(1) as usize),
            "trial" => Level::trial(n(1) as usize),
            "finale" => Level::finale(n(1) as usize),
            "daily" => Level::daily(n(1), None),
            "wild" => Level::wild(n(1), n(2)),
            _ => Plot::decode(what[1].as_str().unwrap()).unwrap().level("Heart"),
        };
        let seed = g["seed"].as_i64().unwrap();
        let gifts = Gifts(std::array::from_fn(|i| g["gifts"][GIFTS[i].id].as_i64().unwrap_or(0)));
        if what.len() > 3 {
            let s = n(1) / 7654321;
            let (ids, guest) = offer(n(1), n(2), &gifts, s as usize, &[0, 2, 5, s as usize, 10]);
            if serde_json::json!(ids.iter().map(|i| GIFTS[*i].id).collect::<Vec<_>>()) != what[3] || serde_json::json!(guest) != what[4] {
                wrong.push(format!("{what:?} offers other gifts: {ids:?} {guest:?}"));
            }
        }
        let mut q = Game::gifted(level, g["g"].as_u64().unwrap() as usize, seed, gifts);
        let mut r = bloomfall::num::Rng::new(seed + 5);
        let first = g["first"].as_array().unwrap();
        let sum = q.pegs.iter().fold(0., |n, p| n + p.p.x * 3. + p.p.y + p.p.a);
        let kinds: String = q.pegs.iter().map(|p| match p.kind { PegKind::Sky => 's', PegKind::Coral => 'c', PegKind::Bonus => 'b', PegKind::Power => 'p' }).collect();
        if q.pegs.len() as u64 != first[0] || q.dropped as u64 != first[1] || q.coral_total as u64 != first[2] || kinds != first[3] || (sum - first[4].as_f64().unwrap()).abs() > 1e-6 {
            wrong.push(format!("{what:?} is laid out differently"));
            continue;
        }
        for (k, s) in g["shots"].as_array().unwrap().iter().enumerate() {
            let a = (r.next() * 2. - 1.) * 1.35;
            let tr = q.trace(a, 260., 70.);
            assert!(q.fire(a));
            let mut n = 0;
            while q.phase == Phase::Fly && n < 24000 {
                n += 1;
                q.step();
                if n % 700 == 0 {
                    q.let_go();
                }
            }
            let hit = tr.hit.map_or(-1, |h| h as i64);
            if q.score != s[0] || q.drops != s[1].as_i64().unwrap() as i32 || q.chain != s[2] || (q.t - s[3].as_f64().unwrap()).abs() > 1e-6 || tr.pts.len() as u64 != s[4] || hit != s[5] {
                wrong.push(format!("{what:?} g{} shot {k}: {} {} {} {} {} {hit}, expected {s}", g["g"], q.score, q.drops, q.chain, q.t, tr.pts.len()));
                break;
            }
        }
        if g["shots"].as_array().unwrap().len() as i64 == q.shots {
            let tally = serde_json::to_value(q.tally).unwrap();
            if tally != g["tally"] {
                wrong.push(format!("{what:?}: {tally}, expected {}", g["tally"]));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {} games differ:\n{}", wrong.len(), games.len(), wrong.join("\n"));
}
