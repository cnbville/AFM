//! The high school measure on a built world (high school differences lane
//! HS5, `docs/design/high-school-differences.md`): reads a world file's
//! high schools as its history left them and prints each part against the
//! read (`data/real-world/hs_games.json`: 56 random 11-player teams of
//! MaxPreps' 2026 season; `hs_top_recruits.json`: the ESPN 300 of the class
//! of 2026) and NFHS's counts:
//! - HS1, boys and varsity rosters by enrollment (NFHS 72 boys a school;
//!   varsity rosters 25, 43 and 60 at the read's 10th, 50th and 90th team);
//! - HS2 and HS3, where each class's best boys are (each class's top
//!   300 x scale by hidden potential, tooling only, beside the same boys
//!   spread at random over the boys of their class and state);
//! - HS3, how many boys have changed school;
//! - HS4, the staffs and strength programs;
//! - the world's own last season: each school's points from its engine
//!   games, its season margin's spread (the read's 18.3 points a game with
//!   a game's luck in) and against its roster;
//! - what goes with a school's strength inside its state's class: its 22
//!   best boys' talent, its boys, name, money, staff, strength coach,
//!   seniors and top 300 boys.
//!
//! With `play`, it then plays the world on to August 1 of the start year
//! and counts the boys aged 15 to 17 who changed school in that year's
//! February family moves and June transfers, by reason and in Georgia,
//! Texas and Indiana (a played world has a last season, so the moves after
//! a coach's change or a suspension show, as they can't in
//! `transfer_check`'s fresh classes).
//! Usage: hs_world <world file> [play]

use afm_engine::rng::Rng;
use afm_engine::world::front_office::school::{Squad, staff_squads};
use afm_engine::world::high_school::HighSchool;
use afm_engine::world::{Stage, World};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Enrollment bands at Texas's UIL 2024-26 cutoffs for its 11-player
/// public schools (2A to 6A; `GAPS.md`, "Each state's schools are drawn
/// the same sizes"): 18.7%, 18.2%, 18.1%, 22.6% and 22.4% of them.
const BANDS: [(u32, &str, f64); 5] = [
    (254, "105-253", 0.187),
    (545, "254-544", 0.182),
    (1315, "545-1,314", 0.181),
    (2275, "1,315-2,274", 0.226),
    (u32::MAX, "2,275 and up", 0.224),
];

fn band(e: u32) -> usize {
    BANDS.iter().position(|b| e < b.0).unwrap_or(BANDS.len() - 1)
}

/// The value at share `q` of a list (sorted here).
fn at(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    if s.is_empty() {
        return f64::NAN;
    }
    s[((s.len() - 1) as f64 * q).round() as usize]
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt()
}

fn corr(x: &[f64], y: &[f64]) -> f64 {
    let (mx, my) = (mean(x), mean(y));
    let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    let sxx: f64 = x.iter().map(|a| (a - mx).powi(2)).sum();
    let syy: f64 = y.iter().map(|b| (b - my).powi(2)).sum();
    sxy / (sxx * syy).sqrt().max(1e-12)
}

/// A school's football assistants, coordinators included, as
/// `world::hs_staff::staff_size` keeps them (lane HS4; that module is the
/// engine's own, so the read repeats its rule): 3.5 + 1.9 ln(enrollment /
/// 150) + 4 (resources - 0.4) + 2 (prestige - 0.3), rounded, 3 to 15.
fn staff_size(s: &HighSchool) -> usize {
    let e = (s.enrollment.max(60) as f64 / 150.0).ln();
    let n = 3.5 + 1.9 * e + 4.0 * (s.resources - 0.4) + 2.0 * (s.prestige - 0.3);
    (n.round().max(0.0) as usize).clamp(3, 15)
}

/// Why a boy changed school, from his note (`world/hs_transfer.rs` and
/// `recruiting::high_school_transfers`), as `transfer_check` reads it.
const REASONS: [(&str, &str); 7] = [
    ("family move", "his family moved to"),
    ("to play (buried)", "buried on"),
    ("followed his coach", "following his old head coach"),
    ("fresh start", "fresh start"),
    ("rough home", "rough home"),
    ("boarding academy", "left home to board"),
    ("stronger program", "transferred from"),
];

fn reason(n: &str) -> Option<usize> {
    if !n.contains("transferred from") {
        return None;
    }
    REASONS.iter().position(|r| n.contains(r.1))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = std::path::Path::new(args.get(1).expect("hs_world <world file> [play]"));
    let play = args.get(2).is_some_and(|a| a == "play");
    let t = std::time::Instant::now();
    let mut w = afm_engine::save::read_world(path).expect("read the world file");
    println!(
        "World seed {} at scale {} with {} history years, today {:?} (season {}), read in {:.0}s; {} high schools",
        w.options.seed,
        w.options.scale,
        w.options.history_years,
        w.today,
        w.year,
        t.elapsed().as_secs_f64(),
        w.high_schools.len()
    );
    let varsity = boys_and_rosters(&w);
    top_boys(&w);
    moved_so_far(&w);
    staffs(&w);
    last_season(&w, &varsity);
    what_wins(&w);
    if play {
        transfers_a_year(&mut w);
    }
}

/// HS1: boys and varsity rosters by enrollment. Returns each school's
/// varsity as its staff would list it.
fn boys_and_rosters(w: &World) -> Vec<usize> {
    let n = w.high_schools.len();
    let mut boys = vec![0usize; n];
    let mut older = vec![0usize; n];
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool) {
        boys[p.hs] += 1;
        older[p.hs] += (p.school_age() > 14) as usize;
    }
    // The staff's squads, as your own school's staff lists them
    // (`front_office::school::staff_squads`: every senior, the juniors in
    // the three-deep, the sophomores in the two-deep, the starting freshmen,
    // and a JV or freshman team under 22 folded in).
    let varsity: Vec<usize> =
        (0..n).map(|h| staff_squads(w, h).iter().filter(|x| x.1 == Squad::Varsity).count()).collect();
    // What an AI school dresses on a Friday (`hs_year::hs_team`):
    // everyone but the freshmen, or everyone when it has under 30 older.
    let dressed: Vec<usize> = (0..n).map(|h| if older[h] < 30 { boys[h] } else { older[h] }).collect();
    let all_boys = boys.iter().sum::<usize>();
    println!();
    println!("HS1. Boys and rosters by enrollment ({} boys in high school)", all_boys);
    println!(
        "  boys a school: mean {:.1} (NFHS 2024-25: 72), 10th {:.0}, 50th {:.0}, 90th {:.0}",
        all_boys as f64 / n.max(1) as f64,
        at(&boys.iter().map(|&b| b as f64).collect::<Vec<_>>(), 0.1),
        at(&boys.iter().map(|&b| b as f64).collect::<Vec<_>>(), 0.5),
        at(&boys.iter().map(|&b| b as f64).collect::<Vec<_>>(), 0.9)
    );
    let v: Vec<f64> = varsity.iter().map(|&x| x as f64).collect();
    let d: Vec<f64> = dressed.iter().map(|&x| x as f64).collect();
    println!(
        "  varsity as a staff lists it: 10th {:.0}, 50th {:.0}, 90th {:.0} (the read: 25, 43, 60); dressed by an AI school: 10th {:.0}, 50th {:.0}, 90th {:.0}",
        at(&v, 0.1),
        at(&v, 0.5),
        at(&v, 0.9),
        at(&d, 0.1),
        at(&d, 0.5),
        at(&d, 0.9)
    );
    println!(
        "  {:<13} {:>7} {:>8} {:>10} {:>7} {:>13} {:>8} {:>8}",
        "enrollment", "schools", "share", "UIL share", "boys", "of the boys", "varsity", "dressed"
    );
    for (k, b) in BANDS.iter().enumerate() {
        let hs: Vec<usize> = (0..n).filter(|&h| band(w.high_schools[h].enrollment) == k).collect();
        if hs.is_empty() {
            continue;
        }
        let m = |f: &dyn Fn(usize) -> f64| hs.iter().map(|&h| f(h)).sum::<f64>() / hs.len() as f64;
        // The share of the school's boys (half its students) who play.
        let share = m(&|h| boys[h] as f64 / (0.5 * w.high_schools[h].enrollment.max(1) as f64));
        println!(
            "  {:<13} {:>7} {:>8.3} {:>10.3} {:>7.1} {:>13.3} {:>8.1} {:>8.1}",
            b.1,
            hs.len(),
            hs.len() as f64 / n as f64,
            b.2,
            m(&|h| boys[h] as f64),
            share,
            m(&|h| varsity[h] as f64),
            m(&|h| dressed[h] as f64)
        );
    }
    varsity
}

/// HS2 and HS3: where each class's best boys are, beside the same boys
/// spread at random over their class's boys in their state.
fn top_boys(w: &World) {
    let n = ((300.0 * w.options.scale).round() as usize).max(10);
    let hs: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    let classes: BTreeSet<i32> = hs.iter().map(|&i| w.people[i].class_of).collect();
    println!();
    println!(
        "HS2 and HS3. Each class's top {n} by hidden potential (the ESPN 300 of 2026 at this scale; the real 300 after three summers: 248 schools, 38 with two or more holding 90, at most 6 at one, private by name 22%, 26% of the top 100)"
    );
    println!(
        "  {:<6} {:>8} {:>10} {:>8} {:>7} {:>9} {:>11} {:>10} {:>12} {:>13}",
        "class",
        "schools",
        "two+ at",
        "holding",
        "most",
        "private",
        "top third",
        "chose at",
        "transferred",
        "random two+"
    );
    for c in classes {
        let class: Vec<usize> = hs.iter().copied().filter(|&i| w.people[i].class_of == c).collect();
        let mut best = class.clone();
        best.sort_by(|&a, &b| {
            afm_engine::debug::original_potential(&w.people[b].player)
                .total_cmp(&afm_engine::debug::original_potential(&w.people[a].player))
        });
        best.truncate(n);
        let mut at: HashMap<usize, usize> = HashMap::new();
        for &i in &best {
            *at.entry(w.people[i].hs).or_default() += 1;
        }
        let two = at.values().filter(|&&v| v >= 2).count();
        let holding: usize = at.values().filter(|&&v| v >= 2).sum();
        let most = at.values().copied().max().unwrap_or(0);
        let private = |list: &[usize]| {
            list.iter().filter(|&&i| w.high_schools[w.people[i].hs].private).count() as f64 / list.len().max(1) as f64
        };
        let chose = best.iter().filter(|&&i| w.people[i].notes.iter().any(|x| x.contains("for football"))).count();
        let moved = best.iter().filter(|&&i| w.people[i].hs_transfers > 0).count();
        // The same boys spread at random: each one's school drawn from his
        // class's boys in his state (their schools by their boys, as HS1
        // draws them), 200 times.
        let mut by_state: HashMap<usize, Vec<usize>> = HashMap::new();
        for &i in &class {
            by_state.entry(w.high_schools[w.people[i].hs].state).or_default().push(w.people[i].hs);
        }
        let mut r = Rng::new(0x45C2_0005 ^ c as u32);
        let mut random = 0.0;
        for _ in 0..200 {
            let mut at: HashMap<usize, usize> = HashMap::new();
            for &i in &best {
                let list = &by_state[&w.high_schools[w.people[i].hs].state];
                let k = ((r.next() * list.len() as f64) as usize).min(list.len() - 1);
                *at.entry(list[k]).or_default() += 1;
            }
            random += at.values().filter(|&&v| v >= 2).count() as f64 / 200.0;
        }
        println!(
            "  {:<6} {:>8} {:>10} {:>8} {:>7} {:>9.3} {:>11.3} {:>10.3} {:>12.3} {:>13.1}",
            c,
            at.len(),
            two,
            holding,
            most,
            private(&best),
            private(&best[..(n / 3).max(1)]),
            chose as f64 / best.len().max(1) as f64,
            moved as f64 / best.len().max(1) as f64,
            random
        );
    }
    let private_schools = w.high_schools.iter().filter(|h| h.private).count() as f64 / w.high_schools.len() as f64;
    let private_boys = hs.iter().filter(|&&i| w.high_schools[w.people[i].hs].private).count() as f64 / hs.len() as f64;
    let powers: Vec<usize> = (0..w.high_schools.len()).filter(|&h| w.high_schools[h].is_powerhouse()).collect();
    println!(
        "  private: {private_schools:.3} of schools, {private_boys:.3} of the boys; {} powerhouses (prestige 0.75 or more)",
        powers.len()
    );
}

/// HS3: the high school moves the boys in school today have made, by
/// class (`Person::hs_transfers`: every move, family moves included).
fn moved_so_far(w: &World) {
    let hs: Vec<&afm_engine::world::Person> = w.people.iter().filter(|p| p.stage == Stage::HighSchool).collect();
    let classes: BTreeSet<i32> = hs.iter().map(|p| p.class_of).collect();
    println!();
    println!("HS3. Boys in school today who have changed high school (every move counted)");
    for c in classes {
        let class: Vec<_> = hs.iter().filter(|p| p.class_of == c).collect();
        let once = class.iter().filter(|p| p.hs_transfers > 0).count();
        let moves: usize = class.iter().map(|p| p.hs_transfers as usize).sum();
        let mut by = [0usize; 7];
        for p in &class {
            for k in p.notes.iter().filter_map(|n| reason(n)) {
                by[k] += 1;
            }
        }
        let parts: Vec<String> =
            REASONS.iter().zip(by).filter(|x| x.1 > 0).map(|(r, v)| format!("{} {v}", r.0)).collect();
        println!(
            "  class of {c}: {} boys, {:.2}% moved at least once, {:.3} moves a boy ({})",
            class.len(),
            100.0 * once as f64 / class.len().max(1) as f64,
            moves as f64 / class.len().max(1) as f64,
            parts.join(", ")
        );
    }
}

/// HS4: the staffs and strength programs.
fn staffs(w: &World) {
    let n = w.high_schools.len();
    let size: Vec<f64> = w.high_schools.iter().map(|s| staff_size(s) as f64).collect();
    let share = |s: &HighSchool| s.strength.as_ref().map_or(0.0, |a| a.share as f64);
    let any = w.high_schools.iter().filter(|s| share(s) > 0.0).count() as f64 / n as f64;
    let full = w.high_schools.iter().filter(|s| share(s) >= 1.0).count() as f64 / n as f64;
    println!();
    println!(
        "HS4. Staffs: 10th {:.0}, 50th {:.0}, 90th {:.0} assistants (fresh classes: 4, 6, 10); a strength coach at {:.3} of schools, full-time at {:.3} (2026: 0.37 and 0.12)",
        at(&size, 0.1),
        at(&size, 0.5),
        at(&size, 0.9),
        any,
        full
    );
    for (k, b) in BANDS.iter().enumerate() {
        let hs: Vec<&HighSchool> = w.high_schools.iter().filter(|s| band(s.enrollment) == k).collect();
        if hs.is_empty() {
            continue;
        }
        let m = hs.len() as f64;
        println!(
            "  {:<13} staff {:>5.1}, strength coach {:.3}, full-time {:.3}, resources {:.2}, prestige {:.2}",
            b.1,
            hs.iter().map(|s| staff_size(s) as f64).sum::<f64>() / m,
            hs.iter().filter(|s| share(s) > 0.0).count() as f64 / m,
            hs.iter().filter(|s| share(s) >= 1.0).count() as f64 / m,
            hs.iter().map(|s| s.resources).sum::<f64>() / m,
            hs.iter().map(|s| s.prestige).sum::<f64>() / m
        );
    }
}

/// The world's own last season: each school's points from its engine
/// games (regular season and playoffs), its season margin a game, and how
/// far apart they stand, nationally and inside each state's class.
fn last_season(w: &World, varsity: &[usize]) {
    let year = w.high_schools.iter().filter_map(|s| s.seasons.last()).map(|x| x.year).max().unwrap_or(0);
    let mut rows: Vec<(usize, f64, f64, f64)> = Vec::new();
    for (h, s) in w.high_schools.iter().enumerate() {
        let Some(x) = s.seasons.iter().rev().find(|x| x.year == year) else { continue };
        let games = (x.wins + x.losses) as f64;
        if games < 5.0 || x.points[0] + x.points[1] == 0 {
            continue;
        }
        let margin = (x.points[0] as f64 - x.points[1] as f64) / games;
        rows.push((h, margin, x.points[0] as f64 / games, games));
    }
    println!();
    if rows.is_empty() {
        println!("The world's own {year} season: no engine points kept");
        return;
    }
    let m: Vec<f64> = rows.iter().map(|r| r.1).collect();
    let games: f64 = rows.iter().map(|r| r.3).sum();
    let pts = rows.iter().map(|r| r.2 * r.3).sum::<f64>() / games;
    // Inside each state's class: each school about its group's mean.
    let mut groups: BTreeMap<(usize, u32), Vec<f64>> = BTreeMap::new();
    for r in &rows {
        let s = &w.high_schools[r.0];
        groups.entry((s.state, s.classification)).or_default().push(r.1);
    }
    let within: Vec<f64> =
        groups.values().filter(|g| g.len() >= 4).flat_map(|g| g.iter().map(move |x| x - mean(g))).collect();
    let v: Vec<f64> = rows.iter().map(|r| varsity[r.0] as f64).collect();
    let big = |f: f64| m.iter().filter(|&&x| x.abs() >= f).count() as f64 / m.len() as f64;
    println!(
        "The world's own {year} season ({} schools with engine points, {:.1} games each): {:.1} points a team game (real 25.9)",
        rows.len(),
        games / rows.len() as f64,
        pts
    );
    println!(
        "  season margin a game: sd {:.1} with a game's luck in (the read: 18.3); inside each state's class {:.1}; {:.3} of teams +-14 or more, {:.3} +-21 or more",
        sd(&m),
        sd(&within),
        big(14.0),
        big(21.0)
    );
    println!(
        "  best {:+.1}, 10th from the top {:+.1}, median {:+.1}, 10th from the bottom {:+.1}, worst {:+.1}; with the varsity roster r {:.2} (the read: 0.0)",
        at(&m, 1.0),
        at(&m, 0.9),
        at(&m, 0.5),
        at(&m, 0.1),
        at(&m, 0.0),
        corr(&v, &m)
    );
}

/// HS3 in a played year: the world played on to August 1 of the start
/// year, its February family moves and June transfers counted.
/// What goes with a school's strength inside its state's class (the
/// schools it mostly plays) in the world's last season: its talent (the
/// mean overall of its 22 best boys today, the season's roster before the
/// seniors leave), its boys, standing, money, staff, strength coach,
/// private or not, its seniors among the 22 and its share of the classes'
/// best boys (each class's top 300 x scale by hidden potential), each read
/// about its class's mean.
fn what_wins(w: &World) {
    let year = w.high_schools.iter().filter_map(|s| s.seasons.last()).map(|x| x.year).max().unwrap_or(0);
    let n = w.high_schools.len();
    let mut boys: Vec<Vec<(f64, bool)>> = vec![Vec::new(); n];
    let mut by_class: HashMap<i32, Vec<usize>> = HashMap::new();
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::HighSchool && p.hs < n {
            boys[p.hs].push((p.player.overall(), p.class_of == year + 1));
            by_class.entry(p.class_of).or_default().push(i);
        }
    }
    let k = ((300.0 * w.options.scale).round() as usize).max(10);
    let mut top = vec![0.0f64; n];
    for list in by_class.values_mut() {
        list.sort_by(|&a, &b| {
            afm_engine::debug::original_potential(&w.people[b].player)
                .total_cmp(&afm_engine::debug::original_potential(&w.people[a].player))
        });
        for &i in list.iter().take(k) {
            top[w.people[i].hs] += 1.0;
        }
    }
    const TRAITS: [&str; 9] = [
        "boys (log)",
        "enrollment (log)",
        "prestige",
        "resources",
        "staff",
        "strength coach",
        "private",
        "seniors among the 22",
        "top 300 boys",
    ];
    // Each row: margin, talent, then the traits.
    let mut rows: Vec<(usize, Vec<f64>)> = Vec::new();
    for (h, s) in w.high_schools.iter().enumerate() {
        let Some(x) = s.seasons.iter().rev().find(|x| x.year == year) else { continue };
        let games = (x.wins + x.losses) as f64;
        if games < 5.0 || x.points[0] + x.points[1] == 0 || boys[h].is_empty() {
            continue;
        }
        let mut b = boys[h].clone();
        b.sort_by(|a, c| c.0.total_cmp(&a.0));
        let best = &b[..b.len().min(22)];
        let talent = best.iter().map(|x| x.0).sum::<f64>() / best.len() as f64;
        let seniors = best.iter().filter(|x| x.1).count() as f64 / best.len() as f64;
        let share = s.strength.as_ref().map_or(0.0, |a| a.share as f64);
        let v = vec![
            (x.points[0] as f64 - x.points[1] as f64) / games,
            talent,
            (boys[h].len() as f64).ln(),
            (s.enrollment as f64).ln(),
            s.prestige,
            s.resources,
            staff_size(s) as f64,
            share,
            if s.private { 1.0 } else { 0.0 },
            seniors,
            top[h],
        ];
        rows.push((h, v));
    }
    let mut groups: BTreeMap<(usize, u32), Vec<usize>> = BTreeMap::new();
    for (r, (h, _)) in rows.iter().enumerate() {
        let s = &w.high_schools[*h];
        groups.entry((s.state, s.classification)).or_default().push(r);
    }
    let width = rows.first().map_or(0, |r| r.1.len());
    let mut inside: Vec<Vec<f64>> = vec![Vec::new(); width];
    let mut kept = 0;
    for g in groups.values().filter(|g| g.len() >= 4) {
        kept += 1;
        for (c, out) in inside.iter_mut().enumerate() {
            let m = g.iter().map(|&r| rows[r].1[c]).sum::<f64>() / g.len() as f64;
            out.extend(g.iter().map(|&r| rows[r].1[c] - m));
        }
    }
    if rows.is_empty() || inside[0].is_empty() {
        return;
    }
    let col = |c: usize| rows.iter().map(|r| r.1[c]).collect::<Vec<f64>>();
    let slope = {
        let (x, y) = (&inside[1], &inside[0]);
        let (mx, my) = (mean(x), mean(y));
        x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>()
            / x.iter().map(|a| (a - mx).powi(2)).sum::<f64>().max(1e-9)
    };
    println!();
    println!(
        "What goes with strength inside a state's class (the world's {year} season, {} schools in {kept} classes of 4 or more):",
        inside[0].len()
    );
    println!(
        "  talent (the mean overall of a school's 22 best boys today): sd {:.2} across all, {:.2} inside its class; with the season margin r {:.2} across all, {:.2} inside its class, {:.1} points a game a point",
        sd(&col(1)),
        sd(&inside[1]),
        corr(&col(1), &col(0)),
        corr(&inside[1], &inside[0]),
        slope
    );
    println!("  inside its class, r with       talent   margin   (mean across all)");
    for (t, name) in TRAITS.iter().enumerate() {
        let c = t + 2;
        println!(
            "  {:<28} {:>6.2}   {:>6.2}   {:.3}",
            name,
            corr(&inside[c], &inside[1]),
            corr(&inside[c], &inside[0]),
            mean(&col(c))
        );
    }
}

fn transfers_a_year(w: &mut World) {
    let before: Vec<usize> = w.people.iter().map(|p| p.hs).collect();
    let notes: Vec<usize> = w.people.iter().map(|p| p.notes.len()).collect();
    let ids: Vec<u32> = w.people.iter().map(|p| p.player.id).collect();
    let to = afm_engine::calendar::Date::ymd(w.options.start_year, 8, 1);
    let t = std::time::Instant::now();
    w.play_on_to(to, |_| true);
    println!();
    println!("HS3, one played year: the world on to {to:?} ({:.0}s)", t.elapsed().as_secs_f64());
    // The people list can be rebuilt as people leave: match by id.
    let was: HashMap<u32, usize> = ids.iter().enumerate().map(|(k, &id)| (id, k)).collect();
    let mut by = [0usize; 7];
    let (mut boys, mut moved, mut sits) = (0usize, 0usize, 0usize);
    let mut states: HashMap<String, (usize, usize)> = HashMap::new();
    for p in w.people.iter() {
        if p.stage != Stage::HighSchool || !(15..=17).contains(&p.school_age()) {
            continue;
        }
        let Some(&k) = was.get(&p.player.id) else { continue };
        boys += 1;
        let code = w.states[w.high_schools[before[k]].state].code.clone();
        let e = states.entry(code).or_default();
        e.0 += 1;
        let new = &p.notes[notes[k].min(p.notes.len())..];
        let boarded = new.iter().any(|n| n.contains("left home to board"));
        let mut any = false;
        for n in new {
            if let Some(r) = reason(n).map(|r| if boarded { 5 } else { r }) {
                by[r] += 1;
                any = true;
                sits += n.contains("sit out") as usize;
            }
        }
        if any || p.hs != before[k] {
            moved += 1;
            e.1 += 1;
        }
    }
    let pct = |x: usize| 100.0 * x as f64 / boys.max(1) as f64;
    println!(
        "  {boys} boys aged 15-17: {:.2}% changed school (Georgia 1.28% of athletes a year, Texas about 1.7%, Indiana about 2.6%)",
        pct(moved)
    );
    for (k, r) in REASONS.iter().enumerate() {
        println!("    {:<20} {:>6}  {:.2}%", r.0, by[k], pct(by[k]));
    }
    println!("  sat out part of a season: {sits}");
    for code in ["GA", "TX", "IN", "CA", "FL", "OH"] {
        if let Some((n, m)) = states.get(code) {
            println!("  {code}: {:.2}% of {n}", 100.0 * *m as f64 / (*n).max(1) as f64);
        }
    }
}
