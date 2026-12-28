//! What each linebacker job pays for, from the games (`fit_check backers`,
//! item 3 of the linebacker fixes, 2026-12-27). It makes
//! `crates/afm-engine/data/spot_values.csv`, which the depth chart rates
//! the Mike, the Will and the Sam by (`afm_engine::spots::spot_rating`).
//!
//! The nightly value tables move every man on a team at once and read whole
//! games' points, which suits a job's worth in a season but leaves a single
//! linebacker's rating at a single job in the noise. Here only the three
//! starting linebackers of both teams change, and every scrimmage snap a
//! man plays at his job is read by its expected points. Each man is the
//! league's typical starting linebacker with all 67 ratings moved up to
//! `RATING` points either way, and his height, weight and arms; no man
//! carries a flaw, a tool or a habit. One least-squares fit a job, with a
//! term for each defense and each offense, gives what a point of each
//! rating saves on a snap. The games are cut into `BLOCKS`, and leaving one
//! out at a time gives each number's noise.
//!
//! `play <level> <games> <seed> <out>` plays them and keeps the sums.
//! `table <data file> <folders...>` reads the levels together (`table`).

use afm_engine::same::Same;
use std::io::Write;
use std::path::{Path, PathBuf};

use afm_engine::attributes::Attr;
use afm_engine::game::roster::{Front, GamePlayer, GameTeam, depth_chart};
use afm_engine::game::{Conditions, PlayType, Venue, quick_game_in};
use afm_engine::player::{Level, Player};
use afm_engine::positions::{Position, overall_for};
use afm_engine::spots::Spot;
use rayon::prelude::*;

use super::values::invert;
use crate::ab::{Knob, Part, change_one};
use crate::league::test_league_people;
use crate::schedule::league_pair;

/// The jobs, in depth order as a team's order names them, with the slot
/// each shows on the play log (`PlayRecord::roles`).
const JOBS: [(Spot, u8); 3] = [(Spot::SAM, 5), (Spot::MLB, 6), (Spot::OLB, 7)];
/// How far a rating moves (points), a height and an arm (inches) and a
/// weight (its share).
const RATING: f64 = 20.0;
const HEIGHT: f64 = 2.5;
const ARM: f64 = 1.0;
const WEIGHT: f64 = 0.08;
const TEAMS: usize = 32;
const BLOCKS: usize = 20;
/// Games a part: the parts of a block are played side by side.
const PART: usize = 100;
/// The ratings, then his height, weight and arms.
const N_ATTR: usize = Attr::ALL.len();
const NX: usize = N_ATTR + 3;
const HEIGHT_AT: usize = N_ATTR;
const WEIGHT_AT: usize = N_ATTR + 1;
/// With a term for each defense and each offense.
const W: usize = NX + 2 * TEAMS;
/// One job's sums in a block: snaps, points saved, squares, X'y, X'X.
const LEN: usize = 3 + W + W * W;

struct Draw(u64);

impl Draw {
    /// Up to one either way.
    fn pm(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        2.0 * (((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64) - 1.0
    }
}

/// Each team's linebackers in depth order.
fn backers(league: &[(GameTeam, Vec<Player>)], level: Level) -> Vec<Vec<usize>> {
    let margin = if level == Level::HS { 4.0 } else { 99.0 };
    league
        .iter()
        .map(|(t, _)| {
            let d = depth_chart(t, margin);
            d.list(Position::LB).iter().copied().filter(|&i| t.players[i].position == Position::LB).collect()
        })
        .collect()
}

/// The league's typical starting linebacker: ratings, height, weight, arms.
struct Typical {
    attrs: Vec<f64>,
    height: f64,
    weight: f64,
    arm: f64,
}

fn typical(league: &[(GameTeam, Vec<Player>)], lbs: &[Vec<usize>]) -> Typical {
    let men: Vec<&GamePlayer> =
        lbs.iter().enumerate().flat_map(|(k, v)| v.iter().take(3).map(move |&i| &league[k].0.players[i])).collect();
    let mean = |f: &dyn Fn(&GamePlayer) -> f64| men.iter().map(|p| f(p)).sum::<f64>() / men.len() as f64;
    Typical {
        attrs: Attr::ALL.iter().map(|&x| mean(&|p| p.attrs.get(x))).collect(),
        height: mean(&|p| p.height),
        weight: mean(&|p| p.weight),
        arm: mean(&|p| p.arm),
    }
}

/// Makes a starter the typical man with every input moved, and says how far
/// each ended up from him.
fn move_man(p: &mut GamePlayer, person: &Player, typ: &Typical, level: Level, r: &mut Draw) -> Vec<(usize, f64)> {
    let mut knobs = vec![
        Knob::Set(Part::Height, typ.height + HEIGHT * r.pm()),
        Knob::Set(Part::Weight, typ.weight * (1.0 + WEIGHT * r.pm())),
        Knob::Set(Part::Arm, typ.arm + ARM * r.pm()),
    ];
    for (j, &a) in Attr::ALL.iter().enumerate() {
        knobs.push(Knob::Rating(a, typ.attrs[j] + RATING * r.pm() - p.attrs.get(a)));
    }
    change_one(p, person, &knobs, level);
    p.craft.clear();
    p.tend = Default::default();
    let mut x: Vec<(usize, f64)> =
        Attr::ALL.iter().enumerate().map(|(j, &a)| (j, p.attrs.get(a) - typ.attrs[j])).collect();
    x.extend([(N_ATTR, p.height - typ.height), (N_ATTR + 1, p.weight - typ.weight), (N_ATTR + 2, p.arm - typ.arm)]);
    x
}

/// Snaps by front (4-3, 3-4): each job's, then all.
type Shares = [[f64; 4]; 2];

/// What a run plays with: the league, each team's linebackers in it and the
/// typical man.
struct Run {
    league: Vec<(GameTeam, Vec<Player>)>,
    lbs: Vec<Vec<usize>>,
    typ: Typical,
    level: Level,
    seed: u32,
}

/// The sums of some games.
struct Sums {
    acc: Vec<f64>,
    shares: Shares,
}

impl Sums {
    fn new() -> Self {
        Sums { acc: vec![0.0; JOBS.len() * LEN], shares: Shares::default() }
    }

    fn add(&mut self, o: &Sums) {
        for (x, y) in self.acc.iter_mut().zip(&o.acc) {
            *x += y;
        }
        for (x, y) in self.shares.iter_mut().flatten().zip(o.shares.iter().flatten()) {
            *x += y;
        }
    }
}

/// A man's id and what was moved on him.
type Moved = (u32, Vec<(usize, f64)>);

fn game(run: &Run, g: usize, sums: &mut Sums) {
    let Run { league, lbs, typ, level, seed } = run;
    let (level, seed) = (*level, *seed);
    let Sums { acc, shares } = sums;
    let (h, a) = league_pair(g, TEAMS);
    let gs = ((seed as u64) << 40) ^ (g as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut r = Draw(gs ^ 0x7A1E_0000_5EED_0000);
    let mut teams = Vec::new();
    let mut moved: Vec<Vec<Moved>> = Vec::new();
    for k in [h, a] {
        let mut t = league[k].0.clone();
        let mut men = Vec::new();
        for &i in lbs[k].iter().take(JOBS.len()) {
            let x = move_man(&mut t.players[i], &league[k].1[i], typ, level, &mut r);
            // Every man knows every job, so a snap reads only his ratings.
            for (s, _) in JOBS {
                t.players[i].spots_played |= s.bit();
            }
            men.push((t.players[i].id, x));
        }
        // The order names the jobs, so the seating can't pick by rating.
        let order: Vec<u32> = lbs[k].iter().map(|&i| t.players[i].id).collect();
        t.order.retain(|o| o.0 != Position::LB);
        t.ranked.retain(|p| *p != Position::LB);
        t.order.push((Position::LB, order));
        moved.push(men);
        teams.push(t);
    }
    let venue =
        Venue { cond: Conditions { crowd: 0.65, ..Conditions::default() }, wear: [0.0, 0.012], ..Venue::default() };
    let res = quick_game_in(&teams[0], &teams[1], level, gs, Default::default(), venue);
    let mut tot = [[[0.0f64; 3]; 3]; 2];
    for p in &res.stats.plays {
        let scrimmage = matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble);
        if !scrimmage || p.roles[1].is_empty() {
            continue;
        }
        let d = 1 - p.offense;
        let f = (teams[d].staff.front == Front::ThreeFour) as usize;
        shares[f][3] += 1.0;
        for (&id, role) in p.on_field[1].iter().zip(&p.roles[1]) {
            let Some(s) = JOBS.iter().position(|j| j.1 == *role) else { continue };
            shares[f][s] += 1.0;
            // The man named to the job, not a backup's snap.
            if moved[d].get(s).is_some_and(|m| m.0 == id) {
                let c = &mut tot[d][s];
                c[0] += 1.0;
                c[1] -= p.epa;
                c[2] += p.epa * p.epa;
            }
        }
    }
    for d in 0..2 {
        let (us, them) = if d == 0 { (h, a) } else { (a, h) };
        for s in 0..JOBS.len() {
            let [n, y, yy] = tot[d][s];
            if n == 0.0 {
                continue;
            }
            let mut x = moved[d][s].1.clone();
            x.extend([(NX + us, 1.0), (NX + TEAMS + them, 1.0)]);
            let v = &mut acc[s * LEN..(s + 1) * LEN];
            v[0] += n;
            v[1] += y;
            v[2] += yy;
            for &(i, xi) in &x {
                v[3 + i] += xi * y;
                for &(j, xj) in &x {
                    v[3 + W + i * W + j] += n * xi * xj;
                }
            }
        }
    }
}

/// Plays a level's games and keeps their sums, a block at a time, with who
/// was on the field and the league's linebackers' overalls.
pub fn play(level: Level, games: usize, seed: u32, out: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let league = test_league_people(level, TEAMS, seed);
    let lbs = backers(&league, level);
    let typ = typical(&league, &lbs);
    let mut f = std::io::BufWriter::new(std::fs::File::create(out.join("sums.bin")).map_err(|e| e.to_string())?);
    let per = games / BLOCKS;
    let run = Run { league, lbs, typ, level, seed };
    let mut shares = Shares::default();
    let t0 = std::time::Instant::now();
    for b in 0..BLOCKS {
        // A few games a part, the parts added up in their own order: the
        // same seed writes the same sums on any machine.
        let parts: Vec<Sums> = (0..per.div_ceil(PART))
            .into_par_iter()
            .map(|p| {
                let mut sums = Sums::new();
                for g in p * PART..((p + 1) * PART).min(per) {
                    game(&run, b * per + g, &mut sums);
                }
                sums
            })
            .collect();
        let mut sums = Sums::new();
        for p in &parts {
            sums.add(p);
        }
        for (x, y) in shares.iter_mut().flatten().zip(sums.shares.iter().flatten()) {
            *x += y;
        }
        for x in sums.acc {
            f.write_all(&x.to_le_bytes()).map_err(|e| e.to_string())?;
        }
        eprintln!("block {b} of {BLOCKS}: {:.0} s", t0.elapsed().as_secs_f64());
    }
    f.flush().map_err(|e| e.to_string())?;
    // The typical man, and the shape of the league's own starters, for the
    // scale and for the check on real men.
    let mut men = String::from("overall,Height,Weight");
    for a in Attr::ALL {
        men += &format!(",{a:?}");
    }
    for (k, v) in run.lbs.iter().enumerate() {
        for &i in v.iter().take(JOBS.len()) {
            let p = &run.league[k].0.players[i];
            men += &format!("\n{},{},{}", overall_for(Position::LB, &p.attrs), p.height, p.weight);
            for a in Attr::ALL {
                men += &format!(",{}", p.attrs.get(a));
            }
        }
    }
    std::fs::write(out.join("men.csv"), men + "\n").map_err(|e| e.to_string())?;
    let mut s = String::from("front,sam,mike,will,snaps\n");
    for (n, x) in ["4-3", "3-4"].iter().zip(shares) {
        s += &format!("{n},{},{},{},{}\n", x[0] / x[3], x[1] / x[3], x[2] / x[3], x[3]);
    }
    print!("{s}");
    std::fs::write(out.join("shares.csv"), s).map_err(|e| e.to_string())
}

/// How far past its noise a weight must stand to be kept (standard errors).
const KEEP: f64 = 3.0;

/// The share of a linebacker's snaps the engine must read a rating on, at
/// some level, for it to be weighed.
const READ: f64 = 0.005;

/// Whether an input can pay a linebacker at all: a rating the engine reads
/// on his snaps (`data/value/engine_reads.csv`, the nightly's own count),
/// his Stamina, which works between snaps, and his height and weight. A
/// long snapper's rating is moved with the rest, so whatever it shows is
/// noise. His arms are printed and left out: a depth chart doesn't have them.
fn weighed(i: usize) -> bool {
    const READS: &str = include_str!("../../../afm-engine/data/value/engine_reads.csv");
    let name = input_name(i);
    i == HEIGHT_AT
        || i == WEIGHT_AT
        || name == "Stamina"
        || READS
            .lines()
            .map(|l| l.split(',').collect::<Vec<_>>())
            .any(|f| f.len() > 4 && f[1] == "LB" && f[2] == name && f[4].parse::<f64>().is_ok_and(|read| read >= READ))
}

/// One level's read of a job: what a point of each input saves on a snap
/// and its noise, and what a point on every rating does.
struct JobRead {
    slope: Vec<f64>,
    noise: Vec<f64>,
    point: f64,
    point_noise: f64,
}

fn slopes(v: &[f64]) -> Vec<f64> {
    let n = v[0];
    let mut xx: Vec<f64> = v[3 + W..].iter().map(|x| x / n).collect();
    for i in 0..W {
        // The two sets of team terms add up to the same thing.
        xx[i * W + i] += 1e-6;
    }
    let inv = invert(&xx, W);
    (0..NX).map(|i| (0..W).map(|j| inv[i * W + j] * v[3 + j] / n).sum()).collect()
}

fn read_job(sums: &[f64], s: usize) -> JobRead {
    let block = |b: usize| &sums[(b * JOBS.len() + s) * LEN..(b * JOBS.len() + s + 1) * LEN];
    let mut all = vec![0.0; LEN];
    for b in 0..BLOCKS {
        for (x, y) in all.iter_mut().zip(block(b)) {
            *x += y;
        }
    }
    let slope = slopes(&all);
    // Each block left out in turn (the jackknife).
    let without: Vec<Vec<f64>> = (0..BLOCKS)
        .into_par_iter()
        .map(|b| slopes(&all.iter().zip(block(b)).map(|(x, y)| x - y).collect::<Vec<f64>>()))
        .collect();
    let spread = |f: &dyn Fn(&[f64]) -> f64| {
        let v: Vec<f64> = without.iter().map(|w| f(w)).collect();
        let m = v.iter().sum::<f64>() / v.len() as f64;
        ((v.len() - 1) as f64 / v.len() as f64 * v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>()).sqrt()
    };
    let ratings = |w: &[f64]| w[..N_ATTR].iter().sum::<f64>();
    JobRead {
        noise: (0..NX).map(|i| spread(&|w| w[i])).collect(),
        point: ratings(&slope),
        point_noise: spread(&ratings),
        slope,
    }
}

fn input_name(i: usize) -> String {
    match i.checked_sub(N_ATTR) {
        None => format!("{:?}", Attr::ALL[i]),
        Some(k) => ["Height", "Weight", "Arm"][k].into(),
    }
}

/// Mean of numbers by their noise, with its own noise.
fn weighted(v: &[(f64, f64)]) -> (f64, f64) {
    let sw: f64 = v.iter().map(|x| x.1.same_powi(-2)).sum();
    (v.iter().map(|x| x.0 * x.1.same_powi(-2)).sum::<f64>() / sw, sw.same_powf(-0.5))
}

/// Reads the levels' sums into the game's file.
///
/// Every level's slopes at a job are first told as shares of what a point
/// on every rating is worth there, so a league where a linebacker counts
/// for more weighs his ratings the same way. The levels are read together,
/// each by its noise. A rating is then worth the same at all three jobs
/// unless the games tell them apart (a chi-square test at 5%), and where
/// they do each job's own is pulled toward the shared one by its noise: a
/// difference between the jobs is never the noise of three separate reads.
/// A weight is kept past `KEEP` of its noise when it can pay at all
/// (`weighed`), and only a rating that helps is one.
pub fn table(data: &Path, dirs: &[PathBuf]) -> Result<(), String> {
    let read = |p: PathBuf| std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()));
    let mut levels: Vec<Vec<JobRead>> = Vec::new();
    let mut shares: Vec<[f64; 3]> = Vec::new();
    // The league's own starters: overall, height, weight, ratings.
    let mut men: Vec<Vec<Vec<f64>>> = Vec::new();
    for d in dirs {
        let sums: Vec<f64> =
            read(d.join("sums.bin"))?.as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect();
        if sums.len() != BLOCKS * JOBS.len() * LEN {
            return Err(format!("{}: {} numbers, not a whole run", d.display(), sums.len()));
        }
        let jobs: Vec<JobRead> = (0..JOBS.len()).map(|s| read_job(&sums, s)).collect();
        let rows = |name: &str| -> Result<Vec<Vec<f64>>, String> {
            let t = String::from_utf8(read(d.join(name))?).map_err(|e| e.to_string())?;
            Ok(t.lines().skip(1).map(|l| l.split(',').filter_map(|x| x.parse().ok()).collect()).collect())
        };
        // The Sam's job exists in the 4-3; the other two are every front's.
        let f: Vec<Vec<f64>> = rows("shares.csv")?;
        let all: f64 = f.iter().map(|r| r[3]).sum();
        let mean = |s: usize| f.iter().map(|r| r[s] * r[3]).sum::<f64>() / all;
        shares.push([f[0][0], mean(1), mean(2)]);
        println!("{}", d.display());
        for (s, j) in jobs.iter().enumerate() {
            println!(
                "  {:?}: a point on every rating saves {:.5} ± {:.5} points a snap, on the field for {:.3} of them",
                JOBS[s].0,
                j.point,
                j.point_noise,
                shares.last().unwrap()[s]
            );
        }
        men.push(rows("men.csv")?);
        levels.push(jobs);
    }
    // Each job's shares over the levels.
    let mut by_job = vec![vec![(0.0, 0.0); NX]; JOBS.len()];
    let mut apart = [0.0; 3];
    for (s, row) in by_job.iter_mut().enumerate() {
        for (i, x) in row.iter_mut().enumerate() {
            let v: Vec<(f64, f64)> =
                levels.iter().map(|l| (l[s].slope[i] / l[s].point, l[s].noise[i] / l[s].point)).collect();
            *x = weighted(&v);
            apart[s] += v.iter().map(|y| ((y.0 - x.0) / y.1).same_powi(2)).sum::<f64>() / NX as f64;
        }
    }
    let df = levels.len().saturating_sub(1).max(1) as f64;
    println!("levels apart (1 is noise): {:?}", apart.map(|x| (100.0 * x / df).round() / 100.0));
    let mut w = vec![[0.0; 3]; NX];
    println!("{:<20} {:>16}  {:>8}  each job's own", "input", "shared", "apart");
    for (i, out) in w.iter_mut().enumerate() {
        let v: Vec<(f64, f64)> = by_job.iter().map(|r| r[i]).collect();
        let (m, _) = weighted(&v);
        let q: f64 = v.iter().map(|x| ((x.0 - m) / x.1).same_powi(2)).sum();
        let df = (v.len() - 1) as f64;
        let tau2 = if q > super::values::chi2_95(df) {
            let (a, b) = v.iter().fold((0.0, 0.0), |t, x| (t.0 + x.1.same_powi(-2), t.1 + x.1.same_powi(-4)));
            ((q - df) / (a - b / a)).max(0.0)
        } else {
            0.0
        };
        let can = weighed(i);
        let (m, se) = weighted(&v.iter().map(|x| (x.0, (x.1.same_powi(2) + tau2).sqrt())).collect::<Vec<_>>());
        for (s, x) in v.iter().enumerate() {
            let pull = tau2 / (tau2 + x.1.same_powi(2));
            let own = m + pull * (x.0 - m);
            // The noise of his own, between the shared one's and its own.
            let noise = if tau2 > 0.0 { (pull * x.1.same_powi(2)).sqrt().max(se.min(x.1)) } else { se };
            let helps = own > 0.0 || i >= N_ATTR;
            out[s] = if can && helps && own.abs() > KEEP * noise { own } else { 0.0 };
        }
        if out.iter().any(|x| *x != 0.0) || m.abs() > KEEP * se {
            let own: Vec<String> = v.iter().map(|x| format!("{:+.4} ± {:.4}", x.0, x.1)).collect();
            let kept = if out.iter().all(|x| *x == 0.0) { "  left out" } else { "" };
            println!("{:<20} {m:+.4} ± {se:.4}  {q:>8.1}  {}{kept}", input_name(i), own.join("  "));
        }
    }
    let mut csv = String::from(
        "# Made by `fit_check backers table` (crates/afm-tools/src/fit/backers.rs), never by hand: what a\n\
         # linebacker's ratings and his size pay at each of his jobs on a snap, as shares of a point on\n\
         # every rating; `base` sets the scale to his overall; `worth` is the job over a game, the Mike as 1.\n\
         spot,input,value\n",
    );
    for (s, (spot, _)) in JOBS.iter().enumerate() {
        let sum: f64 = w[..N_ATTR].iter().map(|x| x[s]).sum();
        let (per_inch, per_lb) = (w[HEIGHT_AT][s] / sum, w[WEIGHT_AT][s] / sum);
        for (i, x) in w[..N_ATTR].iter().enumerate().filter(|x| x.1[s] != 0.0) {
            csv += &format!("{},{},{:.5}\n", spot.name(), input_name(i), x[s] / sum);
        }
        csv += &format!("{0},Height,{per_inch:.5}\n{0},Weight,{per_lb:.5}\n", spot.name());
        // The typical starter reads as good at the job as he is overall.
        let off = |m: &Vec<f64>| {
            m[0] - per_inch * m[1] - per_lb * m[2] - (0..N_ATTR).map(|i| w[i][s] / sum * m[3 + i]).sum::<f64>()
        };
        let by_level: Vec<f64> = men.iter().map(|v| v.iter().map(off).sum::<f64>() / v.len() as f64).collect();
        let base = by_level.iter().sum::<f64>() / by_level.len() as f64;
        println!("{spot:?}: base {base:.2}, by level {by_level:.2?}");
        csv += &format!("{},base,{base:.3}\n", spot.name());
        let worth = levels.iter().zip(&shares).map(|(l, n)| l[s].point * n[s] / (l[1].point * n[1])).sum::<f64>()
            / levels.len() as f64;
        csv += &format!("{},worth,{worth:.3}\n", spot.name());
    }
    std::fs::write(data, csv).map_err(|e| format!("{}: {e}", data.display()))
}
