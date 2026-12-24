//! Signing day measured (sanity check J15): a small world, its history's
//! recruiting counts by year, then its next cycle played on to February's
//! signing day. On the morning of December's early period and of February's
//! signing day it reads every FBS program's class against the board's places
//! (`counts::places_left`), and the day after, where each of the morning's
//! commitments signed: with his school, elsewhere, or not yet. Run it on two
//! builds and compare.
//!
//! It also follows the played-on cycle day by day for the commitments an AI
//! staff pushed off for a transfer (`portal_room`): who pushed by level, the
//! kids' stars and where they signed by the end. And it reads the portal's
//! records for every cycle the world holds: entrants, landings by level and
//! the January window's landings, for the real counts in
//! `docs/research/fbs-classes-and-portal-real.md`. Last, the men who moved
//! down to a junior college: the falls they had behind them, and any who
//! signed with a four-year school before a fall there (none should).
//!
//! `sign_check [scale] [history_years] [seed]` (defaults 0.05, 3, 401).

use afm_engine::calendar::Date;
use afm_engine::world::data::Division;
use afm_engine::world::front_office::college as desk;
use afm_engine::world::{World, WorldOptions, counts};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// The morning's read: each FBS program's (aid committed, places left,
/// plan places), and every commitment of the class (player id, program,
/// walk-on): ids, since the world's people move overnight.
struct Morning {
    day: Date,
    year: i32,
    programs: Vec<(usize, usize, usize, usize)>,
    commits: Vec<(u32, usize, bool)>,
}

/// The log's recruiting columns, one line.
fn log_line(l: &afm_engine::world::CalendarLog) -> String {
    let d = l.signed_by_division;
    format!(
        "{} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        l.year,
        l.commits,
        l.decommits,
        l.no_place,
        l.commits_pushed,
        l.offers_pulled,
        l.commits_dropped,
        l.flips,
        l.signed_early,
        l.signed_late,
        d[0][0],
        d[0][1],
        d[1][0],
        d[1][1]
    )
}

/// A program's level as the push and portal read-outs group it.
fn level(w: &World, j: usize) -> &'static str {
    let p = &w.programs[j];
    match p.division {
        Division::FBS if p.power_four() => "FBS Power 4",
        Division::FBS => "FBS Group of 5",
        Division::FCS => "FCS",
        Division::D2 => "Division II",
        Division::NAIA => "NAIA",
        Division::D3 => "Division III",
        Division::JUCO => "junior college",
    }
}

const LEVELS: [&str; 7] =
    ["FBS Power 4", "FBS Group of 5", "FCS", "Division II", "NAIA", "Division III", "junior college"];

/// A commitment an AI staff pushed off for a transfer (`portal_room`),
/// seen the day it happened: the kid, the school, the day, his stars.
struct Push {
    id: u32,
    from: usize,
    day: Date,
    stars: u8,
}

fn stars_of(p: &afm_engine::world::Person) -> u8 {
    if p.player.position.is_specialist() { p.camp_stars } else { p.stars }
}

/// Every unsigned commitment today: player id to (school, his notes so
/// far), so tomorrow reads only the notes written overnight.
fn commitments(w: &World) -> std::collections::HashMap<u32, (usize, usize)> {
    w.people
        .iter()
        .filter(|p| p.cal.signed.is_none())
        .filter_map(|p| p.cal.commit.map(|c| (p.player.id, (c.0, p.notes.len()))))
        .collect()
}

/// The words `class_places::no_place` writes for a push (`Told::Transfer`).
const PUSHED: &str = "it had taken a transfer at his position";

/// Yesterday's commitments that ended today with a push's note.
fn pushed_today(w: &World, before: &std::collections::HashMap<u32, (usize, usize)>, out: &mut Vec<Push>) {
    for p in &w.people {
        let Some(&(j, seen)) = before.get(&p.player.id) else { continue };
        if p.cal.commit.is_some_and(|c| c.0 == j) {
            continue;
        }
        if p.notes.get(seen..).is_some_and(|new| new.iter().any(|n| n.contains(PUSHED))) {
            out.push(Push { id: p.player.id, from: j, day: w.today, stars: stars_of(p) });
        }
    }
}

fn pushes_report(w: &World, pushes: &[Push]) {
    println!("\n== commitments pushed off for a transfer in the played-on cycle (portal_room) ==");
    println!("total {}", pushes.len());
    let mut by = std::collections::BTreeMap::new();
    for x in pushes {
        *by.entry(level(w, x.from)).or_insert(0usize) += 1;
    }
    for l in LEVELS {
        if let Some(n) = by.get(l) {
            println!("  by {l}: {n}");
        }
    }
    let mut schools = std::collections::HashMap::new();
    for x in pushes {
        *schools.entry(x.from).or_insert(0usize) += 1;
    }
    let mut top: Vec<_> = schools.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!(
        "schools that pushed: {}; most at one school: {}",
        schools.len(),
        top.first().map(|x| format!("{} ({})", w.program_name(*x.0), x.1)).unwrap_or_default()
    );
    for (j, n) in top.iter().take(10) {
        println!("  {} ({}): {n}", w.program_name(**j), level(w, **j));
    }
    let mut months = std::collections::BTreeMap::new();
    for x in pushes {
        *months.entry((x.day.year(), x.day.month())).or_insert(0usize) += 1;
    }
    print!("by month:");
    for ((y, m), n) in &months {
        print!(" {y}-{m:02}:{n}");
    }
    println!();
    let mut stars = [0usize; 6];
    for x in pushes {
        stars[(x.stars as usize).min(5)] += 1;
    }
    println!(
        "pushed kids' stars: unrated {}, 2 {}, 3 {}, 4 {}, 5 {}",
        stars[0] + stars[1],
        stars[2],
        stars[3],
        stars[4],
        stars[5]
    );
    let at: std::collections::HashMap<u32, usize> =
        w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let (mut same, mut open, mut committed) = (0, 0, 0);
    let mut signed = std::collections::BTreeMap::new();
    for x in pushes {
        let Some(&i) = at.get(&x.id) else { continue };
        let p = &w.people[i];
        match (p.cal.signed, p.cal.commit) {
            (Some(s), _) if s.program == x.from => same += 1,
            (Some(s), _) => *signed.entry(level(w, s.program)).or_insert(0usize) += 1,
            (None, Some(_)) => committed += 1,
            (None, None) => open += 1,
        }
    }
    let elsewhere: usize = signed.values().sum();
    println!(
        "where they are at the end: {elsewhere} signed elsewhere, {same} signed with the school that pushed them, {committed} committed and unsigned, {open} open"
    );
    for l in LEVELS {
        if let Some(n) = signed.get(l) {
            println!("  signed at {l}: {n}");
        }
    }
}

/// The portal's records for every cycle the world holds (label = the
/// season just played): FBS and FCS entrants, where they landed, the
/// landings at each level from any origin and those decided in the
/// January window.
fn portal_report(w: &World) {
    let recs = &w.recruiting_log.portal;
    let mut labels: Vec<i32> = recs.iter().map(|r| r.year).collect();
    labels.sort_unstable();
    labels.dedup();
    println!("\n== the portal by cycle (label = the season just played; landings at a level from any origin) ==");
    println!(
        "label level entrants landed_anywhere went_back landings_here from_same_level january_landings_here per_program programs_20plus"
    );
    for &y in &labels {
        for (d, name) in [(Division::FBS, "FBS"), (Division::FCS, "FCS")] {
            let entrants = recs.iter().filter(|r| r.year == y && r.from == d).count();
            let landed = recs.iter().filter(|r| r.year == y && r.from == d && r.to.is_some()).count();
            let back = recs.iter().filter(|r| r.year == y && r.from == d && r.returned).count();
            let here: Vec<_> = recs.iter().filter(|r| r.year == y && r.to == Some(d)).collect();
            let same = here.iter().filter(|r| r.from == d).count();
            let january = here.iter().filter(|r| r.decided.year() == y + 1 && r.decided.month() == 1).count();
            let mut per = std::collections::HashMap::new();
            for r in &here {
                if let Some(j) = r.to_program {
                    *per.entry(j).or_insert(0usize) += 1;
                }
            }
            let programs =
                (0..w.programs.len()).filter(|&j| w.programs[j].division == d && w.programs[j].plays(y)).count().max(1);
            let twenty = per.values().filter(|&&n| n >= 20).count();
            println!(
                "{y} {name} {entrants} {landed} {back} {} {same} {january} {:.1} {twenty}",
                here.len(),
                here.len() as f64 / programs as f64
            );
        }
    }
}

/// The men who left a four-year school for a junior college: how many falls
/// each had on a college roster before (a redshirt or a sit counts here, so
/// a man with one season used may show two), and who signed back up without
/// a fall at the junior college.
fn juco_report(w: &World) {
    let juco = |c: usize| w.programs[c].division == Division::JUCO;
    let mut falls = [0usize; 6];
    let (mut back, mut same) = (0usize, 0usize);
    for p in &w.people {
        for k in 1..p.path.len() {
            let (from, c) = (p.path[k - 1], p.path[k]);
            if juco(from) || !juco(c) {
                continue;
            }
            let there = p.college_staff.iter().position(|s| s.1 == c);
            let before = there.unwrap_or(p.college_staff.iter().take_while(|s| p.path[..k].contains(&s.1)).count());
            falls[before.min(5)] += 1;
            let next = p.path.get(k + 1).copied().or(p.cal.signed.map(|s| s.program));
            if there.is_none()
                && let Some(n) = next.filter(|&n| !juco(n))
            {
                back += 1;
                same += (n == from) as usize;
            }
        }
    }
    println!("\n== four-year men who moved to a junior college (everyone still on the books) ==");
    println!("by falls on a college roster before: {falls:?} (0 to 5 or more)");
    println!(
        "signed with a four-year school before a fall there: {back}, {same} of them with the school they had left"
    );
}

fn fbs(w: &World) -> Vec<usize> {
    (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS && w.programs[j].plays(w.year)).collect()
}

fn morning(w: &World) -> Morning {
    let year = desk::next_class(w);
    let programs = fbs(w)
        .into_iter()
        .map(|j| {
            let c = counts::class(w, j, year);
            let left = counts::places_left(w, j);
            let o = desk::outlook(w, j);
            (j, c.aid_committed(), left.open, o.slots)
        })
        .collect();
    let commits = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.cal.signed.is_none())
        .filter_map(|(_, p)| p.cal.commit.map(|c| (p.player.id, c.0, c.2)))
        .filter(|&(_, j, _)| w.programs[j].division == Division::FBS)
        .collect();
    Morning { day: w.today, year, programs, commits }
}

fn after(w: &World, m: &Morning) {
    println!("\n== {:?}, class of {} (FBS) ==", m.day, m.year);
    let over: Vec<_> = m.programs.iter().filter(|p| p.1 > p.3).collect();
    let extra: usize = over.iter().map(|p| p.1 - p.3).sum();
    let committed: usize = m.programs.iter().map(|p| p.1).sum();
    let left: usize = m.programs.iter().map(|p| p.2).sum();
    println!(
        "morning: {} programs, {committed} scholarship commitments, {left} places left on the boards, {} classes over their places by {extra}",
        m.programs.len(),
        over.len()
    );
    let over_at: std::collections::HashSet<usize> = over.iter().map(|p| p.0).collect();
    let (mut kept, mut lost_over, mut lost_room, mut open) = (0, 0, 0, 0);
    // Of those who signed elsewhere: chose another school (a flip on his
    // letter) or were told there was no place (no flip, lane J16).
    let (mut flipped, mut told) = (0, 0);
    let mut walk = [0usize; 3];
    let at: std::collections::HashMap<u32, usize> =
        w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    for &(id, j, walk_on) in &m.commits {
        let Some(&i) = at.get(&id) else { continue };
        let p = &w.people[i];
        let k = match p.cal.signed {
            Some(s) if s.program == j => 0,
            Some(_) => 1,
            None if p.cal.commit.is_some_and(|c| c.0 == j) => 2,
            None => 1,
        };
        if walk_on {
            walk[k] += 1;
            continue;
        }
        if k == 1 {
            match p.cal.signed {
                Some(s) if s.flipped => flipped += 1,
                Some(_) => told += 1,
                None => {}
            }
        }
        match k {
            0 => kept += 1,
            1 if over_at.contains(&j) => lost_over += 1,
            1 => lost_room += 1,
            _ => open += 1,
        }
    }
    println!(
        "scholarship commitments: {kept} signed with their school, {} went elsewhere ({lost_over} from a class over its places, {lost_room} from one with room), {open} still committed and unsigned",
        lost_over + lost_room
    );
    println!(
        "of those signed elsewhere: {flipped} chose another school (a flip on his letter), {told} signed with no flip (told there was no place)"
    );
    println!("walk-on commitments: {} signed there, {} elsewhere, {} unsigned", walk[0], walk[1], walk[2]);
    let mut sizes: Vec<usize> = m
        .programs
        .iter()
        .map(|&(j, ..)| {
            let c = counts::class(w, j, m.year);
            c.aid.iter().map(|x| x[1] + x[2]).sum()
        })
        .collect();
    sizes.sort_unstable();
    let n = sizes.len().max(1);
    let sum: usize = sizes.iter().sum();
    println!(
        "scholarship signees by program: total {sum}, mean {:.1}, low {}, median {}, high {}",
        sum as f64 / n as f64,
        sizes.first().copied().unwrap_or(0),
        sizes[n / 2],
        sizes.last().copied().unwrap_or(0)
    );
    print!("by program (index:signees):");
    for &(j, ..) in &m.programs {
        let c = counts::class(w, j, m.year);
        let s: usize = c.aid.iter().map(|x| x[1] + x[2]).sum();
        print!(" {j}:{s}");
    }
    println!();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let history: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(401);
    let t = std::time::Instant::now();
    let mut w =
        World::new(WorldOptions { seed, scale, history_years: history, engine_from: Some(2100), ..Default::default() });
    eprintln!("built in {:.0} s, {:?}", t.elapsed().as_secs_f64(), w.today);
    println!("== history: recruiting counts by year ==");
    println!(
        "year commits decommits no_place pushed offers_pulled commits_dropped flips signed_early signed_late fbs_before_feb fbs_feb fcs_before_feb fcs_feb"
    );
    for l in &w.log_history {
        println!("{}", log_line(l));
    }
    let (early, final_day) = (w.dates.early_signing, w.dates.signing_day);
    let mut pending: Option<Morning> = None;
    let mut pushes = Vec::new();
    for _ in 0..400 {
        if let Some(m) = pending.take() {
            after(&w, &m);
        }
        if Some(w.today) == early || w.today == final_day {
            pending = Some(morning(&w));
        }
        if w.today > final_day {
            break;
        }
        let before = commitments(&w);
        w.advance_day();
        pushed_today(&w, &before, &mut pushes);
    }
    println!("\n== the played-on cycle's log so far (same columns as the history) ==");
    for l in &w.log_history {
        if l.year >= w.log.year {
            println!("{}", log_line(l));
        }
    }
    println!("{}", log_line(&w.log));
    pushes_report(&w, &pushes);
    portal_report(&w);
    juco_report(&w);
    let peak = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines().find(|l| l.starts_with("VmHWM")).map(|l| l.split_whitespace().nth(1).unwrap_or("").to_string())
        })
        .unwrap_or_default();
    eprintln!("done in {:.0} s, peak resident {peak} kB", t.elapsed().as_secs_f64());
}
