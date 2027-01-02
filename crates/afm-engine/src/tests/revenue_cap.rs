//! The House settlement's revenue-sharing cap, one store for the world
//! (`ChangeState::revenue_cap`): the settlement's real figures, its resets
//! every three years off the world's own books, and a ruling on the cap
//! that reaches every school's money, with the college sports law off and
//! on.

use crate::calendar::{Change, ChangeState, Date};
use crate::same::Same;
use crate::world::data::Division;
use crate::world::finance::{self, Book, college as fin};
use crate::world::{World, WorldOptions, ncaa, sports_act};

fn empty() -> World {
    World::empty(WorldOptions { scale: 0.002, ..Default::default() })
}

fn power_four(w: &World) -> usize {
    w.programs.iter().position(|p| p.division == Division::FBS && p.power_four()).expect("a Power 4 school")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0
}

#[test]
fn the_settlements_own_figures_and_its_four_percent() {
    let c = ChangeState::default();
    assert_eq!(c.revenue_cap(2024), None, "no cap before the House settlement");
    assert!(near(c.revenue_cap(2025).unwrap(), 20.5e6));
    assert!(near(c.revenue_cap(2026).unwrap(), 21.58e6));
    assert!(near(c.revenue_cap(2027).unwrap(), 21.58e6 * 1.04));
    // A reset the books could not read keeps the 4%.
    assert!(near(c.revenue_cap(2030).unwrap(), 21.58e6 * 1.04f64.same_powi(4)));
    assert!(ncaa::cap_reset(2028) && ncaa::cap_reset(2031) && ncaa::cap_reset(2034));
    assert!(!ncaa::cap_reset(2026) && !ncaa::cap_reset(2027) && !ncaa::cap_reset(2029));
    // A kept reset sets its season, and the next two rise 4% from it.
    let mut r = ChangeState::default();
    r.keep_reset(2028, 25.0e6);
    assert!(near(r.revenue_cap(2027).unwrap(), 21.58e6 * 1.04));
    assert!(near(r.revenue_cap(2028).unwrap(), 25.0e6));
    assert!(near(r.revenue_cap(2030).unwrap(), 25.0e6 * 1.04f64.same_powi(2)));
    assert!(near(r.revenue_cap(2031).unwrap(), 25.0e6 * 1.04f64.same_powi(3)));
    // The rule book reads the same store.
    assert_eq!(r.rules(2028).revenue_sharing, r.revenue_cap(2028));
}

#[test]
fn a_ruling_holds_from_the_next_money_year_and_never_goes_back() {
    let mut c = ChangeState::default();
    let mut rng = crate::rng::Rng::new(1u32);
    let mut season = 2027;
    while c.revenue_rulings.is_empty() {
        c.college_year(season, &mut rng);
        season += 1;
        assert!(season < 2300, "a ruling comes in time");
    }
    let (from, f) = c.revenue_rulings[0];
    assert_eq!(from, season, "the ruling rolled in {} holds from the next year", season - 1);
    let plain = ChangeState::default();
    assert_eq!(c.revenue_cap(from - 1), plain.revenue_cap(from - 1), "a ruling never changes a year gone by");
    assert!(near(c.revenue_cap(from).unwrap(), plain.revenue_cap(from).unwrap() * f));
    assert_eq!(c.rules(from).revenue_sharing, c.revenue_cap(from));
}

#[test]
fn a_file_from_before_reads_its_old_ruling_from_its_season() {
    let mut c = ChangeState { revenue_factor: 1.2, ..ChangeState::default() };
    c.applied.push(crate::calendar::rules::AppliedChange {
        change: Change::RevenueCap,
        season: 2029,
        detail: "x1.20".into(),
    });
    let plain = ChangeState::default();
    assert_eq!(c.revenue_cap(2028), plain.revenue_cap(2028));
    assert!(near(c.revenue_cap(2029).unwrap(), plain.revenue_cap(2029).unwrap() * 1.2));
}

#[test]
fn a_reset_reads_the_power_four_books_against_the_first_caps() {
    let mut w = empty();
    finance::ensure(&mut w);
    for (p, d) in w.finance.college.iter_mut().enumerate() {
        d.years.clear();
        let mut old = Book::new(ncaa::CAP_BASE_BOOKS);
        let mut new = Book::new(2026);
        let base = 80.0e6 + p as f32 * 1.0e6;
        old.l[fin::CONFERENCE] = base;
        new.l[fin::CONFERENCE] = base * 1.25;
        // Gifts and the university's support are no Pool Revenue.
        new.l[fin::GIFTS] = 500.0e6;
        new.l[fin::SUPPORT] = 500.0e6;
        d.years.push(old);
        d.years.push(new);
    }
    fin::cap_resets(&mut w, 2028, 2028);
    let cap = w.changes.revenue_cap(2028).unwrap();
    assert!((cap / (ncaa::CAP_FIRST * 1.25) - 1.0).abs() < 1e-4, "{cap}");
    // Kept once: a second read changes nothing.
    w.finance.college.iter_mut().for_each(|d| d.years.iter_mut().for_each(|b| b.l[fin::CONFERENCE] *= 2.0));
    fin::cap_resets(&mut w, 2028, 2028);
    assert!(near(w.changes.revenue_cap(2028).unwrap(), cap));
}

#[test]
fn every_schools_money_reads_the_worlds_cap_with_the_law_off_and_on() {
    let mut w = empty();
    let j = power_four(&w);
    let plain = ChangeState::default();
    w.changes.revenue_rulings.push((2028, 1.2));
    let prog = &w.programs[j];
    let share = ncaa::revenue_share(prog, 2028, 0.0, &w.changes);
    assert!(near(share, ncaa::FOOTBALL_SHARE * 1.2 * plain.revenue_cap(2028).unwrap()));
    assert!(near(ncaa::revenue_share(prog, 2027, 0.0, &w.changes), ncaa::revenue_share(prog, 2027, 0.0, &plain)));
    // A Group of 5 school's room under the cap grows with it.
    let g =
        w.programs.iter().position(|p| p.division == Division::FBS && !p.power_four() && !ncaa::opted_out(p)).unwrap();
    assert!(ncaa::share_room(&w.programs[g], 2028, &w.changes) > ncaa::share_room(&w.programs[g], 2028, &plain));
    // The books' revenue-sharing line.
    assert!(near(w.changes.revenue_cap(2028).unwrap(), 1.2 * plain.revenue_cap(2028).unwrap()));
    // The law off (signed long after): no fund. On: the law's own fixed
    // limit, whatever the world's cap does.
    let rich = 5.0e9;
    w.act_signed = Some(Date::ymd(2099, 1, 1));
    assert_eq!(sports_act::department_fund(&w, &w.programs[j], 2028, rich), 0.0);
    w.act_signed = Some(Date::ymd(2027, 1, 1));
    let fund = sports_act::department_fund(&w, &w.programs[j], 2028, rich);
    assert!((fund / 22.5e6 - 1.0).abs() < 1e-9, "{fund}");
}

/// The Group of 5's and the FCS's shares grow with college money, as the
/// Power 4's cap does.
#[test]
fn every_levels_share_grows_with_the_years() {
    let w = empty();
    let g5 = w.programs.iter().find(|p| p.division == Division::FBS && !p.power_four() && !ncaa::service_academy(p));
    let share = |year: i32| ncaa::revenue_share(g5.expect("a Group of 5 school"), year, 29.0e6, &Default::default());
    assert!((1.0e6..1.1e6).contains(&share(2026)), "{}", share(2026));
    assert!(share(2034) > 1.3 * share(2026), "{} to {}", share(2026), share(2034));
}
