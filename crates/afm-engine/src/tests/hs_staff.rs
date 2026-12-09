//! HS4, staffs and strength programs differ
//! (`docs/design/high-school-differences.md`, `world/hs_staff.rs`): a
//! school's staff grows with its enrollment, money and standing, a strength
//! coach counts in the body's coaching, both read around the typical
//! school's, and the high school rooms run in history with the district's
//! renewal.

use crate::world::capital::hs::{self, HsRoom};
use crate::world::coach::Group;
use crate::world::hs_staff::{self, ROOMS, STAFF_MAX, STAFF_MIN};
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

/// Staffs by size: about four at a small rural school, about nine at a big
/// suburban one (TSSAA: 6A nearly nine assistants, 1A about half), more at
/// a rich powerhouse, never past the bounds; the rooms a staff fills come
/// in the order every reader uses.
#[test]
fn a_staff_grows_with_enrollment_money_and_standing() {
    let w = schooled(521, 0.05);
    let mut s = w.high_schools[0].clone();
    let at = |s: &mut crate::world::high_school::HighSchool, e: u32, r: f64, p: f64| {
        s.enrollment = e;
        s.resources = r;
        s.prestige = p;
        hs_staff::staff_size(s)
    };
    let small = at(&mut s, 300, 0.3, 0.2);
    let big = at(&mut s, 2000, 0.55, 0.45);
    let power = at(&mut s, 2800, 0.95, 0.9);
    assert!((3..=5).contains(&small), "a small school keeps {small}");
    assert!((8..=10).contains(&big), "a big school keeps {big}");
    assert!(power > big, "a powerhouse keeps more: {power}");
    assert_eq!(at(&mut s, 60, 0.0, 0.0), STAFF_MIN);
    assert_eq!(at(&mut s, 9000, 1.0, 1.0), STAFF_MAX);
    // The line rooms first, the quarterbacks with the seventh man.
    assert!(hs_staff::has_room(3, Group::OL) && !hs_staff::has_room(3, Group::DL));
    assert!(!hs_staff::has_room(8, Group::QB) && hs_staff::has_room(9, Group::QB));
    assert_eq!(ROOMS.len(), STAFF_MAX - 2);
    // Across the world's schools the staff follows the school's size.
    let mean = |f: &dyn Fn(u32) -> bool| {
        let v: Vec<f64> =
            w.high_schools.iter().filter(|s| f(s.enrollment)).map(|s| hs_staff::staff_size(s) as f64).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    let (lo, hi) = (mean(&|e| e < 400), mean(&|e| e >= 1500));
    assert!(hi > lo + 3.0, "small schools {lo:.1}, big ones {hi:.1}");
}

/// A school's strength program: a full-time strength coach at about one
/// school in ten in the 2020s, someone at about a third (the survey's
/// 37.1%), richer and bigger schools first, and fewer in the 1990s.
#[test]
fn strength_coaches_come_first_at_big_rich_schools() {
    let mut w = schooled(523, 0.1);
    w.year = 2026;
    hs_staff::strength_coaches(&mut w);
    let n = w.high_schools.len() as f64;
    let full = w.high_schools.iter().filter(|s| s.strength.as_ref().is_some_and(|a| a.share >= 1.0)).count() as f64;
    let any = w.high_schools.iter().filter(|s| s.strength.is_some()).count() as f64;
    assert!((0.05..0.22).contains(&(full / n)), "full-time at {:.3}", full / n);
    assert!((0.25..0.5).contains(&(any / n)), "any at {:.3}", any / n);
    let share = |f: &dyn Fn(&crate::world::high_school::HighSchool) -> bool| {
        let v: Vec<_> = w.high_schools.iter().filter(|s| f(s)).collect();
        v.iter().filter(|s| s.strength.is_some()).count() as f64 / v.len().max(1) as f64
    };
    let (rich, poor) = (share(&|s| s.resources > 0.6), share(&|s| s.resources < 0.3));
    assert!(rich > poor + 0.1, "rich {rich:.2}, poor {poor:.2}");
    // A man keeps his post from year to year, mostly.
    let before: Vec<Option<String>> =
        w.high_schools.iter().map(|s| s.strength.as_ref().map(|a| a.name.clone())).collect();
    w.year = 2027;
    hs_staff::strength_coaches(&mut w);
    let kept = w
        .high_schools
        .iter()
        .zip(&before)
        .filter(|(s, b)| b.is_some() && s.strength.as_ref().map(|a| &a.name) == b.as_ref())
        .count() as f64;
    assert!(kept / any > 0.7, "kept {kept} of {any}");
    let old = w.high_schools.iter().filter(|s| hs_staff::strength_share(s, 1996) > 0.0).count() as f64;
    assert!(old < 0.7 * any, "1996: {old}, 2026: {any}");
}

/// Both reads sit around the typical school, boy by boy, so the high
/// schools' mean growth stays where it was; a good full-time strength
/// coach reads above typical, a school with none below.
#[test]
fn the_reads_hold_the_typical_school() {
    let mut w = schooled(527, 0.05);
    w.year = 2026;
    hs_staff::strength_coaches(&mut w);
    let developing: Vec<bool> = w.people.iter().map(|p| p.stage == Stage::HighSchool).collect();
    let r = hs_staff::reads(&w, &developing);
    let (mut staff, mut old, mut strength, mut n) = (0.0, 0.0, 0.0, 0.0);
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool) {
        let s = &w.high_schools[p.hs];
        let g = Group::of(p.player.position);
        staff += r.staff[p.hs][g as usize];
        // Before HS4: the room's coach, half and half with the side's
        // coordinator (C37).
        let base = 4.0 + 12.0 * s.resources;
        let coord = if g == Group::Specialists {
            None
        } else if g.offense() {
            s.oc
        } else {
            s.dc
        };
        old += coord.map_or(base, |c| 0.5 * w.coaches[c].teaching(g) + 0.5 * base);
        strength += r.strength[p.hs];
        n += 1.0;
    }
    assert!(n > 0.0);
    assert!((staff / n - old / n).abs() < 1e-6, "staff {} against {}", staff / n, old / n);
    assert!((strength / n).abs() < 1e-6, "strength {}", strength / n);
    // A small school's rooms without a coach of their own read below a big
    // school's at the same money.
    let h = w.high_schools.iter().position(|s| hs_staff::staff_size(s) <= 4).expect("a small school");
    w.high_schools[h].oc = None;
    w.high_schools[h].dc = None;
    let row = hs_staff::reads(&w, &developing).staff[h];
    assert!(row[Group::QB as usize] < row[Group::OL as usize], "the stretched room reads lower");
    // A strong full-time strength coach against none.
    let mut a = w.high_schools[h].clone();
    a.strength = None;
    let none = hs_staff::strength_work(&a);
    a.strength = Some(crate::world::departments::Aide {
        job: crate::world::departments::Job::StrengthAssistant,
        name: "Test".into(),
        she: false,
        rating: 16,
        born: 1980,
        since: 2020,
        pay: 50_000.0,
        share: 1.0,
    });
    assert!(hs_staff::strength_work(&a) > none + 4.0);
}

/// The high school rooms run once history records, before the season the
/// world hands over, and the district redoes a room that fell behind.
#[test]
fn the_rooms_run_in_history_and_the_district_renews_them() {
    let mut w = schooled(529, 0.05);
    w.recording = true;
    assert!(w.year < w.options.start_year, "still history");
    assert!(crate::world::capital::hs_live(&w));
    assert!(!crate::world::capital::live(&w));
    crate::world::finance::ensure(&mut w);
    let d = w.today;
    crate::world::capital::day(&mut w, d);
    assert_eq!(w.capital.hs.len(), w.high_schools.len(), "the rooms are drawn in history");
    // Every room far behind: a year later about the renewal chance of them
    // is back at its target.
    for h in 0..w.capital.hs.len() {
        for r in [HsRoom::Weight, HsRoom::Film, HsRoom::Locker] {
            w.capital.hs[h].level[r as usize] = (hs::target(&w, h, r) - 2.0).max(0.1) as f32;
        }
    }
    let chance: f64 = w.high_schools.iter().map(|s| hs::RENEW_BASE + hs::RENEW_MONEY * s.resources).sum::<f64>()
        / w.high_schools.len() as f64;
    w.year += 1;
    hs::renew(&mut w);
    let (mut back, mut all) = (0.0, 0.0);
    for h in 0..w.capital.hs.len() {
        for r in [HsRoom::Weight, HsRoom::Film, HsRoom::Locker] {
            if hs::target(&w, h, r) < 2.6 {
                continue;
            }
            all += 1.0;
            back += (w.capital.hs[h].level(r) >= hs::target(&w, h, r) - 1e-3) as u8 as f64;
        }
    }
    let got = back / all;
    assert!((got - chance).abs() < 0.08, "renewed {got:.3}, chance {chance:.3}");
}
