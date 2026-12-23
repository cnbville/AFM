//! The portal's bar inside FBS by tier (2026-12-23, thread "Let top Group
//! of 5 teams compete"): a program calls an entrant only if his play clears
//! the weakest quarter of the starters at its own level, and inside FBS the
//! level is the tier. Before, every FBS school read the bar of all FBS
//! starters, so a Group of 5 school held a power backup who would start for
//! it to a bar it doesn't keep, and two power leavers in three went below
//! FBS (real about one in eight).

use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::data::Division;
use crate::world::recruiting::{fbs_tier, level_rank};
use crate::world::{Stage, World};

/// Every college starter's mark cleared, then eight Group of 5 and eight
/// power receivers named starters with their season's play.
fn starters(w: &mut World) -> (usize, usize) {
    let year = w.year;
    for p in w.people.iter_mut() {
        if p.stage == Stage::College {
            p.last_role = Some(PlayingTime::Backup);
        }
    }
    let fbs = |w: &World, power: bool| {
        (0..w.programs.len())
            .find(|&j| {
                let p = &w.programs[j];
                p.division == Division::FBS
                    && p.power_conference(year) == power
                    && !crate::world::ncaa::service_academy(p)
                    && p.roster.iter().filter(|&&i| w.people[i].stage == Stage::College).count() >= 8
            })
            .expect("an FBS program of that tier with a roster")
    };
    let (g5, p4) = (fbs(w, false), fbs(w, true));
    for (j, base) in [(g5, 50.0), (p4, 60.0)] {
        let men: Vec<usize> =
            w.programs[j].roster.iter().copied().filter(|&i| w.people[i].stage == Stage::College).take(8).collect();
        for (n, i) in men.into_iter().enumerate() {
            let p = &mut w.people[i];
            p.college = Some(j);
            p.player.position = Position::WR;
            p.last_role = Some(PlayingTime::Starter);
            p.last_performance = Some(base + n as f64).into();
        }
    }
    (g5, p4)
}

#[test]
fn a_group_of_5_school_reads_the_bar_of_group_of_5_starters() {
    let mut w = crate::tests::legacy::seat("college");
    let (g5, p4) = starters(&mut w);
    let close = w.today.add(15);
    crate::world::recruiting::portal_open(&mut w, crate::world::clock::PortalWindow::Winter, close);
    let mk = w.portal_market.as_ref().expect("the window's market");
    let k = Position::WR.index();
    // The weakest quarter of 50..57 is 52, of 60..67 is 62, of all sixteen 54.
    assert_eq!(mk.bar(&w.programs[g5], k), 52.0, "a Group of 5 school's bar is its tier's");
    assert_eq!(mk.bar(&w.programs[p4], k), 62.0, "a power school's bar is its tier's");
    let fcs = (0..w.programs.len()).find(|&j| w.programs[j].division == Division::FCS).unwrap();
    assert!(mk.bar(&w.programs[fcs], k) > 90.0, "no FCS starter named, so FCS keeps its empty bar");
    // A power man at a Group of 5 school is a notch down, as an FBS man at FCS is.
    let year = w.year;
    assert_eq!(fbs_tier(&w.programs[p4], year), Some(0));
    assert_eq!(fbs_tier(&w.programs[g5], year), Some(1));
    assert!(level_rank(&w.programs[p4], year) < level_rank(&w.programs[g5], year));
    assert!(level_rank(&w.programs[g5], year) < level_rank(&w.programs[fcs], year));
}
