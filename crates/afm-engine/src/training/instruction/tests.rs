//! Exercise the career settlement paths against real AFM college calendars.
//! All comparisons use generated prospects, never a user's save.

use super::*;
use crate::calendar::{Date, YearDates};
use crate::development::{SeasonContext, develop_season};
use crate::player::{ProspectOptions, generate_prospect};
use crate::tendencies::Style;
use crate::training::plan::neutral;
use crate::training::rules::{Block, Frame, Tier, weekly_base};
use crate::training::seat::{Plan, own_week};
use crate::training::week::{block_of_week, books, staff_week, work_out};
use crate::training::{close_year, cover, projected_overall, reps_land, settle};
use crate::{Level, PlayingTime, Position, Rng};

fn drill(pos: Position) -> Attr {
    use Attr::*;
    match pos {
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
    }
}

fn prospect(pos: Position, index: u32) -> Player {
    let id = (pos.index() as u32 + 1) * 10000 + index;
    let mut p = generate_prospect(
        &mut Rng::new(format!("open-player-{id}")),
        ProspectOptions { id: Some(id), position: Some(pos), age: Some(18), talent_z: Some(1.0) },
    );
    p.learning = Some(Default::default());
    let mut ctx = SeasonContext::new(Level::FBS, 10.0, PlayingTime::Starter);
    ctx.defer = true;
    develop_season(&mut p, &ctx, &mut Rng::new(format!("open-season-{id}")));
    assert!(p.train.pending());
    for a in [drill(pos), Attr::PlayRecognition] {
        p.attributes.set(a, 55.0);
        p.ceilings.set(a, 55.0);
    }
    p
}

struct Scheduled {
    day: Date,
    base: [f64; FAMILIES],
    intact: Instruction,
    hurt: Instruction,
    ratios: [[f64; FAMILIES]; 2],
    loads: [f64; 2],
    slot: Option<RecoverySlot>,
}

fn calendar(role: Role) -> Vec<Scheduled> {
    let year = YearDates::new(2026);
    let frame = Frame::college(&year, year.conference_championships, true);
    (0..16)
        .map(|k| {
            let day = Date::ymd(2026, 8, 24).add(7 * k);
            let games: Vec<_> = year.cfb_weeks.iter().copied().filter(|&g| g >= day && g < day.add(7)).collect();
            let tier = Tier::College;
            let block = block_of_week(&frame, day);
            let camp = block == Block::Camp;
            let (_, actual) = work_out(tier, &frame, day, &Style::default(), &games, false, "", false, 0);
            let reference = staff_week(tier, &frame, day, &games, false, "", false, &|slot| neutral(tier, slot));
            let out = own_week(&actual, &Plan::default(), true, false);
            let book = books(&frame, day, "", false);
            let instruction = |week| {
                let minutes = |film| super::super::seat::focus_minutes(week, &reference, week, role, camp, film, None);
                Instruction::from_week(week, &reference, role, camp, (minutes(false), minutes(true)))
            };
            let rates = |week| ratio(&week_work(week, role, camp, 1.0), &week_work(&reference, role, camp, 1.0));
            Scheduled {
                day,
                base: weekly_base(&frame, &frame.weeks(), block),
                intact: instruction(&actual),
                hurt: instruction(&out).restricted(true, false),
                ratios: [rates(&actual), rates(&out)],
                loads: [&actual, &out].map(|w| week_load(w, role, camp).0),
                slot: recovery_slot(&actual, &out, &reference, &book, role, camp),
            }
        })
        .collect()
}

fn step(p: &mut Player, s: &Scheduled, injury: Option<InjuryKind>, choice: u8) -> Receipt {
    let pair = (drill(p.position), Some(Attr::PlayRecognition));
    let out = injury.is_some();
    let makeup = injury.and_then(|k| s.slot.and_then(|v| v.plan(p, Some(k), choice, pair)));
    let rates = s.ratios[usize::from(out)];
    p.train.add_load(s.loads[usize::from(out)] + makeup.map_or(0.0, |m| m.load));
    let mut staged = p.train;
    let base = cover(&mut staged, &s.base);
    let shares = share(&base, &rates, 1.0);
    let lift = makeup.and_then(|m| m.additional(p, &base, &rates, 1.0));
    land_week(
        p,
        s.day.0,
        staged,
        &base,
        shares,
        None,
        s.day.0 as u64,
        pair,
        if out { s.hurt } else { s.intact },
        makeup,
        lift,
    )
    .unwrap()
    .0
}

/// Exercise the actual user and opponent Monday code with generated NFL
/// rosters. Only the two injury clocks and the first assignments are inputs.
/// This deliberately runs 12 weekly passes, not the intervening game days.
#[test]
fn open_development_nfl_mondays_two_absences_and_replay() {
    use crate::calendar::Weekday;
    use crate::craft::Point;
    use crate::training::week::monday;
    let mut w = crate::tests::legacy::seat("nfl");
    w.career.as_mut().unwrap().open_development = true;
    let team = w.training_team().unwrap();
    let ours = team
        .roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].player.position == Position::EDGE)
        .min_by_key(|&i| w.people[i].player.age)
        .unwrap();
    let other = w
        .people
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            !team.roster.contains(i)
                && p.player.position == Position::EDGE
                && p.pro.as_ref().is_some_and(|c| c.team.is_some())
        })
        .min_by_key(|(_, p)| p.player.age)
        .map(|(i, _)| i)
        .unwrap();
    let id = w.people[ours].player.id;
    let opponent = w.people[other].player.id;
    for person in w.people.iter_mut() {
        person.player.learning = Some(Default::default());
        crate::progression::end_project(&mut person.player);
    }
    for i in [ours, other] {
        let p = &mut w.people[i].player;
        let mut ctx = SeasonContext::new(Level::NFL, 10.0, PlayingTime::Starter);
        ctx.defer = true;
        develop_season(p, &ctx, &mut Rng::new(format!("open-nfl-{i}")));
        assert!(p.train.pending());
    }
    w.set_points(id, &[Point::Rating(Attr::FinesseRush), Point::Rating(Attr::PlayRecognition)]);
    w.training.set_plan(Plan { id, recovery: 2, ..Default::default() });
    let kickoff = Date::ymd(w.year, 9, 1).on_or_after(Weekday::Mon);
    let mut film = [0u32; 2];
    let mut lift = [0u32; 2];
    let mut field = [0u32; 2];
    let mut counted = 0;
    for week in 0..12 {
        let d = kickoff.add(week * 7);
        w.today = d;
        let spell = (week / 6) as usize;
        let phase = week % 6;
        let (kind, target) =
            if spell == 0 { (InjuryKind::Knee, Attr::Strength) } else { (InjuryKind::Shoulder, Attr::LowerBody) };
        for i in [ours, other] {
            let key = w.people[i].player.id;
            if phase == 0 {
                w.training.log_hurt(key, kind, 21, d);
            }
            w.people[i].pro.as_mut().unwrap().out_for((21 - 7 * phase).max(0) as u32);
        }
        monday(&mut w, d);
        let c = w.career.as_ref().unwrap();
        assert_eq!(c.last_instruction, Some(d));
        let receipt = c.open_sessions.iter().find(|r| r.id == id).unwrap().clone();
        assert_eq!(receipt.monday, d.0);
        assert!(given(&w.people[other].player, d.0));
        assert!(given(&w.people[ours].player, d.0));
        assert_eq!(receipt.assignments[0].0, Some(Attr::FinesseRush));
        assert_eq!(receipt.assignments[1].0, Some(Attr::PlayRecognition));
        assert!(receipt.assignments.iter().all(|x| x.1 <= 15));
        if phase < 3 {
            assert_eq!(receipt.assignments[0].1, 0);
            if receipt.replacements[0].1 > 0 {
                assert_eq!(receipt.replacements[0], (Some(Attr::PlayRecognition), 15));
                film[spell] += 15;
            }
            if receipt.replacements[1].1 > 0 {
                assert_eq!(receipt.replacements[1], (Some(target), 15));
                lift[spell] += 15;
            }
        } else {
            assert_eq!(receipt.replacements, [(None, 0); 2]);
            field[spell] += u32::from(receipt.assignments[0].1);
        }
        let snapshot = |world: &crate::world::World| {
            let states = [ours, other].map(|i| {
                let p = &world.people[i].player;
                (p.attributes, p.train, p.learning)
            });
            (states, world.career.as_ref().unwrap().open_sessions.clone(), world.training.log.len())
        };
        let paid = snapshot(&w);
        monday(&mut w, d);
        assert_eq!(snapshot(&w), paid);
        counted += 1;
        println!("NFL {week}, {receipt:?}");
    }
    println!(
        "NFL user {id}, CPU {opponent}, {counted} replays, extra film {film:?}, extra lifting {lift:?}, field after return {field:?}"
    );
    assert!(film.iter().all(|&n| n > 0));
    assert!(field.iter().all(|&n| n > 0));
}

#[test]
fn open_development_film_cannot_pay_for_a_physical_priority() {
    use crate::craft::Point;
    use Attr::{ArmStrength, KickPower, PlayRecognition, PuntPower};
    let weeks = calendar(Role::Starter);
    let s = weeks.iter().find(|s| s.intact.field == 1.0 && s.intact.film == 1.0 && s.hurt.film == 1.0).unwrap();
    let player = prospect(Position::EDGE, 52);
    let partial = Instruction { field: 0.4, film: 1.0, ..s.intact };
    for (lesson, field, film) in
        [(s.intact, 15, 15), (s.hurt, 0, 15), (partial, 6, 15), (s.intact.restricted(false, true), 0, 0)]
    {
        for protected in Attr::ALL.into_iter().filter(|&a| !teachable(a)) {
            let run = |first: Attr, second: Attr| {
                let mut p = player.clone();
                let plan = Focus::two(first, Some(second), lesson.field_minutes());
                let physical = physical_focus(Some(plan)).unwrap();
                assert_eq!(physical.attr, protected);
                assert_eq!(physical.minutes, f64::from(field));
                let points = [Point::Rating(first), Point::Rating(second)];
                let snaps = snap_focus(&points, lesson.field_minutes(), true).unwrap();
                assert_eq!((snaps.attr, snaps.minutes), (protected, physical.minutes));
                let standard = snap_focus(&points, 30.0, false).unwrap();
                assert_eq!((standard.attr, standard.minutes, standard.second), (first, 30.0, None));
                let receipt = apply(&mut p, s.day.0, &s.base, (first, Some(second)), lesson, None).unwrap();
                let minutes = |a| receipt.assignments.iter().find(|r| r.0 == Some(a)).unwrap().1;
                assert_eq!((minutes(protected), minutes(PlayRecognition)), (field, film));
                assert_eq!(p.attributes.get(protected), player.attributes.get(protected));
                assert_eq!(p.attributes.get(PlayRecognition) > 55.0, film > 0);
                (p.attributes, p.learning)
            };
            assert_eq!(run(protected, PlayRecognition), run(PlayRecognition, protected));
        }
    }
    // A power rating is a protected focus, never a missed football drill.
    let slot = weeks.iter().find_map(|s| s.slot).unwrap();
    for power in [ArmStrength, KickPower, PuntPower] {
        assert!(slot.plan(&player, Some(InjuryKind::Knee), 2, (power, Some(PlayRecognition))).is_none());
    }
}

#[test]
fn open_development_all_positions_two_points_and_year_close() {
    for pos in Position::ALL {
        let role = if pos.is_specialist() { Role::Specialist } else { Role::Backup };
        let weeks = calendar(role);
        let s = &weeks[2];
        let field = drill(pos);
        let mut low = prospect(pos, 1);
        let mut high = low.clone();
        high.ceilings.set(field, 85.0);
        assert_eq!(projected_overall(&low), projected_overall(&high));
        let log = step(&mut low, s, None, 0);
        step(&mut high, s, None, 0);
        assert_eq!(low.attributes, high.attributes);
        for a in [field, Attr::PlayRecognition] {
            assert!(low.attributes.get(a) > 55.0, "{pos:?} {a:?}: {log:?}");
        }
        let paid = (low.attributes, low.train, low.learning, low.ceilings);
        let result =
            land_week(&mut low, s.day.0, paid.1, &s.base, s.base, None, 9, (field, None), s.intact, None, None);
        assert_eq!(result, Err(WorkError::AlreadySettled));
        assert_eq!(paid, (low.attributes, low.train, low.learning, low.ceilings));
        let mut cpu = prospect(pos, 1);
        let b = cover(&mut cpu.train, &s.base);
        apply(&mut cpu, s.day.0, &b, (field, Some(Attr::PlayRecognition)), s.intact, None).unwrap();
        super::super::owe(&mut cpu.train, &s.base);
        settle(&mut cpu, None, 44);
        assert_eq!(cpu.attributes.get(field), low.attributes.get(field));
        reps_land(&mut low, 0.0, 0.5, None);
        close_year(&mut low, None);
        close_year(&mut low, None);
        assert_eq!(low.learning, paid.2);
        for a in Attr::ALL.into_iter().filter(|&a| teachable(a)) {
            assert_eq!(low.attributes.get(a), paid.0.get(a), "{pos:?} {a:?} duplicate");
        }
        println!(
            "POSITION,{pos:?},{role:?},{field:?},{:.7},{:.7}",
            low.attributes.get(field),
            low.attributes.get(Attr::PlayRecognition)
        );
    }
}

#[test]
fn open_development_results_remain_evidence_without_another_payment() {
    use crate::results::{Ledger, Man, Mode, Read, apply as apply_result};
    // FBS separation can have an inactive fit. Keep that evidence check,
    // and require a live correction on a calibrated NFL pass-rush read.
    for (pos, level, read) in
        [(Position::WR, Level::FBS, Read::Separation), (Position::EDGE, Level::NFL, Read::FinesseRush)]
    {
        let mut p = prospect(pos, 49);
        let mut legacy = p.clone();
        legacy.learning = None;
        let before = (p.attributes, p.ceilings);
        let mut ledger = Ledger::default();
        let mut previous = Ledger::default();
        for practice in [true, false] {
            let man = Man {
                reads: vec![(read, 36.0, 120.0)],
                snaps: if practice { 0 } else { 60 },
                practice,
                ..Default::default()
            };
            apply_result(&mut p, &mut ledger, &man, level, &Mode::default());
            apply_result(&mut legacy, &mut previous, &man, level, &Mode::default());
        }
        assert_eq!(ledger.games, 1);
        assert_eq!(ledger.reads.len(), 1);
        assert_eq!(ledger.reads[0].n, previous.reads[0].n);
        assert_eq!(ledger.reads[0].np, previous.reads[0].np);
        assert_eq!(ledger.reads[0].applied, 0.0);
        assert_eq!((p.attributes, p.ceilings), before);
        let delta = legacy.attributes.get(read.attr()) - before.0.get(read.attr());
        println!(
            "result {pos:?} {level:?} {read:?} practice {} total {} legacy {delta:.7} open 0",
            ledger.reads[0].np, ledger.reads[0].n
        );
        assert_eq!(ledger.reads[0].np, 36.0);
        assert_eq!(ledger.reads[0].n, 72.0);
        if pos == Position::EDGE {
            assert!(crate::results::fit(level, read, pos).on());
            assert!(delta > 0.0);
        }
    }
}

#[test]
fn open_development_recovers_earned_skills_after_rust() {
    use crate::training::prep::{READING, record, rust, technique, unrust};
    for pos in Position::ALL {
        let mut p = prospect(pos, 18);
        let attrs = READING.into_iter().chain(technique(pos)).filter(|&a| teachable(a));
        for a in attrs.clone() {
            p.attributes.set(a, 65.0);
            p.ceilings.set(a, 55.0);
        }
        let mut old = p.clone();
        old.learning = None;
        for player in [&mut p, &mut old] {
            record(player, 1, 0.5);
            record(player, 1, 0.5);
            assert!(player.attributes.get(Attr::PlayRecognition) < 65.0);
        }
        let mut changed_position = p.clone();
        unrust(&mut changed_position);
        record(&mut p, 5, 0.5);
        record(&mut old, 5, 0.5);
        assert!(old.attributes.get(Attr::PlayRecognition) < 65.0);
        for a in attrs {
            assert_eq!(p.attributes.get(a), 65.0, "{pos:?} {a:?}");
            assert_eq!(changed_position.attributes.get(a), 65.0);
            assert_eq!(p.ceilings.get(a), 55.0);
        }
        assert_eq!(rust(&p.train), (0.0, 0.0));
        p.attributes.set(Attr::PlayRecognition, 1.0);
        record(&mut p, 1, 0.5);
        record(&mut p, 1, 0.5);
        unrust(&mut p);
        assert_eq!(p.attributes.get(Attr::PlayRecognition), 1.0);
    }
}

#[test]
fn open_development_pro_absences_use_the_live_record_and_stop_at_clearance() {
    let mut store = crate::training::seat::SeatTraining::default();
    let mut p = prospect(Position::EDGE, 46);
    let id = p.id;
    let weeks = calendar(Role::Starter);
    let s = weeks.iter().find(|s| s.slot.is_some_and(|v| v.lift.is_some())).unwrap();
    let slot = s.slot.unwrap();
    let pair = (Attr::FinesseRush, Some(Attr::PlayRecognition));
    for (n, kind, expected) in [(0, InjuryKind::Knee, Attr::Strength), (1, InjuryKind::Shoulder, Attr::LowerBody)] {
        let d = s.day.add(28 * n);
        assert!(store.pro_restriction(id, d, 0, 0).is_none());
        assert_eq!(store.pro_restriction(id, d, 14, 2), Some((d.add(14), None)));
        store.log_hurt(id, kind, 14, d);
        let (back, site) = store.pro_restriction(id, d, 14, 2).unwrap();
        assert_eq!((back, site), (d.add(14), Some(kind)));
        assert_eq!(store.pro_restriction(id, d, 0, 2), Some((back, site)));
        assert!(slot.before_return(d, back));
        let m = slot.plan(&p, site, 2, pair).unwrap();
        assert_eq!(m.target.rating(), expected);
        let report = apply(&mut p, d.0, &s.base, pair, s.hurt, Some(m)).unwrap();
        assert_eq!(report.replacements, [(Some(Attr::PlayRecognition), 15), (Some(expected), 15)]);
        assert_eq!(store.pro_restriction(id, d, 2, 1).unwrap().0, d.add(2));
        assert!(store.pro_restriction(id, d.add(1), 0, 0).is_none());
        assert!(store.pro_restriction(id, back, 0, 0).is_none());
        let week = apply(&mut p, back.0, &s.base, pair, s.intact, None).unwrap();
        assert_eq!(week.replacements, [(None, 0); 2]);
        assert!(week.assignments[0].1 > 0);
    }
}

#[test]
fn open_development_retires_skill_projects_but_keeps_body_work() {
    use crate::progression as pg;
    assert!(pg::LIMITED.iter().copied().all(teachable));
    let mut p = prospect(Position::EDGE, 45);
    let mut legacy = p.clone();
    legacy.learning = None;
    assert!(pg::start_project(&mut legacy, Attr::FinesseRush, true));
    assert!(!pg::project_skills(&legacy).is_empty());
    assert!(pg::project_skills(&p).is_empty());
    for yours in [true, false] {
        assert!(!pg::start_project(&mut p, Attr::FinesseRush, yours));
        assert!(p.prog.project().is_none());
    }
    assert!(pg::best_bet(&p, 1.0, 14.0, &mut Rng::new(77u32)).is_none());
    assert!(pg::start_body(&mut p, pg::BodyKind::Strength, true));
    assert_eq!(p.prog.body_project(), Some(pg::BodyKind::Strength));
    legacy.learning = Some(Default::default());
    let before = legacy.attributes;
    pg::project_year(&mut legacy, 13.0, Level::FBS, false);
    assert_eq!(legacy.attributes, before);
    assert!(legacy.prog.project().is_none());
}

#[test]
fn open_development_restrictions_and_return() {
    let weeks = calendar(Role::Starter);
    let mut p = prospect(Position::EDGE, 44);
    let s = weeks.iter().find(|s| s.slot.is_some_and(|v| v.lift.is_some())).expect("a legal recovery day");
    let pair = (Attr::FinesseRush, Some(Attr::PlayRecognition));
    let plan = |kind, choice| s.slot.unwrap().plan(&p, kind, choice, pair);
    let slot = s.slot.unwrap();
    assert!(!slot.before_return(s.day, s.day.add(slot.day_offset)));
    assert!(slot.before_return(s.day, s.day.add(slot.day_offset + 1)));
    assert!(plan(None, 2).is_none());
    assert!(plan(Some(InjuryKind::Concussion), 2).is_none());
    assert!(plan(Some(InjuryKind::Knee), 0).is_none());
    assert_eq!(plan(Some(InjuryKind::Knee), 1).unwrap().lift, 0);
    assert_eq!(plan(Some(InjuryKind::Back), 2).unwrap().lift, 0);
    let knee = plan(Some(InjuryKind::Knee), 2).unwrap();
    assert_eq!((knee.target, knee.lift), (StrengthArea::Upper, 15));
    let arm = plan(Some(InjuryKind::Shoulder), 2).unwrap();
    assert_eq!(arm.target, StrengthArea::Lower);
    let old = p.attributes;
    let log = apply(&mut p, s.day.0, &s.base, pair, s.intact.restricted(false, true), None).unwrap();
    assert!(log.assignments.iter().all(|a| a.1 == 0));
    assert_eq!(p.attributes, old);
    let next = weeks.iter().find(|n| n.day > s.day && n.intact.field > 0.0).unwrap();
    step(&mut p, next, None, 2);
    assert!(p.attributes.get(pair.0) > old.get(pair.0));
}

/// Keep individual denominators, adverse outcomes and exact precision. Each
/// comparison changes only the injury plan on a copy of the same prospect.
#[test]
fn open_development_repeated_spells_by_position() {
    let patterns = [
        ("short", 0b11_u16),
        ("eight", 0xff),
        ("long", 0xfff),
        ("two_spells", 0b111100001111),
        ("four_spells", 0b11001100110011),
        ("alternate", 0x5555),
    ];
    let roles = Role::ALL.map(calendar);
    let mut total = 0;
    for pos in Position::ALL {
        let n = if pos == Position::EDGE { 512 } else { 64 };
        let pool: Vec<_> = (0..n).map(|id| prospect(pos, id)).collect();
        for (injury, target) in [(InjuryKind::Knee, Attr::Strength), (InjuryKind::Shoulder, Attr::LowerBody)] {
            for (pattern, mask) in patterns {
                let mut outcomes = [0; 3];
                let (mut films, mut lifts, mut recognition, mut strength) = (0, 0, 0.0, 0.0);
                for (i, player) in pool.iter().enumerate() {
                    let role = if pos.is_specialist() { Role::Specialist } else { Role::ALL[i % 3] };
                    let (mut plain, mut revised) = (player.clone(), player.clone());
                    let mut did_film = false;
                    let mut did_lift = false;
                    for (k, week) in roles[role as usize].iter().enumerate() {
                        let hurt = (mask & (1 << k) != 0).then_some(injury);
                        let field = drill(pos);
                        let before = revised.attributes.get(field);
                        step(&mut plain, week, hurt, 0);
                        let receipt = step(&mut revised, week, hurt, 2);
                        if hurt.is_some() {
                            assert_eq!(before, revised.attributes.get(field));
                        } else {
                            assert_eq!(receipt.replacements, [(None, 0); 2]);
                        }
                        did_film |= receipt.replacements[0].1 > 0;
                        if receipt.replacements[1].1 > 0 {
                            assert_eq!(receipt.replacements[1], (Some(target), 15));
                            did_lift = true;
                        }
                    }
                    films += usize::from(did_film);
                    lifts += usize::from(did_lift);
                    let diff = |a| revised.attributes.get(a) - plain.attributes.get(a);
                    for a in Attr::ALL {
                        if a != target && a != Attr::PlayRecognition {
                            assert_eq!(diff(a), 0.0, "{pos:?} {pattern} {injury:?} leaked to {a:?}");
                        }
                    }
                    assert_eq!(diff(Attr::PlayRecognition) > 0.0, did_film);
                    if !did_lift {
                        assert_eq!(diff(target), 0.0);
                    }
                    outcomes[if diff(target) > 0.0 {
                        0
                    } else if diff(target) == 0.0 {
                        1
                    } else {
                        2
                    }] += 1;
                    recognition += diff(Attr::PlayRecognition);
                    strength += diff(target);
                    total += 1;
                }
                println!(
                    "SPELL,{pos:?},{injury:?},{pattern},{n},{films},{lifts},{:.8},{:.8},{},{},{}",
                    recognition / f64::from(n),
                    strength / f64::from(n),
                    outcomes[0],
                    outcomes[1],
                    outcomes[2]
                );
                assert!(films > 0, "{pos:?} {pattern}: no replacement in the entire group");
                if pos == Position::EDGE && pattern == "eight" && injury == InjuryKind::Knee {
                    assert!(lifts > 0 && strength > 0.0);
                }
            }
        }
    }
    assert_eq!(total, (512 + 13 * 64) * 2 * patterns.len());
    println!("COMPARE,{total}");
}
