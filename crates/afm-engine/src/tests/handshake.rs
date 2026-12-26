//! Trades agreed between the deadline and the new league year
//! (`pro::handshake`): they wait, what is in them is promised, the money
//! lands in the right year, and either side can still end one.

use super::finder::{mine, world};
use crate::world::World;
use crate::world::front_office::deals::{self, Proposal, Side};
use crate::world::front_office::{Duty, Owner};
use crate::world::pro::{self, bargain, handshake, money, trades};

/// Ten days before the league year of the tiny world opens.
fn february() -> World {
    let mut w = world();
    w.today = w.dates.league_year.date.add(-10);
    w
}

/// A trade another GM says yes to: your pick for one of his men.
fn a_yes(w: &World) -> Proposal {
    let me = mine(w);
    let picks: Vec<_> = deals::picks_of(w, me).into_iter().filter(|p| p.orig == me && p.round <= 3).collect();
    for o in crate::world::franchise::active_teams_in(w, w.year) {
        if o == me {
            continue;
        }
        for &i in w.clubs[o].roster.iter().filter(|&&i| bargain::movable(w, o, i)).take(12) {
            for pk in &picks {
                let give = Side { players: vec![], picks: vec![*pk] };
                let get = Side { players: vec![w.people[i].player.id], picks: vec![] };
                let p = Proposal { other: o, give, get, conditional: None };
                if deals::evaluate(w, &p).is_ok_and(|a| a.accept) {
                    return p;
                }
            }
        }
    }
    panic!("nobody sells a man for a pick");
}

fn club(w: &World, id: u32) -> Option<usize> {
    let i = crate::world::front_office::index_of(w, id).unwrap();
    w.people[i].pro.as_ref().and_then(|c| c.team)
}

/// The league year's first day at 4 PM Eastern.
fn open_the_year(w: &mut World) {
    let (day, minute) = crate::calendar::zone::world_day(w.dates.league_year);
    (w.today, w.played) = (day, minute);
    handshake::complete(w, day);
    w.played = minute + 1;
}

#[test]
fn a_trade_agreed_in_the_winter_waits_for_the_league_year() {
    let mut w = february();
    let me = mine(&w);
    // The morning the league year opens is still before its hour.
    let now = std::mem::replace(&mut w.today, w.dates.league_year.date);
    assert!(!deals::window_open(&w));
    w.today = now;
    assert_eq!(handshake::official(&w), Some(w.dates.league_year.date));
    let p = a_yes(&w);
    let (id, pick, o) = (p.get.players[0], p.give.picks[0], p.other);
    assert!(deals::propose(&mut w, &p).unwrap().accept);
    // Nobody has moved, and neither he nor the pick can be promised twice.
    assert_eq!(club(&w, id), Some(o));
    assert_eq!(w.market.picks.owner_of(pick.year, pick.round, pick.orig), me);
    assert!(handshake::spoken(&w, id));
    assert!(!deals::picks_of(&w, me).contains(&pick));
    assert!(deals::evaluate(&w, &p).is_err());
    let i = crate::world::front_office::index_of(&w, id).unwrap();
    assert!(!bargain::movable(&w, o, i));
    // His pay is spoken for in your room.
    let k = w.people[i].pro.as_ref().unwrap().contract.clone().unwrap();
    assert!(pro::market::agreed(&w, me, w.year) >= 0.0);
    let (gone, hits, _) = handshake::books(&w, me, w.year).unwrap();
    assert!(gone.is_empty());
    assert_eq!(hits, vec![trades::trade_cost(&w, &k, w.today).buyer]);
    // It is in the save.
    let kept = serde_json::to_string(&w.market.handshakes).unwrap();
    w.market.handshakes = serde_json::from_str(&kept).unwrap();
    let agreed = w.market.handshakes[0].date;
    open_the_year(&mut w);
    assert!(w.market.handshakes.is_empty());
    assert_eq!(club(&w, id), Some(me));
    assert_eq!(w.market.picks.owner_of(pick.year, pick.round, pick.orig), o);
    let t = w.market.picks.trades.last().unwrap();
    assert_eq!((t.agreed, t.date), (Some(agreed), w.dates.league_year.date));
    assert!(deals::window_open(&w) && handshake::official(&w).is_none());
}

#[test]
fn after_the_deadline_a_trade_counts_on_next_years_books() {
    let mut w = world();
    let me = mine(&w);
    let (day, minute) = deals::deadline(&w);
    (w.today, w.played) = (day, minute + 1);
    assert_eq!(handshake::first_year(&w), w.year + 1);
    let next = handshake::official(&w).unwrap();
    assert!(next > day.add(100) && next < day.add(150), "{next:?}");
    // A man whose deal ends this season won't be theirs to trade by then.
    let year = w.year;
    let last = |w: &World, i: usize| w.people[i].pro.as_ref().unwrap().contract.as_ref().map(|k| k.last_year());
    let ends = w.clubs[me].roster.iter().copied().find(|&i| handshake::fit(&w, i) && last(&w, i) == Some(year));
    let sell = |i: usize, w: &World| {
        let other = (0..w.clubs.len()).find(|&o| o != me && crate::world::franchise::active_in(w, o, year)).unwrap();
        Proposal {
            other,
            give: Side { players: vec![w.people[i].player.id], picks: vec![] },
            get: Side { players: vec![], picks: vec![deals::picks_of(w, other)[0]] },
            conditional: None,
        }
    };
    let at = |w: &World, p: &Proposal| crate::world::front_office::indices(w, &p.give.players);
    let p = sell(ends.unwrap(), &w);
    let stop = deals::read(&w, &p).unwrap().1.unwrap();
    assert!(stop.contains("runs out before"), "{stop}");
    // One with years left: this year's books stay as they are.
    let stays = w.clubs[me].roster.iter().copied().find(|&i| handshake::fit(&w, i) && last(&w, i) > Some(year));
    let p = sell(stays.unwrap(), &w);
    let b = deals::books(&w, me, &p, &at(&w, &p), None)[0];
    assert_eq!((b.change, b.kept_paid, b.kept_bonus), (0.0, 0.0, 0.0));
    let k = w.people[stays.unwrap()].pro.as_ref().unwrap().contract.clone().unwrap();
    let c = trades::trade_cost(&w, &k, w.today);
    assert_eq!((c.buyer, c.seller_now), (0.0, 0.0));
    assert_eq!(b.next_kept_bonus, c.seller_next);
    let y = k.year(year + 1).unwrap();
    assert_eq!(c.buyer_next, y.pay() + y.ltbe);
}

#[test]
fn either_side_can_end_an_agreed_trade() {
    let mut w = february();
    let me = mine(&w);
    let p = a_yes(&w);
    let (id, pick, o) = (p.get.players[0], p.give.picks[0], p.other);
    let ask = deals::margin(&w, o, me, 100.0);
    // Going back on your word: everything stays, and that GM wants more.
    deals::propose(&mut w, &p).unwrap();
    let h = w.market.handshakes[0].id;
    handshake::back_out(&mut w, h).unwrap();
    assert!(w.market.handshakes.is_empty());
    assert_eq!(club(&w, id), Some(o));
    assert!(deals::picks_of(&w, me).contains(&pick));
    assert!(deals::margin(&w, o, me, 100.0) > ask);
    // A man who is no longer theirs ends it by itself, and it isn't on you.
    w.front_office.trades.distrust.clear();
    deals::propose(&mut w, &p).unwrap();
    let i = crate::world::front_office::index_of(&w, id).unwrap();
    w.people[i].pro.as_mut().unwrap().contract = None;
    let d = w.today;
    handshake::day(&mut w, d);
    assert!(w.market.handshakes.is_empty() && w.front_office.trades.distrust.is_empty());
}

#[test]
fn a_man_you_agreed_to_trade_talks_no_new_deal_with_you() {
    let mut w = february();
    let me = mine(&w);
    let mut p = a_yes(&w);
    let open = |w: &World, i: usize| crate::world::front_office::nfl::talk_open(w, i).err();
    let i = w.clubs[me]
        .roster
        .iter()
        .copied()
        .find(|&i| {
            let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
            k.is_some_and(|k| k.last_year() >= w.year)
        })
        .unwrap();
    let before = open(&w, i);
    p.give.players = vec![w.people[i].player.id];
    let h = handshake::between(&w, me, p);
    w.market.handshakes.push(h);
    assert_eq!(open(&w, i), Some("You've agreed to trade him: a new deal is up to his next club."));
    w.market.handshakes.clear();
    assert_eq!(open(&w, i), before);
}

#[test]
fn a_club_over_the_new_cap_loses_its_agreed_trade() {
    let mut w = february();
    let me = mine(&w);
    let p = a_yes(&w);
    let id = p.get.players[0];
    deals::propose(&mut w, &p).unwrap();
    // You run your own cap, so nobody makes the room for you.
    w.front_office.set_owner(Duty::Cap, Owner::You);
    // A salary that fills your cap: you may agree more, but it won't count.
    let year = w.year;
    let room = pro::cap_room(&w, me, year);
    let you = w.clubs[me].roster.iter().copied().find(|&i| {
        let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
        k.is_some_and(|k| k.year(year).is_some())
    });
    let k = w.people[you.unwrap()].pro.as_mut().unwrap().contract.as_mut().unwrap();
    k.years.iter_mut().find(|y| y.year == year).unwrap().base += room.max(0.0) + 20.0e6;
    assert!(money::capped(year) && handshake::short_of_room(&w).is_some());
    open_the_year(&mut w);
    assert!(w.market.handshakes.is_empty());
    assert_eq!(club(&w, id), Some(p.other));
    assert!(!w.front_office.trades.distrust.is_empty());
}

#[test]
fn ai_clubs_agree_trades_before_the_league_year() {
    let mut w = world();
    let day = w.dates.league_year.date;
    for left in (1..=9).rev() {
        w.today = day.add(-left);
        handshake::day(&mut w, day.add(-left));
        handshake::window(&mut w, day.add(-left));
    }
    let list = w.market.handshakes.clone();
    assert!(!list.is_empty(), "no club agreed a trade in nine days");
    // No man and no pick is in two of them.
    let men: Vec<u32> = list.iter().flat_map(|h| h.men().map(|m| m.0).collect::<Vec<_>>()).collect();
    let mut once = men.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(men.len(), once.len());
    open_the_year(&mut w);
    let made = w.market.picks.trades.iter().filter(|t| t.agreed.is_some()).count();
    assert!(made > 0 && made <= list.len(), "{made} of {}", list.len());
    // And none is agreed in the season's months.
    w.today = w.dates.trade_deadline.date.add(20);
    let d = w.today;
    handshake::window(&mut w, d);
    assert!(w.market.handshakes.is_empty());
}
