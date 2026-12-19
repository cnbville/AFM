//! Your players' one-on-ones on the mind (lane MT2), on the fake: one call
//! a line with his picture from the world, his decision booked once and
//! read by the world, your word onto the ledger only from your quoted
//! words and yours to take back, trust moved once at the talk's end, a man
//! who waited thinking again by one call, and the old route kept when the
//! mind is off.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use afm_ai::Fake;
use afm_ai::fake::body;
use afm_engine::player::PlayingTime;
use afm_engine::world::data::Division;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::mind::{Move, Source, WordState};
use afm_engine::world::folk::persona::mind_player::{self as mp, Call};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{Stage, World, WorldOptions, portal_windows_for};
use serde_json::{Value, json};

use super::super::MIND;
use crate::Game;
use crate::live_talk::persona::ear::EAR;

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

/// The tiny world with your career at a college, a backup of yours, and
/// today five days before a portal window opens.
fn world() -> (World, u32) {
    world_at(|_| true)
}

/// The same at the first FBS program `pick` takes.
fn world_at(pick: impl Fn(&str) -> bool) -> (World, u32) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS && pick(&p.real_name)).unwrap());
    w.start_career(&you(), job, 7);
    let p = w.seat.and_then(|s| s.program).unwrap();
    let today = w.today;
    let win = [w.year - 1, w.year, w.year + 1]
        .into_iter()
        .flat_map(|y| portal_windows_for(&w, y))
        .find(|x| x.1 >= today)
        .unwrap();
    w.today = win.0.add(-5);
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.trust = 0.55;
    w.programs[p].roster.push(i);
    let id = w.people[i].player.id;
    (w, id)
}

fn game(name: &str) -> (Game, Arc<Fake>, u32) {
    let p: PathBuf = std::env::temp_dir().join(format!("afm-mind-mt2-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    let mut g = Game::new(p);
    let (w, him) = world();
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    g.ai.minds = true;
    (g, f, him)
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn finish(g: &mut Game, ticket: u64) -> Value {
    let t = Instant::now();
    loop {
        let v = ok(g, "ai_poll", json!({ "ticket": ticket }));
        if v["state"] != "wait" || t.elapsed() > Duration::from_secs(5) {
            return v;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn talk(g: &mut Game, him: u32) -> u32 {
    let sid = ok(g, "people_talk", json!({ "id": him, "subject": "future" }))["scene"].as_u64().unwrap() as u32;
    ok(g, "people_scene", json!({ "id": sid }));
    sid
}

fn say(g: &mut Game, id: u32, text: &str) -> Value {
    let t = ok(g, "people_say", json!({ "id": id, "text": text }))["ticket"].as_u64().unwrap();
    finish(g, t)
}

fn record(line: &str, decision: Value, word: Value, trust: (&str, &str)) -> Value {
    json!({
        "line": line,
        "note": "He told me straight where I stand.",
        "decision": decision,
        "coach_word": word,
        "my_word": null,
        "claims": [],
        "standing": {"trust": trust.0, "trust_by": trust.1, "mood": "same", "mood_by": "none"},
        "motive": null,
        "came_across": {"heat": "calm", "language": "clean", "aimed_at": "the work", "care": "some", "style": "told"}
    })
}

fn push(f: &Fake, v: &Value) {
    f.push(MIND, Ok(body(&v.to_string(), 120, 300)));
}

fn stay() -> Value {
    json!({"move": "stay", "terms": "", "reason": "he answered what I came to ask", "wait": null})
}

fn trust(g: &Game, him: u32) -> f32 {
    let w = g.world.as_ref().unwrap();
    w.people[afm_engine::world::folk::person(w, him).unwrap()].trust
}

#[test]
fn a_line_to_your_player_is_one_call_to_his_mind_and_his_stay_is_booked_once() {
    let (mut g, f, him) = game("stay");
    let id = talk(&mut g, him);
    push(&f, &record("Alright, Coach. I'm staying.", stay(), Value::Null, ("higher", "a little")));
    let v = say(&mut g, id, "I want you here. You're my guy at nickel next year, and I'll coach you hard.");
    assert_eq!(v["state"], "done", "{v}");
    assert!(v["heard"].as_str().unwrap().contains("he stays through this window"), "{v}");
    // One call, to his mind: no ear, no voice.
    let asked = f.asked();
    assert_eq!(asked.len(), 1, "one call a line");
    assert_eq!(asked[0].label, MIND);
    // His picture is facts as of today: who he is, the dates he knows and
    // what he can decide, and nothing that tells him how to answer.
    let pic = asked[0].history[0].text.clone();
    for part in ["Who you are", "Your situation today", "The dates you know", "What you can decide", "stay:"] {
        assert!(pic.contains(part), "{part} missing:\n{pic}");
    }
    for order in ["What the game decided", "answer in kind", "push back"] {
        assert!(!pic.contains(order), "an order on his picture: {order}");
    }
    // His line and yours on the scene; the turn booked once with your line.
    let w = g.world.as_ref().unwrap();
    let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap();
    assert_eq!(s.lines.last().unwrap().text, "Alright, Coach. I'm staying.");
    let m = &w.folk.live.persona.minds;
    assert_eq!(m.turns.len(), 1);
    assert!(m.turns[0].coach.starts_with("I want you here."));
    assert_eq!(mp::call(w, him), Some(Call::Stay), "the portal's day reads his stay");
    // Trust waits for the talk's end: no line-by-line hits.
    assert_eq!(trust(&g, him), 0.55);
}

/// With his window open to him his picture carries his whole hand: what
/// rides on the talk and what he can decide. Far from a window nothing is
/// on the line, so it says what is at stake for him on the team, his
/// record and nothing to decide, with no case for a negotiation (Cain
/// 2026-12-19: "still way too goal oriented").
#[test]
fn far_from_a_window_his_picture_is_no_negotiation_brief() {
    let (w, him) = world();
    let pic = super::picture_text(&w, him);
    assert!(pic.contains("What rides on this for you:"), "{pic}");
    assert!(pic.contains("stay:"), "{pic}");
    let (mut w, him) = world();
    w.today = w.today.add(-mp::LEAD_DAYS - 30);
    assert!(mp::portal_window(&w).is_none());
    let pic = super::picture_text(&w, him);
    assert!(pic.contains("What's at stake for you on this team: your role and your snaps"), "{pic}");
    assert!(pic.contains("Your record here, as it stands:"), "{pic}");
    for brief in ["What rides on this", "What you have going for you", "What works against you", "before you decide"] {
        assert!(!pic.contains(brief), "{brief} on his picture:\n{pic}");
    }
    assert!(pic.contains("Nothing here needs deciding."), "{pic}");
}

#[test]
fn the_talk_is_sent_again_from_the_book_with_his_answers() {
    let (mut g, f, him) = game("history");
    let id = talk(&mut g, him);
    push(&f, &record("I hear you, Coach.", Value::Null, Value::Null, ("same", "none")));
    say(&mut g, id, "How's your mom doing after the surgery?");
    push(&f, &record("She's home now.", Value::Null, Value::Null, ("same", "none")));
    say(&mut g, id, "Glad to hear it. Tell her I asked.");
    let asked = f.asked();
    let second = &asked[1];
    let texts: Vec<&str> = second.history.iter().map(|t| t.text.as_str()).collect();
    assert!(texts.iter().any(|t| t.contains("How's your mom doing")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("I hear you, Coach.")), "{texts:?}");
    assert!(second.user.contains("Tell her I asked."));
}

#[test]
fn your_quoted_word_goes_on_the_ledger_and_is_yours_to_take_back_before_he_acts() {
    let (mut g, f, him) = game("word");
    let id = talk(&mut g, him);
    let line = "If you win the job in camp, you start the opener.";
    let word = json!({"quote": line, "terms": "starts the opener if he wins the job", "condition": "practice"});
    push(&f, &record("I'll hold you to that, Coach.", Value::Null, word, ("higher", "a little")));
    let act = json!({ "act": "promise", "topic": "none", "about": "", "claim": "none", "value": "win the job in camp",
        "deal": "none", "what": "start", "when": "opener", "words": line });
    f.push(
        EAR,
        Ok(body(&json!({ "acts": [act], "hits": [], "dodged": false, "not_talk": false }).to_string(), 900, 80)),
    );
    let v = say(&mut g, id, line);
    assert_eq!(v["state"], "done", "{v}");
    let to = afm_engine::world::folk::talks::PromiseTo::Player(him);
    let w = g.world.as_ref().unwrap();
    let k = w.folk.promises.iter().position(|p| p.to == to).expect("your word is on the ledger");
    assert_eq!(w.folk.promises[k].terms.cond, afm_engine::world::folk::promise::Cond::Practice, "as said");
    assert!(v["marks"].to_string().contains("your word"), "{v}");
    // The ear read only your quoted words.
    let ear_ask = f.asked().into_iter().find(|r| r.label == EAR).unwrap();
    assert!(ear_ask.user.contains(line));
    // Its card: take it back.
    let card = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("a card for your word");
    assert_eq!(card["cmd"], "talk_take_back");
    let mut args = card["args"].clone();
    args["yes"] = json!(false);
    ok(&mut g, "talk_take_back", args);
    let w = g.world.as_ref().unwrap();
    assert!(w.folk.promises.iter().all(|p| p.to != to), "gone from the ledger before he acted on it");
    assert_eq!(w.folk.live.persona.minds.words[0].state, WordState::TakenBack);
    // He hears it with your next line.
    push(&f, &record("Then what are you telling me?", Value::Null, Value::Null, ("lower", "a little")));
    say(&mut g, id, "I mean you'll get your shot.");
    let last = f.asked().into_iter().rev().find(|r| r.label == MIND).unwrap();
    assert!(last.user.contains("[From the game] The coach took back what he said"), "{}", last.user);
}

#[test]
fn a_word_whose_condition_is_unclear_stays_off_the_ledger() {
    let (mut g, f, him) = game("unclear");
    let id = talk(&mut g, him);
    let line = "Do the right things and you'll start the opener.";
    let word = json!({"quote": line, "terms": "", "condition": "unclear"});
    push(&f, &record("Okay.", Value::Null, word, ("same", "none")));
    let act = json!({ "act": "promise", "topic": "none", "about": "", "claim": "none", "value": "do the right things",
        "deal": "none", "what": "start", "when": "opener", "words": line });
    f.push(
        EAR,
        Ok(body(&json!({ "acts": [act], "hits": [], "dodged": false, "not_talk": false }).to_string(), 900, 80)),
    );
    let v = say(&mut g, id, line);
    assert!(v["heard"].as_str().unwrap().contains("isn't clear enough to judge"), "{v}");
    let to = afm_engine::world::folk::talks::PromiseTo::Player(him);
    assert!(g.world.as_ref().unwrap().folk.promises.iter().all(|p| p.to != to));
}

#[test]
fn trust_moves_once_at_the_talks_end_to_where_he_says_he_stands() {
    let (mut g, f, him) = game("end");
    let id = talk(&mut g, him);
    push(&f, &record("Thanks for telling me straight.", Value::Null, Value::Null, ("higher", "a little")));
    say(&mut g, id, "You're behind Davis right now. Here's what I need to see.");
    push(&f, &record("I can do that.", Value::Null, Value::Null, ("higher", "clearly")));
    say(&mut g, id, "Get your weight up and win the special teams job first.");
    assert_eq!(trust(&g, him), 0.55, "nothing line by line");
    ok(&mut g, "talk_wrap", json!({ "id": id }));
    let after = trust(&g, him);
    assert!(after > 0.55 && after < 0.55 + 0.06, "one move, clearly up: {after}");
    let w = g.world.as_ref().unwrap();
    assert!(w.folk.scenes.iter().find(|s| s.id == id).unwrap().done);
}

#[test]
fn a_man_who_waited_thinks_again_by_one_call_on_his_day() {
    let (mut g, f, him) = game("wake");
    let id = talk(&mut g, him);
    let (opens, last) = {
        let w = g.world.as_ref().unwrap();
        let win = mp::portal_window(w).unwrap();
        (win.opens, win.opens.add(3))
    };
    let (y, m, d) = last.parts();
    let wait = json!({"move": "wait", "terms": "", "reason": "I want to see who they bring in",
        "wait": {"to_see": "who they bring in", "event": null, "last_day": format!("{y}-{m:02}-{d:02}"), "passes_window": false}});
    push(&f, &record("Let me think on it, Coach.", wait, Value::Null, ("same", "none")));
    say(&mut g, id, "Take your time, but I want you here.");
    {
        let w = g.world.as_mut().unwrap();
        assert!(matches!(mp::call(w, him), Some(Call::Hold(_))));
        w.today = last;
        w.typed_talks = true;
        mp::day(w);
        assert_eq!(w.folk.live.persona.minds.pending.len(), 1);
        assert!(opens <= last);
    }
    push(&f, &record("", stay(), Value::Null, ("same", "none")));
    let t = Instant::now();
    loop {
        super::wakes(&mut g);
        if g.ai.mind.thinking() == 0 && g.world.as_ref().unwrap().folk.live.persona.minds.pending.is_empty() {
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(5), "his call never came back");
        std::thread::sleep(Duration::from_millis(5));
    }
    let w = g.world.as_ref().unwrap();
    let m = &w.folk.live.persona.minds;
    let woke = m.turns.iter().find(|t| matches!(t.source, Source::Wake { .. })).expect("his wake is booked");
    assert!(woke.decision.is_some());
    assert_eq!(mp::call(w, him), Some(Call::Stay), "he thought again and stays");
    let sent = f.asked().into_iter().rev().find(|r| r.label == MIND).unwrap();
    assert!(sent.user.contains("you decided to wait") && sent.user.contains("last day"), "{}", sent.user);
}

#[test]
fn with_the_mind_off_your_players_talk_on_the_old_route() {
    let (mut g, f, him) = game("off");
    g.ai.minds = false;
    let id = talk(&mut g, him);
    let t = ok(&mut g, "people_say", json!({ "id": id, "text": "How are you doing?" }));
    assert!(t["ticket"].is_u64());
    // The old route calls the ear first.
    let start = Instant::now();
    while f.asked().is_empty() && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(f.asked()[0].label, EAR);
    assert!(g.world.as_ref().unwrap().folk.live.persona.minds.turns.is_empty());
    let _ = Move::Ask;
    let _ = Them::Player(him);
}

/// One talk on the real model, printed (ignored; a few cents). Probe the
/// A walk-on knows he is one, on his mind's picture and on every card
/// that says where he stands (his own and his family's), and a man on
/// scholarship knows that (Cain 2026-12-19: a senior walk-on offered a
/// scholarship answered "I'm already on scholarship").
#[test]
fn a_walk_on_knows_he_pays_his_own_way() {
    use afm_engine::world::folk::persona::talk::standing;
    // At a service academy nobody is a walk-on: the academy pays every
    // cadet's way, and his card says so.
    let (mut w, him) = world_at(|n| n == "Air Force");
    let i = w.people.iter().position(|p| p.player.id == him).unwrap();
    w.people[i].walk_on = true;
    let pic = super::picture_text(&w, him);
    assert!(pic.contains("You're a cadet: the academy pays your way"), "{pic}");
    assert!(!pic.contains("walk-on"), "{pic}");
    let (mut w, him) = world_at(|n| n == "South Carolina");
    let i = w.people.iter().position(|p| p.player.id == him).unwrap();
    w.people[i].walk_on = true;
    let pic = super::picture_text(&w, him);
    assert!(pic.contains("You're a walk-on: no athletic scholarship, you pay your own way"), "{pic}");
    assert!(!pic.contains("on scholarship at your school"), "{pic}");
    assert!(!pic.contains("on an athletic scholarship"), "{pic}");
    let card = standing::words(&w, Them::Player(him)).join("\n");
    assert!(card.contains("You're a walk-on"), "{card}");
    let kin = standing::words(&w, Them::Kin(him, 0)).join("\n");
    assert!(kin.contains("is a walk-on: no athletic scholarship, he pays his own way"), "{kin}");
    w.people[i].walk_on = false;
    let pic = super::picture_text(&w, him);
    assert!(pic.contains("You're on an athletic scholarship"), "{pic}");
    assert!(!pic.contains("walk-on:"), "{pic}");
}

/// The walk-on talk replayed on the real model: a senior walk-on hears the
/// coach is thinking of putting him on scholarship. Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_walk_on_mind -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_walk_on_mind() {
    use afm_ai::{Key, Real};
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
    let real = if std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1") { real.with_proxy_from_env() } else { real };
    let (mut g, _, _) = game("real-walk-on");
    let (mut w, him) = world_at(|n| n == "South Carolina");
    let i = w.people.iter().position(|p| p.player.id == him).unwrap();
    let year = w.year;
    let q = &mut w.people[i];
    q.walk_on = true;
    q.class_of = year - 4;
    q.college_seasons = 3;
    g.world = Some(w);
    g.ai.use_real_for_tests(Arc::new(real));
    g.ai.minds = true;
    let id = talk(&mut g, him);
    let lines = [
        "How are you doing son",
        "I know i just came in but the staff speaks highly of you, i'm considering giving you a scholarship for your last season. How does that sound ?",
    ];
    for l in lines {
        let t = ok(&mut g, "people_say", json!({ "id": id, "text": l }))["ticket"].as_u64().unwrap();
        let start = Instant::now();
        let v = loop {
            let v = ok(&mut g, "ai_poll", json!({ "ticket": t }));
            if v["state"] != "wait" || start.elapsed() > Duration::from_secs(120) {
                break v;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let s = g.world.as_ref().unwrap().folk.scenes.iter().find(|s| s.id == id).unwrap().clone();
        println!("\nCOACH: {l}\nHIM:   {}", s.lines.last().map(|x| x.text.clone()).unwrap_or_default());
        if v["state"] != "done" {
            println!("state: {v}");
        }
    }
    println!("\nPICTURE:\n{}", super::picture_text(g.world.as_ref().unwrap(), him));
}

/// key first. Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_player_mind -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_player_mind() {
    use afm_ai::{Key, Real};
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
    let real = if std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1") { real.with_proxy_from_env() } else { real };
    let (mut g, _, him) = game("real");
    g.ai.use_real_for_tests(Arc::new(real));
    g.ai.minds = true;
    let id = talk(&mut g, him);
    let lines = [
        "Come on in. I wanted to talk about where you're at with everything.",
        "I'll be straight with you. You're the backup right now and the starter is a senior. Next year that job is open, and I want you competing for it in spring ball.",
        "If you win the job in spring practice, you start the opener. You have my word.",
        "So where's your head at? Are you staying with us through this window?",
    ];
    for l in lines {
        let t = ok(&mut g, "people_say", json!({ "id": id, "text": l }))["ticket"].as_u64().unwrap();
        let start = Instant::now();
        let v = loop {
            let v = ok(&mut g, "ai_poll", json!({ "ticket": t }));
            if v["state"] != "wait" || start.elapsed() > Duration::from_secs(120) {
                break v;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let s = g.world.as_ref().unwrap().folk.scenes.iter().find(|s| s.id == id).unwrap().clone();
        println!("\nCOACH: {l}\nHIM:   {}", s.lines.last().map(|x| x.text.clone()).unwrap_or_default());
        println!("heard: {}  marks: {}  confirm: {}", v["heard"], v["marks"], v["confirm"]);
        if v["state"] != "done" {
            println!("state: {v}");
        }
    }
    let w = g.world.as_ref().unwrap();
    let m = &w.folk.live.persona.minds;
    for d in &m.decisions {
        println!("decision: {:?} window {:?} reason {:?} wait {:?}", d.mv, d.window, d.reason, d.wait);
    }
    for n in &m.notes {
        println!("note: {}", n.words);
    }
    let to = afm_engine::world::folk::talks::PromiseTo::Player(him);
    for p in w.folk.promises.iter().filter(|p| p.to == to) {
        println!("ledger: {} (cond {:?}, due {:?})", p.words(), p.terms.cond, p.due);
    }
    println!("portal call: {:?}", mp::call(w, him));
    println!("\nPICTURE:\n{}", super::picture_text(w, him));
}
