//! A staff idea answered in your own words is answered (2026-12-30: a typed
//! "Yes, rest him" got "You got it, Coach", and the man still played):
//! the ear's card lists the answers the meeting waits on, your line names
//! one, and your confirm lands it exactly as the meeting's own pick does.

use afm_engine::world::availability;
use afm_engine::world::folk::persona::talk::{store, your_call};
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
use afm_engine::world::folk::{self as folk, Team, facts};
use serde_json::{Value, json};

use super::super::{cards, ear::EAR, voice::VOICE};
use super::tests::{act, ear, finish, game, ok, scene_of, voice};
use crate::Game;

/// A staff meeting of this kind, opened through the screen.
fn meeting(g: &mut Game, kind: Kind, a: u64, b: u64, c: i64) -> u32 {
    let host = coach(g) as usize;
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(kind, w.today, "A staff meeting");
    match kind {
        Kind::StaffMeeting => s.who = vec![Who::Coach(a as usize)],
        Kind::StaffLine => s.who = vec![Who::Coach(host)],
        _ => {}
    }
    (s.a, s.b, s.c, s.stops, s.team) = (a, b, c, false, Team::seat(w));
    s.place = "The staff room".into();
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    id
}

/// The trainer wants to rest him.
fn rest(g: &mut Game, him: u32) -> u32 {
    meeting(g, Kind::Proposal, 0, him as u64, 2)
}

/// The first coach on your staff under you.
pub(super) fn coach(g: &Game) -> u64 {
    let w = g.world.as_ref().unwrap();
    facts::assistants(w, Team::seat(w).unwrap())[0].0 as u64
}

pub(super) fn say(g: &mut Game, id: u32, text: &str) -> Value {
    let t = ok(g, "people_say", json!({ "id": id, "text": text }))["ticket"].as_u64().unwrap();
    finish(g, t)
}

/// The meeting's own answer, as the ear gives it: its tag on the card.
pub(super) fn call(tag: &str) -> Value {
    let mut a = act("do", your_call::CALL, "none", "");
    a["value"] = json!(tag);
    a
}

/// An answer's tag on the card.
pub(super) fn tag(g: &Game, id: u32, code: u32) -> String {
    let s = scene_of(g, id);
    let at = your_call::listed(&s).iter().position(|p| p.code == code).expect("on offer");
    format!("a{}", at + 1)
}

pub(super) fn card(g: &Game, id: u32) -> String {
    let w = g.world.as_ref().unwrap();
    let s = scene_of(g, id);
    let room = super::room_of(w, &s);
    cards::ear(w, &s, &room, &super::parts_of(s.kind), "").0.text("")
}

fn sits(g: &Game, id: u32) -> bool {
    let w = g.world.as_ref().unwrap();
    availability::out(w, folk::person(w, id).unwrap()).is_some()
}

#[test]
fn yes_rest_him_said_in_words_rests_him() {
    let (mut g, f, him) = game("call-rest", true);
    let f = f.unwrap();
    let id = rest(&mut g, him);
    let c = card(&g, id);
    assert!(c.contains("a1: \"Rest him\"") && c.contains("a2: \"He plays\""), "{c}");
    f.push(EAR, Ok(ear(vec![act("answer", "accept", "none", ""), call("a1")], vec![], false)));
    f.push(VOICE, Ok(voice("Good call, Coach. I'll tell him.", "")));
    let v = say(&mut g, id, "Yes, rest him.");
    assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "one card: {v}");
    let text = v["confirm"][0]["text"].as_str().unwrap();
    assert!(text.starts_with("Your answer: Rest him. He sits a week."), "{text}");
    // The trainer hears it as your answer.
    let asked = f.asked();
    let heard = &asked.iter().rev().find(|r| r.label == VOICE).unwrap().user;
    assert!(heard.contains("The coach's answer to what this meeting is about: \"Rest him\""), "{heard}");
    assert!(!sits(&g, him), "nothing is done before you confirm");
    let before = scene_of(&g, id).lines.len();
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    assert!(sits(&g, him), "he sits this week");
    let s = scene_of(&g, id);
    assert!(s.done && s.lines[before..].iter().all(|l| l.by == 0), "{s:?}");
    assert!(s.outcome.iter().any(|o| o == "He sits this week."), "{:?}", s.outcome);
    assert!(store::open(g.world.as_ref().unwrap(), id).is_none(), "the talk closed with the meeting");
}

#[test]
fn he_plays_said_in_words_is_your_no() {
    let (mut g, f, him) = game("call-plays", true);
    let f = f.unwrap();
    let id = rest(&mut g, him);
    f.push(EAR, Ok(ear(vec![act("answer", "refuse", "none", ""), call("a2")], vec![], false)));
    f.push(VOICE, Ok(voice("Your call, Coach.", "")));
    let v = say(&mut g, id, "No, we need him Saturday.");
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    let s = scene_of(&g, id);
    assert!(s.done && !sits(&g, him) && s.outcome.iter().any(|o| o == "He plays."), "{s:?}");
}

#[test]
fn not_that_leaves_the_idea_open_and_an_answer_it_never_had_is_none() {
    let (mut g, f, him) = game("call-not", true);
    let f = f.unwrap();
    let id = rest(&mut g, him);
    f.push(EAR, Ok(ear(vec![call("a1")], vec![], false)));
    f.push(VOICE, Ok(voice("Okay, Coach.", "")));
    let v = say(&mut g, id, "Okay, sit him down.");
    let mut no = v["confirm"][0]["args"].clone();
    no["yes"] = json!(false);
    ok(&mut g, "talk_confirm", no);
    let s = scene_of(&g, id);
    assert!(!s.done && !sits(&g, him) && s.picks.iter().any(|p| p.code == 78), "{s:?}");
    // A tag that isn't on the card brings no card.
    f.push(EAR, Ok(ear(vec![call("a7")], vec![], false)));
    f.push(VOICE, Ok(voice("Coach?", "")));
    let v = say(&mut g, id, "Call them all tonight.");
    assert!(v.get("confirm").is_none(), "{v}");
    // The real ear left the key and the tag out once: its words name it.
    let mut bare = act("do", "", "none", "");
    bare["words"] = json!("rest him");
    f.push(EAR, Ok(ear(vec![bare], vec![], false)));
    f.push(VOICE, Ok(voice("Okay, Coach.", "")));
    assert!(say(&mut g, id, "Yes, rest him.")["confirm"][0]["text"].as_str().unwrap().contains("Rest him"));
    // Weighing it out loud settles nothing.
    f.push(EAR, Ok(ear(vec![act("question", "", "Football", "")], vec![], false)));
    f.push(VOICE, Ok(voice("He'd be better for it.", "")));
    assert!(say(&mut g, id, "Do you think we can win without him?").get("confirm").is_none());
    assert!(!scene_of(&g, id).done);
}

/// Every pick on offer lands the same from a typed line as from its button.
#[test]
fn a_typed_answer_is_worth_what_its_button_is() {
    // Each meeting: whether a coach is across, its c, and the answer.
    let make = [
        ("case", Kind::StaffMeeting, true, 24, 951),
        ("keep", Kind::Holdover, true, 0, 21),
        ("hurt", Kind::Trainer, false, 0, 70),
    ];
    let open = |g: &mut Game, kind: Kind, man: bool, c: i64| {
        let a = if man { coach(g) } else { 0 };
        meeting(g, kind, a, 0, c)
    };
    for (name, kind, man, c, code) in make {
        let (mut a, f, _) = game(&format!("call-typed-{name}"), true);
        let f = f.unwrap();
        let ia = open(&mut a, kind, man, c);
        let t = tag(&a, ia, code);
        assert!(card(&a, ia).contains(&format!("- {t}: \"")), "{name}: {}", card(&a, ia));
        f.push(EAR, Ok(ear(vec![call(&t)], vec![], false)));
        f.push(VOICE, Ok(voice("Yes sir.", "")));
        let v = say(&mut a, ia, "That's what we're doing.");
        ok(&mut a, "talk_confirm", v["confirm"][0]["args"].clone());
        let (mut b, ..) = game(&format!("call-button-{name}"), false);
        let ib = open(&mut b, kind, man, c);
        ok(&mut b, "people_answer", json!({ "id": ib, "code": code, "confirmed": true }));
        let (x, y) = (scene_of(&a, ia), scene_of(&b, ib));
        assert!(x.done && y.done, "{name}: {x:?}");
        assert_eq!(x.outcome, y.outcome, "{name}");
        let (wa, wb) = (a.world.as_ref().unwrap(), b.world.as_ref().unwrap());
        assert_eq!(wa.plans.guide.pressure.to, wb.plans.guide.pressure.to, "{name}: the plan moved the same");
        let case = |w: &afm_engine::world::World| w.folk.dialogue.case.map(|c| (c.coach, c.kind, c.said));
        assert_eq!(case(wa), case(wb), "{name}: the week is kept the same");
    }
}

#[test]
fn a_young_man_started_in_words_is_one_card() {
    let (mut g, f, him) = game("call-young", true);
    let f = f.unwrap();
    let i = folk::person(g.world.as_ref().unwrap(), him).unwrap();
    let vet = older(&mut g, i);
    let c = coach(&g);
    let id = meeting(&mut g, Kind::Proposal, c, (him as u64) << 32 | vet as u64, 1);
    // The depth chart word and the meeting's answer say the same thing.
    let about = format!("p{}", card(&g, id).split("\np").position(|x| x.contains(&name(&g, him))).unwrap_or(2));
    let mut depth = act("do", "depth", "none", &about);
    depth["value"] = json!("1");
    f.push(EAR, Ok(ear(vec![depth, call("a1")], vec![], false)));
    f.push(VOICE, Ok(voice("He'll be ready.", "")));
    let v = say(&mut g, id, "He's earned it. Start him.");
    assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{v}");
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    let s = scene_of(&g, id);
    assert!(s.done && s.outcome.iter().any(|o| o.contains("the young player starts")), "{s:?}");
}

fn name(g: &Game, id: u32) -> String {
    let w = g.world.as_ref().unwrap();
    w.people[folk::person(w, id).unwrap()].name.clone()
}

#[test]
fn a_change_of_your_own_beside_his_case_is_one_card() {
    let (mut g, f, _) = game("call-one", true);
    let f = f.unwrap();
    let w = g.world.as_ref().unwrap();
    use afm_engine::world::coach::Role;
    let Some(dc) = facts::assistants(w, Team::seat(w).unwrap())
        .into_iter()
        .find(|x| x.1 == Role::DefensiveCoordinator)
        .map(|x| x.0 as u64)
    else {
        return;
    };
    let id = meeting(&mut g, Kind::StaffMeeting, dc, 0, 24);
    let mut plan = act("request", "plan", "none", "");
    plan["value"] = json!("more pressure, a lot, order");
    f.push(EAR, Ok(ear(vec![plan, call("a1")], vec![], false)));
    f.push(VOICE, Ok(voice("Yes sir.", "")));
    let v = say(&mut g, id, "Do it, and bring a lot more of it.");
    assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "the change you named, once: {v}");
    assert!(!v["confirm"][0]["text"].as_str().unwrap().starts_with("Your answer"), "{v}");
}

/// Staff ideas answered on the real model, each line in a fresh talk, with
/// the ear's acts and the card it came to. Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_staff_ideas -- --ignored --nocapture`;
/// `AFM_EAR_RULES_FILE` tries other rules with no build.
#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn real_staff_ideas() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    // The meeting, which proposal it is, and each line with the answer it
    // gives (0: none).
    type Lines = &'static [(&'static [&'static str], u32)];
    let sets: [(&str, Kind, i64, Lines); 9] = [
        (
            "young",
            Kind::Proposal,
            1,
            &[
                (&["Alright, he's earned it. Start him."], 75),
                (&["Get him more reps, but I'm not sitting the vet."], 76),
                (&["No. The older guy hasn't done anything to lose it."], 77),
                (&["What's he do better than the guy in front of him?"], 0),
            ],
        ),
        (
            "rest",
            Kind::Proposal,
            2,
            &[
                (&["Yes, rest him."], 78),
                (&["What are you seeing with him?", "Alright, sit him this week."], 78),
                (&["What are you seeing with him?", "Yeah, okay. Do that."], 78),
                (&["No chance. We need him out there Saturday."], 79),
                (&["He's tough, he'll be fine. He plays."], 79),
                (&["What happens if I play him?"], 0),
                (&["I'm leaning toward resting him, but let me sleep on it."], 0),
                (&["Who takes his snaps if he sits?"], 0),
            ],
        ),
        (
            "case",
            Kind::StaffMeeting,
            24,
            &[
                (&["Do it. I trust you."], 951),
                (&["I'll give you some of that, not all of it."], 952),
                (&["No, we're sticking with what we have."], 953),
                (&["What makes you think it fixes anything?"], 0),
            ],
        ),
        (
            "commits",
            Kind::Recruiting,
            0,
            &[
                (&["I'll call every one of them myself tonight."], 90),
                (&["You call them, just leave me the top three."], 91),
                (&["Which ones worry you most?"], 0),
            ],
        ),
        (
            "leaving",
            Kind::FlightRisks,
            0,
            &[
                (&["Set them up with me this week, I want to see every one of them."], 81),
                (&["Let the position coaches handle it."], 82),
                (&["Who's the most likely to go?"], 0),
            ],
        ),
        (
            "hurt",
            Kind::Trainer,
            0,
            &[
                (&["Take all the time you need, nobody comes back early."], 70),
                (&["I need my starters back sooner than that. Push it."], 71),
                (&["How's the knee looking?"], 0),
            ],
        ),
        (
            "grades",
            Kind::Academic,
            0,
            &[(&["Study hall for everybody under a 2.5, starting Monday."], 60), (&["Who's in the worst shape?"], 0)],
        ),
        (
            "holdover",
            Kind::Holdover,
            0,
            &[
                (&["You're staying, but this spring is your tryout."], 20),
                (&["I'm keeping you, and I want your read on the roster every week."], 21),
                (&["Why should I keep you?"], 0),
            ],
        ),
        (
            "slipping",
            Kind::StaffLine,
            0,
            &[(&["Send him to me tomorrow."], 400), (&["You stay on him, you know him better."], 401)],
        ),
    ];
    let mut all: Vec<Line> = Vec::new();
    for (name, kind, c, lines) in sets {
        for &(talk, want) in lines {
            let open = move |g: &mut Game, him: u32| staff_meeting(g, him, kind, c);
            all.push(Line { name, talk, want, open: Box::new(open) });
        }
    }
    replay(&raw, &all);
}

/// Opens a meeting on the test world, about this man of yours.
type Opens = Box<dyn Fn(&mut Game, u32) -> u32 + Sync>;

/// One talk of a replay: what you type, line by line, and the answer the
/// last line gives (0: none).
pub(super) struct Line {
    pub name: &'static str,
    pub talk: &'static [&'static str],
    pub want: u32,
    pub open: Opens,
}

/// Plays every line AFM_TIMES times (once unless set), a few talks at a
/// time, and counts the ones that came to the answer they give.
pub(super) fn replay(raw: &str, lines: &[Line]) {
    let times: usize = std::env::var("AFM_TIMES").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let all: Vec<&Line> = lines.iter().flat_map(|x| std::iter::repeat_n(x, times)).collect();
    let (next, right) = (std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0));
    std::thread::scope(|sc| {
        for _ in 0..6 {
            sc.spawn(|| {
                while let Some((at, x)) = Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                    .and_then(|k| all.get(k).map(|x| (k, x)))
                {
                    let (out, fits) = one_real(raw, at, x);
                    println!("{out}   {}\n", if fits { "RIGHT" } else { "WRONG" });
                    right.fetch_add(usize::from(fits), std::sync::atomic::Ordering::Relaxed);
                }
            });
        }
    });
    println!("{} of {} right", right.into_inner(), all.len());
}

/// A staff meeting of the replay, set up as the world would have it.
fn staff_meeting(g: &mut Game, him: u32, kind: Kind, c: i64) -> u32 {
    use afm_engine::game::sim::InjuryKind;
    let w = g.world.as_mut().unwrap();
    let i = folk::person(w, him).unwrap();
    if kind == Kind::FlightRisks {
        (w.people[i].mood, w.people[i].stars, w.people[i].cal.lean) = (-0.9, 4, 0.4);
    }
    let (a, b) = match (kind, c) {
        (Kind::StaffMeeting | Kind::Holdover, _) => (coach(g), 0),
        (Kind::Proposal, 1) => (coach(g), (him as u64) << 32 | older(g, i) as u64),
        (Kind::Proposal, _) => {
            // Back from a hamstring that isn't sound yet.
            let (from, back) = (w.today.add(-20), w.today.add(-2));
            let heal = afm_engine::training::seat::Healing { kind: InjuryKind::Hamstring, from, back, again: false };
            w.training.healing.insert(him, heal);
            (0, him as u64)
        }
        _ => (him as u64, 0),
    };
    meeting(g, kind, a, b, c)
}

/// One of the replay's talks: what was heard and said, and whether the
/// last line came to the answer it gives.
fn one_real(raw: &str, at: usize, line: &Line) -> (String, bool) {
    use afm_ai::{Key, Model, Real};
    use std::sync::{Arc, Mutex};
    /// The real model, keeping the ear's acts, on other rules if you set
    /// them.
    struct Heard(Real, Option<String>, Arc<Mutex<String>>);
    impl Model for Heard {
        fn call(&self, req: &afm_ai::Request) -> Result<afm_ai::Reply, afm_ai::Failure> {
            let mut req = req.clone();
            if let Some(r) = self.1.as_ref().filter(|_| req.label == EAR) {
                req.rules = r.clone();
            }
            // What a case's form asks, from a file, to try its words with no
            // build (`ear::request_careful`).
            if let Some(ask) = std::env::var("AFM_ASK").ok().and_then(|x| std::fs::read_to_string(x).ok())
                && let Some(d) =
                    req.schema.as_mut().and_then(|v| v.pointer_mut("/properties/meeting_answer/description"))
            {
                *d = json!(ask.trim());
            }
            let r = self.0.call(&req);
            if let Ok(x) = &r
                && req.label == EAR
            {
                let v: Value = serde_json::from_str(&x.text).unwrap_or_default();
                let act =
                    |a: &Value| format!("{} {} {} ({})", a["act"], a["what"], a["value"], a["words"]).replace('"', "");
                if let Some(x) = v.get("meeting_answer") {
                    self.2.lock().unwrap().push_str(&format!("   answer: {x}\n"));
                }
                let acts: Vec<String> = v["acts"].as_array().into_iter().flatten().map(act).collect();
                self.2.lock().unwrap().push_str(&format!("   ear: {acts:?}\n"));
            }
            r
        }
    }
    let (mut g, _, him) = game(&format!("call-real-{at}"), false);
    let real = Real::new(Key::parse(raw).expect("an Anthropic key")).with_timeout(std::time::Duration::from_secs(90));
    let proxy = std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1");
    let rules = std::fs::read_to_string(std::env::var("AFM_EAR_RULES_FILE").unwrap_or_default()).ok();
    let heard = Arc::new(Mutex::new(String::new()));
    let real = if proxy { real.with_proxy_from_env() } else { real };
    g.ai.use_real_for_tests(Arc::new(Heard(real, rules, heard.clone())));
    let Line { name, talk, want, .. } = *line;
    let id = (line.open)(&mut g, him);
    let label = your_call::listed(&scene_of(&g, id)).into_iter().find(|p| p.code == want).map(your_call::words);
    let mut out = format!("== {name}: {talk:?}, wants {label:?}\n");
    if your_call::listed(&scene_of(&g, id)).is_empty() {
        return (out + "   no answers on offer here\n", false);
    }
    let mut cards = Vec::new();
    for l in talk {
        let t = ok(&mut g, "people_say", json!({ "id": id, "text": l }))["ticket"].as_u64().unwrap();
        let start = std::time::Instant::now();
        let v = loop {
            let v = ok(&mut g, "ai_poll", json!({ "ticket": t }));
            if v["state"] != "wait" || start.elapsed().as_secs() > 120 {
                break v;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        if v["heard"].is_null() {
            out.push_str(&format!("   no reading: {v}\n"));
        }
        cards = v["confirm"].as_array().into_iter().flatten().map(|x| x["text"].to_string()).collect();
        let lines = scene_of(&g, id).lines;
        let from = lines.iter().rposition(|x| x.by == 1).unwrap_or(0);
        let his = lines[from..].iter().skip(1).map(|x| x.text.as_str()).collect::<Vec<_>>().join(" / ");
        out.push_str(&std::mem::take(&mut *heard.lock().unwrap()));
        out.push_str(&format!("   heard: {} | cards: {cards:?}\n   he says: {his}\n", v["heard"]));
    }
    let fits = match &label {
        Some(l) => cards.len() == 1 && cards[0].contains(&format!("Your answer: {l}")),
        None => want == 0 && !cards.iter().any(|x| x.contains("Your answer")),
    };
    (out, fits)
}

/// A teammate a class older at his spot, on your roster.
fn older(g: &mut Game, young: usize) -> u32 {
    let w = g.world.as_mut().unwrap();
    let k =
        (0..w.people.len()).find(|&k| k != young && w.people[k].stage == afm_engine::world::Stage::HighSchool).unwrap();
    let y = w.people[young].clone();
    let q = &mut w.people[k];
    (q.stage, q.college, q.class_of, q.college_seasons) = (y.stage, y.college, y.class_of - 2, 3);
    (q.last_role, q.trust) = (Some(afm_engine::player::PlayingTime::Starter), y.trust);
    q.player.position = y.player.position;
    let p = y.college.unwrap();
    w.programs[p].roster.push(k);
    w.people[k].player.id
}
