//! How often a recruit's family disagrees with him, on a small world
//! (`world/family_say.rs`): builds a world on the stand-in, then prints who
//! decides and how much a family's word counts, what each side wants, the
//! share of signings with two offers or more where he and his family put
//! different schools first (real college-bound seniors: 36% weren't usually
//! or always in step with their parents on whether a school fit, Zinch, 600
//! seniors), the ones a family signed past his own choice, signings in his
//! home state, and the portal by year.
//! Run it twice on one seed, once with `AFM_FAMILY_WISHES=off` (a family's
//! wishes drawn close to its son's, as before 23 December 2026).
//! Usage: family_split [scale] [history_years] [seed] [out.afmworld]
//! (with `out`, plays on to 15 November and writes the world there), or
//! family_split <file.afmworld> (that world's seniors today, seconds)
//! (defaults 0.05, 4, 811; stand-in games, about 15 minutes on 4 cores).

use afm_engine::debug::{self, FamilyRead};
use afm_engine::same::Same;
use afm_engine::world::background::{Decider, Wants};
use afm_engine::world::{Stage, World, WorldOptions, family_say};

fn pct(a: usize, of: usize) -> f64 {
    100.0 * a as f64 / of.max(1) as f64
}

fn row(name: &str, v: &[&FamilyRead]) {
    let n = |f: fn(&FamilyRead) -> bool| v.iter().filter(|r| f(r)).count();
    println!(
        "{name:<22}{:>7}{:>9.1}{:>9.1}{:>10.1}{:>10.1}{:>8.2}",
        v.len(),
        pct(n(|r| r.apart), v.len()),
        pct(n(|r| r.split), v.len()),
        pct(n(|r| r.steered), v.len()),
        pct(n(|r| r.in_state), v.len()),
        v.iter().map(|r| r.word as f64).sum::<f64>() / v.len().max(1) as f64,
    );
}

fn wants(name: &str, v: &[Wants]) {
    let m = |f: fn(&Wants) -> f64| {
        let n = v.len().max(1) as f64;
        let a = v.iter().map(f).sum::<f64>() / n;
        (a, (v.iter().map(|x| (f(x) - a).same_powi(2)).sum::<f64>() / n).sqrt())
    };
    print!("{name:<22}");
    for (a, sd) in [
        m(|x| x.money),
        m(|x| x.close_to_home),
        m(|x| x.playing_time),
        m(|x| x.academics),
        m(|x| x.development),
        m(|x| x.prestige),
    ] {
        print!("  {a:.3} ±{sd:.3}");
    }
    println!();
}

/// The seniors with offers in a world file, on the offers they hold.
fn today(w: &World) {
    println!("\nThe class of {} on {:?}, two offers or more, %", w.year + 1, w.today);
    println!("{:<16}{:>7}{:>9}{:>9}{:>9}", "", "n", "apart", "split", "offers");
    let v: Vec<(Decider, (usize, bool, bool))> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of == w.year + 1)
        .filter_map(|i| family_say::apart(w, i).map(|x| (w.people[i].family().decider, x)))
        .collect();
    for (name, d) in [
        ("all", None),
        ("he decides", Some(Decider::Himself)),
        ("a parent", Some(Decider::Parent)),
        ("a grandparent", Some(Decider::Grandparent)),
        ("a handler", Some(Decider::Handler)),
    ] {
        let v: Vec<_> = v.iter().filter(|x| d.is_none_or(|d| d == x.0)).map(|x| x.1).collect();
        println!(
            "{name:<16}{:>7}{:>9.1}{:>9.1}{:>9.1}",
            v.len(),
            pct(v.iter().filter(|x| x.1).count(), v.len()),
            pct(v.iter().filter(|x| x.2).count(), v.len()),
            v.iter().map(|x| x.0).sum::<usize>() as f64 / v.len().max(1) as f64
        );
    }
    // The ones who still have to decide, as their cards would say it.
    let mut by: std::collections::BTreeMap<String, usize> = Default::default();
    let mut lines = Vec::new();
    for i in 0..w.people.len() {
        let Some(s) = family_say::split(w, i) else { continue };
        *by.entry(format!("{:?}", s.why)).or_default() += 1;
        if lines.len() < 10 {
            let p = &w.people[i];
            let first = p.name.split(' ').next().unwrap_or("");
            lines.push(format!(
                "  {:?}: {}\n    {}",
                p.family().decider,
                s.his_words(w, i),
                s.their_words(w, i, first)
            ));
        }
    }
    println!("why, every boy they split over today: {by:?}");
    for l in lines {
        println!("{l}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a.ends_with(".afmworld")) {
        let w = afm_engine::save::open_world(std::path::Path::new(&args[1])).expect("a world file");
        today(&w);
        return;
    }
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(811);
    let off = std::env::var("AFM_FAMILY_WISHES").is_ok_and(|v| v == "off");
    let t = std::time::Instant::now();
    debug::keep_family_reads(true);
    let mut w =
        World::new(WorldOptions { seed, scale, history_years: years, engine_from: Some(2100), ..Default::default() });
    println!(
        "world: scale {scale}, {years} years, seed {seed}, a family's own wishes {}, built in {:.0} s",
        if off { "off" } else { "on" },
        t.elapsed().as_secs_f64()
    );

    let reads = debug::family_reads();
    let real: Vec<&FamilyRead> = reads.iter().filter(|r| r.offers >= 2).collect();
    println!("\nSignings with two offers or more, %");
    println!("{:<22}{:>7}{:>9}{:>9}{:>10}{:>10}{:>8}", "", "n", "apart", "split", "his family", "in state", "word");
    row("all", &real);
    for (name, d) in [
        ("he decides", Decider::Himself),
        ("a parent", Decider::Parent),
        ("a grandparent", Decider::Grandparent),
        ("a handler", Decider::Handler),
    ] {
        row(name, &real.iter().copied().filter(|r| r.decider == d).collect::<Vec<_>>());
    }
    let mut ys: Vec<i32> = real.iter().map(|r| r.year).collect();
    ys.sort_unstable();
    ys.dedup();
    for y in ys {
        row(&format!("{y}"), &real.iter().copied().filter(|r| r.year == y).collect::<Vec<_>>());
    }
    println!(
        "in state, every signing: {:.1}% of {}",
        pct(reads.iter().filter(|r| r.in_state).count(), reads.len()),
        reads.len()
    );

    let hs: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    println!("\nWhat each side wants, high schoolers today (money, home, playing time, school, development, name)");
    let of = |f: &dyn Fn(usize) -> Option<Wants>| hs.iter().filter_map(|&i| f(i)).collect::<Vec<_>>();
    wants("he", &of(&|i| Some(w.people[i].family().own_wants)));
    wants("his family", &of(&|i| Some(w.people[i].family().family_wants())));
    wants("the decision", &of(&|i| Some(w.people[i].family().decider_wants)));
    let deciding = |i: usize| w.people[i].family().decider != Decider::Himself;
    wants("decision, theirs", &of(&|i| deciding(i).then(|| w.people[i].family().decider_wants)));
    let past = hs.iter().filter(|&&i| w.people[i].family().past.is_some()).count();
    println!("a parent's old school in it: {:.1}%", pct(past, hs.len()));

    println!("\nThe portal by year (entries, landed, FBS entries)");
    for log in w.log_history.iter().rev().take(years as usize).rev() {
        println!("{}  {:>6}{:>7}{:>7}", log.year, log.portal_entries, log.portal_landed, log.portal_by_division[0]);
    }
    let college: Vec<_> = w.people.iter().filter(|p| p.stage == Stage::College).collect();
    let chosen = college.iter().filter(|p| p.steered).count();
    let left = college.iter().filter(|p| p.cal.portal.is_some_and(|e| e.why == "steered")).count();
    println!("college players at a school chosen for them: {:.1}% of {}", pct(chosen, college.len()), college.len());
    println!("in the portal today to choose for themselves: {left}");
    if let Some(out) = args.get(4) {
        while w.today < afm_engine::calendar::Date::ymd(w.year, 11, 15) {
            w.advance_day();
        }
        today(&w);
        afm_engine::save::write_world(&w, std::path::Path::new(out), "family_split", "", None)
            .expect("write the world");
    }
}
