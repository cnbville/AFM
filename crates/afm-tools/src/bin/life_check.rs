//! Life events at every level measured (people gap 10): a small world with
//! games on the stand-in, played on for some years. Prints a year's deaths,
//! sick parents and homesick spells by level against the rates they aim at
//! (`world/folk/life.rs`), who leaves college to be nearer his family and how
//! far he moves against everyone else, and how far from home recruits sign
//! with and without news from home.
//! Usage: life_check [scale] [history_years] [seed] [seasons]
//! (defaults 0.05, 2, 811, 1; about 20 minutes to build on 4 cores).
//! `life_check cost`: the weekly pass alone over a full-size world's four
//! high school classes and its colleges' worth of players for a year, its
//! time and the memory it adds (a minute or two).

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

use afm_engine::debug::life_rows;
use afm_engine::world::background::HomeNews;
use afm_engine::world::folk::life::Event;
use afm_engine::world::{Stage, World, WorldOptions};

/// A person the last time he was read.
struct Was {
    stage: Stage,
    college: Option<usize>,
    miles: Option<f64>,
    news: HomeNews,
    portal: Option<&'static str>,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).is_some_and(|x| x == "cost") {
        return cost();
    }
    let scale: f64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let years: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let seed: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(811);
    let seasons: i32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(1);
    let t = Instant::now();
    let opts = WorldOptions {
        seed,
        scale,
        history_years: years,
        engine_from: Some(2100),
        hs_engine_years: Some(0),
        ..Default::default()
    };
    let mut w = World::new(opts);
    println!("world: scale {scale}, {years} years, seed {seed}, built in {:.0} s", t.elapsed().as_secs_f64());
    let from = w.today;
    let end = w.year + seasons;
    let mut was: HashMap<u32, Was> = HashMap::new();
    // By level: people-weeks, then events by kind.
    let mut week: BTreeMap<String, (f64, [f64; 4])> = BTreeMap::new();
    let mut kept = 0usize;
    let mut moves: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
    let mut signs: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut entries: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut with_news = 0u32;
    let mut pros: BTreeMap<String, u32> = BTreeMap::new();
    while w.year < end {
        let day = w.today;
        w.advance_day();
        let thursday = day.weekday() == afm_engine::calendar::Weekday::Thu;
        if thursday {
            kept = kept.max(w.folk.life.events.len());
            let college: std::collections::HashSet<u32> =
                w.people.iter().filter(|p| p.stage == Stage::Pro).map(|p| p.player.id).collect();
            for e in w.folk.life.events.iter().filter(|e| e.date == day && college.contains(&e.id)) {
                *pros.entry(format!("{:?}", e.event)).or_default() += 1;
            }
        }
        for r in life_rows(&w) {
            if thursday {
                let level = match (r.stage, r.college) {
                    (Stage::College, Some((_, d))) => {
                        let school = day.year() - (day.month() < 8) as i32;
                        format!("{d:?} {}", if r.class_of == school { "first year" } else { "later" })
                    }
                    (Stage::HighSchool, _) if r.miles.is_some() => "HS boarding".into(),
                    (Stage::HighSchool, _) => "HS at home".into(),
                    _ => "Prep".into(),
                };
                let x = week.entry(level).or_default();
                x.0 += 1.0;
                if r.news_on == day {
                    let k = match r.news {
                        HomeNews::Death => 0,
                        HomeNews::ParentIll => 1,
                        HomeNews::Homesick => 2,
                        _ => 3,
                    };
                    x.1[k] += 1.0;
                }
            }
            let college = r.college.map(|c| c.0);
            if let Some(old) = was.get(&r.id) {
                if old.portal.is_none()
                    && let Some(why) = r.portal
                {
                    *entries.entry(why).or_default() += 1;
                    with_news += (!matches!(r.news, HomeNews::None | HomeNews::JobLoss)) as u32;
                }
                if college != old.college
                    && let (Some(now), Some(before)) = (r.miles, old.miles)
                    && old.stage == Stage::College
                {
                    let why = old.portal.or(r.portal).unwrap_or("other");
                    let k = if why == "closer to home" { "left to be closer to home" } else { "every other transfer" };
                    moves.entry(k.into()).or_default().push((before, now));
                }
                if old.stage == Stage::HighSchool
                    && r.stage == Stage::College
                    && let (Some(m), Some((_, d))) = (r.miles, r.college)
                {
                    let k = if old.news == HomeNews::None { "none".to_string() } else { format!("{:?}", old.news) };
                    signs.entry(format!("{d:?}, news: {k}")).or_default().push(m);
                }
            }
            was.insert(r.id, Was { stage: r.stage, college, miles: r.miles, news: r.news, portal: r.portal });
        }
    }
    println!("played {} days in {:.0} s", from.days_to(w.today), t.elapsed().as_secs_f64());
    println!("most dated events kept at once: {kept}");
    println!("\n| level | people | death % a year | sick parent % | homesick % |\n|---|---|---|---|---|");
    let weeks = from.days_to(w.today) as f64 / 7.0;
    for (k, (n, e)) in &week {
        let y = |x: f64| 100.0 * 52.0 * x / n;
        println!("| {k} | {:.0} | {:.1} | {:.1} | {:.1} |", n / weeks, y(e[0]), y(e[1]), y(e[2]));
    }
    println!("\npros' events: {pros:?}");
    let total: u32 = entries.values().sum();
    println!("\nportal entries: {total}, {:.1}% with news from home", 100.0 * with_news as f64 / total.max(1) as f64);
    for (k, n) in &entries {
        println!("- {k}: {n} ({:.1}%)", 100.0 * *n as f64 / total.max(1) as f64);
    }
    println!("\n| transfers | n | median miles before | after | share who moved nearer |\n|---|---|---|---|---|");
    for (k, v) in &moves {
        let nearer = v.iter().filter(|x| x.1 < x.0).count() as f64 / v.len() as f64;
        println!(
            "| {k} | {} | {:.0} | {:.0} | {:.0}% |",
            v.len(),
            median(v.iter().map(|x| x.0)),
            median(v.iter().map(|x| x.1)),
            100.0 * nearer
        );
    }
    println!("\n| signees | n | median miles from home |\n|---|---|---|");
    for (k, v) in &signs {
        println!("| {k} | {} | {:.0} |", v.len(), median(v.iter().copied()));
    }
    let deaths = w.folk.life.events.iter().filter(|e| e.event == Event::Death).count();
    println!("\ndeaths kept today: {deaths}, all in {:.0} s", t.elapsed().as_secs_f64());
}

/// What a year of the weekly pass costs a full-size world.
fn cost() {
    afm_tools::count_heap();
    let mut w = World::empty(WorldOptions { seed: 811, scale: 1.0, history_years: 0, ..Default::default() });
    for age in [14, 15, 16, 17] {
        w.add_class_aged(age);
    }
    let n = w.people.len();
    // One in ten goes to a college, as in a full world.
    let progs = w.programs.len();
    for (k, p) in w.people.iter_mut().enumerate().filter(|x| x.0 % 10 == 0) {
        p.stage = Stage::College;
        p.college = Some(k / 10 % progs);
    }
    let (before, t) = (afm_tools::heap_gb(), Instant::now());
    afm_engine::debug::life_year(&mut w);
    println!(
        "{n} people, a year of weekly passes: {:.2} s, heap {:.3} to {:.3} GB, {} dated events kept, a person {} B",
        t.elapsed().as_secs_f64(),
        before,
        afm_tools::heap_gb(),
        w.folk.life.events.len(),
        std::mem::size_of::<afm_engine::world::Person>()
    );
}

fn median(v: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = v.collect();
    v.sort_by(f64::same_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}
