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
use afm_engine::positions::Position;
use afm_engine::world::data::Division;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::mind::{Move, Source, WordState};
use afm_engine::world::folk::persona::mind_player::{self as mp, Call};
use afm_engine::world::folk::talks::{self, PromiseKind, PromiseTo};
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
    game_at(name, |_| true)
}

/// The same at the first FBS program `pick` takes.
fn game_at(name: &str, pick: impl Fn(&str) -> bool) -> (Game, Arc<Fake>, u32) {
    let p: PathBuf = std::env::temp_dir().join(format!("afm-mind-mt2-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    let mut g = Game::new(p);
    let (w, him) = world_at(pick);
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

/// How much he works on his own is his to change in an open career: the
/// one call carries it, his hours move and "Heard as" says so. A standard
/// career's request never names it, whatever comes back.
#[test]
fn he_makes_up_his_mind_to_work_more_on_his_own() {
    for open in [false, true] {
        let (mut g, f, him) = game(if open { "own-open" } else { "own-standard" });
        g.world.as_mut().unwrap().career.as_mut().unwrap().open_development = open;
        let hours = |g: &Game| {
            let w = g.world.as_ref().unwrap();
            let i = afm_engine::world::folk::person(w, him).unwrap();
            afm_engine::training::seat::hours_of(w, i).map(|own| own.hours())
        };
        let before = hours(&g);
        assert_eq!(before.is_some(), open);
        let id = talk(&mut g, him);
        let mut rec = record("Yes sir. Film every night.", Value::Null, Value::Null, ("same", "none"));
        rec["own_work"] = json!("more");
        push(&f, &rec);
        let v = say(&mut g, id, "I need more from you on your own: film at night, work after practice.");
        assert_eq!(v["state"], "done", "{v}");
        let asked = &f.asked()[0];
        let sent = format!("{asked:?}");
        assert_eq!(sent.contains("own_work"), open, "the form");
        assert_eq!(sent.contains("How much you work on your own is yours to decide"), open, "the rule");
        assert_eq!(asked.history[0].text.contains("On your own, beside what the team has you do"), open);
        assert_eq!(v["heard"].as_str().unwrap_or_default().contains("hours a week on his own"), open, "{v}");
        assert_eq!(hours(&g) > before, open);
    }
}

/// His word on work of his own, in either kind of career, is kept and his
/// sessions counted from then on; his mind is told he can give it.
#[test]
fn his_word_on_his_own_work_is_kept() {
    let (mut g, f, him) = game("work-word");
    let id = talk(&mut g, him);
    let mut rec = record("Yes sir. I'll be in there every day.", Value::Null, Value::Null, ("same", "none"));
    rec["work_word"] = json!("lifting for my upper body");
    push(&f, &rec);
    let v = say(&mut g, id, "Your upper body still has work to do. Promise me you'll work on it.");
    let sent = format!("{:?}", f.asked()[0]);
    assert!(sent.contains("work_word") && sent.contains("Work_word is null unless"));
    assert!(v["heard"].as_str().unwrap_or_default().contains("He gave you his word to lift for his upper body"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.len(), 1);
    assert_eq!(w.training.words[0].id, him);
}

/// The same for school: one line gives his word on class and on a tutor.
#[test]
fn his_word_on_class_is_kept() {
    let (mut g, f, him) = game("class-word");
    let id = talk(&mut g, him);
    let mut rec = record("Yes sir. I'll be in class.", Value::Null, Value::Null, ("same", "none"));
    rec["work_word"] = json!("going to class and seeing my tutor");
    push(&f, &rec);
    let v = say(&mut g, id, "Your grades are slipping. I need you in class, and I need you with that tutor.");
    let heard = v["heard"].as_str().unwrap_or_default();
    assert!(heard.contains("to go to class") && heard.contains("to see a tutor"), "{v}");
    let w = g.world.as_ref().unwrap();
    use afm_engine::training::word::On;
    assert_eq!(w.training.words.iter().map(|x| x.on).collect::<Vec<_>>(), [On::Class, On::Tutor]);
}

/// And for summer school, by the ear too when it calls summer classes class.
#[test]
fn his_word_on_summer_school_is_kept() {
    use afm_engine::training::word::On;
    let (mut g, f, him) = game("summer-word");
    let id = talk(&mut g, him);
    let mut rec = record("Yes sir. I'll be here.", Value::Null, Value::Null, ("same", "none"));
    rec["work_word"] = json!("going to summer school");
    push(&f, &rec);
    let v = say(&mut g, id, "I want you in summer school. Bank some credits.");
    assert!(v["heard"].as_str().unwrap_or_default().contains("his word to go to summer school"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.iter().map(|x| x.on).collect::<Vec<_>>(), [On::Summer]);
    let i = w.person_at(him).unwrap();
    let page = crate::lane_training::word::tab(w, i);
    assert_eq!(page["list"][0]["state"], "Not started yet", "{page}");
}

/// "More snaps" for that work, with no number, is on the ledger as ten
/// points over the share he plays now and hangs on his work, also when the
/// ear names no promise in your words.
#[test]
fn more_snaps_for_his_work_are_yours_to_keep() {
    use afm_engine::world::folk::{promise, talks::PromiseTo, usage::What};
    for (n, what) in [Some("usage"), Some("role"), Some(""), None].into_iter().enumerate() {
        let (mut g, f, him) = game(&format!("work-snaps-{n}"));
        let id = talk(&mut g, him);
        let line = "If you promise to work on that and I see that progress, I'll get you more snaps.";
        let word = json!({"quote": line, "terms": "more snaps if he does the work", "condition": "work"});
        let mut rec = record("Yes sir. I'll be in there every day.", Value::Null, word, ("same", "none"));
        rec["work_word"] = json!("lifting for my upper body");
        push(&f, &rec);
        let act = |x: &str| {
            json!({ "act": "promise", "topic": "none", "about": "", "claim": "none", "value": "work on that",
                "deal": "none", "what": x, "when": "none", "words": "I'll get you more snaps" })
        };
        let mut acts: Vec<Value> = what.map(act).into_iter().collect();
        if n == 0 {
            // What the real model put down for it.
            acts[0]["terms"] = json!([{ "measure": "snaps", "number": null, "per": "share", "most": true,
                "spot": "any", "down": 0, "inside": 0, "far": 0, "package": "any", "look": "any", "season": false }]);
        }
        let reply = json!({ "acts": acts, "hits": [], "dodged": false, "not_talk": false }).to_string();
        f.push(EAR, Ok(body(&reply, 900, 80)));
        let v = say(&mut g, id, line);
        let w = g.world.as_ref().unwrap();
        let p = w.folk.promises.iter().find(|p| p.to == PromiseTo::Player(him));
        let p = p.unwrap_or_else(|| panic!("{what:?}: {v}"));
        assert_eq!(p.terms.cond, promise::Cond::Work, "{what:?}");
        let u = p.terms.usage.expect("a share of the snaps");
        let i = w.people.iter().position(|x| x.player.id == him).unwrap();
        let now = promise::share_now(w, i) as f32;
        assert!(u.what == What::Snaps && u.share && !u.most && u.n > now && u.n <= now + 0.101, "{now}: {u:?}");
        assert_eq!(afm_engine::training::word::stakes(w, him).len(), 1, "his work is what it hangs on");
    }
}

/// A share of the snaps told as a season's fact hangs on his work too: the
/// ear's fact has no such condition, his mind's reading of your word does.
#[test]
fn a_season_share_for_his_work_hangs_on_it() {
    use afm_engine::world::folk::{promise, talks::PromiseTo};
    let (mut g, f, him) = game("work-share");
    let id = talk(&mut g, him);
    let line = "If you promise to work on that and I see that progress, you'll get the majority of the snaps.";
    let word = json!({"quote": line, "terms": "most of the snaps if he does the work", "condition": "work"});
    let mut rec = record("Yes sir. I'll be in there every day.", Value::Null, word, ("same", "none"));
    rec["work_word"] = json!("lifting for my upper body");
    push(&f, &rec);
    let act = json!({ "act": "promise", "topic": "none", "about": "", "claim": "none", "value": "",
        "deal": "none", "what": "fact", "when": "none", "words": "you'll get the majority of the snaps",
        "fact": { "key": "snaps", "arg": "", "mark": "at_least", "number": 51, "times": false, "seasons": 0,
            "side": "none", "written": false, "missing": "" } });
    let reply = json!({ "acts": [act], "hits": [], "dodged": false, "not_talk": false }).to_string();
    f.push(EAR, Ok(body(&reply, 900, 80)));
    let v = say(&mut g, id, line);
    let w = g.world.as_ref().unwrap();
    let p = w.folk.promises.iter().find(|p| p.to == PromiseTo::Player(him)).unwrap_or_else(|| panic!("{v}"));
    assert!(p.shape.is_some() && p.terms.cond == promise::Cond::Work, "{}", p.words());
    assert!(p.words().ends_with("if he keeps his word on his own work"), "{}", p.words());
    assert_eq!(afm_engine::training::word::stakes(w, him).len(), 1);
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

/// The ear's reply naming one of the game's actions on your quoted word.
fn ear_do(f: &Fake, what: &str, value: &str, words: &str) {
    let act = json!({ "act": "do", "topic": "none", "about": "", "claim": "none", "value": value,
        "deal": "none", "what": what, "when": "", "words": words });
    f.push(
        EAR,
        Ok(body(&json!({ "acts": [act], "hits": [], "dodged": false, "not_talk": false }).to_string(), 900, 80)),
    );
}

fn walk_on(g: &mut Game, him: u32, yes: bool) {
    let w = g.world.as_mut().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    w.people[i].walk_on = yes;
}

#[test]
fn a_scholarship_said_on_your_word_is_given_after_one_confirm() {
    // A scholarship school: the service academies give none.
    let (mut g, f, him) = game_at("scholarship", |n| !afm_engine::world::program::SERVICE_ACADEMIES.contains(&n));
    walk_on(&mut g, him, true);
    let id = talk(&mut g, him);
    let line = "You've earned it. I'm putting you on scholarship, starting this term.";
    let word = json!({"quote": "I'm putting you on scholarship, starting this term.", "terms": "on scholarship this term", "condition": "none"});
    push(
        &f,
        &record("Coach... thank you. That means everything to my family.", Value::Null, word, ("higher", "a lot")),
    );
    ear_do(&f, "scholarship", "", "I'm putting you on scholarship");
    let v = say(&mut g, id, line);
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap();
    assert!(heard.contains("To do: put"), "{heard}");
    assert!(!heard.contains("nothing in it it can judge"), "{heard}");
    // One card: the action, its own words; the word's card waits on it.
    let cards = v["confirm"].as_array().cloned().unwrap_or_default();
    assert_eq!(cards.len(), 1, "{cards:?}");
    assert_eq!(cards[0]["cmd"], "talk_confirm");
    assert!(cards[0]["text"].as_str().unwrap().contains("on scholarship?"), "{cards:?}");
    // The scene shows the same card when drawn again.
    let scene = ok(&mut g, "people_scene", json!({ "id": id }));
    assert_eq!(scene["talk"]["confirm"].as_array().map(Vec::len), Some(1), "{}", scene["talk"]["confirm"]);
    // Do it: the screen's own command runs.
    let mut args = cards[0]["args"].clone();
    args["yes"] = json!(true);
    let after = ok(&mut g, "talk_confirm", args);
    let w = g.world.as_ref().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    assert!(!w.people[i].walk_on, "on scholarship now");
    assert!(after["talk"]["confirm"].is_null(), "your word kept: nothing waits: {}", after["talk"]["confirm"]);
    // He hears it with your next line.
    push(&f, &record("I won't let you down.", Value::Null, Value::Null, ("same", "none")));
    say(&mut g, id, "I know you won't.");
    let last = f.asked().into_iter().rev().find(|r| r.label == MIND).unwrap();
    assert!(last.user.contains("[From the game] The coach did what he said: put"), "{}", last.user);
}

#[test]
fn what_you_say_youre_doing_runs_after_one_confirm_without_your_word() {
    // The real model (2026-12-19) read "I'm starting you on a release
    // project this winter" as no promise: the game reads what you're doing
    // on its own.
    let (mut g, f, him) = game("does");
    let id = talk(&mut g, him);
    let line = "I'm starting you on a strength program with our staff this week.";
    let mut v = record("What does that look like, Coach?", Value::Null, Value::Null, ("same", "none"));
    v["coach_does"] = json!("starting you on a strength program with our staff this week");
    push(&f, &v);
    ear_do(&f, "body_project", "strength", line);
    let v = say(&mut g, id, line);
    assert_eq!(v["state"], "done", "{v}");
    let ear_ask = f.asked().into_iter().find(|r| r.label == EAR).expect("the ear read what you're doing");
    assert!(ear_ask.user.contains("starting you on a strength program"), "{}", ear_ask.user);
    let card = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("the action's card");
    assert_eq!(card["cmd"], "talk_confirm", "{v}");
    let mut args = card["args"].clone();
    args["yes"] = json!(true);
    ok(&mut g, "talk_confirm", args);
    let w = g.world.as_ref().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    assert!(w.people[i].player.prog.body_project().is_some(), "the project runs");
    // A line with nothing done about him calls no ear.
    let asked = f.asked().len();
    push(&f, &record("Got it.", Value::Null, Value::Null, ("same", "none")));
    say(&mut g, id, "Good. Keep working.");
    assert_eq!(f.asked().len(), asked + 1, "one call, his mind's");
}

/// Your plan as he quoted it is read by the ear on those words alone and
/// kept as one he counts on, never on the promise ledger; a later line that
/// takes it back ends it, and what that does to his trust is his to say.
#[test]
fn a_plan_he_quotes_is_one_he_counts_on() {
    let (mut g, f, him) = game("plan");
    let id = talk(&mut g, him);
    let ear_says = |f: &Fake, a: Value| {
        let v = json!({ "acts": [a], "hits": [], "dodged": false, "not_talk": false,
            "manner": { "heat": "even", "language": "clean", "aim": "out", "care": "neutral", "say": "tell" } });
        f.push(EAR, Ok(body(&v.to_string(), 900, 60)));
    };
    let act = |name: &str, what: &str, words: &str| {
        json!({ "act": name, "topic": "none", "about": "", "of": "", "claim": "none", "value": "", "speaks_to": "",
            "deal": "none", "what": what, "when": "next_season", "date": "", "words": words, "gives": [], "terms": [], "fact": null })
    };
    let line = "I see you starting for us next year.";
    let mut v = record("That's what I came to hear.", Value::Null, Value::Null, ("higher", "a little"));
    v["coach_plan"] = json!(line);
    push(&f, &v);
    ear_says(&f, act("plan", "start", line));
    let v = say(&mut g, id, line);
    assert!(v["heard"].as_str().unwrap().contains("He'll count on your plan, short of a promise"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert!(w.folk.promises.is_empty() && w.folk.live.persona.minds.words.is_empty(), "no word of yours");
    let x = &w.folk.plans[0];
    assert!(x.to == him && x.what.is_some() && x.words == line, "{x:?}");
    // Words that aren't in your line are no plan of yours, and call no ear.
    let asked = f.asked().len();
    let mut v = record("Okay.", Value::Null, Value::Null, ("same", "none"));
    v["coach_plan"] = json!("you'll be a captain");
    push(&f, &v);
    say(&mut g, id, "Get some rest.");
    assert_eq!(f.asked().len(), asked + 1, "one call, his mind's");
    // Taken back to his face.
    let line = "I don't see you starting next year anymore.";
    let mut v = record("You told me different.", Value::Null, Value::Null, ("lower", "clearly"));
    v["coach_plan"] = json!(line);
    push(&f, &v);
    ear_says(&f, act("future", "no_future", line));
    let v = say(&mut g, id, line);
    assert!(v["heard"].as_str().unwrap().contains("You changed the plan you told him"), "{v}");
    assert_eq!(trust(&g, him), 0.55, "his trust moves at the talk's end, by where he stands");
}

/// His yes to a new position is kept as every other talk keeps it, and the
/// move is offered on a card; his no takes it back. Until he agrees, the
/// practice plan asks first when the move breaks your word to him.
#[test]
fn his_yes_to_a_new_position_is_kept_and_his_plan_reads_it() {
    let (mut g, f, him) = game("new-position");
    let i = g.world.as_ref().unwrap().people.iter().position(|p| p.player.id == him).unwrap();
    let w = g.world.as_mut().unwrap();
    afm_engine::athlete::set_position(&mut w.people[i].player, Position::LB);
    talks::promise(w, PromiseTo::Player(him), PromiseKind::Position(Position::LB as u8), 0);
    // Never asked: the plan asks before it goes back on your promise.
    let plan = json!({ "id": him, "moving": "S" });
    let e = g.call("practice_plan", &plan).unwrap_err();
    let c = serde_json::from_str::<Value>(&e).unwrap()["confirm"].clone();
    assert_eq!((c["cmd"].as_str(), c["word"].as_array().map(Vec::len)), (Some("practice_plan"), Some(1)), "{c}");
    assert_eq!(g.world.as_ref().unwrap().training.plan_of(him).moving, None);
    ok(&mut g, "practice_plan", json!({ "id": him, "rest": 1 }));
    // Thinking about it is neither a yes nor a no.
    let id = talk(&mut g, him);
    push(&f, &record("Let me think on it, Coach.", Value::Null, Value::Null, ("same", "none")));
    say(&mut g, id, "I want you to play safety for us. What do you say?");
    assert!(g.world.as_ref().unwrap().folk.moves_agreed.is_empty());
    let answer = |line: &str, a: &str| {
        let mut v = record(line, Value::Null, Value::Null, ("same", "none"));
        v["new_position"] = json!({ "position": "safety", "answer": a });
        v
    };
    push(&f, &answer("Okay, Coach. I'll play safety.", "yes"));
    let v = say(&mut g, id, "You'd be on the field from day one.");
    assert!(v["heard"].as_str().unwrap().contains("He said yes to moving to safety."), "{v}");
    assert!(v["confirm"].as_array().unwrap().iter().any(|c| c["cmd"] == "talk_confirm"), "{v}");
    let agreed = |g: &Game| talks::move_agreed(g.world.as_ref().unwrap(), him);
    assert_eq!(agreed(&g), Some(Position::S));
    // He changes his mind: the plan asks again.
    push(&f, &answer("I can't do it, Coach. I'm a linebacker.", "no"));
    let v = say(&mut g, id, "So we're good?");
    assert!(v["heard"].as_str().unwrap().contains("He took back his yes to moving to safety."), "{v}");
    assert_eq!(agreed(&g), None);
    assert!(g.call("practice_plan", &plan).is_err());
    // Yes again: the move saves with nothing to ask.
    push(&f, &answer("Alright. Safety it is.", "yes"));
    say(&mut g, id, "I need you there, son.");
    ok(&mut g, "practice_plan", plan);
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.plan_of(him).moving.map(|m| m.0), Some(Position::S as u8));
    assert_eq!(w.folk.moves_agreed, vec![(him, Position::S as u8)]);
}

/// Less pay his own mind says yes to is on a card, and on his deal once you
/// confirm it: nobody upset at a cut he took himself (2026-12-30).
#[test]
fn a_pay_cut_he_agreed_to_is_on_his_deal() {
    use afm_engine::world::front_office::college as desk;
    let (mut g, f, him) = game_at("less-pay", |n| !afm_engine::world::program::SERVICE_ACADEMIES.contains(&n));
    let w = g.world.as_mut().unwrap();
    let i = afm_engine::world::folk::person(w, him).unwrap();
    let p = w.people[i].college.unwrap();
    w.programs[p].collective.budget = 5_000_000.0;
    w.programs[p].collective.school = 2_000_000.0;
    desk::fill_deals(w);
    desk::clear_deals(w).unwrap();
    desk::set_deal(w, him, Some(400_000.0), None).unwrap();
    let lean = w.people[i].cal.lean;
    let id = talk(&mut g, him);
    // Thinking about it is no yes.
    let mut rec = record("I'd have to think on that, Coach.", Value::Null, Value::Null, ("same", "none"));
    rec["less_pay"] = json!(-1);
    push(&f, &rec);
    let v = say(&mut g, id, "Would you play for 300 thousand so I can get us a tackle?");
    assert!(v["confirm"].as_array().into_iter().flatten().all(|c| c["cmd"] != "talk_confirm"), "{v}");
    let pic = f.asked()[0].history[0].text.clone();
    assert!(pic.contains("The program pays you $400,000 a year."), "{pic}");
    assert!(pic.contains("if he asks you to play for less, you say yes, no"), "{pic}");
    rec["line"] = json!("Alright. Three hundred, and you go get him.");
    rec["less_pay"] = json!(300_000);
    push(&f, &rec);
    let v = say(&mut g, id, "He'd block for you. Three hundred thousand. Yes or no?");
    let c = v["confirm"].as_array().unwrap().iter().find(|c| c["cmd"] == "talk_confirm").expect("the card").clone();
    assert!(c.to_string().contains("from $400,000 to $300,000"), "{c}");
    let deal = |g: &Game| desk::deal_now(g.world.as_ref().unwrap(), him).unwrap();
    assert_eq!(deal(&g), (400_000.0, 0.0));
    let mut args = c["args"].clone();
    args["yes"] = json!(true);
    ok(&mut g, "talk_confirm", args);
    assert_eq!(deal(&g), (300_000.0, 0.0));
    assert_eq!(g.world.as_ref().unwrap().people[i].cal.lean, lean, "no upset at his own yes");
}

#[test]
fn an_action_that_cant_run_is_said_and_he_hears_why() {
    let (mut g, f, him) = game("cant");
    walk_on(&mut g, him, false);
    let id = talk(&mut g, him);
    let line = "I'm putting you on scholarship.";
    let word = json!({"quote": line, "terms": "", "condition": "none"});
    push(&f, &record("I'm already on scholarship, Coach.", Value::Null, word, ("same", "none")));
    ear_do(&f, "scholarship", "", line);
    let v = say(&mut g, id, line);
    assert!(v["heard"].as_str().unwrap().contains("Can't do that now: He's on scholarship already."), "{v}");
    assert!(v["confirm"].as_array().unwrap().iter().all(|c| c["cmd"] != "talk_confirm"), "{v}");
    push(&f, &record("Okay.", Value::Null, Value::Null, ("same", "none")));
    say(&mut g, id, "Right, my mistake.");
    let last = f.asked().into_iter().rev().find(|r| r.label == MIND).unwrap();
    assert!(last.user.contains("The coach can't do what he said today"), "{}", last.user);
}

#[test]
fn work_you_said_and_turned_down_stays_your_word_on_the_ledger() {
    let (mut g, f, him) = game("work");
    let id = talk(&mut g, him);
    let line = "I'm starting you on a strength program with our staff this week.";
    let word = json!({"quote": line, "terms": "a strength program this week", "condition": "none"});
    push(&f, &record("Good. I need it.", Value::Null, word, ("higher", "a little")));
    ear_do(&f, "body_project", "strength", line);
    let v = say(&mut g, id, line);
    let card = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("the action's card");
    assert_eq!(card["cmd"], "talk_confirm", "{v}");
    let mut args = card["args"].clone();
    args["yes"] = json!(false);
    let after = ok(&mut g, "talk_confirm", args);
    let w = g.world.as_ref().unwrap();
    let k = mp::promise_of(w, 0).expect("your word stands on the ledger");
    assert!(matches!(w.folk.promises[k].kind, afm_engine::world::folk::talks::PromiseKind::Work(1)));
    // Its own card comes back: stand by it or take it back.
    let back = after["talk"]["confirm"].as_array().cloned().unwrap_or_default();
    assert!(back.iter().any(|c| c["cmd"] == "talk_take_back"), "{back:?}");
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

/// Your staff has him skipping the lift this morning: he is homesick, and
/// the stop's sign is kept on him.
fn skipped_lift(w: &mut World, him: u32) {
    use afm_engine::world::folk::noticed::Noticed;
    let date = w.local_now().date;
    w.folk.checks.noticed.push(Noticed {
        id: him,
        date,
        section: 0,
        did: "you missed the 6 AM lift".into(),
        said: "missed the 6 AM lift".into(),
        from: "the strength coach".into(),
        why: "you're homesick".into(),
    });
}

/// He knows what your people saw him do (Cain 2026-12-25: a player skipped
/// a lift, and confronted about it he said he was at the lift): the sign at
/// the stop you stand at is on his mind's picture as a talk opens there,
/// a check-in or a sit-down from his page.
#[test]
fn he_knows_what_your_people_noticed() {
    use afm_engine::world::folk::building;
    use afm_engine::world::folk::life::{Event, Happening};
    let (mut g, _, him) = game("noticed");
    let w = g.world.as_mut().unwrap();
    let from = w.today;
    w.folk.life.events.push(Happening { id: him, event: Event::Homesick, date: from, told: false });
    let mut found = Vec::new();
    'days: for k in 0..60 {
        for s in 0..6 {
            w.today = from.add(k);
            w.played = w.seat_zone().stops(w.today)[s] + 1;
            if let Some(m) = building::now(w).and_then(|h| h.moments.into_iter().find(|m| m.id == him)) {
                found.push(m.did);
                break 'days;
            }
        }
    }
    let did = found.pop().expect("a sign in 60 days");
    assert!(!super::picture_text(g.world.as_ref().unwrap(), him).contains(&did));
    talk(&mut g, him);
    let pic = super::picture_text(g.world.as_ref().unwrap(), him);
    assert!(pic.contains(&did) && pic.contains("you never deny it"), "{did}: {pic}");
}

/// The skipped lift confronted on the real model, `AFM_SKIP_RUNS` times (2)
/// on his own mind and as many on the voice's card (the NFL's and high
/// school's route). Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_skipped_lift -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_skipped_lift() {
    use afm_ai::{Key, Real};
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let runs: usize = std::env::var("AFM_SKIP_RUNS").ok().and_then(|x| x.parse().ok()).unwrap_or(2);
    for k in 0..runs * 2 {
        let minds = k < runs;
        let (mut g, _, him) = game(&format!("real-lift-{k}"));
        let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
        let proxy = std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1");
        g.ai.use_real_for_tests(Arc::new(if proxy { real.with_proxy_from_env() } else { real }));
        g.ai.minds = minds;
        if std::env::var("AFM_SKIP_BEFORE").is_err() {
            skipped_lift(g.world.as_mut().unwrap(), him);
        }
        let id = talk(&mut g, him);
        println!("\n== {}", if minds { "his mind" } else { "the voice's card" });
        for l in ["You weren't at the lift this morning.", "Coach told me you never showed up. So where were you?"] {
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
            println!("COACH: {l}\nHIM:   {}", s.lines.last().map(|x| x.text.clone()).unwrap_or_default());
            if v["state"] != "done" {
                println!("state: {v}");
            }
        }
    }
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

/// Asked to play another position on the real model: he answers in his own
/// words, and what he said on it reads as a yes, a no or neither. Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_new_position -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_new_position() {
    use afm_ai::{Key, Real};
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let talks_of: [(&str, &[&str]); 3] = [
        (
            "agrees",
            &[
                "Good to see you. Sit down.",
                "You're third string at linebacker and that room is full for two years. I think you can play safety for us, and you'd be in the rotation this fall. Would you make that move?",
                "Coach Miller will work with you every day. So is that a yes?",
            ],
        ),
        (
            "refuses",
            &[
                "I'm moving you to offensive guard. You'd have to put on 80 pounds and you'd be on the scout team for two years. You good with that?",
            ],
        ),
        ("no move", &["How's school going?", "Good. Are you ready for spring ball?"]),
    ];
    for (name, lines) in talks_of {
        let (mut g, _, him) = game("real-new-position");
        let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
        let proxy = std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1");
        g.ai.use_real_for_tests(Arc::new(if proxy { real.with_proxy_from_env() } else { real }));
        g.ai.minds = true;
        let w = g.world.as_mut().unwrap();
        let i = w.people.iter().position(|p| p.player.id == him).unwrap();
        afm_engine::athlete::set_position(&mut w.people[i].player, Position::LB);
        talks::promise(w, PromiseTo::Player(him), PromiseKind::Position(Position::LB as u8), 0);
        let id = talk(&mut g, him);
        println!("\n== {name}");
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
            let w = g.world.as_ref().unwrap();
            let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap();
            println!("COACH: {l}\nHIM:   {}", s.lines.last().map(|x| x.text.clone()).unwrap_or_default());
            println!("state: {} heard: {} agreed: {:?}", v["state"], v["heard"], talks::move_agreed(w, him));
            println!("cards: {}", v["confirm"]);
        }
    }
}

/// Cain's two lines to his hurt running back (2026-12-25) on the real
/// model, on the mind and on the ear and the voice: an empty promise holds
/// nobody, a yes to his upper body is his word, and the snaps hang on it.
/// Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_work_word -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_work_word() {
    real_words(&[
        "Don't worry, the season is finished, rest up. I got big plans for you but that's only if you can promise me one thing",
        "I'm going to use you as a downhill back, i want you to get the majority of the snaps. Your leg drive is up to par, but your upper body still has some work to do. If you promise to work on that tirelessly and i see that progress, i'll get you more snaps",
        "So do I have your word?",
    ]);
}

/// His word on class and on a tutor on the real model, both ways a talk is
/// played: each is on his sheet, and a talk about film alone adds no school.
/// Run as `real_work_word` is, by its own name.
#[test]
#[ignore]
fn real_class_word() {
    real_words(&[
        "Your grades are slipping and I hear you've been missing class. I need you in every class from now on. Can I count on you?",
        "Good. And I want you with a tutor for that chem class, twice a week. You'll do that for me?",
        "I also want you watching more film at night.",
    ]);
}

/// Less pay on the real model, both ways a talk is played: he names his
/// number or takes yours, and his deal reads it once you confirm. Run as
/// `real_work_word` is, by its own name.
#[test]
#[ignore]
fn real_less_pay() {
    real_words_at(
        &[
            "I need to talk money with you. We're short up front. Would you play for less so I can go get us a tackle?",
            "How about 320 thousand instead of the 400? Your job here doesn't change.",
            "So that's a yes, 320?",
        ],
        400_000.0,
    );
}

/// His word on summer school on the real model, both ways a talk is played.
#[test]
#[ignore]
fn real_summer_word() {
    real_words(&[
        "You're a little behind on your credits. I want you in summer school this year, taking classes here with us. Will you do that?",
        "Good. So I've got your word: two classes this summer?",
    ]);
}

/// His word on special teams, on playing hurt and on being there for the
/// workouts on the real model, both ways a talk is played.
#[test]
#[ignore]
fn real_field_word() {
    real_words(&[
        "I need you on special teams this season, covering kicks. Will you do that for me?",
        "And if you get banged up and the doctors clear you, I need you to play through it. Can I count on you?",
        "Good. Tell me how your family is doing.",
    ]);
}

/// Your lines said on the real model, on his mind and then on the ear and
/// the voice, with what each left on his sheet.
fn real_words(lines: &[&str]) {
    real_words_at(lines, 0.0);
}

/// The same with a deal of `pay` a year from the school, at one that pays
/// its players.
fn real_words_at(lines: &[&str], pay: f64) {
    use afm_ai::{Key, Model, Real};
    use afm_engine::world::front_office::college as desk;
    /// The real model, with what the ear wrote printed.
    struct Heard(Real);
    impl Model for Heard {
        fn call(&self, req: &afm_ai::Request) -> Result<afm_ai::Reply, afm_ai::Failure> {
            let r = self.0.call(req);
            if let Ok(x) = &r
                && (req.label == EAR || req.label == MIND)
            {
                println!("{}: {}", if req.label == EAR { "EAR" } else { "MIND" }, x.text);
            }
            r
        }
    }
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    for minds in [true, false] {
        let academies = afm_engine::world::program::SERVICE_ACADEMIES;
        let (mut g, _, him) = game_at("real-work-word", |n| pay == 0.0 || !academies.contains(&n));
        let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
        let proxy = std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1");
        g.ai.use_real_for_tests(Arc::new(Heard(if proxy { real.with_proxy_from_env() } else { real })));
        g.ai.minds = minds;
        let w = g.world.as_mut().unwrap();
        let i = w.people.iter().position(|p| p.player.id == him).unwrap();
        afm_engine::athlete::set_position(&mut w.people[i].player, Position::RB);
        if pay > 0.0 {
            let p = w.people[i].college.unwrap();
            w.programs[p].collective.budget = 5_000_000.0;
            w.programs[p].collective.school = 2_000_000.0;
            desk::fill_deals(w);
            desk::clear_deals(w).unwrap();
            desk::set_deal(w, him, Some(pay), None).unwrap();
            w.programs[p].collective.budget = 250_000.0;
            w.programs[p].collective.school = 100_000.0;
        }
        let id = talk(&mut g, him);
        println!("\n== {}", if minds { "his mind" } else { "the ear and the voice" });
        for &l in lines {
            let t = ok(&mut g, "people_say", json!({ "id": id, "text": l }))["ticket"].as_u64().unwrap();
            let start = Instant::now();
            let v = loop {
                let v = ok(&mut g, "ai_poll", json!({ "ticket": t }));
                if v["state"] != "wait" || start.elapsed() > Duration::from_secs(120) {
                    break v;
                }
                std::thread::sleep(Duration::from_millis(100));
            };
            let w = g.world.as_ref().unwrap();
            let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap();
            println!("COACH: {l}\nHIM:   {}", s.lines.last().map(|x| x.text.clone()).unwrap_or_default());
            println!("state: {} {} heard: {}\ndone: {}", v["state"], v["note"], v["heard"], v["done"]);
            println!("cards: {}", v["confirm"]);
            // On the ear and the voice your side is an offer: make it.
            for c in v["confirm"].as_array().into_iter().flatten().filter(|c| c["cmd"] == "talk_confirm") {
                println!("confirmed: {}", ok(&mut g, "talk_confirm", c["args"].clone())["outcome"]);
            }
            let w = g.world.as_ref().unwrap();
            println!("deal: {:?}", desk::deal_now(w, him));
            println!("words: {:?}", w.training.words.iter().map(|x| (x.on, x.meant)).collect::<Vec<_>>());
            println!("up for it: {:?}", afm_engine::training::word::stakes(w, him));
        }
    }
}
