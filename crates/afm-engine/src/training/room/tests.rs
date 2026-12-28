//! What the men beside him do to a man's own hours, on a small generated
//! league: the worker who lifts, the starter who coasts, the team that
//! carries it.

use super::*;
use crate::attributes::Attr;
use crate::positions::Position;
use crate::same::Same;
use crate::tests::legacy;
use crate::training::hours::{self, Cause, Own, everyone, level};
use crate::world::folk::bonds;

/// A club's receivers in an open career, the best first, all of them men of
/// middling makeup and 27 years old; `w` with them.
fn receivers() -> (World, Vec<usize>) {
    let mut w = legacy::seat("nfl");
    w.start_open_development();
    let mut room: Vec<usize> = w.training_team().unwrap().roster;
    room.retain(|&i| w.people[i].player.position == Position::WR);
    room.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()));
    assert!(room.len() >= 5, "{}", room.len());
    let usual = f64::from(hours::usual(&w)[Level::NFL as usize]);
    for &i in &room {
        works(&mut w, i, usual);
        w.people[i].player.age = 27;
    }
    (w, room)
}

/// Makes a man one whose drive is `drive`, with a middling voice.
fn works(w: &mut World, i: usize, drive: f64) {
    let p = &mut w.people[i].player.personality;
    p.work_ethic = 10.0 + 3.5 * drive / 0.3;
    p.traits.set(Trait::Professionalism, 10.0);
    p.traits.set(Trait::Leadership, 10.0);
}

fn usual(w: &World) -> f64 {
    f64::from(hours::usual(w)[Level::NFL as usize])
}

/// What his room does to each of `men`, and their hours.
fn rooms(w: &World, men: &[usize]) -> Vec<(Room, Own)> {
    let all = everyone(w);
    men.iter().map(|&i| (all[i].unwrap().spot.unwrap().room, all[i].unwrap())).collect()
}

#[test]
fn the_best_worker_lifts_the_others_and_never_himself() {
    let (mut w, room) = receivers();
    let before = rooms(&w, &room);
    assert!(before.iter().all(|r| r.0 == Room::default()), "usual men move nobody: {before:?}");
    let star = usual(&w) + 1.0;
    works(&mut w, room[0], star);
    w.people[room[0]].player.personality.traits.set(Trait::Leadership, 16.0);
    let after = rooms(&w, &room);
    assert_eq!(after[0].0, Room::default(), "he moves himself");
    for (r, own) in &after[1..] {
        assert_eq!((r.lifter, r.puller), (Some(room[0] as u32), None));
        assert!((0.1..=LIFT).contains(&f64::from(r.lift)), "{r:?}");
        assert!(own.parts[Cause::Room as usize] > 0.1);
    }
    // Nobody listens to a man without a voice, and one who works as hard
    // already has little to learn from him.
    w.people[room[0]].player.personality.traits.set(Trait::Leadership, 5.0);
    assert_eq!(rooms(&w, &room)[1].0, Room::default());
    w.people[room[0]].player.personality.traits.set(Trait::Leadership, 16.0);
    works(&mut w, room[1], star);
    let both = rooms(&w, &room);
    assert!(both[1].0.lift < 0.5 * both[2].0.lift, "{both:?}");
    // His own nature is what it was.
    assert_eq!(w.people[room[2]].player.personality.work_ethic, {
        let (w, room) = receivers();
        w.people[room[2]].player.personality.work_ethic
    });
}

/// Cain, 2026-12-26: "how much depends on the level of the teammates".
#[test]
fn a_starter_who_coasts_costs_a_bad_team_more_than_a_contender() {
    let (mut w, room) = receivers();
    let coasts = usual(&w) - 1.0;
    works(&mut w, room[0], coasts);
    let ours = w.training_team().unwrap().roster;
    let typical: Vec<f64> = ours.iter().map(|&i| w.people[i].player.overall()).collect();
    let spread = f64::from(hours::spots(&w, hours::usual(&w)).1.spread[Level::NFL as usize]);
    // Every other man on the team this much better or worse, until his
    // starters stand where a team of that kind does.
    let mut pull = |by: f64| {
        for (&i, _) in ours.iter().zip(&typical).filter(|x| !room.contains(x.0)) {
            for a in Attr::ALL {
                let had = w.people[i].player.attributes.get(a);
                w.people[i].player.attributes.set(a, (had + by).clamp(1.0, 99.0));
            }
        }
        rooms(&w, &room)[1].0
    };
    let usual = pull(0.0);
    let (good, bad) = (pull(2.0 * spread), pull(-4.0 * spread));
    assert_eq!((usual.puller, good.lifter), (Some(room[0] as u32), None));
    assert!(good.pull < usual.pull && usual.pull < bad.pull, "{good:?} {usual:?} {bad:?}");
    assert!(good.pull < 0.5 * bad.pull, "{good:?} {bad:?}");
    // The brief's three teams, for a man who has all of it land on him: five
    // hours become 4.9, 4.4 and 4.0.
    let league = Rooms { spread: [2.0; 5], around: [vec![], vec![], vec![0.0]], ..Default::default() };
    for (z, left) in [(1.5, 4.9), (0.0, 4.4), (-1.5, 4.0)] {
        // The typical starter himself, among 22 whose others average `z`.
        let side = Side { sum: z * 2.0 * 22.0, men: 22.0 };
        let five = 5.0 * (-PULL * league.slack(Level::NFL, (2, 0), side, 0.0)).same_exp();
        assert!((five - left).abs() < 0.06, "{z}: {five}");
    }
    // A coaster nobody plays costs his room nothing.
    let (mut w, room) = receivers();
    works(&mut w, *room.last().unwrap(), coasts);
    assert!(rooms(&w, &room).iter().all(|r| r.0.pull == 0.0));
}

#[test]
fn a_worker_and_a_coaster_in_one_room_add_up() {
    let (mut w, room) = receivers();
    let mid = usual(&w);
    works(&mut w, room[0], mid - 1.0);
    let pull = rooms(&w, &room)[2].0;
    works(&mut w, room[1], mid + 1.0);
    w.people[room[1]].player.personality.traits.set(Trait::Leadership, 16.0);
    let both = rooms(&w, &room);
    let r = both[2].0;
    assert_eq!((r.lifter, r.puller), (Some(room[1] as u32), Some(room[0] as u32)));
    assert!((r.pull - pull.pull).abs() < 0.01, "{r:?} {pull:?}");
    assert!((both[2].1.parts[Cause::Room as usize] - f64::from(r.lift - r.pull)).abs() < 1e-9);
    // Each of them feels only the other.
    assert_eq!((both[0].0.puller, both[1].0.lifter), (None, None));
}

/// The young feel their room more than a veteran, and a professional minds
/// a coaster less.
#[test]
fn the_young_feel_it_more_and_a_professional_less() {
    let (mut w, room) = receivers();
    let mid = usual(&w);
    works(&mut w, room[0], mid - 1.0);
    w.people[room[1]].player.age = 22;
    w.people[room[2]].player.age = 32;
    w.people[room[3]].player.personality.traits.set(Trait::Professionalism, 17.0);
    w.people[room[3]].player.personality.work_ethic -= 7.0 / 3.0;
    let r = rooms(&w, &room);
    assert!(r[1].0.pull > r[4].0.pull && r[4].0.pull > r[2].0.pull, "{r:?}");
    assert!(r[3].0.pull < r[4].0.pull, "{r:?}");
}

/// Every room of the league goes by the same rule, and the level's usual
/// man works what he worked without it.
#[test]
fn every_team_has_its_rooms_and_no_level_moves() {
    let (w, _) = receivers();
    let all = everyone(&w);
    let felt = hours::spots(&w, hours::usual(&w)).1.felt;
    let (mut sum, mut men, mut moved) = (0.0, 0.0, 0);
    for (i, own) in all.iter().enumerate().filter(|x| level(&w.people[x.0], &w.programs) == Some(Level::NFL)) {
        let own = own.unwrap();
        sum += own.parts[Cause::Drive as usize] + own.parts[Cause::Room as usize];
        men += 1.0;
        let r = own.spot.unwrap().room;
        moved += usize::from(r.moves().abs() > 0.02);
        assert!(r.lifter != Some(i as u32) && r.puller != Some(i as u32));
        assert!((0.0..=LIFT + 1e-6).contains(&f64::from(r.lift)));
        assert!((0.0..=1.3 * PULL).contains(&f64::from(r.pull)));
    }
    assert!((sum / men).abs() < 1e-4, "the league moved by {}", sum / men);
    assert!(moved as f64 > 0.05 * men, "{moved} of {men} feel their room");
    assert!(felt[Level::NFL as usize].abs() < 0.05, "{felt:?}");
}

/// The page and the board name a man once your staff has worked with him.
#[test]
fn your_staff_names_him_once_it_has_seen_him_work() {
    let (mut w, room) = receivers();
    let mid = usual(&w);
    works(&mut w, room[0], mid - 1.0);
    let rooms = hours::spots(&w, hours::usual(&w)).1;
    w.career.as_mut().unwrap().rooms = Some(rooms);
    let id = w.people[room[0]].player.id;
    let coach = bonds::coaches_of(&w, room[0])[0].0;
    w.folk.bonds.by.insert(id, Vec::new());
    let why = |w: &World| {
        let own = crate::training::seat::hours_of(w, room[1]).unwrap();
        hours::reasons(w, room[1], &own).into_iter().map(|r| r.words).collect::<Vec<_>>().join(" ")
    };
    let pulls = |w: &World| movers(w).into_iter().find(|m| m.man == room[0]);
    let name = w.people[room[0]].name.clone();
    assert!(why(&w).contains("hasn't seen enough") && !why(&w).contains(&name), "{}", why(&w));
    assert_eq!(pulls(&w), None);
    let bond = bonds::Bond {
        coach: coach as u32,
        close: 0.2,
        best: 0.2,
        trust: 0.5,
        fit: 1.0,
        met: bonds::Met::Inherited,
        flags: 0,
        weeks: SEEN,
    };
    w.folk.bonds.by.insert(id, vec![bond]);
    assert!(why(&w).contains(&format!("{name} starts without putting in the work")), "{}", why(&w));
    let m = pulls(&w).unwrap();
    assert!(!m.lifts && m.others >= 4, "{m:?}");
}
