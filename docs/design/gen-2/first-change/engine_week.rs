//! Integration fixture for an isolated AFM checkout. Copy this file to
//! crates/afm-engine/tests/gen2_focus_week.rs. See build-day.md.

use afm_engine::attributes;
use afm_engine::calendar::{Date, Weekday, YearDates};
use afm_engine::development::{Focus, USUAL_FOCUS_MINUTES};
use afm_engine::player::{ProspectOptions, generate_prospect};
use afm_engine::tendencies::Style;
use afm_engine::training::plan::neutral;
use afm_engine::training::rules::{Block, Frame, Tier, weekly_base};
use afm_engine::training::seat::{Plan, focus_minutes, own_week, pulled_week, staff_works};
use afm_engine::training::week::{block_of_week, staff_week, work_out};
use afm_engine::training::work::Role;
use afm_engine::training::{Family, Train, cover, family_of};
use afm_engine::{Attr, Player, Position, Rng};

#[path = "../../../docs/design/gen-2/first-change/open_learning.rs"]
mod open_learning;
use open_learning::{FocusHistory, FocusPoint, FocusWeek, WorkError, focus_budget};

fn prospect(position: Position) -> Player {
    generate_prospect(&mut Rng::new("open-week"), ProspectOptions {
        id: Some(1 + position.index() as u32),
        position: Some(position),
        age: Some(18),
        talent_z: Some(1.0),
    })
}

#[derive(Clone, Copy, Debug)]
enum Attendance {
    Full,
    Injury,
    Grades,
    Rest(u8),
    Absent,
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
    attended_week(year, frame, train, day, role, plan, verified, Attendance::Full)
}

#[allow(clippy::too_many_arguments)]
fn attended_week<'a>(
    year: &YearDates,
    frame: &Frame,
    train: &mut Train,
    day: Date,
    role: Role,
    plan: (Attr, Option<Attr>),
    verified: &'a [Attr],
    attendance: Attendance,
) -> FocusWeek<'a> {
    let games: Vec<_> = year.cfb_weeks.iter().copied()
        .filter(|&g| g >= day && g < day.add(7)).collect();
    let tier = Tier::College;
    let block = block_of_week(frame, day);
    let (team, actual) = work_out(tier, frame, day, &Style::default(), &games, false, "", false, 0);
    let normal = staff_week(tier, frame, day, &games, false, "", false, &|slot| neutral(tier, slot));
    let mut individual = Plan::default();
    if let Attendance::Rest(days) = attendance {
        individual.rest = days;
    }
    let attended = match attendance {
        Attendance::Grades => pulled_week(&actual, &individual),
        _ => own_week(&actual, &individual, matches!(attendance, Attendance::Injury), false),
    };
    // Price staff instruction only. Use the actual restricted schedule in
    // both slots so the base never includes a removed drill or extra work.
    let point = |skill| {
        let film = family_of(skill) == Family::Mental;
        let eligible = !team.own && !matches!(attendance, Attendance::Absent)
            && !(matches!(attendance, Attendance::Grades) && !film)
            && staff_works(&normal, film);
        let minutes = if eligible {
            focus_minutes(&attended, &normal, &attended, role, block == Block::Camp, film, None)
        } else {
            0.0
        };
        FocusPoint { skill, attended_fraction: (minutes / USUAL_FOCUS_MINUTES).min(1.0) }
    };
    let focus = Focus::two(plan.0, plan.1, USUAL_FOCUS_MINUTES);
    let base = weekly_base(frame, &frame.weeks(), block);
    let covered = cover(train, &base);
    let source = if role == Role::Specialist { Family::Kicking } else { Family::Technique };
    FocusWeek {
        monday: day.0,
        covered_share: covered[source as usize],
        first: point(focus.attr),
        second: focus.second.map(point),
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
    let missed = attended_week(&year, &frame, &mut Train::default(), day, Role::Starter,
        (RouteRunning, Some(Release)), &[RouteRunning, Release], Attendance::Absent);
    FocusHistory::default().settle(&mut absent, missed).unwrap();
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
             day.parts(), week.covered_share, week.first.attended_fraction, single.get(RouteRunning),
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
        println!("POSITION {position:?} {role:?} {task:?} {:.8} -> {:.8} 67 others unchanged",
                 before.get(task), p.attributes.get(task));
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
            let budget = focus_budget(w.covered_share, w.first.attended_fraction).unwrap();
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

#[test]
fn film_and_field_priority_order_does_not_change_a_corners_week() {
    use Attr::{ManCoverage, PlayRecognition};
    let (year, frame, day) = college();
    let mut cb = prospect(Position::CB);
    cb.attributes.set(ManCoverage, 55.0);
    cb.attributes.set(PlayRecognition, 55.0);
    let run = |first, second, attendance, verified: &[Attr]| {
        let mut p = cb.clone();
        let week = attended_week(&year, &frame, &mut p.train, day, Role::Backup,
                                 (first, Some(second)), verified, attendance);
        FocusHistory::default().settle(&mut p.attributes, week).unwrap();
        p
    };
    let both = &[ManCoverage, PlayRecognition];
    let full = run(ManCoverage, PlayRecognition, Attendance::Full, both);
    let film = full.attributes.get(PlayRecognition);
    assert!(film > 55.0);
    assert_eq!(full.attributes.get(ManCoverage), film);
    for status in [Attendance::Full, Attendance::Injury, Attendance::Grades,
                   Attendance::Rest(2), Attendance::Absent] {
        // Even a stale field tag cannot bypass a week off the field.
        let p = run(ManCoverage, PlayRecognition, status, both);
        assert_eq!(p, run(PlayRecognition, ManCoverage, status, both));
        let coverage = p.attributes.get(ManCoverage);
        let read = p.attributes.get(PlayRecognition);
        println!("CB {status:?} field={coverage:.6} film={read:.6}");
        match status {
            Attendance::Full => assert_eq!(p, full),
            Attendance::Injury | Attendance::Grades => {
                assert_eq!(coverage, 55.0);
                assert_eq!(read, film);
            }
            Attendance::Rest(_) => {
                assert!(coverage > 55.0 && coverage < film);
                assert_eq!(read, film);
            }
            Attendance::Absent => assert_eq!(p.attributes, cb.attributes),
        }
        let no_film = run(ManCoverage, PlayRecognition, status, &[ManCoverage]);
        assert_eq!(no_film.attributes.get(PlayRecognition), 55.0);
        assert_eq!(no_film.attributes.get(ManCoverage), coverage);
    }
}

/// A location can rule out work. It cannot grant clearance on its own.
fn injured_area(kind: afm_engine::game::sim::InjuryKind) -> Option<open_learning::StrengthArea> {
    use afm_engine::game::sim::InjuryKind::*;
    use open_learning::StrengthArea::*;
    match kind {
        AnkleSprain | HighAnkleSprain | Hamstring | Knee | Acl | Foot | Groin |
        Calf | Hip | Quad | Achilles => Some(Lower),
        Shoulder | Hand => Some(Upper),
        Bruise | Concussion | Ribs | Fracture | Back | Neck => None,
    }
}

#[test]
fn an_injured_edge_can_trade_lost_rush_work_for_film_and_upper_body() {
    check_edge_plan(afm_engine::game::sim::InjuryKind::Knee, open_learning::StrengthArea::Upper, None);
}

#[test]
fn an_edge_with_a_shoulder_restriction_can_target_legs_if_cleared() {
    check_edge_plan(afm_engine::game::sim::InjuryKind::Shoulder, open_learning::StrengthArea::Lower, None);
}

/// Keep variation across people separate from repeated draws for one player.
/// No exclusions or rerolls. Use the same players for the two restrictions.
#[test]
fn paired_plans_for_64_generated_edges() {
    use afm_engine::game::sim::InjuryKind::{Knee, Shoulder};
    use open_learning::StrengthArea::{Lower, Upper};
    for (injury, area) in [(Knee, Upper), (Shoulder, Lower)] {
        let mut outcomes = [0; 3];
        let mut total = 0.0;
        for id in 1000..1064 {
            let difference = check_edge_plan(injury, area, Some(id));
            assert!(difference.is_finite());
            outcomes[if difference > 0.0 { 0 } else if difference == 0.0 { 1 } else { 2 }] += 1;
            total += difference;
        }
        println!("64 EDGE {injury:?} higher={} same={} lower={} mean extra={:.8}",
                 outcomes[0], outcomes[1], outcomes[2], total / 64.0);
    }
}

fn check_edge_plan(
    injury: afm_engine::game::sim::InjuryKind,
    area: open_learning::StrengthArea,
    sample: Option<u32>,
) -> f64 {
    use afm_engine::development::{SeasonContext, develop_season};
    use afm_engine::game::sim::InjuryKind;
    use afm_engine::training::plan::{Contact, Gear, Kind, Period, Week};
    use afm_engine::training::rules::check_week;
    use afm_engine::training::week::books;
    use afm_engine::training::work::{absorb_factor, ratio, share, week_load, week_work};
    use afm_engine::training::{FAMILIES, land_after};
    use afm_engine::{Level, PlayingTime};
    use open_learning::{FOCUS_MINUTES, InjuryWindow, Reassignment, StrengthArea};
    use Attr::{FinesseRush, PlayRecognition};
    let target = area.rating();

    assert_eq!(FOCUS_MINUTES, USUAL_FOCUS_MINUTES);
    assert_eq!(injured_area(InjuryKind::Shoulder), Some(StrengthArea::Upper));
    assert_eq!(injured_area(InjuryKind::Fracture), None);
    let (year, frame, day) = college();
    let games: Vec<_> = year.cfb_weeks.iter().copied()
        .filter(|&g| g >= day && g < day.add(7)).collect();
    let tier = Tier::College;
    let role = Role::Starter;
    let (_, actual) = work_out(tier, &frame, day, &Style::default(), &games, false, "", false, 0);
    let normal = staff_week(tier, &frame, day, &games, false, "", false, &|slot| neutral(tier, slot));
    let restricted = own_week(&actual, &Plan::default(), true, false);
    let rules = books(&frame, day, "", false);
    let plan = Reassignment {
        missed_field_skill: FinesseRush,
        film_skill: PlayRecognition,
        film_minutes: 5,
        lift_area: area,
        lift_minutes: 10,
    };

    // Preserve every recovery period. Fit both replacements into one day
    // with actual lost field time, without violating the week's rules.
    let edited = (0..7).find_map(|i| {
        let d = &restricted.days[i];
        if d.game || d.rest() || !rules[i].coaches || actual.days[i].field() < 15
            || d.minutes() + 15 > actual.days[i].minutes()
        {
            return None;
        }
        let mut candidate = restricted.clone();
        let periods = &mut candidate.days[i].periods;
        periods.push(Period::new(Kind::Film, plan.film_minutes, Gear::None, Contact::Air));
        periods.push(Period::new(Kind::WeightRoom, plan.lift_minutes, Gear::None, Contact::Air));
        check_week(&rules, &candidate).is_empty().then_some(candidate)
    }).expect("room for both replacements after recovery");
    let recovery = |w: &Week| w.days.iter().flat_map(|d| &d.periods)
        .filter(|p| p.kind == Kind::Recovery).map(|p| u32::from(p.min)).sum::<u32>();
    assert!(recovery(&restricted) > 0);
    assert_eq!(recovery(&edited), recovery(&restricted));
    assert!(week_load(&edited, role, false).0 > week_load(&restricted, role, false).0);

    let mut p = match sample {
        Some(id) => generate_prospect(&mut Rng::new(format!("edge-paired-{id}")), ProspectOptions {
            id: Some(id), position: Some(Position::EDGE), age: Some(18), talent_z: None,
        }),
        None => prospect(Position::EDGE),
    };
    let mut ctx = SeasonContext::new(Level::FBS, 10.0, PlayingTime::Starter);
    ctx.defer = true;
    let seed = sample.map_or_else(|| "edge-open".to_string(), |id| format!("edge-year-{id}"));
    develop_season(&mut p, &ctx, &mut Rng::new(seed));
    assert!(p.train.pending());
    if sample.is_none() {
        p.attributes.set(PlayRecognition, 55.0);
    }
    let mut staged = p.train;
    let tasks = [PlayRecognition, target];
    let focus = attended_week(&year, &frame, &mut staged, day, role,
        (FinesseRush, Some(PlayRecognition)), &tasks, Attendance::Injury);
    assert_eq!(focus.first.attended_fraction, 0.0);
    assert_eq!(focus.second.unwrap().attended_fraction, 1.0);
    // Explicit synthetic staff limits and permission for this player.
    let window = InjuryWindow {
        injured: injured_area(injury),
        available: 15,
        film_capacity: 5,
        lift_capacity: 10,
    };

    // Use AFM's absorbed work and existing physical pricing. Project the
    // ordinary and amended schedules separately with identical random keys.
    // Copy back only the selected rating. Family-wide boosts would also
    // affect balance and other training that was never performed.
    let base = weekly_base(&frame, &frame.weeks(), block_of_week(&frame, day));
    let work = |w: &Week| week_work(w, role, false, absorb_factor(&p));
    let strength_share = |w: &Week| {
        share(&base, &ratio(&work(w), &work(&normal)), 1.0)[Family::Strength as usize]
    };
    let ordinary_share = strength_share(&restricted);
    let edited_share = strength_share(&edited);
    assert!(edited_share > ordinary_share);
    let physical = |amount: f64, key: u64| {
        let mut trial = p.clone();
        let mut shares = [0.0; FAMILIES];
        // LowerBody falls through to Technique in this AFM version. Send
        // the weight-room share to the lookup slot for this projection
        // only, then discard every other change to the scratch player.
        shares[family_of(target) as usize] = amount;
        land_after(&mut trial, &shares, &[0.0; FAMILIES], None, key);
        trial.attributes.get(target)
    };
    let mut delta = 0.0;
    let mut positive = 0;
    let ordinary = FocusHistory::default().preview(&p.attributes, focus).unwrap();
    let mut edited_film = 0.0;
    let (label, draws) = if sample.is_some() { ("cohort", 1) } else { ("reference", 128) };
    for key in 0..draws {
        let mut next = p.attributes;
        let mut history = FocusHistory::default();
        history.settle_reassigned(&mut next, focus, window, plan, |selected, mins| {
            assert_eq!((selected, mins), (area, 10));
            Ok(physical(edited_share, key))
        }).unwrap();
        // Compare both end-of-week values, including the same ordinary
        // physical settlement. A positive difference need not be a gain
        // relative to the start of the week.
        let control_strength = physical(ordinary_share, key);
        let difference = next.get(target) - control_strength;
        delta += difference;
        positive += usize::from(difference > 0.0);
        edited_film = next.get(PlayRecognition);
        assert!(edited_film > ordinary.get(PlayRecognition));
        let changed = Attr::ALL.into_iter()
            .filter(|&a| a != target && a != PlayRecognition)
            .filter(|&a| next.get(a) != p.attributes.get(a) || ordinary.get(a) != p.attributes.get(a))
            .count();
        assert_eq!(changed, 0, "unexpected spillover for player {} key {key}", p.id);
        println!("PAIR,{label},{injury:?},{},{key},{target:?},{:.9},{:.9},{edited_film:.9},{:.9},{control_strength:.9},{:.9},{changed}",
                 p.id, p.attributes.get(PlayRecognition), ordinary.get(PlayRecognition),
                 p.attributes.get(target), next.get(target));
    }
    if sample.is_none() {
        println!("EDGE {injury:?} {target:?} ordinary film={:.6} edited={edited_film:.6} strength share={ordinary_share:.8} -> {edited_share:.8} mean extra={:.8} positive={positive}/128 recovery={}",
                 ordinary.get(PlayRecognition), delta / 128.0, recovery(&edited));
        assert!(delta > 0.0);
    }
    delta / draws as f64
}
