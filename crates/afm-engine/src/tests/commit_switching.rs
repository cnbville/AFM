//! Commitments break all year, both ways (recruiting gap 4): a recruit who
//! changes his mind before he can sign, and a school that moves on.

use crate::calendar::Date;
use crate::same::Same;
use crate::world::front_office::class_places::{self, Told};
use crate::world::ground::race;
use crate::world::recruiting::{self, knows_campus, reopen, word_bar};
use crate::world::{CommitTiming, Stage, Visit, World, portal_room};

fn seat() -> (World, usize) {
    let mut w = super::legacy::seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    (w, mine)
}

/// A recruit of the class signing next, committed to `j` since `since`.
fn commit(w: &mut World, skip: usize, j: usize, since: Date) -> usize {
    let class = recruiting::next_class(w);
    let i = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).nth(skip).unwrap();
    let p = &mut w.people[i];
    p.class_of = class;
    p.cal.commit = Some((j, since, false));
    p.cal.commit_timing = Some(CommitTiming::Late);
    p.cal.offers = vec![j];
    i
}

/// Another school a recruit could leave for.
fn other(w: &World, mine: usize) -> usize {
    (0..w.programs.len())
        .find(|&j| {
            j != mine && w.programs[j].division == w.programs[mine].division && w.programs[j].head_coach.is_some()
        })
        .unwrap()
}

#[test]
fn a_loyal_kid_gives_his_word_more_weight_than_a_shopped_one() {
    let (mut w, mine) = seat();
    let today = w.today;
    let i = commit(&mut w, 0, mine, today);
    let mut p = w.people[i].clone();
    let mut bar = |loyalty: u8, ego: u8| {
        let t = &mut p.player.personality.traits;
        (t.loyalty, t.ego, t.ambition) = (loyalty, ego, ego);
        word_bar(7, &p)
    };
    let (loyal, shopped) = (bar(18, 4), bar(3, 18));
    assert!(loyal > 2.0 * shopped, "{loyal} against {shopped}");
    assert!(shopped > 0.0 && loyal < 1.0, "a switch is always possible, never free");
}

#[test]
fn an_old_commitment_flips_and_a_fresh_one_holds() {
    let (mut w, mine) = seat();
    let to = other(&w, mine);
    let d = w.today;
    let old = commit(&mut w, 0, mine, d.add(-60));
    let fresh = commit(&mut w, 1, mine, d.add(-2));
    for i in [old, fresh] {
        let id = w.people[i].player.id;
        w.announcements.push((d, i, id, to, false));
    }
    let flips = w.log.flips;
    recruiting::announce_commitments(&mut w, d);
    assert_eq!(w.people[old].cal.commit.map(|c| c.0), Some(to), "he flips");
    assert_eq!(w.people[fresh].cal.commit.map(|c| c.0), Some(mine), "he chose again since");
    assert_eq!(w.log.flips, flips + 1);
    let note = w.people[old].notes.last().unwrap();
    assert!(note.starts_with("Flipped his commitment from") && note.contains(": "), "the note says why: {note}");
}

#[test]
fn he_sees_a_school_before_he_flips_to_it() {
    let (mut w, mine) = seat();
    let far = (0..w.programs.len())
        .max_by(|&a, &b| {
            let miles = |j: usize| crate::world::geo::miles(w.programs[mine].state, w.programs[j].state);
            miles(a).same_cmp(&miles(b)).then(b.cmp(&a))
        })
        .unwrap();
    let d = w.today;
    let i = commit(&mut w, 0, mine, d.add(-60));
    w.people[i].home_state = w.programs[mine].state;
    // From the town nearest his school's campus.
    let near = |h: usize| {
        crate::world::recruiting::campus_miles(
            crate::world::recruiting::home_place(&w.high_schools, h, 0),
            &w.programs[mine],
        )
    };
    w.people[i].hs = (0..w.high_schools.len()).min_by(|&a, &b| near(a).same_cmp(&near(b)).then(a.cmp(&b))).unwrap();
    assert!(!knows_campus(&w.high_schools, &w.people[i], &w.programs[far]));
    let mut seen = w.people[i].clone();
    seen.cal.visits.push((far, d, Visit::Unofficial));
    assert!(knows_campus(&w.high_schools, &seen, &w.programs[far]));
    reopen(&mut w, i, far);
    let p = &w.people[i];
    assert!(p.cal.commit.is_none(), "his recruitment is open");
    assert!(p.cal.offers.contains(&mine), "the old offer stands");
    assert_eq!(p.cal.commit_timing, Some(CommitTiming::Early), "and he decides by December");
    assert!(p.notes.last().unwrap().contains("backed off his commitment"));
}

#[test]
fn you_hear_it_before_a_commit_of_yours_leaves() {
    let (mut w, mine) = seat();
    let to = other(&w, mine);
    let d = w.today;
    let i = commit(&mut w, 0, mine, d.add(-60));
    let id = w.people[i].player.id;
    assert!(!race::leaving(&mut w, i, to, d), "the first week is a warning");
    let x = w.ground.race.wavers.iter().find(|x| x.id == id).expect("he wavers");
    assert_eq!(x.rival as usize, to);
    assert!(!race::leaving(&mut w, i, to, d.add(1)), "not the next morning");
    w.today = d.add(1);
    race::fight(&mut w, id).expect("one call to hold him");
    assert!(race::fight_hold(&w, id, mine, d.add(7)) > 0.0, "and the call counts");
    assert!(race::leaving(&mut w, i, to, d.add(7)), "he goes a week later if he still wants to");
}

#[test]
fn a_staff_drops_a_commitment_only_for_a_clearly_better_recruit() {
    let (mut w, mine) = seat();
    let j = other(&w, mine);
    let d = w.today;
    let kid = commit(&mut w, 0, j, d);
    let head = w.programs[j].head_coach.unwrap();
    assert!(!portal_room::clear_upgrade(&w, j, 1.0), "two kids it can't tell apart");
    assert!(portal_room::clear_upgrade(&w, j, 12.0));
    let dropped = |w: &mut World, loyalty: f64, temper: f64| {
        let q = &mut w.coaches[head].personality;
        (q.loyalty, q.temper, q.ambition) = (loyalty, temper, temper);
        (0..w.people.len()).filter(|&b| b != kid && portal_room::moves_on(w, j, kid, b, 12.0)).count()
    };
    let (hard, loyal) = (dropped(&mut w, 3.0, 18.0), dropped(&mut w, 19.0, 4.0));
    assert!(hard > loyal, "his head coach's makeup: {hard} against {loyal}");
    assert!(hard < w.people.len() / 2, "most commitments stand: {hard} of {}", w.people.len());
}

/// What a staff's word holds against (`word_kept`): a gap no staff mistakes,
/// more from a loyal coach and for a kid from home, and at your school
/// whatever comes, since letting a commitment go is yours.
#[test]
fn a_staffs_word_gives_way_only_to_a_far_better_man() {
    let (mut w, mine) = seat();
    let j = other(&w, mine);
    let d = w.today;
    let kid = commit(&mut w, 0, j, d);
    let head = w.programs[j].head_coach.unwrap();
    let away = (0..w.states.len()).find(|&s| s != w.programs[j].state).unwrap();
    let mut word = |loyalty: f64, temper: f64, home: bool| {
        let q = &mut w.coaches[head].personality;
        (q.loyalty, q.temper, q.ambition) = (loyalty, temper, temper);
        w.people[kid].home_state = if home { w.programs[j].state } else { away };
        portal_room::word_kept(&w, j, kid)
    };
    let (middling, hard, loyal) = (word(10.0, 10.0, false), word(3.0, 18.0, false), word(19.0, 4.0, false));
    assert!(hard < middling && middling < loyal, "{hard}, {middling}, {loyal}");
    assert!(hard >= 1.0, "never for a man near him: {hard}");
    assert!(word(10.0, 10.0, true) > middling, "a kid from home");
    let yours = commit(&mut w, 1, mine, d);
    assert!(portal_room::word_kept(&w, mine, yours) >= loyal, "yours stand");
}

#[test]
fn a_man_told_in_time_is_free_with_his_reason_on_his_card() {
    let (mut w, mine) = seat();
    let j = other(&w, mine);
    let d = w.today;
    for (n, told, words) in [(0, Told::InTime, "time to find another school"), (1, Told::Better, "another recruit")] {
        let i = commit(&mut w, n, j, d.add(-90));
        let before = w.log.no_place;
        class_places::no_place(&mut w, i, j, d, told);
        assert!(w.people[i].cal.commit.is_none() && !w.people[i].cal.offers.contains(&j));
        assert!(w.people[i].notes.last().unwrap().contains(words));
        assert_eq!(w.log.no_place, before + 1);
    }
}

/// The spring's class plan reads the season to come, as fall camp will: an
/// arrival who will sit behind others may leave in the winter window. Read
/// from last season's roles he had none, and every class grew by a third
/// the morning camp opened.
#[test]
fn a_spring_plan_reads_the_season_to_come() {
    let (mut w, mine) = seat();
    let year = w.dates.season;
    w.today = Date::ymd(year, 7, 1);
    w.programs[mine].roster.clear();
    let room: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool && p.player.position == crate::positions::Position::WR
        })
        .take(12)
        .collect();
    assert_eq!(room.len(), 12);
    for &i in &room {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(mine);
        p.class_of = year;
        p.college_seasons = 0;
        p.redshirt_used = true;
        p.last_role = None;
        p.walk_on = false;
        w.programs[mine].roster.push(i);
    }
    let sure = |w: &World| recruiting::class_chances(w, mine).iter().filter(|c| c.1 > 0.999).count();
    let spring = sure(&w);
    for (i, role) in crate::world::season::program_chart(&w, &w.programs[mine], &w.seat_order()) {
        w.people[i].last_role = Some(role);
    }
    w.today = w.dates.fall_camp.add(1);
    let camp = sure(&w);
    assert!(spring < 12, "a man down the chart may leave: {spring} of 12 sure to be back");
    assert_eq!(spring, camp, "camp opens on the same read");
}
