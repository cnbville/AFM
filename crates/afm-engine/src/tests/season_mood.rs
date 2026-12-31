//! Mood follows the season being played (`world/folk/season_mood.rs`):
//! results against hopes move every man and his room, the season fades once
//! the games stop, and a lost job hurts at any team, but never for a game a
//! man missed hurt or a spot he only filled in.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::folk::Team;
use crate::world::folk::season_mood::{self, Played, Shares};
use crate::world::folk::talks::{self, Reason};
use crate::world::people;
use crate::world::{Stage, World};
use std::collections::HashMap;

/// Two college programs of `n` linebackers each, camp just read: yours and
/// another school's. The first half of each room starts.
fn two_rooms(n: usize) -> (World, [usize; 2], [Vec<usize>; 2]) {
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let other =
        (0..w.programs.len()).find(|&k| k != mine && w.programs[k].division == w.programs[mine].division).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let pool: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2 * n).collect();
    let rooms = [pool[..n].to_vec(), pool[n..].to_vec()];
    let mut roles = Vec::new();
    for (k, room) in [mine, other].into_iter().zip(&rooms) {
        for (x, &i) in room.iter().enumerate() {
            let role = if x < n / 2 { PlayingTime::Starter } else { PlayingTime::Backup };
            let q = &mut w.people[i];
            q.stage = Stage::College;
            q.college = Some(k);
            q.class_of = year - 1;
            q.college_seasons = 1;
            q.last_role = Some(role);
            q.player.position = Position::LB;
            q.player.personality.competitiveness = 12.0;
            q.bg.stability = 10.0;
            roles.push((i, role));
        }
        w.programs[k].roster = room.clone();
        w.programs[k].seasons.clear();
    }
    w.today = w.dates.fall_camp;
    people::college_camp_mood(&mut w, &roles);
    for &i in rooms.iter().flatten() {
        w.people[i].mood = 0.0;
        w.people[i].trust = 0.5;
    }
    (w, [mine, other], rooms)
}

/// One game a week later: did the first team win, its chance, who played.
fn game(w: &mut World, teams: [usize; 2], won: bool, chance: f64, shares: Option<&Shares>) {
    w.today = w.today.add(7);
    let g = Played { teams: teams.map(Team::College), won: Some(won), chance, margin: None, big: false };
    season_mood::played(w, &g, shares);
}

fn mood(w: &World, v: &[usize]) -> f32 {
    v.iter().map(|&i| w.people[i].mood).sum::<f32>() / v.len() as f32
}

#[test]
fn a_season_moves_every_room_and_fades_when_it_ends() {
    let (mut w, teams, rooms) = two_rooms(8);
    let was = teams.map(|k| w.programs[k].team_mood);
    for _ in 0..12 {
        game(&mut w, teams, true, 0.5, None);
    }
    // Every man felt it, on yours and on the other school's team alike.
    assert!(rooms[0].iter().all(|&i| w.people[i].mood > 0.1), "winning lifts");
    assert!(rooms[1].iter().all(|&i| w.people[i].mood < -0.1), "losing drags");
    assert!(w.programs[teams[0]].team_mood > was[0] + 0.1);
    assert!(w.programs[teams[1]].team_mood < was[1] - 0.1);
    assert!(w.people[rooms[1][0]].trust < 0.47, "and wears on their trust in the coach");
    // It says why.
    let id = w.people[rooms[0][0]].player.id;
    assert!(talks::reasons(&w, id).iter().any(|r| r.1.contains("the season is going") && r.2 > 0.05));
    // The games stop: by summer most of it is gone, good and bad.
    let low = mood(&w, &rooms[1]);
    let mut d = w.today;
    for _ in 0..240 {
        d = d.add(1);
        w.today = d;
        season_mood::month(&mut w, d);
    }
    assert!(mood(&w, &rooms[1]) > 0.3 * low, "{low} healed to {}", mood(&w, &rooms[1]));
    assert!(mood(&w, &rooms[0]).abs() < 0.08);
}

#[test]
fn a_loss_hurts_the_favorite_more() {
    let lose = |chance: f64| {
        let (mut w, teams, rooms) = two_rooms(8);
        game(&mut w, teams, false, chance, None);
        mood(&w, &rooms[0])
    };
    let (favorite, outsider) = (lose(0.9), lose(0.1));
    assert!(favorite < outsider && outsider < 0.0, "{favorite} {outsider}");
}

/// Everyone's snap share by his spot in the room: the first half all of
/// them, the rest none, with `swap` trading the first man for the last.
fn snaps(w: &World, rooms: &[Vec<usize>; 2], swap: bool) -> Shares {
    std::array::from_fn(|s| {
        let v = &rooms[s];
        let mut m: HashMap<u32, f64> = v[..v.len() / 2].iter().map(|&i| (w.people[i].player.id, 1.0)).collect();
        if swap {
            m.remove(&w.people[v[0]].player.id);
            m.insert(w.people[v[v.len() - 1]].player.id, 1.0);
        }
        m
    })
}

/// Four games as camp had it, then the change for `after` games; even
/// results, so only the places move anyone.
fn season(after: usize, edit: impl Fn(&mut World, &[Vec<usize>; 2])) -> (World, [Vec<usize>; 2]) {
    let (mut w, teams, rooms) = two_rooms(8);
    let [before, now] = [false, true].map(|x| snaps(&w, &rooms, x));
    for k in 0..4 {
        game(&mut w, teams, k % 2 == 0, 0.5, Some(&before));
    }
    edit(&mut w, &rooms);
    for k in 0..after {
        game(&mut w, teams, k % 2 == 0, 0.5, Some(&now));
    }
    (w, rooms)
}

#[test]
fn a_lost_job_hurts_at_any_team() {
    let (one, rooms) = season(1, |_, _| {});
    let (w, _) = season(2, |_, _| {});
    for v in &rooms {
        // One game out is a warning, two are a benching.
        let gap = |w: &World, i: usize| w.people[i].mood - w.people[v[1]].mood;
        assert!(gap(&one, v[0]).abs() < 0.05, "one game: {}", gap(&one, v[0]));
        assert!(gap(&w, v[0]) < -0.12, "benched: {}", gap(&w, v[0]));
        assert!(gap(&w, v[7]) > 0.12, "won the job: {}", gap(&w, v[7]));
        assert!(w.people[v[0]].trust < w.people[v[1]].trust - 0.05);
        assert_eq!(season_mood::place(&w, v[0]), Some((PlayingTime::Starter, PlayingTime::Backup)));
    }
    // On your team it is a dated reason, once.
    let notes = |i: usize, r: Reason| {
        let id = w.people[i].player.id;
        w.folk.moods.iter().find(|x| x.0 == id).map_or(0, |x| x.1.iter().filter(|n| n.1 == r as u8).count())
    };
    assert_eq!(notes(rooms[0][0], Reason::Benched), 1);
    assert_eq!(notes(rooms[0][7], Reason::JobWon), 1);
    assert_eq!(notes(rooms[1][0], Reason::Benched), 0);
}

#[test]
fn a_hurt_man_keeps_his_job_and_his_stand_in_gives_it_back() {
    let (mut w, teams, rooms) = two_rooms(8);
    let [before, now] = [false, true].map(|x| snaps(&w, &rooms, x));
    for k in 0..4 {
        game(&mut w, teams, k % 2 == 0, 0.5, Some(&before));
    }
    let ids: Vec<u32> = rooms.iter().map(|v| w.people[v[0]].player.id).collect();
    let back: Date = w.today.add(25);
    for id in ids {
        w.training.note_other_hurt(id, back, crate::game::sim::InjuryKind::Hamstring);
    }
    let trust: Vec<f32> = rooms.iter().map(|v| w.people[v[7]].trust - w.people[v[6]].trust).collect();
    for k in 0..3 {
        game(&mut w, teams, k % 2 == 0, 0.5, Some(&now));
    }
    for v in &rooms {
        assert_eq!(season_mood::place(&w, v[0]).map(|x| x.1), Some(PlayingTime::Starter));
        assert_eq!(season_mood::place(&w, v[7]).map(|x| x.1), Some(PlayingTime::Starter));
        assert!(w.people[v[7]].mood > w.people[v[6]].mood + 0.12);
    }
    for k in 0..3 {
        game(&mut w, teams, k % 2 == 1, 0.5, Some(&before));
    }
    for (v, t) in rooms.iter().zip(trust) {
        // He is back where he was, and blames nobody.
        assert_eq!(season_mood::place(&w, v[7]).map(|x| x.1), Some(PlayingTime::Backup));
        assert!((w.people[v[7]].mood - w.people[v[6]].mood).abs() < 0.05);
        assert!((w.people[v[7]].trust - w.people[v[6]].trust - t).abs() < 0.02);
    }
}

#[test]
fn a_season_ending_injury_hurts_and_the_season_survives_a_save() {
    let (mut w, teams, rooms) = two_rooms(8);
    game(&mut w, teams, false, 0.9, None);
    let (i, j) = (rooms[0][0], rooms[0][1]);
    let was = w.people[i].mood;
    let [a, b] = [i, j].map(|k| w.people[k].player.id);
    season_mood::hurt(&mut w, a, 200);
    season_mood::hurt(&mut w, b, 30);
    assert!(w.people[i].mood < was - 0.08 && w.people[i].mood < w.people[j].mood - 0.03);
    let bytes = rmp_serde::to_vec_named(&w.folk.season).unwrap();
    let read: season_mood::Seasons = crate::save::from_bytes(&bytes).unwrap();
    let feel = season_mood::feel(&w, Team::College(teams[0]));
    assert!(feel < 0.0);
    w.folk.season = read;
    assert_eq!(season_mood::feel(&w, Team::College(teams[0])), feel);
}

/// Trial 9 finding 9, at the camp read itself: an NFL starter's role part
/// could not go above zero, so 10 of 2,141 men were happy with their role.
/// The season moves every man off this read, and by February most are
/// settled, so it is counted here.
#[test]
fn a_starter_is_content_with_the_role_he_expects() {
    let (mut w, _) = super::front_office::nfl_world();
    people::pro_mood(&mut w);
    let held: Vec<_> = w.people.iter().filter(|p| p.pro.as_ref().is_some_and(|c| c.held())).collect();
    let happy = held.iter().filter(|p| p.mood_why == people::Why::HappyRole as u8).count();
    assert!(held.len() > 1_000, "{} men in the league", held.len());
    assert!(happy * 20 >= held.len(), "happy with role at camp: {happy} of {}", held.len());
}
