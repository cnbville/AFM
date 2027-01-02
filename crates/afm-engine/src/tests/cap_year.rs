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

/// Fills club `t`'s books of next year, so it has nowhere to push money into
/// and its room this year is all it has.
fn next_year_full(w: &mut World, t: usize) {
    let year = w.year + 1;
    let amount = money::price_cap(year);
    w.clubs[t].dead.push(pro::DeadCharge { year, amount, player: 0, why: pro::DeadWhy::Released });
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
    next_year_full(&mut w, t);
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
    next_year_full(&mut w, buyer);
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
fn a_club_turns_salaries_into_bonuses_for_a_starter_it_trades_for() {
    // Before, a club without the room this year never called about any man:
    // on 1 January between nine and nineteen clubs of 31.
    let mut w = world();
    trades::fleece_book(&mut w);
    let teams = crate::world::franchise::active_teams_in(&w, w.year);
    let d = w.today;
    let (mut asked, mut found, mut full) = (0, 0, 0);
    for (k, &buyer) in teams.iter().enumerate() {
        let seller = teams[(k + 5) % teams.len()];
        // A man who would start for it, and one who wouldn't.
        let gains = |w: &World, i: usize| pro::bargain::upgrade(w, buyer, i);
        let mut men: Vec<(usize, f64)> = w.clubs[seller]
            .roster
            .iter()
            .filter(|&&i| w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster))
            .map(|&i| (i, gains(&w, i)))
            .collect();
        men.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        let (i, starts) = men[0];
        let (j, behind) = men[men.len() - 1];
        if starts <= 0.0 || behind > 0.0 {
            continue;
        }
        // A little short of room for him.
        let hit = |w: &World, i: usize| {
            trades::trade_cost(w, w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap(), d).buyer
        };
        let cap = money::price_cap(w.year);
        let owed = hit(&w, i).max(hit(&w, j));
        room(&mut w, seller, 0.2);
        room(&mut w, buyer, -0.01);
        if trades::room_after(&w, d, buyer, &[], &[i]) > -0.02 * cap && owed < 0.05 * cap {
            asked += 1;
            assert!(!trades::cap_fits(&w, d, buyer, seller, j), "room for a man who wouldn't start");
            if trades::cap_fits(&w, d, buyer, seller, i) {
                // The deal is made on that room, and the books hold it.
                let before = pro::payroll(&w, buyer, w.year + 1);
                let pk = pro::bargain::Package::default();
                trades::execute(&mut w, d, buyer, seller, i, &pk, trades::Window::Offseason, &[]);
                assert!(pro::cap_room(&w, buyer, w.year) >= -1.0, "over the cap after it");
                assert!(pro::payroll(&w, buyer, w.year + 1) > before, "nothing went into next year");
                found += 1;
            }
            // With next year's books full it has nowhere to find it.
            room(&mut w, buyer, -0.01);
            next_year_full(&mut w, buyer);
            let other = men[1].0;
            full += u32::from(!trades::cap_fits(&w, d, buyer, seller, other));
        }
    }
    assert!(found > 3 && full > 3, "{asked} asked, {found} found room, {full} had none with next year full");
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

/// Man `i` in the last year of a deal at `now` this season.
fn last_year(w: &mut World, t: usize, i: usize, now: f64) {
    let year = w.year;
    let mut k = money::build(t, money::Kind::Veteran, year - 1, &money::Terms::flat(2, now));
    k.years[0].proration = 0.0;
    w.people[i].pro.as_mut().unwrap().contract = Some(k);
}

fn extension(w: &World, t: usize, share: f64) -> market::Offer {
    let apy = money::price_cap(w.year) * share;
    market::Offer { team: t, apy, years: 4, gtd: 0.45, start: true, help: 0.0, front: false, low: false }
}

#[test]
fn an_extension_counts_from_the_day_it_is_signed() {
    let mut w = world();
    let (t, _) = two(&w);
    let year = w.year;
    let (i, _) = hit_at(&w, t, 0);
    let cap = money::price_cap(year);
    last_year(&mut w, t, i, 0.02 * cap);
    let o = extension(&w, t, 0.06);
    let k = market::extension_deal(&w, i, &o).unwrap();
    // What he gets is the deal's: his old season and four new years.
    assert!((k.apy() - o.apy).abs() < 1.0, "the yearly average is the new money's: {:.0}", k.apy());
    let from = |f: fn(&money::Year) -> f64| k.years.iter().filter(|y| y.year >= year).map(f).sum::<f64>();
    let all = from(money::Year::cap_hit);
    assert!((all - 0.02 * cap - k.total()).abs() < 1.0, "every dollar counts once");
    assert!((all - from(money::Year::cash)).abs() < 1.0, "and is paid once");
    // The bonus is paid today and counts from today, a share a year for five.
    let row = |y: i32| k.year(y).unwrap();
    assert!(row(year).bonus_paid > k.signing_bonus && k.signing_bonus > 0.5 * o.apy);
    for y in year..year + 5 {
        assert!((row(y).proration - row(year).bonus_paid / 5.0).abs() < 1.0, "{y}: {:.0}", row(y).proration);
    }
    // The real year of signing: about a third of the yearly average on the
    // cap, about a year's pay in cash.
    let hit = row(year).cap_hit() / o.apy;
    assert!((0.22..0.45).contains(&hit), "{hit:.2} of the yearly average this year");
    let paid = row(year).cash() / o.apy;
    assert!((0.75..1.35).contains(&paid), "{paid:.2} of it paid");
    assert!(k.cap_hit(year + 1) < k.cap_hit(year + 3), "the later years carry more");
    // A club with room to spare counts the bonus at once, for clean years after.
    let front = market::extension_deal(&w, i, &market::Offer { front: true, ..o }).unwrap();
    assert_eq!(front.cap_hit(year), front.year(year).unwrap().cash());
    assert!(front.years.iter().all(|y| y.year <= year || y.proration == 0.0));
    // Signed, he is on that deal.
    let (old, d) = (pro::payroll(&w, t, year), w.today);
    let adds = market::extension_adds(&w, i, &o, year);
    market::extend(&mut w, i, &o, d);
    assert!((w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap().cap_hit(year) - k.cap_hit(year)).abs() < 1.0);
    assert!(adds < 0.0 || pro::payroll(&w, t, year) > old);
}

#[test]
fn an_extension_needs_this_year_s_room_too() {
    let mut w = world();
    let (t, _) = two(&w);
    let year = w.year;
    let (i, _) = hit_at(&w, t, 0);
    // A man on next to nothing: whatever he signs for adds to this year.
    last_year(&mut w, t, i, money::minimum(year, 3));
    let o = extension(&w, t, 0.08);
    let adds = market::extension_adds(&w, i, &o, year);
    assert!(adds > 0.1 * o.apy, "adds {adds:.0}");
    room(&mut w, t, 0.001);
    let d = w.today;
    market::extend_talk(&mut w, d, true, t, i);
    assert!(pro::cap_room(&w, t, year) >= -1.0, "over by {}", -pro::cap_room(&w, t, year));
    // A dear last year turned into bonus frees room instead.
    last_year(&mut w, t, i, 0.08 * money::price_cap(year));
    assert!(market::extension_adds(&w, i, &o, year) < 0.0);
}

#[test]
fn a_club_short_of_room_writes_an_option_bonus_into_an_extension() {
    let mut w = world();
    let (t, _) = two(&w);
    let year = w.year;
    let (i, _) = hit_at(&w, t, 0);
    last_year(&mut w, t, i, 0.01 * money::price_cap(year));
    let o = extension(&w, t, 0.08);
    let low = market::Offer { low: true, ..o };
    let (plain, k) = (market::extension_deal(&w, i, &o).unwrap(), market::extension_deal(&w, i, &low).unwrap());
    assert_eq!((plain.option_bonus, k.option_bonus), (None, Some(year + 1)));
    // The same money, less of it counted this year and next.
    assert!((k.apy() - plain.apy()).abs() < 1.0);
    let share = |k: &money::Contract, y: i32| k.cap_hit(y) / o.apy;
    assert!(share(&k, year) < share(&plain, year), "{:.2}", share(&k, year));
    assert!((0.25..0.5).contains(&share(&k, year + 1)), "{:.2} next year", share(&k, year + 1));
    assert!(share(&plain, year + 1) > 0.75, "{:.2} without one", share(&plain, year + 1));
    // Every dollar still counts once, whichever way the years are read.
    let all = |k: &money::Contract| k.years.iter().filter(|y| y.year >= year).map(|y| k.cap_hit(y.year)).sum::<f64>();
    assert!((all(&k) - all(&plain)).abs() < 1.0);
    let out = k.laid_out();
    for y in &k.years {
        assert!((k.cap_hit(y.year) - out.cap_hit(y.year)).abs() < 1.0, "{} reads another number once paid", y.year);
    }
    // Traded before it is paid, it goes with him: the club he leaves keeps
    // only the bonus it has paid.
    let paid: f64 = k.years.iter().map(|y| y.proration).sum();
    assert!((trades::kept_bonus(&k, year, false).0 - paid).abs() < 1.0);
    // The new league year opens: it is paid and counted by the club he is on.
    let d = w.today;
    market::extend(&mut w, i, &low, d);
    let c = w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap();
    let before = c.cap_hit(year + 1);
    c.exercise(year + 1);
    assert_eq!(c.option_bonus, None);
    assert!((c.cap_hit(year + 1) - before).abs() < 1.0);
    assert!(c.year(year + 1).unwrap().bonus_paid > 0.4 * o.apy);
}
