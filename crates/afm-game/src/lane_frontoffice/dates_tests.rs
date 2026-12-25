//! A date on your offer, on your desk (`docs/design/exploding-offers.md`):
//! his file says what you can put a day on and why not, your coordinator
//! reads it before you set it, the game asks once, the board and the class
//! plan show what it holds, he asks for more time in a letter you answer,
//! and a day that passes takes the offer with it.

use std::path::PathBuf;

use afm_engine::calendar::text::date_words;
use afm_engine::calendar::{Date, Weekday};
use afm_engine::world::deadlines::{Ends, State, yours};
use afm_engine::world::front_office::college as fc;
use afm_engine::world::front_office::signing_day::{Kind, Loss};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use super::place_tests::college_at;
use crate::Game;

fn home(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("afm-dates-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// Your desk with this year's seniors, and the ones whose offers can carry
/// a day, each with a rival's offer and none from you.
fn desk() -> (World, Vec<u32>) {
    let (mut w, mine) = college_at(true);
    w.add_class_aged(17);
    let rival = (0..w.programs.len())
        .find(|&j| {
            let p = &w.programs[j];
            j != mine && p.division == w.programs[mine].division && !afm_engine::world::ncaa::service_academy(p)
        })
        .unwrap();
    let ids: Vec<u32> = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.player.id).collect();
    let mut out = Vec::new();
    for id in ids {
        if yours::new_rule(&w, id).is_err() {
            continue;
        }
        let i = w.person_at(id).unwrap();
        if !w.people[i].cal.offers.contains(&rival) {
            w.people[i].cal.offers.push(rival);
        }
        out.push(id);
    }
    assert!(!out.is_empty(), "seniors who can commit to a date");
    (w, out)
}

/// Whether he holds your offer.
fn holds(w: &World, id: u32) -> bool {
    w.front_office.college.board.iter().any(|t| t.id == id && t.offered.is_some() && t.pulled.is_none())
}

fn offer(w: &mut World, id: u32) {
    let _ = fc::add(w, id);
    if !holds(w, id) {
        fc::offer(w, id).unwrap();
    }
}

fn game(w: World, name: &str) -> Game {
    let mut g = Game::new(home(name));
    g.world = Some(w);
    g
}

fn file(g: &mut Game, id: u32) -> Value {
    g.call("recruit_file", &json!({ "id": id })).unwrap()
}

fn row(g: &mut Game, id: u32) -> Value {
    let b = g.call("recruit_board", &json!({})).unwrap();
    b["rows"].as_array().unwrap().iter().find(|r| r["id"] == json!(id)).cloned().expect("his row")
}

/// The first of `ids` your staff reads one way once he holds your offer.
fn who(w: &mut World, ids: &[u32], by: Date, want: impl Fn(yours::Guess) -> bool) -> u32 {
    for &id in ids {
        offer(w, id);
        if yours::preview(w, id, by, yours::Ask::Place).is_ok_and(|p| want(p.guess)) {
            return id;
        }
    }
    panic!("a senior your staff reads that way, of {}", ids.len());
}

#[test]
fn you_name_a_day_and_the_board_and_his_file_say_so() {
    let (w, ids) = desk();
    let id = ids[0];
    let mut g = game(w, "set");
    // With no offer from you there is nothing to put a day on, and it says so.
    if !holds(g.world.as_ref().unwrap(), id) {
        let _ = fc::add(g.world.as_mut().unwrap(), id);
        let s = file(&mut g, id)["deadline"].clone();
        assert_eq!(s["can"], json!(false), "{s}");
        assert!(s["why"].as_str().unwrap().contains("offer"), "{s}");
    }
    offer(g.world.as_mut().unwrap(), id);
    let s = file(&mut g, id)["deadline"].clone();
    assert_eq!(s["can"], json!(true), "{s}");
    let today = g.world.as_ref().unwrap().today;
    let pick = Date(s["pick"].as_i64().unwrap() as i32);
    let last = yours::last_day(g.world.as_ref().unwrap());
    assert!(pick == last || (pick.weekday() == Weekday::Sun && today.days_to(pick) >= yours::FAIR_NOTICE), "{s}");
    let days = s["days"].as_array().unwrap();
    assert!(days.iter().any(|d| d["d"] == json!(pick.0)), "the day it opens on is on the menu: {s}");
    assert!(days.iter().all(|d| d["in"].as_i64().unwrap() >= 1) && days.last().unwrap()["d"] == json!(last.0), "{s}");

    // Your coordinator reads it before you set it; a day that can't be
    // named says why, and so does a number that isn't bigger.
    let ask = json!({ "id": id, "date": pick.0, "what": "place" });
    let r = g.call("recruit_date_read", &ask).unwrap();
    assert!(r["words"].is_string() && r["tone"].is_string(), "{r}");
    assert!(!r["good"].as_array().unwrap().is_empty() || !r["bad"].as_array().unwrap().is_empty(), "with why: {r}");
    let r = g.call("recruit_date_read", &json!({ "id": id, "date": today.0, "what": "place" })).unwrap();
    assert!(r["not"].is_string(), "{r}");
    let r = g.call("recruit_date_read", &json!({ "id": id, "date": pick.0, "what": "money", "nil": 0 })).unwrap();
    assert!(r["not"].is_string(), "{r}");

    // The game asks first; nothing changes until your yes.
    let name = w_name(&g, id);
    let no = g.call("recruit_date_set", &ask).unwrap_err();
    assert!(no.contains(&name) && no.contains("confirm"), "{no}");
    assert!(yours::open(g.world.as_ref().unwrap(), id).is_none());
    let mut yes = ask.clone();
    yes["confirmed"] = json!(true);
    g.call("recruit_date_set", &yes).unwrap();
    let w = g.world.as_ref().unwrap();
    let x = yours::open(w, id).expect("his date runs");
    assert_eq!((x.by, x.ends), (pick, Ends::Place));

    // The board, the class plan and his file show it.
    let r = row(&mut g, id);
    assert_eq!(r["due"]["place"], json!(true), "{r}");
    assert_eq!(r["due"]["in"], json!(today.days_to(pick)));
    let b = g.call("recruit_board", &json!({})).unwrap();
    assert_eq!(b["class"]["held"], json!(1), "your class holds his place");
    let f = file(&mut g, id);
    let o = &f["deadline"]["open"];
    assert_eq!(o["d"], json!(pick.0), "{o}");
    assert!(o["read"].is_string() && o["what"] == json!("his place"), "{o}");
    assert_eq!(f["deadline"]["can"], json!(false), "one date at a time");
    assert!(
        f["schools"].as_array().unwrap().iter().any(|s| s["status"].as_str().unwrap_or("").contains("your date")),
        "his list of schools says it: {}",
        f["schools"]
    );
    let moves = g.call("moves", &json!({ "id": id })).unwrap();
    let mv = moves.as_array().unwrap().iter().find(|m| m["k"] == json!("date")).cloned().expect("the More menu has it");
    assert!(mv["t"].as_str().unwrap().starts_with("Your date"), "{mv}");
    // The calendar carries it too.
    assert!(
        b["calendar"]["dates"].as_array().unwrap().iter().any(|d| d["text"].as_str().unwrap().contains(&name)),
        "{}",
        b["calendar"]["dates"]
    );

    // Taken off, he can take his time, and the file says how it ended.
    assert!(g.call("recruit_date_off", &json!({ "id": id })).is_err(), "the game asks first");
    g.call("recruit_date_off", &json!({ "id": id, "confirmed": true })).unwrap();
    let f = file(&mut g, id);
    assert!(f["deadline"]["open"].is_null() && f["deadline"]["last"].is_string(), "{}", f["deadline"]);
    assert!(row(&mut g, id)["due"].is_null());
}

fn w_name(g: &Game, id: u32) -> String {
    let w = g.world.as_ref().unwrap();
    w.people[w.person_at(id).unwrap()].name.clone()
}

#[test]
fn he_asks_for_more_time_in_a_letter_you_answer() {
    let (mut w, ids) = desk();
    let by = w.today.add(14).min(yours::last_day(&w).add(-1));
    let id = ids[0];
    offer(&mut w, id);
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    // He asked tonight.
    let d = w.today;
    let k = w.deadlines.dates.iter().position(|x| x.id == id).unwrap();
    w.deadlines.dates[k].asked = Some(d);
    w.deadlines.dates[k].answers = by;
    w.deadlines.told.push((id, d, "his mother hasn't seen the campus yet".into()));
    let mut g = game(w, "asks");
    assert_eq!(row(&mut g, id)["due"]["asked"], json!(true), "the board says he asked");
    let f = file(&mut g, id);
    assert!(f["deadline"]["open"]["asked"].is_string(), "{}", f["deadline"]);
    assert_eq!(f["deadline"]["open"]["why"], json!("his mother hasn't seen the campus yet"));

    let w = g.world.as_mut().unwrap();
    w.advance_day();
    crate::lane_core::mail::after_days(w);
    let m = w
        .career
        .as_ref()
        .unwrap()
        .desk
        .mails
        .iter()
        .find(|m| m.subject.contains("asks for more time"))
        .cloned()
        .expect("the letter he asks in");
    assert_eq!((m.answers.len(), m.answer_by), (2, Some(by)), "{m:?}");
    assert!(m.body.join(" ").contains("his mother hasn't seen the campus yet"), "{:?}", m.body);
    // You give him the week he asked for.
    let slid = w.deadlines.names.iter().map(|n| n.2).sum::<f32>();
    g.call("mail_answer", &json!({ "id": m.id, "pick": 0 })).unwrap();
    let w = g.world.as_ref().unwrap();
    let x = yours::open(w, id).expect("his date still runs");
    assert!(x.by > by && x.more == 1, "{x:?}");
    assert_eq!(w.deadlines.names.iter().map(|n| n.2).sum::<f32>(), slid, "asked for, it costs your word nothing");
    assert!(row(&mut g, id)["due"]["asked"] == json!(false), "and the board no longer says he asks");
}

#[test]
fn with_the_board_handed_over_the_letter_says_why_the_day_cant_move() {
    use afm_engine::world::front_office::{Duty, Owner};
    let (mut w, ids) = desk();
    let by = w.today.add(14).min(yours::last_day(&w).add(-1));
    let id = ids[0];
    offer(&mut w, id);
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    let d = w.today;
    let x = w.deadlines.dates.iter_mut().find(|x| x.id == id).unwrap();
    (x.asked, x.answers) = (Some(d), by);
    // Your staff runs the board from tonight, and the day you gave runs on.
    w.front_office.set_owner(Duty::Board, Owner::Staff);
    w.advance_day();
    crate::lane_core::mail::after_days(&mut w);
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let m = mails.iter().find(|m| m.subject.contains("asks for more time")).expect("the letter he asks in");
    let body = m.body.join(" ");
    assert!(body.contains("Your recruiting coordinator runs the board now"), "{body}");
    assert!(!body.contains("signing day is next"), "{body}");
    assert_eq!(m.answers.len(), 1, "only that the date stands: {m:?}");
}

#[test]
fn a_day_that_passes_takes_the_offer_and_the_letter_says_why() {
    let (mut w, ids) = desk();
    let by = w.today.add(3);
    assert!(by <= yours::last_day(&w), "a day this soon can be named");
    let id = who(&mut w, &ids, by, |g| g == yours::Guess::LetsItGo);
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    while w.today <= by {
        w.advance_day();
        crate::lane_core::mail::after_days(&mut w);
    }
    let x = *yours::last(&w, id).expect("kept");
    assert!(matches!(x.state, State::Gone(d) if d == by), "{x:?}");
    assert!(!holds(&w, id), "the offer went with the day");
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let m = mails.iter().find(|m| m.subject.ends_with("lets your date pass")).expect("the letter");
    assert!(m.body.iter().any(|b| b.contains("his place is open again")), "{:?}", m.body);
    assert!(mails.iter().any(|m| m.subject.starts_with("Tomorrow is")), "and the morning before it");
    let mut g = game(w, "passed");
    let f = file(&mut g, id);
    let s = &f["deadline"];
    assert!(s["last"].as_str().unwrap().contains("passed without his word"), "{s}");
    assert_eq!((s["can"].clone(), s["again"].clone()), (json!(false), json!(true)), "{s}");
    // Offered again so soon, the game says what it costs before you do it.
    let no = g.call("recruit_offer", &json!({ "id": id })).unwrap_err();
    assert!(no.contains("date"), "{no}");
}

/// A man whose offer ran out with your date picks another school: you still
/// hear of it, and the letter says it was the date, not a race you lost.
#[test]
fn a_man_your_date_let_go_picks_another_school_and_the_letter_says_so() {
    let (mut w, ids) = desk();
    let by = w.today.add(3);
    let id = who(&mut w, &ids, by, |g| g == yours::Guess::LetsItGo);
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    while w.today <= by {
        w.advance_day();
        crate::lane_core::mail::after_days(&mut w);
    }
    assert!(!holds(&w, id), "the offer went with the day");
    let i = w.person_at(id).unwrap();
    let to = w.people[i].cal.offers[0];
    // He gives his word there tonight, and your desk keeps why it wasn't you
    // (`signing_day::chose`).
    let d = w.today;
    let why = format!("Your offer had run out on {} without his word: he wanted more time.", date_words(by));
    w.front_office.college.sign_days.losses.push(Loss { id, date: d, to, kind: Kind::Dated, why, open: None });
    w.people[i].cal.commit = Some((to, d, false));
    w.kept = Default::default();
    w.advance_day();
    crate::lane_core::mail::after_days(&mut w);
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let m = mails.iter().find(|m| m.subject.contains(" picks ") && m.ids.contains(&id)).expect("the letter");
    assert!(m.body[0].ends_with("Our offer to him had run out."), "{:?}", m.body);
    assert!(m.body.iter().any(|b| b.contains("your dates can be waited out")), "{:?}", m.body);
    assert!(m.why.len() == 1 && m.why[0].contains(" without his word: "), "{:?}", m.why);
}

#[test]
fn days_that_end_together_come_in_one_letter() {
    let (mut w, ids) = desk();
    let by = w.today.add(3);
    let passes = |g| g == yours::Guess::LetsItGo;
    let one = who(&mut w, &ids, by, passes);
    yours::set(&mut w, one, by, yours::Ask::Place).unwrap();
    let rest: Vec<u32> = ids.iter().copied().filter(|&x| x != one).collect();
    let two = who(&mut w, &rest, by, passes);
    yours::set(&mut w, two, by, yours::Ask::Place).unwrap();
    while w.today <= by {
        w.advance_day();
        crate::lane_core::mail::after_days(&mut w);
    }
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let of = |end: &str| mails.iter().filter(|m| m.subject.ends_with(end)).collect::<Vec<_>>();
    for (end, first) in [("run out tomorrow", "2 of your dates"), ("let your dates pass", "2 recruits")] {
        let list = of(end);
        assert_eq!(list.len(), 1, "one letter that they {end}");
        let m = list[0];
        assert!(m.subject.starts_with(first), "{}", m.subject);
        assert_eq!((m.table.len(), m.count), (3, 2), "a row each under the head: {:?}", m.table);
        for id in [one, two] {
            assert!(m.ids.contains(&id) && m.table.iter().any(|r| r[0].contains(&id.to_string())), "{:?}", m.table);
        }
        assert!(m.table.iter().all(|r| r.len() == m.table[0].len()), "{:?}", m.table);
    }
    let over = of("let your dates pass")[0];
    assert!(over.table[1..].iter().all(|r| r[2].len() > 5), "each with his reason: {:?}", over.table);
    assert!(of("lets your date pass").is_empty() && !mails.iter().any(|m| m.subject.starts_with("Tomorrow is")));
}

#[test]
fn a_day_of_commitments_names_the_men_your_date_brought() {
    let (mut w, ids) = desk();
    let Some(crate::views::TeamRef::College(mine)) = crate::views::mine(&w) else { panic!("a college seat") };
    let (dated, free) = (ids[0], ids[1]);
    let by = w.today.add(14).min(yours::last_day(&w).add(-1));
    offer(&mut w, dated);
    offer(&mut w, free);
    yours::set(&mut w, dated, by, yours::Ask::Place).unwrap();
    // Both say yes tonight, one of them because the day was running.
    let d = w.today;
    for x in w.deadlines.dates.iter_mut().filter(|x| x.id == dated) {
        (x.state, x.soft) = (State::Yes(d), 0.6);
    }
    for id in [dated, free] {
        let i = w.person_at(id).unwrap();
        w.people[i].cal.commit = Some((mine, d, false));
    }
    w.kept = Default::default();
    w.advance_day();
    crate::lane_core::mail::after_days(&mut w);
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let m = mails.iter().find(|m| m.subject.starts_with("Commitments:")).expect("the day's letter");
    let at = m.table[0].iter().position(|h| h == "Why us").unwrap();
    let why = |id: u32| m.table.iter().find(|r| r[0].contains(&id.to_string())).expect("his row")[at].clone();
    assert!(why(dated).starts_with("Your date of ") && why(dated).contains(" pushed him. "), "{}", why(dated));
    assert!(!why(free).contains("our date"), "no date, nothing to say: {}", why(free));
    assert!(m.body.iter().any(|b| b.starts_with("One of them said yes because your date was running")), "{:?}", m.body);
}
