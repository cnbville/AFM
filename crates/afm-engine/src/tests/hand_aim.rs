//! What you want from a handed stay-or-go talk (sanity check J12, Cain
//! 2026-12-02): keeping him asks him to stay, letting him go leaves his
//! lean alone and says so, finding out brings back his reason and your
//! staff's read; a hand-off without the sheet carries your standing order.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::world::clock::PortalWindow;
use crate::world::folk::aim::Aim;
use crate::world::folk::{handoff, scene};
use crate::world::recruiting;
use crate::world::{Stage, World};

/// Your program with `n` sophomore backups who want out, the window open:
/// each has asked to see you. Returns the world and each man with his
/// talk's id.
fn asked(n: usize) -> (World, Vec<(usize, u32)>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let room: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    let today = w.today;
    for &i in &room {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.cal.lean = 5.0;
        q.cal.lean_events = vec![(today, "a backup at fall camp", 5.0)];
        w.programs[p].roster.push(i);
    }
    let close = w.today.add(15);
    recruiting::portal_open(&mut w, PortalWindow::Winter, close);
    let men = room
        .into_iter()
        .map(|i| {
            let id = w.people[i].player.id as u64;
            (i, w.folk.scenes.iter().find(|s| s.a == id && !s.done).expect("he asked to see you").id)
        })
        .collect();
    (w, men)
}

#[test]
fn each_aim_does_its_own_move_and_says_so() {
    let (mut w, men) = asked(3);
    let before: Vec<(f64, usize)> =
        men.iter().map(|&(i, _)| (w.people[i].cal.lean, w.people[i].cal.lean_events.len())).collect();

    let (i, s) = men[0];
    let k = scene::hand_with(&mut w, s, Some(Aim::Keep)).unwrap();
    assert_eq!(k.aim, Some(Aim::Keep));
    assert_eq!(w.people[i].cal.lean_events.len(), before[0].1 + 1, "keeping him asks him to stay");
    assert!(w.people[i].cal.lean_events.last().unwrap().1.ends_with("asked him to stay"));
    assert!(k.outcome.iter().any(|l| l.ends_with("asked him to stay.")), "{:?}", k.outcome);

    let (i, s) = men[1];
    let g = scene::hand_with(&mut w, s, Some(Aim::LetGo)).unwrap();
    assert_eq!(w.people[i].cal.lean, before[1].0, "letting him go leaves his lean alone");
    assert_eq!(w.people[i].cal.lean_events.len(), before[1].1);
    assert!(
        g.outcome
            .iter()
            .any(|l| l.contains("won't stand in his way") && l.contains("Nothing was said to move his lean"))
    );

    let (i, s) = men[2];
    let f = scene::hand_with(&mut w, s, Some(Aim::FindOut)).unwrap();
    assert_eq!(w.people[i].cal.lean, before[2].0, "finding out leaves his lean alone");
    assert_eq!(w.people[i].cal.lean_events.len(), before[2].1);
    assert!(f.outcome.iter().any(|l| l == "The reason he gave: he wants more snaps."), "{:?}", f.outcome);
    assert!(f.outcome.iter().any(|l| l.starts_with("Your staff's read now: ")), "{:?}", f.outcome);
    assert!(f.outcome.iter().any(|l| l.starts_with("What would keep him: ")), "{:?}", f.outcome);
    // No hidden number in what comes back.
    assert!(f.outcome.iter().all(|l| !l.chars().any(|c| c.is_ascii_digit())), "{:?}", f.outcome);
}

#[test]
fn a_hand_off_without_the_sheet_carries_your_standing_order() {
    let (mut w, men) = asked(1);
    let (i, s) = men[0];
    let lean = w.people[i].cal.lean;
    w.folk.hand_aim = Aim::FindOut;
    let line = handoff::if_not(&w, w.folk.scenes.iter().find(|x| x.id == s).unwrap());
    assert!(line.ends_with("and asks what he's after and brings it back (your standing order)."), "{line}");
    let h = handoff::preview(&w, s).unwrap();
    assert_eq!(h.aims.iter().map(|a| a.key).collect::<Vec<_>>(), ["keep", "let_go", "find_out"]);
    assert_eq!(h.aim, Some("find_out"), "the sheet starts on your standing order");
    assert!(h.aims[1].line.contains("left alone"));
    let done = scene::hand(&mut w, s).unwrap();
    assert_eq!(done.aim, Some(Aim::FindOut));
    assert_eq!(w.people[i].cal.lean, lean);
    assert!(done.outcome.iter().any(|l| l.starts_with("The reason he gave: ")), "{:?}", done.outcome);
}

#[test]
fn a_talk_that_is_not_about_leaving_takes_no_aim() {
    let (mut w, men) = asked(1);
    let i = men[0].0;
    let id = w.people[i].player.id;
    w.portal_intents.retain(|t| !t.is(id));
    let s = w.folk.scenes.iter().find(|s| s.a == id as u64 && !s.done).unwrap().id;
    let h = handoff::preview(&w, s).unwrap();
    assert!(h.aims.is_empty() && h.aim.is_none());
    let done = scene::hand_with(&mut w, s, Some(Aim::LetGo)).unwrap();
    assert_eq!(done.aim, None, "only a stay-or-go talk takes an aim");
}
