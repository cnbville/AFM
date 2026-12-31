//! College third downs: the real college table counts a scramble as the
//! called pass it was, and linebackers who are sure of a pass drop before
//! they read the run. High school coaches throw less than college ones.

use crate::game::flow::{PracticeSnap, practice_film};
use crate::game::roster::{GameTeam, OffScheme};
use crate::game::scrimmage::{Drill, pass_sure};
use crate::game::sim::Frame;
use crate::game::synthetic::synthetic_team;
use crate::game::tables::{Book, real_pass_rate};
use crate::player::Level;
use crate::positions::Position;

const LINE: f64 = 35.0;

/// Tied, first quarter: the share of called passes at each distance.
fn rate(down: u8, togo: f64, book: Book) -> f64 {
    real_pass_rate(down, togo, 0, 1, 1200.0, book)
}

/// A college coach calls the pass on third and long as often as real ones
/// do, the passer's scrambles counted with the passes they started as. A high
/// school coach throws less than a college one on every down (high school
/// sacks lane: real ones on 36% of plays, and on the college table alone they
/// threw a third too often and were sacked for it).
#[test]
fn a_scramble_was_a_called_pass_in_college_too() {
    let [col, hs] = [Book::College, Book::School].map(|b| [2.0, 3.0, 5.0, 8.0, 12.0].map(|g| rate(3, g, b)));
    println!("third down, college {col:.2?}, high school {hs:.2?}");
    assert!(col[3] > 0.86 && hs[3] < 0.83, "third and 8 is a throw: {:.2}, {:.2}", col[3], hs[3]);
    assert!(col[1] > col[0] + 0.1, "third and 3 is thrown more than third and 2");
    for down in 1..=3 {
        for togo in [1.0, 3.0, 6.0, 10.0, 15.0] {
            let [col, hs] = [Book::College, Book::School].map(|b| rate(down, togo, b));
            assert!(hs < col - 0.01, "down {down} and {togo}: high school {hs:.2}, college {col:.2}");
        }
    }
    let first = [Book::College, Book::School].map(|b| rate(1, 10.0, b));
    assert!(first[1] > first[0] - 0.13, "a lean, not another game: {first:.2?}");
}

/// Runs called on this down, with their frames: the yards a run, and how
/// far off the line the middle linebackers are 0.8 seconds in.
fn runs(teams: &[(GameTeam, GameTeam)], down: u8, togo: f64) -> (f64, f64) {
    let snap =
        PracticeSnap { down, togo, yardline_100: 100.0 - LINE, half_left: 1200.0, run: Some(true), drill: Drill::Team };
    let (mut n, mut yards, mut seen, mut deep) = (0.0, 0.0, 0.0, 0.0);
    for (k, (off, def)) in teams.iter().enumerate() {
        let (stats, film) = practice_film(off, def, Level::FBS, &vec![snap; 250], 40 + k as u64, true);
        for (play, frames) in stats.plays.iter().zip(film) {
            let Some(frames) = frames.filter(|_| !play.nullified) else { continue };
            n += 1.0;
            yards += play.yards;
            let Some(f): Option<&Frame> = frames.iter().find(|f| f.t >= 0.8) else { continue };
            for p in f.players.iter() {
                let lb = def.players.iter().any(|x| x.id == p.0 && x.position == Position::LB);
                if lb {
                    seen += 1.0;
                    deep += f64::from(p.1) - LINE;
                }
            }
        }
    }
    (yards / n, deep / seen)
}

/// On third and 8 the linebackers are on their way into coverage when the
/// ball is handed off, so the run finds more room than on first and ten
/// (FBS backs 2022-25, the same teams compared: 1.3 yards more).
#[test]
fn a_run_on_third_and_long_finds_them_dropping() {
    assert_eq!(pass_sure(rate(1, 10.0, Book::College)), 0.0);
    assert!(pass_sure(rate(3, 8.0, Book::College)) > 0.8);
    let team = |name, seed| synthetic_team(name, Level::FBS, 0.0, OffScheme::SpreadOption, seed);
    let teams: Vec<_> = (0..8).map(|k| (team("A", 11 + k), team("B", 91 + k))).collect();
    let [first, third] = [(1, 10.0), (3, 8.0)].map(|(d, g)| runs(&teams, d, g));
    println!("first and ten {first:.2?}, third and 8 {third:.2?}: yards a run, linebackers' depth");
    assert!(third.1 > first.1 + 0.7, "they drop first: {:.2} and {:.2} yards deep", third.1, first.1);
    assert!(third.0 > first.0 + 0.3, "the run finds room: {:.2} and {:.2} yards", third.0, first.0);
}
