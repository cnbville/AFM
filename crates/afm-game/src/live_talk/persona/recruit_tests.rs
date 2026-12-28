//! Lane N5a on the fake: a recruit's talk and a college staff's call play
//! as v3 talks. A point lands on your case at no more than the chip's
//! size and never raises his trust, a promise counts as you say it,
//! asking him to commit runs the desk's own rule, his family's "let me
//! think" waits on your confirm and answers on its day, and your words to
//! a college staff become the call's word for the trail and your
//! credibility.

use afm_engine::same::Same;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use afm_ai::Fake;
use afm_ai::fake::body;
use afm_engine::world::background::Decider;
use afm_engine::world::data::Division;
use afm_engine::world::folk::case;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::talk::{Parts, recruit};
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
use afm_engine::world::folk::{pitch, pledge};
use afm_engine::world::front_office::college as fc;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{Stage, World, WorldOptions};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use crate::Game;

pub(super) fn you() -> You {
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

pub(super) fn home(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("afm-live-n5a-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// A game at a college on the fake, and a talk of `kind` with a senior
/// holding your offer: (the game, the fake, the talk, his place, his id,
/// your program).
pub(super) fn recruit_talk(name: &str, kind: Kind, decider: Decider) -> (Game, Arc<Fake>, u32, usize, u32, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let mine = w
        .programs
        .iter()
        .position(|p| p.division == Division::FBS && !afm_engine::world::ncaa::service_academy(p))
        .unwrap(); // an academy offers only to boys who apply
    w.start_career(&you(), Job::College(mine), 7);
    w.add_class_aged(17);
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].family().decider == decider)
        .min_by_key(|&i| (w.people[i].class_of, i))
        .expect("a recruit whose family decides this way");
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    fc::offer(&mut w, id).unwrap();
    let mut s = Scene::new(kind, w.today, "A talk".to_string());
    s.a = id as u64;
    s.b = mine as u64;
    s.who = vec![Who::Player(id)];
    let sid = scene::add(&mut w, s);
    let mut g = Game::new(home(name));
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    g.call("people_scene", &json!({ "id": sid })).unwrap();
    (g, f, sid, i, id, mine)
}

/// A call to a senior quarterback who speaks for himself, on your board
/// with no offer from anyone (Cain's call, 2026-11-22: a quarterback with no
/// offers called by an SEC school): (the game, the talk).
pub(super) fn unoffered_qb(name: &str) -> (Game, u32) {
    use afm_engine::positions::Position;
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let mine = w
        .programs
        .iter()
        .enumerate()
        .filter(|(_, p)| p.division == Division::FBS)
        .max_by(|a, b| a.1.prestige.same_cmp(&b.1.prestige))
        .unwrap()
        .0;
    w.start_career(&you(), Job::College(mine), 7);
    w.add_class_aged(17);
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].family().decider == Decider::Himself)
        .min_by_key(|&i| (w.people[i].player.position != Position::QB, w.people[i].class_of, i))
        .expect("a recruit who speaks for himself");
    w.people[i].player.position = Position::QB;
    w.people[i].cal.offers.clear();
    w.people[i].cal.early_offers.clear();
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    let mut s = Scene::new(Kind::RecruitCall, w.today, "A talk".to_string());
    s.a = id as u64;
    s.b = mine as u64;
    s.who = vec![Who::Player(id)];
    let sid = scene::add(&mut w, s);
    let mut g = Game::new(home(name));
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f);
    g.call("people_scene", &json!({ "id": sid })).unwrap();
    (g, sid)
}

/// Andreas Jones's call (talk arguments, Cain 2026-12-06): an unranked
/// senior corner who decides for himself calls about a corner who just
/// committed to you. Yours is his only FBS offer and the rest are FCS (two
/// more FBS offers when `fbs`, so "the only FBS school" is a lie he
/// catches), and two corners who started for you last season were
/// freshmen: (the game, the fake, the talk, his place, your program).
pub(super) fn andreas(name: &str, fbs: bool) -> (Game, Arc<Fake>, u32, usize, usize) {
    use afm_engine::calendar::Date;
    use afm_engine::player::PlayingTime;
    use afm_engine::positions::Position;
    use afm_engine::world::folk::claims::{Group, Kind as Point};
    use afm_engine::world::program::{ProgramSeason, SeasonTotals};
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let mine = w
        .programs
        .iter()
        .position(|p| p.division == Division::FBS && !afm_engine::world::ncaa::service_academy(p))
        .unwrap(); // an academy offers only to boys who apply
    w.start_career(&you(), Job::College(mine), 7);
    w.add_class_aged(17);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    let i = kids
        .iter()
        .copied()
        .filter(|&i| w.people[i].family().decider == Decider::Himself)
        .min_by_key(|&i| (w.people[i].player.position != Position::CB, w.people[i].class_of, i))
        .expect("a recruit who decides for himself");
    {
        let p = &mut w.people[i];
        p.name = "Andreas Jones".into();
        p.player.position = Position::CB;
        p.stars = 0;
        p.cal.offers.clear();
        p.cal.early_offers.clear();
        p.cal.commit = None;
    }
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    fc::offer(&mut w, id).unwrap();
    let level = |w: &World, d: Division, n: usize| -> Vec<usize> {
        (0..w.programs.len()).filter(|&j| j != mine && w.programs[j].division == d).take(n).collect()
    };
    let mut others = level(&w, Division::FCS, 3);
    if fbs {
        others.extend(level(&w, Division::FBS, 2));
    }
    w.people[i].cal.offers.extend(others);
    // A corner of his class who committed to you two days ago: the call.
    let today = w.today;
    let other = kids.iter().copied().find(|&k| k != i && w.people[k].class_of == w.people[i].class_of).unwrap();
    w.people[other].player.position = Position::CB;
    w.people[other].cal.commit = Some((mine, Date(today.0 - 2), false));
    // Last season on the record, with two freshmen starting at corner.
    let last = w.year - 1;
    if w.programs[mine].seasons.last().is_none_or(|x| x.year != last) {
        w.programs[mine].seasons.push(ProgramSeason {
            year: last,
            wins: 7,
            losses: 5,
            conference_title: false,
            national_title: false,
            coach: None,
            strength: 0.5,
            totals: SeasonTotals::default(),
            conference_won: None,
            conference: None,
            division: Some(Division::FBS),
            points: [0, 0],
            share: None,
            vacated: 0,
            post: Default::default(),
            sides: None,
            rooms: None,
        });
    }
    for &k in kids.iter().filter(|&&k| k != i && k != other).take(2) {
        let q = &mut w.people[k];
        q.stage = Stage::College;
        q.college = Some(mine);
        q.class_of = last;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Starter);
        // Starters who have shown more than an unranked kid's film does.
        q.last_performance = Some(75.0).into();
        q.player.position = Position::CB;
        w.programs[mine].roster.push(k);
    }
    let mut s = Scene::new(Kind::FamilyCall, today, "Andreas Jones calls".to_string());
    s.stops = true;
    s.place = "A call from Andreas Jones".into();
    s.a = id as u64;
    s.b = mine as u64;
    s.f[2] = Point::ALL.iter().position(|&k| k == Point::CommitAtSpot).unwrap() as f32;
    s.f[3] = Group::PlayingTime as u8 as f32;
    s.who = vec![Who::Player(id), Who::Group("He decides himself".into())];
    let sid = scene::add(&mut w, s);
    let mut g = Game::new(home(name));
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    g.call("people_scene", &json!({ "id": sid })).unwrap();
    (g, f, sid, i, mine)
}

/// Fuad Hoover's mother's call (Cain 2026-12-20): a high school junior
/// tackle who started for his school last season, whose single mother
/// decides, calls after an assistant on your staff (Coach Hall) left. A
/// tackle who started for you last season (Cameron Glover) is on your
/// roster: (the game, the talk, his place, your program).
pub(super) fn fuad(name: &str) -> (Game, u32, usize, usize) {
    use afm_engine::calendar::{Date, Link};
    use afm_engine::player::PlayingTime;
    use afm_engine::positions::Position;
    use afm_engine::world::background::FamilyStructure;
    use afm_engine::world::folk::claims::{Group, Kind as Point};
    use afm_engine::world::news::{Channel, NewsItem, NewsKind};
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let mine = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    w.start_career(&you(), Job::College(mine), 7);
    w.add_class_aged(16);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    let i = kids
        .iter()
        .copied()
        .filter(|&i| w.people[i].family().decider == Decider::Parent)
        .max_by_key(|&i| (w.people[i].class_of, std::cmp::Reverse(i)))
        .expect("a recruit whose parent decides");
    {
        let p = &mut w.people[i];
        p.name = "Fuad Hoover".into();
        p.player.position = Position::OT;
        p.family_mut().structure = FamilyStructure::SingleParent;
        p.last_role = Some(PlayingTime::Starter);
        p.cal.commit = None;
    }
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    fc::offer(&mut w, id).unwrap();
    // A tackle who started for you last season.
    let last = w.year - 1;
    if let Some(&k) = kids.iter().find(|&&k| k != i && w.people[k].class_of != w.people[i].class_of) {
        let q = &mut w.people[k];
        q.name = "Cameron Glover".into();
        q.stage = Stage::College;
        q.college = Some(mine);
        q.class_of = last;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Starter);
        q.player.position = Position::OT;
        w.programs[mine].roster.push(k);
    }
    // An assistant on your staff, named Hall, left two days ago.
    let today = w.today;
    let hall =
        w.programs[mine].oc.or(w.programs[mine].dc).or(w.programs[mine].head_coach).expect("a coach on your staff");
    w.coaches[hall].name = "Marcus Hall".into();
    let text = "Marcus Hall left the staff.".to_string();
    let item = NewsItem {
        date: Some(Date(today.0 - 2)),
        at: None,
        year: w.year,
        kind: NewsKind::CoachLeft,
        channel: Channel::News,
        program: Some(mine),
        text,
        refs: Vec::new(),
    }
    .link(Link::Coach(hall as u32), "Marcus Hall");
    w.news.push(item);
    let mut s = Scene::new(Kind::FamilyCall, today, "Fuad's mother calls".to_string());
    s.stops = true;
    s.place = "A call from Fuad's mother".into();
    s.a = id as u64;
    s.b = mine as u64;
    s.f[2] = Point::ALL.iter().position(|&k| k == Point::CoachLeft).unwrap() as f32;
    s.f[3] = Group::People as u8 as f32;
    s.who = vec![Who::Player(id), Who::Group("His mother".into())];
    let sid = scene::add(&mut w, s);
    let mut g = Game::new(home(name));
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f);
    g.call("people_scene", &json!({ "id": sid })).unwrap();
    (g, sid, i, mine)
}

pub(super) fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

pub(super) fn finish(g: &mut Game, ticket: u64) -> Value {
    let t = Instant::now();
    loop {
        let v = ok(g, "ai_poll", json!({ "ticket": ticket }));
        if v["state"] != "wait" || t.elapsed() > Duration::from_secs(5) {
            return v;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn act(kind: &str, what: &str, value: &str, about: &str) -> Value {
    json!({ "act": kind, "topic": "Nothing", "about": about, "claim": "none", "value": value, "deal": "none",
        "what": what, "when": "", "words": "", "gives": [], "terms": [] })
}

pub(super) fn ear(acts: Vec<Value>, hits: Vec<Value>) -> Value {
    body(&json!({ "acts": acts, "hits": hits, "dodged": false, "not_talk": false }).to_string(), 1200, 120)
}

pub(super) fn voice(line: &str) -> Value {
    body(&json!({ "line": line, "colour": "" }).to_string(), 900, 60)
}

/// Says one line on the fake: the ear's reading, then his words.
pub(super) fn say(g: &mut Game, f: &Fake, sid: u32, text: &str, reading: Value) -> Value {
    f.push(EAR, Ok(reading));
    f.push(VOICE, Ok(voice("Okay, Coach.")));
    let t = ok(g, "people_say", json!({ "id": sid, "text": text }))["ticket"].as_u64().unwrap();
    finish(g, t)
}

pub(super) fn scene_of(g: &Game, sid: u32) -> Scene {
    g.world.as_ref().unwrap().folk.scenes.iter().find(|s| s.id == sid).unwrap().clone()
}

fn case_total(g: &Game, i: usize, j: usize) -> f32 {
    case::of(&g.world.as_ref().unwrap().people[i], j).map_or(0.0, |c| c.total())
}

#[test]
fn a_point_lands_on_the_case_no_bigger_than_the_chip_and_never_raises_trust() {
    let (mut g, f, sid, i, id, mine) = recruit_talk("point", Kind::HomeVisit, Decider::Parent);
    assert!(super::plays(&g, &scene_of(&g, sid)), "a home visit plays as v3");
    // The first of his wants that a point of yours speaks to: its tag on
    // the card (his wants come first, c1, c2...), and the chip's own size.
    let (tag, chip, trust) = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let wants = Parts::today().wanting.wants(w, Them::Player(id));
        let k = (0..wants.len())
            .find(|&k| {
                recruit::group_of(wants[k].kind).and_then(|gr| pitch::typed_point(w, &s, None, Some(gr))).is_some()
            })
            .expect("a want your case speaks to");
        let p = pitch::typed_point(w, &s, None, recruit::group_of(wants[k].kind)).unwrap();
        let trust = afm_engine::world::folk::persona::makeup::trust(w, Them::Player(id));
        (format!("c{}", k + 1), p.lean, trust)
    };
    let before = case_total(&g, i, mine);
    let hit = json!({ "on": "", "item": tag, "how": "reassured" });
    let v =
        say(&mut g, &f, sid, "You'd be home in two hours, and your mom can make every game.", ear(vec![], vec![hit]));
    assert_eq!(v["state"], "done", "{v}");
    let moved = case_total(&g, i, mine) - before;
    assert!(moved <= chip.max(0.0) + 1e-6, "no bigger than the chip: {moved} > {chip}");
    let w = g.world.as_ref().unwrap();
    let after = afm_engine::world::folk::persona::makeup::trust(w, Them::Player(id));
    assert!(after <= trust + 1e-6, "no chip raises a recruit's trust, so no line does");
    // His own trust in his high school coach is untouched.
    let s = scene_of(&g, sid);
    assert!(!s.done, "a home visit has more to say");
    assert!(s.lines.iter().any(|l| l.typed.is_some()), "your words are on the talk");
    // The same point again in the same talk adds nothing.
    let before = case_total(&g, i, mine);
    let hit = json!({ "on": "", "item": tag, "how": "reassured" });
    say(&mut g, &f, sid, "Home is close. That matters.", ear(vec![], vec![hit]));
    let again = case_total(&g, i, mine) - before;
    assert!(again <= moved + 1e-6, "a second point never beats the first");
}

#[test]
fn a_question_draws_no_reaction_to_a_pitch() {
    // The talks audit, 2026-11-16: "That's exactly what I'm looking for"
    // was on his card for "How was your game Friday?", and "Polite enough,
    // Coach" came back to "How's his year going?".
    let reaction = |card: &str| card.contains("The coach made his case on");
    let mut cards = Vec::new();
    for (name, asked) in [("pitch-made", false), ("pitch-asked", true)] {
        let (mut g, f, sid, _, id, _) = recruit_talk(name, Kind::HomeVisit, Decider::Parent);
        let tag = {
            let w = g.world.as_ref().unwrap();
            let s = scene_of(&g, sid);
            let wants = Parts::today().wanting.wants(w, Them::Player(id));
            let k = (0..wants.len())
                .find(|&k| {
                    recruit::group_of(wants[k].kind).and_then(|gr| pitch::typed_point(w, &s, None, Some(gr))).is_some()
                })
                .expect("a want your case speaks to");
            format!("c{}", k + 1)
        };
        let hit = json!({ "on": "", "item": tag, "how": "reassured" });
        let mut q = act("question", "", "", "");
        q["topic"] = json!("Football");
        let (text, acts) =
            if asked { ("How's his year going?", vec![q]) } else { ("You'd be home in two hours.", vec![]) };
        let v = say(&mut g, &f, sid, text, ear(acts, vec![hit]));
        assert_eq!(v["state"], "done", "{v}");
        cards.push(f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default());
    }
    assert!(reaction(&cards[0]), "a point draws a reaction: {}", cards[0]);
    assert!(!reaction(&cards[1]), "a question draws none: {}", cards[1]);
}

#[test]
fn his_parents_answer_under_their_own_name_with_no_label_in_the_words() {
    let (mut g, f, sid, _, id, _) = recruit_talk("speaker", Kind::HomeVisit, Decider::Parent);
    let parent = {
        let w = g.world.as_ref().unwrap();
        afm_engine::world::folk::persona::talk::channels::name(w, Them::Kin(id, 0))
    };
    // His parents do the talking: asked what matters most, they answer,
    // and the line is theirs on the screen. The voice put the name in
    // front (the talks audit, 2026-11-16): it goes.
    let mut q = act("question", "", "", "");
    q["topic"] = json!("Wants");
    f.push(EAR, Ok(ear(vec![q], vec![])));
    f.push(VOICE, Ok(voice(&format!("{parent}: Getting him to the next level matters most to us, Coach."))));
    let t =
        ok(&mut g, "people_say", json!({ "id": sid, "text": "What matters most to you in this decision?" }))["ticket"]
            .as_u64()
            .unwrap();
    let v = finish(&mut g, t);
    assert_eq!(v["state"], "done", "{v}");
    let s = scene_of(&g, sid);
    let his = s.lines.iter().rev().find(|l| l.by > 1).unwrap();
    assert_eq!((his.by, his.name.as_str()), (3, parent.as_str()), "{:?}", s.lines);
    assert_eq!(his.text, "Getting him to the next level matters most to us, Coach.");
    let card = f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default();
    assert!(card.contains(&format!("You are: {parent}.")), "{card}");
}

#[test]
fn a_promise_to_a_recruit_counts_as_you_say_it() {
    let (mut g, f, sid, i, _, mine) = recruit_talk("promise", Kind::RecruitCall, Decider::Himself);
    let v = say(
        &mut g,
        &f,
        sid,
        "You'll get your shot on the field as a freshman.",
        ear(vec![act("promise", "early_chance", "", "")], vec![]),
    );
    assert_eq!(v["state"], "done", "{v}");
    assert!(v.get("confirm").is_none(), "a promise needs no confirm: {v}");
    assert_eq!(pledge::on_case(g.world.as_ref().unwrap(), i, mine), Some(pledge::Kind::Early));
    // "Heard as" shows it (talk arguments, fixed along the way 2).
    assert!(v["heard"].as_str().unwrap_or_default().contains("a promise"), "{v}");
    // How it lands is weighed in his own terms, never a stock line to
    // quote: "I've heard promises before" came back to every promise
    // (talk arguments item 5).
    let card = f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default();
    assert!(
        card.contains("The coach promised you")
            && (card.contains("You believe him") || card.contains("You don't fully believe it yet")),
        "{card}"
    );
    assert!(!card.contains("He says: \"I've heard promises before.") && !card.contains("They believe"), "{card}");
}

#[test]
fn asking_him_to_commit_runs_the_desks_own_rule() {
    let (mut g, f, sid, i, id, mine) = recruit_talk("commit", Kind::RecruitCall, Decider::Himself);
    let ready = {
        let w = g.world.as_ref().unwrap();
        recruit::ready(w, &recruit::with(w, &scene_of(&g, sid)).unwrap())
    };
    say(&mut g, &f, sid, "Commit to us today.", ear(vec![act("request", "commit", "", "")], vec![]));
    let w = g.world.as_ref().unwrap();
    let committed = w.people[i].cal.commit.is_some_and(|c| c.0 == mine);
    assert_eq!(committed, ready, "he commits exactly when the desk says he would");
    let _ = id;
}

#[test]
fn a_family_that_takes_time_waits_on_your_confirm_and_answers_on_its_day() {
    let (mut g, f, sid, _, id, _) = recruit_talk("owed", Kind::HomeVisit, Decider::Parent);
    let mut offer = act("offer", "", "", "");
    offer["deal"] = json!("Nil");
    offer["words"] = json!("forty thousand a year in NIL");
    offer["gives"] = json!([{ "give": "money", "number": 40000, "who": "" }]);
    let v = say(&mut g, &f, sid, "We can do forty thousand a year in NIL.", ear(vec![offer], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    let owed = |g: &Game| {
        g.world.as_ref().unwrap().folk.live.persona.owed.iter().filter(|o| o.with == Them::Player(id)).count()
    };
    let Some(list) = v.get("confirm").and_then(Value::as_array) else {
        // He answered at once (a yes, a counter or a no): nothing is owed.
        assert_eq!(owed(&g), 0, "{v}");
        return;
    };
    assert_eq!(owed(&g), 0, "nothing is owed before you confirm");
    let c = &list[0];
    ok(&mut g, c["cmd"].as_str().unwrap(), c["args"].clone());
    let by = {
        let w = g.world.as_ref().unwrap();
        w.folk.live.persona.owed.iter().find(|o| o.with == Them::Player(id)).map(|o| o.by)
    };
    if let Some(by) = by {
        let w = g.world.as_mut().unwrap();
        w.today = by;
        recruit::day(w, by);
        assert_eq!(owed(&g), 0, "their answer came on its day");
    }
}

#[test]
fn with_v3_off_a_recruits_talk_plays_as_lane_ten() {
    let (mut g, _, sid, ..) = recruit_talk("off", Kind::RecruitCall, Decider::Himself);
    g.ai.persona_talks = false;
    assert!(!super::plays(&g, &scene_of(&g, sid)));
}

/// A high school seat, and a college staff's call about your player with
/// a worry about his grades (a player whose grade point average is below
/// `below`).
pub(super) fn college_call(name: &str, below: f64) -> (Game, Arc<Fake>, u32, u32) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    w.add_class_aged(17);
    let i = (0..w.people.len())
        .find(|&i| {
            w.people[i].stage == Stage::HighSchool && afm_engine::world::scouting::file::gpa(&w.people[i]) < below
        })
        .expect("a player with grades to worry about");
    let h = w.people[i].hs;
    w.start_career(&you(), Job::HighSchool(h), 7);
    let id = w.people[i].player.id;
    let j = w
        .programs
        .iter()
        .position(|p| p.division == Division::FBS && !afm_engine::world::ncaa::service_academy(p))
        .unwrap(); // an academy offers only to boys who apply
    let mut s = Scene::new(Kind::CollegeCall, w.today, "A college calls".to_string());
    s.a = id as u64;
    s.b = j as u64;
    s.c = 1;
    s.who = vec![Who::Player(id)];
    let sid = scene::add(&mut w, s);
    let mut g = Game::new(home(name));
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    g.call("people_scene", &json!({ "id": sid })).unwrap();
    (g, f, sid, id)
}

fn claim(value: &str) -> Value {
    let mut a = act("claim", "", value, "p2");
    a["claim"] = json!("stat");
    a
}

#[test]
fn covering_for_his_grades_in_words_is_the_covering_word() {
    let (mut g, f, sid, id) = college_call("cover", 2.5);
    if !scene::takes_typed(&scene_of(&g, sid)) {
        return;
    }
    let v = say(
        &mut g,
        &f,
        sid,
        "He's a 3.6 student, grades are no problem.",
        ear(vec![claim("3.6 GPA"), act("end", "", "", "")], vec![]),
    );
    // The goodbye asks first; End closes the call and settles the word.
    ok(&mut g, "talk_wrap", json!({ "id": sid }));
    assert_eq!(v["state"], "done", "{v}");
    let w = g.world.as_ref().unwrap();
    let c = w.folk.dialogue.calls.iter().rev().find(|c| c.id == id).expect("the call's word");
    assert_eq!((c.word, c.concern), (2, 1), "you covered for his grades");
    assert!(scene_of(&g, sid).done);
}

#[test]
fn being_straight_about_his_grades_in_words_is_the_straight_word() {
    let (mut g, f, sid, id) = college_call("straight", 2.5);
    if !scene::takes_typed(&scene_of(&g, sid)) {
        return;
    }
    say(
        &mut g,
        &f,
        sid,
        "His grades need work, I won't lie.",
        ear(vec![claim("grades need work"), act("end", "", "", "")], vec![]),
    );
    // The goodbye asks first; End closes the call and settles the word.
    ok(&mut g, "talk_wrap", json!({ "id": sid }));
    let w = g.world.as_ref().unwrap();
    let c = w.folk.dialogue.calls.iter().rev().find(|c| c.id == id).expect("the call's word");
    assert_eq!((c.word, c.concern), (1, 1), "you were straight");
}

/// A call is weighed as said, not boiled down to one of the chip's three
/// words (Cain 2026-11-15): a line that covers for his grades and then
/// owns that they need work keeps both, and a bigger lie weighs more.
#[test]
fn a_college_call_keeps_everything_you_said_weighed() {
    use afm_engine::world::folk::claims::Stated;
    use afm_engine::world::folk::persona::ear::{Act, Reading};
    use afm_engine::world::folk::persona::talk::hs_call;
    let (mut g, f, sid, id) = college_call("mixed", 2.4);
    if !scene::takes_typed(&scene_of(&g, sid)) {
        return;
    }
    {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let claim = |v: &str| Reading {
            acts: vec![Act::Claim(Stated { want: None, kind: "stat".into(), about: Some(id), value: v.into() })],
            ..Reading::default()
        };
        // His real average, then a stretch of 0.4 over it and one of 1.5.
        let gpa = afm_engine::world::scouting::file::gpa(&w.people[afm_engine::world::folk::person(w, id).unwrap()]);
        let small = hs_call::weigh(w, &s, &claim(&format!("{:.1} GPA", gpa + 0.4))).cover;
        let big = hs_call::weigh(w, &s, &claim(&format!("{:.1} GPA", (gpa + 1.5).min(4.0)))).cover;
        assert!(big > small && small > 0.0, "a bigger lie weighs more: {small} {big}");
    }
    say(
        &mut g,
        &f,
        sid,
        "He's a 3.6 student. Well, honestly his grades need work.",
        ear(vec![claim("3.6 GPA"), claim("grades need work"), act("end", "", "", "")], vec![]),
    );
    // The goodbye asks first; End closes the call and settles the word.
    ok(&mut g, "talk_wrap", json!({ "id": sid }));
    let w = g.world.as_ref().unwrap();
    let c = w.folk.dialogue.calls.iter().rev().find(|c| c.id == id).expect("the call's word");
    let said = c.said.expect("weighed as said");
    assert!(said.cover > 0.0 && said.straight > 0.0, "both kept: {said:?}");
    assert_eq!(c.concern, 1);
    let s = scene_of(&g, sid);
    assert!(s.outcome.iter().any(|x| x.contains("two different things")), "{:?}", s.outcome);
}

/// Moves the day on until an official visit could be set for him: his
/// first open date.
fn open_visit_day(g: &mut Game, sid: u32) -> Option<afm_engine::calendar::Date> {
    let s = scene_of(g, sid);
    let w = g.world.as_mut().unwrap();
    for _ in 0..400 {
        let x = recruit::with(w, &s)?;
        if let Some(d) = recruit::visit_day(w, &x) {
            return Some(d);
        }
        w.today = w.today.add(1);
    }
    None
}

/// Cain 2026-11-18: the recruit said "your official visit on January
/// 2nd, I'll be there", then the confirm said he was firm elsewhere. His
/// answer is decided as he hears the invite, the voice is told it, and only
/// a yes asks for your confirm, which sets the visit he said yes to. A no
/// from a recruit firm with another school carries your staff's read: a
/// way in when a point could close the gap, "locked in" when none could.
#[test]
fn his_answer_to_a_visit_is_the_one_he_says() {
    let (mut yes, mut locked, mut way) = (false, false, false);
    for (k, name) in ["visit-free", "visit-far", "visit-near"].iter().enumerate() {
        let (mut g, f, sid, i, id, mine) = recruit_talk(name, Kind::HomeVisit, Decider::Himself);
        let Some(d) = open_visit_day(&mut g, sid) else { continue };
        if k > 0 {
            // Committed: to the school he likes best (far past your reach),
            // or to the one that holds him by the least past half his hold
            // (a point could close it). His hold reads the school he
            // committed to, so each school is tried with his commitment.
            let w = g.world.as_mut().unwrap();
            let today = w.today;
            let others: Vec<usize> = (0..w.programs.len()).filter(|&x| x != mine).collect();
            let pick = if k == 1 {
                others.iter().copied().max_by(|&a, &b| fc::appeal_of(w, i, a).same_cmp(&fc::appeal_of(w, i, b)))
            } else {
                let mut near: Option<(usize, f64)> = None;
                for &x in &others {
                    w.people[i].cal.commit = Some((x, today, false));
                    let gap = fc::firm_gap(w, i, mine, x);
                    if gap > 0.0 && near.is_none_or(|n| gap < n.1) {
                        near = Some((x, gap));
                    }
                }
                near.map(|n| n.0)
            };
            w.people[i].cal.commit = Some((pick.unwrap(), today, false));
        }
        let (reply, firm) = {
            let w = g.world.as_ref().unwrap();
            let firm = fc::firm_with(w, i, mine, fc::VisitKind::Official, d);
            (fc::visit_reply(w, id, fc::VisitKind::Official, d), firm)
        };
        let v = say(
            &mut g,
            &f,
            sid,
            "Come see us on an official visit.",
            ear(vec![act("invite", "visit", "", "")], vec![]),
        );
        assert_eq!(v["state"], "done", "{v}");
        let card = f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default();
        let lines: Vec<String> = scene_of(&g, sid).lines.iter().map(|l| l.text.clone()).collect();
        match reply {
            Ok(_) => {
                yes = true;
                assert!(card.contains("His answer: yes"), "the voice hears his yes: {card}");
                let list = v.get("confirm").and_then(Value::as_array).expect("a yes waits on your confirm");
                let c = &list[0];
                ok(&mut g, c["cmd"].as_str().unwrap(), c["args"].clone());
                let w = g.world.as_ref().unwrap();
                assert!(
                    w.front_office
                        .college
                        .visits
                        .iter()
                        .any(|p| p.id == id && p.date == d && p.state == fc::VisitState::Set),
                    "the visit he said yes to is set"
                );
            }
            Err(no) => {
                assert!(card.contains(&format!("His answer: no. {no}")), "the voice hears his no: {card}");
                assert!(v.get("confirm").is_none(), "a no asks nothing of you: {v}");
                if firm.is_some() {
                    let read = lines.iter().find(|l| l.starts_with("Your staff:")).expect("the staff's read shows");
                    locked |= k == 1 && read.contains("locked in");
                    way |= k == 2 && read.contains("might unsettle him");
                }
                if k == 2 {
                    // The try is real: points on his wants close the gap.
                    let gap = |g: &Game| {
                        let w = g.world.as_ref().unwrap();
                        let c = w.people[i].cal.commit.unwrap().0;
                        fc::firm_gap(w, i, mine, c)
                    };
                    let before = gap(&g);
                    let wants = {
                        let w = g.world.as_ref().unwrap();
                        Parts::today().wanting.wants(w, Them::Player(id))
                    };
                    for n in 0..wants.len().min(2) {
                        let hit = json!({ "on": "", "item": format!("c{}", n + 1), "how": "reassured" });
                        say(&mut g, &f, sid, "Here's what we can do for you.", ear(vec![], vec![hit]));
                    }
                    let after = gap(&g);
                    assert!(after < before, "your points narrow the gap: {before} -> {after}");
                }
            }
        }
    }
    assert!(yes, "a free recruit with an open date takes the visit");
    assert!(locked, "a recruit far past your reach reads as locked in");
    assert!(way, "a recruit just past your reach gets a way in");
}

/// The real-model replay of 2026-12-11: a call with a hello, a question and
/// a visit invite hung up on his answer to the invite ("put me down for
/// it"), with no goodbye, and your next line found the call over. A call
/// runs about half a sit-down; the case still takes its three points a
/// call and asking him is free; and when the call's time is up his last
/// line answers and says goodbye.
#[test]
fn a_recruit_call_runs_past_three_lines_and_ends_with_his_goodbye() {
    use afm_engine::world::folk::persona::room::Channel;
    use afm_engine::world::folk::persona::talk::channels;
    let (mut g, f, sid, ..) = recruit_talk("call-length", Kind::RecruitCall, Decider::Himself);
    assert_eq!(super::room_of(g.world.as_ref().unwrap(), &scene_of(&g, sid)).channel, Channel::Phone);
    let lines = usize::from(channels::allows(Channel::Phone).lines);
    assert!(lines > 3 + case::CALL_EXCHANGES, "a call holds a hello, a question, an invite and its points: {lines}");
    let left = |g: &Game| usize::from(pitch::exchanges_left(g.world.as_ref().unwrap(), &scene_of(g, sid)));
    let ends = "This line ends the talk";
    let mut said = 0;
    // The replay's three lines: none ends the call, whatever he answers to
    // the invite, and none of them is a point on his case.
    for (text, acts) in [
        ("Hey, it's Coach. How was your game Friday?", vec![act("greet", "", "", "")]),
        ("We loved your film. What are you looking for in a school?", vec![]),
        ("We'd love to get you on campus for a visit.", vec![act("invite", "visit", "", "")]),
    ] {
        let v = say(&mut g, &f, sid, text, ear(acts, vec![]));
        said += 1;
        assert_eq!(v["state"], "done", "{v}");
        assert!(!scene_of(&g, sid).done, "line {said} doesn't end the call: {v}");
        assert!(!voice_card(&f).contains(ends), "line {said} isn't his last");
    }
    assert_eq!(left(&g), case::CALL_EXCHANGES, "a hello, a question and an invite make no point");
    // The call's three points: what you can tell him, then his wants.
    let points: Vec<String> = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let (c, _) = super::super::cards::ear(w, &s, &super::room_of(w, &s), &super::parts_of(s.kind), "");
        let of = |starts: &str| -> Vec<String> {
            c.items.iter().filter(|i| i.text.starts_with(starts)).map(|i| i.tag.clone()).collect()
        };
        [of("what you can tell him"), of("what he wants")].concat()
    };
    for p in &points {
        if left(&g) == 0 {
            break;
        }
        let hit = json!({ "on": "", "item": p, "how": "reassured" });
        let v = say(&mut g, &f, sid, "Here's what we can do for you.", ear(vec![], vec![hit]));
        said += 1;
        assert!(!scene_of(&g, sid).done, "line {said} doesn't end the call: {v}");
    }
    assert_eq!(left(&g), 0, "the call's points are made: {points:?}");
    // Asking him is free: the call goes on to its time.
    while said + 1 < lines {
        let v = say(&mut g, &f, sid, "What did your coach say about the game?", ear(vec![], vec![]));
        said += 1;
        assert!(!scene_of(&g, sid).done, "line {said} of {lines} doesn't end the call: {v}");
        assert!(!voice_card(&f).contains(ends), "line {said} isn't his last");
    }
    // The last line: his answer, then his goodbye.
    let v = say(&mut g, &f, sid, "Who else is recruiting you hardest right now?", ear(vec![], vec![]));
    assert_eq!(v["reply"]["done"], true, "the call ends on line {lines}: {v}");
    assert!(scene_of(&g, sid).done);
    let card = voice_card(&f);
    assert!(card.contains(ends) && card.contains("say goodbye"), "his last line says goodbye: {card}");
}

// ---------------------------------------------------------------------------
// The recruit call of 2026-11-22: a senior who said he was a junior, an
// opening under "Him", a file that disagreed with what he said, and a
// pitch that "didn't move him" with no reason given.

#[test]
fn a_senior_in_the_fall_is_a_senior() {
    use afm_engine::world::folk::facts;
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    w.add_class_aged(17);
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).expect("a high school player");
    // November: the class that graduates next spring are the seniors.
    w.today = w.dates.hs_school_start.add(90);
    w.people[i].class_of = w.year + 1;
    assert_eq!(facts::class_words(&w, i), "senior");
    assert!(facts::leaving(&w, i), "a senior leaves after this season");
    w.people[i].class_of = w.year + 2;
    assert_eq!(facts::class_words(&w, i), "junior");
    assert!(!facts::leaving(&w, i));
    // The spring before: the class graduating this spring are the seniors.
    w.today = w.dates.hs_school_start.add(-90);
    w.people[i].class_of = w.year;
    assert_eq!(facts::class_words(&w, i), "senior");
    // July, after every state's last day of school: next spring's class are
    // the seniors already (Cain 2026-12-21, a July start).
    w.today = afm_engine::calendar::Date::ymd(w.year, 7, 8);
    w.people[i].class_of = w.year + 1;
    assert_eq!(facts::class_words(&w, i), "senior");
    w.people[i].class_of = w.year + 2;
    assert_eq!(facts::class_words(&w, i), "junior");
}

#[test]
fn his_opening_lines_are_under_his_own_name() {
    let (g, _, sid, i, _, _) = recruit_talk("open-name", Kind::RecruitCall, Decider::Himself);
    let w = g.world.as_ref().unwrap();
    let name = w.people[i].name.clone();
    let s = scene_of(&g, sid);
    let his: Vec<_> = s.lines.iter().filter(|l| l.by > 1).collect();
    assert!(!his.is_empty(), "he opens the call");
    assert!(his.iter().all(|l| l.name == name), "every opening line is his, by name: {:?}", s.lines);
}

#[test]
fn what_he_tells_you_he_wants_goes_on_his_file() {
    use afm_engine::world::folk::persona::ear::Turn;
    use afm_engine::world::folk::pulls::{Ev, Pull, Where};
    let (mut g, _, sid, _, id, _) = recruit_talk("told", Kind::RecruitCall, Decider::Himself);
    let w = g.world.as_mut().unwrap();
    let wants = Parts::today().wanting.wants(w, Them::Player(id));
    let mut said: Vec<_> = Vec::new();
    for (k, _) in afm_engine::world::folk::persona::wanting::raw(w, Them::Player(id)).into_iter().take(3) {
        if let Some(gr) = recruit::group_of(k)
            && !said.contains(&gr)
        {
            said.push(gr);
        }
    }
    assert!(said.len() >= 2, "he names two groups");
    // He'd asked about his second group once before (the call's opening).
    w.folk.pulls.forget(id);
    let today = w.today;
    w.folk.pulls.note(
        today,
        Pull {
            who: id,
            group: said[1] as u8,
            ev: Ev::BroughtUp,
            from: Where::Call,
            on: today,
            by: None,
            decider: false,
        },
    );
    let t = Turn { wants_told: vec![Them::Player(id)], ..Turn::default() };
    recruit::apply(w, sid, &t, &[], &wants);
    let order = w.folk.pulls.order(id, None);
    assert_eq!(order[0].group, said[0], "what he said comes first comes first: {order:?}");
    assert_eq!(order[1].group, said[1], "{order:?}");
}

#[test]
fn a_point_his_case_already_holds_says_so() {
    let (mut g, f, sid, i, id, mine) = recruit_talk("covered", Kind::HomeVisit, Decider::Parent);
    let (tag, group) = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let wants = Parts::today().wanting.wants(w, Them::Player(id));
        let k = (0..wants.len())
            .find(|&k| {
                recruit::group_of(wants[k].kind).and_then(|gr| pitch::typed_point(w, &s, None, Some(gr))).is_some()
            })
            .expect("a want your case speaks to");
        (format!("c{}", k + 1), recruit::group_of(wants[k].kind).unwrap())
    };
    // Your case already holds the most a point can make in that group.
    {
        let w = g.world.as_mut().unwrap();
        let today = w.today;
        let cases = &mut w.people[i].cal.cases;
        if !cases.iter().any(|c| c.prog as usize == mine) {
            cases.push(case::Case::new(mine));
        }
        let c = cases.iter_mut().find(|c| c.prog as usize == mine).unwrap();
        c.add(group, case::POINT_RANGE.1, 1.0, today);
    }
    let before = case_total(&g, i, mine);
    let hit = json!({ "on": "", "item": tag, "how": "reassured" });
    let v = say(&mut g, &f, sid, "You'd play right away here.", ear(vec![], vec![hit]));
    assert_eq!(v["state"], "done", "{v}");
    assert!((case_total(&g, i, mine) - before).abs() < 1e-6, "nothing moves");
    let heard = v["heard"].as_str().unwrap_or_default();
    assert!(heard.contains("your case already gave"), "{heard}");
    let card = f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default();
    assert!(
        card.contains("nothing new: his school has made that point to you already"),
        "the voice is told why: {card}"
    );
}

/// The ear card's tag for the first item whose words start so.
fn item_tag(g: &Game, sid: u32, starts: &str) -> String {
    let w = g.world.as_ref().unwrap();
    let s = scene_of(g, sid);
    let (c, _) = super::super::cards::ear(w, &s, &super::room_of(w, &s), &super::parts_of(s.kind), "");
    c.items
        .iter()
        .find(|i| i.text.starts_with(starts))
        .map(|i| i.tag.clone())
        .unwrap_or_else(|| panic!("no item {starts}: {:?}", c.items.iter().map(|i| &i.text).collect::<Vec<_>>()))
}

#[test]
fn a_kid_with_no_offers_takes_a_bigger_schools_call_eagerly() {
    // Cain 2026-11-22: a quarterback with no offers answered an SEC
    // school's call with "Nobody's got me yet, just so you know". Off his
    // list only means you haven't offered: with nobody else after him, the
    // call is the biggest thing in his recruitment.
    let (g, sid) = unoffered_qb("eager-open");
    let w = g.world.as_ref().unwrap();
    let s = scene_of(&g, sid);
    let i = afm_engine::world::folk::person(w, s.a as u32).unwrap();
    assert_eq!(pitch::reach(w, i, s.b as usize, false), pitch::Reach::Step);
    let me = afm_engine::world::folk::scene::your_name(w);
    let last = me.split_whitespace().last().unwrap().to_string();
    let first = w.people[i].name.split_whitespace().next().unwrap().to_string();
    let fill =
        |t: &str| t.replace("{you}", &last).replace("{name}", &first).replace("{team}", w.program_name(s.b as usize));
    let eager: Vec<String> = afm_engine::world::folk::voice::bank()
        .versions("recruit.open.call.eager")
        .iter()
        .map(|v| afm_engine::world::folk::voice::tidy(&fill(v.0)))
        .collect();
    let his: Vec<&str> = s.lines.iter().filter(|l| l.by == 2).map(|l| l.text.as_str()).collect();
    assert!(eager.iter().any(|e| e == his[0]), "his first words are eager: {his:?}");
    // His own voice knows it too: no offers, and yours isn't out.
    let mine = afm_engine::world::folk::persona::talk::standing::words(w, Them::Player(s.a as u32)).join(". ");
    assert!(mine.contains("You have no college offers yet"), "{mine}");
}

#[test]
fn an_honest_read_with_a_plan_to_fix_it_doesnt_miss_with_an_eager_kid() {
    // Cain 2026-11-22: "Your athleticism is great but your accuracy is
    // lacking. How confident are you that we'll be able to fix that
    // together?" to a quarterback nobody had offered read "stung on his
    // pride; it didn't land". The hard truth is fair to a kid his standing
    // backs it for (leverage lane LV3): it costs nothing; the dodge costs a
    // kid a step below you half; the plan is a pitch on his getting better.
    let (mut g, sid) = unoffered_qb("eager-truth");
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    // Cain's call opened with the kid's question asked (before a call you
    // lead held his business, `scene::hold_own`): asked here, as it was.
    if let Some(s) = g.world.as_mut().unwrap().folk.scenes.iter_mut().find(|s| s.id == sid) {
        s.release_held();
    }
    let pride = item_tag(&g, sid, "his pride");
    let better = item_tag(&g, sid, "what he wants: getting better");
    let mut q = act("question", "", "", "");
    q["topic"] = json!("Football");
    // It also leaves his opening question unanswered, as Cain's did.
    let hits = vec![
        json!({ "on": "", "item": pride, "how": "stung" }),
        json!({ "on": "", "item": better, "how": "reassured" }),
    ];
    let reading = body(&json!({ "acts": [q], "hits": hits, "dodged": true, "not_talk": false }).to_string(), 1200, 120);
    let v = say(
        &mut g,
        &f,
        sid,
        "Your athleticism is great but your accuracy is lacking. How confident are you that we'll be able to fix that together?",
        reading,
    );
    let heard = v["heard"].as_str().unwrap_or_default();
    assert!(heard.contains("a fair challenge on his pride") && heard.contains("you didn't answer his question"), "{v}");
    // The dodge at half: it costs a little, never past the bar (with nothing
    // of yours on his getting better in this tiny world, the plan makes no
    // point to land).
    assert!(heard.ends_with("it cost you a little"), "{v}");
}

#[test]
fn a_doubt_on_his_pride_is_a_question_not_a_line_that_moved_nothing() {
    // Cain 2026-11-22: "You don't see your accuracy as a problem?" read "a
    // question; it didn't move him". A doubt on his pride is sized as
    // nothing for a recruit: it is a question, with no landing words.
    let (mut g, f, sid, ..) = recruit_talk("doubt-pride", Kind::RecruitCall, Decider::Himself);
    let pride = item_tag(&g, sid, "his pride");
    let mut q = act("question", "", "", "");
    q["topic"] = json!("Football");
    let reading = ear(vec![q], vec![json!({ "on": "", "item": pride, "how": "doubted" })]);
    let v = say(&mut g, &f, sid, "You don't see your accuracy as a problem?", reading);
    assert_eq!(v["heard"], "a question", "{v}");
}

// Talk arguments, lane WA1 (`docs/design/talk-arguments.md`): Andreas
// Jones's call, weighed.

/// A claim on the ear's form, said for one of his wants (item 1).
fn argued(kind: &str, value: &str, want: &str) -> Value {
    let mut a = act("claim", "", value, "");
    a["claim"] = json!(kind);
    a["speaks_to"] = json!(want);
    a
}

fn voice_card(f: &Fake) -> String {
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

/// The card's tag for his want your case speaks to best (the strongest
/// point your school can make there against his other schools).
fn best_want(g: &Game, sid: u32) -> String {
    let w = g.world.as_ref().unwrap();
    let s = scene_of(g, sid);
    let wants = Parts::today().wanting.wants(w, Them::Player(s.a as u32));
    let lean = |k: usize| {
        recruit::group_of(wants[k].kind)
            .and_then(|gr| pitch::typed_point(w, &s, None, Some(gr)))
            .map_or(f32::MIN, |p| p.lean)
    };
    let k = (0..wants.len()).max_by(|a, b| lean(*a).same_cmp(&lean(*b))).expect("his wants");
    assert!(lean(k) > 0.0, "a want your case speaks to: {wants:?}");
    format!("c{}", k + 1)
}

fn trust_now(g: &Game, sid: u32) -> f32 {
    let w = g.world.as_ref().unwrap();
    afm_engine::world::folk::persona::talk::trust_of(w, Them::Player(scene_of(g, sid).a as u32))
}

/// Item 2, Cain's line 2: "I'm the only FBS school" is true and he knows
/// it, so it counts on the want it speaks to; said while he holds two more
/// FBS offers, it is a lie he catches on the spot and counts nothing.
#[test]
fn a_true_argument_he_knows_counts_and_one_he_knows_is_false_counts_nothing() {
    for fbs in [false, true] {
        let (mut g, f, sid, i, mine) = andreas(if fbs { "argue-lie" } else { "argue-true" }, fbs);
        let want = best_want(&g, sid);
        let before = case_total(&g, i, mine);
        let reading = ear(vec![argued("offers", "the only FBS school that offered him", &want)], vec![]);
        let v = say(&mut g, &f, sid, "I'm the only FBS school that's offered you.", reading);
        assert_eq!(v["state"], "done", "{v}");
        let heard = v["heard"].as_str().unwrap_or_default().to_string();
        let moved = case_total(&g, i, mine) - before;
        let card = voice_card(&f);
        assert!(card.contains("The coach argued \"the only FBS school that offered him\""), "{card}");
        if fbs {
            assert!(heard.contains("a claim he knows is false"), "{heard}");
            assert!(moved <= 1e-6, "a lie he caught counts nothing: {moved}");
            assert!(card.contains("That isn't so, and you know it"), "{card}");
        } else {
            assert!(heard.contains("a true argument he knows"), "{heard}");
            assert!(moved > 0.0, "a true argument counts: {moved}");
            assert!(card.contains("True, and you know it"), "{card}");
        }
    }
}

/// The real-model replays (2026-12-11): the ear read Cain's "I'm the only
/// FBS school that's promising him a spot" as a claim on who is interested
/// in him, said for no want of his. Who is after a recruit is his offers
/// and the schools in touch, which he knows, so the game checks it on that
/// record whichever word the ear put on it, and "Heard as" says he caught
/// the lie though it argued for nothing.
#[test]
fn a_lie_about_who_is_after_him_is_caught_however_the_ear_labels_it() {
    for fbs in [false, true] {
        let (mut g, f, sid, ..) = andreas(if fbs { "after-lie" } else { "after-true" }, fbs);
        let reading = ear(vec![argued("interest", "the only FBS school promising him a spot", "")], vec![]);
        let line = "You're unranked, and we're the one FBS program holding a spot for you.";
        let v = say(&mut g, &f, sid, line, reading);
        assert_eq!(v["state"], "done", "{v}");
        let heard = v["heard"].as_str().unwrap_or_default().to_string();
        let card = voice_card(&f);
        if fbs {
            assert!(heard.contains("a claim he knows is false"), "{heard}");
            assert!(card.contains("He knows that isn't true"), "{card}");
        } else {
            assert!(heard.contains("a claim") && !heard.contains("false"), "{heard}");
            assert!(!card.contains("He knows that isn't true"), "{card}");
        }
    }
}

/// Who is after him, on the record he knows: an offer's words read his
/// offers, any other way of saying a school wants him reads every school
/// that offered him or has been in touch.
#[test]
fn interest_in_a_recruit_reads_his_offers_and_the_schools_in_touch() {
    use afm_engine::world::folk::claims::{Stated, Truth, check};
    let (mut g, _, sid, i, mine) = andreas("after-touch", false);
    let s = scene_of(&g, sid);
    let said = |v: &str| Stated { kind: "interest".into(), about: None, value: v.into(), want: None };
    let w = g.world.as_ref().unwrap();
    assert_eq!(check::recruit::check(w, &s, &said("the only FBS school promising him a spot")), Truth::True);
    assert_eq!(check::recruit::check(w, &s, &said("no other FBS school is interested in him")), Truth::True);
    assert_eq!(check::recruit::check(w, &s, &said("his other schools are all FCS")), Truth::True);
    // Your own level, said without its name (his other offers are FCS).
    assert_eq!(check::recruit::check(w, &s, &said("no one else at this level has offered him")), Truth::True);
    assert_eq!(check::recruit::check(w, &s, &said("Alabama likes him")), Truth::Unknown);
    // Another FBS staff came by his school without an offer: interest, not
    // an offer.
    let other = {
        let w = g.world.as_ref().unwrap();
        (0..w.programs.len())
            .find(|&k| k != mine && w.programs[k].division == Division::FBS && !w.people[i].cal.offers.contains(&k))
            .unwrap()
    };
    let w = g.world.as_mut().unwrap();
    let today = w.today;
    w.people[i].cal.visits.push((other, today, afm_engine::world::Visit::DropIn));
    let w = g.world.as_ref().unwrap();
    assert_eq!(check::recruit::check(w, &s, &said("no other FBS school is interested in him")), Truth::False);
    assert_eq!(check::recruit::check(w, &s, &said("the only FBS school promising him a spot")), Truth::True);
    // Said to a transfer, his suitors are the portal's race: not checked
    // here.
    let mut t = s.clone();
    t.kind = Kind::PortalCall;
    assert_eq!(check::recruit::check(w, &t, &said("no other FBS school is interested in him")), Truth::Unknown);
}

/// Item 2: your NIL figure is real only on signing day, so until then it
/// rests on his trust in you.
#[test]
fn an_argument_he_cant_check_yet_rests_on_his_trust() {
    let (mut g, f, sid, ..) = andreas("argue-trust", false);
    let want = best_want(&g, sid);
    let reading = ear(vec![argued("nil_amount", "$1,000 a year in NIL", &want)], vec![]);
    let v = say(&mut g, &f, sid, "We'll have a thousand a year in NIL for you.", reading);
    assert_eq!(v["state"], "done", "{v}");
    assert!(v["heard"].as_str().unwrap_or_default().contains("an argument resting on your word"), "{v}");
    assert!(voice_card(&f).contains("it rests on your trust in him"), "{}", voice_card(&f));
}

/// Item 4, Cain's line 3: the jab at his family costs his trust beside the
/// argument, which still counts, and is never a point on a want.
#[test]
fn a_jab_at_his_family_costs_trust_beside_the_argument() {
    let (mut g, f, sid, i, mine) = andreas("argue-jab", false);
    let (want, family) = (best_want(&g, sid), item_tag(&g, sid, "his family"));
    let (trust, before) = (trust_now(&g, sid), case_total(&g, i, mine));
    let reading = ear(
        vec![argued("offers", "yours is an FBS offer and the others are FCS", &want)],
        vec![json!({ "on": "", "item": family, "how": "insulted" })],
    );
    let line = "If you rather have your son play for an FCS team instead of an FBS team where's he promised a real change. That's fine by me";
    let v = say(&mut g, &f, sid, line, reading);
    assert_eq!(v["state"], "done", "{v}");
    assert!(trust_now(&g, sid) < trust, "the jab costs his trust");
    assert!(case_total(&g, i, mine) > before, "the argument still counts");
    let card = voice_card(&f);
    assert!(card.contains("the coach's insult at your family stings"), "{card}");
}

/// Fixed along the way 3: "unranked" is checked as his ranking, never as
/// his film.
#[test]
fn unranked_is_read_as_his_ranking() {
    use afm_engine::world::folk::claims::{Stated, Truth, check};
    use afm_engine::world::folk::persona::negotiate::points;
    let (mut g, _, sid, i, mine) = andreas("ranked", false);
    let s = scene_of(&g, sid);
    let said = |v: &str| Stated { kind: "ranking".into(), about: None, value: v.into(), want: None };
    let w = g.world.as_ref().unwrap();
    assert_eq!(check::recruit::check(w, &s, &said("you're unranked")), Truth::True);
    assert_eq!(check::recruit::check(w, &s, &said("a three-star corner")), Truth::False);
    assert!(points::recruit_read(w, i, mine, &said("you're unranked")).is_none(), "no film read");
    g.world.as_mut().unwrap().people[i].stars = 3;
    let w = g.world.as_ref().unwrap();
    assert_eq!(check::recruit::check(w, &s, &said("you're unranked")), Truth::False);
    assert_eq!(check::recruit::check(w, &s, &said("a three-star corner")), Truth::True);
}

/// Fixed along the way 1 and 4: the call says what changed, and the kid
/// who decides for himself and made the call does the talking, under his
/// own name, every line.
#[test]
fn his_call_says_what_changed_and_he_does_the_talking() {
    let (mut g, f, sid, _, mine) = andreas("why", false);
    let (other, his) = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let other = w.people.iter().find(|p| p.cal.commit.is_some_and(|c| c.0 == mine)).unwrap().name.clone();
        (other, afm_engine::world::folk::persona::talk::channels::name(w, Them::Player(s.a as u32)))
    };
    let s = scene_of(&g, sid);
    assert!(s.lines.iter().any(|l| l.text.contains(&format!("{other} committing to you"))), "{:?}", s.lines);
    let mut q = act("question", "", "", "");
    q["topic"] = json!("Wants");
    let v = say(&mut g, &f, sid, "What's on your mind?", ear(vec![q], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    let s = scene_of(&g, sid);
    let theirs: Vec<&str> = s.lines.iter().filter(|l| l.by > 1).map(|l| l.name.as_str()).collect();
    assert!(!theirs.is_empty() && theirs.iter().all(|n| *n == his), "{theirs:?} under {his}");
    let w = g.world.as_ref().unwrap();
    assert_eq!(super::room_of(w, &s).present.len(), 1, "he alone is on the line");
}

// Talk arguments, lane WA3 (`docs/design/talk-arguments.md`, item 8):
// honesty that costs you builds a recruit's trust.

/// He weighs every part of his choice alike (`honest::HARD_CARE`, his
/// people aside), his playing time `pt` times as much.
fn weighs(g: &mut Game, i: usize, pt: f64) {
    let x = &mut g.world.as_mut().unwrap().people[i].family_mut().own_wants;
    (x.money, x.close_to_home, x.academics, x.development, x.prestige) = (0.5, 0.5, 0.5, 0.5, 0.5);
    x.playing_time = 0.5 * pt;
}

/// The card's tag for a thing of his in part `gr` of his choice: a want of
/// his there, else a point of yours there.
fn tag_in(g: &Game, sid: u32, gr: afm_engine::world::folk::claims::Group) -> String {
    use afm_engine::world::folk::persona::ear::Item;
    let w = g.world.as_ref().unwrap();
    let s = scene_of(g, sid);
    let wants = super::parts_of(s.kind).wanting.wants(w, Them::Player(s.a as u32));
    let (_, keys) = super::super::cards::ear(w, &s, &super::room_of(w, &s), &super::parts_of(s.kind), "");
    let group = |item: &Item| match item {
        Item::Want(k) => wants.get(*k as usize).and_then(|x| recruit::group_of(x.kind)),
        Item::Point(key) => afm_engine::world::folk::claims::Kind::from_key(key).and_then(|k| k.group()),
        _ => None,
    };
    keys.items.iter().find(|(_, item)| group(item) == Some(gr)).map(|(t, _)| t.clone()).expect("a thing of his there")
}

/// "You won't start here as a freshman", said as the ear reads it: a claim
/// on his role and a sting on his playing time.
fn wont_start(pt: &str) -> Value {
    let mut c = act("claim", "", "won't start as a freshman", "");
    c["claim"] = json!("role");
    ear(vec![c], vec![json!({ "on": "", "item": pt, "how": "stung" })])
}

/// Item 8: a hard truth about his role, to a kid who weighs his playing
/// time, with two starters coming back at his spot, is the chip's "be
/// straight" in words: no pull, no trust lost, and his trust a little up,
/// once a kind a football year.
#[test]
fn a_hard_truth_about_his_role_lifts_his_trust_once_a_year() {
    use afm_engine::world::folk::claims::Group;
    use afm_engine::world::folk::persona::talk::honest;
    let (mut g, f, sid, i, mine) = andreas("honest-role", false);
    weighs(&mut g, i, 2.0);
    let pt = tag_in(&g, sid, Group::PlayingTime);
    let line = "You won't start here as a freshman. We have two starting corners coming back.";
    let (trust, before) = (trust_now(&g, sid), case_total(&g, i, mine));
    let v = say(&mut g, &f, sid, line, wont_start(&pt));
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap_or_default().to_string();
    let up = trust_now(&g, sid) - trust;
    assert!((up - honest::HONEST).abs() < 1e-4, "his trust a little up: {up} ({heard})");
    assert!(case_total(&g, i, mine) >= before - 1e-6, "a hard truth costs you no pull");
    assert!(heard.contains("straight talk on") && !heard.contains("a promise"), "{heard}");
    let card = voice_card(&f);
    assert!(card.contains("was straight with you about your playing time there"), "{card}");
    assert!(card.contains("you trust him a little more for it"), "{card}");
    // Once a kind a year.
    let trust = trust_now(&g, sid);
    say(&mut g, &f, sid, line, wont_start(&pt));
    assert!((trust_now(&g, sid) - trust).abs() < 1e-6, "once a kind a year");
    let card = voice_card(&f);
    assert!(card.contains("You already know he talks straight about that"), "{card}");
    // The next football year.
    for m in &mut g.world.as_mut().unwrap().folk.live.persona.honest {
        m.year -= 1;
    }
    let trust = trust_now(&g, sid);
    say(&mut g, &f, sid, line, wont_start(&pt));
    assert!(trust_now(&g, sid) > trust + 1e-4, "a new year, a new lift");
}

/// An easy truth costs you nothing: a kid who barely weighs his playing
/// time, and whose family called about something else, trusts you no more
/// for it. The fact alone is the hard truth when the ear hears no sting
/// (his playing time is off his card here).
#[test]
fn an_easy_truth_lifts_nothing() {
    use afm_engine::world::folk::claims::Group;
    let (mut g, f, sid, i, _) = andreas("honest-easy", false);
    weighs(&mut g, i, 0.1);
    let w = g.world.as_mut().unwrap();
    w.folk.scenes.iter_mut().find(|s| s.id == sid).unwrap().f[3] = Group::Money as u8 as f32;
    let trust = trust_now(&g, sid);
    let mut c = act("claim", "", "won't start as a freshman", "");
    c["claim"] = json!("role");
    let v = say(&mut g, &f, sid, "You won't start here as a freshman.", ear(vec![c], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    assert!((trust_now(&g, sid) - trust).abs() < 1e-6, "an easy truth lifts nothing");
    let card = voice_card(&f);
    assert!(card.contains("It isn't something you weigh much"), "{card}");
}

/// A "hard truth" that isn't so is a lie (item 2): with nobody coming back
/// at his spot, "you won't start as a freshman" is checked on the room he
/// can see, and costs what a lie costs, with no lift.
#[test]
fn a_false_hard_truth_is_a_lie() {
    use afm_engine::positions::Position;
    use afm_engine::world::folk::claims::Group;
    let (mut g, f, sid, i, mine) = andreas("honest-false", false);
    weighs(&mut g, i, 2.0);
    {
        let w = g.world.as_mut().unwrap();
        for k in w.programs[mine].roster.clone() {
            if w.people[k].player.position == Position::CB {
                w.people[k].player.position = Position::WR;
            }
        }
    }
    let pt = tag_in(&g, sid, Group::PlayingTime);
    let trust = trust_now(&g, sid);
    let v = say(&mut g, &f, sid, "You won't start here as a freshman.", wont_start(&pt));
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap_or_default().to_string();
    assert!(heard.contains("a claim he knows is false") && !heard.contains("straight talk"), "{heard}");
    assert!(trust_now(&g, sid) < trust, "a lie costs his trust");
}

/// Cain's second line to Andreas: "I'm not going to make promises I can't
/// keep", with two corners coming back, raises his trust a little, once
/// this year.
#[test]
fn refusing_a_promise_you_cant_back_lifts_his_trust() {
    use afm_engine::world::folk::claims::Group;
    let (mut g, f, sid, i, _) = andreas("honest-refuse", false);
    weighs(&mut g, i, 2.0);
    // The real ear names no promise on a decline and hears the line on his
    // playing time (lane WA3's audit, 4 of 4).
    let pt = tag_in(&g, sid, Group::PlayingTime);
    let refuse = || ear(vec![act("decline", "", "", "")], vec![json!({ "on": "", "item": pt, "how": "stung" })]);
    let trust = trust_now(&g, sid);
    let line = "I won't promise you a starting job. Nobody earns one over the phone.";
    let v = say(&mut g, &f, sid, line, refuse());
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap_or_default().to_string();
    assert!(heard.contains("a promise you won't make (a start") && heard.contains("it helped a little"), "{heard}");
    assert!(!heard.contains("straight talk"), "one honest word, not a hard truth too: {heard}");
    assert!(trust_now(&g, sid) > trust + 1e-4, "his trust a little up");
    let card = voice_card(&f);
    assert!(card.contains("The coach wouldn't promise you a start"), "{card}");
    let trust = trust_now(&g, sid);
    say(&mut g, &f, sid, line, refuse());
    assert!((trust_now(&g, sid) - trust).abs() < 1e-6, "once a year");
}

/// A decline that touches nothing on his case puts a topic off and refuses
/// no promise (the real ear reads "I'm not getting into money today" as a
/// decline naming nothing, 2 of 2).
#[test]
fn putting_a_topic_off_refuses_nothing() {
    let (mut g, f, sid, i, _) = andreas("honest-later", false);
    weighs(&mut g, i, 2.0);
    let trust = trust_now(&g, sid);
    let v = say(&mut g, &f, sid, "I'm not getting into money today.", ear(vec![act("decline", "", "", "")], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap_or_default().to_string();
    assert!(!heard.contains("a promise you won't make"), "{heard}");
    assert!((trust_now(&g, sid) - trust).abs() < 1e-6, "no lift");
}

/// The chip's "be straight" takes the same lift on the same marks (lane
/// 9's rule: lines and chips stay level): once the chip has lifted him on
/// his role this year, a hard truth in words on it adds nothing.
#[test]
fn the_be_straight_chip_shares_the_years_lift_with_a_line() {
    use afm_engine::world::folk::claims::Group;
    use afm_engine::world::folk::persona::talk::honest;
    let (mut g, f, sid, i, _) = andreas("honest-chip", false);
    weighs(&mut g, i, 2.0);
    let s = scene_of(&g, sid);
    let trust = trust_now(&g, sid);
    let lifted = honest::chip(g.world.as_mut().unwrap(), &s, honest::Kind::of(Group::PlayingTime));
    assert_eq!(lifted, vec![Them::Player(s.a as u32)]);
    assert!((trust_now(&g, sid) - trust - honest::HONEST).abs() < 1e-4, "the chip lifts him");
    let trust = trust_now(&g, sid);
    let pt = tag_in(&g, sid, Group::PlayingTime);
    say(&mut g, &f, sid, "You won't start here as a freshman.", wont_start(&pt));
    assert!((trust_now(&g, sid) - trust).abs() < 1e-6, "the chip's lift counts for the year");
    let card = voice_card(&f);
    assert!(card.contains("You already know he talks straight about that"), "{card}");
}

/// Who comes back at his spot is a fact about the room, checked on the
/// roster with or without a number, and never a promise of a start (lane
/// WA3's replays read "both of our starting corners come back next year"
/// as one).
#[test]
fn who_comes_back_at_his_spot_is_no_promise() {
    // About the room, or about him as the real ear tags it (what it means
    // for him).
    for about in ["", "p1"] {
        let (mut g, f, sid, ..) = andreas(&format!("honest-room{about}"), false);
        let mut c = act("claim", "", "both starting corners return next year", about);
        c["claim"] = json!("depth_rank");
        let v = say(&mut g, &f, sid, "Both of our starting corners come back next year.", ear(vec![c], vec![]));
        assert_eq!(v["state"], "done", "{v}");
        let heard = v["heard"].as_str().unwrap_or_default().to_string();
        assert!(
            heard.contains("a claim") && !heard.contains("a promise") && !heard.contains("false"),
            "{about}: {heard}"
        );
    }
}

/// Emmanuel Wright's call (Cain 2026-12-13): the new head coach called an
/// in-state quarterback, and before the coach said a word the kid had said
/// hello, brought up the coach's last loss and told him he wants wins. You
/// called him, so you lead: he answers the call and nothing more, and his
/// own business waits for its moment (talk direction items 3 and 6), not
/// for your first line.
#[test]
fn a_recruit_you_call_answers_the_call_and_lets_you_lead() {
    let (mut g, f, sid, ..) = recruit_talk("lead-call", Kind::RecruitCall, Decider::Himself);
    let s = scene_of(&g, sid);
    let his: Vec<&str> = s.lines.iter().filter(|l| l.by > 1).map(|l| l.text.as_str()).collect();
    assert_eq!(his.len(), 1, "he picks up and says hello, nothing more: {his:?}");
    assert!(!s.held.is_empty() && s.held_own, "his news and his first ask wait: {:?}", s.held);
    // "How are you?": he answers you; what's on his mind still waits.
    let mut how = act("question", "", "", "");
    how["topic"] = json!("Mood");
    say(&mut g, &f, sid, "How are you?", ear(vec![how], vec![]));
    let s = scene_of(&g, sid);
    assert!(!s.held.is_empty(), "he answers your question first");
    let ear_card = f.asked().into_iter().rev().find(|r| r.label == EAR).map(|r| r.user).unwrap_or_default();
    for h in &s.held {
        let words = afm_engine::world::folk::plain(&h.text);
        assert!(!ear_card.contains(words.as_str()), "the ear hears your line, not his held agenda: {words}");
    }
    // You say your piece and leave him room: now he raises it.
    say(&mut g, &f, sid, "We want you in our quarterback room.", ear(vec![], vec![]));
    let card = f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default();
    assert!(card.contains("what was on your mind when he called"), "his moment: {card}");
    assert!(scene_of(&g, sid).held.is_empty());
}

/// With no typed lines the chips answer what he says, so he says it as
/// the call opens, as before.
#[test]
fn on_the_chips_a_recruit_still_opens_with_his_business() {
    let (g, _f, sid, ..) = {
        let mut x = recruit_talk("lead-chips-probe", Kind::RecruitCall, Decider::Himself);
        x.0.ai.persona_talks = false;
        x
    };
    // The scene opened while typed lines were on; a fresh one opens on the
    // chips.
    let mut g = g;
    let fresh = {
        let w = g.world.as_mut().unwrap();
        let old = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
        let mut s = Scene::new(Kind::RecruitCall, w.today, "Another talk".to_string());
        s.a = old.a;
        s.b = old.b;
        s.who = old.who.clone();
        scene::add(w, s)
    };
    g.call("people_scene", &json!({ "id": fresh })).unwrap();
    let s = scene_of(&g, fresh);
    assert!(s.held.is_empty() && !s.held_own, "nothing held on the chips");
    assert!(s.lines.iter().filter(|l| l.by > 1).count() >= 2, "he opens with his business: {:?}", s.lines);
}
