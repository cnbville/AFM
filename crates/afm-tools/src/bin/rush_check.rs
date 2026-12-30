//! The pass rush beside real NFL tracking (`docs/match-engine.md`, "The rush
//! gets there when a real one does"): how long the passer holds the ball,
//! how deep he stands, how far the rush has come each half second, and what
//! becomes of him once a rusher is on him:
//! `rush_check <nfl|fbs|fcs|hs> [games] [seed]`, 200 games by default (about
//! 10 seconds on 4 cores).

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_tools::league::test_league;
use afm_tools::rush_timing::{AT, Read};
use afm_tools::schedule::league_pair;
use rayon::prelude::*;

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
            let mut s = GameSetup::new(&teams[h], &teams[v], level, 77_000 + g as u64);
            s.record = true;
            let mut read = Read::default();
            read.add(&play_game(&s));
            read
        })
        .collect();
    let mut all = Read::default();
    reads.into_iter().for_each(|r| all.merge(r));
    let real: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/rush_timing.json")).expect("real numbers");
    let num = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
    println!("{} straight dropbacks (real numbers, in brackets, are the NFL's)", all.drops.len());
    println!(
        "\n{:<9}{:>16}{:>16}{:>16}{:>18}",
        "seconds", "still held %", "passer deep", "line past", "nearest rusher"
    );
    for (k, at) in AT.iter().enumerate() {
        let r = |what: &str| num(&real[what][format!("{at:.1}")]);
        println!(
            "{at:<9.1}{:>8.1} ({:>5.1}){:>8.1} ({:>5.1}){:>8.1} ({:>5.1}){:>10.1} ({:>5.1})",
            100.0 * all.held(k),
            100.0 * r("held"),
            all.mean(k, 0),
            r("passer_deep"),
            all.mean(k, 1),
            r("line_deep"),
            all.mean(k, 2),
            r("nearest_rusher")
        );
    }
    let (s, on) = (&real["sacks"], &real["within_a_yard_and_a_half"]);
    let sacks = all.share(|d| d.sacked);
    println!(
        "\nsacked {:.1}% of dropbacks ({:.1}), the middle sack after {:.1} s ({:.1}), before 3 s {:.0}% of them ({:.0})",
        100.0 * sacks,
        100.0 * num(&s["share"]),
        all.sack_time(),
        num(&s["median_seconds"]),
        100.0 * all.share(|d| d.sacked && d.ended < 3.0) / sacks.max(1e-9),
        100.0 * num(&s["before_3"])
    );
    let (down, thrown, until) = all.on_him();
    println!(
        "a rusher within a yard and a half: {:.1}% of dropbacks ({:.1}); then sacked {:.0}% ({:.0}), still thrown {:.0}% ({:.0}), down {:.1} s later ({:.1})",
        100.0 * all.share(|d| d.near.is_some()),
        100.0 * num(&on["share"]),
        100.0 * down,
        100.0 * num(&on["sacked"]),
        100.0 * thrown,
        100.0 * num(&on["thrown"]),
        until,
        num(&on["seconds_until_down"])
    );
}
