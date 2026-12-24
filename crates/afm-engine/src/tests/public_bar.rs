//! The public bar you set (missed features item 4): `Mine.expectation` lies
//! on the bar your seasons are judged by, for a while (`bar::lift`).

use super::legacy::seat;
use crate::world::bar::{PUBLIC_LIFT, PUBLIC_SEASONS, lift};

#[test]
fn a_raised_bar_holds_three_seasons_then_your_record_is_the_bar() {
    let mut w = seat("college");
    let you = w.career.as_ref().unwrap().coach;
    w.folk.mine.expectation = 0.5;
    for t in 1..=PUBLIC_SEASONS {
        assert!((lift(&w, you, t) - 0.5 * PUBLIC_LIFT).abs() < 1e-6, "season {t}");
    }
    assert_eq!(lift(&w, you, PUBLIC_SEASONS + 1), 0.0);
}

#[test]
fn a_lowered_bar_buys_only_the_first_season() {
    let mut w = seat("college");
    let you = w.career.as_ref().unwrap().coach;
    w.folk.mine.expectation = -0.15;
    assert!(lift(&w, you, 1) < 0.0, "the first review reads kinder");
    assert_eq!(lift(&w, you, 2), 0.0);
}

#[test]
fn nobody_else_carries_your_words() {
    let mut w = seat("college");
    let you = w.career.as_ref().unwrap().coach;
    let other = (0..w.coaches.len()).find(|&c| c != you).unwrap();
    assert_eq!(lift(&w, you, 1), 0.0, "no words, no bar");
    w.folk.mine.expectation = 1.0;
    assert_eq!(lift(&w, other, 1), 0.0);
}
