//! National recruiting NR1 (`world/ground/staff/pull.rs`): your
//! coordinator's map reads the talent at your class's needs times your
//! pull, with your footprint one part of the pull and no longer a gate;
//! flights cost the week's money; the metro trip in the spring; the news
//! you keep follows the areas your men worked and the places of your finds.

use crate::same::Same;
use std::collections::HashSet;

use crate::calendar::{Date, Weekday};
use crate::world::data::Division;
use crate::world::ground::finds::Find;
use crate::world::ground::staff::{self, Beat, beats, pull};
use crate::world::ground::week::{self, DoneKind, beat, plan, road};
use crate::world::ground::{areas, news, standing};
use crate::world::scouting::dept;
use crate::world::{Stage, World};

/// The tiny college seat (an FBS head coach).
fn seat() -> (World, usize) {
    let w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    (w, prog)
}

/// The densest metro a flight away.
fn far_metro(w: &World, prog: usize) -> u16 {
    (0..areas::table().len() as u16)
        .filter(|&a| areas::schools_a_day(a) >= plan::METRO_SCHOOLS && areas::trip_to_area(w, prog, a).flight())
        .max_by(|x, y| areas::area(*x).near.same_cmp(&areas::area(*y).near).then(y.cmp(x)))
        .expect("a far metro")
}

/// The nearest metro a flight away. The densest is New York, and its kids
/// rarely pick a Colorado school 1,600 miles off (lane RW4), so no class
/// there would top this staff's map.
fn nearest_far_metro(w: &World, prog: usize) -> u16 {
    let away = |a: u16| match areas::trip_to_area(w, prog, a) {
        areas::Trip::Fly { miles, .. } => Some(miles),
        areas::Trip::Drive { .. } => None,
    };
    (0..areas::table().len() as u16)
        .filter(|&a| areas::schools_a_day(a) >= plan::METRO_SCHOOLS)
        .filter_map(|a| away(a).map(|m| (m, a)))
        .min_by(|x, y| x.0.same_cmp(&y.0).then(x.1.cmp(&y.1)))
        .expect("a far metro")
        .1
}

/// A tiny world has two schools a state: `n` coached schools from outside
/// your state move into an area, its own state's first, then the nearest.
fn into_area(w: &mut World, prog: usize, area: u16, n: usize) -> Vec<usize> {
    let st = areas::area(area).state;
    let home = w.programs[prog].state;
    let mut v: Vec<usize> = (0..w.high_schools.len())
        .filter(|&h| w.high_schools[h].state != home && w.high_schools[h].coach.is_some())
        .collect();
    let miles = |h: usize| crate::world::geo::miles(st, w.high_schools[h].state);
    v.sort_by(|&a, &b| miles(a).same_cmp(&miles(b)).then(a.cmp(&b)));
    v.truncate(n);
    assert_eq!(v.len(), n, "schools to move");
    for &h in &v {
        w.high_schools[h].ground_area = area;
    }
    v
}

/// Pros made into kids of a class at these schools, none signed.
fn kids_at(w: &mut World, schools: &[usize], class_of: i32, stars: u8, n: usize) -> Vec<usize> {
    let idx: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).take(n).collect();
    assert_eq!(idx.len(), n, "pros to make into kids");
    for (k, &i) in idx.iter().enumerate() {
        let h = schools[k % schools.len()];
        let st = w.high_schools[h].state;
        let p = &mut w.people[i];
        p.stage = Stage::HighSchool;
        p.pro = None;
        p.class_of = class_of;
        p.player.age = 17;
        p.hs = h;
        p.home_state = st;
        p.stars = stars;
        p.path.clear();
        p.cal.signed = None;
    }
    idx
}

/// Plays your seat's days the way the clock does for Ground's week.
fn run(w: &mut World, from: Date, days: i32) {
    for k in 0..days {
        let d = from.add(k);
        w.today = d;
        w.played = 0;
        week::day(w, d);
        dept::day(w, d);
    }
}

/// The first Monday of the spring road.
fn spring_monday(w: &World) -> Date {
    let prog = w.seat_college().expect("a college seat");
    let (a, _) = beat::spring_road(w, prog, w.dates.season).expect("a spring road");
    a.on_or_after(Weekday::Mon)
}

#[test]
fn the_map_reads_talent_and_your_pull_with_footprint_one_part_of_it() {
    let (mut w, prog) = seat();
    let metro = nearest_far_metro(&w, prog);
    let m = metro as usize;
    let st = areas::area(metro).state;
    w.programs[prog].footprint[st] = 0.0;
    let schools = into_area(&mut w, prog, metro, 4);
    let before = pull::read(&w, prog).value[m];
    // Last year's signees at your level came out of there.
    let other = (0..w.programs.len()).find(|&j| j != prog && w.programs[j].division == Division::FBS).unwrap();
    let last = crate::world::front_office::college::next_class(&w) - 1;
    let signed = kids_at(&mut w, &schools, last, 3, 22);
    for &i in &signed {
        w.people[i].path = vec![other];
    }
    // This year's class there: three-stars, the typical FBS signee, a
    // hundred at a time until no area holds more for you.
    let year = w.year;
    let mut class: Vec<usize> = Vec::new();
    let r = loop {
        class.extend(kids_at(&mut w, &schools, year, 3, 100));
        let r = pull::read(&w, prog);
        if (0..r.value.len()).all(|a| a == m || r.value[a] < r.value[m]) {
            break r;
        }
        assert!(class.len() < 1500, "the metro never tops the map: {:.2} against {:?}", r.value[m], top(&r.value));
    };
    let after = r.value[m];
    assert!(after > before + 0.1, "the talent counts with no footprint at all: {before:.3} to {after:.3}");
    assert_eq!(r.signees, pull::signees(&w, prog));
    assert!(r.signees[m] >= 22, "last year's signees from there: {}", r.signees[m]);

    // Your footprint is one part of the pull: some in the state reads more.
    w.programs[prog].footprint[st] = 1.0;
    let foot = pull::read(&w, prog).value[m];
    assert!(foot > after, "a footprint in the state adds to the pull: {after:.3} to {foot:.3}");
    w.programs[prog].footprint[st] = 0.0;
    // So does a pipeline at one of its schools.
    w.programs[prog].hs_pipeline.insert(schools[0], (1.0, year));
    let pipe = pull::read(&w, prog).value[m];
    assert!(pipe > after, "a pipeline adds to the pull: {after:.3} to {pipe:.3}");
    w.programs[prog].hs_pipeline.remove(&schools[0]);

    // The coordinator puts it on the map, with what came out of there.
    let p = beats::propose(&w, prog, w.today);
    let row =
        p.rows.iter().find(|b| b.area == metro).unwrap_or_else(|| {
            panic!("the metro makes the map: {:?}", p.rows.iter().map(|b| b.area).collect::<Vec<_>>())
        });
    let n = r.signees[m];
    assert!(
        row.why.starts_with(&format!("{n} of last year's FBS signees came from there; ")),
        "the line says what came out of there: {}",
        row.why
    );
    assert!(p.letter.iter().any(|l| l.contains(&row.why)), "{:?}", p.letter);
    // Flights cost what they cost: no more far areas than the week flies.
    let far: HashSet<u16> =
        p.rows.iter().map(|b| b.area).filter(|&a| areas::trip_to_area(&w, prog, a).flight()).collect();
    let flights = road::purse(&w, prog, &[]).flights as usize;
    assert!(far.len() <= flights, "{} far areas on {flights} flights a week", far.len());

    // The same kids at home read more than a flight away: the miles on
    // each kid's own curve and home's pull.
    let home = w.programs[prog].state;
    let hs = (0..w.high_schools.len()).find(|&h| w.high_schools[h].state == home).expect("a school at home");
    let ha = w.high_schools[hs].ground_area as usize;
    let at_metro = pull::read(&w, prog);
    for &i in &class {
        w.people[i].hs = hs;
        w.people[i].home_state = home;
    }
    let at_home = pull::read(&w, prog);
    let gain = at_home.value[ha] - at_metro.value[ha];
    let loss = at_metro.value[m] - at_home.value[m];
    assert!(gain > loss && loss > 0.0, "home reads them more: {gain:.3} at home against {loss:.3} away");
}

/// The map's five biggest areas, for a failure's message.
fn top(v: &[f64]) -> Vec<(usize, String)> {
    let mut i: Vec<usize> = (0..v.len()).collect();
    i.sort_by(|a, b| v[*b].same_cmp(&v[*a]));
    i.into_iter().take(5).map(|a| (a, format!("{:.2}", v[a]))).collect()
}

#[test]
fn a_man_flies_to_a_far_metro_on_his_map_in_the_spring() {
    let (mut w, prog) = seat();
    staff::ready(&mut w);
    let metro = far_metro(&w, prog);
    let per_day = areas::schools_a_day(metro) as usize;
    into_area(&mut w, prog, metro, 13);
    // One assistant's map is the metro alone.
    let hc = w.programs[prog].head_coach;
    let man = staff::men(&w, prog).into_iter().find(|&c| Some(c) != hc).expect("an assistant");
    let d0 = w.today;
    w.ground.staff.beats.retain(|b| b.man != man as u32);
    w.ground.staff.beats.push(Beat { man: man as u32, area: metro, since: d0, yours: true, why: "Your call".into() });
    assert_eq!(staff::worked_last(&w, metro), None);

    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    let r = w.ground.week.roads.iter().find(|r| r.man == man as u32).cloned().expect("his row");
    assert!(r.trip && r.flight && r.area == metro, "a metro trip by air: {r:?}");
    assert_eq!(r.days, 0b1110, "Tuesday to Thursday: {r:?}");
    let why = r.why.strip_prefix("A metro trip: ").unwrap_or_else(|| panic!("{}", r.why));
    let signees = pull::signees_words(&w, prog, pull::signees(&w, prog)[metro as usize]);
    assert!(why.starts_with(&format!("{signees}; ")), "what came out of there: {why}");
    let standing = why.split("; ").nth(1).unwrap_or_default();
    assert!(
        standing == "nobody there knows us yet" || standing.starts_with("we're "),
        "where your staff stands there: {why}"
    );
    let name = areas::area(metro).name;
    let month = crate::calendar::month_name(mon.add(1).month());
    let letter = plan::letter_for(&w, mon).expect("the Monday letter").clone();
    let line = format!("{}: {name}, three days in {month}. ", week::last_name(&w, man as u32));
    let trip = letter.iter().find(|l| l.starts_with(&line)).unwrap_or_else(|| panic!("{line} in {letter:?}"));
    assert_eq!(trip, &format!("{line}{}.", crate::text::upper_first(why)));

    // The trip plays: half the schools the first day (the airport), then
    // the metro's full day; the area is one your men worked.
    run(&mut w, mon.add(1), 4);
    let visits = |d: Date| {
        w.ground
            .week
            .log
            .iter()
            .filter(|x| x.kind == DoneKind::Visit && x.man == Some(man as u32) && x.date == d)
            .inspect(|x| assert_eq!(x.area, Some(metro)))
            .count()
    };
    assert_eq!(visits(mon.add(1)), per_day.div_ceil(2), "the flight's first day");
    assert_eq!(visits(mon.add(2)), per_day, "a full day in the metro");
    assert_eq!(staff::worked_last(&w, metro), Some(mon.add(3)), "worked through Thursday");

    // Next week the metro waits: nobody flies back within six weeks.
    run(&mut w, mon.add(7), 1);
    assert!(!w.ground.week.roads.iter().any(|r| r.trip), "{:?}", w.ground.week.roads);
}

#[test]
fn the_news_follows_the_areas_your_men_worked_and_the_places_of_your_finds() {
    let (mut w, prog) = seat();
    staff::ready(&mut w);
    let metro = far_metro(&w, prog);
    let st = areas::area(metro).state;
    w.programs[prog].footprint[st] = 0.0;
    assert!(!news::region(&w, prog).states[st], "the metro's state is outside the states you recruit");
    // Two schools whose head coaches don't know your staff yet.
    let moved = into_area(&mut w, prog, metro, 8);
    let schools: Vec<usize> = moved
        .into_iter()
        .filter(|&h| news::Levels::new(prog).school(&w, h) == standing::Level::Stranger)
        .take(2)
        .collect();
    assert_eq!(schools.len(), 2, "two schools where nobody knows you");
    let season = w.dates.season;
    let kid = kids_at(&mut w, &schools[..1], season + 1, 3, 1)[0];
    w.people[kid].home_state = st;
    let follows = |w: &World| news::follows(w, kid, &mut news::Levels::new(prog), &news::region(w, prog));
    assert!(!follows(&w), "a three-star a flight away is no news of yours yet");
    let today = w.today;
    staff::note_worked(&mut w, metro, today);
    assert!(follows(&w), "a man of yours worked his area this year");
    // A year on, the area is no longer yours to follow.
    w.today = today.add(staff::WORKED_DAYS + 1);
    assert!(!follows(&w), "a year after your men worked it");
    // A find at the other school keeps it in your paper.
    let me = w.career.as_ref().map(|c| c.coach as u32).unwrap();
    let pos = w.people[kid].player.position;
    w.ground.finds.push(Find {
        kid: w.people[kid].player.id,
        name: "A find".into(),
        pos,
        school: schools[1] as u32,
        class_of: season + 1,
        prog: prog as u32,
        date: w.today,
        stars: 2,
        offers: 0,
        top: 0,
        pay: 1.0,
        teller: None,
        tipper: None,
        man: None,
        you: me,
        steps: 0,
        blooms: Vec::new(),
        lost: None,
        setback: None,
    });
    assert!(follows(&w), "a place where you have a find");
    // A two-star there is still not the public's news.
    w.people[kid].stars = 2;
    assert!(!follows(&w), "a two-star is news only through his coach");
}
