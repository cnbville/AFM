//! A college player's class as his roster lists it (Cain 2026-12-20: "a
//! player having 3 redshirt years then being called a RS FR at 22 years
//! old", while his years left and his talks knew he was a senior). The
//! class read his seasons of competition, so every year he sat (a
//! redshirt, a transfer sit, a year out for grades) held him back another
//! class. It reads his year in school now, one back with a redshirt
//! (`eligibility::college_class`), and a prep school year waits on his clock.

use crate::world::data::Division;
use crate::world::eligibility::{college_class, uncounted_years};
use crate::world::{Person, Stage, World, WorldOptions};

fn man() -> Person {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2026, ..Default::default() });
    w.add_class_aged(19);
    let mut p = w.people.pop().expect("a boy");
    p.stage = Stage::College;
    p.college_seasons = 0;
    p.redshirt_used = false;
    p.cal.count_pending = false;
    p.cal.academic_sit = false;
    p.roads = Default::default();
    p
}

const FBS: Division = Division::FBS;

#[test]
fn every_year_sat_no_longer_holds_his_class_back() {
    // Class of 2021: a redshirt in 2021, a transfer's sit in 2022, a year
    // out for grades in 2023, then he played 2024. In the 2025 season, his
    // fifth year and the last on his clock, he is a redshirt senior, not a
    // redshirt sophomore (or, with no season played, a redshirt freshman).
    let mut p = man();
    p.class_of = 2021;
    p.redshirt_used = true;
    p.college_seasons = 1;
    assert_eq!(uncounted_years(&p, 2025), 3);
    assert_eq!(college_class(&p, 2025, 2025, FBS), (3, true));
    p.college_seasons = 0;
    assert_eq!(college_class(&p, 2024, 2024, FBS), (2, true), "his fourth year: a redshirt junior");
}

#[test]
fn a_redshirt_is_a_freshman_in_his_redshirt_fall_and_a_redshirt_freshman_after() {
    let mut p = man();
    p.class_of = 2024;
    p.redshirt_used = true;
    // His redshirt fall, 2024, before January 2 counts it.
    assert_eq!(college_class(&p, 2024, 2024, FBS), (0, false));
    // The staff's look at next fall already sees the redshirt.
    assert_eq!(college_class(&p, 2025, 2024, FBS), (0, true));
    // Counted on January 2: next season is 2025.
    assert_eq!(college_class(&p, 2025, 2025, FBS), (0, true));
    // Played 2025: a redshirt sophomore in 2026.
    p.college_seasons = 1;
    assert_eq!(college_class(&p, 2026, 2026, FBS), (1, true));
}

#[test]
fn a_man_who_played_every_year_reads_his_year() {
    let mut p = man();
    p.class_of = 2022;
    p.college_seasons = 3;
    assert_eq!(college_class(&p, 2025, 2025, FBS), (3, false));
    // In the fall a season in play is pending, and a later fall reads him as playing it.
    p.cal.count_pending = true;
    p.college_seasons = 2;
    assert_eq!(college_class(&p, 2025, 2024, FBS), (3, false));
}

#[test]
fn the_covid_year_is_no_redshirt() {
    let mut p = man();
    p.class_of = 2019;
    p.roads.covid = true;
    p.roads.clock_bonus = 1;
    // Played 2019 and 2020; 2020 didn't count.
    p.college_seasons = 1;
    assert_eq!(college_class(&p, 2021, 2021, FBS), (2, false));
}

#[test]
fn five_years_to_play_five_has_no_redshirt() {
    // A 2026 freshman who never got on the field: from 2026-27 the year
    // counts, so in 2027 he is a sophomore.
    let mut p = man();
    p.class_of = 2026;
    p.college_seasons = 1;
    assert_eq!(college_class(&p, 2027, 2027, FBS), (1, false));
}

#[test]
fn a_prep_school_year_is_not_a_year_in_college() {
    // Class of 2024, a year at prep school, a true freshman in 2025: the
    // year away stops his clock and isn't a year in school.
    let mut p = man();
    p.class_of = 2024;
    p.roads.away_years = 1;
    assert_eq!(college_class(&p, 2025, 2025, FBS), (0, false));
    assert_eq!(crate::world::eligibility::clock_last(&p), 2029);
}

#[test]
fn the_camp_chart_holds_back_a_young_man_by_his_class_not_his_seasons_played() {
    use crate::world::season::young_block;
    let block = |p: &Person, season: i32| young_block(college_class(p, season, season, FBS).0, 0.5);
    let (freshman, sophomore) = (young_block(0, 0.5), young_block(1, 0.5));
    assert!(freshman > sophomore && sophomore > 0.0);
    // A true freshman and a redshirt freshman: the freshman's block.
    let mut p = man();
    p.class_of = 2025;
    assert_eq!(block(&p, 2025), freshman);
    p.redshirt_used = true;
    assert_eq!(block(&p, 2026), freshman, "a redshirt freshman");
    // A redshirt, a transfer's sit and a year out for grades, no season
    // played: in his fourth year he is a redshirt junior, not held back as
    // a true freshman by his seasons played (0).
    p.class_of = 2022;
    p.college_seasons = 0;
    assert_eq!(block(&p, 2025), 0.0);
    // Two years sat, one played: his fourth year, a redshirt junior.
    p.college_seasons = 1;
    assert_eq!(block(&p, 2025), 0.0);
    // A freshman of 2020, which counted for nobody, is a sophomore in 2021.
    let mut q = man();
    q.class_of = 2020;
    q.roads.covid = true;
    assert_eq!(block(&q, 2021), sophomore);
}
