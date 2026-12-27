//! Plays and tactics: the play designer's rules and the new plays running
//! on the engine.

use crate::game::OffScheme;
use crate::game::designer::{Design, Issue, legal, practice, review, save};
use crate::game::first_look::{Look, LookWhy, Tag};
use crate::game::flow::trace_snap_opt;
use crate::game::playbook::*;
use crate::game::roster::Caller;
use crate::game::synthetic::synthetic_team;
use crate::player::Level;
use crate::positions::Position;
use crate::rng::Rng;

fn smash_like() -> Design {
    Design {
        name: "test smash".into(),
        formation: Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0),
        routes: vec![(ORole::Z, Route::Hitch(5.0)), (ORole::Slot, Route::Corner(12.0)), (ORole::X, Route::Slant)],
        reads: vec![ORole::Slot, ORole::Z, ORole::X],
        protection: Protection::Standard,
        drop: Drop::Quick,
        play_action: false,
    }
}

/// A lineman can't run a route, and a read must run one (topic 8.2).
#[test]
fn designer_flags_illegal_plays() {
    let ok = smash_like();
    assert!(legal(&ok, Level::NFL).is_empty(), "{:?}", legal(&ok, Level::NFL));
    let mut bad = smash_like();
    bad.routes.push((ORole::LT, Route::Flat));
    bad.reads.push(ORole::RB);
    let issues = legal(&bad, Level::FBS);
    assert!(issues.contains(&Issue::Ineligible(ORole::LT)), "{issues:?}");
    assert!(issues.contains(&Issue::ReadBlocks(ORole::RB)), "{issues:?}");
    assert!(save(&bad, Level::FBS).is_err());
}

/// A sharp coordinator sees two routes finishing on the same spot; the
/// saved play runs on the engine like any other.
#[test]
fn designer_reviews_and_practices() {
    let mut crowded = smash_like();
    crowded.routes = vec![(ORole::Z, Route::Hitch(6.0)), (ORole::Slot, Route::Hitch(6.0))];
    crowded.formation.set = Set::Bunch;
    let sharp = Caller::new(20.0, 20.0, 10.0);
    let notes = review(&crowded, &sharp, &mut Rng::new(3));
    assert!(notes.iter().any(|n| n.contains("on top of each other")), "{notes:?}");
    let k = save(&smash_like(), Level::NFL).expect("legal");
    assert!(k >= PASS_CONCEPTS.len());
    let a = synthetic_team("A", Level::NFL, 0.0, OffScheme::WestCoast, 11);
    let b = synthetic_team("B", Level::NFL, 0.0, OffScheme::WestCoast, 22);
    let look = [DefCall::new(DefPersonnel::Nickel, Coverage::Cover3, Pressure::Four)];
    let read = practice(k, smash_like().formation, &a, &b, &look, 40, Level::NFL, 5);
    assert!(read.completions > 0 && read.yards > 0.0, "{read:?}");
}

/// Every new run and the RPO gains ground on average against a plain
/// front, and the option and jet plays hand the ball to someone.
#[test]
fn new_plays_run() {
    let a = synthetic_team("A", Level::FBS, 0.0, OffScheme::SpreadOption, 11);
    let b = synthetic_team("B", Level::FBS, 0.0, OffScheme::WestCoast, 22);
    let d = DefCall::new(DefPersonnel::Base, Coverage::Cover3, Pressure::Four);
    for (rc, gun, motion, dir) in [
        (RunConcept::Duo, false, Motion::None, 1.0),
        (RunConcept::Trap, false, Motion::None, 1.0),
        (RunConcept::QbPower, true, Motion::None, 1.0),
        (RunConcept::SpeedOption, true, Motion::None, 1.0),
        (RunConcept::TripleOption, true, Motion::None, 1.0),
        (RunConcept::JetSweep, false, Motion::Jet, -1.0),
    ] {
        let mut f =
            Formation::plain(Personnel::P11, if gun { Backfield::Shotgun } else { Backfield::UnderCenter }, 1.0);
        f.motion = motion;
        let call = OffCall::new(f, PlayKind::Run(rc), dir, false);
        let mut yards = 0.0;
        // 300 snaps: a run's yards spread about six yards, so 60 left
        // the average a yard either way (Duo, a double-team run the
        // engine blocks one on one, gains about 1.6 a carry here).
        for s in 0..300 {
            let r = trace_snap_opt(&a, &b, Level::FBS, call, d, 35.0, 100 + s, false);
            yards += r.yards;
        }
        assert!(yards / 300.0 > 1.0, "{rc:?} averaged {:.2}", yards / 300.0);
    }
    let f = Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0);
    let call = OffCall::new(f, PlayKind::Rpo(RunConcept::InsideZone, concept("RPO glance")), 1.0, false);
    let thrown =
        (0..80).filter(|&s| trace_snap_opt(&a, &b, Level::FBS, call, d, 35.0, 300 + s, false).air_yards != 0.0).count();
    assert!(thrown > 0 && thrown < 80, "RPO thrown {thrown} of 80");
}

/// The passer finds the man one on one deep before the snap
/// (`one_on_one`): on mesh, whose go route is a clear-out the play never
/// reads, passers throw it against Cover 1, where a corner is up on him
/// alone, far more than against Cover 3, where the corner plays off with
/// the deep third. (Before the lane they never threw it against either.)
#[test]
fn a_clear_out_one_on_one_is_live() {
    let a = synthetic_team("A", Level::NFL, 0.0, OffScheme::WestCoast, 11);
    let b = synthetic_team("B", Level::NFL, 0.0, OffScheme::WestCoast, 22);
    let f = Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0);
    let call = OffCall::new(f, PlayKind::Pass(concept("mesh")), 1.0, false);
    let goes = |cov: Coverage| {
        let d = DefCall::new(DefPersonnel::Nickel, cov, Pressure::Four);
        (0..300)
            .filter(|&s| {
                let r = trace_snap_opt(&a, &b, Level::NFL, call, d, 35.0, 900 + s, false);
                r.route == "go" && r.target.is_some()
            })
            .count()
    };
    let (one, three) = (goes(Coverage::Cover1), goes(Coverage::Cover3));
    assert!(one >= 15 && one > 3 * three, "go routes thrown into Cover 1 {one}, Cover 3 {three} (300 snaps each)");
}

/// A deep route the call names is no matchup over a cloud corner
/// (`reads_cloud`): told to go at a corner on fades, the passer looks first
/// at that corner's man in Cover 1, and in Cover 2, where the corner sits in
/// the flat and a half safety waits over the top, he nearly always goes on
/// with the play. (Until 2026-12-27 this counted the throws to a star, but
/// the play reads both fades first whatever the call names, and which of the
/// two came open settled the count, not this read.)
#[test]
fn a_named_man_over_a_cloud_corner_is_no_matchup() {
    let a = synthetic_team("A", Level::NFL, 0.0, OffScheme::WestCoast, 11);
    let b = synthetic_team("B", Level::NFL, 0.0, OffScheme::WestCoast, 22);
    let looks = |cov: Coverage| {
        let d = DefCall::new(DefPersonnel::Nickel, cov, Pressure::Four);
        let (mut named, mut left) = (0, 0);
        for cb in b.players.iter().filter(|p| p.position == Position::CB) {
            let formation = Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0);
            let mut call = OffCall::new(formation, PlayKind::Pass(concept("fades")), 1.0, false);
            call.look = Some(Look { man: cb.id, theirs: true, tag: Tag::You });
            for s in 0..100 {
                let r = trace_snap_opt(&a, &b, Level::NFL, call, d, 35.0, 900 + s, false);
                match r.first_look.as_deref().map(|l| l.why) {
                    Some(LookWhy::Tag(_)) => named += 1,
                    Some(LookWhy::Covered(_)) => left += 1,
                    _ => {}
                }
            }
        }
        (named, left)
    };
    let (two, one) = (looks(Coverage::Cover2), looks(Coverage::Cover1));
    println!("fades at a named corner (looked at his man, went on with the play): Cover 2 {two:?}, Cover 1 {one:?}");
    // The corner over the play's own first read is looked at in both; the
    // other corner's man is left on about 85 of 100 snaps in Cover 2.
    assert!(one.0 >= 150 && one.1 == 0, "Cover 1 {one:?}");
    assert!((70..=98).contains(&two.1), "Cover 2 {two:?}");
}
