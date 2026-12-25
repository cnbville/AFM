//! The opponents real FBS schools have published for 2026 and later are
//! the ones the world plays (`data/real-world/future_games.csv`), at their
//! sites, and the books of a file from before them take them in.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::calendar::YearDates;
use crate::world::college::new_season;
use crate::world::data::{Division, published, published_from};
use crate::world::deals::{self, DealKind, HORIZON};
use crate::world::finance::college::tier;
use crate::world::legacy::college::Booking;
use crate::world::{World, WorldOptions};

/// The next season, as the clock builds it.
fn turn(w: &mut World) {
    w.year += 1;
    w.dates = YearDates::new(w.year);
    crate::world::program::apply_history(w);
    w.college_prev = w.college.take();
    w.college = Some(new_season(w));
    deals::top_up(w);
}

/// A world in the season of 2025, its books a few Februaries old.
fn world(from: i32) -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 42, ..Default::default() });
    while w.year < from {
        w.year += 1;
        w.dates = YearDates::new(w.year);
        crate::world::program::apply_history(&mut w);
    }
    while w.year < 2025 {
        turn(&mut w);
    }
    w
}

fn ids(w: &World) -> HashMap<String, usize> {
    w.programs.iter().map(|p| (p.real_name.clone(), p.id)).collect()
}

/// Every name and stadium in the file is one the world knows; the only
/// stadiums it lacks are abroad.
#[test]
fn the_published_list_reads() {
    let w = world(2025);
    let id = ids(&w);
    let mut abroad: Vec<&str> = Vec::new();
    for g in published_from(2026) {
        assert!(id.contains_key(g.home) && id.contains_key(g.away), "{} {} {}", g.season, g.home, g.away);
        if !g.stadium.is_empty() && deals::site_of(g).is_none() {
            abroad.push(g.stadium);
        }
    }
    abroad.sort_unstable();
    abroad.dedup();
    assert_eq!(abroad, ["Aviva Stadium", "Wembley Stadium"]);
}

/// 2026 is the real season, opponent by opponent; 2027 and 2028 have every
/// league game already announced and nearly every contract; what isn't
/// published is filled, and a Group of 5 school seldom has seven home games.
#[test]
fn published_games_are_played() {
    let mut w = world(2019);
    let id = ids(&w);
    let mut seven: BTreeMap<(u8, bool), [f64; 2]> = BTreeMap::new();
    while w.year < 2032 {
        turn(&mut w);
        let y = w.year;
        let games = &w.college.as_ref().unwrap().games;
        let hosts: HashMap<(usize, usize), &crate::world::schedule::Game> =
            games.iter().map(|g| ((g.home.min(g.away), g.home.max(g.away)), g)).collect();
        for league in [true, false] {
            let (mut all, mut there, mut lost) = (0, 0, Vec::new());
            for g in published(y).iter().filter(|g| g.league == league) {
                let (h, a) = (id[g.home], id[g.away]);
                all += 1;
                match hosts.get(&(h.min(a), h.max(a))) {
                    Some(x) => {
                        there += 1;
                        assert!(deals::site_of(g).is_none() || x.site.is_some(), "{y} {} {}", g.home, g.away);
                        if x.site.is_none() && x.home != h {
                            lost.push(format!("{} hosts {}, not {}", g.away, g.home, g.home));
                        }
                    }
                    None => {
                        let signed = deals::for_season(&w, y).any(|d| (d.home, d.away) == (h, a));
                        lost.push(format!("{} at {} (contract {signed})", g.away, g.home));
                    }
                }
            }
            println!("{y} league {league}: {there} of {all} played; {lost:?}");
            if all > 0 {
                // A season's last few games may find no week, and the
                // qualifying standard costs a few in 2027.
                let least = match (league, y) {
                    (true, _) => 1.0,
                    (_, 2026) => 0.99,
                    _ => 0.95,
                };
                assert!(there as f64 >= least * all as f64, "{y} league {league}: {there} of {all}");
            }
        }
        for p in w.programs.iter().filter(|p| p.division == Division::FBS && p.fields_games(y)) {
            let n = games.iter().filter(|g| g.involves(p.id)).count();
            assert!(n >= 11, "{} plays {n} games in {y}", p.real_name);
            let home = games.iter().filter(|g| g.home == p.id && g.site.is_none()).count();
            let s = seven.entry((tier(&w, p.id, y), y >= 2026)).or_default();
            s[0] += 1.0;
            s[1] += (home >= 7) as u32 as f64;
        }
    }
    let g5 = seven[&(1, true)];
    let share = g5[1] / g5[0];
    for (k, s) in &seven {
        println!("tier {} from 2026 {}: {:.1}% with seven home games", k.0, k.1, 100.0 * s[1] / s[0]);
    }
    // Real 10% (2014-2025). From 2028, with fewer games published and the
    // qualifying standard taking Power 4 dates, still over it.
    assert!(share <= 0.20, "{share:.3} of Group of 5 seasons have seven home games");
}

/// A file from before the lists: the contracts the world signed for the
/// seasons they cover go, yours stay, and it happens once.
#[test]
fn an_older_files_books_take_the_list() {
    let mut w = world(2020);
    let id = ids(&w);
    let (you, opp) = (id["South Carolina"], id["Boise State"]);
    for d in &mut w.deals {
        d.published = false;
    }
    w.deals.retain(|d| !(d.year == 2028 && [d.home, d.away].contains(&you)));
    w.deals.push(deals::neutral(you, opp, 2028, 2025, 0.5));
    w.legacy.college.booked.push(Booking { year: 2028, program: you, opp, kind: 1, home: true, booked: 2025 });
    deals::ensure(&mut w);
    let listed = w.deals.iter().filter(|d| d.published).count();
    assert!(listed > 1000, "{listed} published contracts");
    assert!(w.deals.iter().any(|d| d.year == 2028 && d.home == you && d.away == opp && d.kind == DealKind::Neutral));
    let mut met = HashSet::new();
    for d in w.deals.iter().filter(|d| d.year > w.year && d.year <= w.year + HORIZON) {
        assert!(met.insert((d.year, d.home.min(d.away), d.home.max(d.away))), "a pair meets once a season");
    }
    let was = w.deals.len();
    deals::ensure(&mut w);
    assert_eq!(was, w.deals.len());
    // A career further on keeps its own books.
    w.year = 2030;
    w.deals.iter_mut().for_each(|d| d.published = false);
    deals::ensure(&mut w);
    assert!(w.deals.iter().all(|d| !d.published));
}
