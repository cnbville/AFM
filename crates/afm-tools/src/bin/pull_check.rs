//! Who gets pulled during a game (`game::pull`, game day topics 5 and 8):
//! plays a level's teams and counts what their staffs change, beside real
//! football: how often a healthy quarterback gives way in a live game, what
//! his day looked like, who else loses his place, and what a back's lost
//! fumble costs him in carries. The real numbers and how they were read are
//! in `data/real-world/pulls.json`.
//! Usage: pull_check <nfl|fbs|hs> [games] [seed] [world file]
//! (the test league without a world file).

use afm_engine::game::pull::{Note, Span, Why};
use afm_engine::game::stats::{GameStats, PlayType};
use afm_engine::game::{GameTeam, quick_game};
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::world::qb_job;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// A change, as the real ones were read.
struct Pull {
    pos: Position,
    note: Note,
    /// Points ahead when he came out.
    margin: i32,
    /// The quarter of the first snap after it (halftime is the third) and
    /// whether his team's chance to win still stood between 2% and 98%.
    quarter: u8,
    live: bool,
    /// His dropbacks and their expected points.
    dropbacks: usize,
    epa: f64,
}

/// The staff's choice for the next game (`world::qb_job`), the week of the
/// season drawn for the game: the old man has started every game so far and
/// the new man none.
struct Next {
    chance: f64,
    starts: f64,
    gap: f64,
}

/// What one game gives the count.
#[derive(Default)]
struct Seen {
    subs: Vec<Pull>,
    two_qbs: usize,
    next: Vec<Next>,
    /// A lead back's first fumble on a run in a close first three quarters
    /// (45% or more of the backs' first four carries or more, four or more
    /// after it, as the real ones were read), lost or not:
    /// (lost, carried again, carried on his team's next drive with a run).
    fumbles: Vec<(bool, bool, bool)>,
}

fn see(teams: [&GameTeam; 2], s: &GameStats, week: f64) -> Seen {
    let mut out = Seen::default();
    for (side, t) in teams.into_iter().enumerate() {
        let d = qb_job::day(s, side, &|id| t.plays_quarterback(id));
        let Some(c) = d.change else { continue };
        let ovr = |id| t.players.iter().find(|p| p.id == id).map_or(0.0, |p| p.overall_at(Position::QB));
        let case = qb_job::Case {
            starts: [week, 0.0],
            dropbacks: c.today.dropbacks,
            epa: c.today.epa as f64,
            won: d.won,
            gap: ovr(c.out) - ovr(c.inn),
        };
        out.next.push(Next { chance: qb_job::chance(&case), starts: week, gap: case.gap });
    }
    for n in &s.subs {
        let k = n.team as usize;
        let pos = teams[k].players.iter().find(|p| p.id == n.out).map_or(Position::QB, |p| p.position);
        // The score and his day when he came out.
        let before = || s.plays.iter().filter(|r| r.n <= n.play);
        let margin = before().next_back().map_or(0, |r| r.score[k] - r.score[1 - k]);
        let mine = || {
            before().filter(|r| {
                r.passer == Some(n.out)
                    && !r.nullified
                    && matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
            })
        };
        let next = s.plays.iter().find(|r| r.n > n.play);
        out.subs.push(Pull {
            pos,
            note: *n,
            margin,
            quarter: next.map_or(4, |r| r.quarter),
            live: next.is_some_and(|r| r.wp_before > 0.02 && r.wp_before < 0.98),
            dropbacks: mine().count(),
            epa: mine().map(|r| r.epa).sum(),
        });
    }
    for k in 0..2 {
        let mut by: BTreeMap<u32, u32> = BTreeMap::new();
        for r in s.plays.iter().filter(|r| r.offense == k && !r.nullified) {
            if let (Some(q), PlayType::Pass | PlayType::Sack | PlayType::Scramble) = (r.passer, r.kind) {
                *by.entry(q).or_default() += 1;
            }
        }
        out.two_qbs += (by.values().filter(|&&n| n >= 5).count() >= 2) as usize;
        // His carries by drive, as nflverse has them.
        let mut drive = 0;
        let mut last = None;
        let mut runs: Vec<(usize, u32, bool, bool, bool)> = Vec::new();
        for r in &s.plays {
            if last != Some(r.offense) {
                drive += 1;
                last = Some(r.offense);
            }
            if r.offense == k
                && r.kind == PlayType::Run
                && !r.nullified
                && let Some(c) = r.carrier
                && !by.contains_key(&c)
            {
                let close = r.quarter <= 3 && (r.score[0] - r.score[1]).abs() <= 16;
                runs.push((drive, c, r.fumbled == Some(c), r.fumble_lost, close));
            }
        }
        let mut counted: Vec<u32> = Vec::new();
        for (i, &(d, c, fum, lost, close)) in runs.iter().enumerate() {
            let so_far = runs[..i].iter().filter(|x| x.1 == c).count();
            if !fum || !close || i < 4 || (so_far as f64) < 0.45 * i as f64 || counted.contains(&c) {
                continue;
            }
            counted.push(c);
            let after: Vec<_> = runs[i + 1..].iter().filter(|x| x.0 > d).collect();
            if after.len() < 4 {
                continue;
            }
            let Some(next) = after.first().map(|x| x.0) else { continue };
            let again = after.iter().any(|x| x.1 == c);
            out.fumbles.push((lost, again, after.iter().any(|x| x.0 == next && x.1 == c)));
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let level = match args.get(1).map(|s| s.as_str()) {
        Some("fbs") => Level::FBS,
        Some("hs") => Level::HS,
        _ => Level::NFL,
    };
    let games: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4000);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let (teams, sched): (Vec<GameTeam>, Vec<(usize, usize)>) = match args.get(4) {
        Some(w) if level == Level::NFL => {
            (afm_tools::ab::world_nfl(w).into_iter().map(|s| s.team).collect(), Vec::new())
        }
        Some(w) if level == Level::HS => {
            let (t, _, g) = afm_tools::ab::world_hs(w);
            (t, g)
        }
        Some(w) => {
            let (t, _, g) = afm_tools::ab::world_college(w, "FBS");
            (t, g)
        }
        None => (afm_engine::game::synthetic::synthetic_league(level, 32, seed), Vec::new()),
    };
    let n = teams.len();
    let pair = |g: usize| {
        if sched.is_empty() {
            let (r, h) = (1 + g / n % (n - 1), g % n);
            (h, (h + r) % n)
        } else {
            sched[g % sched.len()]
        }
    };
    let seen: Vec<Seen> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, a) = pair(g);
            let r = quick_game(&teams[h], &teams[a], level, seed as u64 * 1_000_003 + g as u64);
            // Any week of the regular season but the last.
            let weeks = if level == Level::NFL { 16 } else { 11 };
            see([&teams[h], &teams[a]], &r.stats, 1.0 + (g * 7 % weeks) as f64)
        })
        .collect();
    let tg = 2.0 * games as f64;
    println!("{level:?}, {games} games, {} teams", n);
    let subs: Vec<_> = seen.iter().flat_map(|s| &s.subs).collect();
    println!(
        "\nTwo quarterbacks with 5+ dropbacks: {:.2}% of team games (real NFL 7.5%, FBS 19.2% with 5+ passes)",
        100.0 * seen.iter().map(|s| s.two_qbs).sum::<usize>() as f64 / tg
    );
    let all = subs.iter().filter(|s| s.pos == Position::QB).count();
    let qb: Vec<_> = subs.iter().filter(|s| s.pos == Position::QB && s.live).collect();
    let m = qb.len().max(1) as f64;
    println!(
        "Quarterback pulled in a live game: {:.2}% of team games, {:.2}% in all (real NFL 0.85%, FBS about 4%)\n  behind {:.0}% (NFL 91%, FBS 70%), ahead {:.0}%, by {:.1} points (NFL -10), {:.0} dropbacks (NFL 19), {:.1} expected points (NFL -5.7); quarters 1-4 {:?} (NFL 1, 3, 13, 6)",
        100.0 * qb.len() as f64 / tg,
        100.0 * all as f64 / tg,
        100.0 * qb.iter().filter(|s| s.margin < 0).count() as f64 / m,
        100.0 * qb.iter().filter(|s| s.margin > 0).count() as f64 / m,
        qb.iter().map(|s| s.margin as f64).sum::<f64>() / m,
        qb.iter().map(|s| s.dropbacks as f64).sum::<f64>() / m,
        qb.iter().map(|s| s.epa).sum::<f64>() / m,
        [1u8, 2, 3, 4].map(|q| qb.iter().filter(|s| s.quarter == q).count()),
    );
    let next: Vec<&Next> = seen.iter().flat_map(|s| &s.next).collect();
    let share = |keep: &dyn Fn(&&&Next) -> bool| {
        let v: Vec<f64> = next.iter().filter(keep).map(|x| x.chance).collect();
        format!("{:.0}% ({})", 100.0 * v.iter().sum::<f64>() / v.len().max(1) as f64, v.len())
    };
    println!(
        "The new man starts the next game: {} (real NFL 74%, FBS 63% or more); the old man in his first two starts {} (NFL 88%, FBS 68%+), 3 to 6 {} (71%, 60%+), 7 or more {} (59%, 45%+); behind by under 4 rating points {}, 4 to 9 {}, 10 or more {}",
        share(&|_| true),
        share(&|x| x.starts <= 2.0),
        share(&|x| x.starts > 2.0 && x.starts <= 6.0),
        share(&|x| x.starts > 6.0),
        share(&|x| x.gap < 4.0),
        share(&|x| x.gap >= 4.0 && x.gap < 10.0),
        share(&|x| x.gap >= 10.0),
    );
    println!("\nEveryone else, a team game (and % of a starter's games):");
    for pos in Position::ALL.into_iter().filter(|p| *p != Position::QB) {
        let at: Vec<_> = subs.iter().filter(|s| s.pos == pos).collect();
        if at.is_empty() {
            continue;
        }
        let starters = afm_engine::league::depth_slots(pos).starters as f64;
        let count = |w: Why, sp: Span| at.iter().filter(|s| s.note.why == w && s.note.span == sp).count() as f64 / tg;
        println!(
            "  {pos:<5} struggling {:.4} ({:.2}%)  fumble game {:.4} series {:.4}  foul {:.4}",
            count(Why::Struggling, Span::Game),
            100.0 * count(Why::Struggling, Span::Game) / starters,
            count(Why::Fumble, Span::Game),
            count(Why::Fumble, Span::Series),
            count(Why::Foul, Span::Series),
        );
    }
    println!("  (real, an upper bound: CB 1.9%, S 1.2%, LB 0.9%, WR 0.9%, OL 0.7%)");
    println!("\nThe lead back after a fumble, quarters 1-3 within 16 points:");
    for lost in [true, false] {
        let f: Vec<_> = seen.iter().flat_map(|s| &s.fumbles).filter(|f| f.0 == lost).collect();
        let k = f.len().max(1) as f64;
        println!(
            "  {} ({}): never carries again {:.1}% (NFL {}), no carry on the next drive {:.0}% (NFL {})",
            if lost { "lost" } else { "kept" },
            f.len(),
            100.0 * f.iter().filter(|x| !x.1).count() as f64 / k,
            if lost { "7.6%" } else { "1.3%" },
            100.0 * f.iter().filter(|x| !x.2).count() as f64 / k,
            if lost { "33%" } else { "18%" },
        );
    }
}
