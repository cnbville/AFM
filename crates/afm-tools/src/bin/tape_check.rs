//! The tape against the engine (developer's loop lane DL11): for every
//! position and every job on the tape, which ratings the match engine read
//! for him on those snaps and which the tape's cue list showed, then every
//! mismatch (`world::scouting::film::cue_check`).
//!
//! `cargo run --release -p afm-tools --features engine-reads --bin tape_check -- [nfl|fbs|hs] [games] [seed]`

use afm_engine::Level;
use afm_engine::world::scouting::film::cue_check;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let level = match args.get(1).map(|s| s.as_str()) {
        Some("fbs") => Level::FBS,
        Some("hs") => Level::HS,
        _ => Level::NFL,
    };
    let games: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(48);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(11);
    let rows = cue_check::table(level, games, seed, true, std::env::var("AFM_PROBE").map_or(true, |v| v != "0"));
    print!("{}", cue_check::text(&rows));
    let misses = cue_check::misses(&rows);
    println!("\n{} mismatches", misses.len());
    for m in misses {
        println!("  {m}");
    }
}
