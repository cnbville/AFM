//! The program's bar lane PB2: goodwill, heat and the firing read.

use crate::same::Same;
use crate::world::bar::{self, Rung};
use crate::world::data::Division;
use crate::world::program::{Post, ProgramSeason};
use crate::world::staff::review::{self, Read};
use crate::world::{World, WorldOptions};

pub(super) fn season(year: i32, wins: u32, losses: u32, coach: usize, post: Post) -> ProgramSeason {
    ProgramSeason {
        year,
        wins,
        losses,
        conference_title: false,
        national_title: false,
        coach: Some(coach),
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: Some(Division::FBS),
        points: [0, 0],
        share: None,
        vacated: 0,
        post,
        sides: None,
        rooms: None,
    }
}

#[test]
fn the_bank_pays_a_shortfall_first_and_keeps_two_thirds_a_year() {
    // Under the bar: the bank covers what it can, the rest is heat.
    let (heat, bank) = bar::judged(3.0, 1.0, 1.5);
    assert!((heat - 0.5).abs() < 1e-12 && bank.abs() < 1e-12, "{heat} {bank}");
    // Over it: no heat, and the bank keeps two thirds and adds the gap.
    let (heat, bank) = bar::judged(2.0, 0.6, 3.0);
    assert_eq!(heat, 0.0);
    assert!((bank - (0.4 + 1.0)).abs() < 1e-12, "{bank}");
}

#[test]
fn each_coach_banks_his_own_run_and_a_new_coach_starts_empty() {
    let mut w = World::empty(WorldOptions { scale: 0.004, ..Default::default() });
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS).collect();
    let p = fbs[0];
    // Coach 1 wins big three seasons running, then coach 2 takes over.
    for (year, coach, wins) in [(2020, 1, 6), (2021, 1, 11), (2022, 1, 11), (2023, 2, 4)] {
        for (k, &q) in fbs.iter().enumerate() {
            let s = if q == p {
                season(year, wins, 12 - wins, coach, Post { bowl: wins >= 6, ..Default::default() })
            } else {
                season(year, 4 + (k as u32 % 5), 8 - (k as u32 % 5), 100 + k, Post::default())
            };
            w.programs[q].seasons.push(s);
        }
        bar::book_college(&mut w, year);
    }
    let book = &w.bars.college[p];
    let m = |y: i32| *book.seasons.iter().find(|m| m.year == y).unwrap();
    // The first season set the bar: no heat, no bank.
    assert_eq!(m(2020).heat, None);
    assert!(m(2021).bank > 0.0 && m(2022).bank > m(2021).bank * 0.5);
    // Coach 1's bank stood before 2023; coach 2 starts with none.
    assert!((book.standing(1, 2023).bank - f64::from(m(2022).bank)).abs() < 1e-6);
    assert_eq!(book.standing(2, 2023).bank, 0.0);
    // Coach 2's 4-8 under the bar is all heat.
    let h = f64::from(m(2023).heat.unwrap());
    let bar = f64::from(m(2023).bar.unwrap());
    assert!((h - (bar - f64::from(m(2023).mark))).abs() < 1e-5, "{h} {bar}");
    // The season not yet booked reads today's bar and the last season's bank.
    assert_eq!(book.standing(2, 2024).bar, book.bar.map(f64::from));
    assert!((book.standing(2, 2024).bank - f64::from(m(2023).bank)).abs() < 1e-6);
}

#[test]
fn a_season_is_bowl_eligible_at_the_review() {
    use crate::world::data::Division;
    let so_far = |s: &ProgramSeason, d, picked| review::reached_college_so_far(s, d, picked);
    let six = season(2025, 6, 6, 1, Post::default());
    assert!(so_far(&six, Division::FBS, false).contains(&Rung::Bowl));
    let five = season(2025, 5, 7, 1, Post::default());
    assert!(!so_far(&five, Division::FBS, false).contains(&Rung::Bowl));
    // Below the FBS no record earns a bowl, however good; only a place in
    // the division's own playoff counts, picked before the review.
    let ten = season(2025, 10, 1, 1, Post::default());
    for d in Division::ALL.into_iter().filter(|&d| d != Division::FBS) {
        for s in [&six, &ten] {
            assert!(!so_far(s, d, false).contains(&Rung::Bowl), "{d:?}");
            assert!(!so_far(s, d, false).contains(&Rung::Playoffs), "{d:?}");
        }
        let picked = so_far(&ten, d, true);
        assert!(picked.contains(&Rung::Playoffs) && picked.contains(&Rung::Bowl), "{d:?}");
    }
}

#[test]
fn the_firing_read_follows_the_real_fit() {
    let base = Read { season_no: 4, ..Read::default() };
    // No heat, nothing else: the fit's intercept.
    let p0 = base.chance(0.0);
    assert!((p0 - 1.0 / (1.0 + (-review::INTERCEPT).same_exp())).abs() < 1e-12);
    let hot = Read { read: 1.0, ..base };
    let hotter = Read { read: 2.0, ..base };
    assert!(hot.chance(0.0) > 3.0 * p0);
    // Heat past a rung adds little.
    assert!(hotter.chance(0.0) - hot.chance(0.0) < 0.5 * (hot.chance(0.0) - p0));
    // A first season is all but safe, a second about half as exposed.
    assert!(Read { season_no: 1, ..hot }.chance(0.0) < 0.15 * hot.chance(0.0));
    let second = Read { season_no: 2, ..hot }.chance(0.0);
    assert!(second < 0.55 * hot.chance(0.0) && second > 0.25 * hot.chance(0.0));
    // A new owner gives no first-season grace.
    assert!((Read { season_no: 1, fresh: 1.0, ..hot }.chance(0.0) - hot.chance(0.0)).abs() < 1e-12);
    // Titles here, a ranked win and the rival game shield him.
    assert!(Read { legacy: 1.0, ..hot }.chance(0.0) < 0.35 * hot.chance(0.0));
    assert!(Read { beat_ranked: true, ..hot }.chance(0.0) < hot.chance(0.0));
    assert!(Read { rival: Some(true), ..hot }.chance(0.0) < hot.chance(0.0));
    // Progress counts in his first three seasons only.
    let early = Read { season_no: 3, gain: 0.3, seen: 1.0, ..hot };
    assert!(early.chance(0.0) < Read { season_no: 3, ..hot }.chance(0.0));
    assert_eq!(Read { gain: 0.3, seen: 1.0, ..hot }.chance(0.0), hot.chance(0.0));
}

/// A high school coach whose season lived up to the bar is about as safe as
/// an FBS one (real: 4.3% let go), and one a full mark under it is let go
/// about one year in four, not one in two (firings ran at twice real while
/// `HS_SHIFT` was sized on a small world).
#[test]
fn a_high_school_that_lives_up_to_its_bar_keeps_its_coach() {
    let met = Read { season_no: 5, ..Read::default() };
    assert!(met.chance(review::HS_SHIFT) < 0.07, "{}", met.chance(review::HS_SHIFT));
    let short = Read { read: 1.0, ..met };
    let p = short.chance(review::HS_SHIFT);
    assert!(p > 0.2 && p < 0.33, "{p}");
}

#[test]
fn goodwill_here_counts_once_in_the_vote_of_confidence() {
    // A coach with titles here whose bank covered part of a season under
    // the bar: the fit's chance already reads both. Read with nothing built
    // here he is more exposed by exactly what they took off, and the vote of
    // confidence is drawn only from that gap, so his firing chance stays the
    // fit's.
    let mut r = Read { season_no: 8, legacy: 0.75, heat: 0.3, covered: 0.6, ..Read::default() };
    r.read = 0.3 + 0.1;
    r.beside = 0.1;
    let bare = r.without_goodwill();
    assert_eq!((bare.legacy, bare.bank, bare.covered), (0.0, 0.0, 0.0));
    assert!((bare.heat - 0.9).abs() < 1e-12 && (bare.read - 1.0).abs() < 1e-12);
    assert!(bare.chance(0.0) > r.chance(0.0));
    // Nothing built here: nothing to vote on.
    let plain = Read { season_no: 8, heat: 0.5, read: 0.5, ..Read::default() };
    assert_eq!(plain.without_goodwill().chance(0.0), plain.chance(0.0));
    // The read's floor holds: what he had can't take the bare read under 0.
    let thin = Read { season_no: 8, covered: 0.2, beside: -1.0, ..Read::default() };
    assert_eq!(thin.without_goodwill().read, 0.0);
}

#[test]
fn a_last_chance_season_reads_the_fit_with_the_down_years_pressure() {
    // Backed after a season under the bar that left heat 1, then another
    // under it: a real risk, never a sure firing.
    let bend = |h: f64| 1.0 - (-h / review::HEAT_SCALE).same_exp();
    let plain = Read { season_no: 8, read: 1.0, ..Read::default() };
    let last = Read { pressed: bend(1.0), ..plain };
    assert!(last.chance(0.0) > 1.5 * plain.chance(0.0));
    assert!(last.chance(0.0) > 0.3 && last.chance(0.0) < 0.5, "{}", last.chance(0.0));
    // At or over the bar this time, the pressure all but goes with the heat.
    let cleared = Read { read: 0.0, ..last };
    assert_eq!(cleared.chance(0.0), Read { read: 0.0, ..plain }.chance(0.0));
    // A down year his goodwill covered leaves little heat, so little pressure.
    let covered = Read { pressed: bend(0.1), ..plain };
    assert!(covered.chance(0.0) < last.chance(0.0));
    // The read without goodwill carries it too: the vote's gap stays honest.
    assert_eq!(last.without_goodwill().pressed, last.pressed);
}

#[test]
fn the_book_keeps_the_heat_each_coach_left() {
    use crate::world::bar::{Book, Marked};
    let m = |year, coach, heat| Marked {
        year,
        mark: 1.0,
        bar: Some(2.0),
        means: None,
        coach: Some(coach),
        heat,
        bank: 0.0,
        lift: 0.0,
    };
    let book = Book { bar: Some(2.0), seasons: vec![m(2030, 7, Some(1.0)), m(2031, 9, Some(0.4))] };
    assert_eq!(book.heat_of(7, 2030), Some(1.0));
    assert_eq!(book.heat_of(9, 2030), None);
    assert_eq!(book.heat_of(9, 2031), Some(0.4f32 as f64));
    assert_eq!(book.heat_of(9, 2032), None);
}

#[test]
fn the_same_record_reads_by_the_program_it_is_played_at() {
    use crate::world::coach::{Employer, Job, Role};
    // A head coach is judged on his program, not his roster alone: the same
    // 7-5 is a season under the bar where the bar is 11 wins, and not where
    // it is three. The read is what ends a prove-it year and keeps an
    // expiring deal from renewal (`review::UNDER_READ`).
    let mut w = World::empty(WorldOptions { scale: 0.004, ..Default::default() });
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS).collect();
    assert!(w.coaches.len() >= 2 && fbs.len() >= 4);
    let (high, low) = (fbs[0], fbs[1]);
    let (a, b) = (0, 1);
    for year in 2019..=2025 {
        for (k, &q) in fbs.iter().enumerate() {
            let s = match () {
                _ if year == 2025 && (q == high || q == low) => {
                    season(year, 7, 5, if q == high { a } else { b }, Post { bowl: true, ..Default::default() })
                }
                _ if q == high => season(year, 11, 1, 100, Post { bowl: true, ..Default::default() }),
                _ if q == low => season(year, 3, 9, 101, Post::default()),
                _ => {
                    let wins = 4 + (k as u32 % 5);
                    season(year, wins, 12 - wins, 200 + k, Post { bowl: wins >= 6, ..Default::default() })
                }
            };
            w.programs[q].seasons.push(s);
        }
        if year < 2025 {
            bar::book_college(&mut w, year);
        }
    }
    w.year = 2025;
    let job = |p| Job { employer: Employer::College(p), role: Role::HeadCoach, since: 2020, first: 2021 };
    for c in [a, b] {
        w.coaches[c].recent.clear();
    }
    let at_high = review::college(&w, a, high, job(high), 0.0, 0.0, 0.0);
    let at_low = review::college(&w, b, low, job(low), 0.0, 0.0, 0.0);
    assert!(at_high.read >= review::UNDER_READ, "7-5 under an 11-win bar: {at_high:?}");
    assert!(at_low.read < review::UNDER_READ, "7-5 over a 3-win bar: {at_low:?}");
}
