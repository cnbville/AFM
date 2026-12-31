//! A pay cut asked for in a talk is on his deal once you confirm
//! (2026-12-30): your college player's and your pro's, with a number or
//! with his, and what the ear's words for the number come to.

use afm_engine::world::folk::person;
use afm_engine::world::front_office::college as desk;
use afm_engine::world::pro::money;
use serde_json::{Value, json};

use super::super::ear::{EAR, less_pay};
use super::super::voice::VOICE;
use super::tests::{act, ear, ok, paying_game, say, talk, voice};
use crate::live_talk::persona::calls::tests as calls_tests;

#[test]
fn the_number_in_a_pay_cut() {
    for (v, x) in [
        ("to 8000000", 8.0e6),
        ("to $8,500,000", 8.5e6),
        ("less 3000000", -3.0e6),
        ("less 3 million", -3.0e6),
        ("less 25%", -0.25),
        ("to 75%", -0.25),
        ("cut to 400k", 4.0e5),
        ("1200000", 1.2e6),
    ] {
        assert_eq!(less_pay(v), Some(x), "{v}");
    }
    for v in ["", "a pay cut", "less 0", "to 100%"] {
        assert_eq!(less_pay(v), None, "{v}");
    }
}

fn cut(value: &str) -> Value {
    let mut a = act("request", "pay_cut", "", "");
    a["value"] = value.into();
    a["words"] = "take less this year".into();
    a
}

fn the_card(v: &Value) -> Value {
    v["confirm"].as_array().and_then(|c| c.first()).cloned().unwrap_or_else(|| panic!("a card: {v}"))
}

#[test]
fn your_college_players_yes_is_on_his_deal() {
    let (mut g, f, him) = paying_game("cut-college", true);
    let f = f.unwrap();
    {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        let p = w.people[i].college.unwrap();
        w.programs[p].collective.budget = 5_000_000.0;
        w.programs[p].collective.school = 2_000_000.0;
        w.people[i].cal.lean = 0.0;
        desk::fill_deals(w);
        desk::clear_deals(w).unwrap();
        desk::set_deal(w, him, Some(400_000.0), None).unwrap();
        // Then the going rate falls below what he makes.
        w.programs[p].collective.budget = 250_000.0;
        w.programs[p].collective.school = 100_000.0;
        w.people[i].cal.lean = 0.0;
    }
    let id = talk(&mut g, him, "role");
    // No number: he names his.
    f.push(EAR, Ok(ear(vec![cut("")], vec![], false)));
    f.push(VOICE, Ok(voice("I could do a little less, Coach.", "")));
    let v = say(&mut g, id, "Would you take a pay cut so I can go get us a tackle?");
    assert_eq!(v["state"], "done", "{v}");
    assert!(v["confirm"].as_array().is_none_or(|c| c.is_empty()), "nothing to confirm yet: {v}");
    let told = f.asked().into_iter().rev().find(|r| r.label == VOICE).unwrap().user;
    assert!(told.contains("He'd take less to be here"), "{told}");
    let was = desk::deal_now(g.world.as_ref().unwrap(), him).unwrap();
    // Your own number against his, as the ear hears "How about 390?".
    let mut mine = act("answer", "counter", "", "");
    mine["value"] = "390000".into();
    mine["words"] = "how about 390".into();
    f.push(EAR, Ok(ear(vec![mine], vec![], false)));
    f.push(VOICE, Ok(voice("That works, Coach.", "")));
    let v = say(&mut g, id, "How about 390?");
    assert!(the_card(&v)["text"].as_str().unwrap().contains("$400,000 to $390,000"), "{v}");
    // You go back to his number instead.
    f.push(EAR, Ok(ear(vec![cut("")], vec![], false)));
    f.push(VOICE, Ok(voice("I told you mine.", "")));
    say(&mut g, id, "Hold on. Say your number again.");
    // You take it: the card, then his deal.
    let mut yes = act("answer", "accept", "", "");
    yes["words"] = "done, that works".into();
    f.push(EAR, Ok(ear(vec![yes], vec![], false)));
    f.push(VOICE, Ok(voice("Alright, Coach.", "")));
    let v = say(&mut g, id, "Done. That works for me.");
    let c = the_card(&v);
    assert!(c["text"].as_str().unwrap().starts_with("Cut "), "{c}");
    assert_eq!(desk::deal_now(g.world.as_ref().unwrap(), him).unwrap(), was, "nothing before you confirm");
    let mut args = c["args"].clone();
    args["yes"] = true.into();
    let done = ok(&mut g, "talk_confirm", args);
    assert!(done.to_string().contains("took a pay cut"), "{done}");
    let (s, k) = desk::deal_now(g.world.as_ref().unwrap(), him).unwrap();
    assert!(s + k < was.0 + was.1 - 1_000.0, "{was:?} -> {s} {k}");
}

#[test]
fn your_pros_agent_cuts_his_pay_on_your_confirm() {
    let (mut g, f, t, him) = calls_tests::game("cut-pro", true);
    let f = f.unwrap();
    let year = {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        let year = w.year;
        w.today = afm_engine::calendar::Date::ymd(year, 3, 25);
        let c = w.people[i].pro.as_mut().unwrap();
        (c.credited, c.accrued) = (8, 8);
        let mut k = money::build(t, money::Kind::Veteran, year - 1, &money::Terms::flat(2, 40.0e6));
        for y in &mut k.years {
            y.guaranteed = 0.0;
        }
        c.contract = Some(k);
        c.season_mut(year);
        year
    };
    let pay = |g: &crate::Game| {
        let w = g.world.as_ref().unwrap();
        let k = w.people[person(w, him).unwrap()].pro.as_ref().unwrap().contract.as_ref().unwrap();
        k.year(year).unwrap().pay()
    };
    let id = ok(&mut g, "talk_agent", json!({ "id": him }))["scene"].as_u64().unwrap() as u32;
    ok(&mut g, "people_scene", json!({ "id": id }));
    f.push(EAR, Ok(ear(vec![cut("less 2000000")], vec![], false)));
    f.push(VOICE, Ok(voice("He'll do that.", "")));
    let v = say(&mut g, id, "I need him to take two million less this year.");
    let c = the_card(&v);
    assert!(c["text"].as_str().unwrap().contains("from $40,000,000 to $38,000,000"), "{c}");
    assert_eq!(pay(&g), 40.0e6);
    let mut args = c["args"].clone();
    args["yes"] = true.into();
    let done = ok(&mut g, "talk_confirm", args);
    assert!(done.to_string().contains("took a pay cut"), "{done}");
    // Two million off a man others would pay half as much is nothing to him.
    assert!((pay(&g) - 38.0e6).abs() < 1.0, "{}", pay(&g));
}
