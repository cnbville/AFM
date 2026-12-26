//! What the usual man does on the field, by level and spot, and what each
//! system asks of him (`training/jobs.rs`, `docs/reference/how-it-works/
//! open-development.md`, "What he does is what he becomes"). An open
//! career's lessons follow a man's own plays against these numbers, so they
//! are read again when the engine's plays change.
//! Usage: job_mix fit [leagues] [seed] [file] [men.csv]
//!        job_mix world <world file>
//!
//! `fit` plays test leagues of 32 teams through a year at every level, its
//! games and the practices a world runs on the engine, and writes
//! `crates/afm-engine/data/job_mix.csv`: the numbers at which the men of a
//! level learn as much of every skill on average as when everybody learned
//! the same. `leagues` of them play eight more years with every team in
//! another system, for what each system asks, and three times as many more
//! play as they are. Then it prints how far the regulars differ. 3 leagues
//! take about 15 minutes on 4 cores. `men.csv` keeps a row for each regular:
//! how often a snap of his log he did each kind of work.
//! `world` reads an open career's world: what its men's own plays make of
//! their lessons, by level and spot. The averages should stand at 1.

use afm_engine::attributes::Attr;
use afm_engine::game::{Front, GameTeam, OffScheme, Shell, quick_game};
use afm_engine::league::depth_slots;
use afm_engine::player::Level;
use afm_engine::positions::{POSITION_COUNT, Position};
use afm_engine::training::jobs::{self, Count, JOBS, Log, Rep, SYSTEM_SNAPS, SYSTEMS, Uses, worth};
use afm_engine::training::practice;
use afm_engine::training::rules::Block;
use afm_engine::training::week::usual_year;
use afm_engine::world::systems::offense;
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

const LEVELS: [Level; 5] = [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL];
const TEAMS: usize = 32;
/// Leagues that play as they are for each one that also plays every system.
const OWN: u32 = 4;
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

/// A man's year in the test league.
struct Man {
    pos: Position,
    system: u8,
    /// His game snaps.
    snaps: f64,
    /// On the field for a seventh of his side's snaps, or a kicker.
    regular: bool,
    /// His log (`jobs::Log`) every fourth week, as his lessons read it: the
    /// snaps on it and how often a snap he did each kind of work.
    log: Vec<(f64, [f64; JOBS])>,
}

impl Man {
    /// The same for the year: each kind of work a snap.
    fn work(&self) -> [f64; JOBS] {
        let n: f64 = self.log.iter().map(|x| x.0).sum();
        std::array::from_fn(|j| self.log.iter().map(|x| x.0 * x.1[j]).sum::<f64>() / n.max(1.0))
    }
}

/// The ones and the twos of a team, as its practices split them.
fn lines(t: &GameTeam) -> [HashSet<u32>; 2] {
    let mut out = [HashSet::new(), HashSet::new()];
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let mut at: Vec<_> = t.players.iter().filter(|p| p.position == pos).collect();
        at.sort_by(|a, b| b.overall_at(pos).total_cmp(&a.overall_at(pos)).then(a.id.cmp(&b.id)));
        let n = depth_slots(pos).starters;
        at.iter().take(2 * n).enumerate().for_each(|(k, p)| {
            out[usize::from(k >= n)].insert(p.id);
        });
    }
    out
}

/// A week of a league: each team's practice, and what everybody did in its
/// games.
#[derive(Default)]
struct Ran {
    practice: Vec<Vec<(u32, Count)>>,
    games: BTreeMap<u32, Count>,
}

/// A league's year as a world plays it: a game a week in season, and what
/// `training::practice` runs of every college and NFL team's week (a high
/// school's is only graded).
fn play(teams: &[GameTeam], level: Level, seed: u64) -> Vec<Ran> {
    let mut round = 0;
    let week = |(w, (block, game, battle)): (usize, &(Block, bool, Vec<_>))| {
        let key = seed ^ (w as u64 + 1) << 32;
        let mut ran = Ran::default();
        let cap = if level == Level::HS || battle.is_empty() { 0 } else { practice::ai_cap(*block) };
        if cap > 0 {
            let of = |(k, t): (usize, &GameTeam)| {
                let [ones, twos] = lines(t);
                let b = practice::run(t, level, battle, cap, &ones, &twos, false, true, key ^ (k as u64) << 48);
                let mut men: Vec<(u32, Count)> =
                    b.results.into_iter().filter_map(|(id, m)| Some((id, m.jobs?.1))).collect();
                men.sort_unstable_by_key(|x| x.0);
                men
            };
            ran.practice = teams.par_iter().enumerate().map(of).collect();
        }
        if *game {
            let of = |i: usize| {
                let (h, a) = league_pair(2 * (round * TEAMS / 2 + i) + round % 2, TEAMS);
                let (h, a) = (&teams[h], &teams[a]);
                let game = quick_game(h, a, level, key ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                // A high schooler who plays both ways is read at his own spot.
                let at = |id: u32, side: usize| {
                    let p = h.players.iter().chain(&a.players).find(|p| p.id == id)?.position;
                    (p.is_specialist() || offense(p) == (side == 0)).then_some(p)
                };
                jobs::count(&game.stats.plays, &at)
            };
            let games: Vec<Vec<(u32, Position, Count)>> = (0..TEAMS / 2).into_par_iter().map(of).collect();
            ran.games = games.into_iter().flatten().map(|(id, _, c)| (id, c)).collect();
            round += 1;
        }
        ran
    };
    usual_year(level, 2026).iter().enumerate().map(week).collect()
}

/// Every man's log through that year: his team's practices dealt by role
/// (`jobs::deal`), his games, and the weeks that go by.
fn year(teams: &[GameTeam], level: Level, seed: u64) -> Vec<Man> {
    let weeks = play(teams, level, seed);
    let at: BTreeMap<u32, Position> = teams.iter().flat_map(|t| &t.players).map(|p| (p.id, p.position)).collect();
    // How often a snap a spot did each kind of work that year.
    let mut usual = [[0.0; JOBS]; POSITION_COUNT];
    let mut snaps = [0.0; POSITION_COUNT];
    for (id, c) in weeks.iter().flat_map(|w| w.practice.iter().flatten().map(|x| (&x.0, &x.1)).chain(&w.games)) {
        let k = at[id].index();
        usual[k].iter_mut().zip(c.done).for_each(|(x, d)| *x += f64::from(d));
        snaps[k] += f64::from(c.snaps);
    }
    usual.iter_mut().zip(snaps).for_each(|(u, n)| u.iter_mut().for_each(|x| *x /= n.max(1.0)));
    let mut out = Vec::new();
    for (k, t) in teams.iter().enumerate() {
        let men: Vec<(u32, Position)> =
            t.players.iter().map(|p| (p.id, p.position)).filter(|p| !jobs::jobs_at(p.1).is_empty()).collect();
        let mut logs: BTreeMap<u32, Option<Box<Log>>> = men.iter().map(|m| (m.0, None)).collect();
        let mut read: BTreeMap<u32, Vec<(f64, [f64; JOBS])>> = BTreeMap::new();
        // Last year's work is on his log when this one starts.
        for (w, ran) in weeks.iter().enumerate().chain(weeks.iter().enumerate().map(|(w, r)| (w + weeks.len(), r))) {
            let there: Vec<&(u32, Count)> =
                ran.practice.get(k).into_iter().flatten().filter(|x| logs.contains_key(&x.0)).collect();
            let mut reps: Vec<Rep> = there
                .iter()
                .map(|&&(id, count)| {
                    let pos = at[&id];
                    Rep { pos, count, role: jobs::role(pos, logs[&id].as_deref(), &usual[pos.index()]) }
                })
                .collect();
            jobs::deal(&mut reps);
            for (x, r) in there.iter().zip(&reps) {
                Log::book(logs.get_mut(&x.0).expect("his log"), r.pos, &r.count);
            }
            for &(id, pos) in &men {
                let log = logs.get_mut(&id).expect("his log");
                if let Some(c) = ran.games.get(&id) {
                    Log::book(log, pos, c);
                }
                if w >= weeks.len() && w % 4 == 3 {
                    let mut share = [0.0; JOBS];
                    share.iter_mut().zip(log.iter().flat_map(|l| l.shares())).for_each(|(x, (_, y))| *x = y);
                    read.entry(id).or_default().push((log.as_ref().map_or(0.0, |l| l.snaps()), share));
                }
                Log::week(log);
            }
        }
        let played = |id: u32| weeks.iter().filter_map(|w| w.games.get(&id)).map(|c| f64::from(c.snaps)).sum::<f64>();
        for &(id, pos) in &men {
            let side = |p: &(u32, Position)| !p.1.is_specialist() && offense(p.1) == offense(pos);
            let side: f64 = men.iter().filter(|p| side(p)).map(|p| played(p.0) / 11.0).sum();
            let snaps = played(id);
            out.push(Man {
                pos,
                system: jobs::system(pos, t.staff.off_scheme, t.staff.front, t.staff.shell),
                snaps,
                regular: snaps >= if pos.is_specialist() { 20.0 } else { (side / 7.0).max(20.0) },
                log: read.remove(&id).unwrap_or_default(),
            });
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

/// His work on each skill a snap, week by week, as his lessons read it: his
/// own log with what his staff's system asks of the usual man there.
fn read(m: &Man, asks: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let asked = &asks[usize::from(m.system)];
    let of = |&(snaps, ref jobs): &(f64, [f64; JOBS])| {
        let own = jobs::trains(m.pos, jobs, 1.0);
        own.zip(asked).map(|((_, x), y)| (SYSTEM_SNAPS * y + snaps * x) / (SYSTEM_SNAPS + snaps)).collect()
    };
    m.log.iter().map(of).collect()
}

fn fit(level: Level, leagues: u32, seed: u32, csv: &mut String, rows: &mut String) {
    let (mut own, mut set) = (Vec::new(), Vec::new());
    for l in 0..OWN * leagues {
        let league = test_league(level, TEAMS, seed + l * 1000);
        let game = |v: usize| u64::from(seed + l) << 20 | (v as u64) << 8 | level as u64;
        own.extend(year(&league, level, game(0)));
        for v in 0..if l < leagues { 8 } else { 0 } {
            let mut teams = league.clone();
            for (i, t) in teams.iter_mut().enumerate() {
                let d = (3 * i + v) % 8;
                t.staff.off_scheme = OFFENSES[(i + v) % 7];
                t.staff.front = if d < 4 { Front::FourThree } else { Front::ThreeFour };
                t.staff.shell = SHELLS[d % 4];
            }
            set.extend(year(&teams, level, game(v + 1)).into_iter().filter(|m| m.regular));
        }
    }
    let games = usual_year(level, 2026).iter().filter(|w| w.1).count() as f64;
    for m in own.iter().filter(|m| m.regular) {
        let jobs: String =
            jobs::jobs_at(m.pos).iter().zip(m.work()).map(|(job, x)| format!(",{job:?}={x:.4}")).collect();
        writeln!(rows, "{},{},{},{:.1}{jobs}", level.name(), m.pos.name(), m.system, m.snaps / games).unwrap();
    }
    for pos in Position::ALL {
        let skills: Vec<Attr> = jobs::trains(pos, &[0.0; JOBS], 1.0).map(|x| x.0).collect();
        let men: Vec<&Man> = own.iter().filter(|m| m.pos == pos).collect();
        let regulars: Vec<&Man> = men.iter().copied().filter(|m| m.regular).collect();
        if skills.is_empty() || regulars.is_empty() {
            continue;
        }
        let of = |values: &[f64], c: f64| values.iter().map(|h| worth(h / c)).sum::<f64>() / values.len() as f64;
        // What each system asks: its own regulars' number. A kicker has none.
        let mut asks: Vec<Vec<f64>> = vec![Vec::new(); SYSTEMS + 1];
        for (s, ask) in asks.iter_mut().enumerate() {
            let there: Vec<&Man> = if s == 0 {
                regulars.clone()
            } else {
                set.iter().filter(|m| m.pos == pos && usize::from(m.system) == s).collect()
            };
            if !there.is_empty() {
                let work: Vec<Vec<f64>> =
                    there.iter().map(|m| jobs::trains(pos, &m.work(), 1.0).map(|x| x.1).collect()).collect();
                let value = |k: usize| work.iter().map(|w| w[k]).collect::<Vec<f64>>();
                *ask = (0..skills.len()).map(|k| centre(&value(k), |c| of(&value(k), c))).collect();
            }
        }
        // The usual man: everybody's log with his staff's system beside it.
        let weeks: Vec<Vec<f64>> = men.iter().flat_map(|m| read(m, &asks)).collect();
        let value = |k: usize| weeks.iter().map(|w| w[k]).collect::<Vec<f64>>();
        let usual: Vec<f64> = (0..skills.len())
            .map(|k| {
                let v = value(k);
                centre(&v, |c| of(&v, c))
            })
            .collect();
        let start = |s: usize, what: &str| format!("{},{},{s},{what}", level.name(), pos.name());
        write!(csv, "{}", start(0, "jobs")).unwrap();
        let work: Vec<[f64; JOBS]> = regulars.iter().map(|m| m.work()).collect();
        for (j, job) in jobs::jobs_at(pos).iter().enumerate() {
            write!(csv, ",{job:?}={:.4}", work.iter().map(|w| w[j]).sum::<f64>() / work.len() as f64).unwrap();
        }
        csv.push('\n');
        for (s, ask) in asks.iter().enumerate().filter(|a| !a.1.is_empty()) {
            write!(csv, "{}", start(s, "skills")).unwrap();
            for (a, x) in skills.iter().zip(if s == 0 { &usual } else { ask }) {
                write!(csv, ",{a:?}={x:.5}").unwrap();
            }
            csv.push('\n');
        }

        println!("\n{} {}: {} men, {} regulars", level.name(), pos.name(), men.len(), regulars.len());
        println!(
            "{:<18} {:>7} {:>5}  what the regulars learn of it   | what each system's newcomer learns",
            "", "", ""
        );
        println!(
            "{:<18} {:>7} {:>5} {:>6} {:>5} {:>5} {:>5} {:>5} |",
            "", "a snap", "all", "mean", "10%", "mid", "90%", "best"
        );
        let learns = |m: &Man, k: usize| {
            let w = read(m, &asks);
            w.iter().map(|w| worth(w[k] / usual[k])).sum::<f64>() / w.len() as f64
        };
        for (k, a) in skills.iter().enumerate() {
            let mut v: Vec<f64> = regulars.iter().map(|m| learns(m, k)).collect();
            v.sort_by(f64::total_cmp);
            let at = |q: usize| v[(v.len() - 1) * q / 100];
            let new: Vec<String> =
                asks[1..].iter().filter(|x| !x.is_empty()).map(|x| format!("{:.2}", worth(x[k] / usual[k]))).collect();
            println!(
                "{:<18} {:>7.4} {:>5.2} {:>6.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} | {}",
                a.key(),
                usual[k],
                of(&value(k), usual[k]),
                v.iter().sum::<f64>() / v.len() as f64,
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
