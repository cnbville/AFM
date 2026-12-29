//! A boy's ethnicity reads who goes to school in his own town
//! (`world/town_mix.rs`), and his state's mix stays what it was.

use crate::world::ethnicity::Ethnicity;
use crate::world::{World, WorldOptions, geo, high_school, town_mix};

fn schools() -> World {
    World::empty(WorldOptions { seed: 971, history_years: 0, start_year: 2030, ..Default::default() })
}

/// Boys of one kind, spread over a state's schools as its classes are, come
/// out at the mix the state would draw them by, whatever that mix is.
#[test]
fn towns_hold_their_states_mix() {
    let w = schools();
    let towns = town_mix::all(&w.high_schools, &w.states);
    // White, Black, Hispanic, Pacific Islander, Asian: an ordinary boy, a
    // corner, a kicker, a boy from the Southwest and a college lineman.
    let kinds = [
        [0.60, 0.25, 0.12, 0.01, 0.02],
        [0.08, 0.90, 0.015, 0.004, 0.001],
        [0.90, 0.01, 0.07, 0.01, 0.01],
        [0.30, 0.05, 0.60, 0.01, 0.04],
        [0.45, 0.50, 0.01, 0.03, 0.01],
    ];
    let (mut sum, mut n) = (0.0, 0);
    for (s, mix) in towns.iter().enumerate() {
        let ids: Vec<usize> = (0..w.high_schools.len()).filter(|&h| w.high_schools[h].state == s).collect();
        for want in kinds {
            let (mut got, mut total) = ([0.0; 5], 0.0);
            for &h in &ids {
                let Some(home) = mix.home(h) else { continue };
                let lean = home.lean(want);
                let here: [f64; 5] = std::array::from_fn(|g| want[g] * lean[g]);
                let share = high_school::pool_weight(w.high_schools[h].enrollment);
                let sum: f64 = here.iter().sum();
                (0..5).for_each(|g| got[g] += share * here[g] / sum);
                total += share;
            }
            for g in 0..5 {
                let off = got[g] / total - want[g];
                (sum, n) = (sum + off.abs(), n + 1);
                assert!(off.abs() < 0.015, "{} group {g}: {want:?} came out {off:+.3} off", w.states[s].code);
            }
        }
    }
    let mean = sum / f64::from(n);
    assert!(mean < 0.003, "{mean:.4} off on average");
}

/// Memphis isn't East Tennessee and Detroit isn't Traverse City: boys come
/// out as their own schools are.
#[test]
fn a_town_has_its_own_boys() {
    let mut w = schools();
    w.add_class_aged(17);
    let black = |state: &str, towns: &[&str]| {
        let s = geo::state_index(state).unwrap();
        let of: Vec<bool> = w
            .people
            .iter()
            .filter(|p| p.home_state == s && towns.contains(&w.high_schools[p.hs].town.as_str()))
            .map(|p| p.ethnicity == Ethnicity::Black)
            .collect();
        assert!(of.len() > 60, "{state} {towns:?}: {} boys", of.len());
        of.iter().filter(|&&b| b).count() as f64 / of.len() as f64
    };
    let (memphis, east) =
        (black("TN", &["Memphis"]), black("TN", &["Knoxville", "Kingsport", "Johnson City", "Maryville"]));
    assert!(memphis > east + 0.3, "Memphis {memphis:.2}, East Tennessee {east:.2}");
    let (detroit, north) =
        (black("MI", &["Detroit"]), black("MI", &["Traverse City", "Midland", "Holland", "Bay City"]));
    assert!(detroit > north + 0.4, "Detroit {detroit:.2}, the rest of Michigan {north:.2}");
}
