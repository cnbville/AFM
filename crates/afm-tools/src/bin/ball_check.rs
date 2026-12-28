//! The man who needs the ball (`game::wants_ball`, personality step 4),
//! measured. Usage:
//! `ball_check who <nfl|fbs|hs> [leagues] [seed]`: how many receivers, tight
//! ends and backs need the ball, and how much, over many test leagues.
//! `ball_check waits <nfl|fbs|hs> [games] [seed]`: what each place on the
//! chart gets for a pass (a back: a play) he is on the field for, how long
//! those men wait for one and what comes after a long wait, beside the real
//! NFL's (`data/real-world/ball_waits.json`); then how often a staff takes it up and what it does.
//! `ball_check star <nfl|fbs|hs> [games] [seed]`: one team's best receiver
//! made a man who needs the ball, the same games under each answer, and the
//! same man as a professional.

use afm_engine::game::roster::depth_chart;
use afm_engine::game::stats::{PlayRecord, PlayType};
use afm_engine::game::wants_ball::{self, Answer, FORCE};
use afm_engine::game::{GameTeam, quick_game};
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;
use std::sync::atomic::Ordering;

const SKILL: [Position; 3] = [Position::WR, Position::TE, Position::RB];

fn usage() -> ! {
    eprintln!("usage: ball_check <who|waits|star> <nfl|fbs|hs> [leagues or games] [seed]");
    std::process::exit(2)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let level = match a.get(1).map(String::as_str) {
        Some("nfl") => Level::NFL,
        Some("fbs") => Level::FBS,
        Some("hs") => Level::HS,
        _ => usage(),
    };
    let n: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(if a[0] == "who" { 40 } else { 6000 });
    let seed: u32 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(911);
    match a[0].as_str() {
        "who" => who(level, n, seed),
        "waits" => waits(level, n, seed),
        "star" => star(level, n, seed),
        _ => usage(),
    }
}

/// The men on the field for a team's skill jobs: its first receivers, tight
/// ends and backs, as many as play.
fn who(level: Level, leagues: usize, seed: u32) {
    let rows: Vec<(Position, usize, f64)> = (0..leagues)
        .into_par_iter()
        .flat_map_iter(|k| {
            let teams = test_league(level, 32, seed + k as u32);
            teams.into_iter().flat_map(|t| {
                let d = depth_chart(&t, 99.0);
                SKILL.into_iter().flat_map(move |pos| {
                    let men: Vec<usize> = d.list(pos).iter().copied().take(4).collect();
                    let v: Vec<_> =
                        men.iter().enumerate().map(|(k, &i)| (pos, k, wants_ball::need(&t.players[i]))).collect();
                    v
                })
            })
        })
        .collect();
    println!("{level:?}, {leagues} leagues of 32: of 100 men, need none / any / a quarter / half / three quarters");
    let say = |name: &str, v: Vec<f64>| {
        let c = |f: &dyn Fn(f64) -> bool| 100.0 * v.iter().filter(|&&x| f(x)).count() as f64 / v.len().max(1) as f64;
        println!(
            "  {name:<22} {:>6} men  {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1}",
            v.len(),
            c(&|x| x <= 0.0),
            c(&|x| x > 0.0),
            c(&|x| x > 0.25),
            c(&|x| x > 0.5),
            c(&|x| x > 0.75)
        );
    };
    say("all", rows.iter().map(|r| r.2).collect());
    for pos in SKILL {
        say(&format!("{pos:?}"), rows.iter().filter(|r| r.0 == pos).map(|r| r.2).collect());
    }
    say("first receivers", rows.iter().filter(|r| r.0 == Position::WR && r.1 == 0).map(|r| r.2).collect());
}

fn dropback(r: &PlayRecord) -> bool {
    matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
}

/// One man's chances in one game, in order: whether a ball came.
struct Day {
    pos: Position,
    place: usize,
    good: f64,
    chances: Vec<bool>,
}

fn days(g: &[PlayRecord], side: usize, t: &GameTeam) -> Vec<Day> {
    let d = depth_chart(t, 99.0);
    let mut out = Vec::new();
    for pos in SKILL {
        for (place, &i) in d.list(pos).iter().take(4).enumerate() {
            let p = &t.players[i];
            let chances: Vec<bool> = g
                .iter()
                .filter(|r| r.offense == side && !r.nullified && r.on_field[0].contains(&p.id))
                .filter(|r| dropback(r) || (pos == Position::RB && r.kind == PlayType::Run))
                .map(|r| r.target == Some(p.id) || (r.kind == PlayType::Run && r.carrier == Some(p.id)))
                .collect();
            if chances.len() >= 10 {
                out.push(Day { pos, place, good: p.overall_at(pos), chances });
            }
        }
    }
    out
}

fn waits(level: Level, games: usize, seed: u32) {
    let teams = test_league(level, 32, seed);
    FORCE.store(0, Ordering::Relaxed);
    let seen: Vec<(Vec<Day>, Vec<wants_ball::Note>)> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, a) = league_pair(g, teams.len());
            let r = quick_game(&teams[h], &teams[a], level, seed as u64 * 1_000_003 + g as u64);
            let mut v = days(&r.stats.plays, 0, &teams[h]);
            v.extend(days(&r.stats.plays, 1, &teams[a]));
            (v, r.talks.balls)
        })
        .collect();
    let all: Vec<&Day> = seen.iter().flat_map(|s| &s.0).collect();
    println!("{level:?}, {games} games: balls a chance by place (the role's share), and by how good he is");
    for pos in SKILL {
        for place in 0..4 {
            let men: Vec<&&Day> = all.iter().filter(|d| d.pos == pos && d.place == place).collect();
            let rate = |v: &[&&Day]| {
                let n: usize = v.iter().map(|d| d.chances.len()).sum();
                let b: usize = v.iter().map(|d| d.chances.iter().filter(|&&x| x).count()).sum();
                (n, b as f64 / n.max(1) as f64)
            };
            let (n, r) = rate(&men);
            if n < 2000 {
                continue;
            }
            let mut by = men.clone();
            by.sort_by(|a, b| a.good.same_cmp(&b.good));
            let third = by.len() / 3;
            println!(
                "  {pos:?}{} {n:>7} chances {r:.3} (counted on {:.3}) | worst to best third {:.3} {:.3} {:.3}",
                place + 1,
                wants_ball::share(level, pos, place),
                rate(&by[..third]).1,
                rate(&by[third..2 * third]).1,
                rate(&by[2 * third..]).1
            );
        }
    }
    // How long he has waited, in balls his role should have brought him, on
    // each chance; and how often one comes then beside his own usual rate.
    println!(
        "of 100 chances, the wait over 1 / 1.5 / 2 / 3 / 4 balls | a ball at a wait of 0-1 1-2 2-3 3-4 4+ over his role's rate"
    );
    for (name, real, pos, first) in [
        ("first receivers", "22.8 11.6 6.0 1.6 0.5", Position::WR, true),
        ("all receivers", "21.8 10.9 5.5 1.4 0.4", Position::WR, false),
        ("first tight ends", "23.0 11.5 5.8 1.5 0.3", Position::TE, true),
        ("first backs", "15.9 8.3 4.4 1.3 0.4", Position::RB, true),
    ] {
        let mut over = [0usize; 5];
        let mut n = 0usize;
        let mut haz = [[0.0f64; 2]; 5];
        for d in all.iter().filter(|d| d.pos == pos && (!first || d.place == 0)) {
            let s = wants_ball::share(level, pos, d.place);
            let mut w = 0.0;
            for &b in &d.chances {
                n += 1;
                for (o, at) in over.iter_mut().zip([1.0, 1.5, 2.0, 3.0, 4.0]) {
                    *o += (w > at) as usize;
                }
                let h = &mut haz[(w as usize).min(4)];
                h[0] += s;
                h[1] += b as u8 as f64;
                w = if b { 0.0 } else { w + s };
            }
        }
        let o: Vec<String> = over.iter().map(|&x| format!("{:.1}", 100.0 * x as f64 / n.max(1) as f64)).collect();
        let h: Vec<String> = haz.iter().map(|h| format!("{:.2}", h[1] / h[0].max(1e-9))).collect();
        println!("  {name:<17} {} (real {real}) | {}", o.join(" "), h.join(" "));
    }
    let notes: Vec<&wants_ball::Note> = seen.iter().flat_map(|s| &s.1).collect();
    let share = |a: Answer| 100.0 * notes.iter().filter(|n| n.how == a).count() as f64 / notes.len().max(1) as f64;
    println!(
        "a staff takes it up {:.2} times a team game: a ball {:.0}, a word {:.0}, its plan {:.0} of 100",
        notes.len() as f64 / (2 * games) as f64,
        share(Answer::Feed),
        share(Answer::Word),
        share(Answer::Keep)
    );
}

/// What a set of games gave the star's team.
#[derive(Default, Clone, Copy)]
struct Sum {
    margin: f64,
    sq: f64,
    points: f64,
    drops: f64,
    drop_epa: f64,
    runs: f64,
    run_yards: f64,
    // His passes on the field, his throws, catches, yards and their worth.
    on: f64,
    thrown: f64,
    caught: f64,
    yards: f64,
    worth: f64,
    picks: f64,
    others: f64,
    others_worth: f64,
    asked: f64,
    // The calls with his name on them: how many, their worth, thrown to him.
    named: [f64; 3],
    // First and second downs' passes with him on the field, the first two
    // after his staff took it up: how many, their worth, thrown to him. The
    // same point of the same games in every arm.
    next: [f64; 3],
}

fn star(level: Level, games: usize, seed: u32) {
    let base = test_league(level, 32, seed);
    // Nobody else on either side needs the ball, so the arms differ in him.
    let calm: Vec<GameTeam> = base
        .iter()
        .map(|t| {
            let mut t = t.clone();
            for p in t.players.iter_mut() {
                if wants_ball::need(p) > 0.0 {
                    (p.personality.traits.ego, p.personality.traits.professionalism) = (10, 10);
                }
            }
            t
        })
        .collect();
    let made = |ego: u8, prof: u8| -> Vec<(GameTeam, u32)> {
        calm.iter()
            .map(|t| {
                let mut t = t.clone();
                let i = depth_chart(&t, 99.0).list(Position::WR)[0];
                (t.players[i].personality.traits.ego, t.players[i].personality.traits.professionalism) = (ego, prof);
                let id = t.players[i].id;
                (t, id)
            })
            .collect()
    };
    let play = |teams: &[(GameTeam, u32)], force: u8| -> Sum {
        FORCE.store(force, Ordering::Relaxed);
        let rows: Vec<Sum> = (0..games)
            .into_par_iter()
            .map(|g| {
                let (h, a) = league_pair(g, teams.len());
                // The star's team at home and away by turns.
                let (home, away) = if g % 2 == 0 { (&teams[h].0, &calm[a]) } else { (&calm[h], &teams[a].0) };
                let (side, id) = if g % 2 == 0 { (0, teams[h].1) } else { (1, teams[a].1) };
                let r = quick_game(home, away, level, seed as u64 * 1_000_003 + g as u64);
                let s = r.stats.score;
                let mut x = Sum { points: s[side] as f64, ..Sum::default() };
                x.margin = (s[side] - s[1 - side]) as f64;
                x.sq = x.margin * x.margin;
                x.asked = r.talks.balls.len() as f64;
                if let Some(n) = r.talks.balls.iter().find(|n| n.id == id) {
                    let early = |p: &&PlayRecord| {
                        p.offense == side
                            && !p.nullified
                            && p.n > n.play
                            && p.down < 3
                            && dropback(p)
                            && p.on_field[0].contains(&id)
                    };
                    for p in r.stats.plays.iter().filter(early).take(2) {
                        x.next[0] += 1.0;
                        x.next[1] += p.epa;
                        x.next[2] += (p.target == Some(id)) as u8 as f64;
                    }
                }
                for p in r.stats.plays.iter().filter(|p| p.offense == side && !p.nullified) {
                    if p.kind == PlayType::Run {
                        x.runs += 1.0;
                        x.run_yards += p.yards;
                    }
                    if !dropback(p) {
                        continue;
                    }
                    x.drops += 1.0;
                    x.drop_epa += p.epa;
                    use afm_engine::game::first_look::{LookWhy, Tag};
                    if let Some(l) = p.first_look.as_deref()
                        && matches!(
                            l.why,
                            LookWhy::Tag(Tag::Feed) | LookWhy::Covered(Tag::Feed) | LookWhy::Checked(Tag::Feed)
                        )
                    {
                        x.named[0] += 1.0;
                        x.named[1] += p.epa;
                        x.named[2] += (p.target == Some(id)) as u8 as f64;
                    }
                    x.on += p.on_field[0].contains(&id) as u8 as f64;
                    if p.target == Some(id) {
                        x.thrown += 1.0;
                        x.caught += p.complete as u8 as f64;
                        x.yards += if p.complete { p.yards } else { 0.0 };
                        x.worth += p.epa;
                        x.picks += p.interception as u8 as f64;
                    } else if p.target.is_some() {
                        x.others += 1.0;
                        x.others_worth += p.epa;
                    }
                }
                x
            })
            .collect();
        rows.into_iter().fold(Sum::default(), |a, b| Sum {
            margin: a.margin + b.margin,
            sq: a.sq + b.sq,
            points: a.points + b.points,
            drops: a.drops + b.drops,
            drop_epa: a.drop_epa + b.drop_epa,
            runs: a.runs + b.runs,
            run_yards: a.run_yards + b.run_yards,
            on: a.on + b.on,
            thrown: a.thrown + b.thrown,
            caught: a.caught + b.caught,
            yards: a.yards + b.yards,
            worth: a.worth + b.worth,
            picks: a.picks + b.picks,
            others: a.others + b.others,
            others_worth: a.others_worth + b.others_worth,
            asked: a.asked + b.asked,
            next: [a.next[0] + b.next[0], a.next[1] + b.next[1], a.next[2] + b.next[2]],
            named: [a.named[0] + b.named[0], a.named[1] + b.named[1], a.named[2] + b.named[2]],
        })
    };
    let g = games as f64;
    println!("{level:?}, {games} games an arm: the first receiver of one team");
    let say = |name: &str, s: &Sum| {
        let se = ((s.sq / g - (s.margin / g) * (s.margin / g)) / g).sqrt();
        println!(
            "  {name:<34} margin {:+.2} (se {se:.2}) points {:.2} | EPA a dropback {:+.4}, yards a run {:.3} | he: {:.2} throws, {:.2} catches, {:.1} yards, {:+.3} a throw, {:.1} picks of 100; others {:+.3} a throw | taken up {:.2} a game; his name on {:.2} calls at {:+.3}, {:.0} of 100 thrown to him | the next two early-down passes {:.0}: {:+.3} each, {:.0} of 100 to him",
            s.margin / g,
            s.points / g,
            s.drop_epa / s.drops,
            s.run_yards / s.runs,
            s.thrown / g,
            s.caught / g,
            s.yards / g,
            s.worth / s.thrown,
            100.0 * s.picks / s.thrown,
            s.others_worth / s.others,
            s.asked / g,
            s.named[0] / g,
            s.named[1] / s.named[0].max(1.0),
            100.0 * s.named[2] / s.named[0].max(1.0),
            s.next[0],
            s.next[1] / s.next[0].max(1.0),
            100.0 * s.next[2] / s.next[0].max(1.0),
        );
    };
    let (needs, pro) = (made(19, 5), made(19, 19));
    let only = std::env::var("AFM_ARMS").unwrap_or_else(|_| "4,3,1,2,0,p3,p1".into());
    for (key, name, f) in [
        ("4", "waiting takes nothing from him", 4),
        ("3", "keep the plan", 3),
        ("1", "call one for him", 1),
        ("2", "a word", 2),
        ("0", "the staff's own choice", 0),
        ("p3", "a professional, keep the plan", 3),
        ("p1", "a professional, call one for him", 1),
    ] {
        if only.split(',').any(|k| k == key) {
            say(name, &play(if key.starts_with('p') { &pro } else { &needs }, f));
        }
    }
}
