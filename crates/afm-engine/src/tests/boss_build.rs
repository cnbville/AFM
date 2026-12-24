//! A new head coach's build years (`world::folk::boss::build_years`): a
//! boss who hires you after a losing season sets the wins goal from the
//! team you took over and how real teams climb back, not from the
//! program's last three years, and his usual read returns after three
//! seasons or when you took the team over at its own level.

use super::legacy::seat;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::boss::{self, GoalKind};
use crate::world::program::ProgramSeason;

fn season(year: i32, wins: u32, losses: u32, coach: Option<usize>) -> ProgramSeason {
    ProgramSeason {
        year,
        wins,
        losses,
        conference_title: false,
        national_title: false,
        coach,
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: None,
        points: [0, 0],
        share: None,
        vacated: 0,
        post: Default::default(),
        sides: None,
        rooms: None,
    }
}

/// Your program with the given seasons (oldest first, `true` yours) before
/// the goal season, and his wins goal.
fn wins(w: &mut World, rows: &[(u32, u32, bool)]) -> u8 {
    let team = Team::seat(w).unwrap();
    let p = w.seat.and_then(|s| s.program).unwrap();
    let you = w.career.as_ref().unwrap().coach;
    let first = boss::goal_season(w, team) - rows.len() as i32;
    w.programs[p].seasons = rows
        .iter()
        .enumerate()
        .map(|(k, &(wn, l, mine))| season(first + k as i32, wn, l, if mine { Some(you) } else { None }))
        .collect();
    boss::draft_goals(w, team).iter().find_map(|g| if let GoalKind::Wins(n) = g { Some(*n) } else { None }).unwrap()
}

#[test]
fn a_boss_gives_a_new_coach_build_years_after_a_losing_season() {
    let mut w = seat("college");
    // Cain's case: two winning years, then 2-10, and you're hired. The old
    // read (the three years' average and a step up) asked about 7.
    let took = [(8, 5, false), (7, 5, false), (8, 4, false), (7, 5, false), (2, 10, false)];
    let y1 = wins(&mut w, &took);
    let team = Team::seat(&w).unwrap();
    // The old read, by his patience: (7/12 + 8/12 + 2/12) / 3 + 0.08.
    let shift = 0.01 * (boss::boss(&w, team).patience - 10.0);
    let old = (((7.0 + 8.0 + 2.0) / 36.0 + 0.08 - shift).clamp(0.25, 0.85) * 12.0).round() as u8;
    assert!(y1 < old, "year one after 2-10: {y1}, the old read {old}");
    assert!(boss::build_years(&w, team).is_some_and(|g| g.season == 1 && g.took.wins == 2));
    // About 4.7 wins at an even-tempered boss.
    assert!((y1 as f64 - (4.74 - 12.0 * shift)).abs() <= 0.5, "{y1}");
    // Year two after a 4-8 first season: a step on, still short of a bowl.
    let mut two = took.to_vec();
    two.push((4, 8, true));
    let y2 = wins(&mut w, &two);
    assert!(y2 >= y1 && y2 <= old, "year two: {y2} (year one {y1})");
    assert!(boss::build_years(&w, team).is_some_and(|g| g.season == 2));
    // A coach who won 9 in year one is read on his own record.
    let mut fast = took.to_vec();
    fast.push((9, 3, true));
    assert!(wins(&mut w, &fast) > y2);
    // After three seasons his usual read returns.
    let mut four = two.clone();
    four.extend([(6, 6, true), (7, 5, true)]);
    wins(&mut w, &four);
    assert!(boss::build_years(&w, team).is_none());
    // A team you took over at its own level is no build year.
    let good = [(9, 3, false), (9, 3, false), (10, 2, false), (9, 3, false), (10, 2, false)];
    wins(&mut w, &good);
    assert!(boss::build_years(&w, team).is_none());
}

#[test]
fn the_build_year_goal_names_the_team_you_took_over() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    wins(&mut w, &[(8, 5, false), (7, 5, false), (8, 4, false), (2, 10, false)]);
    let why = boss::why_goal(&w, team, GoalKind::Wins(5), 0);
    assert!(why.contains("2-10") && why.contains("competitive"), "{why}");
}
