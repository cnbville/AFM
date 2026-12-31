//! A college staff weighs who is ahead of a man when it looks at where he
//! plays, and reads him at his real weight there (2026-12-30, standard
//! careers since 2026-12-31, `docs/trials/position-switches.md`).

use crate::athlete::{COLLEGE_CLASS, Eye, Line, better_position, pool_open, set_position, settle_room};
use crate::career::{CohortOptions, watch_cohort};
use crate::player::{Level, Player};
use crate::positions::{POSITION_COUNT, Position};

/// The FBS men of a national class in their second college year, as their
/// staff finds them in the world: the class sim never says what level a year
/// is played at.
fn fbs(open: bool) -> Vec<Player> {
    let opts = CohortOptions::new(40_000, "who is ahead");
    let mut men = Vec::new();
    watch_cohort(if open { opts.open() } else { opts }, &mut |l| {
        if l.level == Level::FBS && l.player.age == 19 {
            let mut p = l.player.clone();
            p.train.year.flags = p.train.year.flags & 31 | (Level::FBS as u8) << 5;
            men.push(p);
        }
    });
    men
}

/// Men at each spot, in the shares a college roster has them.
fn settle(men: &[Player], line: Option<&Line>) -> Vec<(usize, Position)> {
    let mut counts = [0u32; POSITION_COUNT];
    men.iter().for_each(|p| counts[p.position.index()] += 1);
    let men: Vec<&Player> = men.iter().collect();
    let open = |filled: &[f64; POSITION_COUNT]| pool_open(filled, None, COLLEGE_CLASS);
    settle_room(&men, &counts, Eye::coach(10.0).staff(1), (0.003, 0.045), open, |_| 2, line)
}

#[test]
fn the_men_who_dont_play_are_the_ones_who_move() {
    for open in [true, false] {
        men_behind_move(open);
    }
}

fn men_behind_move(open: bool) {
    let men: Vec<Player> = fbs(open).into_iter().filter(|p| !p.position.is_specialist()).take(100).collect();
    let left = vec![2.0; men.len()];
    let starters = Position::ALL.map(|q| crate::game::roster::starters(q) as f64);
    let line = Line { starters, left: &left };
    // Where each man stands at his own spot, by the staff's own read.
    let place = |i: usize| {
        let read = |p: &Player| p.overall();
        let ahead = men.iter().filter(|q| q.position == men[i].position && read(q) > read(&men[i])).count();
        ahead as f64 / starters[men[i].position.index()]
    };
    let (on_fit, weighed) = (settle(&men, None), settle(&men, Some(&line)));
    assert!(weighed.len() > on_fit.len(), "{} moves with the line weighed, {} without", weighed.len(), on_fit.len());
    let behind = weighed.iter().filter(|m| place(m.0) >= 1.0).count();
    assert!(3 * behind >= 2 * weighed.len(), "{behind} of {} moves are men who don't start", weighed.len());
}

#[test]
fn an_edge_rusher_does_not_become_a_receiver() {
    for open in [true, false] {
        let men: Vec<Player> = fbs(open).into_iter().filter(|p| p.position == Position::EDGE).collect();
        let eye = Eye::coach(10.0).staff(1);
        let went = men.iter().filter(|p| better_position(p, eye, 0.003) == Some(Position::WR)).count();
        println!("{went} of {}", men.len());
        assert!(300 * went <= men.len(), "{went} of {} edge rushers read as receivers", men.len());
    }
}

#[test]
fn a_moved_man_weighs_what_he_weighed() {
    for open in [true, false] {
        let mut p = fbs(open).into_iter().find(|p| p.position == Position::EDGE).unwrap();
        let before = p.body.weight;
        set_position(&mut p, Position::LB);
        assert_eq!(p.body.weight, before);
        assert_eq!(p.position, Position::LB);
    }
}

#[test]
fn a_boy_of_a_standard_career_takes_the_new_spots_weight() {
    let mut p = fbs(false).into_iter().find(|p| p.position == Position::EDGE).unwrap();
    p.train.year.flags &= 31;
    let before = p.body.weight;
    set_position(&mut p, Position::LB);
    assert!(p.body.weight < before, "{before} lb, then {}", p.body.weight);
}
