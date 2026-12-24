//! The coming draft's class (`scouting::public::class`, Draft data): every
//! declared man, and a college player at a four-year school three years out
//! of high school while his time to declare runs, the rule
//! `recruiting::declarations` acts on.

use crate::calendar::Date;
use crate::world::data::Division;
use crate::world::scouting::public;
use crate::world::{Stage, World, WorldOptions};

fn world() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// The first college player at a school of `division` who isn't in the
/// portal, made `years` out of high school for the coming draft.
fn man(w: &mut World, division: Division, years: i32, skip: usize) -> usize {
    let year = public::draft_year(w);
    let deadline = w.dates.declare_deadline;
    // A team with a game past the deadline has its own window.
    let late: Vec<usize> = w
        .college
        .as_ref()
        .map_or(Vec::new(), |c| c.games.iter().filter(|g| g.date >= deadline).flat_map(|g| [g.home, g.away]).collect());
    let i = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::College
                && p.cal.portal.is_none()
                && p.college.is_some_and(|c| w.programs[c].division == division && !late.contains(&c))
        })
        .nth(skip)
        .expect("a college player");
    w.people[i].class_of = year - years;
    i
}

#[test]
fn the_class_is_whoever_can_still_go() {
    let mut w = world();
    w.today = Date::ymd(w.year, 12, 2);
    w.played = 0;
    let junior = man(&mut w, Division::FBS, 3, 0);
    let sophomore = man(&mut w, Division::FBS, 2, 1);
    let small = man(&mut w, Division::D2, 4, 0);
    let juco = man(&mut w, Division::JUCO, 3, 0);
    let kicker = man(&mut w, Division::FCS, 4, 0);
    crate::athlete::set_position(&mut w.people[kicker].player, crate::positions::Position::K);
    let class = public::class(&w);
    let has = |i: usize| class.contains(&i);
    assert!(has(junior), "three years out of high school");
    assert!(!has(sophomore), "two years out: the NFL can't take him yet");
    assert!(has(small), "every four-year school's men are in it");
    assert!(!has(juco), "a junior college man signs with a four-year school first");
    assert!(has(kicker), "kickers are in it like everyone else");
    assert!(class.windows(2).all(|p| p[0] < p[1]), "in person order");

    // The deadline's 3 PM step closes it for a man whose season is over:
    // only the declared stay.
    let deadline = w.dates.declare_deadline;
    w.today = deadline;
    w.played = crate::world::clock::hour::LATER;
    assert!(public::class(&w).contains(&junior), "the deadline's morning");
    w.played = crate::world::clock::hour::LATER + 1;
    assert!(!public::class(&w).contains(&junior), "after its step");
    w.people[small].stage = Stage::Declared;
    assert!(public::class(&w).contains(&small), "a declared man is in it");
}
