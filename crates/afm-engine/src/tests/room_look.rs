//! A staff's fresh look at a man's position weighs the room as the
//! placement of his class did (thread "Draft each position at its real
//! share", 2026-12-22): a guard who rates a shade better at tackle stays
//! inside when the tackles' room is full, and moves out when it is empty.

use crate::athlete::{COLLEGE_CLASS, Eye, NO_ROOM, better_position, better_position_in, open_places, pool_open};
use crate::player::{ProspectOptions, generate_prospect};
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
    // A pool read as one class: the same shares at any size.
    let pool = Position::ALL.map(|q| q.profile().share / total * 5_000.0);
    assert!(pool_open(&pool, None, COLLEGE_CLASS).iter().all(|o| o.abs() < 1e-9));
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
