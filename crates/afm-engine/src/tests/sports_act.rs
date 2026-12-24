//! The Protect College Sports Act (`world::sports_act`): nothing moves
//! until it is signed; then one free transfer, a season sat after each
//! later one with the law's exceptions, a retention fund for the men a
//! school has, and third-party deals under the cap from 2028.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::world::data::Division;
use crate::world::front_office::college as desk;
use crate::world::{Stage, World, ncaa, nil_bid, recruiting, sports_act, staff, stay_read};

/// Your scholarship FBS program and a junior on its roster.
fn junior() -> (World, usize, usize) {
    let mut w = seat("scholarship");
    let j = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(20);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(j);
    p.path.push(j);
    p.class_of = year - 2;
    p.college_seasons = 2;
    p.last_role = Some(PlayingTime::Backup);
    p.cal.lean = 0.18;
    p.cal.lean_events = vec![(w.today, "a backup at fall camp", 0.18)];
    w.programs[j].roster.push(i);
    // Your own arrival is a head coach change, which frees everyone.
    w.programs[j].hc_changed = i32::MIN;
    (w, j, i)
}

fn sign(w: &mut World) {
    w.act_signed = Some(w.today);
}

#[test]
fn nothing_is_in_force_until_the_day_it_is_signed() {
    assert!(sports_act::SIGNED.is_none(), "signed: set its date in the docs and in this test");
    let (mut w, j, i) = junior();
    w.people[i].roads.act_transfers = 3;
    let before = (w.programs[j].collective.budget, w.programs[j].collective.school);
    sports_act::settle(&mut w, 2028);
    assert_eq!(before, (w.programs[j].collective.budget, w.programs[j].collective.school));
    assert!(!recruiting::sits_there(&w, &w.people[i], Division::FBS, true));
    sports_act::moved(&mut w, i, Division::FBS);
    assert_eq!(w.people[i].roads.act_transfers, 3, "a move before the law never counts");
    assert_eq!(sports_act::newcomer_budget(&w, j).to_bits(), before.0.to_bits());
    // The day before it is signed is still the old rules.
    w.act_signed = Some(w.today.add(1));
    assert!(!sports_act::in_force(&w));
    assert!(!recruiting::sits_there(&w, &w.people[i], Division::FBS, true));
}

#[test]
fn the_first_move_is_free_and_the_next_sits_a_season() {
    let (mut w, j, i) = junior();
    // Two schools before the law: a clean slate.
    w.people[i].path = vec![j + 1, j + 2, j];
    sign(&mut w);
    let sits = |w: &World, to| recruiting::sits_there(w, &w.people[i], to, true);
    assert!(!sits(&w, Division::FBS));
    sports_act::moved(&mut w, i, Division::FCS);
    assert!(sits(&w, Division::FBS) && sits(&w, Division::FCS));
    // The law holds Division I alone.
    assert!(!sits(&w, Division::D2) && !sits(&w, Division::JUCO));
}

#[test]
fn a_graduate_a_lost_head_coach_and_a_junior_college_man_never_sit() {
    let (mut w, j, i) = junior();
    sign(&mut w);
    w.people[i].roads.act_transfers = 1;
    let sits = |w: &World| recruiting::sits_there(w, &w.people[i], Division::FBS, true);
    assert!(sits(&w));
    w.people[i].cal.graduated = true;
    assert!(!sits(&w), "a graduate");
    w.people[i].cal.graduated = false;
    w.programs[j].hc_changed = staff::cycle_year(&w);
    assert!(!sits(&w), "his head coach left");
    // The coach's exit carried him: his free move isn't touched.
    sports_act::moved(&mut w, i, Division::FBS);
    assert_eq!(w.people[i].roads.act_transfers, 1);
    w.programs[j].hc_changed = i32::MIN;
    let juco = w.programs.iter().position(|p| p.division == Division::JUCO).unwrap();
    w.people[i].college = Some(juco);
    assert!(!sits(&w), "from a junior college");
    sports_act::moved(&mut w, i, Division::FBS);
    assert_eq!(w.people[i].roads.act_transfers, 1, "a junior college move doesn't count");
}

#[test]
fn a_man_who_would_sit_mostly_stays() {
    let (mut w, _, i) = junior();
    sign(&mut w);
    // Something on his mind: a man behind good players with nothing else to
    // weigh has no parts, and `read` stops there, before the law.
    w.people[i].mood = -0.5;
    let label = staff::cycle_year(&w);
    let read = |w: &World| -> Vec<(&'static str, f64)> { stay_read::read(w, &stay_read::Ctx::new(w, label), i) };
    let free = read(&w);
    assert!(free.iter().all(|x| x.0 != stay_read::WOULD_SIT));
    w.people[i].roads.act_transfers = 1;
    let held = read(&w);
    let f = held.iter().find(|x| x.0 == stay_read::WOULD_SIT).expect("he weighs the season he'd sit").1;
    assert!(f < 0.5);
    let product = |v: &[(&'static str, f64)]| v.iter().map(|x| x.1).product::<f64>();
    assert!((product(&held) / product(&free) - f).abs() < 1e-6, "the rest of his read is the same");
}

/// A Power 4 program that shares the House cap, its money for `year`.
fn power(w: &mut World, year: i32, third: f64) -> usize {
    let j = (0..w.programs.len())
        .find(|&j| {
            let p = &w.programs[j];
            p.division == Division::FBS && p.power_four() && ncaa::shares_revenue(p, year)
        })
        .unwrap();
    let share = ncaa::revenue_share(&w.programs[j], year, 0.0, &w.changes);
    let c = &mut w.programs[j].collective;
    (c.school, c.budget, c.retention) = (share, share + third, 0.0);
    j
}

#[test]
fn the_fund_opens_when_signed_and_deals_count_from_2028() {
    let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..Default::default() });
    w.today = Date::ymd(2027, 1, 4);
    let j = power(&mut w, 2026, 20.0e6);
    let share = w.programs[j].collective.school;
    w.act_signed = Some(Date::ymd(2027, 1, 4));
    sports_act::day(&mut w);
    let c = w.programs[j].collective.clone();
    assert!(c.retention > 1.0e6 && c.retention <= 0.75 * 22.5e6 + 1.0, "{c:?}");
    assert!((c.school - share - c.retention).abs() < 1.0, "the fund is the school's own money");
    assert!((c.budget - c.school - 20.0e6).abs() < 1.0, "a booster's money is untouched in 2027");
    // Loading the file again changes nothing.
    sports_act::after_load(&mut w);
    assert_eq!(c.budget.to_bits(), w.programs[j].collective.budget.to_bits());
    // A Group of 5 school shares a small part of the cap: nothing moves.
    assert!(w.programs.iter().all(|p| p.power_four() || p.collective.retention == 0.0));

    // January 1, 2028: everything outside the fund fits football's part of
    // the cap, the fund holds its limit, and the rest is gone.
    w.today = Date::ymd(2028, 1, 1);
    sports_act::day(&mut w);
    let d = w.programs[j].collective.clone();
    let cap = ncaa::FOOTBALL_SHARE * ncaa::revenue_cap(&w.changes, 2028).unwrap();
    let limit = ncaa::FOOTBALL_SHARE * 22.5e6 * 1.04f64.powi(2);
    assert!((d.budget - d.retention - cap).abs() < 1.0, "{d:?}");
    assert!(d.retention > c.retention && d.retention <= limit + 1.0);
    assert!(d.budget < c.budget && d.school <= d.budget && d.school >= d.retention);
    // A gift past the cap goes to the fund while it has room, never past.
    w.programs[j].collective.budget += 50.0e6;
    sports_act::gift(&mut w, j);
    let e = &w.programs[j].collective;
    assert!((e.budget - cap - limit).abs() < 1.0, "{e:?}");
}

#[test]
fn a_school_under_the_cap_keeps_its_money() {
    let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..Default::default() });
    w.today = Date::ymd(2028, 2, 10);
    let j = power(&mut w, 2028, 0.0);
    let before = w.programs[j].collective.budget;
    w.act_signed = Some(Date::ymd(2027, 1, 4));
    sports_act::settle(&mut w, 2028);
    let c = &w.programs[j].collective;
    assert!((c.budget - before - c.retention).abs() < 1.0, "only the fund comes on top");
}

#[test]
fn newcomers_never_take_more_than_the_money_outside_the_fund() {
    let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..Default::default() });
    w.today = Date::ymd(2028, 2, 10);
    let j = power(&mut w, 2028, 20.0e6);
    w.act_signed = Some(Date::ymd(2027, 1, 4));
    sports_act::settle(&mut w, 2028);
    let c = w.programs[j].collective.clone();
    let level = nil_bid::level(&w.programs[j]);
    w.nil_book.new_share[level] = 0.2;
    assert_eq!(sports_act::newcomer_budget(&w, j), c.budget, "far from the limit nothing changes");
    w.nil_book.new_share[level] = 0.9;
    assert!((0.9 * sports_act::newcomer_budget(&w, j) - (c.budget - c.retention)).abs() < 1.0);
}

#[test]
fn your_desk_keeps_the_fund_for_the_men_you_had() {
    let (mut w, j, i) = junior();
    // A February with revenue sharing: the coming July's deals.
    w.today = Date::ymd(2026, 2, 10);
    w.people[i].class_of = 2024;
    let c = &mut w.programs[j].collective;
    (c.budget, c.school, c.retention) = (30.0e6, 20.0e6, 0.0);
    let id = w.people[i].player.id;
    // Everything on the roster at nothing, so the pots are clean.
    desk::clear_deals(&mut w).unwrap();
    let b = desk::budget(&w, j);
    assert_eq!(b.for_new.to_bits(), b.left.to_bits(), "without the law one number");
    w.programs[j].collective.retention = 8.0e6;
    let b = desk::budget(&w, j);
    assert!((b.left - b.for_new - 8.0e6).abs() < 1.0, "{b:?}");
    assert!(b.fits(15.0e6) && !b.fits_new(15.0e6));
    assert!(b.short_new().contains("retention fund"));
    // A man you had draws on the fund first: newcomers keep their room
    // until the whole pot is short.
    desk::put_deal(&mut w, id, Some(8.0e6), None).expect("the fund pays him");
    let b = desk::budget(&w, j);
    assert!((b.for_new - (b.yours - 8.0e6)).abs() < 1.0, "{b:?}");
    // A man who came after the season can't be paid from it.
    w.people[i].cal.nil_role = Some((PlayingTime::Backup, 0.0));
    let b = desk::budget(&w, j);
    assert!((b.for_new - (b.yours - 16.0e6)).abs() < 1.0, "{b:?}");
    assert!(desk::put_deal(&mut w, id, Some(b.yours - 1.0e6), None).unwrap_err().contains("retention fund"));
}
