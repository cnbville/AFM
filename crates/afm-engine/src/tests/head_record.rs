//! Head coaching experience (Cain 2026-12-13,
//! `docs/trials/head-coaching-experience.md`): a head search weighs each
//! man's record as a head coach, so a winning head coach comes before a
//! coordinator with the same buzz.

use crate::world::coach::{Seen, seen_at};
use crate::world::data::Division;
use crate::world::staff::{self, cycle_year, head_record_by};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// A program of division `d` with a head coach and an offensive coordinator.
fn program(w: &World, d: Division) -> usize {
    (0..w.programs.len())
        .find(|&p| w.programs[p].division == d && w.programs[p].head_coach.is_some() && w.programs[p].oc.is_some())
        .expect("a staffed program")
}

/// Program `p`'s head coach, four seasons in the job with this record and
/// no head job before it.
fn head(w: &mut World, p: usize, wins: u32, losses: u32) -> usize {
    let c = w.programs[p].head_coach.expect("a head coach");
    let cy = cycle_year(w);
    let co = &mut w.coaches[c];
    co.job.as_mut().expect("his job").since = cy - 4;
    co.history.clear();
    co.wins = wins;
    co.losses = losses;
    c
}

#[test]
fn a_head_search_weighs_a_head_record_by_its_wins_and_level() {
    let mut w = tiny();
    let fbs = program(&w, Division::FBS);
    let fcs = program(&w, Division::FCS);
    let top = Seen::TOP;

    // A coordinator who has never been a head coach has no head record.
    let oc = w.programs[fbs].oc.unwrap();
    w.coaches[oc].history.clear();
    assert_eq!(head_record_by(&w, oc, top, None, false), 0.0, "never a head coach");

    // A winning FBS head coach is worth points to an FBS search, more than a
    // losing one, and a losing one still has run a program.
    let c = head(&mut w, fbs, 36, 12);
    let won = head_record_by(&w, c, top, None, false);
    head(&mut w, fbs, 12, 36);
    let lost = head_record_by(&w, c, top, None, false);
    assert!(won > 2.5, "a winner: {won}");
    assert!(lost < won && lost > 0.0, "a loser {lost} against a winner {won}");

    // The same record at FCS reads at the trade's eye for that level.
    head(&mut w, fbs, 36, 12);
    let f = head(&mut w, fcs, 36, 12);
    let at_fcs = head_record_by(&w, f, top, None, false);
    assert!((at_fcs - 0.49 * won).abs() < 1e-9, "FCS {at_fcs} against FBS {won}");
    // An FCS search sees it in full.
    let fcs_eye = seen_at(crate::world::coach::CoachTier::Fcs);
    assert!(
        (head_record_by(&w, f, fcs_eye, None, false) - won).abs() < 1e-9,
        "an FCS search reads its own level in full"
    );

    // An NFL owner reads only pro head jobs.
    assert_eq!(head_record_by(&w, c, top, None, true), 0.0, "a college record to an NFL owner");

    // A head job left long ago fades.
    let cy = cycle_year(&w);
    let co = &mut w.coaches[c];
    let stint = crate::world::coach::Stint {
        employer: co.job.unwrap().employer,
        role: crate::world::coach::Role::HeadCoach,
        from: cy - 14,
        to: cy - 10,
        wins: 36,
        losses: 12,
        titles: 0,
        ended: Default::default(),
    };
    co.history.push(stint);
    co.job.as_mut().unwrap().role = crate::world::coach::Role::OffensiveCoordinator;
    let old = head_record_by(&w, c, top, None, false);
    assert!(old > 0.0 && old < won, "ten years gone {old} against today {won}");
}

#[test]
fn a_division_ii_search_reads_a_record_a_rung_down_at_a_discount() {
    let mut w = tiny();
    let d2 = program(&w, Division::D2);
    let d3 = program(&w, Division::D3);
    let small = seen_at(crate::world::coach::CoachTier::SmallCollege);
    let (r2, r3) = (staff::ladder(Division::D2), staff::ladder(Division::D3));
    // The same record at Division II and at Division III, the trade's one
    // small-college level.
    let a = head(&mut w, d2, 36, 12);
    let b = head(&mut w, d3, 36, 12);
    let at_d2 = head_record_by(&w, a, small, Some(r2), false);
    let at_d3 = head_record_by(&w, b, small, Some(r2), false);
    assert!((head_record_by(&w, a, small, None, false) - at_d2).abs() < 1e-9, "his own rung in full");
    assert!(at_d3 < at_d2 && at_d3 > 0.4 * at_d2, "a rung down {at_d3} against {at_d2}");
    // A Division III or NAIA search reads its own rung in full.
    assert!((head_record_by(&w, b, small, Some(r3), false) - at_d2).abs() < 1e-9);
    // His name reaches the Division II search at a share; an FCS man's in full.
    assert!(staff::rung_share(&w, b, small, r2) < 1.0);
    assert_eq!(staff::rung_share(&w, b, small, r3), 1.0);
    assert_eq!(staff::rung_share(&w, a, small, r2), 1.0);
    let fcs = program(&w, Division::FCS);
    let oc = w.programs[fcs].oc.unwrap();
    assert_eq!(staff::rung_share(&w, oc, small, r2), 1.0, "a level up is read as the trade reads it");
}
