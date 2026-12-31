//! Your June camp by your name (national recruiting lane NR9,
//! `world/scouting/camp.rs`) measured on a played world: for the programs
//! named (or a spread of them) and for each level, the June's one-day camps
//! and the kids expected at each at full size, who they are (stars, the
//! program's own board, how much of that board comes), how many states they
//! come from, how far, and their families' money. Real camps (read in
//! search results, most pages can't be opened from here): Alabama 560 at
//! its first high school camp of a June (about 2010), Clemson over 500 a
//! day over several days (June 2025), Penn State over 300 to nearly 350 a
//! day at three to six camps a June (2022 to 2026), Nebraska over 300 (June
//! 2025), Ohio State "hundreds" at each of four to nine; one big day a June
//! at Buffalo (559, 187 of them from Canada, 6 June 2026) and Florida A&M
//! (nearly 400, 6 June 2026; over 200 in 2024); Western Michigan's limited
//! to 150; Saint Francis (NAIA) nearly 70. Signees who had camped there:
//! North Dakota State 182 of 241 over eight classes, South Dakota State 20
//! of 22 (2019).
//! Then the satellite camps (lane NR10) each named program's staff would
//! plan, each with its expected crowd. Real satellite camps: Michigan's at
//! University School and USF 409 and 426 (June 2016), Atlanta with Georgia
//! about 200 (2016), Valdosta State's camp with Michigan over 700.
//! With `combines` after the world file, only the open combine circuit (lane
//! NR11, `world/combines.rs`): each stop's expected crowd this spring at
//! full size, by stars, miles and money. Real stops (Rivals, 2018-19):
//! Dallas 1,530, Chicago and Tampa more than 1,200, Miami nearly 1,000,
//! Charlotte more than 700; more than 18,000 kids a year over 14 combines
//! and 12 invitation camps.
//! With `staffs` after the world file, only the AI staffs on the national
//! channels (lane NR15, `world/ground/channels.rs`): each level's areas on
//! the map and by air, spring stops and satellite camps, June's satellite
//! camps so far with the staffs at each host and the kids who were timed
//! there, and the busiest schools' own camps. Real: SMU's mega camp and
//! Mercer's bring dozens of staffs to one campus.
//! Usage: camp_check <world file | new [scale] [history_years] [seed] [out]> [program ...]
//! (`new` defaults: 0.05, 3, 709; stand-in games, played on to the second
//! Saturday of June and written to `out`)

use afm_engine::same::Same;
use std::collections::BTreeMap;

use afm_engine::world::data::Division;
use afm_engine::world::scouting::{camp, dept, satellite};
use afm_engine::world::{World, WorldOptions, combines, geo, ground, times};

const NAMED: [&str; 17] = [
    "Alabama",
    "Ohio State",
    "Texas",
    "Clemson",
    "Penn State",
    "Florida State",
    "Iowa State",
    "Vanderbilt",
    "Boise State",
    "Toledo",
    "Buffalo",
    "Marshall",
    "North Dakota State",
    "Florida A&M",
    "Stephen F. Austin",
    "South Dakota State",
    "Montana",
];

/// One camp day's expected crowd at full size.
struct Crowd {
    all: f64,
    /// The one-day camps the June's sign-ups need.
    days: usize,
    /// The chance a kid on the board comes this June: all of them, the ones
    /// with the program's offer, and the ones committed to it.
    comes: (f64, f64, f64),
    /// The crowd by stars: none, one or two, three, four or five.
    stars: [f64; 4],
    board: f64,
    states: f64,
    far: f64,
    money: f64,
    schools: f64,
}

fn crowd(w: &World, prog: usize) -> Crowd {
    let scale = w.options.scale;
    let watch: std::collections::HashSet<usize> = dept::watch(w, prog).into_iter().collect();
    // A small world's board is as big as a full one's, out of fewer kids.
    let board_up = (1.0 / scale).min(320.0 / watch.len().max(1) as f64).max(1.0);
    let home = geo::campus(w.programs[prog].state, &w.programs[prog].city);
    let mut by: BTreeMap<usize, f64> = BTreeMap::new();
    let mut schools: BTreeMap<usize, f64> = BTreeMap::new();
    let odds = camp::odds(w, prog, w.dates.season);
    let june: f64 = odds.iter().map(|x| x.1 * if watch.contains(&x.0) { board_up } else { 1.0 / scale }).sum();
    let days = camp::dates_for(june, w.dates.season).len();
    let offered = |i: usize| {
        let c = &w.people[i].cal;
        c.offers.contains(&prog) || c.early_offers.iter().any(|o| o.0 == prog)
    };
    let mean = |f: &dyn Fn(usize) -> bool| {
        let n = watch.iter().filter(|&&i| f(i)).count().max(1) as f64;
        odds.iter().filter(|x| watch.contains(&x.0) && f(x.0)).map(|x| x.1).sum::<f64>() / n
    };
    let committed = |i: usize| w.people[i].cal.commit.is_some_and(|c| c.0 == prog);
    let comes = (mean(&|_| true), mean(&offered), mean(&committed));
    let mut c =
        Crowd { all: 0.0, days, comes, stars: [0.0; 4], board: 0.0, states: 0.0, far: 0.0, money: 0.0, schools: 0.0 };
    for (i, chance) in odds {
        let p = &w.people[i];
        let mine = watch.contains(&i);
        // Each kid comes on one of the days.
        let n = chance / days as f64 * if mine { board_up } else { 1.0 / scale };
        c.all += n;
        if mine {
            c.board += n;
        }
        c.stars[[0, 1, 1, 2, 3, 3][p.stars.min(5) as usize]] += n;
        let h = &w.high_schools[p.hs];
        *by.entry(h.state).or_default() += n;
        *schools.entry(p.hs).or_default() += n;
        c.money += n * p.family_money();
        if geo::miles_between(geo::place(h.state, &h.town), home) > 250.0 {
            c.far += n;
        }
    }
    c.states = by.values().map(|n| 1.0 - (-n).same_exp()).sum();
    // Schools that send three or more (Poisson).
    c.schools = schools.values().map(|&n| 1.0 - (-n).same_exp() * (1.0 + n + n * n / 2.0)).sum();
    let k = c.all.max(1e-9);
    c.money /= k;
    c.far /= k;
    c
}

fn row(name: &str, w: &World, j: usize) {
    let c = crowd(w, j);
    let p = &w.programs[j];
    println!(
        "{name:<22} {:<4} name {:.2} (prestige {:.2}): {:>5.0} a day at {} camps, {:>3.0} on the board ({:.0}% of it comes in June, {:.0}% of the offered, {:.0}% of its commits), stars 0/1-2/3/4+ {:.0}/{:.0}/{:.0}/{:.0}, {:>4.1} states, {:>3.0}% past 250 miles, money {:.2}, {:.0} schools with 3+",
        format!("{:?}", p.division),
        camp::draw(w, p),
        p.prestige,
        c.all,
        c.days,
        c.board,
        100.0 * c.comes.0,
        100.0 * c.comes.1,
        100.0 * c.comes.2,
        c.stars[0],
        c.stars[1],
        c.stars[2],
        c.stars[3],
        c.states,
        100.0 * c.far,
        c.money,
        c.schools
    );
}

/// The satellite camps (lane NR10) the program's staff would plan this
/// June, best first, each with its expected crowd at full size: the kids,
/// their states, the share with no offer from anyone, the share from the
/// host's own state, its board's kids and the stars.
fn satellites(name: &str, w: &World, prog: usize) {
    let scale = w.options.scale;
    let watch: std::collections::HashSet<usize> = dept::watch(w, prog).into_iter().collect();
    let board_up = (1.0 / scale).min(320.0 / watch.len().max(1) as f64).max(1.0);
    let cands = satellite::candidates(w, prog);
    if cands.is_empty() {
        println!("{name:<22} no area worth a satellite camp");
        return;
    }
    for (area, host, worth) in cands.into_iter().take(satellite::MOST) {
        let s = satellite::Satellite {
            program: prog as u32,
            date: camp::days(w.dates.season)[0],
            host: host as u32,
            area,
            men: satellite::men_for(w, prog, area, satellite::MEN),
            by_you: false,
            done: None,
        };
        let hs = w.programs[host].state;
        let (mut all, mut none, mut home, mut board) = (0.0, 0.0, 0.0, 0.0);
        let mut stars = [0.0; 4];
        let mut by: BTreeMap<usize, f64> = BTreeMap::new();
        for (i, chance) in satellite::expected(w, &s) {
            let p = &w.people[i];
            let mine = watch.contains(&i);
            let n = chance * if mine { board_up } else { 1.0 / scale };
            all += n;
            if mine {
                board += n;
            }
            if p.cal.offers.is_empty() && p.cal.early_offers.is_empty() {
                none += n;
            }
            let st = w.high_schools[p.hs].state;
            if st == hs {
                home += n;
            }
            *by.entry(st).or_default() += n;
            stars[[0, 1, 1, 2, 3, 3][p.stars.min(5) as usize]] += n;
        }
        let states: f64 = by.values().map(|n| 1.0 - (-n).same_exp()).sum();
        let k = all.max(1e-9);
        println!(
            "{name:<22} satellite at {:<24} ({:<20}) worth {worth:.2}: {all:>5.0} kids, {states:>4.1} states, {:.0}% no offer, {:.0}% host's state, {board:.0} on the board, stars 0/1-2/3/4+ {:.0}/{:.0}/{:.0}/{:.0}",
            w.program_name(host),
            afm_engine::world::ground::areas::area(area).name,
            100.0 * none / k,
            100.0 * home / k,
            stars[0],
            stars[1],
            stars[2],
            stars[3]
        );
    }
}

/// The open combine circuit's stops (lane NR11), each with its expected
/// crowd at full size.
fn circuit(w: &World) {
    let up = 1.0 / w.options.scale;
    let mut total = 0.0;
    // This spring's, or the next one's once they are over.
    let y = w.today.year();
    let y = if combines::stops(y)[combines::COUNT - 1].date < w.today { y + 1 } else { y };
    for s in combines::stops(y) {
        let (mut all, mut far, mut money, mut drive) = (0.0, 0.0, 0.0, 0.0);
        let mut stars = [0.0; 4];
        for p in &w.people {
            let n = times::combine_odds(w, p, &s) * up;
            if n <= 0.0 {
                continue;
            }
            all += n;
            stars[[0, 1, 1, 2, 3, 3][p.stars.min(5) as usize]] += n;
            money += n * p.family_money();
            let miles = combines::miles(w, p, &s);
            drive += n * miles;
            if miles > 250.0 {
                far += n;
            }
        }
        total += all;
        let k = all.max(1e-9);
        println!(
            "{:<14} {}: {all:>5.0} kids, stars 0/1-2/3/4+ {:.0}/{:.0}/{:.0}/{:.0}, {:.0} miles on average, {:.0}% past 250, money {:.2}",
            s.city,
            afm_engine::calendar::text::short_text_year(s.date),
            stars[0],
            stars[1],
            stars[2],
            stars[3],
            drive / k,
            100.0 * far / k,
            money / k
        );
    }
    println!("{total:.0} over the spring, {:.0} a stop", total / combines::COUNT as f64);
}

/// The middle, the tenth from the top and the most of a list.
fn spread(mut v: Vec<usize>) -> String {
    v.sort_unstable();
    if v.is_empty() {
        return "none".into();
    }
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    format!("median {}, tenth from the top {}, most {}", at(0.5), at(0.9), at(1.0))
}

/// The AI staffs on the national channels (lane NR15).
fn staffs(w: &World) {
    let ai = &w.ground.ai;
    println!("{} ties between high school coaches and AI staffs", ai.ties.0.len());
    for d in [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO] {
        for power in [true, false] {
            let of: Vec<usize> = (0..w.programs.len())
                .filter(|&j| w.programs[j].division == d && w.programs[j].plays(w.year))
                .filter(|&j| (d == Division::FBS && w.programs[j].prestige >= 0.6) == power)
                .collect();
            if of.is_empty() {
                continue;
            }
            let (mut on, mut air, mut own) = (0, 0, 0);
            for &j in &of {
                let areas: std::collections::BTreeSet<u16> =
                    ground::ai::beats_of(w, j).iter().flat_map(|b| b.areas.iter().copied()).collect();
                on += areas.len();
                air += areas.iter().filter(|&&a| ground::areas::trip_to_area(w, j, a).flight()).count();
                own +=
                    areas.iter().filter(|&&a| ground::areas::table()[a as usize].state == w.programs[j].state).count();
            }
            let stops: usize = of.iter().map(|&j| ground::ai::stops_of(w, j).len()).sum();
            let sats = ai.satellites.iter().filter(|s| of.binary_search(&(s.prog as usize)).is_ok()).count();
            let n = of.len() as f64;
            println!(
                "{d:?}{}: {} programs, areas {:.1} ({:.1} in state, {:.1} by air), spring stops {:.1}, satellite camps {:.1}",
                match (d == Division::FBS, power) {
                    (true, true) => " at 0.6 prestige or more",
                    (true, false) => " below 0.6",
                    _ => "",
                },
                of.len(),
                on as f64 / n,
                own as f64 / n,
                air as f64 / n,
                stops as f64 / n,
                sats as f64 / n
            );
        }
    }
    // The kids timed at each school's camps this June, by day.
    let june = w.dates.season;
    let mut there: BTreeMap<(usize, afm_engine::calendar::Date), std::collections::BTreeSet<u32>> = BTreeMap::new();
    for (&id, times) in &w.times.by_id {
        for t in times.iter().filter(|t| t.date.year() == june) {
            if let times::At::Camp(host) = t.at {
                there.entry((host as usize, t.date)).or_default().insert(id);
            }
        }
    }
    let mut sites: BTreeMap<(usize, afm_engine::calendar::Date), usize> = BTreeMap::new();
    for s in ai.satellites.iter().filter(|s| s.date.year() == june && s.date <= w.today) {
        *sites.entry((s.host as usize, s.date)).or_default() += 1;
    }
    let kids = |k: &(usize, afm_engine::calendar::Date)| there.get(k).map_or(0, |v| v.len());
    println!(
        "satellite camps held so far: {}, staffs at each: {}; kids at each: {}",
        sites.len(),
        spread(sites.values().copied().collect()),
        spread(sites.keys().map(kids).collect())
    );
    let mut top: Vec<_> = sites.iter().map(|(k, &n)| (n, *k)).collect();
    top.sort_by(|a, b| b.cmp(a));
    for (n, k) in top.iter().take(8) {
        println!("  {} on {:?}: {n} staffs, {} kids", w.program_name(k.0), k.1, kids(k));
    }
    let mut own: BTreeMap<usize, usize> = BTreeMap::new();
    for (k, v) in &there {
        if !sites.contains_key(k) {
            *own.entry(k.0).or_default() += v.len();
        }
    }
    println!("kids timed at each school's own camps this June: {}", spread(own.values().copied().collect()));
    let mut top: Vec<_> = own.into_iter().map(|(h, n)| (n, h)).collect();
    top.sort_by(|a, b| b.cmp(a));
    for (n, h) in top.iter().take(12) {
        println!("  {}: {n}", w.program_name(*h));
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut w = if args.first().is_some_and(|a| a == "new") {
        let num = |k: usize| args.get(k).and_then(|s| s.parse::<f64>().ok());
        let (scale, years, seed) =
            (num(1).unwrap_or(0.05), num(2).unwrap_or(3.0) as u32, num(3).unwrap_or(709.0) as u32);
        let t = std::time::Instant::now();
        let mut w = World::new(WorldOptions {
            seed,
            scale,
            history_years: years,
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        });
        eprintln!("built in {:.0} s, today {:?}", t.elapsed().as_secs_f64(), w.today);
        while w.today < camp::days(w.dates.season.max(w.today.year()))[0] {
            w.advance_day();
        }
        eprintln!("played on to {:?} at {:.0} s", w.today, t.elapsed().as_secs_f64());
        if let Some(out) = args.get(4) {
            afm_engine::save::write_world(&w, std::path::Path::new(out), "camp_check", "camp_check", None)
                .expect("write the world file");
        }
        args.clear();
        w
    } else {
        let path = args.remove(0);
        afm_engine::save::open_world(std::path::Path::new(&path)).expect("read the world file")
    };
    let _ = &mut w;
    println!("World seed {}, scale {}, {:?}, season {}", w.options.seed, w.options.scale, w.today, w.dates.season);
    if args.first().is_some_and(|a| a == "combines") {
        circuit(&w);
        return;
    }
    if args.first().is_some_and(|a| a == "staffs") {
        staffs(&w);
        return;
    }
    let named: Vec<String> = if args.is_empty() { NAMED.iter().map(|s| s.to_string()).collect() } else { args };
    for n in &named {
        if let Some(j) = (0..w.programs.len()).find(|&j| w.program_name(j) == *n) {
            row(n, &w, j);
        }
    }
    println!();
    for n in &named {
        if let Some(j) = (0..w.programs.len()).find(|&j| w.program_name(j) == *n) {
            satellites(n, &w, j);
        }
    }
    let t = std::time::Instant::now();
    let n = camp::odds(&w, 0, w.dates.season).len();
    println!("\none read of a June's odds, {n} kids: {:.2} s\n", t.elapsed().as_secs_f64());
    for d in [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3] {
        let mut v: Vec<(f64, f64, usize)> = (0..w.programs.len())
            .filter(|&j| w.programs[j].division == d && w.programs[j].plays(w.year))
            // One program in five.
            .filter(|&j| j % 5 == 0)
            .map(|j| {
                let c = crowd(&w, j);
                (c.all, c.states, c.days)
            })
            .collect();
        v.sort_by(|a, b| a.0.same_cmp(&b.0));
        let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
        let line: Vec<String> = [0.0, 0.1, 0.5, 0.9, 1.0]
            .iter()
            .map(|&q| {
                let x = at(q);
                format!("{:.0} from {:.0} ({} camps)", x.0, x.1, x.2)
            })
            .collect();
        println!("{d:?} ({} programs), kids a day and states, least to most: {}", v.len(), line.join(" | "));
    }
}
