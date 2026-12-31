//! The open combine circuit (national recruiting NR11, `world/combines.rs`
//! and `world/scouting/combines.rs`): the stops, who may attend by era,
//! kids nobody rates paying their way in, every sheet posted and kept
//! through a save, and your staff's finds off it in one letter.

use crate::same::Same;
use std::collections::BTreeSet;

use crate::calendar::{Date, Weekday};
use crate::world::combines::{self, CITIES, COUNT};
use crate::world::data::Division;
use crate::world::ground::areas;
use crate::world::ground::leads::How;
use crate::world::scouting::{Kind, combines as staff, dept, readers};
use crate::world::times::{self, Event};
use crate::world::{Stage, World, geo, high_school};

/// The tiny college seat (Air Force) with a crowd of high school classes,
/// all of them on a varsity.
fn seat() -> (World, usize) {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    for age in [17, 17, 17, 16, 16, 16, 15] {
        w.add_class_aged(age);
    }
    (w, prog)
}

/// Next spring's stop with the most kids expected, and the day before it.
fn busiest(w: &mut World) -> combines::Stop {
    let year = w.dates.season;
    let stop = combines::stops(year)
        .into_iter()
        .max_by(|a, b| {
            let n = |s: &combines::Stop| w.people.iter().map(|p| times::combine_odds(w, p, s)).sum::<f64>();
            n(a).same_cmp(&n(b))
        })
        .unwrap();
    w.today = stop.date;
    stop
}

/// Every high school moved to the stop's own town, so the tiny world fills
/// a day the way a full one does, and every boy on a varsity.
fn next_door(w: &mut World, stop: &combines::Stop) {
    let town = if stop.city == "New Jersey" { "Piscataway" } else { stop.city };
    for h in w.high_schools.iter_mut() {
        h.state = stop.state_index();
        h.town = town.to_string();
    }
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool && p.hs_lines.is_empty()) {
        p.hs_lines.push(crate::world::hs_year::HsLine {
            year: stop.date.year() as i16 - 1,
            school: p.hs as u32,
            pos: p.player.position,
            games: 10,
            s: [0; crate::world::hs_year::HS_STAT_COUNT],
            listed: 0,
        });
    }
    assert!(geo::miles_between(geo::place(stop.state_index(), town), stop.place()) < 60.0);
}

fn letters(w: &World) -> Vec<(String, Vec<String>, Vec<u32>)> {
    w.career
        .as_ref()
        .unwrap()
        .desk
        .mails
        .iter()
        .filter(|m| m.subject.contains(" open combine: "))
        .map(|m| (m.subject.clone(), m.body.clone(), m.ids.clone()))
        .collect()
}

#[test]
fn fourteen_sundays_in_real_towns() {
    for year in [1996, 2006, 2026, 2030] {
        let v = combines::stops(year);
        assert_eq!(v.len(), COUNT);
        assert!(v.windows(2).all(|p| p[0].date < p[1].date), "in order, never two on a day: {v:?}");
        for (k, s) in v.iter().enumerate() {
            assert_eq!((s.date.weekday(), s.index(), s.city), (Weekday::Sun, k, CITIES[k]));
            assert_eq!(combines::stop_on(s.date), Some(*s));
            assert!(s.date < times::finals_day(year));
        }
    }
    for s in combines::stops(2026) {
        let town = high_school::town_place(s.state, if s.city == "New Jersey" { "Piscataway" } else { s.city })
            .or_else(|| high_school::town_place(s.state, "Saint Louis"));
        assert_eq!(town, Some(s.place()), "{} stands on its own town, not its state's center", s.city);
    }
    assert_eq!(combines::stop_on(Date::ymd(2026, 4, 6)), None);
}

#[test]
fn the_rule_book_by_era() {
    let d = |y: i32, m: u32| Date::ymd(y, m, 15);
    // Every staff went before August 2006.
    assert!(combines::rule(Division::FBS, d(2006, 5)) && combines::rule(Division::FCS, d(2006, 5)));
    // The FBS never since; the FCS from 2008.
    assert!(!combines::rule(Division::FBS, d(2007, 4)) && !combines::rule(Division::FBS, d(2026, 4)));
    assert!(!combines::rule(Division::FCS, d(2007, 4)) && combines::rule(Division::FCS, d(2026, 4)));
    for div in [Division::D2, Division::D3, Division::NAIA, Division::JUCO] {
        assert!(combines::rule(div, d(2026, 4)));
    }
}

#[test]
fn anyone_who_can_make_the_trip_is_tested_and_posted() {
    let (mut w, _) = seat();
    let stop = busiest(&mut w);
    next_door(&mut w, &stop);
    let d = stop.date;
    let crowd = times::combine_crowd(&w, &stop);
    let unrated = crowd.iter().filter(|&&i| w.people[i].stars == 0).count();
    println!("{} at {}, {unrated} with no stars", crowd.len(), stop.name());
    assert!(crowd.len() > 10 && unrated * 2 > crowd.len(), "{unrated} of {}", crowd.len());
    // Farther kids come less, and a poor family doesn't fly.
    let i = crowd[0];
    let p = &mut w.people[i].clone();
    let near = combines::odds(p, 1.0, false, 20.0, 0.0);
    assert!(near > 4.0 * combines::odds(p, 1.0, false, 300.0, 0.0));
    p.bg.money = 0.0;
    assert_eq!(combines::odds(p, 1.0, true, 700.0, 0.0), 0.0);
    assert!(combines::odds(p, 1.0, false, 20.0, 0.0) > 0.0, "a short drive any family can make");
    times::day(&mut w, d);
    for &i in &crowd {
        let id = w.people[i].player.id;
        let m = *w.times.mark_on(id, d).expect("his sheet is posted");
        let b = crate::body::body_now(&w.people[i].player);
        assert!((m.height() - b.height).abs() < 0.07 && (m.weight() - b.weight).abs() <= 0.5);
        assert!((10.0..60.0).contains(&m.vertical()) && (50.0..160.0).contains(&m.broad()), "{m:?}");
        assert!((3.5..7.0).contains(&m.shuttle()) && (6.0..11.0).contains(&m.cone()), "{m:?}");
        assert!(w.times.laser_on(id, Event::Forty, d).is_some());
        assert_eq!(combines::event_name(&w, id, d), stop.name());
    }
    assert_eq!(w.times.marks.len(), crowd.len());
    // An FBS staff can't go: your board's kids are off the sheet.
    for v in w.scouting.dept.looks.values() {
        assert!(!v.iter().any(|l| l.date == d && l.kind == Kind::Showcase));
    }
    // A time from before the open circuit has no sheet, and no city.
    let id = w.people[i].player.id;
    w.times.marks.clear();
    assert_eq!(combines::event_name(&w, id, d), "a regional showcase");
}

#[test]
fn a_posted_sheet_lives_through_a_save_and_goes_with_him() {
    let (mut w, _) = seat();
    let stop = busiest(&mut w);
    next_door(&mut w, &stop);
    times::day(&mut w, stop.date);
    let before = w.times.marks.clone();
    assert!(!before.is_empty());
    let bytes = rmp_serde::to_vec_named(&w.times).unwrap();
    let back: times::Times = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.marks, before);
    assert_eq!(back.by_id.len(), w.times.by_id.len());
    // Packed by place, the way a file from before the circuit reads: no
    // sheets, every time.
    #[derive(serde::Serialize)]
    struct Old<'a> {
        by_id: &'a std::collections::BTreeMap<u32, Vec<times::Time>>,
    }
    let old = rmp_serde::to_vec(&Old { by_id: &w.times.by_id }).unwrap();
    let back: times::Times = crate::save::from_bytes(&old).unwrap();
    assert!(back.marks.is_empty() && back.by_id.len() == w.times.by_id.len());
    // On 1 July the kids who left high school take theirs along.
    let gone = *before.keys().next().unwrap();
    let i = crate::world::scouting::place(&w, gone).unwrap();
    w.people[i].stage = Stage::College;
    times::day(&mut w, Date::ymd(stop.date.year(), 7, 1));
    assert!(w.times.mark(gone).is_none() && w.times.marks.len() == before.len() - 1);
}

#[test]
fn your_staff_reads_the_whole_sheet_and_finds_a_few() {
    let (mut w, prog) = seat();
    let stop = busiest(&mut w);
    next_door(&mut w, &stop);
    let d = stop.date;
    assert!(!combines::may_attend(&w, prog, d));
    let crowd = times::combine_crowd(&w, &stop);
    times::day(&mut w, d);
    // The sheet's order: the first ones out-test the last ones.
    let order = staff::sheet_order(&w, &crowd, d, dept::Look::Now);
    assert_eq!(order.iter().collect::<BTreeSet<_>>().len(), crowd.len());
    let mean = |v: &[usize]| {
        v.iter().map(|&i| w.times.mark_on(w.people[i].player.id, d).unwrap().vertical()).sum::<f64>() / v.len() as f64
    };
    let k = crowd.len() / 3;
    assert!(k > 3, "{} tested", crowd.len());
    assert!(mean(&order[..k]) > mean(&order[order.len() - k..]) + 2.0);
    let found: Vec<_> = w.ground.leads.iter().filter(|l| l.how == How::Combine && l.since == d).cloned().collect();
    assert!(found.len() <= staff::SHEET_FLAGS);
    let mail = letters(&w);
    println!("{mail:#?}");
    for l in &found {
        let looks = &w.scouting.dept.looks[&l.kid];
        assert!(looks.iter().any(|x| x.kind == Kind::Sheet) && looks.iter().any(|x| x.kind == Kind::HsFilm));
        assert!(l.said.contains("forty") && l.said.contains("vertical"), "{}", l.said);
    }
    if !found.is_empty() {
        assert_eq!(mail.len(), 1);
        assert!(mail[0].1[0].contains("The rules keep our coaches out"), "{}", mail[0].1[0]);
        // The letter names his best find first; the leads stand in id order.
        assert_eq!(mail[0].2.iter().collect::<BTreeSet<_>>(), found.iter().map(|l| &l.kid).collect::<BTreeSet<_>>());
    }
}

#[test]
fn a_small_college_sends_its_man_down_the_road() {
    let (mut w, prog) = seat();
    let stop = busiest(&mut w);
    next_door(&mut w, &stop);
    let d = stop.date;
    // Move the seat's campus next to the stop, in Division II.
    let p = &mut w.programs[prog];
    p.division = Division::D2;
    p.state = stop.state_index();
    p.city = stop.city.to_string();
    assert!(!areas::trip(areas::campus(&w, prog), stop.place()).flight());
    assert!(geo::miles_between(areas::campus(&w, prog), stop.place()) < 60.0);
    assert!(combines::may_attend(&w, prog, d));
    times::day(&mut w, d);
    let mail = letters(&w);
    assert_eq!(mail.len(), 1, "a man who went always writes");
    println!("{mail:#?}");
    assert!(mail[0].1[0].starts_with(&format!("I worked {} today", stop.name())), "{}", mail[0].1[0]);
    let found: Vec<_> = w.ground.leads.iter().filter(|l| l.how == How::Combine && l.since == d).collect();
    assert!(found.len() <= staff::THERE_FLAGS);
    for l in &found {
        let looks = &w.scouting.dept.looks[&l.kid];
        assert!(
            looks.iter().any(|x| x.kind == Kind::Showcase && x.who >= readers::COACH),
            "seen by a coach: {looks:?}"
        );
    }
}
