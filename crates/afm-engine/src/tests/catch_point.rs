//! What a defensive back's hands are worth at the catch point (2026-12-25):
//! he picks off the balls he sees and holds, and the rest fall.

use crate::attributes::Attr;
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, play_game};
use crate::player::Level;
use crate::positions::Position;
use rayon::prelude::*;

/// Balls the league's corners and safeties got a hand to with their hands
/// `up` points better, and how many they picked off.
fn touched(up: f64, games: u64) -> (f64, f64) {
    let mut teams = synthetic_league(Level::NFL, 8, 41);
    for p in teams.iter_mut().flat_map(|t| t.players.iter_mut()) {
        if matches!(p.position, Position::CB | Position::S) {
            p.attrs.add(Attr::Catching, up);
        }
    }
    let game = |g: u64| {
        let (mut balls, mut picks) = (0, 0);
        let (h, a) = ((g % 8) as usize, ((g + 1 + g / 8) % 8) as usize);
        let r = play_game(&GameSetup::new(&teams[h], &teams[a], Level::NFL, 5200 + g));
        let back = |id: Option<u32>| {
            id.is_some_and(|id| {
                [h, a].iter().any(|&t| {
                    teams[t].players.iter().any(|p| p.id == id && matches!(p.position, Position::CB | Position::S))
                })
            })
        };
        for p in &r.stats.plays {
            picks += u32::from(back(p.interceptor));
            balls += u32::from(back(p.interceptor) || back(p.pbu));
        }
        (balls, picks)
    };
    let (balls, picks) = (0..games).into_par_iter().map(game).reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    (balls.into(), picks.into())
}

#[test]
fn a_backs_hands_pick_balls_off() {
    // 48 games hold about 50 picks an arm, too few to read: by luck alone the
    // gain comes out anywhere from 1.2 to 2.3 times (1.7 over 1,920 games).
    let (low, high) = (touched(-20.0, 240), touched(20.0, 240));
    // As many balls come to them; good hands hold far more of them.
    assert!((high.0 / low.0 - 1.0).abs() < 0.25, "balls touched {low:?} {high:?}");
    assert!(high.1 / high.0 > 1.5 * low.1 / low.0, "picked off {low:?} {high:?}");
}
