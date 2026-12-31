//! The season's stores by id and by key (`world/idmap.rs`,
//! `world/tally/cells.rs`): they hold and write what the plain maps they
//! replaced did.

use std::collections::{BTreeMap, HashMap};

use crate::rng::Rng;
use crate::world::idmap::IdMap;
use crate::world::tally::cells::Cells;

#[test]
fn an_id_map_holds_what_a_map_holds() {
    let mut rng = Rng::new(11);
    let (mut ours, mut plain) = (IdMap::<Vec<i32>>::new(), BTreeMap::<u32, Vec<i32>>::new());
    for n in 0..20_000 {
        let id = rng.int(0, 1_500) as u32 * 3 + 7_000_000 * rng.int(0, 1) as u32;
        match rng.int(0, 5) {
            0 => assert_eq!(ours.remove(&id), plain.remove(&id)),
            1 => assert_eq!(ours.insert(id, vec![n]), plain.insert(id, vec![n])),
            2 => assert_eq!(ours.get(&id), plain.get(&id)),
            3 => {
                if let Some(v) = ours.get_mut(&id) {
                    v.push(-n);
                }
                if let Some(v) = plain.get_mut(&id) {
                    v.push(-n);
                }
            }
            _ => {
                ours.entry(id).or_default().push(n);
                plain.entry(id).or_default().push(n);
            }
        }
        assert_eq!((ours.len(), ours.contains_key(&id)), (plain.len(), plain.contains_key(&id)));
    }
    let same = |a: &IdMap<Vec<i32>>, b: &BTreeMap<u32, Vec<i32>>| {
        assert!(a.iter().eq(b.iter().map(|(&id, v)| (id, v))));
        assert!(a.keys().eq(b.keys().copied()) && a.values().eq(b.values()));
    };
    same(&ours, &plain);
    ours.retain(|id, v| id % 2 == 0 && v.len() < 4);
    plain.retain(|id, v| id % 2 == 0 && v.len() < 4);
    same(&ours, &plain);
    assert_eq!(ours.len(), plain.len());
    assert!(ours.into_iter().eq(plain));
}

#[test]
fn a_file_reads_and_writes_an_id_map_as_the_map_it_was() {
    let old: HashMap<u32, (i32, String)> = (0..500).map(|i| (i * 37 % 4_001, (i as i32, format!("man {i}")))).collect();
    let bytes = rmp_serde::to_vec_named(&old).unwrap();
    let read: IdMap<(i32, String)> = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(read.len(), old.len());
    let back: HashMap<u32, (i32, String)> = crate::save::from_bytes(&rmp_serde::to_vec_named(&read).unwrap()).unwrap();
    assert_eq!(back, old);
}

#[test]
fn a_teams_cells_hold_what_a_map_of_words_holds() {
    let mut rng = Rng::new(12);
    let (mut ours, mut plain) = (Cells::<[f32; 2]>::default(), BTreeMap::<String, [f32; 2]>::new());
    for _ in 0..3_000 {
        let k = format!("{}|down|{}|{}", ["o", "d"][rng.int(0, 1) as usize], rng.int(1, 40), rng.int(0, 9));
        ours.row(&k)[0] += 1.5;
        plain.entry(k).or_default()[0] += 1.5;
    }
    assert!(ours.iter().eq(plain.iter().map(|(k, v)| (k.as_str(), v))));
    assert_eq!(ours.get("o|down|3|4"), plain.get("o|down|3|4"));
    assert_eq!(ours.get("o|down|99"), None);
    let pre = "d|down|2";
    let theirs = plain.iter().filter(|x| x.0.starts_with(pre)).map(|(k, v)| (k.as_str(), v));
    assert!(ours.under(pre).eq(theirs));
    // The same bytes as the plain map, both ways.
    let bytes = rmp_serde::to_vec_named(&plain).unwrap();
    assert_eq!(rmp_serde::to_vec_named(&ours).unwrap(), bytes);
    assert_eq!(crate::save::from_bytes::<Cells<[f32; 2]>>(&bytes).unwrap(), ours);
}
