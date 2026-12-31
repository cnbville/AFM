//! An undrafted man in an open career (`docs/trials/undrafted-breakouts.md`):
//! he starts behind the men the clubs picked, his snaps and his years clear
//! it, and what a club holds its men for decides who starts on the field. A
//! standard career reads the same but for the draft
//! (`docs/trials/old-backups.md`).

use super::fill_in::{club, starts};
use crate::attributes::Attr;
use crate::positions::Position;
use crate::world::World;
use crate::world::pro::{self, ProSeason, games};

/// What the club holds him for.
fn held(w: &World, t: usize, i: usize) -> f64 {
    w.people[i].player.overall() + pro::held_for(w, t, i)
}

fn picked(w: &mut World, i: usize, round: Option<u32>) {
    let year = w.year;
    w.people[i].pro.as_mut().unwrap().draft = round.map(|r| (year, r, r * 32, 0));
}

fn season(w: &mut World, i: usize, ago: i32, snaps: u32) {
    let year = w.year - ago;
    w.people[i].pro.as_mut().unwrap().seasons.push(ProSeason { year, snaps: [0, snaps, 0], ..Default::default() });
}

/// Trains him until the club holds him for `to`.
fn lift(w: &mut World, t: usize, i: usize, to: f64) {
    while held(w, t, i) < to {
        let skills = &mut w.people[i].player.attributes;
        for a in Attr::ALL {
            skills.set(a, (skills.get(a) + 0.5).min(99.0));
        }
    }
}

/// The club's other corners all as good as the best of them, and him a point
/// over them.
fn best_by_a_point(w: &mut World, t: usize, him: usize) {
    let others = w.clubs[t].roster.iter().copied();
    let others: Vec<usize> = others.filter(|&i| i != him && w.people[i].player.position == Position::CB).collect();
    let best = others.iter().map(|&i| held(w, t, i)).fold(f64::MIN, f64::max);
    for i in others {
        lift(w, t, i, best);
    }
    lift(w, t, him, best + 1.0);
}

/// A club's corners in an open career, all in their first season and all
/// first-round picks, one of them the best by a point: `(club, him)`.
fn corners() -> (World, usize, usize) {
    let (mut w, t, _, him) = club(false, Position::CB);
    w.start_open_development();
    let all = w.clubs[t].roster.iter().copied();
    let men: Vec<usize> = all.filter(|&i| w.people[i].player.position == Position::CB).collect();
    for &i in &men {
        w.people[i].pro.as_mut().unwrap().seasons.clear();
        w.people[i].player.train = Default::default();
        picked(&mut w, i, Some(1));
    }
    best_by_a_point(&mut w, t, him);
    (w, t, him)
}

#[test]
fn an_undrafted_man_starts_behind_and_catches_up() {
    let (mut w, t, him) = corners();
    let first = pro::held_for(&w, t, him);
    let behind = |w: &World| first - pro::held_for(w, t, him);
    let mut last = 0.0;
    for round in [Some(2), Some(4), Some(7), None] {
        picked(&mut w, him, round);
        assert!(behind(&w) > last, "{round:?} {}", behind(&w));
        last = behind(&w);
    }
    assert!((last - 5.0).abs() < 1e-9, "{last}");
    // Half a season of snaps clears half of it. Read against the same line
    // with a first-round pick's papers: a season of tape narrows the read.
    let gap = |w: &mut World| {
        picked(w, him, Some(1));
        let as_first = pro::held_for(w, t, him);
        picked(w, him, None);
        as_first - pro::held_for(w, t, him)
    };
    season(&mut w, him, 0, 450);
    assert!((gap(&mut w) - 2.5).abs() < 1e-9);
    // A season behind him counts by itself, and nobody is ever ahead for it.
    season(&mut w, him, 1, 0);
    assert!((gap(&mut w) - 1.25).abs() < 1e-9);
    season(&mut w, him, 2, 900);
    assert!(gap(&mut w).abs() < 1e-9);
}

#[test]
fn what_a_club_holds_its_men_for_decides_who_plays() {
    let (mut w, t, him) = corners();
    pro::order_depth(&mut w, t);
    assert!(starts(&w, t, him), "the best corner the club has");
    picked(&mut w, him, None);
    pro::order_depth(&mut w, t);
    assert!(!starts(&w, t, him), "nobody has seen him do it");
    let id = w.people[him].player.id;
    let side = games::game_side(&w, t).unwrap();
    if let Some(p) = side.team.players.iter().find(|p| p.id == id) {
        assert!((p.impression - pro::held_for(&w, t, him)).abs() < 1e-9);
    }
    // A season's snaps later he has the job.
    season(&mut w, him, 0, 900);
    best_by_a_point(&mut w, t, him);
    pro::order_depth(&mut w, t);
    assert!(starts(&w, t, him));
}

#[test]
fn a_standard_career_reads_the_job_and_the_years_not_the_draft() {
    let (mut w, t, _, him) = club(false, Position::CB);
    let p = &mut w.people[him];
    p.player.age = 26;
    p.pro.as_mut().unwrap().seasons.clear();
    season(&mut w, him, 1, 0);
    let new = pro::held_for(&w, t, him);
    picked(&mut w, him, None);
    assert_eq!(pro::held_for(&w, t, him), new, "undrafted or not");
    // Last season's starter here is a step ahead of the man who wants his job.
    let last = &mut w.people[him].pro.as_mut().unwrap().seasons[0];
    (last.team, last.starts) = (Some(t), 12);
    let job = pro::held_for(&w, t, him) - new;
    assert!((job - 1.5).abs() < 1e-9, "{job}");
    // His years count against him, and what the club makes of him goes into the game.
    w.people[him].player.age = 34;
    assert!(pro::held_for(&w, t, him) < new - 2.0, "four years past 30");
    let id = w.people[him].player.id;
    let side = games::game_side(&w, t).unwrap();
    let p = side.team.players.iter().find(|p| p.id == id).expect("he dresses");
    let trained = crate::training::impression(&w.people[him].player.train);
    assert!((p.impression - trained - pro::held_for(&w, t, him)).abs() < 1e-9);
}
