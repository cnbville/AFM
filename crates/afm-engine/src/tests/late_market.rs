//! The open market from the draft to the first game (`pro::late`,
//! `market::opens_on`): it runs through camp, nobody is left holding an
//! offer when it closes, a good man isn't had for the minimum, a full club
//! makes a place for a clear upgrade, and the draft class's money is kept
//! apart until the picks are in.

use crate::calendar::Weekday;
use crate::positions::Position;
use crate::same::Same;
use crate::world::pro::{self, Status, late, market, money};
use crate::world::{World, WorldOptions};

fn world() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// The best man at a position under contract, let go by his club, with the
/// club that lost him.
fn on_the_street(w: &mut World, pos: Position) -> (usize, usize) {
    let d = w.today;
    let i = (0..w.people.len())
        .filter(|&i| {
            w.people[i].player.position == pos
                && w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster && c.team.is_some())
        })
        .max_by(|&a, &b| market::consensus(w, a).same_cmp(&market::consensus(w, b)))
        .unwrap();
    let from = w.people[i].pro.as_ref().unwrap().team.unwrap();
    pro::release_with(w, i, d, "a test", false, false, pro::DeadWhy::Released);
    (i, from)
}

#[test]
fn the_market_runs_through_camp_to_the_eve_of_the_first_game() {
    let w = world();
    let y = &w.dates;
    let mut days = 0;
    let mut d = y.veterans_report;
    while d < y.cutdown.date {
        assert_eq!(market::opens_on(y, d), matches!(d.weekday(), Weekday::Tue | Weekday::Fri), "{d:?}");
        days += u32::from(market::opens_on(y, d));
        d = d.add(1);
    }
    assert!(days >= 8, "{days} market days in camp");
    assert!(market::opens_on(y, y.cutdown.date.add(1)) && market::opens_on(y, y.nfl_kickoff.add(-1)));
    assert!(!market::opens_on(y, y.nfl_kickoff) && !market::opens_on(y, y.nfl_kickoff.add(5)));
}

#[test]
fn nobody_is_left_holding_an_offer_when_the_market_closes() {
    let mut w = world();
    w.today = w.dates.nfl_kickoff.add(-1);
    let d = w.today;
    let (i, _) = on_the_street(&mut w, Position::WR);
    let t = (0..w.clubs.len()).find(|&t| crate::world::franchise::active_in(&w, t, w.year)).unwrap();
    let offer =
        market::Offer { team: t, apy: 5.0e6, years: 1, gtd: 0.3, start: false, help: 0.0, front: false, low: false };
    // A week to weigh it that ran out while the market was shut.
    w.market.pending.push(market::Pending { person: i, offer, score: 0.9, until: d.add(-5), verbal: false });
    late::settle_due(&mut w, d);
    assert!(w.market.pending.is_empty());
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(t));
    // And no offer taken on the last day runs past it.
    market::market_day(&mut w, d);
    assert!(w.market.pending.iter().all(|p| p.until <= d));
}

#[test]
fn a_good_man_still_has_a_price_in_september() {
    let mut w = world();
    w.today = w.dates.nfl_kickoff.add(5);
    let d = w.today;
    let (i, from) = on_the_street(&mut w, Position::CB);
    let credited = w.people[i].pro.as_ref().unwrap().credited;
    let least = money::minimum(w.year, credited);
    let (price, _) = pro::ask(&w, i, w.year, d);
    assert!(price > 1.5 * least, "the league's best corner asks {price} in September");
    // A club with the room pays him what he asks, one without it signs the
    // next man for the minimum.
    let t = (0..w.clubs.len()).find(|&t| t != from && crate::world::franchise::active_in(&w, t, w.year)).unwrap();
    for j in w.clubs[t].roster.clone() {
        if w.people[j].player.position == Position::CB {
            pro::release_with(&mut w, j, d, "a test", false, false, pro::DeadWhy::Released);
        }
    }
    let used = pro::cap_room(&w, t, w.year);
    w.clubs[t].carryover += money::price_cap(w.year) * 0.5 - used;
    let (who, paid) = late::off_the_street(&w, t, Position::CB, d).unwrap();
    assert_eq!((who, paid), (i, price));
    w.clubs[t].carryover -= money::price_cap(w.year) * 0.5;
    let (who, paid) = late::off_the_street(&w, t, Position::CB, d).unwrap();
    assert!(who != i, "he played for the minimum");
    assert!(paid <= money::minimum(w.year, 20));
}

#[test]
fn a_full_club_makes_a_place_for_a_clear_upgrade() {
    let mut w = world();
    w.today = w.dates.veterans_report.add(5);
    let d = w.today;
    let (i, from) = on_the_street(&mut w, Position::EDGE);
    let t = (0..w.clubs.len()).find(|&t| t != from && crate::world::franchise::active_in(&w, t, w.year)).unwrap();
    let full = pro::count(&w, t, Status::Roster);
    w.rules.nfl_offseason = full as u32;
    let keep = pro::cut_scores(&w, t);
    let last = late::gives_way(&w, t, i, &keep).expect("nobody makes way for the best edge in the league");
    assert_eq!(w.people[last].player.position, Position::EDGE);
    assert!(late::place_for(&w, t, i, 0, full, &keep));
    let offer =
        market::Offer { team: t, apy: 3.0e6, years: 1, gtd: 0.2, start: false, help: 0.0, front: false, low: false };
    late::close(&mut w, i, &offer, d, "a test");
    assert_eq!(pro::count(&w, t, Status::Roster), full, "the club is over its limit");
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(t));
    assert_ne!(w.people[last].pro.as_ref().unwrap().team, Some(t));
    // A deal signed in camp stands on the new season's row, as next spring's
    // extension will, so its note says it was in camp.
    assert!(w.people[i].notes.last().unwrap().contains("(in camp, a test)"), "{:?}", w.people[i].notes.last());
    // Nobody makes way for a man no better than the last one there.
    let keep = pro::cut_scores(&w, t);
    assert_eq!(late::gives_way(&w, t, last, &keep), None);
}

#[test]
fn the_draft_class_s_money_is_kept_apart_until_the_picks_are_in() {
    let mut w = world();
    w.today = w.dates.league_year.date;
    let year = w.year;
    let cap = money::price_cap(year);
    let teams = crate::world::franchise::active_teams_in(&w, year);
    let of = |w: &World, t: usize| late::class_money(w, t, year) / cap;
    let mean = teams.iter().map(|&t| of(&w, t)).sum::<f64>() / teams.len() as f64;
    assert!((0.015..0.045).contains(&mean), "a class costs {mean:.3} of the cap");
    // A traded first-round pick takes its money with it.
    let (a, b) = (teams[0], teams[1]);
    let (was_a, was_b) = (of(&w, a), of(&w, b));
    w.market.picks.owner.insert((year, 1, a), b);
    assert!(of(&w, a) < was_a - 0.005 && of(&w, b) > was_b + 0.005);
    w.today = w.dates.draft[2].date.add(1);
    assert_eq!(of(&w, b), 0.0);
}

#[test]
fn the_spending_floor_runs_over_the_real_periods() {
    assert_eq!(market::floor_period(2012), None);
    for (year, period) in [
        (2013, (2013, 2016, 0.89)),
        (2020, (2017, 2020, 0.89)),
        (2021, (2021, 2023, 0.90)),
        (2026, (2024, 2026, 0.90)),
        (2030, (2027, 2030, 0.90)),
        (2031, (2031, 2033, 0.90)),
    ] {
        assert_eq!(market::floor_period(year), Some(period));
    }
}

#[test]
fn a_club_with_far_more_room_than_it_needs_pays_over_its_price() {
    let mut w = world();
    w.today = w.dates.league_year.date;
    let year = w.year;
    let cap = money::price_cap(year);
    let t = crate::world::franchise::active_teams_in(&w, year)[0];
    let mut with_room = |share: f64| {
        let now = pro::space(&w, t, year) - late::class_money(&w, t, year);
        w.clubs[t].carryover += share * cap - now;
        (late::flush(&w, t, year), late::flush(&w, t, year + 1))
    };
    assert_eq!(with_room(0.05), (1.0, 1.0));
    let (some, _) = with_room(0.20);
    let (most, next) = with_room(0.45);
    assert!(some > 1.0 && some < most, "{some} against {most}");
    assert!((most - 1.0 - late::OVERPAY).abs() < 1e-9 && next == 1.0);
}

#[test]
fn a_rebuilding_club_with_money_to_spare_rents_a_veteran_for_a_year() {
    let mut w = world();
    let (i, _) = on_the_street(&mut w, Position::EDGE);
    w.people[i].player.age = 33;
    let year = w.year;
    let t = crate::world::franchise::active_teams_in(&w, year)[0];
    let ideal = market::ideal(&w, i, w.today);
    let mut bids = |share: f64| {
        let now = pro::space(&w, t, year) - late::class_money(&w, t, year);
        w.clubs[t].carryover += share * money::price_cap(year) - now;
        w.clubs[t].office.mode = pro::office::Mode::Rebuild;
        let rebuild = market::bid(&w, t, i, &ideal, year);
        w.clubs[t].office.mode = pro::office::Mode::Middle;
        (rebuild, market::bid(&w, t, i, &ideal, year))
    };
    // With money to spare the two pay the same, on what he is today.
    let (rich, rich_middle) = bids(0.45);
    assert_eq!(rich, rich_middle);
    // Counting its money, the rebuilding club would rather have a younger man.
    let (tight, tight_middle) = bids(0.05);
    assert!(rich.2 == 1 && rich.0 >= tight.0 && rich.1 > tight.1, "{rich:?} against {tight:?}");
    assert!(tight.1 <= tight_middle.1);
}

/// The league's best corner on the street in June, when the one club with money
/// is the one that thinks least of him: his own price, then what he asks after
/// the first day.
fn asks_after_a_day(open: bool) -> (f64, f64) {
    let (mut w, yours) = super::front_office::nfl_world();
    if open {
        w.start_open_development();
    }
    // The picks are in, so a club has places for a veteran.
    w.today = w.dates.june_1;
    let (d, year) = (w.today, w.year);
    let (i, _) = on_the_street(&mut w, Position::CB);
    let cap = money::price_cap(year);
    // The club that thinks least of him, and it is rebuilding: a man of 28 is
    // worth less to it.
    w.people[i].player.age = 28;
    let rich = (0..w.clubs.len())
        .filter(|&t| t != yours && crate::world::franchise::active_in(&w, t, year))
        .min_by(|&a, &b| market::worth(&w, a, i).1.same_cmp(&market::worth(&w, b, i).1))
        .unwrap();
    for t in 0..w.clubs.len() {
        let room = pro::cap_room(&w, t, year);
        // So far over the cap that no restructure makes room for him.
        w.clubs[t].carryover += if t == rich { cap * 0.13 } else { cap * -0.5 } - room;
        w.clubs[t].office.gm.restructures = 0.0;
    }
    w.clubs[rich].office.mode = pro::office::Mode::Rebuild;
    let own = market::ideal(&w, i, d).apy;
    market::market_day(&mut w, d);
    let c = w.people[i].pro.as_ref().unwrap();
    (own, c.ideal.expect("he is on the market").apy)
}

#[test]
fn a_free_agent_asks_what_the_clubs_would_pay() {
    let (own, asks) = asks_after_a_day(false);
    assert!(asks < own * 0.95, "nobody pays his {own:.0}, and he asks {asks:.0}");
    // An open career's man starts from his own price and waits.
    let (own, asks) = asks_after_a_day(true);
    assert!(asks > own * 0.95, "{asks:.0} of {own:.0}");
}

#[test]
fn a_club_counts_an_older_mans_years_once() {
    let (mut w, t) = super::front_office::nfl_world();
    let (i, _) = on_the_street(&mut w, Position::CB);
    w.people[i].player.age = 26;
    let (young, _) = market::worth(&w, t, i);
    assert!((market::worth_in_trade(&w, t, i) - market::worth(&w, t, i).1).abs() < 1.0);
    w.people[i].player.age = 33;
    let (old, pays) = market::worth(&w, t, i);
    assert!((old - young).abs() < 1e-9, "the same player: {old:.1}, {young:.1}");
    assert!(pays > market::worth_in_trade(&w, t, i), "a trade still takes his years off twice");
    // An open career reads him as it did.
    w.start_open_development();
    let old = market::worth(&w, t, i).0;
    w.people[i].player.age = 26;
    let young = market::worth(&w, t, i).0;
    assert!(old < young - 2.0, "{old:.1} of {young:.1}");
}
