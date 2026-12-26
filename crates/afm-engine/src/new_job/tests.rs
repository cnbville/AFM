//! A move to a job that shares much is learned in a few years, one to a job
//! that shares nothing never is, and a standard career has none of it.

use super::*;
use crate::open_learning::FocusHistory;
use crate::player::{ProspectOptions, generate_prospect};
use crate::rng::Rng;

const FBS: Level = Level::FBS;

fn usual(pos: Position) -> Attributes {
    let mut out = Attributes::default();
    for a in Attr::ALL {
        out.set(a, typical(FBS, pos, a));
    }
    out
}

/// The part of what a usual man at `from` lacks at `to` that his first
/// years there close.
fn closed(from: Position, to: Position) -> f64 {
    let job = Move::new(from, to, FBS);
    let before = usual(from);
    let mut after = before;
    job.in_time(&mut after);
    let beside = job.beside(&before);
    let gap = |r: &Attributes| {
        Attr::ALL
            .into_iter()
            .filter(|&a| drilled(a) && taught_at(to, a) && !taught_at(from, a))
            .map(|a| (typical(FBS, to, a) + beside - r.get(a)).max(0.0))
            .sum::<f64>()
    };
    1.0 - gap(&after) / gap(&before)
}

#[test]
fn the_closer_the_job_the_faster_he_learns_it() {
    use Position::*;
    let [near, mid, far] = [closed(CB, S), closed(WR, CB), closed(WR, QB)];
    assert!(near > mid && mid > far, "{near:.2} {mid:.2} {far:.2}");
    assert!((0.6..0.9).contains(&mid), "a receiver at corner: {mid:.2}");
    assert!(far < 0.35, "a receiver at quarterback: {far:.2}");
}

#[test]
fn a_year_in_weeks_is_a_year() {
    let job = Move::new(Position::S, Position::LB, FBS);
    let (mut whole, mut weeks) = (usual(Position::S), usual(Position::S));
    job.learns(&mut whole, 1.0);
    for _ in 0..52 {
        job.learns(&mut weeks, 1.0 / 52.0);
    }
    for a in Attr::ALL {
        assert!((whole.get(a) - weeks.get(a)).abs() < 0.3, "{a:?}: {} {}", whole.get(a), weeks.get(a));
        assert!(whole.get(a) >= typical(FBS, Position::S, a) - 1e-3, "{a:?} fell");
    }
}

#[test]
fn he_is_new_for_three_years_and_only_in_an_open_career() {
    let mut p = generate_prospect(&mut Rng::new("new job"), ProspectOptions { id: Some(7), ..Default::default() });
    p.position_history = vec![(14, Position::WR), (19, Position::CB)];
    p.position = Position::CB;
    assert_eq!(learning(&p, FBS, 19), None, "a standard career");
    p.learning = Some(FocusHistory::default());
    let job = Move::new(Position::WR, Position::CB, FBS);
    assert_eq!(learning(&p, FBS, 19), Some((job, 3.0)));
    assert_eq!(learning(&p, FBS, 21), Some((job, 1.0)));
    assert_eq!(learning(&p, FBS, 22), None);
    p.position_history.truncate(1);
    assert_eq!(learning(&p, FBS, 19), None, "never moved");
}
