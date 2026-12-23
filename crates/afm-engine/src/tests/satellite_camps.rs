//! Satellite camps (national recruiting NR10, `world/scouting/satellite.rs`):
//! the rule book by era, the staff's plan in the camp days your own camps
//! leave, a host's campus in a far area, and a day where every camper is
//! measured on the host's gates and your men's few walk-ups are leads, in
//! one letter.

use std::collections::BTreeSet;

use crate::calendar::{Date, Weekday};
use crate::world::ground::areas;
use crate::world::ground::leads::How;
use crate::world::scouting::{Kind, camp, dept, satellite};
use crate::world::times::{At, Event};
use crate::world::{Stage, World, geo};

/// The tiny college seat (Air Force) with a crowd of high school classes
/// who all want camps.
fn seat() -> (World, usize) {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    for age in [17, 17, 17, 16, 16, 16, 15] {
        w.add_class_aged(age);
    }
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
        p.visibility = 1.0;
        p.bg.money = 1.0;
    }
    (w, prog)
}

/// The far area with a host that holds the most high school kids.
fn busiest(w: &World, prog: usize) -> (u16, usize) {
    let by = areas::schools_by_area(w);
    let campus = areas::campus(w, prog);
    (0..areas::table().len() as u16)
        .filter(|&a| geo::miles_between(campus, areas::area(a).center) > satellite::SAT_MILES)
        .filter_map(|a| satellite::host_for(w, prog, a).map(|h| (a, h)))
        .max_by_key(|&(a, _)| {
            let kids = w
                .people
                .iter()
                .filter(|p| p.stage == Stage::HighSchool && by[a as usize].contains(&p.hs))
                .count();
            (kids, std::cmp::Reverse(a))
        })
        .expect("a far area with a host")
}

#[test]
fn the_rule_book_by_era() {
    assert!(!satellite::rule(2015, "SEC").away && !satellite::rule(2014, "ACC").away);
    assert!(satellite::rule(2015, "Big Ten").away);
    let r = satellite::rule(2016, "SEC");
    assert!(r.away && r.days == 30 && !r.campus_only);
    let r = satellite::rule(2026, "SEC");
    assert!(r.away && r.days == 10 && r.campus_only);
}

#[test]
fn your_staff_plans_satellites_in_the_days_your_camps_leave() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    w.today = Date::ymd(season, 5, 1);
    camp::plan(&mut w, prog, season);
    satellite::plan(&mut w, prog, season);
    let own = camp::dates(&w, prog, season);
    let sats: Vec<satellite::Satellite> = satellite::this_june(&w, prog, season).into_iter().cloned().collect();
    println!("{} satellites: {:?}", sats.len(), sats.iter().map(|s| (s.date, s.host, s.area)).collect::<Vec<_>>());
    assert!(sats.len() <= satellite::MOST);
    assert!(own.len() + sats.len() <= 10, "the 10-day rule");
    let campus = areas::campus(&w, prog);
    for s in &sats {
        assert!(s.date.month() == 6 && !own.contains(&s.date));
        assert!(matches!(s.date.weekday(), Weekday::Tue | Weekday::Wed | Weekday::Thu));
        let c = areas::area(s.area).center;
        assert!(geo::miles_between(campus, c) > satellite::SAT_MILES);
        assert!(geo::miles_between(c, areas::campus(&w, s.host as usize)) <= satellite::HOST_MILES);
        assert!(!w.programs[s.host as usize].power_conference(w.year));
        assert!(!s.men.is_empty() && s.men.len() <= satellite::MEN && !s.by_you);
    }
    let dates: BTreeSet<Date> = sats.iter().map(|s| s.date).collect();
    assert_eq!(dates.len(), sats.len(), "one a day");
    // You add one, then call it off; the rule book's days hold.
    let (area, _) = busiest(&w, prog);
    w.scouting.dept.satellites.retain(|s| s.area != area);
    let said = satellite::add(&mut w, area).expect("added");
    assert!(said.contains(" at "), "{said}");
    assert!(satellite::add(&mut w, area).is_err(), "one a June for an area");
    let d = satellite::this_june(&w, prog, season).iter().find(|s| s.area == area).unwrap().date;
    satellite::drop(&mut w, d).expect("called off");
    assert!(satellite::this_june(&w, prog, season).iter().all(|s| s.area != area));
    w.scouting.dept.camps = Some((prog as u32, camp::dates_for(1e6, season)));
    w.scouting.dept.satellites.clear();
    let far: Vec<u16> = (0..areas::table().len() as u16)
        .filter(|&a| geo::miles_between(campus, areas::area(a).center) > satellite::SAT_MILES)
        .filter(|&a| satellite::host_for(&w, prog, a).is_some())
        .take(3)
        .collect();
    assert!(satellite::add(&mut w, far[0]).is_ok() && satellite::add(&mut w, far[1]).is_ok());
    assert!(satellite::add(&mut w, far[2]).is_err(), "eight camps of your own and two away are ten");
    assert_eq!(satellite::this_june(&w, prog, season).len(), 10 - camp::MOST_DAYS);
    assert_eq!(satellite::days_left(&w, prog, season), 0);
}

#[test]
fn a_satellite_camp_measures_the_kids_near_its_host_and_flags_a_few() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    w.today = Date::ymd(season, 5, 1);
    w.scouting.dept.satellites.clear();
    let (area, host) = busiest(&w, prog);
    satellite::add(&mut w, area).expect("added");
    let s = satellite::this_june(&w, prog, season)[0].clone();
    assert_eq!(s.host as usize, host);
    let odds = satellite::expected(&w, &s);
    let expect: f64 = odds.iter().map(|x| x.1).sum();
    assert!(expect > 5.0, "{expect}");
    let hc = areas::campus(&w, host);
    let near = |i: usize| {
        let h = &w.high_schools[w.people[i].hs];
        geo::miles_between(geo::place(h.state, &h.town), hc)
    };
    // Most of a crowd is near the host, not near your campus.
    let close: f64 = odds.iter().filter(|x| near(x.0) < 300.0).map(|x| x.1).sum();
    assert!(close > 0.6 * expect, "{close} of {expect}");
    w.today = s.date;
    dept::day(&mut w, s.date);
    let done = satellite::this_june(&w, prog, season)[0].done.expect("the day ran");
    assert!(done.0 > 0, "kids came");
    let timed: Vec<u32> = w
        .times
        .by_id
        .iter()
        .filter(|(_, v)| v.iter().any(|t| t.event == Event::Forty && t.at == At::Camp(host as u16) && t.date == s.date))
        .map(|(&id, _)| id)
        .collect();
    assert!(timed.len() as u32 >= done.0 / 2, "{} timed of {}", timed.len(), done.0);
    let found: Vec<_> = w.ground.leads.iter().filter(|l| l.how == How::Satellite && l.since == s.date).collect();
    assert!(found.len() as u32 == done.1 && found.len() <= camp::FLAGS);
    for l in &found {
        assert!(w.scouting.dept.looks[&l.kid].iter().any(|k| k.kind == Kind::Camp && k.date == s.date));
    }
    let mails: Vec<_> = w
        .career
        .as_ref()
        .unwrap()
        .desk
        .mails
        .iter()
        .filter(|m| m.date == s.date && m.subject.starts_with("Satellite camp:"))
        .collect();
    assert_eq!(mails.len(), 1);
    println!("{}\n{}", mails[0].subject, mails[0].body.join("\n"));
    assert!(mails[0].body[0].contains(w.program_name(host)), "{}", mails[0].body[0]);
    // The day runs once.
    dept::day(&mut w, s.date);
    assert_eq!(
        w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.subject.starts_with("Satellite camp:")).count(),
        1
    );
}
