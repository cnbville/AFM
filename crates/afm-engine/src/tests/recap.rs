//! What happened while you were away (sanity check seed 402, T4): the big
//! moments of a stretch the clock ran past your next stop come in one
//! recap, not one full-screen show each ("1 of 75" after a holiday). Only
//! the desk is used, no world, so the quick check runs it.

use crate::calendar::{Date, Moment};
use crate::world::desk::{Desk, Reveal};

fn at(day: u32, hour: u16) -> Moment {
    Moment::at(Date::ymd(2026, 12, day), hour, 0)
}

fn reveal(kind: &str, name: &str, when: Option<Moment>) -> Reveal {
    Reveal {
        date: when.map_or(Date::ymd(2026, 12, 1), |m| m.date),
        kind: kind.into(),
        name: name.into(),
        at: when,
        ..Default::default()
    }
}

fn names(v: &[Reveal]) -> Vec<&str> {
    v.iter().map(|r| r.name.as_str()).collect()
}

#[test]
fn a_continue_step_plays_every_moment_it_made() {
    let mut d = Desk::default();
    // The first stop ever (a career starting, a save from before): you are
    // there.
    d.reveals.push(reveal("hire", "The job", Some(at(1, 13))));
    d.stand(at(1, 13), at(1, 16), at(1, 8));
    assert_eq!(names(&d.reveals), ["The job"]);
    assert!(d.recap.is_none());
    d.reveals.clear();

    // Continue to the stop it said it would make (4 PM): a commitment with
    // its hour, a record with only its day and one from before the section
    // all play, because you stood at every stop on the way.
    d.reveals.push(reveal("commit", "Early", Some(at(1, 12))));
    d.reveals.push(reveal("commit", "Today", Some(at(1, 15))));
    d.reveals.push(reveal("record", "Record", None));
    d.stand(at(1, 16), at(1, 19), at(1, 13));
    assert_eq!(names(&d.reveals), ["Early", "Today", "Record"]);
    assert!(d.recap.is_none(), "nothing went past a stop");
    assert_eq!(d.stood, Some((at(1, 16), at(1, 19))));

    // A meeting that rang on the way stopped it sooner: still you.
    d.reveals.clear();
    d.reveals.push(reveal("miss", "Sooner", Some(at(1, 17))));
    d.stand(at(1, 17), at(1, 19), at(1, 16));
    assert_eq!(names(&d.reveals), ["Sooner"]);
    assert!(d.recap.is_none());
}

#[test]
fn a_holiday_brings_one_recap_and_the_stops_own_moments() {
    let mut d = Desk::default();
    d.stand(at(1, 13), at(1, 16), at(1, 8));
    // Away from 1 PM on the 1st to 7 PM on the 9th, past the 4 PM stop.
    d.reveals.push(reveal("commit", "Monday", Some(at(2, 21))));
    d.reveals.push(reveal("miss", "Tuesday", Some(at(3, 21))));
    d.reveals.push(reveal("record", "No hour", None));
    d.reveals.push(reveal("commit", "This section", Some(at(9, 17))));
    d.stand(at(9, 19), at(9, 22), at(9, 16));
    assert_eq!(names(&d.reveals), ["This section"], "only the stop's own section plays");
    let r = d.recap.as_ref().expect("a recap");
    assert_eq!(names(&r.reveals), ["Monday", "Tuesday", "No hour"], "a moment with no hour goes in it too");
    assert_eq!((r.from, r.to, r.seen), (at(1, 13), at(9, 19), false));
    assert!(d.fresh_recap().is_some());

    // Away again before it was shown: the same recap takes the next
    // stretch, from the stop you first left.
    d.reveals.clear();
    d.reveals.push(reveal("hall", "Later", Some(at(12, 9))));
    d.stand(at(14, 5), at(14, 8), at(13, 22));
    let r = d.recap.as_ref().unwrap();
    assert_eq!(names(&r.reveals), ["Monday", "Tuesday", "No hour", "Later"]);
    assert_eq!((r.from, r.to), (at(1, 13), at(14, 5)));

    // Once shown it stays for Big moments, and the next stretch away makes
    // a new one.
    d.recap.as_mut().unwrap().seen = true;
    assert!(d.fresh_recap().is_none());
    d.stand(at(15, 5), at(15, 8), at(14, 22));
    assert_eq!(names(&d.recap.as_ref().unwrap().reveals).len(), 4, "a stretch with nothing away keeps the last one");
    d.reveals.push(reveal("first", "Next week", None));
    d.stand(at(22, 5), at(22, 8), at(21, 22));
    let r = d.recap.as_ref().unwrap();
    assert_eq!(names(&r.reveals), ["Next week"]);
    assert_eq!((r.from, r.to, r.seen), (at(15, 5), at(22, 5), false));
    assert!(d.reveals.is_empty());
}

/// Sanity check T3: lines that are no moment (other teams' big days, what
/// the staff did) open a recap of their own when nothing else did, and join
/// the one waiting when something did.
#[test]
fn also_lines_open_or_join_a_recap() {
    use crate::world::desk::Also;
    let line = |text: &str| Also {
        kind: "elsewhere".into(),
        at: at(5, 20),
        text: text.into(),
        refs: Vec::new(),
        program: None,
        nfl_team: None,
        note: String::new(),
    };
    let mut d = Desk::default();
    d.add_also(at(1, 13), at(9, 19), Vec::new());
    assert!(d.recap.is_none(), "nothing to add, nothing opened");
    d.add_also(at(1, 13), at(9, 19), vec![line("The Super Bowl.")]);
    let r = d.recap.as_ref().expect("a recap of its own");
    assert_eq!((r.from, r.to, r.reveals.len(), r.also.len()), (at(1, 13), at(9, 19), 0, 1));
    d.add_also(at(9, 19), at(12, 5), vec![line("The draft.")]);
    let r = d.recap.as_ref().unwrap();
    assert_eq!((r.from, r.to, r.also.len()), (at(1, 13), at(12, 5), 2), "the unseen one takes the next stretch");
    d.recap.as_mut().unwrap().seen = true;
    d.add_also(at(20, 5), at(25, 5), vec![line("A title game.")]);
    let r = d.recap.as_ref().unwrap();
    assert_eq!((r.from, r.also.len(), r.seen), (at(20, 5), 1, false), "a shown one is left; the new stretch is new");
}
