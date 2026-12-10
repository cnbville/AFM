//! GAPS, "NFL clubs never change owners" (logic lane L1): owners are people
//! with an age and a family, clubs pass to heirs, estates and buyers at the
//! real rates, the owner you talk to is the owner on the books, and a new
//! owner reads the men he found as not his own.

use crate::calendar::Date;
use crate::world::folk::{Team, boss};
use crate::world::pro::owners::{self, Came, Kin, Next, Why};
use crate::world::{World, WorldOptions};

fn world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    crate::world::finance::ensure(&mut w);
    w
}

#[test]
fn every_owner_has_an_age_and_the_packers_none() {
    let w = world();
    assert!(w.finance.nfl.len() >= 32);
    for (t, c) in w.finance.nfl.iter().enumerate() {
        let age = w.year - c.owner_born;
        assert!((48..=76).contains(&age), "club {t}'s owner is {age}");
        if t == owners::PACKERS {
            assert_eq!(c.owner_came, Came::Elected);
            assert!(c.heir.is_none(), "the Packers have shareholders, not heirs");
        } else {
            assert_eq!(c.owner_came, Came::Held);
        }
        // The owner you talk to is the owner on the books.
        assert_eq!(boss::boss(&w, Team::Nfl(t)).name, c.owner_name);
    }
    let heirs = w.finance.nfl.iter().filter(|c| c.heir.is_some()).count();
    assert!((14..=30).contains(&heirs), "{heirs} heirs in the building");
}

#[test]
fn an_heir_takes_over_and_keeps_the_staff_a_buyer_does_not() {
    let mut w = world();
    let year = w.year;
    // Club 0: a family heir with no wish to run things himself.
    w.finance.nfl[0].heir = Some(Kin { name: "Clark Doe".into(), she: false, born: year - 40, spouse: false });
    w.clubs[0].office.owner.trust = 0.8;
    let before = w.calendar.all().count();
    owners::take_over(&mut w, 0, Next::Heir, Why::Died);
    let c = &w.finance.nfl[0];
    assert_eq!(c.owner_name, "Clark Doe");
    assert_eq!((c.owner_came, c.owner_since, c.owner_born), (Came::Inherited, year, year - 40));
    assert_eq!(boss::boss(&w, Team::Nfl(0)).name, "Clark Doe", "the boss is the new owner");
    assert!(w.calendar.all().count() > before, "the death is news");
    let m = w.clubs[0].office.owner.meddling;
    let trust = w.clubs[0].office.owner.trust;
    assert!((trust - (0.8 + m * (owners::INHERITED_TRUST - 0.8))).abs() < 1e-9, "trust {trust} at meddling {m}");

    // Club 1: no heir, so an estate, then a buyer.
    w.finance.nfl[1].heir = None;
    w.clubs[1].office.owner.trust = 0.7;
    owners::take_over(&mut w, 1, Next::Estate, Why::Died);
    assert_eq!(w.finance.nfl[1].owner_came, Came::Estate);
    assert_eq!(w.clubs[1].office.owner.trust, 0.7, "a trustee keeps the GM where he stood");
    assert_eq!(owners::not_his(&w, 1, year, year), 0.0, "a trustee sweeps no one");
    owners::take_over(&mut w, 1, Next::Buyer, Why::EstateSale);
    assert_eq!(w.finance.nfl[1].owner_came, Came::Bought);
    assert!((w.clubs[1].office.owner.trust - owners::INHERITED_TRUST).abs() < 1e-9);
    // He did not hire the coach he found, for his first two seasons only;
    // a coach he hires next is his.
    assert_eq!(owners::not_his(&w, 1, year, year), 1.0);
    assert_eq!(owners::not_his(&w, 1, year + 1, year - 3), 1.0);
    assert_eq!(owners::not_his(&w, 1, year + 2, year - 3), 0.0);
    assert_eq!(owners::not_his(&w, 1, year + 1, year + 1), 0.0);
}

#[test]
fn the_packers_board_elects_a_president_at_the_age_limit() {
    let mut w = world();
    let t = owners::PACKERS;
    let old = w.finance.nfl[t].owner_name.clone();
    w.finance.nfl[t].owner_born = w.year - owners::PACKERS_RETIRE + 1;
    owners::packers_board(&mut w);
    assert_eq!(w.finance.nfl[t].owner_name, old, "under the limit he stays");
    w.finance.nfl[t].owner_born = w.year - owners::PACKERS_RETIRE;
    owners::packers_board(&mut w);
    let c = &w.finance.nfl[t];
    assert_ne!(c.owner_name, old);
    assert_eq!(c.owner_came, Came::Elected);
    assert!(c.heir.is_none());
}

/// A century of owners' lives on the 32 clubs, day by day and May by May:
/// sales and family successions a year near the real 1995-2025 record
/// (about 0.5 of each).
#[test]
fn clubs_change_hands_at_the_real_rates() {
    let mut w = world();
    let first = w.year;
    let years = 100;
    let mut sales = 0;
    let mut family = 0;
    let mut deaths = 0;
    for y in first..first + years {
        w.year = y;
        let came: Vec<(Came, i32, String)> =
            w.finance.nfl.iter().map(|c| (c.owner_came, c.owner_since, c.owner_name.clone())).collect();
        let mut d = Date::ymd(y, 2, 15);
        while d < Date::ymd(y + 1, 2, 15) {
            w.today = d;
            owners::day(&mut w, d);
            if d == Date::nth_weekday(y, 5, crate::calendar::Weekday::Tue, 3) {
                owners::meeting(&mut w);
            }
            d = d.add(1);
        }
        for (t, c) in w.finance.nfl.iter().enumerate().take(32) {
            if c.owner_name == came[t].2 && c.owner_since == came[t].1 {
                continue;
            }
            match c.owner_came {
                Came::Bought => sales += 1,
                Came::Inherited => family += 1,
                Came::Estate => deaths += 1,
                _ => {}
            }
        }
    }
    let (s, f) = (sales as f64 / years as f64, family as f64 / years as f64);
    let died = w.calendar.all().filter(|e| e.text.contains(" dies at ")).count();
    let ages: Vec<i32> = w.finance.nfl.iter().map(|c| w.year - c.owner_born).collect();
    eprintln!(
        "a year: {s:.2} sales, {f:.2} family successions, {:.2} estates; {died} deaths kept in the calendar; ages now {ages:?}",
        deaths as f64 / years as f64
    );
    assert!((0.3..=0.8).contains(&s), "{s} sales a year (real about 0.5)");
    assert!((0.3..=0.9).contains(&f), "{f} family successions a year (real about 0.55)");
    let d = died as f64 / years as f64;
    assert!((0.45..=0.95).contains(&d), "{d} owners die a year (real about 0.7)");
}
