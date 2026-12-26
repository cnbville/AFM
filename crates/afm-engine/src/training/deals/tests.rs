//! What a contract does to a man's own work, by who he is.

use super::*;
use crate::tests::legacy;
use crate::training::hours::{self, Cause, Life};
use crate::training::offseason::own_effort;
use crate::training::rules::Tier;
use crate::world::pro::money::{Terms, build};

/// Work ethic, professionalism, greed and ambition; the rest as `p` has it.
fn made(p: &mut Personality, [work, habits, greed, ambition]: [f64; 4]) {
    p.work_ethic = work;
    p.traits.set(Trait::Professionalism, habits);
    p.traits.set(Trait::Greed, greed);
    p.traits.set(Trait::Ambition, ambition);
}

const WORKER: [f64; 4] = [16.0, 15.0, 9.0, 11.0];
const PAID: [f64; 4] = [7.0, 8.0, 17.0, 11.0];

fn deal(kind: Kind, start: i32, years: u32, share: f64) -> Contract {
    build(0, kind, start, &Terms::flat(years, crate::world::pro::money::price_cap(start) * share))
}

/// The same deal takes nothing from the man who works because he loves it
/// and a lot from the one who worked to get paid, in both kinds of career.
#[test]
fn the_same_deal_moves_two_men_by_who_they_are() {
    let mut w = legacy::seat("nfl");
    let i = w.training_team().unwrap().roster[0];
    let (y, d) = (w.year, w.today);
    let mut read = |makeup, k: Option<Contract>| {
        let p = &mut w.people[i];
        made(&mut p.player.personality, makeup);
        p.pro.as_mut().unwrap().contract = k;
        let own = hours::read(p, Tier::Pro, (y, d), Life::default());
        (own.hours(), own_effort(p, y, d), own.parts[Cause::Contract as usize])
    };
    // Three years left on an old deal, beside a fresh one.
    let old = || Some(deal(Kind::Veteran, y - 2, 6, 0.06));
    let new = || Some(deal(Kind::Veteran, y, 4, 0.06));
    assert_eq!(read(WORKER, old()), read(WORKER, new()));
    let (before, after) = (read(PAID, old()), read(PAID, new()));
    assert_eq!(before.2, 0.0);
    assert!((0.65..0.85).contains(&(after.0 / before.0)), "{before:?} {after:?}");
    assert!((0.7..0.95).contains(&(after.1 / before.1)), "{before:?} {after:?}");
    // The last year brings it back the other way, void years or not.
    let mut last = deal(Kind::Veteran, y - 3, 4, 0.06);
    let plain = read(PAID, Some(last.clone()));
    last.years.push(crate::world::pro::money::Year { year: y + 1, void: true, ..Default::default() });
    assert_eq!(read(PAID, Some(last)), plain);
    assert!(plain.0 > before.0 && plain.1 > before.1);
    // And his page says who he is behind it.
    assert!(words(&w.people[i].player.personality, false).contains("the money"));
}

/// The dip is there for the first season on the new money and wears off over
/// the year after it. A year's deal, a small one and a rookie's never bring
/// it.
#[test]
fn a_big_deal_is_fresh_for_a_season_and_wears_off_in_the_next() {
    let on = |k: &Contract, y, m, d| Now::of(Some(k), y, Date::ymd(y + i32::from(m < 3), m, d));
    let k = deal(Kind::Veteran, 2026, 4, 0.06);
    assert_eq!(on(&k, 2026, 3, 20), Now { fresh: 1.0, last: false });
    assert_eq!(on(&k, 2026, 12, 20).fresh, 1.0);
    let half = on(&k, 2027, 9, 10).fresh;
    assert!((0.45..0.6).contains(&half), "{half}");
    assert_eq!(on(&k, 2028, 9, 10), Now::default());
    assert_eq!(on(&k, 2029, 9, 10), Now { fresh: 0.0, last: true });
    // An extension signed in September starts next year; he has it today.
    assert_eq!(on(&deal(Kind::Extension, 2027, 4, 0.06), 2026, 9, 10).fresh, 1.0);
    for k in [
        deal(Kind::Franchise, 2026, 1, 0.09),
        deal(Kind::Veteran, 2026, 1, 0.06),
        deal(Kind::Veteran, 2026, 3, 0.02),
        deal(Kind::Rookie, 2026, 4, 0.04),
    ] {
        assert_eq!(on(&k, 2026, 9, 10).fresh, 0.0, "{:?}", k.kind);
    }
}

/// One point of any trait never tips a man over: every read is a smooth
/// curve, and each pulls its own way.
#[test]
fn no_trait_tips_a_man_over() {
    let mut p = legacy::seat("nfl").people[0].player.personality.clone();
    let mut read = |m| {
        made(&mut p, m);
        [after_a_big_deal(&p), in_a_contract_year(&p), lost_season(&p) / 10.0]
    };
    for t in 0..4 {
        for v in 1..20 {
            let at = |v: i32| std::array::from_fn(|k| if k == t { f64::from(v) } else { 10.0 });
            let (a, b) = (read(at(v)), read(at(v + 1)));
            for k in 0..3 {
                assert!((a[k] - b[k]).abs() < 0.07, "trait {t} at {v}: {a:?} {b:?}");
            }
        }
    }
    let (worker, paid) = (read(WORKER), read(PAID));
    assert_eq!(worker[0], 0.0);
    assert!(paid[0] < -0.25 && paid[1] > worker[1] && paid[2] > 2.0 * worker[2]);
}
