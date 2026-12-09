//! "Leave it to..." does the work (hands-on sanity check J13): the morale
//! memo's hand-off moves each named man's mood by his own coach's size, not
//! yours: the handed talk's step for the coach's Relationships, more with a
//! man close to him, less with a man closer to you; and it writes a line for
//! the morning report.

use super::legacy::seat;
use crate::world::folk::bonds::{Bond, Met};
use crate::world::folk::leave_it::{self, CLOSE_LIFT, Leave, WANTED_YOU};
use crate::world::folk::talks::{self, Reason};
use crate::world::front_office::Duty;
use crate::world::{Stage, World};

/// Your program with three of its men on the roster, from three rooms.
fn three() -> (World, Vec<usize>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let mut room: Vec<usize> = Vec::new();
    for i in 0..w.people.len() {
        let q = &w.people[i];
        let g = crate::world::coach::Group::of(q.player.position);
        if q.stage == Stage::HighSchool
            && g != crate::world::coach::Group::Specialists
            && !room.iter().any(|&k| crate::world::coach::Group::of(w.people[k].player.position) == g)
        {
            room.push(i);
        }
        if room.len() == 3 {
            break;
        }
    }
    let year = w.year;
    for &i in &room {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.mood = 0.0;
        w.programs[p].roster.push(i);
    }
    (w, room)
}

fn bond(w: &mut World, id: u32, coach: usize, close: f32) {
    let b = Bond {
        coach: coach as u32,
        close,
        best: close,
        trust: 0.6,
        fit: 1.0,
        met: Met::Inherited,
        flags: 0,
        extra: 0,
        weeks: 40,
    };
    w.folk.bonds.by.entry(id).or_default().push(b);
}

#[test]
fn the_morale_hand_off_lands_by_his_coach_and_is_reported() {
    let (mut w, men) = three();
    let me = w.career.as_ref().unwrap().coach;
    let ids: Vec<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
    let coaches: Vec<usize> =
        men.iter().map(|&i| leave_it::room_coach(&w, i).expect("a coach over his room")).collect();
    assert!(coaches.iter().all(|&c| c != me), "never you");
    // Each coach's Relationships pinned, so his size can never land on your
    // call's 0.06 by chance: a drawn 18 over the first man's room, close to
    // him, gives exactly that (0.036 + 0.024), and the check below could not
    // tell the two apart. Any mix of these three stays clear of it.
    for (&c, rel) in coaches.iter().zip([13.0, 16.0, 11.0]) {
        w.coaches[c].ability.relationships = rel;
    }
    // The first is close to his coach, the second closer to you, the third
    // close to nobody.
    bond(&mut w, ids[0], coaches[0], 0.6);
    bond(&mut w, ids[1], me, 0.6);
    let steps: Vec<f32> = coaches.iter().map(|&c| talks::hand_step(w.coaches[c].ability().relationships)).collect();
    let want = [steps[0] + CLOSE_LIFT * 0.6, steps[1] - WANTED_YOU * 0.6, steps[2]];
    let before: Vec<f32> = men.iter().map(|&i| w.people[i].mood).collect();

    let done = leave_it::carry(&mut w, &ids, Leave::SitDown);
    assert_eq!(done.len(), 3);
    for k in 0..3 {
        assert_eq!(done[k].coach, Some(coaches[k]), "his own coach did it");
        assert!((done[k].mood - want[k]).abs() < 1e-6, "{k}: {} against {}", done[k].mood, want[k]);
        let moved = w.people[men[k]].mood - before[k];
        // A move under half a point of mood is noise and isn't kept.
        let kept = if want[k].abs() < 0.005 { 0.0 } else { want[k] };
        assert!((moved - kept).abs() < 1e-6, "{k}: moved {moved}, his coach's size {kept}");
        // Not your call's size (the letter's "Talk to each of them": 0.06).
        assert!((moved - 0.06).abs() > 1e-3);
    }
    assert!(done[0].mood > steps[0] && done[1].mood < steps[1], "close to him lands more, close to you less");
    // The why on his mood is his coach's word, not a talk with you.
    let notes = &w.folk.moods.iter().find(|x| x.0 == ids[1]).unwrap().1;
    if want[1].abs() >= 0.005 {
        assert!(notes.iter().any(|n| n.1 == Reason::StaffWord as u8), "{notes:?}");
    }

    // One line each in the morning report, with the coach and his reason.
    let acts: Vec<_> = w.front_office.report.on(w.today).collect();
    assert_eq!(acts.len(), 3, "{acts:?}");
    for (k, a) in acts.iter().enumerate() {
        assert_eq!(a.duty, Duty::Players);
        assert_eq!(a.who.as_ref().map(|x| x.0), Some(ids[k]));
        assert!(a.what.starts_with(&w.coaches[coaches[k]].name), "{}", a.what);
        assert!(a.what.contains("sat down with"), "{}", a.what);
        assert!(a.why.starts_with("you left it to him from the morale memo"), "{}", a.why);
        assert_eq!(a.door.screen, "people");
    }
    assert!(acts[0].why.contains("they are close"), "{}", acts[0].why);
    assert!(acts[1].why.contains("wanted to hear it from you"), "{}", acts[1].why);
}
