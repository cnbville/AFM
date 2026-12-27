//! The triple option and the plays around it (option offense lane OP1).

use crate::game::calling::{Film, option_look};
use crate::game::flow::trace_snap_opt;
use crate::game::fouls::{Fouls, Play, offense, penalty};
use crate::game::option::{Low, low_block_ok};
use crate::game::playbook::*;
use crate::game::roster::OffScheme;
use crate::game::rules::Rules;
use crate::game::sim::{Foul, FoulKind};
use crate::game::stats::PlayRecord;
use crate::game::synthetic::synthetic_team;
use crate::player::Level;
use crate::positions::Position;

fn run(rc: RunConcept) -> OffCall {
    OffCall::new(Formation::plain(Personnel::Flex, Backfield::UnderCenter, 1.0), PlayKind::Run(rc), 1.0, false)
}

/// `n` snaps of a call against a base front, each with who carried it.
fn snaps(call: OffCall, n: u64) -> Vec<(PlayRecord, Option<Position>)> {
    let a = synthetic_team("A", Level::FBS, 0.0, OffScheme::Option, 11);
    let b = synthetic_team("B", Level::FBS, 0.0, OffScheme::WestCoast, 22);
    let d = DefCall::new(DefPersonnel::Base, Coverage::Cover3, Pressure::Four);
    (0..n)
        .map(|s| {
            let r = trace_snap_opt(&a, &b, Level::FBS, call, d, 35.0, 700 + s, false);
            let who = r.carrier.and_then(|id| a.players.iter().find(|p| p.id == id)).map(|p| p.position);
            (r, who)
        })
        .collect()
}

/// The triple option has three ways to go, and all three are real: before
/// this lane the pitch man lined up on the wrong side of the
/// quarterback's keep, so 1 triple option in 300 was pitched.
#[test]
fn the_triple_option_has_three_runners() {
    let all = snaps(run(RunConcept::TripleOption), 400);
    let n = all.len() as f64;
    let pitched = all.iter().filter(|(r, _)| r.why.contains("on the pitch")).count() as f64 / n;
    let kept = all.iter().filter(|(_, p)| *p == Some(Position::QB)).count() as f64 / n;
    let dive = 1.0 - pitched - kept;
    assert!(pitched > 0.08 && pitched < 0.4, "pitched {pitched:.2}");
    assert!(kept > 0.1 && kept < 0.55, "kept {kept:.2}");
    assert!(dive > 0.25 && dive < 0.75, "dive {dive:.2}");
    let mean = all.iter().map(|(r, _)| r.yards).sum::<f64>() / n;
    // These two teams on this one call: over whole games the option gains 5.3
    // a carry, as the academies do (`option_check`).
    assert!(mean > 3.0 && mean < 10.0, "{mean:.2} a carry");
}

/// The midline is the fullback's or the quarterback's, the rocket toss a
/// slotback's.
#[test]
fn the_midline_and_the_rocket_toss_go_to_their_men() {
    let mid = snaps(run(RunConcept::Midline), 200);
    let qb = mid.iter().filter(|(_, p)| *p == Some(Position::QB)).count();
    assert!(qb > 20 && qb < 150, "the quarterback kept {qb} of 200 midlines");
    assert!(mid.iter().all(|(r, _)| !r.why.contains("on the pitch")), "a pitch on the midline");
    let toss = snaps(run(RunConcept::RocketToss), 200);
    let back = toss.iter().filter(|(_, p)| *p == Some(Position::RB)).count();
    assert!(back > 180, "a back carried {back} of 200 rocket tosses");
}

/// On the option no linebacker takes a gap by the called hole, since the
/// reads settle who carries it: a man without a part in it waits and goes
/// with the ball. Filling gaps by the fullback's hole they were gone when he
/// came through, and 19% of these dives went 5 yards or more.
#[test]
fn a_linebacker_is_there_for_the_dive() {
    let all = snaps(run(RunConcept::Midline), 2000);
    let dives: Vec<f64> = all.iter().filter(|(_, p)| *p != Some(Position::QB)).map(|(r, _)| r.yards).collect();
    let long = dives.iter().filter(|&&y| y >= 5.0).count();
    assert!(dives.len() > 500, "{} dives on 2000 midlines", dives.len());
    assert!(long * 8 < dives.len(), "{long} of {} dives went 5 yards or more", dives.len());
}

/// The pitch man comes from the side away from the play.
#[test]
fn the_option_goes_away_from_its_tail_man() {
    for (rc, strength) in
        [(RunConcept::TripleOption, 1.0), (RunConcept::TripleOption, -1.0), (RunConcept::RocketToss, 1.0)]
    {
        for dir in [1.0, -1.0] {
            let mut c = run(rc);
            c.formation.strength = strength;
            c.dir = dir;
            option_look(&mut c);
            let man = c.formation.motion_man().expect("a man in motion");
            let y = align(&c.formation, man, 30.0, 26.0).y - 26.0;
            assert_eq!(c.formation.motion, Motion::Tail);
            assert!(y * c.dir < 0.0, "{rc:?} went {:+} with its man at {y:+.1}", c.dir);
        }
    }
    // Every other run keeps its own look.
    let mut c = run(RunConcept::InsideZone);
    option_look(&mut c);
    assert_eq!((c.formation.motion, c.dir), (Motion::None, 1.0));
}

/// Who may block below the waist where, season by season.
#[test]
fn low_blocks_follow_the_seasons_rules() {
    let guard = Low {
        line: true,
        from: 1.5,
        moving: false,
        down_man: true,
        lateral: 2.0,
        depth: 1.0,
        front: 0.8,
        outward: true,
        t: 0.4,
    };
    let slot = Low { line: false, from: 4.3, down_man: false, lateral: 6.0, depth: 4.0, ..guard };
    let split = Low { from: 16.0, lateral: 14.0, ..slot };
    let ok = |b: Fouls, y: i32, l: &Low| low_block_ok(b, y, l);
    use Fouls::*;
    // A guard on the man in front of him: always, below the NFL.
    for y in [2005, 2012, 2017, 2020, 2026] {
        assert!(ok(Ncaa, y, &guard) && ok(Nfhs, y, &guard) && !ok(Nfl, y, &guard), "{y}");
        // Never from behind.
        assert!(!ok(Ncaa, y, &Low { front: -0.5, ..guard }), "{y}");
    }
    // A slotback on the edge: until 2021, and from 2018 only from the
    // front and within five yards of the line.
    for y in [2010, 2014, 2017, 2019, 2021] {
        assert!(ok(Ncaa, y, &slot), "{y}");
    }
    assert!(!ok(Ncaa, 2022, &slot) && ok(Ncaa, 2022, &Low { lateral: 4.0, ..slot }));
    assert!(ok(Ncaa, 2017, &Low { depth: 8.0, ..slot }) && !ok(Ncaa, 2018, &Low { depth: 8.0, ..slot }));
    // A split end coming back at the ball from the side.
    let crack = Low { front: 0.2, outward: false, ..split };
    for y in [2008, 2012, 2016, 2019, 2023] {
        assert!(!ok(Ncaa, y, &crack), "{y}");
    }
    assert!(ok(Ncaa, 2012, &Low { front: 0.2, ..split }) && !ok(Ncaa, 2016, &Low { front: 0.2, ..split }));
    // High school: a lineman on a lineman beside the ball, from 2021 only
    // at the snap.
    assert!(!ok(Nfhs, 2015, &slot) && ok(Nfhs, 2015, &Low { t: 1.2, ..guard }));
    assert!(!ok(Nfhs, 2021, &Low { t: 1.2, ..guard }) && ok(Nfhs, 2021, &guard));
}

/// The foul is 15 yards at every level, a beyond-the-line one from its spot.
#[test]
fn a_low_block_foul_costs_fifteen() {
    for book in [Fouls::Nfl, Fouls::Ncaa, Fouls::Nfhs] {
        let p = penalty(book, 2026, FoulKind::BelowWaist, 0, false);
        assert_eq!((p.yards, p.first_down, p.loss_of_down), (15.0, false, false));
    }
    let rules = Rules::for_level(Level::FBS);
    let play = Play { los: 40.0, end: 52.0, goal: 100.0, run: true, ..Play::default() };
    let f = |at: f64| Foul { kind: FoulKind::BelowWaist, side: 0, player: 1, at };
    assert_eq!(offense(&rules, &f(46.0), &play).spot, 31.0);
    assert_eq!(offense(&rules, &f(38.0), &play).spot, 25.0);
}

/// Film kept before the option's plays and the flexbone came reads as it
/// was, with nothing at the new places.
#[test]
fn film_from_before_the_option_still_reads() {
    let mut f = Film { off_snaps: 7.0, ..Film::default() };
    f.runs[0] = 3.0;
    f.look[2] = [1.0, 4.0];
    let mut v = serde_json::to_value(&f).unwrap();
    let old_looks = LOOK_COUNT / 7 * 6;
    v["runs"].as_array_mut().unwrap().truncate(RUN_CONCEPTS.len() - 2);
    v["look"].as_array_mut().unwrap().truncate(old_looks);
    let b: Film = serde_json::from_value(v).unwrap();
    assert_eq!((b.off_snaps, b.runs[0], b.look[2]), (7.0, 3.0, [1.0, 4.0]));
    assert_eq!((b.runs.len(), b.look.len()), (RUN_CONCEPTS.len(), LOOK_COUNT));
}
