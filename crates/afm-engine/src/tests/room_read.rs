//! Recruit weights lane RW1, the room he joins (`world/room_read.rs`): each
//! pick's coordinator in the alumni index, each coach read on his own
//! record against his level's typical man, the better of a position coach
//! and his side's coordinator at 0.6 and the other at 0.4, and the room in
//! a recruit's appeal.

use super::legacy::seat;
use crate::positions::Position;
use crate::world::coach::{Employer, GROUP_COUNT, Group, Job, Role, Stint, UnitRecord};
use crate::world::data::Division;
use crate::world::folk::claims::Alumni;
use crate::world::room_read::{self, ROOM_READ};
use crate::world::{Stage, World, staff};

/// Only these men count as drafted, so a program's record is the test's own.
fn only_drafted(w: &mut World, keep: &[usize]) {
    for (i, p) in w.people.iter_mut().enumerate() {
        if !keep.contains(&i)
            && let Some(c) = p.pro.as_mut()
        {
            c.draft = None;
        }
    }
    for a in &mut w.alumni {
        a.pick = None;
    }
    w.folk.alumni = Alumni::default();
}

/// `n` pros who aren't specialists, sent to the league from `prog` at
/// `pos` after the season `last`, coached there by `pc`.
fn pros_from(w: &mut World, prog: usize, pos: Position, n: usize, not: &[usize], pc: Option<usize>) -> Vec<usize> {
    let men: Vec<usize> = (0..w.people.len())
        .filter(|&i| !not.contains(&i) && w.people[i].pro.is_some() && !w.people[i].player.position.is_specialist())
        .take(n)
        .collect();
    assert_eq!(men.len(), n, "the world has pros");
    for &i in &men {
        let q = &mut w.people[i];
        q.path = vec![prog];
        q.college = Some(prog);
        q.player.position = pos;
        q.college_staff = vec![(0, prog, None, pc)];
    }
    men
}

fn draft(w: &mut World, i: usize, year: i32, round: u32) {
    w.people[i].pro.as_mut().unwrap().draft = Some((year, round, 32 * (round - 1) + 10, 0));
    w.people[i].college_staff[0].0 = year - 1;
}

/// The FBS program with every seat filled.
fn staffed(w: &World) -> usize {
    (0..w.programs.len())
        .find(|&j| {
            let p = &w.programs[j];
            p.division == Division::FBS
                && p.oc.is_some()
                && p.dc.is_some()
                && p.position_coaches[Group::DB as usize].is_some()
                && p.position_coaches[Group::LB as usize].is_some()
        })
        .expect("a staffed FBS program")
}

/// Every college coach's teaching record cleared, so only the picks speak.
fn no_growth(w: &mut World) {
    for c in 0..w.coaches.len() {
        if w.coaches[c].job.is_some_and(|j| matches!(j.employer, Employer::College(_))) {
            w.coaches[c].units = [UnitRecord::default(); GROUP_COUNT];
        }
    }
}

/// A man of the tiny world (its people are pros) sent back to high school
/// as next year's recruit with no offers, as the developer tests do.
fn recruit(w: &mut World, not: &[usize]) -> usize {
    let season = w.dates.season;
    let h = (0..w.high_schools.len()).find(|&h| w.high_schools[h].coach.is_some()).unwrap_or(0);
    let i = (0..w.people.len())
        .find(|&i| !not.contains(&i) && !w.people[i].player.position.is_specialist())
        .expect("someone to send back to high school");
    let q = &mut w.people[i];
    q.stage = Stage::HighSchool;
    q.college = None;
    q.path.clear();
    q.juco = false;
    q.class_of = season + 1;
    q.hs = h;
    q.stars = 3;
    q.cal.signed = None;
    q.cal.commit = None;
    q.cal.offers.clear();
    q.cal.early_offers.clear();
    q.player.age = q.player.age.clamp(16, 17);
    i
}

#[test]
fn the_better_coach_counts_six_tenths() {
    assert!((room_read::combine(0.8, -0.5) - (0.6 * 0.8 - 0.4 * 0.5)).abs() < 1e-12);
    assert_eq!(room_read::combine(0.8, -0.5), room_read::combine(-0.5, 0.8));
    assert_eq!(room_read::combine(0.0, 0.0), 0.0);
}

#[test]
fn each_pick_keeps_the_coordinator_of_his_side() {
    let mut w = seat("nfl");
    let year = w.year;
    let prog = staffed(&w);
    let men = pros_from(&mut w, prog, Position::CB, 2, &[], None);
    let kicker = pros_from(&mut w, prog, Position::CB, 1, &men, None)[0];
    w.people[kicker].player.position = Position::K;
    only_drafted(&mut w, &[men[0], men[1], kicker]);
    draft(&mut w, men[0], year - 3, 1);
    draft(&mut w, men[1], year - 1, 4);
    draft(&mut w, kicker, year - 1, 5);
    // A defensive coordinator who ran the side three and four seasons ago,
    // then left; nobody's stint covers last season.
    let old = (0..w.coaches.len()).find(|&c| w.coaches[c].job.is_none() && !w.coaches[c].retired).unwrap_or(0);
    w.coaches[old].history.push(Stint {
        employer: Employer::College(prog),
        role: Role::DefensiveCoordinator,
        from: year - 6,
        to: year - 4,
        wins: 0,
        losses: 0,
        titles: 0,
        ended: "left for another job",
    });
    for c in 0..w.coaches.len() {
        if c != old {
            w.coaches[c]
                .history
                .retain(|s| !(s.employer == Employer::College(prog) && s.role == Role::DefensiveCoordinator));
        }
        if let Some(j) = w.coaches[c].job.as_mut()
            && j.employer == Employer::College(prog)
            && j.role == Role::DefensiveCoordinator
        {
            j.since = year;
            j.first = year + 1;
        }
    }
    let ix = Alumni::get(&w);
    let get = |i: usize| ix.of(prog).find(|a| a.id == Some(w.people[i].player.id)).cloned().unwrap();
    assert_eq!(get(men[0]).coordinator, Some(old), "his last season, {}", year - 4);
    assert_eq!(get(men[1]).coordinator, None, "no stint covers {}", year - 2);
    assert_eq!(get(kicker).coordinator, None, "a kicker has no side");
    let his: Vec<_> = ix.coordinated(old).map(|a| a.id).collect();
    assert_eq!(his, vec![Some(w.people[men[0]].player.id)]);
    // The man in the job now covers his seasons from his first.
    let now = w.programs[prog].dc.unwrap();
    w.coaches[now].job.as_mut().unwrap().first = year - 2;
    w.folk.alumni = Alumni::default();
    let ix = Alumni::get(&w);
    assert_eq!(ix.of(prog).find(|a| a.id == Some(w.people[men[1]].player.id)).unwrap().coordinator, Some(now));
}

#[test]
fn a_great_db_coach_lifts_a_dbs_room_and_a_spotty_lb_coach_sinks_a_linebackers() {
    let mut w = seat("nfl");
    let year = w.year;
    let prog = staffed(&w);
    let db = w.programs[prog].position_coaches[Group::DB as usize].unwrap();
    let lb = w.programs[prog].position_coaches[Group::LB as usize].unwrap();
    // Every DB coach five seasons in the seat; the defensive coordinator new
    // this season, so he has no record yet and reads as typical.
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).collect();
    for &j in &fbs {
        if let Some(c) = w.programs[j].position_coaches[Group::DB as usize] {
            w.coaches[c].job = Some(Job {
                employer: Employer::College(j),
                role: Role::PositionCoach(Group::DB),
                since: year - 6,
                first: year - 5,
            });
        }
    }
    let dc = w.programs[prog].dc.unwrap();
    w.coaches[dc].job =
        Some(Job { employer: Employer::College(prog), role: Role::DefensiveCoordinator, since: year - 1, first: year });
    // His DB coach sent four first-rounders and a fourth-rounder.
    let men = pros_from(&mut w, prog, Position::CB, 5, &[], Some(db));
    only_drafted(&mut w, &men);
    for (k, &i) in men.iter().enumerate() {
        draft(&mut w, i, year - 1 - k as i32 % 4, if k == 4 { 4 } else { 1 });
    }
    no_growth(&mut w);
    // Linebacker coaches spread on how their players grew; his is the worst.
    let lbs: Vec<usize> = fbs.iter().filter_map(|&j| w.programs[j].position_coaches[Group::LB as usize]).collect();
    assert!(lbs.len() >= 5, "enough linebacker coaches for a typical one: {}", lbs.len());
    for (k, &c) in lbs.iter().enumerate() {
        w.coaches[c].units[Group::LB as usize] =
            UnitRecord { growth: (k % 5) as f64 * 4.0, seasons: 12.0, moved_up: 0.0 };
    }
    w.coaches[lb].units[Group::LB as usize] = UnitRecord { growth: -20.0, seasons: 12.0, moved_up: 0.0 };
    room_read::refresh(&mut w);
    let room = w.programs[prog].room;
    assert!(room[Group::DB as usize] > 0.5, "a great DB coach and a typical coordinator: {room:?}");
    assert!(room[Group::LB as usize] < -0.3, "a spotty LB coach and a typical coordinator: {room:?}");
    assert_eq!(room[Group::Specialists as usize], 0.0);
    // The level's typical room reads about 0.
    let mean = fbs.iter().map(|&j| w.programs[j].room[Group::QB as usize]).sum::<f32>() / fbs.len() as f32;
    assert!(mean.abs() < 0.05, "{mean}");

    // A defensive back reads it in the development part of the school's
    // appeal, a linebacker the other way, a kicker not at all, and a
    // transfer as a recruit does.
    let kid = recruit(&mut w, &men);
    w.people[kid].player.position = Position::CB;
    let pull = room_read::pull(&w.people[kid], &w.programs[prog]);
    assert!((pull - ROOM_READ * room[Group::DB as usize] as f64).abs() < 1e-6, "{pull}");
    w.people[kid].player.position = Position::LB;
    assert!(room_read::pull(&w.people[kid], &w.programs[prog]) < 0.0);
    w.people[kid].player.position = Position::K;
    assert_eq!(room_read::pull(&w.people[kid], &w.programs[prog]), 0.0);
    w.people[kid].player.position = Position::CB;
    w.people[kid].stage = Stage::College;
    assert!(room_read::pull(&w.people[kid], &w.programs[prog]) > 0.0, "a transfer reads it too");
    w.people[kid].stage = Stage::HighSchool;
    w.programs[prog].room[Group::DB as usize] = 1.0;
    let high = crate::world::recruiting::appeal(&w, kid, prog, Some(0.0));
    w.programs[prog].room[Group::DB as usize] = -1.0;
    let low = crate::world::recruiting::appeal(&w, kid, prog, Some(0.0));
    assert!(high > low, "{high} {low}");

    // His DB coach leaves: the seat reads as its level's typical man.
    w.programs[prog].room = room;
    staff::leave(&mut w, db, "left for another job");
    let after = w.programs[prog].room[Group::DB as usize];
    assert!(after.abs() < 0.2, "an empty seat and a typical coordinator: {after}");

    // A world from before the lane reads every room once on load; a newer
    // one keeps what it saved.
    for p in &mut w.programs {
        p.room = [0.0; GROUP_COUNT];
    }
    room_read::after_load(&mut w);
    assert_eq!(w.programs[prog].room[Group::LB as usize], 0.0, "a new world's file reads as saved");
    w.room_rev = 0;
    room_read::after_load(&mut w);
    assert!(w.programs[prog].room[Group::LB as usize] < -0.3, "{:?}", w.programs[prog].room);
    assert_eq!(w.room_rev, room_read::ROOM_REV);
}

/// Lane RW5: the file grades a coach as the decision reads him. A DB coach
/// with two picks in five seasons, one a first-rounder, grades above a
/// 20-year man with six late picks in the last ten drafts, and both above
/// a man who sent nobody; the file names his drafted men, his seasons and
/// his best, and the coordinator of the kid's side gets a line of his own.
#[test]
fn the_file_grades_a_coach_on_his_recent_picks_a_season() {
    use crate::world::folk::claims::{self, Ear, Kind};
    let mut w = seat("nfl");
    let year = w.year;
    let prog = staffed(&w);
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).collect();
    let other = *fbs
        .iter()
        .find(|&&j| j != prog && w.programs[j].position_coaches[Group::DB as usize].is_some())
        .expect("a second FBS school with a DB coach");
    // Every DB coach five seasons in the seat, with no other DB stints.
    for &j in &fbs {
        if let Some(c) = w.programs[j].position_coaches[Group::DB as usize] {
            let first = if j == other { year - 19 } else { year - 5 };
            w.coaches[c].job = Some(Job {
                employer: Employer::College(j),
                role: Role::PositionCoach(Group::DB),
                since: first - 1,
                first,
            });
            w.coaches[c].history.retain(|s| s.role != Role::PositionCoach(Group::DB));
        }
    }
    let jackson = w.programs[prog].position_coaches[Group::DB as usize].unwrap();
    let veteran = w.programs[other].position_coaches[Group::DB as usize].unwrap();
    let his = pros_from(&mut w, prog, Position::CB, 2, &[], Some(jackson));
    let vets = pros_from(&mut w, other, Position::CB, 6, &his, Some(veteran));
    let all: Vec<usize> = his.iter().chain(&vets).copied().collect();
    only_drafted(&mut w, &all);
    draft(&mut w, his[0], year - 1, 1);
    draft(&mut w, his[1], year - 2, 5);
    for (k, &i) in vets.iter().enumerate() {
        draft(&mut w, i, year - 1 - k as i32, 6);
    }
    room_read::refresh(&mut w);
    let ix = Alumni::get(&w);
    let db = room_read::Seat::Room(Group::DB);
    let read = |c: usize| room_read::file_read(&w, &ix, c, db, Division::FBS);
    let nobody = (0..w.programs.len())
        .filter_map(|j| w.programs[j].position_coaches[Group::DB as usize])
        .find(|&c| c != jackson && c != veteran)
        .unwrap();
    // The tiny world's few DB coaches sit close together, so both men with
    // picks may read at the top; the sizes are read on a real spread below.
    assert!(read(jackson) >= read(veteran), "{} {}", read(jackson), read(veteran));
    assert!(read(veteran) > read(nobody), "{} {}", read(veteran), read(nobody));
    let typical = room_read::Norm { picks: 0.4, picks_sd: 0.3, growth: 0.0, growth_sd: 0.0 };
    let (j, v, none) = (
        room_read::picks_read(&typical, 4.0, 5.0),
        room_read::picks_read(&typical, 6.0, 10.0),
        room_read::picks_read(&typical, 0.0, 5.0),
    );
    assert!(j > v && v > 0.0 && none < 0.0, "{j} {v} {none}");

    // The file's lines for a corner: his position coach, then the
    // defensive coordinator, each with his record in the last ten drafts.
    let kid = recruit(&mut w, &all);
    w.people[kid].player.position = Position::CB;
    let sheet = claims::recruit(&w, kid, prog, Ear::Himself);
    let pc = sheet.get(Kind::PositionCoach).expect("a position coach line");
    assert_eq!(pc.get("drafted"), Some("2"));
    assert_eq!(pc.get("firsts"), Some("1"));
    assert_eq!(pc.get("best_round"), Some("first"));
    assert!(pc.get("in_seat").and_then(|s| s.parse::<i32>().ok()).is_some_and(|s| (4..=5).contains(&s)));
    assert!(pc.proof.is_some_and(|p| p.strength > 0.5), "{:?}", pc.proof);
    let dc = sheet.get(Kind::Coordinator).expect("a coordinator line");
    assert_eq!(dc.get("side"), Some("defense"));
    // A kicker has no side's coordinator to read.
    w.people[kid].player.position = Position::K;
    assert!(claims::recruit(&w, kid, prog, Ear::Himself).get(Kind::Coordinator).is_none());
}
