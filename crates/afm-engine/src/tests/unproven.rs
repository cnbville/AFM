//! An undrafted man in an open career (`docs/trials/undrafted-breakouts.md`):
//! he starts behind the men the clubs picked, his snaps and his years clear
//! it, and what a club holds its men for decides who starts on the field: its
//! own high picks for what it drafted them to be, until their snaps show what
//! they are (`docs/trials/gen2-fine-tuning-2.md`). A standard career reads the
//! same but for the draft (`docs/trials/old-backups.md`).

use super::fill_in::{club, starts};
use crate::attributes::Attr;
use crate::positions::Position;
use crate::world::World;
use crate::world::coach::CoachTier;
use crate::world::pro::{self, ProSeason, games};
use crate::world::ten::Attr as Ten;

/// What the club holds him for.
fn held(w: &World, t: usize, i: usize) -> f64 {
    w.people[i].player.overall() + pro::held_for(w, t, i)
}

/// Another club picked him, or none did.
fn picked(w: &mut World, i: usize, round: Option<u32>) {
    let (year, theirs) = (w.year, (w.people[i].pro.as_ref().unwrap().team.unwrap() + 1) % w.clubs.len());
    w.people[i].pro.as_mut().unwrap().draft = round.map(|r| (year, r, r * 32, theirs));
}

/// Club `t` picked him itself.
fn own_pick(w: &mut World, t: usize, i: usize, pick: u32) {
    w.people[i].pro.as_mut().unwrap().draft = Some((w.year, 1 + (pick - 1) / 32, pick, t));
}

/// His skills down until he is `by` points worse.
fn weaken(w: &mut World, i: usize, by: f64) {
    let to = w.people[i].player.overall() - by;
    while w.people[i].player.overall() > to {
        let skills = &mut w.people[i].player.attributes;
        for a in Attr::ALL {
            skills.set(a, skills.get(a) - 0.25);
        }
    }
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
    // His head coach's system fits as many men as the usual one's: nobody
    // plays above or below himself for it (`ten::field`).
    let head = w.nfl[t].head_coach.unwrap();
    w.coaches[head].ability.scheme = w.usual.head(CoachTier::Nfl, Ten::Scheme);
    let side = games::game_side(&w, t).unwrap();
    if let Some(p) = side.team.players.iter().find(|p| p.id == id) {
        assert!((p.impression - pro::held_for(&w, t, him)).abs() < 1e-9);
        assert_eq!(p.held, pro::held_for(&w, t, him), "every place he is given on the field reads it");
    }
    // A season's snaps later he has the job.
    season(&mut w, him, 0, 900);
    best_by_a_point(&mut w, t, him);
    pro::order_depth(&mut w, t);
    assert!(starts(&w, t, him));
}

/// A club's first pick who isn't ready yet, eight points under what he was.
fn raw_pick(pos: Position) -> (World, usize, usize) {
    let (mut w, t, _, him) = club(false, pos);
    w.start_open_development();
    let c = w.people[him].pro.as_mut().unwrap();
    c.seasons.clear();
    w.people[him].player.age = 22;
    w.people[him].player.train = Default::default();
    weaken(&mut w, him, 8.0);
    own_pick(&mut w, t, him, 1);
    (w, t, him)
}

/// What the club adds for having drafted him at `pick` itself, over the same
/// man picked there by another club.
fn believed(w: &mut World, t: usize, him: usize, pick: u32) -> f64 {
    own_pick(w, t, him, pick);
    let own = pro::held_for(w, t, him);
    own_pick(w, t + 1, him, pick);
    own - pro::held_for(w, t, him)
}

#[test]
fn a_club_holds_its_own_high_picks_until_they_play() {
    for pos in [Position::QB, Position::OT, Position::WR, Position::CB] {
        let (mut w, t, him) = raw_pick(pos);
        let first = believed(&mut w, t, him, 1);
        assert!(first > 2.0, "{pos:?} {first}");
        // Less for a later pick, and nothing from the 106th.
        let mut last = first;
        for pick in [20, 40] {
            let now = believed(&mut w, t, him, pick);
            assert!(now < last && now >= 0.0, "{pos:?} pick {pick}: {now} after {last}");
            last = now;
        }
        let star = w.people[him].player.attributes;
        weaken(&mut w, him, 15.0);
        assert!(believed(&mut w, t, him, pro::HELD_PICKS) > 0.0, "{pos:?}");
        assert_eq!(believed(&mut w, t, him, pro::HELD_PICKS + 1), 0.0, "{pos:?}");
        w.people[him].player.attributes = star;
        // 1,000 snaps on his side of the ball prove half of him, 3,000 three
        // quarters, whatever the club makes of the rest.
        let mut left = |snaps: u32| {
            let year = w.year;
            let mut s = ProSeason { year, ..Default::default() };
            s.snaps[usize::from(pos == Position::CB)] = snaps;
            w.people[him].pro.as_mut().unwrap().seasons = vec![s];
            assert!(believed(&mut w, t, him, 1) < first, "{pos:?} {snaps}");
            pro::trust(&w, him)
        };
        assert!((left(1000) - 0.5).abs() < 1e-9 && (left(3000) - 0.25).abs() < 1e-9, "{pos:?}");
    }
}

#[test]
fn a_high_pick_plays_over_a_better_man_in_his_own_club() {
    let (mut w, t, him) = corners();
    // He is the best by a point; now two under the next man.
    weaken(&mut w, him, 3.0);
    pro::order_depth(&mut w, t);
    assert!(!starts(&w, t, him), "another club's pick waits");
    own_pick(&mut w, t, him, 1);
    // What it drafted him to be is read against the league's usual starter.
    while pro::held_for(&w, t, him) < 8.0 {
        for i in w.clubs.iter().flat_map(|c| c.roster.clone()).collect::<Vec<_>>() {
            if w.people[i].player.position == Position::CB && !w.clubs[t].roster.contains(&i) {
                let skills = &mut w.people[i].player.attributes;
                for a in Attr::ALL {
                    skills.set(a, (skills.get(a) + 1.0).min(99.0));
                }
            }
        }
    }
    pro::order_depth(&mut w, t);
    assert!(starts(&w, t, him), "its own plays");
    let id = w.people[him].player.id;
    let head = w.nfl[t].head_coach.unwrap();
    w.coaches[head].ability.scheme = w.usual.head(CoachTier::Nfl, Ten::Scheme);
    let side = games::game_side(&w, t).unwrap();
    let p = side.team.players.iter().find(|p| p.id == id).unwrap();
    assert!((p.impression - pro::held_for(&w, t, him)).abs() < 1e-9);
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
    own_pick(&mut w, t, him, 1);
    assert_eq!(pro::held_for(&w, t, him), new, "only a quarterback's club holds him for his pick");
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
    assert_eq!(p.held, 0.0, "the places behind the starters go by the ratings here");
}
