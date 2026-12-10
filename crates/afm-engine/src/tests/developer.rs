//! Developer's loop lane DL9, credit that lands: each pick's stars and
//! first offer in the alumni index, a program's record with the kids the
//! world rated low and what it does for a recruit (`world/developer.rs`),
//! the pitch's count, the press, a bloom's word from the kid's coach and a
//! coach who calls the finder first (`ground/finds.rs`, `word.rs`,
//! `news.rs`).

use super::legacy::seat;
use crate::positions::Position;
use crate::world::coach::{GROUP_COUNT, Group};
use crate::world::data::Division;
use crate::world::developer::{self, ABOVE, READ};
use crate::world::folk::claims::{self, Alumni, Ear, Kind, PICK_YEARS};
use crate::world::ground::news::{self, What, Why};
use crate::world::ground::standing::{self, Level};
use crate::world::ground::{Holder, Memory, Who, finds, people};
use crate::world::{Stage, World};

/// Only these men count as drafted: every other pick in the people and on
/// the alumni list is taken off, so a program's record is the test's own.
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
/// `pos`, with no offers kept.
fn pros_from(w: &mut World, prog: usize, pos: Position, n: usize) -> Vec<usize> {
    let men: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].pro.is_some() && !w.people[i].player.position.is_specialist())
        .take(n)
        .collect();
    assert_eq!(men.len(), n, "the world has pros");
    for &i in &men {
        let q = &mut w.people[i];
        q.path = vec![prog];
        q.college = Some(prog);
        q.player.position = pos;
        q.cal.offers.clear();
        q.cal.early_offers.clear();
    }
    men
}

fn draft(w: &mut World, i: usize, year: i32, round: u32) {
    w.people[i].pro.as_mut().unwrap().draft = Some((year, round, 32 * (round - 1) + 10, 0));
}

fn fbs(w: &World) -> usize {
    (0..w.programs.len()).find(|&j| w.programs[j].division == Division::FBS).unwrap()
}

/// A man of the tiny world (its people are pros) sent back to high school
/// as next year's two-star recruit with no offers, as the Ground tests do.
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
    q.stars = 2;
    q.cal.signed = None;
    q.cal.commit = None;
    q.cal.offers.clear();
    q.cal.early_offers.clear();
    q.player.age = q.player.age.clamp(16, 17);
    i
}

#[test]
fn each_pick_keeps_his_stars_and_who_offered_him_first() {
    let mut w = seat("nfl");
    let year = w.year;
    let prog = fbs(&w);
    let other = (0..w.programs.len()).find(|&j| j != prog).unwrap();
    let men = pros_from(&mut w, prog, Position::OT, 3);
    only_drafted(&mut w, &men);
    let d = w.today;
    for (k, &i) in men.iter().enumerate() {
        w.people[i].stars = 2 + k as u8;
        draft(&mut w, i, year - 1, 2);
    }
    // Only his own school offered him: it was first, and alone.
    w.people[men[0]].cal.offers = vec![prog];
    // Two offers, the other school's early: it came first.
    w.people[men[1]].cal.offers = vec![prog, other];
    w.people[men[1]].cal.early_offers = vec![(prog, d.add(-800)), (other, d.add(-900))];
    // No offers kept: nobody knows who came first.
    let ix = Alumni::get(&w);
    let get = |i: usize| ix.of(prog).find(|a| a.id == Some(w.people[i].player.id)).cloned().unwrap();
    let a = get(men[0]);
    assert_eq!((a.stars, a.first, a.alone), (2, Some(prog as u32), true));
    let b = get(men[1]);
    assert_eq!((b.stars, b.first, b.alone), (3, Some(other as u32), false));
    let c = get(men[2]);
    assert_eq!((c.stars, c.first, c.alone), (4, None, false));
    // FBS's line is three stars: two of the three came in under it, one
    // with no other offer, both second-rounders.
    let r = developer::record(&ix, &w, prog, Group::OL, year, PICK_YEARS);
    assert_eq!((r.picks, r.low, r.alone), (3, 2, 1));
    assert!((r.weight - 4.0).abs() < 1e-9, "{r:?}");
    assert_eq!(developer::record_all(&ix, &w, prog, year, 5), r);
    assert_eq!(developer::record(&ix, &w, prog, Group::DL, year, PICK_YEARS).picks, 0);
    assert_eq!(developer::record(&ix, &w, prog, Group::OL, year - 2, PICK_YEARS).picks, 0, "not yet drafted");
}

#[test]
fn a_record_with_kids_rated_low_lifts_a_schools_development_for_kids_like_them() {
    let mut w = seat("nfl");
    let year = w.year;
    let prog = fbs(&w);
    // Six two- and three-star tackles in the second and third rounds over
    // six drafts: a full record (12 round-weighted picks).
    let men = pros_from(&mut w, prog, Position::OT, 6);
    only_drafted(&mut w, &men);
    for (k, &i) in men.iter().enumerate() {
        w.people[i].stars = 2 + (k % 2) as u8;
        draft(&mut w, i, year - k as i32, 2 + (k % 2) as u32);
    }
    developer::refresh(&mut w, year);
    let ol = Group::OL as usize;
    let fbs_ids: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).collect();
    let n = fbs_ids.len() as f32;
    let read = w.programs[prog].developer[ol];
    assert!((read - (1.0 - 1.0 / n)).abs() < 1e-5, "a full record less its level's mean: {read}");
    for g in 0..GROUP_COUNT {
        let mean = fbs_ids.iter().map(|&j| w.programs[j].developer[g]).sum::<f32>() / n;
        assert!(mean.abs() < 1e-5, "the level's typical program reads 0: {g} {mean}");
    }
    assert!(fbs_ids.iter().filter(|&&j| j != prog).all(|&j| w.programs[j].developer[ol] < 0.0));
    // A kid rated like them reads it in full; a four-star at a third.
    let kid = recruit(&mut w, &men);
    {
        let q = &mut w.people[kid];
        q.player.position = Position::OT;
        q.stars = 2;
    }
    let pull = developer::pull(&w.people[kid], &w.programs[prog]);
    assert!((pull - READ * read as f64).abs() < 1e-6, "{pull}");
    w.people[kid].stars = 4;
    let above = developer::pull(&w.people[kid], &w.programs[prog]);
    assert!((above - READ * ABOVE * read as f64).abs() < 1e-6, "{above}");
    // A tackle's record says nothing to a kicker or a man in the portal.
    w.people[kid].player.position = Position::K;
    assert_eq!(developer::pull(&w.people[kid], &w.programs[prog]), 0.0);
    w.people[kid].player.position = Position::OT;
    w.people[kid].stars = 2;
    w.people[kid].stage = Stage::College;
    w.people[kid].juco = false;
    assert_eq!(developer::pull(&w.people[kid], &w.programs[prog]), 0.0);
    w.people[kid].stage = Stage::HighSchool;
    // It moves his appeal through the development part.
    w.programs[prog].developer[ol] = 0.5;
    let high = crate::world::recruiting::appeal(&w, kid, prog, Some(0.0));
    w.programs[prog].developer[ol] = -0.5;
    let low = crate::world::recruiting::appeal(&w, kid, prog, Some(0.0));
    assert!(high > low, "{high} {low}");
    // A world from before the lane reads its record once on load; a newer
    // one keeps what it saved.
    for p in &mut w.programs {
        p.developer = [0.0; GROUP_COUNT];
    }
    developer::after_load(&mut w);
    assert!(w.programs[prog].developer.iter().all(|&x| x == 0.0), "a new world's file reads as saved");
    w.developer_rev = 0;
    developer::after_load(&mut w);
    assert!(w.programs[prog].developer[ol] > 0.5, "{:?}", w.programs[prog].developer);
    assert_eq!(w.developer_rev, developer::DEVELOPER_REV);
}

#[test]
fn the_press_writes_the_program_that_keeps_finding_them() {
    let mut w = seat("nfl");
    let year = w.year;
    let prog = fbs(&w);
    let men = pros_from(&mut w, prog, Position::DT, 4);
    only_drafted(&mut w, &men);
    for (k, &i) in men.iter().enumerate() {
        w.people[i].stars = if k == 3 { 5 } else { 2 };
        draft(&mut w, i, year - k as i32, 3 + k as u32);
    }
    // This spring's man was a two-star nobody else offered.
    w.people[men[0]].cal.offers = vec![prog];
    let d = w.today.add(1);
    let before = w.calendar.on(d).len();
    developer::after_draft(&mut w);
    let school = w.program_name(prog).to_string();
    let name = w.people[men[0]].name.clone();
    let said: Vec<String> = w.calendar.on(d).iter().skip(before).map(|e| e.text.clone()).collect();
    println!("{said:?}");
    let line = said.iter().find(|t| t.contains(&school)).expect("the press names the program");
    assert!(line.contains("three of its four draft picks in the last five drafts"), "{line}");
    assert!(line.contains("three stars or fewer"), "{line}");
    assert!(
        line.contains(&format!("This spring {name}, a two-star with no other offer, went in the third round.")),
        "{line}"
    );
    assert_eq!(said.len(), 1, "no FCS program has three such picks");
    // Two such picks aren't a story.
    let mut w2 = seat("nfl");
    let prog2 = fbs(&w2);
    let men2 = pros_from(&mut w2, prog2, Position::DT, 2);
    only_drafted(&mut w2, &men2);
    let y2 = w2.year;
    for &i in &men2 {
        w2.people[i].stars = 2;
        draft(&mut w2, i, y2, 4);
    }
    let d2 = w2.today.add(1);
    let before2 = w2.calendar.on(d2).len();
    developer::after_draft(&mut w2);
    assert_eq!(w2.calendar.on(d2).len(), before2);
}

#[test]
fn the_picks_point_counts_the_kids_rated_low_and_nobody_else_offered() {
    let mut w = seat("college");
    let year = w.year;
    let prog = w.seat.and_then(|s| s.program).unwrap();
    let men = pros_from(&mut w, prog, Position::IOL, 3);
    only_drafted(&mut w, &men);
    for (k, &i) in men.iter().enumerate() {
        w.people[i].stars = [2, 3, 5][k];
        draft(&mut w, i, year - 1 - k as i32, 2 + k as u32);
    }
    w.people[men[0]].cal.offers = vec![prog];
    let kid = recruit(&mut w, &men);
    w.people[kid].player.position = Position::OT;
    let sheet = claims::recruit(&w, kid, prog, Ear::Himself);
    let pt = sheet.get(Kind::PicksAtPosition).expect("his room's picks are a point");
    assert_eq!(pt.get("picks"), Some("3"));
    assert_eq!(pt.get("low"), Some("2"));
    assert_eq!(pt.get("low_words"), Some("two"));
    assert_eq!(pt.get("alone"), Some("1"));
    assert_eq!(pt.get("alone_words"), Some("one"));
    assert_eq!(pt.get("stars_line"), Some("three stars"));
    // A kicker's room carries no such count: his stars are a camp's.
    for &i in &men {
        w.people[i].player.position = Position::K;
    }
    w.people[kid].player.position = Position::K;
    w.folk.alumni = Alumni::default();
    let sheet = claims::recruit(&w, kid, prog, Ear::Himself);
    let pt = sheet.get(Kind::PicksAtPosition).expect("his room's picks are a point");
    assert_eq!((pt.get("picks"), pt.get("low"), pt.get("alone")), (Some("3"), Some("0"), Some("0")));
}

/// Your program's memory with a person at a level's points, met long ago.
fn stand(w: &mut World, prog: usize, who: Who, points: f32) {
    let d = w.today;
    let m =
        w.ground.entry(who, Holder::Program(prog as u32), || Memory::new(who, Holder::Program(prog as u32), 0.0, d));
    m.points = points;
    m.contacts = 6;
    m.met = d.add(-6 * 365);
    m.known_since = Some(d.add(-4 * 365));
}

#[test]
fn a_bloom_travels_from_his_coach_to_his_ties_and_his_area() {
    let (mut w, prog, h, kids) = super::ground_leads::world();
    let coach = people::head_coach_of(&w, h).unwrap();
    // Another school's coach in his area your program already knows.
    let h2 = (0..w.high_schools.len()).find(|&x| x != h && w.high_schools[x].coach.is_some()).unwrap();
    w.high_schools[h2].ground_area = w.high_schools[h].ground_area;
    let other = people::head_coach_of(&w, h2).unwrap();
    stand(&mut w, prog, other, 30.0);
    let d = w.today;
    finds::on_offer(&mut w, prog, kids[0], d);
    assert_eq!(w.ground.finds.len(), 1, "a two-star with no offers is your find");
    assert!(w.ground.travel.is_empty());
    // A fourth star: a small bloom.
    let i0 = crate::world::scouting::place(&w, kids[0]).unwrap();
    w.people[i0].stars = 4;
    finds::day(&mut w, prog, d.add(1));
    assert_eq!(w.ground.finds[0].steps, 1);
    let last = w.people[i0].name.split_whitespace().last().unwrap().to_string();
    let heard = format!("he heard you were the first to believe in {last}");
    println!("{:?}", w.ground.travel);
    assert!(!w.ground.travel.is_empty());
    assert!(w.ground.travel.iter().all(|t| t.words == heard && t.good && t.to != coach));
    assert!(w.ground.travel.iter().all(|t| !matches!(t.to, Who::Family(_))), "his family was told with him");
    let to_other = w.ground.travel.iter().find(|t| t.to == other).expect("his area hears it");
    assert!(!to_other.close);
    assert!((to_other.by - finds::TELLER[0] * crate::world::ground::word::AREA_SHARE).abs() < 1e-6);
    // It lands as standing with the man who heard it.
    let before = standing::points(&w, other, Holder::Program(prog as u32));
    crate::world::ground::word::day(&mut w, d.add(30));
    assert!(standing::points(&w, other, Holder::Program(prog as u32)) > before);
    // Your record as a finder: one find, a small bloom, a name.
    let r = finds::record(&w);
    assert_eq!((r.finds, r.small, r.blooms, r.big, r.lost), (1, 1, 0, 0, 0));
    assert!((r.name - w.ground.finder).abs() < 1e-6 && r.name > 0.0);
}

#[test]
fn a_coach_calls_the_finder_first_on_a_raw_kid_within_his_level() {
    let (mut w, prog, h, kids) = super::ground_leads::world();
    let who = people::head_coach_of(&w, h).unwrap();
    let Who::Coach(c) = who else { unreachable!() };
    // A busy school's loyal coach: he calls in order, the closest first.
    w.high_schools[h].prestige = 0.8;
    w.high_schools[h].national = false;
    w.coaches[c as usize].personality.loyalty = 20.0;
    let rivals: Vec<usize> = (0..w.programs.len())
        .filter(|&j| j != prog && w.programs[j].division == Division::FBS && w.programs[j].head_coach.is_some())
        .take(3)
        .collect();
    // Two staffs Trusted and closer to him than you, one Home.
    w.programs[rivals[0]].hs_pipeline.insert(h, (0.8, 2030));
    w.programs[rivals[1]].hs_pipeline.insert(h, (0.75, 2030));
    stand(&mut w, prog, who, 52.0);
    assert_eq!(standing::level(&w, prog, who), Level::Trusted);
    let d = w.today;
    let make =
        |w: &World, once: u64| news::make(w, kids[0], What::Grew(20), "He grew.".into(), d, Some(who), h, None, once);
    // No name as a finder: you hear third, behind the closer staffs.
    let n = make(&w, 0);
    assert_eq!(n.place, 3);
    assert_ne!(n.you.why, Why::Finder);
    // A name as a finder: on a raw kid he calls you first within the level
    // most days (a big name about 0.99 of them).
    assert_eq!(finds::first_call(0.0), 0.0);
    assert!((finds::first_call(finds::FIRST_CALL_HALF) - 0.5).abs() < 1e-6);
    w.ground.finder = 1000.0;
    let firsts = (0..20u64).filter(|&o| make(&w, o).you.why == Why::Finder).count();
    assert!(firsts >= 18, "{firsts} of 20");
    let n = (0..20u64).map(|o| make(&w, o)).find(|n| n.you.why == Why::Finder).unwrap();
    assert_eq!(n.place, 1);
    assert!(n.you.day <= n.order[1].day);
    let words = news::why_words(&w, &n);
    println!("{words}");
    assert!(words.contains("first call"), "{words}");
    // Never past a staff he stands closer to by level: a Home staff first.
    w.programs[rivals[2]].hs_pipeline.insert(h, (0.97, 2030));
    let n = (0..20u64).map(|o| make(&w, o)).find(|n| n.you.why == Why::Finder).unwrap();
    assert_eq!(n.place, 2);
    assert_eq!(n.order[0].prog as usize, rivals[2]);
    let words = news::why_words(&w, &n);
    println!("{words}");
    assert!(words.contains("One staff closer to him heard first."), "{words}");
    // A kid the world rates well: no lift.
    let i0 = crate::world::scouting::place(&w, kids[0]).unwrap();
    w.people[i0].stars = 4;
    assert!((0..20u64).all(|o| make(&w, o).you.why != Why::Finder));
}
