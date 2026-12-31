//! What the head coaches' rule on lifts does in a world
//! (`training::attend::rule`): how strict each level is on lifts, how its
//! men listen, what the rules leave of the lifts its men would skip (1 when
//! the level reads against its own average), then a year played on: lifts
//! skipped a man by how strict his team is, and how often a head coach hears
//! of one and what he does about it.

use afm_engine::calendar::Weekday;
use afm_engine::same::Same;
use afm_engine::training::attend;
use afm_engine::training::attend::rule::{self, Firm};
use afm_engine::training::rules::Tier;
use afm_engine::world::folk::{Team, bonds};
use afm_engine::world::{Person, Stage, World, WorldOptions};

const LEVELS: [&str; 3] = ["high school", "college", "NFL"];

fn of(p: &Person) -> Option<(usize, Team, Tier)> {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Some((0, Team::High(p.hs), Tier::High)),
        Stage::College => p.college.map(|c| (1, Team::College(c), Tier::College)),
        Stage::Pro => p.pro.as_ref().and_then(|c| c.team).map(|t| (2, Team::Nfl(t), Tier::Pro)),
        _ => None,
    }
}

/// `lift_check world [world file | scale] [history years] [seed] [days] [world file to write]`.
pub fn run(args: &[String]) {
    let num = |k: usize, or: f64| args.get(k).and_then(|s| s.parse().ok()).unwrap_or(or);
    let file = args.first().filter(|s| s.parse::<f64>().is_err());
    let mut w = match file {
        Some(f) => afm_engine::save::open_world(std::path::Path::new(f)).expect("read the world"),
        None => World::new(WorldOptions {
            seed: num(2, 919.0) as u32,
            scale: num(0, 0.03),
            history_years: num(1, 3.0) as u32,
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        }),
    };
    w.options.engine_from = Some(2100);
    afm_engine::debug::hs_stand_in(&mut w);
    if let Some(out) = args.get(4) {
        afm_engine::save::write_world(&w, std::path::Path::new(out), "lift_check", "lift_check", None).expect("write");
    }
    usual(&w);
    let days = num(3, 365.0) as u32;
    if days > 0 {
        year(&mut w, days);
        usual(&w);
    }
}

/// What the rule is read against (`rule::TYPICAL`) and what the rules leave.
fn usual(w: &World) {
    let firm = Firm::all(w);
    println!(
        "\n{:?}: level | men | rule | trust | with this coach | close | listens, own and now | skipped lifts left",
        w.today
    );
    for (k, name) in LEVELS.iter().enumerate() {
        let mut n = [0.0f64; 9];
        for p in &w.people {
            let Some((_, t, tier)) = of(p).filter(|x| x.0 == k) else { continue };
            let Some((strict, coach)) = firm.at(t) else { continue };
            let ear = rule::listens(w, p, coach, tier);
            let his = coach.is_some_and(|c| p.trust_in == c as u32);
            let own = attend::ordinary(&p.player).own;
            let left = own * rule::pull(w, &firm, p, w.today).same_exp();
            let close = f64::from(bonds::close(w, p.player.id, coach));
            let trust = if his { f64::from(p.trust) } else { 0.0 };
            let row = [1.0, f64::from(strict), trust, f64::from(u8::from(his)), close, ear.0, ear.1, own, left];
            n.iter_mut().zip(row).for_each(|(a, b)| *a += b);
        }
        let m = n[0].max(1.0);
        println!(
            "{name} | {:.0} | {:.2} | {:.3} | {:.0}% | {:.3} | {:.2} {:.2} | x{:.3}",
            n[0],
            n[1] / m,
            n[2] / n[3].max(1.0),
            100.0 * n[3] / m,
            n[4] / m,
            n[5] / m,
            n[6] / m,
            n[8] / n[7].max(1e-9)
        );
    }
}

/// A year of Mondays: every man's skipped lifts, and every answer.
fn year(w: &mut World, days: u32) {
    // By level and strictness: men-weeks, lifts skipped, answers by how
    // hard (a talk, running or a fine, the start, a game or more), men with
    // a skip on the books, teams.
    let mut t = vec![[[0.0f64; 7]; 4]; 3];
    let mut spent = 0.0;
    for _ in 0..days {
        let clock = std::time::Instant::now();
        let d = w.today;
        w.advance_day();
        spent += clock.elapsed().as_secs_f64();
        if d.weekday() != Weekday::Mon {
            continue;
        }
        let firm = Firm::all(w);
        for p in &w.people {
            let Some((k, team, _)) = of(p) else { continue };
            let Some((strict, _)) = firm.at(team) else { continue };
            let row = &mut t[k][usize::from(strict.min(3))];
            row[0] += 1.0;
            let Some(x) = w.training.skips.men.get(&p.player.id) else { continue };
            row[1] += f64::from(x.weeks[0]);
            row[6] += 1.0;
            if let Some(a) = x.told.filter(|a| a.on == d) {
                row[2 + usize::from(a.hard.min(3))] += 1.0;
            }
        }
    }
    println!("\n{days} days in {spent:.0} s; {} men on the books", w.training.skips.men.len());
    println!(
        "level, rule | men | lifts skipped a man a year | answers a 100 men a year: a talk, running or a fine, the start, a game or more | on the books"
    );
    let years = f64::from(days) / 365.0;
    let weeks = f64::from(days) / 7.0;
    for (k, name) in LEVELS.iter().enumerate() {
        for s in 0..4 {
            let r = t[k][s];
            if r[0] == 0.0 {
                continue;
            }
            let men = r[0] / weeks;
            let a = |x: usize| 100.0 * r[x] / men / years;
            println!(
                "{name}, {} | {men:.0} | {:.2} | {:.1} {:.1} {:.1} {:.1} | {:.0}%",
                ["none", "lenient", "firm", "strict"][s],
                r[1] / men / years,
                a(2),
                a(3),
                a(4),
                a(5),
                100.0 * r[6] / r[0]
            );
        }
    }
}
