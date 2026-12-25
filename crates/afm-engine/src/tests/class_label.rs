//! A college player's class as his roster lists it (Cain 2026-12-20: "a
//! player having 3 redshirt years then being called a RS FR at 22 years
//! old", while his years left and his talks knew he was a senior). The
//! class read his seasons of competition, so every year he sat (a
//! redshirt, a transfer sit, a year out for grades) held him back another
//! class. It reads his year in school now, one back with a redshirt
//! (`eligibility::college_class`), and a prep school year waits on his clock.

use crate::player::PlayingTime;
use crate::world::data::Division;
use crate::world::eligibility::{college_class, label_role, settle_covid_year, uncounted_years};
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

fn world_with(mut p: Person, year: i32) -> (World, Person) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: year, ..Default::default() });
    // The season in play, and a Division I program (no program reads FBS).
    w.year = year;
    p.college = None;
    (w, p)
}

#[test]
fn division_one_has_no_redshirt_label_from_2026() {
    // The chart's redshirt in a five-in-five season is a man held off the
    // travel squad: a backup. A real sit keeps the word.
    let mut p = man();
    p.class_of = 2026;
    p.last_role = Some(PlayingTime::Redshirt);
    let (w, mut p) = world_with(p, 2026);
    assert_eq!(label_role(&w, &p), Some(PlayingTime::Backup));
    p.cal.academic_sit = true;
    assert_eq!(label_role(&w, &p), Some(PlayingTime::Redshirt), "a grades sit is still a sit");
    p.cal.academic_sit = false;
    p.cal.sitting_transfer = true;
    assert_eq!(label_role(&w, &p), Some(PlayingTime::Redshirt), "so is a transfer's");
    p.cal.sitting_transfer = false;
    p.redshirt_used = true;
    assert_eq!(label_role(&w, &p), Some(PlayingTime::Redshirt), "a redshirt kept from the old rules");
    // Before 2026 a camp redshirt is a redshirt.
    p.redshirt_used = false;
    let (w, p) = world_with(p, 2025);
    assert_eq!(label_role(&w, &p), Some(PlayingTime::Redshirt));
}

#[test]
fn a_2020_camp_redshirt_gets_his_redshirt_back() {
    // 2020 counted for nobody, so a redshirt taken in its fall camp was no
    // redshirt year used. A redshirt from 2019, a grades sit and a man who
    // played keep their flags.
    let mut p = man();
    p.class_of = 2020;
    p.last_role = Some(PlayingTime::Redshirt);
    p.redshirt_used = true;
    settle_covid_year(&mut p);
    assert!(!p.redshirt_used);
    let mut p = man();
    p.last_role = Some(PlayingTime::Redshirt);
    p.redshirt_used = true;
    p.cal.academic_sit = true;
    settle_covid_year(&mut p);
    assert!(p.redshirt_used, "a grades sit was not a redshirt choice");
    let mut p = man();
    p.last_role = Some(PlayingTime::Rotation);
    p.redshirt_used = true;
    settle_covid_year(&mut p);
    assert!(p.redshirt_used, "his 2019 redshirt stays used");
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

pub(super) fn row(level: crate::player::Level, role: PlayingTime) -> crate::player::SeasonRecord {
    use crate::player::{DepthLabel, OptF64, OptIdx};
    crate::player::SeasonRecord {
        position: crate::positions::Position::WR,
        age: 19,
        level,
        playing_time: role,
        overall_start: 60.0,
        overall: 60.0,
        potential: 60.0,
        performance: OptF64::NONE,
        level_rating: None,
        level_rating_end: None,
        coaching: 10.0,
        events: Default::default(),
        games_missed: 0,
        adjustment: OptF64::NONE,
        spring_gain: OptF64::NONE,
        spring_open: OptF64::NONE,
        team: OptIdx::NONE,
        depth: DepthLabel::NONE,
        situation: OptF64::NONE,
        results: OptF64::NONE,
    }
}

#[test]
fn a_season_row_reads_its_own_seasons_rule() {
    use crate::player::Level;
    use crate::world::eligibility::label_row_role;
    let mut p = man();
    p.player.history = vec![
        row(Level::FBS, PlayingTime::Redshirt),
        row(Level::FBS, PlayingTime::Redshirt),
        row(Level::FCS, PlayingTime::Redshirt),
        row(Level::SmallCollege, PlayingTime::Redshirt),
        row(Level::FBS, PlayingTime::Starter),
    ];
    // 2025 is the old rule's last year: a redshirt is a redshirt.
    assert_eq!(label_row_role(&p, 0, 2025, None), PlayingTime::Redshirt);
    // From 2026 Division I's redshirt row is a man held off the travel squad.
    assert_eq!(label_row_role(&p, 1, 2026, None), PlayingTime::Backup);
    assert_eq!(label_row_role(&p, 2, 2027, None), PlayingTime::Backup);
    // Below Division I, and any other role, read as written.
    assert_eq!(label_row_role(&p, 3, 2027, None), PlayingTime::Redshirt);
    // His coaches' book says where: Division III has had no redshirts since
    // 2004, and Division II's ended with Division I's.
    assert_eq!(label_row_role(&p, 3, 2015, Some(Division::D3)), PlayingTime::Backup);
    assert_eq!(label_row_role(&p, 3, 2025, Some(Division::D2)), PlayingTime::Redshirt);
    assert_eq!(label_row_role(&p, 3, 2026, Some(Division::D2)), PlayingTime::Backup);
    assert_eq!(label_row_role(&p, 4, 2027, None), PlayingTime::Starter);
    // His latest row keeps the word while a real sit is on his card.
    p.player.history.truncate(2);
    p.cal.academic_sit = true;
    assert_eq!(label_row_role(&p, 1, 2026, None), PlayingTime::Redshirt);
    assert_eq!(
        label_row_role(&p, 0, 2026, None),
        PlayingTime::Backup,
        "an earlier row can't be told from a held-off man"
    );
}
