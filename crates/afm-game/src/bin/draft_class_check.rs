//! Draft data measured on a world (the Data section's whole draft class,
//! `lane_data/draft_class.rs`): an NFL career started on a world file and
//! played on with your staff running things, and on the way, in December,
//! on the declaration deadline's morning and after its 3 PM step, on the
//! withdrawal days, the playoff players' own deadline, during your live
//! draft and after it, the class and what the screen asks of it: how many
//! men, declared, kickers and punters, the deepest public rank shown, each
//! call's time and reply size, and the game's memory.
//!
//! `draft_class_check <world file> [last day, as YYYY-MM-DD]` (default: the
//! first of June after the next draft). The world's data folder
//! (`name.afmdata`) beside it gives the charted numbers.

use std::time::Instant;

use afm_engine::calendar::Date;
use afm_engine::world::Stage;
use afm_engine::world::scouting::{board, public};
use afm_game::Game;
use serde_json::{Value, json};

fn mem() -> String {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let get = |k: &str| {
        s.lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<f64>().ok())
    };
    format!("rss {:.2} GB, peak {:.2} GB", get("VmRSS:").unwrap_or(0.0) / 1e6, get("VmHWM:").unwrap_or(0.0) / 1e6)
}

fn timed(g: &mut Game, cmd: &str, args: Value) -> (Value, f64, usize) {
    let t = Instant::now();
    let r = g.call(cmd, &args).unwrap_or_else(|e| json!({ "err": e }));
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let size = serde_json::to_string(&r).map_or(0, |s| s.len());
    (r, ms, size)
}

const FEATURED: [&str; 9] = ["Yac", "Rec", "DeepCmp", "Defended", "Pressure", "Yaco", "NDeepCmp", "CatchRate", "CmpA"];

fn probe(g: &mut Game, label: &str) {
    let w = g.world.as_ref().expect("world");
    let (today, played) = (w.today, w.played);
    let t = Instant::now();
    let class = public::class(w);
    let class_ms = t.elapsed().as_secs_f64() * 1e3;
    let declared = class.iter().filter(|&&i| w.people[i].stage == Stage::Declared).count();
    let pos = |p: &str| class.iter().filter(|&&i| w.people[i].player.position.name() == p).count();
    let ranks = board::published_ranks(w);
    let deepest = ranks.values().max().map_or(0, |r| r + 1);
    let unpublished = board::public_ranks(w).len();
    println!(
        "\n== {label}: {} {} (day minute {played}), draft {}{}",
        today.0,
        afm_engine::calendar::date_words(today),
        public::draft_year(w),
        if w.scouting.live.is_some() { ", war room open" } else { "" }
    );
    println!(
        "class {} ({declared} declared), K {}, P {}, LS {}; engine class read {class_ms:.0} ms; public ranks {unpublished}, shown to #{deepest}",
        class.len(),
        pos("K"),
        pos("P"),
        pos("LS")
    );
    let base = json!({ "status": "", "pos": "", "division": "", "conf": "", "q": "" });
    let with = |extra: Value| {
        let mut a = base.clone();
        for (k, v) in extra.as_object().expect("args") {
            a[k] = v.clone();
        }
        a
    };
    let (r, ms, size) =
        timed(g, "draft_class", with(json!({ "catalog": true, "boards": FEATURED, "qualified": true })));
    if r.get("err").is_some() {
        println!("draft_class failed: {r}");
        return;
    }
    println!(
        "leaders, first call: {ms:.0} ms, {:.1} KB; count {} declared {} with lines {} season {} seasons {:?}",
        size as f64 / 1e3,
        r["count"],
        r["declared"],
        r["with_stats"],
        r["season"],
        r["seasons"]
    );
    let (_, ms, size) = timed(g, "draft_class", with(json!({ "boards": FEATURED, "qualified": true })));
    println!("leaders again: {ms:.0} ms, {:.1} KB", size as f64 / 1e3);
    let (r2, ms, _) =
        timed(g, "draft_class", with(json!({ "division": "FBS", "boards": FEATURED, "qualified": true })));
    for b in r2["boards"].as_array().into_iter().flatten().take(3) {
        let top: Vec<String> = b["top"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| {
                format!(
                    "{} {} ({}) {}",
                    t["p"]["name"].as_str().unwrap_or(""),
                    t["p"]["pos"].as_str().unwrap_or(""),
                    t["p"]["school"].as_str().unwrap_or(""),
                    t["v"]
                )
            })
            .collect();
        println!("  FBS {} ({} qualify): {}", b["key"], b["n"], top.join("; "));
    }
    println!("FBS leaders: {ms:.0} ms");
    let cols = json!(["Yac", "Targets", "Rec", "RecYds", "Yprr", "CatchRate"]);
    let (r, ms, size) = timed(g, "draft_class", with(json!({ "sort": "Yac", "dir": -1, "cols": cols, "page": 0 })));
    println!(
        "finder, whole class by YAC: {ms:.0} ms, {:.1} KB, {} rows of {}",
        size as f64 / 1e3,
        r["rows"].as_array().map_or(0, |v| v.len()),
        r["total"]
    );
    let rules = json!([{ "k": "NDeepAtt", "op": ">=", "v": 20 }, { "k": "DeepCmp", "op": ">=", "v": 40 }]);
    let (r, ms, _) = timed(
        g,
        "draft_class",
        with(json!({ "rules": rules, "sort": "DeepCmp", "cols": ["DeepCmp", "NDeepAtt"], "page": 0 })),
    );
    println!("finder, deep passers: {ms:.0} ms, {} match", r["total"]);
    let (r, ms, _) =
        timed(g, "draft_class", with(json!({ "pos": "K", "sort": "FgPct", "cols": ["FgPct", "FgAtt"], "page": 0 })));
    let ks: Vec<String> = r["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .take(3)
        .map(|t| {
            format!(
                "{} {} {}",
                t["p"]["name"].as_str().unwrap_or(""),
                t["p"]["school"].as_str().unwrap_or(""),
                t["vals"]
            )
        })
        .collect();
    println!("finder, kickers: {ms:.0} ms, {} kickers: {}", r["total"], ks.join("; "));
    let (r, ms, _) =
        timed(g, "draft_class", with(json!({ "q": "smith", "sort": "Games", "cols": ["Games"], "page": 3 })));
    println!("finder, name search page 4: {ms:.0} ms, {} match, page {}", r["total"], r["page"]);
    let (r, ms, _) = timed(g, "draft_class", with(json!({ "sort": "Yac", "cols": cols, "csv": true })));
    println!("csv of the whole class: {ms:.0} ms, {:.1} MB", r["csv"].as_str().map_or(0, |s| s.len()) as f64 / 1e6);
    let mine = g.world.as_ref().map(|w| w.today);
    let (_, ms, _) = timed(
        g,
        "prospect_card",
        json!({ "id": g.world.as_ref().and_then(|w| class.first().map(|&i| w.people[i].player.id)) }),
    );
    println!("a class member's prospect card: {ms:.0} ms ({mine:?})");
    println!("{}", mem());
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let world = a.get(1).cloned().expect("a world file");
    let dir = std::env::temp_dir().join(format!("afm-draft-class-{}", std::process::id()));
    let mut g = Game::new(dir);
    let t = Instant::now();
    g.call("open_world", &json!({ "path": world })).expect("open");
    println!("opened in {:.0} s, {}", t.elapsed().as_secs_f64(), mem());
    let jobs = g.call("jobs", &json!({ "level": "nfl" })).expect("jobs");
    let job = jobs["jobs"].as_array().and_then(|v| v.first().cloned()).expect("an NFL job");
    g.call(
        "start_career",
        &json!({ "name": "Class Tester", "age": 48, "background": "nfl_assistant", "job": job["ref"], "seed": 7 }),
    )
    .expect("start");
    let (today, year, y) = {
        let w = g.world.as_ref().expect("world");
        (w.today, w.year, w.dates.clone())
    };
    println!("NFL career at {}, {}", job["name"].as_str().unwrap_or(""), afm_engine::calendar::date_words(today));
    let next = afm_engine::calendar::YearDates::new(year + 1);
    let last = a.get(2).and_then(|s| iso(s)).unwrap_or(Date::ymd(year + 1, 6, 15));
    probe(&mut g, "the first morning");
    // The days to look in on, each with its minute (0: the morning).
    let mut stops: Vec<(Date, u16, String)> = vec![
        (today.add(1), 0, "the next morning (lines kept unless a game came)".into()),
        (today.add(2), 0, "the morning after".into()),
        (Date::ymd(year, 12, 2), 0, "December".into()),
        (y.declare_deadline, 0, "deadline day, morning".into()),
        (y.declare_deadline.add(1), 0, "the morning after the deadline".into()),
        (y.declare_withdraw.add(1), 0, "after the withdrawal day".into()),
        (y.title_game.add(4), 0, "the playoff players' deadline, morning".into()),
        (y.title_game.add(8), 0, "after their withdrawal day".into()),
        (next.draft[0].date, 0, "draft day".into()),
        (next.draft[2].date.add(2), 0, "after the draft".into()),
        (next.draft[2].date.add(40), 0, "the class after".into()),
    ];
    stops.retain(|s| s.0 <= last);
    stops.sort_by_key(|s| s.0);
    let mut live_seen = 0;
    let t = Instant::now();
    for _ in 0..200_000 {
        let (now, live, before) = {
            let w = g.world.as_ref().expect("world");
            (w.today, w.scouting.live.is_some(), (w.today, w.played))
        };
        if now > last {
            break;
        }
        if let Some(k) = stops.iter().position(|s| now >= s.0) {
            let (_, _, label) = stops.remove(k);
            println!("(played {:.0} min)", t.elapsed().as_secs_f64() / 60.0);
            probe(&mut g, &label);
            continue;
        }
        if live {
            // Your war room: look in when the first night opens, let your
            // staff pick (the way `memory_season` drives it), look again
            // when the night's picks are in and at the rush.
            let room = g.call("draft_live", &json!({})).unwrap_or(Value::Null);
            let waiting = room["waiting"] == json!(true);
            if room["rush"].as_bool() == Some(true) {
                if live_seen < 3 {
                    live_seen = 3;
                    probe(&mut g, "war room, the last pick in");
                }
                let _ = g.call("draft_rush", &json!({ "confirmed": true }));
                continue;
            }
            if !waiting {
                if live_seen == 0 {
                    live_seen = 1;
                    probe(&mut g, "war room, the first night open");
                }
                let cmd = if room["on_clock"].as_bool() == Some(true) { "draft_auto" } else { "draft_go" };
                if g.call(cmd, &json!({ "until": "yours", "confirmed": true })).is_ok() {
                    continue;
                }
            } else if live_seen == 1 {
                live_seen = 2;
                probe(&mut g, "war room, the first night's picks in");
            }
        }
        let r = g.call("continue", &json!({ "until": "", "staff": true }));
        let w = g.world.as_ref().expect("world");
        if (w.today, w.played) == before {
            // A stop the staff can't take: the day goes on by hand.
            if g.call("day", &json!({})).is_err() {
                let _ = g.call("finish_day", &json!({}));
            }
            let w = g.world.as_ref().expect("world");
            if (w.today, w.played) == before && w.scouting.live.is_none() {
                println!("stuck on {} ({r:?})", afm_engine::calendar::date_words(w.today));
                break;
            }
        }
    }
    println!("\ndone in {:.0} min, {}", t.elapsed().as_secs_f64() / 60.0, mem());
}

fn iso(s: &str) -> Option<Date> {
    let mut f = s.split('-').map(|x| x.parse::<i64>().ok());
    Some(Date::ymd(f.next()?? as i32, f.next()?? as u32, f.next()?? as u32))
}
