//! A signed senior comes to campus after his own state's last day of
//! school, not on the first Monday of June (Cain 2026-12-21: New York's
//! seniors left their high school's roster before their year was out).

use crate::calendar::{Date, YearDates, anchors};
use crate::world::data::Division;
use crate::world::front_office::walk_ons;
use crate::world::{Signed, Stage, World, WorldOptions, hs_year, recruiting};

#[test]
fn a_senior_stays_on_his_high_school_roster_until_his_school_year_ends() {
    let mut w = World::empty(WorldOptions { scale: 0.002, ..Default::default() });
    w.add_class_aged(17);
    let j = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    let state = |code: &str| w.states.iter().position(|s| s.code == code).expect(code);
    let (ny, ga) = (state("NY"), state("GA"));
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    let year = w.year;
    let monday = YearDates::new(year).summer_enrollment;
    // Georgia's year ends before that Monday and New York's after it.
    assert!(anchors::hs_year_end(Some("GA"), year) < monday);
    assert!(anchors::hs_year_end(Some("NY"), year) > monday);
    for (&i, st) in kids.iter().zip([ny, ga]) {
        let h = w.people[i].hs;
        w.high_schools[h].state = st;
        w.people[i].cal.signed = Some(Signed {
            program: j,
            walk_on: false,
            date: monday,
            early_enrollee: false,
            flipped: false,
            committed: None,
        });
    }
    let (late, early) = (kids[0], kids[1]);
    // The first Monday of June: Georgia's senior comes, New York's stays.
    w.today = monday;
    assert!(hs_year::school_out(&w, &w.people[early]) && !hs_year::school_out(&w, &w.people[late]));
    assert_eq!(recruiting::enroll(&mut w, false), 1);
    assert_eq!(w.people[early].stage, Stage::College);
    assert_eq!(w.people[late].stage, Stage::HighSchool, "still in school");
    assert!(w.people[late].cal.signed.is_some());
    assert!(w.high_schools[w.people[late].hs].roster.contains(&late), "still on his school's roster");
    // His last day of school: still there. The day after: he comes.
    let end = anchors::hs_year_end(Some("NY"), year);
    assert!(!hs_year::late_enroll_day(end, monday) && hs_year::late_enroll_day(end.add(1), monday));
    w.today = end;
    assert_eq!(recruiting::enroll(&mut w, false), 0);
    w.today = end.add(1);
    assert_eq!(recruiting::enroll(&mut w, false), 1);
    assert_eq!(w.people[late].stage, Stage::College);
    assert!(!w.high_schools[w.people[late].hs].roster.contains(&late));
    // The first Monday itself is never a "late" day, and the days with one
    // fall in June.
    assert!(!hs_year::late_enroll_day(monday, monday));
    assert!(!hs_year::late_enroll_day(Date::ymd(year, 7, 20), monday));
}

#[test]
fn a_late_senior_is_counted_on_the_day_he_really_arrives() {
    let mut w = World::empty(WorldOptions { scale: 0.002, ..Default::default() });
    w.add_class_aged(17);
    let j = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    let state = |code: &str| w.states.iter().position(|s| s.code == code).expect(code);
    let (ny, ga) = (state("NY"), state("GA"));
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    let year = w.year;
    let monday = YearDates::new(year).summer_enrollment;
    for (&i, st) in kids.iter().zip([ny, ga]) {
        let h = w.people[i].hs;
        w.high_schools[h].state = st;
        w.people[i].class_of = year;
        w.people[i].cal.signed = Some(Signed {
            program: j,
            walk_on: false,
            date: monday,
            early_enrollee: false,
            flipped: false,
            committed: None,
        });
        w.kept.note_signed(i, j);
    }
    let (late, early) = (kids[0], kids[1]);
    let end = anchors::hs_year_end(Some("NY"), year);
    w.today = monday;
    // New York's senior arrives the day after his last day of school, the
    // Georgia one on the Monday.
    assert_eq!(hs_year::arrival_day(&w, &w.people[late], monday), end.add(1));
    assert_eq!(hs_year::arrival_day(&w, &w.people[early], monday), monday);
    // Only the New York one is still to come, and the tryout's room counts him.
    assert_eq!(hs_year::late_arrivals(&w, j), vec![(late, end.add(1))]);
    assert_eq!(walk_ons::coming_late(&w, j).0, 1);
    // Once he is on campus nothing is waiting for him.
    w.today = end.add(1);
    recruiting::enroll(&mut w, false);
    assert!(hs_year::late_arrivals(&w, j).is_empty());
    assert_eq!(walk_ons::coming_late(&w, j), (0, 0));
    // A man out of high school (junior college, prep school) comes on the Monday.
    w.people[late].stage = Stage::PrepSchool;
    assert_eq!(hs_year::arrival_day(&w, &w.people[late], monday), monday);
}
