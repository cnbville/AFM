//! Your staff's read in a stay-or-go talk (sanity check J1, Cain
//! 2026-12-02): the reason he gave shows from the day of his talk and not
//! before, the words follow his lean through your staff's steady misread,
//! a move's forecast says what it does to his staying, and the talk closes
//! with your staff's read.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::world::clock::PortalWindow;
use crate::world::folk::scene;
use crate::world::folk::talks;
use crate::world::recruiting;
use crate::world::stay_read::{self, Ctx, What};
use crate::world::stay_seen::{self, SET_WORDS, Seer};
use crate::world::{Stage, World};

/// Your program with `n` sophomore backups who all want out, the window
/// open: each has asked to see you (six talks a day, so a seventh waits a
/// day).
fn asked(n: usize) -> (World, Vec<usize>) {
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
        // Far over any draw: every one of them asks.
        q.cal.lean = 5.0;
        q.cal.lean_events = vec![(today, "a backup at fall camp", 5.0)];
        w.programs[p].roster.push(i);
    }
    let close = w.today.add(15);
    recruiting::portal_open(&mut w, PortalWindow::Winter, close);
    assert_eq!(w.portal_intents.len(), room.len(), "each asked to see you");
    (w, room)
}

fn set_rank(word: &str) -> usize {
    SET_WORDS.iter().position(|x| *x == word).unwrap_or_else(|| panic!("{word} is not a set word"))
}

#[test]
fn the_reason_he_gave_shows_from_his_talks_day_and_not_before() {
    let (mut w, room) = asked(7);
    let today = w.today;
    let (i, talk) = room
        .iter()
        .map(|&i| (i, recruiting::intent_of(&w, w.people[i].player.id).unwrap().0))
        .find(|x| x.1 > today)
        .expect("a talk set for another day");
    let id = w.people[i].player.id as u64;
    let st = Seer::new(&w).read(&w, i).expect("your staff reads your man");
    assert_eq!(st.asked, Some(talk), "the desk knows he asked, and for when");
    assert_eq!(st.told, None, "before his talk's day you know only that he asked");
    let s = w.folk.scenes.iter().find(|s| s.a == id && !s.done).unwrap().clone();
    assert_eq!(stay_seen::in_talk(&w, &s).unwrap().told, None, "nor does the talk page");
    w.today = talk;
    let st = Seer::new(&w).read(&w, i).unwrap();
    assert_eq!(st.told, Some("He wants more snaps"), "on his day he gives his reason");
    assert_eq!(stay_seen::in_talk(&w, &s).unwrap().told, st.told);
    assert!(SET_WORDS.contains(&st.word), "{} is one of the five", st.word);
    assert!(!st.pushes.is_empty() || st.base.is_some(), "your staff hears something: {st:?}");
}

#[test]
fn the_words_follow_his_lean_through_a_steady_misread() {
    let (mut w, room) = asked(1);
    let i = room[0];
    let today = w.today;
    let word = |w: &World| set_rank(Seer::new(w).read(w, i).unwrap().word);
    // The same day, the same man: the same words every time you look.
    assert_eq!(word(&w), word(&w));
    // Where the words turn from leaning out to the fence, by his lean.
    let base = w.people[i].cal.lean;
    let at = |w: &mut World, m: f64| {
        w.people[i].cal.lean = base * m;
        word(w)
    };
    let (mut lo, mut hi) = (1e-12, 1e12);
    assert!(at(&mut w, hi) <= 1 && at(&mut w, lo) >= 2, "a lean far over the bar is out, far under it in");
    for _ in 0..90 {
        let mid = (lo * hi).sqrt();
        if at(&mut w, mid) <= 1 { hi = mid } else { lo = mid }
    }
    // Just over the turn he is leaning out; a talk that eases his lean
    // (as one that went well does) puts him on the fence or better.
    assert!(at(&mut w, hi * 1.001) <= 1);
    let p = &mut w.people[i];
    p.cal.lean *= 0.9;
    p.cal.lean_events.push((today, "a talk with his head coach went well", 0.9));
    assert!(word(&w) >= 2, "the words move with his lean");
    // His lean and his bar stay hidden: the read is words.
    let st = Seer::new(&w).read(&w, i).unwrap();
    let text = format!("{st:?}");
    assert!(!text.contains(&format!("{:.3}", w.people[i].cal.lean)), "{text}");
}

#[test]
fn a_move_forecasts_his_staying_and_the_talk_closes_with_your_staffs_read() {
    let (mut w, room) = asked(1);
    let i = room[0];
    let id = w.people[i].player.id as u64;
    let sid = w.folk.scenes.iter().find(|s| s.a == id && !s.done).unwrap().id;
    let s = scene::open(&mut w, sid).unwrap();
    let st = stay_seen::in_talk(&w, &s).expect("a stay-or-go talk shows your staff's read");
    assert_eq!(st.told, Some("He wants more snaps"));
    let code = s.picks.iter().map(|p| p.code).find(|c| (100..190).contains(c)).expect("a move on the table");
    let (what, _, _) = talks::expect(&w, &s, code).unwrap();
    assert!(what.contains("On staying:"), "{what}");
    // End it (or talk it through to its end).
    let mut done = s;
    for _ in 0..8 {
        if done.done {
            break;
        }
        let code = if done.picks.iter().any(|p| p.code == 900) { 900 } else { done.picks[0].code };
        done = scene::answer(&mut w, sid, code).unwrap();
    }
    assert!(done.done);
    let line = done.outcome.iter().find(|x| x.starts_with("Your staff's read now:")).expect("the closing read");
    assert!(SET_WORDS.iter().any(|x| line.contains(&x.to_lowercase())), "{line}");
}

#[test]
fn a_man_who_has_not_asked_reads_in_the_desks_words() {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let today = w.today;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.cal.lean = 0.2;
    q.cal.lean_events = vec![(today, "a backup at fall camp", 0.2)];
    w.programs[p].roster.push(i);
    let st = Seer::new(&w).read(&w, i).unwrap();
    assert!(stay_seen::RISK_WORDS.contains(&st.word), "{}", st.word);
    assert_eq!((st.asked, st.told), (None, None));
    assert!(st.keep.iter().all(|x| *x != stay_seen::ROLE), "a word on his role is sized only for a man who asked");
    // Only a talk he asked for about leaving is a stay-or-go talk, even
    // one about his future.
    let id = w.people[i].player.id;
    let sid = talks::start_talk(&mut w, id, talks::Subject::Future).unwrap();
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
    assert!(stay_seen::in_talk(&w, &s).is_none());
    // Nobody else's man: your staff doesn't read him.
    w.people[i].college = Some((p + 1) % w.programs.len());
    assert!(Seer::new(&w).read(&w, i).is_none());
}

#[test]
fn the_reads_bookkeeping_is_never_what_your_staff_hears() {
    // The day's read writes its levelling across divisions and its limit as
    // lean events of their own. They are arithmetic, not reasons: the desk
    // once printed the loudest event as "what your staff hears" and showed
    // the level's own words ("Against every player's read at his level").
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let today = w.today;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.cal.lean = 0.4;
    q.cal.lean_events = vec![
        (today, "a backup at fall camp", 0.2),
        (today, "his head coach broke a promise", 1.3),
        (today, stay_read::LEVEL, 1.6),
        (today, stay_read::LIMIT, 0.8),
    ];
    w.programs[p].roster.push(i);
    let st = Seer::new(&w).read(&w, i).unwrap();
    let words: Vec<&str> = st.pushes.iter().chain(&st.holds).copied().chain(st.base).collect();
    assert!(!words.is_empty(), "he has reasons your staff hears");
    assert!(words.iter().all(|x| *x != stay_read::LEVEL && *x != stay_read::LIMIT), "{words:?}");
    assert_eq!(st.pushes.first().copied(), Some("his head coach broke a promise"), "the loudest real reason leads");
}

#[test]
fn the_projection_is_the_lean_his_own_day_would_write() {
    // The read stands on his lean as his day's read would leave it today:
    // one division's context reads him as the whole world's does.
    let (mut w, room) = asked(1);
    let i = room[0];
    let label = crate::world::staff::cycle_year(&w);
    let div = w.programs[w.people[i].college.unwrap()].division;
    let proj = stay_read::lean_if(&w, &Ctx::of_division(&w, label, div), i, &What::NOW);
    let full = Ctx::new(&w, label);
    assert_eq!(stay_read::lean_if(&w, &full, i, &What::NOW), proj);
    stay_read::read_one(&mut w, &full, i);
    assert!((w.people[i].cal.lean - proj).abs() <= 1e-12 * proj.max(1.0), "{} vs {proj}", w.people[i].cal.lean);
}

/// What might have kept each leaver (sanity check J2): a man of yours who
/// decides to go keeps your staff's read of that day, and two men pushed out
/// by different things keep different lines.
#[test]
fn a_leaver_keeps_what_might_have_kept_him_as_read_the_day_he_decided() {
    let (mut w, room) = asked(2);
    let (a, b) = (room[0], room[1]);
    let p = w.seat.and_then(|s| s.program).unwrap();
    let head = w.programs[p].head_coach.unwrap() as u32;
    // One doubts you; the other is miserable where he is.
    w.people[a].trust_in = head;
    w.people[a].trust = 0.15;
    w.people[a].mood = 0.0;
    w.people[b].trust_in = u32::MAX;
    w.people[b].mood = -0.9;
    let ids = [w.people[a].player.id, w.people[b].player.id];
    // Each decides on his day, after his talk with you.
    let start = w.today;
    for d in 1..=40 {
        w.today = start.add(d);
        recruiting::intents_day(&mut w);
    }
    let day = w.today;
    for (k, &i) in [a, b].iter().enumerate() {
        let entered = w.people[i].cal.portal.expect("far over his bar, he goes").entered;
        let l = stay_seen::left_of(&w, ids[k], p, day).expect("his read is kept");
        assert_eq!((l.date, l.gone, l.program), (entered, stay_seen::Gone::Chose, p));
        assert!(SET_WORDS.contains(&l.word().unwrap()), "he asked to see you: {:?}", l.word());
        assert!(!l.keep.is_empty(), "your staff names what might have kept him: {}", l.line());
    }
    let la = stay_seen::left_of(&w, ids[0], p, day).unwrap();
    let lb = stay_seen::left_of(&w, ids[1], p, day).unwrap();
    assert!(la.kept().contains("trust") && !la.kept().contains("mood"), "{}", la.line());
    assert!(lb.kept().contains("mood") && !lb.kept().contains("trust"), "{}", lb.line());
    assert_ne!(la.line(), lb.line());
    assert!(la.line().starts_with("Your staff's read the day he decided: "), "{}", la.line());
    // Words only: no number in the line.
    assert!(!la.line().chars().any(|c| c.is_ascii_digit()), "{}", la.line());
    // It stays when he lands somewhere else and his portal row closes.
    w.people[a].cal.portal = None;
    w.people[a].college = None;
    assert!(stay_seen::left_of(&w, ids[0], p, w.today.add(30)).is_some());
}

/// Where nothing of yours would have changed it, the line says so.
#[test]
fn a_graduate_or_a_man_sent_on_reads_nothing_of_yours() {
    use stay_seen::{Gone, Left};
    let at = |gone| Left { id: 1, program: 0, date: crate::calendar::Date(0), gone, word: None, keep: vec![] };
    assert_eq!(at(Gone::LastYear).line(), "Nothing of yours: he wanted his last year somewhere else.");
    assert_eq!(at(Gone::LevelUp).line(), "Nothing of yours: he wanted to play a level up.");
    assert_eq!(at(Gone::Sent).line(), "Nothing to keep: the program sent him on.");
    assert_eq!(at(Gone::Chose).line(), "What might have kept him: nothing of yours, as your staff read it.");
    let l = Left { word: Some(1), keep: vec![0, 2], ..at(Gone::Chose) };
    assert_eq!(
        l.line(),
        "Your staff's read the day he decided: leaning out. What might have kept him: a word on his role next fall, or lifting his mood."
    );
}
