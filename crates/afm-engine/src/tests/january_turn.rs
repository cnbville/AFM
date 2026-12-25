//! The January turn (last college pass, piece 5): from January 2 a season
//! counts as played, but the plan for next fall counts it once, a team
//! still in its playoff keeps its classes and its numbers, and the portal's
//! opening day knows a window that is under way.

use super::portal_tape::{kicker, world};
use crate::calendar::Date;
use crate::calendar::anchors::eligibility_day;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::college::{self, Bracket};
use crate::world::data::Division;
use crate::world::schedule::{Game, GameKind};
use crate::world::stories::{TeamKey, numbers};
use crate::world::{World, eligibility as el, needs, portal_day};

/// Your program with two kickers who have just played: a fourth-year man
/// with a fifth season to come and a fifth-year man in his last. The
/// season is counted on its day, your team still in the playoff bracket
/// when `alive`.
fn january(alive: bool) -> (World, usize, usize, usize) {
    let (mut w, mine, free, others) = world(0);
    let year = w.year;
    let (stays, last) = (free[0], free[1]);
    for (i, school_year) in [(stays, 4), (last, 5)] {
        kicker(&mut w, i, mine, 40.0);
        let p = &mut w.people[i];
        p.class_of = year - school_year + 1;
        // The fifth-year man sat one year as a redshirt.
        p.college_seasons = 3;
        p.cal.count_pending = true;
    }
    let mut cs = college::new_season(&w);
    assert_eq!(cs.year, year);
    for i in [stays, last] {
        cs.snaps.insert(w.people[i].player.id, (0, 12));
    }
    if alive {
        let final_day = Date::ymd(year + 1, 1, 20);
        cs.brackets.push(Bracket {
            division: Division::FBS,
            slots: vec![Some(mine), Some(others[0])],
            dates: vec![vec![final_day]],
            names: Vec::new(),
            neutral_from: 0,
            round: 0,
            pending: Vec::new(),
            seed: [(mine, 1), (others[0], 2)].into_iter().collect(),
            champion: None,
            state: false,
        });
        cs.games.push(Game::new(final_day, mine, others[0], Division::FBS, GameKind::Title));
    }
    w.college = Some(cs);
    w.today = eligibility_day(year);
    college::settle_eligibility(&mut w);
    w.today = w.today.add(4);
    (w, mine, stays, last)
}

#[test]
fn a_man_with_a_season_to_come_is_in_next_falls_plan_all_winter() {
    let (mut w, mine, stays, last) = january(false);
    let year = w.year;
    let open = |w: &World, i: usize, fall: i32| el::seasons_open(w, &w.people[i], Division::FBS, fall);
    assert_eq!([open(&w, stays, year + 1), open(&w, stays, year + 2)], [1, 0]);
    assert_eq!([open(&w, last, year), open(&w, last, year + 1)], [1, 0]);
    let gone = |w: &World, i: usize| {
        let m = needs::seat_map(w).unwrap();
        m.men.iter().find(|m| m.i == i).map(|m| m.gone.clone())
    };
    let coming = gone(&w, stays).expect("your staff has a read of its own man");
    assert_eq!(coming, Some((2, format!("runs out of eligibility after {}", year + 1))));
    let done = gone(&w, last).unwrap();
    assert_eq!(done, Some((1, format!("runs out of eligibility after {year}"))));
    // The answer is the same the day before the count.
    for i in [stays, last] {
        w.people[i].college_seasons -= 1;
        w.people[i].cal.count_pending = true;
    }
    w.college.as_mut().unwrap().settled = None;
    w.today = eligibility_day(year).add(-1);
    assert_eq!([open(&w, stays, year), open(&w, stays, year + 1), open(&w, stays, year + 2)], [2, 1, 0]);
    assert_eq!([open(&w, last, year), open(&w, last, year + 1)], [1, 0]);
    assert_eq!(gone(&w, stays), Some(coming));
    assert_eq!(gone(&w, last), Some(done));
    let _ = mine;
}

#[test]
fn a_redshirt_under_the_old_rules_loses_no_season_for_the_one_he_sits() {
    let (mut w, _, i, _) = january(false);
    // The junior colleges keep redshirts, and give a man two seasons.
    let p = &mut w.people[i];
    p.class_of = w.year;
    p.college_seasons = 0;
    p.redshirt_used = true;
    p.cal.count_pending = false;
    w.college.as_mut().unwrap().settled = None;
    w.today = w.dates.fall_camp.add(60);
    let next = el::seasons_open(&w, &w.people[i], Division::JUCO, w.year + 1);
    assert_eq!(next, 2, "both of them are still to come there");
    w.people[i].cal.count_pending = true;
    assert_eq!(el::seasons_open(&w, &w.people[i], Division::JUCO, w.year + 1), 1);
    // Division III has none: the year counts though he sits it.
    w.people[i].cal.count_pending = false;
    assert_eq!(el::seasons_open(&w, &w.people[i], Division::D3, w.year + 1), 3);
}

#[test]
fn a_team_in_the_playoff_keeps_its_classes_until_its_last_game() {
    let (mut w, mine, stays, last) = january(true);
    let year = w.year;
    let class = |w: &World, i: usize| el::class_now(w, &w.people[i]);
    assert_eq!(el::season_in_play(&w, &w.people[stays]), Some(year));
    assert_eq!(class(&w, stays), (3, false), "a senior in his fourth year");
    assert!(el::out_of_eligibility(&w, &w.people[last]), "the plan for next fall knows he is done");
    // A man who left through the portal is done with the season.
    w.people[stays].cal.portal = Some(crate::world::PortalEntry {
        entered: w.today,
        decide_by: w.today.add(10),
        why: "playing time",
        held: false,
        looking: false,
    });
    assert_eq!(el::season_in_play(&w, &w.people[stays]), None);
    w.people[stays].cal.portal = None;
    // The title is won: next year's classes.
    let cs = w.college.as_mut().unwrap();
    cs.games.pop();
    cs.brackets.last_mut().unwrap().champion = Some(mine);
    assert_eq!(el::season_in_play(&w, &w.people[stays]), None);
    assert_eq!(class(&w, stays), (4, false), "his fifth year to come");
}

#[test]
fn a_redshirt_freshman_in_the_playoff_is_a_freshman_until_its_over() {
    let (mut w, mine, i, _) = january(true);
    // Counted again with him a freshman who never got in.
    let p = &mut w.people[i];
    (p.class_of, p.college_seasons, p.redshirt_used, p.cal.count_pending) = (w.year, 0, false, true);
    let id = p.player.id;
    let cs = w.college.as_mut().unwrap();
    cs.settled = None;
    cs.on_engine = true;
    cs.snaps.remove(&id);
    w.today = eligibility_day(w.year);
    assert_eq!(el::class_now(&w, &w.people[i]), (0, false));
    college::settle_eligibility(&mut w);
    assert!(w.people[i].redshirt_used && w.people[i].college_seasons == 0);
    assert_eq!(el::class_now(&w, &w.people[i]), (0, false), "still the season he sat");
    w.college.as_mut().unwrap().games.pop();
    w.college.as_mut().unwrap().brackets.last_mut().unwrap().champion = Some(mine);
    assert_eq!(el::class_now(&w, &w.people[i]), (0, true), "a redshirt freshman for next fall");
}

#[test]
fn a_man_who_leaves_moves_nobodys_number() {
    let (mut w, mine, free, _) = world(0);
    let key = TeamKey::College(mine as u32);
    // More kickers than most rooms have, so men choose around each other.
    for &i in &free[..40] {
        kicker(&mut w, i, mine, 60.0);
        w.people[i].last_role = Some(PlayingTime::Backup);
    }
    let first = numbers::numbers(&w, key);
    numbers::issue(&mut w);
    assert_eq!(numbers::numbers(&w, key), first, "the numbers they had are the ones issued");
    // Half of them go, one at a time, and two men arrive.
    for &i in free[..40].iter().step_by(2) {
        w.programs[mine].roster.retain(|&x| x != i);
        numbers::issue(&mut w);
    }
    for &i in &free[40..42] {
        kicker(&mut w, i, mine, 60.0);
    }
    numbers::issue(&mut w);
    let after = numbers::numbers(&w, key);
    for &i in free[..40].iter().skip(1).step_by(2) {
        let id = w.people[i].player.id;
        assert_eq!(after[&id], first[&id], "{} keeps his number", w.people[i].name);
    }
    for &i in &free[40..42] {
        assert!(after.contains_key(&w.people[i].player.id), "a new man gets one");
    }
    // The line keeps 50 to 79: a kicker moved there gives his up.
    let i = free[1];
    w.people[i].player.position = Position::IOL;
    numbers::issue(&mut w);
    let n = numbers::numbers(&w, key)[&w.people[i].player.id];
    assert!((50..=79).contains(&n), "{n}");
}

#[test]
fn a_window_under_way_is_known_past_its_opening_day() {
    let (mut w, _, _, _) = world(0);
    let (open, close) = crate::calendar::anchors::january_window(w.year);
    w.today = open.add(-1);
    assert!(portal_day::open_now(&w).is_none());
    assert_eq!(portal_day::next_opening(&w).unwrap().0, open);
    w.today = open;
    assert!(portal_day::open_now(&w).is_none(), "the opening day has its own board");
    let after = crate::calendar::anchors::january_window(w.year + 1).0;
    for d in [open.add(1), close] {
        w.today = d;
        let (day, o) = portal_day::open_now(&w).expect("the window is open");
        assert_eq!((day, o.close, o.name), (open, close, "winter window"));
        assert_eq!(portal_day::next_opening(&w).unwrap().0, after, "next winter's is the next to open");
    }
    w.today = close.add(1);
    assert!(portal_day::open_now(&w).is_none());
    assert_eq!(portal_day::next_opening(&w).unwrap().0, after);
}
