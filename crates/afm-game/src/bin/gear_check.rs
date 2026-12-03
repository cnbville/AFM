//! Continue's second gear measured (lane T2 of the seed 402 sanity check):
//! a career on a world file, played on with Next for you (or with plain
//! Continue), every stop printed with what of yours stood there, then the
//! presses a day and the reasons counted.
//!
//! `gear_check <world file> [college|nfl|hs] [days] [gear|plain] [team] [skip days]`
//! (defaults: college, 30 days, gear, the third job listed). Your staff takes
//! every meeting and runs your draft room, as the tools do.

use std::collections::BTreeMap;
use std::time::Instant;

use afm_game::Game;
use serde_json::json;

/// The kind of reason a line of the gear's card gives, for the counts.
fn kind(line: &str) -> String {
    let head = line.split([':', '.']).next().unwrap_or(line).trim();
    if line.starts_with("Mail from ") {
        format!("Mail: {}", line.split_once(": ").map_or("", |x| x.1).split([':', ',']).next().unwrap_or(""))
    } else if line.contains(", due ") && line.contains("If you don't") {
        "Coming due".to_string()
    } else if head.starts_with("Game day") || head.starts_with("Meeting") || head.split(' ').count() > 4 {
        head.split(' ').take(3).collect::<Vec<_>>().join(" ")
    } else {
        head.to_string()
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let world = a.get(1).cloned().expect("a world file");
    let seat = a.get(2).cloned().unwrap_or("college".into());
    let days: i32 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(30);
    let gear = a.get(4).is_none_or(|x| x != "plain");
    let team = a.get(5).cloned();
    let skip: i32 = a.get(6).and_then(|x| x.parse().ok()).unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("afm-gear-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    g.call("open_world", &json!({ "path": world })).expect("open");
    let jobs = g.call("jobs", &json!({ "level": seat })).expect("jobs");
    let job = team
        .and_then(|n| jobs["jobs"].as_array().and_then(|v| v.iter().find(|j| j["name"].as_str() == Some(&n)).cloned()))
        .or_else(|| jobs["jobs"].as_array().and_then(|v| v.get(2).cloned()))
        .expect("a job");
    let bg = match seat.as_str() {
        "hs" => "hs_coach",
        "nfl" => "nfl_assistant",
        _ => "college_assistant",
    };
    g.call(
        "start_career",
        &json!({ "name": "Gear Tester", "age": 44, "background": bg, "job": job["ref"], "seed": 3 }),
    )
    .expect("start");
    if skip > 0 {
        let w = g.world.as_mut().unwrap();
        let until = w.today.add(skip);
        w.jump_to(until);
        afm_game::lane_core::after_days(w);
    }
    println!(
        "{seat} at {}, {} with {}",
        job["name"].as_str().unwrap_or(""),
        g.world.as_ref().unwrap().clock_text(),
        if gear { "Next for you" } else { "Continue" }
    );
    let begin = g.world.as_ref().unwrap().today;
    let (mut presses, mut stops, mut quiet) = (0usize, 0usize, 0usize);
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    let (mut press_ms, mut status_ms, mut next_ms, mut worst) = (0f64, 0f64, 0f64, 0f64);
    loop {
        let t = Instant::now();
        let mut r =
            g.call("continue", &json!({ "until": if gear { "yours" } else { "" }, "staff": true })).expect("continue");
        // The war room: let the staff run it to the end of the night.
        if r["studio"]["screen"] == json!("warroom") {
            for _ in 0..400 {
                let Ok(room) = g.call("draft_live", &json!({})) else { break };
                if !room["live"].as_bool().unwrap_or(false) || room["waiting"] == json!(true) {
                    break;
                }
                let step = if room["rush"].as_bool().unwrap_or(false) {
                    let _ = g.call("draft_rush", &json!({ "confirmed": true }));
                    break;
                } else if room["on_clock"].as_bool().unwrap_or(false) {
                    g.call("draft_auto", &json!({ "confirmed": true }))
                } else {
                    g.call("draft_go", &json!({ "until": "yours" }))
                };
                if step.is_err() {
                    break;
                }
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        press_ms += ms;
        worst = worst.max(ms);
        let t = Instant::now();
        let st = g.call("status", &json!({})).expect("status");
        status_ms += t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        let _ = afm_engine::world::for_you::next(g.world.as_ref().unwrap());
        next_ms += t.elapsed().as_secs_f64() * 1000.0;
        presses += 1;
        let card = r["card"].take();
        let line = if gear {
            let passed = card["gear"]["passed"].as_u64().unwrap_or(0) as usize;
            stops += passed + 1;
            let why: Vec<String> = card["gear"]["why"]
                .as_array()
                .map_or(Vec::new(), |v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect());
            for k in why.iter().map(|x| kind(x)).collect::<std::collections::BTreeSet<_>>() {
                *reasons.entry(k).or_default() += 1;
            }
            format!("+{passed:<3} {}", why.join(" | "))
        } else {
            stops += 1;
            if card["quiet"].is_object() {
                quiet += 1;
                format!("{} Next: {}", card["quiet"]["text"].as_str().unwrap_or(""), card["quiet"]["next"])
            } else {
                "(something of yours)".to_string()
            }
        };
        let w = g.world.as_ref().unwrap();
        println!("{} {:>6.0} ms | {line} || next: {}", w.clock_text(), ms, st["for_you"]);
        if begin.days_to(w.today) >= days {
            break;
        }
    }
    let w = g.world.as_ref().unwrap();
    let d = begin.days_to(w.today).max(1) as f64;
    println!(
        "\n== {seat}: {presses} presses for {stops} stops in {d} days ({:.2} presses a day, {:.2} stops a day)",
        presses as f64 / d,
        stops as f64 / d
    );
    println!(
        "a press {:.0} ms on average (the longest {worst:.0} ms); the status {:.2} ms, its next thing of yours {:.2} ms",
        press_ms / presses as f64,
        status_ms / presses as f64,
        next_ms / presses as f64
    );
    if gear {
        println!("stops by reason (a stop counts once for each kind it names):");
        for (k, n) in &reasons {
            println!("  {n:>4}  {k}");
        }
    } else {
        println!("stops with nothing of yours: {quiet} of {stops}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
