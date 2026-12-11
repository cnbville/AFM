//! Talk direction lane TD2 (items 11 to 13 and the screen picks, agreed by
//! Cain 2026-12-10): an interview knows the job it's for, his wants are
//! read against that job, he knows you're the head coach who'd hire him,
//! and the ideas under the box follow the meeting: an interview's job, a
//! ruling's reason (the Pinkney discipline meeting offered "talk to me
//! about the money", "his suspension" and "Testing day").

use afm_engine::world::coach::{Group, Role};
use afm_engine::world::folk::claims::{Kind as K, Point};
use afm_engine::world::folk::persona::talk::job;
use afm_engine::world::folk::persona::wants::WantKind;
use afm_engine::world::folk::persona::{Them, makeup, wanting};
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{Team, arrests, courts, staffing, talk_points as tp};
use serde_json::{Value, json};

use super::super::view::MAX_IDEAS;
use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, finish, game, ok, voice};
use crate::Game;

/// A position coach at another college who has never run a side of the
/// ball, as Finley, interviewing for `role` on your staff: (the talk's id,
/// the coach).
fn interview(g: &mut Game, role: Role) -> (u32, usize) {
    let w = g.world.as_mut().unwrap();
    let team = Team::seat(w).unwrap();
    let ran = |r: Role| !matches!(r, Role::PositionCoach(_));
    let c = (0..w.coaches.len())
        .find(|&c| {
            matches!(makeup::coach_team(w, c), Some(t @ Team::College(_)) if t != team)
                && w.coaches[c].job.is_some_and(|j| matches!(j.role, Role::PositionCoach(_)))
                && !w.coaches[c].history.iter().any(|s| ran(s.role))
        })
        .expect("a position coach at another college");
    let id = staffing::start_interview(w, c, role).unwrap();
    ok(g, "people_scene", json!({ "id": id }));
    (id, c)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn last(f: &afm_ai::Fake, label: &str) -> String {
    f.asked().into_iter().rev().find(|r| r.label == label).map(|r| r.user).unwrap_or_default()
}

/// One line on the fakes: the ear reads it as a question on `topic`.
fn ask(g: &mut Game, f: &afm_ai::Fake, id: u32, topic: &str, said: &str, text: &str) {
    f.push(EAR, Ok(ear(vec![act("question", "", topic, "")], vec![], false)));
    f.push(VOICE, Ok(voice(said, "")));
    let t = ok(g, "people_say", json!({ "id": id, "text": text }))["ticket"].as_u64().unwrap();
    assert_eq!(finish(g, t)["state"], "done");
}

fn ideas(g: &mut Game, id: u32) -> Vec<String> {
    strings(&ok(g, "people_scene", json!({ "id": id }))["talk"]["ideas"])
}

#[test]
fn the_interview_knows_its_job_and_who_you_are() {
    // Items 11 and 13: Finley's binder was "for this job", his card said "a
    // job on his staff" and called Cain "a peer, not your boss".
    let (mut g, f, _) = game("td2-job", true);
    let f = f.unwrap();
    let (id, _) = interview(&mut g, Role::OffensiveCoordinator);
    let v = ok(&mut g, "people_scene", json!({ "id": id }));
    assert!(v["title"].as_str().unwrap_or_default().ends_with("for offensive coordinator"), "{v}");
    let lines: Vec<String> =
        v["lines"].as_array().unwrap().iter().filter_map(|l| l["text"].as_str().map(str::to_string)).collect();
    assert!(
        lines.iter().any(|l| l.contains("a binder he made for the offensive coordinator job.") && l.contains(" now.")),
        "the job he's up for beside his own: {lines:?}"
    );
    ask(&mut g, &f, id, "Home", "I came up on the line, Coach.", "Tell me a bit about you.");
    let card = last(&f, VOICE);
    assert!(card.contains("You're interviewing for the offensive coordinator job on his staff"), "{card}");
    assert!(card.contains("he'd be your boss, and he decides whether you get the offensive coordinator job"), "{card}");
    assert!(card.contains("up for offensive coordinator on the coach's staff"), "{card}");
    assert!(!card.contains("a peer, not your boss") && !card.contains("a job on his staff"), "{card}");
    // His career is this job (item 12).
    assert!(card.contains("the offensive coordinator job: "), "{card}");
    let ear_card = last(&f, EAR);
    assert!(ear_card.contains("up for offensive coordinator"), "{ear_card}");
}

#[test]
fn his_wants_are_read_against_the_job() {
    // Item 12: a want this job doesn't touch drops for the talk.
    let (mut g, _, _) = game("td2-wants", true);
    let (oc, c) = interview(&mut g, Role::OffensiveCoordinator);
    let w = g.world.as_ref().unwrap();
    let j = job::of(w, c).expect("the job he's up for");
    assert_eq!(j.role, Role::OffensiveCoordinator);
    assert!(j.first_coordinator && j.brings && j.calls.is_some(), "{j:?}");
    let kinds: Vec<WantKind> = wanting::raw(w, Them::Coach(c)).into_iter().map(|x| x.0).collect();
    for k in [WantKind::Career, WantKind::Scheme, WantKind::Money, WantKind::Friends] {
        assert!(kinds.contains(&k), "{k:?} in {kinds:?}");
    }
    assert_eq!(kinds.contains(&WantKind::Family), j.moves.is_some(), "{kinds:?} {j:?}");
    for k in &kinds {
        assert!(j.want(w, *k).is_some(), "{k:?} has its words against the job");
    }
    let career = j.want(w, WantKind::Career).unwrap();
    assert!(career.starts_with("the offensive coordinator job: your first as a coordinator"), "{career}");
    // The same man up for a position coach's job: no play calling and no
    // people of his own to bring.
    {
        let w = g.world.as_mut().unwrap();
        w.folk.scenes.iter_mut().find(|s| s.id == oc).unwrap().done = true;
        staffing::start_interview(w, c, Role::PositionCoach(Group::Receivers)).unwrap();
    }
    let w = g.world.as_ref().unwrap();
    let j = job::of(w, c).unwrap();
    assert_eq!((j.calls, j.brings), (None, false), "{j:?}");
    let kinds: Vec<WantKind> = wanting::raw(w, Them::Coach(c)).into_iter().map(|x| x.0).collect();
    assert!(!kinds.contains(&WantKind::Scheme) && !kinds.contains(&WantKind::Friends), "{kinds:?}");
    assert!(kinds.contains(&WantKind::Career), "{kinds:?}");
}

#[test]
fn what_hes_after_follows_the_job() {
    // The screen pick: a candidate's career reads the job, not "a title and
    // a clear next step".
    let (mut g, f, _) = game("td2-after", true);
    let f = f.unwrap();
    let (id, _) = interview(&mut g, Role::OffensiveCoordinator);
    ask(&mut g, &f, id, "Wants", "I want to run an offense.", "What do you want out of this?");
    {
        let w = g.world.as_mut().unwrap();
        let o = w.folk.live.persona.open.iter_mut().find(|o| o.scene == id).unwrap();
        o.raised.push(WantKind::Career);
    }
    let v = ok(&mut g, "people_scene", json!({ "id": id }));
    let left = v["talk"]["left"].as_array().cloned().unwrap_or_default();
    let after = left.iter().find(|s| s["label"] == "What he's after").expect("what he's after");
    let paras = strings(&after["paras"]);
    assert!(paras.iter().any(|p| p.starts_with("The offensive coordinator job")), "{paras:?}");
    assert!(!paras.iter().any(|p| p.contains("a title and a clear next step")), "{paras:?}");
    // The job he raised reads once, in his words, not again in a plain read's.
    assert_eq!(paras.iter().filter(|p| p.starts_with("The offensive coordinator job")).count(), 1, "{paras:?}");
}

#[test]
fn an_interviews_ideas_follow_the_job_and_the_talk() {
    let (mut g, f, _) = game("td2-ideas", true);
    let f = f.unwrap();
    let (id, _) = interview(&mut g, Role::OffensiveCoordinator);
    let first = ideas(&mut g, id);
    assert_eq!(first.first().map(String::as_str), Some("Tell me about yourself and how you came up."), "{first:?}");
    for x in ["What would you need to take the coordinator job?", "How would you run the offense here?"] {
        assert!(first.iter().any(|i| i == x), "{x}: {first:?}");
    }
    assert!(first.iter().all(|i| !i.contains("your room") && !i.starts_with("Talk to me about")), "{first:?}");
    assert!(first.len() <= MAX_IDEAS, "{first:?}");
    // Asked about himself, that idea drops; the job's stay.
    ask(&mut g, &f, id, "Home", "I came up on the line, Coach.", "Tell me a bit about you.");
    let next = ideas(&mut g, id);
    assert!(!next.iter().any(|i| i.starts_with("Tell me about yourself")), "{next:?}");
    assert!(next.iter().any(|i| i == "What would you need to take the coordinator job?"), "{next:?}");
}

/// A meeting with your player, opened through the screen.
fn meeting(g: &mut Game, kind: Kind, him: u32, b: u64, c: i64) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(kind, w.today, "A meeting");
    s.a = him as u64;
    s.b = b;
    s.c = c;
    s.stops = false;
    s.place = "Your office".into();
    let sid = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": sid }));
    sid
}

#[test]
fn a_discipline_meetings_ideas_follow_the_ruling() {
    // The Pinkney meeting drifted to "talk to me about the money", "his
    // suspension" and "Testing day": its ideas came from his wants and his
    // chips, not from why he was in your office.
    let (mut g, _, him) = game("td2-discipline", true);
    let id = meeting(&mut g, Kind::Discipline, him, 0, 1);
    let got = ideas(&mut g, id);
    assert_eq!(
        got.first().map(String::as_str),
        Some("You missed curfew the night before the game. Walk me through it."),
        "{got:?}"
    );
    assert!(got.iter().any(|i| i == "That's the second time. What's going on with you?"), "{got:?}");
    for i in &got {
        let low = i.to_lowercase();
        assert!(!low.contains("talk to me about") && !low.contains("money") && !low.contains(" his "), "{got:?}");
        assert!(!i.contains("Testing day"), "{got:?}");
    }
    assert!(got.len() <= MAX_IDEAS, "{got:?}");
    // An arrest meeting asks about that night: his case on file, as
    // `courts::amateur` files one.
    let (mut g, _, him) = game("td2-arrest", true);
    let opened = {
        let w = g.world.as_mut().unwrap();
        let today = w.today;
        w.folk.courts.open.push(courts::Case {
            id: him,
            level: afm_engine::calendar::Level::College,
            what: "a DUI arrest".into(),
            opened: today,
            next: today.add(20),
            step: courts::Step::Arrest,
            guilty: false,
            outcome: None,
        });
        today.0 as i64
    };
    let id = meeting(&mut g, Kind::Discipline, him, arrests::ARREST, opened);
    let got = ideas(&mut g, id);
    assert_eq!(got.first().map(String::as_str), Some("Tell me what happened that night."), "{got:?}");
}

#[test]
fn a_point_is_raised_in_your_own_voice() {
    // His chips are named in the third person ("His suspension") and the
    // calendar's words ("Testing day"); the idea asks him as a coach would.
    let says = |p: Point| tp::idea(&p).unwrap_or_default();
    assert_eq!(says(Point::new(K::Suspended)), "How are you handling the suspension?");
    assert_eq!(says(Point::new(K::Ahead).text("what", "testing day")), "How are you getting ready for testing day?");
    assert_eq!(says(Point::new(K::TestingDay)), "How did you feel about your testing numbers?");
    let effort = says(Point::new(K::Effort).state("prep", "unprepared"));
    assert!(effort.contains("come in unprepared"), "{effort}");
    assert!(tp::idea(&Point::new(K::PromiseOpen)).is_none(), "your word is raised as your word");
    for k in K::ALL.iter().copied().filter(|&k| tp::talkable(k)) {
        if let Some(x) = tp::idea(&Point::new(k)) {
            assert!(!x.contains(" his ") && !x.starts_with("His "), "{k:?}: {x}");
        }
    }
}
