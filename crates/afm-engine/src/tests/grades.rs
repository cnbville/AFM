//! Term grades (`world/grades.rs`, thread "Fix too many players failing
//! class"): the academic report lists a man only for his real grades, a
//! term's grades follow his academic level and go on his transcript
//! without moving it, and the NCAA's term rules and summer school read the
//! transcript to decide who sits. On the tiny seat worlds, so the quick
//! check runs it.

use super::legacy::seat;
use crate::world::folk::Team;
use crate::world::grades::{self, SHORT_GPA, SHORT_PACE, SHORT_TERM, SHORT_YEAR, Term, TermKind};
use crate::world::{Stage, World};

/// Puts `n` boys of a new class on your college roster, in their `year`th
/// year in school this academic year, each with a GPA of `gpa`.
fn fill(w: &mut World, n: usize, year: i32, gpa: f64) -> Vec<usize> {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    let season = grades::academic_season(w);
    let before = w.people.len();
    w.add_class_aged(19);
    let new: Vec<usize> = (before..w.people.len()).take(n).collect();
    for &i in &new {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.class_of = season - year + 1;
        q.bg.gpa = gpa;
        q.cal.academic_sit = false;
        q.cal.fall_ineligible = false;
        q.cal.spring_ineligible = false;
        q.cal.graduated = false;
        w.programs[j].roster.push(i);
    }
    new
}

/// A record whose last term is a good fall term in `season`.
fn good(season: i32) -> Term {
    Term {
        season: season as i16,
        kind: TermKind::Fall,
        gpa: 3.2,
        took: 12,
        passed: 12,
        year: 12,
        total: 39,
        first: 1,
        short: 0,
        cum: 3.2,
        tried: 39,
    }
}

/// The bug: the report listed about one man in ten "below a 2.0 last term"
/// by a roll on his professionalism. Now a man is listed only for his own
/// term, his transcript's GPA against the line he needs, or the hours that
/// sat him.
#[test]
fn the_report_lists_a_player_only_for_his_real_grades() {
    let mut w = seat("college");
    let season = grades::academic_season(&w);
    let men = fill(&mut w, 40, 2, 3.1);
    for &i in &men {
        w.people[i].cal.term = Some(good(season));
    }
    let listed: Vec<String> = men.iter().filter_map(|&i| grades::report_line(&w, &w.people[i])).collect();
    assert!(listed.is_empty(), "good students listed: {listed:?}");
    // A bad fall term with a failed class.
    let a = men[0];
    w.people[a].cal.term = Some(Term { gpa: 1.62, passed: 9, ..good(season) });
    let line = grades::report_line(&w, &w.people[a]).unwrap_or_default();
    assert!(line.contains("a 1.62 fall term, failed 1 of 4 classes: on the watch list"), "{line}");
    // Under the 1.9 a second-year man needs by next fall, on his
    // transcript.
    let b = men[1];
    w.people[b].cal.term = Some(Term { cum: 1.85, ..good(season) });
    let line = grades::report_line(&w, &w.people[b]).unwrap_or_default();
    assert!(line.contains("a 1.85 GPA, under the 1.9 he needs by next fall"), "{line}");
    // His transcript, not his academic level, is what the report reads; a
    // man with no term on record yet is read at his level.
    let d = men[3];
    w.people[d].bg.gpa = 1.5;
    assert_eq!(grades::report_line(&w, &w.people[d]), None);
    assert_eq!(grades::gpa(&w.people[d]), 3.2f32 as f64);
    w.people[d].cal.term = None;
    let line = grades::report_line(&w, &w.people[d]).unwrap_or_default();
    assert!(line.contains("a 1.50 GPA, under the 1.9"), "{line}");
    // Out after the fall term's hours.
    let c = men[2];
    w.people[c].cal.fall_ineligible = true;
    w.people[c].cal.term = Some(Term { gpa: 0.75, passed: 3, ..good(season) });
    let line = grades::report_line(&w, &w.people[c]).unwrap_or_default();
    assert!(line.contains("academically ineligible: passed 3 of 12 hours in the fall term"), "{line}");
}

/// A term's grades follow his academic level: a strong student rarely has
/// a term under 2.0, a weak one often does. The term goes on his
/// transcript and leaves the level as it was.
#[test]
fn a_terms_grades_follow_his_gpa() {
    let mut w = seat("college");
    let strong = fill(&mut w, 120, 2, 3.4);
    let weak = fill(&mut w, 120, 2, 1.9);
    grades::fall_term(&mut w);
    assert!(strong.iter().all(|&i| w.people[i].bg.gpa == 3.4) && weak.iter().all(|&i| w.people[i].bg.gpa == 1.9));
    // His record starts here: his years before stand at his level, a full
    // load of 27 hours a year, and the fall term's 12 weigh in on top.
    for &i in strong.iter().chain(&weak) {
        let (p, t) = (&w.people[i], w.people[i].cal.term.unwrap());
        let years = crate::world::eligibility::school_year(p, w.year);
        let before = 27.0 * (years - 1) as f64;
        let want = (p.bg.gpa * before + t.gpa as f64 * 12.0) / (before + 12.0);
        assert!(years >= 2 && t.tried as f64 == before + 12.0, "{years} {t:?}");
        assert!((t.cum as f64 - want).abs() < 1e-4, "{t:?}");
        assert!((grades::gpa(p) - t.cum as f64).abs() < 1e-9);
    }
    assert!(
        strong
            .iter()
            .chain(&weak)
            .all(|&i| w.people[i].cal.term.is_some_and(|t| t.kind == TermKind::Fall && t.took == 12 && t.passed <= 12))
    );
    let under = |v: &[usize]| v.iter().filter(|&&i| w.people[i].cal.term.is_some_and(|t| t.gpa < 2.0)).count();
    let (s, k) = (under(&strong), under(&weak));
    assert!(s <= 12, "{s} of 120 strong students had a term under 2.0");
    assert!(k >= 50, "only {k} of 120 weak students had a term under 2.0");
}

/// The NCAA's rules for the fall after the spring term: 6 hours in the
/// term, 18 over the year, 24 a year toward the degree, the 1.8, 1.9 and
/// 2.0 lines on his transcript's GPA; a graduate answers only to the
/// term's hours, and summer school is judged on the GPA and the pace alone.
#[test]
fn the_ncaa_term_rules_decide_who_is_short() {
    let mut w = seat("college");
    let season = grades::academic_season(&w);
    let men = fill(&mut w, 3, 2, 3.0);
    w.people[men[1]].bg.gpa = 1.5;
    w.people[men[2]].cal.graduated = true;
    let spring = |passed: u8, year: u8, total: u16| Term {
        season: season as i16,
        kind: TermKind::Spring,
        gpa: 3.0,
        took: 15,
        passed,
        year,
        total,
        first: 1,
        short: 0,
        cum: 3.0,
        tried: 54,
    };
    let under = |t: Term| Term { cum: 1.85, ..t };
    let p = &w.people[men[0]];
    assert_eq!(grades::verdict(p, &spring(15, 27, 54), season, true, false), 0);
    assert_eq!(grades::verdict(p, &spring(3, 15, 54), season, true, false), SHORT_TERM | SHORT_YEAR);
    assert_eq!(grades::verdict(p, &spring(6, 15, 51), season, true, false), SHORT_YEAR);
    // No fall term this year (he enrolled in January): no 18-hour rule.
    assert_eq!(grades::verdict(p, &spring(6, 6, 51), season, false, false), 0);
    // 48 hours by his third year.
    assert_eq!(grades::verdict(p, &spring(15, 27, 45), season, true, false), SHORT_PACE);
    // The 1.9 line reads his transcript: a good student with a bad record
    // is short, a weak one with a good record isn't.
    assert_eq!(grades::verdict(p, &under(spring(15, 27, 54)), season, true, false), SHORT_GPA);
    assert_eq!(grades::verdict(&w.people[men[1]], &spring(15, 27, 54), season, true, false), 0);
    assert_eq!(grades::verdict(&w.people[men[2]], &under(spring(15, 15, 30)), season, true, false), 0);
    assert_eq!(grades::verdict(&w.people[men[2]], &spring(3, 3, 30), season, true, false), SHORT_TERM);
    // After summer school only the GPA and the pace are judged again.
    assert_eq!(grades::verdict(p, &spring(3, 15, 54), season, true, true), 0);
    assert_eq!(grades::verdict(p, &under(spring(15, 27, 45)), season, true, true), SHORT_GPA | SHORT_PACE);
}

/// Under 6 hours passed in the fall term sits him for the postseason and
/// spring practice; 6 or more keeps him eligible.
#[test]
fn under_six_hours_in_the_fall_sits_him_until_the_spring() {
    let mut w = seat("college");
    let men = fill(&mut w, 3, 2, 2.5);
    let y = w.year;
    for (k, &i) in men.iter().enumerate() {
        let passed = [3u8, 6, 12][k];
        w.people[i].cal.term = Some(Term {
            season: y as i16,
            kind: TermKind::Fall,
            gpa: 2.0,
            took: 12,
            passed,
            year: passed,
            total: passed as u16 + 27,
            first: 1,
            short: 0,
            cum: 2.0,
            tried: 39,
        });
    }
    let playing = vec![false; w.programs.len()];
    let out = grades::fall_check(&mut w, &playing);
    assert_eq!(out.len(), 1);
    assert!(w.people[men[0]].cal.fall_ineligible);
    assert!(!w.people[men[1]].cal.fall_ineligible && !w.people[men[2]].cal.fall_ineligible);
    assert!(w.people[men[0]].notes.iter().any(|n| n.contains("passed 3 of 12 hours")));
}

/// Summer school fixes what it can: a man short only on his degree's pace
/// makes up the hours, a good student whose transcript fell under the line
/// lifts it back, a man far under the line stays short, and a man short on
/// the spring term's hours isn't sent at all.
#[test]
fn summer_school_fixes_the_gpa_and_the_pace_only() {
    let mut w = seat("college");
    let s = w.year - 1;
    let pace = fill(&mut w, 10, 2, 3.0);
    let lift = fill(&mut w, 10, 2, 2.8);
    let far = fill(&mut w, 10, 2, 1.2);
    let hours = fill(&mut w, 1, 2, 2.0);
    let record = |total: u16, short: u8, cum: f32| Term {
        season: s as i16,
        kind: TermKind::Spring,
        gpa: 2.5,
        took: 15,
        passed: 12,
        year: 24,
        total,
        first: 1,
        short,
        cum,
        tried: 54,
    };
    for &i in pace.iter().chain(&lift).chain(&far).chain(&hours) {
        let p = &mut w.people[i];
        // His third year starts this fall.
        p.class_of = s - 2 + 1;
        p.cal.spring_ineligible = true;
    }
    for &i in &pace {
        w.people[i].cal.term = Some(record(42, SHORT_PACE, 2.5));
    }
    for &i in &lift {
        w.people[i].cal.term = Some(record(54, SHORT_GPA, 1.8));
    }
    for &i in &far {
        w.people[i].cal.term = Some(record(54, SHORT_GPA, 1.2));
    }
    w.people[hours[0]].cal.term = Some(record(54, SHORT_TERM | SHORT_GPA, 1.5));
    let still = grades::summer(&mut w);
    let cleared = |v: &[usize]| v.iter().filter(|&&i| !w.people[i].cal.spring_ineligible).count();
    let (paced, lifted) = (cleared(&pace), cleared(&lift));
    assert!(paced >= 8, "only {paced} of 10 cleared their hours in summer school");
    assert!(lifted >= 8, "only {lifted} of 10 lifted their GPA over the line in summer school");
    assert!(pace.iter().chain(&lift).all(|&i| w.people[i].cal.term.is_some_and(|t| t.kind == TermKind::Summer)));
    assert!(lift.iter().all(|&i| w.people[i].bg.gpa == 2.8), "summer school leaves his level as it was");
    assert!(far.iter().all(|&i| w.people[i].cal.spring_ineligible), "a 1.2 GPA can't reach a 1.9 in a summer");
    assert!(w.people[hours[0]].cal.spring_ineligible);
    assert!(w.people[hours[0]].cal.term.is_some_and(|t| t.kind == TermKind::Spring));
    assert_eq!(still as usize, 10 + (10 - paced) + (10 - lifted));
}
