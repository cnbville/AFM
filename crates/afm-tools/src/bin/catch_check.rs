//! The moments after a catch, beside real NFL tracking
//! (`docs/match-engine.md`, "The moments after a catch"):
//! `catch_check <nfl|fbs|fcs|hs> [games] [seed]`, 200 games by default (about
//! 10 seconds on 4 cores).

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_tools::catches::{Catch, Read, summary};
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;

/// What a catch gains after it, as the shares are printed.
const GAINS: [(&str, f64, f64); 6] = [
    ("0 or less", -99.0, 0.5),
    ("1", 0.5, 1.5),
    ("2-4", 1.5, 4.5),
    ("5-9", 4.5, 9.5),
    ("10-19", 9.5, 19.5),
    ("20+", 19.5, 200.0),
];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let level = match a.get(1).map(String::as_str) {
        Some("fbs") => Level::FBS,
        Some("fcs") => Level::FCS,
        Some("hs") => Level::HS,
        _ => Level::NFL,
    };
    let games: usize = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(200);
    let seed: u32 = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(1);
    let teams = test_league(level, 32, seed);
    let reads: Vec<Read> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, v) = league_pair(g, teams.len());
            let mut s = GameSetup::new(&teams[h], &teams[v], level, 99_000 + g as u64);
            s.record = true;
            let mut read = Read::default();
            read.add(&play_game(&s));
            read
        })
        .collect();
    let mut all = Read::default();
    reads.into_iter().for_each(|r| all.merge(r));

    let real: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/after_catch.json")).expect("real numbers");
    let num = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
    println!("{} catches (real numbers are the NFL's)", all.catches.len());
    println!("\ncaught at the line or past it, no screens, by yards to the nearest defender at the catch:");
    println!(
        "{:<11}{:>8}{:>7}{:>10}{:>7}{:>14}{:>7}{:>8}{:>7}",
        "nearest", "share", "real", "up (s)", "real", "down in 0.2 s", "real", "YAC", "real"
    );
    let past = all.of(|c| c.air >= 0.0);
    let near: [(f64, f64); 8] =
        [(0.0, 0.75), (0.75, 1.25), (1.25, 1.75), (1.75, 2.5), (2.5, 3.5), (3.5, 5.0), (5.0, 7.0), (7.0, 40.0)];
    for (lo, hi) in near {
        let of: Vec<Catch> = past.iter().filter(|c| c.near >= lo && c.near < hi).copied().collect();
        let (up, down, yac) = summary(&of);
        let r = &real["by_near"][&format!("{lo}-{hi}")];
        println!(
            "{:<11}{:>7.1}%{:>6.1}%{up:>10.2}{:>7.2}{:>13.1}%{:>6.1}%{yac:>8.2}{:>7.2}",
            format!("{lo}-{hi}"),
            100.0 * of.len() as f64 / past.len().max(1) as f64,
            100.0 * num(&r["share"]),
            num(&r["up_median"]),
            100.0 * down,
            100.0 * num(&r["down_in_0.2"]),
            num(&r["yac"]),
        );
    }
    println!("\nyards after the catch (real), and the share of catches that gain so many:");
    let row = |name: &str, of: &[Catch], r: &serde_json::Value| {
        let n = of.len().max(1) as f64;
        print!("{name:<11}{:>6.2} ({:>5.2})", summary(of).2, num(&r["yac"]));
        for (k, lo, hi) in GAINS {
            let got = of.iter().filter(|c| c.yac >= lo && c.yac < hi).count() as f64 / n;
            print!("  {k} {:>2.0}% ({:.0})", 100.0 * got, 100.0 * num(&r[k]));
        }
        println!();
    };
    let book = &real["after_the_catch"];
    for (lo, hi) in [(-99, 0), (0, 5), (5, 10), (10, 15), (15, 20), (20, 30), (30, 99)] {
        // The book's air yards are whole yards.
        let of = all.of(|c| c.air.round() >= lo as f64 && c.air.round() < hi as f64);
        let k = format!("{lo} to {hi}");
        row(&k, &of, &book[&k]);
    }
    row("no screen", &all.of(|_| true), &book["no screen"]);
    let screens: Vec<Catch> = all.catches.iter().filter(|c| c.screen).copied().collect();
    row("screens", &screens, &book["screens"]);
}
