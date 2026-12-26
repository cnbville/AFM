//! The observed draft's rules measured (Codex's NFL draft system, thread
//! "Build Codex's NFL draft system", 2026-12-24; experimental, off by
//! default): the quarterback rules, the needs from camp places and the
//! market's price, the undrafted rush and rookie minicamps, with the switch
//! off and on, and a save made mid-draft.
//!
//! `observed_check morning <world> <out> [on]`: plays a world on (stand-in games)
//! to its next draft's morning and writes it. `AFM_OPEN=1` starts an Open
//! development career on the way in.
//! `observed_check replay <draft morning world> [drafts]`: that morning's
//! draft made `drafts` times (20) with each arm, beside nflverse's
//! 2000-2025 drafts.
//! `observed_check seasons <spring world> [drafts] [out]`: drafts in a row
//! with the switch on, each read ten days after it.
//! `observed_check full <draft morning world> <temp file>`: the draft, the
//! rush and the tryouts played through with each arm, then the observed arm
//! again with a save written and read back after the first night.
//! `AFM_PLACES=<folder>` runs any of them on that folder's position prices
//! (`grade_check market` writes one) instead of the shipped ones.
use afm_engine::debug::{ArmPick, draft_replays, prices_from, try_prices};
use afm_engine::positions::Position;
use afm_engine::world::World;
use afm_engine::world::pro::{Status, money::Kind};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    if let Ok(folder) = std::env::var("AFM_PLACES") {
        try_prices(Some(prices_from(Path::new(&folder))));
    }
    let read = |p: &str| {
        let w = afm_engine::save::read_world(Path::new(p)).expect("read the world");
        eprintln!("read {p} in {:.0} s, {:?}", t0.elapsed().as_secs_f64(), w.today);
        w
    };
    match a[1].as_str() {
        "morning" => {
            let mut w = read(&a[2]);
            w.options.engine_from = Some(2100);
            if std::env::var("AFM_OPEN").is_ok() {
                afm_engine::debug::open_career(&mut w);
            } else {
                w.options.observed_draft = a.get(4).is_some_and(|s| s == "on");
            }
            let before = qb_rooms(&w);
            w.advance_day();
            while w.today != w.dates.draft[0].date {
                w.advance_day();
            }
            let mut was: BTreeMap<usize, usize> = BTreeMap::new();
            for q in before {
                *was.entry(q).or_default() += 1;
            }
            let mut now: BTreeMap<usize, usize> = BTreeMap::new();
            for q in qb_rooms(&w) {
                *now.entry(q).or_default() += 1;
            }
            println!("clubs by quarterbacks under contract: at the start {was:?}, on draft morning {now:?}");
            w.options.observed_draft &= w.open_development();
            afm_engine::save::write_world(&w, Path::new(&a[3]), "Draft morning", "observed_check", None)
                .expect("write the world");
        }
        "replay" => {
            let mut w = read(&a[2]);
            let drafts: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(20);
            let seeds: Vec<u32> = (0..drafts).map(|k| 7919 + 104_729 * k).collect();
            for on in [false, true] {
                w.options.observed_draft = on;
                let (slots, nights) = draft_replays(&mut w, &seeds);
                println!("\n== observed draft {} ==", if on { "ON" } else { "OFF" });
                summary(&w, slots, &nights);
                eprintln!("arm done by {:.0} s", t0.elapsed().as_secs_f64());
            }
        }
        "full" => {
            let temp = &a[3];
            let mut rows = Vec::new();
            for (name, on, save) in [("off", false, false), ("on", true, false), ("on, saved mid-draft", true, true)] {
                let mut w = read(&a[2]);
                w.options.observed_draft = on;
                w.options.engine_from = Some(2100);
                let before = qb_rooms(&w);
                let mut saved = false;
                let end = w.dates.draft[2].date.add(10);
                while w.today < end {
                    w.advance_day();
                    if save && !saved && w.draft_run.as_ref().is_some_and(|r| r.next > 1) {
                        afm_engine::save::write_world(&w, Path::new(temp), "Mid-draft", "observed_check", None)
                            .expect("write mid-draft");
                        let next = w.draft_run.as_ref().unwrap().next;
                        w = read(temp);
                        assert_eq!(w.draft_run.as_ref().map(|r| r.next), Some(next), "the draft carries on");
                        assert!(w.options.observed_draft, "the switch is saved");
                        eprintln!("saved and read back before pick {next}");
                        saved = true;
                    }
                }
                assert!(!save || saved, "no mid-draft save was made");
                println!("\n== full run, observed draft {name} ==");
                let r = after(&w, &before);
                rows.push(r);
                eprintln!("run done by {:.0} s", t0.elapsed().as_secs_f64());
            }
            println!(
                "\nsave and reload mid-draft: {}",
                if rows[1] == rows[2] { "the same picks, signings and tryouts" } else { "DIFFERENT" }
            );
            if rows[1] != rows[2] {
                let (x, y) = (&rows[1], &rows[2]);
                let only =
                    |p: &Vec<(u32, usize, u8)>, q: &Vec<(u32, usize, u8)>| p.iter().filter(|e| !q.contains(e)).count();
                println!("  only uninterrupted {}, only reloaded {}", only(x, y), only(y, x));
            }
        }
        "seasons" => {
            // Drafts in a row with the switch on, from a spring world: each
            // draft's quarterbacks and specialists, the rush, the tryouts and
            // the camps ten days on.
            let mut w = read(&a[2]);
            let n: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(3);
            w.options.observed_draft = true;
            w.options.engine_from = Some(2100);
            let mut done = 0;
            let mut before = qb_rooms(&w);
            let mut was_draft = false;
            while done < n {
                let morning = w.today == w.dates.draft[0].date;
                if morning && !was_draft {
                    before = qb_rooms(&w);
                    was_draft = true;
                }
                w.advance_day();
                if was_draft && w.today == w.dates.draft[2].date.add(10) {
                    was_draft = false;
                    done += 1;
                    println!("\n== draft {} ({}) ==", done, w.year);
                    let rows = after(&w, &before);
                    let posof: std::collections::HashMap<u32, Position> =
                        w.people.iter().map(|p| (p.player.id, p.player.position)).collect();
                    let at = |pos: Position| {
                        rows.iter().filter(|r| r.2 == 0).filter(|r| posof.get(&r.0) == Some(&pos)).count()
                    };
                    let mut qb_by: BTreeMap<usize, u32> = BTreeMap::new();
                    for r in rows.iter().filter(|r| r.2 == 0) {
                        if posof.get(&r.0) == Some(&Position::QB) {
                            *qb_by.entry(r.1).or_default() += 1;
                        }
                    }
                    println!(
                        "drafted QB {}, clubs taking two {}, K {}, P {}, LS {}",
                        at(Position::QB),
                        qb_by.values().filter(|&&c| c >= 2).count(),
                        at(Position::K),
                        at(Position::P),
                        at(Position::LS)
                    );
                    eprintln!("draft {done} done by {:.0} s", t0.elapsed().as_secs_f64());
                    // Each draft's world kept, so a stopped run goes on from it.
                    if let Some(out) = a.get(4) {
                        let at = format!("{out}.{}", w.year);
                        afm_engine::save::write_world(&w, Path::new(&at), "After a draft", "observed_check", None)
                            .expect("write the world");
                    }
                }
            }
            if let Some(out) = a.get(4) {
                afm_engine::save::write_world(&w, Path::new(out), "After the drafts", "observed_check", None)
                    .expect("write the world");
            }
        }
        _ => eprintln!("observed_check morning <world> <out> | replay <world> [drafts] | full <world> <temp>"),
    }
}

/// Each club's quarterbacks under contract for the coming season.
fn qb_rooms(w: &World) -> Vec<usize> {
    w.clubs
        .iter()
        .map(|c| {
            c.roster
                .iter()
                .filter(|&&i| {
                    w.people[i].player.position == Position::QB
                        && w.people[i].pro.as_ref().is_some_and(|p| {
                            matches!(p.status, Status::Roster | Status::Reserve | Status::PracticeSquad)
                                && p.contract.as_ref().is_some_and(|k| k.last_year() >= w.year)
                        })
                })
                .count()
        })
        .collect()
}

/// The draft's picks over the arm's drafts.
fn summary(w: &World, slots: usize, nights: &[Vec<ArmPick>]) {
    let n = nights.len() as f64;
    let clubs = afm_engine::world::franchise::active_teams_in(w, w.year).len() as f64;
    let made: usize = nights.iter().map(|d| d.len()).sum();
    println!("{} drafts of {slots} slots: {:.1} picks a draft", nights.len(), made as f64 / n);
    let cover = w.draft_run.as_ref().and_then(|r| r.opening.as_ref()).map(|o| o.coverage.clone());
    if let Some(c) = &cover {
        let count = |k: u8| c.iter().filter(|&&x| x == k).count();
        println!(
            "clubs' quarterback cover when the draft opened: set {}, credible {}, open {}",
            count(2),
            count(1),
            count(0)
        );
    }
    let mut qbs = 0;
    let mut early = 0;
    let mut first = 0;
    let mut multi = 0;
    let mut covered_early = 0;
    for d in nights {
        let mut by: BTreeMap<usize, u32> = BTreeMap::new();
        for p in d.iter().filter(|p| p.pos == Position::QB) {
            qbs += 1;
            *by.entry(p.club).or_default() += 1;
            early += (p.round <= 3) as u32;
            first += (p.round == 1) as u32;
            if p.round <= 3 && cover.as_ref().is_some_and(|c| c.get(p.club) == Some(&2)) {
                covered_early += 1;
            }
        }
        multi += by.values().filter(|&&c| c >= 2).count();
    }
    println!(
        "QB: {:.2} a draft (real 12.2), round 1 {:.2} (real 3.0), rounds 1-3 {:.2} (real 5.2); clubs taking two {:.2} a draft (real 0.46); rounds 1-3 at a set club {:.2}",
        qbs as f64 / n,
        first as f64 / n,
        early as f64 / n,
        multi as f64 / n,
        covered_early as f64 / n
    );
    if std::env::var("AFM_WHY").is_ok()
        && let Some(o) = w.draft_run.as_ref().and_then(|r| r.opening.as_ref())
    {
        for pos in [Position::K, Position::P, Position::LS] {
            let v: Vec<usize> = o.plans.iter().map(|p| p.jobs[pos.index()].players).collect();
            println!("  camp {pos} held a club: {v:?}");
        }
        for c in w.draft_run.as_ref().unwrap().called.iter().filter(|c| c.pos.is_specialist()) {
            println!(
                "  called {} club {} starter {} need {:.2}, his numbers below the middle {:?}",
                c.pos,
                c.club,
                c.starter,
                c.need,
                o.shows_below(w, c.i)
            );
        }
    }
    if std::env::var("AFM_WHY").is_ok() {
        for p in nights.iter().take(2).flatten().filter(|p| p.pos.is_specialist() || p.pos == Position::QB) {
            println!("  {} r{} #{} club {}: {}", p.pos, p.round, p.pick, p.club, p.why);
        }
    }
    for (pos, real) in [(Position::K, 2.15), (Position::P, 1.96), (Position::LS, 0.35)] {
        let all = nights.iter().flatten().filter(|p| p.pos == pos).count();
        println!("{pos}: {:.2} a draft (real {real})", all as f64 / n);
    }
    // Positions by round, a share of the round's picks (real 2000-2025
    // first-round shares in brackets, nflverse, generic DB/OL/DL picks
    // spread).
    let real1: BTreeMap<&str, f64> = [
        ("QB", 8.4),
        ("RB", 5.4),
        ("WR", 12.6),
        ("TE", 3.2),
        ("OT", 11.8),
        ("IOL", 5.6),
        ("EDGE", 14.6),
        ("DT", 9.6),
        ("LB", 7.2),
        ("CB", 14.1),
        ("S", 6.4),
    ]
    .into_iter()
    .collect();
    println!("pos   round 1  (real)   rounds 2-3   rounds 4-7");
    for pos in Position::ALL.iter().filter(|p| !p.is_specialist()) {
        let share = |lo: u32, hi: u32| {
            let all = nights.iter().flatten().filter(|p| (lo..=hi).contains(&p.round)).count().max(1);
            100.0 * nights.iter().flatten().filter(|p| (lo..=hi).contains(&p.round) && p.pos == *pos).count() as f64
                / all as f64
        };
        let name = pos.to_string();
        println!(
            "{name:<5} {:>6.1}%  ({:>4.1})   {:>8.1}%   {:>8.1}%",
            share(1, 1),
            real1.get(name.as_str()).copied().unwrap_or(0.0),
            share(2, 3),
            share(4, 7)
        );
    }
    let _ = clubs;
}

/// What the draft, the rush and the tryouts left: the signings (id, club,
/// kind: 0 drafted, 1 undrafted, 2 minicamp), printed by count.
fn after(w: &World, before: &[usize]) -> Vec<(u32, usize, u8)> {
    let year = w.year;
    let mut rows = Vec::new();
    for p in &w.people {
        let Some(c) = p.pro.as_ref() else { continue };
        let Some(k) = c.contract.as_ref().filter(|k| k.signed == year) else { continue };
        let kind = match k.kind {
            Kind::Rookie => 0,
            Kind::Undrafted => 1,
            _ => continue,
        };
        rows.push((p.player.id, k.team, kind));
    }
    let tried: std::collections::HashSet<u32> =
        w.scouting.pro.minicamp.iter().filter(|x| x.2.is_some()).map(|x| x.0).collect();
    for r in rows.iter_mut() {
        if r.2 == 1 && tried.contains(&r.0) {
            r.2 = 2;
        }
    }
    rows.sort_unstable();
    let count = |k: u8| rows.iter().filter(|r| r.2 == k).count();
    let invited = w.scouting.pro.minicamp.len();
    println!(
        "drafted {}, undrafted in the rush {}, minicamp tryouts {} men, signed off them {}",
        count(0),
        count(1),
        invited,
        count(2)
    );
    let rosters: Vec<usize> = w.clubs.iter().map(|c| c.roster.len()).collect();
    let full = rosters.iter().filter(|&&r| r >= w.rules.nfl_offseason as usize).count();
    println!(
        "rosters ten days after the draft: {} to {}, mean {:.1}, at the limit {full} of {}",
        rosters.iter().min().unwrap_or(&0),
        rosters.iter().max().unwrap_or(&0),
        rosters.iter().sum::<usize>() as f64 / rosters.len().max(1) as f64,
        rosters.len()
    );
    let now = qb_rooms(w);
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    for &q in &now {
        *by.entry(q).or_default() += 1;
    }
    let mut was: BTreeMap<usize, usize> = BTreeMap::new();
    for &q in before {
        *was.entry(q).or_default() += 1;
    }
    println!(
        "clubs by quarterbacks under contract, draft morning {was:?}, ten days after {by:?} (a real camp carries 3 or 4)"
    );
    for pos in [Position::K, Position::P, Position::LS] {
        let mut b: BTreeMap<usize, usize> = BTreeMap::new();
        for c in &w.clubs {
            let n = c.roster.iter().filter(|&&i| w.people[i].player.position == pos).count();
            *b.entry(n).or_default() += 1;
        }
        println!("clubs by {pos} on the roster: {b:?}");
    }
    rows
}
