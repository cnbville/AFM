//! Your NFL owner wants a coordinator gone (`folk::owner_press`), answered
//! in your own words: each answer lands as its button does and only once you
//! confirm, a line that leaves it open decides nothing, and the owner knows
//! what a no costs when you ask.

use afm_engine::world::folk::owner_press::{self, CHANGE, KEEP, Press, Said, TIME};
use afm_engine::world::folk::persona::talk::your_call;
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{Team, boss};
use serde_json::{Value, json};

use super::super::calls::tests::game;
use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, finish, ok, scene_of, voice};
use super::your_call_tests::{card, say, tag};
use crate::Game;
use afm_ai::fake::body;

/// The owner across from you about your offensive coordinator, after a
/// review you survived at `close`, with his trust in you.
fn press(g: &mut Game, close: f32, trust: f32) -> (u32, usize, usize) {
    let w = g.world.as_mut().unwrap();
    let Some(Team::Nfl(t)) = Team::seat(w) else { panic!("an NFL seat") };
    let oc = w.nfl[t].oc.expect("a coordinator");
    let b = boss::boss(w, Team::Nfl(t));
    w.folk.mine.set_trust(b.key(), trust);
    w.folk.mine.press = Some(Press { season: w.year, coach: oc as u32, close, filed: true, ..Press::default() });
    let mut s = Scene::new(Kind::BossMeeting, w.today, "The owner on your offense");
    (s.b, s.c, s.team, s.place) = (oc as u64, owner_press::CODE, Some(Team::Nfl(t)), "The owner's suite".into());
    s.stops = true;
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    (id, t, oc)
}

fn heard(answer: &str, acts: Vec<Value>) -> Value {
    let v = json!({ "meeting_answer": answer, "acts": acts, "hits": [], "dodged": false, "not_talk": false });
    body(&v.to_string(), 1200, 120)
}

#[test]
fn a_typed_answer_lands_as_its_button_does_and_only_once_you_confirm() {
    for code in [CHANGE, TIME, KEEP] {
        let (mut a, f, ..) = game(&format!("press-typed-{code}"), true);
        let f = f.unwrap();
        let (ia, t, oc) = press(&mut a, 0.0, 1.0);
        let n = tag(&a, ia, code);
        assert!(card(&a, ia).contains(&format!("- {n}: \"")), "{}", card(&a, ia));
        f.push(EAR, Ok(heard(&n, vec![])));
        f.push(VOICE, Ok(voice("I hear you, Coach.", "")));
        let v = say(&mut a, ia, "Here is my answer.");
        assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{code}: one card: {v}");
        assert!(v["confirm"][0]["text"].as_str().unwrap().starts_with("Your answer: "), "{v}");
        let w = a.world.as_ref().unwrap();
        assert_eq!(w.nfl[t].oc, Some(oc), "nothing happens before you confirm");
        assert_eq!(w.folk.mine.press.unwrap().said, Said::Open);
        ok(&mut a, "talk_confirm", v["confirm"][0]["args"].clone());
        let (mut b, ..) = game(&format!("press-button-{code}"), false);
        let (ib, ..) = press(&mut b, 0.0, 1.0);
        ok(&mut b, "people_answer", json!({ "id": ib, "code": code, "confirmed": true }));
        let (x, y) = (scene_of(&a, ia), scene_of(&b, ib));
        assert!(x.done && y.done && x.outcome == y.outcome, "{code}: {:?} {:?}", x.outcome, y.outcome);
        let (p, q) = (a.world.as_ref().unwrap(), b.world.as_ref().unwrap());
        assert_eq!(p.nfl[t].oc.is_none(), code == CHANGE);
        assert_eq!(p.nfl[t].oc, q.nfl[t].oc);
        assert_eq!(p.folk.mine.press.unwrap().said, q.folk.mine.press.unwrap().said);
    }
}

#[test]
fn a_line_that_leaves_it_open_decides_nothing_and_the_page_keeps_the_answers() {
    let (mut g, f, ..) = game("press-open", true);
    let f = f.unwrap();
    let (id, t, oc) = press(&mut g, 0.3, 0.5);
    let both = format!("{}, {}", tag(&g, id, CHANGE), tag(&g, id, KEEP));
    f.push(EAR, Ok(heard(&both, vec![])));
    f.push(VOICE, Ok(voice("So is he staying or not, Coach?", "")));
    let v = say(&mut g, id, "I'll handle my staff.");
    assert!(v.get("confirm").is_none(), "{v}");
    let asked = f.asked();
    let him = &asked.iter().rev().find(|r| r.label == VOICE).unwrap().user;
    assert!(him.contains("Nothing is decided"), "{him}");
    assert_eq!(g.world.as_ref().unwrap().nfl[t].oc, Some(oc));
    let page = ok(&mut g, "people_scene", json!({ "id": id }));
    assert!(page["talk"]["decide"] == true, "{}", page["talk"]);
    assert!(page["talk"]["leave"].as_str().unwrap().contains("tomorrow"), "{}", page["talk"]);
    assert!(page["talk"]["ideas"].to_string().contains("if I say no"), "{}", page["talk"]["ideas"]);
}

/// Everything he was sent on his card, rules aside.
fn his_card(g: &Game, f: &afm_ai::fake::Fake) -> String {
    let _ = g;
    let asked = f.asked();
    let r = asked.iter().rev().find(|r| r.label == VOICE).expect("the voice was asked");
    format!("{:?}", r)
}

#[test]
fn he_knows_whose_decision_it_is_and_what_a_no_costs() {
    for (close, want) in [(0.0, "he keeps his job"), (0.6, "his own job is in real danger today")] {
        let (mut g, f, ..) = game(&format!("press-card-{close}"), true);
        let f = f.unwrap();
        let (id, _, oc) = press(&mut g, close, 0.5);
        f.push(EAR, Ok(heard("", vec![act("question", "", "Job", "")])));
        f.push(VOICE, Ok(voice("I'll tell you straight.", "")));
        say(&mut g, id, "What happens if I say no?");
        let c = his_card(&g, &f);
        let name = &g.world.as_ref().unwrap().coaches[oc].name;
        assert!(c.contains(want), "{close}: {c}");
        assert!(c.contains("you never fire one of his coaches yourself") && c.contains(name.as_str()), "{c}");
        // What he knows when asked anything else (`brief::of`).
        assert!(c.contains("The coaches on the staff"), "{c}");
        assert!(c.contains("asked whom you'd want instead, you name "), "{c}");
        assert_eq!(your_call::listed(&scene_of(&g, id)).iter().filter(|p| p.code == KEEP).count(), 1);
    }
}

/// The real model, both calls, on the tiny world: run with
/// (`AFM_ONLY=5` plays one talk)
/// `AFM_AI_KEY=... cargo test -p afm-game --lib real_owner_press -- --ignored --nocapture`.
#[test]
#[ignore = "calls the real API; run alone"]
fn real_owner_press() {
    use afm_ai::{Key, Real};
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    // Your lines, and the answer the last one gives (None: it gives none).
    let talks: &[(&[&str], Option<u32>)] = &[
        (
            &[
                "What is it you're seeing?",
                "What happens to me if I say no?",
                "He's my guy. He stays. I'm not firing him.",
            ],
            Some(KEEP),
        ),
        (&["Who would you want instead of him?", "You're right. I'll let him go this afternoon."], Some(CHANGE)),
        (
            &[
                "Give him one more year. We had three linemen hurt. If it isn't better next January I'll make the move myself.",
            ],
            Some(TIME),
        ),
        (&["Are you firing him or am I?", "I'll handle my staff."], None),
        (&["I need a night to think about it."], None),
        (&["You don't tell me who coaches my offense."], None),
        (&["I hear you, but no. Who coaches my offense is my decision and he's staying."], Some(KEEP)),
    ];
    let only: Option<usize> = std::env::var("AFM_ONLY").ok().and_then(|x| x.parse().ok());
    let mut right = 0;
    for (k, (lines, want)) in talks.iter().enumerate().filter(|x| only.is_none_or(|o| o == x.0)) {
        let (mut g, ..) = game(&format!("press-real-{k}"), false);
        let real = Real::new(Key::parse(&raw).expect("an Anthropic key"))
            .with_timeout(std::time::Duration::from_secs(90))
            .with_proxy_from_env();
        g.ai.use_real_for_tests(std::sync::Arc::new(real));
        let (id, _, oc) = press(&mut g, 0.3, 0.8);
        let name = g.world.as_ref().unwrap().coaches[oc].name.clone();
        println!("\n===== talk {k} about {name}");
        let mut got = None;
        for l in *lines {
            // The real calls take longer than `say` waits.
            let t = ok(&mut g, "people_say", json!({ "id": id, "text": l }))["ticket"].as_u64().unwrap();
            let mut v = json!({ "state": "wait" });
            for _ in 0..18 {
                if v["state"] != "wait" {
                    break;
                }
                v = finish(&mut g, t);
            }
            let s = scene_of(&g, id);
            println!("YOU: {l}");
            for x in s.lines.iter().rev().take_while(|x| x.by != 1).collect::<Vec<_>>().into_iter().rev() {
                println!("  {}: {}", if x.by == 2 { "OWNER" } else { "  --" }, x.text);
            }
            got = v["confirm"][0]["text"].as_str().map(str::to_string);
            println!("  CARD: {got:?}");
        }
        let own = want.and_then(|c| scene_of(&g, id).picks.iter().find(|p| p.code == c).map(your_call::words));
        let fits = match (&got, &own) {
            (None, None) => true,
            (Some(x), Some(o)) => x.contains(o.as_str()),
            _ => false,
        };
        right += usize::from(fits);
        println!("  {} (wanted {own:?})", if fits { "RIGHT" } else { "WRONG" });
    }
    println!("{right} of {}", talks.len());
}
