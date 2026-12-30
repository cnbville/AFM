//! The head coach's standing calls (`game::standing`): what he asked for is
//! what his defense plays, on the staff's own calls and off the sheet, and
//! the snaps that need another call are named and stay the coordinator's.

use crate::game::calling::{ANSWERS, Answer, Plan, Situation};
use crate::game::playbook::{Coverage, Personnel};
use crate::game::roster::GameTeam;
use crate::game::standing::{Excuse, Standing};
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, PlayRecord, PlayType, play_game};
use crate::player::Level;
use crate::world::folk::usage::coverage_of;
use rayon::prelude::*;

fn snap(down: u8, togo: f64, yardline_100: f64) -> Situation {
    Situation {
        down,
        togo,
        yardline_100,
        score_diff: 0,
        quarter: 1,
        half_left: 1500.0,
        game_left: 3300.0,
        timeouts: 3,
        opp_timeouts: 3,
        ease: 0.0,
        concede: false,
        def_ease: 0.0,
        def_concede: false,
        typical_ease: 0.0,
        typical_concede: false,
        college: false,
        school: false,
        lean: 0.0,
        weather: 0.0,
        half_go: false,
        fourth: Default::default(),
        trying: false,
        kick_reach: 0.0,
        for_kick: false,
    }
}

#[test]
fn the_snaps_that_need_another_call_are_named() {
    assert_eq!(Excuse::of(&snap(1, 10.0, 60.0)), Excuse::None);
    assert_eq!(Excuse::of(&snap(3, 9.0, 60.0)), Excuse::None);
    assert_eq!(Excuse::of(&snap(1, 2.0, 2.0)), Excuse::GoalLine);
    assert_eq!(Excuse::of(&Situation { trying: true, ..snap(0, 2.0, 2.0) }), Excuse::GoalLine);
    assert_eq!(Excuse::of(&snap(3, 1.0, 60.0)), Excuse::ShortYardage);
    assert_eq!(Excuse::of(&Situation { def_ease: 0.8, ..snap(1, 10.0, 60.0) }), Excuse::Prevent);
    let late = Situation { quarter: 4, half_left: 90.0, game_left: 90.0, score_diff: -4, ..snap(1, 10.0, 60.0) };
    assert_eq!(Excuse::of(&late), Excuse::Prevent);
    // Behind, their own two-minute drill before halftime isn't one.
    let half = Situation { quarter: 2, half_left: 90.0, half_go: true, ..snap(1, 10.0, 60.0) };
    assert_eq!(Excuse::of(&half), Excuse::None);
    // Two deep is what protecting a lead plays, so his word on it stands.
    assert!(!Excuse::Prevent.shell() && Excuse::Prevent.any());
    assert!(Excuse::ALL.iter().all(|e| !e.name().is_empty() && e.any()));
}

#[test]
fn a_standing_call_moves_the_weights_to_it_and_the_sheet_keeps_to_it() {
    let own = |k: usize| [4.0, 15.0, 7.0, 4.0, 38.0, 10.0, 3.0, 8.0, 5.0, 23.0][k];
    let mix = || Coverage::ALL.iter().enumerate().map(|(k, &c)| (c, own(k))).collect::<Vec<_>>();
    let share = |w: &[(Coverage, f64)], f: &dyn Fn(Coverage) -> bool| {
        w.iter().filter(|x| f(x.0)).map(|x| x.1).sum::<f64>() / w.iter().map(|x| x.1).sum::<f64>()
    };
    let on = |p: &Plan, sit: &Situation| Standing::on(p, Personnel::P11, sit);
    // No standing call: the weights are the coordinator's to the bit.
    let mut w = mix();
    on(&Plan::default(), &snap(1, 10.0, 60.0)).steer(&mut w);
    assert_eq!(w, mix());
    // Two-high and man both: 2-man keeps the two of them.
    let p = Plan { shell_floor: [0.7, 0.0, 0.0], man_floor: 0.6, ..Default::default() };
    let s = on(&p, &snap(1, 10.0, 60.0));
    s.steer(&mut w);
    let (two, man) = (share(&w, &|c| c.high() == 2), share(&w, &|c| c.is_man()));
    assert!(two > 0.72 && man > 0.62, "two-high {two:.2}, man {man:.2}");
    // The shape inside a family stays his.
    let of = |w: &[(Coverage, f64)], c: Coverage| w.iter().find(|x| x.0 == c).unwrap().1;
    let ratio = |w: &[(Coverage, f64)]| of(w, Coverage::Cover4) / of(w, Coverage::Cover2);
    assert!((ratio(&w) - ratio(&mix())).abs() < 1e-9);
    // Off the sheet, only a call on the same side of both.
    assert!(s.takes(Coverage::Cover4, Coverage::Cover2) && !s.takes(Coverage::Cover4, Coverage::Cover2Man));
    assert!(!s.takes(Coverage::Cover4, Coverage::Cover3));
    // Third and one is the coordinator's.
    let mut w = mix();
    on(&p, &snap(3, 1.0, 60.0)).steer(&mut w);
    assert_eq!(w, mix());
    // His answer to a group is that share, up or down.
    let answers = [Answer { pkg: 0, man: Some(0.1), rush: None }; ANSWERS];
    on(&Plan { answers, ..Default::default() }, &snap(1, 10.0, 60.0)).steer(&mut w);
    assert!((share(&w, &|c| c.is_man()) - 0.1).abs() < 1e-6);
}

/// Your defense's share of its snaps that `hit`, over three leagues of
/// `n` games, outside the coordinator's own.
fn played(n: u64, set: impl Fn(&mut GameTeam), hit: impl Fn(&PlayRecord) -> bool + Sync) -> f64 {
    let (mut k, mut of) = (0, 0);
    for seed in 80..83 {
        let t = synthetic_league(Level::NFL, 4, seed);
        let mut home = t[1].clone();
        set(&mut home);
        let snaps: Vec<bool> = (0..n)
            .into_par_iter()
            .flat_map_iter(|g| {
                let mut s = GameSetup::new(&home, &t[0], Level::NFL, 9_000 + g);
                s.keep = true;
                let r = play_game(&s);
                let his = |p: &&PlayRecord| {
                    p.offense == 1
                        && !p.excuse.any()
                        && matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack)
                        && !p.defense_call.is_empty()
                };
                r.stats.plays.iter().filter(his).map(&hit).collect::<Vec<_>>()
            })
            .collect();
        of += snaps.len();
        k += snaps.iter().filter(|x| **x).count();
    }
    k as f64 / of as f64
}

#[test]
fn the_weeks_answers_and_your_word_are_what_the_defense_plays() {
    let cov = |p: &PlayRecord| coverage_of(&p.defense_call);
    let man = |p: &PlayRecord| cov(p).is_some_and(|c| c.is_man());
    let five = |p: &PlayRecord| {
        ["linebacker blitz", "DB blitz", "double-A blitz", "fire zone"].iter().any(|x| p.defense_call.contains(x))
    };
    // 48 games a row: over 24 a share swings by a twentieth.
    let answer = |m: Option<f32>, r: Option<f32>| {
        move |t: &mut GameTeam| t.prep.answers = [Answer { pkg: 0, man: m, rush: r }; ANSWERS]
    };
    let rows = [
        ("80% man against every group", 0.8, played(16, answer(Some(0.8), None), man)),
        ("10% man", 0.1, played(16, answer(Some(0.1), None), man)),
        ("60% five-man rush", 0.6, played(16, answer(None, Some(0.6)), five)),
        ("5% five-man rush", 0.05, played(16, answer(None, Some(0.05)), five)),
        ("a promise of 80% man", 0.85, played(16, |t| t.prep.keep.man = 0.8, man)),
        (
            "60% single-high",
            0.65,
            played(16, |t| t.prep.keep.one_high = 0.6, |p| cov(p).is_some_and(|c| c.high() == 1)),
        ),
        ("30% robber", 0.35, played(16, |t| t.prep.keep.rob = 0.3, |p| cov(p) == Some(Coverage::Cover1Robber))),
    ];
    for (name, want, got) in rows {
        eprintln!("{name}: {got:.3}");
        assert!((got - want).abs() < 0.05, "{name}: asked {want:.2}, played {got:.3}");
    }
}
