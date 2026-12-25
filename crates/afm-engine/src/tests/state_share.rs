//! Each state's share of the boys and their talent (`world/state_share.rs`).

use crate::athlete::phi;
use crate::world::data::STATES;
use crate::world::{geo, state_share};

fn at(code: &str) -> state_share::StateShare {
    state_share::of(geo::state_index(code).expect("a state"))
}

/// A state's boys follow the boys who really play there, not its programs.
#[test]
fn a_states_boys_are_its_real_players() {
    let surveyed: f64 = STATES.iter().map(|r| f64::from(r.boys)).sum();
    assert_eq!(surveyed, 1_031_508.0, "the survey's own total");
    let total: f64 = state_share::all().iter().map(|s| s.boys).sum();
    assert!((total - 1.0).abs() < 1e-9, "{total}");
    for r in STATES.iter() {
        let (world, real) = (at(&r.code).boys, f64::from(r.boys) / surveyed);
        // The private leagues the survey leaves out move a small state's
        // share the most.
        assert!((world - real).abs() < 0.004, "{}: {world:.4} against {real:.4}", r.code);
    }
    assert!(at("TX").boys > 0.16 && at("PA").boys < 0.03);
}

/// The state's best players stay at their real count whatever the number of
/// boys: Texas's many boys are ordinary ones.
#[test]
fn more_boys_make_no_more_top_players() {
    let programs: f64 = STATES.iter().map(|r| f64::from(r.programs)).sum();
    let signees: f64 = STATES.iter().map(|r| r.fbs_signees_per_year).sum();
    let mut country = [0.0; 2];
    for r in STATES.iter() {
        let share = f64::from(r.programs) / programs;
        let culture = crate::world::state_culture(r, signees, share);
        let s = at(&r.code);
        let (middle, spread) = s.talent;
        assert!((0.85..1.15).contains(&spread) && middle.abs() < 0.8, "{}: {middle:.2}, {spread:.2}", r.code);
        for bar in [2.0, 3.1] {
            let was = share * (1.0 - phi(bar - culture));
            let is = s.boys * (1.0 - phi((bar - middle) / spread));
            assert!((is / was - 1.0).abs() < 0.02, "{} over {bar}: {is:.6} against {was:.6}", r.code);
        }
        country[0] += share * (1.0 - phi(1.0 - culture));
        country[1] += s.boys * (1.0 - phi((1.0 - middle) / spread));
    }
    // The country's good players are as many as before too.
    assert!((country[1] / country[0] - 1.0).abs() < 0.02, "{country:?}");
    assert!(at("TX").talent.0 < 0.0 && at("TX").talent.1 > 1.0);
    assert!(at("PA").talent.0 > 0.0 && at("PA").talent.1 < 1.0);
}

/// People who never played, and the draft, have their own shares.
#[test]
fn people_and_pros_have_their_own_shares() {
    let all = state_share::all();
    assert!((all.iter().map(|s| s.people).sum::<f64>() - 1.0).abs() < 1e-9);
    assert!((all.iter().map(|s| s.pros).sum::<f64>() - 1.0).abs() < 1e-9);
    assert!(at("CA").people > at("TX").people && at("NY").people > at("OH").people);
    assert!(at("FL").pros > at("OH").pros);
}
