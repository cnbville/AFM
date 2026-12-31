//! The draft's roster rules against real (thread "Compare Codex's draft rules
//! with today's", 2026-12-24): a world on draft morning (`draft_trade_check
//! play` writes one), its draft made again and again with new calls, then
//! what the clubs did that real drafts seldom or never do, beside nflverse's
//! 2000-2025 drafts (6,644 picks):
//! - kickers, punters and long snappers a draft and by round (real 2.15,
//!   1.96 and 0.35 a draft, mostly rounds 5-7, never two at one spot by one club);
//! - clubs taking two or more quarterbacks in one draft (real 12 in 26
//!   drafts, 0.46 a draft, 1.4% of clubs' drafts);
//! - a quarterback in rounds 1-3 behind a starter 31 or younger who made last
//!   season's Pro Bowl (real about 4 in 26 drafts by hand: Davis Mills 2021,
//!   Hendon Hooker 2023, Jalen Milroe 2025 and one more at most);
//! - drafts cut short, and the starting jobs that stand empty on draft morning.
//!
//! `draft_rules_check <draft morning world> [drafts]`; 40 drafts by default.
//! `draft_rules_check camp <world>` reads the clubs' books by position
//! instead (after the undrafted rush and the tryouts: 1 June).
use afm_engine::debug::draft_replays;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    let camp = a[1] == "camp";
    let path = if camp || a[1] == "trace" { &a[2] } else { &a[1] };
    let mut w = afm_engine::save::open_world(Path::new(path)).expect("read the world");
    eprintln!("read in {:.0} s, {:?}", t0.elapsed().as_secs_f64(), w.today);
    if camp {
        return camp_books(&w);
    }
    if a[1] == "trace" {
        return trace(w, a.get(3).and_then(|s| s.parse().ok()).unwrap_or(60));
    }
    let year = w.year;
    // Draft morning: the starting jobs that stand empty and how the clubs'
    // need reads them.
    let mut empty: BTreeMap<String, u32> = BTreeMap::new();
    for t in &w.nfl {
        for pos in Position::ALL {
            let have = t.depth[pos.index()]
                .iter()
                .filter(|m| m.role != Some(afm_engine::player::PlayingTime::PracticeSquad))
                .count();
            let starters = afm_engine::league::depth_slots(pos).starters;
            if have < starters {
                *empty
                    .entry(format!("{pos} {have} of {starters} (need {:.1})", afm_engine::career::need(t, pos)))
                    .or_default() += 1;
            }
        }
    }
    println!("{year} draft morning: starting jobs short of men, by club");
    for (k, n) in &empty {
        println!("  {k}: {n}");
    }
    let drafts: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(40);
    let seeds: Vec<u32> = (0..drafts).map(|k| 7919 + 104_729 * k).collect();
    let (slots, nights) = draft_replays(&mut w, &seeds);
    eprintln!("{drafts} drafts by {:.0} s", t0.elapsed().as_secs_f64());
    let n = drafts as f64;
    let clubs = afm_engine::world::franchise::active_teams_in(&w, year).len() as f64;
    println!("{drafts} drafts of {slots} picks, {clubs} clubs");
    let short = nights.iter().filter(|d| d.len() < slots).count();
    let made: usize = nights.iter().map(|d| d.len()).sum();
    println!("drafts cut short: {short} ({:.1} picks a draft of {slots})", made as f64 / n);
    // Specialists.
    for (pos, real) in [(Position::K, 2.15), (Position::P, 1.96), (Position::LS, 0.35)] {
        let mut rounds = [0u32; 7];
        let mut twice = 0;
        for d in &nights {
            let mut by: BTreeMap<usize, u32> = BTreeMap::new();
            for p in d.iter().filter(|p| p.pos == pos) {
                rounds[(p.round.clamp(1, 7) - 1) as usize] += 1;
                *by.entry(p.club).or_default() += 1;
            }
            twice += by.values().filter(|&&c| c >= 2).count();
        }
        let all: u32 = rounds.iter().sum();
        println!(
            "{pos}: {:.2} a draft (real {real}), by round {:?}, a club taking two {twice}",
            all as f64 / n,
            rounds.map(|r| format!("{:.2}", r as f64 / n))
        );
    }
    // Two or more at one spot by one club, by group (nflverse's positions
    // read coarsely: edges with the line, as its DE).
    const GROUPS: [(&str, &[Position], f64, f64); 8] = [
        ("QB", &[Position::QB], 1.4, 0.0),
        ("RB", &[Position::RB], 9.6, 0.1),
        ("WR", &[Position::WR], 25.9, 2.9),
        ("TE", &[Position::TE], 4.7, 0.6),
        ("OL", &[Position::OT, Position::IOL], 40.4, 5.9),
        ("DL", &[Position::EDGE, Position::DT], 42.7, 9.6),
        ("LB", &[Position::LB], 23.6, 3.1),
        ("DB", &[Position::CB, Position::S], 51.8, 9.5),
    ];
    // Who goes in each part of the draft (nflverse 2000-2025, 6,644 picks;
    // 1.0, 0.4 and 1.1 a draft have no group there).
    const PARTS: [(u32, u32, [f64; 8]); 3] = [
        (1, 3, [5.4, 7.4, 14.2, 5.5, 16.9, 20.0, 12.5, 20.4]),
        (4, 4, [1.4, 4.4, 4.6, 2.4, 6.2, 6.2, 4.7, 7.6]),
        (5, 7, [5.9, 11.4, 15.2, 7.7, 20.1, 20.3, 14.5, 24.0]),
    ];
    for (lo, hi, real) in PARTS {
        let line: Vec<String> = GROUPS
            .iter()
            .zip(real)
            .map(|((name, group, ..), real)| {
                let k = nights.iter().flatten().filter(|p| (lo..=hi).contains(&p.round) && group.contains(&p.pos));
                format!("{name} {:.1} ({real})", k.count() as f64 / n)
            })
            .collect();
        println!("rounds {lo}-{hi}, a draft (real): {}", line.join(", "));
    }
    println!("clubs' drafts with two or more in a group (real), and two or more in rounds 1-3 (real)");
    for (name, group, real, real3) in GROUPS {
        let (mut two, mut two3) = (0, 0);
        for d in &nights {
            let mut by: BTreeMap<usize, (u32, u32)> = BTreeMap::new();
            for p in d.iter().filter(|p| group.contains(&p.pos)) {
                let e = by.entry(p.club).or_default();
                e.0 += 1;
                e.1 += (p.round <= 3) as u32;
            }
            two += by.values().filter(|c| c.0 >= 2).count();
            two3 += by.values().filter(|c| c.1 >= 2).count();
        }
        println!(
            "  {name}: {:.1}% ({real}%), rounds 1-3 {:.1}% ({real3}%)",
            100.0 * two as f64 / (n * clubs),
            100.0 * two3 as f64 / (n * clubs)
        );
    }
    // Quarterbacks.
    let mut multi = 0;
    let mut qbs = 0;
    let mut early = 0;
    let mut behind = 0;
    let mut behind_rows: BTreeMap<String, u32> = BTreeMap::new();
    for d in &nights {
        let mut by: BTreeMap<usize, u32> = BTreeMap::new();
        for p in d.iter().filter(|p| p.pos == Position::QB) {
            qbs += 1;
            *by.entry(p.club).or_default() += 1;
            if p.round <= 3 {
                early += 1;
                let starter =
                    w.clubs.get(p.club).and_then(|c| c.depth[Position::QB.index()].first()).map(|&i| &w.people[i]);
                if let Some(s) = starter
                    && s.player.age <= 31
                    && w.nfl_book.pro_bowls.iter().any(|x| x.0 == year - 1 && x.1 == s.player.id)
                {
                    behind += 1;
                    *behind_rows
                        .entry(format!(
                            "{} behind {} ({}, {:.0}), round {}",
                            w.nfl[p.club].name,
                            s.name,
                            s.player.age,
                            s.player.overall(),
                            p.round
                        ))
                        .or_default() += 1;
                }
            }
        }
        multi += by.values().filter(|&&c| c >= 2).count();
    }
    println!(
        "QB: {:.2} a draft (real 12.2), {:.2} in rounds 1-3 (real 5.2); clubs taking two or more {:.2} a draft (real 0.46), {:.1}% of clubs' drafts (real 1.4%)",
        qbs as f64 / n,
        early as f64 / n,
        multi as f64 / n,
        100.0 * multi as f64 / (n * clubs)
    );
    println!(
        "QB in rounds 1-3 behind a Pro Bowl starter 31 or younger: {:.2} a draft (real about 0.15)",
        behind as f64 / n
    );
    for (k, c) in behind_rows {
        println!("  {k}: {c} of {drafts}");
    }
}

/// Every club's books by position: the kickers, punters, long snappers and
/// quarterbacks it carries, beside a real 90-man camp (one or two kickers and
/// punters, one or two snappers, three or four quarterbacks).
fn camp_books(w: &afm_engine::world::World) {
    let year = w.year;
    let teams = afm_engine::world::franchise::active_teams_in(w, year);
    println!("{:?}: clubs by how many they carry at each spot (roster status only)", w.today);
    let mut totals: Vec<usize> = Vec::new();
    for pos in [Position::QB, Position::K, Position::P, Position::LS] {
        let mut by: BTreeMap<usize, u32> = BTreeMap::new();
        for &t in &teams {
            let n = w.clubs[t]
                .roster
                .iter()
                .filter(|&&i| {
                    w.people[i].player.position == pos
                        && w.people[i].pro.as_ref().is_some_and(|c| c.status == afm_engine::world::pro::Status::Roster)
                })
                .count();
            *by.entry(n).or_default() += 1;
        }
        println!("  {pos}: {by:?}");
    }
    for &t in &teams {
        totals.push(w.clubs[t].roster.len());
        let mut by: BTreeMap<String, u32> = BTreeMap::new();
        for &i in &w.clubs[t].roster {
            let s = w.people[i].pro.as_ref().map_or("none".to_string(), |c| format!("{:?}", c.status));
            *by.entry(s).or_default() += 1;
        }
        let qb = w.clubs[t].roster.iter().filter(|&&i| w.people[i].player.position == Position::QB).count();
        println!("  {}: {} on the books {by:?}, {qb} QBs", w.nfl[t].name, w.clubs[t].roster.len());
    }
    totals.sort_unstable();
    println!("  books: least {}, middle {}, most {}", totals[0], totals[totals.len() / 2], totals[totals.len() - 1]);
    // The specialists still on the market, best first, and the clubs with
    // nobody at the spot.
    for pos in [Position::K, Position::P, Position::LS] {
        let mut free: Vec<(f64, f64, u32)> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.player.position == pos
                    && p.pro.as_ref().is_some_and(|c| c.status == afm_engine::world::pro::Status::FreeAgent)
            })
            .map(|i| {
                (
                    afm_engine::world::pro::kicks::seen(w, i),
                    afm_engine::world::pro::market::consensus(w, i),
                    w.people[i].player.age,
                )
            })
            .collect();
        free.sort_by(|a, b| b.0.same_cmp(&a.0));
        let empty: Vec<&str> = teams
            .iter()
            .filter(|&&t| !w.clubs[t].roster.iter().any(|&i| w.people[i].player.position == pos))
            .map(|&t| w.nfl[t].name)
            .collect();
        let top: Vec<String> = free.iter().take(6).map(|x| format!("{:.0}/{:.0} at {}", x.0, x.1, x.2)).collect();
        println!("  {pos}: {} free agents (seen/consensus at age) {top:?}; clubs with none {empty:?}", free.len());
        // Why each club with none doesn't sign the best two.
        let mut men: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                w.people[i].player.position == pos
                    && w.people[i].pro.as_ref().is_some_and(|c| c.status == afm_engine::world::pro::Status::FreeAgent)
            })
            .collect();
        men.sort_by(|&a, &b| {
            afm_engine::world::pro::kicks::seen(w, b).same_cmp(&afm_engine::world::pro::kicks::seen(w, a))
        });
        for &t in teams.iter().filter(|&&t| !w.clubs[t].roster.iter().any(|&i| w.people[i].player.position == pos)) {
            for &i in men.iter().take(2) {
                let (view, walk, ask, space, offer) = afm_engine::debug::offer_probe(w, t, i);
                println!(
                    "    {} on {}: view {view:.1}, walk {:.2}M, his ideal {:.2}M, space {:.1}M, offers {offer}",
                    w.nfl[t].name,
                    w.people[i].name,
                    walk / 1e6,
                    ask / 1e6,
                    space / 1e6
                );
            }
        }
    }
}

/// Plays the world on day by day (stand-in games) and prints every club
/// whose books grew by three or more in a day, with the men who came.
fn trace(mut w: afm_engine::world::World, days: u32) {
    w.options.engine_from = Some(2100);
    let mut before: Vec<Vec<usize>> = w.clubs.iter().map(|c| c.roster.clone()).collect();
    for _ in 0..days {
        w.advance_day();
        for (t, c) in w.clubs.iter().enumerate() {
            let new: Vec<usize> = c.roster.iter().copied().filter(|i| !before[t].contains(i)).collect();
            if new.len() >= 3 {
                println!("{:?} {}: {} -> {} (+{})", w.today, w.nfl[t].name, before[t].len(), c.roster.len(), new.len());
                for &i in new.iter().take(6) {
                    let p = &w.people[i];
                    let kind =
                        p.pro.as_ref().and_then(|c| c.contract.as_ref()).map(|k| format!("{:?} {}", k.kind, k.signed));
                    println!(
                        "    {} {} {} {:?} {:?}: {}",
                        p.name,
                        p.player.position,
                        p.player.age,
                        p.pro.as_ref().map(|c| c.status),
                        kind,
                        p.notes.last().map_or("", |s| s.as_str())
                    );
                }
            }
        }
        before = w.clubs.iter().map(|c| c.roster.clone()).collect();
    }
}
