//! Plays a Jan 1 world on to a camp or the season's start and writes it as a
//! library world, so a career can start there (Cain 2026-12-17: "three
//! saves", to test the game past January).
//! `afm_dated <jan 1 world file> <spring|summer|season|takeover|jan1> <out folder>`
//!
//! spring: the first day of spring practice (first Monday of March);
//! summer: the first day of fall camp (25 days before week 0); season: the
//! Monday of week 1 (the first game week's prep); takeover: the summer
//! start's day (lane SS1, `docs/design/summer-start.md`, question 3),
//! three weeks before fall camp, in mid-July, so the welcome fortnight ends
//! as the players report. A takeover world is a 2025 one (`afm_world` with
//! `AFM_START=2025`, 29 years, stopped on Jan 1 2025), so the 2025 season is
//! the career's first and its first winter is 1 January 2026. jan1: the same
//! 2025 world, from its Jan 1 or its July, played on to 1 January 2026, as
//! the game does for an NFL job in a summer world (`jobs::play_on`): one
//! build gives both starts. Its name is the one a 2026 world built to Jan 1
//! has. The world is opened as the
//! game opens a library world (tallies beside it), played on with the
//! game's own day step (every game on the engine, as a career's world plays
//! them; no games fall before the season), and written as
//! `<name>-<kind>.afmworld` with its card and its tallies beside it.
//! No log is written.

use std::path::PathBuf;
use std::time::Instant;

use afm_engine::calendar::Date;

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let usage = "afm_dated <jan 1 world file> <spring|summer|season|takeover|jan1> <out folder>";
    let src = PathBuf::from(a.get(1).expect(usage));
    let kind = a.get(2).expect(usage).as_str();
    let out = PathBuf::from(a.get(3).expect(usage));
    let t = Instant::now();
    let mut w = afm_game::files::read_world(&src).unwrap_or_else(|e| panic!("{e}"));
    eprintln!("read {} in {:.0} s, today {}", src.display(), t.elapsed().as_secs_f64(), w.today);
    let next = (kind == "jan1").then(|| w.options.clone());
    let target: Date =
        afm_game::dated::day(if next.is_some() { "takeover" } else { kind }, w.today.year()).expect(usage);
    assert!(w.today <= target, "the world already stands past {target}");
    std::fs::create_dir_all(&out).expect("out folder");
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap();
    let stem = match &next {
        Some(o) => {
            let fictional = o.fictional_league;
            afm_game::jobs::built_name(o.start_year + 1, o.seed, o.history_years + 1, fictional, true, o.open_history)
        }
        None => format!("{}-{kind}", stem.split("-jan").next().unwrap()),
    };
    let to = out.join(format!("{stem}.afmworld"));
    // The tallies: linked from the source's, the played days beside them.
    let data_part = out.join(format!("{stem}.{}.part", afm_engine::world::tally::EXT));
    let from = afm_game::tallies::beside(&src);
    if from.is_dir() {
        afm_game::tallies::mirror(&from, &data_part).unwrap_or_else(|e| panic!("tallies: {e}"));
    }
    w.attach_tallies(&data_part).unwrap_or_else(|e| panic!("tallies: {e}"));
    let t = Instant::now();
    // From its own Jan 1 the world first gets into the season it plays.
    assert!(w.play_on_to(target, |_| true));
    if next.is_some() {
        assert!(w.history_left() == 0 && w.year == w.options.start_year, "no built world in its first season");
        let jan1 = afm_game::jobs::one_more_season(&mut w);
        assert!(w.play_on_to(jan1, |_| true));
    }
    eprintln!("played to {} in {:.0} s", w.today, t.elapsed().as_secs_f64());
    w.detach_tallies();
    let to_data = afm_game::tallies::beside(&to);
    if to_data.exists() {
        std::fs::remove_dir_all(&to_data).expect("replace tallies");
    }
    if data_part.is_dir() {
        std::fs::rename(&data_part, &to_data).expect("move tallies");
    }
    let part = to.with_extension("afmworld.part");
    afm_engine::save::write_world(
        &w,
        &part,
        afm_game::world_log::commit(),
        &afm_game::files::now_utc(),
        Some(afm_game::cards::card(&w)),
    )
    .and_then(|_| std::fs::rename(&part, &to))
    .unwrap_or_else(|e| panic!("write: {e}"));
    println!("{} written, today {}", to.display(), w.today);
    drop(w);
    if std::env::var_os("AFM_SMOKE").is_some() {
        smoke(&to, &out, if kind == "jan1" { "nfl" } else { "college" });
    }
}

/// AFM_SMOKE=1: the way a player starts from this file, a career in the
/// game's own calls (open the world, take a job, a pro one for a jan1 world
/// and a college one for the rest, play three days),
/// printing what the first mornings read.
fn smoke(to: &std::path::Path, out: &std::path::Path, level: &str) {
    use serde_json::json;
    let mut g = afm_game::Game::new(out.join("smoke-home"));
    g.call("open_world", &json!({ "path": to })).unwrap_or_else(|e| panic!("open_world: {e}"));
    let job = g.call("jobs", &json!({ "level": level })).unwrap()["jobs"][0]["ref"].clone();
    g.call(
        "start_career",
        &json!({ "name": "Test Coach", "age": 46, "background": format!("{level}_assistant"), "job": job, "seed": 9 }),
    )
    .unwrap_or_else(|e| panic!("start_career: {e}"));
    for _ in 0..3 {
        g.call("day", &json!({})).unwrap_or_else(|e| panic!("day: {e}"));
    }
    let st = g.call("status", &json!({})).unwrap_or_else(|e| panic!("status: {e}"));
    println!("smoke: career started and played three days, status {st}");
}
