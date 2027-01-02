//! Exercise the career settlement paths against real AFM college calendars.
//! All comparisons use generated prospects, never a user's save.

use super::*;
use crate::calendar::{Date, YearDates};
use crate::development::{SeasonContext, develop_season};
use crate::open_learning::lived;
use crate::player::{ProspectOptions, generate_prospect};
use crate::tendencies::Style;
use crate::training::plan::neutral;
use crate::training::rules::{Block, Frame, Tier, weekly_base};
use crate::training::seat::{Place, Plan, own_week};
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
    // FBS's typical coaches (`open_learning::teaching`).
    let mut ctx = SeasonContext::new(Level::FBS, 15.0, PlayingTime::Starter);
    ctx.defer = true;
    develop_season(&mut p, &ctx, &mut Rng::new(format!("open-season-{id}")));
    assert!(p.train.pending());
    // A slump's points come back on Mondays too, over what fades.
    p.slump = None;
    for a in [drill(pos), Attr::PlayRecognition] {
        p.attributes.set(a, 55.0);
        p.ceilings.set(a, 55.0);
    }
    p
}

/// What another skill may move by when a lift or a film session changes what
/// it stands on (`carry`): next to nothing, and nothing at all if it stands
/// on nothing.
fn follows(pos: Position, a: Attr) -> f64 {
    if crate::carry::parts(pos, a).is_empty() { 0.0 } else { 0.05 }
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
                let minutes =
                    |place| super::super::seat::focus_minutes(week, &reference, week, role, camp, place, None);
                Instruction::from_week(week, &reference, role, camp, (minutes(Place::Field), minutes(Place::Film)))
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

/// A week worked as planned by a man with typical hours of his own.
fn days(base: [f64; FAMILIES]) -> Days {
    Days { passed: base, worked: base, own: 1.0, around: Default::default(), across: 1.0 }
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
    let lift: Vec<_> = makeup.and_then(|m| m.additional(p, &base, &rates, 1.0)).into_iter().collect();
    let worked = if out { classroom(&base, &rates, 1.0) } else { shares };
    land_week(
        p,
        s.day.0,
        staged,
        &Days { worked, ..days(base) },
        shares,
        None,
        s.day.0 as u64,
        pair,
        if out { s.hurt } else { s.intact },
        makeup,
        &lift,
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

/// A college receiver on your roster with a typical man's makeup, his skill
/// at `rating`, on the first day of a football year. The room is his own: a
/// man rated 45 behind a full one works fewer hours (`hours::Cause::Buried`).
fn receiver(rating: f64) -> (crate::world::World, usize) {
    use crate::player::Trait;
    use crate::world::Stage;
    let mut w = crate::tests::legacy::seat("college");
    let career = w.career.as_mut().unwrap();
    career.open_development = true;
    // He works as hard as the usual man of his level.
    career.usual_drive = Some([0.0; 5]);
    let school = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(18);
    let i = (0..w.people.len())
        .find(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool && p.player.age == 18 && p.player.position == Position::WR
        })
        .unwrap();
    w.today = w.dates.start;
    let year = w.year;
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(school);
    q.class_of = year;
    q.last_role = Some(PlayingTime::Rotation);
    q.mood = 0.0;
    let p = &mut q.player;
    p.personality.work_ethic = 10.0;
    p.personality.coachability = 10.0;
    p.personality.traits.set(Trait::Professionalism, 10.0);
    p.learning = Some(Default::default());
    // The typical college staff teaches at 14 (`open_learning::teaching`).
    let mut ctx = SeasonContext::new(Level::FBS, 14.0, PlayingTime::Rotation);
    ctx.defer = true;
    develop_season(p, &ctx, &mut Rng::new("four-years"));
    p.attributes.set(Attr::RouteRunning, rating);
    let people = &w.people;
    let roster = &mut w.programs[school].roster;
    roster.retain(|&k| people[k].player.position != Position::WR);
    roster.push(i);
    (w, i)
}

/// Cain's answers of 2026-12-24 on the real college calendar: one focus
/// takes a skill from 45 to about 70 in four years, two at once take each to
/// about 62, and everyday work alone still teaches him something. That holds
/// with a drill that pays less every week (D05), for a man who brings what the
/// skill takes. A usual freshman's focus runs ahead of his body and his head
/// and ends at about 64 (`carry`).
#[test]
fn open_development_four_college_years_of_focus() {
    // A skill learns by what it stands on (`carry`). College receivers who do
    // run routes at 70 have this body and head; the usual freshman doesn't.
    let man = |[turns, burst, balance, head]: [f64; 4]| {
        let (mut w, i) = receiver(45.0);
        let r = &mut w.people[i].player.attributes;
        r.set(Attr::Agility, turns);
        r.set(Attr::Acceleration, burst);
        r.set(Attr::Balance, balance);
        r.set(Attr::FootballIq, head);
        (w, i)
    };
    let grown = |(w, i): &(_, usize), minutes| {
        crate::training::seat::instruction_projection(w, *i, Attr::RouteRunning, minutes, 4)
    };
    let (mut built, usual) = (man([72.0, 77.0, 69.0, 61.0]), man([63.5, 73.5, 59.5, 42.0]));
    let (one, two, plain) = (grown(&built, 30.0), grown(&built, 15.0), grown(&usual, 30.0));
    println!("one focus {one:.1?}, two at once {two:.1?}, a usual body {plain:.1?}");
    assert_eq!((one.len(), two.len()), (4, 4));
    let ends = |years: &[(f64, f64)]| *years.last().unwrap();
    assert!((68.5..73.0).contains(&ends(&one).1));
    assert!((60.5..67.0).contains(&ends(&two).1));
    assert!((49.0..57.0).contains(&ends(&plain).0));
    assert!((61.0..67.0).contains(&ends(&plain).1));
    // Each year stands above the last, with the focus and without it.
    assert!(one.windows(2).all(|y| y[1].1 > y[0].1 && y[1].0 > y[0].0));
    // More of his own hours carry both further.
    built.0.people[built.1].player.personality.work_ethic = 15.0;
    let more = grown(&built, 30.0);
    assert!(ends(&more).1 > ends(&one).1 + 2.0 && ends(&more).0 > ends(&one).0);
}

/// A program whose last season's academic penalty (`world::apr`, Level Two)
/// takes this year's spring practice away teaches him less this year, and his
/// forecast says so. The year after it is a whole one again.
#[test]
fn open_development_forecast_reads_a_practice_penalty() {
    let (mut w, i) = receiver(45.0);
    let years = |w: &_| crate::training::seat::instruction_projection(w, i, Attr::RouteRunning, 30.0, 2);
    let free = years(&w);
    let (school, season) = (w.people[i].college.unwrap(), w.dates.season);
    w.programs[school].era.apr = vec![crate::world::apr::Ruling { season: season - 1, level: 2, ban: false, cut: 0 }];
    let under = years(&w);
    println!("two years without a penalty {free:.2?}, without the first spring {under:.2?}");
    // The first year's end and what the second adds, without the focus, then with it.
    let read = |y: &[(f64, f64)]| [(y[0].0, y[1].0 - y[0].0), (y[0].1, y[1].1 - y[0].1)];
    for ((free, next), (under, after)) in read(&free).into_iter().zip(read(&under)) {
        assert!(under < free - 0.05);
        assert!(after > next - 0.05);
    }
}

/// Cain, 2026-12-24, topic 1: everyday work teaches at today's average pace.
/// So a small college gives its usual man, with its usual coaches, about the
/// share of an FBS man's year that it gives in a standard career. There the
/// same boy gets this share of it and the men who really go there a little
/// less, since their ceilings are lower. Here nobody has one, so the level's
/// pace stands for both.
#[test]
fn open_development_small_college_keeps_its_share_of_a_year() {
    let share = |open: bool| {
        let gain = |level: Level| -> f64 {
            let skills = |p: &Player| -> f64 {
                Attr::ALL
                    .into_iter()
                    .filter(|&a| drilled(a) && crate::positions::weight(p.position, a) > 0.0)
                    .map(|a| p.attributes.get(a))
                    .sum()
            };
            (0..220)
                .map(|id| {
                    let position = Some(Position::ALL[id as usize % 11]);
                    let who = ProspectOptions { id: Some(id), position, age: Some(18), ..Default::default() };
                    let mut p = generate_prospect(&mut Rng::new(format!("share-{id}")), who);
                    if open {
                        p.learning = Some(Default::default());
                        // The hours of the usual man there.
                        let his = hours::natural(&p.personality, hours::tier_of(level));
                        let short = (f64::from(hours::GROWN[level as usize]) - his) / 2.0;
                        p.personality.work_ethic += short * 3.5 / 0.3;
                    }
                    let before = skills(&p);
                    for year in 0..3 {
                        // Each level's typical coaches (`open_learning::teaching`).
                        let coaching = if level == Level::FBS { 15.0 } else { 12.8 };
                        let ctx = SeasonContext::new(level, coaching, PlayingTime::Rotation);
                        develop_season(&mut p, &ctx, &mut Rng::new(format!("share-{id}-{year}")));
                    }
                    skills(&p) - before
                })
                .sum()
        };
        gain(Level::SmallCollege) / gain(Level::FBS)
    };
    let (standard, here) = (share(false), share(true));
    println!("a small college's share of an FBS year: {standard:.2} in a standard career, {here:.2} in an open one");
    assert!((-0.15..0.05).contains(&(here - standard)), "{standard:.2} in a standard career, {here:.2} in an open one");
}

/// A man on a mission or in the service learns nothing, and what he learned
/// fades on the same calendar; a hurt man keeps the meetings.
#[test]
fn open_development_away_and_hurt_men_fade() {
    let year = |worked: fn(&[f64; FAMILIES]) -> [f64; FAMILIES]| {
        let mut p = prospect(Position::WR, 7);
        p.attributes.set(Attr::RouteRunning, 55.0);
        p.attributes.set(Attr::FootballIq, 55.0);
        for s in calendar(Role::Starter) {
            let mut train = p.train;
            let base = cover(&mut train, &s.base);
            let days = Days { worked: worked(&base), ..days(base) };
            // Nobody holds an individual period for him.
            let none = Instruction::default();
            apply(&mut p, s.day.0, &days, (Attr::RouteRunning, None), none, None).unwrap();
            p.train = train;
        }
        [Attr::RouteRunning, Attr::FootballIq].map(|a| p.attributes.get(a) - 55.0)
    };
    let away = year(|_| [0.0; FAMILIES]);
    let hurt = year(|b| classroom(b, &[1.0; FAMILIES], 1.0));
    let well = year(|b| *b);
    println!("sixteen weeks: away {away:.2?}, hurt {hurt:.2?}, well {well:.2?}");
    assert!(away.iter().all(|&x| x < 0.0));
    assert_eq!(away[0], hurt[0]);
    assert!(hurt[1] > away[1] && hurt[1] >= 0.0);
    assert!(well[0] > 0.0 && well[1] >= hurt[1]);
}

#[test]
fn open_development_film_cannot_pay_for_a_physical_priority() {
    use crate::craft::Point;
    use Attr::{ArmStrength, KickPower, PlayRecognition, PuntPower};
    let weeks = calendar(Role::Starter);
    let s = weeks.iter().find(|s| s.intact.field == 1.0 && s.intact.film == 1.0 && s.hurt.film == 1.0).unwrap();
    let player = prospect(Position::EDGE, 52);
    let partial = Instruction { field: 0.4, film: 1.0, ..s.intact };
    // The same week with no lesson at all: his everyday work alone.
    let everyday = {
        let mut p = player.clone();
        apply(&mut p, s.day.0, &days(s.base), (PlayRecognition, None), Instruction::default(), None).unwrap();
        p.attributes
    };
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
                let receipt = apply(&mut p, s.day.0, &days(s.base), (first, Some(second)), lesson, None).unwrap();
                let minutes = |a| receipt.assignments.iter().find(|r| r.0 == Some(a)).unwrap().1;
                assert_eq!((minutes(protected), minutes(PlayRecognition)), (field, film));
                assert_eq!(p.attributes.get(protected), player.attributes.get(protected));
                assert_eq!(p.attributes.get(PlayRecognition) > everyday.get(PlayRecognition), film > 0);
                (p.attributes, p.learning)
            };
            assert_eq!(run(protected, PlayRecognition), run(PlayRecognition, protected));
        }
    }
    // A power rating is a protected focus, never a missed football drill: it
    // frees no film, and only the lift his injury allows.
    let slot = weeks.iter().find_map(|s| s.slot.filter(|v| v.lift.is_some())).unwrap();
    for power in [ArmStrength, KickPower, PuntPower] {
        let plan = |choice| slot.plan(&player, Some(InjuryKind::Knee), choice, (power, Some(PlayRecognition)));
        assert!(plan(1).is_none());
        let lift = plan(2).unwrap();
        assert_eq!((lift.missed, lift.lift, lift.target), (None, 15, StrengthArea::Upper));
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
            land_week(&mut low, s.day.0, paid.1, &days(s.base), s.base, None, 9, (field, None), s.intact, None, &[]);
        assert_eq!(result, Err(WorkError::AlreadySettled));
        assert_eq!(paid, (low.attributes, low.train, low.learning, low.ceilings));
        let mut cpu = prospect(pos, 1);
        let b = cover(&mut cpu.train, &s.base);
        let week = Days { worked: share(&b, &s.ratios[0], 1.0), ..days(b) };
        apply(&mut cpu, s.day.0, &week, (field, Some(Attr::PlayRecognition)), s.intact, None).unwrap();
        super::super::owe(&mut cpu.train, &s.base);
        settle(&mut cpu, None, 44);
        // His week's lifting isn't in the bare week, and a skill learns by
        // what it stands on (`carry`).
        let apart = cpu.attributes.get(field) - low.attributes.get(field);
        assert!(apart.abs() <= 0.02 * follows(pos, field), "{pos:?} {field:?} {apart}");
        // The part of the year no Monday reached lands at its close as a
        // usual one, once: every skill his job uses and the six he lives,
        // and no other. He works as the usual freshman does on his own: one
        // who does less can lose a little of a skill his job hardly uses
        // (`hours::pays`).
        let short = f64::from(hours::GROWN[Level::FBS as usize]) - hours::natural(&low.personality, Tier::College);
        low.personality.work_ethic += short / 1.6 * 3.5 / 0.3;
        assert!((hours::usual_worth(&low.personality, Level::FBS) - 1.0).abs() < 1e-6);
        reps_land(&mut low, 0.0, 0.5, None);
        close_year(&mut low, None);
        let closed = low.attributes;
        close_year(&mut low, None);
        assert_eq!((low.attributes, low.learning), (closed, paid.2));
        for a in Attr::ALL.into_iter().filter(|&a| teachable(a)) {
            let (learns, moved) = (taught_at(pos, a) || lived(a), closed.get(a) - paid.0.get(a));
            // A skill far ahead of what it stands on only about holds.
            let ahead = learns && follows(pos, a) > 0.0;
            if ahead && moved <= 0.0 {
                println!("HOLD,{pos:?},{a:?},{moved:.3}");
            }
            assert!(if ahead { moved > -0.5 } else { (moved > 0.0) == learns }, "{pos:?} {a:?} {moved}");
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
fn open_development_slump_comes_back_every_monday() {
    use crate::attributes::Attributes;
    use crate::open_learning::Slump;
    let weeks = calendar(Role::Starter);
    let mut losses = Attributes::filled(0.0);
    losses.set(Attr::Catching, 4.0);
    // Two of the same man, one of them fallen. Time brings a slump back, so
    // the gap between them closes the same whether both play or both sit.
    let mut steady = prospect(Position::WR, 77);
    steady.attributes.set(Attr::Catching, 50.0);
    let mut fell = steady.clone();
    fell.slump = Slump::book(&fell.attributes, &losses);
    fell.attributes.add(Attr::Catching, -4.0);
    for injury in [None, Some(InjuryKind::Knee)] {
        let mut men = [steady.clone(), fell.clone()];
        let gap = |men: &[Player; 2]| men[0].attributes.get(Attr::Catching) - men[1].attributes.get(Attr::Catching);
        let mut last = gap(&men);
        for s in &weeks {
            for p in &mut men {
                step(p, s, injury, 0);
            }
            assert!(gap(&men) < last, "{:?}", s.day);
            last = gap(&men);
        }
        assert!(last > 0.5 && last < 3.5, "{last}");
        assert!((men[1].slump.as_ref().unwrap().missing(Attr::Catching) - last).abs() < 0.01);
        // The next yearly step gives back the rest.
        let ctx = SeasonContext::new(Level::FBS, 10.0, PlayingTime::Starter);
        for p in &mut men {
            develop_season(p, &ctx, &mut Rng::new("after-the-slump"));
        }
        assert!(gap(&men).abs() < 0.01, "{}", gap(&men));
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
        let report = apply(&mut p, d.0, &days(s.base), pair, s.hurt, Some(m)).unwrap();
        assert_eq!(report.replacements, [(Some(Attr::PlayRecognition), 15), (Some(expected), 15)]);
        assert_eq!(store.pro_restriction(id, d, 2, 1).unwrap().0, d.add(2));
        assert!(store.pro_restriction(id, d.add(1), 0, 0).is_none());
        assert!(store.pro_restriction(id, back, 0, 0).is_none());
        let week = apply(&mut p, back.0, &days(s.base), pair, s.intact, None).unwrap();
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
    // His injury decides what he can lift, never his position. It counts on
    // the cleared half of his body and on nothing else.
    let mut worth = 0.0;
    for pos in Position::ALL {
        let mut whole = calendar(if pos.is_specialist() { Role::Specialist } else { Role::Starter });
        whole.retain(|s| s.slot.is_some_and(|v| v.lift.is_some()));
        let mut man = prospect(pos, 44);
        // Room under his body's limit, so every pound can count.
        for a in [Attr::Strength, Attr::LowerBody] {
            man.ceilings.set(a, man.attributes.get(a) + 15.0);
        }
        for (kind, target) in [(InjuryKind::Achilles, Attr::Strength), (InjuryKind::Hand, Attr::LowerBody)] {
            // The same weeks out with film alone, and with the lift.
            let [film, both] = [1, 2].map(|choice| {
                let mut p = man.clone();
                for s in &whole {
                    let lifted = if choice == 2 { (Some(target), 15) } else { (None, 0) };
                    let receipt = step(&mut p, s, Some(kind), choice);
                    assert_eq!(receipt.replacements, [(Some(Attr::PlayRecognition), 15), lifted], "{pos:?} {kind:?}");
                }
                p.attributes
            });
            for a in Attr::ALL {
                let moved = both.get(a) - film.get(a);
                if a == target {
                    assert!(moved != 0.0, "{pos:?} {kind:?} {a:?}");
                } else {
                    assert!(moved.abs() <= follows(pos, a), "{pos:?} {kind:?} {a:?} {moved}");
                }
            }
            worth += both.get(target) - film.get(target);
            // A week whose own period was film anyway frees no more film,
            // and the practice he misses still frees the weight room.
            let slot = whole[0].slot.unwrap();
            let study = (Attr::PlayRecognition, None);
            assert!(slot.plan(&man, Some(kind), 1, study).is_none());
            let m = slot.plan(&man, Some(kind), 2, study).unwrap();
            let log = apply(&mut man.clone(), whole[0].day.0, &days(whole[0].base), study, whole[0].hurt, Some(m));
            assert_eq!(log.unwrap().replacements, [(None, 0), (Some(target), 15)], "{pos:?} {kind:?}");
        }
        for kind in [InjuryKind::Concussion, InjuryKind::Neck] {
            assert!(whole[0].slot.unwrap().plan(&man, Some(kind), 2, (drill(pos), None)).is_none());
        }
        for kind in [InjuryKind::Back, InjuryKind::Fracture] {
            assert_eq!(whole[0].slot.unwrap().plan(&man, Some(kind), 2, (drill(pos), None)).unwrap().lift, 0);
        }
    }
    assert!(worth > 0.0, "{worth}");
    let old = p.attributes;
    // Away from the team nobody teaches him, and what his job uses fades.
    let idle = Days { worked: [0.0; FAMILIES], ..days(s.base) };
    let log = apply(&mut p, s.day.0, &idle, pair, s.intact.restricted(false, true), None).unwrap();
    assert!(log.assignments.iter().all(|a| a.1 == 0));
    for a in Attr::ALL {
        assert_eq!(p.attributes.get(a) < old.get(a), taught_at(p.position, a), "{a:?}");
    }
    let next = weeks.iter().find(|n| n.day > s.day && n.intact.field > 0.0).unwrap();
    let rusty = p.attributes.get(pair.0);
    step(&mut p, next, None, 2);
    assert!(p.attributes.get(pair.0) > rusty);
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
                            // Off the field, its skills only fade, in
                            // every week that holds work for them.
                            let fades = week.base[family_of(field) as usize] > 0.0 && taught_at(pos, field);
                            assert_eq!(
                                revised.attributes.get(field) < before,
                                fades,
                                "{pos:?} {field:?} {before} on {:?}",
                                week.day
                            );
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
                            let d = diff(a);
                            assert!(d.abs() <= follows(pos, a), "{pos:?} {pattern} {injury:?} leaked to {a:?}: {d}");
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
                assert!(lifts > 0 && strength > 0.0, "{pos:?} {pattern}: no lift for the healthy half");
            }
        }
    }
    assert_eq!(total, (512 + 13 * 64) * 2 * patterns.len());
    println!("COMPARE,{total}");
}

/// Cain's decisions D01 and D14: how fast a man learns comes from his
/// coaches, his hours and what he does, never from a number he was born
/// with. Two men alike but for coachability come out the same in an open
/// career, down to the last flaw, and apart in a standard one.
#[test]
fn open_development_learns_no_faster_for_coachability() {
    let weeks = calendar(Role::Starter);
    let after = |open: bool, coachability: f64, coaching: f64| {
        let mut p = prospect(Position::WR, 77);
        if !open {
            p.learning = None;
        }
        p.personality.coachability = coachability;
        crate::craft::ensure(&mut p);
        let flaw = p.craft.items.iter().find_map(|it| it.craft().filter(|c| c.is_flaw() && c.fits(p.position)));
        let taught = crate::craft::Teach { teaching: 15.0, minutes: 30.0, buy_in: crate::craft::buy_in(&p, 0.6) };
        if open {
            for s in &weeks {
                step(&mut p, s, None, 0);
                if let Some(c) = flaw {
                    crate::craft::work_week(&mut p, c, &taught);
                }
            }
        }
        for k in 0..2u32 {
            p.age += 1;
            let ctx = SeasonContext::new(Level::FBS, coaching, PlayingTime::Starter);
            develop_season(&mut p, &ctx, &mut Rng::new(format!("alike-{k}")));
        }
        (p.attributes, p.craft, p.tend, crate::outlook::ratings(&p))
    };
    // A great staff and a poor one, whose bad habits the boy who listens
    // used to escape.
    for coaching in [17.0, 5.0] {
        assert_eq!(after(true, 3.0, coaching), after(true, 17.0, coaching), "a staff of {coaching}");
        assert_ne!(after(false, 3.0, coaching).0, after(false, 17.0, coaching).0, "a staff of {coaching}");
    }
}

/// The bond he and his coach built still teaches him a little more.
#[test]
fn open_development_keeps_what_a_bond_teaches() {
    let speed = |bond: f64| {
        let mut p = prospect(Position::WR, 78);
        let mut ctx = SeasonContext::new(Level::FBS, 15.0, PlayingTime::Starter);
        ctx.defer = true;
        ctx.bond = bond;
        develop_season(&mut p, &ctx, &mut Rng::new("bond"));
        p.train.ctx(&p, None, None).learning(p.age)
    };
    let more = speed(3.0) / speed(0.0);
    assert!((1.005..1.04).contains(&more), "{more}");
}

/// Playing beats watching: the same freshman of the same staff gets better as
/// a starter against men a little worse than he is than as the third man of a
/// great room who meets its starters on every snap of the year. Facing better
/// men is worth something, never as much as the snaps, in a big program and
/// in a small one.
#[test]
fn open_development_snaps_beat_better_opponents() {
    use crate::results::{Ledger, reps, season_snaps};
    use crate::training::across::{Where, worth};
    for pos in [Position::QB, Position::RB, Position::WR, Position::OT, Position::LB, Position::CB] {
        let year = |level: Level, coaching: f64, starter: bool, across: f64| {
            let mut gained = 0.0;
            for k in 0..20 {
                let mut p = prospect(pos, 300 + k);
                p.train = Default::default();
                p.train.year.flags |= 8;
                let role = if starter { PlayingTime::Starter } else { PlayingTime::Backup };
                let mut ctx = SeasonContext::new(level, coaching, role);
                ctx.defer = true;
                ctx.results = Some(Default::default());
                develop_season(&mut p, &ctx, &mut Rng::new("two roads"));
                p.slump = None;
                assert!(p.train.reps_in_season());
                let (before, age) = (p.overall(), p.age);
                let g = p.train.ctx(&p, None, None);
                let mut l = Ledger::default();
                for week in 0..52 {
                    let part = [1.0 / 52.0; FAMILIES];
                    everyday_work(&mut p, &g, age, &Days { across, ..days(part) });
                    if starter && (30..42).contains(&week) {
                        let snaps = (0.85 * season_snaps(level) / 12.0) as u32;
                        reps(&mut p, &mut l, snaps, level, across, None);
                    }
                }
                gained += p.overall() - before;
            }
            gained / 20.0
        };
        for (level, coaching) in [(Level::FBS, 15.0), (Level::SmallCollege, 12.8)] {
            let [bench, easy, starts] = [(false, 16.0), (false, -6.0), (true, -6.0)]
                .map(|(starter, across)| year(level, coaching, starter, worth(level, Where::Practice, 0.0, across)));
            println!(
                "{pos:?} {level:?}: third man behind stars {bench:+.2}, behind weak men {easy:+.2}, starter {starts:+.2}"
            );
            assert!(bench > easy, "{pos:?} {level:?}");
            assert!(starts > bench, "{pos:?} {level:?}: {starts:.2} {bench:.2}");
        }
    }
}

/// A pro's snaps count against a full season at his own spot: a starting
/// back's 64 of 100 are his whole job, as a safety's 98 are (Cain
/// 2027-01-01). College, high school and standard careers count every spot's
/// snaps alike.
#[test]
fn a_pros_snaps_are_judged_by_his_spot() {
    use crate::results::{Ledger, reps, season_snaps};
    let season = |pos: Position, level: Level, open: bool, of_100: f64| {
        let mut p = prospect(pos, 77);
        if !open {
            p.learning = None;
        }
        let mut ctx = SeasonContext::new(level, 15.0, PlayingTime::Starter);
        ctx.defer = true;
        ctx.results = Some(Default::default());
        p.train.year.flags |= 8;
        develop_season(&mut p, &ctx, &mut Rng::new("own-job"));
        let mut l = Ledger::default();
        let snaps = (of_100 / 100.0 * season_snaps(level) / 10.0) as u32;
        let gained: f64 = (0..10).map(|_| reps(&mut p, &mut l, snaps, level, 1.0, None)).sum();
        (f64::from(l.reps), gained)
    };
    use Position::*;
    for (pos, full) in [(RB, 64.0), (DT, 68.0), (EDGE, 70.0), (TE, 75.0), (WR, 88.0), (QB, 97.0), (S, 98.0), (OT, 99.0)]
    {
        let (share, gained) = season(pos, Level::NFL, true, full);
        assert!((share - 0.86).abs() < 0.02, "{pos:?} {share:.3}");
        assert!(gained > season(pos, Level::NFL, true, full / 2.0).1, "{pos:?}");
        for (level, open) in [(Level::HS, true), (Level::FBS, true), (Level::SmallCollege, true), (Level::NFL, false)] {
            let (share, _) = season(pos, level, open, full);
            assert!((share - full / 100.0).abs() < 0.02, "{pos:?} {level:?} {open}: {share:.3}");
        }
    }
}
