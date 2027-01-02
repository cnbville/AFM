//! Whose each talk is, all year (`folk::calm`), and the rooms' word in
//! October (`folk::drift`): the men who may leave are one page,
//! your staff takes what is theirs and tells you in a line, nobody loses
//! trust in you for waiting, and Full plays it as it was.

use super::portal_day::{id, open_window, opening_day};
use crate::world::folk::Team;
use crate::world::folk::calm::{self, Pace};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::{World, portal_day};

/// The portal's opening day in your first week, with nine men who want out.
fn first_week(pace: Pace) -> (World, Vec<usize>) {
    let (mut w, _, _) = opening_day(9);
    w.folk.mine.since = Some(w.today.add(-3));
    calm::set(&mut w, pace);
    assert_eq!(calm::month(&w), pace == Pace::Calm);
    open_window(&mut w);
    let asked = portal_day::asked(&w);
    assert_eq!(asked.len(), 9, "all nine asked, whatever the switch says");
    (w, asked)
}

fn pages(w: &World) -> Vec<Scene> {
    w.folk.scenes.iter().filter(|s| calm::is_page(s) && !s.done).cloned().collect()
}

/// The talks about leaving that stop your day.
fn stopping(w: &World) -> usize {
    w.folk.scenes.iter().filter(|s| portal_day::is_asked(s) && s.stops && !s.done).count()
}

#[test]
fn nine_men_who_may_leave_are_one_page() {
    let (full, _) = first_week(Pace::Full);
    assert_eq!((stopping(&full), pages(&full).len()), (9, 0), "Full: a meeting a man, as before");
    let (w, asked) = first_week(Pace::Calm);
    assert_eq!(stopping(&w), 0, "Calm: none of them stops the day on his own");
    let page = pages(&w);
    assert_eq!(page.len(), 1);
    assert!(page[0].stops && page[0].date == w.today, "and the page does, the same day");
    let men = calm::men(&w, &page[0]);
    // Every man is on it, best first, and he decides on the day he would.
    assert_eq!(men.iter().map(|m| m.id).collect::<Vec<_>>(), asked.iter().map(|&i| id(&w, i)).collect::<Vec<_>>());
    assert!(men.iter().all(|m| m.asked.is_some() && !m.yours));
    let see = men.iter().filter(|m| m.see).count();
    assert_eq!(see, calm::SEE_YOURSELF, "six of them play; your staff would have you see five");
    assert!(men[..see].iter().all(|m| m.see), "the ones who mean most");
}

#[test]
fn you_see_two_let_one_go_and_the_coaches_have_the_rest() {
    let (mut w, asked) = first_week(Pace::Calm);
    let page = pages(&w)[0].id;
    let ids: Vec<u32> = asked.iter().map(|&i| id(&w, i)).collect();
    let trust: Vec<f32> = asked.iter().map(|&i| w.people[i].trust).collect();
    assert!(calm::decide(&mut w, page, &[ids[0]], &[ids[0]]).is_err(), "see him or let him go, not both");
    assert!(calm::decide(&mut w, page, &[u32::MAX], &[]).is_err(), "only men on the list");
    let say = calm::decide(&mut w, page, &ids[..2], &ids[8..]).unwrap();
    assert!(say.contains("You see 2 men yourself") && say.contains("The position coaches have 6 men"), "{say}");
    assert_eq!(stopping(&w), 2, "the two you picked stop the day");
    assert!(portal_day::talk_of(&w, ids[8]).is_none(), "the one you let go has no talk");
    assert!(calm::decide(&mut w, page, &[], &[]).is_err(), "a page is answered once");
    // Their coaches hold the other six on their days, and each is a line.
    let theirs: Vec<u32> = w.folk.scenes.iter().filter(|s| s.with_staff && !s.done).map(|s| s.id).collect();
    assert_eq!(theirs.len(), 6);
    for s in theirs {
        scene::hand(&mut w, s).unwrap();
    }
    assert_eq!(w.folk.calm.settled.len(), 6, "{:?}", w.folk.calm.settled);
    for (k, &i) in asked.iter().enumerate() {
        assert!(w.people[i].trust >= trust[k], "{} lost trust in you for waiting", w.people[i].name);
    }
}

#[test]
fn the_switch_turns_any_day() {
    let (mut w, _) = first_week(Pace::Calm);
    calm::set(&mut w, Pace::Full);
    assert_eq!((stopping(&w), pages(&w).len()), (9, 0), "each has his meeting with you again");
    calm::set(&mut w, Pace::Calm);
    assert_eq!((stopping(&w), pages(&w).len()), (0, 1));
}

#[test]
fn the_month_ends_and_the_wait_costs_again() {
    let (mut w, _, room) = opening_day(1);
    let calm_man = room[0];
    w.people[calm_man].cal.lean = 0.0;
    w.folk.mine.since = Some(w.today.add(-3));
    calm::set(&mut w, Pace::Calm);
    let since = w.folk.mine.since.unwrap();
    assert_eq!(calm::last_day(&w), Some(since.add(calm::MONTH - 1)));
    assert_eq!(calm::waiting_cost(&w, 0.1), 0.0);
    w.today = since.add(calm::MONTH);
    assert!(!calm::month(&w));
    assert_eq!(calm::waiting_cost(&w, 0.1), 0.1);
    // A family's call is his position coach's in the month and after it: the
    // owner rule runs all year (delegation step 3).
    for day in [0, calm::MONTH, 200] {
        w.today = since.add(day);
        assert!(calm::on(&w));
        let mut s = Scene::new(Kind::ParentCall, w.today, "His family calls");
        s.team = Team::seat(&w);
        s.a = id(&w, calm_man) as u64;
        assert!(staffed(&mut w, s), "day {day}");
    }
}

#[test]
fn other_seats_have_no_calm_month() {
    let mut w = super::legacy::seat("nfl");
    w.folk.mine.since = Some(w.today);
    calm::set(&mut w, Pace::Calm);
    assert!(!calm::month(&w) && calm::last_day(&w).is_none());
}

/// Calm after the first month, in a room of men who aren't leaving.
fn after_the_month(n: usize) -> (World, usize, Vec<usize>) {
    let (mut w, p, room) = opening_day(n);
    for &i in &room {
        w.people[i].cal.lean = 0.0;
    }
    w.folk.mine.since = Some(w.today.add(-200));
    calm::set(&mut w, Pace::Calm);
    assert!(calm::on(&w) && !calm::month(&w));
    (w, p, room)
}

/// Files `s` for your team today; whether your staff has it.
fn staffed(w: &mut World, mut s: Scene) -> bool {
    s.team = Team::seat(w);
    let id = scene::add_taken(w, s);
    w.folk.scenes.iter().find(|s| s.id == id).unwrap().with_staff
}

fn his(kind: Kind, w: &World, i: usize) -> Scene {
    let mut s = Scene::new(kind, w.today, "A word");
    s.a = id(w, i) as u64;
    s.stops = true;
    s
}

#[test]
fn a_talk_climbs_to_you_when_it_has_grown_past_his_coach() {
    use crate::world::folk::talks::{Promise, PromiseKind, PromiseTo, Subject, Topic};
    let (mut w, _, room) = after_the_month(3);
    let word = |w: &World, i: usize| Scene {
        his_ask: true,
        b: Topic::Subject(Subject::Role).code(),
        ..his(Kind::OneOnOne, w, i)
    };
    let call = |w: &World, i: usize| his(Kind::ParentCall, w, i);
    let (a, b, c) = (room[0], room[1], room[2]);
    let (s, t) = (word(&w, a), call(&w, a));
    assert!(staffed(&mut w, s) && staffed(&mut w, t), "his snaps, and his family about them: his coach's");
    // You gave him your own word.
    let made = w.today;
    let to = PromiseTo::Player(id(&w, b));
    w.folk.promises.push(Promise { made, due: made.add(90), ..Promise::blank(to, PromiseKind::Snaps) });
    let s = word(&w, b);
    assert!(!staffed(&mut w, s), "you promised him something yourself");
    // His coach had told you he is drifting.
    w.folk.calm.drift.rooms = Some(made.add(-30));
    w.folk.calm.drift.warned.push(crate::world::folk::drift::Warned { on: made.add(-30), id: id(&w, c), coach: 0 });
    let (s, t) = (word(&w, c), call(&w, c));
    assert!(calm::may_leave(&w, id(&w, c)) && !calm::may_leave(&w, id(&w, a)));
    assert!(!staffed(&mut w, s) && !staffed(&mut w, t), "he may leave");
    // With the switch on Full each is yours.
    calm::set(&mut w, Pace::Full);
    let s = word(&w, a);
    assert!(!staffed(&mut w, s));
}

#[test]
fn the_rule_book_answers_what_costs_no_snap() {
    use crate::world::folk::rules::{self, RuleKind};
    let (mut w, _, room) = after_the_month(1);
    let mut both = [0; 2];
    for (k, &kind) in RuleKind::ALL.iter().enumerate() {
        for prior in 0..4 {
            let s = Scene { b: k as u64, c: prior as i64, team: Team::seat(&w), ..his(Kind::Discipline, &w, room[0]) };
            let book = rules::by_the_book(&w, &s);
            both[book as usize] += 1;
            assert_eq!(staffed(&mut w, s), book, "{kind:?} {prior}");
        }
    }
    assert!(both[0] > 0 && both[1] > 0, "some breaks are a talk or running, some cost him snaps: {both:?}");
    let s = Scene { b: crate::world::folk::arrests::ARREST, ..his(Kind::Discipline, &w, room[0]) };
    assert!(!staffed(&mut w, s), "an arrest is always yours");
}

#[test]
fn a_story_you_look_on_at_is_the_offices() {
    let (mut w, _, room) = after_the_month(1);
    let s = his(Kind::Story, &w, room[0]);
    assert!(!staffed(&mut w, s), "one the board doesn't know as somebody else's is yours");
    for k in [Kind::Family, Kind::StaffMeeting, Kind::Leaders, Kind::BossMeeting] {
        let s = his(k, &w, room[0]);
        assert!(!staffed(&mut w, s), "{k:?} is always yours");
    }
}

#[test]
fn a_good_coach_names_the_man_who_drifts_and_a_weak_one_says_he_is_fine() {
    use crate::world::folk::drift;
    let (mut w, p, room) = after_the_month(8);
    // One room of eight under one coach: one of them wants out.
    for &i in &room {
        w.people[i].player.position = crate::positions::Position::LB;
        w.people[i].cal.lean = 0.02;
    }
    w.people[room[0]].cal.lean = 0.9;
    let c = drift::survey(&w, p).first().expect("a coach over the room").coach;
    let seen = |w: &mut World, rel: f64| {
        w.coaches[c].ratings_mut().unwrap().relationships = rel;
        let v = drift::survey(w, p);
        let him = v.iter().find(|r| r.i == room[0]).unwrap();
        (him.lean, him.clarity, him.seen)
    };
    let (weak, good) = (seen(&mut w, 2.0), seen(&mut w, 19.0));
    assert!(good.1 > weak.1 + 0.2, "a coach who is good with people reads him better: {weak:?} {good:?}");
    assert_eq!(good.0, weak.0, "what he feels is the same");
    drift::rooms(&mut w);
    let warned = drift::warned(&w, id(&w, room[0])).is_some();
    assert_eq!(warned, good.2 >= drift::WARN, "{good:?}");
    assert!(warned, "the good coach names him: {good:?}");
    let told = drift::told(&w, id(&w, room[0])).unwrap();
    assert!(told.contains("warned you on"), "{told}");
    let fine = room.iter().find(|&&i| drift::warned(&w, id(&w, i)).is_none()).unwrap();
    let told = drift::told(&w, id(&w, *fine)).unwrap();
    assert!(told.contains("that he was fine"), "{told}");
    // Nobody is named twice.
    let n = w.folk.calm.drift.warned.len();
    let d = w.today.add(7);
    w.today = d;
    drift::monday(&mut w, d);
    let ids: std::collections::BTreeSet<u32> = w.folk.calm.drift.warned.iter().map(|x| x.id).collect();
    assert_eq!(ids.len(), w.folk.calm.drift.warned.len());
    assert!(ids.len() >= n);
    // By the next spring it is old news.
    w.today = d.add(200);
    assert!(drift::warned(&w, id(&w, room[0])).is_none());
}
