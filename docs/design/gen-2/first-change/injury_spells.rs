//! Paired multi-week injury test. In an isolated checkout copy this file
//! to crates/afm-engine/tests/gen2_spells.rs. See stretches.md.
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
use open_learning::{FocusHistory, FocusPoint, FocusWeek, InjuryWindow, Reassignment, StrengthArea};

const FILM: u8 = 5;
const LIFT: u8 = 10;

struct Session {
    day: Date,
    block: Block,
    base: [f64; FAMILIES],
    ratios: [[f64; FAMILIES]; 3], // healthy, restricted, restricted + replacement
    field: f64,
    film: f64,
    can_redirect: bool,
    recovery: u32,
    loads: [f64; 3],
}

fn session(y: &YearDates, frame: &Frame, day: Date, role: Role) -> Session {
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
    let edited = (0..7).find_map(|i| {
        let d = &restricted.days[i];
        let time = u32::from(FILM + LIFT);
        if field < 1.0 || film <= 0.0 || d.game || d.rest() || !rules[i].coaches
            || actual.days[i].field() < time || d.minutes() + time > actual.days[i].minutes()
        {
            return None;
        }
        let mut candidate = restricted.clone();
        let periods = &mut candidate.days[i].periods;
        periods.push(Period::new(Kind::Film, FILM, Gear::None, Contact::Air));
        periods.push(Period::new(Kind::WeightRoom, LIFT, Gear::None, Contact::Air));
        check_week(&rules, &candidate).is_empty().then_some(candidate)
    });
    let revised = edited.as_ref().unwrap_or(&restricted);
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
              ratios, field, film, loads, can_redirect: edited.is_some(), recovery: recovery(&restricted) }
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
        Pattern { name: "one", start: august, spells: &[(0, 1)] },
        Pattern { name: "two", start: august, spells: &[(0, 2)] },
        Pattern { name: "four", start: august, spells: &[(0, 4)] },
        Pattern { name: "six", start: august, spells: &[(0, 6)] },
        Pattern { name: "eight", start: august, spells: &[(0, 8)] },
        Pattern { name: "twelve", start: august, spells: &[(0, 12)] },
        Pattern { name: "sixteen", start: august, spells: &[(0, 16)] },
        Pattern { name: "long24", start: date(7, 27), spells: &[(0, 24)] },
        Pattern { name: "two_twice", start: august, spells: &[(0, 2), (4, 2)] },
        Pattern { name: "four_twice", start: august, spells: &[(0, 4), (6, 4)] },
        Pattern { name: "two_four_times", start: august, spells: &[(0, 2), (3, 2), (6, 2), (9, 2)] },
        Pattern { name: "six_twice", start: august, spells: &[(0, 6), (8, 6)] },
        Pattern { name: "spring8", start: date(3, 2), spells: &[(0, 8)] },
        Pattern { name: "summer8", start: date(6, 1), spells: &[(0, 8)] },
        Pattern { name: "camp8", start: date(8, 3), spells: &[(0, 8)] },
        Pattern { name: "late8", start: date(11, 2), spells: &[(0, 8)] },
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
    use Attr::PlayRecognition;
    use StrengthArea::{Lower, Upper};
    let alternative = out && redirect && s.can_redirect;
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
            available: FILM + LIFT, film_capacity: FILM, lift_capacity: LIFT,
        };
        let plan = Reassignment {
            missed_field_skill: skill, film_skill: PlayRecognition, film_minutes: FILM,
            lift_area: area, lift_minutes: LIFT,
        };
        history.settle_reassigned(&mut p.attributes, week, window, plan, |a, m| {
            assert_eq!((a, m), (area, LIFT));
            Ok(strength)
        }).unwrap();
    } else {
        history.settle(&mut p.attributes, week).unwrap();
        p.attributes.set(target, strength);
    }
    if out { assert_eq!(previous.get(skill), p.attributes.get(skill)); }
    assert_eq!(p.attributes.get(target), strength);
    for a in Attr::ALL {
        if a != skill && a != PlayRecognition && a != target {
            assert_eq!(previous.get(a), p.attributes.get(a));
        }
    }
}

fn date_text(d: Date) -> String {
    let (year, month, day) = d.parts();
    format!("{year}-{month:02}-{day:02}")
}

fn calendar(role: Role) -> Vec<Session> {
    let y = YearDates::new(2026);
    let frame = Frame::college(&y, y.conference_championships, true);
    let mut m = frame.start.on_or_after(Weekday::Mon);
    let mut result = Vec::new();
    let mut clock = Train::default();
    let source = if role == Role::Specialist { Family::Kicking } else { Family::Technique };
    while m < frame.end {
        let s = session(&y, &frame, m, role);
        let b = cover(&mut clock, &s.base);
        let [_, plain, edited] = s.ratios.map(|r| share(&b, &r, 1.0)[Family::Strength as usize]);
        assert!(edited >= plain);
        println!("CAL,{role:?},{},{:?},{:.4},{:.4},{},{},{:.4},{:.8},{:.8},{:.8}",
                 date_text(m), s.block, s.field, s.film, s.can_redirect, s.recovery,
                 s.loads[2] - s.loads[1], plain, edited, b[source as usize]);
        result.push(s);
        m = m.add(7);
    }
    assert_eq!(date_text(result.last().unwrap().day), "2027-02-08");
    result
}

fn trace(person: &Player, area: StrengthArea, weeks: &[Session], patterns: &[Pattern]) {
    use Attr::PlayRecognition;
    let pos = person.position;
    let field = drill(pos);
    let target = area.rating();
    let injury = if area == StrengthArea::Upper { "knee" } else { "shoulder" };
    // Index i holds the uninjured state immediately before Monday i.
    let mut healthy = vec![person.clone()];
    let mut normal_history = FocusHistory::default();
    for s in weeks {
        let mut next = healthy.last().unwrap().clone();
        play_week(&mut next, &mut normal_history, s, area, false, false);
        healthy.push(next);
    }
    for pattern in patterns {
        let start = weeks.iter().position(|s| s.day == pattern.start).unwrap();
        let initial = &healthy[start];
        let span = pattern.span();
        assert!(start + span + 4 <= weeks.len());
        let mut original = initial.clone();
        let mut revised = initial.clone();
        // Both streams start on the same first missed Monday. Neither the
        // paid calendar shares nor the histories reset between spells.
        let mut oh = FocusHistory::default();
        let mut rh = FocusHistory::default();
        let mut missed = 0;
        let mut used = 0;
        let mut checkpoints = Vec::new();
        for (i, s) in weeks[start..].iter().enumerate() {
            let out = pattern.out(i);
            missed += usize::from(out);
            used += usize::from(out && s.can_redirect);
            play_week(&mut original, &mut oh, s, area, out, false);
            play_week(&mut revised, &mut rh, s, area, out, true);
            let a = original.attributes;
            let b = revised.attributes;
            let h = healthy[start + i + 1].attributes;
            assert_eq!(a.get(field), b.get(field));
            assert!(a.get(field) <= h.get(field));
            assert_eq!(a.get(PlayRecognition), h.get(PlayRecognition));
            assert!(b.get(PlayRecognition) >= a.get(PlayRecognition));
            if used == 0 || !defers(pos, target) {
                assert_eq!(a.get(target), b.get(target));
            }
            if [span, span + 4, weeks.len() - start].contains(&(i + 1)) {
                checkpoints.push(format!("{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
                    a.get(PlayRecognition), b.get(PlayRecognition), a.get(target), b.get(target),
                    a.get(field), h.get(field), h.get(target)));
            }
        }
        assert_eq!(checkpoints.len(), 3);
        assert_eq!(missed, pattern.spells.iter().map(|x| x.1).sum::<usize>());
        println!("ROW,{},{pos:?},{injury},{},{},{},{missed},{used},{},{field:?},{:.9},{:.9},{:.9},{}",
            initial.id, pattern.name, date_text(pattern.start), span, defers(pos, target),
            initial.attributes.get(PlayRecognition), initial.attributes.get(target),
            initial.attributes.get(field), checkpoints.join(","));
    }
}

#[test]
fn single_and_repeated_injuries() {
    println!();
    println!("CAL,role,monday,block,field,film,eligible,recovery,added_load,body_base,body_edit,focus_share");
    let starter = calendar(Role::Starter);
    let specialist = calendar(Role::Specialist);
    let cases = patterns();
    let mut columns = "id,pos,injury,pattern,start,span,missed,used,defers,drill,film0,body0,field0".to_string();
    for suffix in ["out", "plus4", "final"] {
        for name in ["film", "edit_film", "body", "edit_body", "field", "healthy_field", "healthy_body"] {
            columns.push_str(&format!(",{name}_{suffix}"));
        }
    }
    println!("ROW,{columns}");
    let mut total = 0;
    for position in Position::ALL {
        let n = if position == Position::EDGE { 512 } else { 128 };
        let weeks = if position.is_specialist() { &specialist } else { &starter };
        for j in 1..=n {
            let id = 100_000 + 1_000 * position.index() as u32 + j;
            let mut p = generate_prospect(&mut Rng::new(format!("spell-{id}")), ProspectOptions {
                id: Some(id), position: Some(position), age: Some(18), talent_z: None,
            });
            let mut ctx = SeasonContext::new(Level::FBS, 10.0, PlayingTime::Starter);
            ctx.defer = true;
            develop_season(&mut p, &ctx, &mut Rng::new(format!("spell-year-{id}")));
            assert!(p.train.pending());
            for area in [StrengthArea::Upper, StrengthArea::Lower] {
                trace(&p, area, weeks, &cases);
            }
            total += 1;
        }
        println!("GROUP {position:?} {n} players {} pairs", n as usize * 2 * cases.len());
    }
    assert_eq!(total, 2176);
    println!("TOTAL {total} players {} patterns {} injury sites {} pairs",
             cases.len(), 2, total * 2 * cases.len());
}
