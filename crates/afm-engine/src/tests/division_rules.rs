//! Each division's own academic and eligibility rules (thread "Fix
//! small-college grades and eligibility"): who a school admits, what
//! progress it asks, football's 9-hour rule, the games a redshirt may play,
//! and a signee's final transcript.

use super::legacy::seat;
use crate::world::data::Division;
use crate::world::eligibility::{every_year_counts, five_in_five, free_games, seasons_allowed, sure_to_count};
use crate::world::folk::offfield;
use crate::world::grades::{self, SHORT_GPA, SHORT_YEAR, Term, TermKind};
use crate::world::program::Admit;
use crate::world::progress;
use crate::world::qualify::certify;
use crate::world::recruiting::{self, Eligibility};
use crate::world::{Stage, World};

const ALL: [Division; 6] = [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO];

/// `n` boys of a new class at a program, in their `year`th year in school,
/// each with a GPA of `gpa`.
fn at(w: &mut World, j: usize, n: usize, year: i32, gpa: f64) -> Vec<usize> {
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
        q.cal.graduated = false;
        w.programs[j].roster.push(i);
    }
    new
}

fn term(season: i32, kind: TermKind, passed: u8, year: u8, total: u16, cum: f32) -> Term {
    Term {
        season: season as i16,
        kind,
        gpa: 2.6,
        took: 15,
        passed,
        year,
        total,
        first: 1,
        short: 0,
        cum,
        tried: total,
        sits: 0,
        nine: 0,
        nine_back: false,
    }
}

/// Division III's schools and the NAIA's have admissions of their own, so a
/// boy no Division I school may sign isn't waved through below it.
#[test]
fn every_small_college_reads_a_transcript() {
    let mut w = World::empty(crate::world::WorldOptions {
        scale: 0.001,
        history_years: 0,
        start_year: 2026,
        ..Default::default()
    });
    let find = |w: &World, n: &str| w.programs.iter().position(|p| p.real_name == n).unwrap_or_else(|| panic!("{n}"));
    let (mit, mount, naia) = (
        find(&w, "MIT"),
        find(&w, "Mount Union"),
        w.programs.iter().position(|p| p.division == Division::NAIA).unwrap(),
    );
    assert_eq!(w.programs[mit].admits(3.8), Admit::Clean);
    assert_eq!(w.programs[mit].admits(3.2), Admit::Special);
    assert_eq!(w.programs[mount].admits(2.6), Admit::Clean);
    assert_eq!(w.programs[mount].admits(2.2), Admit::Special);
    assert_eq!(w.programs[mount].admits(1.9), Admit::No);
    assert_eq!(w.programs[naia].admits(2.0), Admit::Clean);
    assert_eq!(w.programs[naia].admits(1.9), Admit::No);
    for p in &w.programs {
        match p.division {
            Division::D3 => assert!(p.admissions_bar >= 2.5 && p.admits(1.99) == Admit::No, "{}", p.real_name),
            // A junior college takes anyone.
            Division::JUCO => assert_eq!(p.admits(1.0), Admit::Clean, "{}", p.real_name),
            _ => {}
        }
    }
    // A file from before the bars gets them, and a second load changes
    // nothing.
    let was: Vec<(f64, u32)> = w.programs.iter().map(|p| (p.admissions_bar, p.special_admits)).collect();
    let reach: Vec<[f64; 51]> = w.programs.iter().map(|p| p.footprint).collect();
    for p in w.programs.iter_mut().filter(|p| matches!(p.division, Division::D3 | Division::NAIA)) {
        (p.admissions_bar, p.special_admits) = (0.0, 0);
    }
    for _ in 0..2 {
        crate::world::program::admissions_after_load(&mut w);
        assert!(w.programs.iter().zip(&was).all(|(p, b)| (p.admissions_bar, p.special_admits) == *b));
    }
    assert!(w.programs[mit].footprint.iter().sum::<f64>() >= reach[mit].iter().sum::<f64>() - 1e-9);
}

/// The hours and the GPA each division asks in its own words, by year.
#[test]
fn each_division_judges_progress_by_its_own_rules() {
    use progress::line_after;
    let mut w = seat("college");
    let s = 2024;
    let fbs = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    let men = at(&mut w, fbs, 1, 2, 2.6);
    let p = &w.people[men[0]];
    let read = |t: &Term, d, season| grades::verdict(p, t, d, season, true, false);
    // 15 hours over the year: Division I sits him, Division II only until
    // 2025, when the 18 went, if summer school brings him to 24.
    let fifteen = term(s, TermKind::Spring, 9, 15, 54, 2.6);
    assert_ne!(read(&fifteen, Division::FBS, s) & SHORT_YEAR, 0);
    assert_ne!(read(&fifteen, Division::D2, 2023) & SHORT_YEAR, 0);
    assert_eq!(read(&fifteen, Division::D2, s) & SHORT_YEAR, 0);
    assert_eq!(read(&fifteen, Division::D3, s), 0, "Division III asks good standing alone");
    // A 1.9 transcript after two years: enough in Division I, not in
    // Division II since its own package or the NAIA.
    let low = term(s, TermKind::Spring, 15, 30, 60, 1.92);
    assert_eq!(read(&low, Division::FBS, s) & SHORT_GPA, 0);
    for d in [Division::D2, Division::NAIA, Division::D3] {
        assert_ne!(read(&low, d, s) & SHORT_GPA, 0, "{d:?}");
    }
    assert_eq!((line_after(Division::D2, 2012, 1), line_after(Division::D2, 2020, 1)), (1.8, 2.0));
    assert_eq!((line_after(Division::NAIA, 2015, 1), line_after(Division::NAIA, 2023, 1)), (0.0, 2.0));
}

/// Football's 9-hour rule: 7 hours in the fall keep him eligible but cost
/// him the first four games of next season, in Division I only.
#[test]
fn under_nine_hours_costs_the_first_four_games() {
    let mut w = seat("college");
    let y = w.year;
    let of = |w: &World, d| w.programs.iter().position(|p| p.division == d).unwrap();
    let (fbs, d2) = (of(&w, Division::FBS), of(&w, Division::D2));
    let mut men = at(&mut w, fbs, 3, 2, 2.6);
    men.extend(at(&mut w, d2, 1, 2, 2.6));
    for (k, &i) in men.iter().enumerate() {
        let passed = [7u8, 9, 3, 7][k];
        w.people[i].cal.term = Some(term(y, TermKind::Fall, passed, passed, 27 + passed as u16, 2.4));
    }
    let playing = vec![false; w.programs.len()];
    grades::fall_check(&mut w, &playing);
    let nine = |w: &World, k: usize| w.people[men[k]].cal.term.unwrap().nine;
    let out = |w: &World, k: usize| w.people[men[k]].cal.fall_ineligible;
    assert_eq!([nine(&w, 0), nine(&w, 1), nine(&w, 2), nine(&w, 3)], [4, 0, 4, 0]);
    // Division II asks the 9 for the spring itself.
    assert_eq!([out(&w, 0), out(&w, 1), out(&w, 2), out(&w, 3)], [false, false, true, true]);
    // The next season starts: he owes the games once.
    w.year += 1;
    grades::nine_hour_games(&mut w);
    let owes = |w: &World, k: usize| offfield::owed(w, w.people[men[k]].player.id).map_or(0, |o| o.ruled);
    assert_eq!([owes(&w, 0), owes(&w, 1), owes(&w, 3)], [4, 0, 0]);
    assert_eq!(nine(&w, 0), 0);
    grades::nine_hour_games(&mut w);
    assert_eq!(owes(&w, 0), 4);
}

/// The games a redshirt may play and the seasons that count, by division
/// and year.
#[test]
fn redshirts_follow_the_division() {
    let (d1, d2, d3, naia) = (Division::FBS, Division::D2, Division::D3, Division::NAIA);
    let free = |d, y| (free_games(y, d, true), free_games(y, d, false));
    assert_eq!([free(d1, 2017), free(d1, 2018), free(d1, 2025), free(d1, 2026)], [(0, 0), (4, 4), (4, 4), (0, 0)]);
    assert_eq!([free(d2, 2022), free(d2, 2024), free(d2, 2025), free(d2, 2026)], [(0, 0), (3, 0), (4, 0), (0, 0)]);
    assert_eq!(
        [free(naia, 2020), free(naia, 2021), free(naia, 2026), free(naia, 2027)],
        [(0, 0), (2, 2), (2, 2), (0, 0)]
    );
    assert!((1996..2040).all(|y| free(d3, y) == (0, 0) && free(Division::JUCO, y) == (0, 0)));
    // Division III counts every year since 2004 but never gives a fifth.
    assert!(!every_year_counts(2003, d3) && every_year_counts(2004, d3) && !five_in_five(2030, d3));
    assert_eq!([seasons_allowed(2026, d3), seasons_allowed(2026, d2), seasons_allowed(2025, d2)], [4, 5, 4]);
    assert_eq!([seasons_allowed(2025, naia), seasons_allowed(2026, naia), seasons_allowed(2027, naia)], [4, 5, 5]);
    assert!(five_in_five(2027, naia) && !five_in_five(2026, naia));
    for d in ALL {
        assert!((1996..2040).all(|y| !five_in_five(y, d) || every_year_counts(y, d) && free(d, y) == (0, 0)), "{d:?}");
    }
    // A freshman with his redshirt to use: his season is sure to count in
    // Division III, not in Division II.
    let mut w = seat("college");
    let men = at(&mut w, 0, 1, 1, 3.0);
    let p = &w.people[men[0]];
    assert!(sure_to_count(p, d3, 2015) && !sure_to_count(p, d2, 2015));
}

/// A senior's average holds from signing day to his final transcript, which
/// grades the one term he has left; a junior's still moves with his year.
#[test]
fn a_senior_keeps_the_average_he_signed_with() {
    let mut w = seat("college");
    let season = w.year;
    // The seat's world holds no high schoolers: forty men stand in, half of
    // them seniors and half juniors.
    let men = at(&mut w, 0, 40, 1, 2.6);
    for (k, &i) in men.iter().enumerate() {
        let p = &mut w.people[i];
        (p.stage, p.college) = (Stage::HighSchool, None);
        p.class_of = season + 1 + i32::from(k >= 20);
    }
    let had: Vec<(usize, f64)> = men.iter().map(|&i| (i, w.people[i].bg.gpa)).collect();
    let (seniors, juniors) = had.split_at(20);
    w.life_events();
    let moved = |men: &[(usize, f64)]| men.iter().filter(|x| w.people[x.0].bg.gpa != x.1).count();
    assert_eq!(moved(seniors), 0);
    assert!(moved(juniors) > juniors.len() / 2);
}

/// The staffs that offered him work at a junior's core courses before his
/// senior year: a boy ten schools offered comes to it nearer the line, one
/// nobody has offered doesn't, and the class behind them waits its turn.
#[test]
fn staffs_work_at_a_juniors_grades_from_their_first_offer() {
    let mut w = seat("college");
    let class = w.year + 2;
    let men = at(&mut w, 0, 60, 1, 1.8);
    let d1: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).take(10).collect();
    for (k, &i) in men.iter().enumerate() {
        let p = &mut w.people[i];
        (p.stage, p.college, p.bg.gpa) = (Stage::HighSchool, None, 1.8);
        p.class_of = class + i32::from(k >= 40);
        p.cal.offers = Vec::new();
        p.cal.commit = None;
        p.cal.early_offers =
            if !(20..40).contains(&k) { d1.iter().map(|&j| (j, w.today)).collect() } else { Vec::new() };
    }
    recruiting::work_ahead(&mut w, class);
    let up = |men: &[usize]| men.iter().filter(|&&i| w.people[i].bg.gpa > 1.8).count();
    assert!(up(&men[..20]) >= 10, "{} of 20", up(&men[..20]));
    assert_eq!([up(&men[20..40]), up(&men[40..])], [0, 0]);
    assert!(men.iter().all(|&i| w.people[i].bg.gpa <= 1.8 + recruiting::TERM_LIFT));
}

/// A signee can fail to qualify now: hardly ever a good student, often one
/// near the line, never at a level that certifies nobody.
#[test]
fn a_final_transcript_can_change_a_signees_standing() {
    let mut w = seat("college");
    let men = at(&mut w, 0, 400, 1, 3.2);
    let share = |w: &mut World, gpa: f64, d: Division, tier: Eligibility| {
        for &i in &men {
            w.people[i].bg.gpa = gpa;
            w.people[i].cal.test_score = None;
        }
        let n = men.iter().filter(|&&i| certify(&w.people[i], d, 0.5, 0, 2030, 9).tier == tier).count();
        n as f64 / men.len() as f64
    };
    let good = share(&mut w, 3.2, Division::FBS, Eligibility::NonQualifier);
    let near = share(&mut w, 2.05, Division::FBS, Eligibility::NonQualifier);
    assert!(good < 0.02, "{good} of the good students missed");
    assert!(near > good && near < 0.5, "{near} near the line");
    let slips = share(&mut w, 2.33, Division::FBS, Eligibility::AcademicRedshirt);
    assert!(slips > 0.02, "a man just over 2.3 can slip under it: {slips}");
    // The same transcript twice says the same.
    let i = men[0];
    assert_eq!(
        certify(&w.people[i], Division::FBS, 0.5, 0, 2030, 9),
        certify(&w.people[i], Division::FBS, 0.5, 0, 2030, 9)
    );
    // The staffs that want him get him there: everybody's man just over the
    // line he signed on rarely misses, a man nobody works with often does.
    let misses = |w: &mut World, pursued: f64| {
        for &i in &men {
            w.people[i].bg.gpa = 2.03;
        }
        let out =
            |i: &&usize| certify(&w.people[**i], Division::FBS, pursued, 0, 2030, 9).tier == Eligibility::NonQualifier;
        men.iter().filter(out).count() as f64 / men.len() as f64
    };
    let (chased, alone) = (misses(&mut w, 1.0), misses(&mut w, 0.0));
    assert!(chased < 0.06 && alone > 2.0 * chased, "{chased} pursued, {alone} on his own");
}
