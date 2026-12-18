//! Donors on the mind (lane MT1), on the fake: a typed line to a booster
//! of yours is one call to his mind with his picture from the world, his
//! money booked once in real terms on his own book, money on a recruit
//! held, a figure he books past his means sent back to him once, and his
//! trust and warmth moved once at the talk's end.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use afm_ai::Fake;
use afm_ai::fake::body;
use afm_engine::world::capital::book::State;
use afm_engine::world::capital::donors;
use afm_engine::world::data::Division;
use afm_engine::world::folk::cast::{self, CastRef, Role};
use afm_engine::world::folk::persona::{Them, office};
use afm_engine::world::folk::{Team, scene::Kind};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{Stage, World, WorldOptions};
use serde_json::{Value, json};

use super::super::MIND;
use crate::Game;

fn you() -> You {
    let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
    serde_json::from_value(json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

/// The tiny world with your career at a college, its donors built, one of
/// them seated as your booster, and a five-star of the coming class the
/// program offered: (world, program, donor id, him, recruit's name).
fn world() -> (World, usize, u32, Them, String) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    // A day of the world draws the program's donors.
    if w.capital.donors.is_empty() {
        w.advance_day();
    }
    let p = w.seat.and_then(|s| s.program).unwrap();
    let r = CastRef::new(Team::College(p), Role::Booster, 0);
    let term = cast::get(&w, r).term;
    for d in w.capital.donors.iter_mut().filter(|d| d.cast == Some((0, term))) {
        d.cast = None;
    }
    let k = donors::of(&w, p)[0];
    let d = &mut w.capital.donors[k];
    d.cast = Some((0, term));
    d.capacity = 4.0e6;
    let id = d.id;
    w.add_class_aged(17);
    let class = afm_engine::world::front_office::college::next_class(&w);
    let i = (0..w.people.len()).rev().find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let x = &mut w.people[i];
    x.class_of = class;
    x.cal.signed = None;
    x.cal.commit = None;
    x.cal.offers.push(p);
    x.stars = 5;
    let name = x.name.clone();
    (w, p, id, Them::Cast(r, term), name)
}

fn game(name: &str) -> (Game, Arc<Fake>, u32, usize, u32, String) {
    let path: PathBuf = std::env::temp_dir().join(format!("afm-mind-mt1-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let mut g = Game::new(path);
    let (mut w, p, id, him, recruit) = world();
    let sid = office::sit::start(&mut w, him, None).expect("a sit-down with your booster");
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    g.ai.minds = true;
    ok(&mut g, "people_scene", json!({ "id": sid }));
    (g, f, sid, p, id, recruit)
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn say(g: &mut Game, id: u32, text: &str) -> Value {
    let t = ok(g, "people_say", json!({ "id": id, "text": text }))["ticket"].as_u64().unwrap();
    let start = Instant::now();
    loop {
        let v = ok(g, "ai_poll", json!({ "ticket": t }));
        if v["state"] != "wait" || start.elapsed() > Duration::from_secs(5) {
            return v;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn record(line: &str, decision: Value, trust: (&str, &str)) -> Value {
    json!({
        "line": line,
        "note": "He made his case plainly.",
        "decision": decision,
        "coach_word": null,
        "my_word": null,
        "claims": [],
        "standing": {"trust": trust.0, "trust_by": trust.1, "mood": "same", "mood_by": "none"},
        "motive": null,
        "came_across": {"heat": "calm", "language": "clean", "aimed_at": "the work", "care": "some", "style": "told"}
    })
}

fn give(amount: f64, recruit: Option<&str>) -> Value {
    json!({"move": "give", "terms": "", "reason": "I believe in what he's building", "wait": null,
        "money": [{"amount": amount, "way": "now", "years": 1, "room": null, "recruit": recruit}]})
}

fn push(f: &Fake, v: &Value) {
    f.push(MIND, Ok(body(&v.to_string(), 120, 300)));
}

#[test]
fn a_line_to_your_booster_is_one_call_to_his_mind_and_his_money_is_booked_once() {
    let (mut g, f, sid, p, id, _) = game("give");
    {
        let w = g.world.as_ref().unwrap();
        let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
        assert_eq!(s.kind, Kind::Sitdown);
        assert!(super::plays(&g, s).is_some(), "your booster's talk plays on his mind");
    }
    let before = g.world.as_ref().unwrap().programs[p].collective.budget;
    push(
        &f,
        &record(
            "Count me in, Coach. Two hundred thousand to the collective.",
            give(200_000.0, None),
            ("higher", "a little"),
        ),
    );
    let v = say(&mut g, sid, "We need help keeping our best players. Can you put $200,000 into the collective?");
    let told = f.asked().get(1).map(|x| x.user.clone()).unwrap_or_default();
    assert_eq!(v["state"], "done", "{v} {told}");
    assert!(v["heard"].as_str().unwrap().contains("He decided to give: $200,000 to the collective now"), "{v}");
    let asked = f.asked();
    assert_eq!(asked.len(), 1, "one call a line");
    assert_eq!(asked[0].label, MIND);
    let pic = asked[0].history[0].text.clone();
    for part in ["Who you are", "Your money", "What you could still give", "give:", "The rules you live under"] {
        assert!(pic.contains(part), "{part} missing:\n{pic}");
    }
    assert!(!pic.contains("you give the program about"), "his giving comes from his own book");
    let w = g.world.as_ref().unwrap();
    assert!((w.programs[p].collective.budget - before - 200_000.0).abs() < 1.0);
    assert_eq!(w.capital.book.iter().filter(|g| g.donor == id).count(), 1);
}

#[test]
fn money_on_a_recruit_is_held_and_not_counted() {
    let (mut g, f, sid, p, id, recruit) = game("held");
    let before = g.world.as_ref().unwrap().programs[p].collective.budget;
    push(&f, &record("If he signs, it's yours.", give(300_000.0, Some(&recruit)), ("same", "none")));
    let v = say(&mut g, sid, &format!("{recruit} is the key to this class. Can you help us there?"));
    assert_eq!(v["state"], "done", "{v}");
    assert!(v["heard"].as_str().unwrap().contains(&format!("waiting on {recruit} signing")), "{v}");
    let w = g.world.as_ref().unwrap();
    let gift = w.capital.book.iter().find(|g| g.donor == id).expect("on his book");
    assert_eq!(gift.state, State::Held);
    assert_eq!(w.programs[p].collective.budget, before, "money on a condition isn't money yet");
}

#[test]
fn money_past_his_means_goes_back_to_him_once() {
    let (mut g, f, sid, p, id, _) = game("over");
    let before = g.world.as_ref().unwrap().programs[p].collective.budget;
    push(&f, &record("Twenty million, Coach.", give(20_000_000.0, None), ("same", "none")));
    push(&f, &record("I can do a hundred thousand.", give(100_000.0, None), ("same", "none")));
    let v = say(&mut g, sid, "What can you do for us this year?");
    assert_eq!(v["state"], "done", "{v}");
    let asked = f.asked();
    assert_eq!(asked.len(), 2, "told once and asked again");
    let w = g.world.as_ref().unwrap();
    assert!((w.programs[p].collective.budget - before - 100_000.0).abs() < 1.0);
    assert_eq!(w.capital.book.iter().filter(|g| g.donor == id).count(), 1);
}

#[test]
fn only_your_word_that_a_recruit_will_sign_is_judged_on_his_signing() {
    let (mut g, f, sid, _, _, recruit) = game("word");
    // Agreeing to his terms ("if he signs, it goes in") is a word that
    // rests on the signing, not a word that he signs: kept as said.
    let terms = "If he signs with us, it goes in. If he doesn't, it stays yours.";
    let mut r = record("Good. Plain terms.", Value::Null, ("same", "none"));
    r["coach_word"] = json!({"quote": terms, "terms": "", "condition": "if_recruit_signs", "will_sign": null});
    push(&f, &r);
    let v = say(&mut g, sid, terms);
    assert!(v["heard"].as_str().unwrap().contains("the game holds no fact to judge it by"), "{v}");
    // Your word that he signs is judged on his signing.
    let line = format!("You have my word, {recruit} signs with us.");
    let mut r = record("I'll hold you to that.", Value::Null, ("higher", "a little"));
    r["coach_word"] = json!({"quote": line, "terms": "", "condition": "none", "will_sign": recruit});
    push(&f, &r);
    let v = say(&mut g, sid, &line);
    assert!(v["heard"].as_str().unwrap().contains(&format!("The game judges it on {recruit} signing")), "{v}");
    let w = g.world.as_ref().unwrap();
    let words = &w.folk.live.persona.minds.words;
    assert_eq!(words.iter().filter(|x| x.recruit.is_some()).count(), 1);
}

#[test]
fn his_trust_and_warmth_move_once_at_the_talks_end() {
    let (mut g, f, sid, _, id, _) = game("end");
    let w = g.world.as_ref().unwrap();
    let him = office::across(w, w.folk.scenes.iter().find(|s| s.id == sid).unwrap()).unwrap();
    let t0 = office::trust(w, him);
    let you = w.career.as_ref().unwrap().coach as u32;
    let met0 = w.capital.donor(id).unwrap().bond(you).map_or(0, |b| b.met);
    push(&f, &record("Good to hear it from you directly.", Value::Null, ("higher", "clearly")));
    say(&mut g, sid, "I want you to hear our plan for the program before anyone else does.");
    assert_eq!(office::trust(g.world.as_ref().unwrap(), him), t0, "nothing line by line");
    ok(&mut g, "talk_wrap", json!({ "id": sid }));
    let w = g.world.as_ref().unwrap();
    let t1 = office::trust(w, him);
    assert!(t1 > t0 && t1 < t0 + 0.06, "one move, clearly up: {t0} -> {t1}");
    let b = w.capital.donor(id).unwrap().bond(you).unwrap();
    assert!(b.met > met0, "a meeting with him");
}

/// A real talk with one of your boosters on the real model (a few cents),
/// to read what his mind does. Probe the key first. Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_donor_mind -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_donor_mind() {
    use afm_ai::{Key, Real};
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
    let real = if std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1") { real.with_proxy_from_env() } else { real };
    let (mut g, _, sid, p, id, recruit) = game("real");
    g.ai.use_real_for_tests(Arc::new(real));
    g.ai.minds = true;
    let lines = [
        "Thanks for coming by. I wanted you to hear where we are before the signing period.".to_string(),
        format!(
            "{recruit} is the best player on our board, and we're in a fight for him. Our collective is thin at his spot."
        ),
        "I can't promise you he signs. But if you can help the collective, it helps us keep and land players like him."
            .to_string(),
        "What would you be comfortable doing this year?".to_string(),
        "Fair. $250,000 into the collective would close the gap at his spot. I can't tell you who else is on him, that stays in our building.".to_string(),
        "That works on our end. If he signs with us, it goes in. If he doesn't, it stays yours.".to_string(),
    ];
    for l in &lines {
        let t = ok(&mut g, "people_say", json!({ "id": sid, "text": l }))["ticket"].as_u64().unwrap();
        let start = Instant::now();
        let v = loop {
            let v = ok(&mut g, "ai_poll", json!({ "ticket": t }));
            if v["state"] != "wait" || start.elapsed() > Duration::from_secs(120) {
                break v;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let s = g.world.as_ref().unwrap().folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
        println!("\nCOACH: {l}\nHIM:   {}", s.lines.last().map(|x| x.text.clone()).unwrap_or_default());
        println!("heard: {}", v["heard"]);
        if v["state"] != "done" {
            println!("state: {v}");
        }
    }
    let w = g.world.as_ref().unwrap();
    let m = &w.folk.live.persona.minds;
    for d in &m.decisions {
        println!("decision: {:?} money {:?} reason {:?} wait {:?}", d.mv, d.money, d.reason, d.wait);
    }
    for n in &m.notes {
        println!("note: {}", n.words);
    }
    for gift in w.capital.book.iter().filter(|g| g.donor == id) {
        println!("book: {:?} {:?}", gift.part, gift.state);
    }
    println!("collective budget: {}", w.programs[p].collective.budget);
    let him = office::across(w, w.folk.scenes.iter().find(|s| s.id == sid).unwrap()).unwrap();
    println!("\nPICTURE:\n{}", super::picture(w, him, &[]).text(&super::frame(w, him, Vec::new()).unwrap()));
}
