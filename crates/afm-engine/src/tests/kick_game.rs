//! The kicking game (engine gaps lane EG3): the staff's field goal estimate
//! moves with the distance and the weather as the kick does, and the coach's
//! punt value reads where a real punt from there leaves the ball.

use crate::game::Conditions;
use crate::game::calling::punt_start;
use crate::game::flow::fg_make_in;
use crate::game::kicking::{fg_all_out, fg_reach};
use crate::game::synthetic::synthetic_league;
use crate::player::Level;
use crate::positions::Position;

fn windy(wind: f64) -> Conditions {
    Conditions { wind, ..Conditions::default() }
}

/// The estimate falls with the distance, and a 15 mph wind in his face
/// costs him reach and makes against the same wind at his back and against
/// a calm day (engine gaps items 11 and 14).
#[test]
fn the_field_goal_estimate_reads_distance_and_wind() {
    for level in [Level::HS, Level::FBS, Level::NFL] {
        let teams = synthetic_league(level, 2, 7);
        let k = teams[0].players.iter().find(|p| p.position == Position::K).expect("a kicker");
        let calm = Conditions::default();
        let make: Vec<f64> = [25.0, 40.0, 50.0, 58.0].iter().map(|&d| fg_make_in(k, d, &calm, 0.0)).collect();
        assert!(make.windows(2).all(|w| w[0] > w[1]), "{level:?}: estimate by distance {make:?}");
        let blow = windy(15.0);
        let into = fg_make_in(k, 50.0, &blow, -1.0);
        let behind = fg_make_in(k, 50.0, &blow, 1.0);
        assert!(
            into < behind && into < make[2],
            "{level:?}: 50 yards into {into:.3}, calm {:.3}, behind {behind:.3}",
            make[2]
        );
        assert!(fg_reach(k, &blow, -1.0) < fg_reach(k, &calm, 0.0), "{level:?}: a headwind shortens his reach");
    }
}

/// The coach's punt value starts the other team where a punt from there
/// really leaves them (nflverse 2024-25): a 41-yard net from deep in his
/// end, and about 88 yards out once he punts from their side of midfield,
/// not a touchback.
#[test]
fn the_punt_value_starts_where_punts_land() {
    assert_eq!(punt_start(40.0), 88.0);
    assert_eq!(punt_start(53.0), 88.0);
    assert_eq!(punt_start(70.0), 71.0);
    assert!(punt_start(80.0) < punt_start(60.0));
}

/// The rush on a field goal sells out more often the longer the kick, as
/// real blocks rise with the distance; it stays a minority call.
#[test]
fn the_field_goal_rush_sells_out_more_on_long_kicks() {
    assert!(fg_all_out(25.0) < fg_all_out(40.0) && fg_all_out(40.0) < fg_all_out(55.0));
    assert!(fg_all_out(70.0) <= 0.7 && fg_all_out(10.0) >= 0.03);
}

/// A kickoff fair caught inside the 25 (college from 2018) is the deep
/// man's catch: the line names him, and it is no return in his book
/// (sanity check, small bugs: "Returned 0 yards by #0").
#[test]
fn a_kickoff_fair_catch_names_its_catcher_and_is_no_return() {
    use crate::game::{PlayType, quick_game};
    let teams = synthetic_league(Level::FBS, 24, 77);
    let mut fair = 0;
    for g in 0..12 {
        let res = quick_game(&teams[2 * g], &teams[2 * g + 1], Level::FBS, 4_400_000 + g as u64);
        let kicks: Vec<_> = res.stats.plays.iter().filter(|r| r.kind == PlayType::Kickoff).collect();
        for r in &kicks {
            assert!(!r.why.contains("#0"), "{}", r.why);
            if r.fair_catch {
                fair += 1;
                let id = r.returner.expect("a fair catch is the deep man's");
                assert!(r.why.starts_with(&format!("Fair catch by #{id} ")), "{}", r.why);
                assert!(!r.touchback && r.return_yards == 0.0, "{}", r.why);
            }
        }
        // His book counts the kicks he brought out, never one he fair caught.
        let booked: u32 = res.stats.players.iter().flat_map(|t| t.values()).map(|l| l.kr).sum();
        let returned = kicks.iter().filter(|r| r.returner.is_some() && !r.fair_catch).count() as u32;
        assert_eq!(booked, returned);
    }
    assert!(fair > 0, "no kickoff was fair caught in 12 games");
}

/// A muffed punt is a live ball (engine gaps, the muff): the punting team
/// falls on some and the return team keeps others, the punting team never
/// runs with one, and a muff keeps its loose ball on the play log without
/// being a fumble in the box score.
#[test]
fn a_muffed_punt_is_a_live_ball() {
    use crate::game::sim::FumbleHow;
    use crate::game::{PlayType, quick_game};
    let (mut muffs, mut kept, mut lost) = (0, 0, 0);
    for level in [Level::NFL, Level::FBS] {
        let teams = synthetic_league(level, 32, 21);
        for g in 0..100u64 {
            let h = (g as usize * 7) % 32;
            let a = (g as usize * 11 + 3) % 32;
            let a = if a == h { (a + 1) % 32 } else { a };
            let res = quick_game(&teams[h], &teams[a], level, 4_500_000 + g);
            for p in res.stats.plays.iter().filter(|p| p.kind == PlayType::Punt && p.tend.muffed && !p.nullified) {
                muffs += 1;
                let note = p.fumble.expect("a muff keeps its loose ball");
                assert_eq!(note.how, FumbleHow::Muff, "{}", p.why);
                assert!(p.fumbled.is_none() && !p.fair_catch, "{}", p.why);
                assert!(p.why.contains("muffed"), "{}", p.why);
                match p.recovered.map(|id| p.side_of(id) == Some(p.offense)) {
                    Some(true) => {
                        lost += 1;
                        assert_eq!(note.ran, 0.0, "the punting team ran with a muff: {}", p.why);
                    }
                    Some(false) => kept += 1,
                    None => {}
                }
            }
        }
    }
    assert!(muffs >= 15, "only {muffs} muffed punts in 200 games");
    assert!(lost >= 3 && kept >= 3, "the punting team fell on {lost} of {muffs} muffs, the return team on {kept}");
}
