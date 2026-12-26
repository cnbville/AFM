//! Who has the backs in man coverage: the linebacker on the back's side, not
//! the first one in the list, and nobody who can go out is left alone.

use crate::game::scrimmage::{DSlot, back_side};
use crate::game::stats::{PlayRecord, PlayType};
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, play_game};
use crate::player::Level;

fn dropbacks(level: Level, games: u64) -> Vec<PlayRecord> {
    let t = synthetic_league(level, 4, 83);
    let mut plays = Vec::new();
    for k in 0..games {
        let (h, a) = if k % 2 == 0 { (0, 1) } else { (2, 3) };
        plays.extend(play_game(&GameSetup::new(&t[h], &t[a], level, 4100 + k)).stats.plays);
    }
    plays.retain(|p| matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) && p.coverage_man);
    plays
}

/// Whether the man at this spot has a man of his own (`Some`), and None when
/// he isn't on the field or rushes.
fn has_a_man(p: &PlayRecord, spot: DSlot) -> Option<bool> {
    let k = p.roles[1].iter().position(|&s| s == spot as u8)?;
    (p.rushed & 1 << k == 0).then_some(p.in_man & 1 << k != 0)
}

#[test]
fn the_back_belongs_to_his_side() {
    // Beside the quarterback on either side, he is that side's linebacker's
    // when he stays in or goes out there.
    for side in [1.0, -1.0] {
        for out in [side, 0.0] {
            let (has, holds) = back_side(side, out);
            assert_eq!(has, side);
            assert!(holds > 0.9, "{holds}");
        }
        // Across the formation it is about even.
        let (has, holds) = back_side(side, -side);
        assert_eq!(has, side);
        assert!((0.4..0.6).contains(&holds), "{holds}");
        // Straight behind him, mostly the side he comes out on.
        let (has, holds) = back_side(0.0, side);
        assert_eq!(has, side);
        assert!((0.6..0.9).contains(&holds), "{holds}");
    }
    assert_eq!(back_side(0.0, 0.0).1, 0.5);
}

#[test]
fn both_linebackers_have_the_back() {
    let plays = dropbacks(Level::NFL, 12);
    // Cover 1 with five defensive backs: the safety has the tight end, so of
    // the two linebackers one has the back and the other the hole.
    let (mut mike, mut will, mut one) = (0, 0, 0);
    for p in plays.iter().filter(|p| p.busts.is_empty() && p.defense_call.split(", ").next() == Some("Cover 1")) {
        if let (Some(m), Some(w)) = (has_a_man(p, DSlot::Mike), has_a_man(p, DSlot::Will)) {
            mike += u32::from(m);
            will += u32::from(w);
            one += u32::from(m || w);
        }
    }
    let n = mike + will;
    assert!(one > 100, "{one} snaps");
    for (name, k) in [("Mike", mike), ("Will", will)] {
        assert!(k * 5 > n, "the {name} has a man on {k} of {n}");
    }
}

/// Before, the robber call and two-man under left the tight end to nobody on
/// two in three, and nobody ever had a fullback.
#[test]
fn everyone_who_can_go_out_has_a_man() {
    let mut calls = 0;
    let mut short = 0;
    for level in [Level::NFL, Level::FBS] {
        for p in dropbacks(level, 8).iter().filter(|p| p.busts.is_empty()) {
            // Four rush, so seven cover five.
            let covers = p.on_field[1].len() as u32 - p.rushed.count_ones();
            if covers < 7 || p.on_field[1].len() != 11 {
                continue;
            }
            calls += 1;
            short += u32::from(p.in_man.count_ones() < 5);
        }
    }
    assert!(calls > 200, "{calls} calls");
    assert!(short * 50 < calls, "somebody was free on {short} of {calls} man calls");
}
