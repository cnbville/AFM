//! Sending a coach with orders (delegation step 5, `docs/design/
//! delegation.md`): he keeps to your limit and your promises, nothing is
//! agreed before your Yes, a No leaves him one more try, and what goes
//! wrong goes wrong the way the spec says (`front_office/errands.rs`).

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::coach::Skill;
use crate::world::front_office::college as fc;
use crate::world::front_office::errands::{self as er, Answer, Errand, Goal, How, Kind, Order, State, Who, Word};
use crate::world::{Stage, World, clock, dealing, recruiting, ten};

/// Your program and `n` seniors of the class signing next, each with your
/// offer out, in the NIL years.
fn class(n: usize) -> (World, usize, Vec<u32>) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    // The desk shares out what the old staff left first; then there is money.
    fc::ready(&mut w);
    w.programs[mine].collective.budget = 30.0e6;
    w.programs[mine].collective.school = 20.0e6;
    let next = recruiting::next_class(&w);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    let ids: Vec<u32> = kids.iter().map(|&i| w.people[i].player.id).collect();
    for (&i, &id) in kids.iter().zip(&ids) {
        w.people[i].class_of = next;
        fc::add(&mut w, id).unwrap();
        fc::offer(&mut w, id).unwrap();
    }
    (w, mine, ids)
}

fn at(w: &World, id: u32) -> usize {
    w.people.iter().position(|p| p.player.id == id).unwrap()
}

/// One of the other coaches as good (or poor) as this with people and money.
fn set(w: &mut World, c: usize, n: f64) {
    let Skill::His(r) = &mut w.coaches[c].skill else { panic!("one of the other coaches") };
    (r.recruiting, r.relationships) = (n, n);
}

fn last(w: &World) -> Errand {
    w.front_office.errands.list.last().unwrap().clone()
}

/// He goes, and is back with what he found.
fn goes(w: &mut World, id: u32, order: Order) -> Errand {
    er::send(w, id, order).unwrap();
    back(w)
}

fn back(w: &mut World) -> Errand {
    let e = last(w);
    assert_eq!(e.state, State::Out);
    er::step_at(w, e.back.0, e.back.1);
    last(w)
}

fn order(w: &World, id: u32, goal: Goal, limit: Option<f64>, may: &[Word]) -> Order {
    let s = er::sheet(w, id).unwrap();
    let how = s.hows.iter().find(|h| h.1.is_ok()).unwrap().0;
    Order { coach: s.coaches[0].coach, goal, how, limit, may: may.to_vec(), walk: false }
}

fn committed(w: &World, mine: usize, id: u32) -> bool {
    w.people[at(w, id)].cal.commit.is_some_and(|c| c.0 == mine)
}

#[test]
fn nothing_is_agreed_before_your_yes_and_he_keeps_to_your_orders() {
    let (mut w, mine, ids) = class(60);
    let (mut deals, mut overs, mut extra) = (0, 0, 0);
    for &id in &ids {
        let Ok(s) = er::sheet(&w, id) else { continue };
        assert_eq!(s.who, Who::Recruit);
        assert!(!s.coaches.is_empty() && s.coaches.iter().all(|c| !c.role.is_empty()));
        if s.goals[0].1.is_some() {
            continue;
        }
        let m = s.money.expect("the NIL years");
        assert!(m.usual >= m.now && m.room.is_none_or(|r| m.usual <= r + 1.0), "{m:?}");
        // Nothing ticked means nothing promised.
        let before = fc::numbers(&w, id);
        let o = order(&w, id, Goal::Commit, Some(m.usual), &[]);
        let e = goes(&mut w, id, o);
        assert!(!committed(&w, mine, id), "no coach says yes for you");
        assert_eq!(fc::numbers(&w, id), before, "no money moves before your yes");
        assert!(er::sheet(&w, id).is_err() || e.state == State::Done, "one talk at a time");
        let Some(t) = e.text.clone() else {
            assert!(!e.outcome.is_empty());
            continue;
        };
        assert!(t.body.ends_with("OK?") || e.hard, "{}", t.body);
        match t.kind {
            Kind::Deal => {
                deals += 1;
                assert!(t.money.unwrap_or(0.0) <= m.usual + 0.5, "past your limit: {t:?}");
                // What you didn't tick is named as yours to promise.
                assert_eq!(t.extra, t.terms, "{t:?}");
                extra += usize::from(!t.extra.is_empty());
                if t.told.is_none() {
                    let words = er::answer(&mut w, e.id, Answer::Yes).unwrap();
                    assert!(committed(&w, mine, id), "{words}");
                    if let Some(n) = t.money {
                        let (a, b) = fc::numbers(&w, id);
                        assert!((a.unwrap_or(0.0) + b.unwrap_or(0.0) - n).abs() < 1.0);
                    }
                    assert_eq!(last(&w).state, State::Done);
                }
            }
            Kind::Over => {
                overs += 1;
                assert!(t.money.unwrap() > m.usual, "{t:?}");
            }
            Kind::Told | Kind::Heard => panic!("he asks about it only after your yes"),
        }
        if last(&w).state == State::Waiting {
            er::bring_home(&mut w, e.id).unwrap();
        }
    }
    eprintln!("deals {deals} overs {overs} with a promise of yours {extra}");
    assert!(deals > 0 && deals + overs > 5, "{deals} {overs}");
}

#[test]
fn a_no_leaves_him_one_more_try_and_walking_away_sends_no_text() {
    let (mut w, mine, ids) = class(60);
    let (mut again, mut walked) = (0, 0);
    for &id in &ids {
        let Ok(s) = er::sheet(&w, id) else { continue };
        if s.goals[0].1.is_some() {
            continue;
        }
        let o = order(&w, id, Goal::Commit, None, &[]);
        let e = goes(&mut w, id, o);
        if e.text.as_ref().is_none_or(|t| t.kind != Kind::Over) {
            er::all_home(&mut w);
            continue;
        }
        let first = e.text.clone().unwrap().money.unwrap();
        assert!(er::answer(&mut w, e.id, Answer::Back).is_err(), "he goes back only after a No");
        if e.hard {
            // He pushed too hard: a No ends it, and nobody gets through.
            er::answer(&mut w, e.id, Answer::No).unwrap();
            assert_eq!(last(&w).state, State::Done);
            assert!(er::blocked(&w, id).unwrap().contains("isn't picking up"));
            continue;
        }
        er::answer(&mut w, e.id, Answer::No).unwrap();
        assert!(last(&w).declined && last(&w).state == State::Waiting);
        er::answer(&mut w, e.id, Answer::Back).unwrap();
        let e = back(&mut w);
        assert_eq!(e.trip, 2);
        if let Some(t) = &e.text {
            assert!(t.money.unwrap_or(0.0) <= first + 1.0, "the second try never costs more: {t:?} {first}");
            er::answer(&mut w, e.id, Answer::No).unwrap();
            assert_eq!(last(&w).state, State::Done, "there is no third try");
        }
        assert!(!committed(&w, mine, id));
        again += 1;
    }
    // The same order with "walk away": he comes home without asking.
    let (mut w, _, ids) = class(20);
    for &id in &ids {
        let Some(s) = er::sheet(&w, id).ok().filter(|s| s.goals[0].1.is_none()) else { continue };
        let o = Order { walk: true, ..order(&w, id, Goal::Commit, None, &[]) };
        assert!(s.coaches.iter().any(|c| c.coach == o.coach));
        let e = goes(&mut w, id, o);
        walked += usize::from(e.state == State::Done && e.outcome.contains("walked away"));
        assert!(e.text.is_none_or(|t| t.kind == Kind::Deal));
        er::all_home(&mut w);
    }
    eprintln!("again {again} walked {walked}");
    assert!(again > 0 && walked > 0);
}

/// A starter of yours with a year left who will stay for his price.
fn starter(w: &mut World, mine: usize) -> u32 {
    w.add_class_aged(19);
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].player.age == 19)
        .max_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()).then(b.cmp(&a)))
        .unwrap();
    let year = w.year;
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(mine);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Starter);
    q.cal.lean = 0.0;
    q.nil_income = 400_000.0;
    q.brand = 0.0;
    w.programs[mine].roster.push(i);
    w.programs[mine].collective.budget = 30.0e6;
    w.programs[mine].collective.school = 20.0e6;
    let id = w.people[i].player.id;
    // The desk shares the pot out first; he plays for nothing today.
    fc::fill_deals(w);
    w.programs[mine].collective.budget = 60.0e6;
    fc::put_deal(w, id, Some(0.0), None).unwrap();
    id
}

#[test]
fn your_number_times_his_sets_what_your_own_player_costs() {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let id = starter(&mut w, mine);
    let (i, me) = (at(&w, id), w.career.as_ref().unwrap().coach);
    let c = er::sheet(&w, id).unwrap().coaches[0].coach;
    let room = er::sheet(&w, id).unwrap().money.unwrap().room.unwrap_or(5.0e6);
    let mut paid = |you: f64, his: f64| {
        w.coaches[me].ten_mut().unwrap().negotiation = you;
        set(&mut w, c, his);
        // A talk off the same start each time: nothing he heard before.
        let (folk, desk, cal) = (w.folk.clone(), w.front_office.clone(), w.people[i].cal.clone());
        let trust = (w.people[i].trust, w.people[i].trust_in);
        let o = Order { coach: c, goal: Goal::Keep, how: How::Here, limit: Some(room), may: Vec::new(), walk: false };
        let e = goes(&mut w, id, o);
        (w.folk, w.front_office, w.people[i].cal) = (folk, desk, cal);
        (w.people[i].trust, w.people[i].trust_in) = trust;
        e.text.and_then(|t| t.money).unwrap_or_else(|| panic!("no deal: {}", e.outcome))
    };
    let (best, mid, worst) = (paid(18.0, 18.0), paid(18.0, 6.0), paid(5.0, 3.0));
    eprintln!("18x18 {best} 18x6 {mid} 5x3 {worst}");
    assert!(best < mid && mid <= worst, "{best} {mid} {worst}");
}

#[test]
fn a_struck_price_stands_with_its_money_and_your_own_number_everywhere_else() {
    let (mut w, mine, ids) = class(60);
    let me = w.career.as_ref().unwrap().coach;
    w.coaches[me].ten_mut().unwrap().negotiation = 16.0;
    for &id in &ids {
        let i = at(&w, id);
        assert_eq!(dealing::said(&w, mine, i), ten::said(&w, mine), "nobody went to him yet");
        let Some(m) = er::sheet(&w, id).ok().filter(|s| s.goals[0].1.is_none()).and_then(|s| s.money) else { continue };
        let o = order(&w, id, Goal::Commit, m.room.or(Some(3.0 * m.usual)), &[Word::Visit]);
        let e = goes(&mut w, id, o);
        assert_eq!(dealing::said(&w, mine, i), ten::said(&w, mine), "a talk leaves no price behind");
        let Some(t) = e.text.filter(|t| t.kind == Kind::Deal && t.told.is_none() && t.money.is_some()) else {
            er::all_home(&mut w);
            continue;
        };
        er::answer(&mut w, e.id, Answer::Yes).unwrap();
        // Your 16 and an ordinary assistant together win less than your 16
        // alone: the product replaces it.
        let struck = dealing::said(&w, mine, i);
        assert!(struck < ten::said(&w, mine) && struck > 0.9, "the pair's price: {t:?} {struck}");
        // You raise it yourself later: your own word counts again.
        fc::set_promise(&mut w, id, Some(t.money.unwrap() + 40_000.0), None).unwrap();
        assert_eq!(dealing::said(&w, mine, i), ten::said(&w, mine).max(struck));
        return;
    }
    panic!("no recruit took new money");
}

#[test]
fn continue_stops_on_his_text_and_a_save_keeps_it() {
    let (mut w, _, ids) = class(30);
    let id = *ids.iter().find(|&&id| er::sheet(&w, id).is_ok_and(|s| s.goals[0].1.is_none())).unwrap();
    let mut o = order(&w, id, Goal::Commit, None, &[]);
    o.walk = false;
    er::send(&mut w, id, o).unwrap();
    let due = last(&w).back;
    let mut n = 0;
    while last(&w).state == State::Out && n < 12 {
        clock::continue_until_needed(&mut w);
        n += 1;
    }
    let e = last(&w);
    assert!((w.today, w.played) >= due && w.today.days_to(due.0).abs() <= 1, "{:?} {:?}", w.today, due);
    let bytes = rmp_serde::to_vec_named(&w).unwrap();
    let w2 = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(format!("{:?}", last(&w2)), format!("{e:?}"));
    if e.state == State::Waiting {
        let when = (w.today, w.played);
        // Unanswered for three days, he comes home.
        er::step_at(&mut w, when.0.add(er::TEXT_DAYS), crate::world::clock::hour::OFFICE);
        assert_eq!(last(&w).state, State::Done);
    }
}

#[test]
fn a_coach_tells_him_too_much_and_you_back_it_or_correct_it() {
    let (mut w, _, ids) = class(120);
    let c = er::sheet(&w, *ids.iter().find(|&&id| er::sheet(&w, id).is_ok()).unwrap()).unwrap().coaches[0].coach;
    set(&mut w, c, 1.0);
    w.coaches[c].personality.ambition = 20.0;
    let (mut backed, mut righted) = (0, 0);
    // A call a day to each of them, until both have happened.
    for _ in 0..8 {
        w.today = w.today.add(1);
        for &id in &ids {
            if backed > 0 && righted > 0 {
                return;
            }
            let Some(m) = er::sheet(&w, id).ok().filter(|s| s.goals[0].1.is_none()).and_then(|s| s.money) else {
                continue;
            };
            let o = Order { coach: c, ..order(&w, id, Goal::Commit, m.room.or(Some(m.usual)), &[]) };
            let e = goes(&mut w, id, o);
            if e.text.as_ref().is_some_and(|t| t.told.is_some()) {
                er::answer(&mut w, e.id, Answer::Yes).unwrap();
                let t = last(&w).text.unwrap();
                assert_eq!(t.kind, Kind::Told);
                assert!(t.body.starts_with("Coach, Coach ") && t.body.contains("a real role"), "{}", t.body);
                assert!(er::answer(&mut w, e.id, Answer::Back).is_err());
                if backed <= righted {
                    er::answer(&mut w, e.id, Answer::Stand).unwrap();
                    backed += 1;
                } else {
                    let words = er::answer(&mut w, e.id, Answer::Correct).unwrap();
                    assert!(!words.is_empty());
                    righted += 1;
                }
            }
            er::all_home(&mut w);
            w.front_office.errands.cold.clear();
        }
    }
    panic!("backed {backed} righted {righted}");
}

/// A world from before coaches could be sent opens with none out.
#[test]
fn an_old_save_has_nobody_out() {
    let e: er::Errands =
        crate::save::from_bytes(&rmp_serde::to_vec_named(&std::collections::BTreeMap::<String, u32>::new()).unwrap())
            .unwrap();
    assert!(e.list.is_empty() && e.struck.is_empty() && e.cold.is_empty());
}
