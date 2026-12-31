//! Who has the job when a hurt starter is healthy again (`world::fill_in`).

use crate::game::roster::{depth_chart, starters};
use crate::game::synthetic::synthetic_team;
use crate::game::{GameStats, OffScheme};
use crate::player::Level;
use crate::positions::{Position, overall_for};
use crate::same::Same;
use crate::world::World;
use crate::world::fill_in::{self, Case, Look, Seen, chance, goes_back, stands};
use crate::world::nfl_year;
use crate::world::pro::{self, games};
use crate::world::qb_job::{self, Day};
use crate::world::stories::TeamKey;

const EVEN: Case = Case { pos: Position::CB, missed: 2.0, starts: 5.0, play: [0.0; 2], won: 0.5, gap: 4.0 };

#[test]
fn the_staff_weighs_what_the_real_ones_do() {
    for pos in [Position::QB, Position::CB, Position::OT] {
        let even = Case { pos, ..EVEN };
        let base = chance(&even);
        assert!((0.02..0.4).contains(&base), "{pos:?} {base}");
        // The longer he is out and the shorter he had the job.
        assert!(chance(&Case { missed: 7.0, ..even }) > base);
        assert!(chance(&Case { starts: 12.0, ..even }) < base);
        // How each has played, and who the better man is.
        assert!(chance(&Case { play: [-1.0, 0.0], ..even }) > base);
        assert!(chance(&Case { play: [1.0, 0.0], ..even }) < base);
        assert!(chance(&Case { play: [0.0, 1.5], ..even }) > base);
        assert!(chance(&Case { play: [0.0, -1.5], ..even }) < base);
        assert!(chance(&Case { gap: 14.0, ..even }) < base);
    }
    // A star is back whatever the other did.
    assert!(chance(&Case { play: [2.0, 1.0], gap: 18.0, starts: 9.0, ..EVEN }) < 0.02);
    assert!(goes_back(10.0, 0.0) > goes_back(0.0, 0.0));
    assert!(goes_back(5.0, -1.0) > goes_back(5.0, 1.0));
    // Two snaps say less than two games.
    assert!(stands(Position::CB, 4.0, 2.0, 0.05) < stands(Position::CB, 120.0, 60.0, 0.05));
}

#[test]
fn an_option_teams_third_back_had_a_starting_place() {
    // The job a hurt man may lose is a start in this team's own offense.
    for (scheme, starts) in [(OffScheme::Option, (3, 2)), (OffScheme::WestCoast, (1, 3))] {
        let team = synthetic_team("Team", Level::FBS, 0.0, scheme, 5);
        let look = fill_in::look(&GameStats::default(), 0, &team, &depth_chart(&team, 99.0));
        let start = |pos| look.men.iter().filter(|m| m.pos == pos && m.start).count();
        assert_eq!((start(Position::RB), start(Position::WR)), starts, "{scheme:?}");
    }
}

/// A tiny NFL in season, a club, and at a position with a man to spare the
/// best starter and the man who starts without him.
pub(super) fn club(yours: bool, pos: Position) -> (World, usize, usize, usize) {
    let mut w = super::legacy::seat("nfl");
    w.nfl_season = Some(nfl_year::new_season(&w));
    let release = w.dates.schedule_release;
    nfl_year::build_schedule(&mut w, release);
    w.today = w.dates.thanksgiving;
    let mine = w.seat_team().unwrap().1;
    let t = if yours { mine } else { (0..w.nfl.len()).find(|&t| t != mine && w.clubs[t].roster.len() > 40).unwrap() };
    let n = starters(pos);
    // Exactly one man more than starts: the club's best there, so nobody
    // from another position is ahead of them.
    let all = w.clubs[t].roster.clone();
    let mut men: Vec<usize> = all.iter().copied().filter(|&i| games::can_dress(&w, i)).collect();
    men.sort_by(|&a, &b| {
        let r = |i: usize| overall_for(pos, &w.people[i].player.attributes);
        r(b).same_cmp(&r(a)).then(a.cmp(&b))
    });
    men.truncate(n + 1);
    assert_eq!(men.len(), n + 1);
    for i in all {
        if w.people[i].player.position == pos {
            w.people[i].player.position = Position::TE;
        }
    }
    for &i in &men {
        w.people[i].player.position = pos;
    }
    pro::order_depth(&mut w, t);
    men.sort_by(|&a, &b| {
        let r = |i: usize| {
            let p = &w.people[i].player;
            // As the game reads them: a quarterback by what the club holds him for.
            p.overall() + crate::training::impression(&p.train) + pro::held_for(&w, t, i)
        };
        r(b).same_cmp(&r(a))
    });
    (w, t, men[0], men[n])
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// The club's men as they lined up without `out`.
fn day(w: &World, t: usize, film: f32) -> Day {
    let side = games::game_side(w, t).unwrap();
    let chart = depth_chart(&side.team, 99.0);
    let men = side.team.players.iter().enumerate().map(|(k, p)| {
        let start = chart.list(p.position).iter().take(starters(p.position)).any(|&i| i == k);
        let rated = p.overall_at(p.position) + p.impression;
        Seen {
            id: p.id,
            pos: p.position,
            rated,
            start,
            snaps: if start { 60 } else { 0 },
            film: film * start as u8 as f32,
        }
    });
    Day { look: Look { men: men.collect(), won: true }, ..Default::default() }
}

pub(super) fn starts(w: &World, t: usize, i: usize) -> bool {
    let side = games::game_side(w, t).unwrap();
    let pos = w.people[i].player.position;
    let list = depth_chart(&side.team, 99.0);
    list.list(pos).iter().take(starters(pos)).any(|&k| side.team.players[k].id == id(w, i))
}

/// Over many times out, a staff goes both ways, the news is told once and
/// what it decided stands.
#[test]
fn a_hurt_starter_may_have_to_win_his_job_back() {
    for pos in [Position::QB, Position::CB, Position::OT] {
        let (mut w, t, old, new) = club(false, pos);
        let key = TeamKey::Nfl(t as u16);
        let first = w.today.add(-60);
        let (mut kept, mut back) = (0, 0);
        for k in 0..60 {
            w.fill_ins = Default::default();
            qb_job::clear(&mut w, key);
            w.today = first.add(k);
            assert!(starts(&w, t, old) && !starts(&w, t, new), "{pos:?}");
            for week in 0..4 {
                w.people[old].pro.as_mut().unwrap().out_weeks = 4 - week;
                w.today = first.add(k + 7 * week as i32);
                assert!(starts(&w, t, new));
                let d = day(&w, t, 6.0);
                qb_job::after_game(&mut w, key, &d);
            }
            let f = w.fill_ins.list();
            assert_eq!(f.len(), 1, "{pos:?} {f:?}");
            assert_eq!((f[0].out, f[0].man, f[0].missed, f[0].games), (id(&w, old), id(&w, new), 4, 4));
            // Healthy again.
            w.people[old].pro.as_mut().unwrap().out_weeks = 0;
            w.today = w.today.add(7);
            fill_in::day(&mut w);
            let sits = !starts(&w, t, old);
            assert_eq!(sits, w.fill_ins.list()[0].keeps);
            assert_eq!(starts(&w, t, new), sits);
            // The club's own chart: his front office may read the two another
            // way, but the man who sits is behind the man who kept the job.
            let chart = |w: &mut World| {
                pro::order_depth(w, t);
                w.clubs[t].depth[pos.index()][..starters(pos)].to_vec()
            };
            let fills = std::mem::take(&mut w.fill_ins);
            let usual = chart(&mut w);
            w.fill_ins = fills;
            let now = chart(&mut w);
            if sits {
                assert!(now.contains(&new) && !now.contains(&old), "{pos:?}");
            } else {
                assert_eq!(now, usual, "{pos:?}");
            }
            let d = day(&w, t, 6.0);
            qb_job::after_game(&mut w, key, &d);
            if sits {
                kept += 1;
                if starts(&w, t, new) {
                    // A new season starts from the ratings.
                    let today = w.today;
                    w.today = today.add(300);
                    assert!(starts(&w, t, old));
                    w.today = today;
                }
            } else {
                back += 1;
                assert!(w.fill_ins.list().is_empty(), "the job is his again");
            }
        }
        assert!(kept > 0 && back > 0, "{pos:?}: {kept} stayed out, {back} came back");
    }
}

/// At your club your own chart decides, and your staff says what it would do.
#[test]
fn your_own_chart_decides() {
    let (mut w, t, old, new) = club(true, Position::CB);
    w.recording = true;
    let key = TeamKey::Nfl(t as u16);
    let (first, seed) = (w.today.add(-60), w.options.seed);
    let mut said = [0; 2];
    for k in 0..120 {
        w.fill_ins = Default::default();
        w.seat_depth.clear();
        w.today = first.add(k % 40);
        if k >= 60 {
            let mut ids = vec![id(&w, old), id(&w, new)];
            let more = w.clubs[t].depth[Position::CB.index()].iter().map(|&i| id(&w, i)).filter(|x| !ids.contains(x));
            ids.splice(1..1, more.collect::<Vec<_>>());
            w.set_seat_depth(Position::CB, ids);
        }
        w.people[old].pro.as_mut().unwrap().out_weeks = 1;
        let d = day(&w, t, 6.0);
        // Other luck each time, and the club's own read of its men as it is.
        w.options.seed = seed.wrapping_add(k as _);
        qb_job::after_game(&mut w, key, &d);
        w.people[old].pro.as_mut().unwrap().out_weeks = 0;
        w.calendar.events.remove(&w.today);
        fill_in::day(&mut w);
        fill_in::day(&mut w);
        w.options.seed = seed;
        let keeps = w.fill_ins.list().iter().any(|f| f.keeps);
        assert_eq!(starts(&w, t, old), !keeps || k >= 60);
        let name = w.people[old].name.clone();
        let events = w.calendar.events.get(&w.today).into_iter().flatten();
        let news: Vec<_> = events.filter(|e| e.text.contains(&name) && e.text.contains("is healthy")).collect();
        assert_eq!(news.len(), keeps as usize, "told once");
        for e in news {
            assert_eq!(e.text.contains("Your depth chart decides"), k >= 60, "{}", e.text);
            assert!(e.text.contains("corner"), "{}", e.text);
            said[(k >= 60) as usize] += 1;
        }
    }
    assert!(said[0] > 0 && said[1] > 0, "{said:?}");
}
