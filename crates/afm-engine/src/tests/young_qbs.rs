//! A standard career's quarterbacks (`docs/trials/first-round-quarterbacks.md`):
//! their years go as real ones' do (`data/real-world/qb_careers.json`), and a
//! club starts the man it drafted to start until he has shown what he is. An
//! open career keeps its own rules.

use super::fill_in::{club, starts};
use super::mean;
use crate::attributes::Attr;
use crate::development::{SeasonContext, USUAL_PRO_ETHIC, develop_season, usual_decline_age};
use crate::player::{Level, PlayingTime, ProspectOptions, generate_prospect};
use crate::positions::Position;
use crate::rng::Rng;
use crate::world::World;
use crate::world::pro::{self, ProSeason, games};

/// Starters from 14 to 40: a jump in the first pro season, level from the
/// third to 33, and a clear fall after it that doesn't end anybody at once.
#[test]
fn quarterbacks_grow_and_fade_as_real_ones_do() {
    let mut rng = Rng::new("young-qbs");
    let men: Vec<Vec<f64>> = (1..=600)
        .map(|id| {
            let who = ProspectOptions { id: Some(id), position: Some(Position::QB), ..Default::default() };
            let mut p = generate_prospect(&mut rng, who);
            let mut by = Vec::new();
            while p.age < 41 {
                let level = match p.age {
                    ..18 => Level::HS,
                    18..22 => Level::FBS,
                    _ => Level::NFL,
                };
                if level == Level::NFL {
                    // The men who get this far work as pros do.
                    p.personality.work_ethic = USUAL_PRO_ETHIC;
                    by.push(p.overall());
                }
                develop_season(&mut p, &SeasonContext::new(level, 12.0, PlayingTime::Starter), &mut rng);
            }
            by
        })
        .collect();
    // His overall as the season he is `age` opens.
    let at = |age: usize| mean(&men.iter().map(|m| m[age - 22]).collect::<Vec<_>>());
    for age in 22..=40 {
        println!("{age}: {:.2}", at(age));
    }
    let gain = |a: usize, b: usize| at(b) - at(a);
    assert!(gain(22, 24) > 3.0, "the first two seasons teach most: {:.2}", gain(22, 24));
    assert!(gain(22, 23) > gain(23, 24) && gain(23, 24) > gain(24, 25), "each less than the one before");
    assert!(gain(25, 32).abs() < 1.5, "level from 25 to 32: {:.2}", gain(25, 32));
    assert!((-6.0..-1.0).contains(&gain(33, 36)), "he goes from 34: {:.2}", gain(33, 36));
    assert!(gain(38, 39) > 1.6 * gain(36, 37), "the fall levels off");
}

#[test]
fn an_open_career_keeps_its_ages() {
    let of = |open| usual_decline_age(Position::QB, Attr::ShortAccuracy, open);
    assert_eq!((of(true), of(false)), (39.0, 34.0));
    assert_eq!(
        usual_decline_age(Position::WR, Attr::RouteRunning, true),
        usual_decline_age(Position::WR, Attr::RouteRunning, false)
    );
}

/// Cain, 2026-12-30 (`docs/trials/gen2-fine-tuning-2.md`): four spots of an
/// open career fade earlier than they did, craft and body alike. The rest,
/// and every spot of a standard career, keep their years.
#[test]
fn an_open_careers_big_men_and_corners_fade_earlier() {
    for (pos, open, standard) in [
        (Position::OT, -1.5, 0.5),
        (Position::IOL, -1.5, 0.5),
        (Position::TE, -0.5, 0.5),
        (Position::CB, -1.5, -0.5),
        (Position::S, -0.5, -0.5),
        (Position::WR, 0.0, 0.0),
        (Position::LB, 0.0, 0.0),
        (Position::DT, 0.5, 0.5),
    ] {
        for a in [Attr::Speed, Attr::Strength, Attr::HandUse, Attr::RouteRunning] {
            let of = |open| usual_decline_age(pos, a, open) - a.profile().decline_age;
            assert_eq!((of(true), of(false)), (open, standard), "{pos:?} {a:?}");
        }
    }
}

/// The club's quarterbacks in their first season, the veteran `ahead` points
/// better, and the young man picked at `pick` by the club: `(club, vet, him)`.
fn room(ahead: f64, pick: u32) -> (World, usize, usize, usize) {
    let (mut w, t, vet, him) = club(false, Position::QB);
    let year = w.year;
    for i in [vet, him] {
        let c = w.people[i].pro.as_mut().unwrap();
        c.seasons.clear();
        c.first_year = year;
        c.draft = None;
        w.people[i].player.age = 24;
        w.people[i].player.train = Default::default();
    }
    w.people[him].player.attributes = w.people[vet].player.attributes;
    while w.people[vet].player.overall() - w.people[him].player.overall() < ahead {
        let skills = &mut w.people[him].player.attributes;
        for a in Attr::ALL {
            skills.set(a, skills.get(a) - 0.25);
        }
    }
    w.people[him].pro.as_mut().unwrap().draft = Some((year, 1 + pick / 33, pick, t));
    (w, t, vet, him)
}

fn play(w: &mut World, i: usize, snaps: u32) {
    let year = w.year;
    w.people[i].pro.as_mut().unwrap().seasons.push(ProSeason { year, snaps: [snaps, 0, 0], ..Default::default() });
}

#[test]
fn a_club_believes_in_the_quarterback_it_drafted_until_he_plays() {
    let (mut w, t, _, him) = room(5.0, 1);
    let held = |w: &World| pro::held_for(w, t, him);
    let first = held(&w);
    // Another club's pick is only what he is.
    w.people[him].pro.as_mut().unwrap().draft = Some((w.year, 1, 1, t + 1));
    let plain = held(&w);
    assert!(plain < first);
    let mut last = first;
    for pick in [20, 40, 250] {
        w.people[him].pro.as_mut().unwrap().draft = Some((w.year, 1, pick, t));
        let now = held(&w);
        // Nobody is held for less than he is.
        assert!(now < last && now >= plain, "pick {pick}: {now} after {last}, plain {plain}");
        last = now;
    }
    assert!(last - plain < 0.3 * (first - plain), "a last-rounder is little more than what he is: {last}, {plain}");
    // A season as the starter proves half of him, two seasons two
    // thirds, and a year on the bench only a little.
    w.people[him].pro.as_mut().unwrap().draft = Some((w.year, 1, 1, t));
    let left = |w: &World| (pro::trust(w, him) * 100.0).round();
    assert_eq!(left(&w), 100.0);
    play(&mut w, him, 1000);
    assert_eq!(left(&w), 50.0);
    assert!(held(&w) < first && held(&w) > plain);
    let season = |w: &mut World, snaps: u32, ago: i32| {
        let year = w.year - ago;
        let s = &mut w.people[him].pro.as_mut().unwrap().seasons[0];
        (s.snaps[0], s.year) = (snaps, year);
    };
    season(&mut w, 2000, 0);
    assert_eq!(left(&w), 33.0);
    season(&mut w, 0, 1);
    assert_eq!(left(&w), 80.0);
}

/// A club that used a first-round pick on a quarterback goes by that plan for
/// the next two drafts, and drafts like everyone else from the third.
#[test]
fn a_club_keeps_to_the_quarterback_it_took_in_round_one() {
    let (mut w, t, _, him) = room(20.0, 20);
    let mut plan = |ago: i32, round: u32, club: usize| {
        let year = w.year - i32::from(w.today <= w.dates.draft[2].date) + 1 - ago;
        w.people[him].pro.as_mut().unwrap().draft = Some((year, round, 20, club));
        crate::world::recruiting::franchise_qb(&w, t)
    };
    assert_eq!([1, 2, 3].map(|ago| plan(ago, 1, t)), [true, true, false]);
    assert!(!plan(1, 2, t), "a second-rounder is no such plan");
    assert!(!plan(1, 1, t + 1), "nor is another club's man");
}

#[test]
fn a_first_pick_starts_over_a_better_man_and_a_late_one_waits() {
    let (mut w, t, vet, him) = room(6.0, 250);
    pro::order_depth(&mut w, t);
    assert!(starts(&w, t, vet), "a seventh-rounder is only what he is");
    w.people[him].pro.as_mut().unwrap().draft = Some((w.year, 1, 1, t));
    // A star keeps his job in front of any rookie.
    let usual = w.people[vet].player.attributes;
    for a in Attr::ALL {
        w.people[vet].player.attributes.set(a, 97.0);
    }
    pro::order_depth(&mut w, t);
    assert!(starts(&w, t, vet), "a star keeps it");
    w.people[vet].player.attributes = usual;
    pro::order_depth(&mut w, t);
    assert!(starts(&w, t, him), "the job is what they drafted him for");
    let id = w.people[him].player.id;
    let side = games::game_side(&w, t).unwrap();
    let p = side.team.players.iter().find(|p| p.id == id).unwrap();
    // As the depth chart reads him: a coach's scheme moves how he plays in it,
    // never his place (`ten::field`).
    let seen = p.overall_at(Position::QB) + p.impression;
    assert!((seen - w.people[him].player.overall() - pro::held_for(&w, t, him)).abs() < 1e-9);
}

/// Last season's starter has a head start on anyone but the man his club has
/// just taken in round one to follow him.
#[test]
fn the_old_starter_has_no_head_start_on_the_man_drafted_to_follow_him() {
    let (mut w, t, vet, him) = room(3.0, 20);
    let drafted = w.year - i32::from(w.today <= w.dates.draft[2].date);
    let last = ProSeason { year: w.year, starts: 12, ..Default::default() };
    w.people[vet].pro.as_mut().unwrap().seasons.push(last);
    // His season started here against the same one started elsewhere.
    let mut edge = |round: u32| {
        w.people[him].pro.as_mut().unwrap().draft = Some((drafted, round, 20, t));
        let [here, away] = [t, t + 1].map(|club| {
            w.people[vet].pro.as_mut().unwrap().seasons[0].team = Some(club);
            pro::held_for(&w, t, vet)
        });
        here - away
    };
    assert!((edge(2) - 3.0).abs() < 1e-9, "last season's starter");
    assert!(edge(1).abs() < 1e-9, "the club has drafted the next one");
}
