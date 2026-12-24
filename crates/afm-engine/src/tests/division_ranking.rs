//! Below the FBS each division has its own weekly ranking, its own playoff
//! line and its own big games (final list piece 12): no bowl decides
//! anything there.

use std::collections::BTreeMap;

use crate::calendar::rules::playoff_teams;
use crate::calendar::{Date, Loudness, Weekday, YearDates};
use crate::world::college::{self, division_poll_of, rank_of};
use crate::world::data::Division;
use crate::world::folk::boss::GoalKind;
use crate::world::folk::{Team, bar_goals};
use crate::world::schedule::{Game, GameKind, Played, Tag, field_day, regular_end};
use crate::world::{World, WorldOptions};

const YEAR: i32 = 2026;

/// A 2026 season where every league of the divisions below the FBS has
/// played itself round once, each team beating every league mate listed
/// after it.
fn played_out() -> World {
    let mut w = World::empty(WorldOptions {
        scale: 0.001,
        history_years: 0,
        start_year: YEAR + crate::world::SPIN_UP_YEARS as i32,
        ..Default::default()
    });
    w.recording = true;
    w.year = YEAR;
    w.rules = w.changes.rules(YEAR);
    w.dates = YearDates::new(YEAR);
    let mut leagues: BTreeMap<(usize, String), Vec<usize>> = BTreeMap::new();
    for k in 0..w.programs.len() {
        let p = &mut w.programs[k];
        if p.division != Division::FBS && p.fields_games(YEAR) {
            // The ranking lists only teams with men on them.
            p.roster = vec![0];
            leagues.entry((p.division as usize, p.conference.clone())).or_default().push(k);
        }
    }
    let mut cs = college::new_season(&w);
    cs.games.clear();
    cs.started = true;
    let day = Date::ymd(YEAR, 9, 12);
    for m in leagues.values() {
        for (i, &a) in m.iter().enumerate() {
            for &b in &m[i + 1..] {
                let mut g = Game::new(day, a, b, w.programs[a].division, GameKind::Regular);
                g.conference = true;
                g.played = Some(Played { score: [27, 17], home_won: true, ..Played::default() });
                cs.games.push(g);
                cs.results[a].wins += 1;
                cs.results[a].conf_wins += 1;
                cs.results[b].losses += 1;
                cs.results[b].conf_losses += 1;
            }
        }
    }
    w.college = Some(cs);
    w
}

fn sunday(m: u32, d: u32) -> Date {
    Date::ymd(YEAR, m, d).on_or_after(Weekday::Sun)
}

#[test]
fn every_division_below_the_fbs_is_ranked_from_october() {
    let mut w = played_out();
    w.today = sunday(9, 20);
    college::release_division_polls(&mut w);
    assert!(w.college.as_ref().unwrap().division_polls.is_empty(), "nothing before October");
    w.today = sunday(10, 1);
    college::release_division_polls(&mut w);
    let cs = w.college.as_ref().unwrap();
    for d in Division::ALL.into_iter().filter(|&d| d != Division::FBS) {
        let p = division_poll_of(cs, d).unwrap_or_else(|| panic!("{d:?} has no ranking"));
        assert_eq!(p.top.len(), 25, "{d:?}");
        assert!(p.top.iter().chain(&p.field).all(|&t| w.programs[t].division == d), "{d:?}");
        assert_eq!(rank_of(cs, d, p.top[2]), Some(3));
        assert_eq!(rank_of(cs, Division::FBS, p.top[2]), None, "the polls don't rank it");
        // The field its committee would pick, and the teams on its line.
        if d != Division::JUCO {
            assert_eq!(p.field.len(), playoff_teams(d, YEAR), "{d:?}");
            let inside = p.edge.iter().filter(|t| p.field.contains(t)).count();
            assert!((1..=6).contains(&inside) && p.edge.len() - inside == 6, "{d:?}: {:?}", p.edge);
        }
    }
    // Your Polls page and Monday memo read your own division's.
    let d3 = division_poll_of(cs, Division::D3).unwrap().top[0];
    let weeks = w.own_poll_weeks(d3, false);
    assert_eq!((weeks.len(), weeks[0].kind, weeks[0].top[0]), (1, "Division III ranking", d3));
    // The last ranking is the field itself, on the day it is picked.
    let last = regular_end(Division::FCS, &w.dates);
    assert_eq!(field_day(Division::FCS, &w.dates), last.add(1));
    let n = cs.division_polls.len();
    w.today = w.dates.selection_day;
    college::release_division_polls(&mut w);
    assert_eq!(w.college.as_ref().unwrap().division_polls.len(), n, "none once every field is picked");
}

/// A last league game between two teams, read on its morning.
fn morning(w: &mut World, a: usize, b: usize) -> (Vec<Tag>, [bool; 2], Vec<&'static str>, Loudness) {
    let d = regular_end(w.programs[a].division, &w.dates);
    let mut g = Game::new(d, a, b, w.programs[a].division, GameKind::Regular);
    g.conference = w.programs[a].conference == w.programs[b].conference;
    let cs = w.college.as_mut().unwrap();
    cs.games.push(g);
    w.today = d;
    college::day_stakes(w, d);
    let g = w.college.as_mut().unwrap().games.pop().unwrap();
    (g.tags, g.huge_for, g.why, g.loud)
}

#[test]
fn the_league_race_and_the_playoff_line_make_big_games_below_the_fbs() {
    let mut w = played_out();
    w.today = sunday(11, 8);
    college::release_division_polls(&mut w);
    let poll = division_poll_of(w.college.as_ref().unwrap(), Division::FCS).unwrap().clone();
    let conf = |w: &World, t: usize| w.programs[t].conference.clone();
    // Two leaders of one league in the last game: its title.
    let first = poll.top[0];
    let mates: Vec<usize> = (0..w.programs.len())
        .filter(|&t| w.programs[t].division == Division::FCS && conf(&w, t) == conf(&w, first))
        .collect();
    let second = mates.iter().copied().filter(|&t| t != first).min_by_key(|&t| {
        let r = &w.college.as_ref().unwrap().results[t];
        r.conf_losses
    });
    let (tags, huge, why, _) = morning(&mut w, first, second.unwrap());
    assert_eq!(huge, [true; 2], "{tags:?} {why:?}");
    assert!(why.contains(&"a conference title in the last game"), "{why:?}");
    assert!(!why.iter().any(|x| x.contains("bowl")), "{why:?}");
    // The bottom of a league: nothing at stake for either.
    let mut low = mates.clone();
    low.sort_by_key(|&t| std::cmp::Reverse(w.college.as_ref().unwrap().results[t].conf_losses));
    let (tags, huge, why, loud) = morning(&mut w, low[0], low[1]);
    assert_eq!(huge, [false; 2], "{tags:?} {why:?}");
    assert!(loud < Loudness::Big);
    // A team on the playoff's line plays its season in the last game, while
    // a team that can't make it plays for nothing.
    let games = |w: &World, t: usize| w.college.as_ref().unwrap().results[t].games();
    if let Some(&t) = poll.edge.iter().find(|&&t| games(&w, t) >= 7) {
        let other = low.iter().copied().find(|&x| x != t && !poll.edge.contains(&x)).unwrap();
        let (_, huge, why, _) = morning(&mut w, t, other);
        assert_eq!(huge, [true, false], "{why:?}");
        assert!(why.contains(&"a playoff place in the last game"), "{why:?}");
    }
}

#[test]
fn the_postseason_is_a_bowl_only_in_the_fbs() {
    use crate::world::bar::Rung;
    let w = played_out();
    let of = |d: Division| Team::College((0..w.programs.len()).find(|&p| w.programs[p].division == d).unwrap());
    let goal = |t: Team| bar_goals::at_level(&w, t, GoalKind::Postseason);
    assert_eq!(goal(of(Division::FBS)), GoalKind::Postseason);
    assert!(of(Division::FBS).plays_bowls(&w));
    for d in Division::ALL.into_iter().filter(|&d| d != Division::FBS) {
        assert_eq!(goal(of(d)), GoalKind::Reach(Rung::Playoffs), "{d:?}");
        assert!(!of(d).plays_bowls(&w), "{d:?}");
    }
}

#[test]
fn a_school_with_no_athletic_aid_offers_a_roster_place() {
    use crate::world::ncaa::offer_word;
    let w = played_out();
    for p in &w.programs {
        let word = offer_word(p, YEAR);
        match p.division {
            Division::D3 => assert_eq!(word, "roster place", "{}", p.real_name),
            Division::D2 => assert_eq!(word, "scholarship", "{}", p.real_name),
            _ => {}
        }
    }
    let ivy = w.programs.iter().find(|p| p.conference == "Ivy").unwrap();
    assert_eq!(offer_word(ivy, YEAR), "roster place");
}
