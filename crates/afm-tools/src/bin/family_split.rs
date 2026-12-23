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
//! Usage: family_split [scale] [history_years] [seed]
//! (defaults 0.05, 4, 811; stand-in games, about 15 minutes on 4 cores).

use afm_engine::debug::{self, FamilyRead};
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
        (a, (v.iter().map(|x| (f(x) - a).powi(2)).sum::<f64>() / n).sqrt())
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(811);
    let off = std::env::var("AFM_FAMILY_WISHES").is_ok_and(|v| v == "off");
    let t = std::time::Instant::now();
    debug::keep_family_reads(true);
    let w =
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

    let open: Vec<usize> = hs.iter().copied().filter(|&i| w.people[i].class_of == w.year).collect();
    let mut by: std::collections::BTreeMap<String, usize> = Default::default();
    let (mut n, mut apart, mut shown) = (0, 0, 0);
    let mut lines = Vec::new();
    for &i in &open {
        if afm_engine::world::front_office::college::race_at(&w, i).len() < 2 || w.people[i].cal.signed.is_some() {
            continue;
        }
        n += 1;
        let Some(s) = family_say::split(&w, i) else { continue };
        apart += 1;
        *by.entry(format!("{:?}", s.why)).or_default() += 1;
        if shown < 8 {
            shown += 1;
            let first = w.people[i].name.split(' ').next().unwrap_or("").to_string();
            lines.push(format!(
                "  {:?}: {}\n    {}",
                w.people[i].family().decider,
                s.his_words(&w, i),
                s.their_words(&w, i, &first)
            ));
        }
    }
    println!(
        "\nThis class today, two offers or more: {n}, he and his family split {apart} ({:.1}%), by {by:?}",
        pct(apart, n)
    );
    for l in lines {
        println!("{l}");
    }
}
