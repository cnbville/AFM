//! Compare the same player after changing the training plan. Run in an
//! isolated checkout only. See training-time.md for both commands.
use afm_engine::attributes;
use afm_engine::calendar::{Date, Weekday, YearDates};
use afm_engine::development::{SeasonContext, USUAL_FOCUS_MINUTES, develop_season};
use afm_engine::player::{ProspectOptions, generate_prospect};
use afm_engine::tendencies::Style;
use afm_engine::training::plan::{Contact, Gear, Kind, Period, Week, neutral};
use afm_engine::training::rules::{Block, Frame, Tier, check_week, weekly_base};
use afm_engine::training::seat::{Plan, focus_minutes, own_week, staff_works};
use afm_engine::training::week::{block_of_week, books, staff_week, work_out};
use afm_engine::training::work::{Role, ratio, share, week_load, week_work};
use afm_engine::training::{Family, FAMILIES, Train, cover, defers, family_of, land};
use afm_engine::{Attr, Level, Player, PlayingTime, Position, Rng};

#[path = "../../../docs/design/gen-2/first-change/open_learning.rs"]
mod open_learning;
use open_learning::{ReleasedPractice, FocusHistory, FocusPoint, FocusWeek, InjuryWindow, Reassignment, StrengthArea};

// Plan name, replacement film, requested combined minutes.
const PLANS: [(&str, u8, u8); 7] = [
    ("lift15", 0, 15), ("split15", 5, 15), ("film15", 15, 15),
    ("split30", 5, 30), ("both30", 15, 30), ("split60", 5, 60), ("both60", 15, 60),
];

struct Session {
    day: Date,
    block: Block,
    base: [f64; FAMILIES],
    ratios: [[f64; FAMILIES]; 3], // healthy, restricted, restricted + replacement
    field: f64,
    film: f64,
    release: Option<ReleasedPractice>,
    add_film: u8,
    lift: u8,
    recovery: u32,
    loads: [f64; 3],
}

fn session(y: &YearDates, frame: &Frame, day: Date, role: Role, add_film: u8, requested: u8) -> Session {
    let games: Vec<_> = y.cfb_weeks.iter().copied()
        .filter(|&g| g >= day && g < day.add(7)).collect();
    let tier = Tier::College;
    let block = block_of_week(frame, day);
    let camp = block == Block::Camp;
    let (team, actual) = work_out(tier, frame, day, &Style::default(), &games, false, "", false, 0);
    let neutral_week = staff_week(tier, frame, day, &games, false, "", false, &|slot| neutral(tier, slot));
    let restricted = own_week(&actual, &Plan::default(), true, false);
    let rules = books(frame, day, "", false);
    let eligibility = |w: &Week, mental| {
        if team.own || !staff_works(&neutral_week, mental) { return 0.0; }
        let m = focus_minutes(w, &neutral_week, w, role, camp, mental, None);
        (m / USUAL_FOCUS_MINUTES).min(1.0)
    };
    let field = eligibility(&actual, false);
    let film = eligibility(&restricted, true);
    assert_eq!(eligibility(&restricted, false), 0.0);
    assert_eq!(film, eligibility(&actual, true));
    let recovery = |w: &Week| w.days.iter().flat_map(|d| &d.periods)
        .filter(|p| p.kind == Kind::Recovery).map(|p| u32::from(p.min)).sum::<u32>();
    // Start from the first ordinary 15-minute opportunity. Try larger
    // sessions on that same day only. Fall back in 15/30/60 minute steps.
    let edited = (0..7).find_map(|i| {
        let d = &restricted.days[i];
        if field < 1.0 || film <= 0.0 || d.game || d.rest() || !rules[i].coaches {
            return None;
        }
        let release = ReleasedPractice::from_day(
            actual.days[i].minutes(), d.minutes(), actual.days[i].field() - d.field());
        let candidate = |time: u8| {
            if time > requested || u32::from(time) > release.minutes() { return None; }
            let mut next = restricted.clone();
            let periods = &mut next.days[i].periods;
            if add_film > 0 {
                periods.push(Period::new(Kind::Film, add_film, Gear::None, Contact::Air));
            }
            if time > add_film {
                periods.push(Period::new(Kind::WeightRoom, time - add_film, Gear::None, Contact::Air));
            }
            assert_eq!(next.days[i].minutes(), d.minutes() + u32::from(time));
            check_week(&rules, &next).is_empty().then_some((next, release, time - add_film))
        };
        let smallest = candidate(15)?;
        candidate(60).or_else(|| candidate(30)).or(Some(smallest))
    });
    let (revised, release, add_film, lift) = match &edited {
        Some((plan, room, lift)) => (plan, Some(*room), add_film, *lift),
        None => (&restricted, None, 0, 0),
    };
    assert_eq!(recovery(&restricted), recovery(revised));
    let loads = [&actual, &restricted, revised].map(|w| week_load(w, role, camp).0);
    assert!(loads[2] >= loads[1]);
    if edited.is_some() {
        assert!(recovery(revised) > 0);
        assert_eq!(week_load(revised, role, camp).1, week_load(&restricted, role, camp).1);
    }
    // Only the strength component is consumed. Its day cap is independent
    // of the player-specific absorption factor for football skills.
    let work = |w: &Week| week_work(w, role, camp, 1.0);
    let ratios = [&actual, &restricted, revised].map(|w| ratio(&work(w), &work(&neutral_week)));
    Session { day, block, base: weekly_base(frame, &frame.weeks(), block),
              ratios, field, film, loads, release, add_film, lift, recovery: recovery(&restricted) }
}

struct Pattern {
    name: &'static str,
    start: Date,
    // Each pair gives a zero-based offset from the start and a week count.
    spells: &'static [(usize, usize)],
}

impl Pattern {
    fn out(&self, week: usize) -> bool {
        self.spells.iter().any(|&(first, n)| (first..first + n).contains(&week))
    }

    fn span(&self) -> usize {
        let &(first, n) = self.spells.last().unwrap();
        first + n
    }
}

fn patterns() -> Vec<Pattern> {
    let date = |m, d| Date::ymd(2026, m, d);
    let august = date(8, 24);
    vec![
        Pattern { name: "eight", start: august, spells: &[(0, 8)] },
        Pattern { name: "long24", start: date(7, 27), spells: &[(0, 24)] },
        Pattern { name: "four_twice", start: august, spells: &[(0, 4), (6, 4)] },
        Pattern { name: "two_four_times", start: august, spells: &[(0, 2), (3, 2), (6, 2), (9, 2)] },
        Pattern { name: "summer8", start: date(6, 1), spells: &[(0, 8)] },
        Pattern { name: "camp8", start: date(8, 3), spells: &[(0, 8)] },
    ]
}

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

fn play_week(p: &mut Player, history: &mut FocusHistory, s: &Session, area: StrengthArea,
             out: bool, redirect: bool) {
    project_week(p, history, s, area, out, redirect).unwrap();
}

// The caller owns a scratch player. Discard it on any failed settlement.
fn project_week(p: &mut Player, history: &mut FocusHistory, s: &Session, area: StrengthArea,
                out: bool, redirect: bool) -> Result<(), open_learning::WorkError> {
    use Attr::PlayRecognition;
    use StrengthArea::{Lower, Upper};
    let alternative = out && redirect && s.release.is_some();
    let index = if alternative { 2 } else { usize::from(out) };
    let skill = drill(p.position);
    let target = area.rating();
    let previous = p.attributes;
    p.train.add_load(s.loads[index]);
    let base = cover(&mut p.train, &s.base);
    let amount = share(&base, &s.ratios[index], 1.0)[Family::Strength as usize];
    // Isolate exactly one body rating. LowerBody uses the Technique slot in
    // this engine. Feed it the clock and absorbed work of the weight room.
    let slot = family_of(target) as usize;
    let mut shares = [0.0; FAMILIES];
    let saved_clock = p.train.covered[slot];
    shares[slot] = amount;
    p.train.covered[slot] = p.train.covered[Family::Strength as usize];
    land(p, &shares, None, s.day.0 as u64);
    p.train.covered[slot] = saved_clock;
    let strength = p.attributes.get(target);
    // Each scratch player is dedicated to a single body target. Keep the
    // engine's private ceiling state. Only the chosen rating is read out
    // of the physical pass. No scratch player is saved to a career.
    p.attributes = previous;
    let source = if p.position.is_specialist() { Family::Kicking } else { Family::Technique };
    let evidence = [PlayRecognition, target, skill];
    let week = FocusWeek {
        monday: s.day.0, covered_share: base[source as usize],
        first: FocusPoint { skill, attended_fraction: if out { 0.0 } else { s.field } },
        second: Some(FocusPoint { skill: PlayRecognition, attended_fraction: s.film }),
        verified: if out { &evidence[..2] } else { &evidence },
    };
    if alternative {
        let window = InjuryWindow {
            injured: Some(if area == Upper { Lower } else { Upper }),
            available: s.add_film + s.lift, film_capacity: s.add_film, lift_capacity: s.lift,
        };
        let plan = Reassignment {
            missed_field_skill: skill, film_skill: PlayRecognition, film_minutes: s.add_film,
            lift_area: area, lift_minutes: s.lift,
        };
        history.settle_rescheduled(&mut p.attributes, week, window, plan, s.release, |a, m| {
            assert_eq!((a, m), (area, s.lift));
            Ok(strength)
        })?;
        if s.lift == 0 { p.attributes.set(target, strength); }
    } else {
        history.settle(&mut p.attributes, week)?;
        p.attributes.set(target, strength);
    }
    if out { assert_eq!(previous.get(skill), p.attributes.get(skill)); }
    assert_eq!(p.attributes.get(target), strength);
    for a in Attr::ALL {
        if a != skill && a != PlayRecognition && a != target {
            assert_eq!(previous.get(a), p.attributes.get(a));
        }
    }
    Ok(())
}

fn date_text(d: Date) -> String {
    let (year, month, day) = d.parts();
    format!("{year}-{month:02}-{day:02}")
}

type Calendar = Vec<Vec<Session>>;

fn calendar(role: Role, log: bool) -> Calendar {
    let y = YearDates::new(2026);
    let frame = Frame::college(&y, y.conference_championships, true);
    let mut m = frame.start.on_or_after(Weekday::Mon);
    let mut result = Vec::new();
    let mut clock = Train::default();
    while m < frame.end {
        let row: Vec<_> = PLANS.iter().map(|&(_, f, mins)| session(&y, &frame, m, role, f, mins)).collect();
        let base = cover(&mut clock, &row[0].base);
        for (s, (label, _, _)) in row.iter().zip(PLANS) {
            assert_eq!(s.release.map(|w| w.minutes()), row[0].release.map(|w| w.minutes()));
            let [_, plain, edited] = s.ratios.map(|r| share(&base, &r, 1.0)[Family::Strength as usize]);
            assert!(edited >= plain);
            if log {
                println!("DAY,{role:?},{},{:?},{label},{},{},{},{},{:.5},{:.9},{:.9}",
                    date_text(m), s.block, s.release.map_or(0, |w| w.minutes()), s.recovery,
                    s.add_film, s.lift, s.loads[2] - s.loads[1], plain, edited);
            }
        }
        result.push(row);
        m = m.add(7);
    }
    assert_eq!(result.len(), 53);
    result
}

fn new_player(position: Position, j: u32) -> Player {
    let id = 100_000 + 1_000 * position.index() as u32 + j;
    generate_prospect(&mut Rng::new(format!("spell-{id}")), ProspectOptions {
        id: Some(id), position: Some(position), age: Some(18), talent_z: None,
    })
}

fn open(p: &mut Player) {
    let mut ctx = SeasonContext::new(Level::FBS, 10.0, PlayingTime::Starter);
    ctx.defer = true;
    develop_season(p, &ctx, &mut Rng::new(format!("spell-year-{}", p.id)));
    assert!(p.train.pending());
}

fn count(pos: Position) -> u32 {
    if pos == Position::EDGE { 512 } else { 128 }
}

// Run on both engines. Compare the full set of ordinary ratings and
// overall at opening and closing, including athletes with no injury.
#[test]
fn audit_timing() {
    use afm_engine::training::close_year;
    let starter = calendar(Role::Starter, false);
    let specialist = calendar(Role::Specialist, false);
    println!("\nYEAR,id,pos,weighted,weekly,upper0,lower0,upper_open,lower_open,upper_close,lower_close,ovr_open,ovr_close,other_open,other_close");
    let other = |p: &Player| Attr::ALL.iter()
        .filter(|&&a| a != Attr::Strength && a != Attr::LowerBody)
        .map(|&a| format!("{:08x}", (p.attributes.get(a) as f32).to_bits()))
        .collect::<String>();
    for pos in Position::ALL {
        let weeks = if pos.is_specialist() { &specialist } else { &starter };
        let weighted = afm_engine::positions::weight(pos, Attr::Strength) > 0.0;
        for j in 1..=count(pos) {
            let mut p = new_player(pos, j);
            let start = p.attributes;
            open(&mut p);
            let initial = p.attributes;
            let ov = p.overall();
            let before = other(&p);
            for row in weeks {
                let s = &row[0];
                let base = cover(&mut p.train, &s.base);
                // No reassignment. Use the same neutral shares across both
                // builds. This pass exercises all keys in one AFM call.
                land(&mut p, &base, None, s.day.0 as u64);
            }
            close_year(&mut p, None);
            assert!(!p.train.pending());
            let end = p.attributes;
            close_year(&mut p, None);
            assert_eq!(p.attributes, end);
            println!("YEAR,{},{pos:?},{weighted},{},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{ov:.9},{:.9},{before},{}",
                p.id, defers(pos, Attr::Strength), start.get(Attr::Strength), start.get(Attr::LowerBody),
                initial.get(Attr::Strength), initial.get(Attr::LowerBody),
                end.get(Attr::Strength), end.get(Attr::LowerBody), p.overall(), other(&p));
        }
    }
}

fn compare(player: &Player, area: StrengthArea, weeks: &Calendar, cases: &[Pattern]) {
    let pos = player.position;
    let skill = drill(pos);
    let study = Attr::PlayRecognition;
    let target = area.rating();
    let injury = if area == StrengthArea::Upper { "knee" } else { "shoulder" };
    let mut healthy = vec![player.clone()];
    let mut shadow = FocusHistory::default();
    for row in weeks {
        let mut next = healthy.last().unwrap().clone();
        play_week(&mut next, &mut shadow, &row[0], area, false, false);
        healthy.push(next);
    }
    for case in cases {
        let start = weeks.iter().position(|row| row[0].day == case.start).unwrap();
        let span = case.span();
        let origin = &healthy[start];
        let mut base = origin.clone();
        let mut history = FocusHistory::default();
        let mut baseline = Vec::new();
        for (i, row) in weeks[start..].iter().enumerate() {
            play_week(&mut base, &mut history, &row[0], area, case.out(i), false);
            baseline.push(base.attributes);
        }
        for (k, (name, _, _)) in PLANS.iter().enumerate() {
            let mut changed = origin.clone();
            let mut history = FocusHistory::default();
            let (mut film, mut lift, mut load) = (0, 0, 0.0);
            let mut result = Vec::new();
            for (i, row) in weeks[start..].iter().enumerate() {
                let s = &row[k];
                let out = case.out(i);
                if out {
                    film += u32::from(s.add_film);
                    lift += u32::from(s.lift);
                    load += s.loads[2] - s.loads[1];
                }
                play_week(&mut changed, &mut history, s, area, out, true);
                let a = baseline[i];
                let b = changed.attributes;
                assert_eq!(a.get(skill), b.get(skill));
                assert!(b.get(study) >= a.get(study));
                if film == 0 { assert_eq!(a.get(study), b.get(study)); }
                if lift == 0 || !defers(pos, target) { assert_eq!(a.get(target), b.get(target)); }
                if i + 1 == span || i + 1 == baseline.len() {
                    result.push(format!("{:.9},{:.9},{:.9},{:.9}", a.get(study), b.get(study),
                                        a.get(target), b.get(target)));
                }
            }
            assert_eq!(result.len(), 2);
            println!("PAIR,{},{pos:?},{injury},{},{name},{film},{lift},{load:.4},{:.9},{:.9},{}",
                origin.id, case.name, origin.attributes.get(study), origin.attributes.get(target),
                result.join(","));
        }
    }
}

#[test]
fn compare_replacement_plans() {
    println!("\nDAY,role,date,block,plan,available,recovery,extra_film,lift,load,base_share,edited_share");
    let starter = calendar(Role::Starter, true);
    let specialist = calendar(Role::Specialist, true);
    let cases = patterns();
    println!("PAIR,id,pos,injury,pattern,plan,minutes_film,minutes_lift,load,film0,body0,film,edit_film,body,edit_body,film_end,edit_film_end,body_end,edit_body_end");
    let mut total = 0;
    for position in Position::ALL {
        let weeks = if position.is_specialist() { &specialist } else { &starter };
        for j in 1..=count(position) {
            let mut p = new_player(position, j);
            open(&mut p);
            for area in [StrengthArea::Upper, StrengthArea::Lower] {
                compare(&p, area, weeks, &cases);
            }
            total += 1;
        }
        println!("GROUP {position:?} {} players", count(position));
    }
    assert_eq!(total, 2176);
    println!("TOTAL {total} players {} patterns {} injury sites {} plans {} pairs", cases.len(), 2,
             PLANS.len(), total * 2 * cases.len() * PLANS.len());
}

#[test]
fn return_then_second_injury_survives_reload() {
    use open_learning::WorkError;
    let calendar = calendar(Role::Starter, false);
    let case = patterns().into_iter().find(|c| c.name == "four_twice").unwrap();
    let start = calendar.iter().position(|row| row[0].day == case.start).unwrap();
    let mut p = new_player(Position::EDGE, 1);
    open(&mut p);
    let mut h = FocusHistory::default();
    let area = StrengthArea::Upper;
    for row in &calendar[..start] {
        play_week(&mut p, &mut h, &row[4], area, false, false);
    }
    let reload = |player: &Player, history: &FocusHistory| -> (Player, FocusHistory) {
        let bytes = rmp_serde::to_vec_named(&(player, history)).unwrap();
        rmp_serde::from_slice(&bytes).unwrap()
    };
    let (mut saved, mut marker) = reload(&p, &h);
    let apply = |player: &mut Player, history: &mut FocusHistory, i: usize| {
        let mut staged = player.clone();
        let s = &calendar[start + i][4];
        project_week(&mut staged, history, s, area, case.out(i), true)?;
        *player = staged;
        Ok::<(), WorkError>(())
    };
    let mut total_lift = 0;
    for i in 0..case.span() {
        let before = p.attributes.get(Attr::FinesseRush);
        let s = &calendar[start + i][4];
        apply(&mut p, &mut h, i).unwrap();
        apply(&mut saved, &mut marker, i).unwrap();
        if case.out(i) {
            assert_eq!(p.attributes.get(Attr::FinesseRush), before);
            total_lift += u32::from(s.lift);
        } else {
            assert!(p.attributes.get(Attr::FinesseRush) > before);
        }
        (saved, marker) = reload(&saved, &marker);
        assert_eq!(apply(&mut saved, &mut marker, i), Err(WorkError::AlreadySettled));
        if i >= 6 {
            assert_eq!(apply(&mut saved, &mut marker, 3), Err(WorkError::OutOfOrder));
        }
        assert_eq!(saved, p);
        assert_eq!(marker, h);
    }
    assert_eq!(total_lift, 120);
    println!("RELOAD 8 restricted weeks, 2 healthy weeks, 120 lift minutes, 10 duplicate and 4 stale payments rejected");
}
