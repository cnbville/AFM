//! The grade against the tested formula's own answers
//! (`data/draft_grade/golden.json`, written by the reference in Python the
//! weights were learned with): 39 men, 1,058 pairs who met in duels and 480
//! dropbacks of 12 passers, every number to the sixth decimal.

use super::duels::{self, Dropback, Pair};
use super::formula::{
    Award, Evidence, M, NEVER_PLAYED, SEASONS, Season, TESTS, Table, grade, position_named, price_on,
};
use serde_json::Value;

const GOLDEN: &str = include_str!("../../../data/draft_grade/golden.json");
const FIRST: &str = include_str!("../../../data/draft_grade/first_golden.json");
/// The answers were solved until nothing moved by this.
const CLOSE: f64 = 1e-11;

fn num(v: &Value) -> f64 {
    v.as_f64().expect("a number")
}

fn list(v: &Value) -> &Vec<Value> {
    v.as_array().expect("a list")
}

/// A golden man's card. He also carries measures no table reads.
fn card(man: &Value) -> Evidence {
    let pos = position_named(man["position"].as_str().unwrap()).expect("a position");
    let mut e = Evidence::blank(pos, num(&man["age"]));
    for (name, seasons) in man["measures"].as_object().unwrap() {
        let Some(m) = M::by_name(name) else { continue };
        let mut s = [[0.0; 2]; SEASONS];
        for (to, from) in s.iter_mut().zip(list(seasons)) {
            *to = [num(&from[0]), num(&from[1])];
        }
        e.measures.push((m, s));
    }
    for (to, from) in e.seasons.iter_mut().zip(list(&man["seasons"])) {
        *to = Season { snaps: num(&from[0]), team: num(&from[1]), schedule: num(&from[2]), below: num(&from[3]) };
    }
    for (k, v) in man["tests"].as_object().unwrap() {
        if let Some(i) = TESTS.iter().position(|t| t == k) {
            e.tests[i] = v.as_f64();
        }
    }
    for a in man["awards"].as_array().into_iter().flatten() {
        let kind = if a[1] == "Heisman" { Award::Heisman } else { Award::Other };
        e.awards.push((num(&a[0]) as u8, kind));
    }
    e
}

fn men(text: &str, table: &Table) -> f64 {
    let gold: Value = serde_json::from_str(text).unwrap();
    let mut worst: f64 = 0.0;
    for man in list(&gold["men"]) {
        let g = grade(&card(man), table).expect("a grade");
        let right = &man["right"];
        let p = g.parts;
        let parts = &right["parts"];
        for (mine, his) in [
            (g.grade, &right["grade"]),
            (g.seen, &right["seen"]),
            (g.unsure, &right["unsure"]),
            (p.film, &parts["film"]),
            (p.stats, &parts["stats"]),
            (p.tests, &parts["tests"]),
            (p.level, &parts["level"]),
            (p.playing, &parts["playing time"]),
            (p.age, &parts["age"]),
            (p.awards, &parts["awards"]),
        ] {
            worst = worst.max((mine - num(his)).abs());
        }
    }
    worst
}

#[test]
fn every_man_grades_as_the_tested_formula_says() {
    let worst = men(GOLDEN, Table::film());
    assert!(worst < 1e-6, "the grade is off by {worst:.2e}");
    let worst = men(FIRST, Table::book());
    assert!(worst < 1e-6, "the second table's grade is off by {worst:.2e}");
}

#[test]
fn duels_give_the_tested_edges() {
    let gold: Value = serde_json::from_str(GOLDEN).unwrap();
    let mut met = 0;
    for d in list(&gold["duels"]) {
        let pairs: Vec<Pair> = list(&d["pairs"])
            .iter()
            .map(|p| Pair { a: num(&p[0]) as u32, b: num(&p[1]) as u32, n: num(&p[2]), sum: num(&p[3]) })
            .collect();
        met += pairs.len();
        let level = |k: &str| -> Vec<u8> { list(&d[k]).iter().map(|v| num(v) as u8).collect() };
        let (la, lb) = (level("level_a"), level("level_b"));
        let pull = [num(&d["pull"][0]), num(&d["pull"][1])];
        let s = if d["kind"] == "blocks" {
            duels::blocks(&pairs, pull, &la, &lb, CLOSE)
        } else {
            duels::yards(&pairs, pull, &la, &lb, CLOSE)
        };
        let mut worst = (s.m - num(&d["m"])).abs();
        for (mine, right) in [(&s.a, &d["right_a"]), (&s.b, &d["right_b"])] {
            for (e, r) in mine.iter().zip(list(right)) {
                for (x, y) in [e.edge, e.known, e.middle].into_iter().zip(list(r)) {
                    worst = worst.max((x - num(y)).abs());
                }
            }
        }
        assert!(worst < 1e-6, "{} are off by {worst:.2e}", d["kind"]);
    }
    assert_eq!(met, 1058);
}

#[test]
fn a_passers_own_pressures_leave_his_line_out() {
    let gold: Value = serde_json::from_str(GOLDEN).unwrap();
    let q = &gold["pressures"];
    let m = num(&q["m"]);
    let drops: Vec<Dropback> = list(&q["dropbacks"])
        .iter()
        .map(|d| Dropback {
            passer: num(&d[0]) as u32,
            pressured: num(&d[1]) > 0.5,
            free: list(&d[2]).iter().map(|x| duels::comes_free(m, num(&x[0]), num(&x[1]))).sum(),
        })
        .collect();
    assert_eq!(drops.len(), 480);
    let passers = drops.iter().map(|d| d.passer).max().unwrap() as usize + 1;
    let (slope, own) = duels::own_pressures(&drops, passers);
    let mut worst = (slope - num(&q["slope"])).abs();
    for r in list(&q["right"]) {
        let mine = own[num(&r[0]) as usize];
        worst = worst.max((mine[0] - num(&r[1])).abs()).max((mine[1] - num(&r[2])).abs());
    }
    assert!(worst < 1e-6, "own pressures are off by {worst:.2e}");
}

/// The price's three parts: above the curve, on it and below it.
#[test]
fn a_better_grade_never_goes_later() {
    let curve = [[70.0, 1.0], [68.0, 2.0], [66.0, 3.0], [64.0, 3.5], [60.0, 5.0]];
    assert_eq!(price_on(&curve, 70.0), Some(1.0));
    assert_eq!(price_on(&curve, 69.0), Some(1.5));
    // Three places down the curve falls 2.5 over 6 points of grade.
    let up = 1.0 - 2.0 * (2.5 / 3.0 / 2.0);
    assert!((price_on(&curve, 72.0).unwrap() - up).abs() < 1e-12);
    assert!((price_on(&curve, 58.0).unwrap() - 5.2).abs() < 1e-12);
    assert_eq!(price_on(&[], 60.0), None);
}

/// A man who never played is still read at his school's level: a Division III
/// bench is nowhere near the draft, and no snap is added to his record.
#[test]
fn a_man_who_never_played_comes_from_his_school() {
    use crate::positions::Position::*;
    for table in [Table::film(), Table::book()] {
        for pos in [QB, RB, WR, TE, OT, IOL, EDGE, DT, LB, CB, S] {
            let mut man = Evidence::blank(pos, 22.0);
            man.seasons[0] = Season { snaps: NEVER_PLAYED, team: 0.0, schedule: 0.0, below: 0.0 };
            let fbs = grade(&man, table).unwrap();
            man.seasons[0] = Season { snaps: NEVER_PLAYED, team: -41.0, schedule: -40.0, below: 1.0 };
            let small = grade(&man, table).unwrap();
            assert!(small.grade < fbs.grade - 4.0, "{pos:?}: {} and {}", small.grade, fbs.grade);
            assert_eq!(small.parts.playing, fbs.parts.playing);
            assert!(small.grade < 52.0, "{pos:?}: {}", small.grade);
        }
    }
}
