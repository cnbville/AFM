//! A talk that ends a meeting (thread "Let talking end meetings cleanly"):
//! a goodbye, typed or the Wrap it up button, ends a boss or staff meeting
//! or one of the older meetings with no cost for leaving; what you didn't
//! argue stands; End always closes the talk, and a decision it leaves open
//! that the world still waits on moves to its own screen with a line in
//! your inbox (talk replies item 12). A decision you make in the talk is
//! the meeting's own answer (thread "Fix 'still your call' staff
//! reminders"), and an interview holds none.

use afm_engine::world::folk::persona::office::asks;
use afm_engine::world::folk::persona::talk::store;
use afm_engine::world::folk::persona::{makeup, meetings};
use afm_engine::world::folk::rules::{RuleKind, Violation};
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{Team, boss, facts};
use serde_json::json;

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, finish, game, ok, say, scene_of, trust, voice};
use crate::Game;

fn meeting(g: &mut Game, kind: Kind, him: u32) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(kind, w.today, "A meeting");
    s.a = him as u64;
    s.stops = false;
    s.place = if kind == Kind::ParentCall { "On the phone".into() } else { "Your office".into() };
    let sid = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": sid }));
    sid
}

fn boss_meeting(g: &mut Game) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(Kind::BossFirst, w.today, "Meeting the athletic director");
    s.team = Team::seat(w);
    s.stops = false;
    s.place = "His office".into();
    let sid = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": sid }));
    sid
}

fn goodbye(g: &mut Game, f: &afm_ai::Fake, id: u32, words: &str, reply: &str) -> serde_json::Value {
    f.push(EAR, Ok(ear(vec![act("end", "", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice(reply, "")));
    let t = ok(g, "people_say", json!({ "id": id, "text": words }))["ticket"].as_u64().unwrap();
    let v = finish(g, t);
    // The line counts as said, and the page asks before it wraps up.
    assert!(!scene_of(g, id).done, "the goodbye alone doesn't close the talk");
    assert_eq!(ok(g, "people_scene", json!({ "id": id }))["talk"]["wrap_ask"], true);
    ok(g, "talk_wrap", json!({ "id": id }));
    v
}

#[test]
fn continue_keeps_the_talk_open_and_the_line_counts() {
    let (mut g, f, him) = game("wrap-continue", true);
    let f = f.unwrap();
    let id = meeting(&mut g, Kind::ParentCall, him);
    f.push(EAR, Ok(ear(vec![act("end", "", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("Alright, Coach.", "")));
    let t =
        ok(&mut g, "people_say", json!({ "id": id, "text": "Okay, that's all for now." }))["ticket"].as_u64().unwrap();
    assert_eq!(finish(&mut g, t)["state"], "done");
    let v = ok(&mut g, "people_scene", json!({ "id": id }));
    assert_eq!(v["talk"]["wrap_ask"], true, "{}", v["talk"]);
    assert!(scene_of(&g, id).lines.iter().any(|l| l.by == 1), "the line still counts as said");
    // Continue: the ask goes away and the talk is open as if it hadn't ended.
    let v = ok(&mut g, "talk_wrap", json!({ "id": id, "keep": true }));
    assert!(v["talk"].get("wrap_ask").is_none(), "{}", v["talk"]);
    assert!(!scene_of(&g, id).done);
    f.push(EAR, Ok(ear(vec![act("question", "", "Mood", "")], vec![], false)));
    f.push(VOICE, Ok(voice("Still worried, Coach.", "")));
    let t = ok(&mut g, "people_say", json!({ "id": id, "text": "How is he at home?" }))["ticket"].as_u64().unwrap();
    assert_eq!(finish(&mut g, t)["state"], "done");
    assert!(!scene_of(&g, id).done);
}

#[test]
fn saying_end_the_talk_is_no_question() {
    let (mut g, f, him) = game("wrap-explicit", true);
    let f = f.unwrap();
    let id = meeting(&mut g, Kind::ParentCall, him);
    f.push(EAR, Ok(ear(vec![act("end", "", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("Alright.", "")));
    let t = ok(&mut g, "people_say", json!({ "id": id, "text": "End the talk." }))["ticket"].as_u64().unwrap();
    assert_eq!(finish(&mut g, t)["state"], "done");
    assert!(scene_of(&g, id).done, "said outright, it ends");
}

#[test]
fn a_goodnight_ends_the_boss_meeting_with_no_cost_and_the_goals_stand() {
    let (mut g, f, _) = game("wrap-boss", true);
    let f = f.unwrap();
    let id = boss_meeting(&mut g);
    let team = Team::seat(g.world.as_ref().unwrap()).unwrap();
    let w = g.world.as_ref().unwrap();
    let goals = w.folk.goals.clone();
    assert!(!goals.is_empty() && !scene_of(&g, id).picks.is_empty(), "the goals are set, the chips are up");
    let t0 = boss::trust(w, team);
    let v = goodbye(&mut g, &f, id, "Goodnight Stephen", "Goodnight. Drive safe.");
    assert_eq!(v["state"], "done", "{v}");
    let s = scene_of(&g, id);
    assert!(s.done && s.handed.is_none() && s.picks.is_empty(), "{s:?}");
    assert!(s.outcome[0].starts_with("You wrapped it up"), "{:?}", s.outcome);
    let w = g.world.as_ref().unwrap();
    assert!((boss::trust(w, team) - t0).abs() < 1e-6, "leaving costs nothing");
    assert_eq!(format!("{:?}", w.folk.goals), format!("{goals:?}"), "the goals stand as set");
    assert!(store::open(w, id).is_none(), "the talk is closed");
}

#[test]
fn wrap_it_up_ends_a_parents_call_without_typing() {
    let (mut g, f, him) = game("wrap-button", true);
    let f = f.unwrap();
    let id = meeting(&mut g, Kind::ParentCall, him);
    let parent = meetings::parent(g.world.as_ref().unwrap(), him);
    f.push(EAR, Ok(ear(vec![act("question", "", "Mood", "")], vec![], false)));
    f.push(VOICE, Ok(voice("He's fine, Coach. Just worried.", "")));
    let t =
        ok(&mut g, "people_say", json!({ "id": id, "text": "How's he doing at home?" }))["ticket"].as_u64().unwrap();
    assert_eq!(finish(&mut g, t)["state"], "done");
    let p0 = makeup::trust(g.world.as_ref().unwrap(), parent);
    let s0 = trust(&g, him);
    let v = ok(&mut g, "talk_wrap", json!({ "id": id }));
    assert_eq!(v["done"], true, "{v}");
    assert!(scene_of(&g, id).handed.is_none());
    let w = g.world.as_ref().unwrap();
    assert_eq!(makeup::trust(w, parent), p0, "the parent's trust doesn't move for a goodbye");
    assert_eq!(trust(&g, him), s0, "nor his son's");
}

/// Every line of your inbox from today with this rule.
fn inbox(g: &Game, rule: &str) -> Vec<String> {
    let w = g.world.as_ref().unwrap();
    let today = w.today;
    w.calendar
        .events
        .range(today..today.add(1))
        .flat_map(|(_, evs)| evs.iter())
        .filter(|e| e.rule == rule)
        .map(|e| e.text.clone())
        .collect()
}

/// A rule break your staff caught: its meeting and its open case.
pub(super) fn rule_break(g: &mut Game, him: u32) -> u32 {
    let id = meeting(g, Kind::Discipline, him);
    let w = g.world.as_mut().unwrap();
    let today = w.today;
    w.folk.cases.push(Violation { id: him, kind: RuleKind::ALL[0], date: today, scene: id, prior: 0 });
    id
}

#[test]
fn end_without_a_ruling_closes_the_talk_and_you_see_him_again_tomorrow() {
    // Talk replies item 12 (Cain 2026-11-19: "When i confirm 'end' on a
    // talk it should close the convo entirely"). Until 2026-12-10 the ruling
    // then went to "your team rules", where none can be made, so the case
    // stayed open for good (and three such cases stop your staff from
    // catching any new break).
    let (mut g, f, him) = game("wrap-decide", true);
    let f = f.unwrap();
    let id = rule_break(&mut g, him);
    assert!(!scene_of(&g, id).picks.is_empty());
    assert_eq!(goodbye(&mut g, &f, id, "We'll talk about this tomorrow. Go home.", "Yes, Coach.")["state"], "done");
    let s = scene_of(&g, id);
    assert!(s.done && s.picks.is_empty(), "the talk is over and closed: {s:?}");
    assert!(s.outcome[0].contains("without a ruling"), "{:?}", s.outcome);
    assert!(store::open(g.world.as_ref().unwrap(), id).is_none(), "the talk is closed");
    assert!(inbox(&g, "people: decision").is_empty(), "no line sends you where no ruling can be made");
    let w = g.world.as_ref().unwrap();
    let next = w
        .folk
        .scenes
        .iter()
        .find(|x| x.kind == Kind::Discipline && x.id != id && x.a == him as u64)
        .expect("the ruling waits for a meeting of its own");
    assert_eq!((next.date, next.done), (w.today.add(1), false));
    assert_eq!(w.folk.cases.iter().map(|v| v.scene).collect::<Vec<_>>(), vec![next.id], "the case moved with it");
    assert!(g.call("people_say", &json!({ "id": id, "text": "One more thing." })).is_err());
}

#[test]
fn a_suspension_said_in_the_talk_is_the_meetings_own_ruling() {
    let (mut g, f, him) = game("wrap-rule", true);
    let f = f.unwrap();
    let id = rule_break(&mut g, him);
    f.push(EAR, Ok(ear(vec![act("decision", "suspended", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("Yes, Coach. I understand.", "")));
    let v = say(&mut g, id, "You're sitting the next game.");
    let before = scene_of(&g, id).lines.len();
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    let s = scene_of(&g, id);
    assert!(s.done, "the meeting ruled: {s:?}");
    assert!(s.lines[before..].iter().all(|l| l.by == 0), "the talk said it; no stock line is added: {:?}", s.lines);
    let w = g.world.as_ref().unwrap();
    assert!(w.folk.cases.is_empty(), "the case is closed");
    assert!(w.folk.rules.rulings.iter().any(|r| r.id == him), "the ruling is on the book");
    assert!(store::open(w, id).is_none(), "the talk closed with the meeting");
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
}

#[test]
fn ending_an_interview_owes_him_no_hire() {
    // Cain 2026-12-10: a red "Still your call after your talk with Malcolm
    // Finley: hiring him" read as a promise to hire him ("i didn't promise
    // to hire them"). An interview's picks are questions: it holds no
    // decision, and he only waits to hear.
    use afm_engine::world::coach::{Group, Role};
    use afm_engine::world::folk::{hiring, staffing};
    let (mut g, f, _) = game("wrap-interview", true);
    let f = f.unwrap();
    let (c, id) = {
        let w = g.world.as_mut().unwrap();
        let team = Team::seat(w).unwrap();
        let c = (0..w.coaches.len())
            .find(|&c| w.coaches[c].job.is_none_or(|j| Team::from_employer(j.employer) != team))
            .unwrap();
        (c, staffing::start_interview(w, c, Role::PositionCoach(Group::QB)).unwrap())
    };
    ok(&mut g, "people_scene", json!({ "id": id }));
    assert_eq!(goodbye(&mut g, &f, id, "Thanks for coming in. I'll be in touch.", "Sounds good.")["state"], "done");
    let s = scene_of(&g, id);
    assert!(s.done, "an interview the talk ended is closed");
    assert!(s.outcome[0].starts_with("You interviewed"), "{:?}", s.outcome);
    assert!(s.outcome[0].contains("candidates if you want to make him an offer"), "{:?}", s.outcome);
    let w = g.world.as_ref().unwrap();
    let t = hiring::talk(w, c).expect("a hiring talk is there if you want to make an offer");
    assert_eq!(t.waiting, Some(w.today), "his patience runs from today");
    assert!(inbox(&g, "people: decision").is_empty(), "no line says you still owe him a hire");
}

/// The red "still your call" lines on the calendar that still wait on you.
fn waiting_calls(g: &Game) -> Vec<String> {
    let w = g.world.as_ref().unwrap();
    w.calendar.all().filter(|e| e.rule == "people: decision" && e.needs_decision).map(|e| e.text.clone()).collect()
}

#[test]
fn a_decision_line_clears_when_you_settle_the_coach() {
    // Bug (Cain's save, 2026-11-22): two red "Still your call after your talk
    // with X: keeping him" lines stayed on the staff screen after one coach
    // was let go and the other settled, because nothing ever closed them.
    use afm_engine::world::folk::{facts, staffing};
    let (mut g, f, _) = game("wrap-calls", true);
    let f = f.unwrap();
    let (a, b) = {
        let w = g.world.as_ref().unwrap();
        let team = Team::seat(w).unwrap();
        let staff = facts::assistants(w, team);
        assert!(staff.len() >= 2, "the seat has assistants");
        (staff[0].0, staff[1].0)
    };
    let mut ids = Vec::new();
    for c in [a, b] {
        let id = meeting(&mut g, Kind::Holdover, c as u32);
        assert_eq!(goodbye(&mut g, &f, id, "Let's pick this up later.", "Okay, Coach.")["state"], "done");
        ids.push(id);
    }
    assert_eq!(waiting_calls(&g).len(), 2, "both talks left a call: {:?}", waiting_calls(&g));
    // One is let go from the staff screen.
    {
        let w = g.world.as_mut().unwrap();
        staffing::fire(w, a, "let go by the head coach");
    }
    let left = waiting_calls(&g);
    assert_eq!(left.len(), 1, "his call is settled: {left:?}");
    assert!(left[0].contains(&g.world.as_ref().unwrap().coaches[b].name), "{left:?}");
    // The other is decided in the firing meeting on his own screen: you let it drop.
    {
        let w = g.world.as_mut().unwrap();
        let fid = staffing::start_firing(w, b).unwrap();
        scene::hand(w, fid).unwrap();
    }
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
}

/// A firing meeting opened from the staff screen's "Let him go...", with
/// the coach it is about.
fn firing(g: &mut Game) -> (usize, u32) {
    let c = {
        let w = g.world.as_ref().unwrap();
        facts::assistants(w, Team::seat(w).unwrap())[0].0
    };
    let id = ok(g, "people_fire", json!({ "coach": c }))["scene"].as_u64().unwrap() as u32;
    ok(g, "people_scene", json!({ "id": id }));
    (c, id)
}

#[test]
fn letting_him_go_in_the_talk_closes_the_firing_and_leaves_no_call() {
    // Cain's save, 2026-12-10: three coaches let go in their firing talks,
    // each with Do it pressed, then the talk ended, and each left a red
    // "Still your call after your talk with Brian Crafts: letting him go,
    // he stays on your staff until you let him go from the staff screen"
    // with him already gone. The card ran the firing beside the meeting, so
    // the meeting still held its picks when the talk ended.
    let (mut g, f, _) = game("wrap-fire", true);
    let f = f.unwrap();
    let (c, id) = firing(&mut g);
    f.push(EAR, Ok(ear(vec![act("decision", "coach_let_go", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("I understand, Coach.", "")));
    let v = say(&mut g, id, "I'm letting you go. It's the results.");
    let card = &v["confirm"][0];
    assert_eq!(card["cmd"], "talk_confirm", "{v}");
    ok(&mut g, "talk_confirm", card["args"].clone());
    let s = scene_of(&g, id);
    assert!(s.done, "the firing meeting closed on its own answer: {s:?}");
    assert!(s.outcome.iter().any(|o| o.contains(" is out as ")), "{:?}", s.outcome);
    let w = g.world.as_ref().unwrap();
    assert!(!asks::yours(w, c), "he's gone");
    assert!(store::open(w, id).is_none(), "the talk closed with the meeting");
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
    assert!(g.call("talk_wrap", &json!({ "id": id })).is_err(), "nothing is left to end");
}

#[test]
fn letting_a_holdover_go_in_the_talk_is_the_meetings_own_answer() {
    let (mut g, f, _) = game("wrap-holdover", true);
    let f = f.unwrap();
    let c = {
        let w = g.world.as_ref().unwrap();
        facts::assistants(w, Team::seat(w).unwrap())[0].0
    };
    let id = meeting(&mut g, Kind::Holdover, c as u32);
    assert!(scene_of(&g, id).picks.iter().any(|p| p.code == 22), "{:?}", scene_of(&g, id).picks);
    f.push(EAR, Ok(ear(vec![act("decision", "coach_let_go", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("I figured, Coach.", "")));
    let v = say(&mut g, id, "I'm going with my own guy at your spot.");
    let before = scene_of(&g, id).lines.len();
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    let s = scene_of(&g, id);
    assert!(s.done, "{s:?}");
    assert!(s.lines[before..].iter().all(|l| l.by == 0), "no stock goodbye is put in your mouth: {:?}", s.lines);
    assert!(!asks::yours(g.world.as_ref().unwrap(), c), "he's gone");
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
}

#[test]
fn a_firing_left_undone_stays_your_call_until_you_make_it_so() {
    // Ended before Do it, the firing isn't done ("Nothing is done until he
    // makes it so"), and the line says so truly; Do it on the card after
    // still lets him go, and the line stops waiting on you.
    let (mut g, f, _) = game("wrap-fire-late", true);
    let f = f.unwrap();
    let (c, id) = firing(&mut g);
    f.push(EAR, Ok(ear(vec![act("decision", "coach_let_go", "none", "")], vec![], false)));
    f.push(VOICE, Ok(voice("I understand, Coach.", "")));
    let card = say(&mut g, id, "I'm letting you go.")["confirm"][0].clone();
    assert_eq!(goodbye(&mut g, &f, id, "Good luck to you.", "Thanks, Coach.")["state"], "done");
    assert!(asks::yours(g.world.as_ref().unwrap(), c), "nothing is done until you make it so");
    let calls = waiting_calls(&g);
    assert!(calls.len() == 1 && calls[0].contains("letting him go"), "{calls:?}");
    ok(&mut g, "talk_confirm", card["args"].clone());
    assert!(!asks::yours(g.world.as_ref().unwrap(), c), "he's gone");
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
}

/// A signee of your program asking out on the phone, with his family on the
/// line: the roster man made a signee of the seat's school for the test.
pub(super) fn signee_call(g: &mut Game, him: u32) -> u32 {
    let w = g.world.as_mut().unwrap();
    let Some(Team::College(p)) = Team::seat(w) else { panic!("a college seat") };
    let today = w.today;
    let i = afm_engine::world::folk::person(w, him).unwrap();
    w.people[i].cal.signed = Some(afm_engine::world::Signed {
        program: p,
        walk_on: false,
        date: today.add(-20),
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    let mut s = Scene::new(Kind::SigneeRelease, today, "He asks to be let out of his signing");
    s.a = him as u64;
    s.team = Some(Team::College(p));
    s.stops = false;
    s.place = "A call, his family on the line".into();
    s.who.push(scene::Who::Player(him));
    let sid = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": sid }));
    sid
}

#[test]
fn a_signee_call_ended_is_answered_and_leaves_no_call() {
    // Cain's save, 2026-12-16: three signees asked out on 2 January, he
    // ended each call properly, and each left a red "Still your call after
    // your talk with Taven Johnson: the decision, it stands as it was until
    // you take it up again" with the meeting closed, so there was nowhere to
    // take it up and the line waited on him for good.
    let (mut g, f, him) = game("wrap-signee", true);
    let f = f.unwrap();
    let id = signee_call(&mut g, him);
    assert!(!scene_of(&g, id).picks.is_empty(), "the call opened on its picks");
    assert_eq!(goodbye(&mut g, &f, id, "We want you here. Talk soon.", "Thank you, Coach.")["state"], "done");
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
    let s = scene_of(&g, id);
    assert!(s.outcome.iter().any(|l| l.contains("he stays signed with you")), "{:?}", s.outcome);
    let w = g.world.as_ref().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    assert!(w.people[i].cal.signed.is_some(), "ending the call didn't let him out");
}

#[test]
fn a_stars_ask_ended_is_answered_and_leaves_no_call() {
    let (mut g, f, him) = game("wrap-star", true);
    let f = f.unwrap();
    let id = meeting(&mut g, Kind::StarPower, him);
    assert!(!scene_of(&g, id).picks.is_empty(), "the meeting opened on its picks");
    assert_eq!(goodbye(&mut g, &f, id, "I hear you. That's where we are.", "Okay, Coach.")["state"], "done");
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
    let s = scene_of(&g, id);
    assert!(s.outcome.iter().any(|l| l.contains("What you told him is your answer")), "{:?}", s.outcome);
}

/// The row of what needs you with this text in it.
fn need_row(g: &mut Game, has: &str) -> Option<serde_json::Value> {
    let rows = ok(g, "needs", json!({}))["rows"].as_array().cloned().unwrap_or_default();
    rows.into_iter().find(|r| r["text"].as_str().is_some_and(|t| t.contains(has)))
}

#[test]
fn a_still_your_call_line_can_be_dismissed() {
    // Cain 2026-12-16: "i want a ability to remove markers". A holdover left
    // undecided files a line that waits on you; its × takes it off the list
    // and it stays on the calendar as what happened.
    let (mut g, f, _) = game("wrap-dismiss", true);
    let f = f.unwrap();
    let c = {
        let w = g.world.as_ref().unwrap();
        facts::assistants(w, Team::seat(w).unwrap())[0].0
    };
    let id = meeting(&mut g, Kind::Holdover, c as u32);
    assert_eq!(goodbye(&mut g, &f, id, "Let's pick this up later.", "Okay, Coach.")["state"], "done");
    assert_eq!(waiting_calls(&g).len(), 1, "{:?}", waiting_calls(&g));
    let row = need_row(&mut g, "Still your call").expect("the line is on what needs you");
    let key = row["key"].as_str().unwrap().to_string();
    assert!(key.starts_with("posted:"), "{key}");
    let r = ok(&mut g, "needs_dismiss", json!({ "key": key }));
    assert!(r["text"].as_str().unwrap().starts_with("Dismissed"), "{r}");
    assert!(waiting_calls(&g).is_empty(), "{:?}", waiting_calls(&g));
    assert!(need_row(&mut g, "Still your call").is_none(), "off the list");
    assert!(inbox(&g, "people: decision").iter().any(|t| t.contains("Still your call")), "still on the calendar");
    // Gone, it can't be dismissed twice.
    assert!(g.call("needs_dismiss", &json!({ "key": key })).is_err());
}

#[test]
fn a_meeting_dismissed_is_handed_on() {
    // Cain 2026-12-16: "i want to be able to dismiss every meeting". A
    // meeting's × hands it on, as its row says happens if you leave it.
    let (mut g, _, him) = game("wrap-dismiss-meeting", false);
    let id = rule_break(&mut g, him);
    let row = need_row(&mut g, "A meeting").or_else(|| {
        let rows = ok(&mut g, "needs", json!({}))["rows"].as_array().cloned().unwrap_or_default();
        rows.into_iter().find(|r| r["id"].as_u64() == Some(id as u64))
    });
    let row = row.expect("the ruling is on what needs you");
    assert_eq!(row["key"], format!("meeting:{id}"));
    ok(&mut g, "needs_dismiss", json!({ "key": row["key"] }));
    assert!(scene_of(&g, id).done, "handed on, it is over");
    let rows = ok(&mut g, "needs", json!({}))["rows"].as_array().cloned().unwrap_or_default();
    assert!(rows.iter().all(|r| r["id"].as_u64() != Some(id as u64)), "off the list");
}

/// "You're back" in the meeting that rules on his arrest is that meeting's
/// own answer: he plays while the case runs.
#[test]
fn youre_back_in_the_arrest_meeting_is_its_ruling() {
    use afm_engine::world::folk::rules::Response;
    use afm_engine::world::folk::{arrests, courts, person, scene};
    let (mut g, f, him) = game("wrap-back", true);
    let f = f.unwrap();
    let w = g.world.as_mut().unwrap();
    let i = person(w, him).unwrap();
    courts::amateur(w, i, "a DUI", 1);
    let s = w.folk.scenes.iter().find(|s| s.a == him as u64 && s.b == arrests::ARREST && !s.done).cloned().unwrap();
    w.today = s.date;
    scene::open(w, s.id).unwrap();
    f.push(EAR, Ok(ear(vec![act("do", "reinstate", "none", "p1")], vec![], false)));
    f.push(VOICE, Ok(voice("Thank you, Coach.", "")));
    let v = say(&mut g, s.id, "You're with the team. You're playing.");
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    assert!(scene_of(&g, s.id).done, "the meeting ruled");
    let r = g.world.as_ref().unwrap().folk.rules.arrests.last().unwrap();
    assert_eq!((r.id, r.response), (him, Response::Wait));
}

#[test]
fn sent_out_he_says_goodbye_and_opens_nothing_new() {
    // Cain 2026-12-25: "Good, close the door behind you", and the player
    // answered with the new deal he wanted.
    let (mut g, f, him) = game("wrap-door", true);
    let f = f.unwrap();
    let id = meeting(&mut g, Kind::StarPower, him);
    let v = goodbye(&mut g, &f, id, "Good, close the door behind you.", "Yes, Coach. See you tomorrow.");
    assert_eq!(v["state"], "done", "{v}");
    let card = f.asked().iter().rfind(|r| r.label == VOICE).map(|r| format!("{r:?}")).expect("he answered");
    assert!(card.contains("the coach just closed the talk"), "{card}");
    assert!(!card.contains("he asks about"), "no ask of his own on the line: {card}");
}
