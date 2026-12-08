//! The You page and Home's strip (coach life lane CS1): every part reads
//! in whole words and none of your people's numbers, the week is Monday to
//! Sunday with tonight in it, the strip says what the page says, and your
//! staff takes a late night off you once.

use afm_engine::world::data::Division;
use afm_engine::world::folk::you::{self, Night};
use afm_engine::world::scouting::film::time::Work;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use serde_json::{Value, json};

use crate::Game;

/// A married coach with two children, so every card has someone on it.
fn you_married() -> You {
    let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
    serde_json::from_value(json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 },
        "profile": { "status": "Married", "spouse": "Megan", "children": [["Emma", 2019], ["Jake", 2012]] }
    }))
    .unwrap()
}

/// A tiny world, your career at an FBS program, and a week played so your
/// readings are set and a week has turned; then on to a night your hours
/// keep you at the office.
fn game() -> Game {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you_married(), job, 7);
    w.scouting.film.work = Work::Junkie;
    w.scouting.film.week_work = None;
    for _ in 0..8 {
        w.advance_day();
    }
    let mut k = 0;
    while you::tonight(&w) != Night::Office {
        w.advance_day();
        k += 1;
        assert!(k < 21, "a late night at the office within three weeks");
    }
    let dir = std::env::temp_dir().join(format!("afm-life-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::new(dir);
    g.world = Some(w);
    g
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

/// Every string in a view.
fn strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Object(m) => m.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

/// Words a screen must never show, and no number with a point in it: your
/// people are read in words, never their numbers.
fn whole(s: &str) -> bool {
    let b = s.as_bytes();
    let point =
        (1..b.len().saturating_sub(1)).any(|i| b[i] == b'.' && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit());
    !point
        && !s.contains(['{', '}'])
        && !s.split(|c: char| !c.is_alphanumeric()).any(|t| ["NaN", "inf", "undefined", "null"].contains(&t))
}

#[test]
fn the_you_page_reads_whole() {
    let mut g = game();
    let v = ok(&mut g, "life_page", json!({}));
    let mut all = Vec::new();
    strings(&v, &mut all);
    for s in &all {
        assert!(whole(s), "a line that doesn't read whole: {s:?}");
    }
    // The three readings: a bar, words, which way the week takes it, why.
    let r = v["readings"].as_array().expect("the readings are set");
    assert_eq!(r.iter().map(|x| x["k"].as_str().unwrap()).collect::<Vec<_>>(), ["stress", "energy", "home"]);
    for x in r {
        let b = x["v"].as_f64().unwrap();
        assert!((0.0..=1.0).contains(&b), "{x}");
        for k in ["words", "toward", "why"] {
            assert!(!x[k].as_str().unwrap_or("").is_empty(), "{k} of {x}");
        }
    }
    assert!(r[0]["why"].as_str().unwrap().starts_with("What weighs: an FBS head coach's job"), "{}", r[0]["why"]);
    assert!(r[1]["why"].as_str().unwrap().contains("hours in the building"), "{}", r[1]["why"]);
    assert!(r[2]["why"].as_str().unwrap().contains("home needs"), "{}", r[2]["why"]);
    // The week: Monday to Sunday, tonight in it, the late nights counted.
    let days = v["week"]["days"].as_array().unwrap();
    assert_eq!(days.len(), 7);
    assert_eq!(days[0]["day"], "Mon");
    assert_eq!(days.iter().filter(|d| d["today"] == true).count(), 1);
    let late = days.iter().filter(|d| d["key"] == "office").count() as u64;
    assert_eq!(v["week"]["late"].as_u64(), Some(late), "the week's late nights are its office nights");
    assert_eq!(v["tonight"]["key"], "office");
    assert_eq!(v["tonight"]["free"], true);
    // A year of weeks for the lines, the newest last.
    assert!(!v["weeks"].as_array().unwrap().is_empty(), "a week has turned");
    // Your people as cards in words: your wife first, then each child.
    let cards = v["people"]["cards"].as_array().unwrap();
    assert_eq!(cards[0]["who"], "Your wife");
    assert!(cards[0]["name"].as_str().unwrap().starts_with("Megan"));
    let kids: Vec<&str> = cards.iter().filter(|c| c["kind"] == "child").map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(kids.len(), 2);
    assert!(kids[0].starts_with("Emma") && kids[1].starts_with("Jake"), "{kids:?}");
    // Your life as a timeline: the wedding and the children's births are
    // there from before the career, newest year first.
    let years: Vec<i64> = v["timeline"].as_array().unwrap().iter().map(|y| y["year"].as_i64().unwrap()).collect();
    assert!(years.windows(2).all(|p| p[0] > p[1]), "{years:?}");
    let texts: Vec<String> = v["timeline"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|y| y["rows"].as_array().unwrap().iter().map(|r| r["text"].as_str().unwrap().to_string()))
        .collect();
    assert!(texts.iter().any(|t| t == "Emma was born."), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Jake was born."), "{texts:?}");
    assert!(texts.iter().any(|t| t.starts_with("You married Megan")), "{texts:?}");
    // Your first day, with the job you started in, in the year it began.
    assert!(texts.iter().any(|t| t.starts_with("Your first day as head coach at ")), "{texts:?}");
}

#[test]
fn the_strip_says_what_the_page_says_and_your_staff_takes_tonight_once() {
    let mut g = game();
    let page = ok(&mut g, "life_page", json!({}));
    let home = ok(&mut g, "dashboard", json!({}));
    let strip = &home["life"];
    assert_eq!(strip["energy_words"], page["readings"][1]["words"]);
    assert_eq!(strip["next_home"], page["next_home"]);
    assert_eq!(strip["tonight"]["key"], "office");
    assert_eq!(strip["free"], true);
    assert_ne!(strip["next_home"]["when"], "Tonight", "a late night isn't a night at home");
    // Your staff takes tonight: you go home, once.
    let r = ok(&mut g, "home_tonight", json!({}));
    assert!(r["text"].as_str().unwrap().contains("go home tonight"), "{r}");
    assert_eq!(r["strip"]["tonight"]["key"], "freed");
    assert_eq!(r["strip"]["free"], false);
    assert_eq!(r["strip"]["next_home"]["when"], "Tonight");
    let page = ok(&mut g, "life_page", json!({}));
    let today: Vec<&Value> = page["week"]["days"].as_array().unwrap().iter().filter(|d| d["today"] == true).collect();
    assert_eq!(today[0]["key"], "freed");
    assert!(g.call("home_tonight", &json!({})).is_err(), "once a night");
}

#[test]
fn no_career_no_page() {
    let w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    assert!(super::page(&w).is_null());
    assert!(super::strip(&w).is_null());
}
