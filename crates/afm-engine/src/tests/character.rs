//! What teams hear of how a man works, and what they pay for it
//! (`world/character.rs`).

use crate::same::Same;
use crate::world::character::{self, Told};
use crate::world::data::Division;
use crate::world::folk::roster_call;
use crate::world::pro::{self, market, trades};
use crate::world::scouting::{file, readers};
use crate::world::{Stage, World};

use super::legacy::seat;

const USUAL: (f64, f64) = (12.0, 3.4);

/// A pro in his prime at a club that isn't yours, and that club.
fn pro(w: &World, age: std::ops::RangeInclusive<u32>) -> (usize, usize) {
    let mine = w.seat.and_then(|s| s.nfl_team);
    (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::Pro && age.contains(&w.people[i].player.age))
        .filter(|&i| !w.people[i].player.position.is_specialist() && w.people[i].player.overall() > 74.0)
        .find_map(|i| w.people[i].pro.as_ref()?.team.filter(|&t| Some(t) != mine).map(|t| (t, i)))
        .expect("a good pro")
}

fn works(w: &mut World, i: usize, v: f64) {
    w.people[i].player.personality.work_ethic = v;
}

#[test]
fn the_nearer_the_source_the_surer_the_word() {
    let w = seat("nfl");
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).take(600).collect();
    // How far each source's word lies from what he does, scaled back up by
    // how much it is trusted.
    let off = |told: Told, eye: f64| {
        men.iter()
            .map(|&i| {
                let p = &w.people[i];
                let truth = (p.player.personality.work_ethic - USUAL.0) / USUAL.1;
                (told.hears(p, USUAL, eye, 7) - truth).abs()
            })
            .sum::<f64>()
            / men.len() as f64
    };
    let (own, had, call, dull) =
        (off(Told::Own, 10.0), off(Told::HadHim, 10.0), off(Told::Call, 10.0), off(Told::Call, 2.0));
    assert!(own < had && had < call && call < dull, "{own:.2} {had:.2} {call:.2} {dull:.2}");
    // The same people say the same thing twice, and another team hears
    // something else.
    let p = &w.people[men[0]];
    assert_eq!(Told::Call.hears(p, USUAL, 10.0, 7), Told::Call.hears(p, USUAL, 10.0, 7));
    assert_ne!(Told::Call.hears(p, USUAL, 10.0, 7), Told::Call.hears(p, USUAL, 10.0, 8));
}

#[test]
fn a_club_pays_a_man_who_works_more_and_reads_his_play_the_same() {
    let mut w = seat("nfl");
    let (t, i) = pro(&w, 23..=25);
    works(&mut w, i, 4.0);
    let (read, coasts) = market::worth(&w, t, i);
    let points = trades::player_price(&w, t, i);
    works(&mut w, i, 19.0);
    let (again, hard) = market::worth(&w, t, i);
    assert_eq!(read, again, "how he works moved the read of how he plays");
    assert!(hard > coasts, "{hard} against {coasts}");
    // What it would give for him in a trade moves with his price.
    assert!(trades::player_price(&w, t, i) >= points, "his trade value fell");
    // Nothing else about him is asked: what money would do to him is only
    // for your own Judging Character.
    let p = &mut w.people[i].player.personality;
    (p.traits.greed, p.traits.temper, p.traits.professionalism) = (20, 20, 1);
    assert_eq!(market::worth(&w, t, i).1, hard, "a club read something nobody told it");
    // A season alone buys less of it than a deal does.
    let (year, deal) = (character::pro(&w, t, i, true), character::pro(&w, t, i, false));
    assert!(0.0 < year && year < deal, "{year} {deal}");
}

#[test]
fn a_step_of_work_is_worth_about_a_tenth_of_his_pay() {
    // Real teams pay it like a tenth of a first-year deal (Whiting and
    // Maynes, 2016): it moves a price, it never makes one.
    let mut w = seat("nfl");
    let men: Vec<(usize, usize)> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::Pro)
        .filter_map(|i| Some((w.people[i].pro.as_ref()?.team?, i)))
        .filter(|&(t, i)| market::worth(&w, t, i).1 > 4e6)
        .take(120)
        .collect();
    assert!(men.len() > 60, "{}", men.len());
    let mut logs = 0.0;
    for &(t, i) in &men {
        works(&mut w, i, 9.4);
        let less = market::worth(&w, t, i).1;
        works(&mut w, i, 16.2);
        logs += (market::worth(&w, t, i).1 / less).same_ln() / 2.0;
    }
    // A man worth his draft slot in a trade moves by about the same.
    let (t, i) = men[0];
    works(&mut w, i, 9.4);
    let less = character::pro_share(&w, t, i);
    works(&mut w, i, 16.2);
    let share = character::pro_share(&w, t, i) / less;
    assert!((1.05..1.35).contains(&share), "{share:.3}");
    let step = (logs / men.len() as f64).same_exp() - 1.0;
    assert!((0.04..0.16).contains(&step), "{step:.3}");
}

#[test]
fn his_own_club_and_a_coach_who_had_him_know_him() {
    let w = seat("nfl");
    let (t, i) = pro(&w, 24..=29);
    assert_eq!(character::told_club(&w, t, i), Told::Own);
    let other = crate::world::franchise::active_teams_in(&w, w.year)
        .into_iter()
        .filter(|&x| x != t)
        .map(|x| character::told_club(&w, x, i))
        .filter(|&x| x == Told::Call)
        .count();
    assert!(other > 20, "most clubs have to call: {other}");
}

#[test]
fn a_program_pays_for_work_by_the_falls_he_has_left() {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let i = (0..w.people.len())
        .find(|&i| {
            w.people[i].stage == Stage::College
                && w.people[i].college.is_some_and(|j| j != mine && w.programs[j].division == Division::FBS)
        })
        .unwrap();
    let j = w.people[i].college.unwrap();
    assert_eq!(character::told_program(&w, j, &w.people[i]), Told::Own);
    works(&mut w, i, 19.0);
    let (one, three) = (character::college(&w, j, &w.people[i], 1), character::college(&w, j, &w.people[i], 3));
    assert!(three > one && one > 0.0, "{one} {three}");
    let hard = character::bid_share(&w, j, &w.people[i]);
    works(&mut w, i, 3.0);
    let coasts = character::bid_share(&w, j, &w.people[i]);
    assert!(hard > 1.0 && coasts < 1.0 && hard < 1.35 && coasts > 0.75, "{hard:.3} {coasts:.3}");
    // Your program's figure is the market's.
    assert_eq!(character::bid_share(&w, mine, &w.people[i]), 1.0);
}

#[test]
fn a_recruits_work_counts_once() {
    let mut w = seat("scholarship");
    w.add_class_aged(17);
    let i = (0..w.people.len()).rfind(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    works(&mut w, i, 20.0);
    let hard = character::recruit(&w.people[i], 20.0, 3);
    works(&mut w, i, 2.0);
    let coasts = character::recruit(&w.people[i], 20.0, 3);
    assert!(hard > 0.05 && coasts < -0.05 && hard < 1.0 && coasts > -1.0, "{hard:.2} {coasts:.2}");
    // An Open career's forecast already holds the hours he will put in.
    w.start_open_development();
    if w.people[i].player.learning.is_some() {
        assert_eq!(character::recruit(&w.people[i], 20.0, 3), 0.0);
    }
}

#[test]
fn a_club_choosing_between_two_men_keeps_the_one_who_works() {
    // The final cuts and the practice squad (2026-12-31).
    let mut w = seat("nfl");
    let (t, i) = pro(&w, 23..=25);
    let score = |w: &World| pro::desk_scores(w, t).iter().find(|x| x.0 == i).map(|x| x.1);
    let Some(_) = score(&w) else { panic!("he is on the club's list") };
    works(&mut w, i, 4.0);
    let (read, coasts, low) = (pro::grade(&w, t, i), score(&w).unwrap(), character::stays(&w, t, i));
    works(&mut w, i, 19.0);
    let (again, hard, high) = (pro::grade(&w, t, i), score(&w).unwrap(), character::stays(&w, t, i));
    assert_eq!(read, again, "how he works moved the read of how he plays");
    assert!(low < 0.0 && high > 0.0, "{low} {high}");
    assert!((hard - coasts - (high - low)).abs() < 1e-9, "{coasts} to {hard}, {low} to {high}");
    // It decides between men who are close: the whole way from a man who
    // coasts to one who never leaves the building is a few points.
    assert!(high - low < 9.0, "{:.1} points", high - low);
    // A veteran on a deal that ends counts it for the season alone.
    let year = w.year;
    let c = w.people[i].pro.as_mut().unwrap();
    c.ps_seasons = 3;
    if let Some(k) = c.contract.as_mut() {
        k.team = t;
        k.years.retain(|y| y.year <= year);
    }
    assert_eq!(character::stays(&w, t, i), character::pro(&w, t, i, true));
}

#[test]
fn a_college_staff_asks_less_of_a_man_who_works() {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let call = |w: &World, i: usize| {
        roster_call::window_calls(w).into_iter().flat_map(|x| x.1).find(|c| c.i == i).expect("his staff's call")
    };
    let i = roster_call::window_calls(&w)
        .into_iter()
        .find(|x| x.0 != mine && w.programs[x.0].division == Division::FBS)
        .and_then(|x| x.1.first().map(|c| c.i))
        .expect("a man with a call");
    works(&mut w, i, 3.0);
    let coasts = call(&w, i);
    works(&mut w, i, 19.0);
    let hard = call(&w, i);
    assert_eq!((coasts.now, coasts.last, coasts.good), (hard.now, hard.last, hard.good), "the read of him moved");
    assert_eq!((coasts.place, coasts.line, coasts.unasked), (hard.place, hard.line, hard.unasked));
    assert!(hard.bar < coasts.bar, "{} against {}", hard.bar, coasts.bar);
    // Your own staff goes by your file: nothing until somebody has told you.
    let ghost = w.programs[mine].roster.first().copied();
    if let Some(k) = ghost {
        let on = readers::read(&w, readers::Staff::Program(mine), w.people[k].player.id)
            .is_some_and(|r| r.2.traits[file::WORK].seen);
        let v = character::stays_at_college(&w, mine, &w.people[k], 2);
        assert!(on || v == 0.0, "your staff heard something your file doesn't say: {v}");
    }
}

#[test]
fn a_clubs_coaches_dont_count_it_twice() {
    // The front office counts his work itself, so the coaches' calls it hears
    // are on his play alone.
    let mut w = seat("nfl");
    let (t, i) = pro(&w, 23..=25);
    let bar = |w: &World| roster_call::club_calls(w, t).into_iter().find(|c| c.i == i).map(|c| (c.bar, c.mv));
    works(&mut w, i, 3.0);
    let coasts = bar(&w);
    works(&mut w, i, 19.0);
    assert_eq!(coasts, bar(&w));
}

#[test]
fn the_draft_grade_never_asks() {
    // The combined grade of an Open career reads nothing hidden (D15): the
    // word on how a man works lives in the markets alone.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/world");
    let mut open = vec![src];
    let mut readers = Vec::new();
    while let Some(d) = open.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let path = e.path();
            if path.is_dir() {
                open.push(path);
            } else if std::fs::read_to_string(&path).is_ok_and(|s| s.contains("character::")) {
                readers.push(e.file_name().into_string().unwrap());
            }
        }
    }
    readers.sort();
    assert_eq!(
        readers,
        [
            "market.rs",
            "mod.rs",
            "nil_bid.rs",
            "price.rs",
            "recruiting.rs",
            "roster.rs",
            "roster_call.rs",
            "squad.rs",
            "trades.rs",
            "under_limit.rs"
        ]
    );
}
