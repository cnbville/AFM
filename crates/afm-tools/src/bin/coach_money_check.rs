//! Coaches' pay and buyouts as money on the books (coaching career gap 2,
//! `staff::deals`): builds a small world on the stand-in, plays it on and
//! prints, each money year by level, what the books hold for coaches' pay
//! and buyouts beside what the men on the staff are signed for, the
//! departments' money around it (income, the other sports, the
//! university's support, the reserves), the NFL's coaches' line, and how
//! many head coaches and coordinators each season were fired or hired away.
//! Last, firings as the boss weighs them: each year's share of head coaches
//! forced out by level, and what the athletic director reads of the buyout
//! (against a fifth of the money it would come from, and the part of his
//! full chance it leaves him), the history included.
//! Usage: coach_money_check [scale] [history_years] [seed] [seasons] [out.csv]

use afm_engine::same::Same;
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::data::Division;
use afm_engine::world::finance::{college, nfl};
use afm_engine::world::folk::hiring::pay_now;
use afm_engine::world::staff::{self, deals};
use afm_engine::world::{World, WorldOptions};
use std::collections::BTreeMap;
use std::io::Write;

const TIERS: [&str; 5] = ["Power", "Group of 5", "FCS", "Division II", "NAIA, DIII, JUCO"];

/// A program's money year: the program, its season's money and its books' lines.
type Row = (usize, college::Season, Vec<f64>);

fn tier(w: &World, p: usize, year: i32) -> usize {
    match w.programs[p].division {
        Division::D2 => 3,
        Division::NAIA | Division::D3 | Division::JUCO => 4,
        _ => college::tier(w, p, year) as usize,
    }
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::same_cmp);
    if v.is_empty() { 0.0 } else { v[v.len() / 2] }
}

/// What a program's coaches are signed for today: (head coach, assistants).
fn college_signed(w: &World, p: usize) -> (f64, f64) {
    let prog = &w.programs[p];
    let head = prog.head_coach.map_or(0.0, |c| pay_now(w, c));
    let rest = [prog.oc, prog.dc].into_iter().chain(prog.position_coaches.iter().copied()).flatten();
    (head, rest.map(|c| pay_now(w, c)).sum())
}

/// A season's head jobs at a level: seats, forced out, and over the seats
/// with a deal still to run, the buyout's share of a fifth of the money and
/// what it leaves of the boss's chance (`staff::college_review`).
#[derive(Clone, Copy, Default)]
struct Weighed {
    seats: f64,
    deals: f64,
    share: f64,
    left: f64,
}

const LEVELS: [&str; 5] = ["FBS power", "FBS Group of 5", "FCS", "Division II and below", "NFL"];

fn level(w: &World, p: usize, year: i32) -> usize {
    match w.programs[p].division {
        Division::FBS if w.programs[p].power_conference(year) => 0,
        Division::FBS => 1,
        Division::FCS => 2,
        _ => 3,
    }
}

/// The season just closed, as each boss reads his head coach's buyout.
fn weigh(w: &World, year: i32, into: &mut BTreeMap<(usize, i32), Weighed>) {
    for p in 0..w.programs.len() {
        if !w.programs[p].plays(year) {
            continue;
        }
        let e = into.entry((level(w, p, year), year)).or_default();
        e.seats += 1.0;
        let Some(c) = w.programs[p].head_coach else { continue };
        if deals::of(w, c).is_none_or(|k| k.through <= year) {
            continue;
        }
        let money = 0.2 * (staff::program_budget(w, p) + w.programs[p].collective.boosters());
        let share = deals::owed(w, c) / money.max(1.0);
        e.deals += 1.0;
        e.share += share;
        e.left += (1.2 - share).clamp(0.15, 1.0);
    }
    into.entry((4, year)).or_default().seats += if year >= 2002 { 32.0 } else { 31.0 };
}

fn firings(w: &World, weighed: &BTreeMap<(usize, i32), Weighed>) {
    let mut out: BTreeMap<(usize, i32), f64> = BTreeMap::new();
    for c in &w.coaches {
        for s in c.history.iter().filter(|s| s.role == Role::HeadCoach) {
            let l = match s.employer {
                Employer::College(p) => level(w, p, s.to),
                Employer::Nfl(_) => 4,
                _ => continue,
            };
            if s.ended.starts_with("fired") || s.ended.starts_with("not retained") {
                *out.entry((l, s.to)).or_default() += 1.0;
            }
        }
    }
    println!("\n== head coaches forced out, and the buyout as the boss reads it ==");
    println!("  real FBS 2010-2025 (coach_firings.json): power 9.9%, Group of 5 8.9%, all 9.4%");
    let first = weighed.keys().map(|k| k.1).min().unwrap_or(0);
    let last = weighed.keys().map(|k| k.1).max().unwrap_or(0);
    let mut spans: Vec<(i32, i32)> = Vec::new();
    let mut y = first;
    while y <= last {
        let to = (y + 4 - y.rem_euclid(5)).min(last);
        spans.push((y, to));
        y = to + 1;
    }
    spans.push((2010, 2025));
    spans.push((2026, last));
    for (l, name) in LEVELS.iter().enumerate() {
        println!("  {name}: years | seats a year | forced out | buyout / fifth of the money | chance left");
        for &(a, b) in spans.iter().filter(|s| s.0 <= s.1) {
            let mut t = Weighed::default();
            for (_, x) in weighed.range((l, a)..=(l, b)) {
                t.seats += x.seats;
                t.deals += x.deals;
                t.share += x.share;
                t.left += x.left;
            }
            let n: f64 = out.range((l, a)..=(l, b)).map(|x| x.1).sum();
            if t.seats == 0.0 {
                continue;
            }
            let d = t.deals.max(1.0);
            println!(
                "    {a}-{b} | {:.0} | {n:.0} = {:.1}% | {:.2} | {:.2}",
                t.seats / f64::from(b - a + 1),
                100.0 * n / t.seats,
                t.share / d,
                t.left / d
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(12);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(811);
    let seasons: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(6);
    let mut csv = args.get(5).and_then(|p| std::fs::File::create(p).ok());
    let t0 = std::time::Instant::now();
    let mut weighed = BTreeMap::new();
    let mut w = World::new_watched(
        WorldOptions { seed, scale, history_years: years, engine_from: Some(2100), ..Default::default() },
        |w, _| weigh(w, w.year - 1, &mut weighed),
    );
    let first = w.year;
    println!(
        "world: scale {scale}, {years} years of history, seed {seed}, built in {:.0} s",
        t0.elapsed().as_secs_f64()
    );
    // What the staffs were signed for on the day the books closed: (money
    // year, tier) -> programs, head coaches' pay, assistants' pay.
    let mut signed: BTreeMap<(i32, usize), (f64, f64, f64)> = BTreeMap::new();
    let end = first + seasons;
    while w.year < end {
        if w.today == w.dates.money_year.add(-1) {
            let y = w.year;
            for p in 0..w.programs.len() {
                if w.programs[p].plays(y) {
                    let (h, a) = college_signed(&w, p);
                    let e = signed.entry((y - 1, tier(&w, p, y - 1))).or_default();
                    e.0 += 1.0;
                    e.1 += h;
                    e.2 += a;
                }
            }
        }
        let y = w.year;
        w.advance_day();
        if w.year != y {
            weigh(&w, y, &mut weighed);
        }
    }
    println!("played {seasons} seasons, {:.0} s in all\n", t0.elapsed().as_secs_f64());
    println!(
        "== colleges by money year: median program, $ thousands (signed = mean pay of the men on staff the day the books closed) =="
    );
    let mut all: BTreeMap<(usize, i32), Vec<Row>> = BTreeMap::new();
    for p in 0..w.finance.college.len().min(w.programs.len()) {
        let d = &w.finance.college[p];
        for (b, s) in d.years.iter().zip(&d.seasons) {
            if w.programs[p].plays(b.year) {
                let l: Vec<f64> = b.l.iter().map(|&x| x as f64).collect();
                if let Some(f) = csv.as_mut() {
                    let row: Vec<String> = l.iter().map(|x| format!("{x:.0}")).collect();
                    let _ = writeln!(
                        f,
                        "college,{},{},{p},{:.0},{}",
                        TIERS[tier(&w, p, b.year)].replace(',', ""),
                        b.year,
                        s.reserves,
                        row.join(",")
                    );
                }
                all.entry((tier(&w, p, b.year), b.year)).or_default().push((p, *s, l));
            }
        }
    }
    let mut last = usize::MAX;
    for ((t, y), rows) in &all {
        if *t != last {
            last = *t;
            println!(
                "\n{}\n  year  n | pay mean  median | buyouts mean  max | income  football  others  support | reserves p10  median  p90 | signed head  assistants",
                TIERS[*t]
            );
        }
        let n = rows.len() as f64;
        let mean = |k: usize| rows.iter().map(|r| r.2[k]).sum::<f64>() / n / 1e3;
        let med = |f: &dyn Fn(&Row) -> f64| {
            let mut v: Vec<f64> = rows.iter().map(f).collect();
            median(&mut v) / 1e3
        };
        let mut res: Vec<f64> = rows.iter().map(|r| r.1.reserves as f64 / 1e3).collect();
        res.sort_by(f64::same_cmp);
        let q = |x: f64| res[((res.len() - 1) as f64 * x) as usize];
        let s = signed
            .get(&(*y, *t))
            .map_or(String::from("-"), |s| format!("{:.0} {:.0}", s.1 / s.0 / 1e3, s.2 / s.0 / 1e3));
        println!(
            "  {y} {:4} | {:.0} {:.0} | {:.0} {:.0} | {:.0} {:.0} {:.0} {:.0} | {:.0} {:.0} {:.0} | {s}",
            rows.len(),
            mean(college::COACHES),
            med(&|r| r.2[college::COACHES]),
            mean(college::BUYOUTS),
            rows.iter().map(|r| r.2[college::BUYOUTS]).fold(f64::MIN, f64::max) / 1e3,
            med(&|r| r.2[..college::INCOME].iter().sum()),
            med(&|r| r.2[college::COACHES..college::DEBT].iter().sum()),
            med(&|r| r.2[college::OTHER_COSTS]),
            med(&|r| r.2[college::SUPPORT]),
            q(0.1),
            q(0.5),
            q(0.9),
        );
    }
    println!(
        "\n== NFL by league year: mean club, $ thousands ==\n  year clubs | coaches' line mean  min  max | income  costs"
    );
    let mut clubs: BTreeMap<i32, Vec<(f64, f64, f64)>> = BTreeMap::new();
    for c in &w.finance.nfl {
        for b in &c.years {
            if b.l[nfl::NATIONAL] > 0.0 {
                clubs.entry(b.year).or_default().push((
                    b.l[nfl::COACHES] as f64,
                    nfl::Club::revenue(b),
                    nfl::Club::costs(b),
                ));
            }
        }
    }
    for (y, v) in &clubs {
        let n = v.len() as f64;
        println!(
            "  {y} {:3} | {:.0} {:.0} {:.0} | {:.0} {:.0}",
            v.len(),
            v.iter().map(|x| x.0).sum::<f64>() / n / 1e3,
            v.iter().map(|x| x.0).fold(f64::MAX, f64::min) / 1e3,
            v.iter().map(|x| x.0).fold(f64::MIN, f64::max) / 1e3,
            v.iter().map(|x| x.1).sum::<f64>() / n / 1e3,
            v.iter().map(|x| x.2).sum::<f64>() / n / 1e3
        );
    }
    println!("\n== jobs ended each season: fired or let go / hired away / seats ==");
    let mut out: BTreeMap<(&str, i32), (u32, u32)> = BTreeMap::new();
    for c in &w.coaches {
        for s in &c.history {
            let role = match s.role {
                Role::HeadCoach => 0,
                Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
                Role::PositionCoach(_) => 2,
            };
            let level = match s.employer {
                Employer::Nfl(_) => ["NFL head", "NFL coordinator", "NFL position"][role],
                Employer::College(p) => match (w.programs[p].division, role) {
                    (Division::FBS, r) => ["FBS head", "FBS coordinator", "FBS position"][r],
                    (Division::FCS, 0) => "FCS head",
                    (_, 0) if w.programs[p].division != Division::FCS => "lower head",
                    _ => continue,
                },
                _ => continue,
            };
            let e = out.entry((level, s.to)).or_default();
            if s.ended.starts_with("fired") || s.ended.starts_with("let go") || s.ended.starts_with("not retained") {
                e.0 += 1;
            } else if s.ended.starts_with("left for") {
                e.1 += 1;
            }
        }
    }
    let mut last = "";
    for ((level, y), (f, l)) in &out {
        if *level != last {
            last = level;
            print!("\n  {level}: ");
        }
        print!(" {y} {f}/{l}");
    }
    println!();
    firings(&w, &weighed);
}
