//! A talk that goes on always has something left to say. An answer that
//! neither ends a meeting nor lays new picks (a question of yours, an
//! errand on the side) leaves the rest of the table where it was
//! (`scene::land`). Before this the table was cleared before the answer
//! was read, so asking the athletic director "Why that one?" about his
//! goal, or having a booster meet a candidate over lunch, left nothing on
//! the screen but "Skip it".

use super::legacy::seat;
use crate::calendar::Date;
use crate::world::coach::Role;
use crate::world::folk::cast::{self, CastRef, Want};
use crate::world::folk::persona::draft::{self, Sub};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
use crate::world::folk::{Team, staffing};
use crate::world::ground::campaign::{self, Spring};
use crate::world::ground::scenes;
use crate::world::{Stage, World};

fn codes(s: &Scene) -> Vec<u32> {
    s.picks.iter().map(|p| p.code).collect()
}

/// Whether a meeting is still on with nothing you can answer.
fn stuck(s: &Scene) -> bool {
    s.opened && !s.done && s.picks.is_empty()
}

#[test]
fn asking_why_leaves_the_athletic_directors_goal_on_the_table() {
    let (mut w, _) = super::ground_campaign::college(2039);
    let s = Spring::of(2038);
    w.today = s.signing;
    campaign::day(&mut w, s.signing);
    let id = w
        .folk
        .scenes
        .iter()
        .find(|x| x.kind == Kind::BossMeeting && x.c == campaign::talk::CODE)
        .expect("his talk is set")
        .id;
    w.today = s.talk;
    let before = codes(&scene::open(&mut w, id).unwrap());
    assert!(before.contains(&64), "why: {before:?}");
    let after = scene::answer(&mut w, id, 64).unwrap();
    assert!(!after.done);
    let left: Vec<u32> = before.into_iter().filter(|&c| c != 64).collect();
    assert_eq!(codes(&after), left, "every answer but the question you asked");
    // And the answer you give next counts.
    let next = scene::answer(&mut w, id, 60).unwrap();
    assert!(!stuck(&next));
}

/// An interview for your offense, with a booster owed a say in the hire.
fn interview(owed: bool) -> (World, u32) {
    let mut w = seat("college");
    if owed {
        let team = Team::seat(&w).unwrap();
        let b = cast::get(&w, CastRef::new(team, cast::Role::Booster, 0));
        talks::promise(&mut w, PromiseTo::Cast(b.r, b.term), PromiseKind::Booster(Want::SayInHires), 2);
    }
    let me = w.career.as_ref().unwrap().coach;
    let c = (0..w.coaches.len()).find(|&c| c != me && w.coaches[c].job.is_none()).expect("a man out of work");
    let id = staffing::start_interview(&mut w, c, Role::OffensiveCoordinator).unwrap();
    scene::open(&mut w, id).unwrap();
    (w, id)
}

#[test]
fn a_booster_lunch_leaves_the_interview_to_go_on() {
    let (mut w, id) = interview(true);
    let s = scene::answer(&mut w, id, 68).unwrap();
    assert!(!s.done, "the lunch isn't the end of it");
    let mut got = codes(&s);
    got.sort();
    assert_eq!(got, [60, 61, 62, 63, 69], "the four questions and the goodbye");
    // The lunch costs you no question: you still get three.
    for (n, c) in [60, 61, 62].into_iter().enumerate() {
        let s = scene::answer(&mut w, id, c).unwrap();
        assert_eq!(s.done, n == 2, "after question {}", n + 1);
    }
}

#[test]
fn an_interview_never_offers_a_question_you_asked() {
    let (mut w, id) = interview(false);
    scene::answer(&mut w, id, 60).unwrap();
    let s = scene::answer(&mut w, id, 61).unwrap();
    assert_eq!(codes(&s), [62, 63, 69], "what you haven't asked, and the goodbye");
}

#[test]
fn the_suite_stays_open_until_you_work_it() {
    let (mut w, prog, _) = super::ground_scenes::college();
    w.today = Date::ymd(2026, 4, 18);
    let sc = super::ground_scenes::spring_game(&mut w, prog);
    let s = scene::open(&mut w, sc).unwrap();
    let suite = s.picks.iter().find(|p| p.label.contains("suite")).expect("the suite").code;
    let family = s.picks.iter().find(|p| p.label.starts_with("Twenty minutes")).expect("a family").code;
    let s = scene::answer(&mut w, sc, family).unwrap();
    assert!(codes(&s).contains(&suite), "{:?}", codes(&s));
    let s = scene::answer(&mut w, sc, suite).unwrap();
    assert!(!codes(&s).contains(&suite) && !stuck(&s));
}

#[test]
fn a_school_with_no_head_coach_has_no_office_to_sit_in() {
    let (mut w, id, _) = super::ground_scenes::school_visit(true);
    let s = scene::open(&mut w, id).unwrap();
    assert!(scenes::state(&s).who.is_none(), "the job is open");
    assert!(!codes(&s).contains(&1), "nobody to sit down with: {:?}", s.picks);
    assert!(!stuck(&s));
}

#[test]
fn your_words_in_a_draft_talk_are_on_its_record() {
    let mut w = seat("nfl");
    let i = w.people.iter().position(|p| p.stage == Stage::Pro).unwrap();
    w.people[i].stage = Stage::Declared;
    w.people[i].pro = None;
    let id = w.people[i].player.id;
    let s = draft::scene::start(&mut w, Sub::Security, id).unwrap();
    scene::open(&mut w, s).unwrap();
    let after = scene::answer(&mut w, s, 811).unwrap();
    assert!(after.lines.iter().any(|l| l.by == 1 && l.text == "What's on him?"), "{:?}", after.lines);
}

/// Every meeting your first weeks bring, at each level, answered to its end
/// down several roads: none is ever left with nothing to say.
#[test]
fn no_meeting_of_a_first_month_strands_you() {
    let mut met = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = Vec::new();
    for (l, level) in ["college", "nfl", "hs"].into_iter().enumerate() {
        for road in 0..3u64 {
            let mut w = seat(level);
            let start = w.today;
            for day in 0..30 {
                let ids: Vec<u32> =
                    w.folk.scenes.iter().filter(|s| !s.done && s.date <= w.today).map(|s| s.id).collect();
                for id in ids {
                    let Some(mut s) = scene::open(&mut w, id) else { continue };
                    for turn in 0..20u64 {
                        *met.entry(format!("{:?}", s.kind)).or_default() += 1;
                        if stuck(&s) {
                            bad.push(format!("{level} {:?} \"{}\" after {:?}", s.kind, s.title, s.lines.last()));
                        }
                        let v: Vec<u32> = s.picks.iter().chain(&s.reach).map(|p| p.code).collect();
                        if s.done || v.is_empty() {
                            break;
                        }
                        let key = [l as u64, road, id as u64, turn]
                            .iter()
                            .fold(7u64, |a, b| a.wrapping_mul(31).wrapping_add(*b));
                        let c = v[(key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33) as usize % v.len()];
                        match scene::answer(&mut w, id, c) {
                            Ok(x) => s = x,
                            Err(e) => panic!("{level} {:?} {c}: {e}", s.kind),
                        }
                    }
                }
                crate::world::clock::jump_to(&mut w, start.add(day + 1));
            }
        }
    }
    println!("{met:?}");
    assert!(met.len() > 12, "{met:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}
