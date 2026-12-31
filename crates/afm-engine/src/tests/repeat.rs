//! Defenses answering a repeated pass, and the offense answering back
//! (`game/repeat.rs`): what a coordinator expects, what he calls, how his men
//! read it, and who pays when it is another play.

use super::gameplan::sit;
use crate::Level;
use crate::game::calling::{DefCtx, Memory, OffCtx, call_defense, call_offense};
use crate::game::flow::snap_having_seen;
use crate::game::playbook::{
    Backfield, Coverage, DefCall, DefPersonnel, Formation, OffCall, PASS_CONCEPTS, Personnel, PlayKind, Pressure, Route,
};
use crate::game::repeat::{Expect, Seen, expect, notice, telling, watch};
use crate::game::roster::{Caller, OffScheme, Staff};
use crate::game::synthetic;
use crate::rng::Rng;

fn concept(name: &str) -> usize {
    PASS_CONCEPTS.iter().position(|c| c.name == name).expect("a pass concept")
}

fn gun() -> Formation {
    Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0)
}

/// A film that spreads its 40 passes, then today's: `n` of `name` at `epa`
/// each, one a snap, on drive `series`, among `others` spread passes. The
/// defense is on drive `now`.
fn today(name: &str, n: usize, epa: f32, series: u16, now: u16, others: usize) -> Memory {
    let mut m = Memory { opp_series: now, ..Memory::default() };
    for x in m.opp_concepts.iter_mut() {
        *x = 40.0 / PASS_CONCEPTS.len() as f64;
    }
    let mut add = |k: usize, epa: f32| {
        m.opp_concepts[k] += 1.0;
        let target = Some(3);
        m.opp_pass_log.push(Seen { concept: k as u8, look: gun().look() as u16, series, epa, target, first: None });
    };
    for _ in 0..n {
        add(concept(name), epa);
    }
    for k in 0..others {
        add(k, 0.0);
    }
    m
}

fn caller(adaptation: f64, reading: f64) -> Caller {
    Caller { adaptation, reading, ..Caller::average() }
}

fn of(m: &Memory, c: &Caller, name: &str) -> Expect {
    let k = concept(name);
    expect(m, c, gun().look()).into_iter().find(|e| e.concept == k).unwrap_or_default()
}

/// No count sets it off: each time he sees it he is a little surer, and it
/// hurts him by what it gained.
#[test]
fn he_is_surer_each_time_he_sees_it() {
    let c = caller(12.0, 12.0);
    assert!(expect(&Memory::default(), &c, 0).is_empty(), "nothing seen, nothing expected");
    let sure: Vec<f64> = (0..8).map(|n| of(&today("mesh", n, 0.6, 1, 2, 6), &c, "mesh").sure).collect();
    println!("sure after 0 to 7 calls: {sure:.2?}");
    assert!(sure.windows(2).all(|w| w[1] > w[0]), "{sure:?}");
    let steps: Vec<f64> = sure.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(steps.iter().all(|s| *s < 0.15), "no one call sets it off: {steps:?}");
    let (good, bad) =
        (of(&today("mesh", 5, 0.8, 1, 2, 6), &c, "mesh"), of(&today("mesh", 5, -0.4, 1, 2, 6), &c, "mesh"));
    assert!(good.hurt > 0.4 && bad.hurt == 0.0, "worked {good:?}, stopped {bad:?}");
    assert_eq!(good.man, Some(3));
}

/// The bench draws it up for the next series; within one, a coordinator who
/// adjusts slowly has nothing yet. A poor reader takes one long gain for a
/// play he can't stop.
#[test]
fn when_and_how_well_he_sees_it_is_his_own() {
    let (slow, sharp) = (caller(3.0, 12.0), caller(18.0, 12.0));
    let same = today("mesh", 5, 0.6, 2, 2, 5);
    let next = today("mesh", 5, 0.6, 1, 2, 5);
    let sure = |m: &Memory, c: &Caller| of(m, c, "mesh").sure;
    assert!(sure(&same, &sharp) > 2.5 * sure(&same, &slow), "this series");
    assert!(sure(&next, &slow) > 2.0 * sure(&same, &slow), "the next one");
    assert!(sure(&next, &sharp) > sure(&next, &slow));
    let one = today("mesh", 1, 6.0, 1, 2, 8);
    let (poor, good) = (of(&one, &caller(12.0, 3.0), "mesh"), of(&one, &caller(12.0, 19.0), "mesh"));
    assert!(poor.hurt > good.hurt + 0.3, "one lucky play: poor {poor:?}, good {good:?}");
    let other = Formation::plain(Personnel::P12, Backfield::UnderCenter, 1.0).look();
    let dressed = expect(&next, &sharp, other)[0].sure;
    assert!(dressed < sure(&next, &sharp) - 0.01, "from another look: {dressed:.3}");
}

/// The calls lean to the coverages the play gains least against, only as
/// far as it has hurt, and his head coach's word on two-high still holds.
#[test]
fn the_calls_lean_away_from_what_it_beats() {
    let mut staff = Staff::average(OffScheme::WestCoast);
    (staff.defense.adaptation, staff.defense.reading) = (15.0, 15.0);
    let share = |m: &Memory, want: &dyn Fn(Coverage) -> bool| {
        let mut rng = Rng::new(7);
        let calls = 6000;
        let hit = (0..calls)
            .filter(|_| {
                want(call_defense(&staff, m, &sit(2, 7.0, 60.0), &gun(), &DefCtx::default(), &mut rng).coverage)
            })
            .count();
        hit as f64 / calls as f64
    };
    // Levels eats man and gains less against most zones (the call table:
    // 5.8 yards a call against Cover 1, 3.6 to 4.6 against Cover 3 and 4;
    // speed outs until the completions lane, 2026-12-29, when the call table
    // was measured again and man turned out their hardest look).
    let man = |c: Coverage| c == Coverage::Cover1;
    let stopped = today("levels", 8, -0.3, 1, 2, 4);
    let mut hurt = stopped.clone();
    hurt.opp_pass_log.iter_mut().filter(|s| s.concept as usize == concept("levels")).for_each(|s| s.epa = 0.9);
    let (a, b) = (share(&stopped, &man), share(&hurt, &man));
    println!("Cover 1: stopped {a:.3}, hurt {b:.3}");
    assert!(b < a - 0.01, "stopped {a:.3}, hurt {b:.3}");
    hurt.plan.answers[0].man = Some(0.9);
    let kept = share(&hurt, &|c| c.is_man() || c == Coverage::Cover0);
    assert!(kept > 0.8, "your answer to this group holds: {kept:.3}");
}

#[test]
fn a_counter_off_the_stem_fools_the_man_who_sat() {
    assert_eq!(telling(Route::In(12.0), Route::In(14.0)), 1.0);
    assert!(telling(Route::Out(10.0), Route::Corner(12.0)) < 0.0, "out and up");
    assert!(telling(Route::Hitch(6.0), Route::Go) < 0.0, "hitch and go");
    assert!(telling(Route::In(12.0), Route::Corner(12.0)) < telling(Route::In(12.0), Route::Slant));
    assert_eq!(telling(Route::In(12.0), Route::Block), 0.0);
}

/// On the field: men told to expect the play they get give up less, men told
/// to expect another one off the same stems give up more. A quick, a curl
/// and a deep crosser, against man and both deep zones: a zone man who read
/// the straight part of a route early too was run off the curl in front of
/// him (`scrimmage::read_told`). 2,000 seeds a play and coverage: at 480 the
/// difference moved by a quarter of a yard on luck alone.
#[test]
fn sitting_on_a_play_wins_when_right_and_costs_when_wrong() {
    let teams = synthetic::synthetic_league(Level::NFL, 8, 41);
    let gain = |ran: &str, told: Option<&str>| {
        let log = told.map_or(Vec::new(), |t| today(t, 14, 0.8, 0, 1, 0).opp_pass_log);
        let call = OffCall::new(gun(), PlayKind::Pass(concept(ran)), 1.0, false);
        let (covers, n) = ([Coverage::Cover1, Coverage::Cover3, Coverage::Cover4], 4_000);
        let mut sum = 0.0;
        for cov in covers {
            for seed in 0..n {
                let (a, b) = (seed as usize % 8, (seed as usize + 1) % 8);
                let d = DefCall::new(DefPersonnel::Nickel, cov, Pressure::Four);
                let r = snap_having_seen(&teams[a], &teams[b], Level::NFL, call, d, log.clone(), 1 + seed);
                sum += r.yards.clamp(-10.0, 25.0) - 25.0 * r.turnover as u8 as f64;
            }
        }
        sum / (3 * n) as f64
    };
    let plays = ["slant-flat", "curl-flat", "Y-cross"];
    let mean = |told: &dyn Fn(&'static str) -> Option<&'static str>| {
        plays.iter().map(|p| gain(p, told(p))).sum::<f64>() / plays.len() as f64
    };
    let (plain, right, wrong) = (mean(&|_| None), mean(&|p| Some(p)), mean(&|_| Some("smash")));
    println!("not told {plain:.2}, told it {right:.2}, told smash {wrong:.2}");
    // Half a yard until 2026-12-31. It saved a yard when it was built (12-24)
    // and the lanes since have halved that: 0.51 with the open-field speed
    // change, 0.46 with the screens beside it, sure to 0.06. No real number
    // sizes it; the test holds that knowing the play helps.
    assert!(right < plain - 0.3, "right: {right:.2} against {plain:.2}");
    assert!(wrong > right + 0.8, "wrong: {wrong:.2} against {right:.2}");
}

/// The booth sees them sit on it: that play is called less, one off the same
/// stems more, and a coordinator who sees little keeps calling it.
#[test]
fn the_offense_answers_back() {
    let sat = {
        let mut m = Memory::default();
        let on = watch(&[Expect { concept: concept("curl-flat"), now: 0.6, sure: 0.5, hurt: 0.8, man: None }]);
        for _ in 0..6 {
            notice(&mut m, &on);
        }
        m
    };
    let calls = |m: &Memory, sees: f64, name: &str| {
        let mut staff = Staff::average(OffScheme::WestCoast);
        (staff.offense.adaptation, staff.offense.reading) = (sees, sees);
        let mut rng = Rng::new(5);
        let ctx = OffCtx::plain();
        let k = concept(name);
        (0..12000)
            .filter(|_| call_offense(&staff, m, &sit(2, 7.0, 60.0), &ctx, &mut rng).kind == PlayKind::Pass(k))
            .count() as f64
    };
    let plain = Memory::default();
    let (a, b) = (calls(&plain, 16.0, "curl-flat"), calls(&sat, 16.0, "curl-flat"));
    let (c, d) = (calls(&plain, 16.0, "smash"), calls(&sat, 16.0, "smash"));
    let (e, f) = (calls(&plain, 4.0, "curl-flat"), calls(&sat, 4.0, "curl-flat"));
    println!("curl-flat {a} to {b}, smash {c} to {d}; a poor reader's curl-flat {e} to {f}");
    assert!(b < 0.6 * a, "{a} to {b}");
    assert!(d > 1.05 * c, "{c} to {d}");
    assert!(f / e > b / a + 0.15, "a poor reader sees less of it");
}
