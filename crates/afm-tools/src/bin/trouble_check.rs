//! Off-field trouble below the NFL over a year (`world/folk/offfield.rs`):
//! builds a small world on the stand-in, plays it on and prints each
//! level's cases by month against the share real college arrests have in
//! May to July, the cases by kind with the games they cost, the men sent
//! off their team, the year's rate, and what the typical team's rules do
//! to the risk at each level (`offfield::typical_rules` is read from it).
//! Usage: trouble_check [scale] [history_years] [seed] [days]

use afm_engine::calendar::Date;
use afm_engine::world::folk::Team;
use afm_engine::world::folk::offfield::{self, Kind};
use afm_engine::world::{Stage, World, WorldOptions};
use std::collections::{BTreeMap, BTreeSet};

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// One level's year.
#[derive(Default)]
struct Level {
    /// The level's players on each day, added up.
    days: u64,
    months: [u32; 12],
    /// By kind: cases, games ruled, cases that cost no game.
    kinds: BTreeMap<String, (u32, u32, u32)>,
    dismissed: u32,
}

/// The mean, least and most of the teams' rule factor.
fn factor(w: &World, name: &str, teams: impl Iterator<Item = Team>) {
    let v: Vec<f64> = teams.map(|t| offfield::rules_factor(w, Some(t))).collect();
    if v.is_empty() {
        return;
    }
    let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |a, &x| (a.0.min(x), a.1.max(x)));
    println!(
        "  {name:<12} {:>5} teams  mean {:.3}  least {lo:.3}  most {hi:.3}",
        v.len(),
        v.iter().sum::<f64>() / v.len() as f64
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(739);
    let days: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(365);
    let t0 = std::time::Instant::now();
    let mut w =
        World::new(WorldOptions { seed, scale, history_years: years, engine_from: Some(2100), ..Default::default() });
    let first = w.today;
    println!(
        "world: scale {scale}, {years} years of history, seed {seed}, built in {:.0} s",
        t0.elapsed().as_secs_f64()
    );

    println!("\nWhat the teams' rules do to the risk, beside the typical room (mean 1 keeps the level's rate)");
    factor(&w, "High school", (0..w.high_schools.len()).map(Team::High));
    factor(&w, "College", (0..w.programs.len()).map(Team::College));
    factor(&w, "NFL", (0..w.nfl.len()).map(Team::Nfl));

    let mut levels: BTreeMap<&str, Level> = BTreeMap::new();
    let mut seen: BTreeSet<(u32, i32)> = w.folk.offfield.matters.iter().map(|(&id, m)| (id, m.day.0)).collect();
    let mut off: BTreeSet<u32> = w.folk.offfield.owed.iter().filter(|x| x.off).map(|x| x.id).collect();
    for _ in 0..days {
        let d: Date = w.today;
        w.advance_day();
        for p in &w.people {
            let k = match p.stage {
                Stage::HighSchool => "High school",
                Stage::College => "College",
                _ => continue,
            };
            levels.entry(k).or_default().days += 1;
        }
        let at = |id: u32| {
            if w.folk.offfield.matters[&id].team.is_some_and(|t| matches!(t, Team::High(_))) {
                "High school"
            } else {
                "College"
            }
        };
        for (&id, m) in &w.folk.offfield.matters {
            if m.day < first || !seen.insert((id, m.day.0)) {
                continue;
            }
            let l = levels.entry(at(id)).or_default();
            l.months[m.day.parts().1 as usize - 1] += 1;
            let k = l.kinds.entry(m.kind.map_or("(older)", Kind::words).to_string()).or_default();
            k.0 += 1;
            k.1 += m.games as u32;
            k.2 += u32::from(m.games == 0);
        }
        for x in w.folk.offfield.owed.iter().filter(|x| x.off) {
            if off.insert(x.id) && x.from >= d {
                levels
                    .entry(if matches!(x.team, Team::High(_)) { "High school" } else { "College" })
                    .or_default()
                    .dismissed += 1;
            }
        }
        if w.today.parts().2 == 15 && [3, 9, 10, 11].contains(&w.today.parts().1) {
            let owe = |c: bool| {
                w.folk.offfield.owed.iter().filter(|x| matches!(x.team, Team::College(_)) == c && !x.off).count()
            };
            println!("  {}: men with games still to sit: {} college, {} high school", w.today, owe(true), owe(false));
        }
    }
    for (name, l) in &levels {
        let n: u32 = l.months.iter().sum();
        let men = l.days as f64 / days as f64;
        println!(
            "\n{name}: {n} cases among {men:.0} players in {days} days ({:.2}% a year), {} sent off the team",
            100.0 * n as f64 / men * 365.0 / days as f64,
            l.dismissed
        );
        for (m, c) in MONTHS.iter().zip(l.months) {
            println!("  {m}  {c:>4}  {:>5.1}%", 100.0 * c as f64 / n.max(1) as f64);
        }
        for (k, (c, g, none)) in &l.kinds {
            println!("  {k:<28} {c:>4} cases  {:>4.1} games each  {none} cost no game", *g as f64 / *c as f64);
        }
    }
    println!("\n{:.0} s in all", t0.elapsed().as_secs_f64());
}
