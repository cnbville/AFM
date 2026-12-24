//! How long each day of a career takes on a real world, and what the world
//! is afterwards: a speed fix is run before and after, and the prints of
//! every store must stay the same (lists and maps in any order, so two runs
//! of one build print the same).
//!
//! A slowdown in your staff's own work (your board, the family calls, your
//! fact sheets) never shows in a world run without a career, so it times a
//! career.
//!
//! Usage: career_days <world file> [days] [college] [engine]
//! Takes the head job at a college (South Carolina unless named) as the
//! world stands, then plays day by day with your staff taking what waits.
//! Games run on the stand-in unless `engine` is given.

use std::path::Path;
use std::time::Instant;

use afm_engine::world::seat::{Job, Start, You};
use afm_engine::world::wlog::fp::field_prints;

fn you() -> You {
    let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u32 = args.get(2).map_or(7, |s| s.parse().expect("days"));
    let college = args.get(3).map_or("South Carolina", String::as_str);
    let t = Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    w.options.engine_from = if args.get(4).is_some_and(|s| s == "engine") { None } else { Some(2100) };
    let j = w.programs.iter().position(|p| p.real_name == college).expect("a college's real name");
    println!("read in {:.0} s, {:?}, {} people", t.elapsed().as_secs_f64(), w.today, w.people.len());
    let t = Instant::now();
    w.start_career_as(&you(), Start::Head(Job::College(j)), 5);
    w.kept_days_ready();
    println!("career at {college} started in {:.1} s", t.elapsed().as_secs_f64());
    let (mut all, mut worst) = (0.0f64, 0.0f64);
    for _ in 0..days {
        let (day, s) = (w.today, Instant::now());
        w.advance_day();
        // The game's inbox readies this list after every Continue.
        w.kept_days_ready();
        let took = s.elapsed().as_secs_f64();
        all += took;
        worst = worst.max(took);
        println!("{day} {:?}: {took:.1} s", day.weekday());
    }
    println!("{days} days in {all:.0} s, slowest {worst:.1} s");
    for (store, _, loose) in field_prints(&w) {
        println!("print {store} {loose:016x}");
    }
}
