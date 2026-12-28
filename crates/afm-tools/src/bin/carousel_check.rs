//! The coaching carousel against real (minor bugs 124, 127, 128, 129 and
//! 148): builds a world and measures what the book's Coaches, World N40 and
//! High school C26 pages measure, without writing a world file or a book.
//! - FBS head coaches (124): new head coaches a season, the median finished
//!   run, the share lasting five seasons, the share who held two FBS jobs.
//! - Who the head coaches are (127, 148): NFL head coaches of color and
//!   Black FBS head coaches, each season and at the end.
//! - Overlapping head jobs (128): pairs of a coach's head jobs that overlap
//!   by more than the move's season (the book's `S7.no_overlap`).
//! - High school champions (129): how often a school starts the season after
//!   a state title with a new head coach, and the schools that change most.
//! - The pipeline (252, 243, 244): where FBS on-field hires since 2016 came
//!   from (off-field posts, FBS, FCS, smaller, high school) with their Black
//!   share, who a search can call now, where let-go FBS assistants went
//!   next, and where the NFL's head coaches and coordinators of 2003-18 came
//!   from, with the head coaches' tenure by color.
//! - Standing (PR 953) and its words by place (`staff::place`): standing by
//!   level and job, the words as the trade and each man's own level read
//!   him, and the trade's best by name.
//!
//! - FBS head jobs by cycle (`head_jobs`): why they opened, by season in the
//!   job, where the new men came from, and the men on FBS staffs whose first
//!   job in coaching it is.
//!
//! Usage: carousel_check [history_years] [seed] [scale] [future]
//! (`AFM_ENGINE_FROM=2100` keeps the history on the stand-in, for speed), or
//! carousel_check world <world file> [days] [first cycle] [last cycle] [out]
//! for a world file, played on first with `days` (stand-in games) and
//! written with `out`: the head jobs by cycle only.

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Instant;

use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::data::Division;
use afm_engine::world::ethnicity::Ethnicity;
use afm_engine::world::{World, WorldOptions};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("world") {
        return on_file(&a[2..]);
    }
    let n = |k: usize, d: f64| a.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (years, seed, scale, future) = (n(1, 30.0) as u32, n(2, 2026.0) as u32, n(3, 1.0), n(4, 0.0) as u32);
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<i64>().ok());
    let d = WorldOptions::default();
    let opts = WorldOptions {
        seed,
        history_years: years,
        scale,
        engine_from: env("AFM_ENGINE_FROM").map(|y| y as i32).or(d.engine_from),
        hs_engine_years: env("AFM_HS_YEARS").map(|n| n as u32).or(d.hs_engine_years),
        ..d
    };
    let t = Instant::now();
    let mut w = World::new_logged(opts, None, |w, _| {
        eprintln!("season {} done, {:.0}s", w.year - 1, t.elapsed().as_secs_f64());
        true
    })
    .expect("never stopped");
    for _ in 0..future {
        w.advance_year();
    }
    println!("world: seed {seed}, {years} years, scale {scale}, +{future}, built in {:.0}s", t.elapsed().as_secs_f64());
    if let Ok(path) = std::env::var("AFM_COACH_CSV") {
        coach_csv(&w, &path);
    }
    formers(&w);
    fbs_turnover(&w);
    head_jobs(&w, 2016, w.year - 1);
    holdovers(&w);
    who(&w);
    overlaps(&w);
    champions(&w);
    standing(&w);
    places(&w);
}

/// `carousel_check world`: a world file played on, then its FBS head jobs.
fn on_file(a: &[String]) {
    let path = |i: usize| a.get(i).map(std::path::Path::new);
    let mut w = afm_engine::save::read_world(path(0).expect("a world file")).expect("read the world");
    let n = |i: usize| a.get(i).and_then(|x| x.parse::<i32>().ok());
    let days = n(1).unwrap_or(0);
    // `AFM_LUCK=k` plays the same days on other luck: every draw keyed on the
    // world's seed changes, and with it the shared stream's order.
    if let Some(k) = std::env::var("AFM_LUCK").ok().and_then(|v| v.parse::<u32>().ok()) {
        w.options.seed = w.options.seed.wrapping_add(k.wrapping_mul(7919));
    }
    if days > 0 {
        w.options.engine_from = Some(2100);
        // A season already open in the file set its games when it opened.
        afm_engine::debug::hs_stand_in(&mut w);
        let t = Instant::now();
        for d in 0..days {
            w.advance_day();
            if d % 30 == 29 {
                eprintln!("{:?}, {:.0} s", w.today, t.elapsed().as_secs_f64());
            }
        }
        if let Some(out) = path(4) {
            afm_engine::save::write_world(&w, out, "carousel_check", "carousel_check", None).expect("write the world");
        }
    }
    println!("world: seed {}, scale {}, standing {:?}", w.options.seed, w.options.scale, w.today);
    let last = n(3).unwrap_or(w.year - 1);
    let first = n(2).unwrap_or(last - 9);
    head_jobs(&w, first, last);
    lower_jobs(&w, first, last);
}

/// A program's division in a season (its real past where it differs).
fn division(w: &World, p: usize, year: i32) -> Option<Division> {
    let prog = &w.programs[p];
    match prog.history.iter().find(|h| (h.0..=h.1).contains(&year)) {
        Some(h) => h.2,
        None => Some(prog.division),
    }
}

fn pct(x: usize, of: usize) -> f64 {
    100.0 * x as f64 / of.max(1) as f64
}

/// Head coaches below the FBS who left for another job, by cycle span: of
/// all, after their first season in the job and after later ones, with the
/// real shares of team seasons (`coach_changes_lower.json`, 2010-2025).
fn lower_jobs(w: &World, y0: i32, y1: i32) {
    // Man-seasons and leavers, first season and later.
    let mut by: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    let name = |e: Employer, y: i32| match e {
        Employer::College(p) => match division(w, p, y) {
            Some(Division::FCS) => Some("FCS"),
            Some(Division::D2) => Some("Division II"),
            Some(Division::D3) => Some("Division III"),
            Some(Division::NAIA) => Some("NAIA"),
            Some(Division::JUCO) => Some("junior college"),
            _ => None,
        },
        _ => None,
    };
    for co in &w.coaches {
        let mut s: Vec<(Employer, Role, i32, i32, &str)> =
            co.history.iter().map(|h| (h.employer, h.role, h.from, h.to, h.ended)).collect();
        s.extend(co.job.map(|j| (j.employer, j.role, j.since, i32::MAX, "")));
        for (e, r, a, z, ended) in s {
            if r != Role::HeadCoach || ended.contains("interim") {
                continue;
            }
            for y in (a + 1).max(y0)..=z.min(y1) {
                let Some(d) = name(e, y) else { continue };
                let x = by.entry(d).or_default();
                let later = usize::from(y - a > 1);
                x[later] += 1;
                x[2 + later] += usize::from(y == z && ended == "left for another job");
            }
        }
    }
    let real = [("FCS", 5.3), ("Division II", 6.9), ("Division III", 3.6), ("NAIA", 5.6), ("junior college", f64::NAN)];
    let cells: Vec<String> = real
        .iter()
        .filter_map(|&(d, r)| {
            let x = by.get(d)?;
            let real = if r.is_nan() { "no real count".to_string() } else { format!("real {r}%") };
            Some(format!(
                "{d} {:.1}% ({real}; after one season {:.1}%, later {:.1}%)",
                pct(x[2] + x[3], x[0] + x[1]),
                pct(x[2], x[0]),
                pct(x[3], x[1])
            ))
        })
        .collect();
    println!("\nHead coaches below the FBS who left for another job, a season, cycles {y0}-{y1}: {}", cells.join("; "));
}

/// The size of a step from one FBS head job to another after season `y`, by
/// the conferences the two programs played in: power or group.
fn step(w: &World, from: Employer, to: Employer, y: i32) -> &'static str {
    let power = |e: Employer, y: i32| matches!(e, Employer::College(p) if w.programs[p].power_conference(y));
    match (power(from, y), power(to, y + 1)) {
        (false, true) => "group to power",
        (true, true) => "power to power",
        (false, false) => "group to group",
        (true, false) => "power to group",
    }
}

/// FBS head jobs by carousel cycle (the season the change follows; a hire
/// in January 2026 is cycle 2025's), `y0` to `y1`. Real, from
/// `coach_firings.json`'s 392 changes of 2010-2025 without the interims
/// replaced: 24.75 a cycle (13.3 forced out, 6.1 to another FBS head job,
/// 0.4 to an NFL one, 0.9 to an assistant's, 2.4 resigned, 1.4 retired), and
/// what became of 362 men after each of their seasons in the job. Hires,
/// 2021-2025 (`coach_moves.json`): 49% head coaches, 37% assistants, 5% from
/// the NFL, 9.2% the school's own; 2010-2025 14% its own
/// (`head_coach_promotions.json`).
fn head_jobs(w: &World, y0: i32, y1: i32) {
    let fbs = |e: Employer, y: i32| matches!(e, Employer::College(p) if division(w, p, y) == Some(Division::FBS));
    let cycles = f64::from(y1 - y0 + 1);
    println!("\nFBS head jobs, cycles {y0}-{y1}");
    // Why they opened, by the season in the job he had just coached.
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_season: BTreeMap<i32, (usize, [usize; 5])> = BTreeMap::new();
    let mut per_cycle: BTreeMap<i32, [usize; 2]> = BTreeMap::new();
    // Where the new men came from, and the men new to coaching.
    let mut from: BTreeMap<String, usize> = BTreeMap::new();
    let mut hires = 0;
    let mut seats: BTreeMap<&str, usize> = BTreeMap::new();
    let mut new_men: Vec<String> = Vec::new();
    // Moves between FBS head jobs by the size of the step: (all of them,
    // after one or two seasons in the job).
    let mut steps: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    // By the school he coached, power or group, and his season there: men,
    // to a power head job, to a group one, let go, all gone.
    let mut by_school: BTreeMap<(bool, i32), [usize; 5]> = BTreeMap::new();
    // Off the same record, by the school he coached (power or group), its
    // record that season and whether it was his first: men, and those who
    // left for another FBS head job.
    let mut by_record: BTreeMap<(bool, usize, bool), [usize; 2]> = BTreeMap::new();
    let record = |e: Employer, y: i32| {
        let Employer::College(p) = e else { return None };
        let s = w.programs[p].seasons.iter().rev().find(|s| s.year == y)?;
        let share = f64::from(s.wins) / f64::from((s.wins + s.losses).max(1));
        Some([0.75, 0.65, 0.5].iter().position(|&m| share >= m).unwrap_or(3))
    };
    let power = |e: Employer, y: i32| matches!(e, Employer::College(p) if w.programs[p].power_conference(y));
    // FBS coordinators by their season in the job, and of those hired away
    // as FBS head coaches the seasons they had had it.
    let mut coordinators: BTreeMap<i32, [usize; 2]> = BTreeMap::new();
    for co in &w.coaches {
        let mut s: Vec<(Employer, Role, i32, i32, Option<&str>)> =
            co.history.iter().map(|h| (h.employer, h.role, h.from, h.to, Some(h.ended))).collect();
        s.extend(co.job.map(|j| (j.employer, j.role, j.since, i32::MAX, None)));
        for (i, &(e, r, a, z, ended)) in s.iter().enumerate() {
            if !matches!(e, Employer::College(_)) {
                continue;
            }
            if matches!(r, Role::OffensiveCoordinator | Role::DefensiveCoordinator) {
                for y in (a + 1).max(y0)..=z.min(y1) {
                    if fbs(e, y) {
                        coordinators.entry((y - a).min(5)).or_default()[0] += 1;
                    }
                }
                let next = s.get(i + 1).filter(|n| n.2 == z && n.0 != e && n.1 == Role::HeadCoach);
                if next.is_some_and(|n| (y0..=y1).contains(&z) && fbs(e, z) && fbs(n.0, z + 1)) {
                    coordinators.entry((z - a).clamp(1, 5)).or_default()[1] += 1;
                }
            }
            // His seasons in the job as an FBS head coach that fall in the span.
            if r == Role::HeadCoach && !ended.is_some_and(|x| x.contains("interim") || x.starts_with("replaced before"))
            {
                for y in (a + 1).max(y0)..=z.min(y1) {
                    if fbs(e, y) {
                        by_season.entry((y - a).min(11)).or_default().0 += 1;
                        by_school.entry((power(e, y), (y - a).min(8))).or_default()[0] += 1;
                        if let Some(r) = record(e, y) {
                            by_record.entry((power(e, y), r, y - a == 1)).or_default()[0] += 1;
                        }
                    }
                }
                if let Some(x) = ended.filter(|_| (y0..=y1).contains(&z) && fbs(e, z)) {
                    let next = s.get(i + 1).filter(|n| n.2 == z);
                    let (tag, col) = if x == "left for another job" || x.starts_with("left for") {
                        match next {
                            Some(n) if n.1 == Role::HeadCoach && fbs(n.0, z + 1) => {
                                let step = steps.entry(step(w, e, n.0, z)).or_default();
                                step[0] += 1;
                                step[1] += usize::from(z - a <= 2);
                                ("left: FBS head job", 1)
                            }
                            Some(n) if n.1 == Role::HeadCoach && matches!(n.0, Employer::Nfl(_)) => {
                                ("left: NFL head job", 2)
                            }
                            Some(_) => ("left: any other job", 3),
                            None => ("left: nothing yet", 3),
                        }
                    } else if x.starts_with("fired") || x.starts_with("not retained") || x.starts_with("not kept") {
                        (x, 0)
                    } else {
                        (x, 4)
                    };
                    let school = by_school.entry((power(e, z), (z - a).min(8))).or_default();
                    match (col, next) {
                        (1, Some(n)) => school[if power(n.0, z + 1) { 1 } else { 2 }] += 1,
                        (0, _) => school[3] += 1,
                        _ => {}
                    }
                    school[4] += 1;
                    if col == 1
                        && let Some(r) = record(e, z)
                    {
                        by_record.entry((power(e, z), r, z - a == 1)).or_default()[1] += 1;
                    }
                    *why.entry(tag.to_string()).or_default() += 1;
                    by_season.entry((z - a).clamp(0, 11)).or_default().1[col] += 1;
                    per_cycle.entry(z).or_default()[0] += 1;
                }
            }
            if !(y0..=y1).contains(&a) || !fbs(e, a + 1) {
                continue;
            }
            let prev = i.checked_sub(1).map(|k| s[k]);
            let seat = match r {
                Role::HeadCoach => "head coach",
                Role::OffensiveCoordinator => "offensive coordinator",
                Role::DefensiveCoordinator => "defensive coordinator",
                Role::PositionCoach(_) => "position coach",
            };
            *seats.entry(seat).or_default() += 1;
            // No job before this one, off-field posts included.
            if prev.is_none() && !matches!(r, Role::PositionCoach(_)) {
                let junior = co.junior.map_or("none".to_string(), |j| format!("{}-{:?}", j.since, j.until));
                let Employer::College(p) = e else { continue };
                new_men.push(format!(
                    "    {} {} ({}), {seat} of {} in cycle {a}, {} then, off-field post {junior}{}",
                    co.id,
                    co.name,
                    match co.ethnicity {
                        Ethnicity::Black => "Black",
                        Ethnicity::White => "white",
                        _ => "other",
                    },
                    w.programs[p].name(w.options.names),
                    co.age as i32 - (w.year - a),
                    if co.ex_pro { ", ex-pro" } else { "" },
                ));
            }
            if r != Role::HeadCoach {
                continue;
            }
            hires += 1;
            per_cycle.entry(a).or_default()[1] += 1;
            let level = |e: Employer, y: i32| match e {
                Employer::College(p) => match division(w, p, y) {
                    Some(Division::FBS) => "FBS",
                    Some(Division::FCS) => "FCS",
                    _ => "smaller college",
                },
                Employer::Nfl(_) => "NFL",
                Employer::HighSchool(_) => "high school",
                Employer::Other(_) => "other league",
            };
            let rung = |r: Role| match r {
                Role::HeadCoach => "head coach",
                Role::PositionCoach(_) => "position coach",
                _ => "coordinator",
            };
            let k = match prev {
                None => "new to coaching".to_string(),
                Some((pe, pr, ..)) if pe == e => format!("own staff: {}", rung(pr)),
                Some((pe, pr, _, to, x)) => {
                    let how = if to < a - 1 {
                        "out a season or more, last "
                    } else if x.is_some_and(|x| x.starts_with("left for")) {
                        ""
                    } else {
                        "let go or gone, last "
                    };
                    format!("{how}{} {}", level(pe, to), rung(pr))
                }
            };
            *from.entry(k).or_default() += 1;
        }
    }
    let list = |m: BTreeMap<String, usize>, of: f64| {
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.iter().map(|(k, n)| format!("{k} {:.1}", *n as f64 / of)).collect::<Vec<_>>().join(", ")
    };
    let each: Vec<String> = per_cycle.iter().map(|(y, n)| format!("{y} {}/{}", n[0], n[1])).collect();
    println!("  opened / filled by cycle: {}", each.join(", "));
    println!("  why they opened, a cycle (real 24.75 in all): {}", list(why, cycles));
    println!("  where the new men came from, a cycle ({:.1}): {}", hires as f64 / cycles, list(from, cycles));
    println!("  after his season in the job: men, let go, FBS head job, NFL head job, other job, the rest, all gone");
    // Real shares gone after each season, and the men still there past it.
    let real = [4.4, 13.7, 21.3, 28.3, 24.4, 33.7, 24.5, 32.4, 26.1, 25.0, 10.0];
    let real_let_go = [1.4, 7.5, 14.6, 16.6, 15.1, 18.1, 10.2, 14.7, 17.4, 6.2, 0.0];
    let real_fbs = [2.8, 4.7, 3.6, 8.6, 1.7, 9.6, 4.1, 11.8, 0.0, 12.5, 0.0];
    let (mut left, mut really) = (1.0, 1.0);
    for (k, (n, x)) in by_season {
        if k == 0 {
            println!("    before a game: {x:?}");
            continue;
        }
        let gone: usize = x.iter().sum();
        left *= 1.0 - gone as f64 / n.max(1) as f64;
        let i = (k - 1) as usize;
        really *= 1.0 - real[i] / 100.0;
        println!(
            "    {k:>2}{}: {n:>5} {:>5.1}% (real {:>4.1}) {:>5.1}% ({:>4.1}) {:>5.1}% {:>5.1}% {:>5.1}% {:>5.1}% ({:>4.1}); still there {:>3.0}% ({:>3.0})",
            if k == 11 { "+" } else { " " },
            pct(x[0], n),
            real_let_go[i],
            pct(x[1], n),
            real_fbs[i],
            pct(x[2], n),
            pct(x[3], n),
            pct(x[4], n),
            pct(gone, n),
            real[i],
            100.0 * left,
            100.0 * really,
        );
    }
    // The same for group and power schools apart (real: 757 and 711 seasons
    // of men whose start is known, 2010-2025).
    let real: [[[f64; 4]; 8]; 2] = [
        [
            [2.5, 1.0, 1.0, 4.4],
            [6.4, 0.6, 6.4, 15.6],
            [5.3, 0.0, 18.0, 27.1],
            [10.9, 4.3, 16.3, 33.7],
            [0.0, 1.8, 12.7, 27.3],
            [7.9, 2.6, 13.2, 28.9],
            [8.3, 0.0, 16.7, 37.5],
            [2.6, 5.1, 10.3, 25.6],
        ],
        [
            [1.9, 0.0, 1.9, 4.4],
            [2.0, 0.0, 8.8, 11.5],
            [1.7, 0.0, 10.8, 15.0],
            [2.1, 0.0, 16.8, 23.2],
            [1.6, 0.0, 17.2, 21.9],
            [8.9, 0.0, 22.2, 37.8],
            [0.0, 0.0, 4.0, 12.0],
            [3.6, 1.8, 14.5, 27.3],
        ],
    ];
    for (tier, name) in [(false, "group"), (true, "power")] {
        println!("  at a {name} school: season, men, to a power head job, to a group one, let go, all gone (real)");
        for k in 1..=8 {
            let x = by_school.get(&(tier, k)).copied().unwrap_or_default();
            let r = real[usize::from(tier)][(k - 1) as usize];
            let cells: Vec<String> = (0..4).map(|i| format!("{:>5.1}% ({:>4.1})", pct(x[i + 1], x[0]), r[i])).collect();
            println!("    {k:>2}{}: {:>5} {}", if k == 8 { "+" } else { " " }, x[0], cells.join(" "));
        }
    }
    // Real, 2010-2025 (Wikipedia's standings joined to the changes): how
    // often a head coach left for another FBS head job off that record,
    // after his first season and after later ones.
    let real = [
        ("group", [(23.1, 28.8), (5.3, 13.0), (4.5, 5.7), (0.9, 0.8)]),
        ("power", [(0.0, 5.1), (0.0, 7.3), (0.0, 3.1), (2.8, 1.0)]),
    ];
    println!("  to another FBS head job off the season's record, after his first season, after a later one (real)");
    for (tier, (name, real)) in [false, true].into_iter().zip(real) {
        let cells: Vec<String> = [".750 and up", ".650-.749", ".500-.649", "under .500"]
            .iter()
            .zip(real)
            .enumerate()
            .map(|(k, (share, r))| {
                let [n, m] = by_record.get(&(tier, k, true)).copied().unwrap_or_default();
                let [ln, lm] = by_record.get(&(tier, k, false)).copied().unwrap_or_default();
                format!("{share} {m}/{n} {:.1}% ({}), {lm}/{ln} {:.1}% ({})", pct(m, n), r.0, pct(lm, ln), r.1)
            })
            .collect();
        println!("    at a {name} school: {}", cells.join("; "));
    }
    // Real, 2021-22's outside assistants hired as FBS head coaches
    // (`coach_moves.json`, the 22 whose dates are given): 5 after one season
    // in the job, 9 after two, 3 after three, 5 after more.
    let (men, went) = coordinators.values().fold((0, 0), |s, x| (s.0 + x[0], s.1 + x[1]));
    let cells: Vec<String> = coordinators
        .iter()
        .map(|(k, x)| {
            let k = if *k == 5 { "5+".to_string() } else { k.to_string() };
            format!("season {k} {:.0}% of them, {:.0}% of the {went} hired", pct(x[0], men), pct(x[1], went))
        })
        .collect();
    println!(
        "  coordinators hired as FBS head coaches elsewhere (real 23% after one season, 41% two): {}",
        cells.join("; ")
    );
    // Real, 2010-2025: 97 moves, 25 of the 68 with a known start after one
    // or two seasons.
    let real_steps = [("group to power", 56), ("power to power", 24), ("group to group", 15), ("power to group", 2)];
    let moves: usize = steps.values().map(|x| x[0]).sum();
    let cells: Vec<String> = real_steps
        .iter()
        .map(|&(k, r)| {
            let [n, soon] = steps.get(k).copied().unwrap_or_default();
            format!(
                "{k} {:.1} a cycle, {:.0}% (real {:.1}, {r}%), {soon} after 1-2 seasons",
                n as f64 / cycles,
                pct(n, moves),
                f64::from(r) / 16.0
            )
        })
        .collect();
    println!("  from one FBS head job to another: {}", cells.join("; "));
    println!("  FBS seats filled, by seat: {seats:?}");
    println!("  head coaches and coordinators whose first job in coaching it was: {}", new_men.len());
    for x in new_men {
        println!("{x}");
    }
}

/// Holdovers (program fortunes item 5): after an FBS head coaching change,
/// how many of the old staff's assistants are still on the new staff, by
/// seat, for changes since 2005. Real: about two of nine or ten (of 20
/// staffs whose head coach left for a Power 5 job since 2010, five followed
/// him, two were kept; FootballScoop), fewer after a firing.
fn holdovers(w: &World) {
    let mut by: HashMap<(usize, i32), usize> = HashMap::new();
    for (p, prog) in w.programs.iter().enumerate() {
        for s in &prog.seasons {
            if let Some(c) = s.coach
                && division(w, p, s.year) == Some(Division::FBS)
            {
                by.insert((p, s.year), c);
            }
        }
    }
    // Every assistant stint at a college: (program, coordinator?, from, to).
    let now = w.year;
    let mut stints: HashMap<usize, Vec<(bool, i32, i32)>> = HashMap::new();
    for c in &w.coaches {
        let past = c.history.iter().map(|s| (s.employer, s.role, s.from, s.to));
        let cur = c.job.map(|j| (j.employer, j.role, j.since, now));
        for (e, r, from, to) in past.chain(cur) {
            if let Employer::College(p) = e
                && r != Role::HeadCoach
            {
                let coord = matches!(r, Role::OffensiveCoordinator | Role::DefensiveCoordinator);
                stints.entry(p).or_default().push((coord, from, to));
            }
        }
    }
    let (mut changes, mut coord, mut pos) = (0usize, 0usize, 0usize);
    for (&(p, y), &c) in &by {
        if y < 2005 || y >= now {
            continue;
        }
        let Some(&b) = by.get(&(p, y - 1)) else { continue };
        if b == c {
            continue;
        }
        changes += 1;
        for &(k, from, to) in stints.get(&p).map_or(&[][..], |v| &v[..]) {
            if from <= y - 2 && to >= y {
                if k { coord += 1 } else { pos += 1 }
            }
        }
    }
    let per = |n: usize| n as f64 / changes.max(1) as f64;
    println!(
        "\nholdovers after an FBS head change since 2005: {changes} changes, {:.2} coordinators and {:.2} position coaches kept a change (real about 2 of 9-10 in all)",
        per(coord),
        per(pos)
    );
}

fn fbs_turnover(w: &World) {
    // (program, year, coach) for every FBS season with a coach.
    let mut seasons: Vec<(usize, i32, usize)> = Vec::new();
    for (p, prog) in w.programs.iter().enumerate() {
        for s in &prog.seasons {
            if let Some(c) = s.coach
                && division(w, p, s.year) == Some(Division::FBS)
            {
                seasons.push((p, s.year, c));
            }
        }
    }
    let first = w.programs.iter().flat_map(|p| p.seasons.iter().map(|s| s.year)).min().unwrap_or(0);
    let last = w.programs.iter().flat_map(|p| p.seasons.iter().map(|s| s.year)).max().unwrap_or(0);
    let by: HashMap<(usize, i32), usize> = seasons.iter().map(|&(p, y, c)| ((p, y), c)).collect();
    let (mut changes, mut linked, mut changes05, mut linked05) = (0, 0, 0, 0);
    for &(p, y, c) in &seasons {
        if let Some(&b) = by.get(&(p, y - 1)) {
            linked += 1;
            changes += usize::from(b != c);
            if y >= 2005 {
                linked05 += 1;
                changes05 += usize::from(b != c);
            }
        }
    }
    // Runs: consecutive FBS seasons of one man at one program.
    let mut runs: Vec<(i32, i32)> = Vec::new();
    let mut short: BTreeMap<String, usize> = BTreeMap::new();
    let mut sorted = seasons.clone();
    sorted.sort();
    let mut i = 0;
    while i < sorted.len() {
        let (p, a, c) = sorted[i];
        let mut z = a;
        while i + 1 < sorted.len() && sorted[i + 1].0 == p && sorted[i + 1].2 == c && sorted[i + 1].1 == z + 1 {
            i += 1;
            z += 1;
        }
        runs.push((a, z));
        // How the one- and two-season runs ended.
        if z - a <= 1 && a > first && z < last {
            let co = &w.coaches[c];
            let s = co
                .history
                .iter()
                .find(|s| s.employer == Employer::College(p) && s.role == Role::HeadCoach && s.to >= z);
            let why = s.map_or("no head stint (interim)".to_string(), |s| s.ended.to_string());
            *short.entry(format!("{} season(s): {why}", z - a + 1)).or_default() += 1;
        }
        i += 1;
    }
    let mut done: Vec<i32> = runs.iter().filter(|r| r.0 > first && r.1 < last).map(|r| r.1 - r.0 + 1).collect();
    done.sort();
    let median = done.get((done.len().saturating_sub(1)) / 2).copied().unwrap_or(0);
    let early: Vec<i32> = runs.iter().filter(|r| r.0 > first && r.0 <= last - 10).map(|r| r.1 - r.0 + 1).collect();
    let five = early.iter().filter(|&&n| n >= 5).count();
    // Two FBS head jobs: every head stint and current head job at an FBS program.
    let mut jobs: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (c, co) in w.coaches.iter().enumerate() {
        for s in &co.history {
            if s.role == Role::HeadCoach
                && let Employer::College(p) = s.employer
                && division(w, p, s.to) == Some(Division::FBS)
            {
                jobs.entry(c).or_default().insert(p);
            }
        }
        if let Some(j) = co.job
            && j.role == Role::HeadCoach
            && let Employer::College(p) = j.employer
            && w.programs[p].division == Division::FBS
        {
            jobs.entry(c).or_default().insert(p);
        }
    }
    let two = jobs.values().filter(|s| s.len() >= 2).count();
    // Why FBS head jobs ended, and where a fired man went next.
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    let mut next: BTreeMap<&str, usize> = BTreeMap::new();
    for co in &w.coaches {
        for (i, s) in co.history.iter().enumerate() {
            if s.role == Role::HeadCoach
                && let Employer::College(p) = s.employer
                && division(w, p, s.to) == Some(Division::FBS)
            {
                *why.entry(s.ended.to_string()).or_default() += 1;
                if s.ended.starts_with("fired") || s.ended.starts_with("not retained") {
                    let after =
                        co.history.get(i + 1).map(|x| (x.employer, x.role)).or(co.job.map(|j| (j.employer, j.role)));
                    let k = match after {
                        None => "no job again",
                        Some((Employer::College(q), Role::HeadCoach)) if w.programs[q].division == Division::FBS => {
                            "FBS head coach"
                        }
                        Some((_, Role::HeadCoach)) => "head coach lower or elsewhere",
                        Some((Employer::College(q), _)) if w.programs[q].division == Division::FBS => "FBS assistant",
                        Some((Employer::Nfl(_), _)) => "NFL assistant",
                        Some(_) => "assistant elsewhere",
                    };
                    *next.entry(k).or_default() += 1;
                }
            }
        }
    }
    println!("\n124 FBS head coaches ({first}-{last})");
    println!(
        "  new head coach a season: {:.1}% (2005 on {:.1}%), real 17.6%",
        pct(changes, linked),
        pct(changes05, linked05)
    );
    println!("  finished runs: median {median} (n {}), real 4", done.len());
    println!("  runs lasting five seasons: {:.1}% (n {}), real 43.3%", pct(five, early.len()), early.len());
    let lasting: Vec<String> = [2, 3, 4, 6, 8]
        .iter()
        .map(|&k| format!("{k}+ {:.0}%", pct(early.iter().filter(|&&n| n >= k).count(), early.len())))
        .collect();
    println!("  lasting: {} (real 2+ 92, 3+ 80, 4+ 63, 6+ 32, 8+ 15)", lasting.join(", "));
    println!("  two or more FBS head jobs: {:.1}% of {}, real 30.2%", pct(two, jobs.len()), jobs.len());
    let total: usize = why.values().sum();
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!(
        "  why FBS head jobs ended: {}",
        why.iter().take(8).map(|(k, n)| format!("{k} {:.0}%", pct(*n, total))).collect::<Vec<_>>().join(", ")
    );
    println!("  a fired FBS head coach's next job: {next:?}");
    let mut short: Vec<_> = short.into_iter().collect();
    short.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("  short runs: {}", short.iter().take(10).map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
}

fn who(w: &World) {
    let color = |c: usize| w.coaches[c].ethnicity != Ethnicity::White;
    let black = |c: usize| w.coaches[c].ethnicity == Ethnicity::Black;
    // NFL head coaches by season (`nfl_seasons`), FBS by program season.
    let mut nfl: BTreeMap<i32, (usize, usize)> = BTreeMap::new();
    for s in &w.nfl_seasons {
        if let Some(c) = s.coach {
            let e = nfl.entry(s.year / 5 * 5).or_default();
            e.0 += usize::from(color(c));
            e.1 += 1;
        }
    }
    let mut fbs: BTreeMap<i32, (usize, usize)> = BTreeMap::new();
    for (p, prog) in w.programs.iter().enumerate() {
        for s in &prog.seasons {
            if let Some(c) = s.coach
                && division(w, p, s.year) == Some(Division::FBS)
            {
                let e = fbs.entry(s.year / 5 * 5).or_default();
                e.0 += usize::from(black(c));
                e.1 += 1;
            }
        }
    }
    println!("\n127 NFL head coaches of color, by five seasons (real 2024: 9 of 32, 28%)");
    println!("  {}", nfl.iter().map(|(y, (k, n))| format!("{y}: {:.0}%", pct(*k, *n))).collect::<Vec<_>>().join(", "));
    println!("148 Black FBS head coaches, by five seasons (real 2009 7 of 120, 2023 14 of 133, 2024 16 of 134)");
    println!("  {}", fbs.iter().map(|(y, (k, n))| format!("{y}: {:.1}%", pct(*k, *n))).collect::<Vec<_>>().join(", "));
    // Now, by level and role, the book's S1.ethnicity.
    let mut now: BTreeMap<(String, &str), (usize, usize, usize)> = BTreeMap::new();
    for (c, co) in w.coaches.iter().enumerate() {
        let Some(j) = co.job else { continue };
        let level = match j.employer {
            Employer::College(p) => format!("{:?}", w.programs[p].division),
            Employer::Nfl(_) => "NFL".into(),
            Employer::HighSchool(_) => "HS".into(),
            Employer::Other(_) => continue,
        };
        let role = match j.role {
            Role::HeadCoach => "HC",
            Role::OffensiveCoordinator => "OC",
            Role::DefensiveCoordinator => "DC",
            Role::PositionCoach(_) => "PC",
        };
        let e = now.entry((level, role)).or_default();
        e.0 += usize::from(black(c));
        e.1 += usize::from(color(c));
        e.2 += 1;
    }
    println!("  now (level role: Black, of color, n):");
    for ((l, r), (b, k, n)) in &now {
        println!("    {l} {r}: {:.1}%, {:.1}%, {n}", pct(*b, *n), pct(*k, *n));
    }
    nfl_by_season(w);
    staff_hires(w);
    sources(w);
    pools(w);
    nfl_sources(w);
    high_schools(w);
}

/// Bug 252: who an FBS position search can call now, by kind: FBS and FCS
/// position coaches, FBS juniors (graduate assistants, analysts), out of
/// work (n, mean reputation, mean teaching in his own room, mean age,
/// Black share).
fn pools(w: &World) {
    let mut by: BTreeMap<String, (f64, f64, f64, f64, f64)> = BTreeMap::new();
    for co in &w.coaches {
        if co.retired {
            continue;
        }
        let (kind, g) = match (co.job, co.junior_now()) {
            (Some(j), _) => match (j.employer, j.role) {
                (Employer::College(p), Role::PositionCoach(g)) => (format!("{:?} PC", w.programs[p].division), g),
                _ => continue,
            },
            (None, Some(j)) => match j.employer {
                Employer::College(p) => (
                    format!(
                        "{:?} {:?}{}",
                        w.programs[p].division,
                        j.post,
                        if co.history.is_empty() { "" } else { ", coached on the field before" }
                    ),
                    j.group,
                ),
                Employer::Nfl(_) => ("NFL QC".to_string(), j.group),
                _ => continue,
            },
            (None, None) if !co.history.is_empty() && co.age < 66 => ("out of work".to_string(), co.came_up),
            _ => continue,
        };
        if kind.contains("D2") || kind.contains("D3") || kind.contains("NAIA") || kind.contains("JUCO") {
            continue;
        }
        let k = by.entry(kind).or_default();
        k.0 += 1.0;
        k.1 += co.reputation;
        k.2 += afm_engine::debug::coach_ability(co).teaching[g as usize];
        k.3 += co.age as f64;
        k.4 += f64::from(u8::from(co.ethnicity == Ethnicity::Black));
    }
    println!("\n252 who a search can call now (n, reputation, teaching his room, age, Black)");
    for (k, (n, r, t, a, b)) in &by {
        println!("    {k}: {n}, {:.1}, {:.1}, {:.0}, {:.0}%", r / n, t / n, a / n, 100.0 * b / n);
    }
}

/// A coach's stints in order: his record, then the job he holds.
fn stints(w: &World, co: &afm_engine::world::coach::Coach) -> Vec<(Employer, Role, i32, i32)> {
    let mut s: Vec<(Employer, Role, i32, i32)> =
        co.history.iter().map(|h| (h.employer, h.role, h.from, h.to)).collect();
    if let Some(j) = co.job {
        s.push((j.employer, j.role, j.since, w.year));
    }
    s
}

/// Where a stint's hire came from: the junior post that ended with it (a
/// graduate assistant, analyst or quality-control post), else the stint
/// before it, a season or more out of work, or new to coaching.
fn source(
    w: &World,
    co: &afm_engine::world::coach::Coach,
    s: &[(Employer, Role, i32, i32)],
    i: usize,
) -> (&'static str, Option<(Employer, Role)>) {
    let (e, _, from, _) = s[i];
    let prev = i.checked_sub(1).map(|k| s[k]);
    let junior = co
        .junior
        .filter(|j| j.until.is_some_and(|u| u >= from - 1 && u <= from + 1) && prev.is_none_or(|x| x.3 <= j.since + 1));
    if let Some(j) = junior {
        let src = match j.employer {
            Employer::College(q) if division(w, q, j.since) == Some(Division::FBS) => {
                if j.employer == e {
                    "off-field FBS, own staff"
                } else {
                    "off-field FBS, another staff"
                }
            }
            Employer::Nfl(_) => "off-field NFL",
            _ => "off-field FCS and below",
        };
        return (src, None);
    }
    let Some((pe, pr, _, to)) = prev else { return ("new to coaching", None) };
    if to < from - 1 {
        return ("out of work a season or more", Some((pe, pr)));
    }
    let src = match pe {
        x if x == e => "same staff",
        Employer::College(q) => match division(w, q, to) {
            Some(Division::FBS) => "FBS staff",
            Some(Division::FCS) => "FCS staff",
            _ => "D2 and below",
        },
        Employer::HighSchool(_) => "high school",
        Employer::Nfl(_) => "NFL staff",
        Employer::Other(_) => "other leagues",
    };
    (src, Some((pe, pr)))
}

/// Bug 252: where every FBS on-field hire since 2016 came from (all hires,
/// not only the men still in the job). Real: 247Sports' 2023-24 audit, 529
/// FBS hires and promotions: 106 support staff (20%), 70 from FCS (13%);
/// CBS Sports' 2024-25 audit, 550: 138 support staff (25%), 89 from FCS
/// (16%), 9 from D2, D3 or NAIA (1.6%), 5 from high school (0.9%); 2021-22,
/// 570 on-field changes: 12 from high school (2.1%), 8 from D2 or below.
fn sources(w: &World) {
    let mut by: BTreeMap<(&str, &str), (usize, usize)> = BTreeMap::new();
    for co in &w.coaches {
        let s = stints(w, co);
        for i in 0..s.len() {
            let (e, r, from, _) = s[i];
            let Employer::College(p) = e else { continue };
            if from < 2016 || division(w, p, from) != Some(Division::FBS) {
                continue;
            }
            let (src, _) = source(w, co, &s, i);
            let role = if matches!(r, Role::PositionCoach(_)) { "PC" } else { "HC, OC, DC" };
            for key in [(role, src), (role, "all"), ("all", src), ("all", "all")] {
                let k = by.entry(key).or_default();
                k.0 += usize::from(co.ethnicity == Ethnicity::Black);
                k.1 += 1;
            }
        }
    }
    println!("\n252 FBS on-field hires since 2016 by where they came from (share of hires, Black share, n)");
    println!("  real: support staff 20-25%, FCS 13-16%, D2 and below 1.4-1.6%, high school 0.9-2.1%");
    for role in ["all", "PC", "HC, OC, DC"] {
        let n = by.get(&(role, "all")).map_or(0, |x| x.1);
        let row: Vec<String> = by
            .iter()
            .filter(|((r, s), _)| *r == role && *s != "all")
            .map(|((_, s), (b, k))| format!("{s} {:.1}% ({:.0}% Black, {k})", pct(*k, n), pct(*b, *k)))
            .collect();
        println!("  {role} ({n}): {}", row.join("; "));
    }
    // Where FBS assistants went next after a job that ended 2016-2023.
    let mut next: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for co in &w.coaches {
        for (i, st) in co.history.iter().enumerate() {
            let Employer::College(p) = st.employer else { continue };
            if st.role == Role::HeadCoach
                || !(2016..=2023).contains(&st.to)
                || division(w, p, st.to) != Some(Division::FBS)
            {
                continue;
            }
            let why = if st.ended.starts_with("left") { "left" } else { "let go" };
            let after = co.history.get(i + 1).map(|s| (s.employer, s.from)).or(co.job.map(|j| (j.employer, j.since)));
            let kind = match after {
                None => "no on-field job again",
                Some((_, f)) if f > st.to + 1 => "a season or more out",
                Some((Employer::College(q), f)) => match division(w, q, f) {
                    Some(Division::FBS) => "FBS",
                    Some(Division::FCS) => "FCS",
                    _ => "D2 and below",
                },
                Some((Employer::Nfl(_), _)) => "NFL",
                Some((Employer::HighSchool(_), _)) => "high school",
                Some((Employer::Other(_), _)) => "other leagues",
            };
            *next.entry((why, kind)).or_default() += 1;
            *next.entry((why, "all")).or_default() += 1;
        }
    }
    for why in ["let go", "left"] {
        let n = next.get(&(why, "all")).copied().unwrap_or(0);
        let row: Vec<String> = next
            .iter()
            .filter(|((y, k), _)| *y == why && *k != "all")
            .map(|((_, k), m)| format!("{k} {:.0}%", pct(*m, n)))
            .collect();
        println!("  FBS assistants {why} 2016-2023 ({n}), next on-field job: {}", row.join(", "));
    }
}

/// Bug 244: where the NFL's head coaches and coordinators were hired from,
/// 2003-2018, of color against all.
fn nfl_sources(w: &World) {
    let mut by: BTreeMap<(&str, String), (usize, usize)> = BTreeMap::new();
    for co in &w.coaches {
        let s = stints(w, co);
        for i in 0..s.len() {
            let (e, r, from, _) = s[i];
            if !matches!(e, Employer::Nfl(_)) || !(2003..=2018).contains(&from) || matches!(r, Role::PositionCoach(_)) {
                continue;
            }
            let (src, prev) = source(w, co, &s, i);
            let role = if r == Role::HeadCoach { "HC" } else { "coordinator" };
            let what = match prev {
                Some((_, pr)) => format!(
                    "{src} {}",
                    match pr {
                        Role::HeadCoach => "HC",
                        Role::OffensiveCoordinator => "OC",
                        Role::DefensiveCoordinator => "DC",
                        Role::PositionCoach(_) => "PC",
                    }
                ),
                None => src.to_string(),
            };
            for key in [(role, what), (role, "all".to_string())] {
                let k = by.entry(key).or_default();
                k.0 += usize::from(co.ethnicity != Ethnicity::White);
                k.1 += 1;
            }
        }
    }
    // How long the head coaches hired 2003-2018 lasted (seasons, finished
    // and running), of color against white, and how many were fired.
    let mut tenure: BTreeMap<bool, (usize, f64, usize)> = BTreeMap::new();
    for co in &w.coaches {
        for h in &co.history {
            if matches!(h.employer, Employer::Nfl(_)) && h.role == Role::HeadCoach && (2003..=2018).contains(&h.from) {
                let k = tenure.entry(co.ethnicity != Ethnicity::White).or_default();
                k.0 += 1;
                k.1 += (h.to - h.from + 1) as f64;
                k.2 += usize::from(h.ended.starts_with("fired"));
            }
        }
        if let Some(j) = co.job
            && matches!(j.employer, Employer::Nfl(_))
            && j.role == Role::HeadCoach
            && (2003..=2018).contains(&j.since)
        {
            let k = tenure.entry(co.ethnicity != Ethnicity::White).or_default();
            k.0 += 1;
            k.1 += (w.year - j.since) as f64;
        }
    }
    for (color, (n, s, f)) in &tenure {
        println!(
            "  NFL head coaches hired 2003-2018, {}: {n}, {:.1} seasons on average, {f} fired",
            if *color { "of color" } else { "white" },
            s / (*n).max(1) as f64
        );
    }
    println!("\n244 NFL hires 2003-2018 by where they came from (of color, n)");
    for role in ["HC", "coordinator"] {
        let row: Vec<String> =
            by.iter().filter(|((r, _), _)| *r == role).map(|((_, s), (k, n))| format!("{s} {k}/{n}")).collect();
        println!("  {role}: {}", row.join("; "));
    }
}

/// Bug 244: NFL head coaches of color in each season (of 32), against real
/// counted by name (from memory, as in `afm/race-check/released-worlds.md`).
fn nfl_by_season(w: &World) {
    let real: BTreeMap<i32, usize> = [
        (2005, 6),
        (2006, 7),
        (2007, 6),
        (2009, 6),
        (2011, 8),
        (2013, 4),
        (2015, 6),
        (2016, 6),
        (2017, 8),
        (2018, 8),
        (2019, 4),
        (2021, 5),
        (2022, 6),
        (2023, 6),
        (2024, 9),
        (2025, 7),
    ]
    .into_iter()
    .collect();
    let mut by: BTreeMap<i32, usize> = BTreeMap::new();
    for s in &w.nfl_seasons {
        if let Some(c) = s.coach {
            *by.entry(s.year).or_default() += usize::from(w.coaches[c].ethnicity != Ethnicity::White);
        }
    }
    println!("\n244 NFL head coaches of color each season (world / real)");
    let row: Vec<String> = by
        .iter()
        .filter(|(y, _)| **y >= 2000)
        .map(|(y, k)| match real.get(y) {
            Some(r) => format!("{y} {k}/{r}"),
            None => format!("{y} {k}"),
        })
        .collect();
    println!("  {}", row.join(", "));
    let avg = |a: i32, b: i32| {
        let v: Vec<usize> = by.range(a..=b).map(|(_, k)| *k).collect();
        v.iter().sum::<usize>() as f64 / v.len().max(1) as f64
    };
    println!("  2005-2018 average {:.1} (real 6), 2019-2025 {:.1} (real 6.1)", avg(2005, 2018), avg(2019, 2025));
    // The head coaches' pool: NFL coordinators of color in each season (of 64).
    let mut coords: BTreeMap<i32, (usize, usize)> = BTreeMap::new();
    for co in &w.coaches {
        let color = co.ethnicity != Ethnicity::White;
        let jobs = co
            .history
            .iter()
            .map(|h| (h.employer, h.role, h.from, h.to))
            .chain(co.job.map(|j| (j.employer, j.role, j.since, w.year)));
        for (e, r, from, to) in jobs {
            if matches!(e, Employer::Nfl(_)) && matches!(r, Role::OffensiveCoordinator | Role::DefensiveCoordinator) {
                for y in (from + 1).max(2000)..=to {
                    let k = coords.entry(y).or_default();
                    k.0 += usize::from(color && r == Role::OffensiveCoordinator);
                    k.1 += usize::from(color && r == Role::DefensiveCoordinator);
                }
            }
        }
    }
    let row: Vec<String> = coords.iter().map(|(y, (o, d))| format!("{y} {o}+{d}")).collect();
    println!("  NFL coordinators of color each season (OC+DC): {}", row.join(", "));
}

/// Bugs 161 and 243: who took each FBS staff job, by ten seasons (the
/// coaches' histories hold every stint; a stint's first season is the hire).
fn staff_hires(w: &World) {
    let mut hires: BTreeMap<(i32, &str), (usize, usize, usize)> = BTreeMap::new();
    for co in &w.coaches {
        let jobs = co
            .history
            .iter()
            .map(|h| (h.employer, h.role, h.from))
            .chain(co.job.map(|j| (j.employer, j.role, j.since)));
        for (e, r, from) in jobs {
            let Employer::College(p) = e else { continue };
            if division(w, p, from) != Some(Division::FBS) {
                continue;
            }
            let role = match r {
                Role::HeadCoach => "HC",
                Role::OffensiveCoordinator => "OC",
                Role::DefensiveCoordinator => "DC",
                Role::PositionCoach(_) => "PC",
            };
            let k = hires.entry((from / 10 * 10, role)).or_default();
            k.0 += usize::from(co.ethnicity == Ethnicity::Black);
            k.1 += usize::from(co.ethnicity != Ethnicity::White);
            k.2 += 1;
        }
    }
    // NFL head and coordinator hires by five seasons (real head coach hires
    // of color: about 7% in 1996-2002, about 18% in 2003-2012).
    let mut nfl: BTreeMap<(i32, &str), (usize, usize)> = BTreeMap::new();
    for co in &w.coaches {
        let jobs = co
            .history
            .iter()
            .map(|h| (h.employer, h.role, h.from))
            .chain(co.job.map(|j| (j.employer, j.role, j.since)));
        for (e, r, from) in jobs {
            if !matches!(e, Employer::Nfl(_)) || from < 1996 {
                continue;
            }
            let role = match r {
                Role::HeadCoach => "HC",
                Role::OffensiveCoordinator => "OC",
                Role::DefensiveCoordinator => "DC",
                Role::PositionCoach(_) => "PC",
            };
            let k = nfl.entry((from / 5 * 5, role)).or_default();
            k.0 += usize::from(co.ethnicity != Ethnicity::White);
            k.1 += 1;
        }
    }
    println!("\n244 NFL hires of color by five seasons (of color, n)");
    for ((d, r), (k, n)) in &nfl {
        println!("    {d} {r}: {:.0}%, {n}", pct(*k, *n));
    }
    // FBS position coaches now, by group, and where this decade's came from.
    let mut by_group: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut from: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for co in &w.coaches {
        let Some(j) = co.job else { continue };
        let (Employer::College(p), Role::PositionCoach(g)) = (j.employer, j.role) else { continue };
        if w.programs[p].division != Division::FBS {
            continue;
        }
        let k = by_group.entry(format!("{g:?}")).or_default();
        k.0 += usize::from(co.ethnicity == Ethnicity::Black);
        k.1 += 1;
        if j.since >= 2016 {
            let prev = co.history.iter().rev().find(|h| h.to <= j.since);
            let src = match prev.map(|h| h.employer) {
                None => "off-field or new",
                Some(Employer::HighSchool(_)) => "high school",
                Some(Employer::College(q)) if w.programs[q].division == Division::FBS => "FBS",
                Some(Employer::College(q)) if w.programs[q].division == Division::FCS => "FCS",
                Some(Employer::College(_)) => "D2 and below",
                Some(_) => "pro",
            };
            let k = from.entry(src).or_default();
            k.0 += usize::from(co.ethnicity == Ethnicity::Black);
            k.1 += 1;
        }
    }
    let row: Vec<String> = by_group.iter().map(|(g, (b, n))| format!("{g} {:.0}% of {n}", pct(*b, *n))).collect();
    println!("  FBS position coaches Black by group: {}", row.join(", "));
    let row: Vec<String> = from.iter().map(|(g, (b, n))| format!("{g} {n} ({:.0}% Black)", pct(*b, *n))).collect();
    println!("  FBS position coaches hired since 2016 came from: {}", row.join(", "));
    println!(
        "\n161/243 FBS hires by ten seasons (Black, of color, n); real 2022: OC 7-9% Black, DC just over 20%, PC 44% Black and 53% of color"
    );
    for ((d, r), (b, k, n)) in &hires {
        if *d >= 1990 {
            println!("    {d}s {r}: {:.1}%, {:.1}%, {n}", pct(*b, *n), pct(*k, *n));
        }
    }
}

/// Bug 242: high school head coaches by state (Texas 6A 2018: 18% Black,
/// 11% Hispanic, 71% white, Dave Campbell's Texas Football).
fn high_schools(w: &World) {
    let state = |code: &str| afm_engine::world::geo::state_index(code);
    let mut rows: Vec<(String, Vec<usize>)> = Vec::new();
    let heads =
        |hs: &mut dyn Iterator<Item = usize>| -> Vec<usize> { hs.filter_map(|h| w.high_schools[h].coach).collect() };
    rows.push(("all".into(), heads(&mut (0..w.high_schools.len()))));
    for code in ["TX", "CA", "FL", "GA", "OH", "PA", "AL", "LA", "MS", "IL", "MI", "NY", "AZ", "NM", "UT", "MN"] {
        let Some(s) = state(code) else { continue };
        let mut list: Vec<usize> = (0..w.high_schools.len()).filter(|&h| w.high_schools[h].state == s).collect();
        rows.push((code.into(), heads(&mut list.iter().copied())));
        if code == "TX" {
            // Texas's biggest fifth by enrollment (6A is about the biggest 250 of 1,200).
            list.sort_by_key(|&h| std::cmp::Reverse(w.high_schools[h].enrollment));
            let top = list.len().div_ceil(5);
            rows.push(("TX big fifth".into(), heads(&mut list.into_iter().take(top))));
        }
    }
    // Where the head coaches come from: the world's own former players
    // (college, and pros), and the made-up men who never played in college.
    let all: Vec<usize> = w.high_schools.iter().filter_map(|h| h.coach).collect();
    let former: Vec<usize> =
        all.iter().copied().filter(|&c| w.coaches[c].played.is_some_and(|p| p.former.is_some())).collect();
    let pros: Vec<usize> = all.iter().copied().filter(|&c| w.coaches[c].played.is_some_and(|p| p.nfl())).collect();
    let mut came: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for &c in &all {
        let co = &w.coaches[c];
        let src = match co.history.last().map(|h| (h.employer, h.role)) {
            None => "first job",
            Some((Employer::HighSchool(_), Role::HeadCoach)) => "high school head",
            Some((Employer::HighSchool(_), _)) => "high school coordinator",
            Some((Employer::College(_), _)) => "college",
            Some(_) => "pro",
        };
        let k = came.entry(src).or_default();
        k.0 += usize::from(co.ethnicity == Ethnicity::Black);
        k.1 += 1;
    }
    let row: Vec<String> = came.iter().map(|(g, (b, n))| format!("{g} {n} ({:.0}% Black)", pct(*b, *n))).collect();
    println!("  high school head coaches' last job: {}", row.join(", "));
    rows.push(("former players".into(), former));
    rows.push(("ex-pros".into(), pros));
    let coords: Vec<usize> = w.high_schools.iter().flat_map(|h| [h.oc, h.dc]).flatten().collect();
    rows.push(("all coordinators".into(), coords));
    println!("\n242 high school head coaches by state (white, Black, Hispanic, other; n)");
    for (name, cs) in rows {
        let n = cs.len();
        let of = |e: Ethnicity| cs.iter().filter(|&&c| w.coaches[c].ethnicity == e).count();
        let (wh, b, h) = (of(Ethnicity::White), of(Ethnicity::Black), of(Ethnicity::Hispanic));
        println!(
            "    {name}: {:.0}%, {:.0}%, {:.0}%, {:.0}%; {n}",
            pct(wh, n),
            pct(b, n),
            pct(h, n),
            pct(n - wh - b - h, n)
        );
    }
}

fn overlaps(w: &World) {
    let kind = |e: Employer| match e {
        Employer::College(_) => "college",
        Employer::HighSchool(_) => "high school",
        Employer::Nfl(_) => "NFL",
        Employer::Other(_) => "other",
    };
    let mut pairs: BTreeMap<String, usize> = BTreeMap::new();
    let mut heads = 0;
    let mut example = None;
    for co in &w.coaches {
        let h: Vec<_> = co.history.iter().filter(|s| s.role == Role::HeadCoach).collect();
        heads += h.len();
        for (i, a) in h.iter().enumerate() {
            for b in &h[i + 1..] {
                if b.from < a.to {
                    *pairs.entry(format!("{} to {}", kind(a.employer), kind(b.employer))).or_default() += 1;
                    example.get_or_insert(format!("{}: {}-{} then {}-{}", co.name, a.from, a.to, b.from, b.to));
                }
            }
        }
    }
    // Any job (not only head jobs) closed after the next one began, by more than the move's season.
    let mut any = 0;
    for co in &w.coaches {
        for (a, b) in co.history.iter().zip(co.history.iter().skip(1)) {
            any += usize::from(b.from < a.to);
        }
    }
    println!("\n128 head jobs that overlap (the book's S7.no_overlap; {heads} head stints)");
    println!("  pairs: {}, {pairs:?}", pairs.values().sum::<usize>());
    println!("  any two jobs in a row: {any}");
    if let Some(e) = example {
        println!("  e.g. {e}");
    }
}

fn champions(w: &World) {
    let (mut after, mut after_new, mut other, mut other_new) = (0, 0, 0, 0);
    let mut gone: BTreeMap<String, usize> = BTreeMap::new();
    let mut rows: Vec<(usize, u32, u32, f64)> = Vec::new();
    let mut since06 = 0;
    for (h, hs) in w.high_schools.iter().enumerate() {
        let (mut changes, mut titles) = (0, 0);
        for (a, b) in hs.seasons.iter().zip(hs.seasons.iter().skip(1)) {
            let (Some(x), Some(y)) = (a.coach, b.coach) else { continue };
            let new = x != y;
            if a.state_title {
                after += 1;
                after_new += usize::from(new);
                if new {
                    // Why the champion's coach left, and for what.
                    let co = &w.coaches[x];
                    let k = co.history.iter().position(|s| s.employer == Employer::HighSchool(h) && s.to >= a.year);
                    let ended = k.map_or("still there?", |k| &*co.history[k].ended).to_string();
                    let to = k
                        .and_then(|k| co.history.get(k + 1).map(|s| (s.employer, s.role)))
                        .or(co.job.filter(|j| j.employer != Employer::HighSchool(h)).map(|j| (j.employer, j.role)));
                    let to = match to {
                        None => String::new(),
                        Some((Employer::College(q), r)) => {
                            let what = if r == Role::HeadCoach { "head" } else { "staff" };
                            format!(" to {:?} {what}", w.programs[q].division)
                        }
                        Some((Employer::HighSchool(_), _)) => " to another high school".into(),
                        Some((Employer::Nfl(_), _)) => " to the NFL".into(),
                        Some(_) => " elsewhere".into(),
                    };
                    *gone.entry(format!("{ended}{to}")).or_default() += 1;
                }
            } else {
                other += 1;
                other_new += usize::from(new);
            }
            if b.year >= 2006 {
                changes += u32::from(new);
                titles += u32::from(b.state_title);
            }
            since06 = since06.max(b.year);
        }
        if titles >= 8 {
            rows.push((h, changes, titles, hs.prestige));
        }
    }
    rows.sort_by_key(|x| std::cmp::Reverse(x.2));
    println!("\n129 high school champions' head coaches");
    println!(
        "  a new head coach the season after a state title: {:.1}% (n {after}); after no title {:.1}% (n {other})",
        pct(after_new, after),
        pct(other_new, other)
    );
    let mut gone: Vec<_> = gone.into_iter().collect();
    gone.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("  why: {}", gone.iter().take(10).map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
    let n = rows.len();
    let changes: u32 = rows.iter().map(|r| r.1).sum();
    println!("  schools with 8+ titles since 2006: {n}, {:.1} changes each", changes as f64 / n.max(1) as f64);
    for (h, c, t, p) in rows.iter().take(8) {
        println!("    {} ({p:.2}): {t} titles, {c} changes", w.high_schools[*h].name);
    }
}

/// Every coach in a job, one row each, for reading offline (`AFM_COACH_CSV`).
fn coach_csv(w: &World, path: &str) {
    use std::fmt::Write as _;
    let mut out =
        String::from("level,role,group,eth,came_up,played,former,ex_pro,age,since,prev,prev_role,state,private\n");
    for co in &w.coaches {
        let Some(j) = co.job else { continue };
        let (level, state, private) = match j.employer {
            Employer::College(p) => (format!("{:?}", w.programs[p].division), w.programs[p].state as i64, false),
            Employer::Nfl(_) => ("NFL".into(), -1, false),
            Employer::HighSchool(h) => ("HS".into(), w.high_schools[h].state as i64, w.high_schools[h].private),
            Employer::Other(_) => ("Other".into(), -1, false),
        };
        let (role, group) = match j.role {
            Role::HeadCoach => ("HC", String::new()),
            Role::OffensiveCoordinator => ("OC", String::new()),
            Role::DefensiveCoordinator => ("DC", String::new()),
            Role::PositionCoach(g) => ("PC", format!("{g:?}")),
        };
        let played = co.played.map(|p| format!("{:?}", p.group())).unwrap_or_default();
        let former = co.played.is_some_and(|p| p.former.is_some());
        let prev = co.history.last();
        let prev_kind = match prev.map(|h| h.employer) {
            None => "none".to_string(),
            Some(Employer::College(q)) => format!("{:?}", w.programs[q].division),
            Some(Employer::HighSchool(_)) => "HS".into(),
            Some(Employer::Nfl(_)) => "NFL".into(),
            Some(Employer::Other(_)) => "Other".into(),
        };
        let prev_role = prev.map_or("", |h| match h.role {
            Role::HeadCoach => "HC",
            Role::OffensiveCoordinator => "OC",
            Role::DefensiveCoordinator => "DC",
            Role::PositionCoach(_) => "PC",
        });
        let _ = writeln!(
            out,
            "{level},{role},{group},{:?},{:?},{played},{former},{},{},{},{prev_kind},{prev_role},{state},{private}",
            co.ethnicity, co.came_up, co.ex_pro, co.age, j.since
        );
    }
    std::fs::write(path, out).expect("coach csv");
}

/// The world's former players by life and level (who is there to become a coach).
fn formers(w: &World) {
    use afm_engine::world::former::Life;
    let mut by: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for f in &w.formers.list {
        let div = match f.played.div {
            0 => "FBS",
            1 => "FCS",
            _ => "smaller",
        };
        let pro = if f.played.nfl() { " pro" } else { "" };
        let key = format!("{:?} {} {div}{pro}", f.life, if f.coach.is_some() { "hired" } else { "free" });
        let k = by.entry(key).or_default();
        k.0 += usize::from(f.ethnicity == Ethnicity::Black);
        k.1 += 1;
        let k = by.entry(format!("all {div}")).or_default();
        k.0 += usize::from(f.ethnicity == Ethnicity::Black);
        k.1 += 1;
        let seasons: i32 = f.colleges.iter().map(|c| (c.2 - c.1 + 1) as i32).sum();
        let k = by.entry(format!("by college seasons {}", seasons.min(5))).or_default();
        k.0 += usize::from(f.ethnicity == Ethnicity::Black);
        k.1 += 1;
        let k = by.entry(format!("by grade {} {div}", f.played.grade)).or_default();
        k.0 += usize::from(f.ethnicity == Ethnicity::Black);
        k.1 += 1;
        let k = by.entry(format!("by year left {}", f.since / 5 * 5)).or_default();
        k.0 += usize::from(f.ethnicity == Ethnicity::Black);
        k.1 += 1;
        if f.life == Life::Coaching {
            let k = by.entry(format!("coaching, played {:?}", f.played.group())).or_default();
            k.0 += usize::from(f.ethnicity == Ethnicity::Black);
            k.1 += 1;
        }
    }
    // The players they come from: college rosters now, and the players who
    // left football this year (the next intake), by division.
    for p in &w.people {
        let Some(c) = p.college else { continue };
        let div = match w.programs[c].division {
            Division::FBS => "FBS",
            Division::FCS => "FCS",
            _ => "smaller",
        };
        let key = match p.stage {
            afm_engine::world::Stage::College => format!("on a {div} roster now"),
            afm_engine::world::Stage::Done if !p.college_staff.is_empty() => format!("left football this year, {div}"),
            _ => continue,
        };
        let k = by.entry(key).or_default();
        k.0 += usize::from(p.ethnicity == Ethnicity::Black);
        k.1 += 1;
    }
    println!("\nformer players kept (Black share, n)");
    for (k, (b, n)) in &by {
        println!("    {k}: {:.0}%, {n}", pct(*b, *n));
    }
}

/// The level a coach's job sits at, for the standing read-out.
fn level_of(w: &World, e: Employer) -> &'static str {
    match e {
        Employer::Nfl(_) => "NFL",
        Employer::Other(_) => "other leagues",
        Employer::HighSchool(_) => "high school",
        Employer::College(p) => match w.programs[p].division {
            Division::FBS => "FBS",
            Division::FCS => "FCS",
            _ => "D2 and below",
        },
    }
}

fn rank_of(level: &str) -> u8 {
    match level {
        "NFL" => 0,
        "FBS" => 1,
        "other leagues" => 2,
        "FCS" => 3,
        "D2 and below" => 4,
        _ => 5,
    }
}

/// Coach standing against his résumé (Cain 2026-12-09: a 57-year-old who
/// never coached a college game hired as an SEC offensive coordinator,
/// "best in the game"): standing by level and rung now, the share at 16
/// or more (the staff page's cut for "One of the best in the game" before
/// the words went by place, 2026-12-10, kept to read against), where today's FBS
/// coordinators and position coaches came from, and the men on FBS staffs
/// whose whole career before this job was high school or nothing.
fn standing(w: &World) {
    let rung = |r: Role| match r {
        Role::HeadCoach => "head coach",
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => "coordinator",
        Role::PositionCoach(_) => "position coach",
    };
    let mut by: BTreeMap<(u8, &str, &str), Vec<f64>> = BTreeMap::new();
    for c in &w.coaches {
        let Some(j) = c.job else { continue };
        if c.retired {
            continue;
        }
        let l = level_of(w, j.employer);
        by.entry((rank_of(l), l, rung(j.role))).or_default().push(c.reputation);
    }
    println!(
        "\nstanding now by level and rung (n, mean, 90th, max, share 16+ = the old cut for 'One of the best in the game', share 17+)"
    );
    for ((_, l, r), mut v) in by {
        v.sort_by(|a, b| a.same_cmp(b));
        let n = v.len();
        let mean = v.iter().sum::<f64>() / n.max(1) as f64;
        let p90 = v[((n as f64 - 1.0) * 0.9) as usize];
        let top = v.iter().filter(|&&x| x >= 16.0).count();
        let top17 = v.iter().filter(|&&x| x >= 17.0).count();
        println!(
            "  {l:<14} {r:<15} {n:>6}  mean {mean:>5.2}  p90 {p90:>5.2}  max {:>5.2}  16+ {:>5.1}%  17+ {:>5.1}%",
            v[n - 1],
            pct(top, n),
            pct(top17, n)
        );
    }
    // Who stands at 16 or more (the old cut for "One of the best in the
    // game"): the highest level he has ever held a full-time job at.
    let mut best: BTreeMap<(u8, &str), usize> = BTreeMap::new();
    let mut n16 = 0;
    for c in &w.coaches {
        if c.retired || c.job.is_none() || c.reputation < 16.0 {
            continue;
        }
        n16 += 1;
        let hi = stints(w, c).iter().map(|s| level_of(w, s.0)).min_by_key(|l| rank_of(l)).unwrap_or("high school");
        *best.entry((rank_of(hi), hi)).or_default() += 1;
    }
    let row: Vec<String> = best.iter().map(|((_, l), k)| format!("{l} {:.0}% ({k})", pct(*k, n16))).collect();
    println!("  men in a job at 16+ ({n16}) by the highest level they have ever coached at: {}", row.join(", "));
    // Today's FBS staffs: the men whose career before this job holds no
    // college or NFL job (and no off-field post there).
    let college_or_nfl = |e: Employer| matches!(e, Employer::College(_) | Employer::Nfl(_));
    let mut rows: Vec<(String, u32, &str, String, String, f64, f64)> = Vec::new();
    let mut fbs_now: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &w.coaches {
        let Some(j) = c.job else { continue };
        let Employer::College(p) = j.employer else { continue };
        if c.retired || w.programs[p].division != Division::FBS {
            continue;
        }
        *fbs_now.entry(rung(j.role)).or_default() += 1;
        let before_ok = c.history.iter().any(|s| college_or_nfl(s.employer))
            || c.junior.is_some_and(|k| college_or_nfl(k.employer));
        if before_ok {
            continue;
        }
        let past: Vec<String> = c
            .history
            .iter()
            .map(|s| format!("{} {} {}-{}", level_of(w, s.employer), rung(s.role), s.from, s.to))
            .collect();
        let pay = afm_engine::world::folk::hiring::pay_now(w, c.id);
        rows.push((
            c.name.clone(),
            c.age,
            rung(j.role),
            w.programs[p].name(w.options.names).to_string(),
            if past.is_empty() { "no past job".into() } else { past.join("; ") },
            c.reputation,
            pay,
        ));
    }
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &rows {
        *count.entry(r.2).or_default() += 1;
    }
    for (r, k) in &count {
        println!(
            "  FBS {r}s now with no college or NFL job before this one: {k} of {} ({:.1}%)",
            fbs_now.get(r).copied().unwrap_or(0),
            pct(*k, fbs_now.get(r).copied().unwrap_or(0))
        );
    }
    rows.sort_by(|a, b| b.5.same_cmp(&a.5));
    for r in rows.iter().take(15) {
        println!(
            "    {} ({}), {} at {}: standing {:.1}, pay ${:.0}K; before: {}",
            r.0,
            r.1,
            r.2,
            r.3,
            r.5,
            r.6 / 1e3,
            r.4
        );
    }
    // FBS hires since 2016 straight from high school, by rung, with their
    // age at hire.
    let mut hs: BTreeMap<&str, (usize, usize, Vec<u32>)> = BTreeMap::new();
    for co in &w.coaches {
        let s = stints(w, co);
        for i in 0..s.len() {
            let (e, r, from, _) = s[i];
            let Employer::College(p) = e else { continue };
            if from < 2016 || division(w, p, from) != Some(Division::FBS) {
                continue;
            }
            let (src, _) = source(w, co, &s, i);
            let k = hs.entry(rung(r)).or_default();
            k.1 += 1;
            if src == "high school" {
                k.0 += 1;
                k.2.push(co.age.saturating_sub((w.year - from) as u32));
            }
        }
    }
    println!(
        "  FBS hires since 2016 straight from a high school job (real: 0.9-2.1% of all on-field hires, coordinators rarer)"
    );
    for (r, (k, n, ages)) in hs {
        let mut ages = ages;
        ages.sort();
        let med = ages.get(ages.len() / 2).copied().unwrap_or(0);
        let old = ages.iter().filter(|&&a| a >= 50).count();
        println!("    {r}: {k} of {n} ({:.1}%), median age {med}, {old} aged 50+", pct(k, n));
    }
    // High school head coaches a college search can call off their record
    // (a state title in one of the last two seasons and 90% wins).
    let mut buzz: Vec<f64> = Vec::new();
    for s in &w.high_schools {
        let Some(c) = s.coach else { continue };
        let seasons: Vec<_> = s.seasons.iter().rev().take(2).filter(|x| x.coach == Some(c)).collect();
        let title = seasons.iter().any(|x| x.state_title);
        let (wins, games) = seasons.iter().fold((0, 0), |a, x| (a.0 + x.wins, a.1 + x.wins + x.losses));
        if title && games > 0 && wins as f64 / games as f64 >= 0.9 {
            buzz.push(w.coaches[c].reputation);
        }
    }
    buzz.sort_by(|a, b| a.same_cmp(b));
    if !buzz.is_empty() {
        let n = buzz.len();
        println!(
            "  high school head coaches on the colleges' buzz list: {n}, standing median {:.1}, 16+ {:.0}%",
            buzz[n / 2],
            pct(buzz.iter().filter(|&&x| x >= 16.0).count(), n)
        );
    }
}

/// Standing words by place (`staff::place`, Cain 2026-12-10): every man in
/// a job as the trade reads him (no seat, or an FBS or NFL seat) and as his
/// own level reads him (a seat at his level), by level and job; who the
/// trade's best are by name with their résumés; and who reads "One of the
/// best" in his state's high school football.
fn places(w: &World) {
    use afm_engine::world::staff::place::{Field, Places, Word};
    let job = |r: Role| match r {
        Role::HeadCoach => "head coach",
        Role::OffensiveCoordinator => "off. coordinator",
        Role::DefensiveCoordinator => "def. coordinator",
        Role::PositionCoach(_) => "position coach",
    };
    let mut trade = Places::new(w, Field::Trade);
    // A reader at the lowest level places every man in his own field.
    let mut own = Places::new(w, Field::HighSchool(0));
    type Counts = ([usize; 6], [usize; 6]);
    let mut by: BTreeMap<(u8, &str, &str), Counts> = BTreeMap::new();
    let mut best: Vec<(usize, usize)> = Vec::new();
    let mut hs_best: Vec<usize> = Vec::new();
    for c in &w.coaches {
        let Some(j) = c.job else { continue };
        if c.retired {
            continue;
        }
        let l = level_of(w, j.employer);
        let (t, o) = (trade.of(c.id), own.of(c.id));
        let e = by.entry((rank_of(l), l, job(j.role))).or_default();
        e.0[t.word as usize] += 1;
        e.1[o.word as usize] += 1;
        if t.word == Word::Best {
            best.push((c.id, t.ahead));
        }
        if matches!(j.employer, Employer::HighSchool(_)) && j.role == Role::HeadCoach && o.word == Word::Best {
            hs_best.push(c.id);
        }
    }
    let short = ["best", "highly", "well", "resp.", "little", "unproven"];
    println!(
        "\nstanding words by place (staff::place; sizes proposed, not confirmed): n, then each word's share as the trade reads him | as his own level reads him"
    );
    println!("  {:<14} {:<16} {:>6}  {}", "level", "job", "n", short.map(|s| format!("{s:>8}")).join(""));
    for ((_, l, r), (t, o)) in &by {
        let n: usize = t.iter().sum();
        let row = |v: &[usize; 6]| v.iter().map(|&k| format!("{:>7.1}%", pct(k, n))).collect::<String>();
        println!("  {l:<14} {r:<16} {n:>6}  {} |{}", row(t), row(o));
    }
    // The trade's best by name: his place, standing, titles and the highest
    // level he has coached at, with his jobs.
    best.sort_by_key(|&(c, ahead)| (rank_job(w.coaches[c].job.map(|j| j.role)), ahead));
    println!(
        "  'One of the best in the game' ({} men; the top 5 head coaches, 10 coordinators a side, 5 a room):",
        best.len()
    );
    for &(c, ahead) in &best {
        let co = &w.coaches[c];
        let Some(j) = co.job else { continue };
        if matches!(j.role, Role::PositionCoach(_)) {
            continue;
        }
        let s = stints(w, co);
        let hi = s.iter().map(|x| level_of(w, x.0)).min_by_key(|l| rank_of(l)).unwrap_or("high school");
        let past: Vec<String> =
            s.iter().map(|x| format!("{} {} {}-{}", level_of(w, x.0), job(x.1), x.2, x.3)).collect();
        println!(
            "    #{} {} ({}), {} at {}: standing {:.1}, {} titles, highest level {hi}; {}",
            ahead + 1,
            co.name,
            co.age,
            job(j.role),
            afm_engine::world::front_office::market::employer_name(w, j.employer),
            co.reputation,
            co.career_titles,
            past.join("; ")
        );
    }
    let never = best
        .iter()
        .filter(|&&(c, _)| stints(w, &w.coaches[c]).iter().all(|x| matches!(x.0, Employer::HighSchool(_))))
        .count();
    println!("  of them never above a high school: {never}");
    // High school head coaches who read the best in their state's high
    // school football, and how the trade reads the same men.
    let mut as_trade = [0usize; 6];
    for &c in &hs_best {
        as_trade[trade.of(c).word as usize] += 1;
    }
    let hs_heads = w.high_schools.iter().filter(|s| s.coach.is_some()).count();
    println!(
        "  high school head coaches 'One of the best in <state> high school football': {} of {hs_heads} ({:.1}%); the trade reads them: {}",
        hs_best.len(),
        pct(hs_best.len(), hs_heads),
        short.iter().zip(as_trade).map(|(s, k)| format!("{s} {k}")).collect::<Vec<_>>().join(", ")
    );
}

/// Head coaches first, then coordinators, then the rooms.
fn rank_job(r: Option<Role>) -> u8 {
    match r {
        Some(Role::HeadCoach) => 0,
        Some(Role::OffensiveCoordinator) => 1,
        Some(Role::DefensiveCoordinator) => 2,
        _ => 3,
    }
}
