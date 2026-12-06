//! Decisions as story beats (sanity check J3, `world/storylines/decided.rs`):
//! a ruling, a dismissal, a release, a signing, a promise and a firing each
//! write a beat dated today in the story of the man they are about, at your
//! team and at another team through the same function, and the next-step
//! line reads them.

use super::legacy::seat;
use crate::calendar::{Date, Level};
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::data::Division;
use crate::world::folk::courts::{Case, Step};
use crate::world::folk::rules::{self, Over, Response, RuleKind};
use crate::world::folk::scene::{Kind, Scene};
use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
use crate::world::folk::{Team, leaving};
use crate::world::storylines::decided::{self, Why};
use crate::world::storylines::{self as sl, BeatKind, K, Phase, Spot, Voice, Who, view};
use crate::world::{Stage, World};

/// `n` college sophomores put on program `p`.
fn men(w: &mut World, p: usize, n: usize) -> Vec<usize> {
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    assert_eq!(v.len(), n);
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        w.programs[p].roster.push(i);
    }
    v
}

/// Your FBS program with one sophomore on it, its books read once.
fn yours() -> (World, usize, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let i = men(&mut w, p, 1)[0];
    leaving::night(&mut w);
    (w, p, i)
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// A public story at `team`: `lead` leads it, `rival` is the other man.
fn story(w: &mut World, team: Team, kind: K, lead: Who, rival: Option<Who>, n: u64) -> u32 {
    let t = sl::team_key(team);
    let mut spot = Spot::new(kind, sl::subj(sl::tcode(t), n)).team(t).lead(lead).public();
    if let Some(r) = rival {
        spot = spot.rival(r);
    }
    sl::notice(w, spot).expect("the story opens")
}

/// Your ruling on him, as the rules tab or the arrest meeting carries it out.
fn rule(w: &mut World, team: Team, i: usize, over: Over, resp: Response) {
    let who = id(w, i);
    let mut s = Scene::new(Kind::Discipline, w.today, "A ruling");
    s.a = who as u64;
    s.team = Some(team);
    rules::carry_out(w, &mut s, who, &over, resp, false, 2, 2);
}

/// The beats a story got today.
fn today(w: &World, sid: u32) -> Vec<sl::Beat> {
    let d = w.today;
    w.storylines.get(sid).expect("the story is kept").beats.iter().filter(|b| b.date == d).cloned().collect()
}

fn next(w: &World, sid: u32) -> (String, Option<Date>) {
    view::next(w, w.storylines.get(sid).expect("the story is kept"))
}

/// The plan's proof: suspend a man with an open off-field story; the story
/// holds a beat dated today that names the ruling, and its next step is no
/// longer "the decision on his status".
#[test]
fn a_suspension_is_a_beat_today_and_moves_his_story_past_the_decision() {
    let (mut w, p, i) = yours();
    let team = Team::College(p);
    let who = id(&w, i);
    let sid = story(&mut w, team, K::TeamRules, Who::Player(who), None, 1);
    assert_eq!(next(&w, sid).0, "the decision on his status", "before: it waits on your decision");

    rule(&mut w, team, i, Over::Rule(RuleKind::Curfew, 1), Response::Suspend(2));
    let beats = today(&w, sid);
    let b = beats.iter().find(|b| b.what == BeatKind::Fact).expect("a beat dated today");
    assert!(b.text.contains("suspended") && b.text.contains("2 games"), "it names the ruling: {}", b.text);
    assert_eq!(b.by, Voice::World, "on the record");
    let back = rules::after_games(&w, team, 2);
    let (what, due) = next(&w, sid);
    assert_ne!(what, "the decision on his status");
    assert_eq!((what.as_str(), due), ("his return", Some(back)), "next: his return from the suspension");
    let s = w.storylines.get(sid).unwrap();
    assert!(decided::settled(s), "it no longer waits on you");
}

/// The seed 402 case: an arrest you answered with an indefinite suspension
/// waits on the courts, step by step, not on your decision.
#[test]
fn an_indefinite_suspension_after_an_arrest_waits_on_the_courts() {
    let (mut w, p, i) = yours();
    let team = Team::College(p);
    let (who, d) = (id(&w, i), w.today);
    let charge = "a DUI arrest";
    w.folk.courts.open.push(Case {
        id: who,
        level: Level::College,
        what: charge.into(),
        opened: d,
        next: d.add(20),
        step: Step::Arrest,
        guilty: false,
        outcome: None,
    });
    let sid = story(&mut w, team, K::Arrest, Who::Player(who), None, 2);
    rule(&mut w, team, i, Over::Arrest { charge: charge.into(), case: d, court: false, held: 0 }, Response::Indefinite);
    let beats = today(&w, sid);
    assert!(
        beats.iter().any(|b| b.text.contains("indefinitely") && b.text.contains("following his arrest")),
        "{:?}",
        beats.iter().map(|b| &b.text).collect::<Vec<_>>()
    );
    assert_eq!(next(&w, sid), ("the charging decision".to_string(), Some(d.add(20))));
    // Charged: the next step follows his case.
    w.folk.courts.open[0].step = Step::Charged;
    w.folk.courts.open[0].next = d.add(60);
    assert_eq!(next(&w, sid), ("his first court date".to_string(), Some(d.add(60))));
}

/// An AI head coach's ruling reaches his team's story through the same
/// function: a suspension the public sees, a talk nobody outside hears.
#[test]
fn another_head_coachs_ruling_reaches_his_story_through_the_same_function() {
    let (mut w, p, _) = yours();
    let q = (0..w.programs.len()).find(|&j| w.programs[j].division == Division::FBS && j != p).unwrap();
    let i = men(&mut w, q, 1)[0];
    let (team, who) = (Team::College(q), id(&w, i));
    let sid = story(&mut w, team, K::TeamRules, Who::Player(who), None, 3);
    decided::ruled(&mut w, team, who, Response::Talk, Why::Rule(RuleKind::Curfew), None);
    assert!(
        today(&w, sid).iter().all(|b| b.what != BeatKind::Fact && b.what != BeatKind::Private),
        "a talk stays inside"
    );
    let back = rules::after_games(&w, team, 1);
    decided::ruled(&mut w, team, who, Response::Suspend(1), Why::Rule(RuleKind::Curfew), Some(back));
    // On the record. A story far from you keeps the fact without its words,
    // as it keeps every fact (detail follows distance), and still moves on.
    let beats = today(&w, sid);
    let b = beats.iter().find(|b| b.what == BeatKind::Fact).expect("on the record");
    assert_eq!((b.by, b.next), (Voice::World, sl::Next::Back(back)));
    assert_eq!(next(&w, sid), ("his return".to_string(), Some(back)));
}

/// A dismissal ends the story he leads the day you rule, and the battle he
/// is in hears it once, not again at night.
#[test]
fn a_dismissal_closes_his_story_the_day_it_is_ruled_and_tells_the_battle_once() {
    let (mut w, p, i) = yours();
    let team = Team::College(p);
    let j = men(&mut w, p, 1)[0];
    let (him, other) = (Who::Player(id(&w, i)), Who::Player(id(&w, j)));
    let sid = story(&mut w, team, K::TeamRules, him, None, 4);
    let battle = story(&mut w, team, K::QbBattle, other, Some(him), 5);
    rule(&mut w, team, i, Over::Rule(RuleKind::DrugTests, 2), Response::Dismiss);
    let s = w.storylines.get(sid).unwrap();
    assert_eq!(s.phase, Phase::Resolved, "it closes the day you rule");
    assert_eq!(s.def().ending_key(s.ending), "dismissed");
    assert_eq!(s.closed, Some(w.today));
    let last = &s.beats.last().unwrap().text;
    assert!(last.contains("dismissed") && last.contains("That ends it at"), "{last}");
    let told = |w: &World| today(w, battle).iter().filter(|b| b.text.contains("dismissed")).count();
    assert_eq!(told(&w), 1, "the battle hears it");
    leaving::night(&mut w);
    assert_eq!(told(&w), 1, "once: the night's closing is the same fact");
}

/// Your release reaches the battle he was in, and a quarterback signed off
/// the street reaches the battle at his position.
#[test]
fn a_release_and_a_signing_reach_the_battle_at_his_position() {
    let mut w = seat("nfl");
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let team = Team::Nfl(t);
    let qb = |w: &World, t: usize| -> Vec<usize> {
        w.clubs[t].roster.iter().copied().filter(|&i| w.people[i].player.position == Position::QB).collect()
    };
    let mine = qb(&w, t);
    assert!(mine.len() >= 2, "two quarterbacks");
    let (a, b) = (mine[0], mine[1]);
    let (ia, ib) = (id(&w, a), id(&w, b));
    let battle = story(&mut w, team, K::QbBattle, Who::Player(ia), Some(Who::Player(ib)), 6);
    crate::world::front_office::nfl::release(&mut w, ib, false).expect("released");
    let name_b = w.people[b].name.clone();
    assert!(
        today(&w, battle)
            .iter()
            .any(|x| x.what == BeatKind::Fact && x.text.contains("released") && x.text.contains(&name_b)),
        "the release is in the battle"
    );
    let o = (0..w.clubs.len()).find(|&o| o != t && !qb(&w, o).is_empty()).unwrap();
    let c = qb(&w, o)[0];
    let d = w.today;
    crate::world::pro::release(&mut w, c, d, "a test");
    crate::world::pro::sign(&mut w, c, t, d, 1.0e6, 1, crate::world::pro::money::Kind::Veteran);
    let name_c = w.people[c].name.clone();
    assert!(
        today(&w, battle).iter().any(|x| x.text.contains("signed quarterback") && x.text.contains(&name_c)),
        "the signing is in the battle: {:?}",
        today(&w, battle).iter().map(|x| &x.text).collect::<Vec<_>>()
    );
}

/// Your word to him is a private note in his story, on your copy.
#[test]
fn your_promise_is_a_private_note_in_his_story() {
    let (mut w, p, i) = yours();
    let team = Team::College(p);
    let who = id(&w, i);
    let sid = story(&mut w, team, K::QbBattle, Who::Player(who), None, 7);
    talks::promise(&mut w, PromiseTo::Player(who), PromiseKind::Start, 0);
    let beats = today(&w, sid);
    let b = beats.iter().find(|b| b.what == BeatKind::Private).expect("a private note");
    assert_eq!(b.by, Voice::You);
    assert_eq!(b.text, "You promised him a starting job.");
}

/// Firing your coordinator ends the story of the heat on him that day, as
/// "fired", not at the next morning's look.
#[test]
fn firing_your_coordinator_closes_his_heat_the_same_day() {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let c = w.programs[p].oc.expect("an offensive coordinator");
    let key = sl::team_key(Team::College(p));
    // The carousel watches your staff, as after any morning's look.
    let f = |c: Option<usize>| c.map_or(0, |c| c as u32 + 1);
    let g = &w.programs[p];
    let now = [f(g.head_coach), f(g.oc), f(g.dc)];
    w.storylines.watch.heads.insert(sl::tcode(key), now);
    let spot = Spot::new(K::CoordinatorHeat, sl::detect::s_coach(c)).team(key).lead(Who::Coach(c as u32)).public();
    let sid = sl::notice(&mut w, spot).expect("the story opens");
    crate::world::folk::staffing::fire(&mut w, c, "fired");
    let s = w.storylines.get(sid).unwrap();
    assert_eq!(s.phase, Phase::Resolved, "it closes the day he is fired");
    assert_eq!(s.def().ending_key(s.ending), "fired");
    assert_eq!(s.closed, Some(w.today));
}
