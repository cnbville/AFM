//! Road and home games in a college season come in the runs real ones do
//! (final college list, piece 8), and no school is short of home games.

use std::collections::{BTreeMap, HashSet};

use crate::calendar::{Date, YearDates};
use crate::world::college::new_season;
use crate::world::data::Division;
use crate::world::deals;
use crate::world::finance::college::tier;
use crate::world::schedule::first_week;
use crate::world::{World, WorldOptions};

/// The first season read, and the last.
const SPAN: (i32, i32) = (2021, 2028);

/// The longest run of games at one kind of site.
fn longest(season: &str, site: char) -> usize {
    season.split(|c| c != site).map(str::len).max().unwrap_or(0)
}

/// Eight seasons built one after another as the clock builds them, each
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
    // By level and season: the teams, the ones playing the weekend before
    // Labor Day's, their games and the FCS schools they host.
    let mut early: BTreeMap<(&str, i32), [f64; 4]> = BTreeMap::new();
    // By level and season: how many teams open in their first week or
    // before it, in the one after, and later than that; and the most weeks
    // a team has open in a row once it has opened.
    let mut opened: BTreeMap<(&str, i32), [usize; 4]> = BTreeMap::new();
    let mut late: Vec<String> = Vec::new();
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
        let games = &w.college.as_ref().unwrap().games;
        for p in w.programs.iter().filter(|p| p.fields_games(y)) {
            let on = |g: &&crate::world::schedule::Game| g.involves(p.id);
            // Tuesday to Monday belongs to the Saturday between.
            let week = |d: Date| w.dates.cfb_weeks.iter().rposition(|s| s.add(-4) <= d);
            let mut weeks: Vec<usize> = games.iter().filter(on).filter_map(|g| week(g.date)).collect();
            weeks.sort_unstable();
            let by = p.division.name();
            let o = opened.entry((by, y)).or_default();
            let after = weeks[0].saturating_sub(first_week(p.division, y));
            o[after.min(2)] += 1;
            o[3] = o[3].max(weeks.windows(2).map(|k| (k[1] - k[0]).saturating_sub(1)).max().unwrap_or(0));
            if after > (p.division != Division::FBS) as usize {
                late.push(format!("{} ({by}, {y}): {weeks:?}", p.real_name));
            }
        }
        if y >= SPAN.0 {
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
                let e = early.entry((level, y)).or_default();
                e[0] += 1.0;
                e[1] += (mine[0].0 <= w.dates.cfb_weeks[0].add(2)) as u32 as f64;
                e[2] += mine.len() as f64;
                let fcs = |q: usize| w.programs[q].division == Division::FCS;
                e[3] += games.iter().filter(|g| g.home == p.id && fcs(g.away)).count() as f64;
                let days: HashSet<Date> = mine.iter().map(|m| m.0).collect();
                assert_eq!(days.len(), mine.len(), "{} plays twice in a day in {y}", p.real_name);
                let season = mine.iter().map(|m| m.1).collect();
                seasons.entry(level).or_default().push((y, p.real_name.clone(), season));
            }
        }
        deals::top_up(&mut w);
    }
    for (&(level, y), e) in &early {
        eprintln!(
            "{level} {y}: {:.3} of {} open in Week 0, {:.2} games, {:.2} FCS visitors",
            e[1] / e[0],
            e[0],
            e[2] / e[0],
            e[3] / e[0]
        );
    }
    // Everyone opens when real teams do. In the FBS one team of 931 opened
    // a week late in 2019-2026 and none later; at the levels below, outside
    // the two leagues that start late (the Ivy League and the NESCAC, which
    // the world doesn't hold back yet), eight of 3,532 opened later than
    // their second week in 2014-2026 (`schedule_runs.json`, `opens`). Before,
    // only the first week a team hadn't opened yet counted against its
    // dates, so Air Force sat out two of them and then played 12 in a row.
    for ((by, y), o) in &opened {
        eprintln!("{by} {y}: opens on time {}, a week late {}, later {}; open in a row {}", o[0], o[1], o[2], o[3]);
    }
    eprintln!("late: {late:#?}");
    let mut later: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
    for ((by, y), o) in &opened {
        let teams = (o[0] + o[1] + o[2]) as f64;
        let second = match *by {
            "FBS" => 0.02,
            // Real: 3.5% and 5%.
            "FCS" => 0.08,
            "D3" => 0.12,
            // Real: one to six in a hundred, and one in two to one in four
            // with a week to spare (2024 on).
            _ => 0.55,
        };
        assert!(o[1] as f64 <= second * teams, "{by} {y}: {} teams open a week late", o[1]);
        let l = later.entry(*by).or_insert((0, 0.0));
        *l = (l.0 + o[2], l.1 + teams);
    }
    // Later still: real teams do 0.23% of the time, and never in the FBS. It
    // is counted over all the seasons, since one NAIA team in one season is
    // already 1% of its level.
    for (by, (n, teams)) in later {
        let most = if by == "FBS" { 0.0 } else { 0.003 };
        assert!(n as f64 <= most * teams, "{by}: {n} of {teams} seasons open later than a week late");
    }
    // Who opens the weekend before Labor Day's: the few real exceptions
    // through 2026 in the FBS (5.4% of its teams a year 2021-2025, 11.7% in
    // 2026) and 2025 in the FCS (5.6%), nobody in Divisions II and III;
    // then everyone's season starts there, Division III's apart. Before,
    // 12% of every level's teams in every season.
    let opens = |levels: &[&str], years: std::ops::RangeInclusive<i32>| {
        let of = early.iter().filter(|(k, _)| levels.contains(&k.0) && years.contains(&k.1));
        let (teams, opened) = of.fold((0.0, 0.0), |s, (_, e)| (s.0 + e[0], s.1 + e[1]));
        opened / teams
    };
    let fbs = ["Power 4", "Group of 5"];
    for (levels, years, low, high) in [
        (&fbs[..], 2021..=2025, 0.05, 0.12),
        (&fbs[..], 2026..=2026, 0.09, 0.14),
        (&fbs[..], 2027..=2028, 0.85, 1.0),
        (&["FCS"][..], 2021..=2025, 0.03, 0.08),
        (&["FCS"][..], 2026..=2028, 0.85, 1.0),
        (&["Division II"][..], 2021..=2025, 0.0, 0.0),
        (&["Division II"][..], 2026..=2028, 0.55, 0.85),
        (&["Division III"][..], 2021..=2028, 0.0, 0.0),
    ] {
        let share = opens(levels, years.clone());
        assert!((low..=high).contains(&share), "{levels:?} {years:?}: {share:.3} open in Week 0");
    }
    // A Power 4 school's FCS visitor, one nearly every season with nine
    // league games as with eight (real 0.84 a school 2021-2026, 0.88 in
    // 2026; the game cut it to 0.43 that year), and a Group of 5 school's
    // (real 0.97).
    let visitors = |level: &str, years: std::ops::RangeInclusive<i32>| {
        let of = early.iter().filter(|(k, _)| k.0 == level && years.contains(&k.1));
        let (teams, hosted) = of.fold((0.0, 0.0), |s, (_, e)| (s.0 + e[0], s.1 + e[3]));
        hosted / teams
    };
    for (level, years, low, high) in [
        ("Power 4", 2021..=2025, 0.75, 0.95),
        ("Power 4", 2026..=2028, 0.75, 0.95),
        ("Group of 5", 2021..=2028, 0.85, 1.05),
    ] {
        let hosted = visitors(level, years.clone());
        assert!((low..=high).contains(&hosted), "{level} {years:?}: {hosted:.2} FCS visitors a school");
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
            assert!(share(&|s| homes(s) >= 8) <= 0.07, "too many Power 4 schools with eight home games");
            assert!(share(&|s| homes(&s[..2]) == 0) <= 0.10, "too many Power 4 schools open with two away");
            assert!(all.iter().all(|s| (4..=8).contains(&homes(&s.2))), "a Power 4 school's home games");
        }
    }
}
