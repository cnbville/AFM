//! The guess on run or pass before the snap (`game/guess.rs`): what a look
//! tells a defense, by the situation and the opponent, never the call.

use super::gameplan::sit;
use crate::game::calling::{DefCtx, Memory, call_defense};
use crate::game::guess::{self, Guess};
use crate::game::playbook::{Backfield, Formation, LOOK_COUNT, Personnel};
use crate::game::roster::{Caller, OffScheme, Staff};
use crate::rng::Rng;

fn three_wide(b: Backfield) -> Formation {
    Formation::plain(Personnel::P11, b, 1.0)
}

/// A defense that knows its opponent's system and nothing else of it.
fn fresh() -> Memory {
    Memory { opp_scheme: Some(OffScheme::WestCoast), opp_tell: vec![[0.0; 2]; LOOK_COUNT], ..Memory::default() }
}

#[test]
fn the_backfield_and_the_situation_say_run_or_pass() {
    let first = sit(1, 10.0, 60.0);
    let run = |b, s: &_| Guess::read(&fresh(), s, &three_wide(b)).run();
    let (under, gun) = (run(Backfield::UnderCenter, &first), run(Backfield::Shotgun, &first));
    println!("under center {under:.2}, gun {gun:.2}");
    // Real first downs with three receivers: 68% and 28% runs.
    assert!((0.55..0.80).contains(&under) && (0.20..0.42).contains(&gun));
    assert!(run(Backfield::Shotgun, &sit(3, 9.0, 60.0)) < 0.12, "third and nine is a pass");
    assert!(run(Backfield::Shotgun, &sit(3, 1.0, 60.0)) > gun, "third and one is a run more often than first and ten");
}

/// Snap after snap of the same looks for runs and passes takes a caller's
/// tells away, and one who gives his away gets read harder.
#[test]
fn an_opponent_makes_and_breaks_his_own_tells() {
    let s = sit(1, 10.0, 60.0);
    let (under, gun) = (three_wide(Backfield::UnderCenter), three_wide(Backfield::Shotgun));
    let after = |runs_under: usize| {
        let mut mem = fresh();
        for k in 0..60 {
            for (f, run) in [(&under, k % 10 < runs_under), (&gun, k % 10 < 10 - runs_under)] {
                let [v, more] = guess::lesson(&Guess::common(mem.opp_scheme, &s, f), run);
                mem.opp_tell[f.look()][0] += v;
                mem.opp_tell[f.look()][1] += more;
            }
        }
        Guess::read(&mem, &s, &under).run() - Guess::read(&mem, &s, &gun).run()
    };
    let (even, plain, tipped) = (after(5), after(7), after(10));
    println!("under center over the gun: even {even:.2}, usual {plain:.2}, all runs {tipped:.2}");
    assert!(even < 0.15, "he runs as often from both: {even:.2}");
    assert!(plain > even + 0.1 && tipped > plain + 0.1);
}

#[test]
fn stolen_words_beat_the_look() {
    let g = Guess::read(&fresh(), &sit(1, 10.0, 60.0), &three_wide(Backfield::UnderCenter));
    assert!(g.tipped(1.0).run() < 0.1 && g.tipped(-1.0).run() > 0.9);
    assert_eq!(g.tipped(0.0).run(), g.run());
}

/// The calls follow the guess, a sharp staff's more than a poor one's.
#[test]
fn a_staff_loads_the_box_on_a_run_look() {
    let loaded = |rating: f64, b| {
        let mut staff = Staff::average(OffScheme::WestCoast);
        staff.defense = Caller { reading: rating, adaptation: rating, ..Caller::average() };
        let mut rng = Rng::new(17);
        let calls = 6000;
        let n = (0..calls)
            .filter(|_| {
                call_defense(&staff, &fresh(), &sit(1, 10.0, 60.0), &three_wide(b), &DefCtx::default(), &mut rng)
                    .loaded()
            })
            .count();
        n as f64 / calls as f64
    };
    let gap = |r| loaded(r, Backfield::UnderCenter) - loaded(r, Backfield::Shotgun);
    let (sharp, poor) = (gap(17.0), gap(6.0));
    println!("loaded under center over the gun: sharp {sharp:.3}, poor {poor:.3}");
    assert!(sharp > 0.15, "a sharp staff reads the look: {sharp:.3}");
    assert!(poor < sharp - 0.08, "a poor one misses most of it: {poor:.3}");
}
