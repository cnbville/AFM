//! Fourth downs by the score, the clock and the exact yards to go
//! (`calling::fourth_down`, `tables::real_fourth_go`).

use crate::game::calling::{FourthDown, FourthRead, FourthWorth, Situation, fourth_conv, fourth_down, fourth_wins};
use crate::game::roster::{Bold, OffScheme, Staff};
use crate::game::tables::real_fourth_go_share;
use crate::game::win_chance::{Params, State};
use crate::player::Level;
use crate::rng::Rng;

/// Fourth and `togo` from `yl` yards out, leading by `lead` with `clock`
/// left in the quarter.
fn sit(togo: f64, yl: f64, lead: i32, quarter: u8, clock: f64, level: Level) -> Situation {
    Situation {
        down: 4,
        togo,
        yardline_100: yl,
        score_diff: lead,
        quarter,
        half_left: clock + if quarter % 2 == 1 { 900.0 } else { 0.0 },
        game_left: clock + 900.0 * (4 - quarter) as f64,
        timeouts: 1,
        opp_timeouts: 1,
        ease: 0.0,
        concede: false,
        def_ease: 0.0,
        def_concede: false,
        typical_ease: 0.0,
        typical_concede: false,
        college: level != Level::NFL,
        school: level == Level::HS,
        lean: 0.0,
        weather: 0.0,
        half_go: false,
        fourth: Default::default(),
        trying: false,
        kick_reach: 0.0,
        for_kick: false,
    }
}

fn worth(s: &Situation, level: Level, read: FourthRead, make: Option<f64>) -> FourthWorth {
    let state = State {
        quarter: s.quarter,
        clock: s.half_left - if s.quarter % 2 == 1 { 900.0 } else { 0.0 },
        lead: s.score_diff as f64,
        down: 4,
        togo: s.togo,
        yl: s.yardline_100,
        timeouts: [s.timeouts, s.opp_timeouts],
        spread: 0.0,
        answering: false,
    };
    fourth_wins(&Params::for_level(level), &state, read, make)
}

/// How often this head coach goes, kicks and punts here, in 4,000 calls.
fn calls(s: &Situation, level: Level, read: FourthRead, make: Option<f64>, agg: f64) -> [f64; 3] {
    let mut staff = Staff::average(OffScheme::WestCoast);
    staff.game_management = crate::game::rules::coach_norm(level);
    staff.head = Some(Bold { aggressiveness: agg, nerve: 0.0 });
    let w = worth(s, level, read, make);
    let mut rng = Rng::new(7);
    let mut n = [0.0; 3];
    for _ in 0..4000 {
        n[match fourth_down(&staff, s, level, &w, &mut rng) {
            FourthDown::Go => 0,
            FourthDown::FieldGoal => 1,
            FourthDown::Punt => 2,
        }] += 1.0 / 4000.0;
    }
    n
}

#[test]
fn fourth_and_a_long_yard_reads_its_own_distance() {
    for college in [false, true] {
        let go = |togo: f64| real_fourth_go_share(togo, 55.0, 0, 2, 600.0, 3.0, college);
        let (one, long, two, three) = (go(0.8), go(1.3), go(2.0), go(3.0));
        assert!(one > long && long > two && two > three, "{one} {long} {two} {three}");
        assert!(long - two > 0.3 * (one - two), "1.3 reads as a two: {one} {long} {two}");
        for k in 0..60 {
            let t = 0.4 + 0.25 * k as f64;
            assert!(fourth_conv(t, 0.0, college) > fourth_conv(t + 0.25, 0.0, college), "{t}");
        }
    }
}

#[test]
fn the_first_quarter_is_not_the_last() {
    for college in [false, true] {
        // Down two scores: real sides go far more often with five minutes
        // left than in the first quarter.
        for (togo, yl) in [(2.0, 55.0), (5.0, 45.0), (6.0, 60.0)] {
            let early = real_fourth_go_share(togo, yl, -14, 1, 1500.0, 3.0, college);
            let late = real_fourth_go_share(togo, yl, -14, 4, 280.0, 3.0, college);
            assert!(late > early + 0.25, "{college} {togo} {yl}: {early} {late}");
        }
    }
}

#[test]
fn down_a_field_goal_late_the_call_keeps_the_game_alive() {
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let read = FourthRead::default();
        // Own half, down two, no way to see the ball again: nobody punts.
        let own = calls(&sit(9.0, 70.0, -2, 4, 45.0, level), level, read, None, 10.0);
        assert!(own[0] > 0.97, "{level:?} {own:?}");
        // In range, down two: the kick wins it, and it is the call.
        let near = calls(&sit(6.0, 22.0, -2, 4, 20.0, level), level, read, Some(0.85), 10.0);
        assert!(near[1] > 0.85 && near[2] < 0.01, "{level:?} {near:?}");
        // Down five there, three points lose.
        let five = calls(&sit(6.0, 22.0, -5, 4, 20.0, level), level, read, Some(0.85), 10.0);
        assert!(five[0] > 0.97, "{level:?} {five:?}");
        // Tied deep in its own end with time for them: punt.
        let tied = calls(&sit(7.0, 75.0, 0, 4, 100.0, level), level, read, None, 10.0);
        assert!(tied[2] > 0.85, "{level:?} {tied:?}");
    }
}

#[test]
fn a_bold_head_coach_and_a_better_team_go_more() {
    let level = Level::NFL;
    let s = sit(2.0, 48.0, 0, 2, 500.0, level);
    let read = FourthRead::default();
    let go = |r: FourthRead, make: Option<f64>, s: &Situation, agg: f64| calls(s, level, r, make, agg)[0];
    let (shy, usual, bold) = (go(read, None, &s, 6.5), go(read, None, &s, 10.0), go(read, None, &s, 13.5));
    assert!(bold - usual > 0.05 && usual - shy > 0.05, "{shy} {usual} {bold}");
    let (weak, strong) = (FourthRead { conv: -0.3, ..read }, FourthRead { conv: 0.3, ..read });
    assert!(go(strong, None, &s, 10.0) > go(weak, None, &s, 10.0) + 0.1);
    // A kicker who can't make it from here leaves going for it as the call.
    let near = sit(4.0, 28.0, 0, 2, 500.0, level);
    assert!(go(read, None, &near, 10.0) > go(read, Some(0.8), &near, 10.0) + 0.2);
}
