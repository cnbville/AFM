//! A player, a recruit, his family or a caller who waits on your answer
//! gets it in your own words (2026-12-31: a typed "I'll let you go" to a
//! signee who asked out did nothing, and nor did a yes or a no to a star's
//! ask): the ear's card lists every answer the meeting waits on, your line
//! names one, and your confirm lands it exactly as the pick does.

use afm_engine::world::Stage;
use afm_engine::world::folk::persona::talk::{store, your_call};
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
use afm_engine::world::folk::{self as folk, Team};
use afm_engine::world::front_office::college;
use afm_engine::world::ground::scenes::{self, Kind as GroundKind};
use serde_json::json;

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, ok, scene_of, voice};
use super::wrap_tests::{rule_break, signee_call};
use super::your_call_tests::{Line, call, card, replay, say, tag};
use crate::Game;
use afm_ai::fake::body;

/// A scene of this kind about this man, opened through the screen.
fn put(g: &mut Game, kind: Kind, a: u64, b: u64, c: i64, place: &str) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(kind, w.today, "He waits on your answer");
    (s.a, s.b, s.c, s.stops, s.team) = (a, b, c, false, Team::seat(w));
    s.place = place.into();
    if kind == Kind::Ground {
        s.who = vec![Who::Player(a as u32)];
    }
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    id
}

/// Your program, its number.
fn mine(g: &Game) -> usize {
    let Some(Team::College(p)) = Team::seat(g.world.as_ref().unwrap()) else { panic!("a college seat") };
    p
}

/// Another program with a head coach, and him.
fn other(g: &Game) -> (usize, usize) {
    let me = mine(g);
    let w = g.world.as_ref().unwrap();
    (0..w.programs.len()).filter(|&p| p != me).find_map(|p| Some((p, w.programs[p].head_coach?))).unwrap()
}

/// He was arrested: the meeting it calls for.
fn arrest(g: &mut Game, him: u32) -> u32 {
    use afm_engine::world::folk::{arrests, courts};
    let w = g.world.as_mut().unwrap();
    let i = folk::person(w, him).unwrap();
    courts::amateur(w, i, "a DUI", 1);
    let s = w.folk.scenes.iter().find(|s| s.a == him as u64 && s.b == arrests::ARREST && !s.done).cloned().unwrap();
    w.today = s.date;
    scene::open(w, s.id).unwrap();
    s.id
}

/// A captain's place is open: his meeting as it stands once he has opened
/// it. The test world plays no season, so its answers land in the engine's
/// own tests (`captain_places`); here the lines are read.
fn captain(g: &mut Game, him: u32) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(Kind::Captains, w.today, "A captain's place is open");
    (s.a, s.stops, s.team, s.opened) = (him as u64, false, Team::seat(w), true);
    s.place = "Your office".into();
    s.who.push(Who::Player(him));
    s.them("He", "Coach, we lost one of our captains. The room wants to know who steps up.", None);
    s.pick(90, "Let the room vote", "Listen", "calm", "The players choose.");
    s.pick(100, "Name Marcus Bell, a junior", "Tell it straight", "firm", "Nobody is passed over.");
    s.pick(91, "Play on with the captains we have", "Tell it straight", "calm", "Nobody steps in.");
    scene::add(w, s)
}

/// Another school's man offers you a player of his before the portal.
fn friend(g: &mut Game, _: u32) -> u32 {
    let (p, coach) = other(g);
    let w = g.world.as_mut().unwrap();
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::College && w.people[i].college == Some(p));
    // The small world's other rosters may be empty: anyone but yours.
    let i = i.unwrap_or_else(|| (0..w.people.len()).find(|&i| w.people[i].college.is_none()).unwrap());
    let kid = w.people[i].player.id;
    let mut s = Scene::new(Kind::Backchannel, w.today, "A friend calls before the portal");
    (s.a, s.b, s.c, s.stops, s.team) = (kid as u64, 15, p as i64, false, Team::seat(w));
    // For a favour, no money.
    s.f = [0.0, 2.0, 0.0, 0.0];
    s.place = "On the phone".into();
    s.who = vec![Who::Coach(coach), Who::Player(kid)];
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    id
}

/// A coach you know asks you to talk at his clinic.
fn favour(g: &mut Game, _: u32) -> u32 {
    let (_, coach) = other(g);
    put(g, Kind::ReachOut, coach as u64, 1, 0, "On the phone")
}

/// A recruit calls before he posts it: he's going elsewhere.
fn announces(g: &mut Game, _: u32) -> u32 {
    let (p, _) = other(g);
    let w = g.world.as_ref().unwrap();
    let kid = w.people.iter().find(|x| x.stage == Stage::HighSchool).unwrap().player.id;
    put(g, Kind::Ground, kid as u64, GroundKind::Announcement.code(), p as i64, "On the phone")
}

/// A kid with no offer from you and his family, on an unofficial visit.
fn visit(g: &mut Game, _: u32) -> u32 {
    let me = mine(g);
    let w = g.world.as_mut().unwrap();
    // The test world's boys have all signed: this one is in the next class.
    let class = college::next_class(w);
    let kid = w.people.iter_mut().find(|x| x.stage == Stage::HighSchool).unwrap();
    (kid.class_of, kid.cal.signed) = (class, None);
    kid.cal.offers.retain(|&o| o != me);
    let kid = kid.player.id;
    let mut s = Scene::new(Kind::Ground, w.today, "An unofficial visit");
    (s.a, s.b, s.stops, s.team) = (kid as u64, GroundKind::Unofficial.code(), false, Team::seat(w));
    s.place = "Your building".into();
    s.who = vec![Who::Player(kid)];
    let st = scenes::State { ids: vec![kid], kids: vec![kid], ..Default::default() };
    s.docs.push(scene::Doc {
        title: scenes::STATE_TITLE.into(),
        note: serde_json::to_string(&st).unwrap(),
        ..Default::default()
    });
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    id
}

/// She asks whether it's just the two of you now.
fn asks(g: &mut Game, _: u32) -> u32 {
    use afm_engine::world::folk::dating::{self, Stage};
    use afm_engine::world::folk::your_people::{self as yp, Met};
    let w = g.world.as_mut().unwrap();
    yp::draw(w);
    let met = dating::meet_by(w, w.today.add(-1), Met::Friends).expect("you meet someone");
    w.folk.scenes.retain(|s| s.id != met);
    let x = w.career.as_mut().unwrap().people.seeing.as_mut().unwrap();
    (x.stage, x.dates) = (Stage::Dating, 4);
    let key = x.key;
    put(g, Kind::Date, key, dating::ASKS, 0, "Out, over dinner")
}

type Make = fn(&mut Game, u32) -> u32;

/// Every meeting where someone waits on you, and the answer the tests give.
const WAITING: [(&str, Make, u32); 12] = [
    ("star-yes", |g, him| put(g, Kind::StarPower, him as u64, 0, 0, "Your office"), 800),
    ("star-coach", |g, him| put(g, Kind::StarPower, him as u64, 1, 0, "Your office"), 800),
    ("star", |g, him| put(g, Kind::StarPower, him as u64, 0, 0, "Your office"), 801),
    ("star-no", |g, him| put(g, Kind::StarPower, him as u64, 1, 0, "Your office"), 802),
    ("signee", signee_call, 70),
    ("signee-held", signee_call, 72),
    ("rule", rule_break, 502),
    ("arrest", arrest, 520),
    ("friend", friend, 154),
    ("favour", favour, 85),
    ("announces", announces, 2),
    ("asks", asks, 866),
];

/// Each one: every pick is on the ear's card, nothing happens before you
/// confirm, and the typed answer lands what the button lands.
#[test]
fn an_answer_he_waits_for_lands_as_its_button_does() {
    for (name, make, code) in WAITING {
        let (mut a, f, him) = game(&format!("wait-typed-{name}"), true);
        let f = f.unwrap();
        let ia = make(&mut a, him);
        let s = scene_of(&a, ia);
        assert!(!s.picks.is_empty(), "{name}: opened on its picks: {s:?}");
        assert_eq!(your_call::listed(&s).len(), s.picks.len(), "{name}: every pick is an answer");
        let (t, c) = (tag(&a, ia, code), card(&a, ia));
        assert!(c.contains(&format!("- {t}: \"")), "{name}: {c}");
        f.push(EAR, Ok(ear(vec![call(&t)], vec![], false)));
        f.push(VOICE, Ok(voice("Yes sir.", "")));
        let v = say(&mut a, ia, "Here's where I am on it.");
        assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{name}: one card: {v}");
        let text = v["confirm"][0]["text"].as_str().unwrap();
        assert!(text.starts_with("Your answer: ") && !text.contains(['"', '<']), "{name}: {text}");
        let still = scene_of(&a, ia);
        assert!(!still.done && still.outcome == s.outcome, "{name}: nothing before you confirm: {still:?}");
        ok(&mut a, "talk_confirm", v["confirm"][0]["args"].clone());
        let (mut b, _, him) = game(&format!("wait-button-{name}"), false);
        let ib = make(&mut b, him);
        ok(&mut b, "people_answer", json!({ "id": ib, "code": code, "confirmed": true }));
        let (x, y) = (scene_of(&a, ia), scene_of(&b, ib));
        assert_eq!((x.done, &x.outcome), (y.done, &y.outcome), "{name}");
        assert!(!x.outcome.is_empty(), "{name}: {x:?}");
        // What he holds you to, and how it reads on your promises.
        let held = |g: &mut Game| ok(g, "people_agenda", json!({}))["promises"].clone();
        let (held_a, held_b) = (held(&mut a), held(&mut b));
        assert_eq!(held_a, held_b, "{name}");
        if code == 800 {
            let row = held_a.as_array().and_then(|x| x.last()).unwrap_or_else(|| panic!("{name}: {held_a}"));
            assert_eq!(row["state"], "waiting", "{name}: {row}");
            assert!(!row["test"].as_str().unwrap_or("").is_empty(), "{name}: {row}");
        }
        if x.done {
            assert!(store::open(a.world.as_ref().unwrap(), ia).is_none(), "{name}: the talk closed with it");
        }
    }
}

#[test]
fn ill_let_you_go_lets_the_signee_go() {
    let (mut g, f, him) = game("wait-go", true);
    let f = f.unwrap();
    let id = signee_call(&mut g, him);
    let signed = |g: &Game| {
        let w = g.world.as_ref().unwrap();
        w.people[folk::person(w, him).unwrap()].cal.signed.is_some()
    };
    // "Not that": he stays signed and the call still waits on you. The ear
    // may name the same thing twice: it is one card.
    let both = || vec![act("decision", "offer_pulled", "none", ""), call("a1")];
    f.push(EAR, Ok(ear(both(), vec![], false)));
    f.push(VOICE, Ok(voice("Thank you, Coach.", "")));
    let v = say(&mut g, id, "I'll let you go, son.");
    assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{v}");
    let mut no = v["confirm"][0]["args"].clone();
    no["yes"] = json!(false);
    ok(&mut g, "talk_confirm", no);
    assert!(signed(&g) && !scene_of(&g, id).done);
    f.push(EAR, Ok(ear(both(), vec![], false)));
    f.push(VOICE, Ok(voice("Thank you, Coach. That means a lot.", "")));
    let v = say(&mut g, id, "No, I mean it. You're free to go.");
    let asked = f.asked();
    let heard = &asked.iter().rev().find(|r| r.label == VOICE).unwrap().user;
    assert!(heard.contains("The coach's answer to what this meeting is about: \"Let him go"), "{heard}");
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    assert!(!signed(&g) && scene_of(&g, id).done, "his signing ended");
}

#[test]
fn two_games_is_two_games_and_one_card() {
    use afm_engine::world::folk::rules::Response;
    // The ear names a suspension both ways, the answer as an act or in the
    // form's own place for it; the plain word alone is a game.
    for how in ["act", "form", "word"] {
        let (mut g, f, him) = game(&format!("wait-two-{how}"), true);
        let f = f.unwrap();
        let id = rule_break(&mut g, him);
        let t = tag(&g, id, 504);
        let mut acts = vec![act("decision", "suspended", "none", "")];
        if how == "act" {
            acts.push(call(&t));
        }
        let answer = if how == "form" { format!("{t}: Suspend him two games") } else { String::new() };
        let heard = json!({ "meeting_answer": answer, "acts": acts, "hits": [], "dodged": false, "not_talk": false });
        f.push(EAR, Ok(body(&heard.to_string(), 1200, 120)));
        f.push(VOICE, Ok(voice("Yes, Coach.", "")));
        let v = say(&mut g, id, "You're sitting.");
        assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{v}");
        ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
        let r = g.world.as_ref().unwrap().folk.rules.rulings.last().unwrap().response;
        assert_eq!(r, if how == "word" { Response::BenchGame } else { Response::Suspend(2) });
    }
}

#[test]
fn an_offer_to_a_family_on_campus_is_an_offer() {
    let (mut g, f, him) = game("wait-offer", true);
    let f = f.unwrap();
    let id = visit(&mut g, him);
    let s = scene_of(&g, id);
    let on = your_call::listed(&s);
    assert_eq!(on.len(), 1, "the offer alone: {s:?}");
    let (kid, me) = (s.a as u32, mine(&g));
    let offered = |g: &Game| {
        let w = g.world.as_ref().unwrap();
        w.people[folk::person(w, kid).unwrap()].cal.offers.contains(&me)
    };
    assert!(!offered(&g));
    let (w, room) = (g.world.as_ref().unwrap(), super::room_of(g.world.as_ref().unwrap(), &s));
    let (c, _) = super::super::group::ear(w, &s, &room, &super::parts_of(s.kind), "");
    assert_eq!(c.calls.len(), 1, "the family's card lists it: {c:?}");
    f.push(EAR, Ok(ear(vec![call("a1")], vec![], false)));
    f.push(VOICE, Ok(voice("Thank you, Coach.", "")));
    let v = say(&mut g, id, "We want your son. He has a scholarship here, as of today.");
    assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{v}");
    assert!(!offered(&g), "nothing before you confirm");
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    let s = scene_of(&g, id);
    assert!(s.lines.iter().any(|l| l.text.starts_with("Offered on the spot") || offered(&g)), "{:?}", s.lines);
    assert!(offered(&g) && !s.done, "the visit goes on: {:?}", s.lines);
}

#[test]
fn a_parents_call_waits_on_no_answer() {
    // Its picks are things you say: a typed line already counts as said.
    let (mut g, _, him) = game("wait-parent", false);
    let id = put(&mut g, Kind::ParentCall, him as u64, 0, 0, "On the phone");
    let s = scene_of(&g, id);
    assert!(!s.picks.is_empty() && your_call::listed(&s).is_empty(), "{s:?}");
}

/// Players, recruits and callers answered on the real model, each line in a
/// fresh talk. Run with `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1
/// cargo test -p afm-game --lib real_answers_he_waits_for -- --ignored --nocapture`
/// (`your_call_tests::real_staff_ideas` lists the other switches).
#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn real_answers_he_waits_for() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    type Lines = &'static [(&'static [&'static str], u32)];
    let sets: [(&'static str, Make, Lines); 11] = [
        (
            "star",
            WAITING[0].1,
            &[
                (&["You're right. Whatever you need, it's yours."], 800),
                (&["You can bring me ideas every Monday, but I make the final call."], 801),
                (&["No. Nobody on this team gets to pick his own touches."], 802),
                (&["What does the ball in your hands more look like to you?"], 0),
            ],
        ),
        (
            "star-oc",
            WAITING[1].1,
            &[
                (&["That's not how it works here. He's my coordinator and he's staying."], 802),
                (&["Bring me what the room is seeing and I'll sit down with him, but he keeps his job."], 801),
                (&["Who else in that room feels that way?"], 0),
            ],
        ),
        (
            "signee",
            signee_call,
            &[
                (&["I'll let you go. I wish you nothing but the best."], 70),
                (&["Why do you want to look around?", "Alright. You're free to go, son."], 70),
                (&["Come up here this weekend, see what we're building, then decide."], 71),
                (&["No. You signed with this school and I expect you here in June."], 72),
                (&["What would it take to keep you here?"], 0),
            ],
        ),
        (
            "rule",
            rule_break,
            &[
                (&["Don't let it happen again. That's your one warning."], 500),
                (&["Five in the morning, every day this week. Bring your running shoes."], 502),
                (&["You're not starting Saturday. You can come in after the first series."], 506),
                (&["You're sitting out the next game."], 503),
                (&["You're suspended. Two games."], 504),
                (&["You're done here. Clean out your locker."], 505),
                (&["Tell me what happened."], 0),
            ],
        ),
        (
            "arrest",
            arrest,
            &[
                (&["You're suspended until this is settled in court."], 520),
                (&["You'll sit this week, and then we move on."], 521),
                (&["You keep playing. We let the court do its job."], 523),
                (&["I haven't decided what I'm going to do with you yet."], 0),
            ],
        ),
        (
            "captain",
            captain,
            &[
                (&["Let the guys vote on it."], 90),
                (&["It's Marcus. He's earned it."], 100),
                (&["We don't need another one. We play on with who we've got."], 91),
                (&["Who do the guys look to?"], 0),
            ],
        ),
        (
            "friend",
            friend,
            &[
                (&["Done. We owe you one."], 151),
                (&["I'd rather talk to him myself before you let him go."], 152),
                (&["Appreciate you calling, but we'll pass on this one."], 154),
                (&["What kind of kid is he?"], 0),
            ],
        ),
        (
            "favour",
            favour,
            &[
                (&["Sure, I'll come talk to your guys."], 85),
                (&["I can't make it this spring, I'm sorry."], 86),
                (&["How many coaches are you expecting?"], 0),
            ],
        ),
        (
            "announces",
            announces,
            &[
                (&["Congratulations, son. Go be great over there."], 2),
                (&["I respect it, but I'm not going to stop calling until you sign."], 3),
                (&["What made the difference for you?"], 0),
            ],
        ),
        (
            "visit",
            visit,
            &[
                (&["We'd like to offer your son a scholarship, right here, today."], 300),
                (&["What matters most to you in a school?"], 0),
            ],
        ),
        (
            "asks",
            asks,
            &[
                (&["Yeah. It's just you and me."], 866),
                (&["I'm not there yet. Give me some time."], 867),
                (&["What do you want this to be?"], 0),
            ],
        ),
    ];
    let mut all: Vec<Line> = Vec::new();
    for (name, make, lines) in sets {
        for &(talk, want) in lines {
            all.push(Line { name, talk, want, open: Box::new(make) });
        }
    }
    replay(&raw, &all);
}
