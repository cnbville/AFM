//! The captain promise (`world/folk/captain.rs`, 2026-11-18): "you'll be a
//! captain" is a promise judged the day your room names its captains. The
//! vote keeps it, or you name him beside the vote and the room pays for it;
//! with its setting off you let the vote stand and break it; a missed
//! condition releases you; a coach who picks his own pays half; and what he
//! believes reads the vote as he sees it.

use super::legacy::seat;
use crate::calendar::Weekday;
use crate::player::{PlayingTime, Trait};
use crate::positions::Position;
use crate::world::folk::promise::{Cond, Terms};
use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
use crate::world::folk::{Name, Team, captain, scene, takeover};
use crate::world::{Stage, World};

/// Your college program with a room of `n` linebackers in their second
/// year, all starters: man 0 the room's natural leader down to man n-1,
/// the last. Your coach lets the room vote unless `strict`.
pub(super) fn room(n: usize, strict: bool) -> (World, usize, Vec<usize>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    let you = w.career.as_ref().map(|c| c.coach).unwrap();
    for (k, &i) in v.iter().enumerate() {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Starter);
        q.player.position = Position::LB;
        // Leadership from 20 down, ego and professionalism level: the vote
        // follows leadership (its noise is 1.5 a man, the steps 2).
        let t = &mut q.player.personality.traits;
        t.set(Trait::Leadership, 20.0 - 2.0 * k as f64);
        t.set(Trait::Ego, 10.0);
        t.set(Trait::Professionalism, 10.0);
        q.trust = 0.5;
        q.trust_in = you as u32;
        q.mood = 0.0;
    }
    w.programs[p].roster = v.clone();
    w.coaches[you].ten_mut().unwrap().discipline = if strict { 18.0 } else { 8.0 };
    (w, p, v)
}

pub(super) fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// Promise man `i` a captaincy today; its index.
pub(super) fn promise(w: &mut World, i: usize) -> usize {
    let him = id(w, i);
    talks::promise(w, PromiseTo::Player(him), PromiseKind::Captain, 0);
    w.folk.promises.len() - 1
}

/// Fall camp opens: the staff sets everyone a starter.
fn camp_opens(w: &mut World, v: &[usize]) {
    w.today = w.dates.fall_camp;
    let roles: Vec<(usize, PlayingTime)> = v.iter().map(|&i| (i, PlayingTime::Starter)).collect();
    crate::world::people::college_camp_mood(w, &roles);
}

/// The morning your room names its captains.
fn vote(w: &mut World) {
    let d = captain::naming_day(w, Team::seat(w).unwrap()).unwrap();
    w.today = d;
    captain::day(w, d);
}

/// Fall camp, then the room's vote at the end of it.
pub(super) fn camp(w: &mut World, v: &[usize]) {
    camp_opens(w, v);
    vote(w);
}

pub(super) fn room_name(w: &World) -> f32 {
    w.folk.mine.name(Name::Room)
}

#[test]
fn a_captaincy_is_due_when_the_room_votes() {
    let (mut w, p, v) = room(12, false);
    w.today = w.dates.fall_camp.add(-120);
    let k = promise(&mut w, v[10]);
    let pr = &w.folk.promises[k];
    assert_eq!(pr.words(), "that he'd be a captain");
    let day = captain::naming_day(&w, Team::College(p)).unwrap();
    assert!(day > w.dates.fall_camp.add(7), "late in camp: {day:?}");
    assert_eq!(pr.due, day.add(captain::GRACE), "judged at the vote, with grace");
    assert!(captain::open(&w, v[0]));
    // Not a man on another team.
    let other = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    assert!(!captain::open(&w, other));
}

#[test]
fn the_vote_keeps_it_for_the_room_leader_at_no_cost() {
    let (mut w, p, v) = room(12, false);
    w.today = w.dates.fall_camp.add(-60);
    let k = promise(&mut w, v[0]);
    let (trust, name) = (w.people[v[0]].trust, room_name(&w));
    camp(&mut w, &v);
    let caps = takeover::captains_of(&w, Team::College(p));
    assert_eq!(caps.len(), 4, "the vote's four, no one named beside them");
    assert!(caps.contains(&v[0]));
    assert_eq!(w.folk.promises[k].kept, Some(true));
    assert!(w.people[v[0]].trust > trust, "a kept promise lifts his trust");
    assert!(room_name(&w) >= name, "the room voted him: nothing to resent");
}

#[test]
fn you_name_a_man_the_vote_left_out_and_the_room_notices() {
    // The same camp without the promise, to read what it cost.
    let (mut base, _, v0) = room(12, false);
    base.today = base.dates.fall_camp.add(-60);
    camp(&mut base, &v0);
    let (mut w, p, v) = room(12, false);
    w.today = w.dates.fall_camp.add(-60);
    let last = v[11];
    let k = promise(&mut w, last);
    let name = room_name(&w);
    camp(&mut w, &v);
    let caps = takeover::captains_of(&w, Team::College(p));
    assert_eq!(caps.len(), 5, "the vote's four and the man you promised");
    assert!(caps.contains(&last));
    assert_eq!(w.folk.promises[k].kept, Some(true), "your word kept");
    assert!(room_name(&w) < name - 0.05, "the room saw you pass seven men: {} -> {}", name, room_name(&w));
    // The men the room put ahead of him feel passed over.
    let base_caps = takeover::captains_of(&base, Team::College(p));
    let passed: Vec<usize> = v.iter().copied().filter(|j| !base_caps.contains(j) && *j != last).collect();
    let lost = passed.iter().filter(|&&j| w.people[j].trust < base.people[j].trust - 0.01).count();
    assert!(lost >= 2, "{lost} passed men lost trust");
    assert!(w.folk.log.iter().any(|n| n.text.contains("named him a captain")));
}

#[test]
fn a_coach_who_picks_his_own_pays_half() {
    let cost = |strict: bool| {
        let (mut w, _, v) = room(12, strict);
        w.today = w.dates.fall_camp.add(-60);
        promise(&mut w, v[11]);
        let name = room_name(&w);
        camp(&mut w, &v);
        name - room_name(&w)
    };
    let (vote, pick) = (cost(false), cost(true));
    assert!(pick > 0.0 && pick < 0.75 * vote, "picked {pick} against voted {vote}");
}

#[test]
fn with_its_setting_off_the_vote_stands_and_breaks_it() {
    let (mut w, p, v) = room(12, false);
    w.today = w.dates.fall_camp.add(-60);
    let last = v[11];
    let k = promise(&mut w, last);
    crate::world::folk::usage::set_off(&mut w, k, true).unwrap();
    let trust = w.people[last].trust;
    camp(&mut w, &v);
    assert!(!takeover::captains_of(&w, Team::College(p)).contains(&last));
    assert_eq!(w.folk.promises[k].kept, Some(false), "you broke it");
    assert!(w.people[last].trust < trust);
}

#[test]
fn a_missed_condition_releases_you() {
    let (mut w, p, v) = room(12, false);
    w.today = w.dates.fall_camp.add(-60);
    let last = v[11];
    let k = promise(&mut w, last);
    talks::set_terms(&mut w, k, Terms { cond: Cond::Grades, ..Terms::default() });
    w.people[last].cal.fall_ineligible = true;
    let trust = w.people[last].trust;
    camp(&mut w, &v);
    assert!(!takeover::captains_of(&w, Team::College(p)).contains(&last), "not named over the vote");
    assert_eq!(w.folk.promises[k].kept, Some(true));
    assert!(w.folk.promises[k].released);
    assert!(w.people[last].trust >= trust, "no cost for his own miss");
}

#[test]
fn he_believes_it_by_where_he_stands_in_the_room() {
    let (mut w, _, v) = room(12, false);
    let lead = captain::likely(&w, v[0]);
    let last = captain::likely(&w, v[11]);
    assert!(lead >= 0.9 && last <= 0.5, "leader {lead}, last {last}");
    // A first-year can't be voted at college.
    w.people[v[5]].college_seasons = 0;
    w.people[v[5]].class_of = crate::world::eligibility::next_season(&w);
    w.people[v[5]].roads.away_years = 0;
    assert!(captain::likely(&w, v[5]) <= 0.35 + 1e-9);
    // Under a coach who picks his own, the coach can give it.
    let (w, _, v) = room(12, true);
    assert!(captain::likely(&w, v[11]) >= 0.9);
}

#[test]
fn a_typed_captain_promise_lands_as_one() {
    let (mut w, _, v) = room(12, false);
    let him = id(&w, v[3]);
    let read = scene::PromiseRead { kind: "captain".into(), ..Default::default() };
    talks::typed_promise(&mut w, 0, him, &read);
    let p = w.folk.promises.last().unwrap();
    assert_eq!((p.to, p.kind), (PromiseTo::Player(him), PromiseKind::Captain));
    assert!(p.belief > 0.0);
}

#[test]
fn the_room_names_men_who_play_the_season() {
    let (mut w, p, v) = room(10, false);
    let today = w.dates.fall_camp;
    // The room's four best: short at the spring check, sitting out a
    // transfer year, out hurt for the season, and two weeks hurt.
    w.people[v[0]].cal.spring_ineligible = true;
    w.people[v[1]].cal.transfer_sit = true;
    let (long, short) = (id(&w, v[2]), id(&w, v[3]));
    w.training.others_hurt.insert(long, (today.add(250), None));
    w.training.others_hurt.insert(short, (today.add(14), None));
    camp(&mut w, &v);
    let caps = takeover::captains_of(&w, Team::College(p));
    assert_eq!(caps.len(), 4);
    for i in &v[..3] {
        assert!(!caps.contains(i), "a man who can't play was named");
    }
    assert!(caps.contains(&v[3]), "a two-week injury keeps nobody off");
}

#[test]
fn a_promised_man_who_cant_play_is_named_by_you() {
    let (mut w, p, v) = room(10, false);
    w.today = w.dates.fall_camp.add(-120);
    let k = promise(&mut w, v[0]);
    w.people[v[0]].cal.spring_ineligible = true;
    camp(&mut w, &v);
    let caps = takeover::captains_of(&w, Team::College(p));
    assert_eq!(caps.len(), 5, "beside the four the room voted");
    assert!(caps.contains(&v[0]));
    assert_eq!(w.folk.promises[k].kept, Some(true));
}

#[test]
fn the_vote_waits_for_the_end_of_camp() {
    let (mut w, p, v) = room(12, false);
    // Two of last year's captains are back.
    w.programs[p].captains = vec![v[9], v[10]];
    w.programs[p].captains_for = w.year - 1;
    camp_opens(&mut w, &v);
    let mut d = w.today;
    let day = captain::naming_day(&w, Team::College(p)).unwrap();
    // The room's first man is lost for the season in camp's second week.
    let him = id(&w, v[0]);
    w.training.others_hurt.insert(him, (d.add(250), None));
    while d.add(1) < day {
        d = d.add(1);
        w.today = d;
        captain::day(&mut w, d);
        assert_eq!(w.programs[p].captains, [v[9], v[10]], "last year's men hold the room through camp");
        assert!(!captain::named_this_year(&w, Team::College(p)));
    }
    vote(&mut w);
    let caps = &w.programs[p].captains;
    assert_eq!(caps.len(), 4);
    assert!(!caps.contains(&v[0]), "hurt in camp, so the room never named him");
    assert!(caps.contains(&v[1]));
    assert!(captain::named_this_year(&w, Team::College(p)));
    let told: Vec<_> = w.calendar.all().filter(|e| e.rule == "people: captains").collect();
    assert_eq!(told.len(), 1, "you hear who was named");
    assert!(told[0].text.contains(&w.people[v[1]].name), "{}", told[0].text);
    // Once a year.
    let named = caps.clone();
    w.today = day.add(1);
    captain::day(&mut w, day.add(1));
    assert_eq!(w.programs[p].captains, named);
}

#[test]
fn every_team_votes_with_camp_behind_it() {
    let mut w = seat("college");
    w.college = Some(crate::world::college::new_season(&w));
    let mut first = std::collections::HashMap::new();
    for g in &w.college.as_ref().unwrap().games {
        for t in [g.home, g.away] {
            let d = first.entry(t).or_insert(g.date);
            *d = g.date.min(*d);
        }
    }
    assert!(first.len() > 100);
    for (&t, &opener) in &first {
        let day = captain::naming_day(&w, Team::College(t)).unwrap();
        assert!(day > w.dates.fall_camp, "{t}");
        assert!(
            day == w.dates.fall_camp.add(1) || day.weekday() == Weekday::Mon && (7..=13).contains(&day.days_to(opener)),
            "program {t}: {day:?} for {opener:?}"
        );
    }
    for y in 2024..2030 {
        w.dates = crate::calendar::YearDates::new(y);
        let day = captain::naming_day(&w, Team::Nfl(0)).unwrap();
        assert!(day > w.dates.cutdown.date && day < w.dates.nfl_kickoff, "{y}: {day:?}");
        assert_eq!(day.weekday(), Weekday::Mon, "{y}");
    }
}

#[test]
fn a_career_saved_in_camp_keeps_the_captains_it_named() {
    // Camp has opened and an older version's room voted that day.
    for voted in [true, false] {
        let (mut w, p, v) = room(12, false);
        w.programs[p].captains = vec![v[8], v[9], v[10], v[11]];
        assert_eq!(w.programs[p].captains_for, 0, "a file from before");
        w.college = Some(crate::world::college::new_season(&w));
        w.college.as_mut().unwrap().started = voted;
        w.today = w.dates.fall_camp.add(if voted { 3 } else { -3 });
        captain::after_load(&mut w);
        assert_eq!(captain::named_this_year(&w, Team::College(p)), voted);
        let old = w.programs[p].captains.clone();
        vote(&mut w);
        assert_eq!(w.programs[p].captains == old, voted, "one vote a year");
    }
}

#[test]
fn a_promise_due_before_the_vote_waits_for_it() {
    let (mut w, p, v) = room(12, false);
    w.today = w.dates.fall_camp.add(-60);
    let k = promise(&mut w, v[0]);
    // Due as an older version had it: camp's first day and its grace.
    let old = w.dates.fall_camp.add(captain::GRACE);
    w.folk.promises[k].due = old;
    camp_opens(&mut w, &v);
    let first = w.dates.fall_camp;
    captain::day(&mut w, first);
    let day = captain::naming_day(&w, Team::College(p)).unwrap();
    assert_eq!(w.folk.promises[k].due, day.add(captain::GRACE));
    vote(&mut w);
    assert_eq!(w.folk.promises[k].kept, Some(true));
}
