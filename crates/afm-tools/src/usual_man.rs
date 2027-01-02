//! What the usual man does on the field at each level and spot: a year of the
//! test league, its games and its practices, as a world plays it, each week
//! as heavy as the lessons it holds. An open career's lessons follow a man's
//! own plays against these numbers (`training/jobs.rs`), so they have to fit
//! the engine's plays: `bin/job_mix.rs` reads them and writes the file, and
//! `crates/afm-tools-tests/tests/usual_man.rs` says when an engine change has
//! moved them.

use crate::league::test_league;
use crate::schedule::league_pair;
use afm_engine::attributes::Attr;
use afm_engine::development::reps_ratio;
use afm_engine::game::{Front, GamePlayer, GameTeam, OffScheme, Shell, quick_game};
use afm_engine::league::depth_slots;
use afm_engine::open_learning::own_job;
use afm_engine::player::Level;
use afm_engine::positions::{POSITION_COUNT, Position};
use afm_engine::results::season_snaps;
use afm_engine::same::Same;
use afm_engine::training::jobs::{self, Count, JOBS, Log, Rep, SAME, SYSTEM_SNAPS, SYSTEMS, worth};
use afm_engine::training::rules::{Block, Tier, block_share};
use afm_engine::training::week::usual_year;
use afm_engine::training::{FAMILIES, family_of, practice};
use afm_engine::world::systems::offense;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

/// The levels in the file's order.
pub const LEVELS: [Level; 5] = [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL];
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
    weeks: Vec<Week>,
}

/// A week of his year, as his lessons read it.
struct Week {
    /// The snaps on his log (`jobs::Log`) and how often a snap he did each
    /// kind of work.
    snaps: f64,
    did: [f64; JOBS],
    /// The week's part of the year's practice, by family.
    practice: [f64; FAMILIES],
    /// His part of a starter's season before that week's game and after it.
    played: (f64, f64),
}

impl Week {
    /// How much of a year's lesson in `a` follows what he does that week:
    /// the practice week's part without the drills his room does together
    /// (`SAME`), and what the game's snaps add (`training::reps_land`).
    fn counts(&self, a: Attr) -> f64 {
        let at = |played: f64| reps_ratio(played).same_powf(a.profile().experience);
        (1.0 - SAME) * self.practice[family_of(a) as usize] + at(self.played.1) - at(self.played.0)
    }
}

impl Man {
    /// How often a snap he did each kind of work that year.
    fn work(&self) -> [f64; JOBS] {
        let n: f64 = self.weeks.iter().map(|w| w.snaps).sum();
        std::array::from_fn(|j| self.weeks.iter().map(|w| w.snaps * w.did[j]).sum::<f64>() / n.max(1.0))
    }
}

/// The ones and the twos of a team, as its practices split them.
fn lines(t: &GameTeam) -> [HashSet<u32>; 2] {
    let mut out = [HashSet::new(), HashSet::new()];
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let mut at: Vec<_> = t.players.iter().filter(|p| p.position == pos).collect();
        at.sort_by(|a, b| b.overall_at(pos).same_cmp(&a.overall_at(pos)).then(a.id.cmp(&b.id)));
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
                // The low half picks the week's situations: with the week and
                // the team in the high half alone every team ran the same
                // ones all year, and one draw moved the whole league.
                let draw = ((w * TEAMS + k + 1) as u32).wrapping_mul(0x9E37_79B1);
                let seed = key ^ (k as u64) << 48 ^ u64::from(draw);
                let b = practice::run(t, level, battle, cap, &ones, &twos, false, true, true, seed);
                let own = |p: &GamePlayer| {
                    let did = b.results.get(&p.id)?.jobs.iter().find(|x| x.0 == p.position)?;
                    Some((p.id, did.1))
                };
                let mut men: Vec<(u32, Count)> = t.players.iter().filter_map(own).collect();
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
                let at = |id: u32, part: usize| {
                    let p = h.players.iter().chain(&a.players).find(|p| p.id == id)?.position;
                    (jobs::part(p) == part).then_some(p)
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

/// Each week's part of a year's practice, by family (`rules::block_share`).
fn practice_year(level: Level) -> Vec<[f64; FAMILIES]> {
    let tier = match level {
        Level::HS => Tier::High,
        Level::NFL => Tier::Pro,
        _ => Tier::College,
    };
    let blocks: Vec<Block> = usual_year(level, 2026).iter().map(|w| w.0).collect();
    let long = |b: Block| blocks.iter().filter(|&&x| x == b).count() as f64;
    blocks.iter().map(|&b| block_share(tier, b, true).map(|x| x / long(b))).collect()
}

/// Every man's log through that year: his team's practices dealt by role
/// (`jobs::deal`), his games, and the weeks that go by.
fn year(teams: &[GameTeam], level: Level, seed: u64) -> Vec<Man> {
    let weeks = play(teams, level, seed);
    let practices = practice_year(level);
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
        let mut read: BTreeMap<u32, Vec<Week>> = BTreeMap::new();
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
                if let Some(w) = w.checked_sub(weeks.len()) {
                    let lived = read.entry(id).or_default();
                    // A kicker's games add nothing to his year (`results::reps`).
                    let snaps = ran.games.get(&id).filter(|_| !pos.is_specialist()).map_or(0.0, |c| f64::from(c.snaps));
                    let before = lived.last().map_or(0.0, |w| w.played.1);
                    let mut did = [0.0; JOBS];
                    did.iter_mut().zip(log.iter().flat_map(|l| l.shares())).for_each(|(x, (_, y))| *x = y);
                    lived.push(Week {
                        snaps: log.as_ref().map_or(0.0, |l| l.snaps()),
                        did,
                        practice: practices[w],
                        played: (before, before + snaps / season_snaps(level) * own_job(pos, level)),
                    });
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
                weeks: read.remove(&id).unwrap_or_default(),
            });
        }
    }
    out
}

/// The average of `of` over `values`, each with its weight.
fn mean(values: &[(f64, f64)], of: impl Fn(f64) -> f64) -> f64 {
    let all: f64 = values.iter().map(|x| x.1).sum();
    values.iter().map(|x| x.1 * of(x.0)).sum::<f64>() / all.max(1e-12)
}

/// The usual number of `values` (each with its weight): beside it their men
/// learn 1 on average (`jobs::worth`).
fn centre(values: &[(f64, f64)]) -> f64 {
    let plain = mean(values, |x| x);
    let of = |c: f64| mean(values, |x| worth(x / c));
    let (mut lo, mut hi) = (plain * 1e-3, plain * 4.0);
    // Work most of them never do has no such number: the average then.
    if plain <= 0.0 || of(lo) <= 1.0 {
        return plain;
    }
    for _ in 0..60 {
        let mid = (lo * hi).sqrt();
        if of(mid) > 1.0 { lo = mid } else { hi = mid }
    }
    (lo * hi).sqrt()
}

/// His work on each skill a snap, week by week, as his lessons read it, with
/// how much each week's lesson counts: his own log beside what his staff's
/// system asks of the usual man there.
fn read(m: &Man, asks: &[Vec<f64>]) -> Vec<Vec<(f64, f64)>> {
    let asked = &asks[usize::from(m.system)];
    let of = |w: &Week| {
        let own = jobs::trains(m.pos, &w.did, 1.0);
        let one = |((a, x), y): ((Attr, f64), &f64)| {
            ((SYSTEM_SNAPS * y + w.snaps * x) / (SYSTEM_SNAPS + w.snaps), w.counts(a))
        };
        own.zip(asked).map(one).collect()
    };
    m.weeks.iter().map(of).collect()
}

/// What the men of each spot learn of each skill on average, by the numbers
/// in the build, in a test league's year on today's engine. 1 as long as
/// the file's usual man is the engine's.
pub fn lessons(level: Level, seed: u32) -> Vec<(Position, Attr, f64)> {
    let men = year(&test_league(level, TEAMS, seed), level, u64::from(seed) << 20 | level as u64);
    let mut out = Vec::new();
    for pos in Position::ALL {
        let skills: Vec<Attr> = jobs::trains(pos, &[0.0; JOBS], 1.0).map(|x| x.0).collect();
        let mut learned = vec![Vec::new(); skills.len()];
        for (m, w) in men.iter().filter(|m| m.pos == pos).flat_map(|m| m.weeks.iter().map(move |w| (m, w))) {
            let mut log = None;
            Log::book(&mut log, pos, &Count { done: w.did.map(|x| (x * w.snaps) as f32), snaps: w.snaps as f32 });
            let uses = jobs::uses(level, pos, m.system, log.as_deref());
            learned.iter_mut().zip(&skills).for_each(|(v, &a)| v.push((uses.of(a), w.counts(a))));
        }
        out.extend(skills.iter().zip(&learned).map(|(&a, v)| (pos, a, mean(v, |x| x))));
    }
    out
}

/// Reads the usual man and what each system asks of him at a level into
/// `csv`, and a row for each regular into `rows`. `leagues` of the test
/// leagues also play eight years with every team in another system.
pub fn fit(level: Level, leagues: u32, seed: u32, csv: &mut String, rows: &mut String) {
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
                let value = |k: usize| work.iter().map(|w| (w[k], 1.0)).collect::<Vec<_>>();
                *ask = (0..skills.len()).map(|k| centre(&value(k))).collect();
            }
        }
        // The usual man: everybody's log with his staff's system beside it.
        let weeks: Vec<Vec<(f64, f64)>> = men.iter().flat_map(|m| read(m, &asks)).collect();
        let value = |k: usize| weeks.iter().map(|w| w[k]).collect::<Vec<_>>();
        let usual: Vec<f64> = (0..skills.len()).map(|k| centre(&value(k))).collect();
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
            let weeks: Vec<_> = read(m, &asks).iter().map(|w| w[k]).collect();
            mean(&weeks, |x| worth(x / usual[k]))
        };
        for (k, a) in skills.iter().enumerate() {
            let mut v: Vec<f64> = regulars.iter().map(|m| learns(m, k)).collect();
            v.sort_by(f64::same_cmp);
            let at = |q: usize| v[(v.len() - 1) * q / 100];
            let new: Vec<String> =
                asks[1..].iter().filter(|x| !x.is_empty()).map(|x| format!("{:.2}", worth(x[k] / usual[k]))).collect();
            println!(
                "{:<18} {:>7.4} {:>5.2} {:>6.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} | {}",
                a.key(),
                usual[k],
                mean(&value(k), |x| worth(x / usual[k])),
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
