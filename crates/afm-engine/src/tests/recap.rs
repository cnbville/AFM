//! What happened while you were away (sanity check seed 402, T4): the big
//! moments of a stretch the clock ran past your next stop come in one
//! recap, not one full-screen show each ("1 of 75" after a holiday). Only
//! the desk is used, no world, so the quick check runs it. The routine
//! reports' weekly digest (sanity check T6) is tested here too.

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
    d.stand(at(1, 13), at(1, 16), at(1, 8), &[]);
    assert_eq!(names(&d.reveals), ["The job"]);
    assert!(d.recap.is_none());
    d.reveals.clear();

    // Continue to the stop it said it would make (4 PM): a commitment with
    // its hour, a record with only its day and one from before the section
    // all play, because you stood at every stop on the way.
    d.reveals.push(reveal("commit", "Early", Some(at(1, 12))));
    d.reveals.push(reveal("commit", "Today", Some(at(1, 15))));
    d.reveals.push(reveal("record", "Record", None));
    d.stand(at(1, 16), at(1, 19), at(1, 13), &[]);
    assert_eq!(names(&d.reveals), ["Early", "Today", "Record"]);
    assert!(d.recap.is_none(), "nothing went past a stop");
    assert_eq!(d.stood, Some((at(1, 16), at(1, 19))));

    // A meeting that rang on the way stopped it sooner: still you.
    d.reveals.clear();
    d.reveals.push(reveal("miss", "Sooner", Some(at(1, 17))));
    d.stand(at(1, 17), at(1, 19), at(1, 16), &[]);
    assert_eq!(names(&d.reveals), ["Sooner"]);
    assert!(d.recap.is_none());
}

#[test]
fn a_holiday_brings_one_recap_and_the_stops_own_moments() {
    let mut d = Desk::default();
    d.stand(at(1, 13), at(1, 16), at(1, 8), &[]);
    // Away from 1 PM on the 1st to 7 PM on the 9th, past the 4 PM stop.
    d.reveals.push(reveal("commit", "Monday", Some(at(2, 21))));
    d.reveals.push(reveal("miss", "Tuesday", Some(at(3, 21))));
    d.reveals.push(reveal("record", "No hour", None));
    d.reveals.push(reveal("commit", "This section", Some(at(9, 17))));
    d.stand(at(9, 19), at(9, 22), at(9, 16), &[]);
    assert_eq!(names(&d.reveals), ["This section"], "only the stop's own section plays");
    let r = d.recap.as_ref().expect("a recap");
    assert_eq!(names(&r.reveals), ["Monday", "Tuesday", "No hour"], "a moment with no hour goes in it too");
    assert_eq!((r.from, r.to, r.seen), (at(1, 13), at(9, 19), false));
    assert!(d.fresh_recap().is_some());

    // Away again before it was shown: the same recap takes the next
    // stretch, from the stop you first left.
    d.reveals.clear();
    d.reveals.push(reveal("hall", "Later", Some(at(12, 9))));
    d.stand(at(14, 5), at(14, 8), at(13, 22), &[]);
    let r = d.recap.as_ref().unwrap();
    assert_eq!(names(&r.reveals), ["Monday", "Tuesday", "No hour", "Later"]);
    assert_eq!((r.from, r.to), (at(1, 13), at(14, 5)));

    // Once shown it stays for Big moments, and the next stretch away makes
    // a new one.
    d.recap.as_mut().unwrap().seen = true;
    assert!(d.fresh_recap().is_none());
    d.stand(at(15, 5), at(15, 8), at(14, 22), &[]);
    assert_eq!(names(&d.recap.as_ref().unwrap().reveals).len(), 4, "a stretch with nothing away keeps the last one");
    d.reveals.push(reveal("first", "Next week", None));
    d.stand(at(22, 5), at(22, 8), at(21, 22), &[]);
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

/// A blank digest for the week that ends on `monday` (sanity check T6).
fn digest(monday: Date) -> crate::world::desk::Mail {
    use crate::world::desk::{DIGEST_MINUTE, Head, Mail};
    Mail {
        id: 77 + monday.0 as u64,
        date: monday,
        minute: DIGEST_MINUTE,
        head: Head::Memo,
        org: String::new(),
        org_line: "Scouting".into(),
        from: "Scouting department".into(),
        role: "Your staff".into(),
        to: "Coach".into(),
        subject: String::new(),
        body: vec!["The week's reports.".into()],
        table: Vec::new(),
        attach: Vec::new(),
        sign: String::new(),
        keys: 1 << 2,
        about: None,
        answers: Vec::new(),
        answered: None,
        answer_by: None,
        read: false,
        saved: false,
        loud: 0,
        ids: Vec::new(),
        org_team: None,
        why: Vec::new(),
        count: 0,
        leads: 0,
        if_not: String::new(),
        job: None,
    }
}

#[test]
fn routine_reports_fold_into_one_digest_a_desk_and_week() {
    use crate::world::desk::digest_day;
    let mut d = Desk::default();
    // A Tuesday's and a Saturday's report reach you the Monday after; a
    // Monday's waits for the next Monday, as the recruiting digest does.
    let tue = Date::ymd(2026, 12, 1);
    let mon = digest_day(tue);
    assert_eq!(mon, Date::ymd(2026, 12, 7));
    assert_eq!(digest_day(Date::ymd(2026, 12, 5)), mon);
    assert_eq!(digest_day(mon), Date::ymd(2026, 12, 14));
    let words = |n: u32| format!("From the road this week: {n} trips");
    d.fold(digest(mon), vec!["Tuesday: a look at one.".into()], &[11, 12], words);
    d.fold(digest(mon), vec!["Saturday: a look at another.".into()], &[12, 13], words);
    assert_eq!(d.mails.len(), 1, "one mail for the desk's week");
    let m = &d.mails[0];
    assert_eq!((m.count, m.date, m.minute), (2, mon, 8 * 60));
    assert_eq!(m.subject, "From the road this week: 2 trips");
    assert_eq!(m.body.len(), 3, "the opening line and one line a report");
    assert_eq!(m.ids, [11, 12, 13]);
    assert_eq!(m.about, Some((0, 11)));
    // The next week opens its own digest.
    d.fold(digest(digest_day(mon)), vec!["Monday: one more.".into()], &[], words);
    assert_eq!(d.mails.len(), 2);
    // A digest you deleted takes no more.
    let gone = d.mails[1].id;
    d.mails.retain(|m| m.id != gone);
    d.gone.push((gone, digest_day(mon)));
    d.fold(digest(digest_day(mon)), vec!["Tuesday: and another.".into()], &[], words);
    assert_eq!(d.mails.len(), 1);
}
