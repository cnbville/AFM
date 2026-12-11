//! The 24-team playoff measured (2026-12-10, PR 1028): a small world on the
//! stand-in, played on through the 2027 and 2028 seasons' playoffs, with
//! each finished FBS season's champions, opt-outs, field, games, Army-Navy
//! and the Power 4 schedules against the 10-game standard
//! (`debug::cfp_seasons`). `cfp_check [scale] [history_years] [seed] [last season]`
//! (defaults 0.05, 1, 593, 2028).

use afm_engine::world::{World, WorldOptions};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let history: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(593);
    let last: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2028);
    let t = std::time::Instant::now();
    let mut w =
        World::new(WorldOptions { seed, scale, history_years: history, engine_from: Some(2100), ..Default::default() });
    eprintln!("built in {:.0} s, {:?}", t.elapsed().as_secs_f64(), w.today);
    let mut done = std::collections::HashSet::new();
    for _ in 0..(366 * 4) {
        for (y, text) in afm_engine::debug::cfp_seasons(&w) {
            if done.insert(y) {
                println!("{text}");
                eprintln!("{y} season read at {:?}, {:.0} s", w.today, t.elapsed().as_secs_f64());
            }
        }
        if done.contains(&last) {
            break;
        }
        w.advance_day();
    }
    eprintln!("done in {:.0} s", t.elapsed().as_secs_f64());
}
