//! The NFL's final cuts measured on a world's league: plays a world file on
//! to the morning of cutdown day (games on the stand-in), reads every
//! club's ranking, plays the cutdown, then on to the eve of week 1, and
//! counts where each kind of man went: this year's draft picks by round,
//! undrafted rookies, second-year undrafted men and veterans, on the 53, the
//! practice squad, reserve, or released. Then the inversions: a man
//! released while a man at least 5 points worse (true rating) at his spot
//! stayed on the 53. Real (nflverse weekly rosters, week 1 of 2021-2025):
//! drafted rookies on the 53, 207 to 224; undrafted rookies, 32 to 67; by
//! round about 0.95, 0.93, 0.91, 0.91, 0.84, 0.69, 0.59.
//! Usage: cut_check <world file> [eve out file]
//! A world already on cutdown morning plays no days before the cut.

use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::pro::Status;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

#[derive(Clone)]
struct Man {
    team: usize,
    pos: String,
    ovr: f64,
    kind: usize,
    score: f64,
    read: f64,
}

const KINDS: [&str; 10] = ["R1", "R2", "R3", "R4", "R5", "R6", "R7", "UDFA rookie", "UDFA 2nd year", "veteran"];

fn kind(w: &World, i: usize) -> usize {
    let c = w.people[i].pro.as_ref().unwrap();
    match c.draft {
        Some((y, r, _, _)) if y == w.year => (r.clamp(1, 7) - 1) as usize,
        Some(_) => 9,
        None if c.first_year == w.year => 7,
        None if c.first_year == w.year - 1 => 8,
        None => 9,
    }
}

fn where_now(w: &World, i: usize, team: usize) -> usize {
    match w.people[i].pro.as_ref() {
        Some(c) if c.team == Some(team) => match c.status {
            Status::Roster => 0,
            Status::PracticeSquad => 1,
            Status::Reserve => 2,
            _ => 3,
        },
        Some(c) if c.team.is_some() && c.status == Status::Roster => 4,
        Some(c) if c.team.is_some() => 5,
        _ => 3,
    }
}

fn report(w: &World, men: &BTreeMap<usize, Man>, when: &str) {
    println!("\n== {when} ({:?}) ==", w.today);
    println!(
        "{:<14} {:>6} {:>6} {:>6} {:>6} {:>8} {:>9} {:>9} {:>7}",
        "kind", "camp", "53", "squad", "res", "released", "53 else", "else sq", "on 53"
    );
    for (k, name) in KINDS.iter().enumerate() {
        let mut n = [0u32; 6];
        let mut tot = 0;
        for (&i, m) in men.iter().filter(|x| x.1.kind == k) {
            n[where_now(w, i, m.team)] += 1;
            tot += 1;
        }
        let share = (n[0] + n[4]) as f64 / tot.max(1) as f64;
        println!(
            "{:<14} {:>6} {:>6} {:>6} {:>6} {:>8} {:>9} {:>9} {:>7.2}",
            name, tot, n[0], n[1], n[2], n[3], n[4], n[5], share
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(&args[1])).expect("read the world");
    eprintln!("read {:?} in {:.0} s, {:?}", args[1], t0.elapsed().as_secs_f64(), w.today);
    w.options.engine_from = Some(2100);
    while w.today < w.dates.cutdown.date {
        w.advance_day();
    }
    eprintln!("cutdown morning {:?} after {:.0} s", w.today, t0.elapsed().as_secs_f64());
    if let Some(out) = args.get(2) {
        afm_engine::save::write_world(&w, Path::new(out), "cut_check", "cut_check", None).expect("write the world");
    }
    // Every club's ranking on the morning of the cut.
    let mut men: BTreeMap<usize, Man> = BTreeMap::new();
    for t in 0..w.clubs.len() {
        let scores = afm_engine::debug::cut_scores(&w, t);
        for (i, s, read) in scores {
            men.insert(
                i,
                Man {
                    team: t,
                    pos: w.people[i].player.position.name().to_string(),
                    ovr: w.people[i].player.overall(),
                    kind: kind(&w, i),
                    score: s,
                    read,
                },
            );
        }
    }
    let cut_day = w.dates.cutdown.date;
    let claims = |w: &World| w.market.years.iter().map(|m| m.waiver_claims).sum::<u32>();
    let c0 = claims(&w);
    while w.today <= cut_day.add(1) {
        w.advance_day();
    }
    println!("waiver claims on cutdown day and the day after: {} (real 2026: 33)", claims(&w) - c0);
    report(&w, &men, "after the cut");

    // Inversions at the cut: released (not squad, not reserve) while a man
    // at least 5 points worse at his spot stayed on his club's 53.
    let mut inv = [0u32; 10];
    let mut kept_by = [0u32; 10];
    let mut gaps = Vec::new();
    let mut by_club: BTreeMap<usize, u32> = BTreeMap::new();
    for (&i, m) in &men {
        if where_now(&w, i, m.team) != 3 {
            continue;
        }
        let worst = men
            .iter()
            .filter(|&(&j, o)| o.team == m.team && o.pos == m.pos && where_now(&w, j, o.team) == 0)
            .min_by(|a, b| a.1.ovr.same_cmp(&b.1.ovr).then(a.0.cmp(b.0)));
        if let Some((_, o)) = worst
            && m.ovr >= o.ovr + 5.0
        {
            inv[m.kind] += 1;
            kept_by[o.kind] += 1;
            gaps.push(m.ovr - o.ovr);
            *by_club.entry(m.team).or_default() += 1;
        }
    }
    println!("\nreleased while a man 5+ worse at his spot stayed on the 53 (by the released man's kind):");
    for (k, name) in KINDS.iter().enumerate() {
        println!("  {name:<14} released {:>4}   kept over them {:>4}", inv[k], kept_by[k]);
    }
    if !gaps.is_empty() {
        let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
        println!("  total {}, mean gap {mean:.1}", gaps.len());
    }
    let mut clubs: Vec<(u32, usize)> = by_club.iter().map(|(&t, &n)| (n, t)).collect();
    clubs.sort_by(|a, b| b.cmp(a));
    let top: Vec<String> = clubs.iter().take(6).map(|&(n, t)| format!("{} {n}", w.nfl[t].name)).collect();
    println!("  most by a club: {}", top.join(", "));

    // How true each club's read is: true rating against the read, and the
    // score's lead over the true rating by kind.
    println!("\nmorning read and score less true rating, by kind (mean):");
    for (k, name) in KINDS.iter().enumerate() {
        let v: Vec<&Man> = men.values().filter(|m| m.kind == k).collect();
        if v.is_empty() {
            continue;
        }
        let n = v.len() as f64;
        let ovr = v.iter().map(|m| m.ovr).sum::<f64>() / n;
        let read = v.iter().map(|m| m.read - m.ovr).sum::<f64>() / n;
        let sd = (v.iter().map(|m| (m.read - m.ovr).same_powi(2)).sum::<f64>() / n).sqrt();
        let score = v.iter().map(|m| m.score - m.ovr).sum::<f64>() / n;
        println!("  {name:<14} true {ovr:5.1}  read-true {read:+5.2} (rms {sd:4.2})  score-true {score:+5.2}");
    }
    // Kept against not, by kind: true rating, true potential and age.
    println!("\nkept on the 53 against not (squad or released), by kind: true, potential, age");
    for (k, name) in KINDS.iter().enumerate() {
        let mut row = String::new();
        for kept in [true, false] {
            let v: Vec<usize> = men
                .iter()
                .filter(|&(&i, m)| {
                    m.kind == k && (where_now(&w, i, m.team) == 0) == kept && where_now(&w, i, m.team) != 2
                })
                .map(|(&i, _)| i)
                .collect();
            let n = v.len().max(1) as f64;
            let ovr = v.iter().map(|&i| w.people[i].player.overall()).sum::<f64>() / n;
            let pot = v.iter().map(|&i| afm_engine::debug::person_potential(&w.people[i])).sum::<f64>() / n;
            let age = v.iter().map(|&i| w.people[i].player.age as f64).sum::<f64>() / n;
            row += &format!(
                "  {} n {:>4} true {ovr:5.1} pot {pot:5.1} age {age:4.1}",
                if kept { "kept" } else { "not " },
                v.len()
            );
        }
        println!("  {name:<14}{row}");
    }
    // Undrafted rookies kept on the 53 by club.
    let mut ud: BTreeMap<usize, u32> = BTreeMap::new();
    for (&i, m) in &men {
        if m.kind == 7 && where_now(&w, i, m.team) == 0 {
            *ud.entry(m.team).or_default() += 1;
        }
    }
    let mut v: Vec<(u32, usize)> = ud.iter().map(|(&t, &n)| (n, t)).collect();
    v.sort_by(|a, b| b.cmp(a));
    let top: Vec<String> = v.iter().take(8).map(|&(n, t)| format!("{} {n}", w.nfl[t].name)).collect();
    println!("\nundrafted rookies kept on the 53, most by a club: {}", top.join(", "));
    // The clubs that kept most: their camp by spot.
    for &(_, t) in v.iter().take(3) {
        let camp = men.values().filter(|m| m.team == t).count();
        println!("  {} camp {camp}:", w.nfl[t].name);
        let mut spots: BTreeMap<String, (u32, u32, u32, u32, f64)> = BTreeMap::new();
        for (&i, m) in men.iter().filter(|x| x.1.team == t) {
            let e = spots.entry(m.pos.clone()).or_default();
            e.0 += 1;
            if where_now(&w, i, t) == 0 {
                e.1 += 1;
                if m.kind == 7 {
                    e.2 += 1;
                    e.4 += m.ovr;
                }
            }
            if m.kind == 7 {
                e.3 += 1;
            }
        }
        for (pos, e) in &spots {
            println!(
                "    {pos:<4} camp {:>2} kept {:>2}  udfa in camp {:>2} kept {:>2} (true {:.1})",
                e.0,
                e.1,
                e.3,
                e.2,
                if e.2 > 0 { e.4 / e.2 as f64 } else { 0.0 }
            );
        }
    }
    // Each club's 53 by spot after the cut.
    println!("\nthe 53 by spot after the cut: mean, fewest, tenth, median, ninetieth, most");
    for pos in afm_engine::positions::Position::ALL {
        let mut v: Vec<u32> = (0..w.clubs.len())
            .filter(|&t| men.values().any(|m| m.team == t))
            .map(|t| {
                w.clubs[t]
                    .roster
                    .iter()
                    .filter(|&&i| {
                        w.people[i].player.position == pos
                            && w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster)
                    })
                    .count() as u32
            })
            .collect();
        v.sort();
        let n = v.len();
        let mean = v.iter().sum::<u32>() as f64 / n.max(1) as f64;
        println!(
            "  {:<5} {mean:4.1} {:>3} {:>3} {:>3} {:>3} {:>3}",
            pos.name(),
            v[0],
            v[n / 10],
            v[n / 2],
            v[(9 * n) / 10],
            v[n - 1]
        );
    }
    // Camp sizes.
    let mut sizes: Vec<usize> = (0..w.clubs.len()).map(|t| men.values().filter(|m| m.team == t).count()).collect();
    sizes.sort();
    println!("camp sizes: {sizes:?}");

    // On to the eve of week 1: claims and the first week's moves.
    let kick = w.dates.nfl_kickoff;
    while w.today < kick {
        w.advance_day();
    }
    report(&w, &men, "eve of week 1");
    eprintln!("done in {:.0} s", t0.elapsed().as_secs_f64());
}
