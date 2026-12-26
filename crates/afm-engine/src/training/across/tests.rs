//! Who is across: the size of it, who meets whom, and what it does to a
//! man's week and to his games. Generated players and test worlds only.

use super::*;
use crate::tests::legacy;
use crate::training::plan::{Contact, Gear, Period, neutral};
use crate::training::rules::Tier;

#[test]
fn a_better_man_teaches_more_until_he_wins_every_time() {
    let rep = |d: f64| worth(d) * USUAL;
    let table =
        [(-20.0, 0.91), (-12.0, 0.94), (-6.0, 1.0), (0.0, 1.06), (6.0, 1.09), (12.0, 1.1), (20.0, 1.1), (30.0, 1.0)];
    for (d, want) in table {
        assert!((rep(d) - want).abs() < 0.006, "{d}: {} not {want}", rep(d));
    }
    // Never under the floor, however far over his head.
    assert!((rep(80.0) - 0.9).abs() < 1e-9);
    // Real life allows about a tenth of a spread of growth: nobody's snaps
    // are worth more than a quarter past anybody else's.
    assert!((worth(20.0) / worth(-60.0) - 1.0) < 0.25);
}

#[test]
fn every_spot_faces_the_other_side_of_the_ball() {
    for pos in Position::ALL {
        let sum: f64 = faces(pos).iter().map(|x| x.1).sum();
        if pos.is_specialist() {
            assert!(faces(pos).is_empty());
            continue;
        }
        assert!((sum - 1.0).abs() < 1e-9, "{pos:?}: {sum}");
        let offense = |p: Position| p.index() <= Position::IOL.index();
        for &(other, _) in faces(pos) {
            assert_ne!(offense(pos), offense(other), "{pos:?} faces {other:?}");
        }
    }
}

/// A team whose starters are typical, its next men 8 points worse and the
/// rest 16.
fn rooms(level: Level) -> Rooms {
    let men = Position::ALL.into_iter().flat_map(|pos| {
        let n = crate::league::depth_slots(pos).starters;
        (0..3 * n).map(move |k| (pos, TYPICAL[level as usize][pos.index()] - 8.0 * (k / n) as f64))
    });
    Rooms::read(level, men)
}

#[test]
fn the_scout_team_meets_the_starters() {
    let r = rooms(Level::FBS);
    let typical = |pos: Position| TYPICAL[Level::FBS as usize][pos.index()];
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let n = crate::league::depth_slots(pos).starters;
        let [starter, next, young] = [0, 1, 2].map(|u| r.man(pos, u * n, typical(pos) - 8.0 * u as f64));
        // Each unit meets its own equals.
        for x in [starter, next, young] {
            assert!((f64::from(x.own) - worth(0.0)).abs() < 1e-6, "{pos:?} {x:?}");
        }
        // On the opponent's looks the young man meets men 16 points better
        // and the starter men 16 points worse.
        assert!((f64::from(young.scout) - worth(16.0)).abs() < 1e-6, "{pos:?} {young:?}");
        assert!((f64::from(starter.scout) - worth(-16.0)).abs() < 1e-6, "{pos:?} {starter:?}");
        assert!(next.scout < next.own);
        // The mix of the two by his week.
        assert_eq!(young.week(0.0), f64::from(young.own));
        assert!(young.week(0.5) > young.week(0.0) && young.week(0.5) < young.week(1.0));
    }
    // Nobody is across from a kicker, or on a team without a defense.
    assert_eq!(r.man(Position::K, 0, 60.0), Across::default());
    let alone = Rooms::read(Level::HS, [(Position::WR, 40.0)].into_iter());
    assert_eq!(alone.man(Position::WR, 0, 40.0), Across::default());
}

#[test]
fn a_short_room_fills_in_from_the_ones_above() {
    let typical = |pos: Position| TYPICAL[Level::HS as usize][pos.index()];
    let few = [(Position::CB, typical(Position::CB) + 5.0), (Position::S, typical(Position::S) + 5.0)];
    let r = Rooms::read(Level::HS, few.into_iter());
    // The third-string receiver meets the only corners there are.
    let x = r.man(Position::WR, 6, typical(Position::WR));
    assert!((f64::from(x.own) - worth(5.0)).abs() < 1e-6, "{x:?}");
}

#[test]
fn only_a_game_week_has_a_scout_team() {
    use crate::training::plan::Slot;
    let share = |tier, slot| {
        let wk = Week { days: neutral(tier, slot) };
        scout_share(&wk, slot == Slot::Camp)
    };
    for tier in [Tier::High, Tier::College, Tier::Pro] {
        let week = share(tier, Slot::Game);
        assert!(week[Role::Young as usize] > 0.1, "{tier:?} {week:?}");
        assert!(week[Role::Starter as usize] > 0.1, "{tier:?} {week:?}");
        assert!(week.iter().all(|x| (0.0..=1.0).contains(x)));
        assert_eq!(share(tier, Slot::Spring), [0.0; ROLES], "{tier:?}");
        assert_eq!(share(tier, Slot::Bye), [0.0; ROLES], "{tier:?}");
    }
    // A walkthrough is no snap against anybody.
    let mut p = Period::new(Kind::Team, 20, Gear::Helmets, Contact::Air);
    p.what = 1;
    assert!(scouts(p.kind, p.who, p.what));
    p.tempo = Tempo::Walk;
    let mut wk = Week::default();
    wk.days[1].periods.push(p);
    assert_eq!(scout_share(&wk, false), [0.0; ROLES]);
}

/// A real roster of the test world: the rooms' reads are near the usual
/// snap on average, and his page names men who play across from him.
#[test]
fn a_rosters_usual_man_learns_what_he_did() {
    for seat in ["nfl", "college"] {
        let w = legacy::seat(seat);
        let all: Vec<f64> = super::super::hours::spots(&w)
            .into_iter()
            .flatten()
            .filter(|s| s.across != Across::default())
            .map(|s| f64::from(s.across.own))
            .collect();
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        assert!((0.97..1.03).contains(&mean), "{seat}: {mean} of {}", all.len());
        let roster = w.training_team().unwrap().roster;
        let wr = *roster.iter().find(|&&i| w.people[i].player.position == Position::WR).unwrap();
        let m = met(&w, &roster, wr, 0.0).unwrap();
        assert!((1..=2).contains(&m.men.len()) && m.better <= m.men.len());
        assert!(m.men.iter().all(|&k| w.people[k].player.position == Position::CB));
    }
}

/// The same game, the men across from him moved: a star teaches him more
/// than a walk-on does.
#[test]
fn a_game_reads_the_men_on_the_field() {
    let teams = crate::game::synthetic::synthetic_league(Level::FBS, 2, 5);
    let one = |lift: f64| {
        let mut away = teams[1].clone();
        for p in &mut away.players {
            for a in Attr::ALL {
                p.attrs.set(a, (p.attrs.get(a) + lift).clamp(1.0, 99.0));
            }
        }
        // The plays of one game, read with those men in it.
        let r = crate::game::play_game(&crate::game::GameSetup::new(&teams[0], &teams[1], Level::FBS, 11));
        game(Level::FBS, &r.stats, [&teams[0], &away])
    };
    let (hard, easy) = (one(8.0), one(-8.0));
    let mine: Vec<u32> = teams[0]
        .players
        .iter()
        .filter(|p| !p.position.is_specialist() && hard.contains_key(&p.id))
        .map(|p| p.id)
        .collect();
    assert!(mine.len() >= 22);
    let mean = |m: &HashMap<u32, f32>| mine.iter().map(|id| f64::from(m[id])).sum::<f64>() / mine.len() as f64;
    assert!(mean(&hard) > mean(&easy) + 0.02, "{} {}", mean(&hard), mean(&easy));
}
