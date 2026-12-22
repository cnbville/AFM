//! A promise keeps its season and its condition, and "only if you stay" is
//! a deal (the bug of 2026-12-12, Cain's talk with his running back on 1
//! January: "second back this year and a starter next year if you
//! progress" was logged as a starting job due that December, and "I do, but
//! only if you can guarantee me you're staying" was heard as a threat to
//! his starting job). Between seasons "this season" is the coming one and
//! "next season" the one after it; "if you progress" is won in practice;
//! asked for his word he's staying, he answers from where he leans, his
//! makeup and what you've promised him.

use afm_engine::world::folk::promise::{By, Cond};
use afm_engine::world::folk::talks::{PromiseKind, PromiseTo};
use serde_json::Value;

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, say, talk, voice};
use crate::Game;

fn line(g: &mut Game, f: &afm_ai::Fake, id: u32, reading: Value, text: &str) -> Value {
    f.push(EAR, Ok(reading));
    f.push(VOICE, Ok(voice("Alright, Coach.", "")));
    let v = say(g, id, text);
    assert_eq!(v["state"], "done", "{v}");
    v
}

fn last(f: &afm_ai::Fake, label: &str) -> String {
    f.asked().into_iter().rev().find(|r| r.label == label).map(|r| r.user).unwrap_or_default()
}

/// The world's clock set to mid-January, after the college season's games
/// and before the football year turns, as on a new career's first day.
fn january(g: &mut Game) -> i32 {
    let w = g.world.as_mut().unwrap();
    w.today = w.dates.fbs_regular_end.add(30);
    w.dates.season
}

fn start(when: &str, condition: &str) -> Value {
    let mut a = act("promise", "start", "", "");
    a["when"] = when.into();
    a["value"] = condition.into();
    a
}

fn his_promise(g: &Game, him: u32) -> afm_engine::world::folk::talks::Promise {
    let w = g.world.as_ref().unwrap();
    w.folk.promises.iter().rev().find(|p| p.to == PromiseTo::Player(him) && p.kept.is_none()).unwrap().clone()
}

/// The football year a promise's day closes (a college season ends in
/// December).
fn season_of_due(p: &afm_engine::world::folk::talks::Promise) -> i32 {
    p.due.year()
}

#[test]
fn next_year_in_january_is_the_season_after_the_coming_one() {
    let (mut g, f, him) = game("season-next", true);
    let f = f.unwrap();
    let s = january(&mut g);
    let id = talk(&mut g, him, "role");
    let mut plan = act("plan", "", "", "");
    plan["words"] = "second running back this year".into();
    // Said as settled, so a promise (said as how you see him, the same
    // words are a plan: `plan_tests::a_start_said_as_how_you_see_him_is_the_plan`).
    let mut next = start("next_season", "if you progress well");
    next["words"] = "you'll be a starter next year".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan, next], vec![], false),
        "You're my second running back this year, and you'll be a starter next year if you progress well.",
    );
    // The card names the seasons by year.
    let card = last(&f, EAR);
    assert!(card.contains(&format!("this_season is the {} season", s + 1)), "{card}");
    assert!(card.contains(&format!("next_season is the {} season", s + 2)), "{card}");
    // Logged for the season after the coming one, won in practice.
    let p = his_promise(&g, him);
    assert_eq!(p.kind, PromiseKind::Start);
    assert_eq!(p.terms.by, By::NextSeason);
    assert_eq!(p.terms.cond, Cond::Practice);
    assert_eq!(season_of_due(&p), s + 2, "due {:?}", p.due);
    let words = p.words();
    assert!(words.contains(&format!("in the {} season", s + 2)) && words.contains("earns it in practice"), "{words}");
    // "Heard as" names the promise as logged, and the plan beside it.
    let h = v["heard"].as_str().unwrap_or_default().to_string();
    assert!(h.contains(&format!("a promise: a starting job in the {} season", s + 2)), "{h}");
    assert!(h.split("; ").any(|x| x == "a plan") && !h.contains("a plan, not a promise"), "{h}");
    // The voice hears it whole.
    let vc = last(&f, VOICE);
    assert!(vc.contains(&format!("a starting job in the {} season", s + 2)), "{vc}");
}

#[test]
fn this_year_in_january_is_the_coming_season() {
    let (mut g, f, him) = game("season-this", true);
    let f = f.unwrap();
    let s = january(&mut g);
    let id = talk(&mut g, him, "role");
    line(&mut g, &f, id, ear(vec![start("this_season", "")], vec![], false), "You're my starter this year.");
    let p = his_promise(&g, him);
    assert_eq!(season_of_due(&p), s + 1, "due {:?}", p.due);
}

#[test]
fn next_season_during_the_season_is_still_the_next_one() {
    let (mut g, f, him) = game("season-during", true);
    let f = f.unwrap();
    let s = {
        let w = g.world.as_mut().unwrap();
        w.today = w.dates.cfb_weeks[2];
        w.dates.season
    };
    let id = talk(&mut g, him, "role");
    line(&mut g, &f, id, ear(vec![start("next_season", "")], vec![], false), "You start next season.");
    let p = his_promise(&g, him);
    assert_eq!(season_of_due(&p), s + 1, "due {:?}", p.due);
}

#[test]
fn only_if_you_stay_is_a_deal_he_takes_from_his_head_coach() {
    let (mut g, f, him) = game("stay-yes", true);
    let f = f.unwrap();
    january(&mut g);
    {
        let w = g.world.as_mut().unwrap();
        let i = afm_engine::world::folk::person(w, him).unwrap();
        w.people[i].cal.lean = 0.2;
    }
    let id = talk(&mut g, him, "role");
    line(&mut g, &f, id, ear(vec![start("next_season", "if you progress")], vec![], false), "You start next year.");
    let mut amend = act("amend", "condition", "", "");
    amend["value"] = "you're staying".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![amend, act("request", "stay", "", "")], vec![], false),
        "I do, but only if you can guarantee me you're staying.",
    );
    let h = v["heard"].as_str().unwrap_or_default().to_string();
    assert!(h.contains("a request") && !h.contains("threatened"), "{h}");
    let w = g.world.as_ref().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    let q = &w.people[i];
    assert!(q.cal.lean < 0.2, "his word lowers his lean: {}", q.cal.lean);
    assert!(q.cal.lean_events.iter().any(|e| e.1.contains("word he's staying")), "{:?}", q.cal.lean_events);
    // The promise stands as said.
    assert_eq!(his_promise(&g, him).kind, PromiseKind::Start);
}

#[test]
fn a_man_set_on_the_portal_wont_give_his_word_and_says_why() {
    let (mut g, f, him) = game("stay-no", true);
    let f = f.unwrap();
    january(&mut g);
    {
        let w = g.world.as_mut().unwrap();
        let i = afm_engine::world::folk::person(w, him).unwrap();
        w.people[i].cal.lean = 0.7;
    }
    let id = talk(&mut g, him, "role");
    line(
        &mut g,
        &f,
        id,
        ear(vec![act("request", "stay", "", "")], vec![], false),
        "Can you guarantee me you're staying?",
    );
    let vc = last(&f, VOICE);
    assert!(vc.contains("won't give you his word he's staying yet") && vc.contains("weighing the portal"), "{vc}");
    let w = g.world.as_ref().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    assert!((w.people[i].cal.lean - 0.7).abs() < 1e-6, "no word, no change");
}
