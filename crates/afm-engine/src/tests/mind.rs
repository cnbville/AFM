//! Live talks with people who think, the core's world side (lane MT0 of
//! `docs/design/talk-understanding.md`): the checks before anything shows
//! as done, booking once, waits that wake once, the coach's word only on
//! his own quoted words, and trust moved once inside real limits.

use crate::calendar::Date;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::memory::Memory;
use crate::world::folk::persona::mind::*;

const HIM: Them = Them::Player(7);

fn frame(today: Date) -> Frame {
    Frame {
        with: HIM,
        today,
        moves: PLAYER_MOVES.to_vec(),
        events: vec![
            Event { key: "pruitt".into(), what: "your sit-down with Coach Pruitt".into(), day: Date::ymd(2027, 1, 8) },
            Event { key: "spring".into(), what: "spring practice starts".into(), day: Date::ymd(2027, 3, 3) },
        ],
        window: Some(Window {
            key: "portal-2027-winter".into(),
            what: "The winter portal window".into(),
            opens: Date::ymd(2027, 1, 2),
            closes: Date::ymd(2027, 1, 16),
        }),
        names: vec!["Coach Pruitt".into(), "Marcus Hill".into()],
        coach_lines: vec!["Sit down, Marcus.".into(), "You'll get first-group reps in camp, every day of it.".into()],
        means: None,
        pay: None,
        own_work: false,
    }
}

fn wait(to_see: &str, event: Option<&str>, last: Option<&str>, passes: bool) -> Record {
    Record {
        line: "Let me sit with it.".into(),
        note: "He's straight with me, but I haven't met the man who'd coach me.".into(),
        decision: Some(Decided {
            mv: "wait".into(),
            terms: String::new(),
            reason: "I want to meet Pruitt first.".into(),
            wait: Some(WaitFor {
                to_see: to_see.into(),
                event: event.map(String::from),
                last_day: last.map(String::from),
                passes_window: passes,
            }),
            money: Vec::new(),
        }),
        ..Record::default()
    }
}

#[test]
fn a_wait_wakes_once_at_the_event_or_the_last_day_whichever_first() {
    let f = frame(Date::ymd(2027, 1, 3));
    let c = check(&f, &wait("how the sit-down with Pruitt goes", Some("pruitt"), Some("2027-01-14"), false));
    assert!(c.conflicts.is_empty(), "{:?}", c.conflicts);
    let mut m = Minds::default();
    let t = m.ticket();
    m.book(&f, Source::Talk { scene: 1, line: 0 }, t, &c);
    let d = m.current(HIM, Some("portal-2027-winter")).unwrap();
    let w = d.wait.as_ref().unwrap();
    assert_eq!((w.wake, w.last), (Date::ymd(2027, 1, 8), Date::ymd(2027, 1, 14)));
    assert!(m.due(Date::ymd(2027, 1, 7)).is_empty());
    let due = m.due(Date::ymd(2027, 1, 8));
    assert_eq!(due, vec![Due { with: HIM, decision: 0, why: Why::Event("pruitt".into()) }]);
    m.woke(0);
    assert!(m.due(Date::ymd(2027, 1, 20)).is_empty(), "a wait wakes once");
}

#[test]
fn a_wait_past_the_window_is_caught_unless_he_knows_he_passes_on_it() {
    let f = frame(Date::ymd(2027, 1, 3));
    // Waiting for spring ball, after the portal closes (Haiku did it in 5
    // of 10 MT0 talks without noticing).
    let c = check(&f, &wait("how spring ball goes", Some("spring"), None, false));
    assert_eq!(
        c.conflicts,
        vec![Conflict::PastWindow { closes: Date::ymd(2027, 1, 16), until: Date::ymd(2027, 3, 3) }]
    );
    let told = c.conflicts[0].told(&f);
    assert!(told.contains("Saturday 16 January 2027") && told.contains("pass on this window"), "{told}");
    // The game never books a decision that failed its check.
    let mut m = Minds::default();
    m.book(&f, Source::Talk { scene: 1, line: 0 }, 1, &c);
    assert!(m.decisions.is_empty());
    // He says he is passing on it: booked, and it knows.
    let c = check(&f, &wait("how spring ball goes", Some("spring"), None, true));
    assert!(c.conflicts.is_empty());
    m.book(&f, Source::Talk { scene: 1, line: 1 }, 2, &c);
    assert!(m.decisions[0].wait.as_ref().unwrap().passes);
}

#[test]
fn bad_dates_unknown_events_and_moves_not_his_are_told() {
    let f = frame(Date::ymd(2027, 1, 3));
    let c = check(&f, &wait("x", None, Some("next week"), false));
    assert_eq!(c.conflicts, vec![Conflict::BadDate("next week".into())]);
    let c = check(&f, &wait("x", Some("signing day"), None, false));
    assert_eq!(c.conflicts, vec![Conflict::UnknownEvent("signing day".into())]);
    let c = check(&f, &wait("x", None, Some("2026-12-30"), false));
    assert_eq!(c.conflicts, vec![Conflict::PastDate(Date::ymd(2026, 12, 30))]);
    let c = check(&f, &wait("", None, None, false));
    assert_eq!(c.conflicts, vec![Conflict::NoWait]);
    let mut r = wait("x", None, None, false);
    r.decision.as_mut().unwrap().mv = "give".into();
    assert_eq!(check(&f, &r).conflicts, vec![Conflict::NotAMove("give".into())]);
    // Going after the window closed.
    let late = frame(Date::ymd(2027, 1, 20));
    r.decision.as_mut().unwrap().mv = "go".into();
    assert_eq!(check(&late, &r).conflicts, vec![Conflict::WindowClosed(Date::ymd(2027, 1, 16))]);
}

#[test]
fn a_no_in_talk_is_his_line_not_a_decision() {
    let f = frame(Date::ymd(2027, 1, 3));
    let mut r = wait("x", None, None, false);
    r.decision.as_mut().unwrap().mv = "refuse".into();
    let c = check(&f, &r);
    assert!(c.conflicts.is_empty() && c.talk_no && c.rec.decision.is_none());
}

#[test]
fn the_coachs_word_needs_his_own_words_and_is_booked_once() {
    let f = frame(Date::ymd(2027, 1, 3));
    let word = |q: &str| Record {
        line: "Alright.".into(),
        coach_word: Some(CoachWord {
            quote: q.into(),
            terms: "first-group reps in camp".into(),
            condition: String::new(),
            recruit: None,
        }),
        ..Record::default()
    };
    // Words the coach never said: no promise.
    let c = check(&f, &word("You'll start at nickel"));
    assert!(c.no_quote && c.rec.coach_word.is_none());
    // His own words, quoted loosely: booked once, again on a later line.
    let mut m = Minds::default();
    let c = check(&f, &word("you\u{2019}ll get first-group reps in camp"));
    assert!(!c.no_quote);
    m.book(&f, Source::Talk { scene: 1, line: 0 }, 1, &c);
    m.book(&f, Source::Talk { scene: 1, line: 1 }, 2, &c);
    assert_eq!(m.words.len(), 1);
    assert_eq!(m.turns[1].word, Some(0));
}

#[test]
fn a_retry_or_a_reload_books_nothing_twice_and_a_late_reply_never_overwrites() {
    let f = frame(Date::ymd(2027, 1, 3));
    let mut m = Minds::default();
    let stay = Record {
        line: "I'm staying.".into(),
        note: "He answered me.".into(),
        decision: Some(Decided { mv: "stay".into(), reason: "first-group reps".into(), ..Decided::default() }),
        ..Record::default()
    };
    let c = check(&f, &stay);
    let first = m.ticket();
    let late = m.ticket();
    assert_eq!(m.book(&f, Source::Talk { scene: 1, line: 3 }, late, &c), Booked::New(0));
    assert_eq!(m.book(&f, Source::Talk { scene: 1, line: 3 }, late, &c), Booked::Again(0));
    assert_eq!((m.decisions.len(), m.notes.len()), (1, 1));
    // A reply to an earlier call that comes back after the newer one.
    let go = Record { decision: Some(Decided { mv: "go".into(), ..Decided::default() }), ..stay.clone() };
    m.book(&f, Source::Talk { scene: 1, line: 2 }, first, &check(&f, &go));
    assert!(m.turns[1].stale);
    assert_eq!(m.current(HIM, Some("portal-2027-winter")).unwrap().mv, Move::Stay);
}

#[test]
fn a_new_decision_for_the_window_replaces_the_old_with_its_history_kept() {
    let f = frame(Date::ymd(2027, 1, 3));
    let mut m = Minds::default();
    let c = check(&f, &wait("the sit-down", Some("pruitt"), None, false));
    let t = m.ticket();
    m.book(&f, Source::Talk { scene: 1, line: 0 }, t, &c);
    let woke = frame(Date::ymd(2027, 1, 8));
    let stay = Record {
        line: "I'm in.".into(),
        decision: Some(Decided { mv: "stay".into(), reason: "Pruitt knows my tape".into(), ..Decided::default() }),
        ..Record::default()
    };
    let t = m.ticket();
    m.book(&woke, Source::Wake { day: woke.today, decision: 0 }, t, &check(&woke, &stay));
    assert!(m.decisions[0].replaced);
    assert_eq!(m.current(HIM, Some("portal-2027-winter")).unwrap().reason, "Pruitt knows my tape");
    assert!(m.due(Date::ymd(2027, 1, 30)).is_empty(), "a replaced wait never wakes");
}

#[test]
fn taking_a_word_back_costs_only_after_he_acted_on_it() {
    let f = frame(Date::ymd(2027, 1, 3));
    let mut m = Minds::default();
    let word = Record {
        coach_word: Some(CoachWord {
            quote: "You'll get first-group reps in camp".into(),
            terms: "reps".into(),
            condition: String::new(),
            recruit: None,
        }),
        ..Record::default()
    };
    m.book(&f, Source::Talk { scene: 1, line: 0 }, 1, &check(&f, &word));
    let mut before = m.clone();
    assert_eq!(before.take_back(0), Some(WordState::TakenBack));
    let stay = Record { decision: Some(Decided { mv: "stay".into(), ..Decided::default() }), ..Record::default() };
    m.book(&f, Source::Talk { scene: 1, line: 1 }, 2, &check(&f, &stay));
    assert_eq!(m.take_back(0), Some(WordState::WentBack));
}

#[test]
fn a_name_he_was_never_given_is_caught() {
    let f = frame(Date::ymd(2027, 1, 3));
    let r = Record { line: "Coach Hollis back home told me to trust Coach Pruitt.".into(), ..Record::default() };
    assert_eq!(check(&f, &r).conflicts, vec![Conflict::Name("Hollis".into())]);
    // A title that ends a sentence or a clause has no name after it; a
    // short form keeps its own full stop (lane MT2).
    for line in ["Alright, Coach. I'm staying.", "Yes, Coach, Monday works.", "Thanks, Coach! See you."] {
        let r = Record { line: line.into(), ..Record::default() };
        assert!(check(&f, &r).conflicts.is_empty(), "{line}");
    }
    let r = Record { line: "Dr. Hollis cleared me.".into(), ..Record::default() };
    assert_eq!(check(&f, &r).conflicts, vec![Conflict::Name("Hollis".into())]);
}

#[test]
fn trust_moves_once_slow_to_build_and_fast_to_break() {
    let up = Standing { trust: Dir::Higher, trust_by: By::Lot, ..Standing::default() };
    let down = Standing { trust: Dir::Lower, trust_by: By::Lot, ..Standing::default() };
    assert!((trust_after(0.3, &up) - 0.38).abs() < 1e-6);
    assert!(trust_after(0.9, &up) - 0.9 < 0.02, "near the top it barely rises");
    assert!((trust_after(0.9, &down) - 0.75).abs() < 1e-6);
}

#[test]
fn notes_are_kept_short_per_man_and_an_empty_book_is_never_written() {
    let f = frame(Date::ymd(2027, 1, 3));
    let mut m = Minds::default();
    for i in 0..12u16 {
        let r = Record { line: "ok".into(), note: format!("note {i}"), ..Record::default() };
        let t = m.ticket();
        m.book(&f, Source::Talk { scene: 1, line: i }, t, &check(&f, &r));
    }
    assert_eq!(m.notes.len(), NOTES_KEPT);
    assert_eq!(m.last_note(HIM).unwrap().words, "note 11");
    // Saved and loaded the same; an empty book adds nothing to a save.
    let mut mem = Memory::default();
    assert!(!serde_json::to_string(&mem).unwrap().contains("minds"));
    mem.minds = m.clone();
    let back: Memory = serde_json::from_str(&serde_json::to_string(&mem).unwrap()).unwrap();
    assert_eq!(back.minds, m);
}

#[test]
fn days_are_read_as_dates() {
    assert_eq!(parse_day("2027-02-22"), Some(Date::ymd(2027, 2, 22)));
    assert_eq!(parse_day("2027-2-5"), Some(Date::ymd(2027, 2, 5)));
    assert_eq!(parse_day("2027-02-30"), None);
    assert_eq!(parse_day("February 22"), None);
    assert_eq!(spoken(Date::ymd(2027, 2, 22)), "Monday 22 February 2027");
}
