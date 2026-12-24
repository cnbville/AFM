//! The morning report (hands-on lane J10): every place a duty acts for you
//! while your staff holds it writes one act with the staff's reason and a
//! door; a duty you hold writes none; the list survives a save and load and
//! is trimmed after a season.

use super::legacy::seat;
use super::portal_tape::{enter, kickers, open, world};
use crate::world::front_office::report::{self, Door};
use crate::world::front_office::{Duty, FrontOffice, Owner};
use crate::world::{World, recruiting};

fn door() -> Door {
    Door::to("portal_desk", "Take the portal back")
}

#[test]
fn only_a_duty_your_staff_holds_writes_an_act() {
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    report::program(&mut w, mine, Duty::Visits, None, "Brought a man in".into(), "his read".into(), door());
    assert!(w.front_office.report.acts.is_empty(), "visits are yours by default: nothing is written");
    w.front_office.set_owner(Duty::Visits, Owner::Staff);
    report::program(&mut w, mine, Duty::Visits, None, "Brought a man in".into(), "his read".into(), door());
    report::program(&mut w, mine, Duty::Visits, None, "Brought a man in".into(), "his read".into(), door());
    assert_eq!(w.front_office.report.acts.len(), 1, "the same thing is told once a day");
    let a = &w.front_office.report.acts[0];
    assert_eq!((a.date, a.duty, a.what.as_str()), (w.today, Duty::Visits, "Brought a man in"));
    // Another school's act is nobody's of yours.
    let other = (0..w.programs.len()).find(|&p| p != mine).unwrap();
    report::program(&mut w, other, Duty::Visits, None, "Elsewhere".into(), "x".into(), door());
    assert_eq!(w.front_office.report.acts.len(), 1);
}

#[test]
fn the_list_survives_a_save_and_is_trimmed_after_a_season() {
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.front_office.set_owner(Duty::Visits, Owner::Staff);
    report::program(&mut w, mine, Duty::Visits, None, "Old".into(), "r".into(), door());
    let kept = serde_json::to_string(&w.front_office).unwrap();
    let back: FrontOffice = serde_json::from_str(&kept).unwrap();
    assert_eq!(back.report.acts.len(), 1);
    assert_eq!(back.report.acts[0].door, door());
    // A save from before the report loads with an empty one.
    let mut old = serde_json::to_value(&w.front_office).unwrap();
    old.as_object_mut().unwrap().remove("report");
    let old: FrontOffice = serde_json::from_value(old).unwrap();
    assert!(old.report.acts.is_empty());
    // A season on, the act is dropped and a fresh one stays.
    let then = w.today.add(report::KEEP_DAYS + 1);
    w.today = then;
    report::program(&mut w, mine, Duty::Visits, None, "New".into(), "r".into(), door());
    report::trim(&mut w, then);
    let left: Vec<&str> = w.front_office.report.acts.iter().map(|a| a.what.as_str()).collect();
    assert_eq!(left, ["New"]);
}

/// With the portal at your staff, a man it lands is one act with its read
/// of him and a door; with the portal yours, the same landing writes none.
#[test]
fn a_transfer_your_staff_lands_is_one_act_with_its_read() {
    let landed = |owner: Owner| -> (World, usize, Vec<usize>) {
        let (mut w, mine, free, others) = world(6);
        w.front_office.set_owner(Duty::Portal, owner);
        // Your program is the best place to go: the others are not what he is after.
        w.programs[mine].prestige = 100.0;
        let ks = kickers(&mut w, &free, &others, 12);
        // Every school has a kicking job for them, and the power schools
        // are bigger; what brings them to you is a coach they know.
        let known: Vec<_> = ks.iter().map(|&k| (w.people[k].player.id, mine, 1.0)).collect();
        w.coach_follows.extend(known);
        open(&mut w);
        let today = w.today;
        for &k in &ks {
            enter(&mut w, k);
        }
        crate::world::scouting::portal_tape::day(&mut w, mine, today);
        for &k in &ks {
            if let Some(e) = w.people[k].cal.portal.as_mut() {
                e.decide_by = today;
            }
        }
        recruiting::portal_day(&mut w, true);
        let at_mine: Vec<usize> = ks.iter().copied().filter(|&k| w.people[k].college == Some(mine)).collect();
        (w, mine, at_mine)
    };
    let (w, _, at_mine) = landed(Owner::Staff);
    assert!(!at_mine.is_empty(), "your staff landed at least one of twelve kickers");
    let acts: Vec<_> = w.front_office.report.acts.iter().filter(|a| a.duty == Duty::Portal).collect();
    assert_eq!(acts.len(), at_mine.len(), "one act for each man it landed");
    for a in &acts {
        assert!(a.what.starts_with("Landed "), "{}", a.what);
        assert!(a.why.contains("your staff reads him") || a.why.contains("nobody of yours"), "{}", a.why);
        assert_eq!(a.door.screen, "portal_desk");
        assert!(a.who.is_some());
    }
    let (w, _, at_mine) = landed(Owner::You);
    assert!(at_mine.is_empty() || w.front_office.report.acts.is_empty(), "a portal you run writes no act");
}
