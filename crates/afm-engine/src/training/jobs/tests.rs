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
            let reads = a == Decisions && pos != P::QB;
            let all_snaps = reads || matches!(a, FootballIq | Communication | Concentration);
            let snapper = pos == P::LS || matches!(a, LongSnapping | ShotgunSnap);
            assert!(trained.contains(&a) != (all_snaps || snapper), "{pos:?} {a:?}");
        }
        for (k, &job) in jobs_at(pos).iter().enumerate() {
            assert!(!jobs_at(pos)[..k].contains(&job), "{pos:?} {job:?} twice");
            // The least a kind of work does for him is a hit.
            let taught = teaches(job).iter().any(|t| taught_at(pos, t.0));
            assert!(taught || contact(pos, job) > 0.0, "{pos:?} {job:?} teaches him nothing");
        }
        assert!(jobs_at(pos).len() <= JOBS);
    }
}

/// The numbers behind it are there for every level, spot and skill, and they
/// were measured on today's work (`job_mix fit`).
#[test]
fn the_usual_man_is_known_everywhere() {
    for level in LEVELS {
        for pos in Position::ALL.into_iter().filter(|&p| p != P::LS) {
            let rows = &MIX.skills[level as usize * POSITION_COUNT + pos.index()];
            assert_eq!(rows[0].len(), TRAINED[pos.index()].len(), "{level:?} {pos:?}");
            assert!(rows[0].iter().all(|&x| x > 0.0), "{level:?} {pos:?} {:?}", rows[0]);
            assert!(usual(level, pos).iter().any(|&x| x > 0.0), "{level:?} {pos:?}");
            // His log and what the table says he learns from it agree, or the
            // table is older than what a kind of work teaches and everybody
            // there grows too fast or too slow. They never match in full: the
            // table's number is the one beside which every man of the spot
            // learns 1 on average, and a college's third kicker hardly
            // kicks. A skill he hardly ever uses has too few plays behind it
            // to tell.
            for ((a, his), &table) in trains(pos, usual(level, pos), 1.0).zip(&rows[0]).filter(|x| *x.1 >= 0.1) {
                assert!((his / table - 1.0).abs() < 0.25, "{level:?} {pos:?} {a:?}: {his:.3} beside {table:.3}");
            }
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

/// Using a skill never costs, more of the same adds less and less, and no
/// amount of it pays more than `MOST` usual lessons.
#[test]
fn more_of_the_same_pays_less_and_less() {
    let paid: Vec<f64> = (0..40).map(|k| worth(f64::from(k) * 0.25)).collect();
    assert_eq!((paid[0], paid[4]), (0.0, 1.0));
    assert!(paid.windows(2).all(|x| x[1] > x[0]));
    assert!(paid.windows(3).all(|x| x[2] - x[1] < x[1] - x[0]));
    assert!(worth(1e6) < MOST && worth(1e6) > 0.99 * MOST);
    let mut his = Uses::default();
    for x in [0.25, 1.0, 2.0, 5.0] {
        his.0[Attr::Catching.index()] = worth(x) as f32;
        assert!((his.times(Attr::Catching) - x).abs() < 1e-3, "{x}");
    }
    // Only the drills of his whole room reach a man who never uses it.
    let mut never = Uses::default();
    never.0[Attr::Catching.index()] = 0.0;
    assert_eq!(never.lesson(Attr::Catching), Lesson { practice: SAME, games: 0.0 });
}

/// A run play's work, whatever came of it: bad plays teach too.
#[test]
fn a_play_teaches_whether_it_worked_or_not() {
    let at = |id: u32, side: usize| match (id, side) {
        (3, 0) => Some(P::OT),
        _ => Some([P::RB, P::IOL, P::DT, P::LB, P::WR][id as usize - 1]),
    };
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
    // A tackle who helps out on offense, as at a small high school: that snap
    // says nothing about how he plays his own spot, and all about the other.
    let mut both = PlayRecord::new(1, 1, 600.0, 0, PlayType::Run);
    (both.on_field, both.carrier) = ([vec![1, 3], vec![4]], Some(1));
    let mut turned = PlayRecord::new(1, 1, 560.0, 1, PlayType::Run);
    (turned.on_field, turned.carrier) = ([vec![5], vec![3]], Some(5));
    let rows: Vec<_> = count(&[both, turned], &at).iter().map(|x| (x.0, x.1, x.2.snaps)).collect();
    assert_eq!(rows, [(1, P::RB, 1.0), (3, P::OT, 1.0), (4, P::LB, 1.0), (5, P::WR, 1.0), (3, P::DT, 1.0)]);
}

/// A boy who starts on both sides of the ball learns both spots, each from
/// what he does there. A back who also plays linebacker grows as a back like
/// one who only carries it, and learns to tackle and shed blocks not far
/// behind a boy who only plays linebacker.
#[test]
fn a_boy_who_plays_both_ways_learns_both_spots() {
    let back = did(P::RB, 550.0, &two_ways(P::RB)[0].2);
    let backer = did(P::LB, 550.0, &two_ways(P::LB)[0].2);
    let year = |own: P, also: bool| {
        // The same boy every time: a skill learns by the body under it.
        let mut p = man(own);
        p.age = 15;
        for a in Attr::ALL {
            p.attributes.set(a, if crate::open_learning::teachable(a) { 40.0 } else { 45.0 });
        }
        Log::book(&mut p.jobs, own, if own == P::RB { &back } else { &backer });
        if also {
            Log::book_at(&mut p.jobs, own, P::LB, &backer);
        }
        let ctx = SeasonContext::new(Level::HS, 12.0, PlayingTime::Starter);
        develop_season(&mut p, &ctx, &mut Rng::new("both-ways"));
        p
    };
    let (one, both, there) = (year(P::RB, false), year(P::RB, true), year(P::LB, false));
    let gain = |p: &Player, a: Attr| p.attributes.get(a) - 40.0;
    let mut there_all = Vec::new();
    for a in Attr::ALL.into_iter().filter(|&a| crate::open_learning::teachable(a)) {
        let (own, second) = (taught_at(P::RB, a), taught_at(P::LB, a));
        let (alone, his, theirs) = (gain(&one, a), gain(&both, a), gain(&there, a));
        println!(
            "{a:?} (back {own}, backer {second}): {alone:.1} as a back, {his:.1} as both, {theirs:.1} as a backer"
        );
        if own {
            // What both spots use gets more of his staff's weeks, so the rest
            // gets a touch less of them.
            assert!(his > alone - 0.5, "{a:?} {his:.2} {alone:.2}");
            // He does the work of both men, and only fades once.
            let most = if second { alone + theirs + crate::open_learning::FADE_YEAR } else { alone };
            assert!(his < most + 0.2, "{a:?} {his:.2} {alone:.2} {theirs:.2}");
        } else if second {
            assert_eq!(alone, 0.0, "{a:?}");
            // He gets less of it than a backer does, whose room drills it
            // together and whose staff drills him for it, but it gets better
            // as a backer's does: only the days he works there take from it.
            assert!(his > 0.0 && his < theirs && his > 0.5 * theirs - 0.5, "{a:?} {his:.2} {theirs:.2}");
            there_all.push((his, theirs));
        } else if a == Attr::Physicality {
            // How often he hits somebody counts over all his snaps, so he
            // gets what a man between the two would.
            let (low, high) = (alone.min(theirs), alone.max(theirs));
            assert!((low - 0.05..high + 0.05).contains(&his), "{his:.2} {alone:.2} {theirs:.2}");
        } else {
            assert_eq!(his, alone, "{a:?}");
        }
    }
    let sum = |of: fn(&(f64, f64)) -> f64| there_all.iter().map(of).sum::<f64>();
    let (his, theirs) = (sum(|x| x.0), sum(|x| x.1));
    assert!(his > 0.5 * theirs, "at the other spot {his:.1}, a backer {theirs:.1}");
}

/// His log keeps a spot on each side of the ball. One who moves to the spot
/// he already played goes on from there, one side's spot never counts as the
/// other's, and a log from before men had two loads as it was.
#[test]
fn the_log_keeps_both_spots() {
    let mut log = None;
    Log::book(&mut log, P::WR, &did(P::WR, 400.0, &[(Target, 0.1)]));
    assert!(!serde_json::to_string(&log).unwrap().contains("also"));
    let old = r#"{"at":"RB","done":[0,0,0,0,0,0,0,0,0,0],"snaps":300}"#;
    assert_eq!(serde_json::from_str::<Log>(old).unwrap().snaps(), 300.0);
    Log::book_at(&mut log, P::WR, P::CB, &did(P::CB, 300.0, &[(ManCover, 0.5)]));
    Log::book_at(&mut log, P::WR, P::S, &did(P::S, 100.0, &[(ZoneCover, 0.5)]));
    Log::book_at(&mut log, P::WR, P::TE, &did(P::TE, 50.0, &[(InlineBlock, 0.5)]));
    let spots = |l: &Option<Box<Log>>| l.as_ref().unwrap().spots().map(|l| (l.at, l.snaps())).collect::<Vec<_>>();
    assert_eq!(spots(&log), [(P::WR, 400.0), (P::CB, 300.0), (P::S, 100.0)]);

    let mut p = man(P::WR);
    p.jobs = log.clone();
    let seconds: Vec<_> = Second::read(&p).iter().map(|s| (s.pos, s.part)).collect();
    assert_eq!(seconds, [(P::CB, 0.375), (P::S, 0.125)]);
    p.learning = None;
    assert!(Second::read(&p).is_empty());

    // He becomes a corner for good: what he did there leads now, and what he
    // did as a receiver is his other spot. As a safety he is no corner.
    Log::book(&mut log, P::CB, &did(P::CB, 10.0, &[]));
    assert_eq!(spots(&log), [(P::CB, 310.0), (P::WR, 400.0)]);
    Log::book(&mut log, P::S, &did(P::S, 10.0, &[]));
    assert_eq!(spots(&log), [(P::S, 10.0), (P::WR, 400.0)]);
    (0..40).for_each(|_| Log::week(&mut log));
    assert_eq!(spots(&log).len(), 1, "{log:?}");
    (0..120).for_each(|_| Log::week(&mut log));
    assert!(log.is_none());
}

/// Another part of the game gives him the spot he fits best there, the
/// kicks the kicker's and the punts the punter's. His own never changes.
#[test]
fn his_other_spot_is_where_he_fits_best() {
    for p in crate::game::synthetic::synthetic_league(Level::HS, 2, 5).iter().flat_map(|t| &t.players) {
        for there in 0..4 {
            let at = spot(p, there);
            assert_eq!(part(at), there);
            if part(p.position) == there {
                assert_eq!(at, p.position);
            } else {
                let could = Position::ALL.into_iter().filter(|&x| part(x) == there && x != P::LS);
                assert!(could.into_iter().all(|x| p.overall_at(x) <= p.overall_at(at)));
            }
        }
        assert_eq!((spot(p, 2), spot(p, 3) == P::P), (if p.position == P::LS { P::LS } else { P::K }, true));
    }
}

/// A small school's kicker who also plays receiver kicks as often as one who
/// only kicks, so he learns to kick like him, and to play receiver from his
/// snaps there. A receiver who kicks learns a little of it.
#[test]
fn a_boy_who_kicks_too_learns_both() {
    let kicks = did(P::K, 80.0, &[(ShortKick, 0.32), (LongKick, 0.04), (Kickoff, 0.64)]);
    let routes = did(P::WR, 550.0, &two_ways(P::WR)[0].2);
    let year = |own: P, loads: &[(P, Count)]| {
        let mut p = man(own);
        p.age = 15;
        for a in Attr::ALL.into_iter().filter(|&a| crate::open_learning::teachable(a)) {
            p.attributes.set(a, 40.0);
        }
        loads.iter().for_each(|(at, c)| Log::book_at(&mut p.jobs, own, *at, c));
        let ctx = SeasonContext::new(Level::HS, 12.0, PlayingTime::Starter);
        develop_season(&mut p, &ctx, &mut Rng::new("kicks-too"));
        move |a: Attr| p.attributes.get(a) - 40.0
    };
    let (kicker, receiver) = (year(P::K, &[(P::K, kicks)]), year(P::WR, &[(P::WR, routes)]));
    let both = year(P::K, &[(P::K, kicks), (P::WR, routes)]);
    let and_kicks = year(P::WR, &[(P::WR, routes), (P::K, kicks)]);
    for a in [Attr::ShortKickAccuracy, Attr::KickoffTechnique] {
        assert!(both(a) > kicker(a) - 0.5 && kicker(a) > 1.0, "{a:?} {:.2} {:.2}", both(a), kicker(a));
        assert!(receiver(a) == 0.0 && and_kicks(a) > 0.0 && and_kicks(a) < 0.5 * kicker(a), "{a:?}");
    }
    for a in [Attr::BallTracking, Attr::ContestedCatch] {
        assert!(kicker(a) == 0.0 && both(a) > 0.5 * receiver(a) && receiver(a) > 1.0, "{a:?} {:.2}", both(a));
    }
}

/// A game teaches each spot from the snaps he took there. A back who takes
/// half of his at linebacker learns less of running from it than one who only
/// runs, and some of tackling. A receiver's kicks take nothing from what it
/// teaches him as a receiver.
#[test]
fn a_game_teaches_the_spot_he_played() {
    let of = |pos: P| (pos, did(pos, 550.0, &two_ways(pos)[0].2));
    let kicks = (P::K, did(P::K, 80.0, &[(ShortKick, 0.32), (LongKick, 0.04), (Kickoff, 0.64)]));
    let games = |own: P, loads: &[(P, Count)]| {
        let mut p = man(own);
        p.age = 15;
        for a in Attr::ALL.into_iter().filter(|&a| crate::open_learning::teachable(a)) {
            p.attributes.set(a, 40.0);
        }
        loads.iter().for_each(|(at, c)| Log::book_at(&mut p.jobs, own, *at, c));
        let mut ctx = SeasonContext::new(Level::HS, 12.0, PlayingTime::Starter);
        (ctx.defer, ctx.snaps, ctx.results) = (true, Some(0.85), Some(Default::default()));
        p.train.year.flags |= 8;
        develop_season(&mut p, &ctx, &mut Rng::new("one-game"));
        let before = p.attributes;
        crate::training::reps_land(&mut p, 0.2, 0.3, None);
        move |a: Attr| p.attributes.get(a) - before.get(a)
    };
    let (back, both) = (games(P::RB, &[of(P::RB)]), games(P::RB, &[of(P::RB), of(P::LB)]));
    let (receiver, and_kicks) = (games(P::WR, &[of(P::WR)]), games(P::WR, &[of(P::WR), kicks]));
    for a in [Attr::BallCarrierVision, Attr::LegDrive] {
        assert!(both(a) > 0.3 * back(a) && both(a) < back(a), "{a:?} {:.3} {:.3}", both(a), back(a));
    }
    for a in [Attr::Tackling, Attr::BlockShedding] {
        assert!(back(a) == 0.0 && both(a) > 0.0, "{a:?} {:.3}", both(a));
    }
    for a in Attr::ALL.into_iter().filter(|&a| crate::open_learning::teachable(a)) {
        assert_eq!(receiver(a), and_kicks(a), "{a:?}");
        assert!(receiver(a) > 0.0 || !taught_at(P::WR, a), "{a:?}");
    }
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
                    // A high school's usual tight end blocks inline on 0.65.
                    (InlineBlock, 0.78),
                    (PassSet, 0.08),
                    (MetPower, 0.04),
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
        P::OT | P::IOL => [
            ("pass sets", Attr::PassBlocking, line(0.75, ZoneBlock)),
            ("run blocks", Attr::RunBlocking, line(0.35, ZoneBlock)),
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

/// Three years of one man as a college starter who does this work, with a
/// focus or with his staff's drills.
fn grown(pos: P, jobs: &[(Job, f32)], focus: Option<Attr>) -> crate::attributes::Attributes {
    let mut p = man(pos);
    for year in 0..3 {
        Log::book(&mut p.jobs, pos, &did(pos, 900.0, jobs));
        let mut ctx = SeasonContext::new(Level::FBS, 15.0, PlayingTime::Starter);
        ctx.focus = focus;
        develop_season(&mut p, &ctx, &mut Rng::new(format!("job-year-{year}")));
        (0..52).for_each(|_| Log::week(&mut p.jobs));
    }
    p.attributes
}

/// What he does drives his growth (D17). One man, the same coaches and the
/// same three years, used two ways: at every spot each one is ahead in the
/// skill his plays were about.
#[test]
fn the_same_man_becomes_what_he_does() {
    for pos in Position::ALL.into_iter().filter(|&p| p != P::LS) {
        let ways = two_ways(pos);
        let ends = ways.each_ref().map(|(_, _, jobs)| grown(pos, jobs, None));
        for (k, (name, a, _)) in ways.iter().enumerate() {
            let (his, other) = (ends[k].get(*a), ends[1 - k].get(*a));
            println!("{pos:?} {name}: {a:?} {his:.1}, used the other way {other:.1}");
            // A punter's two jobs share most of their skills.
            let clear = if pos == P::P { 1.5 } else { 4.0 };
            assert!(his > other + clear, "{pos:?} {name}: {a:?} {his:.1} beside {other:.1}");
        }
    }
}

/// How he is used is the driving point (D17), not a side modifier: it moves
/// a man at least as far as his coach's focus does. The gap between the two
/// ways in the skill each is after, beside what a focus on it adds to a man
/// who does what the usual one does, in the same three years.
#[test]
fn his_role_moves_him_as_far_as_a_focus() {
    let (mut role, mut focus, mut n) = (0.0, 0.0, 0.0);
    for pos in Position::ALL.into_iter().filter(|&p| !matches!(p, P::LS | P::P)) {
        let ways = two_ways(pos);
        let ends = ways.each_ref().map(|(_, _, jobs)| grown(pos, jobs, None));
        let usual: Vec<(Job, f32)> =
            jobs_at(pos).iter().zip(usual(Level::FBS, pos)).map(|(&job, &x)| (job, x as f32)).collect();
        let plain = grown(pos, &usual, None);
        for (k, &(name, a, _)) in ways.iter().enumerate() {
            let gap = ends[k].get(a) - ends[1 - k].get(a);
            let lift = grown(pos, &usual, Some(a)).get(a) - plain.get(a);
            println!("{pos:?} {name}: {a:?} {gap:.1} apart by his role, {lift:.1} more with a focus");
            (role, focus, n) = (role + gap, focus + lift, n + 1.0);
        }
    }
    println!("on average {:.1} by his role, {:.1} by a focus", role / n, focus / n);
    assert!(role > focus, "{:.1} by his role, {:.1} by a focus", role / n, focus / n);
}

/// Practice gives each man the work of his own role (`deal`): two backs who
/// get the same snaps of it split the inside runs and the throws the way they
/// split them on Saturday, and the team runs what it ran.
#[test]
fn practice_gives_a_man_the_work_of_his_role() {
    let usual = usual(Level::FBS, P::RB);
    let rep = |jobs: &[(Job, f32)], snaps: f32| {
        let mut log = None;
        Log::book(&mut log, P::RB, &did(P::RB, 900.0, jobs));
        let ran = did(P::RB, snaps, &[(InsideRun, 0.3), (Target, 0.1), (ZoneRoute, 0.4)]);
        Rep { pos: P::RB, count: ran, role: role(P::RB, log.as_deref(), usual) }
    };
    let [inside, catches] = two_ways(P::RB);
    let mut team = [rep(&inside.2, 20.0), rep(&catches.2, 20.0), rep(&catches.2, 5.0)];
    deal(&mut team);
    let of = |r: &Rep, job: Job| r.count.done[jobs_at(P::RB).iter().position(|&j| j == job).unwrap()];
    let ran = |job: Job| team.iter().map(|r| of(r, job)).sum::<f32>();
    assert!((ran(InsideRun) - 0.3 * 45.0).abs() < 1e-3 && (ran(Target) - 0.1 * 45.0).abs() < 1e-3);
    assert!(of(&team[0], InsideRun) > 2.0 * of(&team[1], InsideRun));
    assert!(of(&team[1], Target) > 3.0 * of(&team[0], Target));
    // A man with a quarter of the snaps gets a quarter of the work, and
    // nobody's snaps change.
    assert!((of(&team[2], Target) * 4.0 - of(&team[1], Target)).abs() < 1e-3);
    assert_eq!(team.each_ref().map(|r| r.count.snaps), [20.0, 20.0, 5.0]);
    // Before a man has played he is the usual one.
    assert_eq!(role(P::RB, None, usual), [1.0; JOBS]);
}

/// His staff's drills follow his job (`instruction::drills`): at every spot,
/// used either way, the skill that way is about gets more of his weeks than
/// of most men's. A power back and a receiving back get different ones, and
/// so do the guards of a gap run team and a zone run team. Over two years
/// each comes up as often as its share, with no luck in it.
#[test]
fn his_staff_drills_him_for_his_job() {
    use crate::training::instruction::{drills, staff_drill};
    let used = |pos: P, jobs: &[(Job, f32)]| {
        let mut p = man(pos);
        for a in Attr::ALL.into_iter().filter(|&a| taught_at(pos, a)) {
            p.attributes.set(a, 60.0);
        }
        Log::book(&mut p.jobs, pos, &did(pos, 900.0, jobs));
        p
    };
    let shares = |p: &Player| drills(p.position, &p.attributes, &Uses::read(p)).collect::<Vec<_>>();
    let share = |p: &Player, a: Attr| shares(p).iter().filter(|x| x.0 == a).map(|x| x.1).sum::<f64>();
    for pos in Position::ALL.into_iter().filter(|&p| p != P::LS) {
        let level = level_now(&man(pos)).unwrap_or(Level::HS);
        let most: Vec<(Job, f32)> =
            jobs_at(pos).iter().zip(usual(level, pos)).map(|(&job, &x)| (job, x as f32)).collect();
        let plain = used(pos, &most);
        for (name, a, jobs) in two_ways(pos) {
            let p = used(pos, &jobs);
            let all = shares(&p);
            let (his, most) = (share(&p, a), share(&plain, a));
            println!("{pos:?} {name}: {:.0}% of his weeks on {a:?}, {:.0}% of most men's", 100.0 * his, 100.0 * most);
            assert!((all.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-9);
            assert!(his > 1.1 * most, "{pos:?} {name}: {a:?} {his:.2} {most:.2}");
            let weeks: Vec<Attr> = (0..104).map(|w| staff_drill(&p, 20_002 + 7 * w)).collect();
            for (a, share) in all {
                let had = weeks.iter().filter(|&&x| x == a).count() as f64 / 104.0;
                assert!((had - share).abs() < 0.03, "{pos:?} {name}: {a:?} {had:.2} of the weeks, {share:.2} asked");
            }
        }
    }
    // A back by his role, a guard by his team's run game.
    let [inside, catches] = two_ways(P::RB).map(|way| used(P::RB, &way.2));
    let [gap, zone] = [GapBlock, ZoneBlock].map(|run| used(P::IOL, &[(PassSet, 0.5), (run, 0.5)]));
    for (his, other, a) in [
        (&inside, &catches, Attr::LegDrive),
        (&catches, &inside, Attr::Catching),
        (&gap, &zone, Attr::Anchor),
        (&zone, &gap, Attr::BlockingInSpace),
    ] {
        assert!(share(his, a) > 3.0 * share(other, a), "{a:?} {:.2} {:.2}", share(his, a), share(other, a));
    }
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
    // A boy who hasn't had a season has nothing to tell yet.
    assert!(style(&p).is_none());
    develop_season(&mut p, &SeasonContext::new(Level::FBS, 12.0, PlayingTime::Starter), &mut Rng::new("page"));
    let fresh = style(&p).unwrap();
    assert!(fresh.work.is_empty() && fresh.snaps == 0.0);
    Log::book(&mut p.jobs, P::RB, &did(P::RB, 900.0, &inside.2));
    let s = style(&p).unwrap();
    assert_eq!(s.work[0].0, InsideRun);
    assert_eq!(s.work.len(), jobs_at(P::RB).len());
    assert!(s.skills.windows(2).all(|x| x[0].1 >= x[1].1));
    assert_eq!(s.skills[0].0, Attr::LegDrive);
    // He is never thrown to, so finding the ball and catching it come last.
    let last: Vec<Attr> = s.skills[s.skills.len() - 2..].iter().map(|x| x.0).collect();
    assert!(last.contains(&Attr::Catching) && last.contains(&Attr::BallTracking), "{last:?}");
}

/// A career saved before its logs were begun beside the men at each spot
/// has them begun from the books on its next Monday, over what it had, and
/// only once: after that his own work is all that goes on them.
#[test]
fn an_older_career_begins_its_logs_on_its_next_monday_once() {
    use crate::game::synthetic::synthetic_league;
    use crate::game::{GameSetup, play_game};
    use crate::world::data::Division;
    use crate::world::tally::{Level as Book, games};
    use std::collections::BTreeMap;
    let mut w = crate::tests::legacy::seat("college");
    w.start_recording();
    w.career.as_mut().unwrap().open_development = true;
    let of = |w: &crate::world::World, i: usize| w.people[i].player.jobs.clone();
    // One game in this season's books, played by men of two of its schools.
    let league = synthetic_league(Level::FBS, 2, 29);
    let spot: BTreeMap<u32, P> = league.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    let schools: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).collect();
    let schools = [schools[0], schools[1]];
    let g = play_game(&GameSetup::new(&league[0], &league[1], Level::FBS, 5)).stats;
    let facts = games::Facts {
        level: Book::College,
        season: w.year,
        date: w.today,
        kind: "regular",
        teams: schools.map(|j| j as u32),
        group: String::new(),
        neutral: false,
        conference: false,
        weather: Default::default(),
        ranked: [false; 2],
        spread: None,
        lv: Some(Level::FBS),
    };
    let mut part = games::part(facts, &g, true, &|_, id| spot.get(&id).copied());
    let mut men: Vec<usize> = Vec::new();
    part.players.retain_mut(|p| {
        let roster = &w.programs[schools[usize::from(p.side)]].roster;
        let him = roster.iter().find(|&&i| Some(w.people[i].player.position) == p.pos && !men.contains(&i));
        let Some(&i) = him else { return false };
        men.push(i);
        p.id = w.people[i].player.id;
        true
    });
    w.tally_game(part);
    // Someone the books don't know, with work of his own behind him.
    let other = (0..w.people.len()).find(|&i| !men.contains(&i) && w.people[i].player.position == P::RB).unwrap();
    Log::book(&mut w.people[other].player.jobs, P::RB, &did(P::RB, 200.0, &[(InsideRun, 0.9)]));
    let his = of(&w, other);
    meet_systems(&mut w);
    let begun: Vec<_> = men.iter().map(|&i| of(&w, i)).collect();
    assert!(begun.iter().flatten().count() > 60, "{} logs of {} men", begun.iter().flatten().count(), men.len());
    assert!(w.career.as_ref().unwrap().logs_begun);
    // As the first builds left them: another log, and no word of it.
    let work = did(P::RB, 500.0, &[(InsideRun, 1.0)]);
    let back = (0..men.len()).find(|&k| w.people[men[k]].player.position == P::RB && begun[k].is_some()).unwrap();
    Log::book(&mut w.people[men[back]].player.jobs, P::RB, &work);
    w.career.as_mut().unwrap().logs_begun = false;
    meet_systems(&mut w);
    assert_eq!(men.iter().map(|&i| of(&w, i)).collect::<Vec<_>>(), begun);
    // From then on his own work stays, and so did the other man's all along.
    Log::book(&mut w.people[men[back]].player.jobs, P::RB, &work);
    let now = of(&w, men[back]);
    meet_systems(&mut w);
    assert_eq!(of(&w, men[back]), now);
    assert_eq!(of(&w, other), his);
}

/// A season's book gives a man the log his plays would have: on the same
/// games, what `last_season::work` reads out of the tallies and what `count`
/// saw on the plays set him as far from his spot's usual man, the same way.
/// And read `beside` each other the men of a spot average the usual man of
/// the file, whose year holds practices too, whatever their games were like.
#[test]
fn last_seasons_book_tells_what_he_did() {
    use crate::calendar::Date;
    use crate::game::synthetic::synthetic_league;
    use crate::game::{GameSetup, play_game};
    use crate::world::tally::{Level as Book, games, players, teams};
    use last_season::{Called, beside, work};
    use std::collections::BTreeMap;
    // One league has eight tackles, and how well their books tell them apart
    // runs from 0.44 to 0.86 between leagues of the same engine.
    const LEAGUES: u64 = 6;
    let mut told: BTreeMap<(usize, usize), Vec<f64>> = BTreeMap::new();
    let leagues = [(Level::NFL, Book::Nfl), (Level::FBS, Book::College)].into_iter();
    for ((level, book), seed) in leagues.flat_map(|l| (0..LEAGUES).map(move |s| (l, s))) {
        let league = synthetic_league(level, 4, 29 + seed as u32);
        let spot: BTreeMap<u32, Position> =
            league.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
        let mut saw: BTreeMap<u32, Count> = BTreeMap::new();
        let (mut men, mut sides) = (players::Open::default(), teams::Open::default());
        let meet = |k: u64| [(k % 4) as usize, ((k + 1 + k / 4 % 3) % 4) as usize];
        let play = |k: u64| {
            let [h, a] = meet(k);
            play_game(&GameSetup::new(&league[h], &league[a], level, 900 + 1000 * seed + k)).stats
        };
        let played: Vec<_> = (0..36u64).into_par_iter().map(play).collect();
        for (k, g) in (0u64..).zip(played) {
            let [h, a] = meet(k);
            for (id, _, c) in count(&g.plays, &|id, there| spot.get(&id).copied().filter(|&p| part(p) == there)) {
                saw.entry(id).or_default().add(&c, 1.0);
            }
            let date = Date::ymd(2026, 9, 6).add(k as i32);
            let facts = games::Facts {
                level: book,
                season: 2026,
                date,
                kind: "regular",
                teams: [h as u32, a as u32],
                group: String::new(),
                neutral: false,
                conference: false,
                weather: Default::default(),
                ranked: [false; 2],
                spread: None,
                lv: Some(level),
            };
            let part = games::part(facts, &g, true, &|_, id| spot.get(&id).copied());
            for p in part.players {
                let team = [h, a][usize::from(p.side.min(1))] as u32;
                men.add(book, date, team, k, p);
            }
            for (side, t) in part.sides.unwrap().into_iter().enumerate() {
                sides.add(book, [h, a][side] as u32, date.0, t, [&part.adv[side], &part.adv[1 - side]], [0, 0]);
            }
        }
        let called: BTreeMap<u32, Called> = sides.rows().iter().map(|(_, s)| (s.team, Called::of(s))).collect();
        let mean = Called::mean(&called.values().copied().collect::<Vec<_>>());
        // Four teams meet each other all year: their own usual man, by spot.
        let mut all: BTreeMap<usize, Count> = BTreeMap::new();
        for (id, c) in &saw {
            all.entry(spot[id].index()).or_default().add(c, 1.0);
        }
        let own = |pos: Position| all[&pos.index()].done.map(|x| f64::from(x / all[&pos.index()].snaps.max(1.0)));
        let mut read: BTreeMap<usize, Count> = BTreeMap::new();
        let mut apart: BTreeMap<usize, Vec<[f64; 2]>> = BTreeMap::new();
        let mut books = Vec::new();
        for (_, s) in men.rows() {
            let Some(pos) = s.pos.filter(|&p| all.contains_key(&p.index())) else { continue };
            let (Some(c), Some(real)) = (work(&s, &called[&s.team], &mean, &own(pos)), saw.get(&s.id)) else {
                continue;
            };
            read.entry(pos.index()).or_default().add(&c, 1.0);
            books.push((pos, c));
            if real.snaps < 150.0 {
                continue;
            }
            let [his, real] = [&c, real].map(|c| {
                let mut log = None;
                Log::book(&mut log, pos, c);
                uses(level, pos, 0, log.as_deref())
            });
            for a in Attr::ALL.into_iter().filter(|&a| taught_at(pos, a)) {
                apart.entry(pos.index()).or_default().push([his.of(a), real.of(a)]);
            }
        }
        let mut start: BTreeMap<usize, Count> = BTreeMap::new();
        for (pos, c) in &books {
            let his = beside(c, &read[&pos.index()], usual(level, *pos));
            start.entry(pos.index()).or_default().add(&his, 1.0);
        }
        for (&k, c) in &start {
            let pos = Position::ALL[k];
            for ((job, x), usual) in jobs_at(pos).iter().zip(c.done).zip(usual(level, pos)) {
                let x = f64::from(x / c.snaps);
                assert!((x - usual).abs() < 0.01 * usual + 1e-4, "{level:?} {pos:?} {job:?}: {x:.4}, usual {usual:.4}");
            }
        }
        for (k, v) in &apart {
            let (pos, c, plays) = (Position::ALL[*k], &read[k], &all[k]);
            let n = v.len() as f64;
            let sum = |f: &dyn Fn(&[f64; 2]) -> f64| v.iter().map(f).sum::<f64>();
            let m = [0, 1].map(|i| sum(&|x| x[i]) / n);
            let both = |i: usize, j: usize| sum(&|x| (x[i] - m[i]) * (x[j] - m[j]));
            let r = both(0, 1) / (both(0, 0) * both(1, 1)).sqrt();
            let each = jobs_at(pos).iter().enumerate();
            let each = each.map(|(k, j)| format!("{j:?} {:.2}", c.done[k] / plays.done[k].max(1.0)));
            println!(
                "{level:?} {pos:?}: r {r:.2}, off by {:.3} where he is {:.3} from the usual man; book over plays: {}",
                sum(&|x| (x[0] - x[1]).abs()) / n,
                sum(&|x| (x[1] - 1.0).abs()) / n,
                each.collect::<Vec<_>>().join(", ")
            );
            assert!((c.snaps / plays.snaps - 1.0).abs() < 0.01, "{level:?} {pos:?} snaps {} {}", c.snaps, plays.snaps);
            told.entry((level as usize, *k)).or_default().push(r);
        }
    }
    let mut short = Vec::new();
    for ((level, k), r) in told {
        let (level, pos, r) = (LEVELS[level], Position::ALL[k], r.iter().sum::<f64>() / r.len() as f64);
        println!("{level:?} {pos:?}: {r:.3} over {LEAGUES} leagues");
        // The book doesn't say how a blocker was rushed, only which moves a
        // rusher won with.
        let least = match pos {
            P::OT => 0.5,
            P::IOL => 0.75,
            P::EDGE | P::DT => 0.8,
            _ => 0.9,
        };
        if r < least {
            short.push(format!("{level:?} {pos:?}: {r:.2}"));
        }
    }
    assert!(short.is_empty(), "{short:?}");
}
