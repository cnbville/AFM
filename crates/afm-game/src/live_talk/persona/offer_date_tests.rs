//! A day in a recruit's talk, on the fake (`docs/design/exploding-offers.md`,
//! "In a talk"): you tell him when you need his answer, he answers for that
//! day and not for tonight, and the date waits on your confirm; a bigger
//! number or a first offer can carry the day; when he asked for more time
//! you give it or hold him to the day; and the days other schools gave him
//! are on his card and known to you once you've talked.

use afm_engine::calendar::text::iso;
use afm_engine::calendar::{Date, date_words};
use afm_engine::world::World;
use afm_engine::world::background::Decider;
use afm_engine::world::deadlines::{Deadline, Ends, State, yours};
use afm_engine::world::folk::scene::Kind;
use afm_engine::world::front_office::college as fc;
use serde_json::{Value, json};

use super::super::voice::VOICE;
use super::offer_flow_tests::{candidates, talk_with, world};
use super::recruit_tests::{act, ear, ok, say};
use crate::Game;

/// "By the 14th" as the ear gives it.
fn by_act(d: Date) -> Value {
    let mut a = act("deadline", "", "", "");
    a["date"] = json!(iso(d));
    a["when"] = json!(iso(d));
    a
}

fn money_act(m: f64) -> Value {
    let mut a = act("offer", "", "", "");
    a["deal"] = json!("Nil");
    a["words"] = json!("a bigger number in NIL");
    a["gives"] = json!([{ "give": "money", "number": m, "who": "" }]);
    a
}

fn card(f: &afm_ai::Fake) -> String {
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

/// Whether he holds your offer.
fn holds(w: &World, id: u32) -> bool {
    w.front_office.college.board.iter().any(|t| t.id == id && t.offered.is_some() && t.pulled.is_none())
}

/// The card on the table that waits on your confirm and names `what`.
fn waiting(v: &Value, what: &str) -> Value {
    v["confirm"]
        .as_array()
        .and_then(|c| c.iter().find(|c| c["text"].as_str().is_some_and(|t| t.contains(what))))
        .cloned()
        .unwrap_or_else(|| panic!("a card that says {what:?}: {v}"))
}

fn confirm(g: &mut Game, c: &Value) -> Value {
    ok(g, c["cmd"].as_str().unwrap(), c["args"].clone())
}

/// A senior who can commit to a date, with a rival's offer and yours: his
/// place, his id and the least money that would lead his list and commit
/// him today.
fn senior(w: &mut World, mine: usize) -> (usize, u32, f64, f64) {
    let found = candidates(w, mine, Some(Decider::Himself));
    let (i, n) = found
        .into_iter()
        .find(|(i, _)| yours::set_rule(w, w.people[*i].player.id).is_ok())
        .expect("a senior whose offer can carry a day");
    (i, w.people[i].player.id, n.lead, n.commit)
}

fn a_day(w: &World) -> Date {
    w.today.add(9).min(yours::last_day(w).add(-1))
}

#[test]
fn asked_to_commit_by_a_day_he_answers_for_that_day_and_it_waits_on_you() {
    let (mut w, mine) = world();
    let (i, id, _, _) = senior(&mut w, mine);
    let by = a_day(&w);
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "dated-place");
    let v = say(
        &mut g,
        &f,
        sid,
        "I'm holding your spot, but I need your answer by then.",
        ear(vec![act("request", "commit", "", ""), by_act(by)], vec![]),
    );
    assert_eq!(v["state"], "done", "{v}");
    assert!(v["heard"].as_str().unwrap().contains("a date on his place"), "{}", v["heard"]);
    let said = card(&f);
    assert!(said.contains(&format!("The coach needs an answer by {}", date_words(by))), "{said}");
    assert!(!said.contains("He won't do that.") && !said.contains("wasn't planning to commit"), "{said}");
    assert!(yours::open(g.world.as_ref().unwrap(), id).is_none(), "nothing is set before your confirm");
    let c = waiting(&v, "until");
    assert!(c["text"].as_str().unwrap().contains("Without his word by then"), "it says what it costs: {c}");
    confirm(&mut g, &c);
    let w = g.world.as_ref().unwrap();
    let x = yours::open(w, id).expect("his date runs");
    assert_eq!((x.by, x.ends, x.prog), (by, Ends::Place, mine));
    // Said again, he knows the day; nothing new waits on you.
    let v = say(&mut g, &f, sid, "Remember, I need it by then.", ear(vec![by_act(by)], vec![]));
    assert!(card(&f).contains("He knows the day you gave him"), "{}", card(&f));
    assert!(v["confirm"].as_array().is_none_or(|c| c.is_empty()), "{v}");
}

#[test]
fn a_bigger_number_good_until_a_day_is_one_card_and_goes_back_after_it() {
    let (mut w, mine) = world();
    let (i, id, lead, commit) = senior(&mut w, mine);
    let by = a_day(&w);
    let m = (lead + 0.2 * (commit - lead)).round();
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "dated-money");
    let v = say(&mut g, &f, sid, "That number is good until then.", ear(vec![money_act(m), by_act(by)], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    assert!(v["heard"].as_str().unwrap().contains("a bigger number, good until"), "{}", v["heard"]);
    assert!(card(&f).contains("What the coach adds is good until"), "{}", card(&f));
    let cards = v["confirm"].as_array().unwrap();
    assert_eq!(cards.len(), 1, "the number and its day are one card: {v}");
    let c = waiting(&v, "until");
    confirm(&mut g, &c);
    let w = g.world.as_mut().unwrap();
    assert_eq!(fc::numbers(w, id).0, Some(m), "the number is his today");
    let x = *yours::open(w, id).expect("his date runs");
    assert!(x.is_extra(), "{x:?}");
    let Ends::Extra(e) = x.ends else { unreachable!() };
    assert_eq!(e.back, Some((None, None)), "and what he had before comes back after it");
}

#[test]
fn a_first_offer_with_a_day_is_his_until_then() {
    let (mut w, mine) = world();
    let (i, id, _, _) = senior(&mut w, mine);
    // The same senior before your offer.
    let desk = &mut w.front_office.college.board;
    let t = desk.iter_mut().find(|t| t.id == id).unwrap();
    t.offered = None;
    w.people[i].cal.offers.retain(|&j| j != mine);
    w.people[i].cal.early_offers.retain(|o| o.0 != mine);
    assert!(!holds(&w, id));
    let by = a_day(&w);
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "dated-first");
    let mut offer = act("offer", "", "", "");
    offer["deal"] = json!("Scholarship");
    offer["words"] = json!("a full scholarship");
    offer["gives"] = json!([{ "give": "scholarship", "number": 0, "who": "" }]);
    let v = say(&mut g, &f, sid, "We want you, and it's yours until then.", ear(vec![offer, by_act(by)], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    let Some(c) = v["confirm"].as_array().and_then(|c| c.first()).cloned() else {
        panic!("the offer waits on your confirm: {v} {}", card(&f));
    };
    assert!(c["text"].as_str().unwrap().contains(&format!("It's his until {}", date_words(by))), "{c}");
    confirm(&mut g, &c);
    let w = g.world.as_ref().unwrap();
    assert!(holds(w, id), "he holds your offer");
    let x = yours::open(w, id).expect("with its day on it");
    assert_eq!((x.by, x.ends), (by, Ends::Place));
}

#[test]
fn he_asked_for_more_time_and_you_answer_him_in_the_talk() {
    let (mut w, mine) = world();
    let (i, id, _, _) = senior(&mut w, mine);
    let by = w.today.add(6);
    let asked = |w: &mut World| {
        yours::set(w, id, by, yours::Ask::Place).unwrap();
        let (d, k) = (w.today, w.deadlines.dates.iter().position(|x| x.id == id && x.open()).unwrap());
        w.deadlines.dates[k].asked = Some(d);
    };
    asked(&mut w);
    let to = by.add(5);
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "dated-time");
    assert!(yours::waits(g.world.as_ref().unwrap(), yours::open(g.world.as_ref().unwrap(), id).unwrap()));
    // The same day again: it stands.
    let v = say(&mut g, &f, sid, "No, I need it by then.", ear(vec![by_act(by)], vec![]));
    assert!(v["heard"].as_str().unwrap().contains("the date stands"), "{}", v["heard"]);
    let hold = waiting(&v, "Hold");
    // A later one: the time he asked for.
    let v = say(&mut g, &f, sid, "Fine, take until then.", ear(vec![by_act(to)], vec![]));
    assert!(v["heard"].as_str().unwrap().contains("more time, until"), "{}", v["heard"]);
    assert!(card(&f).contains("It's the time they asked you for"), "{}", card(&f));
    let give = waiting(&v, "instead?");
    confirm(&mut g, &give);
    let w = g.world.as_ref().unwrap();
    let x = yours::open(w, id).unwrap();
    assert_eq!((x.by, x.more), (to, 1), "he has the time");
    assert!(!yours::waits(w, x), "and nothing waits on you");
    let _ = hold;
}

#[test]
fn other_schools_days_are_on_his_mind_and_you_know_them_after_the_talk() {
    let (mut w, mine) = world();
    let (i, id, _, _) = senior(&mut w, mine);
    let rival = *w.people[i].cal.offers.iter().find(|&&j| j != mine).expect("a rival's offer");
    let by = w.today.add(8);
    let x = Deadline {
        id,
        prog: rival,
        coach: w.programs[rival].head_coach.map_or(0, |c| w.coaches[c].id as u32),
        set: w.today,
        by,
        ends: Ends::Place,
        state: State::Open,
        answers: by,
        more: 0,
        asked: None,
        stands: false,
        left: 1,
        soft: 0.0,
        known: false,
        next: None,
    };
    w.deadlines.dates.push(x);
    w.deadlines.dates.sort_by_key(|x| (x.id, x.prog, x.set));
    let school = w.program_name(rival).to_string();
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "dated-rival");
    assert!(yours::rivals(g.world.as_ref().unwrap(), id).next().is_none(), "nobody told you yet");
    say(&mut g, &f, sid, "How is your recruitment going?", ear(vec![act("question", "", "", "")], vec![]));
    let said = card(&f);
    assert!(said.contains(&format!("{school} gave you until")), "{said}");
    let w = g.world.as_ref().unwrap();
    assert!(yours::rivals(w, id).any(|x| x.prog == rival && x.by == by), "you know it now");
}
