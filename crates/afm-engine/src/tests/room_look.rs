//! A staff's fresh look at a man's position weighs the room as the
//! placement of his class did (thread "Draft each position at its real
//! share", 2026-12-22): a guard who rates a shade better at tackle stays
//! inside when the tackles' room is full, and moves out when it is empty.

use crate::athlete::{
    COLLEGE_CLASS, Eye, NO_ROOM, better_position, better_position_in, college_open, college_roster, open_places,
    pool_open, settle_room,
};
use crate::player::{Player, ProspectOptions, generate_prospect};
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::Rng;

/// A room at its roster shares has no place open or over.
#[test]
fn a_room_at_its_shares_is_level() {
    let total: f64 = Position::ALL.iter().map(|p| p.profile().share).sum();
    let filled = Position::ALL.map(|q| q.profile().share / total * 72.0);
    for (k, &o) in open_places(&filled, 18.0, 4.0).iter().enumerate() {
        assert!(o.abs() < 1e-9, "{}: {o}", Position::ALL[k]);
    }
    // A college roster is level at the real college shares, and so is a pool
    // of college men read as one class, at any size.
    let total: f64 = Position::ALL.iter().map(|&p| college_roster(p)).sum();
    let filled = Position::ALL.map(|q| college_roster(q) / total * 100.0);
    let squad = Position::ALL.map(college_roster);
    assert!(college_open(&filled, 25.0, 4.0, &squad).iter().all(|o| o.abs() < 1e-9));
    let pool = Position::ALL.map(|q| college_roster(q) / total * 5_000.0);
    assert!(pool_open(&pool, None, COLLEGE_CLASS).iter().all(|o| o.abs() < 1e-9));
}

/// A staff settles its room one move at a time: a roster short of backs and
/// long on receivers stops moving them once the backs' room has its places.
/// When every man read the room before anyone moved, each receiver who fit
/// the one open place took it (FBS backs went from 943 to 1,335 in the test
/// world, "Bring running back numbers back to real", 2026-12-23).
#[test]
fn a_staff_fills_an_open_place_once() {
    let eye = Eye::coach(10.0).staff(1);
    let margin = 0.015;
    let mut rng = Rng::new("settle-room");
    // Receivers and backs as a real roster holds them, but three backs who
    // should be there play receiver, and every receiver fits back about as
    // well as receiver.
    let level = NO_ROOM;
    let mut receivers: Vec<Player> = Vec::new();
    let short = |q: Position| match q {
        Position::RB => 5,
        Position::WR => 19,
        q => college_roster(q).round() as u32,
    };
    let counts = Position::ALL.map(short);
    let open = |filled: &[f64; POSITION_COUNT]| {
        let class = filled.iter().sum::<f64>() / 4.0;
        college_open(filled, class, 4.0, &Position::ALL.map(college_roster))
    };
    let mut before = counts.map(f64::from);
    before[Position::WR.index()] -= 1.0;
    let first = open(&before);
    for i in 0..400_000u32 {
        let p = generate_prospect(&mut rng, ProspectOptions { id: Some(i), ..Default::default() });
        if p.position == Position::WR
            && better_position_in(&p, eye, margin, &level).is_none()
            && better_position_in(&p, eye, margin, &first) == Some(Position::RB)
        {
            receivers.push(p);
            if receivers.len() == 19 {
                break;
            }
        }
    }
    assert_eq!(receivers.len(), 19, "receivers who would take an open place at back");
    let men: Vec<&Player> = receivers.iter().collect();
    let moves = settle_room(&men, &counts, eye, (margin, 3.0 * margin), open, |_| 2, None);
    let backs = moves.iter().filter(|m| m.1 == Position::RB).count();
    // All 19 want the place as the room stands; the room has about four.
    assert!((2..=5).contains(&backs), "{backs} of 19 receivers moved to back");
    // And a room never goes under what it keeps.
    let held = settle_room(&men, &counts, eye, (margin, 3.0 * margin), open, |_| 19, None);
    assert!(held.is_empty(), "{held:?}");
    // A man who was moved from back takes `back`, not `margin`, to go there
    // again.
    let mut came: Vec<Player> = receivers.clone();
    for p in &mut came {
        p.position_history.push((14, Position::RB));
    }
    let men: Vec<&Player> = came.iter().collect();
    let again = settle_room(&men, &counts, eye, (margin, 1.0), open, |_| 2, None);
    assert!(!again.iter().any(|m| m.1 == Position::RB), "{again:?}");
}

#[test]
fn the_room_holds_a_man_his_fit_alone_would_move() {
    let eye = Eye::coach(10.0).staff(1);
    let mut rng = Rng::new("room-look");
    let (mut held, mut freed, mut seen) = (0, 0, 0);
    for i in 0..40_000u32 {
        let p = generate_prospect(&mut rng, ProspectOptions { id: Some(i), ..Default::default() });
        // A guard his fit alone sends to tackle.
        if p.position != Position::IOL || better_position(&p, eye, 0.03) != Some(Position::OT) {
            continue;
        }
        seen += 1;
        // A class with four tackles and one guard besides him.
        let mut full = [0.0; POSITION_COUNT];
        full[Position::OT.index()] = 4.0;
        full[Position::IOL.index()] = 1.0;
        held += (better_position_in(&p, eye, 0.03, &open_places(&full, 18.0, 1.0)) != Some(Position::OT)) as u32;
        // No tackle yet and three guards besides him.
        let mut empty = [0.0; POSITION_COUNT];
        empty[Position::IOL.index()] = 3.0;
        freed += (better_position_in(&p, eye, 0.03, &open_places(&empty, 18.0, 1.0)) == Some(Position::OT)) as u32;
        // No room at all is the look on fit alone.
        assert_eq!(better_position_in(&p, eye, 0.03, &NO_ROOM), better_position(&p, eye, 0.03));
    }
    assert!(seen >= 30, "{seen} guards a look on fit alone moves to tackle");
    assert!(held as f64 > 0.8 * seen as f64, "a full tackles' room held {held} of {seen}");
    assert_eq!(freed, seen, "an empty tackles' room freed {freed} of {seen}");
}
