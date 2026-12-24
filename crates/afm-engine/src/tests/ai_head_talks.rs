//! What happens on teams that aren't yours (people gap 14, 2026-12-23): an
//! AI head coach sits down with his unhappy players at every college, NFL
//! club and high school (`talks::day`, `ai_talks`), and a close friend
//! leaving hurts the man who stayed on every roster (`ties::week`).

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::folk::{Team, talks, ties};
use crate::world::{Stage, World};

fn monday(from: Date) -> Date {
    (0..7).map(|k| from.add(k)).find(|d| d.weekday() == Weekday::Mon).unwrap()
}

/// Six men unhappy on every team of a level, by index, with a head coach
/// they know: (team, coach, men).
fn sour(w: &mut World, teams: Vec<(Team, Option<usize>)>) -> Vec<(Team, usize, Vec<usize>)> {
    let mut out = Vec::new();
    for (t, c) in teams {
        let Some(c) = c else { continue };
        let men: Vec<usize> = t.roster(w).into_iter().take(6).collect();
        if men.len() < 6 {
            continue;
        }
        for (k, &i) in men.iter().enumerate() {
            let p = &mut w.people[i];
            // The unhappiest first, then two under the line, two over it.
            p.mood = [-0.9, -0.8, -0.5, -0.4, -0.25, 0.1][k];
            p.trust = 0.5;
            p.trust_in = c as u32;
        }
        out.push((t, c, men));
    }
    out
}

/// One Monday of talks for these teams: the mean move of the two unhappiest
/// (trust, mood), with nobody else touched and none of yours.
fn talked(w: &mut World, teams: Vec<(Team, Option<usize>)>, d: Date) -> (f32, f32) {
    let set = sour(w, teams);
    let mine = Team::seat(w);
    let before: Vec<(f32, f32)> = w.people.iter().map(|p| (p.trust, p.mood)).collect();
    w.today = d;
    talks::day(w, d);
    let (mut n, mut dt, mut dm) = (0, 0.0, 0.0);
    for (t, _, men) in &set {
        for (k, &i) in men.iter().enumerate() {
            let (a, b) = (w.people[i].trust - before[i].0, w.people[i].mood - before[i].1);
            if Some(*t) == mine || k >= 2 {
                assert!(a == 0.0 && b == 0.0, "{t:?} man {k}: trust {a}, mood {b}");
            } else {
                n += 1;
                dt += a;
                dm += b;
            }
        }
    }
    assert!(n >= 20, "{n} talks");
    (dt / n as f32, dm / n as f32)
}

#[test]
fn nfl_head_coaches_sit_down_with_their_unhappiest_men() {
    let mut w = seat("nfl");
    let teams = |w: &World| (0..w.clubs.len()).map(|t| (Team::Nfl(t), w.nfl[t].head_coach)).collect::<Vec<_>>();
    let d = monday(w.dates.nfl_kickoff.add(14));
    let v = teams(&w);
    let (dt, dm) = talked(&mut w, v, d);
    assert!(dt > 0.0 && dm > 0.0, "most talks help: trust {dt}, mood {dm}");
    // His trust is in the coach who left: the new man moves his mood only.
    let v = teams(&w);
    let set = sour(&mut w, v);
    for (_, _, men) in &set {
        for &i in men {
            w.people[i].trust_in = u32::MAX;
        }
    }
    let d = d.add(7);
    w.today = d;
    talks::day(&mut w, d);
    assert!(set.iter().flat_map(|x| &x.2).all(|&i| w.people[i].trust == 0.5));
}

#[test]
fn high_school_head_coaches_do_too() {
    let mut w = seat("hs");
    w.add_class_aged(17);
    let pool: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    let coached: Vec<usize> =
        (0..w.high_schools.len()).filter(|&h| w.high_schools[h].coach.is_some()).take(pool.len() / 6).collect();
    for (k, men) in pool.as_chunks::<6>().0.iter().enumerate().take(coached.len()) {
        let h = coached[k];
        w.high_schools[h].roster = men.to_vec();
        for &i in men {
            w.people[i].hs = h;
        }
    }
    let d = monday(w.dates.fall_camp.add(35));
    let teams = coached.iter().map(|&h| (Team::High(h), w.high_schools[h].coach)).collect();
    let (dt, dm) = talked(&mut w, teams, d);
    assert!(dt > 0.0 && dm > 0.0, "most talks help: trust {dt}, mood {dm}");
}

#[test]
fn a_friend_leaving_hurts_on_every_roster() {
    let mut w = seat("college");
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&t| w.clubs[t].roster.len() >= 4).take(2).collect();
    let (x, y) = (clubs[0], clubs[1]);
    let men: Vec<usize> = w.clubs[x].roster.iter().copied().take(4).collect();
    let id: Vec<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
    ties::bond(&mut w, id[0], id[1], 45);
    ties::bond(&mut w, id[2], id[3], 45);
    for &i in &men {
        w.people[i].mood = 0.0;
    }
    let mut d = monday(w.dates.nfl_kickoff.add(8));
    w.today = d;
    ties::day(&mut w, d);
    assert!(men.iter().all(|&i| w.people[i].mood == 0.0), "both still there");
    // One is traded, the other's friend is cut: only the men who stayed
    // feel it, once.
    w.clubs[x].roster.retain(|&i| i != men[1] && i != men[3]);
    w.clubs[y].roster.push(men[1]);
    for _ in 0..2 {
        d = d.add(7);
        w.today = d;
        ties::day(&mut w, d);
    }
    let mood: Vec<f32> = men.iter().map(|&i| w.people[i].mood).collect();
    assert!((mood[0] + 0.12).abs() < 1e-6 && mood[1] == 0.0, "the trade: {mood:?}");
    assert!((mood[2] + 0.12).abs() < 1e-6 && mood[3] == 0.0, "the cut: {mood:?}");
    assert_eq!(talks::friend_gone(&w, id[0]), Some(id[1]), "his coach can talk to him about it");
}

#[test]
fn the_first_look_at_a_world_brings_no_old_news() {
    let mut w = seat("nfl");
    let t = (0..w.clubs.len()).find(|&t| w.clubs[t].roster.len() >= 2).unwrap();
    let (i, j) = (w.clubs[t].roster[0], w.clubs[t].roster[1]);
    let (a, b) = (w.people[i].player.id, w.people[j].player.id);
    ties::bond(&mut w, a, b, 45);
    w.people[i].mood = 0.0;
    w.clubs[t].roster.retain(|&k| k != j);
    let d = monday(w.today);
    w.today = d;
    ties::day(&mut w, d);
    assert!(w.people[i].mood == 0.0 && talks::friend_gone(&w, a).is_none());
}
