//! What a team shows more and less of this week (`game::week`): it reads
//! the opponent, it is new for each game, wider for a creative coordinator,
//! and it gives way to what the head coach asked for.

use crate::game::calling::{Film, Lean};
use crate::game::guide::{Firm, Want};
use crate::game::playbook::{Coverage, Personnel};
use crate::game::roster::{OffScheme, Staff};
use crate::game::roster_fit::DefFit;
use crate::game::synthetic::synthetic_league;
use crate::game::tables::Book;
use crate::game::week::{Part, Show, WeekPlan};
use crate::game::{GameSetup, PlayType, play_game};
use crate::player::Level;
use crate::rng::Rng;
use crate::same::Same;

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
    let all: Vec<[f64; 5]> = (0..n).map(|_| parts(&WeekPlan::make(s, film, them, Book::Nfl, &mut rng))).collect();
    let mean = [0, 1, 2, 3, 4].map(|k| all.iter().map(|x| x[k]).sum::<f64>() / n as f64);
    let sd =
        [0, 1, 2, 3, 4].map(|k| (all.iter().map(|x| (x[k] - mean[k]).same_powi(2)).sum::<f64>() / n as f64).sqrt());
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
fn the_plan_is_told_in_steps() {
    let p = WeekPlan { heavy: -0.9, gun: 0.4, motion: 0.05, man: 0.0, rush: 0.7 };
    assert_eq!(Part::ALL.map(|k| p.level(k)), [-2, 1, 0, 0, 2]);
    assert_eq!(Part::Heavy.says(-2), "far more three receivers");
    assert_eq!(Part::Rush.says(1), "more blitzes");
    assert!(Part::ALL.iter().all(|k| k.says(0) == "as usual"));
}

#[test]
fn your_say_takes_the_place_of_the_coordinators() {
    let made = WeekPlan { heavy: 0.5, gun: 0.6, motion: 0.3, man: -0.3, rush: 0.35 };
    let show = |part, to| Show { part, his: made.level(part), to };
    let none = Lean::default();
    // Drop one, turn one round, leave the rest his.
    let p = made.with(&[show(Part::Heavy, 0), show(Part::Man, 2)], &none);
    assert_eq!(Part::ALL.map(|k| p.level(k)), [0, 1, 1, 2, 1]);
    assert!(p.heavy == 0.0 && p.gun == made.gun && p.rush == made.rush, "{p:?}");
    // Every step you can pick reads back as that step.
    for part in Part::ALL {
        for to in -2..=2 {
            assert_eq!(made.with(&[show(part, to)], &none).level(part), to, "{part:?} {to}");
        }
    }
    // A promise on the gun stands whatever the week says.
    let word = Lean { gun: 0.4, ..Lean::default() };
    assert_eq!(made.with(&[show(Part::Gun, 2)], &word).gun, 0.0);
}

#[test]
fn a_reason_is_what_the_plan_was_made_from() {
    let mut s = staff(10.0);
    let mut film = Film { def_snaps: 600.0, blitz: 300.0, ..Film::default() };
    film.cov[Coverage::Cover1 as usize] = 480.0;
    let none = DefFit::default();
    let mut rng = Rng::new(5);
    let (mut read, mut own, mut together) = (0, 0, 0);
    for _ in 0..400 {
        let (p, why) = WeekPlan::reasoned(&s, &film, &none, Book::Nfl, &mut rng);
        let heavy = why.words(Part::Heavy, &p, "Hale");
        match p.level(Part::Heavy) {
            0 => assert_eq!(heavy, "Nothing asks for a change."),
            // A defense that blitzes half the time never asks for fewer
            // tight ends: that is his own idea.
            n if n < 0 => assert_eq!(heavy, "Hale's own idea for this week, not off their film."),
            _ if heavy.contains("They blitz on 50% of snaps") => read += 1,
            _ => own += 1,
        }
        let gun = why.words(Part::Gun, &p, "Hale");
        if gun.contains("It goes with the tight ends") {
            together += 1;
            assert!(p.level(Part::Gun) < 0 && p.level(Part::Heavy) > 0, "{p:?}: {gun}");
        }
        for part in Part::ALL {
            let t = why.words(part, &p, "Hale");
            assert!(!t.contains("NaN") && t.ends_with('.'), "{t}");
        }
    }
    assert!(read > 60 && own < read && together > 5, "{read} {own} {together}");
    // No film: nothing is said about it.
    s.film_study = 0.0;
    let (p, why) = WeekPlan::reasoned(&s, &Film::default(), &none, Book::Nfl, &mut rng);
    assert!(Part::ALL.iter().all(|&k| !why.words(k, &p, "Hale").contains('%')));
}

/// The team's shares of its snaps on early downs: two tight ends or more,
/// the gun on runs, motion, man and five rushers. And the snaps by group.
fn played(week: WeekPlan) -> ([f64; 5], Vec<(Personnel, f64)>) {
    let (mut k, mut of) = ([0.0; 5], [0.0; 5]);
    let mut groups: Vec<(Personnel, f64)> =
        ["11", "12", "21", "10", "22", "13"].iter().filter_map(|n| Some((Personnel::of_name(n)?, 0.0))).collect();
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
                    if let Some(g) = groups.iter_mut().find(|g| g.0.name() == p.personnel) {
                        g.1 += 1.0;
                    }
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
    ([0, 1, 2, 3, 4].map(|i| k[i] / of[i]), groups)
}

#[test]
fn the_team_plays_the_plan() {
    let one = |x: f64| WeekPlan { heavy: x, gun: x, motion: x, man: x, rush: x };
    let ((less, _), (more, _)) = (played(one(-0.6)), played(one(0.6)));
    let (usual, groups) = played(one(0.0));
    for (k, part) in Part::ALL.into_iter().enumerate() {
        // The share the Game plan screen says a change makes is near what
        // the team then plays.
        let says = [-0.6, 0.6].map(|x| part.expected(usual[k], &groups, x));
        eprintln!("{part:?}: {:.3}, {:.3}, {:.3}; said {says:.3?}", less[k], usual[k], more[k]);
        assert!(more[k] > less[k] + 0.08, "{part:?}: {:.3} to {:.3}", less[k], more[k]);
        for (is, said) in [(less[k], says[0]), (more[k], says[1])] {
            assert!((is - said).abs() < 0.08, "{part:?}: {is:.3}, said {said:.3}");
        }
    }
}
