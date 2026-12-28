//! What trouble in college costs a man in a draft (`world/red_flags.rs`).

use crate::player::{DevelopmentEvent as Ev, Level, PlayingTime};
use crate::same::Same;
use crate::world::grade::board::{log_pick, number_at, slid};
use crate::world::red_flags::{self as flags, cost, matters};
use crate::world::{Person, World};

use super::legacy;

/// A man with a high school season at 17 and four in college, 18 to 21.
fn man() -> (World, usize) {
    let mut w = legacy::seat("college");
    w.add_class_aged(17);
    let i = w.people.len() - 1;
    let p = &mut w.people[i];
    p.notes.clear();
    p.player.history.clear();
    for age in 17..=21 {
        let level = if age == 17 { Level::HS } else { Level::FBS };
        let mut h = super::class_label::row(level, PlayingTime::Starter);
        h.age = age;
        p.player.history.push(h);
    }
    (w, i)
}

/// His story's lines, on top of nothing.
fn told(p: &mut Person, lines: &[&str]) -> f64 {
    p.notes = lines.iter().map(|x| x.to_string()).collect();
    cost(p)
}

fn mark(p: &mut Person, age: u32, e: Ev) {
    p.player.history.iter_mut().find(|h| h.age == age).unwrap().events.add(e);
}

#[test]
fn a_matter_costs_by_how_it_ended_and_what_it_was() {
    let (mut w, i) = man();
    let p = &mut w.people[i];
    assert_eq!(told(p, &[]), 0.0);
    let arrest = told(p, &["Off-field trouble at 21: a DUI."]);
    let game = told(p, &["Off-field trouble at 21: a DUI.", "Suspended 1 game by his team at 21 for a DUI."]);
    let half = told(p, &["Off-field trouble at 21: a DUI.", "Suspended 5 games by his team at 21 for a DUI."]);
    let year = told(
        p,
        &[
            "Off-field trouble at 21: a failed drug test.",
            "Ruled ineligible for 12 games by the NCAA at 21 for a failed drug test.",
        ],
    );
    let off = told(p, &["Off-field trouble at 21: a DUI.", "Dismissed from the team at 21 for a DUI."]);
    assert!(
        0.0 < arrest && arrest < game && game < half && half < year && year < off,
        "{arrest} {game} {half} {year} {off}"
    );
    // Four games over who paid for a flight cost less than one over a DUI.
    let paid = told(
        p,
        &[
            "Off-field trouble at 21: an NCAA benefits case.",
            "Ruled ineligible for 4 games by the NCAA at 21 for an NCAA benefits case.",
        ],
    );
    assert!(paid < game, "{paid} {game}");
    let fight = told(
        p,
        &[
            "Off-field trouble at 21: an arrest after a fight.",
            "Suspended 1 game by his team at 21 for an arrest after a fight.",
        ],
    );
    assert!(fight > game);
}

#[test]
fn one_matter_counts_once_and_a_second_adds_less() {
    let (mut w, i) = man();
    let p = &mut w.people[i];
    let one = ["Off-field trouble at 21: a DUI.", "Suspended 2 games by his team at 21 for a DUI."];
    let once = told(p, &one);
    // The mark on his season is the same matter.
    mark(p, 21, Ev::Suspended);
    assert_eq!(told(p, &one), once);
    assert_eq!(matters(p).len(), 1);
    let twice = told(
        p,
        &[
            "Off-field trouble at 21: a DUI.",
            "Suspended 2 games by his team at 21 for a DUI.",
            "Off-field trouble at 21: a team rules violation.",
        ],
    );
    assert!(twice > once && twice < 1.5 * once, "{once} {twice}");
}

#[test]
fn old_trouble_costs_less_and_high_school_is_forgotten() {
    let (mut w, i) = man();
    let p = &mut w.people[i];
    let now = told(p, &["Suspended 2 games by his team at 21 for a DUI."]);
    let then = told(p, &["Suspended 2 games by his team at 18 for a DUI."]);
    assert!(0.4 * now < then && then < 0.8 * now, "{now} {then}");
    assert_eq!(told(p, &["Off-field trouble at 17: a fight at school."]), 0.0);
    // Bad grades are no trouble.
    assert_eq!(told(p, &["Academically ineligible for the fall at 20 after the spring term: 9 of 18 hours."]), 0.0);
}

/// A ruling of yours on an arrest, or a file from before his story named the
/// games: the season is marked and nothing says for how long.
#[test]
fn a_marked_season_without_a_story_counts() {
    let (mut w, i) = man();
    let p = &mut w.people[i];
    mark(p, 21, Ev::Suspended);
    let marked = told(p, &[]);
    assert_eq!(marked, told(p, &["Suspended 1 game by his team at 21 for a DUI."]));
    let known = told(p, &["Off-field trouble at 21: a DUI."]);
    assert_eq!(known, marked, "the arrest he sat for");
    mark(p, 20, Ev::Dismissed);
    assert!(flags::sent_off(p) && told(p, &[]) > marked);
}

/// Real clubs took a suspended man about 25 picks later on average (Weir and
/// Wu), not the 64 the game took off a man worth pick 28.
#[test]
fn a_short_suspension_moves_a_man_about_as_far_as_in_real_drafts() {
    let (mut w, i) = man();
    let cost = told(&mut w.people[i], &["Suspended 1 game by his team at 21 for a DUI."]);
    let to = |pick: f64| log_pick(slid(number_at(pick.same_ln()), cost)).same_exp();
    assert!((3.0..15.0).contains(&(to(28.0) - 28.0)), "pick 28 goes {:.0}", to(28.0));
    assert!((15.0..45.0).contains(&(to(100.0) - 100.0)), "pick 100 goes {:.0}", to(100.0));
    let clean = number_at(3.0);
    assert_eq!(slid(clean, 0.0), clean);
}
