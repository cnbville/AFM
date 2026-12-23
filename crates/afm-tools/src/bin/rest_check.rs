//! Rested starters and beaten clubs' young quarterbacks against real
//! (`world::rest`, `data/real-world/rest_starters.json`): made-up NFL
//! seasons on a world file's own clubs, the last nine weeks' mornings run
//! as the game runs them and the last week's games played twice on the
//! engine, with the men held back and with everyone playing.
//! Usage: rest_check <world file> [seasons 40] [seed 743] [now]
//! `now` reads the world as it stands, without playing on to the season.
//! (`AFM_REST_WORLD=file` keeps the world as it stands once the season has
//! begun, so the next run starts there)

use afm_engine::debug::{RestRow, rest_run};
use afm_engine::positions::Position;
use std::time::Instant;

fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let v: Vec<f64> = v.collect();
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let runs: u32 = a.get(2).map_or(40, |x| x.parse().expect("seasons"));
    let seed: u32 = a.get(3).map_or(743, |x| x.parse().expect("seed"));
    let real: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/rest_starters.json")).unwrap();
    let t = Instant::now();
    let mut w = afm_engine::save::read_world(std::path::Path::new(&a[1])).expect("read the world");
    // On to the season's second week, on the stand-in.
    let engine = w.options.engine_from;
    w.options.engine_from = Some(2100);
    let play_on = a.get(4).map(String::as_str) != Some("now");
    while play_on && w.today < w.dates.nfl_kickoff.add(5) {
        w.advance_day();
    }
    w.options.engine_from = engine;
    // Kept for the next run: a world file from July takes minutes to play on.
    if let Ok(out) = std::env::var("AFM_REST_WORLD") {
        afm_engine::save::write_world(&w, std::path::Path::new(&out), "rest_check", "rest_check", None)
            .expect("write the world");
    }
    println!("{:?} at {:?}, {:.0} s", a[1], w.today, t.elapsed().as_secs_f64());
    let t = Instant::now();
    let (mut rows, mut trials) = (Vec::new(), Vec::new());
    for k in 0..runs {
        let (r, q) = rest_run(&mut w, seed + k);
        rows.extend(r);
        trials.extend(q.into_iter().map(|x| (k, x)));
    }
    println!("{runs} seasons in {:.0} s", t.elapsed().as_secs_f64());
    // A regular short of half his usual snaps, and one who never played.
    let short = |r: &RestRow| mean(r.men.iter().filter(|m| m.2 >= 10).map(|m| f64::from(2 * m.1 < m.2)));
    let of = |r: &RestRow| match &r.race {
        x if x.locked() => 0,
        x if x.settled() => 1,
        x if x.clinched() => 2,
        x if x.done() => 4,
        _ => 3,
    };
    let names = ["locked", "seed_only", "place_open", "alive", "out"];
    println!(
        "\n{:<12}{:>6}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>9}",
        "", "clubs", "short", "real", "none", "real", "most", "real", "QB sat", "real"
    );
    for (k, name) in names.iter().enumerate() {
        let v: Vec<&RestRow> = rows.iter().filter(|r| of(r) == k).collect();
        let s: Vec<f64> = v.iter().map(|r| short(r)).collect();
        let qb = |sat: bool| {
            mean(
                v.iter()
                    .filter_map(|r| r.men.iter().find(|m| m.0 == Position::QB && m.2 >= 10))
                    .map(|m| f64::from(if sat { m.1 == 0 } else { 2 * m.1 < m.2 })),
            )
        };
        let x = |f: &str| real["last_week"][name][f].as_f64().unwrap_or(f64::NAN);
        println!(
            "{name:<12}{:>6}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>9.2}   QB short {:.2} (real {:.2}), margin {:+.1}",
            v.len(),
            mean(s.iter().copied()),
            x("short"),
            mean(s.iter().map(|&x| f64::from(x < 0.15))),
            x("none"),
            mean(s.iter().map(|&x| f64::from(x >= 0.6))),
            x("most"),
            qb(true),
            x("qb_sat"),
            qb(false),
            x("qb_short"),
            mean(v.iter().map(|r| r.margin as f64)),
        );
    }
    println!("\nmargin by the share held back (real: 12.7 points on the line for all of them)");
    for (lo, hi) in [(0.15, 0.45), (0.45, 0.7), (0.7, 1.01)] {
        let v: Vec<&RestRow> = rows.iter().filter(|r| r.share >= lo && r.share < hi).collect();
        println!(
            "{lo:.2}-{hi:.2}: {} clubs, share {:.2}, {:+.1}",
            v.len(),
            mean(v.iter().map(|r| r.share as f64)),
            mean(v.iter().map(|r| r.margin as f64))
        );
    }
    println!("\nout of the race behind a veteran, the young quarterback gets the job, by week and draft round");
    for (name, lo, hi) in [("round_1_2", 1, 2), ("round_3_5", 3, 5), ("later", 6, 8)] {
        let v: Vec<bool> = trials.iter().filter(|x| (lo..=hi).contains(&x.1.2)).map(|x| x.1.3).collect();
        let r = real["young_qb"][name].as_f64().unwrap_or(f64::NAN);
        println!("{name:<12}{:>6} club-weeks {:.3} (real {r:.3})", v.len(), mean(v.iter().map(|&x| f64::from(x))));
    }
    let mut seasons: std::collections::BTreeMap<(u32, usize), bool> = Default::default();
    for (k, x) in &trials {
        *seasons.entry((*k, x.1)).or_default() |= x.3;
    }
    println!(
        "club-seasons: {} of {}, {:.3} (real {:.3})",
        seasons.values().filter(|&&x| x).count(),
        seasons.len(),
        mean(seasons.values().map(|&x| f64::from(x))),
        real["young_qb"]["club_seasons"].as_f64().unwrap_or(f64::NAN)
    );
}
