//! How much a man's college production counts on draft boards (Cain,
//! 2026-12-24: "Production weighs as much as in real drafts",
//! `world/production.rs`), read against where real award winners and season
//! leaders were drafted (`data/real-world/production_draft.json`).
//!
//! First the world's own past: each season's award winners and statistical
//! leaders, and where the clubs took them in the end. Then the coming draft:
//! today's players read again with a spread of production worth 0 to 4
//! grade points, each size with many sets of scouts' errors, and where the
//! last season's award winners, leaders and best seasons stand on the board.
//! Last, how far a starter's season stands off his rating for everyone who
//! reads how he played (the portal, the NIL market), as the world holds it
//! and as his games say (`production::settle`), which is what
//! `production::FORM` is sized on. The world file is left as it is.
//! Usage: production_check <world file> [error sets] [out.csv]
//! (20 sets; the csv has a row for every man on the board). A full-size
//! world on 1 January reads in a little over a minute on 4 cores.

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};

use afm_engine::debug::{
    college_awards, december_board, good_enough_for_more, potential, season_form, season_line, settle_season,
};
use afm_engine::player::PlayingTime;
use afm_engine::positions::Position;
use afm_engine::world::data::Division;
use afm_engine::world::production::{self, Production};
use afm_engine::world::records::Stat;
use afm_engine::world::{Stage, World};

const REAL: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/real-world/production_draft.json"));

/// The sizes tried: grade points a spread of production.
const SIZES: [f64; 8] = [0.0, 0.8, 1.2, 1.6, 2.0, 2.5, 3.0, 4.0];

/// The season leaders read, as the real file has them.
const LEADERS: [(&str, Stat); 7] = [
    ("passing yards", Stat::PassYds),
    ("passing touchdowns", Stat::PassTd),
    ("rushing yards", Stat::RushYds),
    ("rushing touchdowns", Stat::RushTd),
    ("receiving yards", Stat::RecYds),
    ("receptions", Stat::Rec),
    ("interceptions", Stat::Ints),
];

/// Where men went: round 1, rounds 2-3, rounds 4-7, undrafted, still in
/// school (left out of the shares).
#[derive(Clone, Copy, Default)]
struct Went([f64; 5]);

impl Went {
    fn add(&mut self, pick: Option<u32>, open: bool, by: f64) {
        let k = match pick {
            Some(1..=32) => 0,
            Some(33..=100) => 1,
            Some(_) => 2,
            None if open => 4,
            None => 3,
        };
        self.0[k] += by;
    }

    fn line(&self) -> String {
        let n: f64 = self.0[..4].iter().sum();
        let s = |k: usize| 100.0 * self.0[k] / n.max(1e-9);
        format!("{:4.0}% {:4.0}% {:4.0}% {:4.0}%   of {n:.0}", s(0), s(1), s(2), s(3))
    }
}

fn real(group: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(REAL).expect("the real file reads");
    let g = &v["groups"][group];
    let s = |k: &str| g[k].as_f64().unwrap_or(f64::NAN);
    if g.is_null() {
        return "no real count".to_string();
    }
    format!(
        "{:4.0}% {:4.0}% {:4.0}% {:4.0}%   of {:.0}",
        s("round_1"),
        s("rounds_2_3"),
        s("rounds_4_7"),
        s("undrafted"),
        s("n")
    )
}

/// A season's groups: every award's winner, and the leaders in each number.
fn groups(w: &World, awards: &[(i32, &'static str, u32)], year: i32) -> Vec<(String, Vec<u32>)> {
    let mut won: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for &(_, award, id) in awards.iter().filter(|x| x.0 == year) {
        won.entry(award.to_string()).or_default().push(id);
    }
    let mut out: Vec<(String, Vec<u32>)> = won.into_iter().collect();
    for (name, stat) in LEADERS {
        let mut v = season_line(w, year, Division::FBS, stat);
        v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        out.push((format!("{name}, first"), v.iter().take(1).map(|x| x.0).collect()));
        out.push((format!("{name}, second and third"), v.iter().skip(1).take(2).map(|x| x.0).collect()));
    }
    out
}

/// The best seasons at each position by the read itself, first, second and
/// third, fourth to tenth (every FBS regular).
fn best(w: &World, year: i32) -> Vec<(String, Vec<u32>)> {
    let seasons = production::year(w, year);
    let mut out: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let mut v: Vec<(f64, u32)> = seasons
            .iter()
            .filter(|(_, s)| s.division == Division::FBS && s.position == pos && s.share >= 0.6)
            .map(|(id, s)| (s.over, *id))
            .collect();
        v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (k, x) in v.iter().enumerate().take(10) {
            let band = match k {
                0 => "a: best season at his position",
                1 | 2 => "b: second and third",
                _ => "c: fourth to tenth",
            };
            out.entry(band).or_default().push(x.1);
        }
    }
    out.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn past(w: &World, awards: &[(i32, &'static str, u32)], last: i32) {
    // Everybody a club ever took, by id: active pros and the men who left.
    let mut took: HashMap<u32, u32> = HashMap::new();
    for a in &w.alumni {
        if let (Some(p), Some(pick)) = (&a.player, a.pick) {
            took.insert(p.id, pick);
        }
    }
    let mut school: HashSet<u32> = HashSet::new();
    for p in &w.people {
        if let Some((_, _, pick, _)) = p.pro.as_ref().and_then(|c| c.draft) {
            took.insert(p.player.id, pick);
        }
        if matches!(p.stage, Stage::College | Stage::Declared) {
            school.insert(p.player.id);
        }
    }
    let mut tally: BTreeMap<String, Went> = BTreeMap::new();
    let years: Vec<i32> = w.stats.year_index.iter().map(|x| x.0).filter(|&y| y < last).collect();
    for &y in &years {
        for (g, ids) in groups(w, awards, y).into_iter().chain(best(w, y)) {
            for id in ids {
                tally.entry(g.clone()).or_default().add(took.get(&id).copied(), school.contains(&id), 1.0);
            }
        }
    }
    println!(
        "\n# The world's past, {} to {}: where they were drafted in the end (round 1, 2-3, 4-7, undrafted)",
        years.first().copied().unwrap_or(0),
        years.last().copied().unwrap_or(0)
    );
    for (g, t) in &tally {
        println!("{g:36} {:40} real {}", t.line(), real(g));
    }
}

/// A man's season as `season_form` gives it: his id, level, spot, role and
/// how far he played off his rating.
type Form = (u32, Division, Position, PlayingTime, f64);

/// How far a season stands off a man's rating, for the starters and for the
/// rest who play, level by level and spot by spot.
fn form(w: &World) {
    let all = season_form(w);
    let line = |of: &dyn Fn(&Form) -> bool| {
        let v: Vec<f64> = all.iter().filter(|x| of(x)).map(|x| x.4).collect();
        let n = v.len().max(1) as f64;
        let mean = v.iter().sum::<f64>() / n;
        let sd = (v.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / n).sqrt();
        let most = v.iter().copied().fold(f64::MIN, f64::max);
        format!("{:6} men {mean:+5.2} spread {sd:4.2} most {most:+5.1}", v.len())
    };
    let starts = |r: PlayingTime| r == PlayingTime::Starter;
    for d in [Division::FBS, Division::FCS, Division::D2, Division::D3, Division::NAIA, Division::JUCO] {
        let (first, rest) = (line(&|x| x.1 == d && starts(x.3)), line(&|x| x.1 == d && !starts(x.3)));
        println!("{:5} starters {first} | the rest {rest}", format!("{d:?}"));
    }
    for pos in Position::ALL {
        println!("{:5} starters {}", format!("{pos:?}"), line(&|x| x.2 == pos && starts(x.3)));
    }
    println!("good enough for a level up: {}", good_enough_for_more(w));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let file = args.get(1).expect("production_check <world file> [error sets] [out.csv]");
    let sets: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let t0 = std::time::Instant::now();
    let mut w = afm_engine::save::read_world(std::path::Path::new(file)).expect("read the world");
    let last = production::last_season(&w).expect("a season with numbers");
    let awards = college_awards(&w);
    println!("{file}: {}, last season {last}, {:.0} s", w.today, t0.elapsed().as_secs_f64());
    past(&w, &awards, last);

    let production = Production::new(&w);
    let named: Vec<(String, Vec<u32>)> = groups(&w, &awards, last).into_iter().chain(best(&w, last)).collect();
    let mut men: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
    let mut parts = HashMap::new();
    println!("\n# The coming draft: where the {last} season's men stand on the board, by what production counts");
    for (k, &size) in SIZES.iter().enumerate() {
        let mut tally: Vec<Went> = vec![Went::default(); named.len()];
        // Round 1: how good the men are, how much they had done, and how
        // many of them had barely played or been ordinary.
        let (mut now, mut later, mut made, mut plain, mut firsts) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for seed in 1..=sets {
            let board = december_board(&w, size, seed);
            let rank: HashMap<u32, usize> = board.iter().map(|x| (w.people[x.0].player.id, x.3)).collect();
            for (t, (_, ids)) in tally.iter_mut().zip(&named) {
                for id in ids {
                    let r = rank.get(id).copied();
                    let picked = r.filter(|&r| r <= 257).map(|r| r as u32);
                    t.add(picked, r.is_none(), 1.0 / f64::from(sets));
                }
            }
            for (i, _, of, r) in &board {
                men.entry(*i).or_insert_with(|| vec![0.0; SIZES.len()])[k] += *r as f64 / f64::from(sets);
                parts.entry(*i).or_insert(*of);
                if *r <= 32 {
                    let p = &w.people[*i].player;
                    let m = production.made(p.id);
                    now += p.overall();
                    later += potential(p);
                    made += m;
                    plain += f64::from(m < 0.0);
                    firsts += 1.0;
                }
            }
        }
        println!("\n## {size} points a spread");
        for (t, (g, _)) in tally.iter().zip(&named) {
            println!("{g:36} {:40} real {}", t.line(), real(g));
        }
        println!(
            "round 1: overall {:.1}, potential {:.1}, production {:+.2} spreads, {:.0}% of it below the typical starter",
            now / firsts,
            later / firsts,
            made / firsts,
            100.0 * plain / firsts
        );
    }
    if let Some(path) = args.get(3) {
        let mut s = String::from("id,name,position,division,age,overall,potential,stage,seasons");
        for k in ["last", "before"] {
            s += &format!(",over_{k},share_{k}");
        }
        s += ",made,film,room,awards";
        for size in SIZES {
            s += &format!(",rank_{size}");
        }
        s.push('\n');
        for (i, ranks) in &men {
            let p = &w.people[*i];
            let id = p.player.id;
            let two = production.seasons(id);
            let of = &parts[i];
            s += &format!(
                "{id},{},{},{},{},{:.1},{:.1},{:?},{}",
                p.name.replace(',', " "),
                p.player.position.name(),
                p.college.map_or("", |c| w.programs[c].division.name()),
                p.player.age,
                p.player.overall(),
                potential(&p.player),
                p.stage,
                p.college_seasons
            );
            for one in two {
                s += &one.map_or(",,".to_string(), |x| format!(",{:.2},{:.2}", x.over, x.share));
            }
            let won: Vec<String> = awards.iter().filter(|x| x.2 == id).map(|(y, a, _)| format!("{a} {y}")).collect();
            s += &format!(",{:.2},{:.1},{:.1},{}", production.made(id), of.film, of.room, won.join("; "));
            for r in ranks {
                s += &format!(",{r:.0}");
            }
            s.push('\n');
        }
        std::fs::write(path, s).expect("write the csv");
    }
    println!(
        "\n# How the {last} season reads to the portal and the market: his play against his rating, as the world holds it"
    );
    form(&w);
    if settle_season(&mut w) {
        println!("\n# The same read from everybody's own games");
        form(&w);
    }
    println!("\ndone in {:.0} s", t0.elapsed().as_secs_f64());
}
