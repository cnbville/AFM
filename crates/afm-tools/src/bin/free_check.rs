//! Receivers with nobody near them, beside real NFL tracking
//! (`docs/match-engine.md`, "Receivers nobody covers"):
//! `free_check <nfl|fbs|hs> [games] [seed]`, 40 games by default (about 20
//! seconds on 4 cores).

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_engine::same::Same;
use afm_tools::free::{Read, Room};
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;
use std::collections::HashMap;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let level = match a.get(1).map(String::as_str) {
        Some("fbs") => Level::FBS,
        Some("hs") => Level::HS,
        _ => Level::NFL,
    };
    let games: usize = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(40);
    let seed: u32 = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(3);
    let teams = test_league(level, 32, seed);
    let positions: HashMap<u32, _> = teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    let reads: Vec<Read> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, v) = league_pair(g, teams.len());
            let mut s = GameSetup::new(&teams[h], &teams[v], level, 99_000 + g as u64);
            s.record = true;
            let mut read = Read::default();
            read.add(&play_game(&s), &positions);
            read
        })
        .collect();
    let mut all = Read::default();
    reads.into_iter().for_each(|r| all.merge(r));

    let real: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/receivers_free.json")).expect("real numbers");
    let at = &real["at_the_throw"];
    println!("{} dropbacks (real numbers are the NFL's)", all.dropbacks);
    println!(
        "{:<18}{:>9}{:>8}{:>10}{:>8}{:>10}{:>8}",
        "3+ yards past", "median", "real", "over 7 yd", "real", "per 100", "real"
    );
    let row = |name: &str, which: &dyn Fn(&Room) -> bool, r: &serde_json::Value| {
        let mut near: Vec<f64> = all.rooms.iter().filter(|q| which(q)).map(|q| q.near).collect();
        near.sort_by(f64::same_cmp);
        let n = near.len().max(1) as f64;
        let real = |k: &str| r[k].as_f64().unwrap_or(f64::NAN);
        println!(
            "{name:<18}{:>9.2}{:>8.2}{:>9.1}%{:>7.1}%{:>10.1}{:>8.1}",
            near.get(near.len() / 2).copied().unwrap_or(0.0),
            real("median"),
            100.0 * near.iter().filter(|&&d| d > 7.0).count() as f64 / n,
            100.0 * real("over_7"),
            all.free(which),
            real("over_7_per_100_dropbacks"),
        );
    };
    row("all", &|_| true, &at["all"]);
    row("targets", &|r| r.target, &at["targets"]);
    row("play action", &|r| r.fake, &at["play_action"]);
    row("no play action", &|r| !r.fake, &at["no_play_action"]);
    for (lo, hi) in [(3.0, 8.0), (8.0, 15.0), (15.0, 25.0)] {
        let k = format!("{lo:.0}-{hi:.0}");
        row(&format!("{k} yards"), &|r| r.depth >= lo && r.depth < hi, &at["by_depth"][&k]);
    }

    println!("\ncaught, by the target's room when the ball leaves (real)");
    let bands = &real["caught_by_room"]["bands"];
    for (lo, hi) in [(-20.0, 0.0), (0.0, 5.0), (5.0, 10.0), (10.0, 15.0), (15.0, 20.0), (20.0, 70.0)] {
        let k = format!("{lo:.0}-{hi:.0}");
        let of: Vec<_> = all.throws.iter().filter(|t| t.air >= lo && t.air < hi).collect();
        let share = |f: &dyn Fn(&&afm_tools::free::Throw) -> bool| {
            100.0 * of.iter().copied().filter(f).count() as f64 / of.len().max(1) as f64
        };
        print!("{k:>7} air: picked {:>4.1}% broken up {:>4.1}% |", share(&|t| t.picked), share(&|t| t.broken_up));
        for (a, b) in [(0.0, 2.0), (2.0, 4.0), (4.0, 5.0), (5.0, 7.0), (7.0, 40.0)] {
            let q: Vec<_> = of.iter().filter(|t| t.near >= a && t.near < b).collect();
            let got = 100.0 * q.iter().filter(|t| t.caught).count() as f64 / q.len().max(1) as f64;
            let (mut n, mut c) = (0.0, 0.0);
            for (x, y) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 7), (7, 40)] {
                if x as f64 >= a && y as f64 <= b {
                    let v = &bands[&k][&format!("{x}-{y}")];
                    let m = v[0].as_f64().unwrap_or(0.0);
                    n += m;
                    c += m * v[1].as_f64().unwrap_or(0.0);
                }
            }
            print!(" {a:.0}-{b:.0}: {got:>3.0}% ({:.0}%)", 100.0 * c / f64::max(n, 1.0));
        }
        println!();
    }
}
