//! An option team on the typical FBS schedule against the academies' real
//! numbers (option offense lane OP1, `docs/design/option-offense.md`): the
//! typical team with an option staff and a quarterback who runs plays the
//! test league's teams, and each row of the spec's table prints beside the
//! academies' real one and the same team with its old offense. Then the same
//! games with a quarterback who reads better and worse, and what each play
//! gives. The mixes are the flavors a staff can have (lane OP2,
//! `option::Mix`): the 1990s' under center, today's half from the gun, and
//! Navy's with the Wing-T.
//! Usage: option_check [games] [seed] [arm]
//! `arm`: all (default), option, plain, readers, mixes.

use afm_engine::attributes::Attr;
use afm_engine::game::option::Mix;
use afm_engine::game::stats::{GameStats, PlayRecord, PlayType};
use afm_engine::game::{GameTeam, OffScheme, quick_game};
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_tools::league::{test_league, test_team};
use rayon::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Default)]
struct Rows {
    games: f64,
    runs: f64,
    run_yards: f64,
    lost: f64,
    ten: f64,
    twenty: f64,
    qb_runs: f64,
    passes: f64,
    pass_yards: f64,
    drives: f64,
    points: f64,
    against: f64,
    /// Pass plays and plays by the score: up 9 or more, within 8, down 9 or
    /// more, then on third and 7 or more.
    by: [[f64; 2]; 4],
    /// Fourth and 1 to 3: went for it, all, made it.
    fourth: [f64; 3],
    fumbles: f64,
    /// Each run play's carries, yards, stuffs, quarterback's carries.
    plays: BTreeMap<String, [f64; 5]>,
    /// Each pass play by its look and fake, then by its call: plays,
    /// yards, sacks, throws, completions, air yards, interceptions,
    /// pressures.
    throws: BTreeMap<String, [f64; 8]>,
    personnel: BTreeMap<String, f64>,
    flags: BTreeMap<&'static str, f64>,
    epa: f64,
}

/// The run's name in the call, before its side.
fn concept(p: &PlayRecord) -> String {
    let c = p.call.split(" | ").next().unwrap_or("");
    c.to_string()
}

fn read(t: &GameTeam, side: usize, s: &GameStats) -> Rows {
    let mut r = Rows { games: 1.0, ..Rows::default() };
    let qb = |id: u32| t.players.iter().any(|p| p.id == id && p.position == Position::QB);
    r.points = s.team[side].points as f64;
    r.against = s.team[1 - side].points as f64;
    r.drives = s.team[side].drives as f64;
    r.epa = s.team[side].epa;
    for p in s.plays.iter().filter(|p| p.offense == side) {
        for f in p.penalties.iter().filter(|f| f.1 == side) {
            *r.flags.entry(f.0.name()).or_default() += 1.0;
        }
        let run = match p.kind {
            PlayType::Run => true,
            PlayType::Pass | PlayType::Sack | PlayType::Scramble => false,
            PlayType::Punt | PlayType::FieldGoal if p.down == 4 && p.togo <= 3.5 => {
                r.fourth[1] += 1.0;
                continue;
            }
            _ => continue,
        };
        if p.nullified {
            continue;
        }
        if p.down == 4 && p.togo <= 3.5 {
            r.fourth[0] += 1.0;
            r.fourth[1] += 1.0;
            r.fourth[2] += (p.first_down || p.touchdown) as u8 as f64;
        }
        let ahead = p.score[side] - p.score[1 - side];
        let k = if ahead >= 9 {
            0
        } else if ahead > -9 {
            1
        } else {
            2
        };
        for k in [Some(k), (p.down == 3 && p.togo >= 7.0).then_some(3)].into_iter().flatten() {
            r.by[k][0] += !run as u8 as f64;
            r.by[k][1] += 1.0;
        }
        *r.personnel.entry(p.personnel.clone()).or_default() += 1.0;
        r.fumbles += p.fumbled.is_some() as u8 as f64;
        // The books' carries: a scramble is a carry in college.
        if run || p.kind == PlayType::Scramble {
            r.runs += 1.0;
            r.run_yards += p.yards;
            r.lost += (p.yards < 0.0) as u8 as f64;
            r.ten += (p.yards >= 10.0) as u8 as f64;
            r.twenty += (p.yards >= 20.0) as u8 as f64;
            r.qb_runs += p.carrier.is_some_and(qb) as u8 as f64;
        }
        if !run {
            r.passes += 1.0;
            r.pass_yards += p.yards;
            let look = if p.personnel == "flexbone" { "flexbone" } else { "other" };
            let fake = if p.play_action { "fake" } else { "drop" };
            let long = if p.down == 3 && p.togo >= 7.0 { ", third and long" } else { "" };
            let name = concept(p);
            let short = name.rsplit(", ").next().unwrap_or("").trim_end_matches(" left").trim_end_matches(" right");
            let thrown = p.kind == PlayType::Pass && !p.throw_away;
            for k in [format!("{look} {fake}{long}"), format!("  {look} {fake} {short}")] {
                let e = r.throws.entry(k).or_default();
                for (x, v) in e.iter_mut().zip([
                    1.0,
                    p.yards,
                    (p.kind == PlayType::Sack) as u8 as f64,
                    thrown as u8 as f64,
                    p.complete as u8 as f64,
                    if thrown { p.air_yards } else { 0.0 },
                    p.interception as u8 as f64,
                    p.pressured as u8 as f64,
                ]) {
                    *x += v;
                }
            }
        } else {
            let e = r.plays.entry(concept(p)).or_default();
            let q = p.carrier.is_some_and(qb);
            for (x, v) in e.iter_mut().zip([
                1.0,
                p.yards,
                (p.yards <= 0.0) as u8 as f64,
                q as u8 as f64,
                p.why.contains("on the pitch") as u8 as f64,
            ]) {
                *x += v;
            }
        }
    }
    r
}

fn add(mut a: Rows, b: Rows) -> Rows {
    for (x, y) in [
        (&mut a.games, b.games),
        (&mut a.runs, b.runs),
        (&mut a.run_yards, b.run_yards),
        (&mut a.lost, b.lost),
        (&mut a.ten, b.ten),
        (&mut a.twenty, b.twenty),
        (&mut a.qb_runs, b.qb_runs),
        (&mut a.passes, b.passes),
        (&mut a.pass_yards, b.pass_yards),
        (&mut a.drives, b.drives),
        (&mut a.points, b.points),
        (&mut a.against, b.against),
        (&mut a.fumbles, b.fumbles),
        (&mut a.epa, b.epa),
    ] {
        *x += y;
    }
    for i in 0..3 {
        a.fourth[i] += b.fourth[i];
    }
    for k in 0..4 {
        a.by[k][0] += b.by[k][0];
        a.by[k][1] += b.by[k][1];
    }
    for (k, v) in b.plays {
        let e = a.plays.entry(k).or_default();
        for i in 0..5 {
            e[i] += v[i];
        }
    }
    for (k, v) in b.throws {
        let e = a.throws.entry(k).or_default();
        for i in 0..8 {
            e[i] += v[i];
        }
    }
    for (k, v) in b.personnel {
        *a.personnel.entry(k).or_default() += v;
    }
    for (k, v) in b.flags {
        *a.flags.entry(k).or_default() += v;
    }
    a
}

fn play(team: &GameTeam, league: &[GameTeam], games: usize, seed: u64) -> Rows {
    (0..games)
        .into_par_iter()
        .map(|g| {
            let other = &league[g / 2 % league.len()];
            // Each opponent at home and away.
            let side = g % 2;
            let (h, a) = if side == 0 { (team, other) } else { (other, team) };
            let r = quick_game(h, a, Level::FBS, seed.wrapping_mul(0x9E37_79B9).wrapping_add(g as u64));
            read(team, side, &r.stats)
        })
        .collect::<Vec<_>>()
        .into_iter()
        .fold(Rows::default(), add)
}

/// The team's quarterbacks moved: quicker and a poorer passer, as an option
/// staff's are, then his reads by `reads`.
fn runner(t: &mut GameTeam, reads: f64) {
    for p in t.players.iter_mut().filter(|p| p.position == Position::QB) {
        let mut by = |a: Attr, v: f64| {
            let new = (p.attrs.get(a) + v).clamp(20.0, 95.0);
            p.attrs.set(a, new);
        };
        for a in [Attr::Speed, Attr::Acceleration, Attr::Agility, Attr::Elusiveness, Attr::BallCarrierVision] {
            by(a, 10.0);
        }
        for a in [Attr::ShortAccuracy, Attr::MediumAccuracy, Attr::DeepAccuracy, Attr::ArmStrength] {
            by(a, -6.0);
        }
        by(Attr::Decisions, reads);
        by(Attr::PlayRecognition, reads);
    }
}

fn table(name: &str, r: &Rows) {
    let g = r.games;
    let plays = r.runs + r.passes;
    let pct = |a: f64, b: f64| 100.0 * a / b.max(1.0);
    println!("== {name}: {g:.0} games, {:.1} points for, {:.1} against", r.points / g, r.against / g);
    println!("                          here   academies  FBS");
    let line = |n: &str, v: f64, a: &str, f: &str| println!("  {n:<22} {v:>6.1}   {a:<9}  {f}");
    line("pass plays %", pct(r.passes, r.personnel.values().sum()), "16-23", "49");
    line("  up 9+", pct(r.by[0][0], r.by[0][1]), "", "");
    line("  within 8", pct(r.by[1][0], r.by[1][1]), "", "");
    line("  down 9+", pct(r.by[2][0], r.by[2][1]), "19-36", "");
    line("  third and 7+", pct(r.by[3][0], r.by[3][1]), "42-63", "");
    line("rushing yards a game", r.run_yards / g, "241-328", "167");
    line("yards a carry x10", 10.0 * r.run_yards / r.runs, "53", "50");
    line("runs that lose %", pct(r.lost, r.runs), "6.6", "10.2");
    line("runs of 10+ %", pct(r.ten, r.runs), "11-13", "14.7");
    line("runs of 20+ %", pct(r.twenty, r.runs), "3.2-3.7", "4.1");
    line("QB share of carries %", pct(r.qb_runs, r.runs), "41", "21");
    line("yards a pass play x10", 10.0 * r.pass_yards / r.passes.max(1.0), "81", "67");
    line("drives a game", r.drives / g, "10.1", "11.7");
    line("plays a game", plays / g, "63-68", "68");
    line("goes on 4th and 1-3 %", pct(r.fourth[0], r.fourth[1]), "63", "47");
    line("makes it on 4th and 1-3 %", pct(r.fourth[2], r.fourth[0]), "", "");
    line("points a drive x10", 10.0 * r.points / r.drives, "28", "22");
    line("fumbles a game x10", 10.0 * r.fumbles / g, "", "");
    let mut v: Vec<_> = r.plays.iter().filter(|(_, x)| x[0] > 0.01 * r.runs).collect();
    v.sort_by(|a, b| b.1[0].same_cmp(&a.1[0]).then(a.0.cmp(b.0)));
    for (n, x) in v {
        println!(
            "  {n:<40} {:>5.1} a game  {:>5.2} yds  {:>4.1}% stuffed  {:>4.1}% QB  {:>4.1}% pitched",
            x[0] / g,
            x[1] / x[0],
            pct(x[2], x[0]),
            pct(x[3], x[0]),
            pct(x[4], x[0])
        );
    }
    for (n, x) in r.throws.iter().filter(|(_, x)| x[0] > 0.015 * r.passes) {
        println!(
            "  pass: {n:<44} {:>4.1} a game  {:>5.2} yds  {:>4.1}% sacked  {:>4.1}% caught  {:>4.1} air  {:>4.1}% picked  {:>4.1}% pressured",
            x[0] / g,
            x[1] / x[0],
            pct(x[2], x[0]),
            pct(x[4], x[3]),
            x[5] / x[3].max(1.0),
            pct(x[6], x[3]),
            pct(x[7], x[0])
        );
    }
    let all: f64 = r.personnel.values().sum();
    println!(
        "  personnel {:?}",
        r.personnel.iter().map(|(k, v)| format!("{k} {:.0}%", pct(*v, all))).collect::<Vec<_>>()
    );
    println!("  flags a game {:?}", r.flags.iter().map(|(k, v)| format!("{k} {:.2}", v / g)).collect::<Vec<_>>());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let games: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(400);
    let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let arm = args.get(3).cloned().unwrap_or("all".into());
    let quality: f64 = std::env::var("AFM_QUALITY").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let league = test_league(Level::FBS, 32, 1);
    let team = |scheme: OffScheme, reads: f64| {
        let mut t = test_team("Academy", Level::FBS, quality, scheme, 11);
        runner(&mut t, reads);
        t
    };
    if arm == "all" || arm == "option" {
        table("the option", &play(&team(OffScheme::Option, 0.0), &league, games, seed));
    }
    if arm == "all" || arm == "plain" {
        table("the same men in the spread option", &play(&team(OffScheme::SpreadOption, 0.0), &league, games, seed));
    }
    if arm == "all" || arm == "mixes" {
        for (n, gun, wing) in [
            ("under center", 0.05, 0.0),
            ("half from the gun", 0.5, 0.0),
            ("half from the gun and the Wing-T", 0.5, 0.35),
        ] {
            let mut t = team(OffScheme::Option, 0.0);
            t.staff.option = Mix { gun, wing };
            table(n, &play(&t, &league, games, seed));
        }
    }
    if arm == "all" || arm == "readers" {
        for (n, v) in [("reads 15 worse", -15.0), ("reads 15 better", 15.0)] {
            let r = play(&team(OffScheme::Option, v), &league, games, seed);
            println!(
                "{n}: {:.2} points for, {:.2} against, {:.2} yards a carry, {:.2} EPA a game",
                r.points / r.games,
                r.against / r.games,
                r.run_yards / r.runs,
                r.epa / r.games
            );
        }
    }
}
