//! High schoolers' other sports (`training/sports.rs`) on a world: the
//! share who play each, by class, football spot and stars, beside how many
//! have a track meet's time, and the two mistakes one decision ends: a boy
//! listed at track with no meet time once a spring has passed, and a boy
//! with a meet time listed without track. Real shares: no count of all
//! football players' other sports was found. The NFHS's boys in 2024-25:
//! 11-player football 1,031,039, outdoor track 644,235, basketball 540,704,
//! baseball 472,598, wrestling 300,214. Texas's FBS signees of 2022-24
//! (Dave Campbell's Texas Football, 607 of them): 66.5% played another
//! varsity sport, 83% of those track. NFL draft picks (Tracking Football,
//! 2015-2021): 86-88% another sport, track 59-67%, basketball 39-48%,
//! baseball 8-10%, wrestling 2-3%.
//! Usage: sports_check <world file> [draw]
//!        sports_check grow [boys] [seed]
//!        sports_check new [scale] [history_years] [seed] [out]
//! (`draw` reads what today's sizes would give the same boys as they are
//! now; `grow` takes a class with no world from 14 to 17, a few seconds, the
//! run the sizes were set on; `new` builds a small world, stand-in games, reports on 1 January
//! and again on 15 June, after the track season, and writes both as
//! `out`-jan.afmworld and `out`-jun.afmworld; defaults 0.03, 3, 829)

use afm_engine::same::Same;
use std::path::Path;

use afm_engine::training::sports::{self, Sport};
use afm_engine::world::times::{At, Event};
use afm_engine::world::{Person, Stage, World, WorldOptions};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let Some(first) = a.first() else {
        eprintln!("sports_check <world file> [draw] | grow [boys] [seed] | new [scale] [history_years] [seed] [out]");
        return;
    };
    if first == "grow" {
        grow(a.get(1).and_then(|x| x.parse().ok()).unwrap_or(20_000), a.get(2).map_or("sports", |x| x));
        return;
    }
    let mut w = if first == "new" {
        let num = |k: usize, d: f64| a.get(k).and_then(|s| s.parse::<f64>().ok()).unwrap_or(d);
        let mut w = World::new(WorldOptions {
            seed: num(3, 829.0) as u32,
            scale: num(1, 0.03),
            history_years: num(2, 3.0) as u32,
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        });
        let keep = |w: &World, day: &str| {
            if let Some(out) = a.get(4) {
                let path = format!("{out}-{day}.afmworld");
                afm_engine::save::write_world(w, Path::new(&path), "sports_check", "sports_check", None)
                    .expect("write the world file");
            }
        };
        keep(&w, "jan");
        report(&w);
        for _ in 0..165 {
            w.advance_day();
        }
        keep(&w, "jun");
        w
    } else {
        afm_engine::save::open_world(Path::new(first)).expect("read the world file")
    };
    if a.get(1).is_some_and(|x| x == "draw") {
        let seed = w.options.seed;
        for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
            p.sports = sports::draw(&p.player, seed);
        }
    }
    report(&w);
}

/// A class with no world grown through high school: each boy's sports at 14,
/// then his look at a free season each summer.
fn grow(boys: usize, seed: &str) {
    use afm_engine::career::{CohortOptions, watch_cohort};
    use afm_engine::{Level, Position};
    let mut kept = vec![sports::Sports::default(); boys];
    // His last high school autumn: spot, overall and sports.
    let mut last: Vec<(Position, f64, usize)> = Vec::new();
    let mut by_year = vec![Vec::new(); 4];
    watch_cohort(CohortOptions::new(boys, seed), &mut |l| {
        if l.level == Level::HS {
            let (p, id) = (l.player, l.player.id as usize);
            kept[id] = sports::look_again(kept[id], p, 829);
            by_year[l.seasons.min(3) as usize].push(kept[id]);
            if l.seasons == 3 {
                last.push((p.position, p.overall(), id));
            }
        }
    });
    println!(
        "{:<14}{:>7} | {:>5} {:>5} | {:>5} {:>5} {:>5} {:>5} {:>5}",
        "% of them", "boys", "any", "two", "bball", "wrstl", "sprnt", "throw", "bsbll"
    );
    let line = |name: &str, v: Vec<sports::Sports>| {
        let share = |f: &dyn Fn(&sports::Sports) -> bool| {
            100.0 * v.iter().filter(|s| f(s)).count() as f64 / v.len().max(1) as f64
        };
        let plays = |x: Sport| share(&|s| s.plays(x));
        println!(
            "{name:<14}{:>7} | {:>5.1} {:>5.1} | {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1}",
            v.len(),
            share(&|s| s.all().count() > 0),
            share(&|s| s.all().count() > 1),
            plays(Sport::Basketball),
            plays(Sport::Wrestling),
            plays(Sport::Track),
            plays(Sport::Throws),
            plays(Sport::Baseball),
        );
    };
    for (k, v) in by_year.iter().enumerate() {
        line(&format!("season {}", k + 1), v.clone());
    }
    for pos in Position::ALL {
        line(pos.name(), last.iter().filter(|x| x.0 == pos).map(|x| kept[x.2]).collect());
    }
    // The best of the class: about the share with three stars or more, and
    // the backs and receivers among them.
    last.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.2.cmp(&b.2)));
    let top = &last[..boys / 100];
    line("best 1%", top.iter().map(|x| kept[x.2]).collect());
    let skill = |p: Position| matches!(p, Position::WR | Position::CB | Position::RB | Position::S);
    line("  their backs", top.iter().filter(|x| skill(x.0)).map(|x| kept[x.2]).collect());
}

fn report(w: &World) {
    println!("\nSeed {}, {}, scale {}", w.options.seed, afm_engine::calendar::date_text(w.today), w.options.scale);
    let y = w.today.year();
    // The last spring whose meets are over.
    let last = if w.today > sports_over(y) { y } else { y - 1 };
    let ran = |p: &Person, in_year: Option<i32>| {
        w.times.of(p.player.id).iter().any(|t| {
            matches!(t.at, At::Meet | At::StateMeet)
                && t.event == Event::M100
                && in_year.is_none_or(|y| t.date.year() == y)
        })
    };
    println!(
        "{:<12}{:>7} | {:>5} {:>5} | {:>5} {:>5} {:>5} {:>5} {:>5} | {:>6} {:>6} | {:>7} {:>7}",
        "% of them",
        "boys",
        "any",
        "two",
        "bball",
        "wrstl",
        "sprnt",
        "throw",
        "bsbll",
        "timed",
        "last",
        "no time",
        "unlistd"
    );
    let line = |name: &str, keep: &dyn Fn(&Person) -> bool| {
        let v: Vec<&Person> = w.people.iter().filter(|p| p.stage == Stage::HighSchool && keep(p)).collect();
        let share =
            |f: &dyn Fn(&Person) -> bool| 100.0 * v.iter().filter(|p| f(p)).count() as f64 / v.len().max(1) as f64;
        let plays = |s: Sport| share(&|p| p.sports.plays(s));
        println!(
            "{name:<12}{:>7} | {:>5.1} {:>5.1} | {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} | {:>6.1} {:>6.1} | {:>7.2} {:>7.2}",
            v.len(),
            share(&|p| p.sports.all().count() > 0),
            share(&|p| p.sports.all().count() > 1),
            plays(Sport::Basketball),
            plays(Sport::Wrestling),
            plays(Sport::Track),
            plays(Sport::Throws),
            plays(Sport::Baseball),
            share(&|p| ran(p, None)),
            share(&|p| ran(p, Some(last))),
            share(&|p| p.sports.plays(Sport::Track) && last >= p.class_of - 3 && !ran(p, None)),
            share(&|p| !p.sports.plays(Sport::Track) && ran(p, None)),
        );
    };
    line("all", &|_| true);
    let first = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).min().unwrap_or(y);
    for c in first..first + 4 {
        line(&format!("class {c}"), &|p| p.class_of == c);
    }
    for pos in afm_engine::Position::ALL {
        line(pos.name(), &|p| p.player.position == pos);
    }
    for (name, lo, hi) in [("no stars", 0, 0), ("1-2 stars", 1, 2), ("3 stars", 3, 3), ("4-5 stars", 4, 5)] {
        line(name, &|p| (lo..=hi).contains(&p.stars) && p.class_of <= first + 1);
    }
    let mut stars = [0usize; 6];
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool && p.class_of == first) {
        stars[p.stars.min(5) as usize] += 1;
    }
    println!("class of {first} by stars, 0 to 5: {stars:?}");
}

fn sports_over(y: i32) -> afm_engine::calendar::Date {
    afm_engine::world::times::track_dates(y).2
}
