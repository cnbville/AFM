//! The deal table and the promise list on the talk page (boards 3 and 5):
//! the table comes with a deal and holds what both sides said, a talk about
//! his role shows no money, and every measure has its words.

use std::sync::Arc;

use afm_ai::Fake;
use afm_engine::calendar::Level;
use afm_engine::positions::Position;
use afm_engine::world::folk::persona::talk::store;
use afm_engine::world::folk::persona::terms::{Give, Offer};
use afm_engine::world::folk::usage::MEASURES;
use afm_engine::world::front_office::{dollars, nfl};
use afm_engine::world::pro::money;
use serde_json::{Value, json};

use super::super::calls::tests as calls_tests;
use super::super::table;
use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, ok, say, talk, voice};
use crate::Game;

fn section(g: &mut Game, sid: u32, k: &str) -> Option<Value> {
    let s = ok(g, "people_scene", json!({ "id": sid }));
    s["talk"]["right"].as_array()?.iter().find(|x| x["k"] == k).cloned()
}

fn line<'a>(deal: &'a Value, l: &str) -> Option<&'a Value> {
    deal["rows"].as_array().unwrap().iter().find(|r| r["l"] == l)
}

fn offer(g: &mut Game, f: &Arc<Fake>, sid: u32, deal: &str, gives: Value) -> Value {
    let mut a = act("offer", "", "", "");
    a["deal"] = json!(deal);
    a["words"] = json!("the offer");
    a["gives"] = gives;
    f.push(EAR, Ok(ear(vec![a], vec![], false)));
    f.push(VOICE, Ok(voice("Let me look at that.", "")));
    let v = say(g, sid, "Here is where we are.");
    assert_eq!(v["state"], "done", "{v}");
    v
}

/// A short offer to his agent: your numbers beside his counter, the rows
/// between you marked, and your offer against the cap.
#[test]
fn a_contract_call_shows_your_offer_beside_his_counter() {
    let (mut g, f, _, id) = calls_tests::game("table", true);
    let f = f.unwrap();
    let sid = ok(&mut g, "talk_agent", json!({ "id": id }))["scene"].as_u64().unwrap() as u32;
    assert_eq!(section(&mut g, sid, "deal"), None, "nothing is on the table before a number is said");
    let ask = nfl::asking(g.world.as_ref().unwrap(), id).unwrap();
    let apy = (ask.apy * 0.8 / 1.0e5).round() * 1.0e5;
    let gives =
        json!([{ "give": "money", "number": apy, "who": "" }, { "give": "years", "number": ask.years, "who": "" }]);
    offer(&mut g, &f, sid, "Contract", gives);
    let deal = section(&mut g, sid, "deal").expect("the deal is on the table");
    assert_eq!(deal["cols"].as_array().unwrap().len(), 2, "{deal}");
    assert!(deal["cols"][1].as_str().unwrap().ends_with(" counter"), "{deal}");
    let year = line(&deal, "A year").unwrap();
    assert_eq!(year["c"][0], json!(dollars(apy)), "your number as you said it: {deal}");
    let said = g.world.as_ref().unwrap().front_office.nfl.talk(id).and_then(|t| t.ask).unwrap();
    assert_eq!(year["c"][1], json!(dollars(said.apy)), "his number as he said it: {deal}");
    assert_eq!(year["hot"], json!(true));
    assert_eq!(line(&deal, "Years").unwrap()["hot"], json!(false));
    // The chart is the desk's own preview of the same deal.
    let bars = deal["chart"]["bars"].as_array().unwrap();
    assert!(bars.len() >= ask.years as usize, "{deal}");
    assert!(deal["chart"]["note"].as_str().unwrap().starts_with("Cap room after it: "), "{deal}");
    // The one on the phone is his agent: no list of what to promise a player.
    assert_eq!(section(&mut g, sid, "promises"), None);
}

/// Less pay asked of his agent: the cut against what he makes today, never
/// laid out as a new contract.
#[test]
fn a_pay_cut_shows_against_what_he_makes() {
    let (mut g, f, t, id) = calls_tests::game("table-cut", true);
    let f = f.unwrap();
    {
        let w = g.world.as_mut().unwrap();
        let i = afm_engine::world::folk::person(w, id).unwrap();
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
    }
    let sid = ok(&mut g, "talk_agent", json!({ "id": id }))["scene"].as_u64().unwrap() as u32;
    let mut a = act("request", "pay_cut", "", "");
    a["value"] = json!("less 2000000");
    a["words"] = json!("take less this year");
    f.push(EAR, Ok(ear(vec![a], vec![], false)));
    f.push(VOICE, Ok(voice("He'll do that.", "")));
    say(&mut g, sid, "I need him to take two million less this year.");
    let deal = section(&mut g, sid, "deal").expect("the cut is on the table");
    assert_eq!(deal["title"], "The pay cut on the table");
    assert_eq!(line(&deal, "Pay this league year").unwrap()["c"][0], "$38,000,000", "{deal}");
    assert!(deal["text"].as_str().unwrap().starts_with("He makes $40,000,000 this league year today."), "{deal}");
    assert!(deal["chart"].is_null() && line(&deal, "Years").is_none(), "{deal}");
}

/// A trade call: what you send beside what you get.
#[test]
fn a_trade_call_shows_both_sides() {
    let (mut g, _f, t, _) = calls_tests::game("table-gm", true);
    let (club, his) = {
        let w = g.world.as_ref().unwrap();
        let club = (0..w.clubs.len())
            .find(|&c| c != t && afm_engine::world::franchise::active_in(w, c, w.year) && !w.clubs[c].roster.is_empty())
            .unwrap();
        (club, w.people[w.clubs[club].roster[0]].player.id)
    };
    let o = Offer { gives: vec![Give::Player(his), Give::Pick(6)], ..Default::default() };
    let sid = ok(&mut g, "talk_gm", json!({ "club": club, "id": his }))["scene"].as_u64().unwrap() as u32;
    assert_eq!(section(&mut g, sid, "deal"), None);
    // The offer as his counter left it on the talk.
    let w = g.world.as_mut().unwrap();
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
    let room = super::room_of(w, &s);
    w.folk.live.persona.open.retain(|x| x.scene != sid);
    let mut open = store::Open::new(sid, &room);
    open.counter = Some(store::OnTable { line: 1, gives: vec![Give::Pick(5)], offer: Some(o), ..Default::default() });
    w.folk.live.persona.open.push(open);
    let deal = section(&mut g, sid, "deal").expect("the trade is on the table");
    assert_eq!(deal["cols"], json!(["You send", "You get"]));
    let man = format!("[[p:{his}|");
    assert!(line(&deal, "Players").unwrap()["c"][1].as_str().unwrap().starts_with(&man), "{deal}");
    assert!(line(&deal, "Picks").unwrap()["c"][0].as_str().unwrap().contains("sixth-round"), "{deal}");
    let more = line(&deal, "Also wants").unwrap();
    assert!(more["c"][0].as_str().unwrap().contains("fifth-round") && more["hot"] == json!(true), "{deal}");
}

/// A talk about his role: what you can promise him at his position, your
/// word on it marked once given, and no money anywhere.
#[test]
fn a_talk_about_his_role_lists_promises_and_no_money() {
    let (mut g, _f, him) = game("table-role", true);
    let sid = talk(&mut g, him, "role");
    assert_eq!(section(&mut g, sid, "deal"), None, "nothing is on the table");
    let list = section(&mut g, sid, "promises").expect("what you can promise");
    assert!(!list.to_string().contains('$'), "{list}");
    let pos = {
        let w = g.world.as_ref().unwrap();
        w.people[afm_engine::world::folk::person(w, him).unwrap()].player.position
    };
    let cards = list["cards"].as_array().unwrap();
    let want = MEASURES.iter().filter(|m| m.spots.contains(&pos) && !table::idle(pos, m.key)).count();
    assert_eq!(cards.len(), want, "{pos:?}: {list}");
    assert!(cards.iter().all(|c| c["has"] == json!(false)));
    // One you gave him comes first, marked.
    let key = MEASURES.iter().rev().find(|m| m.spots.contains(&pos) && !table::idle(pos, m.key)).unwrap().key;
    let (u, title, _) = table::offered(pos, Level::College, key).unwrap();
    {
        use afm_engine::world::folk::promise::Terms;
        use afm_engine::world::folk::talks::{Promise, PromiseKind, PromiseTo};
        let w = g.world.as_mut().unwrap();
        let p: Promise = serde_json::from_value(json!({
            "to": PromiseTo::Player(him), "kind": PromiseKind::Usage, "made": w.today, "due": w.today.add(60),
            "public": false, "kept": null, "who": "him", "terms": Terms { usage: Some(u), ..Default::default() }
        }))
        .unwrap();
        w.folk.promises.push(p);
    }
    let list = section(&mut g, sid, "promises").unwrap();
    assert_eq!((&list["cards"][0]["title"], &list["cards"][0]["has"]), (&json!(title), &json!(true)), "{list}");
    // His life is no place for a list of promises.
    let (mut g, _f, him) = game("table-life", true);
    let sid = talk(&mut g, him, "life");
    assert_eq!(section(&mut g, sid, "promises"), None);
}

/// With no key the page keeps today's moves: neither block is sent.
#[test]
fn with_no_key_neither_is_sent() {
    let (mut g, _, him) = game("table-nokey", false);
    let sid = talk(&mut g, him, "role");
    assert_eq!(section(&mut g, sid, "promises"), None);
    assert_eq!(section(&mut g, sid, "deal"), None);
}

/// Every measure has its words at every position it fits, and the line you
/// would say names the number it is judged on.
#[test]
fn every_measure_has_its_words() {
    for pos in Position::ALL {
        for m in MEASURES.iter().filter(|m| m.spots.contains(&pos)) {
            let (u, title, line) =
                table::offered(pos, Level::College, m.key).unwrap_or_else(|| panic!("{pos:?} {}: no words", m.key));
            assert!(!title.is_empty());
            if !u.share && u.n > 0.0 {
                let n = format!("at least {} ", u.n.round() as u32);
                assert!(line.contains(&n), "{pos:?} {}: {line} against {u:?}", m.key);
            }
        }
    }
}
