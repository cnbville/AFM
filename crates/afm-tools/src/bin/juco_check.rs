//! Junior college men followed through a year: who moves up to a four-year
//! school, who plays on and who leaves football, beside real rosters.
//! A world plays on, its games on the stand-in. On 1 December (and on the
//! first day, when the world starts in January) every man on a junior
//! college roster is written down; on 1 September he is found again. Then
//! each level's rosters are read: how many of its men came through a junior
//! college, how old its men are, and who the new men are. On the first of
//! each month it prints how far each level's next class has come: the men a
//! school with a word given or a letter signed.
//!
//! Usage: juco_check <world file> [last day YYYY-MM-DD] [world file to write on the last day]
//!
//! Real: 8.3% of FBS and 8.0% of FCS men in 2020-21 came from a two-year
//! college (NCAA research, transfer composition of Division I teams); 126
//! junior college programs have about 3,600 former men on four-year rosters,
//! 39% in Division I, 39% in Division II, 17% in the NAIA and 5% in Division
//! III (Pathley, 2026; a floor, since many rosters name no last school); a
//! program sends 11 to 40 men up a year.

use std::collections::BTreeMap;
use std::path::Path;

use afm_engine::calendar::Date;
use afm_engine::world::data::Division;
use afm_engine::world::{Person, Stage, World};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const LEVELS: [Division; 6] =
    [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO];

fn level(w: &World, j: usize) -> usize {
    LEVELS.iter().position(|&d| d == w.programs[j].division).unwrap_or(5)
}

/// A man on a junior college's roster on the first day of his year.
struct Man {
    i: usize,
    id: u32,
    at: usize,
    overall: f64,
    /// Seasons of football he has used, the one in play counted.
    used: u32,
    /// Falls since he came out of high school, the last one counted.
    falls: i32,
    signed: Option<(Date, usize)>,
}

fn cohort(w: &World) -> Vec<Man> {
    let fall = if w.today.month() >= 8 { w.today.year() } else { w.today.year() - 1 };
    w.people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.stage == Stage::College)
        .filter_map(|(i, p)| {
            let at = p.college.filter(|&j| w.programs[j].division == Division::JUCO)?;
            Some(Man {
                i,
                id: p.player.id,
                at,
                overall: p.player.overall(),
                used: p.college_seasons + p.cal.count_pending as u32,
                falls: fall - p.class_of + 1,
                signed: p.cal.signed.map(|s| (w.today, s.program)),
            })
        })
        .collect()
}

/// What a man's last line says of why he is out of football.
fn why(p: &Person) -> String {
    let s: String = p.notes.last().map_or("no line", String::as_str).chars().filter(|c| !c.is_ascii_digit()).collect();
    s.chars().take(60).collect()
}

fn percent(n: usize, of: usize) -> f64 {
    100.0 * n as f64 / of.max(1) as f64
}

/// Where each man stands in the people list now: the list is packed after
/// signing day, so a place kept from the fall names somebody else.
fn found(w: &World, men: &mut [Man]) {
    let at: std::collections::HashMap<u32, usize> =
        w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    for m in men {
        m.i = at.get(&m.id).copied().unwrap_or(usize::MAX);
    }
}

/// The man himself, if the world still keeps him.
fn person<'a>(w: &'a World, m: &Man) -> Option<&'a Person> {
    w.people.get(m.i).filter(|p| p.player.id == m.id)
}

/// Whether a man belongs to one of the report's groups.
type Group = fn(&Man) -> bool;

fn report(w: &World, men: &[Man]) {
    println!("\n== junior college men a year on, {:?} ==", w.today.parts());
    let groups: [(&str, Group); 5] = [
        ("one season used", |m| m.used == 1),
        ("two seasons used", |m| m.used >= 2),
        ("none used", |m| m.used == 0),
        ("two falls out of high school", |m| m.falls == 2),
        ("three or more falls out", |m| m.falls >= 3),
    ];
    for (name, of) in groups {
        let list: Vec<&Man> = men.iter().filter(|m| of(m)).collect();
        let mut to = [0usize; 6];
        let (mut stayed, mut gone) = (0usize, 0usize);
        let mut lines: BTreeMap<String, usize> = BTreeMap::new();
        for m in &list {
            let Some(p) = person(w, m).filter(|p| p.stage == Stage::College) else {
                gone += 1;
                *lines.entry(person(w, m).map_or("gone from the file".into(), why)).or_default() += 1;
                continue;
            };
            match p.college {
                Some(j) if level(w, j) < 5 => to[level(w, j)] += 1,
                _ => stayed += 1,
            }
        }
        let n = list.len();
        let up: usize = to.iter().sum();
        println!(
            "{name}: {n} men; moved up {up} ({:.0}%): FBS {}, FCS {}, D2 {}, NAIA {}, D3 {}; still at a junior college {stayed} ({:.0}%); out of football {gone} ({:.0}%)",
            percent(up, n),
            to[0],
            to[1],
            to[2],
            to[3],
            to[4],
            percent(stayed, n),
            percent(gone, n)
        );
        let mut lines: Vec<(String, usize)> = lines.into_iter().collect();
        lines.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (line, k) in lines.iter().take(6) {
            println!("      {k} {line}");
        }
    }
    // The second-year men by how good they are.
    println!("two seasons used, by rating: men, moved up, out of football");
    for lo in [0.0, 36.0, 40.0, 44.0, 48.0, 52.0, 56.0, 60.0] {
        let hi = if lo == 0.0 {
            36.0
        } else if lo == 60.0 {
            200.0
        } else {
            lo + 4.0
        };
        let list: Vec<&Man> = men.iter().filter(|m| m.used >= 2 && m.overall >= lo && m.overall < hi).collect();
        let college = |m: &Man| person(w, m).filter(|p| p.stage == Stage::College).and_then(|p| p.college);
        let up = list.iter().filter(|m| college(m).is_some_and(|j| level(w, j) < 5)).count();
        let out = list.iter().filter(|m| college(m).is_none()).count();
        println!(
            "  {lo:.0} to {hi:.0}: {} men, {:.0}% up, {:.0}% out",
            list.len(),
            percent(up, list.len()),
            percent(out, list.len())
        );
    }
    // When they signed.
    let mut by_month: BTreeMap<(i32, u32), [usize; 6]> = BTreeMap::new();
    for m in men {
        if let Some((d, j)) = m.signed {
            by_month.entry((d.year(), d.month())).or_default()[level(w, j)] += 1;
        }
    }
    println!("signings by month (FBS, FCS, D2, NAIA, D3): {by_month:?}");
    // What a program sends up a year.
    let mut sent: BTreeMap<usize, [usize; 2]> = BTreeMap::new();
    for m in men {
        let up = person(w, m).is_some_and(|p| p.stage == Stage::College && p.college.is_some_and(|j| level(w, j) < 5));
        let e = sent.entry(m.at).or_default();
        e[0] += 1;
        e[1] += up as usize;
    }
    let mut v: Vec<usize> = sent.values().map(|x| x[1]).collect();
    v.sort_unstable();
    if !v.is_empty() {
        println!(
            "{} programs; men sent up a program: middle {}, lowest tenth {}, highest tenth {}, most {}",
            v.len(),
            v[v.len() / 2],
            v[v.len() / 10],
            v[v.len() * 9 / 10],
            v[v.len() - 1]
        );
    }
}

fn rosters(w: &World, before: &std::collections::HashMap<u32, usize>) {
    println!(
        "rosters on {:?}: men a team, falls out of high school 1/2/3/4/5+, share who came through a junior college, new men a team (high school, junior college, four-year) with their mean rating",
        w.today.parts()
    );
    let year = w.year;
    for (l, d) in LEVELS.iter().enumerate() {
        let (mut teams, mut men, mut juco) = (0usize, 0usize, 0usize);
        let mut falls = [0usize; 5];
        let mut new = [(0usize, 0.0f64); 3];
        for (j, prog) in w.programs.iter().enumerate() {
            if prog.division != *d || !prog.plays(year) {
                continue;
            }
            teams += 1;
            for &i in &prog.roster {
                let p = &w.people[i];
                if p.stage != Stage::College {
                    continue;
                }
                men += 1;
                falls[(year - p.class_of).clamp(0, 4) as usize] += 1;
                let came = p.path.iter().any(|&c| c != j && w.programs[c].division == Division::JUCO);
                juco += came as usize;
                if before.get(&p.player.id) != Some(&j) {
                    let last = p.path.iter().rev().find(|&&c| c != j).copied();
                    let k = match last {
                        None => 0,
                        Some(c) if w.programs[c].division == Division::JUCO => 1,
                        Some(_) => 2,
                    };
                    new[k].0 += 1;
                    new[k].1 += p.player.overall();
                }
            }
        }
        let t = teams.max(1) as f64;
        let share = |k: usize| percent(falls[k], men);
        let row: Vec<String> =
            new.iter().map(|x| format!("{:.1} ({:.1})", x.0 as f64 / t, x.1 / x.0.max(1) as f64)).collect();
        println!(
            "  {:5} {teams} teams, {:.1} men; {:.0}/{:.0}/{:.0}/{:.0}/{:.0}%; {:.1}% through a junior college; new {}",
            LEVELS[l].name(),
            men as f64 / t,
            share(0),
            share(1),
            share(2),
            share(3),
            share(4),
            percent(juco, men),
            row.join(", ")
        );
    }
}

/// How far each level's high school class of `class` has come: men a school
/// who have given one their word, and who have signed, with the junior
/// college men signed beside them and still to enroll.
fn class_so_far(w: &World, class: i32) {
    let mut teams = [0usize; 6];
    for (j, prog) in w.programs.iter().enumerate() {
        teams[level(w, j)] += prog.plays(w.year) as usize;
    }
    let mut n = [[0usize; 3]; 6];
    let mut open = 0usize;
    for p in &w.people {
        match (p.stage, p.cal.signed, p.cal.commit) {
            (Stage::HighSchool, Some(s), _) if p.class_of == class => n[level(w, s.program)][1] += 1,
            (Stage::HighSchool, None, Some(c)) if p.class_of == class => n[level(w, c.0)][0] += 1,
            (Stage::HighSchool, None, None) if p.class_of == class => open += p.cal.late as usize,
            (Stage::College, Some(s), _) if p.college != Some(s.program) => n[level(w, s.program)][2] += 1,
            _ => {}
        }
    }
    let row: Vec<String> = (0..6)
        .map(|l| {
            let a = |k: usize| n[l][k] as f64 / teams[l].max(1) as f64;
            format!("{} {:.1}+{:.1} ({:.1})", LEVELS[l].name(), a(0), a(1), a(2))
        })
        .collect();
    println!(
        "class of {class} on {:?}, men a school committed+signed (junior college men signed): {}; {open} still looking",
        w.today.parts(),
        row.join(", ")
    );
}

fn on_rosters(w: &World) -> std::collections::HashMap<u32, usize> {
    w.people.iter().filter(|p| p.stage == Stage::College).filter_map(|p| p.college.map(|j| (p.player.id, j))).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    w.options.engine_from = Some(2100);
    // The season already dealt keeps its own mark.
    afm_engine::debug::hs_stand_in(&mut w);
    let last = args.get(2).map_or(w.today.add(365), |s| {
        let v: Vec<i32> = s.split('-').map(|x| x.parse().expect("YYYY-MM-DD")).collect();
        Date::ymd(v[0], v[1] as u32, v[2] as u32)
    });
    eprintln!("read {:?} in {:.0} s, {:?}", args[1], t.elapsed().as_secs_f64(), w.today.parts());
    let mut men: Vec<Man> = if w.today.month() <= 2 { cohort(&w) } else { Vec::new() };
    let mut before = on_rosters(&w);
    rosters(&w, &before);
    while w.today < last {
        w.advance_day();
        let (m, d) = (w.today.month(), w.today.day());
        if m == 12 && d == 1 {
            men = cohort(&w);
        }
        if men.iter().any(|x| x.i != usize::MAX && person(&w, x).is_none()) {
            found(&w, &mut men);
        }
        let today = w.today;
        for x in men.iter_mut().filter(|x| x.signed.is_none()) {
            let Some(p) = person(&w, x) else { continue };
            if let Some(s) = p.cal.signed.filter(|s| p.college != Some(s.program)) {
                x.signed = Some((today, s.program));
            }
        }
        if m == 9 && d == 1 {
            if !men.is_empty() {
                report(&w, &men);
            }
            rosters(&w, &before);
            before = on_rosters(&w);
        }
        // The class signing next through its senior year, and from March to
        // June the one behind it too.
        if d == 1 || w.today == afm_engine::calendar::anchors::signing_day(w.today.year() - 1).add(1) {
            let y = w.today.year();
            if m <= 6 {
                class_so_far(&w, y);
            }
            if m >= 3 {
                class_so_far(&w, y + 1);
            }
        }
        if d == 1 {
            eprintln!("{:?} {:.0} s", w.today.parts(), t.elapsed().as_secs_f64());
        }
    }
    if let Some(out) = args.get(3) {
        afm_engine::save::write_world(&w, Path::new(out), "local", "", None).expect("write the world");
    }
}
