//! What an NFL club pays for a man: a price in picks (`pro::price`), what he
//! adds to its lineup, and what those picks are worth to each club; how an
//! offer is built and raised, and what a man about to be cut goes for.

use super::finder::{mine, world};
use crate::positions::Position;
use crate::same::Same;
use crate::world::World;
use crate::world::front_office::deals;
use crate::world::pro::office::Mode;
use crate::world::pro::price::{self, Moves};
use crate::world::pro::{bargain, market, pick_place, trades};

/// The AI clubs of the test league.
fn clubs(w: &World) -> Vec<usize> {
    let me = mine(w);
    crate::world::franchise::active_teams_in(w, w.year).into_iter().filter(|&t| t != me).collect()
}

/// A club's pick in next year's draft.
fn own(w: &World, round: u32, orig: usize) -> deals::Pick {
    deals::Pick { year: w.year + 1, round, orig, comp: false }
}

/// A morning after the draft: a whole next draft ahead of every club.
fn summer() -> World {
    let mut w = world();
    w.today = w.dates.draft[2].date.add(30);
    w
}

#[test]
fn a_pile_of_picks_is_worth_the_same_to_every_gm() {
    // Two clubs alike but for the chart their GMs grew up on. Before, a
    // second, a third, a fourth and a sixth were 680 points to one and 1,170
    // to the other, so the second took piles from the first every year.
    let mut w = summer();
    let (a, b) = (clubs(&w)[0], clubs(&w)[1]);
    for (t, classic) in [(a, true), (b, false)] {
        let o = &mut w.clubs[t].office;
        (o.gm.classic_chart, o.mode, o.owner.trust) = (classic, Mode::Middle, 0.5);
    }
    let pile = |t: usize| [2, 3, 4, 6].map(|r| trades::pick_value(&w, t, &own(&w, r, a))).iter().sum::<f64>();
    let (classic, flat) = (pile(a), pile(b));
    assert!((flat / classic - 1.0).abs() < 0.1, "{classic} and {flat}");
    // What real trades are made at, and his lean is small on any one pick.
    for pick in [1.0, 16.0, 80.0, 144.0, 208.0] {
        assert_eq!(trades::slot_value(&w, a, pick), trades::chart(true, pick));
        let lean = trades::slot_value(&w, b, pick) / trades::chart(true, pick);
        assert!((0.85..1.35).contains(&lean), "pick {pick}: {lean}");
    }
}

#[test]
fn a_pick_is_dearer_to_a_club_with_few_left() {
    let mut w = summer();
    let (t, o) = (clubs(&w)[0], clubs(&w)[1]);
    let year = w.year + 1;
    let (fourth, theirs) = (own(&w, 4, t), own(&w, 4, o));
    // What a club makes of a pick over what one with a usual draft does.
    let over = |w: &World, t: usize, p: &deals::Pick| deals::pick_points(w, t, p) / trades::pick_value(w, t, p);
    assert_eq!(trades::picks_held(&w, t, year), 7);
    assert!((over(&w, t, &fourth) - 1.0).abs() < 1e-9);
    // One more would be worth a little less than one of its seven.
    assert!(over(&w, t, &theirs) < 1.0);
    // Five of them gone: the last ones cost more, and it pays more to have
    // one back.
    for r in [1, 2, 3, 5, 6] {
        w.market.picks.owner.insert((year, r, t), o);
    }
    assert_eq!((trades::picks_held(&w, t, year), trades::picks_held(&w, o, year)), (2, 12));
    let (short, more) = (over(&w, t, &fourth), over(&w, t, &theirs));
    assert!(short > 2.0 && short < 5.0, "{short}");
    assert!(more > 1.0 && more < short, "{more}");
    // The club with a pile makes less of each, and never nothing.
    let pile = over(&w, o, &theirs);
    assert!(pile < 0.8 && pile > 0.4, "{pile}");
    // The draft after is another matter.
    let later = deals::Pick { year: year + 1, ..fourth };
    assert!((over(&w, t, &later) - 1.0).abs() < 1e-9);
    // And your own club reads them at the plain price: how dear your last
    // ones are to you is yours to say.
    let me = mine(&w);
    for r in 2..=7 {
        w.market.picks.owner.insert((year, r, me), o);
    }
    assert!((over(&w, me, &own(&w, 1, me)) - 1.0).abs() < 1e-9);
}

#[test]
fn three_late_picks_dont_buy_a_man_worth_a_fourth() {
    // On the flat chart three sevenths came to a fifth and more.
    let mut w = summer();
    let me = mine(&w);
    let mut asked = 0;
    for o in clubs(&w) {
        w.clubs[o].office.gm.classic_chart = false;
        let man = w.clubs[o].roster.iter().copied().find(|&i| {
            bargain::movable(&w, o, i)
                && !deals::waives_not(&w, i, o, me)
                && (50.0..90.0).contains(&trades::parting_price(&w, o, me, i))
        });
        let Some(i) = man else { continue };
        let year = w.year + 1;
        let sevenths: Vec<_> = [me, clubs(&w)[2], clubs(&w)[3]].map(|t| own(&w, 7, t)).to_vec();
        for p in &sevenths {
            w.market.picks.owner.insert((year, 7, p.orig), me);
        }
        let p = deals::Proposal {
            other: o,
            give: deals::Side { players: vec![], picks: sevenths },
            get: deals::Side { players: vec![w.people[i].player.id], picks: vec![] },
            conditional: None,
        };
        let Ok(a) = deals::evaluate(&w, &p) else { continue };
        assert!(!a.accept, "three sevenths for a man worth a fourth: {}", a.text);
        asked += 1;
    }
    assert!(asked > 0, "no man to ask about");
}

#[test]
fn two_clubs_take_the_pick_that_lies_between_them() {
    // His price is between two picks: near neither, and both would do.
    let mut w = summer();
    let (b, s) = pairs(&w)[0];
    w.clubs[s].office.mode = w.clubs[b].office.mode;
    let (third, fourth) = (deals::pick_points(&w, b, &own(&w, 3, b)), deals::pick_points(&w, b, &own(&w, 4, b)));
    // Only its third and its fourth are left to it.
    for y in w.year + 1..=w.year + 3 {
        for r in (1..=7).filter(|r| y > w.year + 1 || !(3..=4).contains(r)) {
            w.market.picks.owner.insert((y, r, b), s);
        }
    }
    let (third, fourth) = {
        let now = |r| deals::pick_points(&w, b, &own(&w, r, b));
        assert!(now(3) > third && now(4) > fourth);
        (now(3), now(4))
    };
    let aim = 0.7 * third;
    assert!(aim > 1.2 * fourth);
    // The fourth is too little for the seller, whatever he makes of it.
    let lim = bargain::Limits { least: 1.15 * deals::pick_points(&w, s, &own(&w, 4, b)), ..Default::default() };
    assert_eq!(bargain::few(&w, (b, s), aim, 1.08 * aim, &lim), None);
    let top = bargain::Limits { top: 1.1 * third, ..lim };
    let p = bargain::few(&w, (b, s), aim, 1.08 * aim, &top).expect("his third");
    assert_eq!(p.picks, vec![own(&w, 3, b)]);
    // A seller who wants more than the buyer has keeps him.
    let firm = bargain::Limits { least: 10.0 * third, ..top };
    assert_eq!(bargain::few(&w, (b, s), aim, 1.08 * aim, &firm), None);
}

/// Man `i`'s place among the veterans at his position over the league's
/// starting places there: 0.5 the middling starter, 1 the last one.
fn standing(w: &World, i: usize) -> f64 {
    let pos = w.people[i].player.position;
    let ladder = &w.market.ladder[pos.index()];
    let read = market::consensus(w, i);
    let ahead = ladder.partition_point(|&x| x > read);
    ahead as f64 / (clubs(w).len() * crate::league::depth_slots(pos).starters) as f64
}

#[test]
fn a_club_gives_a_late_pick_for_an_ordinary_man_and_a_high_one_for_a_star() {
    // By the league's word at a club that has nobody there, in the spring.
    let w = world();
    let (mut ordinary, mut stars) = (0, 0);
    for t in clubs(&w) {
        for &i in &w.clubs[t].roster {
            let p = &w.people[i];
            let pos = p.player.position;
            if pos.is_specialist() || p.player.age > 28 || trades::unproven(&w, i) > 0.0 {
                continue;
            }
            let (place, pays) = (standing(&w, i), market::top5(&w, w.year, pos));
            let price = price::league(&w, i);
            if (0.6..1.0).contains(&place) && pos != Position::QB {
                ordinary += 1;
                assert!(price < trades::chart(true, 105.0), "{price} for the {place:.2} of a {}", pos.name());
            }
            if place < 0.08 && pays > 0.09 {
                stars += 1;
                assert!(price > trades::chart(true, 64.0), "{price} for the {place:.2} of a {}", pos.name());
            }
        }
    }
    assert!(ordinary > 50 && stars > 5, "{ordinary} ordinary, {stars} stars");
}

/// Man `i` on a one-year deal at half of what he costs in a market, `years`
/// more years on it, to club `t`, without the word of the others on him.
fn on_half_pay(w: &World, t: usize, i: usize, years: i32) -> f64 {
    let half = 0.5 * market::worth(w, t, i).1;
    let deal = price::Deal { last: w.year + years, pay: &|_| half, owed: &|_| 0.0 };
    price::on_deal(w, t, i, &deal, None, Moves::default())
}

#[test]
fn a_rebuilding_club_keeps_a_star_it_will_win_with() {
    let mut w = world();
    let (t, i) = clubs(&w)
        .into_iter()
        .flat_map(|t| w.clubs[t].roster.iter().map(move |&i| (t, i)))
        .filter(|&(_, i)| {
            let p = &w.people[i].player;
            !p.position.is_specialist() && (24..=29).contains(&p.age) && trades::unproven(&w, i) == 0.0
        })
        .max_by(|&a, &b| price::league(&w, a.1).same_cmp(&price::league(&w, b.1)))
        .unwrap();
    let price = |w: &mut World, mode, age, years: i32| {
        w.clubs[t].office.mode = mode;
        w.people[i].player.age = age;
        on_half_pay(w, t, i, years)
    };
    // At 26 he'll still be good when it wins: only this season counts less.
    let (middle, rebuild) = (price(&mut w, Mode::Middle, 26, 4), price(&mut w, Mode::Rebuild, 26, 4));
    assert!(rebuild > 0.75 * middle && rebuild < middle, "{rebuild} {middle}");
    // At 27 two lost seasons count little, the ones after them in full.
    let (middle, rebuild) = (price(&mut w, Mode::Middle, 27, 4), price(&mut w, Mode::Rebuild, 27, 4));
    assert!(rebuild > 0.4 * middle && rebuild < 0.8 * middle, "{rebuild} {middle}");
    // Who trades for a man can keep him: the years left on his deal hardly
    // move his price, as in real trades.
    let (one, five) = (price(&mut w, Mode::Middle, 25, 0), price(&mut w, Mode::Middle, 25, 4));
    assert!(five >= one && five < 1.5 * one, "{one} {five}");
}

#[test]
fn a_man_is_worth_what_he_adds_to_the_lineup() {
    // A good quarterback to a club that has one as good and to the same club
    // with nobody behind a man worth nothing: before, every club's price was
    // pulled to the middle club's, which has a quarterback.
    let mut w = world();
    let me = mine(&w);
    let all = clubs(&w);
    let qb = |w: &World, t: usize| {
        let men = w.clubs[t].roster.iter().copied();
        men.filter(|&i| w.people[i].player.position == Position::QB)
            .max_by(|&a, &b| market::consensus(w, a).same_cmp(&market::consensus(w, b)))
            .unwrap()
    };
    // The best of them and a club whose own is nearly as good.
    let mut by: Vec<(usize, usize)> = all.iter().map(|&t| (t, qb(&w, t))).collect();
    by.sort_by(|a, b| market::consensus(&w, b.1).same_cmp(&market::consensus(&w, a.1)));
    let (i, b) = (by[6].1, by[1].0);
    assert!(by[6].0 != b && me != b);
    w.clubs[b].office.mode = Mode::Middle;
    let has = trades::player_price(&w, b, i);
    let theirs: Vec<usize> =
        w.clubs[b].roster.iter().copied().filter(|&j| w.people[j].player.position == Position::QB).collect();
    let none = Moves { away: &theirs, here: &[] };
    let needs = price::with_moves(&w, b, i, None, none);
    assert!(needs > 4.0 * has.max(1.0) && needs > trades::chart(true, 64.0), "{has} with one, {needs} with none");
    // And what its own is worth to it is what it loses with him: the price of
    // a man nobody stands behind.
    let (own, behind) = (by[1].1, theirs.len());
    let alone = price::with_moves(&w, b, own, None, Moves { away: &theirs, here: &[] });
    let backed = price::with_moves(&w, b, own, None, Moves { away: &[], here: &[i] });
    assert!(behind > 0 && alone > 1.5 * backed, "{alone} alone, {backed} with the other there");
}

/// Two mornings before a cutdown to 40, so every club has men to let go.
fn cutdown_week() -> World {
    let mut w = world();
    w.rules.nfl_roster = 40;
    w.today = w.dates.cutdown.date.add(-2);
    w
}

#[test]
fn a_man_about_to_be_cut_never_costs_more_than_he_is_worth_to_the_buyer() {
    let (mut w, morning) = (cutdown_week(), cutdown_week());
    let d = w.today;
    let before = w.market.picks.trades.len();
    let teams = crate::world::franchise::active_teams_in(&w, w.year);
    trades::depth_trades(&mut w, d, &teams, &mut Vec::new());
    let made: Vec<_> = w.market.picks.trades[before..].to_vec();
    assert!(!made.is_empty(), "no club sold a man it would cut");
    for x in &made {
        // What each side was worth to the buyer that morning.
        let i = crate::world::front_office::index_of(&morning, x.player).unwrap();
        let pick = |p: &(i32, u32, usize)| deals::Pick { year: p.0, round: p.1, orig: p.2, comp: false };
        let pk = bargain::Package {
            picks: x.picks.iter().map(pick).collect(),
            change: x.change.as_ref().map(pick),
            ..Default::default()
        };
        let paid = bargain::priced(&morning, x.buyer, i, &pk);
        let price = trades::player_price(&morning, x.buyer, i).max(trades::LATE_PICK);
        assert!(paid > 0.0 && paid <= 1.2 * price, "{paid} paid for {price}");
        // A club keeps the man it just drafted, on its squad if not its 53.
        let c = morning.people[i].pro.as_ref().unwrap();
        assert!(c.draft.map_or(c.first_year, |x| x.0) != morning.year, "a rookie sold at cutdown");
    }
    // The book of who got the better of whom reads the league's prices: a
    // sale at a fair late pick robs nobody.
    let most = w.market.fleece.iter().flatten().copied().fold(0.0, f64::max);
    assert!(most < 500.0, "{most} points taken in a cutdown trade");
}

#[test]
fn a_man_goes_back_when_he_is_worth_a_late_pick_more_to_the_seller() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let lim = bargain::Limits { back: true, ..Default::default() };
    let all = clubs(&w);
    let mut back = 0;
    for (k, &s) in all.iter().enumerate() {
        let Some(&i) = w.clubs[s].roster.iter().find(|&&i| bargain::movable(&w, s, i)) else { continue };
        for n in 1..5 {
            let b = all[(k + 7 * n) % all.len()];
            let Some(pk) = bargain::build(&w, b, s, i, 300.0, lim) else { continue };
            for &id in &pk.back {
                let j = crate::world::front_office::index_of(&w, id).unwrap();
                // To the seller without the man it sells, and to the buyer
                // with him there.
                let theirs = price::with_moves(&w, s, j, None, Moves { away: &[i], here: &[] });
                let his = price::with_moves(&w, b, j, None, Moves { away: &[], here: &[i] }).max(0.0);
                assert!(theirs - his >= trades::LATE_PICK - 1e-6, "{theirs} to the seller, {his} to the buyer");
                back += 1;
            }
        }
    }
    assert!(back > 0, "no man goes back");
}

#[test]
fn ordinary_men_in_one_offer_dont_come_to_a_first() {
    let mut w = world();
    let me = mine(&w);
    w.today = w.dates.draft[2].date.add(30);
    let mut tried = 0;
    for o in clubs(&w) {
        w.clubs[o].office.gm.classic_chart = false;
        let men: Vec<usize> = w.clubs[me]
            .roster
            .iter()
            .copied()
            .filter(|&i| bargain::movable(&w, me, i) && !deals::waives_not(&w, i, me, o))
            .filter(|&i| (4.0..30.0).contains(&trades::player_price(&w, o, i)))
            .take(5)
            .collect();
        let next = w.year + 1;
        let first = deals::picks_of(&w, o).into_iter().find(|p| p.year == next && p.round == 1 && p.orig == o);
        let (Some(first), true) = (first, men.len() >= 3) else { continue };
        let p = deals::Proposal {
            other: o,
            give: deals::Side { players: men.iter().map(|&i| w.people[i].player.id).collect(), picks: vec![] },
            get: deals::Side { players: vec![], picks: vec![first] },
            conditional: None,
        };
        let Ok(a) = deals::evaluate(&w, &p) else { continue };
        assert!(!a.accept, "{} men for a first: {}", men.len(), a.text);
        tried += 1;
    }
    assert!(tried > 0, "no offer to ask about");
}

/// Every pair of clubs a few places apart, as buyer and seller.
fn pairs(w: &World) -> Vec<(usize, usize)> {
    let all = clubs(w);
    let at = |k: usize| all[k % all.len()];
    (0..all.len()).flat_map(|k| [3, 7, 11, 16].map(|n| (at(k), at(k + n)))).collect()
}

#[test]
fn a_cheap_man_goes_for_one_pick_or_a_better_one_with_a_late_one_back() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let next = w.year + 1;
    let (mut one, mut change, mut two, mut far, mut early) = (0, 0, 0, 0, 0);
    for (b, s) in pairs(&w) {
        for price in [8.0, 12.0, 20.0, 28.0, 40.0] {
            let lim = bargain::Limits { change: true, ..Default::default() };
            let Some(p) = bargain::few(&w, (b, s), price, 1.08 * price, &lim) else { continue };
            let cost = p.cost;
            assert!(cost >= 0.7 * price && cost <= 1.08 * price, "{cost} for {price}");
            assert!(p.picks.iter().all(|x| deals::owns(&w, b, x)), "{:?}", p.picks);
            far += u32::from(p.picks.iter().any(|x| x.year > next + 1));
            match (p.picks.len(), p.change) {
                (1, None) => one += 1,
                (1, Some(c)) => {
                    // A later pick of the seller's in the same draft, worth
                    // half of the one it is the change on at the most.
                    assert!(c.year == p.picks[0].year && deals::owns(&w, s, &c), "{c:?}");
                    assert!(deals::pick_points(&w, b, &c) <= 0.5 * deals::pick_points(&w, b, &p.picks[0]) + 1e-6);
                    early += u32::from(c.round <= 4);
                    change += 1;
                }
                (2, _) => two += 1,
                x => panic!("{x:?}"),
            }
        }
    }
    assert!(one > two && change > two, "{one} for one pick, {change} with one back, {two} for two");
    // Real ones: one pick in twenty-five is two drafts further on.
    let all = one + change + two;
    assert!(far * 5 < all, "{far} of {all} with a pick two drafts further on");
    // And 6 of the 145 that went back with a cheap man were thirds or fourths.
    assert!(early * 8 < change, "{early} of {change} back were thirds or fourths");
}

#[test]
fn a_dearer_mans_picks_come_to_his_price_and_a_stars_are_a_pile() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let next = w.year + 1;
    let (mut deals_, mut few, mut main, mut soon, mut piles) = (0, 0, 0, 0, 0);
    for (b, s) in pairs(&w) {
        for price in [60.0, 120.0, 250.0, 420.0, 700.0] {
            let lim = bargain::Limits { change: true, ..Default::default() };
            let Some(p) = bargain::few(&w, (b, s), price, 1.08 * price, &lim) else { continue };
            let cost = p.cost;
            assert!(cost >= 0.7 * price && cost <= 1.08 * price, "{cost} for {price}");
            soon += u32::from(p.picks.iter().any(|x| x.year == next));
            // Real ones for a fourth or more: one or two picks in most, and
            // the best of them two thirds or more of what was given in nine
            // of ten.
            let worth: Vec<f64> = p.picks.iter().map(|x| trades::league_pick(&w, x)).collect();
            let best = worth.iter().copied().fold(0.0, f64::max);
            deals_ += 1;
            few += u32::from(p.picks.len() <= 2);
            main += u32::from(best >= 0.55 * worth.iter().sum::<f64>());
        }
        // A star no three picks come near goes for a pile, and a club whose
        // picks all together don't has no offer for him.
        let lim = bargain::Limits { change: true, ..Default::default() };
        let i = w.clubs[s].roster[0];
        if bargain::few(&w, (b, s), 3000.0, 3240.0, &lim).is_none()
            && let Some(pk) = bargain::build(&w, b, s, i, 3000.0, lim)
        {
            assert!(pk.picks.len() > 3 && pk.change.is_none() && pk.cost >= 2100.0, "{pk:?}");
            piles += 1;
        }
        assert_eq!(bargain::build(&w, b, s, i, 20_000.0, lim), None);
    }
    assert!(piles > 20, "{piles} piles");
    assert!(deals_ > 300, "{deals_} deals");
    assert!(few * 100 > 85 * deals_, "{few} of {deals_} for one or two picks");
    assert!(main * 100 > 85 * deals_, "{main} of {deals_} stand on one pick");
    assert!(soon * 100 > 75 * deals_, "{soon} of {deals_} with a pick of the next draft");
}

#[test]
fn a_raised_offer_keeps_its_best_pick() {
    // A club asked for more builds its next offer as the first, and no pick in
    // that goes for a worse one; before, a first could turn into five later
    // picks.
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let (mut up, mut told, mut small) = (0, 0, 0);
    for (b, s) in pairs(&w) {
        let i = *w.clubs[s].roster.iter().find(|&&i| bargain::movable(&w, s, i)).unwrap();
        for price in [40.0, 250.0, 900.0, 1500.0] {
            let lim = bargain::Limits { change: true, ..Default::default() };
            let Some(was) = bargain::build(&w, b, s, i, price, lim) else { continue };
            let (cost, worth) = (bargain::priced(&w, b, i, &was), bargain::priced(&w, s, i, &was));
            // He asks for more, or names a rival's better offer.
            for over in [0.0, 1.05 * cost] {
                let r = bargain::Raise { to: 1.25 * cost, over, top: 2.0 * cost, named: &[] };
                let Some(pk) = bargain::raise(&w, (b, s), i, &was, r) else { continue };
                let (now, more) = (bargain::priced(&w, b, i, &pk), bargain::priced(&w, s, i, &pk));
                let step = trades::LATE_PICK.max(0.05 * worth);
                assert!(more >= worth + step - 1e-6, "{worth} then {more}");
                assert!(now >= over - 1e-6 && now <= 2.0 * cost, "{now} over {over}");
                // Each of his picks worth the name has its match in the new one.
                let each = |pk: &bargain::Package| {
                    let mut v: Vec<f64> = pk.picks.iter().map(|p| deals::pick_points(&w, s, p)).collect();
                    v.sort_by(|a, b| b.same_cmp(a));
                    v
                };
                let (then, next) = (each(&was), each(&pk));
                for (k, x) in then.iter().enumerate().filter(|x| *x.1 > 0.08 * worth) {
                    let kept = next.get(k).is_some_and(|y| *y >= x - 1e-6);
                    assert!(kept, "{:?} then {:?}", was.picks, pk.picks);
                }
                small += next.iter().filter(|&&x| x < 0.05 * more).count();
                up += 1;
                told += u32::from(over > 0.0);
            }
        }
    }
    assert!(up > 200 && told > 80, "{up} raised, {told} over a rival's");
    assert!(small * 5 < up, "{small} picks of small change in {up} offers");
    // Once he pays what he means to, his offer stands.
    let (b, s) = pairs(&w)[0];
    let i = *w.clubs[s].roster.iter().find(|&&i| bargain::movable(&w, s, i)).unwrap();
    let was = bargain::build(&w, b, s, i, 250.0, bargain::Limits::default()).unwrap();
    let cost = bargain::priced(&w, b, i, &was);
    let r = bargain::Raise { to: 0.96 * cost, over: 0.0, top: 3.0 * cost, named: &[] };
    assert_eq!(bargain::raise(&w, (b, s), i, &was, r), None);
}

#[test]
fn he_names_picks_and_gets_the_ones_they_can_give() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let mut given = 0;
    for (b, s) in pairs(&w) {
        let i = *w.clubs[s].roster.iter().find(|&&i| bargain::movable(&w, s, i)).unwrap();
        let (second, third) = (own(&w, 2, b), own(&w, 3, b));
        let lim = bargain::Limits { change: true, ..Default::default() };
        let Some(was) = bargain::build(&w, b, s, i, deals::pick_points(&w, b, &third), lim) else { continue };
        let want = deals::pick_points(&w, b, &second);
        let named = [second];
        let r = bargain::Raise { to: want, over: 0.0, top: 1.3 * want, named: &named };
        if let Some(pk) = bargain::raise(&w, (b, s), i, &was, r) {
            assert!(pk.picks.contains(&second), "{:?}", pk.picks);
            given += 1;
        }
    }
    assert!(given > 60, "{given} gave it");
}

#[test]
fn a_gm_asked_for_too_much_says_what_he_would_do() {
    // Asked for two firsts and more for a star, Arizona's GM said "That isn't
    // close" and no more.
    let w = summer();
    let me = mine(&w);
    let (mut asked, mut named) = (0, 0);
    for o in clubs(&w) {
        let read = |i: usize| trades::player_price(&w, o, i);
        let man = w.clubs[me].roster.iter().copied();
        let man = man.filter(|&i| bargain::movable(&w, me, i) && !deals::waives_not(&w, i, me, o));
        let Some(i) = man.max_by(|&a, &b| read(a).same_cmp(&read(b))).filter(|&i| read(i) > 100.0) else { continue };
        let picks: Vec<_> = deals::picks_of(&w, o).into_iter().filter(|p| p.round <= 3).collect();
        let offer = |picks: Vec<deals::Pick>| deals::Proposal {
            other: o,
            give: deals::Side { players: vec![w.people[i].player.id], picks: vec![] },
            get: deals::Side { players: vec![], picks },
            conditional: None,
        };
        let Ok(a) = deals::evaluate(&w, &offer(picks.clone())) else { continue };
        if a.accept {
            continue;
        }
        asked += 1;
        assert!(!a.text.contains("isn't close"), "{}", a.text);
        // Without the picks he leaves out it is a yes.
        let Some((_, out)) = a.text.split_once("eave out ") else { continue };
        let word = |p: &deals::Pick| format!("{} {}-round pick", p.year, deals::round_word(p.round));
        let rest: Vec<_> = picks.into_iter().filter(|p| !out.contains(&word(p))).collect();
        assert!(!rest.is_empty());
        let b = deals::evaluate(&w, &offer(rest)).unwrap();
        assert!(b.accept, "{} then {}", a.text, b.text);
        named += 1;
    }
    assert!(asked > 10 && named * 2 > asked, "{named} of {asked} named the picks");
}

#[test]
fn a_first_of_a_later_draft_goes_for_a_star_alone() {
    // A club with no picks left in the next draft put a first two drafts off
    // up for a right tackle. Real ones gave a first of a later draft in four
    // trades for a star, and in one of 533 for anyone less.
    let mut w = summer();
    let next = w.year + 1;
    let (mut none, mut stars) = (0, 0);
    for (b, s) in pairs(&w).into_iter().step_by(5) {
        for r in 1..=7 {
            w.market.picks.owner.insert((next, r, b), s);
        }
        let i = *w.clubs[s].roster.iter().find(|&&i| bargain::movable(&w, s, i)).unwrap();
        let lim = bargain::Limits { change: true, top: 790.0, ..Default::default() };
        let far = |p: &deals::Pick| p.round == 1 && p.year > next || p.round == 2 && p.year > next + 1;
        for price in [20.0, 76.0, 190.0, 300.0, 420.0, 700.0] {
            match bargain::build(&w, b, s, i, price, lim) {
                Some(pk) => assert!(!pk.picks.iter().any(far), "{price}: {pk:?}"),
                None => none += 1,
            }
        }
        let star = bargain::build(&w, b, s, i, 900.0, bargain::Limits::default());
        stars += u32::from(star.is_some_and(|pk| pk.picks.iter().any(far)));
    }
    assert!(stars > 10, "{stars} gave one for a star");
    assert!(none < 60, "{none} without an offer");
    // A GM asked for one for less says so, and what he would give instead.
    let w = summer();
    let me = mine(&w);
    let (mut asked, mut instead) = (0, 0);
    for o in clubs(&w) {
        let read = |i: usize| trades::player_price(&w, o, i);
        let ordinary = |&i: &usize| {
            bargain::movable(&w, me, i) && !deals::waives_not(&w, i, me, o) && (100.0..700.0).contains(&read(i))
        };
        let Some(i) = w.clubs[me].roster.iter().copied().find(ordinary) else { continue };
        let first = deals::Pick { year: next + 1, round: 1, orig: o, comp: false };
        if !deals::owns(&w, o, &first) {
            continue;
        }
        let p = deals::Proposal {
            other: o,
            give: deals::Side { players: vec![w.people[i].player.id], picks: vec![] },
            get: deals::Side { players: vec![], picks: vec![first] },
            conditional: None,
        };
        let Ok(a) = deals::evaluate(&w, &p) else { continue };
        assert!(!a.accept && a.text.contains("future first-round pick"), "{}", a.text);
        asked += 1;
        instead += u32::from(a.text.contains("We'd do it for"));
    }
    assert!(asked > 10 && instead * 2 > asked, "{instead} of {asked} said what they would give");
}

#[test]
fn a_first_is_priced_where_it_is_expected_to_fall() {
    // Cain: "Why is a 32nd first round pick ranked the same as a first pick."
    let mut w = summer();
    let all = clubs(&w);
    let by = |w: &World, t: usize| pick_place::place(w, w.year + 1, 1, t);
    let worst = *all.iter().min_by(|&&a, &&b| w.nfl[a].strength().same_cmp(&w.nfl[b].strength())).unwrap();
    let best = *all.iter().max_by(|&&a, &&b| w.nfl[a].strength().same_cmp(&w.nfl[b].strength())).unwrap();
    let (high, low) = (by(&w, worst), by(&w, best));
    assert!(high.slot < 13.0 && low.slot > 20.0, "{high:?} {low:?}");
    let price = |w: &World, t: usize| trades::league_pick(w, &own(w, 1, t));
    assert!(price(&w, worst) > 1.3 * price(&w, best), "{} and {}", price(&w, worst), price(&w, best));
    // Every place of the round is somebody's: they are 16.5 on average.
    let n = crate::world::franchise::active_teams_in(&w, w.year);
    let mean = n.iter().map(|&t| by(&w, t).slot).sum::<f64>() / n.len() as f64;
    assert!((mean - (n.len() as f64 + 1.0) / 2.0).abs() < 0.3, "{mean}");
    // The draft after is nearer the middle, and nobody is as sure of it.
    let after = |t: usize| pick_place::place(&w, w.year + 2, 1, t);
    assert!(after(worst).slot > high.slot && after(best).slot < low.slot);
    assert!(after(worst).high - after(worst).low >= high.high - high.low);
    // A bad start moves it up, and each week makes it surer.
    let season = |w: &mut World, won: u32, lost: u32| {
        let mut s = w.nfl_season.clone().unwrap_or_default();
        (s.year, s.started, s.booked) = (w.year, true, false);
        let n = w.nfl.len();
        (s.wins, s.losses, s.ties) = (vec![4; n], vec![4; n], vec![0; n]);
        (s.wins[best], s.losses[best]) = (won, lost);
        s.seed = vec![None; n];
        w.nfl_season = Some(s);
        pick_place::place(w, w.year + 1, 1, best)
    };
    let (bad, good) = (season(&mut w, 0, 8), season(&mut w, 8, 0));
    assert!(bad.slot < 12.0 && good.slot > 26.0, "{bad:?} {good:?}");
    assert!(good.high - good.low < low.high - low.low, "{good:?} {low:?}");
    // The words on the trade screens say the whole draft's numbers.
    let words = pick_place::place_words(&w, &own(&w, 1, best));
    assert!(words.starts_with("about "), "{words}");
}

#[test]
fn a_better_pick_with_one_back_is_the_one_pick_it_comes_to() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let (b, s) = pairs(&w)[0];
    // A pick a draft further off is worth little to him.
    w.clubs[b].office.mode = Mode::Contend;
    w.clubs[b].office.owner.trust = 0.5;
    let year = w.year + 1;
    let pick = |round, orig| deals::Pick { year, round, orig, comp: false };
    for classic in [true, false] {
        w.clubs[b].office.gm.classic_chart = classic;
        let at = |p: &deals::Pick| deals::pick_points(&w, b, p);
        // Between a seventh and a sixth: a sixth for him and a seventh back.
        let price = at(&pick(6, b)) - at(&pick(7, s));
        let lim = bargain::Limits { change: true, ..Default::default() };
        let p = bargain::few(&w, (b, s), price, 1.08 * price, &lim).expect("picks for him");
        assert_eq!((p.picks, p.change), (vec![pick(6, b)], Some(pick(7, s))));
        assert!((p.cost - price).abs() < 1e-6, "{} for {price}", p.cost);
        // Two picks are added up.
        let pk = bargain::Package { picks: vec![pick(4, b), pick(5, b)], ..Default::default() };
        let both: f64 = pk.picks.iter().map(at).sum();
        assert!((bargain::priced(&w, b, w.clubs[s].roster[0], &pk) - both).abs() < 1e-9);
    }
}

#[test]
fn the_seller_gets_its_least_as_it_makes_of_the_picks() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let mut paid = 0;
    for (b, s) in pairs(&w) {
        // The buyer reads late picks high, the seller low.
        w.clubs[b].office.gm.classic_chart = false;
        w.clubs[s].office.gm.classic_chart = true;
        for price in [20.0, 60.0, 200.0] {
            let lim = bargain::Limits { change: true, least: price, ..Default::default() };
            let Some(p) = bargain::few(&w, (b, s), 1.5 * price, 1.62 * price, &lim) else { continue };
            let worth = p.picks.iter().map(|x| deals::pick_points(&w, s, x)).sum::<f64>()
                - p.change.map_or(0.0, |x| deals::pick_points(&w, s, &x));
            assert!((worth - p.worth).abs() < 1e-6 && worth >= price, "{worth} for {price}");
            paid += 1;
        }
    }
    assert!(paid > 0, "no picks for him");
}

#[test]
fn the_pick_back_goes_with_the_man_and_onto_the_books() {
    let mut w = world();
    trades::fleece_book(&mut w);
    let (b, s) = pairs(&w)[0];
    let i = *w.clubs[s].roster.iter().find(|&&i| bargain::movable(&w, s, i)).unwrap();
    let year = w.year + 1;
    let (sixth, seventh) =
        (deals::Pick { year, round: 6, orig: b, comp: false }, deals::Pick { year, round: 7, orig: s, comp: false });
    let pk = bargain::Package { picks: vec![sixth], change: Some(seventh), ..Default::default() };
    let (d, before) = (w.today, w.market.year_mut(w.year).picks_traded);
    trades::execute(&mut w, d, b, s, i, &pk, trades::Window::Season, &[]);
    assert!(w.clubs[b].roster.contains(&i));
    assert!(deals::owns(&w, s, &sixth) && deals::owns(&w, b, &seventh));
    let x = w.market.picks.trades.last().unwrap();
    assert_eq!((x.picks.as_slice(), x.change), ([(year, 6, b)].as_slice(), Some((year, 7, s))));
    assert!(x.text.contains(&format!(" and a {year} round 7 pick to the ")), "{}", x.text);
    assert_eq!(w.market.year_mut(w.year).picks_traded, before + 2);
}

#[test]
fn a_new_finding_makes_one_pick_a_smaller_one() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let mut cheaper = 0;
    for (b, s) in pairs(&w) {
        let i = *w.clubs[s].roster.iter().find(|&&i| bargain::movable(&w, s, i)).unwrap();
        let now = bargain::doctors(&w, b, i).max(0.6) + 1.0;
        for price in [20.0, 76.0] {
            let lim = bargain::Limits { change: true, ..Default::default() };
            let Some(pk) = bargain::build(&w, b, s, i, price, lim) else { continue };
            let Some(less) = bargain::reread(&w, (b, s), i, &pk, now, &lim) else { continue };
            assert!(less.cost < pk.cost && !less.picks.is_empty(), "{pk:?} to {less:?}");
            // A seller who won't go lower hears no new offer.
            let firm = bargain::Limits { least: 10.0 * pk.worth, ..lim };
            assert_eq!(bargain::reread(&w, (b, s), i, &pk, now, &firm), None);
            cheaper += 1;
        }
    }
    assert!(cheaper > 0, "nothing smaller to offer");
}
