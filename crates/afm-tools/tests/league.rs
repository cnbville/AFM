//! The test league (`afm_tools::league`): its men are the class sim's, one
//! man once on a team, rated like a world's depth chart, and a seed always
//! gives the same league. High school, whose class is the quickest to make.

use afm_engine::attributes::Attr;
use afm_engine::craft::Craft;
use afm_engine::game::roster::depth_chart;
use afm_engine::game::synthetic::typical_craft;
use afm_engine::player::Level;
use afm_engine::positions::{Position, overall_for};
use afm_tools::league::{test_league, test_league_people};

#[test]
fn a_test_team_is_rated_like_a_worlds() {
    let league = test_league(Level::HS, 32, 9);
    let first = |pos: Position| {
        let v: Vec<f64> =
            league.iter().map(|t| overall_for(pos, &t.players[depth_chart(t, 4.0).list(pos)[0]].attrs)).collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    // `league_chart.rs`: the best receiver 37.2, tackle 33.3, corner 35.2.
    for (pos, want) in [(Position::WR, 37.2), (Position::OT, 33.3), (Position::CB, 35.2)] {
        let got = first(pos);
        assert!((got - want).abs() < 3.0, "{pos:?}: {got:.1}, a world's {want}");
    }
    // Every team reads its men about the league's own, as in a world.
    assert!(league.iter().all(|t| t.league.is_some()));
}

#[test]
fn a_seed_gives_the_same_league_and_no_man_twice() {
    let (a, b) = (test_league_people(Level::HS, 8, 4), test_league_people(Level::HS, 8, 4));
    for ((t, men), (u, _)) in a.iter().zip(&b) {
        assert_eq!(t.players.len(), men.len());
        for ((g, h), p) in t.players.iter().zip(&u.players).zip(men) {
            assert_eq!((g.id, g.attrs.get(Attr::Speed)), (h.id, h.attrs.get(Attr::Speed)));
            assert_eq!(g.id, p.id);
        }
        let mut faces: Vec<_> = men.iter().map(|p| Attr::ALL.map(|x| p.attributes.get(x).to_bits())).collect();
        faces.sort();
        faces.dedup();
        assert_eq!(faces.len(), men.len(), "a man is on the team twice");
    }
}

/// A level plays as it did with flaws and tools in: the engine reads a man's
/// points against his level's typical starter's, who carries what the
/// level's men carry, so their mean read is about 0.
#[test]
fn flaws_and_tools_read_about_the_level() {
    let level = Level::HS;
    let league = test_league(level, 128, 9);
    let corners: Vec<_> = league
        .iter()
        .flat_map(|t| depth_chart(t, 4.0).list(Position::CB).iter().take(2).map(|&i| &t.players[i]).collect::<Vec<_>>())
        .collect();
    let mean = corners.iter().map(|p| p.craft_vs(Craft::Peeks, level, 0.0)).sum::<f64>() / corners.len() as f64;
    let typ = typical_craft(level, Position::CB, Craft::Peeks);
    assert!(typ < 0.0, "corners carry it: {typ}");
    assert!(mean.abs() < 0.6, "{mean}");
}
