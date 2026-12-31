//! A captaincy taken away for misconduct (`world/folk/captain/taken.rs`): a
//! measure in your discipline meetings with a pick to confirm it, for a game
//! or the season, alone or beside another ruling; past what he did it costs
//! you with the room; the room doesn't vote him back in before he has earned
//! it; his captains ask for him, or you give it back; a promise follows; and
//! other head coaches do it too, rarely.

use super::captain_places::{caps, go, meeting, not_mine, season};
use super::captain_promise::{camp, id, promise, room, room_name};
use crate::calendar::{Date, Level, Weekday};
use crate::player::Trait;
use crate::world::World;
use crate::world::folk::captain::{self, taken};
use crate::world::folk::rules::{Response, RuleKind, Violation};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, courts, facts};

/// Man `i` broke a rule, and he is in your office about it.
fn broke(w: &mut World, i: usize, kind: RuleKind) -> Scene {
    let who = id(w, i);
    let mut s = Scene::new(Kind::Discipline, w.today, "A break");
    s.a = who as u64;
    s.b = RuleKind::ALL.iter().position(|x| *x == kind).unwrap() as u64;
    s.team = Team::seat(w);
    let sid = scene::add(w, s);
    w.folk.cases.push(Violation { id: who, kind, date: w.today, scene: sid, prior: 0 });
    scene::open(w, sid).unwrap()
}

fn codes(s: &Scene) -> Vec<u32> {
    s.picks.iter().map(|p| p.code).collect()
}

/// A captain breaks a rule and you take his captaincy for the season.
fn strip(w: &mut World, i: usize, kind: RuleKind) -> Scene {
    let s = broke(w, i, kind);
    scene::answer(w, s.id, taken::SEASON).unwrap();
    scene::answer(w, s.id, taken::ALONE).unwrap()
}

fn next(w: &mut World, day: Weekday) -> Date {
    w.today = w.today.add(1);
    while w.today.weekday() != day {
        w.today = w.today.add(1);
    }
    w.today
}

#[test]
fn it_is_offered_told_and_only_then_taken() {
    let (mut w, p, _) = season(false);
    let who = caps(&w, p)[0];
    let s = broke(&mut w, who, RuleKind::Conduct);
    let before = codes(&s);
    assert!(before.contains(&taken::GAME) && before.contains(&taken::SEASON), "{before:?}");
    // What it comes to: nothing has changed, and what comes next is final.
    let s = scene::answer(&mut w, s.id, taken::SEASON).unwrap();
    assert!(!s.done && caps(&w, p).contains(&who));
    assert!(s.lines.last().unwrap().text.contains("he can earn it back"), "{:?}", s.lines.last());
    for q in s.picks.iter().filter(|q| q.code != taken::LEAVE) {
        assert!(scene::asks_first(&s, q), "{} takes it too", q.label);
    }
    // Leave it: the meeting is as it was.
    let s = scene::answer(&mut w, s.id, taken::LEAVE).unwrap();
    assert_eq!(codes(&s), before);
    assert!(s.picks.iter().all(|q| !q.hint.contains("goes with it")), "{:?}", s.picks);
    // Take it, alone.
    scene::answer(&mut w, s.id, taken::SEASON).unwrap();
    let s = scene::answer(&mut w, s.id, taken::ALONE).unwrap();
    assert!(s.done && !caps(&w, p).contains(&who), "{:?}", s.outcome);
    assert!(s.outcome[0].contains("stripped of his captaincy"), "{:?}", s.outcome);
    let a = w.folk.rules.answers_on(id(&w, who))[0];
    assert_eq!((a.response, a.captain), (Response::Talk, taken::FOR_THE_SEASON));
    let name = w.people[who].name.clone();
    let told = w.calendar.on(w.today).iter().any(|e| e.text.contains(&name) && e.text.contains("captaincy"));
    assert!(told, "the public hears of it");
}

#[test]
fn a_man_who_is_no_captain_has_none_to_lose() {
    let (mut w, p, v) = season(false);
    let who = *v.iter().find(|i| !caps(&w, p).contains(i)).unwrap();
    let s = broke(&mut w, who, RuleKind::Conduct);
    assert!(!codes(&s).iter().any(|c| (taken::GAME..=taken::LEAVE).contains(c)));
}

#[test]
fn past_what_he_did_costs_you_with_the_room_and_with_him() {
    let run = |kind: RuleKind, ego: f64| {
        let (mut w, p, v) = season(false);
        let who = caps(&w, p)[0];
        w.people[who].player.personality.traits.set(Trait::Ego, ego);
        let (name, mood) = (room_name(&w), w.people[who].mood);
        let mate = *v.iter().find(|&&i| i != who).unwrap();
        let trust = w.people[mate].trust;
        strip(&mut w, who, kind);
        (room_name(&w) - name, w.people[who].mood - mood, w.people[mate].trust - trust)
    };
    let (fair, late) = (run(RuleKind::Conduct, 10.0), run(RuleKind::OnTime, 10.0));
    assert!(fair.0 > 0.0 && fair.2 > 0.0, "a captain held to the rules: {fair:?}");
    assert!(late.0 < -0.02 && late.2 < 0.0, "for being late: {late:?}");
    assert!(late.1 < fair.1, "he takes it harder: {late:?} {fair:?}");
    let proud = run(RuleKind::Conduct, 18.0);
    assert!(proud.1 < fair.1, "and so does a proud man: {proud:?} {fair:?}");
}

#[test]
fn for_a_game_he_has_it_back_after_it() {
    let (mut w, p, _) = season(false);
    let who = caps(&w, p)[0];
    let game = facts::team_games(&w, Team::College(p)).into_iter().map(|g| g.0).find(|&g| g >= w.today).unwrap();
    let s = broke(&mut w, who, RuleKind::Conduct);
    scene::answer(&mut w, s.id, taken::GAME).unwrap();
    // Beside the start, as Mayfield's.
    let s = scene::answer(&mut w, s.id, 506).unwrap();
    assert!(s.outcome[0].contains("benched for the start and stripped of his captaincy for a game"), "{:?}", s.outcome);
    while w.today < game {
        w.today = w.today.add(1);
        let d = w.today;
        captain::day(&mut w, d);
        assert!(!caps(&w, p).contains(&who), "{d:?}");
        assert!(meeting(&w).is_none(), "nobody takes his place for a game");
    }
    w.today = game.add(1);
    let d = w.today;
    captain::day(&mut w, d);
    assert!(caps(&w, p).contains(&who) && w.folk.taken.is_empty());
}

#[test]
fn nobody_votes_him_back_before_he_earns_it_and_his_captains_ask() {
    let (mut w, p, _) = season(false);
    let who = caps(&w, p)[0];
    strip(&mut w, who, RuleKind::Conduct);
    // The place is yours to fill: he isn't on the ballot.
    let d = next(&mut w, Weekday::Mon);
    captain::day(&mut w, d);
    let sid = meeting(&w).expect("a captain comes by");
    let s = scene::open(&mut w, sid).unwrap();
    assert!(s.lines.iter().any(|l| l.text.contains("lost his captaincy")), "{:?}", s.lines);
    let him = id(&w, who);
    assert!(!s.who.contains(&scene::Who::Player(him)));
    scene::answer(&mut w, sid, 91).unwrap();
    assert!(taken::can_give(&w, him).unwrap(), "sooner than he earned it");
    // Four clean weeks, then they ask.
    let mut asked = None;
    for _ in 0..5 {
        let d = next(&mut w, Weekday::Mon);
        captain::day(&mut w, d);
        asked = meeting(&w);
        if asked.is_some() {
            break;
        }
    }
    let sid = asked.expect("the captains ask for him");
    assert_eq!(taken::can_give(&w, him), Ok(false));
    let s = scene::open(&mut w, sid).unwrap();
    assert_eq!(codes(&s), [taken::BACK, taken::NOT_YET, taken::NOT_THIS_SEASON]);
    let name = room_name(&w);
    scene::answer(&mut w, sid, taken::BACK).unwrap();
    assert!(caps(&w, p).contains(&who) && w.folk.taken.is_empty());
    assert_eq!(w.folk.captains.open, 0, "the place you left open is filled");
    assert!(room_name(&w) >= name);
}

#[test]
fn giving_it_back_too_soon_costs_and_a_new_break_starts_him_over() {
    let stripped = || {
        let (mut w, p, _) = season(false);
        let who = caps(&w, p)[0];
        strip(&mut w, who, RuleKind::Conduct);
        (w, p, who)
    };
    let (mut w, p, who) = stripped();
    let (him, name) = (id(&w, who), room_name(&w));
    let said = taken::give_back(&mut w, him).unwrap();
    assert!(said.contains("how soon") && room_name(&w) < name && caps(&w, p).contains(&who), "{said}");
    assert!(taken::give_back(&mut w, him).is_err(), "once");
    let (mut w, _, who) = stripped();
    w.today = w.today.add(20);
    let s = broke(&mut w, who, RuleKind::Curfew);
    scene::answer(&mut w, s.id, 502).unwrap();
    w.today = w.today.add(10);
    assert!(!taken::earned(&w, taken::find(&w, him).unwrap()));
}

#[test]
fn a_promised_captaincy_follows() {
    // Kept in August, taken back in the season: over what he did it stays
    // kept, over a meeting he was late to you broke it.
    for (kind, kept) in [(RuleKind::Conduct, true), (RuleKind::OnTime, false)] {
        let (mut w, _, v) = room(12, false);
        w.today = w.dates.fall_camp.add(-60);
        let k = promise(&mut w, v[0]);
        camp(&mut w, &v);
        assert_eq!(w.folk.promises[k].kept, Some(true));
        w.today = w.today.add(3);
        strip(&mut w, v[0], kind);
        assert_eq!(w.folk.promises[k].kept, Some(kept), "{kind:?}");
    }
    // One for this year's vote, lost before it over what he did: released.
    let (mut w, p, v) = room(12, false);
    w.programs[p].captains = vec![v[0]];
    w.today = w.dates.fall_camp;
    let k = promise(&mut w, v[0]);
    strip(&mut w, v[0], RuleKind::Conduct);
    camp(&mut w, &v);
    assert!(!caps(&w, p).contains(&v[0]) && w.folk.promises[k].released, "{:?}", w.folk.promises[k]);
}

#[test]
fn an_arrest_can_cost_it_and_the_court_can_clear_him() {
    let (mut w, p, _) = season(false);
    let who = caps(&w, p)[0];
    courts::amateur(&mut w, who, "a DUI", 1);
    let s = w.folk.scenes.iter().find(|s| s.kind == Kind::Discipline && !s.done).cloned().unwrap();
    w.today = s.date;
    let s = scene::open(&mut w, s.id).unwrap();
    assert!(codes(&s).contains(&taken::SEASON));
    scene::answer(&mut w, s.id, taken::SEASON).unwrap();
    let s = scene::answer(&mut w, s.id, 521).unwrap();
    assert!(s.outcome[0].contains("sat out a game and stripped of his captaincy"), "{:?}", s.outcome);
    let him = id(&w, who);
    let t = taken::find(&w, him).unwrap();
    assert!(t.past <= 1, "fits a DUI: {t:?}");
    assert!(!taken::earned(&w, t), "his case is open");
    // His file reads back from a save.
    let text = serde_json::to_string(&w.folk.taken).unwrap();
    assert_eq!(serde_json::from_str::<Vec<taken::Taken>>(&text).unwrap(), w.folk.taken);
}

#[test]
fn another_team_plays_on_without_him() {
    let (mut w, p, _) = season(false);
    not_mine(&mut w);
    let who = caps(&w, p)[0];
    let t = taken::Take { captain: taken::FOR_THE_SEASON, his: 0, room: 0, why: "following his arrest" };
    taken::take(&mut w, Team::College(p), who, &t);
    let d = next(&mut w, Weekday::Mon);
    captain::day(&mut w, d);
    assert_eq!(caps(&w, p).len(), 3, "nobody is named for him");
    // Another captain gone: that place is filled, his isn't.
    let second = caps(&w, p)[0];
    go(&mut w, p, second);
    let d = next(&mut w, Weekday::Mon);
    captain::day(&mut w, d);
    assert_eq!(caps(&w, p).len(), 3);
    assert!(!caps(&w, p).contains(&who));
    assert!(w.people[who].notes.iter().any(|n| n.starts_with("Stripped of his captaincy")));
}

/// Real college football has one to three public cases a season in the FBS,
/// the NFL about two in five years. Captains in trouble in a season: about
/// 600 FBS captains, 1.4% a year with the police (half of a college man's
/// rate) and 2.4% breaking a rule, one in six of them badly, in the five
/// months a list stands; some 220 NFL captains at 1% a year.
#[test]
fn other_head_coaches_do_it_about_as_rarely_as_real_ones() {
    let mean = |sev: i32, police: bool| {
        let d = [6.0, 8.0, 10.0, 12.0, 14.0];
        d.iter().map(|&x| taken::chance(sev, police, x, false)).sum::<f64>() / d.len() as f64
    };
    let fbs = 600.0 * (0.007 * 5.0 / 12.0 * mean(1, true) + 0.024 / 6.0 * mean(3, false));
    assert!((1.0..=3.0).contains(&fbs), "FBS cases a season: {fbs:.2}");
    let nfl = 220.0 * 0.01 * 5.0 / 12.0 * (0.4 * mean(1, true) + 0.6 * mean(0, true));
    assert!((0.2..=0.6).contains(&nfl), "NFL cases a season: {nfl:.2}");
    assert_eq!(taken::chance(1, false, 20.0, false), 0.0, "never over something small");
    assert!(taken::chance(3, false, 16.0, false) > taken::chance(3, false, 5.0, false));
}

#[test]
fn a_ruling_reads_with_his_captaincy_in_it() {
    let words = |r, c| taken::words(r, c, Level::College);
    assert_eq!(words(Response::Talk, 0), "a talk and a warning");
    assert_eq!(words(Response::Talk, 2), "stripped of his captaincy");
    assert_eq!(words(Response::Suspend(2), 2), "suspended 2 games and stripped of his captaincy");
    // A game without it is a benching, the season a game sat, and beside
    // either one more.
    assert_eq!([taken::with(1, 0), taken::with(2, 1), taken::with(2, 3), taken::with(0, 5)], [2, 3, 4, 5]);
}
