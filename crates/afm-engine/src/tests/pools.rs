//! Your own scouting pools and your club's open jobs (NFL Ground, lane NF2:
//! `world/scouting/pools.rs`, `jobs.rs`). Anyone can go in, graded or not;
//! nothing in a pool reaches your draft board or your staff's pick; the men
//! who turn pro stay listed a year. A job follows the depth chart, the
//! contracts and your word on it, and no prospect's file moves with it.

use super::draft_board::order;
use crate::positions::Position;
use crate::same::Same;
use crate::world::coach::{Employer, Role};
use crate::world::needs::{self, SPOTS};
use crate::world::pro::{self, money};
use crate::world::recruiting;
use crate::world::scouting::jobs::{self, Job};
use crate::world::scouting::pools::{self, NAME};
use crate::world::scouting::{Kind, Scouting, SeatLook, board, live, readers};
use crate::world::{Stage, World};

/// The draft board's club, with its class off every roster and nobody's
/// look at any of them on file.
fn club() -> World {
    let mut w = super::draft_board::club();
    let World { clubs, people, scouting, .. } = &mut w;
    scouting.dept.looks.clear();
    for c in clubs.iter_mut() {
        c.roster.retain(|&i| people[i].stage == Stage::Pro);
        c.files.clear();
    }
    w
}

/// Your offensive coordinator watches some men's film.
fn film(w: &mut World, ids: &[u32]) {
    let who = readers::COACH + w.nfl[your_club(w)].oc.unwrap() as u32;
    let look = SeatLook { who, kind: Kind::Film, date: w.today.add(-40) };
    for &id in ids {
        w.scouting.dept.looks.insert(id, vec![look]);
    }
}

fn your_club(w: &World) -> usize {
    pools::club(w).unwrap()
}

/// The first `n` men at a stage.
fn some(w: &World, stage: Stage, n: usize) -> Vec<u32> {
    w.people.iter().filter(|p| p.stage == stage).map(|p| p.player.id).take(n).collect()
}

fn men(w: &World, pool: u32) -> Vec<u32> {
    w.scouting.pools.get(pool).unwrap().men.iter().map(|m| m.id).collect()
}

fn person(w: &mut World, id: u32) -> &mut crate::world::Person {
    let i = w.person_at(id).unwrap();
    &mut w.people[i]
}

/// A man turns pro at a club, as the draft leaves him.
fn turns_pro(w: &mut World, id: u32) {
    let old = w.people.iter().find(|p| p.stage == Stage::Pro).unwrap().pro.clone();
    let p = person(w, id);
    p.stage = Stage::Pro;
    p.pro = old;
}

fn job(w: &World, key: &str) -> Job {
    jobs::now(w).into_iter().find(|j| j.key == key).unwrap()
}

#[test]
fn anyone_goes_in_and_ungraded_is_a_fair_answer() {
    let mut w = club();
    let declared = some(&w, Stage::Declared, 3);
    let veteran = some(&w, Stage::Pro, 1)[0];
    // One of them has a report from your coordinator.
    film(&mut w, &declared[1..2]);
    // With no pool yet they go into your first one, which is made.
    let (k, new) = pools::put(&mut w, None, &[declared[0], declared[1], veteran, declared[0]]).unwrap();
    assert_eq!((new, men(&w, k)), (3, vec![declared[0], declared[1], veteran]), "once each, in the order they went in");
    let p = w.scouting.pools.get(k).unwrap();
    assert_eq!(p.men[0].read, (0, 0), "ungraded");
    assert!(p.men[1].read.1 > 0, "your staff's read of him that day");
    assert!(p.men[2].pro && !p.men[0].pro);
    // He can sit in several; a second time changes nothing.
    let other = pools::make(&mut w, "Early-down ends", None).unwrap();
    assert_eq!(pools::put(&mut w, Some(other), &[declared[1], declared[2]]).unwrap(), (other, 2));
    assert_eq!(pools::put(&mut w, Some(other), &[declared[1]]).unwrap().1, 0);
    assert_eq!(w.scouting.pools.with(declared[1]).map(|p| p.id).collect::<Vec<_>>(), [k, other]);
    // Out of one, he is still in the other.
    pools::take(&mut w, k, declared[1]).unwrap();
    assert!(w.scouting.pools.has(declared[1]) && !w.scouting.pools.get(k).unwrap().holds(declared[1]));
    assert!(pools::take(&mut w, k, declared[1]).is_err());
    // Nobody who has left football, and no other seat.
    person(&mut w, declared[2]).stage = Stage::Done;
    assert!(pools::put(&mut w, Some(k), &[declared[2]]).is_err());
    let mut college = super::legacy::seat("college");
    assert!(pools::make(&mut college, "Mine", None).is_err());
}

#[test]
fn a_pool_has_a_name_of_its_own_and_can_start_as_a_copy() {
    let mut w = club();
    let ids = some(&w, Stage::Declared, 4);
    let a = pools::make(&mut w, "  Small   schools ", None).unwrap();
    assert_eq!(w.scouting.pools.get(a).unwrap().name, "Small schools");
    assert!(pools::make(&mut w, "   ", None).is_err());
    assert!(pools::make(&mut w, "small SCHOOLS", None).is_err(), "one of each name");
    assert!(pools::make(&mut w, &"x".repeat(NAME + 1), None).is_err());
    pools::rename(&mut w, a, "Small Schools").unwrap();
    pools::put(&mut w, Some(a), &ids).unwrap();
    // The copy has the men still in play, and the two go their own ways.
    turns_pro(&mut w, ids[1]);
    let b = pools::make(&mut w, "If our corner walks", Some(a)).unwrap();
    assert_eq!(men(&w, b), [ids[0], ids[2], ids[3]]);
    pools::take(&mut w, b, ids[0]).unwrap();
    assert_eq!(men(&w, a), ids);
    assert!(pools::make(&mut w, "Another", Some(99)).is_err());
    // Your order of pools, and one taken away leaves its men alone.
    pools::arrange(&mut w, b, 0).unwrap();
    assert_eq!(w.scouting.pools.list.iter().map(|p| p.id).collect::<Vec<_>>(), [b, a]);
    pools::remove(&mut w, b).unwrap();
    assert!(w.scouting.pools.get(b).is_none() && men(&w, a) == ids);
    // A number is never used twice.
    assert!(pools::make(&mut w, "Another", None).unwrap() > b);
}

#[test]
fn ranking_a_man_moves_only_him() {
    let mut w = club();
    let ids = some(&w, Stage::Declared, 8);
    let k = pools::make(&mut w, "Ends", None).unwrap();
    pools::put(&mut w, Some(k), &ids).unwrap();
    // Two of them turned pro: the places count the men still in play.
    turns_pro(&mut w, ids[1]);
    turns_pro(&mut w, ids[6]);
    let here = |w: &World| -> Vec<u32> {
        let p = w.scouting.pools.get(k).unwrap();
        p.men.iter().filter(|m| !pools::gone(w, m)).map(|m| m.id).collect()
    };
    for (from, to) in [(5, 0), (0, 5), (2, 3), (3, 2), (1, 40), (4, 4), (0, 1)] {
        let mut want = here(&w);
        let id = want.remove(from);
        want.insert(to.min(want.len()), id);
        pools::place(&mut w, k, id, to).unwrap();
        assert_eq!(here(&w), want, "from {from} to {to}");
        assert_eq!(men(&w, k).len(), 8, "the two who are gone stay listed");
    }
    assert!(pools::place(&mut w, k, u32::MAX, 0).is_err());
}

#[test]
fn a_pool_never_makes_a_pick() {
    let mut w = club();
    let t = your_club(&w);
    let mut run = recruiting::draft_begin(&mut w);
    // This tiny league's draft has few picks: the first is yours.
    run.board.retain(|s| s.0 != t);
    run.board.insert(0, (t, 1));
    assert!(live::start(&mut w, &mut run), "your war room opens");
    let choice = |w: &World| live::staff_choice(w, w.scouting.live.as_ref().unwrap()).unwrap();
    let (staff, before) = (choice(&w), order(&w));
    let grades = board::seat_grades(&w);
    // Everything a pool can do to a man far down the board.
    let him = before[60];
    let k = pools::make(&mut w, "My man", None).unwrap();
    pools::put(&mut w, Some(k), &before[40..70]).unwrap();
    pools::place(&mut w, k, him, 0).unwrap();
    jobs::set_luxury(&mut w, before[1], true).unwrap();
    // Nor does your word on your jobs.
    for j in jobs::now(&w) {
        jobs::settle(&mut w, j.key, Some(j.pos == Position::P), j.need).unwrap();
        jobs::reword(&mut w, j.key, "A man like him").unwrap();
    }
    assert_eq!(order(&w), before, "the board stands");
    assert_eq!(board::seat_grades(&w), grades);
    assert_eq!(choice(&w), staff, "your staff takes the man it would have");
    assert!(w.scouting.board.moved.is_empty() && w.scouting.board.tiers.is_empty());
}

#[test]
fn the_men_who_turn_pro_stay_listed_a_year() {
    let mut w = club();
    let ids = some(&w, Stage::Declared, 5);
    let veteran = some(&w, Stage::Pro, 1)[0];
    let k = pools::make(&mut w, "Ends", None).unwrap();
    pools::put(&mut w, Some(k), &ids).unwrap();
    pools::put(&mut w, Some(k), &[veteran]).unwrap();
    let gone = |w: &World| -> Vec<u32> {
        let p = w.scouting.pools.get(k).unwrap();
        p.men.iter().filter(|m| pools::gone(w, m)).map(|m| m.id).collect()
    };
    assert!(gone(&w).is_empty());
    // One goes back to school, one is drafted, one leaves football.
    person(&mut w, ids[0]).stage = Stage::College;
    turns_pro(&mut w, ids[1]);
    person(&mut w, ids[2]).stage = Stage::Done;
    assert_eq!(gone(&w), [ids[1], ids[2]], "the veteran is a pro still in play");
    pools::turn(&mut w);
    assert_eq!(men(&w, k).len(), 6, "nobody is dropped after his own draft");
    // Next year's end: the two go for good, and so does nobody else.
    turns_pro(&mut w, ids[3]);
    w.today = w.today.add(365);
    pools::turn(&mut w);
    assert_eq!(men(&w, k), [ids[0], ids[3], ids[4], veteran]);
    assert_eq!(gone(&w), [ids[3]]);
    assert_eq!(pools::clear(&mut w, k).unwrap(), 1, "or sooner, by you");
    assert_eq!(men(&w, k), [ids[0], ids[4], veteran]);
    // A prospect who turned pro goes in again as the veteran he is.
    pools::put(&mut w, Some(k), &[ids[3]]).unwrap();
    assert!(gone(&w).is_empty());
}

#[test]
fn a_job_follows_the_depth_chart_and_no_prospect_moves_with_it() {
    let mut w = club();
    let t = your_club(&w);
    let d = w.today;
    let prospects = some(&w, Stage::Declared, 300);
    film(&mut w, &prospects[..40]);
    let files = |w: &World| -> Vec<Option<(u8, u8)>> {
        let staff = readers::seat_staff(w).unwrap();
        prospects.iter().map(|&id| needs::staff_read(w, staff, w.person_at(id).unwrap()).overall).collect()
    };
    let before = files(&w);
    assert_eq!(before.iter().flatten().count(), 40);
    // How much the place that asks most at a position asks.
    let asks = |w: &World, pos: Position| {
        jobs::now(w).iter().filter(|j| j.pos == pos && j.spot.is_some()).map(|j| j.need).fold(0.0, f64::max)
    };
    let all = jobs::now(&w);
    assert_eq!(all.iter().filter(|j| j.spot.is_some()).count(), SPOTS.len());
    assert!(all.iter().any(|j| j.key == "OT+" && j.staff_words == "Swing tackle"));
    for j in &all {
        assert_eq!(j.open(), j.chart, "{}: the chart's word until you say otherwise", j.key);
        assert!((0.0..=100.0).contains(&j.need), "{} asks {}", j.key, j.need);
    }
    // Your ends walk: the jobs ask for a man.
    for i in w.clubs[t].roster.clone() {
        if w.people[i].stage == Stage::Pro && w.people[i].player.position == Position::EDGE {
            pro::release(&mut w, i, d, "test");
        }
    }
    let hole = asks(&w, Position::EDGE);
    assert_eq!(hole, needs::need(needs::HOLE), "nobody left to play there");
    let open: Vec<&str> = {
        let now = jobs::now(&w);
        let i = w.people.iter().position(|p| p.stage == Stage::Declared).unwrap();
        w.people[i].cal.pro_position = Some(Position::EDGE);
        let v: Vec<&str> = jobs::for_man(&w, &now, i).iter().map(|j| j.key).collect();
        w.people[i].cal.pro_position = None;
        v
    };
    assert!(open.contains(&"LE") && open.contains(&"RE") && open.contains(&"EDGE+"), "{open:?}");
    // You sign the two best in the league for three years.
    let mut ends: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::Pro && w.people[i].player.position == Position::EDGE)
        .collect();
    ends.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()));
    for &i in &ends[..2] {
        if w.people[i].pro.as_ref().unwrap().team.is_some() {
            pro::release(&mut w, i, d, "test");
        }
        pro::sign(&mut w, i, t, d, 5.0e6, 3, money::Kind::Veteran);
    }
    let signed = asks(&w, Position::EDGE);
    assert!(signed < hole, "still {signed}");
    assert_eq!(job(&w, "EDGE+").need, jobs_need(&w, "EDGE+"), "the third man's place is still empty");
    // No prospect's file changed.
    assert_eq!(files(&w), before);
}

/// What an empty place behind the starters asks for: as far as it plays.
fn jobs_need(w: &World, key: &str) -> f64 {
    let j = job(w, key);
    let k = SPOTS.iter().filter(|s| s.1 == j.pos).count() - crate::league::depth_slots(j.pos).starters;
    needs::need(needs::HOLE) * crate::career::backup_snaps(j.pos)[k]
}

#[test]
fn your_word_on_a_job_stands_until_the_draft_is_over() {
    let mut w = club();
    let t = your_club(&w);
    let d = w.today;
    // The left tackle's job, closed today.
    let was = job(&w, "LT");
    jobs::settle(&mut w, "LT", Some(false), was.need).unwrap();
    jobs::reword(&mut w, "LT", "  A tackle who  can play on an island ").unwrap();
    let now = job(&w, "LT");
    assert!(!now.open() && !now.worse());
    assert_eq!(now.words(), "A tackle who can play on an island");
    assert_eq!((now.need, now.asks()), (was.need, needs::need("Strength")), "the chart reads what it read");
    // Every tackle you have leaves: still closed, and it says it is worse.
    for i in w.clubs[t].roster.clone() {
        if w.people[i].stage == Stage::Pro && w.people[i].player.position == Position::OT {
            pro::release(&mut w, i, d, "test");
        }
    }
    let now = job(&w, "LT");
    assert!(!now.open());
    assert_eq!(now.worse(), was.need < needs::need(needs::HOLE), "it asked {} the day you closed it", was.need);
    // Opened by you, it asks for at least what a thin one does.
    jobs::settle(&mut w, "S+", Some(true), 0.0).unwrap();
    assert!(job(&w, "S+").open() && job(&w, "S+").asks() >= needs::need(needs::THIN));
    jobs::settle(&mut w, "S+", None, 0.0).unwrap();
    assert_eq!(w.scouting.jobs.says.len(), 1, "a job you say nothing of keeps no row");
    assert!(jobs::settle(&mut w, "XX", Some(true), 0.0).is_err());
    assert!(jobs::reword(&mut w, "LT", &"x".repeat(jobs::WORDS + 1)).is_err());
    // The draft is over: the words stay, the rest was for that class.
    let him = some(&w, Stage::Declared, 1)[0];
    jobs::set_luxury(&mut w, him, true).unwrap();
    jobs::turn(&mut w);
    let now = job(&w, "LT");
    assert!(now.open() && now.yours().is_none() && w.scouting.jobs.luxury.is_empty());
    assert_eq!(now.words(), "A tackle who can play on an island");
    // Empty words give it your staff's again.
    jobs::reword(&mut w, "LT", " ").unwrap();
    assert_eq!(job(&w, "LT").words(), "Left tackle");
    assert!(w.scouting.jobs.says.is_empty());
}

#[test]
fn the_man_you_draft_is_the_plan_for_the_job_that_asks_most() {
    let mut w = club();
    let t = your_club(&w);
    let mut run = recruiting::draft_begin(&mut w);
    // Two picks in a row are yours.
    run.board.retain(|s| s.0 != t);
    run.board.insert(0, (t, 1));
    run.board.insert(1, (t, 1));
    assert!(live::start(&mut w, &mut run), "your war room opens");
    let left = |w: &World, pos: Position| {
        let v: Vec<Job> = jobs::now(w).into_iter().filter(|j| j.pos == pos && j.drafted.is_none()).collect();
        v.iter().map(|j| j.need).fold(0.0, f64::max)
    };
    for n in 1..=2 {
        let id = live::staff_choice(&w, w.scouting.live.as_ref().unwrap()).unwrap();
        let i = w.person_at(id).unwrap();
        let pos = w.people[i].player.position;
        let most = left(&w, pos);
        live::pick(&mut w, id).unwrap();
        let now = jobs::now(&w);
        let done: Vec<&Job> = now.iter().filter(|j| j.drafted == Some(i)).collect();
        assert_eq!(done.len(), 1, "one job for one man");
        assert_eq!((done[0].pos, done[0].need), (pos, most), "the one that asked most there");
        assert!(!done[0].open() && done[0].asks() == needs::need("Strength"));
        assert_eq!(now.iter().filter(|j| j.drafted.is_some()).count(), n);
    }
    let read = |w: &World| -> Vec<(&'static str, f64, Option<usize>)> {
        jobs::now(w).iter().map(|j| (j.key, j.need, j.drafted)).collect()
    };
    // The night is over and they are on your roster: they count once.
    let tonight = read(&w);
    let mut l = w.scouting.live.take().unwrap();
    recruiting::commit_picks(&mut w, &mut l.run);
    let two: Vec<usize> = l.run.picked.iter().map(|x| x.0).take(2).collect();
    w.scouting.live = Some(l);
    assert!(two.iter().all(|i| w.clubs[t].roster.contains(i)), "on the roster");
    assert_eq!(read(&w), tonight);
    // A man from the late rounds is for the place behind the starters, but
    // for a position that has none.
    w.scouting.live.as_mut().unwrap().run.board[1].1 = 6;
    let late = w.people[two[1]].player.position;
    let his = jobs::now(&w).into_iter().find(|j| j.drafted == Some(two[1]));
    assert!(his.is_some_and(|j| j.pos == late && j.spot.is_none() == jobs::BEHIND.iter().any(|b| b.1 == late)));
}

#[test]
fn another_club_gets_your_pools_and_not_your_old_jobs() {
    let mut w = club();
    let t = your_club(&w);
    let him = some(&w, Stage::Declared, 1)[0];
    let k = pools::make(&mut w, "Ends", None).unwrap();
    pools::put(&mut w, Some(k), &[him]).unwrap();
    jobs::reword(&mut w, "LT", "Ours").unwrap();
    jobs::set_luxury(&mut w, him, true).unwrap();
    let other = (0..w.clubs.len())
        .find(|&c| c != t && crate::world::franchise::active_in(&w, c, w.year) && w.nfl[c].head_coach.is_some())
        .unwrap();
    crate::world::staff::take_job(&mut w, Employer::Nfl(other), Role::OffensiveCoordinator);
    assert_eq!(men(&w, k), [him]);
    assert!(w.scouting.jobs.says.is_empty() && w.scouting.jobs.luxury.is_empty());
    // An assistant keeps his own pools; the jobs are his head coach's.
    pools::rename(&mut w, k, "My ends").unwrap();
    let e = jobs::settle(&mut w, "LT", Some(false), 0.0).unwrap_err();
    assert!(e.starts_with(jobs::WHAT), "{e}");
    assert!(jobs::reword(&mut w, "LT", "Mine").is_err() && w.scouting.jobs.says.is_empty());
}

#[test]
fn a_save_keeps_the_pools_and_an_old_one_starts_with_none() {
    let mut w = club();
    let ids = some(&w, Stage::Declared, 3);
    let k = pools::make(&mut w, "Ends", None).unwrap();
    pools::put(&mut w, Some(k), &ids).unwrap();
    turns_pro(&mut w, ids[2]);
    pools::turn(&mut w);
    jobs::settle(&mut w, "LT", Some(false), 60.0).unwrap();
    jobs::set_luxury(&mut w, ids[0], true).unwrap();
    let bytes = rmp_serde::to_vec_named(&w.scouting).unwrap();
    let back: Scouting = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.pools.list, w.scouting.pools.list);
    assert_eq!(rmp_serde::to_vec_named(&back.jobs).unwrap(), rmp_serde::to_vec_named(&w.scouting.jobs).unwrap());
    // A file from before the pools.
    let mut old = serde_json::to_value(Scouting::default()).unwrap();
    let o = old.as_object_mut().unwrap();
    assert!(o.remove("pools").is_some() && o.remove("jobs").is_some());
    let back: Scouting = serde_json::from_value(old).unwrap();
    assert!(back.pools.list.is_empty() && back.jobs.says.is_empty());
}
