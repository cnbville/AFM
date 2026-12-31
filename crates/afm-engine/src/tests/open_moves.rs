//! A college staff moving your men to new positions (`world::season`): it
//! tells you, in every career.

use super::legacy::seat;
use crate::positions::Position;
use crate::world::{Stage, World, season};

/// Your program's men and where each plays, after your staff's fresh look.
fn look(open: bool) -> (World, Vec<(usize, Position, Position)>) {
    let mut w = seat("college");
    if open {
        w.start_open_development();
    }
    let p = w.seat.and_then(|s| s.program).unwrap();
    let before: Vec<(usize, Position)> =
        w.programs[p].roster.iter().map(|&i| (i, w.people[i].player.position)).collect();
    let who: Vec<bool> = w.people.iter().map(|p| p.stage == Stage::College).collect();
    season::reconsider_positions(&mut w, &who);
    let moved = before
        .into_iter()
        .filter(|&(i, from)| w.people[i].player.position != from)
        .map(|(i, from)| (i, from, w.people[i].player.position))
        .collect();
    (w, moved)
}

fn told(w: &World) -> Vec<&str> {
    w.calendar
        .events
        .values()
        .flatten()
        .map(|e| e.text.as_str())
        .filter(|t| t.starts_with("Your staff moved players"))
        .collect()
}

#[test]
fn your_staff_tells_you_whom_it_moved() {
    for open in [true, false] {
        let (w, moved) = look(open);
        assert!(!moved.is_empty(), "nobody of yours moved, so the test says nothing (open: {open})");
        let said = told(&w);
        assert_eq!(said.len(), 1, "{said:?}");
        for (i, from, to) in moved {
            let line = format!("{} ({from} to {to})", w.people[i].name);
            assert!(said[0].contains(&line), "{line} is missing from: {}", said[0]);
        }
    }
}
