//! National recruiting NR13: signs of growth in Find recruits. Each high
//! school season's line keeps his roster listing at no memory cost, the
//! listing nearest a year ago is the newest at least half a year old, and
//! growth reads against the median boy his age.

use crate::body::{age_now, body_at, body_now, typical_growth};
use crate::calendar::Date;
use crate::player::{ProspectOptions, generate_prospect};
use crate::rng::Rng;
use crate::world::hs_year::HsLine;
use crate::world::scouting::file::{YEAR_AGO_DAYS, listed, listing_day, pack_listing, unpack_listing, year_ago_line};

#[test]
fn a_roster_listing_costs_no_memory_and_packs_whole() {
    // The listing sits in the line's own padding: the line is the 52 bytes
    // it was before NR13.
    assert_eq!(std::mem::size_of::<HsLine>(), 52);
    for (ht, wt) in [(60.0, 120.0), (70.0, 185.0), (78.0, 312.0), (84.0, 410.0)] {
        assert_eq!(unpack_listing(pack_listing(ht, wt)), Some((ht, wt)));
    }
    assert_eq!(unpack_listing(0), None, "a line from before NR13 has no listing");
}

#[test]
fn a_year_ago_is_the_newest_roster_at_least_half_a_year_old() {
    let seasons = [2023, 2024, 2025];
    // In the fall, last season's roster (about ten months back).
    assert_eq!(year_ago_line(&seasons, Date::ymd(2026, 10, 1)), Some(2));
    // Just after this season's line is filed, still last season's.
    assert_eq!(year_ago_line(&[2023, 2024, 2025, 2026], Date::ymd(2026, 12, 20)), Some(2));
    // In spring, the season before last until the last one is half a year old.
    assert_eq!(year_ago_line(&[2023, 2024, 2025, 2026], Date::ymd(2027, 4, 1)), Some(2));
    assert_eq!(year_ago_line(&[2023, 2024, 2025, 2026], Date::ymd(2027, 6, 2)), Some(3));
    // A freshman's only roster, a month old, is no year ago.
    assert_eq!(year_ago_line(&[2026], Date::ymd(2027, 1, 5)), None);
    assert!(listing_day(2026).0 + YEAR_AGO_DAYS <= Date::ymd(2027, 6, 2).0);
}

#[test]
fn growth_reads_against_the_median_boy() {
    // The CDC median boy: about 2.2 in from 14 to 15, 1.5 from 15 to 16,
    // 1.0 from 16 to 17, a quarter from 17 to 18.
    for (a, b, want) in [(14.0, 15.0, 2.2), (15.0, 16.0, 1.5), (16.0, 17.0, 1.0), (17.0, 18.0, 0.25)] {
        let g = typical_growth(a, b);
        assert!((g - want).abs() < 0.1, "{a} to {b}: {g:.2}");
    }
    // His body today is his body at today's age, and a year back he was
    // shorter, never taller.
    let mut rng = Rng::new("nr13-growth");
    for _ in 0..200 {
        let p = generate_prospect(&mut rng, ProspectOptions::default());
        let now = body_now(&p);
        assert_eq!(body_at(&p, age_now(&p)).height, now.height);
        assert!(body_at(&p, age_now(&p) - 1.0).height <= now.height);
        let (ht, wt) = listed(&p);
        // Rounded from a quarter inch to an inch and a quarter over him.
        assert!(ht >= now.height - 0.25 && ht <= now.height + 1.75, "a listing runs tall: {ht} for {:.2}", now.height);
        assert!(wt >= now.weight + 2.5, "and heavy: {wt} for {:.1}", now.weight);
    }
}
