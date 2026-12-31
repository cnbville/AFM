//! Grades and academic eligibility measured on one small world (the
//! "too many players failing class" fix): every college division's GPAs
//! and last term's grades on the morning the world stops, the players the
//! academic report lists for each FBS roster and why, the term checks'
//! yearly counts against the NCAA's eligibility rates, and the high
//! schools' grades, days of class skipped, credit lost for it and
//! grade-outs.
//! The last term on the record and the report's own rows come from
//! `world::grades`.
//! Usage: grades_check [scale] [history_years] [seed] [world file to write]
//! (defaults 0.05, 4, 641: games on the stand-in, the history stopping on
//! January 1 as a new career's world does), or
//! grades_check world <world or save file> [days] [days] ...: that world played
//! on, with its grades, who took summer classes and why (stop between fall
//! camp and the end of the fall term: 230 days from January 1) and the
//! Academic Progress Rate (`world::apr`) beside the NCAA's report each time, or
//! grades_check hours <world file> <standard|open> [days after fall camp]: what
//! summer classes take from the college men's own work (`training::study`): a
//! world played to its next June, then to fall camp and on, with what each man's
//! film and field skills gained by how many weeks he was in class. Run it twice,
//! once with `AFM_SUMMER_HOURS=off`, and set the two beside each other.

use afm_engine::same::Same;
use std::collections::BTreeMap;

use afm_engine::Attr;
use afm_engine::player::Trait;
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World, WorldOptions};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("world") {
        let mut w = afm_engine::save::open_world(std::path::Path::new(&args[2])).expect("read the world");
        w.options.engine_from = Some(2100);
        afm_engine::debug::hs_stand_in(&mut w);
        // A few stops on the way: `world <file> 230 135`.
        let stops: Vec<u32> = args.iter().skip(3).filter_map(|s| s.parse().ok()).collect();
        for days in if stops.is_empty() { vec![0] } else { stops } {
            for _ in 0..days {
                w.advance_day();
            }
            println!("\nworld: {} played {days} days on, today {:?}", args[2], w.today);
            usual(&w);
            going(&w);
            school(&w);
            credit(&w);
            college(&w);
            terms(&w);
            yearly(&w);
            summer(&w);
            progress(&w);
        }
        return;
    }
    if args.get(1).map(String::as_str) == Some("hours") {
        return hours(&args[2], &args[3], args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0));
    }
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(641);
    let t = std::time::Instant::now();
    let w = World::new(WorldOptions {
        seed,
        scale,
        history_years: years,
        engine_from: Some(2100),
        stop_jan1: true,
        ..Default::default()
    });
    println!(
        "world: scale {scale}, {years} years of history, seed {seed}, stand-in games, built in {:.0} s, today {:?}",
        t.elapsed().as_secs_f64(),
        w.today
    );
    if let Some(out) = args.get(4) {
        afm_engine::save::write_world(&w, std::path::Path::new(out), "grades_check", "grades_check", None)
            .expect("write");
    }
    usual(&w);
    going(&w);
    school(&w);
    credit(&w);
    college(&w);
    signing(&w);
    terms(&w);
    rosters(&w);
    yearly(&w);
    careers(&w);
    progress(&w);
    high_school(&w);
    goal(&w);
}

/// What the class rule is read against (`classes::heed::COLLEGE`): how
/// strict the college programs are over their men, the men's trust in their
/// head coach and closeness to him, how they listen, and what the rules
/// alone do to the average man's skipped days.
fn usual(w: &World) {
    use afm_engine::world::classes::heed::{self, Firm};
    let firm = Firm::all(w);
    println!("\nmen | class rule | study hall rule | trust | close | listens, own and now | the rules alone do");
    for (name, fbs) in [("FBS", Some(true)), ("other", Some(false)), ("all", None)] {
        let mut n = [0.0f64; 8];
        for p in w.people.iter().filter(|p| p.stage == Stage::College) {
            let Some(c) = p.college.filter(|&c| fbs.is_none_or(|x| x == (w.programs[c].division == Division::FBS)))
            else {
                continue;
            };
            let f = firm[c];
            let ear = heed::listens(w, p, f.coach);
            let close = f.coach.map_or(0.0, |k| afm_engine::world::folk::bonds::close(w, p.player.id, Some(k)));
            let trust = f.coach.filter(|&k| p.trust_in == k as u32).map_or(heed::COLLEGE.trust, |_| f64::from(p.trust));
            let row = [
                1.0,
                f64::from(f.class),
                f64::from(f.hall),
                trust,
                f64::from(close),
                ear.0,
                ear.1,
                heed::rule(ear, f.class, heed::COLLEGE.class).same_exp(),
            ];
            n.iter_mut().zip(row).for_each(|(a, b)| *a += b);
        }
        let m = n[0].max(1.0);
        println!(
            "{name}: {:.0} | {:.2} | {:.2} | {:.3} | {:.3} | {:.2} {:.2} | x{:.3}",
            n[0],
            n[1] / m,
            n[2] / m,
            n[3] / m,
            n[4] / m,
            n[5] / m,
            n[6] / m,
            n[7] / m
        );
    }
}

/// Going to class by how strict the head coach's class rule is
/// (`world::classes`, `classes::heed`): the last term on each man's record,
/// how he listens, and what the averages the rule is read against come to.
fn going(w: &World) {
    use afm_engine::world::classes::heed::{self, Firm};
    let firm = Firm::all(w);
    println!("\ngoing to class, the last term on the record, by the class rule's strictness (0 off to 3 strict)");
    println!(
        "level rule | men | days skipped | GPA | under 2.0 | stopped | pull | trust | close | listens, own and now"
    );
    let fbs = |d: Division| usize::from(d != Division::FBS);
    // men, days, missed, term GPA, under 2.0, half or more, pull, trust, close, own, now
    let mut t = vec![[0.0f64; 11]; 10];
    let (mut strict, mut hall, mut told) = ([0.0; 2], [0.0; 2], [0u32; 5]);
    for p in w.people.iter().filter(|p| p.stage == Stage::College) {
        let (Some(c), Some(g)) = (p.college, p.cal.going.filter(|g| g.days > 20)) else { continue };
        let f = firm[c];
        let (own, now) = heed::listens(w, p, f.coach);
        let close = f.coach.map_or(0.0, |k| f64::from(afm_engine::world::folk::bonds::close(w, p.player.id, Some(k))));
        let gpa =
            p.cal.term.filter(|x| x.season == g.season && x.kind == g.kind).map_or(f64::NAN, |x| f64::from(x.gpa));
        if gpa.is_nan() {
            continue;
        }
        let row = [
            1.0,
            f64::from(g.days),
            f64::from(g.missed),
            gpa,
            f64::from(u8::from(gpa < 2.0)),
            f64::from(u8::from(g.share() >= 0.5)),
            f64::from(g.pull).same_exp(),
            f64::from(p.trust),
            close,
            own,
            now,
        ];
        let level = fbs(w.programs[c].division);
        for k in [level * 5 + usize::from(f.class.min(3)), level * 5 + 4] {
            t[k].iter_mut().zip(row).for_each(|(a, b)| *a += b);
        }
        strict[level] += f64::from(f.class);
        hall[level] += f64::from(f.hall);
        if let Some(x) = g.told {
            told[usize::from(x.hard.min(4))] += 1;
        }
    }
    for (k, r) in t.iter().enumerate().filter(|(_, r)| r[0] > 0.0) {
        let n = r[0];
        println!(
            "{} {} | {n:.0} | {:.1}% | {:.3} | {:.1}% | {:.2}% | {:.2} | {:.2} | {:.2} | {:.2} {:.2}",
            ["FBS", "other"][k / 5],
            ["off", "lenient", "firm", "strict", "all"][k % 5],
            100.0 * r[2] / r[1],
            r[3] / n,
            100.0 * r[4] / n,
            100.0 * r[5] / n,
            r[6] / n,
            r[7] / n,
            r[8] / n,
            r[9] / n,
            r[10] / n
        );
    }
    for l in 0..2 {
        let n = t[l * 5 + 4][0].max(1.0);
        println!("{}: class rule {:.2}, study hall rule {:.2} a man", ["FBS", "other"][l], strict[l] / n, hall[l] / n);
    }
    println!("told off or punished for it, by how hard (a talk, running, the start, a game, more): {told:?}");
}

/// Going to class in high school (`classes::school`): what the class rule is
/// read against there (`heed::HIGH`), the days skipped by class and by the
/// rule, the share who skipped a whole day in the last 30 (half the days on
/// the record are part ones) beside the real 16% of sophomores and 35% of
/// seniors, and what the days cost.
fn school(w: &World) {
    use afm_engine::world::classes;
    use afm_engine::world::classes::heed::{self, Firm};
    let firm = Firm::schools(w);
    // boys, class rule, hall rule, trust, close, own, now, rule alone
    let mut u = [0.0f64; 8];
    // boys, days, missed, 10% or more, a day in the last 30, over, GPA
    let mut t = vec![[0.0f64; 7]; 9];
    let (mut last, mut owes) = (Vec::new(), 0.0);
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool) {
        let f = firm[p.hs];
        let ear = heed::listens(w, p, f.coach);
        let close = f.coach.map_or(0.0, |k| f64::from(afm_engine::world::folk::bonds::close(w, p.player.id, Some(k))));
        let trust = f.coach.filter(|&k| p.trust_in == k as u32).map_or(heed::HIGH.trust, |_| f64::from(p.trust));
        let rule = heed::rule(ear, f.class, heed::HIGH.class).same_exp();
        let row = [1.0, f64::from(f.class), f64::from(f.hall), trust, close, ear.0, ear.1, rule];
        u.iter_mut().zip(row).for_each(|(a, b)| *a += b);
        last.push(p.cal.hs_going.last_cost());
        let Some(g) = classes::of(p) else { continue };
        owes += f64::from(u8::from(g.owes));
        let (days, missed) = (f64::from(g.days), f64::from(g.missed));
        let month = 1.0 - (1.0 - 0.5 * missed / days).same_powf(21.0f64.min(days));
        let row = [
            1.0,
            days,
            missed,
            f64::from(u8::from(g.share() >= 0.1)),
            month,
            f64::from(g.over),
            afm_engine::world::scouting::file::gpa(p),
        ];
        let season = i32::from(g.season);
        let year = (3 - (p.class_of - (season + 1))).clamp(0, 3) as usize;
        for k in [year, 4, 5 + usize::from(f.class.min(3))] {
            t[k].iter_mut().zip(row).for_each(|(a, b)| *a += b);
        }
    }
    let n = u[0].max(1.0);
    println!("\n## Going to class in high school");
    println!(
        "class rule {:.2}, study hall rule {:.2}, trust {:.3}, close {:.3}, listens {:.2} {:.2}, the rules alone do x{:.3}",
        u[1] / n,
        u[2] / n,
        u[3] / n,
        u[4] / n,
        u[5] / n,
        u[6] / n,
        u[7] / n
    );
    println!(
        "who | boys | days on it | skipped | 10% or more | a whole day in the last 30 (real 16% of sophomores, 35% of seniors) | days past usual | GPA"
    );
    let names = ["freshmen", "sophomores", "juniors", "seniors", "all", "no rule", "lenient", "firm", "strict"];
    for (name, r) in names.iter().zip(&t).filter(|(_, r)| r[0] > 0.0) {
        let n = r[0];
        println!(
            "{name} | {n:.0} | {:.0} | {:.2}% | {:.1}% | {:.0}% | {:+.2} | {:.3}",
            r[1] / n,
            100.0 * r[2] / r[1],
            100.0 * r[3] / n,
            100.0 * r[4] / n,
            r[5] / n,
            r[6] / n
        );
    }
    println!(
        "last semester's class cost {:.3} of a grade point a boy, sd {:.3}; {owes:.0} owe study hall; {} told off or punished in a year",
        mean(&last),
        sd(&last),
        w.folk.school_told.len()
    );
}

/// Credit lost for missing too much class (`classes::school::credit`): the
/// year's counts beside the boys in high school, and who owes credit today
/// by class and by whose rule it is.
fn credit(w: &World) {
    use afm_engine::world::classes::school::{self, credit};
    println!("\n## Class credit in high school");
    println!(
        "year | past the line | the committee let off | lost credit | won some back | sat a season's start | seniors not graduating on time"
    );
    for h in w.log_history.iter().chain(std::iter::once(&w.log)) {
        println!(
            "{} | {} | {} | {} | {} | {} | {}",
            h.year,
            h.hs_credit_over,
            h.hs_credit_let,
            h.hs_credit_lost,
            h.hs_credit_back,
            h.hs_credit_outs,
            h.hs_not_graduated
        );
    }
    // boys, a rule at his school, close to the line, past it, owes, classes
    let mut t: BTreeMap<String, [f64; 6]> = BTreeMap::new();
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool) {
        let code = school::code(w, p.hs).unwrap_or("");
        let owed = credit::owed(w, p.player.id).map_or(0.0, |c| f64::from(c.owes()));
        let letter = credit::look(w, p).map_or(0, |l| l.letter());
        let row = [
            1.0,
            f64::from(u8::from(credit::rule(w, p.hs).is_some())),
            f64::from(u8::from(letter == 1)),
            f64::from(u8::from(letter == 2)),
            f64::from(u8::from(owed > 0.0)),
            owed,
        ];
        let state = if ["TX", "LA", "SC"].contains(&code) { code } else { "boards decide" };
        for k in [format!("class of {}", p.class_of), format!("rule {state}")] {
            t.entry(k).or_default().iter_mut().zip(row).for_each(|(a, b)| *a += b);
        }
    }
    println!("who | boys | under a rule | close to the line | past it | owes credit | classes a boy who owes");
    for (k, r) in &t {
        let pct = |x: f64| 100.0 * x / r[0];
        println!(
            "{k} | {:.0} | {:.0}% | {:.2}% | {:.2}% | {:.2}% | {:.1}",
            r[0],
            pct(r[1]),
            pct(r[2]),
            pct(r[3]),
            pct(r[4]),
            r[5] / r[4].max(1.0)
        );
    }
}

/// The Academic Progress Rate (`world::apr`): each closed year's points by
/// division against the NCAA's own report (May 2026: four-year averages FBS
/// 971 and FCS 959, eligibility 967 and 955, retention 972 and 960), what
/// cost them, how far apart teams are past the luck of their size, and the
/// rulings.
fn progress(w: &World) {
    use afm_engine::world::apr::{self, Year};
    println!("\n## The Academic Progress Rate");
    let teams = |d: Division| (0..w.programs.len()).filter(move |&j| w.programs[j].division == d);
    for (d, name) in [(Division::FBS, "FBS"), (Division::FCS, "FCS")] {
        let all: Vec<(usize, Year)> = teams(d)
            .filter_map(|j| Some((j, w.apr.teams.get(j)?)))
            .flat_map(|(j, t)| t.years.iter().map(move |y| (j, *y)))
            .collect();
        let seasons: std::collections::BTreeSet<i16> = all.iter().map(|x| x.1.season).collect();
        for s in seasons {
            let v: Vec<Year> = all.iter().filter(|x| x.1.season == s).map(|x| x.1).collect();
            let sum = |f: fn(&Year) -> (u16, u16)| {
                let (a, b) = v.iter().map(f).fold((0u32, 0u32), |a, x| (a.0 + x.0 as u32, a.1 + x.1 as u32));
                1000.0 * a as f64 / b.max(1) as f64
            };
            let rates: Vec<f64> = v.iter().filter_map(|y| y.rate().map(f64::from)).collect();
            let luck: Vec<f64> = v
                .iter()
                .filter(|y| y.possible() > 0)
                .map(|y| {
                    let p = y.earned() as f64 / y.possible() as f64;
                    1e6 * p * (1.0 - p) / y.possible() as f64
                })
                .collect();
            println!(
                "{name} {s}: teams {} points a team {:.0} | rate {:.0} (sd {:.1}, luck {:.1}) eligibility {:.0} return {:.0} | 0-for-2 a team {:.2}, degrees {:.2}, gone without {:.2}",
                v.len(),
                mean(&v.iter().map(|y| y.possible() as f64).collect::<Vec<_>>()),
                mean(&rates),
                sd(&rates),
                mean(&luck).sqrt(),
                sum(|y| y.grades),
                sum(|y| y.back),
                mean(&v.iter().map(|y| y.zeros as f64).collect::<Vec<_>>()),
                mean(&v.iter().map(|y| y.degrees as f64).collect::<Vec<_>>()),
                mean(&v.iter().map(|y| y.no_degree as f64).collect::<Vec<_>>()),
            );
        }
        let possible: u32 = all.iter().map(|x| x.1.possible()).sum();
        let mut causes: BTreeMap<String, u32> = BTreeMap::new();
        for j in teams(d) {
            for l in w.apr.teams.get(j).into_iter().flat_map(|t| &t.lost) {
                *causes.entry(format!("{} ({:?}, {:?})", l.why(), l.kind, l.kept)).or_default() += l.points();
            }
        }
        for (why, n) in causes {
            println!("  {:>6.2} points a 1,000: {why}", 1000.0 * n as f64 / possible.max(1) as f64);
        }
        let mut last: Vec<(u32, String, String)> = Vec::new();
        for j in teams(d) {
            for n in w.apr.teams.get(j).into_iter().flat_map(|t| &t.notices) {
                if !apr::costs_words(n).is_empty() {
                    let text = format!("level {} ban {} cut {} {:?}", n.level, n.ban, n.cut, n.relief);
                    last.push((n.season as u32, w.programs[j].real_name.clone(), format!("{} {text}", n.rate)));
                }
            }
        }
        last.sort();
        let ruled: usize = teams(d).filter(|&j| apr::public_rate(w, j).is_some()).count();
        println!("  rulings: {ruled} teams have a rate, {} penalties in all", last.len());
        for (s, team, what) in last.iter().rev().take(25) {
            println!("    {s} {team}: {what}");
        }
    }
}

/// Falls each man has been ruled out of for grades over his college
/// career (sanity gap from PR 1250: one man sat three), read from his
/// notes: the spring check's final word and summer school's, less a
/// ruling he left his school on, plus a first junior college fall sat in
/// class. Then what followed: he left for a junior college or left
/// football, and a few men ruled out twice with their notes.
fn careers(w: &World) {
    let ruled = |n: &str| {
        n.starts_with("Academically ineligible for the fall at") || n.starts_with("Still short after summer school at")
    };
    let mut by = [0u32; 4];
    let (mut juco, mut gone, mut men) = (0u32, 0u32, 0u32);
    for p in w.people.iter().filter(|p| !p.path.is_empty()) {
        men += 1;
        // Falls he really sat: each ruling, less the ones he left his
        // school on, plus a first junior college fall sat in class.
        let left = p.notes.iter().filter(|n| n.contains("for grades and")).count();
        let juco_sat = p.notes.iter().filter(|n| n.contains("He sits his first fall there")).count();
        let n = (p.notes.iter().filter(|n| ruled(n)).count() + juco_sat).saturating_sub(left);
        by[n.min(3)] += 1;
        juco += p.notes.iter().filter(|n| n.contains("for grades and enrolled at")).count() as u32;
        gone += p.notes.iter().filter(|n| n.contains("for grades and walked away from football")).count() as u32;
    }
    let sat: u32 = by[1..].iter().sum();
    println!("\n## Falls sat for grades over a career ({men} men who reached college, still in the world)");
    println!(
        "none {}  once {}  twice {}  three or more {}  | of the {sat} who sat: twice or more {:.1}%",
        by[0],
        by[1],
        by[2],
        by[3],
        100.0 * (by[2] + by[3]) as f64 / sat.max(1) as f64
    );
    println!("left their school for grades: to a junior college {juco}, out of football {gone}");
    let grade = |n: &str| ruled(n) || n.contains("for grades and") || n.starts_with("Summer school got him");
    for p in w.people.iter().filter(|p| p.notes.iter().filter(|n| ruled(n)).count() >= 2).take(4) {
        println!("  {}:", p.name);
        for n in p.notes.iter().filter(|n| grade(n) || n.starts_with("Entered the portal") || n.starts_with("Signed")) {
            println!("    {n}");
        }
    }
}

/// Shares and means of a list.
fn share(v: &[f64], f: impl Fn(f64) -> bool) -> f64 {
    if v.is_empty() { 0.0 } else { 100.0 * v.iter().filter(|&&x| f(x)).count() as f64 / v.len() as f64 }
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
}

fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    if v.len() < 2 { 0.0 } else { (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64).sqrt() }
}

/// The old academic report's watch list chance (takeover.rs before the
/// fix): 8% plus 2% a point of Professionalism under 10, grades unread.
fn old_watch(p: &afm_engine::world::Person) -> f64 {
    0.08 + 0.02 * (10.0 - p.player.personality.traits.get(Trait::Professionalism)).max(0.0)
}

fn on_roster(w: &World, j: usize) -> Vec<usize> {
    w.programs[j]
        .roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].stage == Stage::College && w.people[i].college == Some(j))
        .collect()
}

/// Every college division's players on the morning the world stops.
fn college(w: &World) {
    println!("\n## College players today, by division (every rostered player)");
    println!(
        "{:<6} {:>6} {:>7} {:>5} {:>5} {:>5} | {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} | {:>5} {:>5} {:>5} {:>5} | {:>6} {:>5} {:>5}",
        "div",
        "men",
        "roster",
        "level",
        "GPA",
        "sd",
        "<1.8",
        "<2.0",
        "<2.3",
        "<2.5",
        ">=3.0",
        ">=3.5",
        "sit",
        "fall",
        "sprng",
        "acRS",
        "oldwch",
        "prof",
        "room"
    );
    for d in Division::ALL {
        let progs: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == d).collect();
        let (mut gpa, mut level) = (Vec::new(), Vec::new());
        let (mut sit, mut fall, mut spring, mut ars, mut watch, mut prof) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let mut room = Vec::new();
        for &j in &progs {
            room.push(afm_engine::world::capital::rooms::academic(&w.programs[j]));
            for i in on_roster(w, j) {
                let p = &w.people[i];
                gpa.push(afm_engine::world::scouting::file::gpa(p));
                level.push(afm_engine::debug::person_background(p).0.gpa);
                sit += p.cal.academic_sit as u32 as f64;
                fall += p.cal.fall_ineligible as u32 as f64;
                spring += p.cal.spring_ineligible as u32 as f64;
                ars += p.academic_redshirt as u32 as f64;
                watch += old_watch(p);
                prof += p.player.personality.traits.get(Trait::Professionalism);
            }
        }
        let n = gpa.len().max(1) as f64;
        println!(
            "{:<6} {:>6} {:>7.1} {:>5.2} {:>5.2} {:>5.2} | {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} | {:>5.1} {:>5.1} {:>5.1} {:>5.1} | {:>6.1} {:>5.1} {:>5.2}",
            format!("{d:?}"),
            gpa.len(),
            gpa.len() as f64 / progs.len().max(1) as f64,
            mean(&level),
            mean(&gpa),
            sd(&gpa),
            share(&gpa, |x| x < 1.8),
            share(&gpa, |x| x < 2.0),
            share(&gpa, |x| x < 2.3),
            share(&gpa, |x| x < 2.5),
            share(&gpa, |x| x >= 3.0),
            share(&gpa, |x| x >= 3.5),
            100.0 * sit / n,
            100.0 * fall / n,
            100.0 * spring / n,
            100.0 * ars / n,
            100.0 * watch / n,
            prof / n,
            mean(&room),
        );
    }
    println!(
        "(level: his academic level, which his terms are drawn around; GPA, sd and the shares: the GPA his school has, the transcript's once he has a term on it; shares in %; sit, fall, sprng, acRS: academic sit, fall term ineligible, spring term ineligible, academic redshirt, per 100 men; oldwch: the old report's watch-list chance per 100 men; prof: mean Professionalism; room: the academic center's value 0-1)"
    );
}

/// Where each division's grades start and what moves them: the core GPA its
/// rostered men signed with, the shares under 2.0 and 2.5, their academic
/// level now against it, their work ethic, and the men who signed from
/// high school this last year on their own.
fn signing(w: &World) {
    println!("\n## Core GPA at signing, by division (every rostered player who signed out of high school)");
    println!(
        "{:<6} {:>6} {:>5} {:>5} | {:>5} {:>5} {:>5} | {:>6} {:>5} | {:>6} {:>5} {:>5}",
        "div", "men", "GPA", "sd", "<2.0", "<2.3", "<2.5", "level+", "work", "class", "GPA", "<2.0"
    );
    let last = w.people.iter().filter(|p| p.stage == Stage::College).map(|p| p.class_of).max().unwrap_or(0);
    for d in Division::ALL {
        let (mut g, mut moved, mut work, mut fresh) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for j in (0..w.programs.len()).filter(|&j| w.programs[j].division == d) {
            for i in on_roster(w, j) {
                let p = &w.people[i];
                let Some(s) = p.gpa_at_signing else { continue };
                g.push(s);
                moved.push(afm_engine::debug::person_background(p).0.gpa - s);
                work.push(p.player.personality.work_ethic);
                if p.class_of == last {
                    fresh.push(s);
                }
            }
        }
        println!(
            "{:<6} {:>6} {:>5.2} {:>5.2} | {:>5.1} {:>5.1} {:>5.1} | {:>+6.2} {:>5.1} | {:>6} {:>5.2} {:>5.1}",
            format!("{d:?}"),
            g.len(),
            mean(&g),
            sd(&g),
            share(&g, |x| x < 2.0),
            share(&g, |x| x < 2.3),
            share(&g, |x| x < 2.5),
            mean(&moved),
            mean(&work),
            fresh.len(),
            mean(&fresh),
            share(&fresh, |x| x < 2.0),
        );
    }
}

/// Every college division's last term on the record (`grades`): who has
/// one, its GPA, the shares under 2.0, with a failed class and under the
/// term's 6 hours, and the hours toward a degree by year in school.
fn terms(w: &World) {
    use afm_engine::world::grades::TermKind;
    println!("\n## The last term on the record, by division (every rostered player with one)");
    println!(
        "{:<6} {:>6} {:>6} {:>5} {:>5} | {:>5} {:>5} {:>6} {:>5} | {:>5} {:>5} {:>5}",
        "div", "men", "kind", "GPA", "sd", "<2.0", "<1.5", "failed", "<6h", "fall", "sprng", "summr"
    );
    for d in Division::ALL {
        let mut g = Vec::new();
        let (mut failed, mut short, mut kinds) = (0usize, 0usize, [0usize; 3]);
        for j in (0..w.programs.len()).filter(|&j| w.programs[j].division == d) {
            for i in on_roster(w, j) {
                let Some(t) = w.people[i].cal.term else { continue };
                g.push(t.gpa as f64);
                failed += (t.failed() > 0) as usize;
                short += (t.passed < 6) as usize;
                kinds[t.kind as usize] += 1;
            }
        }
        let n = g.len().max(1) as f64;
        let kind = match kinds.iter().enumerate().max_by_key(|k| k.1).map(|k| k.0) {
            Some(1) => TermKind::Spring,
            Some(2) => TermKind::Summer,
            _ => TermKind::Fall,
        };
        println!(
            "{:<6} {:>6} {:>6} {:>5.2} {:>5.2} | {:>5.1} {:>5.1} {:>6.1} {:>5.1} | {:>5} {:>5} {:>5}",
            format!("{d:?}"),
            g.len(),
            kind.name(),
            mean(&g),
            sd(&g),
            share(&g, |x| x < 2.0),
            share(&g, |x| x < 1.5),
            100.0 * failed as f64 / n,
            100.0 * short as f64 / n,
            kinds[0],
            kinds[1],
            kinds[2]
        );
    }
    println!("(shares in %: the last term's GPA under 2.0 and 1.5, a failed class, under 6 hours passed)");
    // Hours toward a degree and GPA by year in school, FBS.
    println!(
        "\nFBS by year in school this season: men, GPA, under the line he needs by next fall, hours on the record"
    );
    let season = afm_engine::world::grades::academic_season(w);
    let mut by: BTreeMap<i32, (Vec<f64>, usize, Vec<f64>)> = BTreeMap::new();
    for j in (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS) {
        for i in on_roster(w, j) {
            let p = &w.people[i];
            let y = afm_engine::world::eligibility::school_year(p, season).clamp(0, 6);
            let e = by.entry(y).or_default();
            let gpa = afm_engine::world::scouting::file::gpa(p);
            e.0.push(gpa);
            e.1 += (y >= 1
                && !p.cal.graduated
                && gpa < afm_engine::world::progress::line_after(Division::FBS, season, y)) as usize;
            if let Some(t) = p.cal.term {
                e.2.push(t.total as f64);
            }
        }
    }
    for (y, (g, under, hours)) in &by {
        println!(
            "  year {y}: {:>5} men, GPA {:.2} (sd {:.2}), under the line {:.1}%, hours on record {:.0}",
            g.len(),
            mean(g),
            sd(g),
            100.0 * *under as f64 / g.len().max(1) as f64,
            mean(hours)
        );
    }
}

/// The academic report's rows on every FBS roster.
fn rosters(w: &World) {
    println!("\n## The academic report on each FBS roster today (as 117 men, Cain's South Carolina)");
    let mut flagged = Vec::new();
    let mut watch = Vec::new();
    let mut gpa_low = Vec::new();
    let mut rows = Vec::new();
    let mut named: BTreeMap<String, (usize, f64, f64, f64, f64)> = BTreeMap::new();
    let mut examples: Vec<String> = Vec::new();
    for j in (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS) {
        let r = on_roster(w, j);
        if r.len() < 20 {
            continue;
        }
        let per = 117.0 / r.len() as f64;
        let f = r
            .iter()
            .filter(|&&i| {
                let c = &w.people[i].cal;
                c.academic_sit || c.fall_ineligible || c.spring_ineligible
            })
            .count() as f64;
        let wt: f64 = r.iter().map(|&i| old_watch(&w.people[i])).sum();
        let lo = r.iter().filter(|&&i| afm_engine::world::scouting::file::gpa(&w.people[i]) < 2.0).count() as f64;
        let lines: Vec<String> =
            r.iter().filter_map(|&i| afm_engine::world::grades::report_line(w, &w.people[i])).collect();
        flagged.push(f * per);
        watch.push(wt * per);
        gpa_low.push(lo * per);
        rows.push(lines.len() as f64 * per);
        let name = w.programs[j].real_name.clone();
        if ["South Carolina", "Alabama", "Georgia", "Stanford", "Vanderbilt", "Akron", "Kent State"]
            .contains(&name.as_str())
        {
            named.insert(name.clone(), (r.len(), f * per, wt * per, lo * per, lines.len() as f64 * per));
            for l in lines.iter().take(8) {
                examples.push(format!("    {name}: {l}"));
            }
        }
    }
    let pct = |v: &mut Vec<f64>, q: f64| -> f64 {
        v.sort_by(|a, b| a.same_cmp(b));
        if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f64 * q).round() as usize] }
    };
    for (what, v) in [
        ("academically ineligible (sit, fall, spring flags)", &mut flagged),
        ("old watch list (the Professionalism roll)", &mut watch),
        ("GPA under 2.0 today", &mut gpa_low),
        ("the report's grade rows (term grades and the line)", &mut rows),
    ] {
        println!(
            "{what:<52} mean {:>5.1}   p10 {:>5.1}  median {:>5.1}  p90 {:>5.1}  max {:>5.1}",
            mean(v),
            pct(v, 0.1),
            pct(v, 0.5),
            pct(v, 0.9),
            pct(v, 1.0)
        );
    }
    for (name, (n, f, wt, lo, rw)) in &named {
        println!(
            "  {name:<16} {n:>3} men here: ineligible {f:.1}, old watch {wt:.1}, GPA under 2.0 {lo:.1}, report rows {rw:.1} (as 117)"
        );
    }
    for e in &examples {
        println!("{e}");
    }
}

/// The term checks' yearly counts against the college players they judged.
fn yearly(w: &World) {
    let judged: usize = (0..w.programs.len())
        .filter(|&j| w.programs[j].division != Division::JUCO)
        .map(|j| on_roster(w, j).len())
        .sum();
    println!("\n## The term checks each year (world totals; today's {judged} non-JUCO college players as the base)");
    println!("{:<6} {:>8} {:>8} {:>10} {:>10} {:>10}", "year", "spring", "fall", "spring %", "fall %", "hs outs");
    for h in w.log_history.iter().chain(std::iter::once(&w.log)) {
        println!(
            "{:<6} {:>8} {:>8} {:>10.2} {:>10.2} {:>10}",
            h.year,
            h.spring_ineligible,
            h.fall_ineligible,
            100.0 * h.spring_ineligible as f64 / judged.max(1) as f64,
            100.0 * h.fall_ineligible as f64 / judged.max(1) as f64,
            h.hs_grade_outs
        );
    }
    println!(
        "\n{:<6} {:>14} {:>14} {:>14} {:>14}",
        "year", "not qualified", "ac. redshirt", "late qualifier", "9-hour games"
    );
    for h in w.log_history.iter().chain(std::iter::once(&w.log)) {
        println!(
            "{:<6} {:>14} {:>14} {:>14} {:>14}",
            h.year, h.signees_not_qualified, h.signees_academic_redshirt, h.signees_qualified_late, h.nine_hour_sits
        );
    }
    println!(
        "(real: NCAA APR 2026 report, FBS football's four-year eligibility rate 967 for 2021-22 to 2024-25, FCS 955: about 3.3% and 4.5% of scholarship terms end ineligible or leaving school ineligible)"
    );
}

/// Who took summer classes last summer and why (`world::classes::summer`),
/// read from the last term on each college man's record, so only after fall
/// camp and before the fall term's grades. Beside the NCAA's own survey: 31%
/// of Division I athletes in all sports planned summer courses in 2026, 29%
/// in men's sports (29% of first- and second-year men, 36% of third-year
/// men, 23% of older ones).
fn summer(w: &World) {
    use afm_engine::world::grades::TermKind;
    let last = w.people.iter().filter_map(|p| p.cal.term).map(|t| (t.season, t.kind as u8)).max();
    let Some((season, _)) = last.filter(|x| x.1 == TermKind::Summer as u8) else { return };
    println!("\n## Summer school before fall camp (men on a college roster today)");
    println!(
        "who | men | % in summer school | classes each | hours on the record | summer GPA | made up hours or GPA %"
    );
    let year = i32::from(season);
    let mut by: BTreeMap<(u8, String), [f64; 6]> = BTreeMap::new();
    for j in 0..w.programs.len() {
        let d = w.programs[j].division;
        for p in on_roster(w, j).into_iter().map(|i| &w.people[i]) {
            let t = p.cal.term.filter(|t| (t.season, t.kind) == (season, TermKind::Summer));
            let own = p.cal.going.filter(|g| g.kind == TermKind::Summer && g.sessions > 0 && g.season == season);
            let row = [
                1.0,
                f64::from(u8::from(t.is_some())),
                t.map_or(0.0, |t| f64::from(t.took) / 3.0),
                p.cal.term.map_or(0.0, |t| f64::from(t.total)),
                t.map_or(0.0, |t| f64::from(t.gpa)),
                f64::from(u8::from(t.is_some() && own.is_none())),
            ];
            let years = afm_engine::world::eligibility::school_year(p, year);
            let old = afm_engine::world::eligibility::years_on_team(p, year + 1) > 0;
            let paid = if p.walk_on { "walk-on" } else { "scholarship" };
            let k = d as u8;
            let mut keys = vec![(k, format!("{d:?}")), (k, format!("{d:?} {paid}"))];
            keys.push((k, format!("{d:?} {}", if old { "back" } else { "new on campus" })));
            if old {
                keys.push((k, format!("{d:?} back, after year {} in school", years.clamp(1, 5))));
            }
            for key in keys {
                by.entry(key).or_default().iter_mut().zip(row).for_each(|(a, b)| *a += b);
            }
        }
    }
    for ((_, who), r) in &by {
        let (n, went) = (r[0], r[1].max(1.0));
        println!(
            "{who} | {n:.0} | {:.1} | {:.2} | {:.1} | {:.2} | {:.1}",
            100.0 * r[1] / n,
            r[2] / went,
            r[3] / n,
            r[4] / went,
            100.0 * r[5] / n
        );
    }
}

/// High schoolers' grades by class and the report's line for them.
fn high_school(w: &World) {
    println!("\n## High schoolers today by class");
    let mut by: BTreeMap<i32, (Vec<f64>, u32, u32)> = BTreeMap::new();
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool) {
        let e = by.entry(p.class_of).or_default();
        e.0.push(afm_engine::world::scouting::file::gpa(p));
        e.1 += (afm_engine::debug::person_hidden(p).1 < -0.15) as u32;
        e.2 += (p.cal.hs_grade_out > 0) as u32;
    }
    println!(
        "{:<6} {:>7} {:>5} {:>5} {:>5} {:>5} {:>8} {:>8}",
        "class", "boys", "GPA", "sd", "<2.0", "<2.3", "trend%", "out%"
    );
    for (c, (g, trend, out)) in &by {
        let n = g.len().max(1) as f64;
        println!(
            "{:<6} {:>7} {:>5.2} {:>5.2} {:>5.1} {:>5.1} {:>8.1} {:>8.1}",
            c,
            g.len(),
            mean(g),
            sd(g),
            share(g, |x| x < 2.0),
            share(g, |x| x < 2.3),
            100.0 * *trend as f64 / n,
            100.0 * *out as f64 / n
        );
    }
    println!(
        "(trend%: the old report's \"failing a class\" line, a grades trend under -0.15 a year; out%: missed a game for grades this past season)"
    );
}

/// The boss's grades goal: the men each team has ruled out for grades as he
/// counts them (`standing::ruled_out_for_grades`), by level, and the share
/// of teams that meet the goal (`standing::grades_most`).
fn goal(w: &World) {
    use afm_engine::world::folk::{Team, standing};
    println!("\n## The boss's grades goal: men counted on each team");
    println!(
        "{:<6} {:>5} {:>6} {:>5} {:>4} {:>4} {:>4} {:>4} {:>5} | share of teams with at most 0..=12",
        "level", "teams", "roster", "mean", "p50", "p66", "p75", "p90", "met%"
    );
    let mut rows: Vec<(String, Vec<Team>)> = Division::ALL
        .into_iter()
        .map(|d| {
            let t = (0..w.programs.len()).filter(|&j| w.programs[j].division == d).map(Team::College).collect();
            (format!("{d:?}"), t)
        })
        .collect();
    rows.push(("HS".into(), (0..w.high_schools.len()).map(Team::High).collect()));
    for (name, teams) in rows {
        let mut n: Vec<u32> = Vec::new();
        let (mut men, mut met) = (0usize, 0usize);
        for &t in &teams {
            let r = match t {
                Team::College(j) => w.programs[j].roster.len(),
                Team::High(h) => w.high_schools[h].roster.len(),
                _ => 0,
            };
            if r < 20 {
                continue;
            }
            men += r;
            let out = standing::ruled_out_for_grades(w, t);
            met += (out <= standing::grades_most(w, t)) as usize;
            n.push(out);
        }
        if n.is_empty() {
            continue;
        }
        n.sort_unstable();
        let q = |f: f64| n[((n.len() - 1) as f64 * f).round() as usize];
        let mean = n.iter().sum::<u32>() as f64 / n.len() as f64;
        let within: Vec<String> = (0..=12u32)
            .map(|m| format!("{:.0}", 100.0 * n.iter().filter(|&&x| x <= m).count() as f64 / n.len() as f64))
            .collect();
        println!(
            "{name:<6} {:>5} {:>6.1} {mean:>5.2} {:>4} {:>4} {:>4} {:>4} {:>5.0} | {}",
            n.len(),
            men as f64 / n.len() as f64,
            q(0.5),
            q(0.66),
            q(0.75),
            q(0.9),
            100.0 * met as f64 / n.len() as f64,
            within.join(" ")
        );
    }
}

/// What a college man's own work moves: his technique, his kicking and his
/// mental side, as his spot weighs them.
fn skills(p: &afm_engine::Player) -> f64 {
    use afm_engine::{positions::weight, training};
    let mine = Attr::ALL.into_iter().filter(|&a| training::prep::slows(training::family_of(a) as usize));
    let (sum, all) = mine.fold((0.0, 0.0), |(sum, all), a| {
        let w = weight(p.position, a);
        (sum + w * p.attributes.get(a), all + w)
    });
    sum / f64::max(all, 1e-9)
}

/// `grades_check hours`.
fn hours(file: &str, rule: &str, after: u32) {
    let mut w = afm_engine::save::open_world(std::path::Path::new(file)).expect("read the world");
    w.options.engine_from = Some(2100);
    afm_engine::debug::hs_stand_in(&mut w);
    if rule == "open" {
        afm_engine::debug::open_career(&mut w);
    }
    while (w.today.month(), w.today.day()) != (6, 1) {
        w.advance_day();
    }
    // Skills on 1 June, class weeks and hours, by man.
    let mut men: BTreeMap<u32, (f64, u32, f64)> = w
        .people
        .iter()
        .filter(|p| p.stage == Stage::College)
        .map(|p| (p.player.id, (skills(&p.player), 0, 0.0)))
        .collect();
    let gains = |w: &World, men: &BTreeMap<u32, (f64, u32, f64)>, when: &str| {
        let mut by: BTreeMap<(String, &str), [f64; 4]> = BTreeMap::new();
        for p in w.people.iter().filter(|p| p.stage == Stage::College) {
            let (Some(c), Some(&(then, weeks, took))) = (p.college, men.get(&p.player.id)) else { continue };
            let gain = skills(&p.player) - then;
            let kind = match weeks {
                0 => "none",
                1..=4 => "one session",
                _ => "both",
            };
            for k in [kind, "everybody"] {
                let r = by.entry((format!("{:?}", w.programs[c].division), k)).or_default();
                for (x, y) in r.iter_mut().zip([1.0, gain, gain * gain, took]) {
                    *x += y;
                }
            }
        }
        println!("\n{when}, {:?}: skill points since 1 June by summer class", w.today);
        for ((level, kind), [n, sum, sq, took]) in by {
            let (mean, h) = (sum / n, took / n);
            let se = ((sq / n - mean * mean).max(0.0) / n).sqrt();
            println!("  {level:5} {kind:12} {n:6.0} men  {mean:+.4} (se {se:.4})  {h:5.0} hours of class");
        }
    };
    while (w.today.month(), w.today.day()) != (8, 1) {
        w.advance_day();
        if w.today.weekday() == afm_engine::calendar::Weekday::Tue {
            let monday = w.today.add(-1);
            for p in w.people.iter().filter(|p| p.stage == Stage::College) {
                let (Some(c), Some(m)) = (p.college, men.get_mut(&p.player.id)) else { continue };
                let h = afm_engine::training::study::class_hours(p, &w.programs[c], monday);
                (m.1, m.2) = (m.1 + u32::from(h > 0.0), m.2 + h);
            }
        }
    }
    println!("{file}, {rule}, AFM_SUMMER_HOURS {:?}", std::env::var("AFM_SUMMER_HOURS"));
    gains(&w, &men, "Fall camp");
    if after > 0 {
        for _ in 0..after {
            w.advance_day();
        }
        gains(&w, &men, "Later");
    }
}
