//! College careers an injury ends (`world/career_end.rs`).

use crate::calendar::Weekday;
use crate::game::sim::InjuryKind;
use crate::player::PlayingTime;
use crate::world::career_end::{self, Case, Pending, chance};
use crate::world::yours::Weight;
use crate::world::{Stage, World, counts};

use super::legacy;

/// A Monday at your FBS school, and a returning man on scholarship there.
fn world() -> (World, usize, usize) {
    let mut w = legacy::seat("scholarship");
    while w.today.weekday() != Weekday::Mon {
        w.today = w.today.add(1);
    }
    let j = w.seat.and_then(|s| s.program).unwrap();
    let i = *w.programs[j]
        .roster
        .iter()
        .find(|&&i| {
            let p = &w.people[i];
            p.stage == Stage::College && !p.walk_on && !crate::world::eligibility::out_of_eligibility(&w, p)
        })
        .unwrap();
    (w, j, i)
}

fn case(kind: InjuryKind, weeks: f64) -> Case {
    Case { kind, weeks, heads: 0, again: false, majors: 0, role: Some(PlayingTime::Rotation), love: 10.0 }
}

fn verdict(w: &World, i: usize, kind: InjuryKind) -> Pending {
    Pending { id: w.people[i].player.id, kind, day: w.today, doctors: true, heads: 0, again: false }
}

#[test]
fn a_starter_comes_back_from_the_knee_more_often_and_heads_add_up() {
    let acl = case(InjuryKind::Acl, 42.0);
    let by = |role| chance(&Case { role: Some(role), ..acl });
    let (starter, spare) = (by(PlayingTime::Starter), by(PlayingTime::Redshirt));
    assert!((0.02..0.05).contains(&starter), "a starter {starter:.3}");
    assert!((0.10..0.22).contains(&spare), "a man who doesn't play {spare:.3}");
    assert!(chance(&Case { again: true, majors: 1, ..acl }) > 2.0 * chance(&acl), "a second torn ACL");
    assert!(chance(&Case { love: 18.0, ..acl }) < chance(&acl), "he loves the game");

    // An operation on a shoulder ends a career a little less often than one
    // on an ACL, and one that heals on its own seldom does.
    let shoulder = |weeks| chance(&case(InjuryKind::Shoulder, weeks));
    let torn = chance(&acl);
    assert!((0.5 * torn..torn).contains(&shoulder(22.0)), "{:.3} against {torn:.3}", shoulder(22.0));
    assert!(shoulder(5.0) < 0.3 * shoulder(22.0) && shoulder(32.0) < 2.0 * shoulder(22.0));

    let head = case(InjuryKind::Concussion, 1.3);
    let after = |heads| chance(&Case { heads, ..head });
    assert!(after(0) < 0.015 && after(2) > 0.04 && after(3) > after(2), "{:.3} {:.3}", after(0), after(2));
    assert_eq!(chance(&case(InjuryKind::Bruise, 1.0)), 0.0);
    assert_eq!(chance(&case(InjuryKind::AnkleSprain, 3.0)), 0.0);
}

/// Before the roster is handed in his place opens at once, and everything he
/// held goes with him; you hear from your trainers.
#[test]
fn his_career_ends_and_his_place_opens() {
    let (mut w, j, i) = world();
    let (season, id) = (w.dates.season, w.people[i].player.id);
    let before = counts::places_used(&w, j, season).used;
    let x = verdict(&w, i, InjuryKind::Neck);
    w.training.ends.pending.push(x);
    let d = w.today;
    career_end::monday(&mut w, d);
    assert_eq!(w.people[i].stage, Stage::Done);
    assert!(!w.programs[j].roster.contains(&i) && w.people[i].cal.nil_deal.is_none());
    assert!(w.training.ends.pending.is_empty());
    let e = *career_end::ended(&w, id).unwrap();
    assert_eq!(e.why(), "the doctors won't clear him to play again after a neck injury");
    let note = format!("{:?}", w.people[i].notes.last().unwrap());
    assert!(note.contains("An injury ended his career at") && note.contains("keeps his scholarship"), "{note}");
    assert_eq!(counts::places_used(&w, j, season).used, before - 1);
    let news = w.career.as_ref().unwrap().yours.news.iter().find(|n| n.key == format!("out:{id}")).unwrap();
    assert!(news.weight == Weight::Letter && news.letter.as_ref().unwrap().body[1].ends_with("is open."));
}

/// Once the roster is handed in his place is his for the season and opens
/// with the next one; a man already off the count frees nothing more.
#[test]
fn a_place_held_for_the_season_opens_the_next_one() {
    for exempt in [false, true] {
        let (mut w, j, i) = world();
        let (season, id) = (w.dates.season, w.people[i].player.id);
        w.programs[j].submitted = crate::world::program::Submitted {
            season,
            exempt: if exempt { vec![id] } else { Vec::new() },
            ..Default::default()
        };
        let before = counts::places_used(&w, j, season).used;
        let x = verdict(&w, i, InjuryKind::Acl);
        w.training.ends.pending.push(x);
        let d = w.today;
        career_end::monday(&mut w, d);
        assert_eq!(w.people[i].stage, Stage::Done);
        let after = counts::places_used(&w, j, season).used;
        if exempt {
            assert!(after < before || w.programs[j].submitted.held.is_empty());
        } else {
            assert_eq!(after, before, "his place is held");
            // The Roster count page names him, and its lines still add up.
            w.today = w.dates.fall_camp.add(20);
            let r = crate::world::under_limit::read(&w, j);
            let sum =
                r.lines.iter().fold(r.on as i64, |n, l| if l.part.comes() { n + l.n as i64 } else { n - l.n as i64 });
            assert!(r.places.season != season || sum == r.places.used as i64, "{sum} {:?}", r.places);
            assert_eq!(counts::places_used(&w, j, season + 1).used, before - 1);
        }
    }
}

/// A man in the portal, or one who has declared, isn't stopped on the way.
#[test]
fn a_verdict_waits_for_a_man_on_the_move() {
    let (mut w, _, i) = world();
    w.people[i].cal.declare_plan = Some(true);
    let x = verdict(&w, i, InjuryKind::Acl);
    w.training.ends.pending.push(x);
    let d = w.today;
    career_end::monday(&mut w, d);
    assert_eq!((w.people[i].stage, w.training.ends.pending.len()), (Stage::College, 1));
    w.people[i].cal.declare_plan = None;
    career_end::monday(&mut w, d.add(7));
    assert_eq!((w.people[i].stage, w.training.ends.pending.len()), (Stage::Done, 0));
}

/// The week's injuries are weighed once each, a man who draws the end stays
/// out until it is settled, and high school concussions count too.
#[test]
fn the_weeks_injuries_are_weighed_once() {
    let (mut w, _, i) = world();
    w.add_class_aged(17);
    let kid = (0..w.people.len()).rfind(|&k| w.people[k].stage == Stage::HighSchool).unwrap();
    let kid = w.people[kid].player.id;
    let d = w.today;
    w.training.log_hurt(kid, InjuryKind::Concussion, 10, d.add(-3));
    let men: Vec<usize> = w.programs.iter().flat_map(|p| p.roster.clone()).filter(|&k| k != i).collect();
    for &k in &men {
        let id = w.people[k].player.id;
        w.training.ends.heads.insert(id, 4);
        w.training.log_hurt(id, InjuryKind::Concussion, 14, d.add(-2));
    }
    career_end::monday(&mut w, d);
    assert_eq!(w.training.ends.heads.get(&kid), Some(&1));
    let pending = w.training.ends.pending.clone();
    let share = pending.len() as f64 / men.len() as f64;
    assert!((0.15..0.50).contains(&share), "{share:.2} of men on a fifth concussion");
    for x in &pending {
        assert!(x.heads == 5 && x.day >= d.add(12) && x.day <= d.add(54));
        assert!(w.training.back_on(x.id, d).is_some_and(|b| b > x.day), "out until it is settled");
    }
    career_end::monday(&mut w, d.add(7));
    assert_eq!(w.training.ends.pending, pending, "weighed once");
}
