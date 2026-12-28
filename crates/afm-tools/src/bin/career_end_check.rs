//! College careers an injury ends, against real (`world/career_end.rs`):
//! plays a world on day by day, college games on the engine, and counts
//! every college injury with its chance to end the career, then the careers
//! that ended: by division a school a year, by injury, by role, by month,
//! with examples. Also the injuries by how long they keep men out, college
//! and high school (surgery), the men out for the season as rosters are
//! handed in (20 September) and the clubs' medicals (10 April).
//! Real: WSJ 2010 found at least 25 medical scholarships in three years at
//! 12 SEC football programs, 12 of them Alabama's (0.7 a school a year, a
//! floor); 82% of Division I football players came back from an ACL, 95% of
//! starters, 88% of the rotation and 73% of those who rarely played
//! (Daruwalla 2014, seniors counted among those who didn't); 2.9% of 1,832
//! concussed college athletes were medically disqualified (CARE 2020).
//! Usage: career_end_check <world file | new:<scale>:<history years>:<seed>> <days> [file to keep the new world in]
//! `AFM_ENDS_ROWS=<csv>` writes every college injury weighed.

use afm_engine::same::Same;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use afm_engine::game::sim::InjuryKind;
use afm_engine::player::PlayingTime;
use afm_engine::world::{Stage, World, WorldOptions, career_end};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t = Instant::now();
    let mut w = if let Some(spec) = args[1].strip_prefix("new:") {
        let v: Vec<f64> = spec.split(':').map(|x| x.parse().expect("new:<scale>:<years>:<seed>")).collect();
        World::new(WorldOptions {
            scale: v[0],
            history_years: v[1] as u32,
            seed: v[2] as u32,
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        })
    } else {
        afm_engine::save::read_world(Path::new(&args[1])).expect("read the world")
    };
    if let Some(out) = args.get(3) {
        afm_engine::save::write_world(&w, Path::new(out), "career_end_check", "career_end_check", None)
            .expect("write the world");
    }
    w.options.engine_from = None;
    eprintln!("ready in {:.0} s, {:?}", t.elapsed().as_secs_f64(), w.today);
    let days: u32 = args[2].parse().expect("days");
    let start = w.today;
    // Injuries seen, and the chance summed: by kind, by division, by role
    // (the ACLs) and by concussions before.
    let mut kinds: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
    let mut divs: BTreeMap<String, [f64; 4]> = BTreeMap::new();
    let mut acls: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    let mut heads: BTreeMap<u8, [f64; 2]> = BTreeMap::new();
    let mut seen: BTreeMap<u32, afm_engine::calendar::Date> = BTreeMap::new();
    for p in &w.programs {
        divs.entry(format!("{:?}", p.division)).or_default()[0] += 1.0;
    }
    // Every injury by level, year and kind: how many, and how many keep him
    // out three, six, twelve and thirty weeks or more.
    let mut lengths: BTreeMap<(String, i32, &str), [f64; 5]> = BTreeMap::new();
    let schools = |w: &World, high: bool, d: &str| -> f64 {
        if high {
            w.high_schools.len() as f64
        } else {
            w.programs.iter().filter(|p| format!("{:?}", p.division) == d).count() as f64
        }
    };
    // Every case as it is weighed, for sizing `chance` without another world.
    let mut rows = std::env::var("AFM_ENDS_ROWS").ok().map(|p| std::fs::File::create(p).expect("the rows' file"));
    for k in 0..days {
        w.advance_day();
        // The rosters handed in, read once the season is under way.
        if (w.today.month(), w.today.parts().2) == (9, 20) {
            for d in ["FBS", "FCS"] {
                let v: Vec<usize> = w
                    .programs
                    .iter()
                    .filter(|p| format!("{:?}", p.division) == d && p.submitted.season == w.today.parts().0)
                    .map(|p| p.submitted.exempt.len())
                    .collect();
                let n = v.iter().sum::<usize>() as f64;
                println!(
                    "PLACES {} {d}: {} rosters handed in, {n} men out for the season, {:.2} a school",
                    w.today.parts().0,
                    v.len(),
                    n / v.len().max(1) as f64
                );
            }
        }
        // The combine's medicals: what a typical club's doctors make of its
        // invitees (`scouts::medical_cost`'s misread at an average staff).
        if (w.today.month(), w.today.parts().2) == (4, 10) {
            let truth = |p: &afm_engine::world::Person| {
                let major = afm_engine::player::DevelopmentEvent::MajorInjury;
                let majors = p.player.history.iter().filter(|r| r.events.has(major)).count() as f64;
                (afm_engine::world::scouting::file::medical_truth(p), majors)
            };
            let invited = w.people.iter().filter(|p| p.stage == Stage::Declared && p.cal.combine_invite);
            medicals(w.today.parts().0, "the combine's men", &invited.map(truth).collect::<Vec<_>>());
            // A small world invites a handful: every FBS starter and rotation
            // man in his third year or later, as if he were examined.
            let old = w.people.iter().filter(|p| {
                p.stage == Stage::College
                    && p.college.is_some_and(|j| format!("{:?}", w.programs[j].division) == "FBS")
                    && matches!(p.last_role, Some(PlayingTime::Starter | PlayingTime::Rotation))
                    && p.player.history.iter().filter(|r| r.level.is_college()).count() >= 3
            });
            medicals(w.today.parts().0, "FBS men who play, third year on", &old.map(truth).collect::<Vec<_>>());
        }
        for (&id, h) in &w.training.healing {
            if h.from < start || seen.get(&id) == Some(&h.from) {
                continue;
            }
            seen.insert(id, h.from);
            let Some(i) = w.person_at(id) else { continue };
            let p = &w.people[i];
            let level = match (p.stage, p.college) {
                (Stage::College, Some(j)) => format!("{:?}", w.programs[j].division),
                (Stage::HighSchool, _) => "HS".to_string(),
                _ => continue,
            };
            let weeks = h.from.days_to(h.back) as f64 / 7.0;
            let v = lengths.entry((level, h.from.parts().0, h.kind.name())).or_default();
            for (n, from) in v.iter_mut().zip([0.0, 3.0, 6.0, 12.0, 30.0]) {
                *n += (weeks >= from) as u8 as f64;
            }
            let (Stage::College, Some(j)) = (p.stage, p.college) else { continue };
            let c = career_end::case(&w, i, h);
            let x = career_end::chance(&c);
            if let Some(f) = rows.as_mut() {
                let role = c.role.map(|r| format!("{r:?}")).unwrap_or_default();
                let div = format!("{:?}", w.programs[j].division);
                writeln!(
                    f,
                    "{div},{:?},{:.2},{},{},{},{role},{:.1},{}",
                    h.kind,
                    c.weeks,
                    c.heads,
                    c.again,
                    c.majors,
                    c.love,
                    h.from.parts().0
                )
                .expect("write a row");
            }
            let add = |v: &mut [f64; 2]| {
                v[0] += 1.0;
                v[1] += x;
            };
            add(kinds.entry(h.kind.name()).or_default());
            if h.kind == InjuryKind::Acl {
                add(acls.entry(format!("{:?}", c.role)).or_default());
            }
            if h.kind == InjuryKind::Concussion {
                add(heads.entry(c.heads).or_default());
            }
            let v = divs.entry(format!("{:?}", w.programs[j].division)).or_default();
            v[1] += 1.0;
            v[2] += x;
        }
        if k % 30 == 29 {
            eprintln!("day {} {:?} {:.0} s", k + 1, w.today, t.elapsed().as_secs_f64());
        }
    }
    let years = days as f64 / 365.0;
    let ended: Vec<_> = w.training.ends.ended.iter().filter(|e| e.date >= start).collect();
    for e in &ended {
        divs.get_mut(&format!("{:?}", w.programs[e.program as usize].division)).unwrap()[3] += 1.0;
    }
    println!("DIVISION   schools, injuries a school a year, expected ends, careers ended");
    for (d, v) in &divs {
        println!(
            "{d:8} {:4} {:6.1} {:6.2} {:6.2}",
            v[0],
            v[1] / v[0] / years,
            v[2] / v[0] / years,
            v[3] / v[0] / years
        );
    }
    println!("LENGTHS a school a year: injuries, 3 weeks or more, 6, 12, 30");
    let first = start.parts().0;
    let mut totals: BTreeMap<(String, i32), [f64; 5]> = BTreeMap::new();
    let mut by_kind: BTreeMap<(String, &str), [f64; 5]> = BTreeMap::new();
    for ((level, year, kind), v) in &lengths {
        for (k, n) in v.iter().enumerate() {
            totals.entry((level.clone(), *year)).or_default()[k] += n;
            by_kind.entry((level.clone(), kind)).or_default()[k] += n;
        }
    }
    for ((level, year), v) in &totals {
        let n = schools(&w, level == "HS", level);
        println!("{level:6} {year} all                {}", v.map(|x| format!("{:7.3}", x / n)).join(" "));
    }
    for ((level, kind), v) in &by_kind {
        let n = schools(&w, level == "HS", level) * years;
        println!("{level:6} {first}+ {kind:18} {}", v.map(|x| format!("{:7.3}", x / n)).join(" "));
    }
    println!("INJURY     seen, mean chance to end it, expected ends, ended");
    for (k, v) in &kinds {
        let n = ended.iter().filter(|e| e.kind.name() == *k).count();
        println!("{k:22} {:6} {:6.3} {:6.1} {n:4}", v[0], v[1] / v[0], v[1]);
    }
    println!("ACL BY ROLE {:?}", acls.iter().map(|(k, v)| (k, v[0], v[1] / v[0])).collect::<Vec<_>>());
    println!("CONCUSSIONS BEFORE {:?}", heads.iter().map(|(k, v)| (k, v[0], v[1] / v[0])).collect::<Vec<_>>());
    let mut months: BTreeMap<u32, u32> = BTreeMap::new();
    for e in &ended {
        *months.entry(e.date.month()).or_default() += 1;
    }
    println!("ENDED {} by month {months:?}, waiting {}", ended.len(), w.training.ends.pending.len());
    println!("doctors {}", ended.iter().filter(|e| e.doctors).count());
    // The latest ones: a man out of football is dropped from the world within the year.
    for e in ended.iter().rev().take(30) {
        let Some(i) = w.person_at(e.id) else { continue };
        let (p, prog) = (&w.people[i], &w.programs[e.program as usize]);
        let note = p.notes.last().map(|n| format!("{n:?}")).unwrap_or_default();
        println!("{:?} {} {} ({}, {:?}): {note}", e.date, p.name, p.player.position, prog.real_name, p.last_role);
    }
}

/// What a typical club's doctors make of these men (each one's
/// `file::medical_truth` and major injuries), by their misread of an
/// examined man (0.35 of a grade point).
fn medicals(year: i32, who: &str, men: &[(f64, f64)]) {
    let n = men.len().max(1) as f64;
    let past = |line: f64| {
        let over = |t: f64| (0..99).filter(|&k| t + 0.35 * normal((k as f64 + 0.5) / 99.0) >= line).count() as f64;
        men.iter().map(|x| over(x.0) / 99.0).sum::<f64>() / n * 100.0
    };
    println!(
        "MEDICALS {year} {who}: {}, a club fails {:.2}%, has a major concern on {:.2}% and a minor one or worse on {:.2}%, major injuries a man {:.3}",
        men.len(),
        past(2.4),
        past(1.4),
        past(0.6),
        men.iter().map(|x| x.1).sum::<f64>() / n
    );
}

/// The standard normal at a share of its draws below it.
fn normal(q: f64) -> f64 {
    let (mut lo, mut hi) = (-6.0f64, 6.0f64);
    // Its running total by steps, close enough for a read-out.
    let below = |x: f64| {
        let t = 1.0 / (1.0 + 0.2316419 * x.abs());
        let d = (-x * x / 2.0).same_exp() / (2.0 * std::f64::consts::PI).sqrt();
        let up = d * t * (0.31938153 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
        if x >= 0.0 { 1.0 - up } else { up }
    };
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if below(mid) < q { lo = mid } else { hi = mid }
    }
    (lo + hi) / 2.0
}
