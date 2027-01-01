//! The coach system measured (`afm_engine::world::ten`; every size is in
//! `ten/sizes.rs`): what a point of each of the ten attributes comes to on
//! the field, what your level's other coaches are, how fast yours grow,
//! and what the Headhunter's two abilities do to recruits.
//!
//! `cargo run --release --bin ten_check -- weeks`
//!   how long 10 to 16 takes by how much of a week goes into one attribute.
//! `... -- grow [men a position] [times]`
//!   two years under a head coach with Player Development 5, 10 and 16: how
//!   far starters of every position come at each level, both kinds of career;
//!   `times` reads another size of `sizes::GROWS` without a build.
//! `... -- world <world file>`
//!   the other coaches by level (they have ratings, never the ten), and the
//!   fixed marks your ten are read against.
//! `... -- field <world file> [games] [nfl|fbs] [attribute,...|slant]`
//!   your team dressed with one attribute at 5, 10 and 16 on the same games
//!   against the sixteen teams nearest it: points, flags, starters that fit
//!   and plays known; `slant`: what a pass the other side keeps calling gains
//!   against each Adjustments, by the minute. 2,000 games an arm tell half a
//!   point; one attribute at a time takes a minute or two.
//! `... -- pull <world file> [program]`
//!   where a program stands with every recruit on its board or in reach,
//!   with and without First Call.
//! `... -- play <world file> <days> <none|headhunter|attribute=value,...> [program] [out]`
//!   a career at the program played on with your staff running it (stand-in
//!   games): the class, the trust, the men the two abilities brought.
//!
//! A world comes from a file (`afm_engine::save::open_world`). Measures only.

use afm_engine::calendar::date_text;
use afm_engine::development::{SeasonContext, develop_season};
use afm_engine::game::{GameTeam, quick_game};
use afm_engine::player::{Level, ProspectOptions, generate_prospect};
use afm_engine::same::Same;
use afm_engine::world::coach::{CoachTier, Ratings, Role};
use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::ten::{Attr, archetype, archetype::Archetype, growth, headhunter, sizes};
use afm_engine::world::{Stage, World};
use afm_engine::{PlayingTime, Position, Rng};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let at = |k: usize| args.get(k).map(String::as_str);
    match (at(0), at(1)) {
        (Some("weeks"), _) => weeks(),
        (Some("grow"), n) => {
            grow(n.and_then(|x| x.parse().ok()).unwrap_or(400), at(2).and_then(|x| x.parse().ok()).unwrap_or(1.0))
        }
        (Some("world"), Some(f)) => world(&open(f)),
        (Some("field"), Some(f)) => field(
            open(f),
            at(2).and_then(|x| x.parse().ok()).unwrap_or(1000),
            at(3).unwrap_or("fbs"),
            at(4).unwrap_or("all"),
        ),
        (Some("pull"), Some(f)) => pull(open(f), at(2).unwrap_or("South Carolina")),
        (Some("play"), Some(f)) => {
            let days = at(2).and_then(|x| x.parse().ok()).expect("days");
            play(open(f), days, at(3).unwrap_or("none"), at(4).unwrap_or("South Carolina"), at(5));
        }
        _ => eprintln!(
            "ten_check weeks | grow [men] | world <file> | field <file> [games] [nfl|fbs] [which] | pull <file> [program] | play <file> <days> <who> [program] [out]"
        ),
    }
}

fn open(f: &str) -> World {
    let mut w = afm_engine::save::open_world(Path::new(f)).expect("a world file");
    w.options.engine_from = Some(2100);
    afm_engine::debug::hs_stand_in(&mut w);
    w.set_tallies_off(true);
    w
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len().max(2) - 1) as f64).sqrt()
}

// ---- How fast yours grow ------------------------------------------------------

fn weeks() {
    println!("Weeks of work until an attribute gets from one mark to the next, by the week's share of it");
    println!("(stretches of work on it, on everything else)");
    for (name, on, rest) in [
        ("left to your staff", 0.0, 12.0),
        ("one of many", 3.0, 21.0),
        ("the page's plan", sizes::FORECAST_ON, sizes::FORECAST_REST),
        ("nearly all of it", 20.0, 6.0),
    ] {
        let until = |from: f64, to: f64| (1..2000).find(|&n| growth::after(from, n, on, rest) >= to);
        let year = growth::after(10.0, 52, on, rest) - 10.0;
        let cell = |x: Option<u32>| x.map_or("never".into(), |n| format!("{:.1} years", n as f64 / 52.0));
        println!(
            "  {name:<20} ({on:>2}, {rest:>2}): a year from 10 gives {year:.2}; 5 to 10 {}, 10 to 16 {}, 16 to 18 {}",
            cell(until(5.0, 10.0)),
            cell(until(10.0, 16.0)),
            cell(until(16.0, 18.0))
        );
    }
}

// ---- What Player Development comes to ---------------------------------------------------

/// The head coach the growth is read against: an FBS or NFL head coach's
/// usual Player Development (`world`).
const USUAL: f64 = 11.5;

fn grow(men: u32, by: f64) {
    println!(
        "Two years under one head coach, the overall of starters ({men} a position, every position but kickers and punters)"
    );
    for open in [false, true] {
        println!("\n{} career", if open { "An Open development" } else { "A standard" });
        for (label, from, level) in [
            ("High school, 15 to 17", 15, Level::HS),
            ("College, 18 to 20", 18, Level::FBS),
            ("College, 20 to 22", 20, Level::FBS),
            ("NFL, 22 to 24", 22, Level::NFL),
            ("NFL, 26 to 28", 26, Level::NFL),
        ] {
            let at = |age: u32| {
                if age < 18 {
                    Level::HS
                } else if age < 22 {
                    Level::FBS
                } else {
                    Level::NFL
                }
            };
            let marks = [5.0, 10.0, 15.0, 16.0];
            let rows: Vec<[f64; 6]> = Position::ALL
                .into_par_iter()
                .filter(|p| !matches!(p, Position::K | Position::P | Position::LS))
                .flat_map(|pos| (0..men).into_par_iter().map(move |i| (pos, i)))
                .map(|(pos, i)| {
                    let id = 900_000 + i + 10_000 * pos.index() as u32;
                    let mut rng = Rng::new(97 ^ id.wrapping_mul(0x9E37_79B9));
                    let z = 1.6 + 0.5 * rng.normal(0.0, 1.0);
                    let o = ProspectOptions { id: Some(id), position: Some(pos), age: Some(14), talent_z: Some(z) };
                    let mut p = generate_prospect(&mut rng, o);
                    if open {
                        p.learning = Some(Default::default());
                    }
                    while p.age < from {
                        let c = SeasonContext::new(at(p.age), 12.0, PlayingTime::Starter);
                        develop_season(&mut p, &c, &mut rng);
                    }
                    let mut row = [p.overall(), 0.0, 0.0, 0.0, 0.0, 0.0];
                    for (k, d) in marks.into_iter().enumerate() {
                        let mut q = p.clone();
                        for y in 0..2 {
                            let mut c = SeasonContext::new(level, 12.0, PlayingTime::Starter);
                            c.head = by * (d - USUAL);
                            develop_season(&mut q, &c, &mut Rng::new(id ^ (y + 1)));
                        }
                        row[k + 1] = q.overall();
                    }
                    row
                })
                .collect();
            let col = |k: usize| mean(&rows.iter().map(|r| r[k]).collect::<Vec<_>>());
            println!(
                "  {label:<22} {:.1} becomes {:.1} at 5, {:.1} at 10, {:.1} at 15, {:.1} at 16: {:.2} a point",
                col(0),
                col(1),
                col(2),
                col(3),
                col(4),
                (col(4) - col(1)) / 11.0
            );
        }
    }
}

// ---- The world's coaches ----------------------------------------------------------

/// What the other coaches are by level and job, on the scale of every coach
/// in the game (none of them has the ten), and beside it the fixed marks
/// your ten are read against (`ten::usual`), which come from these averages.
/// One of another coach's ratings, by name.
type Part = (&'static str, fn(&Ratings) -> f64);

fn world(w: &World) {
    println!("Every other coach by level on {}: average (spread)", date_text(w.today));
    let parts: [Part; 7] = [
        ("teaching", |r| r.taught()),
        ("scheme", |r| r.scheme),
        ("game management", |r| r.game_management),
        ("motivation", |r| r.motivation),
        ("discipline", |r| r.discipline),
        ("recruiting", |r| r.recruiting),
        ("relationships", |r| r.relationships),
    ];
    for tier in [CoachTier::Nfl, CoachTier::Fbs, CoachTier::Fcs, CoachTier::SmallCollege, CoachTier::HighSchool] {
        for (who, pick) in [
            ("head coaches", (|r: Role| r == Role::HeadCoach) as fn(Role) -> bool),
            ("coordinators", |r| matches!(r, Role::OffensiveCoordinator | Role::DefensiveCoordinator)),
            ("position coaches", |r| matches!(r, Role::PositionCoach(_))),
        ] {
            let men: Vec<Ratings> = w
                .coaches
                .iter()
                .filter(|c| {
                    afm_engine::debug::coach_ten(c).is_none()
                        && c.job.is_some_and(|j| pick(j.role) && afm_engine::debug::job_tier(w, &j) == tier)
                })
                .map(afm_engine::debug::coach_ratings)
                .collect();
            if men.is_empty() {
                continue;
            }
            println!("\n{tier:?} {who} ({})", men.len());
            // `ten/usual.rs` holds these, rounded: each man's ratings turned
            // into the ten as your own older file's are, then averaged.
            let mark = |a: Attr, get: fn(&Ratings) -> f64| {
                mean(&men.iter().map(|r| sizes::from_file(a, get(r))).collect::<Vec<f64>>())
            };
            println!(
                "  on your scale: teaching {:.2}, scheme {:.2}, game management {:.2}, discipline {:.2}",
                mark(Attr::Development, |r| r.taught()),
                mark(Attr::Scheme, |r| r.scheme),
                mark(Attr::GameManagement, |r| r.game_management),
                mark(Attr::Discipline, |r| r.discipline)
            );
            for (name, get) in parts {
                let v: Vec<f64> = men.iter().map(get).collect();
                println!("  {name:<20} {:>6.2} ({:.1})", mean(&v), sd(&v));
            }
        }
        let marks: Vec<String> =
            Attr::ALL.iter().map(|&a| format!("{} {:.1}", a.name(), afm_engine::debug::usual_head(tier, a))).collect();
        println!("\n  your ten are read against: {}", marks.join(", "));
    }
}

// ---- Your career ------------------------------------------------------------------

fn you(who: &str) -> You {
    let mut ability = archetype::plain_start();
    let mut path = serde_json::json!({});
    if who == "headhunter" {
        ability = Archetype::Headhunter.start();
        path = serde_json::json!({ "archetype": "Headhunter" });
    } else if who != "none" {
        for part in who.split(',') {
            let (k, v) = part.split_once('=').expect("attribute=value");
            ability.set(Attr::by_key(k).expect("an attribute's key"), v.parse().expect("a number"));
        }
    }
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 9.0,
        "ability": ability, "contacts": 10.0, "path": path,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
    }))
    .expect("you")
}

fn program(w: &World, name: &str) -> usize {
    (0..w.programs.len()).find(|&j| w.program_name(j) == name || w.programs[j].real_name == name).unwrap_or_else(|| {
        // A small world may not have him: the middle FBS program.
        let mut v: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).collect();
        v.sort_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige).then(a.cmp(&b)));
        v[v.len() / 2]
    })
}

// ---- On the field -----------------------------------------------------------------

/// One arm's games: the margin, both sides' points and your flags.
fn games(me: &GameTeam, opp: &[GameTeam], level: Level, n: usize) -> Vec<[f64; 4]> {
    (0..n)
        .into_par_iter()
        .map(|g| {
            let (o, home) = (&opp[g % opp.len()], (g / opp.len()).is_multiple_of(2));
            let r = if home {
                quick_game(me, o, level, 77_000 + g as u64)
            } else {
                quick_game(o, me, level, 77_000 + g as u64)
            };
            let k = usize::from(!home);
            let flags =
                r.stats.plays.iter().flat_map(|p| p.penalties.iter()).filter(|p| p.1 == k && p.4).count() as f64;
            let (f, a) = (r.stats.score[k] as f64, r.stats.score[1 - k] as f64);
            [f - a, f, a, flags]
        })
        .collect()
}

/// The other side keeps calling one pass (seven of ten dropbacks): what each
/// such throw gains against your defense, by six minutes of the game.
fn answers(me: &GameTeam, opp: &[GameTeam], level: Level, n: usize) -> [f64; 10] {
    use afm_engine::game::playbook::{Backfield, PASS_CONCEPTS, Personnel, PlayKind, Set};
    use afm_engine::game::roster::SheetCall;
    let play = PASS_CONCEPTS.iter().position(|c| c.name == "slant-flat").expect("the play");
    let call = SheetCall(Personnel::P11, Backfield::Shotgun, Set::Doubles, PlayKind::Pass(play), None, None);
    let opp: Vec<GameTeam> = opp
        .iter()
        .map(|t| {
            let mut t = t.clone();
            t.prep.sheet = (1..14).filter(|&b| b != afm_engine::game::sheet::SHOTS).map(|b| (b, vec![call])).collect();
            t.prep.wet = t.prep.sheet.clone();
            t.prep.stick = 0.7;
            t
        })
        .collect();
    let sums: Vec<[(f64, f64); 10]> = (0..n)
        .into_par_iter()
        .map(|g| {
            let r = quick_game(me, &opp[g % opp.len()], level, 99_000 + g as u64);
            let mut s = [(0.0, 0.0); 10];
            for p in r
                .stats
                .plays
                .iter()
                .filter(|p| p.offense == 1 && !p.nullified && p.quarter <= 4 && p.call.contains("slant-flat"))
            {
                let minute = (p.quarter as f64 - 1.0) * 15.0 + 15.0 - p.clock / 60.0;
                let k = ((minute / 6.0) as usize).min(9);
                s[k].0 += p.epa.clamp(-3.0, 3.0);
                s[k].1 += 1.0;
            }
            s
        })
        .collect();
    std::array::from_fn(|k| {
        let (a, b) = sums.iter().fold((0.0, 0.0), |x, s| (x.0 + s[k].0, x.1 + s[k].1));
        a / f64::max(b, 1.0)
    })
}

fn field(mut w: World, n: usize, level: &str, which: &str) {
    let nfl = level == "nfl";
    let (job, opp): (Job, Vec<GameTeam>) = if nfl {
        let on: Vec<usize> =
            (0..w.clubs.len()).filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year)).collect();
        let mine = on[on.len() / 2];
        let opp =
            on.iter().filter(|&&t| t != mine).filter_map(|&t| w.debug_nfl_team(t).map(|x| x.0)).take(16).collect();
        (Job::Nfl(mine), opp)
    } else {
        let mut v: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).collect();
        v.sort_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige).then(a.cmp(&b)));
        let at = v.len() / 2;
        let lo = at.saturating_sub(8);
        let opp = v.iter().skip(lo).take(17).filter(|&&j| j != v[at]).filter_map(|&j| w.debug_game_team(j)).collect();
        (Job::College(v[at]), opp)
    };
    let me = w.start_career(&you("none"), job, 7);
    println!(
        "{} against {} teams near it, {n} games an arm, {}",
        if nfl { "An NFL club" } else { "An FBS team" },
        opp.len(),
        date_text(w.today)
    );
    let mut dress = |a: Attr, v: f64| {
        afm_engine::debug::set_ten(&mut w, me, |x| {
            *x = archetype::plain_start();
            x.set(a, v);
        });
        w.seat_game_team().expect("your team dresses")
    };
    let (ten, lv) = dress(Attr::Discipline, 10.0);
    let base = games(&ten, &opp, lv, n);
    let col = |v: &[[f64; 4]], k: usize| mean(&v.iter().map(|x| x[k]).collect::<Vec<_>>());
    println!(
        "all ten at 10: {:.1} to {:.1}, {:.2} flags, knows {:.1} of 20 plays (the usual staff {:.1}), answers at {:.0}' ({:.0}')",
        col(&base, 1),
        col(&base, 2),
        col(&base, 3),
        ten.staff.knows[0],
        ten.staff.knows[1],
        ten.staff.answers[0],
        ten.staff.answers[1]
    );
    println!(
        "{:<16} {:>4} {:>16} {:>14} {:>14} {:>7} {:>7} {:>9}",
        "attribute", "at", "margin, points", "scored", "allowed", "flags", "plays", "better by"
    );
    for a in [
        Attr::Scheme,
        Attr::Preparation,
        Attr::Adjustments,
        Attr::GameManagement,
        Attr::Discipline,
        Attr::Leadership,
        Attr::Development,
    ] {
        if which != "all" && !which.split(',').any(|x| x == a.key()) {
            continue;
        }
        for v in [5.0, 16.0] {
            let (t, _) = dress(a, v);
            let g = games(&t, &opp, lv, n);
            let d: Vec<f64> = g.iter().zip(&base).map(|(x, y)| x[0] - y[0]).collect();
            // Men whose skills moved against the plain team.
            let moved: f64 = t
                .players
                .iter()
                .zip(&ten.players)
                .map(|(x, y)| {
                    (x.attrs.get(afm_engine::attributes::Attr::FootballIq)
                        - y.attrs.get(afm_engine::attributes::Attr::FootballIq))
                    .signum_or_zero()
                })
                .sum();
            println!(
                "{:<16} {v:>4} {:>+8.2} ({:.2}) {:>+14.2} {:>+14.2} {:>7.2} {:>7.1} {:>+9.0}",
                a.key(),
                mean(&d),
                sd(&d) / (d.len() as f64).sqrt(),
                col(&g, 1) - col(&base, 1),
                col(&g, 2) - col(&base, 2),
                col(&g, 3),
                t.staff.knows[0],
                moved
            );
        }
    }
    if which != "slant" {
        return;
    }
    println!("\nSlant-flat on seven of ten dropbacks: what each gains against you (EPA), by six minutes of the game");
    print!("{:<16}", "Adjustments");
    for k in 0..10 {
        print!("{:>7}", format!("{}'", k * 6));
    }
    println!("{:>9}", "answer at");
    for v in [1.0, 5.0, 10.0, 16.0, 20.0] {
        let (t, _) = dress(Attr::Adjustments, v);
        let e = answers(&t, &opp, lv, n);
        print!("{:<16}", format!("{v} ({:.1})", t.staff.defense.adaptation));
        e.iter().for_each(|x| print!("{x:>7.3}"));
        println!("{:>8.0}'", t.staff.answers[0]);
    }
}

trait Sign {
    fn signum_or_zero(self) -> f64;
}
impl Sign for f64 {
    fn signum_or_zero(self) -> f64 {
        if self.abs() < 0.5 {
            0.0
        } else if self > 0.0 {
            1.0
        } else {
            -1.0
        }
    }
}

// ---- First Call --------------------------------------------------------------------

/// The best schools on a man's list and yours.
fn schools(w: &World, i: usize, j: usize) -> Vec<usize> {
    let c = &w.people[i].cal;
    let mut v: Vec<usize> =
        c.offers.iter().copied().chain(c.early_offers.iter().map(|o| o.0)).chain(c.commit.map(|x| x.0)).collect();
    v.push(j);
    v.sort_unstable();
    v.dedup();
    v
}

/// Whether he is from the program's state or one around it.
fn around(w: &World, j: usize, p: &afm_engine::world::Person) -> bool {
    let code = |s: usize| w.states.get(s).map_or("", |x| x.code.as_str());
    headhunter::near(code(w.programs[j].state), code(p.home_state))
}

/// Every open 3- to 5-star with an offer: his stars, where program `j` stands
/// with him, how many are after him and whether he is near.
type Places = BTreeMap<u32, (u8, usize, usize, bool)>;

fn places(w: &World, j: usize) -> Places {
    w.people
        .par_iter()
        .enumerate()
        .filter(|(_, p)| {
            p.stage == Stage::HighSchool
                && (3..=5).contains(&p.stars)
                && p.cal.signed.is_none()
                && !p.cal.offers.is_empty()
        })
        .map(|(i, p)| {
            let v = schools(w, i, j);
            let u = afm_engine::debug::recruit_appeals(w, i, &v, None);
            let mine = u[v.iter().position(|&x| x == j).unwrap()];
            (p.player.id, (p.stars, u.iter().filter(|x| **x > mine).count(), v.len(), around(w, j, p)))
        })
        .collect()
}

fn pull(mut w: World, name: &str) {
    let j = program(&w, name);
    println!(
        "{} on {}: open 3- to 5-stars with an offer somewhere, and where you stand with each if you offer too",
        w.program_name(j),
        date_text(w.today)
    );
    let mut arms: Vec<(&str, Places)> = Vec::new();
    let me = w.start_career(&you("headhunter"), Job::College(j), 7);
    arms.push(("Headhunter", places(&w, j)));
    w.career.as_mut().expect("career").you.path.archetype = None;
    arms.push(("his attributes alone", places(&w, j)));
    afm_engine::debug::set_ten(&mut w, me, |a| *a = archetype::plain_start());
    arms.push(("all ten at 10", places(&w, j)));
    println!("{:<22} {:>6} {:>8} {:>8} {:>9} {:>10}", "", "stars", "men", "first", "top 3", "place");
    for (name, m, close) in arms.iter().flat_map(|(n, m)| [(n, m, true), (n, m, false)]) {
        println!("{}", if close { "  his state and the states around it" } else { "  everywhere else" });
        for s in [3u8, 4, 5] {
            let v: Vec<_> = m.values().filter(|x| x.0 == s && x.2 >= 4 && x.3 == close).collect();
            let n = v.len().max(1) as f64;
            println!(
                "{name:<22} {s:>6} {:>8} {:>7.1}% {:>8.1}% {:>10.1}",
                v.len(),
                100.0 * v.iter().filter(|x| x.1 == 0).count() as f64 / n,
                100.0 * v.iter().filter(|x| x.1 < 3).count() as f64 / n,
                1.0 + v.iter().map(|x| x.1 as f64).sum::<f64>() / n
            );
        }
    }
}

// ---- A season with him ---------------------------------------------------------------

fn play(mut w: World, days: u32, who: &str, name: &str, out: Option<&str>) {
    let nfl = name == "nfl";
    let job = if nfl {
        let on: Vec<usize> =
            (0..w.clubs.len()).filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year)).collect();
        Job::Nfl(on[on.len() / 2])
    } else {
        Job::College(program(&w, name))
    };
    let me = w.start_career(&you(who), job, 7);
    let t0 = std::time::Instant::now();
    println!("{who} from {}", date_text(w.today));
    for k in 0..days {
        let next = w.today.add(1);
        w.jump_to(next);
        if w.coaches[me].job.is_none() {
            println!("lost the job on {}", date_text(w.today));
            break;
        }
        if (k + 1) % 30 == 0 || k + 1 == days {
            report(&w, me, t0.elapsed().as_secs_f64());
        }
    }
    if let Some(f) = out {
        afm_engine::save::write_world(&w, Path::new(f), "ten_check", "now", None).expect("write the world");
    }
}

fn report(w: &World, me: usize, secs: f64) {
    let a = afm_engine::debug::coach_ten(&w.coaches[me]).expect("your coach has the ten");
    let ten: Vec<String> = a.parts().iter().map(|v| format!("{v:.1}")).collect();
    println!("{} ({secs:.0} s): the ten {}", date_text(w.today), ten.join(" "));
    if let Some(j) = w.seat.and_then(|s| s.program) {
        let mut by: BTreeMap<(i32, u8), usize> = BTreeMap::new();
        for p in &w.people {
            if p.stage == Stage::HighSchool
                && (p.cal.commit.is_some_and(|c| c.0 == j) || p.cal.signed.is_some_and(|s| s.program == j))
            {
                *by.entry((p.class_of, p.stars)).or_default() += 1;
            }
        }
        let class: Vec<String> = by.iter().map(|((y, s), n)| format!("{y}: {n} of {s} stars")).collect();
        let squad: Vec<f64> = w
            .people
            .iter()
            .filter(|p| p.college == Some(j) && p.stage == Stage::College)
            .map(|p| p.trust as f64)
            .collect();
        println!("  committed or signed {}; {} men, trust {:.2}", class.join(", "), squad.len(), mean(&squad));
    }
    if let Some(h) = w.your_path().map(|p| &p.hunter) {
        println!(
            "  First Call brought {} ({} stars since), Not Signed Yet won {}",
            h.came.len(),
            h.made(),
            h.won.len()
        );
    }
}
