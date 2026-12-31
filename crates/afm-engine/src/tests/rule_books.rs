//! Each level's rule book for fouls and kicks (engine gaps lane EG5,
//! items 23-25, `game/fouls.rs`): the spec's examples, by book and era.

use crate::game::Rules;
use crate::game::fouls::{self, Fouls, Play};
use crate::game::sim::{Foul, FoulKind};
use crate::player::Level;

fn foul(kind: FoulKind, side: usize, at: f64) -> Foul {
    Foul { kind, side, player: 1, at }
}

/// A pass play from `los` (the offense's frame) that fell incomplete.
fn incomplete(los: f64) -> Play {
    Play { los, end: los, goal: 100.0, run: false, complete: false, turnover: false, crossed: true, trying: false }
}

#[test]
fn penalty_yards_and_first_downs_by_book_and_era() {
    use FoulKind as K;
    let p = |b: Fouls, y: i32, k: FoulKind, side: usize, crossed: bool| {
        let x = fouls::penalty(b, y, k, side, crossed);
        (x.yards, x.first_down)
    };
    // Defensive holding: the NFL's 5 and a first down; college's 10, a
    // first down on every call from 2022 and before only on a pass that
    // crossed the line; high school's 10 and none.
    assert_eq!(p(Fouls::Nfl, 2025, K::DefensiveHolding, 1, false), (5.0, true));
    assert_eq!(p(Fouls::Ncaa, 2023, K::DefensiveHolding, 1, false), (10.0, true));
    assert_eq!(p(Fouls::Ncaa, 2019, K::DefensiveHolding, 1, false), (10.0, false));
    assert_eq!(p(Fouls::Ncaa, 2019, K::DefensiveHolding, 1, true), (10.0, true));
    assert_eq!(p(Fouls::Nfhs, 2025, K::DefensiveHolding, 1, true), (10.0, false));
    // Offensive pass interference: 10 in the NFL, 15 below it.
    assert_eq!(p(Fouls::Nfl, 2025, K::OffensivePassInterference, 0, true).0, 10.0);
    assert_eq!(p(Fouls::Ncaa, 2025, K::OffensivePassInterference, 0, true).0, 15.0);
    // The NCAA's came down to 10 in 2026.
    assert_eq!(p(Fouls::Ncaa, 2026, K::OffensivePassInterference, 0, true).0, 10.0);
    assert_eq!(p(Fouls::Ncaa, 0, K::OffensivePassInterference, 0, true).0, 10.0);
    assert_eq!(p(Fouls::Nfhs, 2026, K::OffensivePassInterference, 0, true).0, 15.0);
    assert_eq!(p(Fouls::Nfhs, 2025, K::OffensivePassInterference, 0, true).0, 15.0);
    // NFHS pass interference: a first down only through 2012.
    assert!(p(Fouls::Nfhs, 2012, K::PassInterference, 1, true).1);
    assert!(!p(Fouls::Nfhs, 2013, K::PassInterference, 1, true).1);
    // NFHS: a personal foul is 15 yards without the first down; roughing
    // the passer keeps it.
    assert_eq!(p(Fouls::Nfhs, 2025, K::UnnecessaryRoughness, 1, false), (15.0, false));
    assert_eq!(p(Fouls::Nfhs, 2025, K::RoughingPasser, 1, false), (15.0, true));
    assert_eq!(p(Fouls::Ncaa, 2025, K::FaceMask, 1, false), (15.0, true));
    // Illegal use of hands: the offense's 10; the defense's the NFL's 5 and
    // a first down, holding's 10 elsewhere.
    assert_eq!(p(Fouls::Nfl, 2025, K::IllegalUseOfHands, 0, false), (10.0, false));
    assert_eq!(p(Fouls::Nfl, 2025, K::IllegalUseOfHands, 1, false), (5.0, true));
    assert_eq!(p(Fouls::Ncaa, 2025, K::IllegalUseOfHands, 1, false), (10.0, true));
    // Twelve men: 5 yards, illegal participation's 15 under NFHS.
    assert_eq!(p(Fouls::Ncaa, 2025, K::TooManyMen, 1, false).0, 5.0);
    assert_eq!(p(Fouls::Nfhs, 2025, K::TooManyMen, 1, false).0, 15.0);
    // Grounding costs the down at every level.
    assert!(fouls::penalty(Fouls::Ncaa, 2025, K::IntentionalGrounding, 0, false).loss_of_down);
    // Unsportsmanlike conduct: 15 yards; the defense's a first down in the
    // NFL and college, not under NFHS rules.
    assert_eq!(p(Fouls::Nfl, 2025, K::UnsportsmanlikeConduct, 1, false), (15.0, true));
    assert_eq!(p(Fouls::Ncaa, 2025, K::UnsportsmanlikeConduct, 1, false), (15.0, true));
    assert_eq!(p(Fouls::Nfhs, 2025, K::UnsportsmanlikeConduct, 1, false), (15.0, false));
    assert_eq!(p(Fouls::Nfl, 2025, K::UnsportsmanlikeConduct, 0, false), (15.0, false));
}

#[test]
fn the_spec_examples() {
    let nfl = Rules::for_level(Level::NFL);
    let hs = Rules::for_level(Level::HS);
    // A high school offense in an NFHS state on 3rd and 20 draws pass
    // interference: 15 from the previous spot and no first down (3rd and 5).
    let m = fouls::defense(&hs, &foul(FoulKind::PassInterference, 1, 62.0), &incomplete(30.0));
    assert_eq!((m.spot, m.first_down), (45.0, false));
    // Roughing the passer on an incompletion from the 20: the 10, half the
    // distance (the old table gave the 5).
    let m = fouls::defense(&nfl, &foul(FoulKind::RoughingPasser, 1, 70.0), &incomplete(80.0));
    assert_eq!(m.spot, 90.0);
    // Defensive holding from the 6: the 3 (half the distance), not the 1.
    let m = fouls::defense(&nfl, &foul(FoulKind::DefensiveHolding, 1, 99.0), &incomplete(94.0));
    assert_eq!(m.spot, 97.0);
    // A hold in the end zone, the line at the 6: a safety, not the 3.
    let m = fouls::offense(&nfl, &foul(FoulKind::OffensiveHolding, 0, -1.0), &incomplete(6.0));
    assert!(m.safety);
    // NFL pass interference in the end zone: the 1.
    let m = fouls::defense(&nfl, &foul(FoulKind::PassInterference, 1, 104.0), &incomplete(80.0));
    assert_eq!(m.spot, 99.0);
    // College: 15 from the previous spot at most, the 2 in the end zone.
    let fbs = Rules::for_level(Level::FBS);
    let m = fouls::defense(&fbs, &foul(FoulKind::PassInterference, 1, 70.0), &incomplete(30.0));
    assert_eq!(m.spot, 45.0);
    let m = fouls::defense(&fbs, &foul(FoulKind::PassInterference, 1, 105.0), &incomplete(90.0));
    assert_eq!(m.spot, 98.0);
}

#[test]
fn fouls_during_a_run_and_grounding() {
    let nfl = Rules::for_level(Level::NFL);
    let fbs = Rules::for_year(Level::FBS, 2024, false);
    let hs = Rules::for_year(Level::HS, 2024, false);
    // A defensive hold on a run that ended 8 yards past the line: marked
    // from the end of the run, the yards standing.
    let run = Play {
        los: 40.0,
        end: 48.0,
        goal: 100.0,
        run: true,
        complete: false,
        turnover: false,
        crossed: false,
        trying: false,
    };
    let m = fouls::defense(&fbs, &foul(FoulKind::DefensiveHolding, 1, 45.0), &run);
    assert!(m.stands && m.spot == 58.0);
    // A hold by the offense 4 yards past the line on that run: from its
    // spot; one behind the line from the previous spot (NFHS before 2023
    // from its spot).
    let m = fouls::offense(&nfl, &foul(FoulKind::OffensiveHolding, 0, 44.0), &run);
    assert_eq!(m.spot, 34.0);
    let m = fouls::offense(&nfl, &foul(FoulKind::OffensiveHolding, 0, 37.0), &run);
    assert_eq!(m.spot, 30.0);
    let old_hs = Rules::for_year(Level::HS, 2021, false);
    let m = fouls::offense(&old_hs, &foul(FoulKind::OffensiveHolding, 0, 37.0), &run);
    assert_eq!(m.spot, 27.0);
    // Grounding from the 40, thrown from the 33: the NFL's 10 from the line
    // (the 30), college's spot of the pass (the 33), high school's 5 from
    // it (the 28); thrown from the 27, the NFL takes the spot of the pass.
    let g = |r: &Rules, at: f64| fouls::offense(r, &foul(FoulKind::IntentionalGrounding, 0, at), &incomplete(40.0));
    assert_eq!(g(&nfl, 33.0).spot, 30.0);
    assert_eq!(g(&fbs, 33.0).spot, 33.0);
    assert_eq!(g(&hs, 33.0).spot, 28.0);
    assert_eq!(g(&nfl, 27.0).spot, 27.0);
    assert!(g(&fbs, 33.0).loss_of_down);
    // From his own end zone: a safety.
    assert!(g(&nfl, -2.0).safety);
}

#[test]
fn kick_rules_by_level() {
    let nfl = Rules::for_level(Level::NFL);
    let fbs = Rules::for_year(Level::FBS, 2024, false);
    let hs = Rules::for_year(Level::HS, 2024, false);
    // A miss from the other side's 30 (the line at 70, the hold at 63):
    // the NFL's spot of the kick (37), college's line (30), high school's
    // touchback (20); a short high school one that came down at the 10 is
    // the defense's ball there.
    assert_eq!(fouls::missed_fg_spot(&nfl, 70.0, 63.0, None, 100.0), 37.0);
    assert_eq!(fouls::missed_fg_spot(&fbs, 70.0, 63.0, None, 100.0), 30.0);
    assert_eq!(fouls::missed_fg_spot(&hs, 70.0, 63.0, None, 100.0), 20.0);
    assert_eq!(fouls::missed_fg_spot(&hs, 70.0, 63.0, Some(90.0), 100.0), 10.0);
    // Inside the 20 the miss comes out to the 20.
    assert_eq!(fouls::missed_fg_spot(&fbs, 88.0, 81.0, None, 100.0), 20.0);
    // A kickoff out of bounds: the NFL's 40; college's 35 to 2007, 40 in
    // 2008-11, then 30 beyond the kick (the 35 from the 35, the 50 from a
    // free kick at the 20); high school 25 beyond it (the 35 from the 40).
    assert_eq!(fouls::kick_out_spot(&nfl, 35.0, 100.0), 40.0);
    // From the 50 (after a 15-yard foul) the NFL's 25, from the 30 to 2010
    // its 40, and a safety's free kick from the 20 the 50.
    assert_eq!(fouls::kick_out_spot(&nfl, 50.0, 100.0), 25.0);
    assert_eq!(fouls::kick_out_spot(&nfl, 20.0, 100.0), 50.0);
    assert_eq!(fouls::kick_out_spot(&Rules::for_year(Level::NFL, 2005, false), 30.0, 100.0), 40.0);
    assert_eq!(fouls::kick_out_spot(&Rules::for_year(Level::FBS, 2005, false), 35.0, 100.0), 35.0);
    assert_eq!(fouls::kick_out_spot(&Rules::for_year(Level::FBS, 2010, false), 30.0, 100.0), 40.0);
    assert_eq!(fouls::kick_out_spot(&fbs, 35.0, 100.0), 35.0);
    assert_eq!(fouls::kick_out_spot(&fbs, 20.0, 100.0), 50.0);
    assert_eq!(fouls::kick_out_spot(&hs, 40.0, 100.0), 35.0);
}

#[test]
fn each_states_book() {
    // Texas plays NCAA rules every season, Massachusetts through 2018.
    assert_eq!(Rules::high_school("TX", 2005).foul_book(), Fouls::Ncaa);
    assert_eq!(Rules::high_school("TX", 2025).foul_book(), Fouls::Ncaa);
    assert_eq!(Rules::high_school("MA", 2018).foul_book(), Fouls::Ncaa);
    assert_eq!(Rules::high_school("MA", 2019).foul_book(), Fouls::Nfhs);
    assert_eq!(Rules::high_school("OH", 2025).foul_book(), Fouls::Nfhs);
    assert_eq!(Rules::high_school("TX", 2025).level, Level::HS);
    assert_eq!(Rules::for_level(Level::FCS).foul_book(), Fouls::Ncaa);
    // Linemen downfield on a pass: the NFL's one yard, the NCAA's three
    // (Texas high schools too), the NFHS's two.
    assert_eq!(fouls::downfield(Fouls::Nfl), 1.0);
    assert_eq!(fouls::downfield(Rules::high_school("TX", 2025).foul_book()), 3.0);
    assert_eq!(fouls::downfield(Rules::high_school("OH", 2025).foul_book()), 2.0);
    // Live-ball fouls at the snap: offside runs in the NFL and college, not
    // under NFHS rules; a false start never does.
    assert!(fouls::live_at_snap(Fouls::Nfl, FoulKind::Offside));
    assert!(!fouls::live_at_snap(Fouls::Nfhs, FoulKind::Offside));
    assert!(!fouls::live_at_snap(Fouls::Ncaa, FoulKind::FalseStart));
    assert!(fouls::live_at_snap(Fouls::Nfhs, FoulKind::IllegalFormation));
}

/// The fouls before a kick (EG5): a false start, a delay or a jump before a
/// punt, field goal or try is a dead ball booked under the kick's own call,
/// and the same side plays the down (or the try) again; a hard count on
/// fourth and short ends in one foul. Real NFL 2021-25: about 0.014 of kick
/// snaps (nflverse).
#[test]
fn fouls_before_kicks_are_dead_balls_and_replay_the_down() {
    use crate::game::stats::{KICK_FG, KICK_PUNT, KICK_TRY, PlayType};
    use FoulKind as K;
    let level = Level::NFL;
    let teams = crate::game::synthetic::synthetic_league(level, 2, 7);
    let (mut kicks, mut fouls, mut counts) = (0usize, 0usize, 0usize);
    for seed in 0..120 {
        let r = crate::game::quick_game(&teams[0], &teams[1], level, seed);
        let plays = &r.stats.plays;
        for (k, p) in plays.iter().enumerate() {
            if matches!(p.kind, PlayType::Punt | PlayType::FieldGoal | PlayType::ExtraPoint) {
                kicks += 1;
            }
            let count = p.kind == PlayType::NoPlay && p.call == "hard count on fourth down";
            let before = p.kind == PlayType::NoPlay && [KICK_PUNT, KICK_FG, KICK_TRY].contains(&p.call.as_str());
            if !(count || before) {
                continue;
            }
            if count {
                counts += 1;
            } else {
                fouls += 1;
            }
            assert_eq!(p.penalties.len(), 1, "one foul: {}", p.why);
            let kind = p.penalties[0].0;
            assert!(
                matches!(kind, K::FalseStart | K::DelayOfGame | K::NeutralZone | K::Offside),
                "a dead-ball foul: {}",
                p.why
            );
            if let Some(next) = plays.get(k + 1) {
                assert_eq!(next.offense, p.offense, "the same side plays again: {} / {}", p.why, next.why);
            }
        }
    }
    let share = fouls as f64 / kicks.max(1) as f64;
    assert!((0.005..0.04).contains(&share), "fouls before a kick, a kick snap: {share:.4} ({fouls} of {kicks})");
    assert!(counts < 60, "hard counts on fourth and short: {counts} in 120 games");
}

/// Fouls on kick plays by book (item 21): roughing the kicker or the
/// snapper is 15 yards and a first down at every level, running into the
/// kicker 5 without one; the NFL guards the snapper only on a field goal
/// or try, college and the NFHS on every kick; the defense's foul on a try
/// that scored goes to the kickoff in the NFL and the NFHS, in college only
/// a personal or unsportsmanlike one; the receiving team's foul during a
/// punt goes from where the kick ended, half the distance at most.
#[test]
fn fouls_on_kick_plays_by_book() {
    use FoulKind as K;
    for b in [Fouls::Nfl, Fouls::Ncaa, Fouls::Nfhs] {
        let p = |k: FoulKind| {
            let x = fouls::penalty(b, 2025, k, 1, false);
            (x.yards, x.first_down)
        };
        assert_eq!(p(K::RoughingKicker), (15.0, true));
        assert_eq!(p(K::RoughingSnapper), (15.0, true));
        assert_eq!(p(K::RunningIntoKicker), (5.0, false));
        assert!(fouls::snapper_guard(b, false));
        assert!(fouls::try_carry(b, K::RoughingKicker));
    }
    assert!(!fouls::snapper_guard(Fouls::Nfl, true));
    assert!(fouls::snapper_guard(Fouls::Ncaa, true) && fouls::snapper_guard(Fouls::Nfhs, true));
    assert!(fouls::try_carry(Fouls::Nfl, K::Offside) && fouls::try_carry(Fouls::Nfhs, K::Offside));
    assert!(!fouls::try_carry(Fouls::Ncaa, K::Offside) && !fouls::try_carry(Fouls::Ncaa, K::RunningIntoKicker));
    assert!(fouls::try_carry(Fouls::Ncaa, K::UnsportsmanlikeConduct));
    assert_eq!(fouls::post_kick_spot(35.0, 10.0), 25.0);
    assert_eq!(fouls::post_kick_spot(20.0, 10.0), 10.0);
    assert_eq!(fouls::post_kick_spot(8.0, 10.0), 4.0);
    // From the previous spot, the punt from the offense's 30 on fourth and
    // 6: roughing the kicker the 45 and a first down; running into him the
    // 35, fourth and 1; the punt team's hold behind the line the 20.
    let nfl = Rules::for_level(Level::NFL);
    let punt = Play { los: 30.0, end: 30.0, goal: 100.0, ..Default::default() };
    let m = fouls::defense(&nfl, &foul(K::RoughingKicker, 1, 18.0), &punt);
    assert_eq!((m.spot, m.first_down), (45.0, true));
    let m = fouls::defense(&nfl, &foul(K::RunningIntoKicker, 1, 18.0), &punt);
    assert_eq!((m.spot, m.first_down), (35.0, false));
    let m = fouls::offense(&nfl, &foul(K::OffensiveHolding, 0, 29.5), &punt);
    assert_eq!((m.spot, m.safety), (20.0, false));
}

/// Fouls during a kick (item 21), drawn on the blocks and the rush at the
/// NFL: a share of punts, field goals and tries draw one, each written on
/// the play taken or not; a kick one wipes out is a no-play after which
/// the kicking team snaps again, with a first down for roughing.
#[test]
fn fouls_during_kicks_are_ruled_on() {
    use crate::game::stats::{KICK_FG_FLAG, KICK_PUNT_FLAG, KICK_TRY_FLAG, PlayType};
    use FoulKind as K;
    let level = Level::NFL;
    let teams = crate::game::synthetic::synthetic_league(level, 2, 7);
    let (mut kicks, mut flagged) = (0usize, 0usize);
    for seed in 0..80 {
        let r = crate::game::quick_game(&teams[0], &teams[1], level, seed);
        let plays = &r.stats.plays;
        for (k, p) in plays.iter().enumerate() {
            let kick = matches!(p.kind, PlayType::Punt | PlayType::FieldGoal | PlayType::ExtraPoint);
            let wiped =
                p.kind == PlayType::NoPlay && [KICK_PUNT_FLAG, KICK_FG_FLAG, KICK_TRY_FLAG].contains(&p.call.as_str());
            if !(kick || wiped) {
                continue;
            }
            kicks += 1;
            let during = |f: &(FoulKind, usize, u32, f64, bool)| {
                matches!(
                    f.0,
                    K::RunningIntoKicker
                        | K::RoughingKicker
                        | K::RoughingSnapper
                        | K::Offside
                        | K::OffensiveHolding
                        | K::IllegalUseOfHands
                )
            };
            flagged += p.penalties.iter().any(during) as usize;
            if !wiped {
                continue;
            }
            assert!(p.nullified && !p.penalties.is_empty(), "a flag wiped it out: {}", p.why);
            if let Some(next) = plays.get(k + 1).filter(|n| n.quarter == p.quarter) {
                assert_eq!(next.offense, p.offense, "the kicking team snaps again: {} / {}", p.why, next.why);
            }
            if p.penalties.iter().any(|f| f.4 && matches!(f.0, K::RoughingKicker | K::RoughingSnapper)) {
                assert!(p.first_down || p.call == KICK_TRY_FLAG, "roughing is a first down: {}", p.why);
            }
        }
    }
    let share = flagged as f64 / kicks.max(1) as f64;
    assert!((0.005..0.1).contains(&share), "fouls during a kick, a kick snap: {share:.4} ({flagged} of {kicks})");
}

/// The fouls on a try from scrimmage (`fouls::try_ruling`): both sides' play
/// it again, the defense's only when it failed, the offense's only when it
/// was good, and a loss of down ends it.
#[test]
fn fouls_on_a_try_play_it_again() {
    use fouls::{TryRuling, try_ruling, try_spot};
    let at = |spot: f64, loss_of_down: bool| fouls::Marked {
        spot,
        first_down: false,
        loss_of_down,
        safety: false,
        stands: false,
        from: 98.0,
    };
    let (ours, theirs) = ((0, at(88.0, false)), (1, at(99.0, false)));
    for good in [true, false] {
        assert_eq!(try_ruling(&[ours, theirs], good), TryRuling::Again(None));
        assert_eq!(try_ruling(&[], good), TryRuling::Stands);
    }
    assert_eq!(try_ruling(&[(1, at(98.5, false)), theirs], false), TryRuling::Again(Some(1)));
    assert_eq!(try_ruling(&[theirs], true), TryRuling::Stands);
    assert_eq!(try_ruling(&[(0, at(93.0, false)), ours], true), TryRuling::Again(Some(1)));
    assert_eq!(try_ruling(&[ours], false), TryRuling::Stands);
    assert_eq!(try_ruling(&[(0, at(88.0, true))], true), TryRuling::Off(0));
    // Half the distance for the defense's; the NFL's kick from the 15.
    assert_eq!([try_spot(2.0, 5.0, true), try_spot(15.0, 5.0, true), try_spot(2.0, 10.0, false)], [1.0, 10.0, 12.0]);
    // Pass interference in the end zone on a college try is half the
    // distance, not the spot at the 2 (the try is snapped from the 3).
    let f = foul(FoulKind::PassInterference, 1, 101.0);
    let p = Play { trying: true, ..incomplete(97.0) };
    assert_eq!(fouls::defense(&Rules::for_level(Level::FBS), &f, &p).spot, 98.5);
    assert_eq!(
        fouls::defense(&Rules::for_level(Level::NFL), &f, &Play { trying: true, ..incomplete(98.0) }).spot,
        99.0
    );
}

/// Played at each level: a flag that stops a try or wipes it out has the
/// same side try again from where its book leaves the ball, a side may
/// trade a kick for two and back, a good kick stands with the foul on the
/// kickoff where the book gives it, and no try ends failed on the
/// defense's foul or good on the offense's.
#[test]
fn a_flag_on_a_try_is_enforced() {
    use crate::game::flow::touchdown_try;
    use crate::game::stats::{KICK_TRY, KICK_TRY_FLAG, PlayType, try_no_play};
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let teams = crate::game::synthetic::synthetic_league(level, 2, 7);
        // Again after the offense's foul, the defense's and both; a kick
        // traded for two, two for a kick; a good kick kept with yards.
        let mut seen = [0; 6];
        for k in 0..1200u64 {
            let mut s = crate::game::GameSetup::new(&teams[0], &teams[1], level, 1 + k / 2);
            s.year = 2026;
            let two = k % 2 == 0;
            let book = s.rules.foul_book();
            let split = s.rules.xp_from != s.rules.two_point_from;
            let (plays, points, back) = touchdown_try(&s, two, 4.0);
            let (last, before) = plays.split_last().expect("a try");
            // Where the next try for two and the next kick are snapped from.
            let mut at = [s.rules.two_point_from, s.rules.xp_from];
            let is_kick = |p: &crate::game::PlayRecord| {
                p.kind == PlayType::ExtraPoint || [KICK_TRY, KICK_TRY_FLAG].contains(&p.call.as_str())
            };
            for (i, p) in plays.iter().enumerate() {
                assert_eq!(p.offense, 0);
                let kick = is_kick(p);
                if !kick && at[0].is_finite() {
                    assert!((p.yardline_100 - at[0]).abs() < 1e-9, "{level:?}: {at:?}, {}: {}", p.yardline_100, p.why);
                }
                if i == before.len() {
                    break;
                }
                assert!(try_no_play(p) && !p.touchdown && !p.defense_td, "{}", p.why);
                assert_eq!(p.score, [6, 0]);
                match p.penalties.iter().find(|f| f.4) {
                    None => {
                        assert!(p.penalties.iter().any(|f| f.1 == 0) && p.penalties.iter().any(|f| f.1 == 1));
                        seen[2] += 1;
                    }
                    Some(f) => {
                        let yards = fouls::penalty(book, s.rules.year, f.0, f.1, false).yards;
                        let was = at;
                        at = at.map(|x| fouls::try_spot(x, yards, f.1 == 1));
                        if kick {
                            at[1] = was[1] + if f.1 == 1 { -f.3 } else { f.3 };
                        } else {
                            // From scrimmage a book can mark it from where
                            // the play got to, or from the foul: read where
                            // the next try is, and check which way it moved.
                            let next = &plays[i + 1];
                            at[0] = if is_kick(next) { f64::NAN } else { next.yardline_100 };
                            // (No spot is kept through a kick in between.)
                            let toward = was[0] - at[0];
                            assert!(
                                toward.is_nan() || if f.1 == 1 { toward > 0.0 } else { toward < 0.0 },
                                "{level:?}: {was:?} to {at:?} {f:?} {}",
                                p.why
                            );
                        }
                        if !split {
                            at = [at[kick as usize]; 2];
                        }
                        seen[f.1] += 1;
                    }
                }
                if kick != is_kick(&plays[i + 1]) {
                    seen[3 + !kick as usize] += 1;
                }
            }
            match last.kind {
                PlayType::ExtraPoint => {
                    // A blocked one picked up can score two either way.
                    assert!(last.blocked || points == [last.kick_good as i32, 0], "{points:?} {}", last.why);
                    let y: f64 = last.penalties.iter().filter(|f| f.4).map(|f| f.3).sum();
                    assert_eq!(back, y, "{}", last.why);
                    assert!(y == 0.0 || last.penalties.iter().any(|f| f.4 && f.1 == 1 && fouls::try_carry(book, f.0)));
                    seen[5] += (y > 0.0) as usize;
                }
                PlayType::TwoPoint => {
                    let good = last.touchdown && !last.turnover;
                    assert_eq!(points, [2 * good as i32, 2 * last.defense_td as i32], "{}", last.why);
                    for f in &last.penalties {
                        let own_return =
                            last.turnover && matches!(f.0, FoulKind::IllegalBlock | FoulKind::OffensiveHolding);
                        assert!(
                            f.0 == FoulKind::UnsportsmanlikeConduct || own_return || f.1 == good as usize,
                            "{good}: {f:?} {}",
                            last.why
                        );
                    }
                }
                _ => panic!("the try never ended: {}", last.why),
            }
        }
        println!("{level:?}: {seen:?}");
        assert!(seen.iter().enumerate().all(|(k, &n)| n > 0 || k == 2), "{level:?}: {seen:?}");
    }
}

/// The coach's next try after a foul on the last (`calling::try_next`): the
/// real habit while the choices are worth the same, and the plainly better
/// one whatever the habit.
#[test]
fn the_next_try_reads_the_foul_and_the_score() {
    use crate::game::calling::{TryFoul, TryNext, try_next, two_point_from};
    let teams = crate::game::synthetic::synthetic_league(Level::NFL, 1, 7);
    let staff = &teams[0].staff;
    let share = |foul: TryFoul, worth: [Option<f64>; 3], want: TryNext| {
        let n = 1000;
        (0..n)
            .filter(|&k| try_next(staff, Level::NFL, true, foul, worth, (k as f64 + 0.5) / n as f64) == Some(want))
            .count() as f64
            / n as f64
    };
    let foul = |two: bool, theirs: bool, good: bool, yards: f64| TryFoul { two, theirs, good, yards };
    let even = [None, Some(0.5), Some(0.5)];
    let keep = [Some(0.5), Some(0.5), None];
    assert!(share(foul(true, true, false, 5.0), even, TryNext::Two) > 0.8);
    assert!(share(foul(false, false, false, 5.0), even, TryNext::Kick) > 0.6);
    assert!((0.3..0.8).contains(&share(foul(true, false, false, 10.0), even, TryNext::Two)));
    assert!(
        share(foul(false, true, true, 15.0), keep, TryNext::Keep)
            > share(foul(false, true, true, 5.0), keep, TryNext::Keep)
    );
    // Down two at the end, his hold from the 12 or not, he goes for two.
    assert_eq!(share(foul(true, false, false, 10.0), [None, Some(0.09), Some(0.0)], TryNext::Two), 1.0);
    assert_eq!(share(foul(false, true, true, 5.0), [Some(0.5), Some(0.58), None], TryNext::Two), 1.0);
    // The chance falls with the distance, and is the level's own from its
    // book's spot.
    let at = |x: f64| two_point_from(Level::NFL, x);
    assert!(at(1.0) > at(2.0) && at(2.0) > at(7.0) && at(7.0) > at(12.0));
    assert!((at(2.0) - 0.475).abs() < 1e-9 && (two_point_from(Level::FBS, 3.0) - 0.442).abs() < 1e-9);
}

/// The scored-on team's foul on a touchdown (`fouls::td_carry`,
/// `td_choice`): the NFL and college carry their 15-yard fouls, the NFHS
/// any; the NFL's scoring team has chosen the try or the kickoff since 2019.
#[test]
fn which_fouls_on_a_touchdown_carry() {
    use FoulKind as K;
    for k in [K::RoughingPasser, K::FaceMask, K::UnnecessaryRoughness, K::UnsportsmanlikeConduct] {
        for b in [Fouls::Nfl, Fouls::Ncaa, Fouls::Nfhs] {
            assert!(fouls::td_carry(b, k), "{k:?} carries in {b:?}");
        }
    }
    for k in [K::Offside, K::DefensiveHolding, K::PassInterference] {
        assert!(!fouls::td_carry(Fouls::Nfl, k) && !fouls::td_carry(Fouls::Ncaa, k), "{k:?} is declined");
        assert!(fouls::td_carry(Fouls::Nfhs, k), "{k:?} carries in high school");
    }
    assert!(!fouls::td_choice(Fouls::Nfl, 2018) && fouls::td_choice(Fouls::Nfl, 2019));
    assert!(fouls::td_choice(Fouls::Ncaa, 2010) && fouls::td_choice(Fouls::Nfhs, 2010));
}

/// Where a coach takes it (`calling::td_foul`): the real habit while the
/// choices are close, the plainly better one when they aren't, and never
/// one the rules don't give him.
#[test]
fn where_the_coach_takes_a_foul_on_his_touchdown() {
    use crate::game::calling::{TdFoul, td_foul};
    let teams = crate::game::synthetic::synthetic_league(Level::NFL, 2, 3);
    let staff = &teams[0].staff;
    let share = |nfl_kickoff: bool, two: bool, worth: [Option<f64>; 3], want: TdFoul| {
        let n = 1000;
        let hits = (0..n)
            .filter(|&k| td_foul(staff, Level::NFL, nfl_kickoff, two, worth, (k as f64 + 0.5) / n as f64) == Some(want))
            .count();
        hits as f64 / n as f64
    };
    let even = [Some(0.5); 3];
    assert!(share(false, false, even, TdFoul::Later) > 0.55, "the kickoff before 2024's kickoff");
    assert!(share(true, false, even, TdFoul::Later) < 0.25, "the try since");
    assert!(share(true, true, even, TdFoul::Two) > 0.7, "a coach going for two takes the yard");
    let kick = [Some(0.40), Some(0.30), Some(0.50)];
    assert_eq!(share(false, false, kick, TdFoul::Kick), 1.0, "plainly best");
    assert_eq!(share(false, false, [None, Some(0.5), None], TdFoul::Two), 1.0, "nothing else to take");
    assert_eq!(td_foul(staff, Level::NFL, true, false, [None; 3], 0.5), None);
}

/// In games of two hot-headed teams: the touchdown stands, its foul is
/// written as enforced, and the try or the kickoff is played from where it
/// puts them.
#[test]
fn a_foul_on_a_touchdown_is_enforced() {
    use crate::game::stats::PlayType;
    use rayon::prelude::*;
    let level = Level::HS;
    let mut teams = crate::game::synthetic::synthetic_league(level, 2, 7);
    for p in teams.iter_mut().flat_map(|t| t.players.iter_mut()) {
        p.attrs.set(crate::attributes::Attr::Discipline, 1.0);
    }
    let rules = Rules::for_level(level);
    // Each kickoff that was fielded: where it was caught plus how far it
    // flew is where it was kicked from, the yards its foul moved it beside
    // it (0 for the usual one). The first 360 games are recorded for that;
    // the rest are for the tries, only 10 in 720 of these games.
    let played: Vec<(usize, Vec<(f64, f64)>)> = (0..720u64)
        .into_par_iter()
        .map(|seed| {
            let mut setup = crate::game::GameSetup::new(&teams[0], &teams[1], level, seed);
            setup.record = seed < 360;
            let r = crate::game::play_game(&setup);
            let plays = &r.stats.plays;
            let (mut tries, mut kicks) = (0, Vec::new());
            for (k, p) in plays.iter().enumerate() {
                let flag = p.why.contains("Flag on the touchdown");
                if flag {
                    assert!(p.touchdown || p.defense_td, "the score stands: {}", p.why);
                    assert!(p.penalties.iter().any(|f| f.4), "the foul is taken: {}", p.why);
                }
                let after = &plays[k + 1..];
                if flag && p.why.contains(", taken on the try") {
                    match after[0].kind {
                        PlayType::TwoPoint => {
                            assert!((after[0].yardline_100 - rules.two_point_from / 2.0).abs() < 0.01);
                            tries += 1;
                        }
                        PlayType::ExtraPoint => {
                            assert!(after[0].kick_distance < rules.xp_from + 16.0);
                            tries += 1;
                        }
                        _ => {}
                    }
                    continue;
                }
                if !(p.touchdown || p.defense_td) || p.kind == PlayType::TwoPoint {
                    continue;
                }
                if flag && !p.why.contains("marked off on the kickoff") {
                    continue;
                }
                let Some(at) = after.iter().position(|x| x.kind == PlayType::Kickoff) else { continue };
                let ko = &after[at];
                // The other team's foul moves the kick up, the scoring
                // team's own (a celebration) back, and both can come on
                // one touchdown. A kick brought back is the returning
                // team's touchdown, on a play the kicking team ran. A foul
                // on the try (a roughed snapper) moves the same kick on top.
                let returned = matches!(p.kind, PlayType::Punt | PlayType::Kickoff) && !p.turnover;
                let scored = if p.defense_td || returned { 1 - p.offense } else { p.offense };
                let moved: f64 = std::iter::once(p)
                    .chain(&after[..at])
                    .filter(|x| x.why.contains("marked off on the kickoff"))
                    .flat_map(|x| x.penalties.iter().filter(|f| f.4))
                    .map(|f| if f.1 == scored { -f.3 } else { f.3 })
                    .sum();
                // A squib (up for 1.8 to 2.2 s) skips on once it is down, so
                // where it was fielded isn't where it came down.
                if ko.call != "kickoff" || ko.returner.is_none() || ko.quarter != p.quarter || ko.hang <= 2.2 {
                    continue;
                }
                if let Some((_, f)) = r.frames.iter().find(|f| f.0 == ko.n) {
                    kicks.push((f[0].ball.x + ko.kick_distance, moved));
                }
            }
            (tries, kicks)
        })
        .collect();
    let tries: usize = played.iter().map(|x| x.0).sum();
    let kicks: Vec<(f64, f64)> = played.into_iter().flat_map(|x| x.1).collect();
    let mean = |v: Vec<f64>| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let usual = mean(kicks.iter().filter(|k| k.1 == 0.0).map(|k| k.0).collect());
    let moved: Vec<(f64, f64)> = kicks.into_iter().filter(|k| k.1 != 0.0).collect();
    assert!(tries > 0 && moved.len() > 2, "tries {tries}, kickoffs {}", moved.len());
    for (from, yards) in &moved {
        assert!((usual - from - yards).abs() < 2.0, "{yards} yards up: {from} against {usual}");
    }
}

/// Texas high schools play overtime by the NCAA's rules, from the 25, and
/// so did Massachusetts through 2018; every other state plays from the 10.
/// Texas also follows the NCAA's touchbacks, took the two-minute timeout in
/// 2025 and has no running clock in a rout.
#[test]
fn texas_and_massachusetts_overtime() {
    use crate::game::rules::Overtime;
    let ot = |s: &str, y: i32| Rules::high_school(s, y).overtime;
    assert_eq!([ot("TX", 0), ot("TX", 2026), ot("TX", 2021)], [Overtime::College; 3]);
    assert_eq!(ot("TX", 2019), Overtime::CollegeEra { two_from: 3, shootout_from: 5 });
    assert_eq!(ot("MA", 2018), Overtime::CollegeEra { two_from: 3, shootout_from: 99 });
    assert_eq!([ot("MA", 2019), ot("OH", 2026)], [Overtime::HighSchool; 2]);
    let tx = |y: i32| Rules::high_school("TX", y);
    assert_eq!([tx(2011).kickoff_touchback, tx(2012).kickoff_touchback], [20.0, 25.0]);
    assert_eq!(
        [tx(2024).two_minute_warning, tx(2025).two_minute_warning, tx(0).two_minute_warning],
        [false, true, true]
    );
    assert!(tx(2026).mercy.is_none() && Rules::high_school("OH", 2026).mercy.is_some());
    assert_eq!((tx(2026).kickoff_from, tx(2026).quarter), (40.0, 720.0));

    // Played: where a tied game's first overtime series starts.
    let teams = crate::game::synthetic::synthetic_league(Level::HS, 2, 9);
    let starts = |state: &str, year: i32| {
        let mut s = crate::game::GameSetup::new(&teams[0], &teams[1], Level::HS, 3);
        s.rules = Rules::high_school(state, year);
        s.year = year;
        crate::game::flow::overtime_spot(&s)
    };
    assert_eq!([starts("TX", 2026), starts("MA", 2018)], [25.0; 2]);
    assert_eq!([starts("OH", 2026), starts("MA", 2026)], [10.0; 2]);
    // The win chance starts a possession from the same spot.
    use crate::game::win_chance::Params;
    let spot = |s: &str| Params::for_year(Level::HS, 2026).in_state(s, 2026).ot_spot;
    assert_eq!([spot("TX"), spot("OH")], [Some(25.0), Some(10.0)]);
}

/// The NFL's kickoff year by year: the onside kick, the setup zone and a
/// kick from the 50 (rules 6-1-1, 6-1-3 and 6-1-5).
#[test]
fn the_nfl_kickoff_by_year() {
    use crate::game::flow::one_kickoff;
    use crate::game::kicking::setup_spot;
    use crate::game::{GameSetup, PlayType};
    let nfl = |y: i32| Rules::for_year(Level::NFL, y, false);
    assert_eq!([2023, 2024, 2025, 2026, 0].map(|y| nfl(y).setup_line()), [None, Some(7), Some(6), Some(5), Some(5)]);
    assert_eq!([2023, 2024].map(|y| nfl(y).onside_declared()), [false, true]);
    assert_eq!([(2025, 50.0), (2026, 50.0), (2026, 35.0)].map(|(y, x)| nfl(y).touchback_from(x)), [35.0, 20.0, 35.0]);
    assert!(Rules::for_level(Level::FBS).setup_line().is_none());
    // The men with a foot on the 35: as many as the year's rule asks, the
    // rest behind it in the zone.
    for (line, year) in [(7, 2024), (6, 2025), (5, 2026)] {
        assert_eq!(nfl(year).setup_line(), Some(line));
        let at: Vec<f64> = (1..11).map(|n| setup_spot(line, n, 11, 4.9)).collect();
        assert_eq!(at.iter().filter(|&&x| x == 35.0).count(), line, "{year}: {at:?}");
        assert!(at.iter().all(|x| (30.0..=35.0).contains(x)));
    }
    // From the 50 in 2026 the kick goes through the end zone, and the ball
    // comes out only to the 20.
    let teams = crate::game::synthetic::synthetic_league(Level::NFL, 2, 7);
    let (mut deep, mut n) = (0, 0);
    for seed in 0..30 {
        let mut s = GameSetup::new(&teams[0], &teams[1], Level::NFL, seed);
        s.rules = nfl(2026);
        let r = one_kickoff(&s, 50.0);
        assert_eq!(r.kind, PlayType::Kickoff);
        n += 1;
        if r.touchback {
            deep += 1;
            assert_eq!(r.tend.start, Some(20.0));
        }
    }
    assert!(deep * 10 >= n * 8, "{deep} of {n} from the 50 are touchbacks");
}

/// The fair catch kick: in the NFL and high school every season, in college
/// and Texas from 2026. A side in reach takes it with a half running out,
/// even with no time left, ten yards past the spot and unrushed; without
/// the rule, or ahead at the end, the half is over.
#[test]
fn the_fair_catch_kick() {
    use crate::game::flow::after_fair_catch;
    use crate::game::stats::FAIR_CATCH_KICK;
    use crate::game::{GameSetup, PlayType};
    let has = |l: Level, y: i32| Rules::for_year(l, y, false).fair_catch_kick;
    assert!(has(Level::NFL, 1999) && has(Level::HS, 2005) && has(Level::FBS, 2026) && !has(Level::FBS, 2025));
    assert!(has(Level::SmallCollege, 0) && !Rules::high_school("TX", 2025).fair_catch_kick);
    assert!(Rules::high_school("TX", 2026).fair_catch_kick);
    let teams = crate::game::synthetic::synthetic_league(Level::FBS, 2, 7);
    let run = |year: i32, seed: u64, x: f64, q: u8, clock: f64, points: [i32; 2]| {
        let mut s = GameSetup::new(&teams[0], &teams[1], Level::FBS, seed);
        s.rules = Rules::for_year(Level::FBS, year, false);
        s.year = year;
        after_fair_catch(&s, x, q, clock, points)
    };
    let ends = |x: (Vec<crate::game::PlayRecord>, bool)| x.0.is_empty() && x.1;
    let (mut made, mut n) = (0, 0);
    for seed in 0..40 {
        // From the other side's 30 with no time left, down two.
        let (plays, over) = run(2026, seed, 70.0, 4, 0.0, [20, 22]);
        assert_eq!(plays.len(), 1);
        let k = &plays[0];
        assert_eq!(
            (k.kind, k.call.as_str(), k.kick_distance, k.blocked),
            (PlayType::FieldGoal, FAIR_CATCH_KICK, 40.0, false)
        );
        assert!(over, "the untimed kick ends the game");
        n += 1;
        made += usize::from(k.kick_good);
        // The same catch in 2025 ends the game, and so it does ahead.
        assert!(ends(run(2025, seed, 70.0, 4, 0.0, [20, 22])));
        assert!(ends(run(2026, seed, 70.0, 4, 0.0, [22, 20])));
        // From its own 20 at halftime nobody kicks.
        assert!(ends(run(2026, seed, 20.0, 2, 0.0, [0, 0])));
        // With 10 seconds left before the half and timeouts in hand it
        // still kicks; with two minutes left it plays on.
        assert_eq!(run(2026, seed, 70.0, 2, 10.0, [0, 0]).0[0].call, FAIR_CATCH_KICK);
        assert!(run(2026, seed, 70.0, 2, 110.0, [0, 0]).0.iter().all(|p| p.kind != PlayType::FieldGoal));
    }
    assert!(made * 10 >= n * 6, "{made} of {n} from 40 yards");
}
