//! The in-game editor (Cain 2026-12-17): off until you turn it on, every
//! edit takes and logs, a skill typed over its ceiling lifts the ceiling
//! and limit with it (unless kept), and Undo puts every value back exactly.

use super::legacy::seat;
use crate::attributes::Attr;
use crate::world::editor;
use crate::world::pro::{ProCareer, Status};
use crate::world::{Stage, World};
use serde_json::json;

fn boy() -> (World, usize, u32) {
    let mut w = seat("college");
    w.add_class_aged(16);
    let k = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).expect("a boy");
    let id = w.people[k].player.id;
    (w, k, id)
}

fn edits(list: &[(&str, serde_json::Value)]) -> Vec<(String, serde_json::Value)> {
    list.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

#[test]
fn it_is_off_until_you_turn_it_on_and_marks_the_career_then() {
    let (mut w, _, id) = boy();
    assert!(!w.editor_on());
    assert!(editor::apply(&mut w, id, &edits(&[("a.speed", json!(99.0))]), false).is_err());
    assert!(w.career.as_ref().unwrap().editor.since.is_none());
    w.set_editor(true);
    assert!(w.editor_on());
    assert!(w.career.as_ref().unwrap().editor.since.is_some(), "marked for good");
    w.set_editor(false);
    assert!(!w.editor_on());
    assert!(w.career.as_ref().unwrap().editor.since.is_some(), "the mark stays");
}

#[test]
fn a_skill_typed_over_its_ceiling_lifts_the_ceiling_and_limit_and_undo_gives_it_all_back() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    let before = w.people[k].player.clone();
    let lim_before = crate::progression::limit(&before, Attr::ManCoverage).unwrap();
    let e = editor::apply(
        &mut w,
        id,
        &edits(&[
            ("a.speed", json!(99.0)),
            ("a.manCoverage", json!(130.0)),
            ("n.0", json!(20.0)),
            ("t.ego", json!(3.0)),
            ("h.consistency", json!(20.0)),
        ]),
        false,
    )
    .unwrap();
    let pl = &w.people[k].player;
    assert_eq!(pl.attributes.get(Attr::Speed), 99.0);
    assert!(pl.ceilings.get(Attr::Speed) >= 99.0, "the ceiling goes up with him");
    assert_eq!(pl.attributes.get(Attr::ManCoverage), 130.0);
    assert!(pl.ceilings.get(Attr::ManCoverage) >= 130.0);
    let lim = crate::progression::limit(pl, Attr::ManCoverage).unwrap();
    assert!(lim >= 130.0 && lim > lim_before, "the limit goes up too: {lim} against {lim_before}");
    assert_eq!(pl.tend.v[0], 20.0);
    assert_eq!(pl.personality.traits.ego, 3);
    assert_eq!(pl.game.consistency, 20.0);
    assert!(e.changes.len() >= 7, "the raises are logged beside what you typed");
    assert_eq!(w.career.as_ref().unwrap().editor.log.len(), 1);

    editor::undo(&mut w, e.n).unwrap();
    let pl = &w.people[k].player;
    assert_eq!(pl.attributes, before.attributes);
    assert_eq!(pl.ceilings, before.ceilings);
    assert_eq!(pl.prog.over, before.prog.over, "the limit's own part is back to the byte");
    assert_eq!(pl.tend.v, before.tend.v);
    assert_eq!(pl.personality.traits.ego, before.personality.traits.ego);
    assert_eq!(pl.game.consistency, before.game.consistency);
    assert!(w.career.as_ref().unwrap().editor.log[0].undone);
    assert!(editor::undo(&mut w, e.n).is_err(), "an undone edit is undone once");
}

#[test]
fn keep_leaves_the_ceiling_and_limit_where_they_are() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    w.people[k].player.attributes.set(Attr::Speed, 40.0);
    w.people[k].player.ceilings.set(Attr::Speed, 60.0);
    let e = editor::apply(&mut w, id, &edits(&[("a.speed", json!(99.0))]), true).unwrap();
    assert_eq!(e.changes.len(), 1);
    assert_eq!(w.people[k].player.ceilings.get(Attr::Speed), 60.0);
}

#[test]
fn a_bad_key_or_value_changes_nothing() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    let before = w.people[k].player.attributes;
    let same = before.get(Attr::Speed);
    assert!(editor::apply(&mut w, id, &edits(&[("a.speed", json!(99.0)), ("a.nonsense", json!(5.0))]), false).is_err());
    assert!(editor::apply(&mut w, id, &edits(&[("a.speed", json!("fast"))]), false).is_err());
    assert!(editor::apply(&mut w, id, &edits(&[("x.position", json!("Quarterbackish"))]), false).is_err());
    assert!(editor::apply(&mut w, id, &edits(&[("a.speed", json!(same))]), false).is_err(), "nothing changed");
    assert_eq!(w.people[k].player.attributes, before);
    assert!(w.career.as_ref().unwrap().editor.log.is_empty());
    // Numbers are held to their range.
    editor::apply(&mut w, id, &edits(&[("a.speed", json!(900.0))]), false).unwrap();
    assert_eq!(w.people[k].player.attributes.get(Attr::Speed), crate::attributes::RATING_BOUND);
}

#[test]
fn position_and_age_move_and_come_back() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    let (pos, age, born) = (w.people[k].player.position, w.people[k].age_on(w.today), w.people[k].born);
    let to = if pos.name() == "QB" { "WR" } else { "QB" };
    let e = editor::apply(&mut w, id, &edits(&[("x.position", json!(to)), ("x.age", json!((age + 2) as f64))]), false)
        .unwrap();
    assert_eq!(w.people[k].player.position.name(), to);
    assert_eq!(w.people[k].age_on(w.today), age + 2);
    editor::undo(&mut w, e.n).unwrap();
    assert_eq!(w.people[k].player.position, pos);
    assert_eq!(w.people[k].age_on(w.today), age);
    let _ = born;
}

#[test]
fn a_contract_is_rebuilt_from_its_terms_and_put_back() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    // No club, no contract to edit.
    let t = json!({ "years": 4, "apy": 30_000_000.0, "bonus_share": 0.25, "guarantee_share": 0.3, "no_trade": true });
    assert!(editor::apply(&mut w, id, &edits(&[("contract", t.clone())]), false).is_err());
    let year = w.year;
    w.people[k].pro = Some(Box::new(ProCareer::new(Some(0), Status::Roster, year)));
    let e = editor::apply(&mut w, id, &edits(&[("contract", t)]), false).unwrap();
    let c = w.people[k].pro.as_ref().unwrap().contract.clone().unwrap();
    assert_eq!(c.real_years(), 4);
    assert!((c.apy() - 30_000_000.0).abs() < 1.0, "{}", c.apy());
    assert!(c.no_trade && (c.signing_bonus - 30_000_000.0).abs() < 1.0, "a quarter of 120 million is the bonus");
    let v = editor::view(&w, id).unwrap();
    assert_eq!(v["contract"]["terms"]["years"], 4);
    editor::undo(&mut w, e.n).unwrap();
    assert!(w.people[k].pro.as_ref().unwrap().contract.is_none());
}

#[test]
fn a_nil_deal_is_set_and_put_back() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    let j = w.seat.and_then(|s| s.program).unwrap();
    w.people[k].stage = Stage::College;
    w.people[k].college = Some(j);
    assert!(w.people[k].cal.more.nil_deal.is_none());
    let e = editor::apply(&mut w, id, &edits(&[("nil", json!({ "amount": 750_000.0, "years": 3 }))]), false).unwrap();
    let d = w.people[k].cal.more.nil_deal.unwrap();
    assert_eq!(d.amount, 750_000.0);
    assert_eq!(d.years_left(), 3);
    editor::undo(&mut w, e.n).unwrap();
    assert!(w.people[k].cal.more.nil_deal.is_none());
    // 0 takes a deal away.
    editor::apply(&mut w, id, &edits(&[("nil", json!({ "amount": 500_000.0, "years": 1 }))]), false).unwrap();
    editor::apply(&mut w, id, &edits(&[("nil", json!({ "amount": 0.0, "years": 1 }))]), false).unwrap();
    assert!(w.people[k].cal.more.nil_deal.is_none());
}

#[test]
fn the_view_has_every_skill_and_a_limit_on_the_seventeen() {
    let (mut w, _, id) = boy();
    w.set_editor(true);
    let v = editor::view(&w, id).unwrap();
    let skills = v["skills"].as_array().unwrap();
    assert_eq!(skills.len(), crate::attributes::ATTRIBUTE_COUNT);
    assert_eq!(skills.iter().filter(|s| !s["limit"].is_null()).count(), crate::progression::LIMITED_COUNT);
    for g in v["groups"].as_array().unwrap() {
        for f in g["fields"].as_array().unwrap() {
            assert!(f["min"].as_f64().unwrap() < f["max"].as_f64().unwrap(), "{f}");
        }
    }
}

#[test]
fn a_padlocked_skill_is_put_back_and_nothing_sits_under_it_and_undo_opens_it() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    editor::apply(&mut w, id, &edits(&[("a.speed", json!(99.0))]), true).unwrap();
    let e = editor::lock(&mut w, id, "speed", true).unwrap();
    assert!(editor::lock(&mut w, id, "speed", true).is_err(), "locked once");
    assert!(editor::lock(&mut w, id, "strength", false).is_err(), "nothing to open");
    assert!(w.people[k].player.ceilings.get(Attr::Speed) >= 99.0, "the ceiling rises to the number");
    // Something moves him: put back at the next step.
    w.people[k].player.attributes.set(Attr::Speed, 60.0);
    w.people[k].player.ceilings.set(Attr::Speed, 70.0);
    editor::keep_locks(&mut w);
    let pl = &w.people[k].player;
    assert_eq!(pl.attributes.get(Attr::Speed), 99.0);
    assert!(pl.ceilings.get(Attr::Speed) >= 99.0);
    // Other skills are not held.
    w.people[k].player.attributes.set(Attr::Strength, 41.0);
    editor::keep_locks(&mut w);
    assert_eq!(w.people[k].player.attributes.get(Attr::Strength), 41.0);
    // The view and the log show the padlock.
    let v = editor::view(&w, id).unwrap();
    let sp = v["skills"].as_array().unwrap().iter().find(|s| s["key"] == "speed").unwrap();
    assert_eq!(sp["locked"], true);
    assert!(editor::log(&w, Some(id))[0]["changes"].to_string().contains("locked at 99"));
    // Typing a new number over a locked skill moves the padlock with it.
    editor::apply(&mut w, id, &edits(&[("a.speed", json!(95.0))]), false).unwrap();
    w.people[k].player.attributes.set(Attr::Speed, 50.0);
    editor::keep_locks(&mut w);
    assert_eq!(w.people[k].player.attributes.get(Attr::Speed), 95.0);
    // Undo opens it.
    editor::undo(&mut w, e.n).unwrap();
    assert!(w.career.as_ref().unwrap().editor.locks.is_empty());
    w.people[k].player.attributes.set(Attr::Speed, 50.0);
    editor::keep_locks(&mut w);
    assert_eq!(w.people[k].player.attributes.get(Attr::Speed), 50.0);
    // Opening by hand is its own edit, and its undo locks him again.
    let l = editor::lock(&mut w, id, "speed", true).unwrap();
    let o = editor::lock(&mut w, id, "speed", false).unwrap();
    assert!(w.career.as_ref().unwrap().editor.locks.is_empty());
    editor::undo(&mut w, o.n).unwrap();
    assert_eq!(w.career.as_ref().unwrap().editor.locks.len(), 1);
    editor::undo(&mut w, l.n).unwrap();
    assert!(w.career.as_ref().unwrap().editor.locks.is_empty());
}

#[test]
fn a_padlock_holds_through_a_year_of_the_clock_and_is_saved_with_the_career() {
    let (mut w, _, id) = boy();
    w.set_editor(true);
    let (mut free, _, idf) = boy();
    assert_eq!(id, idf, "the same world twice");
    free.set_editor(true);
    for x in [&mut w, &mut free] {
        // A year of games on the engine is nine tenths of this test, and
        // nothing here reads one.
        x.options.engine_from = Some(2100);
        editor::apply(x, id, &edits(&[("a.speed", json!(25.0))]), true).unwrap();
    }
    editor::lock(&mut w, id, "speed", true).unwrap();
    w.advance_year();
    free.advance_year();
    assert_eq!(man(&w, id).attributes.get(Attr::Speed), 25.0, "held through a year");
    assert!(
        man(&free, id).attributes.get(Attr::Speed) > 25.0,
        "the same boy unlocked grows: {}",
        man(&free, id).attributes.get(Attr::Speed)
    );
    let text = serde_json::to_string(&w.career.as_ref().unwrap().editor).unwrap();
    let back: crate::world::editor::Editor = serde_json::from_str(&text).unwrap();
    assert_eq!(back.locks, w.career.as_ref().unwrap().editor.locks);
}

/// A man by his id (the year moves people about in the book).
fn man(w: &World, id: u32) -> &crate::player::Player {
    &w.people.iter().find(|p| p.player.id == id).expect("still in the world").player
}

#[test]
fn the_note_on_his_page_says_what_you_changed_and_forgets_it_once_undone() {
    let (mut w, _, id) = boy();
    w.set_editor(true);
    assert!(editor::touched(&w, id).is_null(), "nothing of yours on him yet");
    // A tendency alone is an edit, but not of how he develops.
    editor::apply(&mut w, id, &edits(&[("n.0", json!(20.0))]), false).unwrap();
    let v = editor::touched(&w, id);
    assert_eq!(v["development"], json!(false));
    assert_eq!(v["kinds"], json!(["tendencies"]));
    editor::apply(&mut w, id, &edits(&[("a.speed", json!(99.0))]), false).unwrap();
    editor::lock(&mut w, id, "speed", true).unwrap();
    let v = editor::touched(&w, id);
    assert_eq!(v["development"], json!(true), "a skill and a padlock are his development");
    assert_eq!(v["edits"], json!(3));
    assert_eq!(v["kinds"][0], json!("skills"), "how he develops comes first");
    assert_eq!(v["locks"].as_array().unwrap().len(), 1);
    assert!(v["changes"][0]["label"].as_str().unwrap().starts_with("Padlock"), "newest first");
    // Undone edits and an opened padlock leave nothing behind.
    editor::lock(&mut w, id, "speed", false).unwrap();
    let n: Vec<u32> = w.career.as_ref().unwrap().editor.log.iter().map(|e| e.n).collect();
    for e in n.into_iter().rev() {
        editor::undo(&mut w, e).unwrap();
    }
    assert!(editor::touched(&w, id).is_null(), "every edit undone: no note");
}

/// The staffs that place him read his frame's height, so a new height moves
/// it with him, and an undo brings both back.
#[test]
fn a_new_height_moves_the_frame_his_staff_places_him_by() {
    let (mut w, k, id) = boy();
    w.set_editor(true);
    let was = w.people[k].player.body;
    editor::apply(&mut w, id, &edits(&[("b.height", json!(was.height.round() + 4.0))]), false).unwrap();
    let now = w.people[k].player.body;
    assert!((now.height - was.height).abs() > 3.0);
    assert!((now.frame_height - was.frame_height - (now.height - was.height)).abs() < 1e-9);
}
