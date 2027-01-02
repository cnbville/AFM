//! What an NFL club pays for a man: a price in picks (`trades::player_price`)
//! that money lowers and a far season hardly raises, what those picks are
//! worth to each club, and what a man about to be cut goes for.

use super::finder::{mine, world};
use crate::same::Same;
use crate::world::World;
use crate::world::front_office::deals;
use crate::world::pro::office::Mode;
use crate::world::pro::{bargain, market, money, trades};

/// The AI clubs of the test league.
fn clubs(w: &World) -> Vec<usize> {
    let me = mine(w);
    crate::world::franchise::active_teams_in(w, w.year).into_iter().filter(|&t| t != me).collect()
}

/// What club `t` makes of its man a year in a trade, as a share of the cap.
fn a_year(w: &World, t: usize, i: usize) -> f64 {
    market::worth_in_trade(w, t, i) / money::price_cap(w.year)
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
    let pile = |t: usize| [2, 3, 4, 6].map(|r| trades::pick_value(&w, t, w.year + 1, r, a)).iter().sum::<f64>();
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
    let (held, full) = (trades::picks_held(&w, t, year), deals::pick_points(&w, t, &fourth));
    assert_eq!(held, 7);
    assert!((full - trades::pick_value(&w, t, year, 4, t)).abs() < 1e-9);
    // One more would be worth a little less than one of its seven.
    assert!(deals::pick_points(&w, t, &theirs) < full);
    // Five of them gone: the last ones cost more, and it pays more to have
    // one back.
    for r in [1, 2, 3, 5, 6] {
        w.market.picks.owner.insert((year, r, t), o);
    }
    assert_eq!((trades::picks_held(&w, t, year), trades::picks_held(&w, o, year)), (2, 12));
    let (short, more) = (deals::pick_points(&w, t, &fourth), deals::pick_points(&w, t, &theirs));
    assert!(short > 1.2 * full && short < 2.0 * full, "{full} then {short}");
    assert!(more > full && more < short, "{more}");
    // The club with a pile makes less of each, and never nothing.
    let pile = deals::pick_points(&w, o, &theirs);
    assert!(pile < 0.95 * full && pile > 0.6 * full, "{pile} of {full}");
    // The draft after is another matter.
    let later = deals::Pick { year: year + 1, ..fourth };
    assert!((deals::pick_points(&w, t, &later) - trades::pick_value(&w, t, year + 1, 4, t)).abs() < 1e-9);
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
    for y in [w.year + 1, w.year + 2] {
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

#[test]
fn a_club_gives_a_late_pick_for_an_ordinary_man_and_a_high_one_for_a_star() {
    // Each man of the league as if he were in the last year of a deal at half
    // of what his club makes of him, in the spring, at a club in the middle.
    let mut w = world();
    let (mut ordinary, mut stars) = (0, 0);
    for t in clubs(&w) {
        w.clubs[t].office.mode = Mode::Middle;
        for &i in &w.clubs[t].roster {
            let share = a_year(&w, t, i);
            let half = 0.5 * market::worth_in_trade(&w, t, i);
            let price = trades::deal_price(&w, t, i, w.year, |_| half);
            if (0.005..=trades::MONEY_BUYS).contains(&share) {
                ordinary += 1;
                assert!(price > 0.0 && price < trades::chart(true, 112.0), "{price} for {share}");
            }
            if share > 0.08 {
                stars += 1;
                assert!(price > trades::chart(true, 80.0), "{price} for {share}");
            }
        }
    }
    assert!(ordinary > 100 && stars > 0, "{ordinary} ordinary, {stars} stars");
}

#[test]
fn a_rebuilding_club_keeps_a_star_it_will_win_with() {
    let mut w = world();
    let (t, i, _) = clubs(&w)
        .into_iter()
        .flat_map(|t| w.clubs[t].roster.iter().map(move |&i| (t, i)))
        .filter(|&(_, i)| !w.people[i].player.position.is_specialist())
        .map(|(t, i)| (t, i, a_year(&w, t, i)))
        .max_by(|a, b| a.2.same_cmp(&b.2))
        .unwrap();
    let (year, pay) = (w.year, 0.5 * market::worth(&w, t, i).1);
    let price = |w: &mut World, mode, age, years: i32| {
        w.clubs[t].office.mode = mode;
        w.people[i].player.age = age;
        trades::deal_price(w, t, i, year + years, |_| pay)
    };
    // At 26 he'll still be good when it wins: only this season counts less.
    let (middle, rebuild) = (price(&mut w, Mode::Middle, 26, 4), price(&mut w, Mode::Rebuild, 26, 4));
    assert!(rebuild > 0.8 * middle && rebuild < middle, "{rebuild} {middle}");
    // At 27 two lost seasons count little, the three after them in full.
    let (middle, rebuild) = (price(&mut w, Mode::Middle, 27, 4), price(&mut w, Mode::Rebuild, 27, 4));
    assert!(rebuild > 0.45 * middle && rebuild < 0.8 * middle, "{rebuild} {middle}");
    // With this year left alone he's for sale.
    let (middle, rebuild) = (price(&mut w, Mode::Middle, 27, 0), price(&mut w, Mode::Rebuild, 27, 0));
    assert!(rebuild < 0.5 * middle, "{rebuild} {middle}");
    // Five seasons of him cost far less than five times one.
    let (one, five) = (price(&mut w, Mode::Middle, 25, 0), price(&mut w, Mode::Middle, 25, 4));
    assert!(five > 1.3 * one && five < 3.5 * one, "{one} {five}");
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
                let (theirs, his) = (trades::player_price(&w, s, j), trades::player_price(&w, b, j).max(0.0));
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
    let (mut one, mut change, mut two) = (0, 0, 0);
    for (b, s) in pairs(&w) {
        for price in [8.0, 12.0, 20.0, 28.0, 40.0] {
            let lim = bargain::Limits { change: true, ..Default::default() };
            let Some(p) = bargain::few(&w, (b, s), price, 1.08 * price, &lim) else { continue };
            let cost = p.cost;
            assert!(cost >= 0.85 * price && cost <= 1.08 * price, "{cost} for {price}");
            assert!(p.picks.iter().all(|x| x.year <= next + 1 && deals::owns(&w, b, x)), "{:?}", p.picks);
            match (p.picks.len(), p.change) {
                (1, None) => one += 1,
                (1, Some(c)) => {
                    // A late pick of the seller's in the same draft, worth
                    // less than the one it is the change on.
                    assert!(c.round >= 5 && c.year == p.picks[0].year && deals::owns(&w, s, &c), "{c:?}");
                    assert!(deals::pick_points(&w, b, &c) < deals::pick_points(&w, b, &p.picks[0]));
                    change += 1;
                }
                (2, None) => two += 1,
                x => panic!("{x:?}"),
            }
        }
    }
    assert!(one > two && change > two, "{one} for one pick, {change} with one back, {two} for two");
}

#[test]
fn a_dearer_mans_picks_come_to_his_price_and_a_stars_are_a_pile() {
    let mut w = world();
    w.today = w.dates.trade_deadline.date;
    let next = w.year + 1;
    let mut two = 0;
    for (b, s) in pairs(&w) {
        for price in [60.0, 120.0, 250.0, 420.0] {
            let lim = bargain::Limits { change: true, ..Default::default() };
            let Some(p) = bargain::few(&w, (b, s), price, 1.08 * price, &lim) else { continue };
            let cost = p.cost;
            assert!(cost >= 0.92 * price && cost <= 1.08 * price, "{cost} for {price}");
            assert!(p.picks.len() == 1 || p.picks.iter().any(|x| x.year == next), "{:?}", p.picks);
            two += (p.picks.len() == 2) as u32;
        }
        // No two picks pay for a star: a pile does.
        let lim = bargain::Limits { change: true, ..Default::default() };
        assert_eq!(bargain::few(&w, (b, s), 4000.0, 4320.0, &lim), None);
        let i = w.clubs[s].roster[0];
        let pk = bargain::build(&w, b, s, i, 4000.0, lim).unwrap();
        assert!(pk.picks.len() > 2 && pk.change.is_none(), "{pk:?}");
    }
    assert!(two > 0, "never two picks");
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
