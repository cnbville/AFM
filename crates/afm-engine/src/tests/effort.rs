//! Effort when the ball isn't his (personality step 3, Cain 2026-12-26):
//! a receiver's, a tight end's or a back's Motor on his blocks, on routes
//! that aren't for him, in the scramble drill and behind a teammate with the
//! ball, read about the usual man so a level's averages stay; and the film
//! says so.

use crate::attributes::Attr;
use crate::game::roster_fit::{typical_cover, typical_target, typical_worker};
use crate::game::scrimmage::looks_off;
use crate::game::sim::{EFFORT_END, EFFORT_SPREAD, effort_of};
use crate::player::Level;
use crate::positions::Position;
use crate::world::Stage;
use crate::world::scouting::film::words;

/// The usual man's effort is worth nothing, as much more counts as much less,
/// and past two spreads nobody works much harder.
#[test]
fn the_usual_man_is_the_middle() {
    for usual in [30.0, 50.0, 70.0] {
        assert_eq!(effort_of(usual, usual), 0.0);
        for gap in [3.0, 9.0, 18.0, 40.0] {
            let (up, down) = (effort_of(usual + gap, usual), effort_of(usual - gap, usual));
            assert!((up + down).abs() < 1e-12 && up > 0.0 && up < EFFORT_END);
        }
        // No step anywhere: a point of Motor is never worth more than a
        // point's share of a spread.
        for m in 1..100 {
            let step = effort_of(m as f64 + 1.0, usual) - effort_of(m as f64, usual);
            assert!(step > 0.0 && step <= 1.0 / EFFORT_SPREAD + 1e-12);
        }
    }
}

/// The usual man on the field counts the men who come in: a team's second
/// tight end and its second back play too.
#[test]
fn the_usual_man_counts_the_backups() {
    for level in [Level::NFL, Level::FBS, Level::HS] {
        assert_eq!(
            typical_worker(level, None, "WR", Attr::Motor),
            typical_target(level, None, Position::WR, Attr::Motor)
        );
        for label in ["TE", "RB", "FB"] {
            let v = typical_worker(level, None, label, Attr::Motor);
            assert!((15.0..90.0).contains(&v), "{level:?} {label} {v:.1}");
        }
        for pos in [Position::CB, Position::S, Position::LB, Position::EDGE] {
            let v = typical_cover(level, None, pos, Attr::PlayRecognition);
            assert!((15.0..95.0).contains(&v), "{level:?} {pos:?} {v:.1}");
        }
    }
}

/// A defender looks off a man who jogs, hardly ever off one at full speed,
/// and a defender who reads the game sees it sooner.
#[test]
fn he_looks_off_a_man_who_jogs() {
    let by = |h: f64| looks_off(h, 0.0);
    println!("two under {:.2}, one under {:.2}, usual {:.2}, one over {:.3}", by(-2.0), by(-1.0), by(0.0), by(1.0));
    assert!((by(0.0) - 0.05).abs() < 1e-9);
    assert!(by(-2.0) > 0.45 && by(-2.0) < 0.65 && by(1.0) < 0.02);
    assert!(looks_off(-1.0, 20.0) > looks_off(-1.0, 0.0) && looks_off(-1.0, 0.0) > looks_off(-1.0, -20.0));
}

/// The film asks how hard a receiver, a tight end and a back play without the
/// ball, in words about that job; and a college man's effort is read about a
/// college starter's effort, not about his skills.
#[test]
fn the_film_asks_and_answers() {
    for pos in [Position::WR, Position::TE, Position::RB] {
        assert!(words::asks(pos).iter().any(|a| a.attrs == [Attr::Motor]), "{pos:?}");
        for b in 0..5 {
            assert_ne!(words::cue(pos, Attr::Motor, b), words::cue(Position::EDGE, Attr::Motor, b));
        }
    }
    for stage in [Stage::College, Stage::Declared] {
        assert_eq!(words::mark(stage, Attr::Motor), words::level_mark(stage) - words::COLLEGE_TRAITS);
        assert_eq!(words::mark(stage, Attr::RouteRunning), words::level_mark(stage));
        // The usual college starter's effort is ordinary, not a liability.
        assert_eq!(words::band(50.0, words::mark(stage, Attr::Motor)), 2);
    }
    assert_eq!(words::mark(Stage::Pro, Attr::Motor), words::level_mark(Stage::Pro));
}
