//! Exercise the career settlement paths against real AFM college calendars.
//! All comparisons use generated prospects, never a user's save.

use super::*;
use crate::{Level, PlayingTime, Position, Rng};
use crate::calendar::{Date, YearDates};
use crate::development::{SeasonContext, develop_season};
use crate::player::{ProspectOptions, generate_prospect};
use crate::tendencies::Style;
use crate::training::{close_year, cover, projected_overall, reps_land, settle};
use crate::training::plan::neutral;
use crate::training::rules::{Block, Frame, Tier, weekly_base};
use crate::training::seat::{Plan, own_week};
use crate::training::week::{block_of_week, books, staff_week, work_out};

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
    let mut p = generate_prospect(&mut Rng::new(format!("open-player-{id}")), ProspectOptions {
        id: Some(id), position: Some(pos), age: Some(18), talent_z: Some(1.0),
    });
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
    (0..16).map(|k| {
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
            day, base: weekly_base(&frame, &frame.weeks(), block),
            intact: instruction(&actual), hurt: instruction(&out).restricted(true, false),
            ratios: [rates(&actual), rates(&out)],
            loads: [&actual, &out].map(|w| week_load(w, role, camp).0),
            slot: recovery_slot(&actual, &out, &reference, &book, role, camp),
        }
    }).collect()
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
    land_week(p, s.day.0, staged, &base, shares, None, s.day.0 as u64, pair,
              if out { s.hurt } else { s.intact }, makeup, lift).unwrap().0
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
        let result = land_week(&mut low, s.day.0, paid.1, &s.base, s.base, None, 9,
                               (field, None), s.intact, None, None);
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
        println!("POSITION,{pos:?},{role:?},{field:?},{:.7},{:.7}", low.attributes.get(field),
                 low.attributes.get(Attr::PlayRecognition));
    }
}

#[test]
fn open_development_results_remain_evidence_without_another_payment() {
    use crate::results::{Ledger, Man, Mode, Read, apply as apply_result};
    let mut p = prospect(Position::WR, 49);
    let mut legacy = p.clone();
    legacy.learning = None;
    let before = (p.attributes, p.ceilings);
    let mut ledger = Ledger::default();
    let mut previous = Ledger::default();
    for practice in [true, false] {
        let man = Man {
            reads: vec![(Read::Separation, 36.0, 120.0)],
            snaps: if practice { 0 } else { 60 },
            practice,
            ..Default::default()
        };
        apply_result(&mut p, &mut ledger, &man, Level::FBS, &Mode::default());
        apply_result(&mut legacy, &mut previous, &man, Level::FBS, &Mode::default());
    }
    assert_eq!(ledger.games, 1);
    assert_eq!(ledger.reads.len(), 1);
    assert_eq!(ledger.reads[0].n, previous.reads[0].n);
    assert_eq!(ledger.reads[0].np, previous.reads[0].np);
    assert_eq!(ledger.reads[0].applied, 0.0);
    assert_eq!((p.attributes, p.ceilings), before);
    assert_ne!(legacy.attributes.get(Attr::RouteRunning), before.0.get(Attr::RouteRunning));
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
                    if !did_lift { assert_eq!(diff(target), 0.0); }
                    outcomes[if diff(target) > 0.0 { 0 } else if diff(target) == 0.0 { 1 } else { 2 }] += 1;
                    recognition += diff(Attr::PlayRecognition);
                    strength += diff(target);
                    total += 1;
                }
                println!("SPELL,{pos:?},{injury:?},{pattern},{n},{films},{lifts},{:.8},{:.8},{},{},{}",
                         recognition / f64::from(n), strength / f64::from(n), outcomes[0], outcomes[1], outcomes[2]);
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
