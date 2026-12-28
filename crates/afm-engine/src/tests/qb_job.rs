//! Who starts the week after a quarterback is benched (`world::qb_job`).

use crate::calendar::Loudness;
use crate::game::pull::{Note, Span, Today, Why};
use crate::game::stats::GameStats;
use crate::positions::Position;
use crate::same::Same;
use crate::world::World;
use crate::world::nfl_year;
use crate::world::pro::{self, games};
use crate::world::qb_job::{self, Case, Change, Day, Form, Week, chance, weekly_chance};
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
    let room = [(1, 70.0), (2, 66.0), (3, 60.0)];
    let read = |subs: Vec<Note>| {
        let s = GameStats { score: [27, 13], subs, ..Default::default() };
        qb_job::day(&s, 1, &room)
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
    w.nfl_season = Some(nfl_year::new_season(&w));
    let release = w.dates.schedule_release;
    nfl_year::build_schedule(&mut w, release);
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

fn room(w: &World, men: &[usize]) -> Vec<(u32, f64)> {
    men.iter().map(|&i| (w.people[i].player.id, w.people[i].player.overall())).collect()
}

fn benched(w: &World, old: usize, new: usize, epa: f32) -> Day {
    let (out, inn) = (w.people[old].player.id, w.people[new].player.id);
    let today = Today { dropbacks: 20, attempts: 20, completions: 12, epa, ..Default::default() };
    let played = vec![(out, Today::default()), (inn, today)];
    Day {
        played,
        room: room(w, &[old, new]),
        change: Some(Change { out, inn, today }),
        won: false,
        ..Default::default()
    }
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
    let quiet = Day {
        played: vec![(id, Today::default())],
        change: None,
        won: true,
        room: room(&w, &[old, new]),
        ..Default::default()
    };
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
    let other = Day { played: vec![(w.people[old].player.id, Today::default())], won: true, ..Default::default() };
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
            qbs.sort_by(|a, b| a.overall_at(Position::QB).same_cmp(&b.overall_at(Position::QB)));
            (qbs.len() > 1).then(|| (h, qbs[0].id))
        })
        .expect("a school with two quarterbacks");
    assert!(team(&w, h, true).unwrap().order.is_empty());
    let since = w.today;
    w.qb_jobs.push(qb_job::Job { team: TeamKey::Hs(h as u32), man: qb, over: 0, since, until: None });
    assert_eq!(team(&w, h, true).unwrap().order, vec![(Position::QB, vec![qb])]);
    assert!(team(&w, h, false).unwrap().order.is_empty(), "the junior varsity has its own quarterback");
}

const WEEK: Week =
    Week { nfl: true, form: 0.0, lost: true, games: 8.0, starts: 8.0, gap: 5.0, first_rounder: false, young: false };

#[test]
fn a_run_of_poor_games_costs_him_the_job_sooner_than_one() {
    let base = weekly_chance(&WEEK);
    assert!(weekly_chance(&Week { form: -0.25, ..WEEK }) > 10.0 * base);
    assert!(weekly_chance(&Week { lost: false, ..WEEK }) < base);
    // The backup, the season and who he is count too.
    assert!(weekly_chance(&Week { gap: 15.0, ..WEEK }) < base);
    assert!(weekly_chance(&Week { young: true, ..WEEK }) > base);
    assert!(weekly_chance(&Week { first_rounder: true, ..WEEK }) < base);
    assert!(weekly_chance(&Week { games: 2.0, ..WEEK }) < base);
    // Below the NFL a staff changes sooner, less once he has had it long.
    let college = Week { nfl: false, ..WEEK };
    assert!(weekly_chance(&Week { starts: 2.0, ..college }) > weekly_chance(&college));
    assert!(weekly_chance(&college) > base);
    // One bad game says less than four of them.
    let bad = Today { dropbacks: 35, epa: -12.0, ..Default::default() };
    let mut f = Form { team: TeamKey::Nfl(0), dropbacks: 0.0, epa: 0.0, games: 0 };
    f.add(Some(&bad));
    let one = f.over(0.05);
    (0..3).for_each(|_| f.add(Some(&bad)));
    assert!(f.over(0.05) < 1.5 * one && one < 0.0, "{one} {}", f.over(0.05));
}

/// A game nobody was pulled in: the starter's dropbacks and their points.
fn quiet(w: &World, men: [usize; 2], epa: f32, won: bool) -> Day {
    let today = Today { dropbacks: 35, attempts: 32, completions: 20, epa, ..Default::default() };
    Day {
        played: vec![(w.people[men[0]].player.id, today)],
        room: room(w, &men),
        change: None,
        won,
        ..Default::default()
    }
}

/// Weeks of games for a new season each time: how often the starter has lost
/// the job within `weeks` games.
fn seasons(w: &mut World, t: TeamKey, men: [usize; 2], epa: f32, won: bool, weeks: i32) -> usize {
    let start = w.today;
    let mut lost = 0;
    for k in 0..40 {
        w.qb_forms = Default::default();
        qb_job::clear(w, t);
        for g in 0..weeks {
            w.today = start.add(g - 7 * weeks - k);
            let d = quiet(w, men, epa, won);
            qb_job::after_game(w, t, &d);
            if qb_job::holder(w, t).is_some() {
                lost += 1;
                break;
            }
        }
    }
    w.today = start;
    lost
}

#[test]
fn a_staff_benches_a_starter_who_struggles_for_weeks() {
    let (mut w, t, old, new) = club(false);
    let key = TeamKey::Nfl(t as u16);
    w.people[old].pro.as_mut().unwrap().first_year = w.year - 6;
    let good = seasons(&mut w, key, [old, new], 8.0, true, 8);
    let poor = seasons(&mut w, key, [old, new], -24.0, false, 8);
    assert!(good <= 1, "{good} of 40");
    assert!((15..=40).contains(&poor), "{poor} of 40");
}

#[test]
fn a_hurt_starter_has_his_job_back_when_he_can_play() {
    let (mut w, t, old, new) = club(false);
    let key = TeamKey::Nfl(t as u16);
    // The best of three is out hurt while the other two change places.
    let best = w.clubs[t]
        .roster
        .iter()
        .copied()
        .find(|&i| i != old && i != new && games::can_dress(&w, i))
        .expect("a third man");
    w.people[best].player.position = Position::QB;
    let mut top = w.people[old].player.clone();
    top.id = w.people[best].player.id;
    for a in crate::attributes::Attr::ALL {
        top.attributes.add(a, 8.0);
    }
    w.people[best].player = top;
    w.people[best].pro.as_mut().unwrap().out_weeks = 4;
    let today = w.today;
    let gave = (0..60).any(|k| {
        w.today = today.add(-k);
        let d = benched(&w, old, new, 6.0);
        qb_job::after_game(&mut w, key, &d);
        qb_job::holder(&w, key).is_some()
    });
    assert!(gave);
    assert_eq!(qb_job::holder(&w, key), Some(w.people[new].player.id));
    w.people[best].pro.as_mut().unwrap().out_weeks = 0;
    assert_eq!(qb_job::holder(&w, key), None);
    pro::order_depth(&mut w, t);
    assert_eq!(first(&w, t), best);
}

#[test]
fn your_word_and_your_order_hold_between_games() {
    use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
    let (mut w, t, old, new) = club(true);
    let key = TeamKey::Nfl(t as u16);
    w.people[old].pro.as_mut().unwrap().first_year = w.year - 6;
    assert!(seasons(&mut w, key, [old, new], -24.0, false, 8) > 10, "your staff decides without an order of yours");
    let ids = [old, new].map(|i| w.people[i].player.id);
    talks::promise(&mut w, PromiseTo::Player(ids[0]), PromiseKind::Start, 0);
    assert_eq!(seasons(&mut w, key, [old, new], -24.0, false, 8), 0, "you gave him your word");
    w.folk.promises.clear();
    w.set_seat_depth(Position::QB, ids.to_vec());
    w.recording = true;
    assert_eq!(seasons(&mut w, key, [old, new], -24.0, false, 8), 0, "your order stands");
    let said = w.calendar.events.values().flatten().filter(|e| e.text.contains("Your staff would turn to")).count();
    assert!(said > 10, "{said}");
}
