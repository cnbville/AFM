//! What a team shows more and less of this week (`game::week`): it reads
//! the opponent, it is new for each game, wider for a creative coordinator,
//! and it gives way to what the head coach asked for.

use crate::game::calling::{Film, Lean};
use crate::game::guide::{Firm, Want};
use crate::game::playbook::{Coverage, Personnel};
use crate::game::roster::{OffScheme, Staff};
use crate::game::roster_fit::DefFit;
use crate::game::synthetic::synthetic_league;
use crate::game::week::WeekPlan;
use crate::game::{GameSetup, PlayType, play_game};
use crate::player::Level;
use crate::rng::Rng;

fn staff(creativity: f64) -> Staff {
    let mut s = Staff::average(OffScheme::WestCoast);
    s.film_study = 20.0;
    s.offense.creativity = creativity;
    s.defense.creativity = creativity;
    s
}

fn parts(p: &WeekPlan) -> [f64; 5] {
    [p.heavy, p.gun, p.motion, p.man, p.rush]
}

/// Many weeks against one opponent: each part's mean and spread.
fn weeks(s: &Staff, film: &Film, them: &DefFit) -> ([f64; 5], [f64; 5]) {
    let mut rng = Rng::new(23);
    let n = 4000;
    let all: Vec<[f64; 5]> = (0..n).map(|_| parts(&WeekPlan::make(s, film, them, true, &mut rng))).collect();
    let mean = [0, 1, 2, 3, 4].map(|k| all.iter().map(|x| x[k]).sum::<f64>() / n as f64);
    let sd = [0, 1, 2, 3, 4].map(|k| (all.iter().map(|x| (x[k] - mean[k]).powi(2)).sum::<f64>() / n as f64).sqrt());
    (mean, sd)
}

#[test]
fn the_plan_reads_the_opponent_and_is_new_every_week() {
    let (s, none) = (staff(10.0), DefFit::default());
    let (even, sd) = weeks(&s, &Film::default(), &none);
    assert!(even.iter().all(|x| x.abs() < 0.05), "no film and typical men: no lean on average {even:?}");
    assert!(sd.iter().all(|&x| x > 0.15), "and still a change every week {sd:?}");
    let (_, plain) = weeks(&staff(2.0), &Film::default(), &none);
    let (_, creative) = weeks(&staff(18.0), &Film::default(), &none);
    for k in 0..5 {
        assert!(creative[k] > 1.5 * plain[k], "a creative coordinator changes more: {plain:?} {creative:?}");
    }
    // A defense that blitzes 40% and plays 60% man.
    let mut film = Film { def_snaps: 600.0, blitz: 240.0, ..Film::default() };
    film.cov[Coverage::Cover1 as usize] = 360.0;
    let (seen, _) = weeks(&s, &film, &none);
    assert!(seen[0] > even[0] + 0.08, "more tight ends against a blitzing defense: {seen:?}");
    assert!(seen[2] > even[2] + 0.04, "more motion against man: {seen:?}");
    // A defense softer against the pass than the run by a point a play.
    let soft = DefFit { dpers: [[0.0, 1.0]; 2], ..DefFit::default() };
    let (seen, _) = weeks(&s, &Film::default(), &soft);
    assert!(seen[0] < even[0] - 0.2 && seen[1] > even[1] + 0.2, "three receivers and the gun on it: {seen:?}");
}

#[test]
fn the_plan_gives_way_to_what_the_head_coach_asked_for() {
    let p = WeekPlan { heavy: 1.0, gun: 1.0, motion: 1.0, man: 1.0, rush: 1.0 };
    let mut s = staff(10.0);
    assert_eq!(p.held(&s, &Lean::default()), p, "nothing asked, nothing held back");
    s.guide.man = Want::new(0.5, Firm::Firm);
    s.guide.pressure = Want::new(0.3, Firm::Lean);
    s.guide.personnel = Want::new(Personnel::P12, Firm::Firm);
    let h = p.held(&s, &Lean::default());
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(near(h.man, 0.15) && near(h.rush, 0.45) && near(h.heavy, 0.15), "{h:?}");
    assert!(near(h.gun, 1.0) && near(h.motion, 1.0), "the rest is still the coordinator's: {h:?}");
    // Your word to a player on the gun is the word that counts.
    assert_eq!(p.held(&s, &Lean { gun: 0.4, ..Lean::default() }).gun, 0.0);
}

#[test]
fn the_plan_is_told_biggest_first() {
    let p = WeekPlan { heavy: -0.9, gun: 0.4, motion: 0.05, man: 0.0, rush: 0.7 };
    assert_eq!(p.lines(true), ["more three receivers", "more runs and play action from the gun"]);
    assert_eq!(p.lines(false), ["more blitzes"]);
    assert!(WeekPlan::default().lines(true).is_empty());
}

/// The team's shares of its snaps on early downs: two tight ends or more,
/// the gun on runs, motion, man and five rushers.
fn played(week: WeekPlan) -> [f64; 5] {
    let (mut k, mut of) = ([0.0; 5], [0.0; 5]);
    for seed in 90..92 {
        let t = synthetic_league(Level::NFL, 2, seed);
        let mut home = t[1].clone();
        home.prep.week = Some(week);
        let mut away = t[0].clone();
        away.prep.week = Some(WeekPlan::default());
        for g in 0..20 {
            let mut s = GameSetup::new(&home, &away, Level::NFL, 4_000 + g);
            s.keep = true;
            for p in &play_game(&s).stats.plays {
                if p.down > 2 || !matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack) {
                    continue;
                }
                let mut add = |i: usize, on: bool| {
                    k[i] += f64::from(on);
                    of[i] += 1.0;
                };
                if p.offense == 0 {
                    add(0, ["12", "13", "22"].contains(&p.personnel.as_str()));
                    if p.kind == PlayType::Run {
                        add(1, !p.under_center);
                    }
                    add(2, p.call.contains("motion") || p.call.starts_with("shift"));
                } else if !p.defense_call.is_empty() {
                    add(3, crate::world::folk::usage::coverage_of(&p.defense_call).is_some_and(|c| c.is_man()));
                    add(4, ["blitz", "fire zone"].iter().any(|x| p.defense_call.contains(x)));
                }
            }
        }
    }
    [0, 1, 2, 3, 4].map(|i| k[i] / of[i])
}

#[test]
fn the_team_plays_the_plan() {
    let one = |x: f64| WeekPlan { heavy: x, gun: x, motion: x, man: x, rush: x };
    let (less, more) = (played(one(-0.6)), played(one(0.6)));
    for (k, name) in ["two tight ends", "gun runs", "motion", "man", "blitzes"].iter().enumerate() {
        eprintln!("{name}: {:.3} to {:.3}", less[k], more[k]);
        assert!(more[k] > less[k] + 0.08, "{name}: {:.3} to {:.3}", less[k], more[k]);
    }
}
