//! Your players on the mind, the world's side (lane MT2 of
//! `docs/design/talk-understanding.md`, sections 7 and 8): the portal's day
//! reads his booked stay, go or wait in place of his lean; a wait holds his
//! day and wakes once; a word of yours that broke and a man who is no
//! longer yours reopen what he decided; with no key the formulas answer
//! from what he had decided; the practice record is kept long enough to
//! judge a camp.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::world::clock::{self, PortalWindow};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::mind::*;
use crate::world::folk::persona::mind_player::{self as mp, Call};
use crate::world::recruiting;
use crate::world::{Stage, World};

/// Your program with one sophomore backup who wants out, on a day `before`
/// days ahead of a real portal window's opening.
fn backup(before: i32) -> (World, usize, u32, (Date, Date)) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let today = w.today;
    let win = [w.year - 1, w.year, w.year + 1]
        .into_iter()
        .flat_map(|y| clock::portal_windows_for(&w, y))
        .find(|x| x.1 >= today)
        .expect("a portal window in this era");
    w.today = win.0.add(-before);
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.cal.lean = 0.95;
    w.programs[p].roster.push(i);
    let id = w.people[i].player.id;
    (w, i, id, win)
}

fn frame_of(w: &World, id: u32) -> Frame {
    let win = mp::portal_window(w);
    let i = crate::world::folk::person(w, id).unwrap();
    Frame {
        with: Them::Player(id),
        today: w.today,
        moves: mp::moves(w, i, win.as_ref()),
        events: Vec::new(),
        window: win,
        names: Vec::new(),
        coach_lines: vec!["I need to know where your head is, son.".into(), "You have my word on that.".into()],
        means: None,
        pay: None,
        own_work: false,
    }
}

fn decide(w: &mut World, id: u32, mv: &str, wait: Option<WaitFor>) -> u32 {
    let f = frame_of(w, id);
    let rec = Record {
        line: "Alright, Coach.".into(),
        note: "I made up my mind.".into(),
        decision: Some(Decided {
            mv: mv.into(),
            terms: String::new(),
            reason: "the coach was straight".into(),
            wait,
            money: Vec::new(),
        }),
        ..Record::default()
    };
    let c = check(&f, &rec);
    assert!(c.conflicts.is_empty(), "{:?}", c.conflicts);
    let m = &mut w.folk.live.persona.minds;
    let t = m.ticket();
    let k = m.book(&f, Source::Talk { scene: 1, line: t as u16 }, t, &c).turn();
    let d = m.turns[k].decision.expect("booked");
    mp::carry_out(w, d);
    d
}

fn open_window(w: &mut World, win: (Date, Date)) {
    w.today = win.0;
    recruiting::portal_open(w, PortalWindow::Winter, win.1);
}

#[test]
fn his_window_runs_from_a_month_before_it_opens_to_its_close() {
    let (w, i, _, win) = backup(mp::LEAD_DAYS + 5);
    assert!(mp::portal_window(&w).is_none(), "a month and more out, nothing to decide");
    assert!(mp::moves(&w, i, None).is_empty(), "outside a window nothing waits on a decision");
    let (w, i, _, _) = backup(10);
    let got = mp::portal_window(&w).expect("in the run-up");
    assert_eq!((got.opens, got.closes), win);
    assert_eq!(mp::moves(&w, i, Some(&got)), PLAYER_MOVES.to_vec());
}

#[test]
fn a_stay_he_decided_holds_on_the_portals_day_whatever_his_lean() {
    let (mut w, i, id, win) = backup(5);
    decide(&mut w, id, "stay", None);
    assert_eq!(mp::call(&w, id), Some(Call::Stay));
    open_window(&mut w, win);
    // He doesn't even ask to see you: he told you already.
    assert!(w.portal_intents.iter().all(|t| t.id() != id), "a man who decided isn't asked again");
    for _ in 0..20 {
        w.today = w.today.add(1);
        recruiting::intents_day(&mut w);
    }
    assert!(w.people[i].cal.portal.is_none(), "his lean of 0.95 didn't undo his stay");
}

#[test]
fn a_go_enters_him_by_the_real_process_once_the_window_opens() {
    let (mut w, i, id, win) = backup(5);
    w.people[i].cal.lean = 0.0;
    decide(&mut w, id, "go", None);
    let t = w.portal_intents.iter().find(|t| t.id() == id).copied().expect("his entry is set");
    assert!(t.enters() >= win.0, "no earlier than the window opens");
    open_window(&mut w, win);
    while w.today <= t.enters() {
        recruiting::intents_day(&mut w);
        w.today = w.today.add(1);
    }
    assert!(w.people[i].cal.portal.is_some(), "he went in though his lean says stay");
}

#[test]
fn a_wait_holds_his_day_then_wakes_once_and_with_no_key_his_lean_answers() {
    let (mut w, i, id, win) = backup(2);
    let last = win.0.add(4);
    let (y, m, d) = last.parts();
    let wait = WaitFor {
        to_see: "who they bring in".into(),
        event: None,
        last_day: Some(format!("{y}-{m:02}-{d:02}")),
        passes_window: false,
    };
    let k = decide(&mut w, id, "wait", Some(wait));
    open_window(&mut w, win);
    w.typed_talks = false;
    w.today = win.0.add(1);
    assert!(matches!(mp::call(&w, id), Some(Call::Hold(_))), "{:?}", mp::call(&w, id));
    recruiting::intents_day(&mut w);
    assert!(w.people[i].cal.portal.is_none(), "held while he waits");
    // His day: it wakes once; with no key nothing waits on a call, and his
    // lean answers from here.
    w.today = last;
    mp::day(&mut w);
    let m = &w.folk.live.persona.minds;
    assert!(m.decisions[k as usize].wait.as_ref().unwrap().woke);
    assert!(m.pending.is_empty(), "no key: no call to wait on");
    assert_eq!(mp::call(&w, id), None);
    // With a key his one call is due, and his day is held a day at a time
    // while it comes.
    let (mut w, _, id, win) = backup(2);
    let last = win.0.add(4);
    let (y, m, d) = last.parts();
    let wait = WaitFor {
        to_see: "who they bring in".into(),
        event: None,
        last_day: Some(format!("{y}-{m:02}-{d:02}")),
        passes_window: false,
    };
    decide(&mut w, id, "wait", Some(wait));
    open_window(&mut w, win);
    w.typed_talks = true;
    w.today = last;
    mp::day(&mut w);
    assert_eq!(w.folk.live.persona.minds.pending.len(), 1, "one call, once");
    mp::day(&mut w);
    assert_eq!(w.folk.live.persona.minds.pending.len(), 1, "it woke once");
    assert_eq!(mp::call(&w, id), Some(Call::Hold(last.add(1))));
}

#[test]
fn a_wait_he_said_passes_on_the_window_is_a_stay_for_this_one() {
    let (mut w, _, id, win) = backup(2);
    let wait = WaitFor { to_see: "spring ball".into(), event: None, last_day: None, passes_window: true };
    decide(&mut w, id, "wait", Some(wait));
    open_window(&mut w, win);
    assert_eq!(mp::call(&w, id), Some(Call::Stay));
}

#[test]
fn his_own_hours_are_his_to_change_in_an_open_career() {
    let (mut w, i, id, _) = backup(60);
    let mind = |own_work| Record { line: "Yes sir.".into(), own_work, ..Record::default() };
    let said = |w: &World| check(&Frame { own_work: mp::owns_his_hours(w, id), ..frame_of(w, id) }, &mind(Some(true)));
    // A standard career never has it on his record.
    assert!(!mp::owns_his_hours(&w, id));
    assert_eq!(said(&w).rec.own_work, None);
    assert_eq!(mp::own_work(&mut w, id, true), None);
    w.career.as_mut().unwrap().open_development = true;
    assert_eq!(said(&w).rec.own_work, Some(true));
    let hours = |w: &World| crate::training::seat::hours_of(w, i).unwrap().hours();
    let before = hours(&w);
    let words = mp::own_work(&mut w, id, true).unwrap();
    assert!(words.contains("up from"), "{words}");
    let more = hours(&w);
    assert!(more > before);
    // A week later he has had enough of it.
    w.today = w.today.add(7);
    mp::own_work(&mut w, id, false).unwrap();
    assert!(hours(&w) < more);
}

#[test]
fn a_man_who_is_no_longer_yours_has_nothing_decided_with_you() {
    let (mut w, i, id, _) = backup(5);
    let k = decide(&mut w, id, "stay", None);
    w.people[i].college = None;
    mp::day(&mut w);
    assert!(w.folk.live.persona.minds.decisions[k as usize].replaced);
}

#[test]
fn a_word_of_yours_that_broke_reopens_what_he_decided() {
    use crate::world::folk::talks::{Promise, PromiseKind, PromiseTo};
    for typed in [false, true] {
        let (mut w, _, id, _) = backup(5);
        let k = decide(&mut w, id, "stay", None);
        // Your word, booked and on the ledger, and then broken.
        let f = frame_of(&w, id);
        let rec = Record {
            line: "I'll hold you to that.".into(),
            coach_word: Some(CoachWord {
                quote: "You have my word on that.".into(),
                terms: String::new(),
                condition: String::new(),
                recruit: None,
            }),
            ..Record::default()
        };
        let c = check(&f, &rec);
        let m = &mut w.folk.live.persona.minds;
        let t = m.ticket();
        let b = m.book(&f, Source::Talk { scene: 1, line: 50 }, t, &c).turn();
        let wk = m.turns[b].word.unwrap() as usize;
        let made = w.today;
        let mut p = Promise::blank(PromiseTo::Player(id), PromiseKind::Start);
        (p.made, p.due, p.kept) = (made, made.add(30), Some(false));
        w.folk.promises.push(p);
        w.folk.live.persona.minds.words[wk].promise = Some((made, (w.folk.promises.len() - 1) as u32));
        w.typed_talks = typed;
        mp::day(&mut w);
        let m = &w.folk.live.persona.minds;
        assert!(m.words[wk].broke_seen);
        if typed {
            assert!(m.pending.iter().any(|x| x.0 == k && x.1.contains("went back on his word")), "{:?}", m.pending);
            assert!(!m.decisions[k as usize].replaced, "he thinks again by his own call");
        } else {
            assert!(m.decisions[k as usize].replaced, "no key: his lean answers from here");
        }
    }
}

#[test]
fn the_practice_record_keeps_two_years_of_weeks() {
    let (mut w, _, id, _) = backup(5);
    let start = w.today;
    for k in 0..crate::training::seat::WORK_WEEKS as i32 + 10 {
        let d = start.add(-7 * k);
        w.training.worked.push((d, vec![(id, crate::training::seat::GROUP_ONES)]));
    }
    w.training.worked.sort_by_key(|x| x.0);
    let weeks = crate::world::folk::seen::weeks(&w, id);
    assert!(weeks.len() > crate::training::seat::GROUP_WEEKS * 10, "a camp is read whole, not its last 4 weeks");
    assert!(weeks.windows(2).all(|x| x[0].0 > x[1].0), "newest first");
}
