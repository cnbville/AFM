//! A captain's place that opens in season (`world/folk/captain.rs`, `day`):
//! a man who left comes off the list, another team's room votes the next
//! man in at its Monday meeting, a captain lost for the season keeps his
//! place beside a stand-in, and at your team you let the room vote, name
//! your own man or play on.

use super::captain_promise::{camp, id, promise, room, room_name};
use crate::calendar::{Date, Weekday};
use crate::positions::Position;
use crate::world::folk::captain;
use crate::world::folk::scene::{self, Kind};
use crate::world::{Stage, World, college};

/// Your program at camp with its captains voted, then the season's third
/// Monday, with its schedule in front of it.
pub(super) fn season(strict: bool) -> (World, usize, Vec<usize>) {
    let (mut w, p, v) = room(12, strict);
    // Both sides of the ball: even men defend, odd men play receiver.
    for (k, &i) in v.iter().enumerate() {
        w.people[i].player.position = if k % 2 == 0 { Position::LB } else { Position::WR };
    }
    camp(&mut w, &v);
    w.college = Some(college::new_season(&w));
    let mut d = w.dates.cfb_weeks[2];
    while d.weekday() != Weekday::Mon {
        d = d.add(1);
    }
    w.today = d;
    let left = w.college.as_ref().unwrap().games.iter().filter(|g| (g.home == p || g.away == p) && g.date > d).count();
    assert!(left >= captain::GAMES_LEFT, "{left} games left");
    (w, p, v)
}

/// He leaves the team.
pub(super) fn go(w: &mut World, p: usize, i: usize) {
    w.programs[p].roster.retain(|&j| j != i);
    w.people[i].college = None;
}

pub(super) fn caps(w: &World, p: usize) -> Vec<usize> {
    w.programs[p].captains.clone()
}

/// Another program's room: the seat moves off it.
pub(super) fn not_mine(w: &mut World) {
    w.seat = None;
}

pub(super) fn meeting(w: &World) -> Option<u32> {
    w.folk.scenes.iter().find(|s| s.kind == Kind::Captains && !s.done).map(|s| s.id)
}

/// Next Monday.
fn monday(w: &mut World) -> Date {
    w.today = w.today.add(7);
    w.today
}

#[test]
fn another_teams_room_votes_the_next_man_in() {
    let (mut w, p, v) = season(false);
    not_mine(&mut w);
    let before = caps(&w, p);
    assert_eq!(before.len(), 4);
    let gone = before[0];
    go(&mut w, p, gone);
    // Off the list the next morning, and no vote before the Monday meeting.
    w.today = w.today.add(1);
    let d = w.today;
    captain::day(&mut w, d);
    assert_eq!(caps(&w, p), before[1..].to_vec());
    let d = w.today.add(6);
    w.today = d;
    captain::day(&mut w, d);
    let after = caps(&w, p);
    assert_eq!(after.len(), 4, "the place is filled");
    let new = after[3];
    assert!(!before.contains(&new) && v.contains(&new));
    assert!(w.people[new].mood > 0.0, "being named lifts him");
    // Full again: the next Monday changes nothing.
    let d = monday(&mut w);
    captain::day(&mut w, d);
    assert_eq!(caps(&w, p), after);
}

#[test]
fn a_captain_in_the_portal_is_no_captain() {
    let (mut w, p, _) = season(false);
    not_mine(&mut w);
    let before = caps(&w, p);
    let i = before[1];
    w.people[i].stage = Stage::Done;
    let d = w.today;
    captain::day(&mut w, d);
    let after = caps(&w, p);
    assert!(!after.contains(&i));
    assert_eq!(after.len(), 4);
}

#[test]
fn a_captain_lost_for_the_season_stays_one_beside_a_stand_in() {
    let (mut w, p, _) = season(false);
    not_mine(&mut w);
    let before = caps(&w, p);
    // Two weeks out: nobody steps in.
    let him = id(&w, before[0]);
    let d = w.today;
    w.training.others_hurt.insert(him, (d.add(14), None));
    captain::day(&mut w, d);
    assert_eq!(caps(&w, p), before);
    // Out for the season: he keeps his place and a man joins him.
    w.training.others_hurt.insert(him, (d.add(250), None));
    captain::day(&mut w, d);
    let after = caps(&w, p);
    assert_eq!(after.len(), 5);
    assert!(after.contains(&before[0]));
}

#[test]
fn a_side_with_no_captain_gets_its_own_man() {
    let (mut w, p, v) = season(false);
    not_mine(&mut w);
    // Four men left of the vote's order: the one receiver among them goes.
    let wr = v[7];
    w.programs[p].captains = vec![v[0], v[2], v[4], wr];
    go(&mut w, p, wr);
    let d = w.today;
    captain::day(&mut w, d);
    let new = caps(&w, p)[3];
    assert_eq!(w.people[new].player.position, Position::WR, "the offense had no captain left");
}

#[test]
fn late_in_the_year_nobody_votes() {
    let (mut w, p, _) = season(false);
    not_mine(&mut w);
    let before = caps(&w, p);
    let mut d = w
        .college
        .as_ref()
        .unwrap()
        .games
        .iter()
        .filter(|g| g.home == p || g.away == p)
        .map(|g| g.date)
        .max()
        .unwrap()
        .add(1);
    while d.weekday() != Weekday::Mon {
        d = d.add(1);
    }
    w.today = d;
    go(&mut w, p, before[0]);
    captain::day(&mut w, d);
    assert_eq!(caps(&w, p), before[1..].to_vec(), "the place waits for the next camp");
}

#[test]
fn your_captain_leaves_and_you_let_the_room_vote() {
    let (mut w, p, _) = season(false);
    let before = caps(&w, p);
    go(&mut w, p, before[0]);
    let gone = w.people[before[0]].name.clone();
    let d = w.today;
    captain::day(&mut w, d);
    assert_eq!(caps(&w, p).len(), 3, "yours waits for you");
    let sid = meeting(&w).expect("a captain comes by");
    captain::day(&mut w, d);
    assert_eq!(w.folk.scenes.iter().filter(|s| s.kind == Kind::Captains).count(), 1, "once");
    let s = scene::open(&mut w, sid).unwrap();
    assert!(s.lines.iter().any(|l| l.text.contains(&gone)), "who left: {:?}", s.lines);
    let name = room_name(&w);
    let s = scene::answer(&mut w, sid, 90).unwrap();
    assert!(s.done && s.outcome[0].contains("The room voted"), "{:?}", s.outcome);
    assert_eq!(caps(&w, p).len(), 4);
    assert_eq!(room_name(&w), name, "their vote costs you nothing");
}

#[test]
fn naming_your_own_man_costs_by_who_the_room_had_ahead_of_him() {
    // The room's next man: free. The fifth: four men passed over.
    for (k, costs) in [(0u32, false), (4, true)] {
        let (mut w, p, _) = season(false);
        let before = caps(&w, p);
        go(&mut w, p, before[0]);
        let d = w.today;
        captain::day(&mut w, d);
        let sid = meeting(&w).unwrap();
        let s = scene::open(&mut w, sid).unwrap();
        let pick = s.picks.iter().find(|x| x.code == 100 + k).unwrap().clone();
        let name = room_name(&w);
        let s = scene::answer(&mut w, sid, 100 + k).unwrap();
        assert!(s.done);
        let new = *caps(&w, p).last().unwrap();
        assert!(pick.label.contains(&w.people[new].name), "{}", pick.label);
        assert_eq!(room_name(&w) < name - 0.05, costs, "{} -> {}", name, room_name(&w));
        assert_eq!(pick.hint.contains("Nobody is passed over"), !costs, "{}", pick.hint);
    }
}

#[test]
fn naming_the_man_you_promised_keeps_your_word() {
    let (mut w, p, v) = season(false);
    let before = caps(&w, p);
    let last = *v.iter().rev().find(|i| !before.contains(i)).unwrap();
    let k = promise(&mut w, last);
    go(&mut w, p, before[0]);
    let d = w.today;
    captain::day(&mut w, d);
    let sid = meeting(&w).unwrap();
    let s = scene::open(&mut w, sid).unwrap();
    let pick = s.picks.iter().find(|x| x.hint.contains("You told him")).expect("he is offered").code;
    scene::answer(&mut w, sid, pick).unwrap();
    assert!(caps(&w, p).contains(&last));
    assert_eq!(w.folk.promises[k].kept, Some(true));
}

#[test]
fn you_can_play_on_and_are_asked_again_only_for_another() {
    let (mut w, p, _) = season(false);
    let before = caps(&w, p);
    go(&mut w, p, before[0]);
    let d = w.today;
    captain::day(&mut w, d);
    let sid = meeting(&w).unwrap();
    scene::open(&mut w, sid).unwrap();
    assert!(scene::answer(&mut w, sid, 91).unwrap().done);
    let d = monday(&mut w);
    captain::day(&mut w, d);
    assert_eq!(meeting(&w), None);
    assert_eq!(caps(&w, p).len(), 3);
    go(&mut w, p, before[1]);
    captain::day(&mut w, d);
    assert!(meeting(&w).is_some(), "another one gone");
}

#[test]
fn a_meeting_you_miss_is_the_rooms_vote() {
    let (mut w, p, _) = season(true);
    let before = caps(&w, p);
    go(&mut w, p, before[0]);
    let d = w.today;
    captain::day(&mut w, d);
    let sid = meeting(&w).unwrap();
    let s = scene::hand(&mut w, sid).unwrap();
    assert!(s.done && s.outcome[0].contains("The room voted"), "{:?}", s.outcome);
    assert_eq!(caps(&w, p).len(), 4);
}

#[test]
fn an_answer_said_in_words_is_the_captains_meeting_pick() {
    use crate::world::folk::persona::Them;
    use crate::world::folk::persona::ear::{Action, Confirm};
    use crate::world::folk::persona::talk::{wrap, your_call};
    let (mut w, p, _) = season(false);
    let gone = caps(&w, p)[0];
    go(&mut w, p, gone);
    let d = w.today;
    captain::day(&mut w, d);
    let sid = meeting(&w).expect("a captain comes to you");
    let s = scene::open(&mut w, sid).unwrap();
    // The vote, each man you can name and playing on: whoever is on offer
    // today is on the ear's card.
    let on = your_call::listed(&s);
    assert_eq!(on.len(), s.picks.len());
    let named = on.iter().find(|x| x.code >= 100).expect("a man to name").code;
    let said = |code: u32| {
        Confirm::Action(Action {
            key: your_call::CALL.into(),
            about: None,
            card: String::new(),
            steps: vec![("people_answer".into(), serde_json::json!({ "id": sid, "code": code }))],
            word: None,
        })
    };
    let Some(scene::Who::Player(him)) = s.who.first().cloned() else { panic!("a captain across") };
    let him = Them::Player(him);
    assert_eq!(wrap::own_answer(&s, him, &said(named)), Some(named));
    assert_eq!(wrap::own_answer(&s, him, &said(999)), None, "only what the meeting offers");
    wrap::decide(&mut w, sid, named).unwrap();
    assert_eq!(caps(&w, p).len(), 4, "the place is filled");
    assert!(meeting(&w).is_none(), "and the meeting is over");
}
