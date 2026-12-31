//! His word on his own work (Cain 2026-12-25, a hurt running back who said
//! "he'll make it happen": "so how can i trust that he actually does it"),
//! on Cain's own two lines: the first holds nobody, the second starts real
//! sessions and hangs the coach's side on them.

use afm_engine::attributes::Attr;
use afm_engine::training::word::On;
use afm_engine::world::folk::person;
use serde_json::Value;

use super::super::ear::{EAR, condition};
use super::super::voice::VOICE;
use super::tests::{act, ear, game, ok, say, talk, voice};

#[test]
fn his_own_work_is_a_condition_of_its_own() {
    for w in [
        "if you promise to work on that tirelessly and i see that progress",
        "if his upper body gets stronger",
        "if you put in the work on your own",
    ] {
        assert_eq!(condition(w), "work", "{w}");
    }
    assert_eq!(condition("if you show me in practice"), "practice");
    assert_eq!(condition("if you get to 225 pounds"), "body");
}

#[test]
fn a_yes_to_his_own_work_starts_real_sessions() {
    let (mut g, f, him) = game("own-word", true);
    let f = f.unwrap();
    {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 0.8;
    }
    let id = talk(&mut g, him, "role");
    let mut said = |asks: &str, text: &str| -> Value {
        let mut a = act("request", "own_work", "", "");
        a["words"] = asks.into();
        f.push(EAR, Ok(ear(vec![a], vec![], false)));
        f.push(VOICE, Ok(voice("Yes sir.", "")));
        say(&mut g, id, text)
    };
    let v = said("promise me one thing", "I got big plans for you, but only if you can promise me one thing.");
    assert!(v.to_string().contains("haven't told him to what"), "{v}");
    let v = said("work on your upper body tirelessly", "Promise me you'll work on your upper body tirelessly.");
    assert!(v.to_string().contains("He gave you his word to lift for his upper body on his own"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.len(), 1);
    assert_eq!(w.training.words[0].on, On::Skill(Attr::Strength));
    let i = person(w, him).unwrap();
    let page = crate::lane_training::word::tab(w, i);
    assert_eq!(page["list"][0]["state"], "Just started", "{page}");
}

/// A yes to class and to a tutor, read by the ear: two words of his, each on
/// his sheet.
#[test]
fn a_yes_to_class_and_a_tutor_are_his_word() {
    let (mut g, f, him) = game("class-word", true);
    let f = f.unwrap();
    let college = {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 0.8;
        w.people[i].stage == afm_engine::world::Stage::College
    };
    assert!(college);
    let id = talk(&mut g, him, "role");
    let class = act("request", "class", "", "");
    let mut tutor = act("request", "own_work", "", "");
    tutor["words"] = "see the tutor twice a week".into();
    f.push(EAR, Ok(ear(vec![class, tutor], vec![], false)));
    f.push(VOICE, Ok(voice("Yes sir.", "")));
    let v = say(&mut g, id, "I need you in class every day, and you see the tutor twice a week.").to_string();
    assert!(v.contains("He gave you his word to go to class"), "{v}");
    assert!(v.contains("He gave you his word to see a tutor for his classes"), "{v}");
    assert!(!v.contains("holds him to it"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.iter().map(|x| x.on).collect::<Vec<_>>(), [On::Class, On::Tutor]);
    let page = crate::lane_training::word::tab(w, person(w, him).unwrap());
    assert!(page["list"][0]["first"].as_str().unwrap().contains("first full week of class"), "{page}");
}

/// A yes to special teams and to playing hurt, read by the ear: two words of
/// his on his sheet; camp is no choice of a college man's, and you are told.
#[test]
fn a_yes_to_the_units_and_to_playing_hurt_are_his_word() {
    let (mut g, f, him) = game("field-word", true);
    let f = f.unwrap();
    {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 1.0;
        w.people[i].stage = afm_engine::world::Stage::College;
        let p = &mut w.people[i].player;
        afm_engine::athlete::set_position(p, afm_engine::positions::Position::RB);
        p.attributes.set(Attr::Toughness, 85.0);
        p.personality.competitiveness = 16.0;
        p.personality.traits.set(afm_engine::player::Trait::Greed, 3.0);
    }
    let id = talk(&mut g, him, "role");
    let acts = ["special_teams", "play_hurt", "report"].map(|x| act("request", x, "", ""));
    f.push(EAR, Ok(ear(acts.to_vec(), vec![], false)));
    f.push(VOICE, Ok(voice("Yes sir.", "")));
    let line = "I want you on special teams, playing through it when you're banged up, and at camp on time.";
    let v = say(&mut g, id, line).to_string();
    assert!(!v.contains("talk_confirm"), "his word needs no click of yours: {v}");
    assert!(v.contains("He gave you his word to play special teams"), "{v}");
    assert!(v.contains("He gave you his word to play hurt"), "{v}");
    assert!(v.contains("camp isn't a choice at this level"), "{v}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.iter().map(|x| x.on).collect::<Vec<_>>(), [On::Units, On::Hurt]);
    let page = crate::lane_training::word::tab(w, person(w, him).unwrap());
    assert!(page["list"][1]["first"].as_str().unwrap().contains("first game week"), "{page}");
    assert_eq!(page["list"][1]["state"], "Not started yet", "{page}");
}

/// On the ear and the voice your side of it is an offer: once you make it,
/// more snaps than he plays now hang on the work he promised.
#[test]
fn an_offer_of_more_snaps_hangs_on_his_work() {
    use afm_engine::world::folk::{promise, talks::PromiseTo};
    let (mut g, f, him) = game("own-word-offer", true);
    let f = f.unwrap();
    let now = {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        w.people[i].trust = 0.8;
        promise::share_now(w, i) as f32
    };
    let id = talk(&mut g, him, "role");
    let mut offer = act("offer", "", "", "");
    offer["deal"] = "Promise".into();
    offer["words"] = "if you work on that and I see progress, I'll get you more snaps".into();
    let mut ask = act("request", "own_work", "", "");
    ask["words"] = "work on your upper body tirelessly".into();
    f.push(EAR, Ok(ear(vec![offer, ask], vec![], false)));
    f.push(VOICE, Ok(voice("Yes sir, I'll be in there.", "")));
    let line = "Work on your upper body tirelessly. If you work on that and I see progress, I'll get you more snaps.";
    let v = say(&mut g, id, line);
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned().unwrap_or_else(|| panic!("a card: {v}"));
    assert_eq!(c["cmd"], "talk_confirm");
    let mut args = c["args"].clone();
    args["yes"] = true.into();
    ok(&mut g, "talk_confirm", args);
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.training.words.len(), 1, "one word, not two");
    let p = w.folk.promises.iter().find(|p| p.to == PromiseTo::Player(him)).expect("on the ledger");
    let u = p.terms.usage.expect("a share");
    assert!(u.share && !u.most && u.n > now, "{now}: {u:?}");
    assert_eq!(p.terms.cond, promise::Cond::Work, "{}", p.words());
    assert_eq!(afm_engine::training::word::stakes(w, him).len(), 1);
}

/// Summer school in high school (2026-12-31; a yes there ran nothing): your
/// own player's yes and a recruit's each go on the sheet with the class and
/// the days of his state's summer school. A recruit's other work is his own
/// coach's business.
#[test]
fn a_high_schoolers_yes_to_summer_school_is_his_word() {
    use afm_engine::world::background::Decider;
    use afm_engine::world::folk::scene::Kind;
    use afm_engine::world::seat::Job;
    let asked = |g: &mut crate::Game, f: &afm_ai::Fake, id: u32, words: &str| {
        let mut a = act("request", "own_work", "", "");
        a["words"] = words.into();
        f.push(EAR, Ok(ear(vec![a], vec![], false)));
        f.push(VOICE, Ok(voice("Yes sir. I'll go.", "")));
        say(g, id, "I need you in summer school this year to get that core grade up. Will you do it?").to_string()
    };
    // A recruit's call.
    let (mut g, f, sid, i, id, _) = super::recruit_tests::recruit_talk("summer", Kind::RecruitCall, Decider::Himself);
    {
        let w = g.world.as_mut().unwrap();
        let you = w.career.as_ref().unwrap().coach as u32;
        let p = &mut w.people[i];
        (p.class_of, p.trust, p.trust_in) = (w.year + 1, 0.9, you);
    }
    let v = asked(&mut g, &f, sid, "go to summer school this year");
    let w = g.world.as_ref().unwrap();
    println!("{v}");
    assert_eq!(w.training.words.iter().map(|x| (x.id, x.on)).collect::<Vec<_>>(), [(id, On::Summer)], "{v}");
    assert!(v.contains("He gave you his word to go to summer school"), "{v}");
    assert!(!v.contains("holds him to it"), "{v}");
    asked(&mut g, &f, sid, "watch film on your own");
    assert_eq!(g.world.as_ref().unwrap().training.words.len(), 1, "his own coach's");
    // Your own player at a high school.
    let (mut g, f, him) = game("summer-hs", true);
    let f = f.unwrap();
    {
        let w = g.world.as_mut().unwrap();
        let i = person(w, him).unwrap();
        let old = w.people[i].college.take().unwrap();
        w.programs[old].roster.retain(|&x| x != i);
        let h = w.people[i].hs;
        let q = &mut w.people[i];
        q.stage = afm_engine::world::Stage::HighSchool;
        (q.class_of, q.trust, q.college_seasons) = (w.year + 1, 0.8, 0);
        w.high_schools[h].roster.push(i);
        w.start_career(&super::tests::you(), Job::HighSchool(h), 7);
    }
    let id = talk(&mut g, him, "role");
    let v = asked(&mut g, &f, id, "go to summer school this year");
    println!("{v}");
    assert!(v.contains("He gave you his word to go to summer school"), "{v}");
    assert_eq!(g.world.as_ref().unwrap().training.words.iter().map(|x| x.on).collect::<Vec<_>>(), [On::Summer]);
}

/// "Can I count on you?" after an ask is that ask, not a question he can
/// dodge; one of its own, or one about something else, stays.
#[test]
fn a_question_for_his_yes_is_the_ask_itself() {
    use super::super::ear::asks_once;
    use afm_engine::world::folk::persona::ear::{Act, Reading};
    use afm_engine::world::folk::persona::knows::Topic;
    use afm_engine::world::folk::persona::terms::Request;
    let ask = Act::Request(Request::OwnWork("take a class this summer".into()));
    let q = |s: &str| Act::Question { topic: Topic::Grades, about: None, words: s.into() };
    let read = |acts: Vec<Act>| asks_once(Reading { acts, ..Reading::default() }).acts;
    let kept = read(vec![ask.clone(), q("Can I count on you?")]);
    assert!(matches!(kept.as_slice(), [Act::Request(_)]), "{kept:?}");
    assert_eq!(read(vec![q("Can I count on you?")]).len(), 1);
    assert_eq!(read(vec![ask, q("How are your grades?")]).len(), 2);
}

/// Your lines to a recruit said on the real model: whether the ear files
/// them as summer school and what is on his sheet after. `AFM_AI_KEY` holds
/// a key; without one it does nothing.
#[test]
#[ignore = "calls the real model"]
fn real_recruit_summer_word() {
    use afm_engine::same::Same;
    use afm_engine::world::background::Decider;
    use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
    use afm_engine::world::front_office::college as fc;
    use afm_engine::world::scouting::file::gpa;
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    /// The real model, with what the ear wrote and what the voice was told
    /// printed.
    struct Heard(afm_ai::Real);
    impl afm_ai::Model for Heard {
        fn call(&self, req: &afm_ai::Request) -> Result<afm_ai::Reply, afm_ai::Failure> {
            let r = self.0.call(req);
            match &r {
                Ok(x) if req.label == EAR => println!("EAR: {}", x.text),
                Ok(_) => println!("CARD: {}", req.user.rsplit("What the game decided").next().unwrap_or_default()),
                Err(_) => {}
            }
            r
        }
    }
    for line in [
        "Your core GPA is a little low for the NCAA. I want you in summer school this year to get it up. Will you do that for me?",
        "Go take a class this summer, get that math grade fixed. Can I count on you?",
    ] {
        // A junior whose grades are what you say they are.
        let (mut g, ..) = super::recruit_tests::recruit_talk("real-summer", Kind::RecruitCall, Decider::Himself);
        let w = g.world.as_mut().unwrap();
        w.add_class_aged(16);
        let i = (0..w.people.len())
            .filter(|&i| w.people[i].stage == afm_engine::world::Stage::HighSchool && w.people[i].class_of > w.year)
            .filter(|&i| w.people[i].family().decider == Decider::Himself)
            .min_by(|&a, &b| gpa(&w.people[a]).same_cmp(&gpa(&w.people[b])))
            .unwrap();
        println!("his GPA: {:.2}", gpa(&w.people[i]));
        let you = w.career.as_ref().unwrap().coach as u32;
        (w.people[i].trust, w.people[i].trust_in) = (0.6, you);
        let id = w.people[i].player.id;
        fc::add(w, id).unwrap();
        let mut s = Scene::new(Kind::RecruitCall, w.today, "A talk".to_string());
        (s.a, s.b, s.who) = (id as u64, w.seat.and_then(|s| s.program).unwrap() as u64, vec![Who::Player(id)]);
        let sid = scene::add(w, s);
        ok(&mut g, "people_scene", serde_json::json!({ "id": sid }));
        let real = afm_ai::Real::new(afm_ai::Key::parse(&raw).expect("an Anthropic key"));
        let proxy = std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1");
        g.ai.use_real_for_tests(std::sync::Arc::new(Heard(if proxy { real.with_proxy_from_env() } else { real })));
        let t = ok(&mut g, "people_say", serde_json::json!({ "id": sid, "text": line }))["ticket"].as_u64().unwrap();
        let start = std::time::Instant::now();
        let v = loop {
            let v = ok(&mut g, "ai_poll", serde_json::json!({ "ticket": t }));
            if v["state"] != "wait" || start.elapsed().as_secs() > 120 {
                break v;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        let w = g.world.as_ref().unwrap();
        let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
        println!("COACH: {line}\nHIM:   {}", s.lines.last().map(|x| x.text.clone()).unwrap_or_default());
        println!("heard: {} done: {}", v["heard"], v["reply"]["outcome"]);
        println!("words: {:?}\n", w.training.words.iter().map(|x| (x.on, x.meant)).collect::<Vec<_>>());
    }
}
