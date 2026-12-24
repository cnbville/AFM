//! A player with no eligibility left is off next July's payroll (Cain
//! 2026-12-12: "players with no elgiiblties NIL should immediately taken of
//! the books in order to be used for new recruits"; "or at least i shouldnt
//! be punished for setting it to 0"): his deal holds no room in your
//! budget, he has no going rate, and a $0 for him draws no answer.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::world::front_office::college as desk;
use crate::world::{Stage, World};

/// Your only two players: one with seasons left, one about to be out.
fn two_men() -> (World, usize, usize) {
    let mut w = seat("scholarship");
    let j = w.seat.and_then(|s| s.program).unwrap();
    super::rosters::clear(&mut w, j);
    w.add_class_aged(19);
    let year = w.year;
    let fresh: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    for &i in &fresh {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Starter);
        w.programs[j].roster.push(i);
    }
    w.set_sandbox_switch(crate::world::sandbox::Switch::NilBudget, true);
    desk::fill_deals(&mut w);
    for &i in &fresh {
        let id = w.people[i].player.id;
        let coll = crate::world::ncaa::two_pots(w.today).then_some(100_000.0);
        desk::set_deal(&mut w, id, Some(200_000.0), coll).unwrap();
    }
    w.set_sandbox_switch(crate::world::sandbox::Switch::NilBudget, false);
    (w, fresh[0], fresh[1])
}

/// His last season counted: every season his division gives him used.
fn spend(w: &mut World, i: usize) {
    let year = w.year;
    let q = &mut w.people[i];
    q.class_of = year - 5;
    q.college_seasons = 5;
}

#[test]
fn a_man_out_of_eligibility_frees_his_money_the_day_his_last_season_counts() {
    let (mut w, stays, done) = two_men();
    let j = w.seat.and_then(|s| s.program).unwrap();
    let (sid, did) = (w.people[stays].player.id, w.people[done].player.id);
    let before = desk::budget(&w, j);
    assert!(desk::on_payroll(&w, &w.people[done], j));
    spend(&mut w, done);
    assert!(!desk::on_payroll(&w, &w.people[done], j) && desk::off_payroll(&w, &w.people[done], j));
    assert!(desk::on_payroll(&w, &w.people[stays], j));

    // His room is free at once, before anything drops the stored deal.
    let after = desk::budget(&w, j);
    assert!((before.roster - after.roster - 200_000.0).abs() < 1.0, "{} -> {}", before.roster, after.roster);
    assert!((after.left - before.left - 200_000.0).abs() < 1.0, "{} -> {}", before.left, after.left);
    let two = crate::world::ncaa::two_pots(w.today);
    assert!(!two || after.coll_roster < before.coll_roster, "{} -> {}", before.coll_roster, after.coll_roster);
    let (school, coll) = desk::deals_now(&w, j).unwrap();
    assert!(!school.contains_key(&did) && !coll.contains_key(&did));
    assert!(school.contains_key(&sid));
    assert_eq!(desk::deal_now(&w, did), None);
    assert!(!desk::next_year_pay(&w, j).contains_key(&did));

    // No going rate, so nothing reads a $0 as a lowball or an underpaid man.
    assert!(desk::usual_deals(&w, j).iter().all(|x| x.0 != did));
    assert!(desk::market_price(&w, done).is_none());

    // A $0 is taken with no answer; any other number is refused.
    let reactions = w.front_office.college.reactions.len();
    let text = desk::set_deal(&mut w, did, Some(0.0), two.then_some(0.0)).unwrap();
    assert!(text.contains("no eligibility left"), "{text}");
    assert_eq!(w.front_office.college.reactions.len(), reactions, "no answer to a $0");
    assert!(desk::set_deal(&mut w, did, Some(50_000.0), None).is_err());

    // The stored deals are gone; the other man's stand.
    desk::fill_deals(&mut w);
    assert_eq!(desk::deal_of(&w, did), None);
    assert_eq!(desk::deal_of(&w, sid), Some((200_000.0, if two { 100_000.0 } else { 0.0 })));
}

#[test]
fn the_nil_desks_years_left_never_counts_a_man_off_the_payroll() {
    // Between fall camp and January 2 a last-season senior's season is
    // played but not yet counted (`count_pending`): the desk's "Yrs left"
    // (`payroll_seasons`) reads it as used, as the payroll does, so he is
    // never off the payroll with a year left.
    let (mut w, stays, done) = two_men();
    let j = w.seat.and_then(|s| s.program).unwrap();
    w.today = w.dates.fall_camp;
    let div = w.programs[j].division;
    let allowed = crate::world::eligibility::seasons_allowed(w.year + 1, div);
    w.people[done].class_of = w.year - 4;
    w.people[done].college_seasons = allowed - 1;
    w.people[done].cal.count_pending = true;
    w.people[stays].class_of = w.year - 1;
    w.people[stays].college_seasons = 1;
    w.people[stays].cal.count_pending = true;
    assert_eq!(desk::payroll_seasons(&w, &w.people[done], j), 0);
    assert!(desk::off_payroll(&w, &w.people[done], j));
    assert_eq!(desk::payroll_seasons(&w, &w.people[stays], j), allowed - 2);
    assert!(desk::on_payroll(&w, &w.people[stays], j));
    // After January 2 counts it, the same men read the same.
    for i in [done, stays] {
        w.people[i].cal.count_pending = false;
        w.people[i].college_seasons += 1;
    }
    assert_eq!(desk::payroll_seasons(&w, &w.people[done], j), 0);
    assert_eq!(desk::payroll_seasons(&w, &w.people[stays], j), allowed - 2);
}

#[test]
fn a_man_in_his_last_season_is_off_next_julys_payroll_from_july_1() {
    // Cain 2026-12-20: a player in his confirmed last season doesn't count
    // against next year's NIL after July 1 of his final year. Before, the
    // payroll turned at fall camp, so from July 1 to camp he still held
    // next July's room.
    let (mut w, stays, done) = two_men();
    let j = w.seat.and_then(|s| s.program).unwrap();
    let did = w.people[done].player.id;
    let div = w.programs[j].division;
    let allowed = crate::world::eligibility::seasons_allowed(w.year + 1, div);
    // Going into his last season: his five-year clock ends with it, every
    // season he may play but this one used, none pending until fall camp,
    // no redshirt left under the old rules.
    let last = crate::world::eligibility::seasons_allowed(w.year, div).min(allowed) - 1;
    for (i, used, class) in [(done, last, w.year - 4), (stays, 1, w.year - 1)] {
        let q = &mut w.people[i];
        q.college_seasons = used;
        q.class_of = class;
        q.cal.count_pending = false;
        q.redshirt_used = true;
    }
    w.played = 0;

    // Until this July's payday he is paid for the season he plays.
    w.today = w.dates.money_year.add(-1);
    assert!(desk::on_payroll(&w, &w.people[done], j));
    w.today = w.dates.money_year;
    assert!(desk::on_payroll(&w, &w.people[done], j), "the payday itself pays his last season");
    let before = desk::budget(&w, j);

    // The day after, next July's payday pays a season he won't play.
    w.today = w.dates.money_year.add(1);
    assert!(w.today < w.dates.fall_camp);
    assert_eq!(desk::payroll_seasons(&w, &w.people[done], j), 0);
    assert!(desk::off_payroll(&w, &w.people[done], j));
    assert_eq!(desk::payroll_seasons(&w, &w.people[stays], j), allowed - 2);
    assert!(desk::on_payroll(&w, &w.people[stays], j));
    let after = desk::budget(&w, j);
    assert!((before.roster - after.roster - 200_000.0).abs() < 1.0, "{} -> {}", before.roster, after.roster);
    assert!(!desk::next_year_pay(&w, j).contains_key(&did));

    // At fall camp the engine counts his season and reads the same.
    w.today = w.dates.fall_camp;
    w.people[done].cal.count_pending = true;
    w.people[stays].cal.count_pending = true;
    assert_eq!(desk::payroll_seasons(&w, &w.people[done], j), 0);
    assert_eq!(desk::payroll_seasons(&w, &w.people[stays], j), allowed - 2);

    // Under the old rules a man with his redshirt still to use keeps his
    // room until camp settles whether this season counts.
    w.today = w.dates.money_year.add(1);
    w.people[done].cal.count_pending = false;
    if !crate::world::eligibility::five_in_five(w.year, div) && w.people[done].class_of + 4 > w.year {
        w.people[done].redshirt_used = false;
        assert!(desk::on_payroll(&w, &w.people[done], j));
    }
}

#[test]
fn no_money_promise_to_a_man_with_no_payday_left() {
    // The school pays him at the next July payday (`Fact::SchoolPay`): a
    // man of yours off that payroll gets no such promise (`catalogue::fits`).
    use crate::world::folk::Team;
    use crate::world::folk::parts::{Ctx, catalogue, catalogue::Fact};
    use crate::world::folk::talks::PromiseTo;
    let (mut w, stays, done) = two_men();
    let j = w.seat.and_then(|s| s.program).unwrap();
    let team = Team::College(j);
    let ctx = |w: &World, i: usize| Ctx { to: PromiseTo::Player(w.people[i].player.id), family: false };
    assert!(catalogue::fits(&w, &ctx(&w, done), team, Fact::SchoolPay));
    spend(&mut w, done);
    assert!(!catalogue::fits(&w, &ctx(&w, done), team, Fact::SchoolPay));
    assert!(catalogue::fits(&w, &ctx(&w, stays), team, Fact::SchoolPay));
}
