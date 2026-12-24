//! Your roster against its limit (`world::under_limit`, gap 9 of the 22
//! December screen read): the parts add up to the count, an NCAA penalty is
//! named, the staff's list reaches the limit and heeds your word, and the
//! evening before your first game nobody is over it.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::world::front_office::planned::{self, When, Who};
use crate::world::front_office::walk_ons;
use crate::world::infractions::{Case, Channel, Forum, Org, Penalty};
use crate::world::under_limit::{self, Part, Rule};
use crate::world::{Signed, Stage, World, counts, decisions, folk};

/// Your program with `n` second-year men, the last three of them walk-ons,
/// and a limit the NCAA cut to `limit`.
fn camp(n: usize, limit: usize) -> (World, usize, Vec<usize>) {
    let mut w = seat("scholarship");
    let j = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    assert_eq!(men.len(), n);
    for (k, &i) in men.iter().enumerate() {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.path = vec![j];
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.walk_on = k + 3 >= n;
        q.last_role = Some(if k < 4 { PlayingTime::Starter } else { PlayingTime::Backup });
        w.programs[j].roster.push(i);
    }
    w.programs[j].roster.sort_unstable();
    w.programs[j].era.cut = (105 - limit) as u32;
    w.programs[j].era.cut_until = year + 1;
    let mut case =
        Case::new(&w, Forum::Rules(crate::calendar::infractions::Body::Ncaa), Org::Program(j), Channel::Press);
    case.decided = Some(Date::ymd(year - 1, 6, 12));
    case.penalties = vec![Penalty::Scholarships { total: 0, a_season: (105 - limit) as u32, until: year + 1 }];
    w.infractions.cases.push(case);
    w.college = Some(crate::world::college::new_season(&w));
    (w, j, men)
}

/// The parts of the read add up to the count.
fn adds_up(w: &World, j: usize) -> under_limit::Read {
    let r = under_limit::read(w, j);
    let side = |comes: bool| r.lines.iter().filter(|l| l.part.comes() == comes).map(|l| l.n).sum::<usize>();
    assert_eq!(r.on, counts::roster_count(w, folk::Team::College(j)).on, "everyone on the books, the Squad's number");
    assert_eq!(r.on - side(false) + side(true), r.places.used, "{:?}", r.lines);
    assert_eq!(r.counting.len() + side(true), r.places.used);
    r
}

fn first_game(w: &World, j: usize) -> Date {
    under_limit::deadline(w, j, w.year).expect("a schedule").add(1)
}

#[test]
fn the_count_says_who_counts_who_does_not_and_why_the_limit_is_what_it_is() {
    let (mut w, j, men) = camp(12, 98);
    let id = |w: &World, i: usize| w.people[i].player.id;
    w.people[men[11]].designated = true;
    w.people[men[10]].cal.signed = Some(Signed {
        program: usize::from(j == 0),
        walk_on: false,
        date: w.today,
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    let who = Who::Player(id(&w, men[5]));
    w.today = Date::ymd(w.year, 6, 20);
    let day = w.today.add(5);
    planned::file(&mut w, who, When::On(day), None).unwrap();

    // Before camp: next fall's roster.
    let r = adds_up(&w, j);
    assert_eq!((r.on, r.places.used, r.places.season), (12, 9, w.year));
    let part = |p: Part| r.lines.iter().find(|l| l.part == p).map(|l| l.men.clone());
    assert_eq!(part(Part::Exempt), Some(vec![men[11]]));
    assert_eq!(part(Part::Elsewhere), Some(vec![men[10]]));
    assert_eq!(part(Part::Planned), Some(vec![men[5]]));
    // The limit names the settlement, the NCAA's cut, its last season and
    // its day.
    assert_eq!((r.limit.rule, r.limit.full, r.limit.limit), (Rule::House, 105, 98));
    let why = &r.limit.why;
    for word in ["House settlement", "105", "took 7", "12 Jun", "before you took the job", "you have 98"] {
        assert!(why.contains(word), "{word}: {why}");
    }
    assert_eq!(r.words, format!("9 of 98 count for {}: 89 places open", w.year));

    // In season: this season's roster, the planned cut still in it.
    w.today = w.dates.fall_camp.add(10);
    let r = adds_up(&w, j);
    assert_eq!(r.places.of, counts::PlacesFor::Season);
    // After the regular season: next fall's again.
    w.today = w.dates.conference_championships.add(2);
    let r = adds_up(&w, j);
    assert_eq!((r.places.of, r.places.season), (counts::PlacesFor::NextFall, w.year + 1));
}

#[test]
fn a_full_roster_never_refuses_an_exempt_walk_on_his_scholarship() {
    let (mut w, j, men) = camp(12, 11);
    let star = men[11];
    w.people[star].designated = true;
    w.people[star].last_role = Some(PlayingTime::Starter);
    w.today = w.dates.fall_camp.add(5);
    assert_eq!(under_limit::headline(&w, j).open(), 0, "full");
    let id = w.people[star].player.id;
    let words = walk_ons::scholarship_words(&w, id).expect("no refusal");
    assert!(words.contains("exempt under the House settlement"), "{words}");
    walk_ons::award(&mut w, id).unwrap();
    assert!(!w.people[star].walk_on);
    assert_eq!(under_limit::headline(&w, j).over(), 0, "he still takes no place");
    adds_up(&w, j);
}

#[test]
fn the_list_reaches_the_limit_heeds_you_and_binds_the_evening_before_the_first_game() {
    let (mut w, j, men) = camp(12, 9);
    let day = first_game(&w, j).add(-1);
    // Over the limit is on what needs you from a week before camp.
    let needs = |w: &World| decisions::open(w).into_iter().find(|d| d.source == decisions::Source::RosterOver);
    w.today = w.dates.fall_camp.add(-under_limit::AHEAD - 1);
    assert!(needs(&w).is_none());
    w.today = w.dates.fall_camp.add(2);
    let d = needs(&w).expect("three over");
    assert!(d.what.starts_with("3 players") && d.costs && d.by.is_some_and(|b| b.date == day), "{d:?}");

    let list = under_limit::list(&w, j);
    let go: Vec<u32> = list.iter().filter(|r| r.go).map(|r| r.id).collect();
    assert_eq!(go.len(), 3, "as many as are over");
    assert!(list.iter().all(|r| !r.why.is_empty()));

    // Your word: the first man stays, another goes in his place, and a save
    // keeps it.
    under_limit::keep(&mut w, go[0], true).unwrap();
    let bytes = rmp_serde::to_vec_named(&w.front_office.college).unwrap();
    let back: crate::world::front_office::college::CollegeDesk = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(back.keep, vec![go[0]]);
    let list = under_limit::list(&w, j);
    let row = list.iter().find(|r| r.id == go[0]).expect("still shown, so you can take it back");
    assert!(row.keep && !row.go);
    assert_eq!(list.iter().filter(|r| r.go).count(), 3);
    under_limit::keep(&mut w, go[0], false).unwrap();
    assert!(!under_limit::is_kept(&w, go[0]));
    let bytes = rmp_serde::to_vec_named(&w.front_office.college).unwrap();
    assert!(!bytes.windows(4).any(|b| b == b"keep"), "nothing written while nobody is kept");
    under_limit::keep(&mut w, go[0], true).unwrap();

    // The day before the deadline nothing happens; that evening the staff
    // cuts to the limit, and your inbox names them.
    w.today = day.add(-1);
    under_limit::deadline_day(&mut w, day.add(-1));
    assert_eq!(under_limit::headline(&w, j).over(), 3);
    w.today = day;
    under_limit::deadline_day(&mut w, day);
    assert_eq!((under_limit::headline(&w, j).over(), under_limit::headline(&w, j).used), (0, 9));
    let kept = men.iter().copied().find(|&i| w.people[i].player.id == go[0]).unwrap();
    assert!(w.people[kept].cut_here().is_none(), "the man you kept stayed");
    assert!(needs(&w).is_none());
    let lines: Vec<&String> =
        w.calendar.events.values().flatten().filter(|e| e.rule == "Your front office").map(|e| &e.text).collect();
    assert!(lines.iter().any(|t| t.contains("to reach the 9-man limit")), "{lines:?}");
}

#[test]
fn keeping_everyone_still_reaches_the_limit() {
    let (mut w, j, men) = camp(12, 9);
    let day = first_game(&w, j).add(-1);
    for &i in &men {
        let id = w.people[i].player.id;
        under_limit::keep(&mut w, id, true).unwrap();
    }
    w.today = day;
    under_limit::deadline_day(&mut w, day);
    assert_eq!(under_limit::headline(&w, j).over(), 0);
}
