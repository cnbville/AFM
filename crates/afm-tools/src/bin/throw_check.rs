//! Throws beside real NFL tracking (`docs/match-engine.md`, "The ball gets
//! there in time"): how long the ball flies by how far it is thrown, how near
//! a defender is as it gets there and what becomes of it, and the flats:
//! `throw_check <nfl|fbs|fcs|hs> [games] [seed]`, 200 games by default (about
//! 10 seconds on 4 cores).

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::player::Level;
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use afm_tools::throws::{Read, mean, share};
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
            let mut s = GameSetup::new(&teams[h], &teams[v], level, 99_000 + g as u64);
            (s.record, s.routes) = (true, true);
            let mut read = Read::default();
            read.add(&play_game(&s));
            read
        })
        .collect();
    let mut all = Read::default();
    reads.into_iter().for_each(|r| all.merge(r));
    let real: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/ball_flight.json")).expect("real numbers");
    let num = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
    let ends = |k: &str| -> (f64, f64) {
        match k.split_once('-') {
            Some((lo, hi)) => (lo.parse().unwrap_or(0.0), hi.parse().unwrap_or(99.0)),
            None => (k.trim_end_matches('+').parse().unwrap_or(0.0), 200.0),
        }
    };
    println!("{} throws at a receiver (real numbers are the NFL's)", all.throws.len());

    println!("\nseconds in the air by yards thrown along the ground:");
    println!("{:<8}{:>7}{:>9}{:>7}", "yards", "throws", "seconds", "real");
    let mut rows: Vec<_> = real["flight"].as_object().into_iter().flatten().collect();
    rows.sort_by_key(|(k, _)| ends(k).0 as i64);
    for (k, r) in rows {
        let (lo, hi) = ends(k);
        let t = all.of(|t| t.thrown >= lo && t.thrown < hi);
        println!("{k:<8}{:>7}{:>9.2}{:>7.2}", t.len(), mean(&t, |t| t.flight), num(&r["seconds"]));
    }

    println!("\nby yards to the nearest defender as it gets there:");
    println!(
        "{:<10}{:>7}{:>7}{:>9}{:>7}{:>11}{:>7}{:>9}{:>7}",
        "nearest", "share", "real", "caught", "real", "broken up", "real", "picked", "real"
    );
    let mut rows: Vec<_> = real["near"].as_object().into_iter().flatten().collect();
    rows.sort_by_key(|(k, _)| (ends(k).0 * 100.0) as i64);
    for (k, r) in rows {
        let (lo, hi) = ends(k);
        let t = all.of(|t| t.near >= lo && t.near < hi);
        let pct = |v: f64| format!("{:.1}", 100.0 * v);
        println!(
            "{k:<10}{:>7}{:>7}{:>9}{:>7}{:>11}{:>7}{:>9}{:>7}",
            pct(t.len() as f64 / all.throws.len().max(1) as f64),
            pct(num(&r["share"])),
            pct(share(&t, |t| t.caught)),
            pct(num(&r["caught"])),
            pct(share(&t, |t| t.broken_up)),
            pct(num(&r["broken_up"])),
            pct(share(&t, |t| t.picked)),
            pct(num(&r["picked"])),
        );
    }

    let (flat, r) = (all.of(|t| t.flat), &real["flat"]);
    println!(
        "\nflats: {} throws, {:.1} air yards (real {:.1}), {:.1}% past 5 yards ({:.1}), {:.1}% caught ({:.1})",
        flat.len(),
        mean(&flat, |t| t.air),
        num(&r["air_yards"]),
        100.0 * share(&flat, |t| t.air > 5.0),
        100.0 * num(&r["past_5"]),
        100.0 * share(&flat, |t| t.caught),
        100.0 * num(&r["caught"]),
    );
}
