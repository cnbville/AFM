//! Your draft board after a move of yours: only the man you moved holds the
//! place you gave him, and every report filed since still moves the rest
//! (`world/scouting/board.rs`, `place`). A save that kept the board frozen
//! reads the same and moves again, and your staff's pick takes the man you
//! put on top.

use std::collections::HashMap;

use super::assignments::{empty, you};
use crate::world::recruiting;
use crate::world::scouting::{board, live, own};
use crate::world::seat::Job;
use crate::world::{DraftRead, Stage, World};

/// Your NFL club with a declared class of 300, on the draft's first day.
pub(super) fn club() -> World {
    let mut w = empty();
    let t = (0..w.clubs.len())
        .filter(|&t| crate::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    w.start_career(&you(), Job::Nfl(t), 7);
    w.today = w.dates.draft[0].date;
    let year = w.year;
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::Pro).take(300).enumerate() {
        p.stage = Stage::Declared;
        p.pro = None;
        p.class_of = year - 4;
        let grade = p.player.overall() + k as f64 * 0.001;
        p.cal.draft_read = Some(DraftRead { grade, score: grade, round: 3, ..Default::default() });
    }
    w
}

pub(super) fn order(w: &World) -> Vec<u32> {
    board::ordered(w, &board::seat_grades(w))
}

/// A new read of a man, `by` points better or worse.
fn report(w: &mut World, id: u32, by: f64) {
    let p = w.people.iter_mut().find(|p| p.player.id == id).unwrap();
    p.cal.draft_read.as_mut().unwrap().grade += by;
}

#[test]
fn one_move_moves_one_man_and_new_reports_move_the_rest() {
    let mut w = club();
    let before = order(&w);
    assert!(before.len() > 200, "{} on the board", before.len());
    let him = before[29];
    board::place(&mut w, him, Some(9)).unwrap();
    let mut want = before.clone();
    want.remove(29);
    want.insert(9, him);
    assert_eq!(order(&w), want, "he alone moves");
    assert_eq!(w.scouting.board.moved.len(), 1);
    // Reports after it: a man near the top falls, one far down climbs.
    let (falls, climbs) = (before[3], before[60]);
    report(&mut w, falls, -15.0);
    report(&mut w, climbs, 15.0);
    let now = order(&w);
    let at = |v: &[u32], id: u32| v.iter().position(|&x| x == id).unwrap();
    assert!(at(&now, falls) > 12, "still {}", at(&now, falls));
    assert!(at(&now, climbs) < 30, "still {}", at(&now, climbs));
    assert_eq!(now[9], him, "he holds the place you gave him");
    // His own new report doesn't undo your word.
    report(&mut w, him, -10.0);
    assert_eq!(order(&w)[9], him);
    // Given back, the board is your staff's again.
    board::place(&mut w, him, None).unwrap();
    assert_eq!(order(&w), board::staff_order(&board::seat_grades(&w)));
}

#[test]
fn a_man_goes_exactly_where_you_put_him() {
    let mut w = club();
    let n = order(&w).len();
    for (from, to) in [(5, 4), (4, 5), (40, 0), (12, 0), (0, 3), (7, n - 1), (2, n + 50), (n - 1, 100)] {
        let mut want = order(&w);
        let id = want.remove(from);
        want.insert(to.min(n - 1), id);
        board::place(&mut w, id, Some(to)).unwrap();
        assert_eq!(order(&w), want, "from {from} to {to}");
    }
    assert!(board::place(&mut w, u32::MAX, Some(0)).is_err());
    // Next year's board starts without this year's moves.
    w.scouting.board.year -= 1;
    assert_eq!(order(&w), board::staff_order(&board::seat_grades(&w)));
}

#[test]
fn a_frozen_board_loads_as_it_stood_and_moves_again() {
    let mut w = club();
    let mut frozen = order(&w);
    for (from, to) in [(30, 2), (31, 3), (10, 80), (120, 0)] {
        let id = frozen.remove(from);
        frozen.insert(to, id);
    }
    let old = serde_json::json!({ "year": w.year, "order": &frozen });
    w.scouting.board = serde_json::from_value(old).unwrap();
    board::thaw(&mut w);
    assert_eq!(order(&w), frozen, "the same board");
    assert_eq!(w.scouting.board.moved.len(), 4, "only the men out of line are yours");
    assert!(!serde_json::to_string(&w.scouting.board).unwrap().contains("order"));
}

#[test]
fn settling_a_split_moves_only_him() {
    let mut w = club();
    let before = order(&w);
    let meet = |id: u32| {
        let side = |g: u8| (0, String::new(), g, g);
        own::Meeting {
            date: crate::calendar::Date::ymd(2037, 2, 1),
            kind: String::new(),
            items: vec![own::Item {
                id,
                name: "A man".into(),
                pos: crate::positions::Position::WR,
                by: 0,
                by_name: String::new(),
                conviction: 0,
                high: side(80),
                low: side(72),
                settled: 0,
            }],
        }
    };
    w.scouting.own.meetings = vec![meet(before[20]), meet(before[50])];
    own::settle(&mut w, 0, before[20], 3).unwrap();
    assert_eq!(order(&w), before, "between the two is where your staff has him");
    assert!(w.scouting.board.moved.is_empty());
    own::settle(&mut w, 1, before[50], 1).unwrap();
    assert_eq!(order(&w)[38], before[50], "up by the gap");
    assert_eq!(w.scouting.board.moved.len(), 1);
}

#[test]
fn your_staff_takes_the_man_you_put_on_top() {
    let mut w = club();
    let mut run = recruiting::draft_begin(&mut w);
    // This tiny league's draft has few picks: the first is yours.
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    run.board.retain(|s| s.0 != t);
    run.board.insert(0, (t, 1));
    assert!(live::start(&mut w, &mut run), "your war room opens");
    let choice = |w: &World| live::staff_choice(w, w.scouting.live.as_ref().unwrap()).unwrap();
    let staff = choice(&w);
    let l = w.scouting.live.as_ref().unwrap();
    let mine: HashMap<u32, f64> = live::grades(&w, l);
    // Someone your staff would draft, well down the board.
    let him = board::staff_order(&mine)
        .into_iter()
        .skip(15)
        .find(|&id| {
            let i = w.people.iter().position(|p| p.player.id == id).unwrap();
            id != staff && recruiting::draft_value(&w, &l.run, l.team, i, l.run.next).is_some()
        })
        .unwrap();
    board::place(&mut w, him, Some(0)).unwrap();
    assert_eq!(choice(&w), him, "your word");
    // A man moved down isn't a man you asked for.
    board::place(&mut w, him, None).unwrap();
    board::place(&mut w, him, Some(40)).unwrap();
    assert_ne!(choice(&w), him);
    // As the picks go by, the men left keep the order they had.
    let had = order(&w);
    live::auto_pick(&mut w).unwrap();
    let now = order(&w);
    assert!(now.len() < had.len(), "someone was taken");
    let left: Vec<u32> = had.into_iter().filter(|id| now.contains(id)).collect();
    assert_eq!(now, left);
}
