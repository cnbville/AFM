//! NFL pay goes out as it is earned (`pro::pay`): week by week in season,
//! bonuses on their days, on the career, the season's row and the club's
//! cash at once, and what a man was paid stays on the cap of the club that
//! paid it when he is cut, traded or signed up.

use crate::attributes::Attributes;
use crate::calendar::Date;
use crate::world::pro::{self, DeadWhy, Status, market, money, pay, release, trades};
use crate::world::{World, WorldOptions};

fn world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    // Clean books: only what the test signs is paid or charged.
    for c in w.clubs.iter_mut() {
        c.dead.clear();
        c.cash.clear();
        c.carryover += 400.0e6;
    }
    w
}

/// The Tuesday after week `n` (0: before the first game).
fn after_week(w: &World, n: usize) -> Date {
    if n == 0 { w.dates.nfl_weeks[0].add(-5) } else { w.dates.nfl_weeks[n - 1].add(2) }
}

/// A man on a club's 53 with a row for the season and a fresh deal.
fn man(w: &mut World, k: usize, terms: &money::Terms) -> (usize, usize) {
    let t = (0..w.clubs.len()).find(|&t| w.clubs[t].roster.len() > 20).unwrap();
    let year = w.year;
    let i = w.clubs[t].roster[k];
    let c = w.people[i].pro.as_mut().unwrap();
    c.status = Status::Roster;
    c.seasons.clear();
    c.other.clear();
    (c.earnings, c.early) = (0.0, None);
    c.credited = 6;
    c.accrued = 6;
    c.contract = Some(money::build(t, money::Kind::Veteran, year, terms));
    c.season_mut(year);
    (t, i)
}

fn row(w: &World, i: usize) -> f64 {
    let c = w.people[i].pro.as_ref().unwrap();
    c.seasons.iter().find(|s| s.year == w.year).map_or(0.0, |s| s.pay)
}

fn earned(w: &World, i: usize) -> f64 {
    w.people[i].pro.as_ref().unwrap().earnings
}

fn cash(w: &World, t: usize) -> f64 {
    w.clubs[t].cash.iter().filter(|x| x.0 == w.year).map(|x| x.1).sum()
}

#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1.0, "{a:.2} is not {b:.2}");
}

fn deal(w: &World, i: usize) -> &money::Contract {
    w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap()
}

#[test]
fn salary_goes_out_week_by_week() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(2, 18.0e6));
    let n = w.dates.nfl_weeks.len();
    assert_eq!(n, 18);
    let d = after_week(&w, 0);
    pay::settle(&mut w, i, d);
    near(earned(&w, i), 0.0);
    for k in 1..=n {
        let d = after_week(&w, k);
        pay::settle(&mut w, i, d);
        // Twice in a morning pays once.
        pay::settle(&mut w, i, d);
        near(earned(&w, i), k as f64 * 1.0e6);
    }
    near(row(&w, i), 18.0e6);
    near(cash(&w, t), 18.0e6);
    // His cap number is the same as it was.
    near(deal(&w, i).cap_hit(w.year), 18.0e6);
}

#[test]
fn bonuses_are_paid_on_their_days() {
    let mut w = world();
    let terms = money::Terms {
        bonus_share: 0.5,
        roster_share: 0.1,
        workout_share: 0.1,
        per_game_share: 0.17,
        ..money::Terms::flat(1, 20.0e6)
    };
    let (_, i) = man(&mut w, 0, &terms);
    let year = w.year;
    // The signing bonus at once.
    pay::settle(&mut w, i, Date::ymd(year, 3, 14));
    near(earned(&w, i), 10.0e6);
    // The roster bonus on the fifth day of the league year.
    pay::settle(&mut w, i, money::vest_day(year));
    near(earned(&w, i), 11.0e6);
    // The workout bonus after the June minicamp.
    let june = w.dates.minicamp.1;
    pay::settle(&mut w, i, june);
    near(earned(&w, i), 11.0e6);
    pay::settle(&mut w, i, june.add(1));
    near(earned(&w, i), 12.0e6);
    // Half the season, dressed for four games of it.
    w.options.engine_from = Some(year);
    w.people[i].pro.as_mut().unwrap().season_mut(year).games = 4;
    let d = after_week(&w, 9);
    pay::settle(&mut w, i, d);
    near(earned(&w, i), 12.0e6 + 6.3e6 / 2.0 + 1.7e6 * 4.0 / 17.0);
}

#[test]
fn a_bonus_before_his_season_lands_on_its_row() {
    let mut w = world();
    let (_, i) = man(&mut w, 0, &money::Terms { bonus_share: 0.5, ..money::Terms::flat(1, 20.0e6) });
    let year = w.year;
    w.people[i].pro.as_mut().unwrap().seasons.clear();
    pay::settle(&mut w, i, Date::ymd(year, 3, 14));
    let c = w.people[i].pro.as_mut().unwrap();
    assert!(c.seasons.is_empty(), "no season yet");
    near(c.earnings, 10.0e6);
    near(c.season_mut(year).pay, 10.0e6);
    assert!(c.early.is_none());
}

#[test]
fn a_man_cut_in_season_keeps_his_checks_and_so_does_the_cap() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(1, 18.0e6));
    // Too young for termination pay (below).
    w.people[i].pro.as_mut().unwrap().credited = 3;
    let year = w.year;
    let id = w.people[i].player.id;
    let d = after_week(&w, 5);
    pro::release_with(&mut w, i, d, "a test", false, false, DeadWhy::Released);
    near(earned(&w, i), 5.0e6);
    near(row(&w, i), 5.0e6);
    near(cash(&w, t), 5.0e6);
    let dead: f64 = w.clubs[t].dead.iter().filter(|x| x.player == id && x.year == year).map(|x| x.amount).sum();
    near(dead, 5.0e6);
    // Nothing was guaranteed: he is owed no more.
    assert!(w.clubs[t].owes.is_empty());
    let end = after_week(&w, 18);
    pay::day(&mut w, end);
    near(earned(&w, i), 5.0e6);
}

#[test]
fn guaranteed_salary_is_still_paid_after_a_cut() {
    let mut w = world();
    // One year at $18M, half of it guaranteed: the first nine checks.
    let (t, i) = man(&mut w, 0, &money::Terms { base_guarantee: 0.5, ..money::Terms::flat(1, 18.0e6) });
    w.people[i].pro.as_mut().unwrap().credited = 3;
    let year = w.year;
    let id = w.people[i].player.id;
    let d = after_week(&w, 5);
    pro::release_with(&mut w, i, d, "a test", false, false, DeadWhy::Released);
    near(earned(&w, i), 5.0e6);
    let dead: f64 = w.clubs[t].dead.iter().filter(|x| x.player == id && x.year == year).map(|x| x.amount).sum();
    near(dead, 9.0e6);
    let d = after_week(&w, 6);
    pay::day(&mut w, d);
    near(earned(&w, i), 5.0e6 + 4.0e6 / 13.0);
    let d = after_week(&w, 18);
    pay::day(&mut w, d);
    near(earned(&w, i), 9.0e6);
    near(row(&w, i), 9.0e6);
    assert!(w.clubs[t].owes.is_empty());
}

#[test]
fn a_waived_man_splits_his_year_between_two_clubs() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms { base_guarantee: 0.5, ..money::Terms::flat(1, 1.8e6) });
    w.people[i].pro.as_mut().unwrap().credited = 1;
    let year = w.year;
    let id = w.people[i].player.id;
    let d = after_week(&w, 5);
    pro::release_with(&mut w, i, d, "a test", false, true, DeadWhy::Released);
    assert!(w.people[i].pro.as_ref().unwrap().on_waivers);
    let dead = |w: &World| -> f64 {
        w.clubs[t].dead.iter().filter(|x| x.player == id && x.year == year).map(|x| x.amount).sum()
    };
    near(dead(&w), 0.5e6);
    // The wire carries the rest of the year, and what is left guaranteed.
    near(deal(&w, i).cap_hit(year), 1.3e6);
    near(deal(&w, i).guaranteed_left(year, d), 0.4e6);
    // His price a year is still the whole year's.
    near(deal(&w, i).apy(), 1.8e6);
    // Another club takes him: it pays only the weeks to come.
    let to = (0..w.clubs.len()).rev().find(|&x| x != t && w.clubs[x].roster.len() > 20).unwrap();
    let c = w.people[i].pro.as_mut().unwrap();
    (c.on_waivers, c.team, c.status) = (false, Some(to), Status::Roster);
    c.contract.as_mut().unwrap().team = to;
    w.clubs[to].roster.push(i);
    let end = after_week(&w, 18);
    pay::settle(&mut w, i, end);
    near(earned(&w, i), 1.8e6);
    near(cash(&w, t), 0.5e6);
    near(cash(&w, to), 1.3e6);
    near(dead(&w), 0.5e6);
}

#[test]
fn a_man_who_clears_waivers_is_owed_his_guarantee() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms { base_guarantee: 0.5, ..money::Terms::flat(1, 1.8e6) });
    let c = w.people[i].pro.as_mut().unwrap();
    c.credited = 1;
    // Nobody would claim him.
    w.people[i].player.attributes = Attributes::filled(1.0);
    let d = after_week(&w, 5);
    pro::release_with(&mut w, i, d, "a test", false, true, DeadWhy::Released);
    market::claims(&mut w, d);
    assert!(w.people[i].pro.as_ref().unwrap().contract.is_none(), "he cleared");
    let end = after_week(&w, 18);
    pay::day(&mut w, end);
    near(earned(&w, i), 0.9e6);
    let id = w.people[i].player.id;
    let dead: f64 = w.clubs[t].dead.iter().filter(|x| x.player == id).map(|x| x.amount).sum();
    near(dead, 0.9e6);
}

#[test]
fn a_man_signed_in_season_costs_the_weeks_left() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(1, 1.8e6));
    let year = w.year;
    w.clubs[t].roster.retain(|&x| x != i);
    let c = w.people[i].pro.as_mut().unwrap();
    (c.team, c.status, c.contract) = (None, Status::FreeAgent, None);
    let d = after_week(&w, 12);
    pro::sign(&mut w, i, t, d, 1.8e6, 1, money::Kind::Minimum);
    near(deal(&w, i).cap_hit(year), 0.6e6);
    near(deal(&w, i).apy(), 1.8e6);
    let end = after_week(&w, 18);
    pay::settle(&mut w, i, end);
    near(earned(&w, i), 0.6e6);
}

#[test]
fn a_second_trade_in_a_year_charges_each_club_what_it_paid() {
    let mut w = world();
    let (a, i) = man(&mut w, 0, &money::Terms::flat(1, 18.0e6));
    let year = w.year;
    let id = w.people[i].player.id;
    let others: Vec<usize> = (0..w.clubs.len()).filter(|&x| x != a && w.clubs[x].roster.len() > 20).collect();
    let (b, c) = (others[0], others[1]);
    let kept = |w: &World, t: usize| -> f64 {
        w.clubs[t].dead.iter().filter(|x| x.player == id && x.year == year).map(|x| x.amount).sum()
    };
    let d = after_week(&w, 3);
    trades::keep_paid(&mut w, i, a, d);
    pro::transfer(&mut w, i, b, "traded");
    near(kept(&w, a), 3.0e6);
    near(deal(&w, i).cap_hit(year), 15.0e6);
    let d = after_week(&w, 8);
    near(trades::left_to_pay(deal(&w, i), year, trades::paid_share(&w, after_week(&w, 3))), 15.0e6);
    trades::keep_paid(&mut w, i, b, d);
    pro::transfer(&mut w, i, c, "traded");
    near(kept(&w, b), 5.0e6);
    near(deal(&w, i).cap_hit(year), 10.0e6);
    let end = after_week(&w, 18);
    pay::settle(&mut w, i, end);
    near(earned(&w, i), 18.0e6);
    near(row(&w, i), 18.0e6);
    near(cash(&w, a), 3.0e6);
    near(cash(&w, b), 5.0e6);
    near(cash(&w, c), 10.0e6);
}

#[test]
fn a_restructure_in_season_turns_only_the_pay_to_come() {
    let mut w = world();
    let (_, i) = man(&mut w, 0, &money::Terms::flat(3, 18.0e6));
    let year = w.year;
    let d = after_week(&w, 9);
    pay::settle(&mut w, i, d);
    let k = w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap();
    money::restructure(k, year, 1.8e6, 0);
    // Nine paid, half the minimum kept: 8.1M turned into a bonus.
    near(k.year(year).unwrap().base, 9.9e6);
    pay::settle(&mut w, i, d.add(1));
    near(earned(&w, i), 9.0e6 + 8.1e6);
    let end = after_week(&w, 18);
    pay::settle(&mut w, i, end);
    near(earned(&w, i), 18.0e6);
}

#[test]
fn fines_and_suspensions_cost_real_dollars() {
    let mut w = world();
    let (_, i) = man(&mut w, 0, &money::Terms::flat(2, 18.0e6));
    let year = w.year;
    let d = after_week(&w, 5);
    pay::settle(&mut w, i, d);
    w.people[i].pro.as_mut().unwrap().fined(year, 50_000.0);
    near(earned(&w, i), 5.0e6 - 50_000.0);
    near(row(&w, i), 5.0e6 - 50_000.0);
    // Four games out: four checks gone, two back on appeal.
    pay::sit_unpaid(&mut w, i, 4, d);
    near(deal(&w, i).cap_hit(year), 14.0e6);
    w.people[i].pro.as_mut().unwrap().undock(year, 2);
    near(deal(&w, i).cap_hit(year), 16.0e6);
    let end = after_week(&w, 18);
    pay::settle(&mut w, i, end);
    near(earned(&w, i), 16.0e6 - 50_000.0);
    // Late in the year the rest of a ban is next year's.
    let (_, j) = man(&mut w, 1, &money::Terms::flat(2, 18.0e6));
    let d = after_week(&w, 16);
    pay::sit_unpaid(&mut w, j, 4, d);
    near(deal(&w, j).cap_hit(year), 16.0e6);
    near(deal(&w, j).cap_hit(year + 1), 16.0e6);
}

#[test]
fn earned_incentives_reach_the_player() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms { incentives: 2.0e6, ..money::Terms::flat(1, 18.0e6) });
    let year = w.year;
    let end = after_week(&w, 18);
    pay::settle(&mut w, i, end);
    w.people[i].pro.as_mut().unwrap().season_mut(year).starts = 15;
    market::settle_incentives(&mut w);
    near(earned(&w, i), 20.0e6);
    near(row(&w, i), 20.0e6);
    let id = w.people[i].player.id;
    let next: f64 = w.clubs[t].dead.iter().filter(|x| x.player == id && x.year == year + 1).map(|x| x.amount).sum();
    near(next, 2.0e6);
}

#[test]
fn an_old_file_is_paid_up_on_its_first_morning() {
    let mut w = world();
    let year = w.year;
    // Three men as the old books had them after week 9: one all year, one
    // signed for the last four weeks at a year's pay, and one whose career
    // had parted from his seasons.
    let (_, a) = man(&mut w, 0, &money::Terms::flat(2, 18.0e6));
    w.people[a].pro.as_mut().unwrap().season_mut(year).full_pay_weeks = 9;
    let (_, b) = man(&mut w, 1, &money::Terms::flat(1, 1.8e6));
    w.people[b].pro.as_mut().unwrap().season_mut(year).full_pay_weeks = 4;
    let (_, c) = man(&mut w, 2, &money::Terms::flat(1, 18.0e6));
    let p = w.people[c].pro.as_mut().unwrap();
    p.season_mut(year).full_pay_weeks = 9;
    p.seasons.insert(0, pro::ProSeason { year: year - 1, pay: 5.0e6, ..Default::default() });
    p.earnings = 4.0e6;
    w.today = after_week(&w, 9);
    pay::after_load(&mut w);
    near(earned(&w, c), 5.0e6);
    // Signed after week 5: thirteen checks of $100,000.
    near(deal(&w, b).cap_hit(year), 1.3e6);
    let d = w.today;
    pay::day(&mut w, d);
    near(earned(&w, a), 9.0e6);
    near(earned(&w, b), 0.4e6);
    near(earned(&w, c), 14.0e6);
    // Loading again changes nothing.
    pay::after_load(&mut w);
    pay::day(&mut w, d);
    near(earned(&w, a), 9.0e6);
    near(earned(&w, b), 0.4e6);
    assert!(pay::parted(&w).is_empty(), "{:?}", pay::parted(&w).first());
}

// --- What a club owes a man it cuts (`pro::release`) --------------------------------------------

fn cut(w: &mut World, i: usize, d: Date) {
    pro::release_with(w, i, d, "a test", false, false, DeadWhy::Released);
}

/// Only this man draws pay, so a club's cash is what it paid him.
fn alone(w: &mut World, i: usize) {
    for (j, p) in w.people.iter_mut().enumerate() {
        if let Some(c) = p.pro.as_mut().filter(|_| j != i) {
            c.contract = None;
        }
    }
}

/// Club `t`'s dead money on him this year, by why.
fn dead_on(w: &World, t: usize, i: usize, why: DeadWhy) -> f64 {
    let id = w.people[i].player.id;
    w.clubs[t].dead.iter().filter(|x| x.player == id && x.year == w.year && x.why == why).map(|x| x.amount).sum()
}

fn all_dead_on(w: &World, t: usize, i: usize) -> f64 {
    let id = w.people[i].player.id;
    w.clubs[t].dead.iter().filter(|x| x.player == id && x.year == w.year).map(|x| x.amount).sum()
}

/// Puts him on another club's 53 on a deal signed on day `d`.
fn signs(w: &mut World, i: usize, old: usize, d: Date, apy: f64) -> usize {
    let to = (0..w.clubs.len()).rev().find(|&x| x != old && w.clubs[x].roster.len() > 20).unwrap();
    pro::sign(w, i, to, d, apy, 1, money::Kind::Minimum);
    to
}

/// Four seasons in the league, cut after week 5: the thirteen checks left
/// are owed, on the cap that day and in his pocket after the season, and
/// his next club's pay doesn't come off them.
#[test]
fn a_veteran_cut_in_season_is_owed_the_rest_of_his_salary() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(1, 18.0e6));
    alone(&mut w, i);
    let d = after_week(&w, 5);
    pay::settle(&mut w, i, d);
    let told = release::if_cut(&w, i, d, true).unwrap();
    near(told.termination, 13.0e6);
    near(told.saves, 0.0);
    cut(&mut w, i, d);
    near(all_dead_on(&w, t, i), told.now);
    near(dead_on(&w, t, i, DeadWhy::Termination), 13.0e6);
    near(earned(&w, i), 5.0e6);
    let next = after_week(&w, 6);
    let to = signs(&mut w, i, t, next, 1.8e6);
    for n in 7..=18 {
        let d = after_week(&w, n);
        pay::day(&mut w, d);
    }
    // Twelve weeks at the new club, and nothing yet from the old one.
    near(earned(&w, i), 5.0e6 + 1.2e6);
    release::claim_day(&mut w);
    near(earned(&w, i), 5.0e6 + 1.2e6 + 13.0e6);
    near(row(&w, i), earned(&w, i));
    near(cash(&w, t), 18.0e6);
    near(cash(&w, to), 1.2e6);
    near(all_dead_on(&w, t, i), 18.0e6);
    assert!(w.clubs[t].owes.is_empty());
    let c = w.people[i].pro.as_ref().unwrap();
    assert_eq!(c.claims.len(), 1);
    near(c.claims[0].weeks as f64, 13.0);
}

/// His guarantee and his termination pay together are his salary once.
#[test]
fn a_guarantee_and_termination_pay_dont_pay_twice() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms { base_guarantee: 0.5, ..money::Terms::flat(1, 18.0e6) });
    let d = after_week(&w, 5);
    cut(&mut w, i, d);
    near(all_dead_on(&w, t, i), 18.0e6);
    near(dead_on(&w, t, i, DeadWhy::Termination), 9.0e6);
    let d = after_week(&w, 18);
    pay::day(&mut w, d);
    near(earned(&w, i), 9.0e6);
    release::claim_day(&mut w);
    near(earned(&w, i), 18.0e6);
}

#[test]
fn who_termination_pay_leaves_out() {
    let mut w = world();
    let year = w.year;
    let (_, i) = man(&mut w, 0, &money::Terms::flat(1, 18.0e6));
    let (before, d) = (after_week(&w, 0), after_week(&w, 5));
    // Before the first game, but it will be owed once he plays there.
    let told = release::if_cut(&w, i, before, true).unwrap();
    near(told.termination, 0.0);
    near(told.locks, 18.0e6);
    let owed = |w: &World| release::termination(w, i, d);
    assert!(owed(&w) > 1.0);
    let mut but = |f: &dyn Fn(&mut pro::ProCareer)| {
        let keep = w.people[i].pro.clone();
        f(w.people[i].pro.as_mut().unwrap());
        let x = owed(&w);
        w.people[i].pro = keep;
        x
    };
    near(but(&|c| c.credited = 3), 0.0);
    near(but(&|c| c.contract.as_mut().unwrap().kind = money::Kind::PracticeSquad), 0.0);
    // All season on a reserve list; a man hurt after he had played is owed.
    let reserve = |full: u32, ir: u32| {
        move |c: &mut pro::ProCareer| {
            c.status = Status::Reserve;
            let s = c.season_mut(year);
            (s.full_pay_weeks, s.ir_weeks) = (full, ir);
        }
    };
    near(but(&reserve(5, 5)), 0.0);
    assert!(but(&reserve(5, 2)) > 1.0);
    // Once in a career; from 2020 one more after a small claim, in a later
    // season.
    let claim = |y: i32, weeks: f32| release::Claim { year: y, club: 0, amount: 1.0, weeks };
    near(but(&|c| c.claims = vec![claim(year - 1, 13.0)]), 0.0);
    assert!(but(&|c| c.claims = vec![claim(year - 1, 6.0)]) > 1.0);
    near(but(&|c| c.claims = vec![claim(year, 2.0)]), 0.0);
    near(but(&|c| c.claims = vec![claim(year - 2, 2.0), claim(year - 1, 2.0)]), 0.0);
}

/// Signed after week 1, he is covered for the first 35% of what he signed
/// for, or two weeks; to 2019 25%, or one week.
#[test]
fn a_man_signed_in_season_has_a_part_of_it_covered() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(1, 1.8e6));
    let d = after_week(&w, 0);
    cut(&mut w, i, d);
    let next = after_week(&w, 1);
    let to = signs(&mut w, i, t, next, 1.8e6);
    near(deal(&w, i).cap_hit(w.year), 1.7e6);
    let at = |w: &mut World, n: usize| {
        let d = after_week(w, n);
        pay::settle(w, i, d);
        release::termination(w, i, d)
    };
    near(at(&mut w, 2), 0.35 * 1.7e6 - 0.1e6);
    // Past the first 35%: two weeks, at no more than the minimum for seven
    // seasons.
    let least = money::minimum(w.year, 7) / 18.0;
    assert!(least < 0.1e6);
    near(at(&mut w, 10), 2.0 * least);
    // One week left: no more than that week.
    near(at(&mut w, 17), 0.1e6);
    let d = after_week(&w, 17);
    cut(&mut w, i, d);
    near(dead_on(&w, to, i, DeadWhy::Termination), 0.1e6);
    assert_eq!(release::late_cover(2019), (0.25, 1));
    // From 2020 a small first claim doesn't use his right up, so he makes it.
    release::claim_day(&mut w);
    near(dead_on(&w, to, i, DeadWhy::Termination), 0.1e6);
    assert_eq!(w.people[i].pro.as_ref().unwrap().claims.len(), 1);
}

/// A second small claim would be his last, so he lets a week's money go,
/// and the club gets the room back.
#[test]
fn a_claim_not_worth_his_right_gives_the_room_back() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(1, 18.0e6));
    let year = w.year;
    w.people[i].pro.as_mut().unwrap().claims =
        vec![release::Claim { year: year - 1, club: t, amount: 1.0e6, weeks: 3.0 }];
    let d = after_week(&w, 17);
    cut(&mut w, i, d);
    near(dead_on(&w, t, i, DeadWhy::Termination), 1.0e6);
    release::claim_day(&mut w);
    near(dead_on(&w, t, i, DeadWhy::Termination), 0.0);
    near(earned(&w, i), 17.0e6);
    assert_eq!(w.people[i].pro.as_ref().unwrap().claims.len(), 1);
}

/// Cut twice in a season he claims from one club, the bigger one; signed
/// back by the club that cut him at the same pay with no check missed, he
/// is owed nothing.
#[test]
fn one_club_a_season_and_none_when_he_comes_back() {
    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(1, 18.0e6));
    let d = after_week(&w, 5);
    cut(&mut w, i, d);
    let to = signs(&mut w, i, t, d, 1.8e6);
    let d = after_week(&w, 8);
    near(release::if_cut(&w, i, d, true).unwrap().termination, 0.0);
    cut(&mut w, i, d);
    near(dead_on(&w, to, i, DeadWhy::Termination), 0.0);
    near(dead_on(&w, t, i, DeadWhy::Termination), 13.0e6);

    let mut w = world();
    let (t, i) = man(&mut w, 0, &money::Terms::flat(1, 1.8e6));
    let d = after_week(&w, 5);
    cut(&mut w, i, d);
    near(dead_on(&w, t, i, DeadWhy::Termination), 1.3e6);
    pro::sign(&mut w, i, t, d.add(1), 1.8e6, 1, money::Kind::Minimum);
    pay::day(&mut w, d.add(2));
    near(dead_on(&w, t, i, DeadWhy::Termination), 0.0);
    let end = after_week(&w, 18);
    pay::day(&mut w, end);
    release::claim_day(&mut w);
    near(earned(&w, i), 1.8e6);
}

/// A rookie cut with guaranteed salary left: with offset language his next
/// club's pay comes off what the old club owes, in cash and on its cap.
#[test]
fn an_offset_takes_his_next_clubs_pay_off_the_guarantee() {
    for offsets in [true, false] {
        let mut w = world();
        let (t, i) = man(&mut w, 0, &money::Terms { base_guarantee: 1.0, ..money::Terms::flat(1, 3.6e6) });
        alone(&mut w, i);
        let c = w.people[i].pro.as_mut().unwrap();
        c.credited = 1;
        c.contract.as_mut().unwrap().offsets = offsets;
        let d = after_week(&w, 5);
        cut(&mut w, i, d);
        near(all_dead_on(&w, t, i), 3.6e6);
        let next = after_week(&w, 6);
        let to = signs(&mut w, i, t, next, 1.8e6);
        for n in 6..=18 {
            let d = after_week(&w, n);
            pay::day(&mut w, d);
        }
        // Twelve weeks at $100,000 from the new club.
        let off = if offsets { 1.2e6 } else { 0.0 };
        near(cash(&w, to), 1.2e6);
        near(cash(&w, t), 3.6e6 - off);
        near(earned(&w, i), 4.8e6 - off);
        near(row(&w, i), earned(&w, i));
        near(dead_on(&w, t, i, DeadWhy::Offset), -off);
        near(all_dead_on(&w, t, i), 3.6e6 - off);
        assert!(w.clubs[t].owes.is_empty());
    }
}

/// Files from before the rule have none of its fields.
#[test]
fn an_old_row_of_owed_money_still_loads() {
    #[derive(serde::Serialize)]
    struct Old {
        player: u32,
        year: i32,
        amount: f64,
        checks: u8,
    }
    let old = Old { player: 7, year: 2037, amount: 1.0e6, checks: 5 };
    let mut file = Vec::new();
    rmp_serde::encode::write_named(&mut file, &old).unwrap();
    let now: pay::Owed = crate::save::from_bytes(&file).unwrap();
    assert!(!now.offsets && now.credit == 0.0 && now.term.is_none());
}

/// A club making room in season lets a young man go before a veteran who
/// plays a little worse and would be owed his year, and waits until after
/// the first game with a veteran off the street.
#[test]
fn clubs_weigh_what_a_veteran_is_owed() {
    let mut w = world();
    let year = w.year;
    let low = money::minimum(year, 7);
    let (_, i) = man(&mut w, 0, &money::Terms::flat(1, low));
    let c = |n: usize, w: &mut World| {
        let d = after_week(w, n);
        pay::settle(w, i, d);
        release::costs(w, i, d)
    };
    near(c(0, &mut w), 0.0);
    let (early, late) = (c(4, &mut w), c(16, &mut w));
    assert!(early > 0.4 && early <= release::MOST_POINTS, "{early}");
    assert!(late > 0.0 && late < 0.2, "{late}");
    w.people[i].pro.as_mut().unwrap().credited = 2;
    near(c(16, &mut w), 0.0);
    w.people[i].pro.as_mut().unwrap().credited = 6;
    assert!(release::waits(&w, i, after_week(&w, 0)));
    assert!(!release::waits(&w, i, after_week(&w, 1)));
}
