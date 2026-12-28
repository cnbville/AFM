//! Landing odds by level (audit item 20's FCS lane, agreed by Cain
//! 2026-12-03): each cycle's portal decisions are tallied by the level a
//! man left, and an FCS player reads his level's odds of landing in
//! Division I against FBS's.

use crate::same::Same;
use crate::world::data::Division;
use crate::world::recruiting::{count_landing_for_test as count, landing_read};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

#[test]
fn fcs_reads_its_division_one_landings_against_fbs() {
    let mut w = tiny();
    // FBS: 60 of 100 land in Division I (40 at FCS), the rest go down or nowhere.
    for k in 0..100 {
        let to = match k {
            0..20 => Some(Division::FBS),
            20..60 => Some(Division::FCS),
            60..70 => Some(Division::D2),
            _ => None,
        };
        count(&mut w, 2030, Division::FBS, to);
    }
    // FCS: 30 of 100 land in Division I, 40 step down to Division II.
    for k in 0..100 {
        let to = match k {
            0..10 => Some(Division::FBS),
            10..30 => Some(Division::FCS),
            30..70 => Some(Division::D2),
            _ => None,
        };
        count(&mut w, 2030, Division::FCS, to);
    }
    let r = landing_read(&w, 2030);
    assert_eq!(r[Division::FBS as usize], Some(1.0));
    let k = r[Division::FCS as usize].unwrap();
    let want = 0.5f64.same_powf(crate::world::recruiting::LANDING_WEIGHT);
    assert!((k - want).abs() < 1e-9, "FCS 30% against FBS 60%: {k}");
    assert!(k < 1.0 && k > 0.5, "fewer land, so fewer leave, but not in the same proportion: {k}");
    // No read for a level below Division I, or a cycle with no tally.
    assert_eq!(r[Division::D2 as usize], None);
    assert_eq!(landing_read(&w, 2029)[Division::FCS as usize], None);
}

#[test]
fn the_tally_keeps_the_last_two_cycles() {
    let mut w = tiny();
    for label in [2030, 2031, 2032] {
        for _ in 0..40 {
            count(&mut w, label, Division::FBS, Some(Division::FBS));
            count(&mut w, label, Division::FCS, Some(Division::FCS));
        }
    }
    assert_eq!(landing_read(&w, 2030)[Division::FCS as usize], None);
    assert_eq!(landing_read(&w, 2032)[Division::FCS as usize], Some(1.0));
    // Too few entrants at a level to read.
    let mut w = tiny();
    for _ in 0..10 {
        count(&mut w, 2030, Division::FBS, Some(Division::FBS));
        count(&mut w, 2030, Division::FCS, Some(Division::FCS));
    }
    assert_eq!(landing_read(&w, 2030)[Division::FCS as usize], None);
}
