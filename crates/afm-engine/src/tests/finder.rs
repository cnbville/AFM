//! The trade finder (TF1-TF20): the shared offer builder, the values it
//! reads (age curves, the race, the doctors, leverage), your shop over
//! days with its counters, bluffs and closing, a pay-down, and moving a
//! contract nobody wants.

use super::legacy::seat;
use crate::positions::Position;
use crate::same::Same;
use crate::world::World;
use crate::world::front_office::{deals, finder};
use crate::world::pro::{self, DeadWhy, bargain, market, price, trades};

/// A new world's NFL, a few days into the league year. Its deals were all
/// written this year, as if just signed: book them a year back, so the
/// rule against trading a free agent signed this year doesn't stop all.
pub(super) fn world() -> World {
    let mut w = seat("nfl");
    w.today = w.dates.league_year.date.add(2);
    let year = w.year;
    for p in w.people.iter_mut() {
        if let Some(k) = p.pro.as_mut().and_then(|c| c.contract.as_mut()) {
            k.signed = k.signed.min(year - 1);
        }
    }
    w
}

pub(super) fn mine(w: &World) -> usize {
    w.seat.and_then(|s| s.nfl_team).unwrap()
}

/// Your healthy players with a deal to trade, by what they're worth to
/// the league's best buyer, highest first.
/// The man of the newest request.
fn newest(w: &World) -> u32 {
    w.front_office.trades.shops.last().unwrap().player
}

fn shoppable(w: &World) -> Vec<usize> {
    let t = mine(w);
    let mut v: Vec<(usize, f64)> = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&i| bargain::movable(w, t, i))
        .map(|i| {
            let best = crate::world::franchise::active_teams_in(w, w.year)
                .into_iter()
                .filter(|&o| o != t)
                .map(|o| trades::player_price(w, o, i))
                .fold(f64::MIN, f64::max);
            (i, best)
        })
        .collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1));
    v.into_iter().map(|x| x.0).collect()
}

#[test]
fn each_position_fades_on_its_own_curve() {
    // TF14: a back is past it before a quarterback (real aging curves).
    assert!(market::decline(Position::RB, 30) < market::decline(Position::QB, 30));
    assert!(market::decline(Position::RB, 30) < market::decline(Position::WR, 30));
    assert_eq!(market::decline(Position::QB, 32), 1.0);
    // TF15: a clean record costs nothing, a failed one up to 30%.
    assert_eq!(bargain::health_cut(0.2), 0.0);
    assert!(bargain::health_cut(1.4) > bargain::health_cut(0.9));
    assert!(bargain::health_cut(9.0) <= 0.3);
}

#[test]
fn the_builder_pays_with_what_the_buyer_owns_and_leverage_lowers_the_price() {
    let mut w = world();
    let t = mine(&w);
    let list = shoppable(&w);
    let i = list[0];
    let year = w.year;
    let buyer = crate::world::franchise::active_teams_in(&w, year)
        .into_iter()
        .filter(|&o| o != t)
        .max_by(|&a, &b| trades::player_price(&w, a, i).same_cmp(&trades::player_price(&w, b, i)))
        .unwrap();
    let value = trades::player_price(&w, buyer, i).max(200.0);
    let lim = bargain::Limits { back: true, cond: true, change: true, ..Default::default() };
    let pk = bargain::build(&w, buyer, t, i, value, lim).expect("a package");
    assert!(pk.picks.len() <= 5);
    for p in &pk.picks {
        assert!(deals::picks_of(&w, buyer).contains(p), "{p:?} isn't theirs");
    }
    for id in &pk.back {
        let j = crate::world::front_office::index_of(&w, *id).unwrap();
        assert!(bargain::movable(&w, buyer, j));
    }
    assert!(pk.cost <= value * 1.25, "{} for {value}", pk.cost);
    // A trade request takes something off what he'd fetch (TF9).
    let before = bargain::reservation(&w, t, i);
    w.people[i].pro.as_mut().unwrap().wants_out = true;
    let after = bargain::reservation(&w, t, i);
    assert!(before <= 0.0 || after < before, "{before} -> {after}");
    assert!(bargain::leverage(&w, t, i).1.contains(&"He asked to be traded"));
    // The race reads as odds.
    for o in 0..w.nfl.len() {
        let r = bargain::race(&w, o);
        assert!((0.0..=1.0).contains(&r), "{r}");
    }
}

#[test]
fn a_conditional_upgrade_cannot_spend_the_same_first_twice() {
    let w = world();
    let me = mine(&w);
    let buyer = crate::world::franchise::active_teams_in(&w, w.year).into_iter().find(|&t| t != me).unwrap();
    let i = shoppable(&w)[0];
    let year = w.year + 1;
    let point = |round| deals::pick_points(&w, buyer, &deals::Pick { year, round, orig: buyer, comp: false });
    // More than its picks of one draft come to: the best of them go, and what
    // is left would cover the likely cost of turning the second into the
    // first, which is already in the package.
    let budget = (1..=5).map(point).sum::<f64>() + 0.85 * (point(1) - point(2));
    let limits = bargain::Limits { draft_only: Some(year), cond: true, ..Default::default() };
    let pk = bargain::build(&w, buyer, me, i, budget, limits).unwrap();
    assert!(pk.picks.len() >= 3 && budget - pk.cost > 0.85 * (point(1) - point(2)), "{pk:?}");
    assert!(pk.picks.iter().any(|p| p.round == 1));
    assert!(pk.picks.iter().any(|p| p.round == 2));
    assert!(pk.cond.is_none());
}

#[test]
fn league_request_collects_one_round_of_replies_at_the_next_local_section() {
    let mut w = world();
    let me = mine(&w);
    let i = shoppable(&w)[0];
    let id = w.people[i].player.id;
    let active = crate::world::franchise::active_teams_in(&w, w.year);
    let stops = w.seat_zone().stops(w.today);
    w.played = stops[1] + 1;
    let from = w.now();
    let due = (w.today, stops[2]);
    // The selection left from a private call must not limit a public request.
    finder::start(&mut w, id, true, finder::Ask::Best, vec![me], 0.5, false).unwrap();
    let s = w.front_office.trades.shops.last().unwrap();
    assert_eq!(s.replies_at, Some(due));
    assert_eq!(s.bids.len(), active.len() - 1);
    for club in active {
        assert_eq!(s.bids.iter().filter(|b| b.club == club).count(), usize::from(club != me));
    }
    let packed = rmp_serde::to_vec_named(s).unwrap();
    w.front_office.trades.shops = vec![crate::save::from_bytes(&packed).unwrap()];
    let start = crate::world::for_you::Start::new(&w);
    w.run_to(due.0, due.1 - 1);
    assert!(w.front_office.trades.shops.last().unwrap().bids.iter().any(|b| b.state == finder::State::Waiting));
    w.run_to(due.0, due.1);
    let s = w.front_office.trades.shops.last().unwrap();
    assert!(s.replies_at.is_none());
    assert!(s.bids.iter().all(|b| matches!(b.state, finder::State::Passed(_) | finder::State::Offer)));
    let count = s.bids.iter().filter(|b| b.state == finder::State::Offer).count();
    assert!(count > 0);
    let why = crate::world::for_you::here(&w, &start, from);
    assert_eq!(why.iter().filter(|s| s.contains("Trade finder")).count(), 1);
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(me));
    assert!(s.closing.is_none());
    let lines = s.log.len();
    w.run_to(due.0, stops[3]);
    assert_eq!(w.front_office.trades.shops.last().unwrap().log.len(), lines);
}

#[test]
fn late_request_cancel_private_calls_and_deadline_day() {
    let mut w = world();
    let me = mine(&w);
    let id = w.people[shoppable(&w)[0]].player.id;
    w.played = w.seat_zone().stops(w.today)[5] + 1;
    let next = w.next_section_stop();
    assert_eq!(next.0, w.today.add(1));
    finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.5, false).unwrap();
    assert_eq!(w.front_office.trades.shops.last().unwrap().replies_at, Some(next));
    assert!(finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.0, false).is_err());
    finder::close(&mut w, id).unwrap();
    let s = w.front_office.trades.shops.last().unwrap();
    assert!(s.replies_at.is_none());
    assert!(s.bids.iter().all(|b| !matches!(b.state, finder::State::Offer | finder::State::Waiting)));
    let club = s.bids[0].club;
    finder::start(&mut w, id, false, finder::Ask::Best, vec![club, me, club], 0.0, false).unwrap();
    let s = w.front_office.trades.shops.last().unwrap();
    assert_eq!(s.bids.len(), 1);
    assert_eq!(s.bids[0].club, club);
    assert!(s.replies_at.is_none());
    finder::close(&mut w, id).unwrap();
    (w.today, w.played) = (w.dates.trade_deadline.date, 0);
    finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.5, false).unwrap();
    let s = w.front_office.trades.shops.last().unwrap();
    assert!(s.replies_at.is_none());
    assert!(s.bids.iter().all(|b| b.state != finder::State::Waiting));
    assert!(s.bids.iter().filter(|b| b.state == finder::State::Offer).all(|b| b.until == w.today));
    finder::close(&mut w, id).unwrap();
    // The day after, a trade can still be agreed: it waits for March.
    w.today = w.today.add(1);
    let i = crate::world::front_office::index_of(&w, id).unwrap();
    let last = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap().last_year();
    let asked = finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.5, false);
    assert_eq!(asked.is_ok(), last > w.year, "{asked:?}");
    assert!(asked.is_err() || w.front_office.trades.shops.last().unwrap().later);
}

#[test]
fn a_shop_runs_over_days_and_a_deal_closes_through_the_physical() {
    let mut w = world();
    let t = mine(&w);
    let year = w.year;
    let list = shoppable(&w);
    let i = list[0];
    let id = w.people[i].player.id;
    // Clean his record, so the physical doesn't decide the test.
    w.people[i].player.history.clear();
    w.people[i].player.injury_proneness = 4.0;
    w.people[i].player.wear = 0.0;
    finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.5, false).unwrap();
    let s = w.front_office.trades.shops.last().cloned().unwrap();
    assert!(!s.bids.is_empty());
    assert!(s.bids.iter().all(|b| b.state != finder::State::Offer), "no offer before the next section");
    // An open shop is news, and he heard it (TF19).
    assert!(s.leaked || s.open);
    let (due, minute) = s.replies_at.unwrap();
    finder::step(&mut w, due, minute);
    let s = w.front_office.trades.shops.last().cloned().unwrap();
    assert!(s.bids.iter().all(|b| b.state != finder::State::Waiting));
    let offers: Vec<&finder::Bid> = s.bids.iter().filter(|b| b.state == finder::State::Offer).collect();
    assert!(!offers.is_empty(), "no club made an offer: {:?}", s.bids.iter().map(|b| &b.state).collect::<Vec<_>>());
    for b in &offers {
        assert!(b.until >= w.today);
        // He opens below his aim, at or under his top (TF7).
        assert!(b.bid <= b.aim + 1e-6 && b.aim <= b.top + 1e-6, "{} {} {}", b.bid, b.aim, b.top);
    }
    // A bluff he catches costs trust for a year: his margin with you rises.
    let club = offers[0].club;
    let rival = crate::world::franchise::active_teams_in(&w, year)
        .into_iter()
        .filter(|&o| o != t && o != club)
        .min_by(|&a, &b| finder::believable(&w, club, a, i).same_cmp(&finder::believable(&w, club, b, i)))
        .unwrap();
    let before = deals::margin(&w, club, t, 200.0);
    let mut caught = false;
    for _ in 0..6 {
        if w.front_office
            .trades
            .shops
            .last()
            .unwrap()
            .bids
            .iter()
            .any(|b| b.club == club && b.state != finder::State::Offer)
        {
            break;
        }
        let _ = finder::rival(&mut w, id, club, rival, true);
        if w.front_office.trades.distrust.iter().any(|x| x.0 == club) {
            caught = true;
            break;
        }
        w.today = w.today.add(1);
    }
    if caught {
        assert!(deals::margin(&w, club, t, 200.0) > before);
    }
    // Accept the best offer still standing: it closes through the physical.
    w.front_office.trades.distrust.clear();
    let s = w.front_office.trades.shops.last().cloned().unwrap();
    let Some(best) = s.bids.iter().filter(|b| b.state == finder::State::Offer).max_by(|a, b| a.bid.same_cmp(&b.bid))
    else {
        return;
    };
    let buyer = best.club;
    let pd = finder::paydown_amount(&w, i, 0.5);
    finder::accept(&mut w, id, buyer).unwrap();
    for _ in 0..3 {
        w.today = w.today.add(1);
        let d = w.today;
        finder::day(&mut w, d);
    }
    let s = w.front_office.trades.shops.last().cloned().unwrap();
    let c = s.closing.clone().unwrap();
    if c.revised.is_some() {
        finder::revised(&mut w, id, true).unwrap();
    }
    let s = w.front_office.trades.shops.last().cloned().unwrap();
    let c = s.closing.unwrap();
    match c.result.as_deref() {
        Some("Done") => {
            assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(buyer));
            assert!(s.closed);
            // The pay-down stays on your cap as dead money (TF12).
            if pd > 0.0 {
                let dead: f64 = w.clubs[t]
                    .dead
                    .iter()
                    .filter(|d| d.player == id && d.year == year && d.why == DeadWhy::PaidDown)
                    .map(|d| d.amount)
                    .sum();
                assert!((dead - pd).abs() < 1.0, "{dead} vs {pd}");
            }
            for p in &c.package.picks {
                assert!(deals::owns(&w, t, p), "{p:?} didn't come to you");
            }
        }
        Some(why) => assert!(!why.is_empty()),
        None => panic!("the closing never finished: {c:?}"),
    }
}

#[test]
fn a_contract_nobody_wants_has_a_price_club_by_club() {
    let mut w = world();
    let t = mine(&w);
    // Your worst deal: the player worth least to you.
    let i = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&i| bargain::movable(&w, t, i))
        .min_by(|&a, &b| trades::player_price(&w, t, a).same_cmp(&trades::player_price(&w, t, b)))
        .unwrap();
    let id = w.people[i].player.id;
    let (_, list) = finder::dumps(&w, id).unwrap();
    assert!(!list.is_empty(), "no club takes him on any terms");
    assert!(list.windows(2).all(|x| x[0].cost <= x[1].cost), "not cheapest first");
    for d in &list {
        assert!(d.dead >= 0.0);
        for p in &d.picks {
            assert!(deals::owns(&w, t, p));
        }
    }
    let club = list[0].club;
    finder::dump(&mut w, id, club).unwrap();
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(club));
    let _ = pro::space(&w, t, w.year);
}

/// Your best man out on the market with every answer in, and the club with
/// the biggest offer.
fn shopped(w: &mut World) -> (usize, usize) {
    let i = shoppable(w)[0];
    put_out(w, i);
    (i, best_offer(w).expect("an offer"))
}

/// Man `i`, in good health, out on the market with every answer in.
fn put_out(w: &mut World, i: usize) {
    w.people[i].player.history.clear();
    w.people[i].player.injury_proneness = 4.0;
    w.people[i].player.wear = 0.0;
    let id = w.people[i].player.id;
    finder::start(w, id, true, finder::Ask::Best, vec![], 0.0, false).unwrap();
    let (due, minute) = w.front_office.trades.shops.last().unwrap().replies_at.unwrap();
    finder::step(w, due, minute);
}

/// The club with the biggest offer for the man of the newest request.
fn best_offer(w: &World) -> Option<usize> {
    let s = w.front_office.trades.shops.last().unwrap();
    let best = s.bids.iter().filter(|b| b.state == finder::State::Offer).max_by(|a, b| a.bid.same_cmp(&b.bid));
    best.map(|b| b.club)
}

fn bid(w: &World, club: usize) -> finder::Bid {
    w.front_office.trades.shops.last().unwrap().bids.iter().find(|b| b.club == club).unwrap().clone()
}

#[test]
fn a_deal_your_cap_cannot_take_is_refused_at_the_yes_and_the_offer_stands() {
    let mut w = world();
    let me = mine(&w);
    let (i, club) = shopped(&mut w);
    // A bonus that lands on this year's books, on a club with no room.
    let year = w.year;
    let k = w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap();
    for y in k.years.iter_mut().filter(|y| y.year >= year) {
        y.proration = 40.0e6;
    }
    let room = pro::cap_room(&w, me, year);
    w.clubs[me].dead.push(pro::DeadCharge { year, amount: room, player: 0, why: DeadWhy::Released });
    let id = newest(&w);
    let why = finder::accept(&mut w, id, club).unwrap_err();
    assert!(why.contains("over the cap"), "{why}");
    assert_eq!(bid(&w, club).state, finder::State::Offer);
    assert!(w.front_office.trades.shops.last().unwrap().closing.is_none());
}

#[test]
fn an_offer_changes_when_its_pick_goes_elsewhere_and_a_closing_that_fails_ends_it() {
    let mut w = world();
    let me = mine(&w);
    // A man two clubs offer picks for, none so big that an owner has to agree.
    let small = |w: &World, i: usize| {
        let s = w.front_office.trades.shops.last().unwrap();
        let picks = |p: &bargain::Package| !p.picks.is_empty() && !bargain::blockbuster(w, i, &p.picks);
        s.bids.iter().filter(|b| b.state == finder::State::Offer && b.package.as_ref().is_some_and(picks)).count() > 1
    };
    let wanted = |w: &mut World, i: usize| {
        put_out(w, i);
        let yes = small(w, i);
        if !yes {
            let id = newest(w);
            finder::close(w, id).unwrap();
        }
        yes
    };
    let men = shoppable(&w);
    let i = men.into_iter().take(12).find(|&i| wanted(&mut w, i)).expect("a man two clubs want");
    let club = best_offer(&w).unwrap();
    let pick = bid(&w, club).package.unwrap().picks[0];
    let third = (0..w.nfl.len()).find(|&t| t != me && t != club).unwrap();
    deals::move_pick(&mut w, &pick, third);
    let d = w.today.add(1);
    w.today = d;
    finder::day(&mut w, d);
    let now = bid(&w, club);
    match now.state {
        finder::State::Offer => assert!(!now.package.unwrap().picks.contains(&pick)),
        finder::State::Ended(why) => assert!(!why.is_empty()),
        x => panic!("{x:?}"),
    }
    // Another club's deal closes tomorrow; its pick goes before it does.
    let s = w.front_office.trades.shops.last().cloned().unwrap();
    let b = s.bids.iter().find(|b| {
        b.state == finder::State::Offer
            && b.package.as_ref().is_some_and(|p| !p.picks.is_empty() && !bargain::blockbuster(&w, i, &p.picks))
    });
    let b = b.expect("another offer");
    let (club, pick) = (b.club, b.package.as_ref().unwrap().picks[0]);
    let id = newest(&w);
    finder::accept(&mut w, id, club).unwrap();
    assert_eq!(bid(&w, club).state, finder::State::Won);
    let third = (0..w.nfl.len()).find(|&t| t != me && t != club).unwrap();
    deals::move_pick(&mut w, &pick, third);
    let d = d.add(1);
    w.today = d;
    finder::day(&mut w, d);
    if w.front_office.trades.shops.last().unwrap().closing.as_ref().unwrap().revised.is_some() {
        finder::revised(&mut w, id, true).unwrap();
    }
    assert!(matches!(bid(&w, club).state, finder::State::Ended(_)), "{:?}", bid(&w, club).state);
    let s = w.front_office.trades.shops.last().unwrap();
    assert!(!s.closed && s.closing.as_ref().unwrap().result.is_some());
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(me));
}

#[test]
fn shopping_a_man_who_asked_out_is_your_yes_to_him() {
    let mut w = world();
    let i = shoppable(&w)[0];
    let id = w.people[i].player.id;
    let d = w.today;
    pro::asks::open(&mut w, i, d, pro::asks::Reason::Role, true);
    let before = w.people[i].pro.as_ref().unwrap().trust;
    finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.0, false).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert!(c.trust >= before);
    assert_eq!(c.open_ask().unwrap().said, pro::asks::Said::Seek);
    // His request is open; another man can have one of his own.
    assert!(finder::can_start(&w, i).unwrap_err().contains(&w.people[i].name));
    assert!(finder::can_start(&w, shoppable(&w)[1]).is_ok());
}

#[test]
fn a_pay_down_in_season_moves_only_the_pay_still_to_come() {
    let mut w = world();
    let me = mine(&w);
    let year = w.year;
    w.today = w.dates.nfl_weeks[6].add(1);
    let share = trades::paid_share(&w, w.today);
    assert!(share > 0.2 && share < 0.8);
    // The mornings the test skips pay him his checks.
    let d = w.today;
    pro::pay::day(&mut w, d);
    let i = shoppable(&w)[0];
    let k = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap();
    let (left, paid) = (trades::left_to_pay(k, year, share), trades::paid_so_far(k, year, share));
    assert!(left > 0.0 && paid > 0.0);
    let kept = bargain::kept_now(&w, i);
    let amount = finder::paydown_amount(&w, i, 0.5);
    let id = w.people[i].player.id;
    let pk = bargain::Package::default();
    let c = finder::cap_effect(&w, i, &pk, 0.5);
    let club = (0..w.nfl.len()).find(|&t| t != me).unwrap();
    finder::pay_down(&mut w, me, i, 0.5);
    let d = w.today;
    deals::move_player(&mut w, i, me, club, d, true);
    let dead: f64 = w.clubs[me].dead.iter().filter(|x| x.player == id && x.year == year).map(|x| x.amount).sum();
    assert!((dead - (kept + paid + amount)).abs() < 1.0, "{dead} vs {}", kept + paid + amount);
    assert!((c.dead - dead).abs() < 1.0, "{} vs {dead}", c.dead);
    let theirs = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap().cap_hit(year);
    assert!((theirs - (left - amount)).abs() < 1.0, "{theirs} vs {}", left - amount);
}

#[test]
fn a_request_from_an_older_save_still_answers() {
    let mut w = world();
    let id = w.people[shoppable(&w)[0]].player.id;
    finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.0, false).unwrap();
    // The older file had no batch time: each club carried its own day.
    let mut v = serde_json::to_value(w.front_office.trades.shops.last().unwrap()).unwrap();
    v.as_object_mut().unwrap().remove("replies_at").expect("the field");
    let mut s: finder::Shop = serde_json::from_value(v).unwrap();
    let d = w.today.add(1);
    s.bids.iter_mut().for_each(|b| b.due = d);
    w.front_office.trades.shops = vec![s];
    w.today = d;
    finder::day(&mut w, d);
    let s = w.front_office.trades.shops.last().unwrap();
    assert!(s.bids.iter().all(|b| b.state != finder::State::Waiting));
    assert!(s.bids.iter().any(|b| b.state == finder::State::Offer));
}

#[test]
fn before_the_season_a_club_buys_on_the_leagues_cap_not_its_reserve() {
    // Minor bug 87's rule in your trades too: every club sat under the 5%
    // its staff keeps for signings, so a camp request found no buyer.
    let mut w = world();
    let me = mine(&w);
    let (i, club) = shopped(&mut w);
    let year = w.year;
    let owed = trades::left_to_pay(w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap(), year, 0.0);
    let room = pro::cap_room(&w, club, year);
    w.clubs[club].dead.push(pro::DeadCharge { year, amount: room - owed - 1.0e6, player: 0, why: DeadWhy::Released });
    assert!(pro::space(&w, club, year) < owed);
    let id = w.people[i].player.id;
    let read = finder::reads(&w, id, finder::Ask::Best, 0.0, false).unwrap().into_iter().find(|r| r.club == club);
    assert!(read.unwrap().fits);
    let p = deals::Proposal {
        other: club,
        give: deals::Side { players: vec![id], picks: vec![] },
        get: deals::Side { players: vec![], picks: vec![deals::picks_of(&w, club)[0]] },
        conditional: None,
    };
    let at = [(id, i)].into_iter().collect();
    deals::check(&w, me, &p, &at).unwrap();
}

#[test]
fn your_scouts_read_is_the_offer_that_comes() {
    let mut w = world();
    let me = mine(&w);
    w.today = w.dates.trade_deadline.date;
    let men = shoppable(&w);
    // A round you ask for is the same price to every GM but for how long he
    // can wait and a lean to his own chart.
    let fifth = finder::ask_points(&w, me, men[0], finder::Ask::Round(5));
    for t in crate::world::franchise::active_teams_in(&w, w.year) {
        let theirs = finder::ask_points(&w, t, men[0], finder::Ask::Round(5));
        assert!(theirs > 0.7 * fifth && theirs < 1.4 * fifth, "{theirs} {fifth}");
    }
    // The read of what he'd fetch is the offer that comes, in your points.
    let i = men[0];
    let id = w.people[i].player.id;
    let reads = finder::reads(&w, id, finder::Ask::Best, 0.0, false).unwrap();
    let clubs = reads.iter().filter(|r| r.pass.is_none()).map(|r| r.club).collect();
    finder::start(&mut w, id, false, finder::Ask::Best, clubs, 0.0, false).unwrap();
    let mut seen = 0;
    for b in &w.front_office.trades.shops.last().unwrap().bids {
        let (Some(pk), Some(r)) = (&b.package, reads.iter().find(|r| r.club == b.club)) else { continue };
        assert!(pk.worth > 0.75 * r.low && pk.worth < 1.25 * r.high, "{} of {}-{}", pk.worth, r.low, r.high);
        seen += 1;
    }
    assert!(seen > 0);
}

#[test]
fn trades_shut_at_the_deadlines_own_hour() {
    let mut w = world();
    let (day, minute) = deals::deadline(&w);
    (w.today, w.played) = (day, minute);
    assert!(deals::window_open(&w), "the last minute before 4 PM Eastern");
    let id = w.people[shoppable(&w)[0]].player.id;
    finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.0, false).unwrap();
    let live = |w: &World| {
        let s = w.front_office.trades.shops.last().unwrap();
        s.bids.iter().filter(|b| b.state == finder::State::Offer).count()
    };
    assert!(live(&w) > 0);
    assert_eq!(crate::world::clock::next_step(&w, day, minute), Some(minute));
    finder::step(&mut w, day, minute);
    w.played = minute + 1;
    assert_eq!(live(&w), 0);
    assert!(w.front_office.trades.shops.last().unwrap().closed);
    assert!(!deals::window_open(&w));
    // From then on a trade waits for the next league year: a man whose deal
    // ends before it can't be in one, and the deadline behind it doesn't
    // close a request.
    let next = pro::handshake::official(&w).unwrap();
    assert!(next > w.dates.league_year.date && next.year() == day.year() + 1, "{next:?}");
    let last = |w: &World, i: usize| w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap().last_year();
    let roster = w.clubs[mine(&w)].roster.clone();
    let ends = roster.iter().copied().find(|&i| pro::handshake::fit(&w, i) && last(&w, i) == w.year).unwrap();
    assert!(finder::can_start(&w, ends).unwrap_err().contains("runs out"));
    let id = w.people[shoppable(&w)[0]].player.id;
    finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.0, false).unwrap();
    finder::day(&mut w, day.add(1));
    assert!(!w.front_office.trades.shops.last().unwrap().closed);
}

#[test]
fn an_ai_seller_calls_around_and_the_best_bid_wins() {
    let mut w = world();
    let me = mine(&w);
    w.today = w.dates.trade_deadline.date;
    let d = w.today;
    let men: Vec<(usize, usize)> = crate::world::franchise::active_teams_in(&w, w.year)
        .into_iter()
        .filter(|&t| t != me)
        .flat_map(|t| w.clubs[t].roster.iter().map(move |&i| (t, i)))
        .filter(|&(t, i)| bargain::movable(&w, t, i))
        .collect();
    let (mut sold, mut heard) = (0, 0);
    for (seller, i) in men {
        if w.people[i].pro.as_ref().and_then(|c| c.team) != Some(seller) {
            continue;
        }
        let Some(caller) = trades::shopped(&w, d, me, seller, i).last().map(|b| b.club) else { continue };
        // The club that would pay least is the one that calls.
        let bids = trades::shopped(&w, d, caller, seller, i);
        if bids.len() < 2 {
            continue;
        }
        heard += 1;
        assert!(bids.iter().all(|b| b.club != seller && b.club != me));
        assert!(bids.windows(2).all(|x| x[0].best.worth >= x[1].best.worth), "not best first");
        assert!(bids.iter().all(|b| b.top >= trades::asking(&w, b.club, seller, i)));
        let ask = trades::asking(&w, caller, seller, i);
        let deals = w.market.picks.trades.len();
        if trades::close_deal(&mut w, d, trades::Window::Deadline, caller, seller, i, ask) {
            // He goes to the club that bids most, whoever called.
            assert_eq!(w.market.picks.trades.len(), deals + 1);
            assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(bids[0].club));
            sold += 1;
        }
        if sold >= 5 {
            break;
        }
    }
    assert!(sold >= 3, "{sold} sold of {heard} with two clubs in on them");
}

#[test]
fn a_draft_is_worth_the_same_on_either_chart() {
    // One currency: 224 picks add up alike.
    let sum = |classic: bool| (1..=224).map(|p| trades::chart(classic, p as f64)).sum::<f64>();
    let (classic, flat) = (sum(true), sum(false));
    assert!((classic / flat - 1.0).abs() < 0.001, "{classic} {flat}");
    // The flat chart still puts less on the top and more on the end.
    assert!(trades::chart(false, 1.0) < 0.5 * trades::chart(true, 1.0));
    assert!(trades::chart(false, 200.0) > 2.0 * trades::chart(true, 200.0));
}

#[test]
fn a_buyer_pays_little_for_what_it_alone_sees() {
    // A club that sees more in a man than the league does believes half of it
    // at the most; one that sees less goes by what it sees. Its need for him
    // is its own and counts in full.
    let w = world();
    let me = mine(&w);
    let clubs: Vec<usize> =
        crate::world::franchise::active_teams_in(&w, w.year).into_iter().filter(|&t| t != me).collect();
    let (mut held, mut above, mut all) = (0, 0, 0);
    for i in shoppable(&w).into_iter().take(25) {
        for &t in &clubs {
            let (own, league, believed) = price::reads_of(&w, t, i);
            all += 1;
            if own <= league {
                assert_eq!(believed, own);
                continue;
            }
            above += 1;
            assert!(believed >= league && believed - league <= 0.5 * (own - league) + 1e-9, "{believed} of {own}");
            held += u32::from(believed < own - 0.5);
        }
        // His own club goes by its own read alone, whatever the league says.
        let word = price::word(&w, i);
        assert_eq!(price::price(&w, me, i, Some(&word)), price::price(&w, me, i, None));
    }
    // The league's word is the middle club's read.
    assert!(above * 10 > 4 * all && above * 10 < 6 * all, "{above} of {all} above the middle");
    assert!(held * 2 > above, "{held} of {above} held down");
}

#[test]
fn the_trade_screens_books_are_the_ones_the_rules_read() {
    // NFL-003: both cap panels come from one reader, `deals::books`, which
    // `deals::check` holds each club to; each man's share is
    // `trades::trade_cost`'s, this year and next.
    let mut w = world();
    let me = mine(&w);
    let (i, club) = shopped(&mut w);
    let id = w.people[i].player.id;
    let p = deals::Proposal {
        other: club,
        give: deals::Side { players: vec![id], picks: vec![] },
        get: deals::Side { players: vec![], picks: vec![deals::picks_of(&w, club)[0]] },
        conditional: None,
    };
    let at: std::collections::HashMap<u32, usize> = [(id, i)].into_iter().collect();
    let tc = trades::trade_cost(&w, w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap(), w.today);
    let [mine_b, theirs] = deals::books(&w, me, &p, &at, None);
    assert_eq!((mine_b.team, theirs.team), (me, club));
    assert!((theirs.taken_on - tc.buyer).abs() < 1.0);
    assert!((mine_b.kept_bonus - tc.seller_bonus).abs() < 1.0);
    assert!((mine_b.kept_paid + mine_b.kept_bonus - tc.seller_now).abs() < 1.0);
    assert!((mine_b.next_kept_bonus - tc.seller_next).abs() < 1.0);
    // Before the first game only the 51 biggest hits count: a man who
    // comes in can push another off the count, never cost more than his own.
    assert!(theirs.change <= tc.buyer + 1.0);
    assert!(theirs.next_change <= tc.buyer_next + 1.0);
    assert!((theirs.room_after - (theirs.limit - theirs.committed_after)).abs() < 1.0);
    // The rules read the same books: a buyer pushed further past the cap than
    // the salaries it can turn into bonuses fails.
    let year = w.year;
    let short = theirs.room_after + 150.0e6;
    w.clubs[club].dead.push(pro::DeadCharge { year, amount: short, player: 0, why: DeadWhy::Released });
    let [_, after] = deals::books(&w, me, &p, &at, None);
    assert!(after.room_after < -1.0);
    let err = deals::check(&w, me, &p, &at).unwrap_err();
    assert!(err.contains("over the cap"), "{err}");
}

#[test]
fn a_man_others_want_costs_what_they_would_pay() {
    // A man a club gives as payment, or one you ask for, is priced at what
    // the other clubs would pay when that beats his own club's read.
    let w = world();
    let me = mine(&w);
    let (mut men, mut dearer, mut refused) = (0, 0, 0);
    for t in crate::world::franchise::active_teams_in(&w, w.year).into_iter().filter(|&t| t != me) {
        for &i in &w.clubs[t].roster {
            if !bargain::movable(&w, t, i) || deals::waives_not(&w, i, t, me) {
                continue;
            }
            men += 1;
            let own = trades::player_price(&w, t, i) + bargain::sunk_bonus(&w, i);
            let price = trades::parting_price(&w, t, me, i);
            assert!(price >= own - 1e-6, "{price} under his own club's {own}");
            let need = deals::margin(&w, t, me, price);
            if price < own + 60.0 || refused >= 3 {
                continue;
            }
            dearer += 1;
            // One pick that meets his club's own price and not the others'.
            let Some(pick) = deals::picks_of(&w, me).into_iter().find(|p| {
                let v = deals::pick_points(&w, t, p);
                v >= own + need && v < price + need
            }) else {
                continue;
            };
            let p = deals::Proposal {
                other: t,
                give: deals::Side { players: vec![], picks: vec![pick] },
                get: deals::Side { players: vec![w.people[i].player.id], picks: vec![] },
                conditional: None,
            };
            let Ok(a) = deals::evaluate(&w, &p) else { continue };
            assert!(!a.accept, "{}", a.text);
            assert!(a.text.contains("Other clubs would give us more"), "{}", a.text);
            refused += 1;
        }
    }
    assert!(refused > 0, "{dearer} of {men} dearer to the others, none asked for");
}

/// The man `shopped` put on offer.
fn asked(w: &World) -> u32 {
    w.front_office.trades.shops.last().unwrap().player
}

/// What `counter` did to one club's offer, starting from the shop as it was.
fn countered(w: &mut World, club: usize, want: &finder::Wanted) -> finder::Bid {
    let id = asked(w);
    finder::counter(w, id, club, Some(want)).unwrap();
    bid(w, club)
}

#[test]
fn a_counter_for_less_keeps_their_offer_open_and_it_can_be_taken_back() {
    let mut w = world();
    let (_, club) = shopped(&mut w);
    // Two picks or more in the offer, so one can come off it.
    let mut offer = bid(&w, club).package.unwrap();
    if offer.picks.len() < 2 {
        let more = deals::picks_of(&w, club).into_iter().find(|p| !offer.picks.contains(p)).unwrap();
        offer.picks.push(more);
        offer.worth += deals::pick_points(&w, mine(&w), &more);
        w.front_office.trades.shops.last_mut().unwrap().bids.iter_mut().find(|b| b.club == club).unwrap().package =
            Some(offer.clone());
    }
    let before = bid(&w, club);
    // Ticked as it is: nothing changes, and it asks for more.
    let same = finder::draft(&w, asked(&w), club, &finder::Wanted::of(&offer)).unwrap();
    assert!(!same.less && same.package == offer);
    // One pick alone is less than they offered: yes, and theirs stays open.
    let mut less = finder::Wanted::of(&offer);
    less.picks = offer.picks[1..].to_vec();
    let d = finder::draft(&w, asked(&w), club, &less).unwrap();
    assert!(d.less && d.extra <= 0.0 && d.package.worth < offer.worth, "{d:?}");
    let low = countered(&mut w, club, &less);
    assert_eq!(low.state, finder::State::Offer);
    assert_eq!(low.package.as_ref().unwrap().picks, less.picks);
    assert_eq!(low.earlier.as_ref(), Some(&offer));
    assert_eq!(low.bid, before.bid);
    // Ask for it again: it's theirs to give, and it comes back as it was.
    let back = countered(&mut w, club, &finder::Wanted::of(&offer));
    assert_eq!(back.state, finder::State::Offer);
    assert_eq!(back.package.as_ref(), Some(&offer));
    assert!(back.earlier.is_none());
    // Nothing ticked is no counter.
    let id = asked(&w);
    assert!(finder::counter(&mut w, id, club, Some(&finder::Wanted::default())).is_err());
}

#[test]
fn an_offer_an_older_counter_replaced_comes_back_on_load() {
    let mut w = world();
    let (_, club) = shopped(&mut w);
    let offer = bid(&w, club).package.unwrap();
    // As an older build left it: their offer cut to one late pick at that
    // price, with their yes in the log.
    let late = deals::picks_of(&w, club).into_iter().max_by_key(|p| (p.round, p.year, p.orig)).unwrap();
    let mine_points = deals::pick_points(&w, mine(&w), &late);
    let s = w.front_office.trades.shops.last_mut().unwrap();
    let b = s.bids.iter_mut().find(|b| b.club == club).unwrap();
    let mut cut = bargain::Package { picks: vec![late], ..Default::default() };
    cut.worth = mine_points;
    assert!(cut.worth < offer.worth);
    b.package = Some(cut.clone());
    b.bid *= 0.1;
    s.log.push(finder::Line {
        date: w.today,
        club: Some(club),
        text: "\"We can do that: a pick.\"".into(),
        you: false,
    });
    finder::after_load(&mut w);
    let got = bid(&w, club);
    assert_eq!(got.package.as_ref(), Some(&cut));
    let first = got.earlier.expect("their opening offer is open again");
    assert!(first.worth >= offer.worth - 1.0, "{} vs {}", first.worth, offer.worth);
    // Twice changes nothing.
    finder::after_load(&mut w);
    assert_eq!(bid(&w, club).earlier, Some(first));
}

#[test]
fn several_men_can_be_shopped_at_once() {
    let mut w = world();
    let men = shoppable(&w);
    let (a, b) = (w.people[men[0]].player.id, w.people[men[1]].player.id);
    finder::start(&mut w, a, true, finder::Ask::Best, vec![], 0.0, false).unwrap();
    let first = finder::shop(&w, a).unwrap().bids.len();
    finder::start(&mut w, b, true, finder::Ask::Best, vec![], 0.0, false).unwrap();
    assert_eq!(finder::open_shops(&w).map(|s| s.player).collect::<Vec<_>>(), vec![a, b]);
    assert_eq!(finder::shop(&w, a).unwrap().bids.len(), first);
    // One round of replies each, and both answer.
    let d = w.today.add(2);
    w.today = d;
    finder::day(&mut w, d);
    for id in [a, b] {
        let s = finder::shop(&w, id).unwrap();
        assert!(s.bids.iter().all(|x| x.state != finder::State::Waiting));
    }
    // Closing one leaves the other, and the closed one is still on record.
    finder::close(&mut w, b).unwrap();
    assert!(finder::shop(&w, b).unwrap().closed);
    assert!(!finder::shop(&w, a).unwrap().closed);
    // A save from when there was one request: it comes back as the first.
    let mut desk = serde_json::to_value(&w.front_office.trades).unwrap();
    let o = desk.as_object_mut().unwrap();
    let one = o.remove("shops").unwrap().as_array().unwrap()[0].clone();
    o.insert("shop".into(), one);
    w.front_office.trades = serde_json::from_value(desk).unwrap();
    assert!(w.front_office.trades.shops.is_empty());
    w.after_load();
    assert_eq!(finder::open_shops(&w).map(|s| s.player).collect::<Vec<_>>(), vec![a]);
}
