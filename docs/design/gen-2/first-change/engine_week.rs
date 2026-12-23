//! Integration fixture for an isolated AFM checkout. Copy this file to
//! crates/afm-engine/tests/gen2_focus_week.rs. See build-day.md.

use afm_engine::attributes;
use afm_engine::calendar::{Date, Weekday, YearDates};
use afm_engine::development::{Focus, USUAL_FOCUS_MINUTES};
use afm_engine::player::{ProspectOptions, generate_prospect};
use afm_engine::tendencies::Style;
use afm_engine::training::plan::neutral;
use afm_engine::training::rules::{Block, Frame, Tier, weekly_base};
use afm_engine::training::seat::{focus_minutes, staff_works};
use afm_engine::training::week::{block_of_week, staff_week, work_out};
use afm_engine::training::work::Role;
use afm_engine::training::{Family, Train, cover};
use afm_engine::{Attr, Player, Position, Rng};

#[path = "../../../docs/design/gen-2/first-change/open_learning.rs"]
mod open_learning;
use open_learning::{FocusHistory, FocusWeek, WorkError, focus_budget};

fn prospect(position: Position) -> Player {
    generate_prospect(&mut Rng::new("open-week"), ProspectOptions {
        id: Some(1 + position.index() as u32),
        position: Some(position),
        age: Some(18),
        talent_z: Some(1.0),
    })
}

/// Use AFM's college calendar, fitted staff and neutral schedules, actual
/// focus-minute calculation and calendar coverage. Verified drill names
/// and player attendance remain explicit inputs supplied by each test.
fn schedule<'a>(
    year: &YearDates,
    frame: &Frame,
    train: &mut Train,
    day: Date,
    role: Role,
    plan: (Attr, Option<Attr>),
    verified: &'a [Attr],
) -> FocusWeek<'a> {
    let games: Vec<_> = year.cfb_weeks.iter().copied()
        .filter(|&g| g >= day && g < day.add(7)).collect();
    let tier = Tier::College;
    let block = block_of_week(frame, day);
    let (team, actual) = work_out(tier, frame, day, &Style::default(), &games, false, "", false, 0);
    let normal = staff_week(tier, frame, day, &games, false, "", false, &|slot| neutral(tier, slot));
    let minutes = if !team.own && staff_works(&normal, false) {
        focus_minutes(&actual, &normal, &actual, role, block == Block::Camp, false, None)
    } else {
        0.0
    };
    let focus = Focus::two(plan.0, plan.1, minutes);
    let base = weekly_base(frame, &frame.weeks(), block);
    let covered = cover(train, &base);
    let source = if role == Role::Specialist { Family::Kicking } else { Family::Technique };
    FocusWeek {
        monday: day.0,
        covered_share: covered[source as usize],
        attended_fraction: (focus.minutes / USUAL_FOCUS_MINUTES).min(1.0),
        first: focus.attr,
        second: focus.second,
        verified,
    }
}

fn college() -> (YearDates, Frame, Date) {
    let year = YearDates::new(2026);
    let frame = Frame::college(&year, year.conference_championships, true);
    let monday = year.cfb_weeks[2].on_or_before(Weekday::Mon);
    (year, frame, monday)
}

#[test]
fn same_scheduled_work_ignores_only_the_changed_ceiling() {
    use Attr::{Release, RouteRunning};
    let (year, frame, day) = college();
    let mut low = prospect(Position::WR);
    low.attributes.set(RouteRunning, 55.0);
    low.attributes.set(Release, 55.0);
    // Change one field of a synthetic fixture. No user save or debug build.
    let mut fixture = serde_json::to_value(&low).unwrap();
    let mut with_ceiling = |n: u32| -> Player {
        fixture["ceilings"][RouteRunning.index()] = n.into();
        serde_json::from_value(fixture.clone()).unwrap()
    };
    let mut low = with_ceiling(55);
    let mut high = with_ceiling(85);
    let week = schedule(&year, &frame, &mut low.train, day, Role::Starter,
                        (RouteRunning, Some(Release)), &[RouteRunning, Release]);
    let other = schedule(&year, &frame, &mut high.train, day, Role::Starter,
                         (RouteRunning, Some(Release)), &[RouteRunning, Release]);
    let before = low.attributes;
    let mut single = before;
    let mut absent = before;
    FocusHistory::default().settle(&mut single, FocusWeek { second: None, ..week }).unwrap();
    FocusHistory::default().settle(&mut absent, FocusWeek { attended_fraction: 0.0, ..week }).unwrap();
    FocusHistory::default().settle(&mut low.attributes, week).unwrap();
    FocusHistory::default().settle(&mut high.attributes, other).unwrap();
    assert_eq!(low.attributes, high.attributes);
    assert_eq!(low.body, high.body);
    let cap = |p: &Player| serde_json::to_value(p).unwrap()["ceilings"][RouteRunning.index()]
        .as_f64().unwrap();
    assert_eq!(cap(&low), 55.0);
    assert_eq!(cap(&high), 85.0);
    assert!(low.attributes.get(RouteRunning) > cap(&low));
    assert_eq!(low.attributes.get(Release), low.attributes.get(RouteRunning));
    assert!(single.get(RouteRunning) > low.attributes.get(RouteRunning));
    assert_eq!(single.get(Release), 55.0);
    assert_eq!(absent, before);
    println!("WR {:?} share={:.8} attendance={:.5} single={:.6} split={:.6} missed={:.6}",
             day.parts(), week.covered_share, week.attended_fraction, single.get(RouteRunning),
             low.attributes.get(RouteRunning), absent.get(RouteRunning));
}

#[test]
fn player_and_history_reload_before_and_after_a_paid_week() {
    use Attr::{ManCoverage, Press};
    let (year, frame, day) = college();
    let mut p = prospect(Position::CB);
    let before = p.attributes;
    let apply = |player: &mut Player, history: &mut FocusHistory, date| {
        // cover mutates Train. A replay must not consume future calendar
        // share even when it fails before the rating write.
        let mut staged = player.train;
        let week = schedule(&year, &frame, &mut staged, date, Role::Backup,
                            (ManCoverage, None), &[ManCoverage]);
        history.settle(&mut player.attributes, week)?;
        player.train = staged;
        Ok::<(), WorkError>(())
    };
    let mut history = FocusHistory::default();
    let checkpoint = |player: &Player, history: &FocusHistory| -> (Player, FocusHistory) {
        let bytes = rmp_serde::to_vec_named(&(player, history)).unwrap();
        rmp_serde::from_slice(&bytes).unwrap()
    };
    let (mut early, mut pending) = checkpoint(&p, &history);
    apply(&mut p, &mut history, day).unwrap();
    apply(&mut early, &mut pending, day).unwrap();
    assert_eq!(early, p);
    assert_eq!(pending, history);
    assert!(p.attributes.get(ManCoverage) > before.get(ManCoverage));
    assert_eq!(p.attributes.get(Press), before.get(Press));
    let (mut late, mut closed) = checkpoint(&p, &history);
    assert_eq!(apply(&mut late, &mut closed, day), Err(WorkError::AlreadySettled));
    assert_eq!(late, p);
    apply(&mut p, &mut history, day.add(7)).unwrap();
    apply(&mut late, &mut closed, day.add(7)).unwrap();
    assert_eq!(p, late);
    assert_eq!(history, closed);
    assert_eq!(apply(&mut late, &mut closed, day), Err(WorkError::OutOfOrder));
    assert_eq!(p, late);
}

#[test]
fn one_scheduled_focus_per_position_including_reserves() {
    use Attr::*;
    let (year, frame, day) = college();
    let mut count = 0;
    for position in Position::ALL {
        let task = match position {
            Position::QB => QuickRelease,
            Position::RB => BallSecurity,
            Position::WR => RouteRunning,
            Position::TE => Catching,
            Position::OT => PassBlocking,
            Position::IOL => HandUse,
            Position::EDGE => FinesseRush,
            Position::DT => BlockShedding,
            Position::LB => Tackling,
            Position::CB => ManCoverage,
            Position::S => ZoneCoverage,
            Position::K => LongKickAccuracy,
            Position::P => PuntPlacement,
            Position::LS => LongSnapping,
        };
        let role = if position.is_specialist() {
            Role::Specialist
        } else if position == Position::CB {
            Role::Backup
        } else if position == Position::WR {
            Role::Young
        } else {
            Role::Starter
        };
        let mut p = prospect(position);
        let before = p.attributes;
        let tasks = [task];
        let week = schedule(&year, &frame, &mut p.train, day, role, (task, None), &tasks);
        FocusHistory::default().settle(&mut p.attributes, week).unwrap();
        for a in Attr::ALL {
            if a == task {
                assert!(p.attributes.get(a) > before.get(a), "{position:?} {a:?}");
            } else {
                assert_eq!(p.attributes.get(a), before.get(a), "{position:?} {a:?}");
            }
        }
        count += 1;
    }
    assert_eq!(count, 14);
}

#[test]
fn college_calendar_preserves_missed_time_through_a_fresh_training_year() {
    let (year, frame, _) = college();
    for (pos, role, skill) in [
        (Position::WR, Role::Starter, Attr::RouteRunning),
        (Position::P, Role::Specialist, Attr::PuntPlacement),
    ] {
        let mut p = prospect(pos);
        p.attributes.set(skill, 55.0);
        let mut ledger = FocusHistory::default();
        let mut day = frame.start.on_or_after(Weekday::Mon);
        let (mut weeks, mut paid, mut spent) = (0, 0, 0.0);
        let tasks = [skill];
        let mut last = None;
        while day < frame.end {
            let w = schedule(&year, &frame, &mut p.train, day, role, (skill, None), &tasks);
            let budget = focus_budget(w.covered_share, w.attended_fraction).unwrap();
            let start = p.attributes;
            ledger.settle(&mut p.attributes, w).unwrap();
            if budget > 0.0 {
                paid += 1;
                spent += budget;
            } else {
                assert_eq!(start, p.attributes);
            }
            weeks += 1;
            last = Some(w);
            day = day.add(7);
        }
        assert!(paid > 0 && paid < weeks);
        assert!(spent <= focus_budget(1.0, 1.0).unwrap());
        assert!((p.attributes.get(skill) - 55.0 - spent).abs() < 0.0002);
        // Model the training reset only. This is not a world year transition.
        let end = p.attributes;
        p.train = Train::default();
        assert_eq!(ledger.settle(&mut p.attributes, last.unwrap()), Err(WorkError::AlreadySettled));
        assert_eq!(p.attributes, end);
        println!("{pos:?} calendar_weeks={weeks} funded={paid} units={spent:.6} rating={:.6}",
                 p.attributes.get(skill));
    }
}
