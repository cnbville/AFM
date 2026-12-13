//! A new head coach's plan for young players (Cain's South Carolina call,
//! 2026-12-13): a new head coach told an in-state quarterback he was
//! heavily considering playing him as a true freshman, that he'd still
//! have to prove himself, and that he wouldn't redshirt but get a real
//! chance to play right away. The game checked "true freshmen play at QB
//! here" against the staff before him and called it a lie he knew, and
//! "Heard as" read "a promise; ...; a plan, not a promise". Who plays young
//! men is the head coach's call, so last season's box scores say nothing
//! about a coach who didn't run it; and a recruit's promise is the line's
//! promise as much as one to your own player.

use afm_engine::player::PlayingTime;
use serde_json::{Value, json};

use super::recruit_tests::{act, andreas, ear, say};
use crate::Game;

/// The line: a plan (play him as a freshman), a promise of an early chance
/// with its condition, and the ear's claim on young players.
fn the_line(g: &mut Game, f: &afm_ai::Fake, sid: u32) -> String {
    let mut plan = act("plan", "", "", "");
    plan["words"] = json!("play you as a true freshman");
    let promise = act("promise", "early_chance", "you'd still have to prove yourself", "");
    let mut claim = act("claim", "", "true freshmen play at corner here", "");
    claim["claim"] = json!("young_players");
    let line = "I'm heavily considering playing you as a true freshman. You'd still have to prove yourself, \
                but you won't redshirt, you'll get a legit chance to play right away.";
    let v: Value = say(g, f, sid, line, ear(vec![plan, promise, claim], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    v["heard"].as_str().unwrap_or_default().to_string()
}

/// Seats your coach as the man who ran last season, or as one hired after
/// it; with `young` the two freshmen corners who started for the staff
/// keep their starts, else they never played.
fn seat(g: &mut Game, mine: usize, ran_last: bool, young: bool) {
    let w = g.world.as_mut().unwrap();
    let last = w.programs[mine].seasons.last().unwrap().year;
    let c = w.programs[mine].head_coach.expect("your coach heads the program");
    let job = w.coaches[c].job.as_mut().unwrap();
    job.first = if ran_last { last } else { last + 1 };
    job.since = job.first - 1;
    if !young {
        for k in w.programs[mine].roster.clone() {
            w.people[k].last_role = Some(PlayingTime::Redshirt);
        }
    }
}

#[test]
fn a_new_head_coachs_plan_for_freshmen_is_no_lie_about_the_staff_before_him() {
    // The staff before him played no young corners: his plan can't be
    // checked against them.
    let (mut g, f, sid, _, mine) = andreas("new-coach-plan", false);
    seat(&mut g, mine, false, false);
    let h = the_line(&mut g, &f, sid);
    assert!(!h.contains("false"), "{h}");
    assert!(h.split("; ").any(|x| x == "a promise"), "{h}");
    // One reading of the line: the promise, and the plan around it.
    assert!(h.split("; ").any(|x| x == "a plan") && !h.contains("a plan, not a promise"), "{h}");
}

#[test]
fn a_head_coach_who_ran_last_season_is_held_to_his_own_record() {
    // He ran last season and played no young corners: the claim is his,
    // and the kid knows it.
    let (mut g, f, sid, _, mine) = andreas("old-coach-none", false);
    seat(&mut g, mine, true, false);
    let h = the_line(&mut g, &f, sid);
    assert!(h.contains("a claim he knows is false"), "{h}");
    // Two freshmen started for him: true.
    let (mut g, f, sid, _, mine) = andreas("old-coach-young", false);
    seat(&mut g, mine, true, true);
    let h = the_line(&mut g, &f, sid);
    assert!(!h.contains("false"), "{h}");
}

#[test]
fn a_past_season_named_is_the_programs_record_whoever_ran_it() {
    use afm_engine::world::folk::claims::check;
    use afm_engine::world::folk::claims::truth::{Stated, Truth};
    let (mut g, _, sid, _, mine) = andreas("new-coach-past", false);
    seat(&mut g, mine, false, false);
    let w = g.world.as_ref().unwrap();
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    let said = |v: &str| Stated { kind: "young_players".into(), value: v.into(), about: None, want: None };
    assert_eq!(check::recruit::check(w, s, &said("true freshmen play at corner here")), Truth::Unknown);
    assert_eq!(check::recruit::check(w, s, &said("freshmen started at corner here last season")), Truth::False);
}
