//! What the usual man does on the field, by level and spot, and what each
//! system asks of him (`training/jobs.rs`, `docs/reference/how-it-works/
//! open-development.md`, "What he does is what he becomes"). An open
//! career's lessons follow a man's own plays against these numbers, so they
//! are read again when the engine's plays change.
//! Usage: job_mix fit [leagues] [seed] [file] [men.csv]
//!        job_mix world <world file>
//!
//! `fit` plays test leagues of 32 teams through a season at every level,
//! once as they are and eight times with every team in another system, and
//! writes `crates/afm-engine/data/job_mix.csv`: the numbers at which the
//! regulars of a level learn as much of every skill on average as when
//! everybody learned the same. Then it prints how far those regulars
//! differ. 3 leagues take about 10 minutes on 4 cores. `men.csv` keeps a
//! row for each regular: how often a snap he did each kind of work.
//! `world` reads an open career's world: what its men's own plays make of
//! their lessons, by level and spot. The averages should stand at 1.

use afm_engine::attributes::Attr;
use afm_engine::game::{Front, GameTeam, OffScheme, Shell, quick_game};
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::training::jobs::{self, Count, JOBS, SYSTEM_SNAPS, SYSTEMS, Uses, worth};
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::fmt::Write;

const LEVELS: [Level; 5] = [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL];
const TEAMS: usize = 32;
const OFFENSES: [OffScheme; 7] = [
    OffScheme::WestCoast,
    OffScheme::AirRaid,
    OffScheme::WideZone,
    OffScheme::PowerGap,
    OffScheme::SpreadOption,
    OffScheme::WingT,
    OffScheme::Option,
];
const SHELLS: [Shell; 4] = [Shell::Cover3, Shell::Quarters, Shell::ManPressure, Shell::Cover2];

fn rounds(level: Level) -> usize {
    match level {
        Level::HS => 10,
        Level::NFL => 17,
        _ => 12,
    }
}

/// A man's season: his spot, his staff's system, and what a snap of his
/// trains of each skill, in `jobs::trains`' order.
struct Season {
    pos: Position,
    system: u8,
    snaps: f64,
    jobs: [f64; JOBS],
    work: Vec<f64>,
}

/// The seasons of a league's regulars: a man on the field for a seventh of
/// his side's snaps, and every kicker.
fn season(teams: &[GameTeam], level: Level, seed: u64) -> Vec<Season> {
    let games: Vec<Vec<(u32, Position, Count)>> = (0..rounds(level) * TEAMS / 2)
        .into_par_iter()
        .map(|k| {
            let (h, a) = league_pair(2 * k + (k / (TEAMS / 2)) % 2, TEAMS);
            let (h, a) = (&teams[h], &teams[a]);
            let game = quick_game(h, a, level, seed ^ (k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let of = |id: u32| h.players.iter().chain(&a.players).find(|p| p.id == id).map(|p| p.position);
            jobs::count(&game.stats.plays, &of)
        })
        .collect();
    let mut men: BTreeMap<u32, (Position, Count)> = BTreeMap::new();
    for (id, pos, c) in games.iter().flatten() {
        men.entry(*id).or_insert((*pos, Count::default())).1.add(c, 1.0);
    }
    let mut out = Vec::new();
    for t in teams {
        let his = |p: Position| jobs::system(p, t.staff.off_scheme, t.staff.front, t.staff.shell);
        let mine: Vec<&(Position, Count)> = t.players.iter().filter_map(|p| men.get(&p.id)).collect();
        for &&(pos, c) in &mine {
            let side: f64 = mine
                .iter()
                .filter(|m| !m.0.is_specialist() && !pos.is_specialist())
                .filter(|m| afm_engine::world::systems::offense(m.0) == afm_engine::world::systems::offense(pos))
                .map(|m| f64::from(m.1.snaps) / 11.0)
                .sum();
            let snaps = f64::from(c.snaps);
            if snaps < (side / 7.0).max(20.0) {
                continue;
            }
            let done = c.done.map(f64::from);
            let work = jobs::trains(pos, &done, snaps).map(|x| x.1).collect();
            out.push(Season { pos, system: his(pos), snaps, jobs: done.map(|x| x / snaps), work });
        }
    }
    out
}

/// The number that `values` average out at: their men learn 1 on average
/// beside it (`jobs::worth`).
fn centre(values: &[f64], of: impl Fn(f64) -> f64) -> f64 {
    let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
    let (mut lo, mut hi) = (mean * 1e-3, mean * 4.0);
    // Work most of them never do has no such number: the average then.
    if mean <= 0.0 || of(lo) <= 1.0 {
        return mean;
    }
    for _ in 0..60 {
        let mid = (lo * hi).sqrt();
        if of(mid) > 1.0 { lo = mid } else { hi = mid }
    }
    (lo * hi).sqrt()
}

/// What stands on a man's log on an average day of the year, as a part of
/// his season's snaps: it builds up through the fall and fades to summer.
const ON_THE_LOG: f64 = 0.6;

/// His work a snap as his lessons read it: his own plays with what his
/// staff's system asks of the usual man there.
fn read(m: &Season, k: usize, asks: &[Vec<f64>]) -> f64 {
    let snaps = ON_THE_LOG * m.snaps;
    (SYSTEM_SNAPS * asks[usize::from(m.system)][k] + snaps * m.work[k]) / (SYSTEM_SNAPS + snaps)
}

fn fit(level: Level, leagues: u32, seed: u32, csv: &mut String, rows: &mut String) {
    let (mut own, mut set) = (Vec::new(), Vec::new());
    for l in 0..leagues {
        let league = test_league(level, TEAMS, seed + l * 1000);
        let game = |v: usize| u64::from(seed + l) << 20 | (v as u64) << 8 | level as u64;
        own.extend(season(&league, level, game(0)));
        for v in 0..8 {
            let mut teams = league.clone();
            for (i, t) in teams.iter_mut().enumerate() {
                let d = (3 * i + v) % 8;
                t.staff.off_scheme = OFFENSES[(i + v) % 7];
                t.staff.front = if d < 4 { Front::FourThree } else { Front::ThreeFour };
                t.staff.shell = SHELLS[d % 4];
            }
            set.extend(season(&teams, level, game(v + 1)));
        }
    }
    for m in &own {
        let of =
            |j: usize| jobs::jobs_at(m.pos).get(j).map_or(String::new(), |job| format!(",{job:?}={:.4}", m.jobs[j]));
        let work: String = (0..JOBS).map(of).collect();
        let games = rounds(level) as f64;
        writeln!(rows, "{},{},{},{:.1}{work}", level.name(), m.pos.name(), m.system, m.snaps / games).unwrap();
    }
    for pos in Position::ALL {
        let skills: Vec<Attr> = jobs::trains(pos, &[0.0; JOBS], 1.0).map(|x| x.0).collect();
        let men: Vec<&Season> = own.iter().filter(|m| m.pos == pos).collect();
        if skills.is_empty() || men.is_empty() {
            continue;
        }
        let n = men.len() as f64;
        let of = |values: &[f64], c: f64| values.iter().map(|h| worth(h / c)).sum::<f64>() / values.len() as f64;
        // What each system asks: its own regulars' number. A kicker has none.
        let mut asks: Vec<Vec<f64>> = vec![Vec::new(); SYSTEMS + 1];
        for (s, ask) in asks.iter_mut().enumerate() {
            let there: Vec<&Season> = if s == 0 {
                men.clone()
            } else {
                set.iter().filter(|m| m.pos == pos && usize::from(m.system) == s).collect()
            };
            if !there.is_empty() {
                *ask = (0..skills.len())
                    .map(|k| {
                        let v: Vec<f64> = there.iter().map(|m| m.work[k]).collect();
                        centre(&v, |c| of(&v, c))
                    })
                    .collect();
            }
        }
        // The usual man: the same with his staff's system beside his plays.
        let usual: Vec<f64> = (0..skills.len())
            .map(|k| {
                let v: Vec<f64> = men.iter().map(|m| read(m, k, &asks)).collect();
                centre(&v, |c| of(&v, c))
            })
            .collect();
        let start = |s: usize, what: &str| format!("{},{},{s},{what}", level.name(), pos.name());
        write!(csv, "{}", start(0, "jobs")).unwrap();
        for (j, job) in jobs::jobs_at(pos).iter().enumerate() {
            write!(csv, ",{job:?}={:.4}", men.iter().map(|m| m.jobs[j]).sum::<f64>() / n).unwrap();
        }
        csv.push('\n');
        for (s, ask) in asks.iter().enumerate().filter(|a| !a.1.is_empty()) {
            write!(csv, "{}", start(s, "skills")).unwrap();
            for (a, x) in skills.iter().zip(if s == 0 { &usual } else { ask }) {
                write!(csv, ",{a:?}={x:.5}").unwrap();
            }
            csv.push('\n');
        }

        println!("\n{} {}: {} regulars", level.name(), pos.name(), men.len());
        println!("{:<18} {:>7}  what the regulars learn of it   | what each system's newcomer learns", "", "a snap");
        println!("{:<18} {:>7} {:>6} {:>5} {:>5} {:>5} {:>5} |", "", "", "mean", "10%", "mid", "90%", "best");
        for (k, a) in skills.iter().enumerate() {
            let mut v: Vec<f64> = men.iter().map(|m| worth(read(m, k, &asks) / usual[k])).collect();
            v.sort_by(f64::total_cmp);
            let at = |q: usize| v[(v.len() - 1) * q / 100];
            let new: Vec<String> =
                asks[1..].iter().filter(|x| !x.is_empty()).map(|x| format!("{:.2}", worth(x[k] / usual[k]))).collect();
            println!(
                "{:<18} {:>7.4} {:>6.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} | {}",
                a.key(),
                usual[k],
                v.iter().sum::<f64>() / n,
                at(10),
                at(50),
                at(90),
                at(100),
                new.join(" ")
            );
        }
    }
}

/// What an open career's men learn of each skill for what they do, by level
/// and spot: everybody, and the men with a season's snaps behind them.
fn world(file: &str) {
    let w = afm_engine::save::read_world(std::path::Path::new(file)).unwrap_or_else(|e| panic!("{e}"));
    let mut rows: BTreeMap<(usize, usize, usize), Vec<(f64, bool)>> = BTreeMap::new();
    for p in &w.people {
        let p = &p.player;
        let Some(level) = p.learning.and(jobs::level_now(p)) else { continue };
        let uses = Uses::read(p);
        let regular = p.jobs.as_ref().is_some_and(|l| l.snaps() >= 200.0);
        for (a, _) in jobs::trains(p.position, &[0.0; JOBS], 1.0) {
            rows.entry((level as usize, p.position.index(), a.index())).or_default().push((uses.of(a), regular));
        }
    }
    println!(
        "{:<13} {:<5} {:<18} {:>6} {:>5} | {:>6} {:>5} {:>5} {:>5}",
        "", "", "", "men", "mean", "reg.", "mean", "10%", "90%"
    );
    for ((l, pos, a), v) in &rows {
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let all: Vec<f64> = v.iter().map(|x| x.0).collect();
        let mut own: Vec<f64> = v.iter().filter(|x| x.1).map(|x| x.0).collect();
        own.sort_by(f64::total_cmp);
        let at = |q: usize| own.get(own.len().saturating_sub(1) * q / 100).copied().unwrap_or(0.0);
        println!(
            "{:<13} {:<5} {:<18} {:>6} {:>5.2} | {:>6} {:>5.2} {:>5.2} {:>5.2}",
            LEVELS[*l].name(),
            Position::ALL[*pos].name(),
            Attr::ALL[*a].key(),
            all.len(),
            mean(&all),
            own.len(),
            mean(&own),
            at(10),
            at(90)
        );
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("world") => world(a.get(2).expect("job_mix world <world file>")),
        Some("fit") => {
            let num = |k: usize, d: u32| a.get(k).map_or(d, |s| s.parse().expect("a number"));
            let file = a.get(4).map_or("crates/afm-engine/data/job_mix.csv", String::as_str);
            let mut csv = String::from(
                "level,spot,system (0 the usual man; 1 + OffScheme or 1 + 4 x front + shell),jobs a snap or work a \
                 snap on each skill (job_mix fit)\n",
            );
            let mut rows = String::from("level,spot,system,snaps a game,jobs a snap\n");
            for level in LEVELS {
                fit(level, num(2, 3), num(3, 20261), &mut csv, &mut rows);
            }
            std::fs::write(file, csv).expect("the csv");
            if let Some(men) = a.get(5) {
                std::fs::write(men, rows).expect("the men's rows");
            }
        }
        _ => panic!("job_mix fit [leagues] [seed] [file] [men.csv] | world <world file>"),
    }
}
