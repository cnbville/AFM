//! Early entrants (the early entrants lane): builds a world and prints,
//! for each football year, the underclassmen read in December by round,
//! who declared and withdrew, those with a degree, and where the entrants
//! went in the draft, against the NFL's real lists, then who was drafted by
//! years out of high school before NIL pay and since (`ERAS`).
//! Usage: entry_check [scale] [history_years] [seed] [engine_from] [hs]
//! (high school games on the stand-in, for speed, unless `hs` is given:
//! then they play as the test world plays them).
//!
//! `entry_check play <world file> <drafts> [standard|open] [stand-in|engine]
//! [world file to write]`: a written world played on through its next drafts,
//! each with who was drafted by round and by years out of high school beside
//! real drafts (`YEARS_OUT`), the declared by what they read in December, and
//! their ages. College and NFL games on the engine with `engine` (an Open
//! career's drafts read college film; about half an hour a season), else on
//! the stand-in (about 15 minutes). The world as it stands before the last
//! draft's December read goes to the last file, to play only that winter again.

use afm_engine::calendar::Date;
use afm_engine::same::Same;
use afm_engine::world::{Stage, World, WorldOptions};

/// Real drafted men in 100 by years out of high school (3, 4, 5, 6 or more),
/// by round and for all: the drafts of 2023 to 2026, and the high school
/// classes of 2018 to 2020, who all had a fifth season or more to play and
/// NIL pay to play it for (`data/real-world/draft_years_out.json`).
const YEARS_OUT: [([u32; 4], [u32; 4]); 8] = [
    ([59, 26, 14, 2], [59, 22, 17, 2]),
    ([30, 42, 21, 7], [33, 40, 21, 6]),
    ([17, 43, 29, 11], [27, 34, 27, 11]),
    ([15, 35, 37, 13], [14, 33, 41, 11]),
    ([10, 36, 41, 12], [14, 33, 41, 11]),
    ([9, 28, 47, 16], [8, 24, 52, 16]),
    ([5, 31, 45, 19], [8, 24, 52, 16]),
    ([20, 34, 34, 12], [23, 30, 36, 11]),
];

fn play(args: &[String]) {
    let mut w = afm_engine::save::open_world(std::path::Path::new(&args[0])).expect("read the world");
    let drafts: i32 = args[1].parse().expect("drafts");
    if args.get(2).is_some_and(|a| a == "open") {
        afm_engine::debug::open_career(&mut w);
    }
    w.options.engine_from = if args.get(3).is_some_and(|a| a == "engine") { None } else { Some(2100) };
    w.options.hs_engine_years = Some(-1000_i32 as u32);
    logs(&w);
    let first = w.today.year() + i32::from(w.today >= w.dates.draft[0].date);
    for year in first - 12..first {
        class_of(&w, year);
    }
    for year in first..first + drafts {
        if let Some(out) = args.get(4).filter(|_| year == first + drafts - 1) {
            while w.today < Date::ymd(year - 1, 12, 1) {
                w.advance_day();
            }
            afm_engine::save::write_world(&w, std::path::Path::new(out), "Before December", "entry_check", None)
                .expect("write");
        }
        while w.today < Date::ymd(year, 2, 10) {
            w.advance_day();
        }
        went(&w, year);
        while w.today < Date::ymd(year, 5, 2) {
            w.advance_day();
        }
        class_of(&w, year);
    }
    logs(&w);
}

/// Who went of the men a season's December board had with a year left to
/// play, by the round they read and their years out of high school, with the
/// middle man's NIL pay.
fn went(w: &World, year: i32) {
    println!(
        "== {year}: went of those read with a year left, by years out of high school (3, 4, 5), and their usual NIL pay"
    );
    for round in 1..=8 {
        let mut row = String::new();
        for years in 3..=5 {
            let men: Vec<_> = w
                .people
                .iter()
                .filter(|p| matches!(p.stage, Stage::College | Stage::Declared) && year - p.class_of == years)
                .filter(|p| p.cal.declare_plan.is_some() && p.cal.draft_read.is_some_and(|r| r.round == round))
                .filter(|p| round < 8 || p.cal.declare_plan == Some(true))
                .collect();
            let gone = men.iter().filter(|p| p.stage == Stage::Declared).count();
            let mut pay: Vec<f64> = men.iter().map(|p| p.nil_income).collect();
            pay.sort_by(f64::same_cmp);
            let usual = pay.get(pay.len() / 2).copied().unwrap_or(0.0);
            row.push_str(&format!("  {gone:>3} of {:<4} ({:>5.0}K)", men.len(), usual / 1000.0));
        }
        println!("  round {round} {row}");
    }
}

/// Every college man on a world's December board with a draftable read: a row
/// each with what he hears, his years out of high school, his NIL pay and
/// what he decided.
fn facts(args: &[String]) {
    let w = afm_engine::save::open_world(std::path::Path::new(&args[0])).expect("read the world");
    let year = w.dates.draft[0].date.year() + i32::from(w.today > w.dates.draft[2].date);
    println!("draft,id,years,round,advisory,pos,division,nil,plan,why,stage,graduated,season");
    for p in &w.people {
        let Some(r) = p.cal.draft_read.filter(|r| r.round <= 8) else { continue };
        let Some(c) = p.college.or(p.path.last().copied()) else { continue };
        println!(
            "{year},{},{},{},{},{:?},{:?},{:.0},{},{},{:?},{},{}",
            p.player.id,
            year - p.class_of,
            r.round,
            p.cal.advisory.unwrap_or(0),
            p.player.position,
            w.programs[c].division,
            p.nil_income,
            p.cal.declare_plan.map_or(-1, i32::from),
            p.cal.declare_why.unwrap_or(0),
            p.stage,
            p.cal.graduated,
            p.college_seasons,
        );
    }
}

/// One draft's men by round, years out of high school and age.
fn class_of(w: &World, year: i32) {
    let mut by = [[0u32; 4]; 8];
    let mut ages = [0u32; 4];
    for p in &w.people {
        let Some((y, round, ..)) = p.pro.as_ref().and_then(|c| c.draft) else { continue };
        if y != year {
            continue;
        }
        let k = (year - p.class_of).clamp(3, 6) as usize - 3;
        by[round.clamp(1, 7) as usize - 1][k] += 1;
        by[7][k] += 1;
        ages[(year - p.born.year()).clamp(22, 25) as usize - 22] += 1;
    }
    println!(
        "== the {year} draft: in 100 by years out of high school (3, 4, 5, 6 or more); real drafts of 2023-26, then classes of 2018-20"
    );
    for (r, row) in by.iter().enumerate() {
        let n = row.iter().sum::<u32>().max(1);
        let real = format!("{:?} {:?}", YEARS_OUT[r].0, YEARS_OUT[r].1);
        let name = if r == 7 { "all".to_string() } else { format!("round {}", r + 1) };
        println!("  {name:<8} {n:>4} men {:?} {real}", row.map(|x| (100 * x + n / 2) / n));
    }
    let n = ages.iter().sum::<u32>().max(1);
    println!(
        "  born 22 years before or fewer, 23, 24, 25: {:?}, real 2022-26 [35, 37, 22, 6]",
        ages.map(|x| 100 * x / n)
    );
}

/// Real drafted men in 100 by years out of high school (3, 4, 5, 6 or more),
/// by round and for all, before the first NIL winter and in the two drafts
/// after it (`data/real-world/draft_years_out.json`).
const ERAS: [(i32, i32, [[u32; 4]; 8]); 3] = [
    (
        2017,
        2020,
        [
            [55, 37, 9, 0],
            [48, 39, 13, 0],
            [17, 58, 25, 0],
            [19, 56, 24, 1],
            [19, 56, 24, 1],
            [14, 49, 36, 2],
            [14, 49, 36, 2],
            [26, 49, 24, 1],
        ],
    ),
    (
        2021,
        2022,
        [
            [53, 37, 8, 2],
            [40, 32, 27, 0],
            [25, 42, 29, 4],
            [13, 49, 35, 3],
            [13, 49, 35, 3],
            [5, 32, 51, 12],
            [5, 32, 51, 12],
            [22, 39, 34, 5],
        ],
    ),
    (
        2023,
        2026,
        [
            [59, 26, 14, 2],
            [30, 42, 22, 7],
            [17, 43, 29, 11],
            [13, 36, 39, 13],
            [13, 36, 39, 13],
            [7, 29, 46, 18],
            [7, 29, 46, 18],
            [20, 34, 34, 12],
        ],
    ),
];

/// A built world's own drafts by round and years out of high school, era by
/// era, beside the real ones.
fn eras(w: &World) {
    for (first, last, real) in &ERAS {
        let mut by = [[0u32; 4]; 8];
        for p in &w.people {
            let Some((y, round, ..)) = p.pro.as_ref().and_then(|c| c.draft) else { continue };
            if !(*first..=*last).contains(&y) {
                continue;
            }
            let k = (y - p.class_of).clamp(3, 6) as usize - 3;
            by[round.clamp(1, 7) as usize - 1][k] += 1;
            by[7][k] += 1;
        }
        println!(
            "== the drafts of {first} to {last}: in 100 by years out of high school (3, 4, 5, 6 or more), and real"
        );
        for (r, (row, real)) in by.iter().zip(real).enumerate() {
            let n = row.iter().sum::<u32>().max(1);
            let name = if r == 7 { "all".to_string() } else { format!("round {}", r + 1) };
            println!("  {name:<8} {n:>4} men {:?} {row:?} {real:?}", row.map(|x| (100 * x + n / 2) / n));
        }
    }
}

/// Each football year's early entrants from the world's own record.
fn logs(w: &World) {
    for l in w.log_history.iter().rev().take(16).rev() {
        let by: Vec<String> = l.entry_by_round.iter().map(|r| format!("{}/{}", r[1], r[0])).collect();
        println!(
            "{} draft: {} declared, {} withdrew, {} with a degree, drafted by round {:?}; went of those read, by round: {}",
            l.year + 1,
            l.declared,
            l.withdrew,
            l.declared_graduates,
            l.early_drafted,
            by.join(" ")
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "facts") {
        return facts(&args[2..]);
    }
    if args.get(1).is_some_and(|a| a == "play") {
        return play(&args[2..]);
    }
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(7);
    let engine_from: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2100);
    let t = std::time::Instant::now();
    let w = World::new(WorldOptions {
        seed,
        scale,
        history_years: years,
        engine_from: Some(engine_from),
        hs_engine_years: if args.get(5).is_some_and(|a| a == "hs") {
            WorldOptions::default().hs_engine_years
        } else {
            None
        },
        ..Default::default()
    });
    println!("built in {:.0}s (seed {seed}, scale {scale}, {years} years)", t.elapsed().as_secs_f64());
    // Real underclassmen on the NFL's list (special eligibility plus degree
    // finishers), by draft: NFL announcements and press counts.
    let real = |draft: i32| match draft {
        2021 => "128",
        2022 => "100 (73 + 27)",
        2023 => "82 (69 + 13)",
        2024 => "about 58-60",
        2025 => "70 (55 + 15)",
        2026 => "63 (42 + 21)",
        2014..=2020 => "about 95-135",
        2000..=2011 => "about 40-60",
        _ => "-",
    };
    println!(
        "{:<6} {:>8} {:>8} {:>8} {:>8} {:>6}  {:<28} {:<40} real",
        "draft", "declared", "withdrew", "net", "degree", "undraf", "drafted by round", "declared/read by Dec round"
    );
    for l in w.log_history.iter() {
        let net = l.declared as i64 - l.withdrew as i64;
        let by: Vec<String> = l.entry_by_round.iter().map(|r| format!("{}/{}", r[1], r[0])).collect();
        println!(
            "{:<6} {:>8} {:>8} {:>8} {:>8} {:>6}  {:<28} {:<40} {}",
            l.year + 1,
            l.declared,
            l.withdrew,
            net,
            l.declared_graduates,
            l.early_drafted[7],
            format!("{:?}", &l.early_drafted[..7]),
            by.join(" "),
            real(l.year + 1)
        );
    }
    eras(&w);
    // The portal by the level a man left (audit item 20's FCS lane): each
    // cycle's decided entrants, the share who landed at a Division I
    // school and anywhere, against the NCAA's and ESPN's counts.
    use afm_engine::world::data::Division;
    let levels = [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3];
    println!(
        "portal by origin (cycle label = season just played): decided entrants, landed in Division I, landed anywhere"
    );
    let first = w.recruiting_log.portal.iter().map(|r| r.year).min().unwrap_or(w.year);
    for label in first..w.year {
        let mut row = Vec::new();
        for d in levels {
            let rs: Vec<_> = w.recruiting_log.portal.iter().filter(|r| r.year == label && r.from == d).collect();
            let n = rs.len().max(1) as f64;
            let d1 = rs.iter().filter(|r| !r.returned && matches!(r.to, Some(Division::FBS | Division::FCS))).count();
            let any = rs.iter().filter(|r| !r.returned && r.to.is_some()).count();
            row.push(format!(
                "{} {} ({:.0}% D1, {:.0}% any)",
                d.name(),
                rs.len(),
                100.0 * d1 as f64 / n,
                100.0 * any as f64 / n
            ));
        }
        let real = match label {
            2022 => "real FBS 2,918, FCS 2,085",
            2024 => "real FBS over 4,900, FCS over 3,200",
            2025 => "real Division I over 6,700 (January), FBS nearly 4,000",
            _ => "",
        };
        println!("{label}: {}  {real}", row.join(", "));
    }
}
