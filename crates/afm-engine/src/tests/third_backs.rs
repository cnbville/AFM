//! Who gets the places behind the first ones in an open career's NFL
//! (`docs/trials/undrafted-starters.md`): what a club holds a man for counts
//! there too, and a league whose safeties have all grown past its corners
//! still plays as many of each.

use std::sync::Arc;

use crate::attributes::Attr;
use crate::game::roster::GameTeam;
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, league_men, play_game, third_backs};
use crate::player::Level;
use crate::positions::Position;
use crate::same::Same;
use crate::spots::base_spots;

const LEVEL: Level = Level::NFL;

/// Snaps a play of the men `who` picks, by team and player, over some games.
fn on_field(teams: &[GameTeam], games: u64, who: &dyn Fn(usize, usize) -> bool) -> f64 {
    let n = teams.len() as u64;
    let (mut on, mut plays) = (0.0, 0.0);
    for g in 0..games {
        let (h, a) = ((g % n) as usize, ((g + 1 + g / n) % n) as usize);
        let r = play_game(&GameSetup::new(&teams[h], &teams[a], LEVEL, 8800 + g));
        for p in r.stats.plays.iter().filter(|p| (1..=4).contains(&p.down) && !p.on_field[1].is_empty()) {
            plays += 1.0;
            for &id in &p.on_field[1] {
                let man = |t: usize| teams[t].players.iter().position(|x| x.id == id).map(|i| (t, i));
                on += f64::from(u8::from(man(h).or_else(|| man(a)).is_some_and(|(t, i)| who(t, i))));
            }
        }
    }
    on / plays
}

/// A position's men on a team, the best first.
fn room(t: &GameTeam, pos: Position) -> Vec<usize> {
    let mut v: Vec<usize> = (0..t.players.len()).filter(|&i| t.players[i].position == pos).collect();
    v.sort_by(|&a, &b| t.players[b].overall_at(pos).same_cmp(&t.players[a].overall_at(pos)));
    v
}

#[test]
fn a_clubs_doubt_reaches_every_place_on_the_field() {
    let teams = synthetic_league(LEVEL, 8, 3);
    // The tackles' rotation is a wide one: five points move a man's share of
    // it, they don't bench him.
    for (pos, place, less) in [(Position::S, 2, 0.8), (Position::DT, 2, 0.9)] {
        let men: Vec<usize> = teams.iter().map(|t| room(t, pos)[place]).collect();
        let who = |t: usize, i: usize| men[t] == i;
        let before = on_field(&teams, 24, &who);
        let mut doubted = teams.clone();
        for (t, &i) in doubted.iter_mut().zip(&men) {
            (t.players[i].held, t.players[i].impression) = (-5.0, -5.0);
        }
        let after = on_field(&doubted, 24, &who);
        assert!(after < less * before, "{pos:?}: {before:.3} then {after:.3} of the snaps");
    }
}

#[test]
fn safeties_who_all_grew_dont_take_the_corners_place() {
    let mut teams = synthetic_league(LEVEL, 8, 3);
    let first = third_backs(&teams.iter().collect::<Vec<_>>());
    let safety = |teams: &[GameTeam]| {
        let is: Vec<Vec<bool>> =
            teams.iter().map(|t| t.players.iter().map(|p| p.position == Position::S).collect()).collect();
        on_field(teams, 24, &|t, i| is[t][i])
    };
    let before = safety(&teams);
    for p in teams.iter_mut().flat_map(|t| &mut t.players).filter(|p| p.position == Position::S) {
        for a in Attr::ALL {
            p.attrs.set(a, (p.attrs.get(a) + 5.0).min(99.0));
        }
        for v in &mut p.spot_r {
            *v += 5.0;
        }
        // Years behind the corners: he is on their list at no cost.
        for s in base_spots(Position::CB) {
            p.spots_played |= s.bit();
        }
    }
    let refs: Vec<&GameTeam> = teams.iter().collect();
    let now = third_backs(&refs);
    let mut men = league_men(&refs, LEVEL);
    let with = |men: crate::game::roster_fit::LeagueMen| {
        let (men, mut t) = (Arc::new(men), teams.clone());
        t.iter_mut().for_each(|t| t.league = Some(men.clone()));
        safety(&t)
    };
    let raw = with(men.clone());
    men.thirds = [0, 1, 2].map(|k| (now[k] - first[k]) as f32);
    let own = with(men);
    assert!(raw > before + 0.1, "by the ratings alone they take more places: {before:.2} then {raw:.2}");
    assert!(
        own - before < 0.25 * (raw - before),
        "beside their own league they don't: {before:.2}, {raw:.2} then {own:.2}"
    );
}
