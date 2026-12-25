//! The Academic Progress Rate (`world/apr.rs`): each season's own rules on a
//! team's numbers, the points a term earns, and what a penalty takes. On the
//! tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::Date;
use crate::tendencies::Style;
use crate::training::rules::Block;
use crate::training::rules::Tier;
use crate::training::week::{books, program_frame, work_out};
use crate::world::apr::{self, Notice, Numbers, Relief, Ruling, Year, rule};
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::grades::{Term, TermKind};
use crate::world::{Stage, World};

/// A team at `four` over four years, `two` over the last two.
fn at(four: u32, two: u32) -> Numbers {
    Numbers { four, judged: four, two, last: two, before: two, years: 4, zeros: 7, degrees: 0.4 }
}

fn past(v: &[(i32, u8, Relief)]) -> Vec<Notice> {
    v.iter().map(|&(s, level, relief)| Notice { season: s as i16, level, relief, ..Default::default() }).collect()
}

#[test]
fn todays_rule_takes_practice_and_the_postseason_and_grows_the_second_time() {
    let none = Relief::None;
    let clean = rule(&at(931, 925), 2026, &[], true, false);
    assert_eq!((clean.level, clean.ban), (0, false), "930 is the line");
    let first = rule(&at(921, 922), 2026, &[], true, false);
    assert_eq!((first.level, first.ban, first.cut), (1, true, 0));
    let again = rule(&at(921, 922), 2027, &past(&[(2026, 1, none)]), true, false);
    assert_eq!((again.level, again.ban), (2, true));
    // Two clean years don't wipe the level, three do.
    let two = past(&[(2024, 1, none), (2025, 0, none), (2026, 0, none)]);
    assert_eq!(rule(&at(921, 922), 2027, &two, true, false).level, 2);
    let three = past(&[(2024, 1, none), (2025, 0, none), (2026, 0, none), (2027, 0, none)]);
    assert_eq!(rule(&at(921, 922), 2028, &three, true, false).level, 1);
    // A repeat team whose last two years average 950 keeps its postseason.
    let better = rule(&at(921, 951), 2027, &past(&[(2026, 1, none)]), true, false);
    assert_eq!((better.level, better.ban, better.relief), (1, false, Relief::Improvement));
    // Two years of points judge nobody.
    let young = Numbers { years: 2, ..at(800, 800) };
    assert_eq!(rule(&young, 2026, &[], true, false).level, 0);
}

#[test]
fn a_school_with_few_resources_gets_its_own_look_but_never_an_fbs_one() {
    let n = Numbers { degrees: 0.55, ..at(921, 925) };
    let r = rule(&n, 2026, &[], false, true);
    assert_eq!((r.level, r.ban, r.relief), (1, false, Relief::Mission));
    assert!(rule(&n, 2026, &[], true, true).ban, "an FBS school has the money");
    // The mission counts once, then the rate has to be getting better.
    let had = past(&[(2026, 1, Relief::Mission)]);
    let bad = Numbers { degrees: 0.55, ..at(905, 910) };
    let r = rule(&bad, 2027, &had, false, true);
    assert_eq!((r.level, r.ban), (2, true));
}

#[test]
fn each_season_has_its_own_rules() {
    // The pandemic's years: nobody, then no lost postseason in 2020 and 2024.
    assert_eq!(rule(&at(880, 880), 2022, &[], true, false).level, 0);
    let r = rule(&at(880, 880), 2024, &[], true, false);
    assert_eq!((r.level, r.ban, r.relief), (1, false, Relief::Pandemic));
    // The line came in steps.
    assert_eq!(rule(&at(910, 910), 2013, &[], true, false).level, 0);
    assert!(rule(&at(890, 920), 2013, &[], true, false).ban);
    assert_eq!(rule(&at(925, 945), 2014, &[], true, false).level, 0);
    assert!(rule(&at(925, 935), 2014, &[], true, false).ban);
    // Before 2012: scholarships under 925, and under 900 a warning, practice,
    // then the postseason.
    let r = rule(&at(920, 920), 2008, &[], true, false);
    assert_eq!((r.cut, r.level, r.ban), (7, 0, false));
    assert_eq!(rule(&Numbers { zeros: 20, ..at(920, 920) }, 2008, &[], false, false).cut, 6);
    let mut v: Vec<Notice> = Vec::new();
    for (season, level, ban) in [(2007, 0, false), (2008, 1, false), (2009, 1, true)] {
        let r = rule(&at(880, 880), season, &v, true, false);
        assert_eq!((r.level, r.ban), (level, ban), "{season}");
        v.push(r);
    }
}

fn men(w: &mut World, n: usize) -> (usize, Vec<usize>) {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    let v = super::grades::fill(w, n, 2, 3.1);
    (j, v)
}

/// A whole year on a small team: who fails, leaves, moves in good standing
/// or takes his degree, and what it does to the rate.
#[test]
fn a_year_counts_grades_and_who_came_back() {
    let mut w = seat("scholarship");
    let y = 2037;
    w.year = y;
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    // Only these men are on the team.
    for p in w.people.iter_mut().filter(|p| p.college == Some(j)) {
        p.stage = Stage::Done;
        p.college = None;
    }
    let (_, v) = men(&mut w, 10);
    for &i in &v {
        w.people[i].walk_on = false;
    }
    let other = w.programs.iter().position(|p| p.division == Division::FCS).unwrap();
    let term = |kind, passed, short| {
        Some(Term { season: y as i16, kind, took: 12, passed, short, gpa: 2.8, cum: 2.8, tried: 60, ..Term::default() })
    };
    apr::day(&mut w, apr::fall_census(y));
    for &i in &v {
        w.people[i].cal.term = term(TermKind::Fall, 12, 0);
    }
    w.people[v[0]].cal.term = term(TermKind::Fall, 3, 0);
    apr::fall_grades(&mut w);
    // He failed and is gone; the second moves in good standing.
    w.people[v[0]].stage = Stage::Declared;
    w.people[v[0]].cal.declare_plan = Some(true);
    w.people[v[1]].college = Some(other);
    apr::day(&mut w, apr::spring_census(y + 1));
    w.year = y + 1;
    for &i in &v {
        w.people[i].cal.term = term(TermKind::Spring, 12, 0);
    }
    w.people[v[2]].cal.term = term(TermKind::Spring, 3, 1);
    apr::spring_grades(&mut w);
    // Summer school saves the third; the fourth graduated.
    w.people[v[2]].cal.spring_ineligible = false;
    w.people[v[3]].cal.graduated = true;
    apr::camp_grades(&mut w);
    apr::day(&mut w, apr::fall_census(y + 1));
    let t = &w.apr.teams[j];
    let year = t.years.last().unwrap();
    // Fall: ten men, one lost both points, one return point taken out.
    // Spring: eight men, every point earned.
    assert_eq!(year.grades, (9 + 8, 10 + 8));
    assert_eq!(year.back, (8 + 8, 9 + 8));
    assert_eq!((year.zeros, year.degrees, year.no_degree), (1, 1, 1));
    assert_eq!(year.rate(), Some(943));
    assert_eq!(t.lost.len(), 1);
    assert_eq!((t.lost[0].id, t.lost[0].points()), (w.people[v[0]].player.id, 2));
    // The next count is open with the men still here.
    assert_eq!(w.apr.open.len(), 1);
}

/// Three bad years, the NCAA's day in May, and the season that follows.
#[test]
fn a_bad_rate_reaches_the_standings_and_the_practice_field() {
    let mut w = seat("scholarship");
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    let y = w.today.year() + 1;
    w.apr.teams.resize_with(w.programs.len(), Default::default);
    w.apr.teams[j].years = (y - 5..y - 1)
        .map(|s| Year { season: s as i16, grades: (150, 170), back: (152, 168), ..Default::default() })
        .collect();
    let dates = w.season_dates(y);
    let before = program_frame(&w, &dates, j);
    w.today = apr::notice_day(y);
    let day = w.today;
    apr::day(&mut w, day);
    let r = *apr::notice(&w, j, y).unwrap();
    assert!(r.ban && r.level == 1, "{r:?}");
    assert!(w.programs[j].era.banned(y) && !w.programs[j].era.banned(y + 1));
    assert_eq!(apr::public_rate(&w, j), Some(u32::from(r.rate)));
    // The season's weeks: 16 hours and two days off; the rest as it was.
    let f = program_frame(&w, &dates, j);
    assert_eq!(f.whole(), before);
    let monday = Date::ymd(y, 10, 1).on_or_after(crate::calendar::Weekday::Mon);
    let b = books(&f, monday, "", false)[2];
    assert_eq!((b.block, b.week_min, b.days_off), (Block::Season, Some(960), 2));
    assert_eq!(books(&before, monday, "", false)[2].week_min, Some(1200));
    // Level Two takes the next spring.
    w.programs[j].era.apr = vec![Ruling { season: y, level: 2, ban: true, cut: 0 }];
    assert!(apr::loses_spring(&w, j, y + 1) && !apr::loses_spring(&w, j, y));
    let next = w.season_dates(y + 1);
    let f = program_frame(&w, &next, j);
    let spring = next.spring_practice.0.add(7);
    assert_eq!(f.block(spring), Block::Winter);
    assert_eq!(f.whole().block(spring), Block::Spring);
    assert_eq!(books(&f, spring.on_or_before(crate::calendar::Weekday::Mon), "", false)[2].week_min, Some(240));
    assert_eq!(f.block(next.fall_camp.add(3)), Block::Camp);
    // The work he gets that week falls well short of a full one, and a week
    // the penalty doesn't touch is the same week.
    let monday = spring.on_or_before(crate::calendar::Weekday::Mon);
    let week = |f: &crate::training::rules::Frame, m: Date| {
        work_out(Tier::College, f, m, &Style::default(), &[], false, "", false, 0).0.r[0]
    };
    let sum = |r: [f64; crate::training::FAMILIES]| r.iter().sum::<f64>();
    assert!(sum(week(&f, monday)) < 0.8 * sum(week(&f.whole(), monday)));
    let camp = next.fall_camp.on_or_after(crate::calendar::Weekday::Mon);
    assert_eq!(week(&f, camp), week(&f.whole(), camp));
}

/// Five-win teams fill the last bowl places by the rate since 2015, and from
/// 2026 the bowl's own league goes first.
#[test]
fn five_win_teams_are_asked_by_their_rate() {
    let teams = || {
        vec![(1, false, Some(950)), (2, true, Some(925)), (3, true, Some(940)), (4, false, None), (5, false, Some(980))]
    };
    let by = crate::world::bowls::by_rate;
    assert_eq!(by(2014, teams()), [1, 2, 3, 4, 5]);
    assert_eq!(by(2015, teams()), [5, 1, 3, 2, 4]);
    assert_eq!(by(2026, teams()), [3, 5, 1, 2, 4]);
}
