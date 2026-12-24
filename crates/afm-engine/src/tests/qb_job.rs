//! Who starts the week after a quarterback is benched (`world::qb_job`).

use crate::calendar::Loudness;
use crate::game::pull::{Note, Span, Today, Why};
use crate::game::stats::GameStats;
use crate::positions::Position;
use crate::world::World;
use crate::world::pro::{self, games};
use crate::world::qb_job::{self, Case, Change, Day, chance};
use crate::world::stories::TeamKey;

const EVEN: Case = Case { starts: [4.0, 0.0], dropbacks: 20, epa: 0.0, won: false, gap: 5.0 };

#[test]
fn the_staff_weighs_what_the_real_ones_do() {
    let base = chance(&EVEN);
    assert!((0.2..0.95).contains(&base), "{base}");
    // A long run in the job protects the old man.
    assert!(chance(&Case { starts: [10.0, 0.0], ..EVEN }) < base);
    assert!(chance(&Case { starts: [1.0, 0.0], ..EVEN }) > base);
    // The new man's day, a win and having started before help him keep it.
    assert!(chance(&Case { epa: 6.0, ..EVEN }) > base);
    assert!(chance(&Case { epa: -6.0, ..EVEN }) < base);
    assert!(chance(&Case { won: true, ..EVEN }) > base);
    assert!(chance(&Case { starts: [4.0, 2.0], ..EVEN }) > base);
    // A few throws say less than a half of them.
    let short = Case { dropbacks: 3, epa: 6.0, ..EVEN };
    assert!(chance(&short) > chance(&Case { dropbacks: 40, epa: 6.0, ..EVEN }));
    // The better the old man is, the likelier he is back.
    assert!(chance(&Case { gap: 15.0, ..EVEN }) < base);
}

fn note(out: u32, inn: u32) -> Note {
    Note {
        team: 1,
        out,
        inn: Some(inn),
        why: Why::Struggling,
        span: Span::Game,
        play: 60,
        quarter: 3,
        yours: false,
        earned: 1.0,
        back: None,
    }
}

#[test]
fn only_a_benching_that_stood_is_a_change() {
    let qb = |id: u32| (1..=3).contains(&id);
    let read = |subs: Vec<Note>| {
        let s = GameStats { score: [27, 13], subs, ..Default::default() };
        qb_job::day(&s, 1, &qb)
    };
    let d = read(vec![note(1, 2)]);
    assert_eq!(d.change.map(|c| (c.out, c.inn)), Some((1, 2)));
    assert!(!d.won);
    // Two in one game: from the starter to the last man in.
    assert_eq!(read(vec![note(1, 2), note(2, 3)]).change.map(|c| (c.out, c.inn)), Some((1, 3)));
    // He went back in, a rest late in a blowout, another position, the other
    // side: no change.
    assert_eq!(read(vec![Note { back: Some(80), ..note(1, 2) }]).change, None);
    assert_eq!(read(vec![Note { why: Why::Rest, ..note(1, 2) }]).change, None);
    assert_eq!(read(vec![note(9, 8)]).change, None);
    assert_eq!(read(vec![Note { team: 0, ..note(1, 2) }]).change, None);
}

/// A tiny NFL in season, a club that isn't yours, its best quarterback and
/// the man behind him.
fn club(yours: bool) -> (World, usize, usize, usize) {
    let mut w = super::legacy::seat("nfl");
    w.today = w.dates.thanksgiving;
    let mine = w.seat_team().unwrap().1;
    let t = if yours { mine } else { (0..w.nfl.len()).find(|&t| t != mine && w.clubs[t].roster.len() > 40).unwrap() };
    for i in w.clubs[t].roster.clone() {
        if w.people[i].player.position == Position::QB {
            w.people[i].player.position = Position::TE;
        }
    }
    let ok: Vec<usize> = w.clubs[t].roster.iter().copied().filter(|&i| games::can_dress(&w, i)).take(2).collect();
    let [a, b] = ok[..] else { panic!("two healthy men") };
    w.people[a].player.position = Position::QB;
    w.people[b].player.position = Position::QB;
    pro::order_depth(&mut w, t);
    let old = w.clubs[t].depth[Position::QB.index()][0];
    let new = if old == a { b } else { a };
    (w, t, old, new)
}

fn benched(w: &World, old: usize, new: usize, epa: f32) -> Day {
    let (out, inn) = (w.people[old].player.id, w.people[new].player.id);
    let today = Today { dropbacks: 20, attempts: 20, completions: 12, epa, ..Default::default() };
    Day { played: vec![out, inn], change: Some(Change { out, inn, today }), won: false }
}

fn first(w: &World, t: usize) -> usize {
    w.clubs[t].depth[Position::QB.index()][0]
}

#[test]
fn the_man_who_took_the_job_starts_until_he_loses_it() {
    let (mut w, t, old, new) = club(false);
    let key = TeamKey::Nfl(t as u16);
    // Over the season's days the staffs go both ways.
    let start = w.today;
    let (mut stays, mut kept) = (0, None);
    for k in 0..40 {
        w.today = start.add(k - 40);
        qb_job::clear(&mut w, key);
        let d = benched(&w, old, new, 0.0);
        qb_job::after_game(&mut w, key, &d);
        let has = qb_job::holder(&w, key);
        assert_eq!(first(&w, t), if has.is_some() { new } else { old });
        if has.is_some() {
            stays += 1;
            kept = Some(w.today);
        }
    }
    assert!((5..40).contains(&stays), "{stays} of 40");
    w.today = kept.unwrap();
    let d = benched(&w, old, new, 0.0);
    qb_job::after_game(&mut w, key, &d);
    let id = w.people[new].player.id;
    assert_eq!(qb_job::holder(&w, key), Some(id));
    // It holds through a game without a change, whatever the ratings say.
    let quiet = Day { played: vec![id], change: None, won: false };
    w.today = w.today.add(7);
    qb_job::after_game(&mut w, key, &quiet);
    pro::order_depth(&mut w, t);
    assert_eq!(first(&w, t), new);
    if let Some(side) = games::game_side(&w, t) {
        assert_eq!(side.team.order, vec![(Position::QB, vec![id])]);
    }
    // A new season starts from the ratings.
    let day = w.today;
    w.today = day.add(300);
    assert_eq!(qb_job::holder(&w, key), None);
    w.today = day;
    // Hurt and out of a game, he has lost it.
    w.people[new].pro.as_mut().unwrap().out_weeks = 3;
    let other = Day { played: vec![w.people[old].player.id], change: None, won: true };
    qb_job::after_game(&mut w, key, &other);
    assert_eq!(qb_job::holder(&w, key), None);
}

#[test]
fn your_own_order_at_quarterback_is_yours() {
    let (mut w, t, old, new) = club(true);
    let key = TeamKey::Nfl(t as u16);
    let ids = [old, new].map(|i| w.people[i].player.id);
    w.recording = true;
    w.set_seat_depth(Position::QB, ids.to_vec());
    let start = w.today;
    let mut said = 0;
    for k in 0..20 {
        w.today = start.add(k);
        let d = benched(&w, old, new, 8.0);
        w.calendar.events.remove(&w.today);
        qb_job::after_game(&mut w, key, &d);
        assert_eq!(qb_job::holder(&w, key), None, "your order stands");
        for e in w.calendar.events.get(&w.today).into_iter().flatten().filter(|e| e.text.contains("quarterback")) {
            assert!(e.loud >= Loudness::Medium);
            assert!(e.text.contains("Your staff would stay with"), "{}", e.text);
            said += 1;
        }
    }
    assert!(said > 5, "your staff says what it would do");
}

/// Below the NFL the job rides on the team as it dresses.
#[test]
fn a_high_school_dresses_the_man_with_the_job_first() {
    let options = crate::world::WorldOptions { scale: 0.002, history_years: 0, start_year: 2037, ..Default::default() };
    let mut w = World::empty(options);
    for age in [17, 16, 15] {
        w.add_class_aged(age);
    }
    w.rebuild_rosters();
    let team = |w: &World, h: usize, varsity| {
        crate::world::hs_year::squad_team(w, h, w.high_schools[h].roster.clone(), varsity).map(|t| t.0)
    };
    let (h, qb) = (0..w.high_schools.len())
        .find_map(|h| {
            let t = team(&w, h, true)?;
            let mut qbs: Vec<_> = t.players.iter().filter(|p| p.position == Position::QB).collect();
            qbs.sort_by(|a, b| a.overall_at(Position::QB).total_cmp(&b.overall_at(Position::QB)));
            (qbs.len() > 1).then(|| (h, qbs[0].id))
        })
        .expect("a school with two quarterbacks");
    assert!(team(&w, h, true).unwrap().order.is_empty());
    let since = w.today;
    w.qb_jobs.push(qb_job::Job { team: TeamKey::Hs(h as u32), man: qb, over: 0, since });
    assert_eq!(team(&w, h, true).unwrap().order, vec![(Position::QB, vec![qb])]);
    assert!(team(&w, h, false).unwrap().order.is_empty(), "the junior varsity has its own quarterback");
}
