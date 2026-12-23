//! Defenses answering the offense in front of them today (`game/answers.rs`):
//! what a coordinator reads, by his ratings, and the man he brings down.

use super::gameplan::sit;
use crate::game::answers::{RECENT, Today, backs_lean, safety_down, shell_lean};
use crate::game::calling::{self, DefCtx, Memory, call_defense};
use crate::game::playbook::{Backfield, Coverage, Formation, Personnel};
use crate::game::roster::{Caller, OffScheme, Staff};
use crate::rng::Rng;

/// A game so far: `runs` runs of `yards` and `passes` dropbacks at `epa`,
/// against a film that said half and half.
fn game(runs: usize, yards: f32, passes: usize, epa: f64) -> Memory {
    let plays = (runs + passes) as f64;
    Memory {
        opp_plays: 60.0 + plays,
        opp_pass: 30.0 + passes as f64,
        opp_game_plays: plays,
        opp_runs: runs as f64,
        opp_run_log: vec![yards; runs.min(RECENT)],
        opp_pass_epa: epa * passes as f64,
        ..Memory::default()
    }
}

fn caller(adaptation: f64, reading: f64) -> Caller {
    Caller { adaptation, reading, ..Caller::average() }
}

fn down(mem: &Memory, c: &Caller) -> f64 {
    safety_down(mem, &sit(1, 10.0, 60.0), 3, &DefCtx::default(), &Today::read(mem, c, false), 0.0)
}

#[test]
fn a_run_that_keeps_gashing_him_brings_a_safety_down() {
    let c = caller(14.0, 12.0);
    let even = down(&game(10, 4.4, 10, 0.0), &c);
    let gashed = down(&game(10, 9.0, 10, 0.0), &c);
    let pounded = down(&game(16, 4.4, 4, 0.0), &c);
    let burned = down(&game(10, 4.4, 10, 0.5), &c);
    println!("even {even:.2}, gashed {gashed:.2}, pounded {pounded:.2}, burned {burned:.2}");
    assert!(gashed > even + 0.1, "gashed {gashed:.2} against {even:.2}");
    assert!(pounded > even + 0.1, "run on more than the film said {pounded:.2} against {even:.2}");
    assert!(burned < even - 0.03, "a pass that hurts him empties the box: {burned:.2} against {even:.2}");
    assert!(down(&Memory::default(), &c) > 0.0, "some safeties walk down before he has seen a play");
    // Inside the 10 the short field holds the backs already.
    let mem = game(10, 9.0, 10, 0.0);
    let close = safety_down(&mem, &sit(1, 8.0, 8.0), 3, &DefCtx::default(), &Today::read(&mem, &c, false), 0.0);
    assert_eq!(close, 0.0);
}

#[test]
fn how_much_he_answers_is_his_own() {
    let mem = game(10, 9.0, 10, 0.0);
    let (slow, sharp) = (Today::read(&mem, &caller(4.0, 12.0), false), Today::read(&mem, &caller(18.0, 12.0), false));
    assert!(sharp.run > 3.0 * slow.run && slow.run > 0.0, "adaptation: {slow:?} against {sharp:?}");
    // One missed tackle: seven short runs and a 60-yard one. The poor
    // reader counts more of it.
    let mut one = game(8, 3.0, 8, 0.0);
    one.opp_run_log[4] = 60.0;
    let (poor, good) = (Today::read(&one, &caller(12.0, 3.0), false), Today::read(&one, &caller(12.0, 19.0), false));
    assert!(poor.run > good.run + 0.2, "reading: poor {poor:?}, good {good:?}");
}

#[test]
fn today_leans_the_backs_and_the_shells() {
    let c = caller(14.0, 12.0);
    let read = |m: &Memory| Today::read(m, &c, false);
    let (even, gashed, burned) =
        (read(&game(10, 4.4, 10, 0.0)), read(&game(10, 9.0, 10, 0.0)), read(&game(10, 4.4, 10, 0.5)));
    let none = crate::game::calling::Plan::default();
    assert!(backs_lean(&gashed, &none) < backs_lean(&even, &none), "heavier men against the run");
    assert!(backs_lean(&burned, &none) > backs_lean(&even, &none), "lighter men against the pass");
    assert!(shell_lean(&gashed, &none) < shell_lean(&even, &none), "fewer two-high shells against the run");
}

/// The calls themselves: a gashed staff shows a loaded box more often, only
/// from one-high looks it doesn't disguise.
#[test]
fn a_gashed_staff_calls_more_loaded_boxes() {
    let mut staff = Staff::average(OffScheme::WestCoast);
    staff.defense.adaptation = 15.0;
    let off = Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0);
    let share = |mem: &Memory| {
        let mut rng = Rng::new(11);
        let mut loaded = 0;
        for _ in 0..4000 {
            let c = call_defense(&staff, mem, &sit(1, 10.0, 60.0), &off, &DefCtx::default(), &mut rng);
            if c.loaded() {
                assert!(c.coverage.high() < 2 && !c.disguise);
                loaded += 1;
            }
        }
        loaded as f64 / 4000.0
    };
    let (even, gashed) = (share(&game(10, 4.4, 10, 0.0)), share(&game(10, 9.0, 10, 0.0)));
    println!("loaded: even {even:.3}, gashed {gashed:.3}");
    assert!(gashed > even + 0.04, "gashed {gashed:.3} against {even:.3}");
    assert!(gashed < 0.6, "still his own mix: {gashed:.3}");
}

/// Your own call: the staff's read of whether the safety comes down.
#[test]
fn your_call_gets_the_same_read() {
    let staff = Staff::average(OffScheme::WestCoast);
    let off = Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0);
    let s = sit(1, 10.0, 60.0);
    let ctx = DefCtx::default();
    let read = |m: &Memory| calling::safety_down(&staff, m, &s, &off, &ctx);
    assert!(read(&game(10, 9.0, 10, 0.0)) > read(&game(10, 4.4, 10, 0.0)));
    assert!(Coverage::Cover2.high() == 2, "two-high shells never load the box");
}

/// The box he plans before kickoff (`answers::box_plan`): over many weeks,
/// (load, light, high) averaged and their spreads.
fn weeks(pass_lean: f64, gap: f64, creativity: f64) -> ([f64; 3], [f64; 3]) {
    let c = Caller { creativity, ..caller(10.0, 10.0) };
    let mut rng = Rng::new(17);
    let n = 4000.0;
    let (mut sum, mut sq) = ([0.0; 3], [0.0; 3]);
    for _ in 0..4000 {
        let (a, b, h) = crate::game::answers::box_plan(pass_lean, gap, &c, &mut rng);
        for (k, x) in [a, b, h].into_iter().enumerate() {
            sum[k] += x;
            sq[k] += x * x;
        }
    }
    let mean = sum.map(|s| s / n);
    let sd = [0, 1, 2].map(|k| (sq[k] / n - mean[k] * mean[k]).sqrt());
    (mean, sd)
}

#[test]
fn the_box_he_plans_reads_the_opponent_and_varies_by_the_week() {
    let (even, even_sd) = weeks(0.0, 0.0, 10.0);
    let (throwers, _) = weeks(0.1, 0.0, 10.0);
    let (runners, _) = weeks(0.0, 2.0, 10.0);
    assert!(even[0].abs() < 0.1 && even[1].abs() < 0.1, "a typical opponent gets the typical box: {even:?}");
    assert!(throwers[0] < even[0] - 0.5, "lighter against a team that throws more: {throwers:?}");
    assert!(runners[0] > even[0] + 0.5, "heavier against men who run better than they throw: {runners:?}");
    assert!(runners[1] < even[1], "and a little less often in nickel against them");
    let (_, plain) = weeks(0.0, 0.0, 2.0);
    let (_, creative) = weeks(0.0, 0.0, 18.0);
    for k in 0..3 {
        assert!(even_sd[k] > 0.2, "every week's plan is its own: {even_sd:?}");
        assert!(creative[k] > 1.5 * plain[k], "a creative coordinator changes it up more: {plain:?} {creative:?}");
    }
}

#[test]
fn the_plan_moves_the_box_the_backs_and_the_shells() {
    let c = caller(10.0, 10.0);
    let mut heavy = game(0, 4.4, 0, 0.0);
    heavy.opp_game_plays = 0.0;
    let plain = down(&heavy, &c);
    heavy.plan.load = 1.0;
    assert!(down(&heavy, &c) > plain + 0.05, "a heavier plan walks the safety down more");
    let today = Today::default();
    let none = calling::Plan::default();
    let light = calling::Plan { light: 1.0, high: 0.5, ..none };
    assert!(backs_lean(&today, &light) > backs_lean(&today, &none), "a nickel plan has more backs on");
    assert!(shell_lean(&today, &light) > shell_lean(&today, &none), "and its shell plan more two-high");
}
