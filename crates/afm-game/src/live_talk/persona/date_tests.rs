//! Coach life lane CL3 on the fake (`docs/design/coach-life.md`, answer 1:
//! "Dates ... play as live talks with her, typed in your own words"): the
//! night you meet someone and a date play on the live talk, with her across
//! as herself (her life, her makeup, what she wants and remembers, never a
//! role in football), and what a line does lands on how she feels, inside
//! the date's own written choices.

use afm_engine::calendar::Date;
use afm_engine::world::folk::dating::{self, Stage};
use afm_engine::world::folk::scene::{self, Kind};
use afm_engine::world::folk::your_people::{self as yp, Met, Saw};
use serde_json::json;

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, ok, say, voice};

fn last(f: &afm_ai::Fake, label: &str) -> String {
    f.asked().into_iter().rev().find(|r| r.label == label).map(|r| r.user).unwrap_or_default()
}

#[test]
fn the_night_you_meet_and_a_date_are_talks_with_her() {
    let (mut g, f, _) = game("date", true);
    let f = f.unwrap();
    let (id, name) = {
        let w = g.world.as_mut().unwrap();
        yp::draw(w);
        let d = w.today;
        // You met her last night: the meeting is today's scene.
        let id = dating::meet_by(w, Date(d.0 - 1), Met::Friends).expect("you meet someone");
        // She's met you once, and you once cancelled on her.
        let x = w.career.as_mut().unwrap().people.seeing.as_mut().unwrap();
        x.her.memory.push(yp::Memory { date: d, saw: Saw::Cancelled });
        (id, dating::seeing(w).unwrap().her.full())
    };
    let s = ok(&mut g, "people_scene", json!({ "id": id }));
    assert!(s.get("say").is_some(), "the meeting takes a typed line: {s}");
    let before = dating::seeing(g.world.as_ref().unwrap()).unwrap().feel;
    let hit = json!({ "on": "", "item": "c1", "how": "reassured" });
    f.push(EAR, Ok(ear(vec![act("question", "", "Home", "")], vec![hit], false)));
    f.push(VOICE, Ok(voice("I'm a nurse, actually. Long shifts.", "")));
    let v = say(&mut g, id, "So what do you do when you're not stuck talking to a football coach?");
    assert_eq!(v["state"], "done", "{v}");
    let card = last(&f, VOICE);
    eprintln!("date: the voice's card:\n{card}");
    assert!(card.contains(&name) && card.contains("who just met the coach"), "who she is: {card}");
    assert!(card.contains("You just met this football coach"), "what the talk is to her: {card}");
    assert!(!card.contains("Football IQ") && !card.contains("depth chart"), "not football: {card}");
    let ear_card = last(&f, EAR);
    assert!(ear_card.contains("time with you"), "her wants: {ear_card}");
    assert!(ear_card.contains("a moment she keeps"), "what she remembers: {ear_card}");
    let after = dating::seeing(g.world.as_ref().unwrap()).unwrap().feel;
    assert!(after >= before && after - before <= dating::LINE_UP + 1e-6, "{before} -> {after}");
    // The written choices stay to finish the meeting.
    let s = ok(&mut g, "people_scene", json!({ "id": id }));
    assert!(s.to_string().contains("Let it go"), "{s}");
    // A date: her across, out in town.
    {
        let w = g.world.as_mut().unwrap();
        let x = w.career.as_mut().unwrap().people.seeing.as_mut().unwrap();
        x.stage = Stage::Dating;
        x.dates = 1;
        let d = w.today;
        x.next = Some(d);
        // The 5 AM step's scene for tonight's date (`dating::dawn`).
        let mut sc = scene::Scene::new(Kind::Date, d, "A second date");
        sc.b = dating::DATE;
        sc.a = x.key;
        sc.stops = true;
        sc.minute = Some(19 * 60);
        scene::add(w, sc);
    }
    let date = {
        let w = g.world.as_ref().unwrap();
        w.folk.scenes.iter().find(|s| s.kind == Kind::Date && s.b == dating::DATE).expect("a date tonight").id
    };
    let s = ok(&mut g, "people_scene", json!({ "id": date }));
    assert!(s.get("say").is_some(), "a date takes a typed line: {s}");
    f.push(EAR, Ok(ear(vec![act("question", "", "Home", "")], vec![], false)));
    f.push(VOICE, Ok(voice("Ames, born and raised.", "")));
    let v = say(&mut g, date, "Where'd you grow up?");
    assert_eq!(v["state"], "done", "{v}");
    let card = last(&f, VOICE);
    assert!(card.contains("dating the coach") && card.contains("out, away from the building"), "{card}");
    assert!(card.contains("grew up in"), "her life from what's stored: {card}");
}
