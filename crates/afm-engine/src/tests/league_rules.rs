//! Each college league plays by its own rules of the year: how many league
//! games, who meets for the title, and how a tie breaks (`league_rules.rs`).

use std::collections::{BTreeMap, HashMap};

use crate::calendar::YearDates;
use crate::world::college::{self, CollegeSeason};
use crate::world::data::Division;
use crate::world::league_rules::{Table, games, has_title_game, leagues, race, title_site};
use crate::world::schedule::{Game, GameKind, Played};
use crate::world::{World, WorldOptions, power};

/// A world with the real leagues of a season, every program with a team.
fn world(year: i32) -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 42, ..Default::default() });
    move_on(&mut w, year);
    w
}

fn move_on(w: &mut World, year: i32) {
    while w.year < year {
        w.year += 1;
        w.dates = YearDates::new(w.year);
        crate::world::program::apply_history(w);
    }
    w.rules = w.changes.rules(year);
    for p in w.programs.iter_mut() {
        p.roster = if p.fields_games(year) { vec![0] } else { Vec::new() };
    }
}

fn id(w: &World, name: &str) -> usize {
    w.programs.iter().position(|p| p.real_name == name).unwrap_or_else(|| panic!("no program {name}"))
}

fn members(w: &World, league: &str) -> Vec<usize> {
    let on = |d| leagues(w, d).remove(league);
    Division::ALL.into_iter().find_map(on).unwrap_or_else(|| panic!("no {league} in {}", w.year))
}

/// The schools at each count of league games.
fn counts(w: &World, league: &str) -> BTreeMap<u32, usize> {
    let m = members(w, league);
    let mut out = BTreeMap::new();
    for g in games(w, league, &m, w.year) {
        *out.entry(g).or_default() += 1;
    }
    out
}

/// The real counts (CFBD's schedules, title games left out), in the seasons
/// they changed.
#[test]
fn league_games_follow_the_real_year() {
    let real: &[(i32, &str, u32)] = &[
        (1987, "SEC", 6),
        (1991, "SEC", 7),
        (1992, "SEC", 8),
        (1995, "Big Ten", 8),
        (1999, "CUSA", 6),
        (2001, "CUSA", 7),
        (2002, "CUSA", 8),
        (2003, "PSAC", 6),
        (2005, "Pac-10", 8),
        (2006, "Pac-10", 9),
        (2010, "Big 12", 8),
        (2011, "Big 12", 9),
        (2015, "Big Ten", 8),
        (2016, "Big Ten", 9),
        (2020, "ACC", 10),
        (2021, "ACC", 8),
        (2022, "GAC", 11),
        (2023, "Pac-12", 9),
        (2024, "Mountain West", 7),
        (2025, "Mountain West", 8),
        (2025, "SEC", 8),
        (2025, "ACC", 8),
        (2026, "SEC", 9),
        (2026, "Pac-12", 7),
        (2026, "Sun Belt", 8),
    ];
    let mut w = world(1984);
    for &(year, league, want) in real {
        move_on(&mut w, year);
        let n = counts(&w, league);
        assert_eq!(n.keys().next_back(), Some(&want), "{league} {year}: {n:?}");
        assert!(n.values().sum::<usize>() * want as usize % 2 == 1 || n.len() == 1, "{league} {year}: {n:?}");
    }
    // The ACC's first year at nine: five schools still play eight.
    let acc = members(&w, "ACC");
    let eight = |w: &World, season: i32| -> Vec<String> {
        let g = games(w, "ACC", &acc, season);
        assert!(g.iter().all(|&g| g == 8 || g == 9));
        acc.iter().zip(g).filter(|x| x.1 == 8).map(|x| w.programs[*x.0].real_name.clone()).collect()
    };
    assert_eq!(acc.len(), 17);
    assert_eq!(eight(&w, 2026), ["Boston College", "Clemson", "Florida State", "Georgia Tech", "North Carolina"]);
    // Clemson's published 2027 has eight. From then on one of the 17 plays
    // eight, a different one each year.
    assert_eq!(eight(&w, 2027), ["Clemson"]);
    let turns: Vec<Vec<String>> = (2028..2045).map(|y| eight(&w, y)).collect();
    assert!(turns.iter().all(|t| t.len() == 1));
    assert_eq!(turns.iter().flatten().collect::<std::collections::BTreeSet<_>>().len(), 17);
}

/// Who each real title game matched, in the seasons around each change.
#[test]
fn title_games_match_who_the_league_sent_that_year() {
    // "d" its division winners, "t" its top two, "-" no title game.
    let real: &[(&str, &[(i32, char)])] = &[
        ("SEC", &[(1991, '-'), (1992, 'd'), (2023, 'd'), (2024, 't'), (2026, 't'), (2027, '-')]),
        ("Big Ten", &[(2010, '-'), (2011, 'd'), (2023, 'd'), (2024, 't'), (2026, 't'), (2027, '-')]),
        ("Big 12", &[(1996, 'd'), (2010, 'd'), (2011, '-'), (2016, '-'), (2017, 't'), (2026, 't'), (2030, '-')]),
        ("ACC", &[(2004, '-'), (2005, 'd'), (2019, 'd'), (2020, 't'), (2021, 'd'), (2023, 't'), (2027, '-')]),
        ("Pac-12", &[(2011, 'd'), (2021, 'd'), (2022, 't'), (2023, 't'), (2024, '-'), (2026, 't'), (2030, 't')]),
        ("American", &[(2014, '-'), (2015, 'd'), (2019, 'd'), (2020, 't'), (2030, 't')]),
        ("CUSA", &[(2004, '-'), (2005, 'd'), (2021, 'd'), (2022, 't'), (2030, 't')]),
        ("MAC", &[(1996, '-'), (1997, 'd'), (2023, 'd'), (2024, 't'), (2030, 't')]),
        ("Mountain West", &[(2012, '-'), (2013, 'd'), (2022, 'd'), (2023, 't'), (2030, 't')]),
        ("Sun Belt", &[(2017, '-'), (2018, 'd'), (2025, 'd'), (2026, 'd'), (2030, 'd')]),
        ("WAC", &[(1995, '-'), (1996, 'd'), (1998, 'd'), (1999, '-')]),
        ("SWAC", &[(1998, '-'), (1999, 'd'), (2026, 'd'), (2030, 'd')]),
        ("Big East", &[(2001, '-'), (2012, '-')]),
    ];
    let mut seasons: BTreeMap<i32, Vec<(&str, char)>> = BTreeMap::new();
    for (league, years) in real {
        for &(y, how) in years.iter() {
            seasons.entry(y).or_default().push((league, how));
        }
    }
    let mut w = world(1984);
    for (year, list) in seasons {
        move_on(&mut w, year.min(2026));
        for (league, how) in list {
            assert_eq!(has_title_game(league, year), how != '-', "{league} {year}");
            let Some(m) = Division::ALL.into_iter().find_map(|d| leagues(&w, d).remove(league)) else {
                assert_eq!(how, '-', "no {league} in {year}");
                continue;
            };
            let r = race(&w, league, &m, year);
            assert_eq!(r.game, how != '-', "{league} {year}");
            assert_eq!(r.divisions(), how == 'd', "{league} {year}");
            let places: usize = r.groups.iter().map(|g| g.places).sum();
            assert_eq!(places, if r.game { 2 } else { 1 });
            assert_eq!(r.groups.iter().map(|g| g.members.len()).sum::<usize>(), m.len(), "{league} {year}");
        }
    }
    let town = |league, year| title_site(league, year).map(|s| s.town);
    assert_eq!(town("SEC", 1993), Some("Birmingham"));
    assert_eq!(town("SEC", 2010), Some("Atlanta"));
    assert_eq!(town("Sun Belt", 2026), None, "at the better seed's");
}

/// A season with the given league results, (winner, loser), and nothing else.
fn season(w: &World, results: &[(usize, usize)]) -> CollegeSeason {
    let mut cs = college::new_season(w);
    cs.games.clear();
    cs.started = true;
    for &(a, b) in results {
        let mut g = Game::new(w.dates.fbs_regular_end.add(-20), a, b, w.programs[a].division, GameKind::Regular);
        g.conference = true;
        g.played = Some(Played { score: [27, 20], home_won: true, ..Default::default() });
        cs.games.push(g);
        for (t, won) in [(a, 1), (b, 0)] {
            let r = &mut cs.results[t];
            (r.wins, r.losses) = (r.wins + won, r.losses + 1 - won);
            (r.conf_wins, r.conf_losses) = (r.conf_wins + won, r.conf_losses + 1 - won);
        }
    }
    cs
}

/// Every pair of a league, the earlier in the list winning.
fn by_order(order: &[usize]) -> Vec<(usize, usize)> {
    order.iter().enumerate().flat_map(|(k, &a)| order[k + 1..].iter().map(move |&b| (a, b))).collect()
}

/// The title game a season's end sets, or the champions it names.
fn finish(w: &mut World, results: &[(usize, usize)], league: &str) -> (Option<[usize; 2]>, Vec<usize>) {
    w.college = Some(season(w, results));
    w.today = w.dates.fbs_regular_end.add(1);
    college::regular_season_end(w, Division::FBS);
    let cs = w.college.as_ref().unwrap();
    let on = |t: usize| w.programs[t].conference == league;
    let game = cs.games.iter().find(|g| g.kind == GameKind::ConferenceTitle && on(g.home));
    (
        game.map(|g| [g.home, g.away]),
        (0..w.programs.len()).filter(|&t| on(t) && cs.results[t].conference_title).collect(),
    )
}

/// Georgia, Florida and Tennessee finish ahead of the whole SEC West: in
/// 2023 the West's winner still plays for the title, in 2024 the league's
/// second team does, and in 2027 the best record is champion with no game.
#[test]
fn division_winners_play_until_the_league_drops_them() {
    for (year, second) in [(2023, Some("Alabama")), (2024, Some("Florida")), (2027, None)] {
        let mut w = world(year.min(2026));
        if year > 2026 {
            (w.year, w.dates, w.rules) = (year, YearDates::new(year), w.changes.rules(year));
        }
        let top = ["Georgia", "Florida", "Tennessee", "Alabama"].map(|n| id(&w, n));
        let rest = members(&w, "SEC").into_iter().filter(|t| !top.contains(t));
        let order: Vec<usize> = top.into_iter().chain(rest).collect();
        let (game, champs) = finish(&mut w, &by_order(&order), "SEC");
        match second {
            Some(b) => {
                assert_eq!(game, Some([top[0], id(&w, b)]), "{year}");
                assert!(champs.is_empty(), "{year}: decided in the title game");
            }
            None => {
                assert_eq!(game, None);
                assert_eq!(champs, [top[0]]);
            }
        }
        // The screens read the same rule.
        let tables = w.college_standings(&order, false);
        let names: Vec<&str> = tables.iter().map(|s| s.name.as_str()).collect();
        if year == 2023 {
            assert_eq!(names, ["SEC East", "SEC West"]);
            assert_eq!(tables[1].teams[0], id(&w, "Alabama"));
            assert!(tables.iter().all(|s| s.finalists == 1));
        } else {
            assert_eq!(names, ["SEC"]);
            assert_eq!(tables[0].teams, order);
            assert_eq!(tables[0].finalists, if year == 2024 { 2 } else { 0 });
        }
    }
}

/// Without a title game the teams sharing the best winning share share the
/// title, 9-0 and 8-0 included (the ACC's counts differ).
#[test]
fn unequal_counts_share_a_title_on_winning_share() {
    let mut w = world(2026);
    (w.year, w.dates, w.rules) = (2027, YearDates::new(2027), w.changes.rules(2027));
    let m = members(&w, "ACC");
    let (a, b) = (m[0], m[1]);
    let mut results: Vec<(usize, usize)> = m[2..11].iter().map(|&t| (a, t)).collect();
    results.extend(m[2..10].iter().map(|&t| (b, t)));
    let (_, champs) = finish(&mut w, &results, "ACC");
    assert_eq!(champs, [a, b]);
}

/// Ties break by each league's own published steps.
#[test]
fn ties_break_by_the_leagues_own_steps() {
    let first = |year: i32, league: &str, names: &[&str], results: &[(&str, &str)], top: &str| {
        let w = world(year);
        let m = members(&w, league);
        let results: Vec<_> = results.iter().map(|&(a, b)| (id(&w, a), id(&w, b))).collect();
        let cs = season(&w, &results);
        let r = race(&w, league, &m, year);
        let among: Vec<usize> = names.iter().map(|n| id(&w, n)).collect();
        // Ranked in the order given.
        let rank: HashMap<usize, usize> = among.iter().copied().zip(1..).collect();
        let t = Table::new(&cs, league, &m, &r, &rank);
        assert!(among.iter().all(|&x| t.pct(x) == t.pct(among[0])), "{league} {year}: level");
        let got = &w.programs[t.eligible(&among)[0]].real_name;
        assert_eq!(got, top, "{league} {year}");
    };
    // Two teams level: the one that won their game.
    let one = [("Texas", "Georgia"), ("Kentucky", "Texas"), ("Georgia", "Kentucky")];
    first(2024, "SEC", &["Georgia", "Texas"], &one, "Texas");
    // They didn't meet. In 2025 the ACC looked at common opponents; the
    // rule it wrote for 2026 goes to the ranking.
    let two = [("Miami (FL)", "Duke"), ("Virginia", "Clemson"), ("Duke", "Clemson"), ("Virginia", "Duke")];
    let level = [("Clemson", "Miami (FL)"), ("Pittsburgh", "Virginia"), ("SMU", "Virginia"), ("SMU", "Miami (FL)")];
    let both: Vec<_> = two.into_iter().chain(level).chain([("Miami (FL)", "Louisville")]).collect();
    first(2025, "ACC", &["Miami (FL)", "Virginia"], &both, "Virginia");
    first(2026, "ACC", &["Miami (FL)", "Virginia"], &both, "Miami (FL)");
    // Three level who beat each other in a circle: a division's record
    // parts them while the league has divisions.
    let circle = [("LSU", "Auburn"), ("Auburn", "Alabama"), ("Alabama", "LSU")];
    let more = [("LSU", "Arkansas"), ("Auburn", "Georgia"), ("Alabama", "Florida")];
    let all: Vec<_> = circle.into_iter().chain(more).collect();
    first(2010, "SEC", &["Alabama", "Auburn", "LSU"], &all, "LSU");
}

/// The odds play the league's own title game: a division leader well back
/// of the other division's top teams still wins the league now and then,
/// and the second team of the strong division can't.
#[test]
fn the_odds_send_the_teams_the_league_sends() {
    for (year, sent, left_out) in [(2023, "Alabama", "Florida"), (2024, "Florida", "Alabama")] {
        let mut w = world(year);
        let top = ["Georgia", "Florida", "Tennessee", "Alabama"].map(|n| id(&w, n));
        let rest = members(&w, "SEC").into_iter().filter(|t| !top.contains(t));
        let order: Vec<usize> = top.into_iter().chain(rest).collect();
        w.college = Some(season(&w, &by_order(&order)));
        let odds = |w: &World| {
            let (season, games) = power::this_season(w, crate::world::tally::Level::College, None);
            let fit = power::solve(&games, &HashMap::new(), power::PRIOR_GAMES);
            let field = power::field_of(w, crate::world::tally::Level::College);
            power::odds(&games, &fit, 14.0, &field, season, &w.rules, 7)
        };
        let o = odds(&w);
        let league = |name: &str| o[&(id(&w, name) as u32)].league;
        assert!(league(sent) > 0.02 && league("Georgia") > 0.4, "{year}: {} {}", league(sent), league("Georgia"));
        assert_eq!(league(left_out), 0.0, "{year}: {left_out}");
        let all: f64 = order.iter().map(|&t| o[&(t as u32)].league).sum();
        assert!((all - 1.0).abs() < 1e-9, "one champion: {all}");
        // Once the game is played, its winner is the champion.
        let (game, _) = finish(&mut w, &by_order(&order), "SEC");
        let [home, away] = game.unwrap();
        assert_eq!(away, id(&w, sent));
        let g = w.college.as_mut().unwrap().games.iter_mut().find(|g| g.involves(away) && !g.conference).unwrap();
        g.played = Some(Played { score: [10, 13], home_won: false, ..Default::default() });
        let o = odds(&w);
        assert_eq!((o[&(home as u32)].league, o[&(away as u32)].league), (0.0, 1.0));
    }
}
