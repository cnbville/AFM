//! Road and home games in a college season come in the runs real ones do
//! (final college list, piece 8), and no school is short of home games.

use std::collections::{BTreeMap, HashSet};

use crate::calendar::{Date, YearDates};
use crate::world::college::new_season;
use crate::world::data::Division;
use crate::world::deals;
use crate::world::finance::college::tier;
use crate::world::{World, WorldOptions};

/// The first season read, and the last.
const SPAN: (i32, i32) = (2021, 2026);

/// The longest run of games at one kind of site.
fn longest(season: &str, site: char) -> usize {
    season.split(|c| c != site).map(str::len).max().unwrap_or(0)
}

/// Six seasons built one after another as the clock builds them, each
/// February's contracts in between: every team's season read as a string of
/// home (H), road (A) and neutral (N) games and set against real schedules,
/// 2014-2025 without 2020 (`data/real-world/schedule_runs.json`): the share
/// of teams with a run of three road games is 2.4% at a Power 4 school,
/// 11.3% in the Group of 5, 20.6% in the FCS, 16.0% in Division II and 9.6%
/// in Division III; four in a row 0.0, 0.4, 3.5, 2.3 and 0.6%. Before, with
/// the dates drawn a game at a time, it was 43.8% and 11.9% at a Power 4
/// school, and one team in ten there had five home games or fewer (real
/// 1.4%).
#[test]
fn road_and_home_games_come_in_real_runs() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 42, ..Default::default() });
    let mut seasons: BTreeMap<&str, Vec<(i32, String, String)>> = BTreeMap::new();
    while w.year < SPAN.1 {
        w.year += 1;
        w.dates = YearDates::new(w.year);
        crate::world::program::apply_history(&mut w);
        // The books need a few Februaries behind them.
        if w.year < SPAN.0 - 6 {
            continue;
        }
        w.college_prev = w.college.take();
        w.college = Some(new_season(&w));
        let y = w.year;
        if y >= SPAN.0 {
            let games = &w.college.as_ref().unwrap().games;
            for p in w.programs.iter().filter(|p| p.fields_games(y)) {
                let level = match (p.division, tier(&w, p.id, y)) {
                    (_, 0) => "Power 4",
                    (Division::FBS, _) => "Group of 5",
                    (Division::FCS, _) => "FCS",
                    (Division::D2, _) => "Division II",
                    (Division::D3, _) => "Division III",
                    _ => continue,
                };
                let mut mine: Vec<(Date, char)> = games
                    .iter()
                    .filter(|g| g.involves(p.id))
                    .map(|g| {
                        (
                            g.date,
                            if g.site.is_some() {
                                'N'
                            } else if g.home == p.id {
                                'H'
                            } else {
                                'A'
                            },
                        )
                    })
                    .collect();
                mine.sort_unstable();
                let days: HashSet<Date> = mine.iter().map(|m| m.0).collect();
                assert_eq!(days.len(), mine.len(), "{} plays twice in a day in {y}", p.real_name);
                let season = mine.iter().map(|m| m.1).collect();
                seasons.entry(level).or_default().push((y, p.real_name.clone(), season));
            }
        }
        deals::top_up(&mut w);
    }
    // Each level's share of teams with a run of three road games, four road
    // games and five home games, between bounds around the real ones.
    let bounds = [
        ("Power 4", [(0.0, 0.05), (0.0, 0.005), (0.0, 0.05)]),
        ("Group of 5", [(0.05, 0.18), (0.0, 0.015), (0.0, 0.01)]),
        ("FCS", [(0.14, 0.28), (0.01, 0.06), (0.0, 0.01)]),
        ("Division II", [(0.10, 0.22), (0.005, 0.045), (0.0, 0.01)]),
        ("Division III", [(0.05, 0.14), (0.0, 0.015), (0.0, 0.01)]),
    ];
    for (level, bounds) in bounds {
        let all = &seasons[level];
        let share = |of: &dyn Fn(&str) -> bool| all.iter().filter(|s| of(&s.2)).count() as f64 / all.len() as f64;
        let runs =
            [share(&|s| longest(s, 'A') >= 3), share(&|s| longest(s, 'A') >= 4), share(&|s| longest(s, 'H') >= 5)];
        let homes = |s: &str| s.matches('H').count();
        eprintln!(
            "{level} ({}): three road games in a row {:.3}, four {:.3}; home games {:.3}, {:.3}, five {:.3}; home games {:.3?}",
            all.len(),
            runs[0],
            runs[1],
            share(&|s| longest(s, 'H') >= 3),
            share(&|s| longest(s, 'H') >= 4),
            runs[2],
            (3..=9).map(|n| share(&|s| homes(s) == n)).collect::<Vec<f64>>()
        );
        for (run, (low, high)) in runs.into_iter().zip(bounds) {
            assert!((low..=high).contains(&run), "{level}: {run:.3} outside {low} to {high}");
        }
        for (y, name, s) in all {
            assert!(longest(s, 'A') <= 5 && longest(s, 'H') <= 6, "{name} {y}: {s}");
        }
        if level == "Power 4" {
            assert!(share(&|s| homes(s) <= 5) <= 0.06, "too many Power 4 schools with five home games");
            assert!(share(&|s| homes(s) >= 8) <= 0.12, "too many Power 4 schools with eight home games");
            assert!(share(&|s| homes(&s[..2]) == 0) <= 0.10, "too many Power 4 schools open with two away");
            assert!(all.iter().all(|s| (4..=8).contains(&homes(&s.2))), "a Power 4 school's home games");
        }
    }
}
