//! How long veterans keep their jobs (`docs/trials/old-veterans.md`): who has
//! a starting job goes on alike at every position, whatever its ratings run
//! at, and most positions learn the pro game in a man's first seasons.

use super::linemen_years::years;
use crate::development::pro_lesson;
use crate::league::depth_slots;
use crate::player::{Level, ProspectOptions, generate_prospect};
use crate::positions::Position;
use crate::rng::Rng;
use crate::same::Same;
use crate::world::pro::{goes_on, places_of, walks_away};

/// A league of 32 teams whose men at a position run from `best` down by a
/// tenth of a point.
fn league(pos: Position, best: f64) -> Vec<(Position, Option<f64>)> {
    (0..32 * depth_slots(pos).starters * 2).map(|n| (pos, Some(best - 0.1 * n as f64))).collect()
}

#[test]
fn a_starter_goes_on_alike_at_every_position() {
    // Edge rushers rate six points under tackles and sit in one league with
    // them: the middle starter at each still stands and goes on the same.
    let (edge, tackle) = (league(Position::EDGE, 86.0), league(Position::OT, 92.0));
    let men: Vec<_> = edge.iter().chain(&tackle).copied().collect();
    let at = places_of(&men, 32);
    let middle = |list: &[(Position, Option<f64>)], from: usize| at[from + list.len() / 4];
    let (e, t) = (middle(&edge, 0), middle(&tackle, edge.len()));
    assert!((e - t).abs() < 0.02 && (0.45..0.55).contains(&e), "{e:.3} and {t:.3}");
    let (edge_goes, tackle_goes) = (walks_away(Position::EDGE, e), walks_away(Position::OT, t));
    assert_eq!(edge_goes.0, tackle_goes.0, "the same usual age");
    assert!((edge_goes.1 - tackle_goes.1).abs() < 0.01, "and the same chance of it");
}

#[test]
fn a_man_without_a_job_goes_at_his_positions_age() {
    for pos in [Position::EDGE, Position::S, Position::RB, Position::OT] {
        let own = crate::career::retire_age(pos);
        assert_eq!(walks_away(pos, 2.0), (own, 1.0), "{pos:?}");
        // The better he stands the longer he goes on, without a step.
        let by: Vec<(f64, f64)> = (0..=40).map(|n| walks_away(pos, n as f64 * 0.05)).collect();
        for two in by.windows(2) {
            assert!(two[0].0 >= two[1].0 && two[0].1 <= two[1].1, "{pos:?}: {two:?}");
            assert!(two[1].1 - two[0].1 < 0.05, "{pos:?}: {two:?}");
        }
    }
    // Nobody on a club: he stands behind everyone who is.
    let men = [(Position::S, Some(80.0)), (Position::S, None), (Position::S, Some(60.0))];
    let at = places_of(&men, 1);
    assert!(at[1] > at[2] && at[2] > at[0], "{at:?}");
}

#[test]
fn an_open_career_goes_by_the_job_and_not_the_rating() {
    // A middling starter who rates 74, and a backup who does.
    for pos in [Position::EDGE, Position::OT, Position::QB] {
        let (starts, sits) = (goes_on(pos, 74.0, 0.5, true), goes_on(pos, 74.0, 2.0, true));
        assert_eq!(starts, walks_away(pos, 0.5));
        assert!(starts.1 < 0.6 && starts.1 < sits.1 && starts.0 >= sits.0, "{pos:?}: {starts:?}, {sits:?}");
        // A standard career is the same but for its quarterbacks.
        assert_eq!(goes_on(pos, 74.0, 0.5, false) == starts, pos != Position::QB, "{pos:?}");
    }
}

#[test]
fn most_positions_learn_the_pro_game_in_their_first_seasons() {
    for position in [Position::RB, Position::WR, Position::TE, Position::LB, Position::CB, Position::S] {
        let by = years(position);
        for (y, v) in by.iter().enumerate() {
            println!("{position:?} {}: {v:.2}", 22 + y);
        }
        let gain = |a: usize, b: usize| by[b - 22] - by[a - 22];
        assert!(gain(22, 24) > 2.0 * gain(24, 26), "{position:?}: the first two seasons teach most");
        let best = 22 + (0..by.len()).max_by(|&a, &b| by[a].same_cmp(&by[b])).unwrap();
        assert!((24..=28).contains(&best), "{position:?}: best at {best}");
        // A back's best year comes first, and his body goes hardest.
        if position == Position::RB {
            assert!(best <= 26, "a back is at his best at {best}");
            continue;
        }
        assert!(gain(best, 30) > -4.0, "{position:?}: still in the league at 30: {:.2}", gain(best, 30));
    }
}

#[test]
fn an_open_career_learns_by_its_own_rules() {
    let mut rng = Rng::new("open-lesson");
    for position in Position::ALL {
        let who = ProspectOptions { id: Some(1), position: Some(position), ..Default::default() };
        let mut p = generate_prospect(&mut rng, who);
        let first = pro_lesson(&p, position, Level::NFL, false);
        let early = !matches!(position, Position::EDGE | Position::DT | Position::K | Position::P | Position::LS);
        assert_eq!(first > 1.0, early, "{position:?}: {first}");
        assert_eq!(pro_lesson(&p, position, Level::FBS, false), 1.0);
        p.learning = Some(Default::default());
        assert_eq!(pro_lesson(&p, position, Level::NFL, false), 1.0, "{position:?} in an open career");
    }
}
