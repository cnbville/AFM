//! The Mike's skills on the field: Communication (his call reaches the men
//! around him), Football IQ and Traffic (`scrimmage::makes_the_call`,
//! `sim::crowd_ahead`, `sim::waded`).

use crate::attributes::Attr;
use crate::game::geom::v2;
use crate::game::roster::GameTeam;
use crate::game::scrimmage::{DSlot, makes_the_call};
use crate::game::sim::{crowd_ahead, waded};
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, play_game};
use crate::player::Level;
use crate::positions::Position;

#[test]
fn the_mike_makes_the_calls() {
    let all = |mike: f64, will: f64, safety: f64| {
        makes_the_call(
            [
                (0, DSlot::DTL, 40.0),
                (1, DSlot::Will, will),
                (2, DSlot::Mike, mike),
                (3, DSlot::CBL, 40.0),
                (4, DSlot::FS, safety),
            ]
            .into_iter(),
        )
    };
    assert_eq!(all(0.0, 0.0, 0.0), Some(2));
    // A safety who talks better doesn't take it from him: it used to go to
    // the best talker, a safety on five NFL snaps in six.
    assert_eq!(all(0.0, 0.0, 15.0), Some(2));
    assert_eq!(all(-5.0, 5.0, 10.0), Some(2));
    // One far better than a poor Mike does.
    assert_eq!(all(-15.0, 0.0, 12.0), Some(4));
    assert_eq!(all(-10.0, 8.0, 0.0), Some(1));
    // With the Mike off the field another linebacker has it.
    let dime = [(1, DSlot::Will, 0.0), (4, DSlot::FS, 5.0)];
    assert_eq!(makes_the_call(dime.into_iter()), Some(1));
    assert_eq!(makes_the_call([(3, DSlot::CBL, 0.0)].into_iter()), None);
}

#[test]
fn bodies_cost_ground_by_traffic() {
    let (me, up) = (v2(0.0, 0.0), v2(1.0, 0.0));
    let one = |x: f64, y: f64| crowd_ahead(me, up, [v2(x, y)].into_iter());
    // Behind him, beside him or far ahead nobody is in his way.
    assert_eq!(one(-1.0, 0.0), 0.0);
    assert_eq!(one(1.0, 1.0), 0.0);
    assert_eq!(one(2.5, 0.0), 0.0);
    // The squarer and the nearer, the more.
    assert!(one(0.8, 0.0) > one(1.6, 0.0) && one(0.8, 0.0) > one(0.8, 0.5));
    let two = crowd_ahead(me, up, [v2(0.8, 0.0), v2(1.2, 0.2)].into_iter());
    assert!(two > one(0.8, 0.0));
    // The typical man's cost is what it was; a better one loses less.
    assert_eq!(waded(0.0, two), 1.0);
    assert_eq!(waded(2.0, 0.0), 1.0);
    assert!(waded(2.0, two) > 1.0 && waded(-2.0, two) < 1.0);
}

/// A defense's busts over a few games, every man who may make its calls `add`
/// points better in Communication (a quiet Mike alone hands them to a safety
/// who talks).
fn busts(add: f64) -> usize {
    let mut t = synthetic_league(Level::FBS, 4, 91);
    let talk = |t: &mut GameTeam| {
        for p in t.players.iter_mut().filter(|p| matches!(p.position, Position::LB | Position::S)) {
            let c = p.attrs.get(Attr::Communication) + add;
            p.attrs.set(Attr::Communication, c.clamp(1.0, 99.0));
        }
    };
    t.iter_mut().for_each(talk);
    (0..12u64)
        .map(|k| {
            let (h, a) = if k % 2 == 0 { (0, 1) } else { (2, 3) };
            let r = play_game(&GameSetup::new(&t[h], &t[a], Level::FBS, 5200 + k));
            r.stats.plays.iter().map(|p| p.busts.iter().filter(|b| p.on_field[1].contains(b)).count()).sum::<usize>()
        })
        .sum()
}

#[test]
fn a_caller_who_talks_saves_his_mates_busts() {
    let (quiet, loud) = (busts(-20.0), busts(20.0));
    assert!(quiet > 40, "{quiet} busts");
    assert!((loud as f64) < 0.8 * quiet as f64, "{quiet} busts with a quiet caller, {loud} with a loud one");
}
