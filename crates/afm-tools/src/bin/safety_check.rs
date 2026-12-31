//! How deep the safeties and corners stand and move by yards to the goal line
//! beside real NFL tracking (`data/real-world/red_zone.json`,
//! `docs/match-engine.md`, "The short field"): safeties on runs, corners on
//! dropbacks in man and zone. `safety_check <nfl|fbs|fcs|hs> [games] [seed]`,
//! 100 games by default (about 10 seconds on 4 cores).

use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_tools::safeties::{FROM, STEPS, Snaps, read};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let level = match a.get(1).map(String::as_str) {
        Some("fbs") => Level::FBS,
        Some("fcs") => Level::FCS,
        Some("hs") => Level::HS,
        _ => Level::NFL,
    };
    let games: usize = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(100);
    let seed: u32 = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(1);
    let real: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/red_zone.json")).expect("real numbers");
    println!("{games} games at the {} (real numbers are the NFL's), yards past the line", level.name());
    let seconds: String = STEPS.iter().map(|&k| format!("{:>14.1}", k as f64 / 10.0)).collect();
    for (what, key, snaps, at, least) in [
        ("safeties on runs", "safeties", Snaps::Runs, Position::S, 5.0),
        ("corners in zone", "zone_corners", Snaps::Zone, Position::CB, -9.0),
        ("corners in man", "man_corners", Snaps::Man, Position::CB, -9.0),
    ] {
        println!("\n{what}: game / real at each half second after the snap\n{:<7}{:>7}{seconds}", "from", "men");
        for ((name, _, _), r) in FROM.iter().zip(read(level, games, seed, &[at], least, snaps)) {
            let cells: String = (0..STEPS.len())
                .map(|k| {
                    let want = real[key][name]["deep"][k].as_f64().unwrap_or(f64::NAN);
                    format!("{:>14}", format!("{:.1} / {want:.1}", r.depth[k]))
                })
                .collect();
            println!("{name:<7}{:>7}{cells}", r.men);
        }
    }
}
