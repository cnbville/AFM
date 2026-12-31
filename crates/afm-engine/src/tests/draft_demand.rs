//! Draft boards read a man against the places clubs have to fill (thread
//! "Make draft boards value positions like real", 2026-12-22), not against
//! how many men his position sent into the draft.

use crate::career::{need, need_at};
use crate::league::{demand, demand_past, depth_slots, leave_chance, make_league, starter_lines};
use crate::level_rating::PositionAligner;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::Rng;
use crate::same::Same;
use crate::world::draft_scale::{DraftScale, franchise_chance, position_value, worth};

/// Even shares over the eleven positions, one of them moved.
fn shares(moved: Position, times: f64) -> [f64; POSITION_COUNT] {
    let v = Position::ALL.map(|p| if p.is_specialist() { 0.0 } else { 1.0 } * if p == moved { times } else { 1.0 });
    let all: f64 = v.iter().sum();
    v.map(|x| x / all)
}

/// A class with the same number of men at every position, some positions
/// graded higher and wider than others.
fn class() -> Vec<(Position, f64)> {
    let mut rng = Rng::new("draft-demand");
    let mut out = Vec::new();
    for (k, pos) in Position::ALL.into_iter().filter(|p| !p.is_specialist()).enumerate() {
        out.extend((0..200).map(|_| (pos, rng.normal(50.0 + k as f64, 6.0 + 0.3 * k as f64))));
    }
    out
}

fn picked(a: &PositionAligner, class: &[(Position, f64)], picks: usize, pos: Position) -> usize {
    let mut v: Vec<(f64, Position)> = class.iter().map(|&(p, x)| (a.align(p, x), p)).collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0));
    v.iter().take(picks).filter(|x| x.1 == pos).count()
}

#[test]
fn a_board_follows_the_places_clubs_have_to_fill() {
    let class = class();
    let (pos, picks) = (Position::LB, 257);
    let even = PositionAligner::by_demand(&class, &shares(pos, 1.0), picks);
    let more = PositionAligner::by_demand(&class, &shares(pos, 2.0), picks);
    let (n, m) = (picked(&even, &class, picks, pos), picked(&more, &class, picks, pos));
    assert!((20..=27).contains(&n), "even openings: {n} linebackers of 257");
    assert!((37..=48).contains(&m), "twice the openings: {m} linebackers of 257");
    // The men keep their order, past the ladder's ends too.
    let read: Vec<f64> = (0..200).map(|x| more.align(pos, 0.5 * x as f64)).collect();
    assert!(read.windows(2).all(|w| w[1] >= w[0]));
}

#[test]
fn a_board_spreads_its_best_as_the_class_does() {
    // Squeezed together, the best 32 would let a club's own opinion move men
    // further than real clubs' do.
    let class = class();
    let board = PositionAligner::by_demand(&class, &shares(Position::LB, 2.0), 257);
    let best = |mut v: Vec<f64>| {
        v.sort_by(|a, b| b.same_cmp(a));
        v
    };
    let own = best(class.iter().map(|c| c.1).collect());
    let read = best(class.iter().map(|&(p, x)| board.align(p, x)).collect());
    for rank in [1, 8, 32, 50, 128, 257] {
        let (a, b) = (read[rank - 1], own[rank - 1]);
        assert!((a - b).abs() < 0.4, "rank {rank}: {a:.1} on the board, {b:.1} in the class");
    }
}

#[test]
fn a_position_with_no_openings_on_file_keeps_its_own_line() {
    let class = class();
    let plain = PositionAligner::new(&class);
    let none = PositionAligner::by_demand(&class, &[0.0; POSITION_COUNT], 257);
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        assert_eq!(none.align(pos, 61.0), plain.align(pos, 61.0), "{pos}");
    }
}

#[test]
fn places_open_as_the_men_holding_them_age() {
    // The real rosters' rates: about one in five, two in five past the age
    // men at his position walk away.
    assert!((leave_chance(Position::LB, 25.0) - 0.19).abs() < 0.01);
    assert!(leave_chance(Position::LB, 33.0) > 0.38);
    assert!(leave_chance(Position::RB, 29.0) > leave_chance(Position::OT, 29.0) + 0.1);
    let mut league = make_league(&mut Rng::new("openings"));
    let share = demand(&league);
    assert!((share.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!(share[Position::LB.index()] > share[Position::OT.index()]);
    // An old room opens more places than a young one, and a place nobody
    // holds is open.
    let team = &mut league[0];
    let room = |team: &mut crate::league::Team, age| {
        team.depth[Position::LB.index()].iter_mut().for_each(|m| m.age = age);
        team.openings(Position::LB)
    };
    let (young, old) = (room(team, 24), room(team, 32));
    assert!(old > 1.7 * young, "{old} against {young}");
    team.depth[Position::LB.index()].clear();
    assert_eq!(team.openings(Position::LB), depth_slots(Position::LB).roster as f64);
}

/// A club's scouts who grade one position above the services don't put more of
/// its men on the board: they rank them on the club's own line (thread "Draft
/// NFL positions like real clubs", 2026-12-31).
#[test]
fn a_club_lines_its_own_grades_up() {
    let class = class();
    let (pos, picks) = (Position::OT, 257);
    let scale = DraftScale::on(&class, picks, picks, &shares(pos, 1.0));
    let own: Vec<(Position, f64)> = class.iter().map(|&(p, x)| (p, if p == pos { x + 6.0 } else { x })).collect();
    let services = picked(&scale.align, &own, picks, pos);
    let line = picked(&scale.lined_up(&own), &own, picks, pos);
    assert!(services > 50, "on the services' line: {services} tackles of 257");
    assert!((20..=27).contains(&line), "on its own: {line} tackles of 257");
}

/// A place that stands empty in April is no whole job for the draft while a
/// man who can hold it is on the market.
#[test]
fn free_men_fill_the_empty_places() {
    let mut league = make_league(&mut Rng::new("street"));
    let pos = Position::CB;
    for t in league.iter_mut() {
        t.depth[pos.index()].truncate(depth_slots(pos).roster - 2);
    }
    let share = |men: usize, rating: f64| demand_past(&league, &vec![(pos, rating, 27); men])[pos.index()];
    let none = demand(&league)[pos.index()];
    assert_eq!(share(0, 90.0), none);
    assert_eq!(share(200, 1.0), none, "men who can't hold the job fill nothing");
    let (some, all) = (share(20, 90.0), share(64, 90.0));
    assert!(all < some && some < none, "{all} {some} {none}");
    assert!((share(200, 90.0) - all).abs() < 1e-9, "a man past the last empty place fills nothing");
}

/// Fewer than half of real clubs keep a third quarterback on the 53, so his
/// place counts half when the draft asks what clubs have to fill: three whole
/// jobs a club lifted every quarterback in a class (thread "Draft fewer
/// first-round quarterbacks", 2026-12-28).
#[test]
fn a_third_quarterback_is_half_a_place_to_fill() {
    use crate::league::Member;
    let mut team = make_league(&mut Rng::new("third-passer")).remove(0);
    let mut open = |men: usize| {
        team.depth[Position::QB.index()] = vec![Member::background(75.0, 25); men];
        team.openings(Position::QB)
    };
    let leave = leave_chance(Position::QB, 25.0);
    assert!((open(0) - 2.47).abs() < 1e-9);
    assert!((open(2) - (0.47 + 2.0 * leave)).abs() < 1e-9);
    assert!((open(3) - 2.47 * leave).abs() < 1e-9);
    assert!((open(4) - open(3)).abs() < 1e-9, "a fourth is nobody's place");
}

/// A club with its quarterback still drafts a backup late, one a night.
#[test]
fn a_club_with_its_quarterback_still_drafts_a_backup_late() {
    use crate::career::{FRANCHISE_NEED, NEED_FLOOR, franchise_need_in_round};
    for round in 1..=7 {
        let need = franchise_need_in_round(round, 0);
        assert_eq!(need, if round <= 3 { FRANCHISE_NEED } else { NEED_FLOOR }, "round {round}");
        assert_eq!(franchise_need_in_round(round, 1), FRANCHISE_NEED);
    }
}

#[test]
fn the_weakest_of_three_is_not_a_hole_at_every_club() {
    let league = make_league(&mut Rng::new("lines"));
    let lines = starter_lines(&league);
    let mean = |f: &dyn Fn(&crate::league::Team) -> f64| league.iter().map(f).sum::<f64>() / league.len() as f64;
    let one_line = mean(&|t| need(t, Position::IOL)) - mean(&|t| need(t, Position::TE));
    let own = |pos: Position| mean(&|t| need_at(t, pos, lines[pos.index()]));
    assert!(one_line > 1.0, "on one line every club reads a hole inside: {one_line}");
    assert!((own(Position::IOL) - own(Position::TE)).abs() < 0.7);
}

/// How many of the best `picks` by the scale's score play `pos`.
fn read_early(class: &[(Position, f64)], picks: usize, pos: Position) -> usize {
    let scale = DraftScale::on(class, picks, picks, &shares(pos, 1.0));
    let mut v: Vec<(f64, Position)> = class.iter().map(|&(p, x)| (scale.score(p, scale.grade(p, x)), p)).collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0));
    v.iter().take(picks).filter(|x| x.1 == pos).count()
}

#[test]
fn projections_do_not_follow_a_position_graded_higher() {
    // Raw grades run higher at some positions than others. The December read
    // once put every tight end graded five points up in front of the rest.
    let class = class();
    let up: Vec<(Position, f64)> =
        class.iter().map(|&(p, x)| (p, if p == Position::TE { x + 5.0 } else { x })).collect();
    let (n, m) = (read_early(&class, 257, Position::TE), read_early(&up, 257, Position::TE));
    assert!(n.abs_diff(m) <= 3, "{n} tight ends read in the draft, {m} with every one graded five points up");
}

#[test]
fn a_projection_and_a_club_price_a_position_the_same() {
    // The public's score at the top of the board and a club with nothing
    // special at the position differ only by the club's need.
    let class = class();
    let scale = DraftScale::on(&class, 257, 257, &shares(Position::LB, 1.0));
    for pos in [Position::EDGE, Position::CB, Position::RB, Position::IOL] {
        let g = 84.0;
        let club = worth(pos, g, 1, 20, 0.0, 1.0);
        assert!((scale.score(pos, g) - club.total).abs() < 1e-9, "{pos}");
        assert_eq!(club.position, position_value(pos, g));
    }
}

#[test]
fn only_a_club_without_a_quarterback_pays_for_the_best_one() {
    let (set, open) = (worth(Position::QB, 84.0, 1, 20, -8.0, 1.0), worth(Position::QB, 84.0, 1, 20, 3.0, 1.0));
    assert!(set.position < 0.25 * open.position);
    // Not at the very top either: a club with its man there once took the
    // class's best first overall.
    let first = worth(Position::QB, 84.0, 1, 1, -8.0, 1.0);
    assert!((first.position - set.position).abs() < 1e-9, "{} at the first pick", first.position);
    assert!(worth(Position::QB, 84.0, 1, 1, 0.0, 1.0).position > 2.0 * first.position);
    assert_eq!(franchise_chance(86.0, 80.0, 1, -8.0), 0.0);
    assert_eq!(franchise_chance(86.0, 80.0, 3, 3.0), 0.0);
    assert!(franchise_chance(86.0, 80.0, 1, 3.0) > 6.0);
}

/// A pick answers its club's need (thread "Compare Codex's draft rules with
/// today's", 2026-12-24): each man a club drafts at a position tonight is its
/// plan for a starting job there, so with every starting job planned its
/// need is only for depth; and a starting job nobody holds is a hole, not
/// no need at all.
#[test]
fn a_pick_answers_the_need_and_an_empty_job_is_a_hole() {
    use crate::career::{NEED_CAP, NEED_FLOOR, need_planned};
    use crate::league::Member;
    let mut rng = Rng::new("need-planned");
    let mut team = make_league(&mut rng).remove(0);
    let line = 80.0;
    // One quarterback, well under the line and young: a real need.
    team.depth[Position::QB.index()] = vec![Member::background(70.0, 25)];
    let before = need_planned(&team, Position::QB, line, 0);
    assert!(before > 1.0, "a weak starter is a need: {before}");
    assert_eq!(before, need_at(&team, Position::QB, line));
    // Once it has drafted one, the job has its plan, and the man behind him
    // hardly plays.
    let planned = need_planned(&team, Position::QB, line, 1);
    assert!(planned < 2.0 * NEED_FLOOR, "{planned}");
    // No quarterback at all: the biggest hole a need reads, until it drafts one.
    team.depth[Position::QB.index()].clear();
    assert_eq!(need_at(&team, Position::QB, line), NEED_CAP);
    assert_eq!(need_planned(&team, Position::QB, line, 1), planned);
    // Three receivers' jobs, the weakest planned first: the need is read on
    // the next weakest, and a third pick leaves only depth.
    team.depth[Position::WR.index()] =
        vec![Member::background(85.0, 26), Member::background(80.0, 26), Member::background(70.0, 26)];
    let one = need_planned(&team, Position::WR, line, 1);
    assert!(one < need_planned(&team, Position::WR, line, 0) && one > NEED_FLOOR, "{one}");
    assert!((need_planned(&team, Position::WR, line, 3) - NEED_FLOOR).abs() < 1e-9);
    // One tackle of two: the empty job first.
    team.depth[Position::OT.index()] = vec![Member::background(90.0, 26)];
    assert_eq!(need_at(&team, Position::OT, line), NEED_CAP);
    assert!(need_planned(&team, Position::OT, line, 1) < 0.0, "the other tackle is good");
}

/// A quarterback plays on at his level where other men fade: his age alone
/// is a need from 35, theirs from 31 (thread "Draft fewer first-round
/// quarterbacks", 2026-12-28).
#[test]
fn a_good_quarterback_in_his_early_thirties_is_no_need() {
    use crate::league::Member;
    let mut team = make_league(&mut Rng::new("old-passer")).remove(0);
    let mut at = |pos: Position, rating: f64, age: u32| {
        team.depth[pos.index()] = vec![Member::background(rating, age); crate::league::depth_slots(pos).starters];
        need_at(&team, pos, 80.0)
    };
    assert_eq!(at(Position::QB, 88.0, 33), at(Position::QB, 88.0, 28));
    assert_eq!(at(Position::QB, 80.0, 34), at(Position::QB, 80.0, 26));
    assert_eq!(at(Position::QB, 80.0, 35), at(Position::QB, 80.0, 34) + 1.0);
    assert_eq!(at(Position::RB, 80.0, 31), at(Position::RB, 80.0, 30) + 1.0);
}

/// Late picks are for depth (thread "Draft the right number of kickers",
/// 2026-12-24): a sixth-round pick answers little of a weak starter's job
/// and more of a thin place behind him, as far as its man plays, and nobody
/// drafts a kicker for depth.
#[test]
fn a_late_pick_reads_the_places_behind_the_starters() {
    use crate::career::{NEED_CAP, depth_need, need_in_round};
    use crate::league::{Member, depth_lines};
    let mut rng = Rng::new("depth-need");
    let mut league = make_league(&mut rng);
    let lines = depth_lines(&league);
    let at = |t: &crate::league::Team, pos: Position| depth_need(t, pos, &lines[pos.index()]);
    for t in &league {
        for pos in Position::ALL {
            let n = at(t, pos);
            assert!((0.0..=NEED_CAP).contains(&n) && (n == 0.0 || !pos.is_specialist()), "{pos}: {n}");
        }
    }
    let team = &mut league[0];
    let star = Member::background(90.0, 26);
    // Nobody behind the corners is a bigger hole than nobody behind the
    // quarterback, and a man there fills the first of them.
    team.depth[Position::CB.index()] = vec![star.clone(), star.clone()];
    team.depth[Position::QB.index()] = vec![star.clone()];
    let thin = at(team, Position::CB);
    assert!(thin > 3.0 * at(team, Position::QB), "{thin}");
    team.depth[Position::CB.index()].push(star);
    assert!(at(team, Position::CB) < thin);
    // Early picks are for starters, late ones for depth.
    assert_eq!(need_in_round(3.0, 1.5, 2), 3.0);
    assert!(need_in_round(3.0, 0.0, 6) < need_in_round(0.0, 1.5, 6));
    assert_eq!(need_in_round(-1.5, 0.0, 7), -1.5);
}
