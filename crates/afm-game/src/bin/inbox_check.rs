//! The inbox's volume (sanity check T6): a career at one seat played on
//! a week at a time on holiday with the staff running things, as the
//! sanity check played it, and every letter filed counted by the desk it
//! came from and its kind. Each week prints how many came, the unread
//! count, the count that needs you and the busiest kinds; the end prints
//! the whole run by kind (with the rows its lists hold), the median and
//! busiest weeks.
//!
//! Usage: inbox_check [world file | "build"] [days] [seat]
//! With "build" a small world is made first (seed 457, 2 years, scale
//! 0.05). The seat is `college` (the default), `hs` or `nfl`; the job is
//! the third on the list, or `AFM_SEAT_TEAM=name`.

use std::collections::{BTreeMap, HashSet};

use afm_game::Game;
use serde_json::{Value, json};

/// A letter's kind: who sent it and its subject with the numbers and
/// names after a colon taken out.
fn kind(m: &afm_engine::world::desk::Mail) -> String {
    let desk = if m.org_line.is_empty() { m.role.as_str() } else { m.org_line.as_str() };
    let mut s: String = m.subject.split(':').next().unwrap_or("").chars().filter(|c| !c.is_ascii_digit()).collect();
    // "New coach at X", "X moves on": the person or place is not the kind.
    for cut in [" at ", " moves on", " from ", " for "] {
        if let Some(k) = s.find(cut) {
            s.truncate(k + cut.len());
        }
    }
    if s.ends_with(" moves on") {
        s = "... moves on".into();
    }
    // A family's or a person's call: who calls is not the kind.
    if s.ends_with(" calls") {
        s = "... calls".into();
    }
    // One recruit's days, one player's future, one slipping place: he (or
    // it) is not the kind.
    for of in ["before every staff sees", "wants to talk about his future", "plan to leave", "slipping"] {
        if m.subject.contains(of) {
            s = format!("... {of}");
        }
    }
    if m.subject.contains(" find") {
        s.push_str(" (find)");
    }
    if m.subject.contains("(digest)") || m.count > 1 {
        s.push_str(" [rows]");
    }
    format!("{} | {}", desk.trim(), s.trim())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let world = args.get(1).cloned().unwrap_or_else(|| "build".into());
    let days: i32 = args.get(2).and_then(|x| x.parse().ok()).unwrap_or(210);
    let seat = args.get(3).cloned().unwrap_or_else(|| "college".into());
    let dir = std::env::temp_dir().join(format!("afm-inbox-{}", std::process::id()));
    let mut g = Game::new(dir);
    if world == "build" {
        g.call("build_world", &json!({ "seed": 457, "history_years": 2, "scale": 0.05 })).expect("build");
    } else {
        g.call("open_world", &json!({ "path": world })).expect("open");
    }
    let jobs = g.call("jobs", &json!({ "level": seat })).expect("jobs");
    let named = std::env::var("AFM_SEAT_TEAM").ok().and_then(|n| {
        jobs["jobs"].as_array().and_then(|a| a.iter().find(|j| j["name"].as_str() == Some(n.as_str())).cloned())
    });
    let job = named
        .or_else(|| jobs["jobs"].as_array().and_then(|a| a.get(a.len().min(3).saturating_sub(1))).cloned())
        .expect("a job");
    let bg = match seat.as_str() {
        "hs" => "hs_coach",
        "nfl" => "nfl_assistant",
        _ => "college_assistant",
    };
    g.call(
        "start_career",
        &json!({ "name": "Inbox Tester", "age": 44, "background": bg, "job": job["ref"], "seed": 3 }),
    )
    .expect("start");
    println!("{} at {}", seat, job["name"].as_str().unwrap_or("?"));
    let begin = g.world.as_ref().unwrap().today;
    let mut seen: HashSet<u64> = HashSet::new();
    let mut total: BTreeMap<String, u32> = BTreeMap::new();
    // What each kind's letters hold in rows (`Mail::count`): one letter a
    // row is what they would be without their lists.
    let mut held: BTreeMap<String, u32> = BTreeMap::new();
    let mut weeks: Vec<u32> = Vec::new();
    let mut tries = 0;
    while g.world.as_ref().map(|w| begin.days_to(w.today)).unwrap_or(days) < days && tries < days * 3 {
        tries += 1;
        let w0 = g.world.as_ref().unwrap().today;
        let mut week: BTreeMap<String, u32> = BTreeMap::new();
        // A week, or as far as a decision of yours lets the holiday go.
        while g.world.as_ref().unwrap().today.days_to(w0.add(7)) > 0 {
            let left = g.world.as_ref().unwrap().today.days_to(w0.add(7));
            if g.call("holiday", &json!({ "days": left })).is_err() {
                let _ = g.call("day", &json!({}));
            }
            let w = g.world.as_ref().unwrap();
            for m in w.career.as_ref().unwrap().desk.mails.iter() {
                if seen.insert(m.id) {
                    *week.entry(kind(m)).or_default() += 1;
                    *held.entry(kind(m)).or_default() += m.count.max(1);
                }
            }
        }
        let n: u32 = week.values().sum();
        if n >= 100 {
            let mut all: Vec<(&String, &u32)> = week.iter().collect();
            all.sort_by_key(|x| std::cmp::Reverse(*x.1));
            println!(
                "  busy week, every kind: {}",
                all.iter().map(|(k, v)| format!("{v} {k}")).collect::<Vec<_>>().join("; ")
            );
        }
        weeks.push(n);
        for (k, v) in &week {
            *total.entry(k.clone()).or_default() += v;
        }
        let list: Value = g.call("mail", &json!({})).unwrap_or(json!({}));
        let mut top: Vec<(&String, &u32)> = week.iter().collect();
        top.sort_by_key(|x| std::cmp::Reverse(*x.1));
        println!(
            "week of {}: {n} new, {} kept, {} unread, {} need you; {}",
            afm_engine::calendar::date_text(w0),
            list["total"],
            list["unread"],
            list["need"],
            top.iter().take(4).map(|(k, v)| format!("{v} {k}")).collect::<Vec<_>>().join("; ")
        );
    }
    let mut sorted = weeks.clone();
    sorted.sort();
    println!(
        "\n{} weeks: {} letters, median week {}, busiest {}",
        weeks.len(),
        weeks.iter().sum::<u32>(),
        sorted.get(sorted.len() / 2).copied().unwrap_or(0),
        sorted.last().copied().unwrap_or(0)
    );
    let mut all: Vec<(String, u32)> = total.into_iter().collect();
    all.sort_by_key(|x| std::cmp::Reverse(x.1));
    for (k, v) in all.iter().take(40) {
        let rows = held.get(k).copied().unwrap_or(0);
        println!("{v:6}  {k}{}", if rows > *v { format!(" ({rows} rows)") } else { String::new() });
    }
}
