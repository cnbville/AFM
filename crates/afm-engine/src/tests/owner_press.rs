//! Your NFL owner presses you on a coordinator (`folk::owner_press`): when
//! he does, your three answers, what each costs, and that nothing happens to
//! the coordinator without your decision.

use super::legacy::seat;
use crate::world::World;
use crate::world::coach::{Employer, Job, Role};
use crate::world::folk::owner_press::{self, CHANGE, KEEP, Press, Said, TIME};
use crate::world::folk::persona::talk::{wrap, your_call};
use crate::world::folk::scene::{self, Scene};
use crate::world::folk::{Team, boss, coach_key, finals, handoff};
use crate::world::front_office::market;
use crate::world::nfl_year::NflTeamSeason;
use crate::world::staff::hot_seat;

/// Your NFL club, a season into your staff's time there, with its offense
/// at `off` and its defense where its men should be.
fn club(off: f32) -> (World, usize, usize) {
    let mut w = seat("nfl");
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let year = w.year;
    for (c, role) in [(w.nfl[t].oc, Role::OffensiveCoordinator), (w.nfl[t].dc, Role::DefensiveCoordinator)] {
        let c = c.expect("a coordinator");
        w.coaches[c].job = Some(Job {
            employer: Employer::Nfl(t),
            role,
            since: year - 2,
            first: year - 1,
            ..w.coaches[c].job.unwrap()
        });
    }
    let me = market::me(&w).unwrap();
    if let Some(j) = w.coaches[me].job.as_mut() {
        (j.since, j.first) = (year - 2, year - 1);
    }
    for y in [year - 1, year] {
        season(&mut w, t, y, off);
    }
    let oc = w.nfl[t].oc.unwrap();
    (w, t, oc)
}

fn season(w: &mut World, t: usize, year: i32, off: f32) {
    w.nfl_seasons.push(NflTeamSeason {
        year,
        team: t,
        wins: 6,
        losses: 11,
        ties: 0,
        coach: w.nfl[t].head_coach,
        round: 0,
        division_title: false,
        sides: Some([off, 0.3]),
    });
}

/// He presses you on `oc` after the season; `close` your own firing chance.
fn pressed(w: &mut World, oc: usize, close: f32, again: bool) -> Scene {
    w.folk.mine.press = Some(Press { season: w.year, coach: oc as u32, close, again, ..Press::default() });
    owner_press::day(w);
    let s = w.folk.scenes.iter().rev().find(|s| owner_press::ours(s) && !s.done).cloned().expect("the talk is filed");
    assert!(s.stops && s.date == w.today.add(1), "it stops the next morning");
    w.today = s.date;
    scene::open(w, s.id).unwrap()
}

fn patience(w: &mut World, t: usize, trust: f32) {
    let b = boss::boss(w, Team::Nfl(t));
    w.folk.mine.set_trust(b.key(), trust);
}

fn codes(s: &Scene) -> Vec<u32> {
    s.picks.iter().map(|p| p.code).collect()
}

/// You tell him no after a review at `close`, in a world where that costs
/// you the job or doesn't.
fn refuse(close: f32, fires: bool) -> (World, usize, usize, Scene) {
    let (mut w, t, oc) = club(-1.5);
    patience(&mut w, t, 0.5);
    w.recording = true;
    let p = Press { season: w.year, coach: oc as u32, close, ..Press::default() };
    w.folk.base = (0..200)
        .find(|&b| {
            w.folk.base = b;
            owner_press::fires(&w, t, &p) == fires
        })
        .expect("a world where he does");
    let s = pressed(&mut w, oc, close, false);
    let s = scene::answer(&mut w, s.id, KEEP).unwrap();
    (w, t, oc, s)
}

#[test]
fn an_owner_presses_on_a_side_well_short_and_one_who_meddles_more() {
    let p = |seen, hot, m| owner_press::chance(seen, if hot { 1.0 } else { 0.0 }, hot, m, false);
    for seen in [-0.5, -1.0, -1.5, -2.0, -3.0] {
        eprintln!(
            "{seen:+.1}: hands-off {:.2}, typical {:.2}, meddling {:.2}; hot seat {:.2}, {:.2}, {:.2}",
            p(seen, false, 0.0),
            p(seen, false, 0.3),
            p(seen, false, 1.0),
            p(seen, true, 0.0),
            p(seen, true, 0.3),
            p(seen, true, 1.0)
        );
    }
    assert_eq!(p(0.0, true, 1.0), 0.0, "a side at its level brings nothing");
    assert!(p(-2.0, false, 0.3) > 2.0 * p(-0.5, false, 0.3));
    assert!(p(-2.0, false, 1.0) > 2.0 * p(-2.0, false, 0.1));
    assert!(p(-2.0, true, 0.3) > p(-2.0, false, 0.3));
    assert!(owner_press::chance(-1.0, 0.0, false, 0.3, true) > 2.0 * p(-1.0, false, 0.3), "you had your year");
    assert!(p(-1.0, false, 0.3) < 0.15, "most short sides bring no talk");
}

#[test]
fn a_no_is_as_dangerous_as_your_own_review_was_close() {
    let r = owner_press::risk_at;
    for close in [0.01, 0.05, 0.15, 0.3, 0.5] {
        eprintln!(
            "close {close}: {:.2} typical, {:.2} meddling and cold",
            r(close, 0.3, 0.5, false),
            r(close, 1.0, 0.2, false)
        );
    }
    assert!(r(0.01, 1.0, 0.2, false) < 0.03, "a safe coach can say no");
    assert!(r(0.4, 0.3, 0.5, false) > 0.3);
    assert!(r(0.3, 0.3, 0.8, false) < r(0.3, 0.3, 0.3, false));
    assert!(r(0.3, 0.3, 0.5, true) > r(0.3, 0.3, 0.5, false));
}

#[test]
fn black_monday_brings_the_talk_and_never_touches_the_man() {
    let (mut w, t, oc) = club(-2.5);
    let (mut came, mut other, n) = (0, 0, 300);
    for base in 0..n {
        (w.folk.base, w.folk.mine.press) = (base, None);
        owner_press::black_monday(&mut w, t, 0.5, 0.1);
        assert_eq!(w.nfl[t].oc, Some(oc));
        if let Some(p) = w.folk.mine.press {
            came += 1;
            other += u32::from(p.coach != oc as u32);
            assert_eq!((p.said, p.during), (Said::Open, false));
        }
    }
    assert!(came > n / 20 && came < n * 9 / 10, "{came} of {n}");
    // He isn't a football man: now and then he blames the other side.
    assert!(other * 8 < came as u32, "{other} of {came} about the side that is fine");
    // A side playing to its men's level brings nothing.
    let (mut w, t, _) = club(3.0);
    for y in w.nfl_seasons.iter_mut() {
        y.sides = Some([3.0, 3.0]);
    }
    for base in 0..50 {
        (w.folk.base, w.folk.mine.press) = (base, None);
        owner_press::black_monday(&mut w, t, 0.5, 0.1);
        assert!(w.folk.mine.press.is_none());
    }
}

#[test]
fn he_waits_until_your_playoffs_are_over_and_a_deep_run_ends_it() {
    let (mut w, t, oc) = club(-1.5);
    let Some(mut s) = w.nfl_season.clone() else { return };
    s.booked = true;
    s.champion = None;
    s.out_round = vec![0; w.nfl.len()];
    s.alive = [vec![t], Vec::new()];
    w.nfl_season = Some(s.clone());
    w.folk.mine.press = Some(Press { season: w.year, coach: oc as u32, ..Press::default() });
    owner_press::day(&mut w);
    assert!(!w.folk.scenes.iter().any(owner_press::ours), "your club is still playing");
    // A run to the conference title game answers him.
    (s.alive[0], s.out_round[t]) = (Vec::new(), 3);
    w.nfl_season = Some(s.clone());
    let press = w.folk.mine.press;
    owner_press::day(&mut w);
    assert!(w.folk.mine.press.is_none() && !w.folk.scenes.iter().any(owner_press::ours));
    // Out in the first round, he asks.
    s.out_round[t] = 1;
    (w.nfl_season, w.folk.mine.press) = (Some(s), press);
    owner_press::day(&mut w);
    assert!(w.folk.scenes.iter().any(owner_press::ours));
}

#[test]
fn making_the_change_lets_him_go_and_pleases_the_owner() {
    let (mut w, t, oc) = club(-1.5);
    patience(&mut w, t, 0.5);
    let s = pressed(&mut w, oc, 0.1, false);
    assert!(s.picks.iter().all(|p| !p.hint.is_empty()));
    for p in &s.picks {
        eprintln!("{} | {}", p.label, p.hint);
    }
    assert_eq!(w.nfl[t].oc, Some(oc), "nothing happens before you say so");
    assert!(finals::is_final(s.kind, CHANGE) && finals::is_final(s.kind, KEEP));
    // Asking costs nothing and the answers stay.
    let s = scene::answer(&mut w, s.id, 123).unwrap();
    assert!(!s.done && codes(&s).contains(&CHANGE) && codes(&s).contains(&KEEP));
    assert_eq!(boss::trust(&w, Team::Nfl(t)), 0.5);
    let s = scene::answer(&mut w, s.id, CHANGE).unwrap();
    assert!(s.done && s.outcome.iter().any(|x| x.contains("is out as")), "{:?}", s.outcome);
    assert_eq!(w.nfl[t].oc, None);
    assert!(w.coaches[oc].job.is_none());
    assert!(boss::trust(&w, Team::Nfl(t)) > 0.5);
    assert_eq!(owner_press::settled(&mut w, t), 0.0);
}

#[test]
fn a_no_keeps_him_and_costs_trust_or_your_job() {
    // A safe coach: he stays, you stay, the owner trusts you less.
    let (w, t, oc, s) = refuse(0.02, false);
    assert_eq!(w.nfl[t].oc, Some(oc));
    assert!(boss::trust(&w, Team::Nfl(t)) < 0.5);
    assert!(w.folk.mine.trust_of(coach_key(oc)).unwrap() > 0.5);
    assert!(s.done && s.outcome.iter().any(|x| x.contains("stays")));
    // A coach who nearly went: some owners fire him over it, and say why.
    let (w, t, oc, s) = refuse(0.5, true);
    assert!(s.outcome.iter().any(|x| x.contains("let you go over it")), "{:?}", s.outcome);
    assert_eq!(w.nfl[t].oc, Some(oc), "the man you stood by keeps his job");
    let out = w.career.as_ref().unwrap().market.last_out.as_ref().expect("he tells you why");
    assert!(out.reasons.iter().any(|r| r.contains(&w.coaches[oc].name)), "{:?}", out.reasons);
    let news: Vec<&String> = w.news.iter().rev().take(5).map(|n| &n.text).collect();
    assert!(news.iter().any(|n| n.contains("let offensive coordinator")), "{news:?}");
    // The no-fire override keeps you.
    let (mut w, t, oc) = club(-1.5);
    w.set_no_fire(true);
    let p = Press { season: w.year, coach: oc as u32, close: 0.9, ..Press::default() };
    while !owner_press::fires(&w, t, &p) {
        w.folk.base += 1;
    }
    let s = pressed(&mut w, oc, 0.9, false);
    scene::answer(&mut w, s.id, KEEP).unwrap();
    assert!(w.nfl[t].head_coach.is_some());
}

#[test]
fn time_is_given_once_and_the_next_season_answers_for_you() {
    let (mut w, t, oc) = club(-1.5);
    // A man who doesn't trust you won't wait; winning him over opens it.
    patience(&mut w, t, 0.0);
    let s = pressed(&mut w, oc, 0.1, false);
    let id = s.id;
    if !codes(&s).contains(&TIME) {
        patience(&mut w, t, 1.0);
        owner_press::warmed(&mut w, id);
    }
    let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap().clone();
    assert!(codes(&s).contains(&TIME), "he trusts you enough to wait");
    assert_eq!(your_call::listed(&s).len(), 3, "the three answers, and not the question");
    assert!(your_call::careful(&s));
    let trust = boss::trust(&w, Team::Nfl(t));
    let s = scene::answer(&mut w, id, TIME).unwrap();
    assert!(s.done && w.nfl[t].oc == Some(oc) && w.nfl[t].head_coach.is_some());
    assert!(boss::trust(&w, Team::Nfl(t)) < trust);
    assert_eq!(owner_press::settled(&mut w, t), 0.0, "the season he judged is over");
    // A year on: it turned, or it didn't.
    w.year += 1;
    let year = w.year;
    season(&mut w, t, year, 0.6);
    let press = w.folk.mine.press;
    assert!(owner_press::settled(&mut w, t) < 0.0 && w.folk.mine.press.is_none());
    w.folk.mine.press = press;
    w.nfl_seasons.last_mut().unwrap().sides = Some([-1.2, 0.3]);
    assert!(owner_press::settled(&mut w, t) > 0.0);
    assert_eq!(w.folk.mine.press.unwrap().said, Said::Failed);
    // He asks again, and there is no second year.
    let s = pressed(&mut w, oc, 0.0, true);
    assert!(!codes(&s).contains(&TIME), "{:?}", codes(&s));
}

#[test]
fn no_answer_waits_a_day_and_then_is_a_no() {
    let (mut w, t, oc) = club(-1.5);
    patience(&mut w, t, 0.5);
    let s = pressed(&mut w, oc, 0.0, false);
    assert!(wrap::leaves(&s).unwrap().contains("tomorrow"));
    assert!(wrap::close(&mut w, s.id));
    assert_eq!(w.folk.mine.press.unwrap().said, Said::Open);
    assert_eq!(boss::trust(&w, Team::Nfl(t)), 0.5, "a day costs nothing");
    let n = w.folk.scenes.iter().find(|x| owner_press::ours(x) && !x.done).cloned().expect("tomorrow's meeting");
    w.today = n.date;
    let n = scene::open(&mut w, n.id).unwrap();
    assert!(wrap::leaves(&n).unwrap().contains("as a no"));
    assert!(wrap::close(&mut w, n.id));
    assert_eq!(w.folk.mine.press.unwrap().said, Said::No);
    assert_eq!(w.nfl[t].oc, Some(oc));
    assert!(boss::trust(&w, Team::Nfl(t)) < 0.5);
    assert!(!w.folk.scenes.iter().any(|x| owner_press::ours(x) && !x.done));
}

#[test]
fn in_season_he_asks_once_and_a_no_never_costs_the_job_that_day() {
    let (mut x, t, oc) = club(-1.5);
    owner_press::monday(&mut x, t, Role::OffensiveCoordinator, oc, 0.5, 0.9);
    assert!(x.folk.mine.press.is_none());
    owner_press::monday(&mut x, t, Role::OffensiveCoordinator, oc, 1.0, 0.0);
    let p = x.folk.mine.press.expect("he presses");
    assert!(p.during);
    owner_press::day(&mut x);
    let s = x.folk.scenes.iter().rev().find(|s| owner_press::ours(s)).cloned().unwrap();
    let words = handoff::if_not(&x, &s);
    assert!(words.contains("as a no"), "{words}");
    x.today = s.date;
    let s = scene::open(&mut x, s.id).unwrap();
    scene::answer(&mut x, s.id, KEEP).unwrap();
    assert!(x.nfl[t].head_coach.is_some() && x.nfl[t].oc == Some(oc));
    owner_press::monday(&mut x, t, Role::OffensiveCoordinator, oc, 1.0, 0.0);
    assert_eq!(x.folk.mine.press.unwrap().said, Said::No, "once a season");
    assert!(!hot_seat::on(&x, market::me(&x).unwrap()));
}

#[test]
fn a_man_already_gone_closes_the_matter() {
    let (mut w, t, oc) = club(-1.5);
    w.folk.mine.press = Some(Press { season: w.year, coach: oc as u32, ..Press::default() });
    owner_press::day(&mut w);
    let s = w.folk.scenes.iter().rev().find(|s| owner_press::ours(s)).cloned().unwrap();
    crate::world::folk::staffing::fire(&mut w, oc, "let go by the head coach");
    w.today = s.date;
    let s = scene::open(&mut w, s.id).unwrap();
    assert!(s.done && w.nfl[t].head_coach.is_some());
    assert_eq!(owner_press::settled(&mut w, t), 0.0);
}
