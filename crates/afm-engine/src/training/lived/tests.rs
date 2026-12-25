//! The six ratings that no drill moves.

use super::*;
use crate::development::{SeasonContext, develop_season};
use crate::open_learning::lived;
use crate::player::{Level, PlayingTime, ProspectOptions, generate_prospect};
use crate::rng::Rng;
use crate::roots::{Road, start};
use crate::tests::legacy;
use crate::training::sports::Sports;
use crate::world::background::Bloodline;

fn boy(id: u32) -> Player {
    let mut rng = Rng::new(format!("lived-{id}"));
    let mut p = generate_prospect(&mut rng, ProspectOptions { id: Some(id), ..Default::default() });
    start(&mut p, 0.0, Bloodline::None, Sports::default(), Road::Football);
    p
}

fn six() -> impl Iterator<Item = Attr> {
    Attr::ALL.into_iter().filter(|&a| lived(a))
}

fn year(p: &mut Player, level: Level, role: PlayingTime) {
    let seed = format!("lived-year-{}-{}", p.id, p.age);
    develop_season(p, &SeasonContext::new(level, 14.0, role), &mut Rng::new(seed));
}

/// What a whole year adds to him with these things around him, spread over
/// the weeks his growth lands in.
fn week_of(p: &Player, days: Days) -> Player {
    let mut p = p.clone();
    let g = p.train.ctx(&p.personality, None, None);
    week(&mut p, &g, 19, &days);
    p
}

fn whole_year(around: Around) -> Days {
    Days { passed: [1.0; 7], worked: [1.0; 7], own: 1.0, around }
}

/// Cain, 2026-12-24: "They move as far as today: 5 to 9 points from 15 to
/// 22 for a typical man, Discipline about 15." A man of the typical program
/// here, and the higher he plays the further they go.
#[test]
fn the_six_go_as_far_as_they_did() {
    let road = |college| {
        let mut moved = std::collections::BTreeMap::<Attr, f64>::new();
        let men = 200;
        for id in 0..men {
            let mut p = boy(id);
            year(&mut p, Level::HS, PlayingTime::Backup);
            let at15 = p.attributes;
            for age in 15..22 {
                let level = if age < 18 { Level::HS } else { college };
                let role = if age % 4 < 2 { PlayingTime::Rotation } else { PlayingTime::Backup };
                year(&mut p, level, role);
            }
            for a in six() {
                *moved.entry(a).or_default() += (p.attributes.get(a) - at15.get(a)) / f64::from(men);
            }
        }
        moved
    };
    let (typical, major) = (road(Level::FCS), road(Level::FBS));
    println!("{typical:?}\n{major:?}");
    for (a, points) in &typical {
        let near = if *a == Attr::Discipline { 13.0..17.0 } else { 5.0..10.0 };
        assert!(near.contains(points), "{a:?} moved {points:.1}");
        assert!(major[a] > *points, "{a:?}");
    }
}

#[test]
fn a_week_reads_what_stands_around_him() {
    let p = {
        let mut p = boy(1);
        year(&mut p, Level::HS, PlayingTime::Backup);
        p
    };
    let after = |around| week_of(&p, whole_year(around)).attributes;
    let usual = after(Around::default());
    let one = |around, a: Attr| {
        let there = after(around);
        for other in six().filter(|&x| x != a) {
            assert_eq!(there.get(other), usual.get(other), "{a:?} moves alone");
        }
        there.get(a) - usual.get(a)
    };
    let d = Around::default;
    assert!(one(Around { led: 1.0, ..d() }, Attr::Motor) > 0.0);
    assert!(one(Around { fight: 0.9, ..d() }, Attr::Competitiveness) > 0.0);
    assert!(one(Around { passed: true, ..d() }, Attr::Competitiveness) > 0.0);
    assert!(one(Around { firm: 1.4, ..d() }, Attr::Discipline) > 0.0);
    assert!(one(Around { firm: 0.6, ..d() }, Attr::Discipline) < 0.0);
    // Pads and the weight room, not time alone; and nothing fades.
    let rest = week_of(&p, Days { worked: [0.0; 7], ..whole_year(d()) }).attributes;
    for a in six() {
        assert!(rest.get(a) >= p.attributes.get(a), "{a:?} fades");
    }
    assert_eq!(rest.get(Attr::Physicality), p.attributes.get(Attr::Physicality));
    assert_eq!(rest.get(Attr::Motor), p.attributes.get(Attr::Motor));
}

#[test]
fn a_game_teaches_by_what_happened_in_it() {
    let p = {
        let mut p = boy(2);
        year(&mut p, Level::HS, PlayingTime::Starter);
        p
    };
    let after = |g: Played| {
        let mut p = p.clone();
        game(&mut p, g);
        p.attributes
    };
    let plain = after(Played { share: 0.1, ..Default::default() });
    let moved = |g: Played, a: Attr| after(Played { share: 0.1, ..g }).get(a) - plain.get(a);
    assert!(plain.get(Attr::Toughness) > p.attributes.get(Attr::Toughness));
    assert_eq!(plain.get(Attr::Composure), p.attributes.get(Attr::Composure));
    // A close fourth quarter, and the first ones teach the most.
    let first = moved(Played { pressure: 20.0, ..Default::default() }, Attr::Composure);
    let later = moved(Played { pressure: 20.0, before: 60.0, ..Default::default() }, Attr::Composure);
    assert!(first > 1.5 * later && later > 0.0, "{first} {later}");
    assert!(moved(Played { hurt: true, ..Default::default() }, Attr::Toughness) > 0.0);
    // A flag let go makes the next one likelier; a benching teaches.
    let flag = |answer| moved(Played { flags: 1, answer, ..Default::default() }, Attr::Discipline);
    assert!(flag(0) < 0.0 && flag(1) > 0.0 && flag(3) > flag(1));
}

#[test]
fn your_ruling_teaches_only_in_an_open_career() {
    let mut open = boy(3);
    year(&mut open, Level::HS, PlayingTime::Backup);
    let mut standard = open.clone();
    standard.learning = None;
    let before = open.attributes.get(Attr::Discipline);
    ruled(&mut standard, 3);
    assert_eq!(standard.attributes.get(Attr::Discipline), before);
    // A talk teaches a little, sitting out a game more.
    let mut talk = open.clone();
    ruled(&mut talk, 0);
    ruled(&mut open, 3);
    let (talk, sat) = (talk.attributes.get(Attr::Discipline), open.attributes.get(Attr::Discipline));
    assert!(before < talk && talk < sat);
}

/// Coming back from a long injury makes a man tougher; a second big one
/// takes some of it.
#[test]
fn the_training_room_on_monday() {
    use crate::game::sim::InjuryKind;
    use crate::training::seat::Healing;
    let mut w = legacy::seat("nfl");
    let d = w.today;
    let roster = w.training_team().unwrap().roster;
    let ids: Vec<u32> = roster.iter().take(4).map(|&i| w.people[i].player.id).collect();
    let tough = |w: &World| -> Vec<f64> {
        roster.iter().take(4).map(|&i| w.people[i].player.attributes.get(Attr::Toughness)).collect()
    };
    w.training.healing.clear();
    let mut hurt = |id: u32, from: i32, back: i32| {
        let h = Healing { kind: InjuryKind::Knee, from: d.add(from), back: d.add(back), again: false };
        w.training.healing.insert(id, h);
    };
    hurt(ids[0], -60, -2);
    hurt(ids[1], -10, -2);
    hurt(ids[2], -3, 90);
    hurt(ids[3], -3, 90);
    for (k, &i) in roster.iter().take(4).enumerate() {
        let p = &mut w.people[i].player;
        p.learning.get_or_insert_default();
        year(p, Level::NFL, PlayingTime::Rotation);
        p.attributes.set(Attr::Toughness, 50.0);
        for row in &mut p.history {
            row.events = Default::default();
        }
        if k == 3 {
            p.history.last_mut().unwrap().events.add(DevelopmentEvent::MajorInjury);
        }
    }
    training_room(&mut w, d);
    let now = tough(&w);
    assert!(now[0] > 50.0, "{now:?}");
    assert_eq!((now[1], now[2]), (50.0, 50.0));
    assert!(now[3] < 50.0, "{now:?}");
    // Each once: next Monday nothing is new.
    w.training.healing.values_mut().for_each(|h| *h = Healing { from: h.from.add(-7), back: h.back.add(-7), ..*h });
    training_room(&mut w, d);
    assert_eq!(tough(&w), now);
}
