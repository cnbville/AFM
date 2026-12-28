//! The room at his spot, read against him (room read lane RR1,
//! `docs/design/room-read.md`): a far better five-star in a full room reads
//! it open and believes a start, an emptier or weaker room reads better, a
//! kid with better men ahead of him reads it shut whatever the headcount, a
//! quarterback's rivals count by how close they are to him, and a boy's
//! high school film is never read as college play.

use super::legacy::seat;
use crate::player::{DepthLabel, Events, Level, OptF64, OptIdx, PlayingTime, SeasonRecord};
use crate::positions::Position;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::folk::claims::{self, Ear, Kind, Tier};
use crate::world::folk::pledge;
use crate::world::folk::scene::{self, Kind as Scenes, Scene};
use crate::world::folk::{ai_promise, dialogue, pitch};
use crate::world::{Stage, World, spot_room};

/// A season on his file.
pub(super) fn season(w: &World, i: usize, level: Level, play: f64) -> SeasonRecord {
    let p = &w.people[i].player;
    SeasonRecord {
        age: p.age,
        level,
        position: p.position,
        playing_time: PlayingTime::Starter,
        overall_start: play,
        overall: play,
        potential: play,
        performance: Some(play).into(),
        level_rating: None,
        level_rating_end: None,
        coaching: 10.0,
        events: Events::default(),
        games_missed: 0,
        adjustment: OptF64::NONE,
        spring_gain: OptF64::NONE,
        spring_open: OptF64::NONE,
        team: OptIdx::NONE,
        depth: DepthLabel::NONE,
        situation: OptF64::NONE,
        results: OptF64::NONE,
    }
}

/// Your FBS program, one recruit at `pos` with `stars` and film of `film`,
/// and three other FBS schools on his list with nobody at his spot.
fn recruit(pos: Position, stars: u8, film: f64) -> (World, usize, Vec<usize>, usize) {
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    for _ in 0..2 {
        w.add_class_aged(17);
    }
    let class = crate::world::recruiting::next_class(&w);
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let others: Vec<usize> = (0..w.programs.len())
        .filter(|&j| j != mine && w.programs[j].division == Division::FBS && w.programs[j].roster.is_empty())
        .take(3)
        .collect();
    let row = season(&w, i, Level::HS, film);
    let p = &mut w.people[i];
    p.player.position = pos;
    p.stars = stars;
    p.class_of = class;
    p.player.history.push(row);
    p.last_performance = Some(film).into();
    p.cal.offers = others.clone();
    w.programs[mine].roster.clear();
    // A usual offense: Air Force's own starts three backs and two receivers
    // (`tests::option_staff`).
    w.programs[mine].installed.off = 0;
    (w, mine, others, i)
}

/// Sophomores at `pos` on program `j`, each with the play he showed.
fn men(w: &mut World, j: usize, pos: Position, plays: &[f64]) {
    let boys: Vec<usize> = (0..w.people.len())
        .rev()
        .filter(|&k| w.people[k].stage == Stage::HighSchool && w.people[k].cal.offers.is_empty())
        .take(plays.len())
        .collect();
    let year = w.year;
    for (&k, &x) in boys.iter().zip(plays) {
        let row = season(w, k, Level::FBS, x);
        let q = &mut w.people[k];
        q.stage = Stage::College;
        q.college = Some(j);
        q.college_seasons = 1;
        q.class_of = year - 1;
        q.player.position = pos;
        q.player.history.push(row);
        q.last_performance = Some(x).into();
        w.programs[j].roster.push(k);
    }
}

/// A home visit with him today, opened.
fn visit(w: &mut World, i: usize, mine: usize) -> Scene {
    let (id, today) = (w.people[i].player.id, w.today);
    dialogue::home_visit_set(w, id, mine, today);
    let s = w.folk.scenes.iter().rev().find(|s| s.kind == Scenes::HomeVisit && s.a == id as u64 && !s.done).unwrap().id;
    scene::open(w, s).expect("the visit opens")
}

#[test]
fn a_far_better_five_star_reads_a_full_room_open_and_believes_a_start() {
    let (mut w, mine, _, i) = recruit(Position::WR, 5, 72.0);
    men(&mut w, mine, Position::WR, &[58.0; 8]);
    let r = spot_room::room(&w, i, mine);
    assert_eq!((r.staying, r.ahead(), r.starters), (8, 0, 3));
    assert!(r.clear() && !r.shut(), "{r:?}");
    // Three schools on his list have nobody at his spot at all, and yours
    // is still no weak point.
    let sheet = claims::recruit(&w, i, mine, Ear::Himself);
    let pt = sheet.get(Kind::Room).unwrap();
    assert!(pt.tier().unwrap() >= Tier::Strong, "{pt:?}");
    assert!(pt.is("way", "clear") && pt.is("depth", "open"));
    assert_eq!((pt.get("staying"), pt.get("ahead")), (Some("8"), Some("0")));
    let start = pledge::parts(&w, pledge::Kind::Start, i, mine, Ear::Himself);
    assert!(start.likely >= 0.9, "{start:?}");
    // A coach at another school reads the same room.
    assert_eq!(ai_promise::room(&w, i, mine), r);
    let s = visit(&mut w, i, mine);
    assert!(!pitch::place_shut(&w, &s));
    assert_eq!(pitch::unbacked(&w, &s, "start", 0.8), None);
}

#[test]
fn a_kid_behind_the_men_who_stay_reads_the_same_room_shut() {
    let (mut w, mine, _, i) = recruit(Position::WR, 2, 48.0);
    men(&mut w, mine, Position::WR, &[58.0; 8]);
    let r = spot_room::room(&w, i, mine);
    assert_eq!(r.ahead(), 8);
    assert!(r.shut() && !r.clear());
    let sheet = claims::recruit(&w, i, mine, Ear::Himself);
    let pt = sheet.get(Kind::Room).unwrap();
    assert!(pt.is("way", "shut") && pt.is("depth", "crowded"));
    assert_eq!(pt.tier(), Some(Tier::Weak), "his other schools have nobody at his spot");
    let s = visit(&mut w, i, mine);
    assert!(pitch::place_shut(&w, &s));
    assert!(pitch::unbacked(&w, &s, "start", 0.8).is_some());
    assert!(pitch::unbacked(&w, &s, "role", 0.8).is_some());
    // Men about his level: neither shut nor clear, so nobody can call a
    // word on his place false.
    let (mut w, mine, _, i) = recruit(Position::CB, 3, 60.0);
    men(&mut w, mine, Position::CB, &[58.0, 56.0]);
    let r = spot_room::room(&w, i, mine);
    assert!(!r.shut() && !r.clear(), "{r:?}");
    let s = visit(&mut w, i, mine);
    assert_eq!(pitch::place(&w, &s), None);
    // One man is a shut room too when only one plays and he is better.
    let (mut w, mine, _, i) = recruit(Position::RB, 3, 55.0);
    men(&mut w, mine, Position::RB, &[75.0]);
    let r = spot_room::room(&w, i, mine);
    assert!(r.shut() && r.odds().start < 0.1 && r.odds().role > 0.8, "a back behind one man still plays: {r:?}");
}

#[test]
fn a_weaker_room_reads_better() {
    let (mut w, mine, others, i) = recruit(Position::CB, 4, 62.0);
    men(&mut w, mine, Position::CB, &[70.0, 68.0, 66.0, 60.0]);
    men(&mut w, others[0], Position::CB, &[64.0, 62.0, 60.0, 54.0]);
    men(&mut w, others[1], Position::CB, &[56.0, 54.0, 52.0, 50.0]);
    let size = |j: usize| spot_room::room(&w, i, j).size();
    assert!(size(mine) < size(others[0]) && size(others[0]) < size(others[1]));
    let likely = |j: usize| pledge::parts(&w, pledge::Kind::Start, i, j, Ear::Himself).likely;
    assert!(likely(mine) < likely(others[0]) && likely(others[0]) < likely(others[1]));
}

#[test]
fn a_quarterbacks_rivals_count_by_how_close_they_are_to_him() {
    let rivals = |stars: u8, film: f64| {
        let (mut w, mine, _, i) = recruit(Position::QB, stars, film);
        men(&mut w, mine, Position::QB, &[60.0, 48.0]);
        // The room's best man was a five-star: his play is what counts.
        let k = w.programs[mine].roster[0];
        w.people[k].stars = 5;
        let sheet = claims::recruit(&w, i, mine, Ear::Himself);
        let pt = sheet.get(Kind::QbRivals).unwrap().clone();
        (pt.get("rivals").unwrap().parse::<u32>().unwrap(), pt.proof.unwrap())
    };
    let (none, best) = rivals(5, 72.0);
    let (one, even) = rivals(4, 60.0);
    let (two, behind) = rivals(3, 50.0);
    assert_eq!((none, one, two), (0, 1, 2));
    assert!(best.strength > even.strength && even.strength > behind.strength);
    assert!(best.tier >= Tier::Strong, "nobody near him: never a weak point");
}

#[test]
fn a_freshman_yet_to_play_reads_on_his_film_and_the_lift() {
    let (mut w, mine, _, i) = recruit(Position::LB, 3, 60.0);
    // A boy of the same stars and film who has just joined you reads as the
    // recruit does, a year of growth ahead of him.
    men(&mut w, mine, Position::LB, &[60.0]);
    let k = w.programs[mine].roster[0];
    w.people[k].player.history.last_mut().unwrap().level = Level::HS;
    w.people[k].stars = 3;
    let read = |w: &World, i: usize| spot_room::read(w, &w.people[i]);
    let gap = read(&w, k) - read(&w, i);
    assert!((gap - spot_room::FIRST_YEAR).abs() < 0.7, "{gap}");
    // Men who played a first season after their film set the lift.
    let before = read(&w, i);
    men(&mut w, mine, Position::LB, &[70.0; 20]);
    let class: Vec<usize> = w.programs[mine].roster[1..].to_vec();
    assert_eq!(class.len(), 20);
    for k in class {
        w.people[k].stars = 3;
        let row = season(&w, k, Level::HS, 60.0);
        w.people[k].player.history.insert(0, row);
    }
    spot_room::refresh(&mut w);
    assert!((read(&w, i) - 70.0).abs() < 0.7, "{before} then {}", read(&w, i));
}

#[test]
fn a_man_reads_at_his_schools_level() {
    let (mut w, mine, _, _) = recruit(Position::S, 3, 60.0);
    men(&mut w, mine, Position::S, &[60.0]);
    let k = w.programs[mine].roster[0];
    let at = |w: &World| spot_room::read(w, &w.people[k]);
    let here = at(&w);
    // He played it in the FBS: a Division III room sees that season as a
    // better one than its own men's.
    w.programs[mine].division = Division::D3;
    assert!((at(&w) - here - 7.0).abs() < 1e-6);
    // A Division III man in a Division III room reads as the FBS man does
    // in his own: what he showed, with no step.
    w.people[k].player.history.last_mut().unwrap().level = Level::SmallCollege;
    assert!((at(&w) - here).abs() < 1e-6);
    // The step up to the FBS from the small colleges.
    w.programs[mine].division = Division::FBS;
    assert!((at(&w) - here + 5.0).abs() < 1e-6);
}

// ----- Room read lane RR2: his choice reads the same room.

#[test]
fn his_choice_weighs_the_room_he_talks_about() {
    let (mut w, mine, others, i) = recruit(Position::WR, 5, 72.0);
    men(&mut w, mine, Position::WR, &[58.0; 8]);
    men(&mut w, others[0], Position::WR, &[76.0, 74.0, 72.0]);
    // The full room of weaker men is open to him; three better men shut
    // the emptier one.
    let open = |w: &World, j: usize| spot_room::open(w, i, j);
    let size = |w: &World, j: usize| spot_room::felt(w, i, j).years(3).size();
    assert!(size(&w, mine) > 0.85, "{}", size(&w, mine));
    assert!(size(&w, others[0]) < 0.75 && size(&w, mine) > size(&w, others[0]) + 0.2, "{}", size(&w, others[0]));
    // On the school grades' scale in his choice.
    assert!((open(&w, mine) - (0.55 + 0.44 * size(&w, mine))).abs() < 1e-12);
    // The staff's case, the race page and signing day read that number, not
    // the school-wide grade.
    w.programs[mine].grades[crate::world::program::GradeCat::PlayingTime as usize] = 0.0;
    assert_eq!(crate::world::folk::case::backing(&w, i, mine)[0], open(&w, mine));
    let parts = crate::world::recruiting::reason_parts(&w, i, mine, Some(0.0));
    assert!((parts[1].1 - open(&w, mine) * 0.84).abs() < 1e-9, "{parts:?}");
    for j in [mine, others[0], others[1]] {
        assert!((crate::world::recruiting::signing_room(&w, i, j) - open(&w, j)).abs() < 1e-12);
    }
    // And the point he makes about the room has the same size.
    let sheet = claims::recruit(&w, i, mine, Ear::Himself);
    let pt = sheet.get(Kind::Room).unwrap();
    assert!((pt.proof.unwrap().strength as f64 - size(&w, mine)).abs() < 1e-6, "{pt:?}");
}

#[test]
fn a_man_ahead_counts_by_the_seasons_he_has_left() {
    let (mut w, mine, others, i) = recruit(Position::CB, 3, 60.0);
    men(&mut w, mine, Position::CB, &[68.0, 68.0]);
    men(&mut w, others[0], Position::CB, &[68.0, 68.0]);
    // The same two better men, one room's a year older.
    let arrive = spot_room::arrival(&w, &w.people[i]);
    let young = spot_room::left_at(&w, &w.people[w.programs[mine].roster[0]], arrive);
    let roster = w.programs[others[0]].roster.clone();
    for k in roster {
        let q = &mut w.people[k];
        q.class_of -= 1;
        q.college_seasons += 1;
        let old = spot_room::left_at(&w, &w.people[k], arrive);
        assert!(old >= 1 && old < young, "{old} {young}");
    }
    let (young, old) = (spot_room::room(&w, i, mine), spot_room::room(&w, i, others[0]));
    assert_eq!((young.ahead(), old.ahead()), (2, 2), "both rooms shut him out his first fall");
    assert!(spot_room::open(&w, i, others[0]) > spot_room::open(&w, i, mine) + 0.03);
    // A man with no season left by then has left the room.
    let k = w.programs[others[0]].roster[0];
    w.people[k].college_seasons = 9;
    assert_eq!(spot_room::left_at(&w, &w.people[k], arrive), 0);
    assert_eq!(spot_room::room(&w, i, others[0]).leaving, 1);
}

#[test]
fn a_sure_kid_shrugs_off_a_close_rival_and_an_unsure_one_fears_him() {
    let (mut w, mine, _, i) = recruit(Position::RB, 3, 60.0);
    men(&mut w, mine, Position::RB, &[59.0]);
    let room = spot_room::room(&w, i, mine);
    let at = |w: &mut World, c: f64| {
        w.people[i].player.personality.competitiveness = c;
        spot_room::felt(w, i, mine).men[0]
    };
    let (sure, even, unsure) = (at(&mut w, 20.0), at(&mut w, 10.5), at(&mut w, 1.0));
    assert!(sure < even && even < unsure, "{sure} {even} {unsure}");
    assert!((even - room.men[0]).abs() < 1e-12, "a kid in the middle reads it as the public does");
    assert!(unsure - sure < 0.25, "a little: {sure} to {unsure}");
    // The public's room, what you could back, doesn't move with him.
    assert_eq!(spot_room::room(&w, i, mine), room);
}

/// A class's kids by their place among the kids of their stars: the whole
/// class read in one walk gives each kid the place he reads alone, with
/// kids who have left the world, a star that moved since the rating, and a
/// kid listed twice.
#[test]
fn a_classs_places_read_in_one_walk_are_each_kids_own() {
    let (mut w, _, _, i) = recruit(Position::WR, 4, 60.0);
    let class = w.people[i].class_of;
    let kids: Vec<usize> = (0..w.people.len()).filter(|&k| w.people[k].stage == Stage::HighSchool).take(120).collect();
    assert_eq!(kids.len(), 120);
    let gone = w.people.last().unwrap().player.id + 50;
    let mut ids = Vec::new();
    for (n, &k) in kids.iter().enumerate() {
        w.people[k].class_of = class;
        w.people[k].stars = 5 - (n / 30) as u8;
        ids.push(w.people[k].player.id);
        if n % 13 == 0 {
            ids.push(gone + n as u32);
        }
    }
    w.people[kids[40]].stars = 2;
    w.people[kids[99]].stars = 5;
    ids.push(ids[7]);
    w.scouting.rankings.classes.push(crate::world::scouting::services::ClassRanks {
        class_of: class,
        date: w.today,
        ids,
        prev_date: None,
        prev: Vec::new(),
        boards: Vec::new(),
    });
    let all = spot_room::places_among(&w, class);
    assert_eq!(all.len(), 120, "every kid still here once");
    for &k in &kids {
        let p = &w.people[k];
        assert_eq!(all.get(&p.player.id).copied(), spot_room::place_among(&w, p), "kid {k}, {} stars", p.stars);
    }
    // A read with them kept is the read without.
    let alone: Vec<u64> = kids.iter().map(|&k| spot_room::read(&w, &w.people[k]).same_bits()).collect();
    let _kept = crate::world::recruiting::PaidScope::open(&w);
    let kept: Vec<u64> = kids.iter().map(|&k| spot_room::read(&w, &w.people[k]).same_bits()).collect();
    assert_eq!(alone, kept);
}

/// A recruit's fact sheet reads his other schools' money, and each school's
/// money how many places its class has. The places its staff holds for the
/// winter window (`transfer_habit`) are a signing stage's, read off every
/// college roster in the country, and no sheet asks for them: until
/// 2026-12-24 each school on his list read them again, and a career's day in
/// July took minutes on a full world.
#[test]
fn a_fact_sheet_reads_no_staffs_habits() {
    let (mut w, mine, _, i) = recruit(Position::WR, 3, 60.0);
    let paid: Vec<usize> = (0..w.programs.len())
        .filter(|&j| j != mine && w.programs[j].division == Division::FBS && w.programs[j].plays(w.year + 1))
        .take(40)
        .collect();
    assert_eq!(paid.len(), 40);
    for &j in &paid {
        w.programs[j].collective.budget = 2e6;
    }
    w.people[i].cal.offers = paid;
    let count = |n: &std::sync::atomic::AtomicUsize| n.load(std::sync::atomic::Ordering::Relaxed);
    let before = (count(&w.paid_memo.habit_reads), count(&w.paid_memo.opened));
    claims::recruit(&w, i, mine, Ear::Himself);
    assert_eq!(count(&w.paid_memo.habit_reads), before.0, "the staffs' habits");
    assert_eq!(count(&w.paid_memo.opened), before.1 + 1, "every school's line once for the sheet");
}
