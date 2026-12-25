//! Years in school and years on the team, not seasons played (thread "Read
//! years in school, not seasons played", after PR 1279). A man's seasons of
//! competition are for his eligibility only: study hall's line reads his
//! year in school (the NCAA's progress rules go by years enrolled), what he
//! knows of the playbook reads his years on this team (a year he sat still
//! practised it; a transfer starts again), and a meeting's newcomers are the
//! men in their first year on the roster.

use crate::training::rules::Tier;
use crate::training::seat::{eligibility_line, study_flag};
use crate::world::data::Division;
use crate::world::eligibility::{school_year, years_on_team};
use crate::world::{Person, Stage, World, WorldOptions};

fn man() -> Person {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2026, ..Default::default() });
    w.add_class_aged(19);
    let mut p = w.people.pop().expect("a boy");
    p.stage = Stage::College;
    p.college = Some(7);
    p.college_seasons = 0;
    p.redshirt_used = false;
    p.cal.count_pending = false;
    p.roads = Default::default();
    p.college_staff = Vec::new();
    p
}

#[test]
fn a_redshirt_and_a_transfer_sit_still_learn_the_playbook() {
    // Class of 2023 at program 7: a redshirt in 2023, played 2024, sat a
    // year for grades in 2025. In 2026 he has played one season but has
    // three years in the system.
    let mut p = man();
    p.class_of = 2023;
    p.redshirt_used = true;
    p.college_seasons = 1;
    for y in 2023..=2026 {
        p.college_staff.push((y, 7, None, None));
    }
    assert_eq!(years_on_team(&p, 2026), 3);
    // The season in play isn't a year behind him yet.
    assert_eq!(years_on_team(&p, 2023), 0);
}

#[test]
fn a_transfer_starts_again_at_his_new_school() {
    // Three seasons at program 3, then a transfer to program 7 for 2026.
    let mut p = man();
    p.class_of = 2023;
    p.college_seasons = 3;
    for y in 2023..=2025 {
        p.college_staff.push((y, 3, None, None));
    }
    p.college_staff.push((2026, 7, None, None));
    assert_eq!(years_on_team(&p, 2026), 0, "he doesn't know this staff's playbook");
    assert_eq!(years_on_team(&p, 2027), 1);
}

#[test]
fn the_study_hall_line_reads_his_year_in_school() {
    // A redshirt sophomore (third year, one season played) meets the
    // third year's 1.9, not the second year's 1.8 his seasons played read.
    let mut p = man();
    p.class_of = 2024;
    p.redshirt_used = true;
    p.college_seasons = 1;
    let year = school_year(&p, 2026);
    assert_eq!(year, 3);
    let fbs = Some(Division::FBS);
    assert_eq!(eligibility_line(Tier::College, fbs, 2026, year), 1.9);
    assert!(study_flag(Tier::College, fbs, 2026, 1.85, year, false));
    assert!(!study_flag(Tier::College, fbs, 2026, 1.95, year, false));
    // A freshman's first term is flagged whatever his GPA; a redshirt in
    // his second year with no season played is not.
    assert_eq!(eligibility_line(Tier::College, fbs, 2026, 1), 2.3);
    assert!(study_flag(Tier::College, fbs, 2026, 3.5, 1, true));
    assert!(!study_flag(Tier::College, fbs, 2026, 3.5, 2, false));
    assert!(!study_flag(Tier::Pro, None, 2026, 0.5, 1, true));
    // Division II asks a flat 2.0 after his first year, and 2.2 to start.
    let d2 = Some(Division::D2);
    assert_eq!(eligibility_line(Tier::College, d2, 2026, 1), 2.2);
    assert_eq!(eligibility_line(Tier::College, d2, 2026, 2), 2.0);
    assert_eq!(eligibility_line(Tier::College, Some(Division::D3), 2026, 1), 2.0);
    assert_eq!(eligibility_line(Tier::High, None, 2026, 4), 2.0);
}

#[test]
fn a_redshirt_sophomore_reads_as_a_second_year_man_everywhere() {
    // Class of 2025, redshirted in 2025 and sat a year: one season played
    // in the season in play, which is his second year in school, not his first. Lines,
    // tips and storylines read `years_done`; `college_seasons` stays for
    // eligibility.
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2026, ..Default::default() });
    w.add_class_aged(19);
    let mut p = w.people.pop().expect("a boy");
    p.stage = Stage::College;
    let season = crate::world::eligibility::next_season(&w);
    p.class_of = season - 1;
    p.redshirt_used = true;
    p.college_seasons = 0;
    p.cal.count_pending = false;
    p.roads = Default::default();
    assert_eq!(crate::world::eligibility::years_done(&w, &p), 1, "a second-year man isn't a freshman");
    // A true first-year man is.
    p.class_of = season;
    assert_eq!(crate::world::eligibility::years_done(&w, &p), 0);
}
