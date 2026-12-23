//! The high school chain reaction's world check (Ground lane G11a): reads a
//! world file and prints how high school prestige moved over the history
//! (powerhouses gained and lost by state, the real top programs, the
//! biggest climbers and fallers with why), the June transfers and move-ins
//! by class, and where the blue chips played. A world from before the chain
//! prints its transfers and blue chips only, for the comparison.
//! Then the state titles (long-run world gap 5): the most titles one school
//! won in its class, how many schools won 10, 15 and 20 or more, the share
//! the biggest names won, how a school's season carries to the next one, 5
//! and 10 later, and how many of the build's powerhouses are still ones.
//! Usage: chain_check <world file>, or `chain_check new [scale] [history
//! years] [seed] [out file]` to build a world on the stand-in first and
//! keep it (`AFM_HS_NAMES=off` builds it with every name held where the
//! build put it, the world before the drift).

use afm_engine::world::high_school::chain_why;
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let w = if a.first().map(String::as_str) == Some("new") {
        build(&a[1..])
    } else if a.first().map(String::as_str) == Some("resume") {
        build(&a)
    } else {
        let path = a.first().expect("a world file");
        afm_engine::save::read_world(Path::new(path)).expect("read the world")
    };
    titles(&w);
    if std::env::var("AFM_TITLES_ONLY").is_ok() {
        return;
    }
    transfers(&w);
    blue_chips(&w);
    // AFM_STATE=GA: that state's schools by their old players' score.
    if let Ok(code) = std::env::var("AFM_STATE") {
        state_table(&w, &code);
        return;
    }
    if w.high_schools.iter().any(|h| !h.chain.years.is_empty()) {
        ladder(&w);
    } else {
        println!("\nNo chain in this world (built before it).");
    }
}

/// The June moves by class, from each player's notes.
fn transfers(w: &World) {
    println!("High school moves by class (players still on record), per 1,000 in the class:");
    println!("class  players  other moves  move-ins  buried out  all moves  per 1,000");
    let mut by: BTreeMap<i32, [u32; 5]> = BTreeMap::new();
    for p in &w.people {
        if !(2016..=2029).contains(&p.class_of) || matches!(p.stage, Stage::Done) {
            continue;
        }
        let e = by.entry(p.class_of).or_default();
        e[0] += 1;
        for n in &p.notes {
            if n.contains("buried on") {
                e[3] += 1;
                e[4] += 1;
            } else if n.contains("he transferred from") {
                e[1] += 1;
                e[4] += 1;
                if n.contains("moving into its district") {
                    e[2] += 1;
                }
            }
        }
    }
    for (c, e) in &by {
        println!(
            "{c}  {:>8}  {:>10}  {:>8}  {:>10}  {:>9}  {:>9.1}",
            e[0],
            e[1],
            e[2],
            e[3],
            e[4],
            1000.0 * e[4] as f64 / e[0].max(1) as f64
        );
    }
}

/// Where the 4- and 5-stars of the classes 2020-2026 finished high school.
fn blue_chips(w: &World) {
    let (mut all, mut power, mut real) = (0u32, 0u32, 0u32);
    let mut prestige = 0.0;
    for p in w.people.iter().filter(|p| (2020..=2026).contains(&p.class_of) && p.stars >= 4) {
        let h = &w.high_schools[p.hs];
        all += 1;
        power += h.is_powerhouse() as u32;
        real += h.real as u32;
        prestige += h.prestige;
    }
    println!(
        "\nBlue chips, classes 2020-2026: {all}; at today's powerhouses {:.1}%, at the states' real top-five schools {:.1}%, their schools' mean prestige {:.3}.",
        100.0 * power as f64 / all.max(1) as f64,
        100.0 * real as f64 / all.max(1) as f64,
        prestige / all.max(1) as f64
    );
    let powerhouses = w.high_schools.iter().filter(|h| h.is_powerhouse()).count();
    println!("Powerhouses today: {powerhouses} of {} schools.", w.high_schools.len());
}

/// Prestige over the history: the ladder by state, the real top schools,
/// the climbers and fallers.
fn ladder(w: &World) {
    let first = w.high_schools.iter().filter_map(|h| h.chain.years.first().map(|y| y.0)).min().unwrap();
    let last = w.high_schools.iter().filter_map(|h| h.chain.years.last().map(|y| y.0)).max().unwrap();
    println!("\nThe chain, {first}-{last}.");
    let at = |h: &afm_engine::world::high_school::HighSchool, y: i32| {
        h.chain.years.iter().find(|x| x.0 == y).map_or(h.chain.built, |x| x.1 as f64)
    };
    println!("Powerhouses held by a school that didn't start as one, and starters that lost it, every five years:");
    let mut y = first;
    while y <= last {
        let (mut held, mut new, mut lost) = (0, 0, 0);
        for h in &w.high_schools {
            let now = at(h, y) >= 0.75;
            let start = h.chain.built >= 0.75;
            held += now as u32;
            new += (now && !start) as u32;
            lost += (start && !now) as u32;
        }
        println!("  {y}: {held} powerhouses, {new} new, {lost} starters out");
        y += 5;
    }
    // The real top-five schools.
    let real: Vec<_> = w.high_schools.iter().filter(|h| h.real).collect();
    let kept = real.iter().filter(|h| h.is_powerhouse()).count();
    let mean_start = real.iter().map(|h| h.chain.built).sum::<f64>() / real.len().max(1) as f64;
    let mean_now = real.iter().map(|h| h.prestige).sum::<f64>() / real.len().max(1) as f64;
    println!(
        "Real top-five schools: {} ; still powerhouses {kept}; mean prestige {mean_start:.3} at the start, {mean_now:.3} now.",
        real.len()
    );
    // How far schools moved.
    let moved: Vec<f64> = w.high_schools.iter().map(|h| h.prestige - h.chain.built).collect();
    let mean_abs = moved.iter().map(|d| d.abs()).sum::<f64>() / moved.len().max(1) as f64;
    let up10 = moved.iter().filter(|&&d| d >= 0.1).count();
    let down10 = moved.iter().filter(|&&d| d <= -0.1).count();
    println!(
        "Moved since the start: mean {mean_abs:.3}; {up10} schools up 0.10 or more, {down10} down 0.10 or more, of {}.",
        moved.len()
    );
    // By state.
    println!("By state (powerhouses at the start / today / new):");
    let mut line = String::new();
    for (s, st) in w.states.iter().enumerate() {
        let schools: Vec<_> = w.high_schools.iter().filter(|h| h.state == s).collect();
        let start = schools.iter().filter(|h| h.chain.built >= 0.75).count();
        let now = schools.iter().filter(|h| h.is_powerhouse()).count();
        let new = schools.iter().filter(|h| h.is_powerhouse() && h.chain.built < 0.75).count();
        line.push_str(&format!("{} {start}/{now}/{new}  ", st.code));
        if line.len() > 90 {
            println!("  {line}");
            line.clear();
        }
    }
    if !line.is_empty() {
        println!("  {line}");
    }
    // Climbers and fallers.
    let mut order: Vec<usize> = (0..w.high_schools.len()).collect();
    order.sort_by(|&a, &b| moved[b].total_cmp(&moved[a]));
    let show = |h: usize| {
        let s = &w.high_schools[h];
        println!("  {} ({}): {}", w.school_name(h), w.states[s.state].code, chain_why(s, first));
    };
    println!("Biggest climbers:");
    order.iter().take(10).for_each(|&h| show(h));
    println!("Biggest fallers:");
    order.iter().rev().take(10).for_each(|&h| show(h));
    // How production and prestige line up today.
    let n = w.high_schools.len() as f64;
    let (mx, my) = (
        w.high_schools.iter().map(|h| h.chain.made as f64).sum::<f64>() / n,
        w.high_schools.iter().map(|h| h.prestige).sum::<f64>() / n,
    );
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for h in &w.high_schools {
        let (x, y) = (h.chain.made as f64 - mx, h.prestige - my);
        sxy += x * y;
        sxx += x * x;
        syy += y * y;
    }
    println!(
        "Old players' score against prestige today: correlation {:.2}; mean score {mx:.2}; top-decile schools' share of the score {:.0}%.",
        sxy / (sxx * syy).sqrt().max(1e-9),
        {
            let mut v: Vec<f64> = w.high_schools.iter().map(|h| h.chain.made as f64).collect();
            v.sort_by(|a, b| b.total_cmp(a));
            let top: f64 = v.iter().take(v.len() / 10).sum();
            100.0 * top / v.iter().sum::<f64>().max(1e-9)
        }
    );
    let entries: usize = w.high_schools.iter().map(|h| h.chain.years.len()).sum();
    println!("Chain store: {entries} yearly entries ({:.1} MB).", entries as f64 * 8.0 / 1e6);
}

/// One state's schools, best score first: score, counts, prestige now and
/// at the start, enrollment.
fn state_table(w: &World, code: &str) {
    let s = w.states.iter().position(|x| x.code == code).expect("a state");
    let mut score = vec![0.0f64; w.high_schools.len()];
    for p in &w.people {
        if let Some((v, _, _)) = afm_engine::world::high_school::alumni_value(w, p) {
            score[p.hs] += v;
        }
    }
    let schools = w.states[s].schools.clone();
    let moves = afm_engine::world::high_school::state_form(
        &schools.iter().map(|&h| (w.high_schools[h].prestige, score[h])).collect::<Vec<_>>(),
    );
    let mut rows: Vec<usize> = (0..schools.len()).collect();
    rows.sort_by(|&a, &b| w.high_schools[schools[b]].prestige.total_cmp(&w.high_schools[schools[a]].prestige));
    println!(
        "school                          score  college  power  nfl  prestige  built   name  enroll  real  form now"
    );
    for k in rows.into_iter().take(25) {
        let h = schools[k];
        let x = &w.high_schools[h];
        let c = &x.chain;
        println!(
            "{:<30} {:>6.1} {:>8} {:>6} {:>4} {:>9.2} {:>6.2} {:>6.2} {:>7} {:>5} {:>+8.3}",
            w.school_name(h).chars().take(30).collect::<String>(),
            score[h],
            c.college,
            c.power,
            c.nfl,
            x.prestige,
            c.built,
            c.start,
            x.enrollment,
            x.real,
            moves[k].unwrap_or(0.0)
        );
    }
}

/// A world on the stand-in, kept at the out file (default in the temp
/// folder): `[scale] [history years] [seed] [out]`, defaults 1.0, 30, 743.
/// With `AFM_PAUSE_AFTER=<minutes>` it stops at the first season's end past
/// that, writes `out.half` (its tallies so far beside it) and leaves with
/// code 3; `chain_check resume <out.half> <out>` carries it on the same way.
fn build(a: &[String]) -> World {
    if a.first().map(String::as_str) == Some("resume") {
        let half = std::path::PathBuf::from(a.get(1).expect("a half-built world"));
        let out = std::path::PathBuf::from(a.get(2).expect("the out file"));
        let mut w = afm_engine::save::read_world(&half).expect("read the half-built world");
        w.attach_tallies(&tallies(&out)).expect("the tallies so far");
        return finish(w, &out);
    }
    let scale: f64 = a.first().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let years: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(30);
    let seed: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(743);
    let out = a
        .get(3)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join(format!("chain_check_{seed}_{years}.afmworld")));
    let opts = afm_engine::world::WorldOptions {
        seed,
        scale,
        history_years: years,
        engine_from: Some(2100),
        hs_engine_years: None,
        keep_game_log: false,
        ..Default::default()
    };
    let w = World::begin_recorded(opts, None, Some(&tallies(&out)));
    finish(w, &out)
}

fn tallies(out: &Path) -> std::path::PathBuf {
    out.with_extension("afmdata.part")
}

fn finish(mut w: World, out: &Path) -> World {
    let t = std::time::Instant::now();
    let pause: Option<f64> = std::env::var("AFM_PAUSE_AFTER").ok().and_then(|v| v.parse().ok()).filter(|&m| m > 0.0);
    let done = w.play_history(|w, _| {
        eprintln!("season {} done, {:.0} s", w.year - 1, t.elapsed().as_secs_f64());
        !(pause.is_some_and(|m| t.elapsed().as_secs_f64() > m * 60.0) && w.history_left() > 0)
    });
    if !done {
        let half = out.with_extension("afmworld.half");
        afm_engine::save::write_world(&w, &half, "chain_check", "", None).expect("write the half-built world");
        eprintln!("paused: {}", half.display());
        std::process::exit(3);
    }
    w.detach_tallies();
    match afm_engine::save::write_world(&w, out, "chain_check", "", None) {
        Ok(()) => eprintln!("kept at {}", out.display()),
        Err(e) => eprintln!("not kept: {e}"),
    }
    w
}

/// The state titles and how a school's seasons carry (gap 5). Real, from
/// MaxPreps' all-time list to about 2019: the most titles one school won in
/// 1996 to 2019 are about 16 (Plymouth, N.H.) and 14 (Trinity, Ky.; John
/// Curtis, La.), and Bishop Gorman's ten in a row is the run people
/// remember.
fn titles(w: &World) {
    let first = w.high_schools.iter().filter_map(|h| h.seasons.first().map(|s| s.year)).min();
    let last = w.high_schools.iter().filter_map(|h| h.seasons.last().map(|s| s.year)).max();
    let (Some(first), Some(last)) = (first, last) else {
        println!("No high school seasons kept.");
        return;
    };
    // `AFM_MIN_CLASS=n` reads only the schools of classes of n schools or
    // more: a small world's classes of one or two schools win every year.
    let min_class: usize = std::env::var("AFM_MIN_CLASS").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut class_size: BTreeMap<(usize, u32), usize> = BTreeMap::new();
    for h in &w.high_schools {
        *class_size.entry((h.state, h.classification)).or_default() += 1;
    }
    let read = |h: &afm_engine::world::high_school::HighSchool| class_size[&(h.state, h.classification)] >= min_class;
    let groups = class_size.values().filter(|&&n| n >= min_class).count();
    println!(
        "State titles, {first}-{last} ({} seasons), classes of {min_class} schools or more ({groups} classes, {} schools):",
        last - first + 1,
        w.high_schools.iter().filter(|h| read(h)).count()
    );
    let won: Vec<u32> = w
        .high_schools
        .iter()
        .map(|h| if read(h) { h.seasons.iter().filter(|s| s.state_title).count() as u32 } else { 0 })
        .collect();
    let all: u32 = won.iter().sum();
    let mut order: Vec<usize> = (0..won.len()).collect();
    order.sort_by(|&a, &b| won[b].cmp(&won[a]).then(a.cmp(&b)));
    for k in [20, 15, 10, 5] {
        println!("  schools with {k} or more: {}", won.iter().filter(|&&n| n >= k).count());
    }
    // The longest run of titles in a row.
    let run = |h: &afm_engine::world::high_school::HighSchool| {
        let (mut best, mut cur, mut prev) = (0, 0, i32::MIN);
        for s in &h.seasons {
            if s.state_title {
                cur = if s.year == prev + 1 { cur + 1 } else { 1 };
                prev = s.year;
                best = best.max(cur);
            }
        }
        best
    };
    let runs: Vec<u32> = w.high_schools.iter().map(|h| if read(h) { run(h) } else { 0 }).collect();
    let mut by_run = runs.clone();
    by_run.sort_by(|a, b| b.cmp(a));
    println!("  longest runs in a row: {:?}", &by_run[..by_run.len().min(10)]);
    println!("  the most titles (school, state, titles, longest run, name built, name now, prestige now):");
    for &h in order.iter().take(15) {
        let x = &w.high_schools[h];
        println!(
            "    {:<32} {} {:>3} {:>3}  {:.2} {:.2} {:.2}",
            w.school_name(h).chars().take(32).collect::<String>(),
            w.states[x.state].code,
            won[h],
            runs[h],
            x.chain.built,
            x.chain.start,
            x.prestige
        );
    }
    // The biggest names at the build: their share of the titles.
    let mut by_name: Vec<usize> = (0..won.len()).collect();
    by_name.sort_by(|&a, &b| w.high_schools[b].chain.built.total_cmp(&w.high_schools[a].chain.built).then(a.cmp(&b)));
    let top = (by_name.len() / 100).max(1);
    let share: u32 = by_name.iter().take(top).map(|&h| won[h]).sum();
    println!(
        "  the 1% of schools with the biggest names at the build ({top}) won {share} of {all} titles ({:.0}%)",
        100.0 * share as f64 / all.max(1) as f64
    );
    // Titles in the first and second half by the build's powerhouses.
    let mid = (first + last) / 2;
    let half = |late: bool| -> (u32, u32) {
        let mut t = (0, 0);
        for h in &w.high_schools {
            for _ in h.seasons.iter().filter(|s| read(h) && s.state_title && (s.year > mid) == late) {
                t.0 += 1;
                t.1 += (h.chain.built >= 0.75) as u32;
            }
        }
        t
    };
    let (e, l) = (half(false), half(true));
    println!(
        "  titles won by the build's powerhouses: {:.0}% to {mid}, {:.0}% after",
        100.0 * e.1 as f64 / e.0.max(1) as f64,
        100.0 * l.1 as f64 / l.0.max(1) as f64
    );
    // Carry: a school's win share against the same school's k seasons on.
    print!("  win share carried, correlation:");
    for k in [1, 3, 5, 10] {
        let mut pairs = Vec::new();
        for h in w.high_schools.iter().filter(|h| read(h)) {
            let share: BTreeMap<i32, f64> = h
                .seasons
                .iter()
                .filter(|s| s.wins + s.losses > 0)
                .map(|s| (s.year, s.wins as f64 / (s.wins + s.losses) as f64))
                .collect();
            for (&y, &v) in &share {
                if let Some(&u) = share.get(&(y + k)) {
                    pairs.push((v, u));
                }
            }
        }
        print!(" {k} on {:.2} ({} pairs);", corr(&pairs), pairs.len());
    }
    println!();
    // The build's powerhouses still ones, and new ones.
    let built = w.high_schools.iter().filter(|h| read(h) && h.chain.built >= 0.75).count();
    let kept = w.high_schools.iter().filter(|h| read(h) && h.chain.built >= 0.75 && h.is_powerhouse()).count();
    let new = w.high_schools.iter().filter(|h| read(h) && h.chain.built < 0.75 && h.is_powerhouse()).count();
    println!("  powerhouses: {built} at the build, {kept} of them still ones, {new} new ones");
}

fn corr(p: &[(f64, f64)]) -> f64 {
    let n = p.len() as f64;
    if n < 2.0 {
        return f64::NAN;
    }
    let (mx, my) = (p.iter().map(|x| x.0).sum::<f64>() / n, p.iter().map(|x| x.1).sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for &(x, y) in p {
        sxy += (x - mx) * (y - my);
        sxx += (x - mx).powi(2);
        syy += (y - my).powi(2);
    }
    sxy / (sxx * syy).sqrt().max(1e-12)
}
