//! The coming draft's class (`scouting::public::class`, Draft data): every
//! declared man, and a college player at a four-year school three years out
//! of high school while his time to declare runs, the rule
//! `recruiting::declarations` acts on; and the public and the clubs' lists
//! cut from it.

use crate::calendar::Date;
use crate::world::data::Division;
use crate::world::schedule::{Game, GameKind};
use crate::world::scouting::{board, public};
use crate::world::{DraftRead, PortalEntry, Stage, World, WorldOptions};

fn world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.002, history_years: 0, start_year: 2037, ..Default::default() });
    w.add_class_aged(17);
    w
}

/// The `skip`th high schooler put on a school of `division`'s roster,
/// `years` out of high school for the coming draft. An empty world has no
/// college games, so no team has a game past the deadline.
fn man(w: &mut World, division: Division, years: i32, skip: usize) -> usize {
    let year = public::draft_year(w);
    let j = w.programs.iter().position(|p| p.division == division).expect("a school of that division");
    let i = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).nth(skip).expect("a high schooler");
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(j);
    p.path = vec![j];
    p.class_of = year - years;
    p.college_seasons = years.max(1) as _;
    i
}

#[test]
fn the_class_is_whoever_can_still_go() {
    let mut w = world();
    w.today = Date::ymd(w.year, 12, 2);
    w.played = 0;
    let junior = man(&mut w, Division::FBS, 3, 0);
    let sophomore = man(&mut w, Division::FBS, 2, 1);
    let small = man(&mut w, Division::D2, 4, 2);
    let juco = man(&mut w, Division::JUCO, 3, 3);
    let kicker = man(&mut w, Division::FCS, 4, 4);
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

/// The analysts' read of a man, his grade `g`.
fn read(w: &mut World, i: usize, g: f64) {
    w.people[i].cal.draft_read = Some(DraftRead { grade: g, score: g, round: 1, ..Default::default() });
}

/// Early January: nobody has to have declared yet, so the public still ranks
/// everyone who can (only the declared were ranked from 1 January on before
/// 2026-12-24), and a man who didn't go is off every list once his time runs
/// out, the published boards too.
#[test]
fn the_public_ranks_the_undeclared_until_the_deadline_has_passed() {
    let mut w = world();
    let deadline = w.dates.declare_deadline;
    w.today = deadline;
    w.played = 0;
    let senior = man(&mut w, Division::FBS, 4, 0);
    let junior = man(&mut w, Division::FBS, 3, 1);
    let gone = man(&mut w, Division::FBS, 3, 2);
    let young = man(&mut w, Division::FBS, 2, 3);
    let moving = man(&mut w, Division::FBS, 3, 4);
    for (i, g) in [(junior, 90.0), (senior, 88.0), (gone, 86.0), (young, 84.0), (moving, 82.0)] {
        read(&mut w, i, g);
    }
    w.people[gone].stage = Stage::Declared;
    let entered = Date::ymd(w.year, 12, 10);
    w.people[moving].cal.portal =
        Some(PortalEntry { entered, decide_by: deadline.add(9), why: "", held: false, looking: false });
    let id = |w: &World, i: usize| w.people[i].player.id;
    let (year, ids) = (public::draft_year(&w), [junior, senior, gone].map(|i| id(&w, i)));
    w.scouting.public.year = year;
    w.scouting.public.weekly.push((deadline.add(-2), ids.to_vec()));

    let mut all = vec![junior, senior, gone];
    all.sort_unstable();
    assert_eq!(public::prospects(&w), all, "the deadline's morning");
    let ranks = board::published_ranks(&w);
    assert_eq!(ids.map(|x| ranks.get(&x).copied()), [Some(0), Some(1), Some(2)]);
    // The clubs' lists hold the seniors and the declared.
    let window = public::Window::of(&w);
    assert!(window.listed(&w, senior) && window.listed(&w, gone) && !window.listed(&w, junior));
    assert_eq!(window.next_draft(&w, junior), year);
    assert_eq!(window.next_draft(&w, young), year + 1);

    w.played = crate::world::clock::hour::LATER + 1;
    assert_eq!(public::prospects(&w), vec![gone], "after its step");
    assert_eq!(public::consensus(&w), Some(vec![id(&w, gone)]), "off the boards already out");
    assert_eq!(board::published_ranks(&w).get(&id(&w, gone)), Some(&0));
    let last = w.scouting.public.weekly[0].clone();
    assert_eq!(public::board_before(&w, &last, deadline.add(5)), Some(vec![id(&w, gone)]), "nobody climbs past them");
    let window = public::Window::of(&w);
    assert!(!window.listed(&w, senior), "he went back to school");
    assert_eq!(window.next_draft(&w, junior), year + 1);
}

/// The analysts' boards for the next draft open in August.
#[test]
fn the_public_board_opens_in_august() {
    let mut w = world();
    w.today = Date::ymd(w.year, 7, 31);
    let senior = man(&mut w, Division::FBS, 4, 0);
    read(&mut w, senior, 88.0);
    assert!(public::class(&w).contains(&senior), "he can be in the next draft");
    assert!(!public::is_prospect(&w, senior));
    w.today = Date::ymd(w.year, 8, 1);
    assert!(public::is_prospect(&w, senior));
}

/// A player whose team plays past the deadline has until four days after the
/// title game, unless he opted out and is done with his season.
#[test]
fn a_playoff_teams_men_hold_until_their_own_day() {
    let mut w = world();
    let deadline = w.dates.declare_deadline;
    let playing = man(&mut w, Division::FBS, 4, 0);
    let out = man(&mut w, Division::FBS, 4, 1);
    let done = man(&mut w, Division::FCS, 4, 2);
    for i in [playing, out, done] {
        read(&mut w, i, 88.0);
    }
    w.people[out].cal.opted_out = true;
    let home = w.people[playing].college.unwrap();
    let away = (0..w.programs.len()).find(|&j| j != home && w.programs[j].division == Division::FBS).unwrap();
    w.today = deadline;
    w.played = crate::world::clock::hour::LATER + 1;
    let mut season = crate::world::college::new_season(&w);
    season.games = vec![Game::new(w.dates.title_game, home, away, Division::FBS, GameKind::Title)];
    w.college = Some(season);
    assert_eq!(public::prospects(&w), vec![playing], "past the deadline");
    w.today = w.dates.title_game.add(4);
    w.played = 0;
    assert_eq!(public::prospects(&w), vec![playing], "his own day's morning");
    w.today = w.today.add(1);
    assert!(public::prospects(&w).is_empty(), "the day after");
}

/// December's read puts the underclassmen on the boards: the first board
/// after it has nobody climbing or falling against the one before.
#[test]
fn a_man_new_to_the_boards_climbed_nothing() {
    let mut w = world();
    let read = w.dates.fbs_regular_end.add(1);
    w.today = read;
    let (fall, first) = ((read.add(-20), Vec::new()), (read.add(2), Vec::new()));
    assert!(public::board_before(&w, &fall, read).is_none(), "the same evening");
    assert!(public::board_before(&w, &fall, read.add(2)).is_none());
    assert!(public::board_before(&w, &fall, read.add(-1)).is_some(), "both before it");
    assert!(public::board_before(&w, &first, read.add(9)).is_some(), "both after it");
}
