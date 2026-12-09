//! HS3, every boy can transfer (`docs/design/high-school-differences.md`):
//! a family move puts him at the zone school of the new home, a boy stuck
//! behind a starter can leave to play, and a high school move is counted
//! apart from his college transfers.

use crate::world::hs_transfer;
use crate::world::recruiting::high_school_transfers;
use crate::world::{Stage, World, WorldOptions};

/// A small world's schools with four classes in them, before any season.
fn schooled(seed: u32, scale: f64) -> World {
    let mut w = World::empty(WorldOptions { seed, scale, history_years: 0, start_year: 2030, ..Default::default() });
    for age in [17, 16, 15, 14] {
        w.add_class_aged(age);
    }
    w.rebuild_rosters();
    w
}

#[test]
fn a_family_move_takes_him_to_the_new_zone_school() {
    let mut w = schooled(509, 0.02);
    // February: last fall was just played, so the class graduating this
    // spring is in its last term.
    let season = w.year - 1;
    let movers: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(400).collect();
    let before: Vec<(usize, usize, i32)> =
        movers.iter().map(|&i| (w.people[i].hs, w.people[i].home_state, w.people[i].class_of)).collect();
    let moved = hs_transfer::family_moves(&mut w, &movers, season);
    // About half change school: most moves near home keep his zone school,
    // and a junior often stays for his senior season.
    assert!(moved > movers.len() / 4 && moved < 3 * movers.len() / 4, "{moved} of {}", movers.len());
    let (mut away, mut checked) = (0, 0);
    for (k, &i) in movers.iter().enumerate() {
        let p = &w.people[i];
        let (hs, home, class) = before[k];
        if p.hs == hs {
            assert_eq!(p.hs_transfers, 0);
            continue;
        }
        checked += 1;
        assert!(class > season + 1, "a senior in his last term finishes where he is");
        assert_ne!(p.hs, hs);
        assert_eq!(p.hs_transfers, 1);
        assert_eq!(p.transfers, 0, "no college transfer");
        let to = &w.high_schools[p.hs];
        assert!(!to.private, "a zone school");
        assert_eq!(p.home_state, to.state, "the family lives in its school's state");
        assert!(p.notes.last().unwrap().contains("his family moved to"), "{:?}", p.notes.last());
        assert_eq!(p.bg.school_resources, to.resources);
        away += (p.home_state != home) as usize;
    }
    assert_eq!(checked, moved);
    // About a fifth of moves cross a state line (the Census's movers).
    assert!(away > 0 && away < moved / 2, "{away} of {moved} out of state");
}

#[test]
fn a_buried_boy_can_leave_to_play() {
    let mut w = schooled(521, 0.05);
    let before: Vec<usize> = w.people.iter().map(|p| p.hs).collect();
    high_school_transfers(&mut w);
    w.rebuild_rosters();
    let moved: Vec<&crate::world::Person> =
        w.people.iter().enumerate().filter(|(i, p)| p.hs != before[*i]).map(|(_, p)| p).collect();
    assert!(!moved.is_empty());
    let buried = moved.iter().filter(|p| p.notes.iter().any(|n| n.contains("buried on"))).count();
    let up = moved
        .iter()
        .filter(|p| p.notes.iter().any(|n| n.contains("transferred from") && !n.contains("buried on")))
        .count();
    assert!(buried > 0, "boys stuck behind a starter leave to play");
    assert!(up > 0, "stronger programs pull");
    // Every move is counted as a high school transfer, never a college one.
    assert!(moved.iter().all(|p| p.hs_transfers >= 1 && p.transfers == 0));
    // A boy who left to play starts at his new school next fall.
    let year = w.year;
    for p in moved.iter().filter(|p| p.notes.iter().any(|n| n.contains("buried on"))) {
        let starters = crate::league::depth_slots(p.player.position).starters;
        let ahead = w.high_schools[p.hs]
            .roster
            .iter()
            .filter(|&&j| {
                let q = &w.people[j];
                q.player.id != p.player.id
                    && q.player.position == p.player.position
                    && q.class_of > year
                    && q.player.overall() > p.player.overall()
            })
            .count();
        // Others may have arrived the same summer.
        assert!(ahead <= starters, "{ahead} ahead of a boy who left to play");
    }
}
