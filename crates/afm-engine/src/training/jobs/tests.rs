//! What a man does on the field is what he becomes.

use super::Job::*;
use super::*;
use crate::development::{SeasonContext, develop_season};
use crate::game::stats::PlayRecord;
use crate::player::{PlayingTime, ProspectOptions, generate_prospect};
use crate::positions::Position as P;
use crate::rng::Rng;

fn man(pos: P) -> Player {
    let how =
        ProspectOptions { id: Some(71 + pos.index() as u32), position: Some(pos), age: Some(18), ..Default::default() };
    let mut p = generate_prospect(&mut Rng::new(format!("job-{}", pos.name())), how);
    p.learning = Some(Default::default());
    p
}

/// `snaps` snaps with these kinds of work on that share of them.
fn did(pos: P, snaps: f32, jobs: &[(Job, f32)]) -> Count {
    let mut c = Count { snaps, ..Default::default() };
    for &(job, share) in jobs {
        let k = jobs_at(pos).iter().position(|&j| j == job).unwrap_or_else(|| panic!("no {job:?} at {pos:?}"));
        c.done[k] = share * snaps;
    }
    c
}

/// Every skill a spot is taught comes from some kind of work there, or it
/// comes with every snap and is named here.
#[test]
fn every_taught_skill_has_its_work() {
    use Attr::*;
    for pos in Position::ALL {
        let trained: Vec<Attr> = trains(pos, &[0.0; JOBS], 1.0).map(|x| x.0).collect();
        for a in Attr::ALL.into_iter().filter(|&a| taught_at(pos, a)) {
            let all_snaps = matches!(a, FootballIq | Communication | Concentration);
            let snapper = pos == P::LS || matches!(a, LongSnapping | ShotgunSnap);
            assert!(trained.contains(&a) != (all_snaps || snapper), "{pos:?} {a:?}");
        }
        for (k, &job) in jobs_at(pos).iter().enumerate() {
            assert!(!jobs_at(pos)[..k].contains(&job), "{pos:?} {job:?} twice");
            assert!(teaches(job).iter().any(|t| taught_at(pos, t.0)), "{pos:?} {job:?} teaches him nothing");
        }
        assert!(jobs_at(pos).len() <= JOBS);
    }
}

/// The numbers behind it are there for every level, spot and skill.
#[test]
fn the_usual_man_is_known_everywhere() {
    for level in LEVELS {
        for pos in Position::ALL.into_iter().filter(|&p| p != P::LS) {
            let rows = &MIX.skills[level as usize * POSITION_COUNT + pos.index()];
            assert_eq!(rows[0].len(), TRAINED[pos.index()].len(), "{level:?} {pos:?}");
            assert!(rows[0].iter().all(|&x| x > 0.0), "{level:?} {pos:?} {:?}", rows[0]);
            assert!(usual(level, pos).iter().any(|&x| x > 0.0), "{level:?} {pos:?}");
        }
    }
}

/// The usual man learns what he learned when every man of a spot learned
/// the same: his spot's own mix pays 1 for every skill. So does the average
/// over the systems a level could run, within a few percent.
#[test]
fn the_usual_man_learns_as_much_as_before() {
    for level in LEVELS {
        for pos in Position::ALL {
            let none = uses(level, pos, 0, None);
            for (a, _) in trains(pos, &[0.0; JOBS], 1.0) {
                assert_eq!(none.lesson(a), Lesson { practice: 1.0, games: 1.0 }, "{level:?} {pos:?} {a:?}");
            }
            assert_eq!(none.of(Attr::FootballIq), 1.0);
            let runs = if pos.is_specialist() { 0..=0 } else { 1..=5 };
            let all: Vec<f64> = runs
                .map(|s| {
                    let u = uses(level, pos, s, None);
                    let v: Vec<f64> = trains(pos, &[0.0; JOBS], 1.0).map(|x| u.of(x.0)).collect();
                    v.iter().sum::<f64>() / v.len().max(1) as f64
                })
                .collect();
            let mean = all.iter().sum::<f64>() / all.len() as f64;
            assert!(pos == P::LS || (0.85..1.15).contains(&mean), "{level:?} {pos:?} {mean:.2}");
        }
    }
}

/// Using a skill never costs, more of the same adds less and less, and the
/// most any amount of it pays is twice the usual lesson.
#[test]
fn more_of_the_same_pays_less_and_less() {
    let paid: Vec<f64> = (0..40).map(|k| worth(f64::from(k) * 0.25)).collect();
    assert_eq!((paid[0], paid[4]), (0.0, 1.0));
    assert!(paid.windows(2).all(|x| x[1] > x[0]));
    assert!(paid.windows(3).all(|x| x[2] - x[1] < x[1] - x[0]));
    assert!(paid.iter().all(|&x| x < 2.0));
    // Only the drills of his whole room reach a man who never uses it.
    let mut never = Uses::default();
    never.0[Attr::Catching.index()] = 0.0;
    assert_eq!(never.lesson(Attr::Catching), Lesson { practice: SAME, games: 0.0 });
}

/// A run play's work, whatever came of it: bad plays teach too.
#[test]
fn a_play_teaches_whether_it_worked_or_not() {
    let at = |id: u32| Some([P::RB, P::IOL, P::DT, P::LB, P::WR][id as usize - 1]);
    let run = |yards: f64, call: &str, togo: f64| {
        let mut r = PlayRecord::new(1, 1, 600.0, 0, PlayType::Run);
        r.on_field = [vec![1, 2, 5], vec![3, 4]];
        r.carrier = Some(1);
        r.call = call.into();
        (r.yards, r.togo, r.yardline_100) = (yards, togo, 60.0);
        r.families[0] = Family::Gap as u8 + 1;
        r.blocks = vec![(2, 3, false, true, 1.0, false)];
        r.tacklers = vec![4];
        let mut got = Vec::new();
        read(&r, &at, &mut |id, job| got.push((id, job)));
        got
    };
    let power = run(12.0, "Power", 10.0);
    assert_eq!(power, run(-3.0, "Power", 10.0));
    assert!(power.contains(&(1, InsideRun)) && power.contains(&(2, GapBlock)));
    assert!(power.contains(&(3, TakeOn)) && power.contains(&(4, Tackle)));
    assert!(run(1.0, "Power", 1.0).contains(&(1, ShortYardage)));
    // A play wiped out by a flag never happened.
    let mut gone = PlayRecord::new(1, 1, 600.0, 0, PlayType::Run);
    (gone.on_field, gone.carrier, gone.nullified) = ([vec![1], vec![4]], Some(1), true);
    assert!(count(&[gone], &at).is_empty());
}

/// A way to use a man: its name, the skill it is after and what he does a
/// snap.
type Way = (&'static str, Attr, Vec<(Job, f32)>);

/// Two ways to use one man at every spot.
fn two_ways(pos: P) -> [Way; 2] {
    let line = |pass: f32, run: Job| {
        vec![(PassSet, pass), (MetPower, 0.35 * pass), (MetSpeed, 0.4 * pass), (run, 1.0 - pass), (SpaceBlock, 0.05)]
    };
    let back = |run: f32, man: f32, zone: f32| {
        vec![(RunSnap, run), (TakeOn, 0.4 * run), (Tackle, 0.12), (ManCover, man), (ZoneCover, zone), (BallInAir, 0.05)]
    };
    match pos {
        P::QB => [
            (
                "quick game",
                Attr::ShortAccuracy,
                vec![(Dropback, 0.62), (ShortThrow, 0.45), (MediumThrow, 0.07), (DeepThrow, 0.02), (Handoff, 0.36)],
            ),
            (
                "deep shots",
                Attr::DeepAccuracy,
                vec![
                    (Dropback, 0.55),
                    (ShortThrow, 0.2),
                    (MediumThrow, 0.13),
                    (DeepThrow, 0.13),
                    (PlayAction, 0.25),
                    (Handoff, 0.42),
                ],
            ),
        ],
        P::RB => [
            (
                "runs inside",
                Attr::LegDrive,
                vec![
                    (InsideRun, 0.42),
                    (OutsideRun, 0.08),
                    (ShortYardage, 0.1),
                    (ZoneRoute, 0.18),
                    (ManRoute, 0.08),
                    (Target, 0.02),
                    (PassSet, 0.12),
                ],
            ),
            (
                "catches",
                Attr::Catching,
                vec![
                    (InsideRun, 0.08),
                    (OutsideRun, 0.08),
                    (ZoneRoute, 0.45),
                    (ManRoute, 0.2),
                    (Target, 0.16),
                    (OpenField, 0.12),
                    (PassSet, 0.13),
                ],
            ),
        ],
        P::WR => [
            (
                "deep",
                Attr::BallTracking,
                vec![
                    (ZoneRoute, 0.4),
                    (ManRoute, 0.2),
                    (Target, 0.09),
                    (DeepTarget, 0.05),
                    (Contested, 0.04),
                    (OpenField, 0.03),
                    (SpaceBlock, 0.2),
                ],
            ),
            (
                "underneath",
                Attr::Elusiveness,
                vec![
                    (ZoneRoute, 0.4),
                    (ManRoute, 0.2),
                    (Target, 0.17),
                    (Contested, 0.03),
                    (OpenField, 0.16),
                    (SpaceBlock, 0.2),
                ],
            ),
        ],
        P::TE => [
            (
                "blocks",
                Attr::RunBlocking,
                vec![
                    (InlineBlock, 0.55),
                    (PassSet, 0.15),
                    (MetPower, 0.05),
                    (ZoneRoute, 0.12),
                    (Target, 0.02),
                    (SpaceBlock, 0.06),
                ],
            ),
            (
                "catches",
                Attr::Catching,
                vec![
                    (InlineBlock, 0.2),
                    (ZoneRoute, 0.45),
                    (ManRoute, 0.2),
                    (Target, 0.15),
                    (Contested, 0.05),
                    (OpenField, 0.1),
                ],
            ),
        ],
        P::OT => [
            ("pass sets", Attr::PassBlocking, line(0.75, ZoneBlock)),
            ("run blocks", Attr::RunBlocking, line(0.35, ZoneBlock)),
        ],
        P::IOL => [
            ("pass sets", Attr::PassBlocking, line(0.75, GapBlock)),
            ("run blocks", Attr::RunBlocking, line(0.35, GapBlock)),
        ],
        P::EDGE | P::DT => {
            let rush = |power: f32, speed: f32| {
                vec![
                    (Rush, 0.6),
                    (PowerMove, power),
                    (SpeedMove, speed),
                    (RunSnap, 0.4),
                    (TakeOn, 0.35),
                    (Tackle, 0.05),
                    (Doubled, 0.15),
                ]
            };
            [("bull rushes", Attr::PowerRush, rush(0.5, 0.08)), ("quick rushes", Attr::FinesseRush, rush(0.1, 0.48))]
        }
        P::LB => {
            let (mut blitz, cover) = (back(0.4, 0.05, 0.2), back(0.35, 0.2, 0.45));
            blitz.push((Blitz, 0.35));
            [("blitzes", Attr::Blitzing, blitz), ("covers", Attr::ManCoverage, cover)]
        }
        P::CB | P::S => {
            [("man", Attr::ManCoverage, back(0.35, 0.5, 0.15)), ("zone", Attr::ZoneCoverage, back(0.35, 0.1, 0.55))]
        }
        P::K => [
            ("long kicks", Attr::LongKickAccuracy, vec![(ShortKick, 0.25), (LongKick, 0.35), (Kickoff, 0.4)]),
            ("kickoffs", Attr::KickoffTechnique, vec![(ShortKick, 0.2), (LongKick, 0.03), (Kickoff, 0.77)]),
        ],
        P::P => [
            ("pins them", Attr::PuntPlacement, vec![(PinPunt, 0.85), (OpenPunt, 0.15)]),
            ("open field", Attr::GetOff, vec![(PinPunt, 0.1), (OpenPunt, 0.9)]),
        ],
        P::LS => unreachable!(),
    }
}

/// What he does drives his growth (D17). One man, the same coaches and the
/// same three years, used two ways: at every spot each one is ahead in the
/// skill his plays were about.
#[test]
fn the_same_man_becomes_what_he_does() {
    for pos in Position::ALL.into_iter().filter(|&p| p != P::LS) {
        let ways = two_ways(pos);
        let grown = ways.each_ref().map(|(_, _, jobs)| {
            let mut p = man(pos);
            for year in 0..3 {
                Log::book(&mut p.jobs, pos, &did(pos, 900.0, jobs));
                let ctx = SeasonContext::new(Level::FBS, 15.0, PlayingTime::Starter);
                develop_season(&mut p, &ctx, &mut Rng::new(format!("job-year-{year}")));
                (0..52).for_each(|_| Log::week(&mut p.jobs));
            }
            p.attributes
        });
        for (k, (name, a, _)) in ways.iter().enumerate() {
            let (his, other) = (grown[k].get(*a), grown[1 - k].get(*a));
            println!("{pos:?} {name}: {a:?} {his:.1}, used the other way {other:.1}");
            // A punter's two jobs share most of their skills.
            let clear = if pos == P::P { 1.5 } else { 4.0 };
            assert!(his > other + clear, "{pos:?} {name}: {a:?} {his:.1} beside {other:.1}");
        }
    }
}

/// With every skill as good as the others, his staff drills one he uses at
/// least as much as the usual man, at every spot and in either use. A power
/// back and a receiving back get different drills.
#[test]
fn his_staff_drills_him_for_his_job() {
    use crate::training::instruction::staff_drill;
    let drilled = |pos: P, jobs: &[(Job, f32)]| {
        let mut p = man(pos);
        for a in Attr::ALL.into_iter().filter(|&a| taught_at(pos, a)) {
            p.attributes.set(a, 60.0);
        }
        Log::book(&mut p.jobs, pos, &did(pos, 900.0, jobs));
        (staff_drill(&p), Uses::read(&p))
    };
    for pos in Position::ALL.into_iter().filter(|&p| p != P::LS) {
        for (name, _, jobs) in two_ways(pos) {
            let (a, uses) = drilled(pos, &jobs);
            println!("{pos:?} {name}: his staff drills {a:?}, {:.2} of the usual man's work", uses.of(a));
            assert!(uses.of(a) >= 1.0, "{pos:?} {name}: {a:?}");
        }
    }
    let [inside, catches] = two_ways(P::RB).map(|way| drilled(P::RB, &way.2).0);
    assert!(matches!(inside, Attr::BallCarrierVision | Attr::LegDrive | Attr::BallSecurity), "{inside:?}");
    assert_eq!(catches, Attr::Catching);
}

/// Old plays fade by the week, a new spot starts a new log and a standard
/// career keeps none.
#[test]
fn the_log_keeps_what_he_did_lately() {
    let mut log = None;
    let inside = did(P::RB, 100.0, &[(InsideRun, 0.5)]);
    Log::book(&mut log, P::RB, &inside);
    let share = |l: &Option<Box<Log>>, job: Job| l.as_ref().unwrap().shares().find(|x| x.0 == job).unwrap().1;
    assert_eq!(share(&log, InsideRun), 0.5);
    for _ in 0..52 {
        Log::week(&mut log);
    }
    // A fifth of a season is left a year on, and new plays soon outweigh it.
    assert!((log.as_ref().unwrap().snaps() - 20.5).abs() < 0.5);
    Log::book(&mut log, P::RB, &did(P::RB, 100.0, &[(Target, 0.2), (ZoneRoute, 0.8)]));
    assert!(share(&log, InsideRun) < 0.1 && share(&log, ZoneRoute) > 0.6);
    Log::book(&mut log, P::WR, &did(P::WR, 10.0, &[(Target, 0.3)]));
    assert_eq!(log.as_ref().unwrap().snaps(), 10.0);
    for _ in 0..60 {
        Log::week(&mut log);
    }
    assert!(log.is_none());

    let mut p = man(P::RB);
    Log::book(&mut p.jobs, P::RB, &inside);
    assert!(Uses::read(&p).of(Attr::LegDrive) != 1.0);
    p.learning = None;
    assert_eq!(Uses::read(&p), Uses::default());
    assert!(style(&p).is_none());
}

/// His page tells it from the same numbers: most first, both lists.
#[test]
fn his_page_tells_his_playstyle() {
    let mut p = man(P::RB);
    let [inside, _] = two_ways(P::RB);
    let fresh = style(&p).unwrap();
    assert!(fresh.work.is_empty() && fresh.snaps == 0.0);
    Log::book(&mut p.jobs, P::RB, &did(P::RB, 900.0, &inside.2));
    let s = style(&p).unwrap();
    assert_eq!(s.work[0].0, InsideRun);
    assert_eq!(s.work.len(), jobs_at(P::RB).len());
    assert!(s.skills.windows(2).all(|x| x[0].1 >= x[1].1));
    assert_eq!(s.skills[0].0, Attr::LegDrive);
    assert_eq!(s.skills.last().unwrap().0, Attr::Catching);
}
