//! Kicking units on the field.

use std::collections::HashSet;

use crate::game::quick_game;
use crate::game::stats::{PlayRecord, PlayType};
use crate::game::synthetic::synthetic_league;
use crate::player::Level;
use crate::positions::Position;

/// Field goal, extra point and punt units are 11 men with the long snapper
/// (and the holder on a kick), so the snapper logs his games. He used to be
/// left off the list: he played no snaps, his seasons went uncounted and a
/// starting snapper's year read as a redshirt.
#[test]
fn long_snapper_is_on_the_kicking_units() {
    for level in [Level::HS, Level::FBS, Level::NFL] {
        let teams = synthetic_league(level, 32, 11);
        let mut kicks = 0;
        for g in 0..12 {
            let (h, a) = (g * 2, g * 2 + 1);
            let res = quick_game(&teams[h], &teams[a], level, 9_100_007 + g as u64);
            let s = &res.stats;
            let snappers = [h, a].map(|t| {
                teams[t].players.iter().filter(|p| p.position == Position::LS).map(|p| p.id).collect::<Vec<u32>>()
            });
            // A snapper who leaves the game is replaced (the next best snap),
            // so only one who played it through must be on the unit: not one
            // who was hurt, pulled for a concussion check (he may come back
            // cleared a few snaps on) or thrown out.
            let left: HashSet<u32> = res
                .injuries
                .iter()
                .map(|(_, i)| i.id)
                .chain(res.checks.iter().map(|c| c.1))
                .chain(s.plays.iter().flat_map(|r| r.fire.ejected.iter().copied()))
                .collect();
            let mut kicked = [false; 2];
            for r in &s.plays {
                if !matches!(r.kind, PlayType::FieldGoal | PlayType::ExtraPoint | PlayType::Punt) {
                    continue;
                }
                kicks += 1;
                let on = &r.on_field[0];
                let distinct: HashSet<u32> = on.iter().copied().collect();
                assert_eq!(on.len(), 11, "{level:?} game {g}: {:?} unit has {} men", r.kind, on.len());
                assert_eq!(distinct.len(), 11, "{level:?} game {g}: a man listed twice on the {:?} unit", r.kind);
                if level != Level::HS && snappers[r.offense].iter().all(|id| !left.contains(id)) {
                    assert!(
                        snappers[r.offense].iter().any(|id| on.contains(id)),
                        "{level:?} game {g}: no long snapper on the {:?} unit",
                        r.kind
                    );
                }
                kicked[r.offense] = true;
            }
            for side in 0..2 {
                if kicked[side] {
                    for id in &snappers[side] {
                        let st = s.players[side].get(id).map_or(0, |l| l.snaps_st);
                        assert!(st > 0, "{level:?} game {g}: long snapper {id} logged no snaps");
                    }
                }
            }
        }
        assert!(kicks >= 100, "{level:?}: only {kicks} kicks in 12 games");
    }
}

/// A team with no long snapper whose best snap is its backup kicker: when
/// the starting kicker is hurt, the backup kicks and someone else snaps, so
/// no man is on the unit twice.
#[test]
fn the_kicker_never_snaps_to_himself() {
    use crate::attributes::Attr;
    use crate::game::flow::kick_unit_men;
    let mut team = synthetic_league(Level::FBS, 1, 21).remove(0);
    team.players.retain(|p| p.position != Position::LS);
    let k1 = team.players.iter().position(|p| p.position == Position::K).unwrap();
    let mut k2 = team.players[k1].clone();
    k2.id = team.players.iter().map(|p| p.id).max().unwrap() + 1;
    k2.attrs.add(Attr::ShortKickAccuracy, -(15.0));
    k2.attrs.add(Attr::LongKickAccuracy, -(15.0));
    k2.attrs.add(Attr::KickPower, -(15.0));
    k2.attrs.add(Attr::Composure, -(15.0));
    k2.attrs.set(Attr::LongSnapping, team.players.iter().map(|p| p.a(Attr::LongSnapping)).fold(0.0, f64::max) + 5.0);
    team.players.push(k2);
    let k2 = team.players.len() - 1;
    // With everyone fit the backup kicker is the snapper.
    let [k, _, sn] = kick_unit_men(&team, &[]);
    assert_eq!((k, sn), (k1, k2));
    // The starter is hurt: the backup kicks, and the snap goes to someone else.
    let [k, p, sn] = kick_unit_men(&team, &[k1]);
    assert_eq!(k, k2);
    assert!(sn != k && sn != p, "kicker {k}, punter {p}, snapper {sn}");
}

/// With the punter hurt the backup quarterback holds. A benched starter
/// drops to second on the chart, behind the man who took his place, and he
/// held as if he were the backup: he stays off the field while another
/// quarterback can go.
#[test]
fn a_benched_quarterback_does_not_hold_for_kicks() {
    use crate::game::flow::kick_holder;
    use crate::game::roster::depth_chart;
    let team = synthetic_league(Level::FBS, 1, 21).remove(0);
    let punter = team.players.iter().position(|p| p.position == Position::P).unwrap();
    let qbs = depth_chart(&team, 99.0).list(Position::QB).to_vec();
    assert!(qbs.len() >= 3, "{} quarterbacks", qbs.len());
    let (one, two, three) = (qbs[0], qbs[1], qbs[2]);
    assert_eq!(kick_holder(&team, &[], &[(one, two)]), punter);
    assert_eq!(kick_holder(&team, &[punter], &[]), two);
    assert_eq!(kick_holder(&team, &[punter], &[(one, two)]), three);
    // With the third man hurt as well, the one who is playing holds; the
    // benched man does only when nobody else at his spot is left.
    assert_eq!(kick_holder(&team, &[punter, three], &[(one, two)]), two);
    let others: Vec<usize> = std::iter::once(punter).chain(qbs[1..].iter().copied()).collect();
    assert_eq!(kick_holder(&team, &others, &[(one, two)]), one);
}

/// An arena roster of 24 in a blowout, with its returners and three more
/// hurt and every other man pulled: the pulled starters come back for the
/// return unit, so a kickoff always has someone to field it (a test world's
/// arena game crashed on a kickoff to an empty unit).
#[test]
fn a_thin_roster_fields_its_kick_units_in_a_blowout() {
    use crate::game::flow::kick_unit_with;
    use Position::*;
    let full = synthetic_league(Level::NFL, 1, 7).remove(0);
    let keep = |pos: Position| match pos {
        WR | IOL => 4,
        RB | EDGE | DT | LB => 2,
        CB => 3,
        LS | P => 0,
        _ => 1,
    };
    let mut players = Vec::new();
    for pos in Position::ALL {
        players.extend(full.players.iter().filter(|p| p.position == pos).take(keep(pos)).cloned());
    }
    let team = crate::game::GameTeam::new(full.name.clone(), players, full.staff);
    let n = team.players.len();
    assert_eq!(n, 24);
    let out: Vec<usize> = (0..n).filter(|&i| matches!(team.players[i].position, RB | WR)).take(5).collect();
    let benched: Vec<usize> = (0..n).filter(|i| !out.contains(i)).collect();
    for receiving in [true, false] {
        let on = kick_unit_with(&team, &out, &benched, receiving, 8);
        assert_eq!(on.len(), 8, "receiving {receiving}: {on:?}");
        assert!(on.iter().all(|i| !out.contains(i)), "a hurt man on the unit: {on:?}");
        assert_eq!(on.iter().collect::<HashSet<_>>().len(), 8, "a man listed twice: {on:?}");
    }
}

/// A fake punt is played by the punt units (update 2, G18; R25): the punt
/// team stays on with its punter against the punt return team, and the
/// ball goes to the up-back, never the punter or a quarterback.
#[test]
fn a_fake_punt_is_played_by_the_punt_units() {
    for level in [Level::FBS, Level::NFL] {
        let mut teams = synthetic_league(level, 32, 13);
        for t in teams.iter_mut() {
            t.prep.teams.fake = 2;
        }
        // 32 games, two on each pair: the test leagues fake about 0.4 punts
        // a game at the NFL, so 16 games drew 3 to 9 by the stream and a
        // floor of 4 failed whenever the games changed.
        let mut fakes = 0;
        for g in 0..32 {
            let (h, a) = ((g % 16) * 2, (g % 16) * 2 + 1);
            let res = quick_game(&teams[h], &teams[a], level, 7_300_003 + g as u64);
            // A punter who leaves the game (hurt, pulled for a concussion
            // check or thrown out) is replaced by the kicker, as real teams
            // do (`Side::punter`), so a fake after it has the kicker in his
            // place (NFL game 28 since the fastest receiver lines up deep:
            // the punter hurt, a fake 22 plays later).
            let left: HashSet<u32> = res
                .injuries
                .iter()
                .map(|(_, i)| i.id)
                .chain(res.checks.iter().map(|c| c.1))
                .chain(res.stats.plays.iter().flat_map(|r| r.fire.ejected.iter().copied()))
                .collect();
            // A fake the punter was to throw is a run only when he never got
            // it off: a snap he drops is his own carry.
            let runs = |r: &&PlayRecord| r.kind == PlayType::Run && !r.call.contains("the punter throws");
            for r in res.stats.plays.iter().filter(|r| r.call_why.starts_with("a fake punt")).filter(runs) {
                fakes += 1;
                let o = [h, a][r.offense];
                let pos = |id: u32| teams[o].players.iter().find(|p| p.id == id).map(|p| p.position);
                let stand_in =
                    teams[o].players.iter().filter(|p| p.position == Position::P).all(|p| left.contains(&p.id));
                let legs: &[Position] = if stand_in { &[Position::P, Position::K] } else { &[Position::P] };
                assert_eq!(r.on_field[0].len(), 11, "{level:?} game {g}: the punt team");
                assert_eq!(r.on_field[1].len(), 11, "{level:?} game {g}: the return team");
                assert!(
                    r.on_field[0].iter().any(|&id| pos(id).is_some_and(|p| legs.contains(&p))),
                    "{level:?} game {g}: no punter"
                );
                assert!(
                    r.on_field[0].iter().all(|&id| pos(id) != Some(Position::QB)),
                    "{level:?} game {g}: a quarterback"
                );
                let c = r.carrier.expect("the up-back carries");
                assert!(r.on_field[0].contains(&c), "{level:?} game {g}: the carrier is on the punt team");
                assert!(
                    !matches!(pos(c), Some(Position::P | Position::QB)),
                    "{level:?} game {g}: {:?} carried",
                    pos(c)
                );
                assert_eq!(r.personnel, "punt");
            }
        }
        assert!(fakes >= 8, "{level:?}: only {fakes} fake punts in 32 games");
    }
}

/// Kickoffs are covered by the bench (realism audit item 3): the men who
/// run the kick down and tackle in space, picked on Speed first, and a
/// starter only when the bench runs out of men who can. Block Shedding used
/// to count a quarter and a starter gave up 10 points, so starting edges
/// and tackles covered kicks and the best of them added 10 to 16 tackles a
/// season there.
#[test]
fn kickoffs_are_covered_by_the_bench() {
    use crate::game::flow::{kick_unit_with, starters_of};
    for level in [Level::FBS, Level::NFL] {
        let teams = synthetic_league(level, 32, 7);
        let (mut spots, mut starters, mut blockers, mut tackles) = (0, 0, 0, 0);
        for t in &teams {
            let first = starters_of(t);
            let on = kick_unit_with(t, &[], &[], false, 11);
            assert_eq!(on.len(), 11, "{level:?}: {}", t.name);
            assert_eq!(t.players[on[0]].position, Position::K, "{level:?}: the kicker first");
            for &i in &on[1..] {
                spots += 1;
                starters += first.contains(&i) as u32;
                blockers += matches!(t.players[i].position, Position::OT | Position::IOL) as u32;
                tackles += (t.players[i].position == Position::DT) as u32;
            }
        }
        // A healthy roster has the bench for it: 0 and 1 starters in 320
        // spots on these leagues, no blocker, and a backup tackle in 19 and
        // 8 of them.
        assert!(starters * 50 <= spots, "{level:?}: {starters} starters in {spots} coverage spots");
        assert_eq!(blockers, 0, "{level:?}: offensive linemen cover kickoffs");
        assert!(tackles * 10 <= spots, "{level:?}: {tackles} tackles in {spots} coverage spots");
    }
}

/// The punt team is made up as real ones are (realism audit item 3, who
/// makes the tackle): the gunners, three linebackers, a tight end, a safety
/// as the personal protector, a back and one more who covers, with the
/// punter and the snapper. Real NFL 2023-24 punt teams carry no offensive
/// linemen and 1.5 safeties; the unit used to carry two guards and no
/// safety behind the gunners. The protector comes off the safeties' depth
/// list, so now and then he is a corner listed behind them, or the next
/// back up when a decided game has the safeties pulled.
#[test]
fn the_punt_team_carries_no_linemen() {
    for level in [Level::FBS, Level::NFL] {
        let teams = synthetic_league(level, 32, 19);
        let (mut punts, mut linemen, mut safeties) = (0u32, 0u32, 0u32);
        for g in 0..16 {
            let (h, a) = (g * 2, g * 2 + 1);
            let res = quick_game(&teams[h], &teams[a], level, 6_200_011 + g as u64);
            for r in res.stats.plays.iter().filter(|r| r.kind == PlayType::Punt && !r.call_why.starts_with("a fake")) {
                let o = [h, a][r.offense];
                let pos = |id: &u32| teams[o].players.iter().find(|p| p.id == *id).map(|p| p.position);
                punts += 1;
                // With the long snapper out, the best free snapper takes the
                // snap (`Side::snapper`), most often a center: that one
                // lineman is the stand-in real teams use, not the unit.
                let snapper_out = !r.on_field[0].iter().any(|id| pos(id) == Some(Position::LS));
                let ol =
                    r.on_field[0].iter().filter(|id| matches!(pos(id), Some(Position::OT | Position::IOL))).count();
                linemen += ol.saturating_sub(snapper_out as usize) as u32;
                safeties += r.on_field[0].iter().filter(|id| pos(id) == Some(Position::S)).count() as u32;
            }
        }
        println!("{level:?}: {punts} punts, {linemen} offensive linemen, {safeties} safeties on the punt team");
        assert!(punts >= 40, "{level:?}: only {punts} punts");
        assert_eq!(linemen, 0, "{level:?}: offensive linemen on the punt team");
        assert!(safeties * 5 >= punts * 4, "{level:?}: {safeties} safeties on {punts} punts");
    }
}
