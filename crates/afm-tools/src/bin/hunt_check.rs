//! The Headhunter in the NFL, measured (`afm_engine::world::ten::headhunter`).
//!
//! `cargo run --release --bin hunt_check -- past <world file>`
//!   from the world's own past: men who started eight games or more and
//!   were at another club the next season, and how many of them were Pro
//!   Bowlers after the move (what First Call's second upgrade counts).
//! `... -- spring <world file> <days>`
//!   a career with an NFL club played on with your staff running it
//!   (stand-in games): the good starters let go, the ones whose deals ran
//!   out, every agreement before it is signed and whether Not Signed Yet
//!   touches it, by how good the man is on the market's scale (90 top-five
//!   money, 80 the top third of the starters).
//!
//! Measures only.

use afm_engine::calendar::{Date, date_text};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::ten::{archetype::Archetype, headhunter};
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let open = |f: &str| {
        let mut w = afm_engine::save::open_world(Path::new(f)).expect("a world file");
        w.options.engine_from = Some(2100);
        afm_engine::debug::hs_stand_in(&mut w);
        w.set_tallies_off(true);
        w
    };
    match (a.first().map(String::as_str), a.get(1)) {
        (Some("past"), Some(f)) => past(&open(f)),
        (Some("spring"), Some(f)) => {
            let w = open(f);
            past(&w);
            spring(w, a.get(2).and_then(|x| x.parse().ok()).expect("days"));
        }
        _ => eprintln!("hunt_check past <world file> | spring <world file> <days>"),
    }
}

fn past(w: &World) {
    let mut by: BTreeMap<i32, [u32; 3]> = BTreeMap::new();
    for p in &w.people {
        let Some(c) = p.pro.as_ref() else { continue };
        for (k, s) in c.seasons.iter().enumerate() {
            let Some(n) = c.seasons.get(k + 1) else { continue };
            if s.starts < 8 || n.team == s.team || n.team.is_none() || s.team.is_none() {
                continue;
            }
            let later = c.seasons[k + 1..].iter().filter(|x| x.team == n.team && (x.pro_bowl || x.all_pro > 0)).count();
            let row = by.entry(s.year).or_default();
            row[0] += 1;
            row[1] += u32::from(later > 0);
            row[2] += u32::from(s.pro_bowl);
        }
    }
    println!("starters (8+ starts) at another club the next season, men still in the world:");
    println!("  year, men, Pro Bowlers with the new club since, Pro Bowlers in the year before");
    for (y, r) in by.iter().filter(|x| *x.0 >= 2014) {
        println!("  {y} {} {} {}", r[0], r[1], r[2]);
    }
}

fn you() -> You {
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 9.0,
        "ability": Archetype::Headhunter.start(), "contacts": 10.0, "path": { "archetype": "Headhunter" },
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
    }))
    .expect("you")
}

#[derive(Clone)]
struct Free {
    day: Date,
    grade: f64,
    expired: bool,
    signed: Option<(Date, usize)>,
}

struct Word {
    team: usize,
    day: Date,
    grade: f64,
    listened: bool,
    over: Option<(Date, bool)>,
}

fn band(g: f64) -> &'static str {
    match g {
        g if g >= 88.0 => "88+  star money",
        g if g >= 80.0 => "80-88 good starter",
        g if g >= 74.0 => "74-80 starter",
        _ => "under 74",
    }
}

fn spring(mut w: World, days: u32) {
    let on: Vec<usize> =
        (0..w.clubs.len()).filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year)).collect();
    w.start_career(&you(), Job::Nfl(on[on.len() / 2]), 7);
    let from = w.today;
    let mut free: BTreeMap<u32, Free> = BTreeMap::new();
    let mut words: BTreeMap<(u32, usize), Word> = BTreeMap::new();
    let t0 = std::time::Instant::now();
    for k in 0..days {
        let d = w.today;
        for (i, p) in w.people.iter().enumerate() {
            let (Stage::Pro, Some(c)) = (p.stage, p.pro.as_ref()) else { continue };
            if c.team.is_none() && !c.on_waivers {
                let started =
                    c.seasons.iter().rev().find(|s| s.games > 0).is_some_and(|s| s.starts >= 8 && s.year >= w.year - 1);
                if started && !free.contains_key(&p.player.id) {
                    let grade = afm_engine::debug::market_read(&w, i).0;
                    free.insert(p.player.id, Free { day: d, grade, expired: c.expired, signed: None });
                }
            } else if let (Some(t), Some(f)) = (c.team, free.get_mut(&p.player.id))
                && f.signed.is_none()
            {
                f.signed = Some((d, t));
            }
        }
        for x in &w.market.pending {
            let id = w.people[x.person].player.id;
            let said = headhunter::words(&w, x.person).iter().any(|s| s.contains("but he listens"));
            let new = !words.contains_key(&(id, x.offer.team));
            let grade = if new { afm_engine::debug::market_read(&w, x.person).0 } else { 0.0 };
            words
                .entry((id, x.offer.team))
                .or_insert(Word { team: x.offer.team, day: d, grade, listened: false, over: None })
                .listened |= said;
        }
        let held: std::collections::BTreeSet<(u32, usize)> =
            w.market.pending.iter().map(|x| (w.people[x.person].player.id, x.offer.team)).collect();
        for (key, x) in words.iter_mut().filter(|x| x.1.over.is_none()) {
            if !held.contains(key) {
                let there = w
                    .people
                    .iter()
                    .find(|p| p.player.id == key.0)
                    .and_then(|p| p.pro.as_ref())
                    .is_some_and(|c| c.team == Some(x.team));
                x.over = Some((d, there));
            }
        }
        if k % 30 == 0 {
            println!(
                "{} ({:.0} s), {} agreements open",
                date_text(d),
                t0.elapsed().as_secs_f64(),
                w.market.pending.len()
            );
        }
        let next = w.today.add(1);
        w.jump_to(next);
    }
    println!("\n{} to {}: starters (8+ starts) who came free", date_text(from), date_text(w.today));
    for (name, expired) in [("let go", false), ("deal ran out", true)] {
        let mut by: BTreeMap<&str, Vec<&Free>> = BTreeMap::new();
        for f in free.values().filter(|f| f.expired == expired) {
            by.entry(band(f.grade)).or_default().push(f);
        }
        for (b, v) in by.iter().rev() {
            let mut wait: Vec<i32> = v.iter().filter_map(|f| f.signed.map(|s| f.day.days_to(s.0))).collect();
            wait.sort();
            let mid = wait.get(wait.len() / 2).copied().unwrap_or(-1);
            println!("  {name}, {b}: {} men, {} signed, {mid} days to a club", v.len(), wait.len());
        }
        let mut month: BTreeMap<String, usize> = BTreeMap::new();
        for f in free.values().filter(|f| f.expired == expired && f.grade >= 74.0) {
            let t = date_text(f.day);
            *month.entry(t).or_default() += 1;
        }
        println!("    days they came free (74+): {month:?}");
    }
    println!("\nagreements before the signature");
    let mut by: BTreeMap<&str, Vec<&Word>> = BTreeMap::new();
    for x in words.values() {
        by.entry(band(x.grade)).or_default().push(x);
    }
    for (b, v) in by.iter().rev() {
        let mut open: Vec<i32> = v.iter().filter_map(|x| x.over.map(|o| x.day.days_to(o.0))).collect();
        open.sort();
        let mid = open.get(open.len() / 2).copied().unwrap_or(-1);
        let listened = v.iter().filter(|x| x.listened).count();
        let kept = v.iter().filter(|x| x.over.is_some_and(|o| o.1)).count();
        println!(
            "  {b}: {} agreed, {mid} days open, {listened} ever listened to you on day one's ability, {kept} signed there",
            v.len()
        );
    }
    if let Some(h) = w.your_path().map(|p| &p.hunter) {
        println!("\nyour staff: First Call brought {}, Not Signed Yet won {}", h.came.len(), h.won.len());
    }
}
