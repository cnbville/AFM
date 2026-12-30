//! NFL clubs under the cap from the first day of the league year: what a
//! club has agreed to is spent before it is signed, trades are read on the
//! rule of 51 by both clubs, a tagged man's long-term deal needs this year's
//! room, the league's check brings a club under the same day, and this
//! year's carryover is no part of next year's room.

use crate::same::Same;
use crate::world::pro::{self, Status, late, market, money, trades};
use crate::world::{World, WorldOptions};

fn world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    w.today = w.dates.league_year.date.add(5);
    w
}

/// Two clubs of this league.
fn two(w: &World) -> (usize, usize) {
    let teams = crate::world::franchise::active_teams_in(w, w.year);
    (teams[0], teams[1])
}

/// Sets club `t`'s room under the league's cap to a share of it.
fn room(w: &mut World, t: usize, share: f64) {
    let now = pro::cap_room(w, t, w.year);
    w.clubs[t].carryover += share * money::price_cap(w.year) - now;
}

/// Club `t`'s man under contract with the `k`th biggest hit this year.
fn hit_at(w: &World, t: usize, k: usize) -> (usize, f64) {
    let hit = |i: usize| w.people[i].pro.as_ref().unwrap().contract.as_ref().map_or(0.0, |c| c.cap_hit(w.year));
    let mut men: Vec<(usize, f64)> = w.clubs[t].roster.iter().map(|&i| (i, hit(i))).collect();
    men.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    men[k]
}

#[test]
fn this_year_s_carryover_is_no_part_of_next_year_s_room() {
    let mut w = world();
    let (t, _) = two(&w);
    let (year, more) = (w.year, 60.0e6);
    let (now, next) = (pro::cap_room(&w, t, year), pro::cap_room(&w, t, year + 1));
    w.clubs[t].carryover += more;
    assert!((pro::cap_room(&w, t, year) - now - more).abs() < 1.0);
    assert!((pro::cap_room(&w, t, year + 1) - next).abs() < 1.0);
    // Last season's room, left on the club until its books close again.
    w.clubs[t].unused = Some((year - 1, more));
    assert!((pro::cap_room(&w, t, year + 1) - next).abs() < 1.0);
    // This season's books have closed: what is left goes into next year.
    w.clubs[t].unused = Some((year, more));
    assert!((pro::cap_room(&w, t, year + 1) - next - more).abs() < 1.0);
}

#[test]
fn what_a_club_has_agreed_to_is_spent_before_it_is_signed() {
    let mut w = world();
    let (t, other) = two(&w);
    let d = w.today;
    let (i, _) = hit_at(&w, other, 0);
    pro::release_with(&mut w, i, d, "a test", false, false, pro::DeadWhy::Released);
    // Room for him past the season's reserve and its draft class, so nothing
    // needs restructuring the day he signs.
    room(&mut w, t, 0.2);
    let (league, own) = (pro::cap_room(&w, t, w.year), pro::space(&w, t, w.year));
    let offer =
        market::Offer { team: t, apy: 20.0e6, years: 1, gtd: 0.5, start: false, help: 0.0, front: false, low: false };
    w.market.pending.push(market::Pending { person: i, offer, score: 0.9, until: d, verbal: false });
    assert_eq!(pro::cap_room(&w, t, w.year), league, "the league counts it when it is signed");
    let after = pro::space(&w, t, w.year);
    assert!(own - after > 15.0e6, "{own} to {after}");
    late::settle_due(&mut w, d);
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(t));
    assert!((pro::space(&w, t, w.year) - after).abs() < 1.0, "the deal signed isn't the deal agreed");
    // Nor can a trade spend it.
    let (j, hit) = hit_at(&w, other, 0);
    room(&mut w, other, 0.2);
    let need = hit + 1.0e6 - pro::cap_room(&w, t, w.year);
    w.clubs[t].carryover += need;
    assert!(trades::cap_fits(&w, d, t, other, j));
    let (k, _) = hit_at(&w, other, 1);
    pro::release_with(&mut w, k, d, "a test", false, false, pro::DeadWhy::Released);
    w.market.pending.push(market::Pending { person: k, offer, score: 0.9, until: d, verbal: false });
    assert!(!trades::cap_fits(&w, d, t, other, j));
}

#[test]
fn the_clubs_trades_are_read_on_the_rule_of_51() {
    let mut w = world();
    let (buyer, seller) = two(&w);
    let d = w.today;
    assert!(w.clubs[buyer].roster.len() > 51 && w.clubs[seller].roster.len() > 51);
    let i = w.clubs[seller]
        .roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster))
        .max_by(|&a, &b| {
            let cost =
                |i: usize| trades::trade_cost(&w, w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap(), d);
            cost(a).buyer.same_cmp(&cost(b).buyer)
        })
        .unwrap();
    let cost = trades::trade_cost(&w, w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap(), d);
    // The buyer: he pushes its 51st man off the count.
    room(&mut w, seller, 0.2);
    let (_, last) = hit_at(&w, buyer, 50);
    let cap = money::price_cap(w.year);
    room(&mut w, buyer, (cost.buyer - 0.5 * last) / cap);
    assert!(trades::cap_fits(&w, d, buyer, seller, i));
    room(&mut w, buyer, (cost.buyer - 1.5 * last) / cap);
    assert!(!trades::cap_fits(&w, d, buyer, seller, i));
    // The seller: the 52nd man comes onto its count and the bonus stays.
    room(&mut w, buyer, 0.3);
    let (_, next) = hit_at(&w, seller, 51);
    let hit = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap().cap_hit(w.year);
    let before = pro::cap_room(&w, seller, w.year);
    let after = trades::room_after(&w, d, seller, &[i], &[]);
    assert!((after - (before + hit - next - cost.seller_now)).abs() < 1.0, "{before} to {after}");
}

#[test]
fn the_league_holds_a_club_to_the_cap_from_the_first_day_of_the_league_year() {
    let mut w = world();
    let (t, fine) = two(&w);
    room(&mut w, t, -0.03);
    room(&mut w, fine, 0.02);
    let as_it_was = pro::cap_room(&w, fine, w.year);
    // Before the league year a club may still stand over it.
    let d = w.dates.league_year.date;
    w.today = d.add(-1);
    assert!(!market::under_the_cap(&mut w, d.add(-1)));
    w.today = d.add(5);
    assert!(pro::cap_room(&w, t, w.year) < 0.0);
    assert!(market::under_the_cap(&mut w, d.add(5)));
    assert!(pro::cap_room(&w, t, w.year) >= -1.0, "still over by {}", -pro::cap_room(&w, t, w.year));
    assert_eq!(pro::cap_room(&w, fine, w.year), as_it_was);
    assert!(!market::under_the_cap(&mut w, d.add(5)), "a club under the cap moved again");
}

#[test]
fn a_tagged_man_s_long_term_deal_needs_this_year_s_room() {
    let mut w = world();
    let (t, _) = two(&w);
    let year = w.year;
    let (i, _) = hit_at(&w, t, 0);
    assert_eq!(market::extension_start(&w, i), year + 1);
    let mut terms = money::Terms::flat(1, 5.0e6);
    terms.base_guarantee = 1.0;
    w.people[i].pro.as_mut().unwrap().contract = Some(money::build(t, money::Kind::Franchise, year, &terms));
    assert_eq!(market::extension_start(&w, i), year);
    // No room this year, all of next year's: no deal that breaks the cap.
    room(&mut w, t, 0.001);
    let d = w.today;
    market::extend_talk(&mut w, d, true, t, i);
    assert!(pro::cap_room(&w, t, year) >= -1.0, "over by {}", -pro::cap_room(&w, t, year));
}
