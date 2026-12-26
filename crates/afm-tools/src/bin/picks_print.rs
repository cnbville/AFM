//! Prints of a draft morning's drafts and signings with the world as it is
//! (local check, 2026-12-25: the observed draft's switch off against the
//! code without it). Uses nothing the observed draft added, so it builds on
//! both and two builds that print the same played the same.
//!
//! `picks_print <draft morning world> [drafts]`: each replayed draft's picks
//! (club, man, round) folded into one number, then the draft played through
//! with the rush and tryouts to ten days after it and every man signed this
//! year folded the same way.
use afm_engine::debug::draft_replays;
use std::hash::{Hash, Hasher};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    let drafts: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let seeds: Vec<u32> = (0..drafts).map(|k| 7919 + 104_729 * k).collect();
    let (_, nights) = draft_replays(&mut w, &seeds);
    let mut all = std::collections::hash_map::DefaultHasher::new();
    for (k, d) in nights.iter().enumerate() {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for p in d {
            (p.pick, p.club, p.i, p.round).hash(&mut h);
        }
        h.finish().hash(&mut all);
        println!("draft {k}: {} picks, print {:016x}", d.len(), h.finish());
    }
    println!("all replays: {:016x}", all.finish());
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    w.options.engine_from = Some(2100);
    let end = w.dates.draft[2].date.add(10);
    while w.today < end {
        w.advance_day();
    }
    let mut rows: Vec<(u32, usize, String)> = w
        .people
        .iter()
        .filter_map(|p| {
            let c = p.pro.as_ref()?;
            let k = c.contract.as_ref().filter(|k| k.signed == w.year)?;
            Some((p.player.id, k.team, format!("{:?}", k.kind)))
        })
        .collect();
    rows.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    rows.hash(&mut h);
    let rosters: Vec<usize> = w.clubs.iter().map(|c| c.roster.len()).collect();
    rosters.hash(&mut h);
    println!("played to ten days after the draft: {} signed this year, print {:016x}", rows.len(), h.finish());
}
