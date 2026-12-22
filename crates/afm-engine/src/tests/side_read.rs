//! Coordinators judged on their own side (lane PB5, `staff::side_read`).

use crate::world::staff::side_read::{self, Ties};

fn own_hire() -> Ties {
    Ties { holdover: false, his_tree: false, loyalty: 10.0 }
}

#[test]
fn a_side_at_its_mens_level_is_seldom_changed() {
    let p = side_read::let_go(Some(0.0), 0.0, false, own_hire());
    assert!((0.02..0.05).contains(&p), "{p}");
    // Over what his men should do, rarer still; well under, often.
    assert!(side_read::let_go(Some(1.0), 0.0, false, own_hire()) < p);
    let under = side_read::let_go(Some(-2.0), 0.0, false, own_hire());
    assert!((0.25..0.5).contains(&under), "{under}");
    // No read is taken as his men's level.
    assert_eq!(side_read::let_go(None, 0.0, false, own_hire()), p);
}

#[test]
fn the_head_coachs_heat_falls_on_the_weaker_side() {
    let calm = side_read::let_go(Some(-1.0), 0.0, false, own_hire());
    let hot = side_read::let_go(Some(-1.0), 1.0, true, own_hire());
    assert!(hot > 2.0 * calm, "{calm} {hot}");
    // A side well over its men takes none of it.
    let good = side_read::let_go(Some(1.0), 0.0, false, own_hire());
    let good_hot = side_read::let_go(Some(1.0), 1.0, true, own_hire());
    assert!((good_hot - good).abs() < 1e-12);
}

#[test]
fn who_he_is_to_the_head_coach_counts() {
    let mine = side_read::let_go(Some(-1.0), 0.0, false, own_hire());
    let holdover = side_read::let_go(Some(-1.0), 0.0, false, Ties { holdover: true, ..own_hire() });
    let tree = side_read::let_go(Some(-1.0), 0.0, false, Ties { his_tree: true, ..own_hire() });
    let loyal = side_read::let_go(Some(-1.0), 0.0, false, Ties { loyalty: 18.0, ..own_hire() });
    assert!(holdover > mine && tree < mine && loyal < mine);
}

#[test]
fn two_seasons_weigh_the_last_two_thirds() {
    assert_eq!(side_read::two_seasons(&[]), None);
    assert_eq!(side_read::two_seasons(&[-1.0]), Some(-1.0));
    let r = side_read::two_seasons(&[5.0, -1.5, 0.0]).unwrap();
    assert!((r + 0.5).abs() < 1e-12, "{r}");
}

#[test]
fn the_fit_reads_a_side_against_its_men_and_its_opponents() {
    // Production follows the men and the opponents; one side does a spread
    // better than its men should, one a spread worse.
    let mut rows: Vec<(f64, f64, f64)> = (0..40)
        .map(|i| {
            let own = 50.0 + f64::from(i % 10);
            let opp = 50.0 + f64::from((i * 7) % 9);
            let noise = if i % 2 == 0 { 0.1 } else { -0.1 };
            (own, opp, 0.05 * own - 0.03 * opp + noise)
        })
        .collect();
    rows[3].2 += 0.5;
    rows[8].2 -= 0.5;
    let z = side_read::fit(&rows).expect("a fit");
    assert!(z[3] > 2.0 && z[8] < -2.0, "{} {}", z[3], z[8]);
    let mean = z.iter().sum::<f64>() / z.len() as f64;
    assert!(mean.abs() < 1e-9);
    // Too few teams: no read.
    assert!(side_read::fit(&rows[..5]).is_none());
}

#[test]
fn a_room_at_its_mens_level_is_seldom_changed() {
    use side_read::{ROOM, let_go_at};
    let p = let_go_at(&ROOM, Some(0.0), 0.0, false, own_hire());
    assert!((0.04..0.09).contains(&p), "{p}");
    assert!(let_go_at(&ROOM, Some(1.0), 0.0, false, own_hire()) < p);
    let under = let_go_at(&ROOM, Some(-2.0), 0.0, false, own_hire());
    assert!((0.3..0.5).contains(&under), "{under}");
    // The head coach's heat falls on his coordinators before his rooms.
    let room = let_go_at(&ROOM, Some(-1.0), 1.0, true, own_hire());
    let side = side_read::let_go(Some(-1.0), 1.0, true, own_hire());
    let calm = let_go_at(&ROOM, Some(-1.0), 0.0, false, own_hire());
    assert!(room > calm && room < side, "{calm} {room} {side}");
}

#[test]
fn a_room_reads_its_growth_and_its_sides_play() {
    use crate::world::coach::{GROUP_COUNT, Group};
    use crate::world::program::ProgramSeason;
    let mut s = ProgramSeason {
        year: 2030,
        wins: 6,
        losses: 6,
        conference_title: false,
        national_title: false,
        coach: None,
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: None,
        points: [300, 300],
        share: None,
        vacated: 0,
        post: Default::default(),
        sides: None,
        rooms: None,
    };
    assert_eq!(side_read::room_read(&s, Group::OL), None);
    // The side alone reads alone; so does the growth alone.
    s.sides = Some([-1.0, 0.5]);
    assert_eq!(side_read::room_read(&s, Group::OL), Some(-1.0));
    assert_eq!(side_read::room_read(&s, Group::DB), Some(0.5));
    assert_eq!(side_read::room_read(&s, Group::Specialists), None);
    let mut rooms = [f32::NAN; GROUP_COUNT];
    rooms[Group::OL as usize] = 2.0;
    rooms[Group::Specialists as usize] = -1.0;
    s.rooms = Some(rooms);
    // Grew two spreads over its age group on a side a spread under: the
    // growth counts most.
    let ol = side_read::room_read(&s, Group::OL).unwrap();
    assert!(ol > 0.9 && ol < 2.0, "{ol}");
    // A room too small to read falls back on its side.
    assert_eq!(side_read::room_read(&s, Group::QB), Some(-1.0));
    assert_eq!(side_read::room_read(&s, Group::Specialists), Some(-1.0));
}
