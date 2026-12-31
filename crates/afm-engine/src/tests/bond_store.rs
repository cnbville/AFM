//! The bonds store packed (memory and size lane L7): the per-person lists
//! (`world/folk/lists.rs`) read, change, iterate and save exactly as the
//! map they replace, and a bond is 24 bytes saved in its old form.

use std::collections::BTreeMap;

use crate::world::folk::bonds::{Bond, Met};
use crate::world::folk::lists::Lists;

/// A small fixed random stream for the mirror test.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

fn same(l: &Lists<u32>, m: &BTreeMap<u32, Vec<u32>>) {
    assert_eq!(l.len(), m.len());
    assert_eq!(l.is_empty(), m.is_empty());
    let a: Vec<(u32, Vec<u32>)> = l.iter().map(|(k, v)| (k, v.to_vec())).collect();
    let b: Vec<(u32, Vec<u32>)> = m.iter().map(|(k, v)| (*k, v.clone())).collect();
    assert_eq!(a, b);
    for id in 0..60u32 {
        assert_eq!(l.get(&id), m.get(&id).map(Vec::as_slice), "id {id}");
        assert_eq!(l.contains_key(&id), m.contains_key(&id));
    }
    assert_eq!(serde_json::to_string(l).unwrap(), serde_json::to_string(m).unwrap());
    assert_eq!(rmp_serde::to_vec_named(l).unwrap(), rmp_serde::to_vec_named(m).unwrap());
}

#[test]
fn packed_lists_mirror_a_map() {
    let mut r = Lcg(7);
    let mut l: Lists<u32> = Lists::default();
    let mut m: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for step in 0..4000 {
        let id = r.next(50) as u32;
        match r.next(10) {
            0 | 1 => {
                let x = r.next(1000) as u32;
                l.entry(id).or_default().push(x);
                m.entry(id).or_default().push(x);
            }
            2 => {
                if let Some(v) = l.get_mut(&id) {
                    for x in v.iter_mut() {
                        *x += 1;
                    }
                }
                if let Some(v) = m.get_mut(&id) {
                    for x in v.iter_mut() {
                        *x += 1;
                    }
                }
            }
            3 => {
                let v: Vec<u32> = (0..r.next(4)).map(|k| k as u32 + step).collect();
                l.insert(id, v.clone());
                m.insert(id, v);
            }
            4 => {
                let e = l.entry(id).or_default();
                if !e.is_empty() {
                    e.remove(0);
                }
                let e = m.entry(id).or_default();
                if !e.is_empty() {
                    e.remove(0);
                }
            }
            5 => l.pack(),
            6 => {
                let cut = r.next(50) as u32;
                l.retain(|k, _| k % 7 != cut % 7);
                m.retain(|k, _| k % 7 != cut % 7);
            }
            7 => {
                let mut many = Vec::new();
                for k in 0..r.next(6) as u32 {
                    let k = (id + 11 * k) % 50;
                    if !many.iter().any(|x: &(u32, Vec<u32>)| x.0 == k) {
                        many.push((k, vec![k, step]));
                    }
                }
                for (k, v) in &many {
                    m.insert(*k, v.clone());
                }
                l.set_many(many);
            }
            8 => {
                let cut = r.next(5) as u32;
                l.retain_rows(|k, x| (k + x) % 5 != cut);
                for (k, v) in m.iter_mut() {
                    v.retain(|x| (k + x) % 5 != cut);
                }
                m.retain(|_, v| !v.is_empty());
            }
            _ => {
                if r.next(40) == 0 {
                    l.clear();
                    m.clear();
                }
            }
        }
        same(&l, &m);
    }
    // Read back from either form, the same lists.
    let j = serde_json::to_string(&m).unwrap();
    let back: Lists<u32> = serde_json::from_str(&j).unwrap();
    same(&back, &m);
    let b = rmp_serde::to_vec_named(&m).unwrap();
    let back: Lists<u32> = crate::save::from_bytes(&b).unwrap();
    same(&back, &m);
}

/// The bond as it was saved before the packing (lane L7).
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
#[serde(rename = "Bond")]
struct OldBond {
    coach: u32,
    close: f32,
    best: f32,
    trust: f32,
    fit: f32,
    met: Met,
    flags: u8,
    extra: u8,
    weeks: u16,
}

#[test]
fn a_bond_is_24_bytes_and_saves_as_before() {
    assert_eq!(std::mem::size_of::<Bond>(), 24);
    let old = OldBond {
        coach: 812,
        close: 0.41,
        best: 0.52,
        trust: 0.66,
        fit: 1.13,
        met: Met::Recruited,
        flags: 1,
        extra: 3,
        weeks: 117,
    };
    let b: Bond = crate::save::from_bytes(&rmp_serde::to_vec_named(&old).unwrap()).unwrap();
    assert!(b.hard());
    assert_eq!(b.extra(), 3);
    assert_eq!(
        (b.coach, b.close, b.best, b.trust, b.fit, b.met, b.weeks),
        (812, 0.41, 0.52, 0.66, 1.13, Met::Recruited, 117)
    );
    assert_eq!(rmp_serde::to_vec_named(&b).unwrap(), rmp_serde::to_vec_named(&old).unwrap());
    assert_eq!(serde_json::to_string(&b).unwrap(), serde_json::to_string(&old).unwrap());
    let back: OldBond = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
    assert_eq!(back, old);
}
