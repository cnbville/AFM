//! Term grades (`world/grades.rs`, thread "Fix too many players failing
//! class"): the academic report lists a man only for his real grades, a
//! term's grades follow his academic level and go on his transcript
//! without moving it, and the NCAA's term rules and summer school read the
//! transcript to decide who sits. On the tiny seat worlds, so the quick
//! check runs it.

use super::legacy::seat;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::grades::{self, SHORT_GPA, SHORT_PACE, SHORT_SUSPENDED, SHORT_TERM, SHORT_YEAR, Term, TermKind};
use crate::world::{Stage, World};

/// Puts `n` boys of a new class on your college roster, in their `year`th
/// year in school this academic year, each with a GPA of `gpa`.
pub(super) fn fill(w: &mut World, n: usize, year: i32, gpa: f64) -> Vec<usize> {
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
        sits: 0,
        nine: 0,
        nine_back: false,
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
        sits: 0,
        nine: 0,
        nine_back: false,
    };
    let under = |t: Term| Term { cum: 1.85, ..t };
    let p = &w.people[men[0]];
    assert_eq!(grades::verdict(p, &spring(15, 27, 54), Division::FBS, season, true, false), 0);
    assert_eq!(grades::verdict(p, &spring(3, 15, 54), Division::FBS, season, true, false), SHORT_TERM | SHORT_YEAR);
    assert_eq!(grades::verdict(p, &spring(6, 15, 51), Division::FBS, season, true, false), SHORT_YEAR);
    // No fall term this year (he enrolled in January): no 18-hour rule.
    assert_eq!(grades::verdict(p, &spring(6, 6, 51), Division::FBS, season, false, false), 0);
    // 48 hours by his third year.
    assert_eq!(grades::verdict(p, &spring(15, 27, 45), Division::FBS, season, true, false), SHORT_PACE);
    // The 1.9 line reads his transcript: a good student with a bad record
    // is short, a weak one with a good record isn't.
    assert_eq!(grades::verdict(p, &under(spring(15, 27, 54)), Division::FBS, season, true, false), SHORT_GPA);
    assert_eq!(grades::verdict(&w.people[men[1]], &spring(15, 27, 54), Division::FBS, season, true, false), 0);
    assert_eq!(grades::verdict(&w.people[men[2]], &under(spring(15, 15, 30)), Division::FBS, season, true, false), 0);
    assert_eq!(grades::verdict(&w.people[men[2]], &spring(3, 3, 30), Division::FBS, season, true, false), SHORT_TERM);
    // After summer school only the GPA and the pace are judged again.
    assert_eq!(grades::verdict(p, &spring(3, 15, 54), Division::FBS, season, true, true), 0);
    assert_eq!(
        grades::verdict(p, &under(spring(15, 27, 45)), Division::FBS, season, true, true),
        SHORT_GPA | SHORT_PACE
    );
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
            sits: 0,
            nine: 0,
            nine_back: false,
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
        sits: 0,
        nine: 0,
        nine_back: false,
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

/// His university's own standing: on probation since the fall (his GPA
/// under 2.0 before the spring), a spring term under 2.0 with the GPA still
/// under 2.0 suspends him; a good spring keeps him enrolled on probation,
/// and a man in good standing before the spring is only put on probation.
#[test]
fn the_university_suspends_a_man_on_probation_after_a_bad_spring() {
    let spring = |gpa: f32, cum: f32| Term {
        season: 2025,
        kind: TermKind::Spring,
        gpa,
        took: 15,
        passed: 12,
        year: 24,
        total: 54,
        first: 1,
        short: 0,
        cum,
        tried: 54,
        sits: 0,
        nine: 0,
        nine_back: false,
    };
    // 39 hours at 1.80 before, a 1.40 spring: 1.69 on 54.
    assert!(grades::suspended(&spring(1.4, 1.69)));
    // A 2.3 spring after the same fall: still under 2.0, on probation.
    assert!(!grades::suspended(&spring(2.3, 1.94)));
    // In good standing (2.20) before a 1.40 spring: on probation now.
    assert!(!grades::suspended(&spring(1.4, 1.98)));
    // A record that starts with this spring has no standing before it.
    assert!(!grades::suspended(&Term { tried: 15, ..spring(1.4, 1.4) }));
}

/// Real men rarely sit for grades twice at one school: a man his
/// university suspended, or one ruled out a second time, leaves his school
/// at fall camp, for a junior college or out of football; a first ruling
/// in good standing stays and sits.
#[test]
fn a_second_ruling_or_a_suspension_ends_his_time_at_his_school() {
    let mut w = seat("college");
    let s = w.year - 1;
    let first = fill(&mut w, 10, 2, 2.4);
    let again = fill(&mut w, 10, 2, 2.4);
    let gone = fill(&mut w, 10, 2, 1.6);
    let record = |short: u8, cum: f32, sits: u8| Term {
        season: s as i16,
        kind: TermKind::Spring,
        gpa: 1.5,
        took: 15,
        passed: 3,
        year: 15,
        total: 42,
        first: 1,
        short,
        cum,
        tried: 54,
        sits,
        nine: 0,
        nine_back: false,
    };
    let j = w.people[first[0]].college;
    for (v, t) in [(&first, record(SHORT_TERM, 2.4, 0)), (&again, record(SHORT_TERM, 2.4, 1))] {
        for &i in v.iter() {
            w.people[i].cal.term = Some(t);
            w.people[i].cal.spring_ineligible = true;
        }
    }
    for &i in &gone {
        w.people[i].cal.term = Some(record(SHORT_TERM | SHORT_SUSPENDED, 1.6, 0));
        w.people[i].cal.spring_ineligible = true;
    }
    let (juco, done) = grades::ruled_out(&mut w);
    assert_eq!((juco + done) as usize, again.len() + gone.len());
    for &i in &first {
        let p = &w.people[i];
        assert!(p.stage == Stage::College && p.college == j && p.cal.spring_ineligible, "a first ruling sits");
        assert_eq!(p.cal.term.map(|t| t.sits), Some(1));
    }
    for &i in again.iter().chain(&gone) {
        let p = &w.people[i];
        let at_juco = p.stage == Stage::College
            && p.college.is_some_and(|c| w.programs[c].division == crate::world::data::Division::JUCO);
        assert!(at_juco || p.stage == Stage::Done, "{:?} {:?}", p.stage, p.college);
        assert!(p.notes.iter().any(|n| n.contains("for grades and")), "{:?}", p.notes);
        // At a junior college he plays his first fall on a 1.75 or better.
        if at_juco {
            assert_eq!(p.cal.spring_ineligible, p.cal.term.is_some_and(|t| t.cum < 1.75));
        }
        assert!(!w.programs[j.unwrap()].roster.contains(&i));
    }
}

/// A senior short of the NCAA's line to sign (2026-12-22, from a five-star
/// in 20 starting at a junior college or nowhere, real 3 of 740): the line
/// reads his test as well as his grades, the more Division I schools want
/// him the harder he is worked with, and a term's work moves him at most a
/// term's worth.
#[test]
fn a_wanted_senior_is_worked_with_to_the_ncaas_line() {
    use crate::rng::Rng;
    use crate::world::recruiting::{self as rec, Eligibility};
    // The line is the least GPA that signs with the test he has.
    for test in [None, Some(700), Some(980), Some(1050), Some(1200)] {
        for class in [2014, 2020, 2021] {
            let line = rec::line_to_sign(test, class);
            let signs = |gpa: f64| {
                rec::ncaa_tier(Division::FBS, rec::eligibility_gpa(gpa, test, class)) != Eligibility::NonQualifier
            };
            assert!(signs(line + 1e-9) && !signs(line - 0.01), "{test:?} in {class}: {line}");
        }
    }
    // Pursuit counts Division I schools, each once.
    let mut w = seat("college");
    let i = 0;
    let d1: Vec<usize> = (0..w.programs.len())
        .filter(|&j| matches!(w.programs[j].division, Division::FBS | Division::FCS))
        .take(20)
        .collect();
    let d3 = w.programs.iter().position(|p| p.division == Division::D3).expect("a Division III school");
    let today = w.today;
    let read = |w: &mut World, offers: Vec<usize>, early: Vec<usize>| {
        let c = &mut w.people[i].cal;
        c.commit = None;
        c.offers = offers;
        c.early_offers = early.into_iter().map(|j| (j, today)).collect();
        rec::pursued(&w.programs, &w.people[i])
    };
    assert_eq!(read(&mut w, vec![d3], vec![]), 0.0);
    let one = read(&mut w, vec![d1[0]], vec![d1[0]]);
    let all = read(&mut w, d1.clone(), vec![]);
    assert!(one > 0.0 && one < 0.2 && all > 0.8, "{one} and {all}");
    // A term's work: over the line within reach, part of the way further
    // off, never for a man who needs none.
    let mut rng = Rng::new(7u32);
    let up = rec::term_of_work(1.9, 2.0, 1.0, &mut rng).expect("within reach");
    assert!((2.0..=2.05).contains(&up), "{up}");
    let up = rec::term_of_work(1.6, 2.0, 1.0, &mut rng).expect("part of the way");
    assert!(up > 1.6 && up <= 1.6 + rec::TERM_LIFT, "{up}");
    assert_eq!(rec::term_of_work(2.4, 2.0, 1.0, &mut rng), None);
    assert_eq!(rec::term_of_work(1.9, 2.0, 0.0, &mut rng), None);
}

/// His page lays his record out for his head coach: the last term, his
/// transcript against the line, the year's hours, his pace and where it
/// leaves him, each a worry only when his record says so.
#[test]
fn a_players_page_lays_out_his_term_grades() {
    let mut w = seat("college");
    let season = grades::academic_season(&w);
    let men = fill(&mut w, 3, 2, 3.1);
    let line = |w: &World, i: usize, what: &str| {
        grades::sheet(w, &w.people[i]).into_iter().find(|l| l.what == what).map(|l| (l.words, l.ok))
    };
    // A good fall term.
    let a = men[0];
    w.people[a].cal.term = Some(good(season));
    let words = format!("Fall {season}: a 3.20 GPA, 12 of 12 hours passed");
    assert_eq!(line(&w, a, "Last term"), Some((words, Some(true))));
    assert_eq!(line(&w, a, "Transcript"), Some(("A 3.20 GPA; he needs 1.9 by next fall".into(), Some(true))));
    // The year isn't over: short of 18 is no worry yet.
    let year = "12 of the 18 hours he has to pass over the fall and spring";
    assert_eq!(line(&w, a, "This year"), Some((year.into(), None)));
    // Neither is a pace another load like his fall's brings home.
    w.people[a].cal.term = Some(Term { total: 37, ..good(season) });
    assert_eq!(line(&w, a, "Toward his degree").map(|x| x.1), Some(None));
    w.people[a].cal.term = Some(Term { total: 30, ..good(season) });
    assert_eq!(line(&w, a, "Toward his degree").map(|x| x.1), Some(Some(false)));
    w.people[a].cal.term = Some(good(season));
    assert_eq!(line(&w, a, "Where it leaves him"), Some(("Nothing stands against him".into(), Some(true))));
    // A bad spring: a class failed, short of the year's hours and his pace.
    let b = men[1];
    let bad = Term { kind: TermKind::Spring, gpa: 1.4, passed: 3, year: 15, total: 27, cum: 1.7, ..good(season) };
    w.people[b].cal.term = Some(bad);
    let (words, ok) = line(&w, b, "Last term").unwrap();
    assert_eq!(
        (words, ok),
        (format!("Spring {}: a 1.40 GPA, 3 of 12 hours passed, 3 classes failed", season + 1), Some(false))
    );
    for what in ["Transcript", "This year", "Toward his degree", "Where it leaves him"] {
        assert_eq!(line(&w, b, what).map(|x| x.1), Some(Some(false)), "{what}");
    }
    // No term yet, and a pro has no school.
    assert_eq!(line(&w, men[2], "Last term"), Some(("No college term finished yet".into(), None)));
    w.people[men[2]].stage = Stage::Pro;
    assert!(grades::sheet(&w, &w.people[men[2]]).is_empty());
}
