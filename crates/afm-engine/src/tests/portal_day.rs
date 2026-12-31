//! The portal's opening day (sanity check J8): a window's first day is a
//! live day at your college seat, your men who asked to see you get six
//! hours in the order of what they mean to the team, and you can see a man
//! today, hand his talk on or let him go.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::world::clock::{self, PortalWindow};
use crate::world::folk::scene;
use crate::world::{Stage, World, portal_day, recruiting};

/// Your program with `n` sophomores who all want out, on the first day of
/// the winter window, the window open. Man `k` is better known and has
/// played more the higher his number: `room` is worst first.
pub(super) fn opening_day(n: usize) -> (World, usize, Vec<usize>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let room: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    for (k, &i) in room.iter().enumerate() {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(if k >= 6 {
            PlayingTime::Starter
        } else if k >= 3 {
            PlayingTime::Rotation
        } else {
            PlayingTime::Backup
        });
        q.stars = (k % 5) as u8;
        q.cal.lean = 0.9;
        w.programs[p].roster.push(i);
    }
    let (open, _, _) = winter(&w);
    w.today = open;
    (w, p, room)
}

fn winter(w: &World) -> (Date, Date, PortalWindow) {
    let rule = clock::transfer_rule_of(w, w.year);
    clock::portal_windows(w.year, rule).into_iter().find(|x| x.2 == PortalWindow::Winter).unwrap()
}

pub(super) fn open_window(w: &mut World) {
    let close = winter(w).1;
    recruiting::portal_open(w, PortalWindow::Winter, close);
}

pub(super) fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

#[test]
fn a_windows_first_day_is_an_opening_day_at_your_college_seat() {
    let (w, _, _) = opening_day(0);
    let (open, close, _) = winter(&w);
    let o = portal_day::opening(&w, open).expect("the window's first day");
    assert_eq!(o.close, close);
    assert!(portal_day::opening(&w, open.add(1)).is_none(), "its second day is not");
    assert!(portal_day::opening(&w, open.add(-1)).is_none());
    let lm = w.live_moments(open);
    assert!(lm.iter().any(|l| l.what == portal_day::OPENS && l.minute == clock::hour::OFFICE), "{lm:?}");
    assert!(lm.iter().any(|l| l.what == portal_day::EVENING));
    assert!(w.live_moments(open.add(1)).iter().all(|l| l.what != portal_day::OPENS));
    // Other seats have no board: an NFL club has no portal.
    let n = seat("nfl");
    let (open, _, _) = winter(&n);
    assert!(portal_day::opening(&n, open).is_none());
    // The next opening day is found from any day before it.
    let mut w = w;
    w.today = open.add(-10);
    let (when, name) = portal_day::next_opening(&w).unwrap();
    assert_eq!((when, name), (winter(&w).0, "winter window"));
}

#[test]
fn six_talks_have_six_hours_best_known_first() {
    let (mut w, _, room) = opening_day(9);
    open_window(&mut w);
    let asked = portal_day::asked(&w);
    assert_eq!(asked.len(), 9, "all nine asked");
    // Best first: starters before rotation before backups, stars within.
    let keys: Vec<_> = asked.iter().map(|&i| portal_day::worth(&w, i)).collect();
    assert!(keys.windows(2).all(|k| k[0] <= k[1]), "ranked by what they mean to the team: {keys:?}");
    assert!(room[6..].contains(&asked[0]), "a starter first");
    let slots = portal_day::slots(&w);
    assert!(slots.iter().all(|s| s.id.is_some()), "all six hours are held");
    // The best man has the first hour, the sixth best the last.
    for (k, s) in slots.iter().enumerate() {
        assert_eq!(s.id, Some(id(&w, asked[k])), "hour {k}");
        assert_eq!(s.at, portal_day::HOURS[k]);
    }
    // The other three wait for tomorrow.
    for &i in &asked[6..] {
        let s = portal_day::talk_of(&w, id(&w, i)).unwrap();
        assert_eq!(s.date, w.today.add(1), "{}", w.people[i].name);
    }
}

#[test]
fn seeing_a_man_today_takes_the_hour_of_the_one_who_means_least() {
    let (mut w, _, _) = opening_day(8);
    open_window(&mut w);
    let asked = portal_day::asked(&w);
    let (seventh, sixth) = (id(&w, asked[6]), id(&w, asked[5]));
    // Every hour is held: he takes the sixth man's and the sixth moves to
    // the day the seventh had.
    let how = portal_day::seeing(&w, seventh).unwrap();
    assert_eq!(how.bumps, Some(sixth));
    assert_eq!(how.at, portal_day::HOURS[5]);
    let tomorrow = w.today.add(1);
    portal_day::see_today(&mut w, seventh).unwrap();
    let a = portal_day::talk_of(&w, seventh).unwrap();
    assert_eq!((a.date, a.minute), (w.today, Some(portal_day::HOURS[5])));
    let b = portal_day::talk_of(&w, sixth).unwrap();
    assert_eq!(b.date, tomorrow);
    assert_eq!(portal_day::talk_day(&w, seventh), Some(w.today));
    assert_eq!(portal_day::talk_day(&w, sixth), Some(tomorrow));
    // He is on today's list already, and a man already there can't again.
    assert!(portal_day::seeing(&w, seventh).is_err());
    // The calendar moved with him: no second line for the old day.
    let lines = |d: Date, who: &str| {
        w.calendar
            .events
            .get(&d)
            .map(|v| v.iter().filter(|e| e.rule == scene::CAL_RULE && e.text.contains(who)).count())
            .unwrap_or(0)
    };
    let name = w.people[asked[6]].name.clone();
    assert_eq!(lines(tomorrow, &name), 0);
    assert_eq!(lines(w.today, &name), 1);
}

#[test]
fn a_free_hour_costs_nobody_a_talk() {
    let (mut w, _, _) = opening_day(8);
    open_window(&mut w);
    let asked = portal_day::asked(&w);
    // Two of today's six go: their hours are free.
    let (two, three) = (id(&w, asked[2]), id(&w, asked[3]));
    portal_day::let_go(&mut w, two).unwrap();
    portal_day::let_go(&mut w, three).unwrap();
    let seventh = id(&w, asked[6]);
    let how = portal_day::seeing(&w, seventh).unwrap();
    assert_eq!(how.bumps, None);
    portal_day::see_today(&mut w, seventh).unwrap();
    let a = portal_day::talk_of(&w, seventh).unwrap();
    assert_eq!(a.date, w.today);
    assert!(portal_day::HOURS.contains(&a.minute.unwrap()));
    // Nobody else moved.
    let sixth = portal_day::talk_of(&w, id(&w, asked[5])).unwrap();
    assert_eq!(sixth.date, w.today);
}

#[test]
fn letting_a_man_go_ends_his_talk_and_he_decides_in_the_morning() {
    let (mut w, p, room) = opening_day(2);
    open_window(&mut w);
    let asked = portal_day::asked(&w);
    let i = asked[0];
    let who = id(&w, i);
    let trust = w.people[i].trust;
    let said = portal_day::let_go(&mut w, who).unwrap();
    assert!(said.contains("decides"), "{said}");
    assert!(portal_day::talk_of(&w, who).is_none(), "his talk is over");
    assert!(w.people[i].trust < trust, "he asked for your time and had none");
    let done = w.folk.scenes.iter().find(|s| s.a == who as u64 && s.done).unwrap();
    assert!(done.outcome.iter().any(|l| l == portal_day::LET_GO));
    // He decides the day after today, or the day he comes out of the pool if
    // that is later.
    let on = recruiting::intent_days(&w, who).map(|x| x.1).unwrap();
    assert!(on >= w.today.add(1));
    // Nothing was said to his lean: on his day he is in, with no talk.
    w.today = on;
    w.people[i].cal.lean = 0.9;
    recruiting::intents_day(&mut w);
    assert!(!w.portal_intents.iter().any(|t| t.is(who)), "he decided");
    assert!(w.people[i].cal.portal.is_some() && w.people[i].college == Some(p), "and he is in the portal");
    // The other man's talk still stands.
    assert!(portal_day::talk_of(&w, id(&w, asked[1])).is_some());
    let _ = room;
    // A man who never asked has no talk to let go.
    assert!(portal_day::let_go(&mut w, who).is_err());
}

#[test]
fn the_talks_of_a_closed_window_have_no_hours() {
    // A day that is not a window's first (a held playoff entrant, a coaching
    // change) keeps the old booking: no hours, the first six today.
    let (mut w, _, _) = opening_day(8);
    w.today = w.today.add(3);
    assert!(portal_day::opening(&w, w.today).is_none());
    let close = w.today.add(15);
    recruiting::portal_open(&mut w, PortalWindow::Winter, close);
    let asked = portal_day::asked(&w);
    assert_eq!(asked.len(), 8);
    let hours = portal_day::HOURS;
    let in_hours = |i: usize| {
        let s = portal_day::talk_of(&w, id(&w, i)).unwrap();
        s.date == w.today && s.minute.is_some_and(|m| hours.contains(&m))
    };
    assert!(!asked.iter().any(|&i| in_hours(i)), "no hour of the opening day's is set on an ordinary day");
}
