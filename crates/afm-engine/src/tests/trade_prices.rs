//! What an NFL club pays for a man: a price in picks (`trades::player_price`)
//! that money lowers, a far season hardly raises and every GM reads on his
//! own chart, and what a man about to be cut goes for.

use super::finder::{mine, world};
use crate::world::World;
use crate::world::front_office::deals;
use crate::world::pro::office::Mode;
use crate::world::pro::{bargain, market, money, trades};

/// The AI clubs of the test league.
fn clubs(w: &World) -> Vec<usize> {
    let me = mine(w);
    crate::world::franchise::active_teams_in(w, w.year).into_iter().filter(|&t| t != me).collect()
}

/// What club `t` makes of its man a year, as a share of the cap.
fn a_year(w: &World, t: usize, i: usize) -> f64 {
    market::worth(w, t, i).1 / money::price_cap(w.year)
}

#[test]
fn a_man_costs_the_same_pick_on_either_chart() {
    for pick in [1.0, 16.0, 48.0, 80.0, 112.0, 144.0, 176.0, 208.0, 240.0, 330.0] {
        let price = trades::chart(true, pick);
        assert_eq!(trades::on_chart(true, price), price);
        let flat = trades::on_chart(false, price);
        assert!((flat - trades::chart(false, pick)).abs() < 1e-6, "pick {pick}: {flat}");
        assert_eq!(trades::on_chart(false, -price), -flat);
    }
    // A dearer man is dearer on both, past the last pick too.
    let all: Vec<f64> = (0..400).map(|k| trades::on_chart(false, 10.0 * k as f64)).collect();
    assert!(all.windows(2).all(|x| x[0] < x[1]));
    // Men in one deal are priced together: five who each go for a sixth are
    // a fourth, where five sixths on the flat chart are a first.
    let sixth = trades::chart(true, 176.0);
    let five = trades::on_chart(false, 5.0 * sixth);
    assert!(five < trades::chart(false, 96.0), "{five}");
    assert!(5.0 * trades::on_chart(false, sixth) > trades::chart(false, 32.0));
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
            let half = 0.5 * market::worth(&w, t, i).1;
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
        .max_by(|a, b| a.2.total_cmp(&b.2))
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
        let paid: f64 = x.picks.iter().map(|p| trades::pick_value(&morning, x.buyer, p.0, p.1, p.2)).sum();
        let price = trades::player_price(&morning, x.buyer, i).max(trades::LATE_PICK);
        let worth = trades::read_by(&morning, x.buyer, price);
        assert!(paid > 0.0 && paid <= 1.2 * worth, "{paid} paid for {worth}");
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
    // A GM on the flat chart, where a sixth is 116 points and a first 581.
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
