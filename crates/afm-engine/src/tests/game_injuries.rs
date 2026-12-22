//! Engine gaps lane EG1 (`docs/design/engine-gaps.md`, items 1-3): every
//! collision can hurt both men, men get hurt with nobody touching them,
//! and a hurt man goes to the sideline and comes back after a few snaps,
//! a series or not at all, with the concussion rules of his level and era.

use std::collections::{HashMap, HashSet};

use crate::game::flow::CHECK_OFF;
use crate::game::rules::{Concussion, Rules};
use crate::game::sim::{Cause, InjuryKind};
use crate::game::synthetic::synthetic_league;
use crate::game::{GameResult, GameSetup, PlayRecord, PlayType, play_game, quick_game};
use crate::player::Level;
use crate::positions::Position;

#[test]
fn the_concussion_rules_follow_each_level_and_era() {
    let c = |l: Level, y: i32| Rules::for_year(l, y, false).concussion;
    assert!(c(Level::NFL, 2009).no_same_day && !c(Level::NFL, 2008).no_same_day, "the NFL from 2009");
    assert!(c(Level::FBS, 2010).no_same_day && !c(Level::FBS, 2009).no_same_day, "college from 2010");
    assert!(c(Level::HS, 2010).no_same_day && !c(Level::HS, 2009).no_same_day, "high school from 2010");
    assert!(
        c(Level::HS, 2020).removal_sits && !c(Level::FBS, 2020).removal_sits,
        "a removal sits the day in high school"
    );
    let now = |l: Level| c(l, 2025).caught;
    assert!(now(Level::NFL) > now(Level::FBS) && now(Level::FBS) > now(Level::HS));
    assert!(c(Level::NFL, 2000).caught < now(Level::NFL), "fewer were caught before the rule");
    assert!(c(Level::NFL, 1995).length < c(Level::NFL, 2005).length && c(Level::NFL, 2005).length < 1.0);
    assert_eq!(c(Level::NFL, 2008).checks, 0.0, "no checks of men who weren't hurt before the rule");
    assert!(c(Level::NFL, 2025).checks > c(Level::NFL, 2010).checks, "spotters from 2011");
}

/// A snap from scrimmage, where each side's own unit takes the field.
fn scrimmage(k: PlayType) -> bool {
    matches!(
        k,
        PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble | PlayType::Kneel | PlayType::Spike
    )
}

fn games(level: Level, n: u64, rules: Option<Rules>) -> (Vec<GameResult>, HashMap<u32, Position>) {
    let teams = synthetic_league(level, 2 * n as usize, 41);
    let pos: HashMap<u32, Position> = teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    let res = (0..n)
        .map(|g| {
            let (h, a) = (&teams[2 * g as usize], &teams[2 * g as usize + 1]);
            match rules {
                Some(r) => {
                    let mut s = GameSetup::new(h, a, level, 7_300_011 + g);
                    s.rules = r;
                    play_game(&s)
                }
                None => quick_game(h, a, level, 7_300_011 + g),
            }
        })
        .collect();
    (res, pos)
}

#[test]
fn every_kind_of_collision_hurts_and_linemen_get_hurt() {
    // 48 games: offensive linemen are hurt about 15 times in 24 games, and
    // eight sets of 24 on other seeds ran 9 to 20 on main (2026-12-09), so
    // 24 games put the floor inside the noise.
    let (res, pos) = games(Level::NFL, 48, None);
    let all: Vec<_> = res.iter().flat_map(|r| r.injuries.iter().map(|(_, i)| i)).collect();
    let causes: HashSet<Cause> = all.iter().map(|i| i.cause).collect();
    for c in [Cause::Tackled, Cause::Tackling, Cause::Block, Cause::Pile, Cause::Sprint, Cause::Plant] {
        assert!(causes.contains(&c), "no injury from {c:?} in 48 games: {causes:?}");
    }
    let line = all.iter().filter(|i| matches!(pos.get(&i.id), Some(Position::OT | Position::IOL))).count();
    assert!(line >= 18, "offensive linemen hurt {line} times in 48 games of {}", all.len());
    // About a quarter come with nobody touching him, as in real games:
    // strains on his running and plants on his cuts. (Ten sets of 24 games
    // on other seeds run 19-34% of about 100 injuries; sprint strains alone
    // run 4-16 a set, too few for a floor of their own.)
    let alone = all.iter().filter(|i| matches!(i.cause, Cause::Sprint | Cause::Plant)).count();
    let share = alone as f64 / all.len() as f64;
    assert!((0.12..0.40).contains(&share), "{alone} of {} injuries with nobody touching him", all.len());
}

/// 48 games: the starters back with snaps left are a handful a set, and
/// ten sets of 24 games on other seeds gave 3 to 9 on main 8686bae and 1 to
/// 9 with the kick fouls lane's games (the test's own set 3 and 2), so a
/// floor on 24 games fell to any engine change that reshuffled the draws.
#[test]
fn hurt_men_come_back_but_never_from_a_torn_ligament_or_a_concussion() {
    let (res, _) = games(Level::NFL, 48, None);
    let (mut back, mut checked) = (0, 0);
    for r in &res {
        // A man can be hurt twice in a game: the nth injury of his is on the
        // nth play that hurt him.
        let mut seen: HashMap<u32, usize> = HashMap::new();
        for (team, i) in &r.injuries {
            let nth = seen.entry(i.id).or_default();
            let k = *nth;
            *nth += 1;
            let Some(b) = i.back else { continue };
            back += 1;
            assert!(b >= 1, "he sits at least a play");
            assert!(!i.plays_on, "he went off");
            assert!(
                !matches!(
                    i.kind,
                    InjuryKind::Acl | InjuryKind::Achilles | InjuryKind::Fracture | InjuryKind::Concussion
                ),
                "{:?} came back in today's NFL",
                i.kind
            );
            // A starter back in is on the field again when his unit has
            // snaps left after his time on the sideline (a quarterback back
            // at the two-minute warning may never see the ball again). He
            // can play from the snap after his last one sitting.
            let plays = &r.stats.plays;
            let side = (plays.iter().enumerate())
                .filter(|(_, p)| p.injuries.iter().any(|x| x.id == i.id))
                .nth(k)
                .map(|(n, _)| n)
                .unwrap();
            let hurt = &plays[side];
            let on_offense = hurt.on_field[0].contains(&i.id);
            let unit = |p: &PlayRecord| scrimmage(p.kind) && (p.offense == *team) == on_offense;
            let on = |p: &PlayRecord| p.on_field.iter().any(|f| f.contains(&i.id));
            let before: Vec<&PlayRecord> = plays[..=side].iter().filter(|p| unit(p)).collect();
            let after: Vec<&PlayRecord> =
                plays[side + 1..].iter().filter(|p| p.n > hurt.n + b as u32 && unit(p)).collect();
            let starter = before.len() >= 10 && 2 * before.iter().filter(|p| on(p)).count() >= before.len();
            if unit(hurt) && starter && after.len() >= 10 {
                checked += 1;
                assert!(
                    after.iter().any(|p| on(p)),
                    "team {team}: {} back after {b} plays but never on the field in {} snaps",
                    i.id,
                    after.len()
                );
            }
        }
        // A man cleared by a concussion check sits the exam out first.
        for (_, id, b) in &r.checks {
            if let Some(b) = b {
                assert!(*b as f64 >= CHECK_OFF, "{id} back {b} plays after a check");
            }
        }
    }
    assert!(back >= 5, "only {back} men came back in 48 games");
    assert!(checked >= 3, "only {checked} starters came back with snaps left in 48 games");
    let cleared: usize = res.iter().map(|r| r.checks.iter().filter(|c| c.2.is_some()).count()).sum();
    assert!(cleared >= 5, "only {cleared} men cleared by a concussion check came back");
}

/// 120 games: 18% of concussions go back in (188 of 1,035 over 40 sets of
/// 60 games, 2026-12-22), about 5 a set of 60 and none in one of the 40, so
/// 60 games fell to an engine change that reshuffled the draws.
#[test]
fn before_the_rule_a_concussed_man_could_go_back_in() {
    let mut old = Rules::for_level(Level::NFL);
    old.concussion = Concussion::for_year(Level::NFL, 2005);
    let (res, _) = games(Level::NFL, 120, Some(old));
    let heads: Vec<_> = res
        .iter()
        .flat_map(|r| r.injuries.iter().map(|(_, i)| i))
        .filter(|i| i.kind == InjuryKind::Concussion)
        .collect();
    assert!(!heads.is_empty());
    assert!(heads.iter().any(|i| i.back.is_some()), "none of {} concussions went back in", heads.len());
    assert!(res.iter().all(|r| r.checks.is_empty()), "no checks before the rule");
}

#[test]
fn a_high_school_check_sits_the_rest_of_the_game() {
    let (res, _) = games(Level::HS, 30, None);
    let checks: Vec<_> = res.iter().flat_map(|r| r.checks.iter()).collect();
    assert!(checks.iter().all(|c| c.2.is_none()), "a high school removal comes back");
}

/// Time out on the game pages: a bruise of a few days reads in days, never
/// "about 0 weeks", and a long one in whole weeks (sanity check, small
/// bugs).
#[test]
fn time_out_reads_in_days_under_two_weeks() {
    use crate::game::sim::{Injury, out_for};
    let hurt = |weeks: f64| Injury {
        side: 0,
        p: 0,
        id: 1,
        kind: InjuryKind::Bruise,
        weeks,
        plays_on: false,
        back: None,
        cause: Cause::default(),
        held: false,
        again: None,
        played: 0,
    };
    assert_eq!(out_for(hurt(0.05).days()), "1 day");
    assert_eq!(out_for(hurt(0.4).days()), "3 days");
    assert_eq!(out_for(hurt(1.5).days()), "11 days");
    assert_eq!(out_for(hurt(2.0).days()), "2 weeks");
    assert_eq!(out_for(hurt(6.3).days()), "6 weeks");
    assert_eq!(out_for(0), "1 day");
}

/// The sideline's call reads its staff and the game (`game::sideline`;
/// `GAPS.md`, "The sideline call reads the injury and his toughness
/// only"): in a plain regular-season game a typical staff makes engine
/// gaps item 3's call; a playoff game or a close one late sends more men
/// back and keeps more playing through it; a sharper staff reads an injury
/// closer, sees more of a man playing hurt and catches more concussions;
/// a cleared man is held out once the game is decided, either side of it.
#[test]
fn the_sideline_call_reads_the_staff_and_the_game() {
    use crate::game::flow::{BACK_A, BACK_B, BACK_TOUGH};
    use crate::game::garbage::comeback_z;
    use crate::game::sideline::*;
    // A plain game and a typical staff: engine gaps item 3's call.
    for (w, t) in [(0.1, 10.0), (0.43, 14.0), (1.0, 6.0)] {
        let item3 = BACK_A - BACK_B * w + BACK_TOUGH * (t - 10.0);
        assert!((back_logit(w, t, PLAIN) - item3).abs() < 1e-12);
        let on: f64 = 0.15 + 0.035 * t - 0.12 * w;
        assert!((play_on(w, t, PLAIN, 0.0) - on.clamp(0.0, 0.95)).abs() < 1e-12);
    }
    assert!((caught(0.92, 0.0) - 0.92).abs() < 1e-12);
    assert!((back_before_rule(0.495, PLAIN) - 0.495).abs() < 1e-9);
    // The day: a man read at four days goes back about half the time in a
    // plain game and two times in three in a playoff game.
    let four = 4.0 / 7.0;
    let plain = logistic(back_logit(four, 10.0, PLAIN));
    let playoff = logistic(back_logit(four, 10.0, 0.8));
    assert!((0.48..0.58).contains(&plain) && (0.64..0.72).contains(&playoff), "{plain} {playoff}");
    assert!(play_on(0.3, 10.0, 0.8, 0.0) > play_on(0.3, 10.0, PLAIN, 0.0));
    assert!(back_before_rule(0.495, 1.0) > 0.495);
    // The staff: a sharper one reads closer, sees more of a man playing
    // hurt and catches more concussions; the NFL's sideline reads closest
    // and high school's widest.
    for l in [Level::HS, Level::SmallCollege, Level::FCS, Level::FBS, Level::NFL] {
        assert!(read_spread(l, 5.0) < read_spread(l, 0.0) && read_spread(l, 0.0) < read_spread(l, -5.0));
    }
    assert!(read_spread(Level::NFL, 0.0) < read_spread(Level::FBS, 0.0));
    assert!(read_spread(Level::FBS, 0.0) < read_spread(Level::HS, 0.0));
    assert!(play_on(1.0, 10.0, PLAIN, 5.0) < play_on(1.0, 10.0, PLAIN, -5.0));
    assert!(caught(0.6, 4.0) > 0.6 && caught(0.6, -4.0) < 0.6);
    // The score: none held in a game in doubt; about half up 21 at an NFL
    // halftime; all of them up or down 35.
    let z = |lead: i32, left: f64| comeback_z(lead, left, 3600.0);
    assert_eq!(hold(Level::NFL, z(7, 600.0)), 0.0);
    let half = hold(Level::NFL, z(21, 1800.0));
    assert!((0.3..0.6).contains(&half), "{half}");
    assert_eq!(hold(Level::NFL, z(35, 1800.0)), 1.0);
    assert_eq!(hold(Level::NFL, z(-35, 1800.0)), 1.0);
    assert!(hold(Level::HS, z(21, 1800.0)) > half, "high school pulls sooner");
}

/// A cleared man held out with the game decided never goes back in, and
/// only a man who went off is held (high school, where the blowouts are).
#[test]
fn a_cleared_man_sits_out_a_decided_game() {
    let (res, _) = games(Level::HS, 60, None);
    let held: Vec<_> = res.iter().flat_map(|r| r.injuries.iter().map(|(_, i)| i)).filter(|i| i.held).collect();
    assert!(!held.is_empty(), "nobody held out in 60 high school games");
    assert!(held.iter().all(|i| i.back.is_none() && !i.plays_on), "a held man went back in or played on");
}
