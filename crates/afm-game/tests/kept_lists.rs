//! Speed lane SP3, "lean Continue": the inbox's recruiting mail and the men
//! who know your call words read short kept lists (`world::kept`) instead
//! of walking everyone. Each list must hold everyone a walk of everyone
//! would find, at every stop over a played stretch, so what they write and
//! what the game plays stay the same to the bit. The cap board's next fall
//! reads each program's signees the same way (`kept_signees`), and the NIL
//! desk's market and medians each program's college players
//! (`kept_college`). The day a head coach leaves reads his players off that
//! list and his recruits off each program's commits (`kept_commits`).

mod common;

use afm_engine::calendar::Date;
use afm_engine::world::desk::KEEP_DAYS;
use afm_engine::world::kept::Rows;
use afm_engine::world::{Stage, World};
use afm_game::Game;
use afm_game::views::{self, TeamRef};
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// A walk of everyone: who has a recruiting move dated in `from..=to`.
fn walked(w: &World, from: Date, to: Date) -> Vec<usize> {
    let inside = |d: Date| d >= from && d <= to;
    (0..w.people.len())
        .filter(|&k| {
            let c = &w.people[k].cal;
            c.early_offers.iter().any(|x| inside(x.1))
                || c.visits.iter().any(|x| inside(x.1))
                || c.commit.is_some_and(|x| inside(x.1))
                || c.signed.is_some_and(|s| inside(s.date))
                || c.portal.is_some_and(|e| inside(e.entered))
        })
        .collect()
}

/// What a day at the stops counted: dated moves, signees and commits.
#[derive(Default)]
struct Seen {
    moves: usize,
    signees: usize,
    commits: usize,
}

fn check(w: &World, pi: usize, seen: &mut Seen) {
    let today = w.today;
    // The inbox reads at most its 30 days back; the list keeps every day
    // ahead too (visits are set before they come).
    let (from, to) = (today.add(-KEEP_DAYS), Date(i32::MAX / 2 - 1));
    let kept = w.kept_days(from, to).expect("the inbox readied the list");
    let all = walked(w, from, to);
    let missing: Vec<usize> = all.iter().copied().filter(|k| kept.binary_search(k).is_err()).collect();
    assert!(missing.is_empty(), "{}: {} men with a dated move are not on the kept list", today.0, missing.len());
    assert!(kept.windows(2).all(|x| x[0] < x[1]), "in the list's order, once each");
    seen.moves += all.len();
    let ours: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].college_staff.iter().any(|s| s.1 == pi)).collect();
    assert_eq!(w.kept_rows(Rows::Program(pi)), ours, "{}: the program's former men", today.0);
    let coach = w.career.as_ref().expect("a career").coach;
    let under: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].college_staff.iter().any(|s| s.2 == Some(coach))).collect();
    assert_eq!(w.kept_rows(Rows::Head(coach)), under, "{}: the men you coached", today.0);
    // A man can lose his pro career (a cut to another league): the list
    // may keep him, and the reader asks him again.
    let pros = w.kept_pros();
    let lost = (0..w.people.len()).filter(|&i| w.people[i].pro.is_some() && pros.binary_search(&i).is_err()).count();
    assert_eq!(lost, 0, "{}: everyone with a pro career", today.0);
    assert!(pros.windows(2).all(|x| x[0] < x[1]));
    // Each program's college players: every man at the college stage
    // there, cut or not, in the list's order, one program at a time and
    // all at once.
    let n = w.programs.len();
    let mut by: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::College
            && let Some(j) = p.college
        {
            by[j].push(i);
        }
    }
    for (j, men) in by.iter().enumerate() {
        assert_eq!(&w.kept_college(&[j]), men, "{}: program {j}'s college players", today.0);
    }
    let all: Vec<usize> = (0..n).collect();
    let mut every: Vec<usize> = by.concat();
    every.sort_unstable();
    assert_eq!(w.kept_college(&all), every, "{}: every college player", today.0);
    // Everyone signed with a program is on its signees list (the cap
    // board's next fall, `counts::places_next`), in the list's order.
    let mut signed: Vec<Vec<usize>> = vec![Vec::new(); w.programs.len()];
    for (i, p) in w.people.iter().enumerate() {
        if let Some(s) = p.cal.signed {
            signed[s.program].push(i);
        }
    }
    for (j, men) in signed.iter().enumerate() {
        let kept = w.kept_signees(j);
        assert!(kept.windows(2).all(|x| x[0] < x[1]), "{}: program {j}'s signees in order", today.0);
        let missing = men.iter().filter(|k| kept.binary_search(k).is_err()).count();
        assert_eq!(missing, 0, "{}: program {j}'s signees", today.0);
        seen.signees += men.len();
    }
    // Everyone committed to a program, signed or not, one program at a
    // time and all at once.
    let mut committed: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, p) in w.people.iter().enumerate() {
        if let Some(c) = p.cal.commit {
            committed[c.0].push(i);
        }
    }
    for (j, men) in committed.iter().enumerate() {
        assert_eq!(&w.kept_commits(&[j]), men, "{}: program {j}'s commits", today.0);
        seen.commits += men.len();
    }
    let mut every: Vec<usize> = committed.concat();
    every.sort_unstable();
    assert_eq!(w.kept_commits(&all), every, "{}: every commit", today.0);
}

#[test]
fn the_kept_lists_hold_everyone_a_walk_finds() {
    let dir = std::env::temp_dir().join(format!("afm-kept-lists-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    let pi = match views::mine(g.world.as_ref().unwrap()) {
        Some(TeamRef::College(pi)) => pi,
        _ => panic!("a college seat"),
    };
    let mut seen = Seen::default();
    let mut stops = 0usize;
    let start = g.world.as_ref().unwrap().today;
    // Day by day through the winter (the portal, signing day, junior days),
    // then a week at a time through spring, summer and the first games.
    loop {
        let w = g.world.as_ref().unwrap();
        let days = w.today.0 - start.0;
        if days > 250 {
            break;
        }
        let step = if days < 60 { 1 } else { 7 };
        ok(&mut g, "holiday", json!({ "days": step }));
        let w = g.world.as_ref().unwrap();
        check(w, pi, &mut seen);
        stops += 1;
    }
    let Seen { moves, signees, commits } = seen;
    assert!(stops > 80 && moves > 1000, "the stretch saw recruiting ({stops} stops, {moves} moves)");
    assert!(signees > 1000, "the stretch saw signings ({signees} signees counted)");
    assert!(commits > 1000, "the stretch saw commitments ({commits} counted)");
    let _ = std::fs::remove_dir_all(dir);
}
