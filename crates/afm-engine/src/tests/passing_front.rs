//! The passing-down front (nickel and dime sacks lane, 2026-12-22): the
//! tackles hold the early downs and a third edge comes inside on passing
//! downs, as real staffs do it, never over your own rotation of the line.

use crate::attributes::Attr;
use crate::game::roster::GameTeam;
use crate::game::synthetic::{synthetic_league, typical, typical_body};
use crate::game::{GameSetup, PlayType, play_game};
use crate::player::Level;
use crate::positions::Position;
use crate::world::tally::depth::dslot;

/// The test teams' line moved onto the level's typical men: each rating and
/// the weight shifted by what these teams' men are off them on average, so
/// the edges and tackles stand to each other as a real club's do.
fn typical_line(teams: &mut [GameTeam]) {
    for pos in [Position::DT, Position::EDGE] {
        let room = |t: &GameTeam| t.players.iter().filter(|p| p.position == pos).cloned().collect::<Vec<_>>();
        let men: Vec<_> = teams.iter().flat_map(room).collect();
        let mean =
            |f: &dyn Fn(&crate::game::roster::GamePlayer) -> f64| men.iter().map(f).sum::<f64>() / men.len() as f64;
        let off = Attr::ALL.map(|a| typical(Level::NFL, pos, a) - mean(&|p| p.a(a)));
        let pounds = typical_body(Level::NFL, pos).1 - mean(&|p| p.weight);
        for p in teams.iter_mut().flat_map(|t| &mut t.players).filter(|p| p.position == pos) {
            for a in Attr::ALL {
                p.attrs.set(a, p.a(a) + off[a.index()]);
            }
            p.weight += pounds;
        }
    }
}

/// Snaps of dropbacks with five or six backs, early and on third or fourth
/// and 7 or more, and how many had three men of the edge room on.
fn third_edges(teams: &[GameTeam], games: u64) -> [[f64; 2]; 2] {
    let mut n = [[0.0; 2]; 2];
    for g in 0..games {
        let (h, a) = ((g % 8) as usize, ((g + 1 + g / 8) % 8) as usize);
        let r = play_game(&GameSetup::new(&teams[h], &teams[a], Level::NFL, 7100 + g));
        for p in &r.stats.plays {
            let drop = matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
            let backs = p.roles[1].iter().filter(|&&s| (dslot::CBL..=dslot::SS).contains(&s)).count();
            let k = match (p.down, p.togo) {
                (1 | 2, _) => 0,
                (3 | 4, t) if t > 6.0 => 1,
                _ => continue,
            };
            if !drop || p.nullified || backs < 5 {
                continue;
            }
            let edge = |id: &u32| {
                [h, a].iter().any(|&t| {
                    teams[t]
                        .players
                        .iter()
                        .any(|x| x.id == *id && x.position == Position::EDGE && x.cross_cost(Position::DT) > 0.0)
                })
            };
            n[k][0] += 1.0;
            n[k][1] += (p.on_field[1].iter().filter(|&id| edge(id)).count() >= 3) as u8 as f64;
        }
    }
    n
}

#[test]
fn a_third_edge_comes_inside_on_passing_downs() {
    let mut teams = synthetic_league(Level::NFL, 8, 3);
    typical_line(&mut teams);
    let [early, long] = third_edges(&teams, 32).map(|x| x[1] / x[0]);
    // Real NFL nickel: 6.9% early, 31.7% on third and 7 or more.
    assert!(early < 0.2, "early downs: {early:.3}");
    assert!((0.2..0.6).contains(&long), "third and long: {long:.3}");
    // A line you rotate yourself plays as you set it.
    let mut mine = teams.clone();
    for t in &mut mine {
        let men: Vec<u32> = t.players.iter().filter(|p| p.position == Position::DT).map(|p| p.id).collect();
        t.prep.rotation = men.into_iter().map(|id| (id, 1)).collect();
    }
    let own = third_edges(&mine, 16)[1];
    assert!(own[1] / own[0] < 0.1, "your own rotation: {:.3}", own[1] / own[0]);
}
