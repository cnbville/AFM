//! Your staff's read of where he stands on staying, on the portal desk,
//! his page and the talk page (sanity check J1): words only, never his
//! lean. The card in a talk he asked for is proved in the engine's
//! `tests/stay_seen.rs`, since only the engine opens a window.

use afm_engine::world::stay_seen::RISK_WORDS;
use serde_json::{Value, json};

use super::tests::{game, ok, talk};

/// Every number in a JSON value.
fn numbers(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Number(n) => out.push(n.to_string()),
        Value::Array(a) => a.iter().for_each(|x| numbers(x, out)),
        Value::Object(o) => o.values().for_each(|x| numbers(x, out)),
        _ => {}
    }
}

#[test]
fn the_talk_page_and_the_desk_show_your_staffs_read_in_words_only() {
    let (mut g, _, him) = game("stayread", false);
    let lean = 0.432_198_7;
    {
        let w = g.world.as_mut().unwrap();
        let i = afm_engine::world::folk::person(w, him).unwrap();
        let today = w.today;
        w.people[i].cal.lean = lean;
        w.people[i].cal.lean_events = vec![(today, "a backup at fall camp", lean)];
    }
    // The desk reads him in words: how set he is, how sure your staff is,
    // what they hear.
    let desk = ok(&mut g, "portal_desk", json!({}));
    let row = desk["roster"].as_array().unwrap().iter().find(|r| r["id"] == him).expect("he is on the desk").clone();
    assert!(RISK_WORDS.contains(&row["risk"].as_str().unwrap_or("")), "{row}");
    let stay = &row["stay"];
    assert!(RISK_WORDS.contains(&stay["word"].as_str().unwrap_or("")), "{stay}");
    assert!(stay["sure"].as_str().is_some_and(|x| !x.is_empty()), "{stay}");
    let mut n = Vec::new();
    numbers(stay, &mut n);
    assert!(n.is_empty(), "the desk's read is words: {n:?}");
    assert!(!desk.to_string().contains("0.4321"), "his lean never reaches the desk");
    // A talk he didn't ask for, even about his future, is no stay-or-go
    // talk: no card, and his lean stays off the page.
    let sid = talk(&mut g, him, "future");
    let v = ok(&mut g, "people_scene", json!({ "id": sid }));
    assert!(v["stay"].is_null(), "{}", v["stay"]);
    assert!(!v.to_string().contains("0.4321"), "his lean never reaches the page");
    // His page says what your staff reads, never his lean.
    let page = ok(&mut g, "people_player", json!({ "id": him }));
    assert!(!page.to_string().contains("0.4321"), "his lean never reaches his page");
}
