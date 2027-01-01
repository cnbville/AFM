//! A high school head coach leaves on his own (`world/staff/teachers.rs`):
//! he retires on a teacher's pension, moves into school administration or
//! gives up the football part and teaches on.

use super::legacy::seat;
use crate::world::World;
use crate::world::coach::{Away, Employer, Road, Role};
use crate::world::folk::Team;
use crate::world::hs_assistants as hsa;
use crate::world::staff::{self, roads, teachers};

/// An AI public school with a head coach, and the man, made plain: 44, ten
/// years in the chair, the typical high school coach, nobody at home, an
/// ordinary season's stress.
fn plain(w: &mut World) -> (usize, usize) {
    let mine = match Team::seat(w) {
        Some(Team::High(h)) => h,
        _ => panic!("a high school seat"),
    };
    let s = (0..w.high_schools.len()).find(|&s| s != mine && w.high_schools[s].coach.is_some()).unwrap();
    w.high_schools[s].private = false;
    w.high_schools[s].enrollment = 1000;
    w.high_schools[s].state = crate::world::geo::state_index("OH").unwrap();
    let c = w.high_schools[s].coach.unwrap();
    let season = staff::cycle_year(w);
    let co = &mut w.coaches[c];
    co.history.clear();
    co.age = 44;
    let job = co.job.as_mut().unwrap();
    (job.since, job.first) = (season - 10, season - 9);
    let p = &mut co.personality;
    (p.ambition, p.loyalty, p.temper) = (10.0, 10.0, 10.0);
    co.contacts = 8.0;
    let r = co.ratings_mut().unwrap();
    (r.discipline, r.relationships) = (8.0, 8.0);
    carries(w, c, 0.3);
    (s, c)
}

fn carries(w: &mut World, c: usize, stress: f32) {
    let s = &mut w.coaches[c].strain;
    *s = Default::default();
    (s.set, s.stress) = (true, stress);
}

fn chances(w: &World, s: usize, c: usize) -> [f64; 3] {
    teachers::chances(w, c, s, w.coaches[c].job.unwrap())
}

#[test]
fn who_leaves_on_his_own() {
    let mut w = seat("hs");
    let (s, c) = plain(&mut w);
    let [pension, administration, step] = chances(&w, s, c);
    assert_eq!(pension, 0.0, "21 years in the schools earn no full pension");
    // Thirty-two years do, at a public school.
    w.coaches[c].age = 55;
    assert!(chances(&w, s, c)[0] > 0.0);
    w.high_schools[s].private = true;
    assert_eq!(chances(&w, s, c)[0], 0.0);
    w.high_schools[s].private = false;
    // Districts name men in their forties, and the ones who lead well.
    assert!(chances(&w, s, c)[1] < administration);
    w.coaches[c].age = 26;
    assert!(chances(&w, s, c)[1] < 0.2 * administration);
    w.coaches[c].age = 44;
    w.coaches[c].ratings_mut().unwrap().discipline = 14.0;
    w.coaches[c].ratings_mut().unwrap().relationships = 14.0;
    assert!(chances(&w, s, c)[1] > 1.5 * administration);
    // A bad year wears him down; ambition and a coach's salary keep him.
    carries(&mut w, c, 0.6);
    let worn = chances(&w, s, c)[2];
    assert!(worn > 2.0 * step, "{worn} against {step}");
    w.coaches[c].personality.ambition = 18.0;
    assert!(chances(&w, s, c)[2] < worn);
    w.coaches[c].personality.ambition = 10.0;
    w.high_schools[s].enrollment = 2000;
    let stipend = chances(&w, s, c)[2];
    w.high_schools[s].state = crate::world::geo::state_index("TX").unwrap();
    assert!(chances(&w, s, c)[2] < stipend, "a big Texas school pays a coach's salary");
}

#[test]
fn what_he_does_next() {
    let mut w = seat("hs");
    let mine = w.seat_school().unwrap();
    let (s, c) = plain(&mut w);
    staff::leave(&mut w, c, teachers::ADMINISTRATION);
    teachers::after(&mut w, c, teachers::ADMINISTRATION);
    assert!(w.coaches[c].retired);
    assert_eq!(roads::words(&w, c).as_deref(), Some("In school administration"));
    assert!(hsa::barred(&w, mine, c).unwrap().contains("school administration"));
    // His school carries on with its own staff, as after any man who left
    // of his own accord.
    let e = Employer::HighSchool(s);
    let season = serde_json::json!({
        "year": w.year, "wins": 5, "losses": 5, "state_title": false, "coach": c, "points": [0, 0]
    });
    w.high_schools[s].seasons.push(serde_json::from_value(season).unwrap());
    assert!(staff::carry_on(&w, e) > 0.0);

    // A man who stepped down to teach takes no calls until he is back.
    let (_, d) = plain(&mut w);
    assert_ne!(c, d);
    staff::leave(&mut w, d, "stepped away, burned out");
    let back = staff::cycle_year(&w) + 1;
    w.coaches[d].away = Some(Away { road: Road::Teaching, since: w.today, back });
    assert!(roads::sitting_out(&w, d) && teachers::teaching(&w, d));
    assert_eq!(roads::words(&w, d).as_deref(), Some(teachers::TEACHING));
    assert!(hsa::barred(&w, mine, d).unwrap().contains("gave up coaching to teach"));
    w.coaches[d].away.as_mut().unwrap().back = back - 1;
    assert!(!teachers::teaching(&w, d));
    assert_ne!(roads::words(&w, d).as_deref(), Some(teachers::TEACHING));
}

/// Some who step down never coach again and the rest come back after a
/// season or more; nobody is hired elsewhere the same winter.
#[test]
fn half_come_back() {
    let mut w = seat("hs");
    let men: Vec<usize> = (0..w.coaches.len())
        .filter(|&c| {
            w.coaches[c].job.is_some_and(|j| j.role != Role::HeadCoach && matches!(j.employer, Employer::HighSchool(_)))
        })
        .take(200)
        .collect();
    assert!(men.len() >= 40, "{}", men.len());
    for &c in &men {
        staff::leave(&mut w, c, "stepped away");
        teachers::after(&mut w, c, "stepped away");
        assert!(w.coaches[c].retired || roads::sitting_out(&w, c));
    }
    let gone = men.iter().filter(|&&c| w.coaches[c].retired).count() as f64 / men.len() as f64;
    assert!((0.25..0.75).contains(&gone), "{gone}");
}
