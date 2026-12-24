//! Nothing left to play for (`world::rest`): what each club can still get,
//! who sits, the beaten club's young quarterback, and your own choice.

use crate::calendar::{Date, Level};
use crate::game::stats::StatLine;
use crate::positions::Position;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::scene::{self, Kind};
use crate::world::folk::season_mood::could_play;
use crate::world::nfl_year::{self, NflSeason};
use crate::world::pro::{self, Status, games};
use crate::world::rest::{self, OUT, Race, Rest};
use crate::world::season::key_uniform;

/// Plays a season's weeks up to `to` by coin flips drawn from `seed`.
fn played(s: &mut NflSeason, to: usize, seed: u64) {
    for k in 0..to {
        for g in 0..s.weeks[k].len() {
            if s.slots[k][g].played {
                continue;
            }
            let (h, a) = s.weeks[k][g];
            let home = key_uniform(seed ^ (k as u64) << 32, g as u64) < 0.5;
            let (win, lose) = if home { (h, a) } else { (a, h) };
            s.wins[win] += 1;
            s.losses[lose] += 1;
            s.div_wins[win] += u32::from(s.div[h] == s.div[a]);
            s.results.push((h as u8, a as u8, if home { 1 } else { -1 }));
            s.slots[k][g].played = true;
        }
    }
}

/// A tiny world, you an NFL head coach, with this season's games drawn up
/// to the last week and today its Wednesday.
fn last_week() -> (World, usize) {
    let mut w = super::legacy::seat("nfl");
    let mut s = nfl_year::new_season(&w);
    s.z = vec![0.0; w.nfl.len()];
    s.staff = s.z.clone();
    s.started = true;
    w.nfl_season = Some(s);
    let d = w.dates.schedule_release;
    nfl_year::build_schedule(&mut w, d);
    let s = w.nfl_season.as_mut().unwrap();
    let last = s.weeks.len() - 1;
    played(s, last, 5);
    let first = s.slots[last].iter().map(|x| x.at.date).min().unwrap();
    let mut wed = first;
    while wed.weekday() != crate::calendar::Weekday::Wed {
        wed = wed.add(-1);
    }
    w.today = wed;
    let Some((Level::Nfl, t)) = w.seat_team() else { panic!("an NFL seat") };
    (w, t)
}

/// The day `t` plays its last game.
fn game_day(w: &World, t: usize) -> Date {
    let s = w.nfl_season.as_ref().unwrap();
    let k = s.weeks.len() - 1;
    let g = s.weeks[k].iter().position(|&(h, a)| h == t || a == t).unwrap();
    s.slots[k][g].at.date
}

fn put_race(w: &mut World, t: usize, r: Race) {
    let n = w.nfl.len();
    let today = w.today;
    let s = w.nfl_season.as_mut().unwrap();
    s.stretch.day = Some(today);
    s.stretch.race.resize(n, Race::default());
    s.stretch.rest.resize(n, Rest::default());
    s.stretch.trial.resize(n, None);
    s.stretch.race[t] = r;
}

const LOCKED: Race = Race { best: 5, worst: 5, chance: 1.0, place_open: false };

/// Two of a club's men made quarterbacks: a veteran who starts and a young
/// second-round pick behind him.
fn quarterbacks(w: &mut World, t: usize) -> (usize, usize) {
    for i in w.clubs[t].roster.clone() {
        if w.people[i].player.position == Position::QB {
            w.people[i].player.position = Position::TE;
        }
    }
    let ok: Vec<usize> = w.clubs[t].roster.iter().copied().filter(|&i| games::can_dress(w, i)).take(2).collect();
    let [a, b] = ok[..] else { panic!("two healthy men") };
    w.people[a].player.position = Position::QB;
    w.people[b].player.position = Position::QB;
    let (vet, young) = if w.people[a].player.overall() >= w.people[b].player.overall() { (a, b) } else { (b, a) };
    let year = w.year;
    let v = w.people[vet].pro.as_mut().unwrap();
    v.first_year = year - 8;
    let y = w.people[young].pro.as_mut().unwrap();
    (y.first_year, y.draft) = (year - 1, Some((year - 1, 2, 40, t)));
    y.seasons.clear();
    pro::order_depth(w, t);
    (vet, young)
}

#[test]
fn the_race_holds_every_way_the_last_week_can_go() {
    let (w, _) = last_week();
    let s = w.nfl_season.as_ref().unwrap();
    let race = rest::read(&w, s);
    let n = s.weeks.len();
    let (mut seen, mut wrong) = (0, 0);
    for seed in 0..60 {
        let mut end = s.clone();
        played(&mut end, n, 900 + seed);
        let (_, seeds) = nfl_year::field(&w, &end);
        for (t, r) in race.iter().enumerate().filter(|(t, _)| s.active[*t]) {
            let got = seeds[t].map_or(OUT, |k| k as u8);
            seen += 1;
            wrong += usize::from(!(r.best <= got && got <= r.worst));
            assert!(!r.clinched() || r.chance == 1.0);
            assert!(!r.locked() || r.settled(), "a locked seed has nothing open: {r:?}");
        }
    }
    // A corner of the bracket one season in hundreds reaches can be missed.
    assert!(wrong * 200 < seen, "{wrong} of {seen} outside the read");
    // Seven a conference are in on average, and somebody is out.
    let sum: f32 = race.iter().map(|r| r.chance).sum();
    assert!((sum - w.rules.nfl_playoff_teams as f32).abs() < 0.01, "{sum}");
    assert!(race.iter().any(|r| r.best == OUT && r.done()));
    // The season over, every seed is what it is.
    let mut end = s.clone();
    played(&mut end, n, 77);
    let (_, seeds) = nfl_year::field(&w, &end);
    for (r, k) in rest::read(&w, &end).iter().zip(&seeds) {
        assert_eq!(r.best, k.map_or(OUT, |k| k as u8));
        assert_eq!(r.best, r.worst);
    }
}

#[test]
fn a_man_held_out_goes_behind_the_men_who_play() {
    let (mut w, mine) = last_week();
    let t = (0..w.clubs.len()).filter(|&t| t != mine).max_by_key(|&t| w.clubs[t].roster.len()).unwrap();
    let (vet, young) = quarterbacks(&mut w, t);
    w.today = game_day(&w, t);
    let starts = |w: &World, i: usize| games::actives(w, t).iter().find(|x| x.0 == i).map(|x| x.1);
    assert_eq!(starts(&w, vet), Some(true));
    put_race(&mut w, t, LOCKED);
    let id = w.people[vet].player.id;
    let day = Some(w.today);
    w.nfl_season.as_mut().unwrap().stretch.rest[t] = Rest { day, men: vec![(id, 0)], share: 0.1 };
    assert_eq!(starts(&w, young), Some(true), "the backup starts");
    assert_ne!(starts(&w, vet), Some(true), "he dresses at most");
    // A series or two: he starts, with a limit.
    w.nfl_season.as_mut().unwrap().stretch.rest[t].men[0].1 = 12;
    assert_eq!(starts(&w, vet), Some(true));
    if let Some(side) = games::game_side(&w, t) {
        assert!(side.team.prep.limits.contains(&(id, 12)));
    }
    // Only that day.
    w.today = w.today.add(7);
    assert!(rest::men(&w, t).is_empty());
}

#[test]
fn a_locked_club_rests_and_the_line_moves() {
    let (mut w, mine) = last_week();
    let mut rested = 0;
    let days: Vec<Date> = {
        let s = w.nfl_season.as_ref().unwrap();
        let mut v: Vec<Date> = s.slots.last().unwrap().iter().map(|x| x.at.date).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    for g in w.nfl_season.as_mut().unwrap().slots.last_mut().unwrap() {
        g.line = Some([0.0, 44.0]);
    }
    for d in days {
        w.today = d;
        rest::day(&mut w, d);
        let s = w.nfl_season.as_ref().unwrap();
        let k = s.weeks.len() - 1;
        for (g, &(h, a)) in s.weeks[k].iter().enumerate().filter(|(g, _)| s.slots[k][*g].at.date == d) {
            for t in [h, a] {
                let r = &s.stretch.rest[t];
                if t == mine || !s.stretch.race[t].settled() {
                    assert!(r.men.is_empty(), "{t} plays for something");
                }
                assert!(r.men.len() <= rest::regulars(&w, t).0.len());
                rested += r.men.len();
                // A man held back has lost no job (`season_mood`).
                for &(id, _) in &r.men {
                    let i = crate::world::folk::person(&w, id).unwrap();
                    assert!(!could_play(&w, Team::Nfl(t), i));
                }
            }
            let line = s.slots[k][g].line.unwrap()[0] as f64;
            let gap = rest::cost(s, h, d) - rest::cost(s, a, d);
            assert!((line - gap).abs() <= 0.51, "line {line}, the men held back worth {gap:.1}");
        }
    }
    assert!(rested > 0, "somebody rests in the last week");
}

#[test]
fn a_beaten_clubs_young_quarterback_keeps_the_job() {
    let (mut w, mine) = last_week();
    let t = (0..w.clubs.len()).filter(|&t| t != mine).max_by_key(|&t| w.clubs[t].roster.len()).unwrap();
    let (vet, young) = quarterbacks(&mut w, t);
    assert_eq!(rest::young_qb(&w, t), Some((vet, young)));
    put_race(&mut w, t, Race { best: OUT, worst: OUT, ..Race::default() });
    let first = |w: &World| w.clubs[t].depth[Position::QB.index()][0];
    assert_eq!(first(&w), vet);
    w.nfl_season.as_mut().unwrap().stretch.trial[t] = Some(w.people[young].player.id);
    pro::order_depth(&mut w, t);
    assert_eq!(first(&w), young);
    if let Some(side) = games::game_side(&w, t) {
        assert_eq!(side.team.order[0], (Position::QB, vec![w.people[young].player.id]));
    }
    // The season booked, the best man is first again.
    w.nfl_season.as_mut().unwrap().booked = true;
    pro::order_depth(&mut w, t);
    assert_eq!(first(&w), vet);
    // Nobody to look at behind a young starter.
    w.people[vet].pro.as_mut().unwrap().first_year = w.year - 1;
    assert_eq!(rest::young_qb(&w, t), None);
}

#[test]
fn your_coordinator_asks_and_your_answer_is_the_lineup() {
    let (mut w, t) = last_week();
    let (vet, _) = quarterbacks(&mut w, t);
    let c = w.nfl[t].oc.or(w.nfl[t].dc).expect("a coordinator");
    // The game still matters: nothing to ask, nobody held back.
    put_race(&mut w, t, Race { best: 1, worst: 5, chance: 1.0, place_open: true });
    assert!(rest::advice(&w).is_none());
    put_race(&mut w, t, LOCKED);
    let a = rest::advice(&w).expect("the seed is locked");
    assert_eq!(a.by, Some(c));
    let id = w.people[vet].player.id;
    assert!(a.men.iter().any(|m| m.0 == id), "the quarterback leads the list");
    let today = w.today;
    let ask = |w: &mut World| {
        w.folk.scenes.retain(|s| s.kind != Kind::Proposal);
        crate::world::folk::staffing::late_season(w, today);
        w.folk.scenes.iter().find(|s| s.kind == Kind::Proposal && s.c == 4).map(|s| s.id)
    };
    let n = ask(&mut w).expect("he asks");
    crate::world::folk::staffing::late_season(&mut w, today);
    assert_eq!(w.folk.scenes.iter().filter(|s| s.c == 4).count(), 1, "once");
    let s = scene::open(&mut w, n).unwrap();
    assert!(s.lines.iter().any(|l| l.text.contains("The 5 seed is ours whatever happens")), "{:?}", s.lines);
    // Unanswered, everyone plays.
    assert!(rest::men(&w, t).is_empty());
    let pick = |w: &mut World, n, code| {
        let s = scene::open(w, n).unwrap();
        assert!(s.picks.iter().any(|p| p.code == code));
        scene::answer(w, n, code).unwrap();
    };
    pick(&mut w, n, 80);
    assert_eq!(rest::men(&w, t), a.men);
    // On game day the line hears it, and hears you change your mind.
    w.today = game_day(&w, t);
    rest::changed(&mut w);
    let cost = |w: &World| rest::cost(w.nfl_season.as_ref().unwrap(), t, w.today);
    assert!(cost(&w) > 5.0);
    w.plans.week.rest.clear();
    rest::changed(&mut w);
    assert_eq!(cost(&w), 0.0);
    w.today = today;
    let n = ask(&mut w).unwrap();
    pick(&mut w, n, 81);
    assert!(rest::men(&w, t).iter().all(|m| (rest::SERIES..=20).contains(&m.1)));
    let n = ask(&mut w).unwrap();
    pick(&mut w, n, 82);
    assert!(rest::men(&w, t).is_empty());
}

#[test]
fn out_of_it_he_asks_for_a_look_at_the_young_quarterback() {
    let (mut w, t) = last_week();
    let (vet, young) = quarterbacks(&mut w, t);
    put_race(&mut w, t, Race { best: OUT, worst: OUT, ..Race::default() });
    let today = w.today;
    if w.nfl[t].oc.is_none() {
        w.nfl[t].oc = w.nfl[t].dc;
    }
    crate::world::folk::staffing::late_season(&mut w, today);
    let n = w.folk.scenes.iter().find(|s| s.kind == Kind::Proposal && s.c == 5).expect("he asks").id;
    let s = scene::open(&mut w, n).unwrap();
    let text: String = s.lines.iter().map(|l| l.text.clone() + " ").collect();
    assert!(text.contains("round 2") && text.contains("has never started a game"), "{text}");
    assert!(s.picks.iter().any(|p| p.code == 75));
    scene::answer(&mut w, n, 75).unwrap();
    let order = w.seat_order();
    let qb = &order.iter().find(|x| x.0 == Position::QB).expect("your order at quarterback").1;
    assert_eq!(qb[0], w.people[young].player.id);
    assert_ne!(qb[0], w.people[vet].player.id);
}

#[test]
fn a_game_he_was_held_back_from_says_nothing_against_you() {
    let (mut w, t) = last_week();
    let i = *w.clubs[t]
        .roster
        .iter()
        .find(|&&i| {
            !w.people[i].player.position.is_specialist()
                && w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster)
        })
        .unwrap();
    let id = w.people[i].player.id;
    let other = w.clubs[t].roster.iter().copied().find(|&j| j != i).map(|j| w.people[j].player.id).unwrap();
    let mut stats = crate::game::stats::GameStats::default();
    stats.players[0].insert(id, StatLine { snaps_off: 12, snaps_def: 12, ..Default::default() });
    stats.players[0].insert(other, StatLine { snaps_off: 60, snaps_def: 60, ..Default::default() });
    let d = w.today;
    w.seat_games.push(crate::world::seat::SeatGame {
        date: d,
        level: Level::Nfl,
        teams: [t, (t + 1) % w.nfl.len()],
        names: ["Home".into(), "Away".into()],
        stats,
        replay: Vec::new(),
        marks: Vec::new(),
        gone: Vec::new(),
        spread: None,
        neutral: false,
        talks: Default::default(),
        whistle: None,
        mine: Some(0),
        hurt: Vec::new(),
        rested: Vec::new(),
    });
    assert_eq!(Team::seat(&w), Some(Team::Nfl(t)));
    let says = |w: &World| crate::world::folk::seen::first_now(w, i);
    assert_eq!(says(&w), Some(false), "a dozen snaps: not a starter");
    w.seat_games[0].rested = vec![id];
    assert_eq!(says(&w), None);
}
