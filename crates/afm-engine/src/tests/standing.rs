//! Coach standing reads the résumé (2026-12-09): standing is the trade's
//! one scale, work below FBS shows in it only in part (`coach::Seen`), and
//! a reader below FBS sees his own level's view of a man who made his name
//! there (`staff::standing_by`). Cain's report: a 57-year-old high school
//! coach with no college game behind him hired as an SEC offensive
//! coordinator, "one of the best in the game".

use crate::rng::Rng;
use crate::world::coach::{CoachTier, Employer, Role, Seen, TitleKind, generate_coach, seen_at};
use crate::world::data::Division;
use crate::world::ethnicity::Ethnicity;
use crate::world::seat::Job;
use crate::world::staff::{self, buzz_by, earned, hire, hs_standing, leave, standing_by};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// A high school head coach of the tiny world.
fn hs_head(w: &World) -> usize {
    (0..w.high_schools.len()).find_map(|h| w.high_schools[h].coach).expect("a staffed high school")
}

/// An FBS program with an offensive coordinator, and him.
fn fbs_oc(w: &World) -> (usize, usize) {
    (0..w.programs.len())
        .filter(|&p| w.programs[p].division == Division::FBS)
        .find_map(|p| w.programs[p].oc.map(|c| (p, c)))
        .expect("an FBS staff")
}

/// The reported case: a high school coach who wins his state every year
/// is the best in his state, never one of the best in the game to the
/// trade (16 and up on the staff page); his state still reads him at the
/// top, and the same record at FBS does make him one of the best.
#[test]
fn a_state_title_coach_is_the_best_in_his_state_not_in_the_game() {
    let mut rng = Rng::new("state titles");
    let mut c = generate_coach(0, "A".into(), Ethnicity::White, CoachTier::HighSchool, 45, &mut rng);
    for t in c.ability.teaching.iter_mut() {
        *t = 17.0;
    }
    c.ability.scheme = 17.0;
    c.ability.game_management = 17.0;
    c.ability.motivation = 17.0;
    c.ability.discipline = 17.0;
    c.ability.relationships = 17.0;
    let hs = seen_at(CoachTier::HighSchool);
    let mut at_fbs = c.clone();
    for _ in 0..12 {
        c.season_reputation(0.3, 0.0, true, hs);
        c.title_reputation(TitleKind::State, true, 1.0, hs);
        at_fbs.season_reputation(0.3, 0.0, true, Seen::TOP);
        at_fbs.title_reputation(TitleKind::Conference, true, 1.0, Seen::TOP);
    }
    assert!(c.reputation < 13.0, "the trade reads the state title coach at {:.1}", c.reputation);
    assert!(hs.local(c.reputation) >= 17.0, "his state reads him at {:.1}", hs.local(c.reputation));
    assert!(at_fbs.reputation >= 17.0, "the same record at FBS reads {:.1}", at_fbs.reputation);
}

/// FBS and the NFL are the trade's own field: a standing built there reads
/// the same everywhere, and nothing moves for them.
#[test]
fn fbs_work_reads_in_full_everywhere() {
    let top = seen_at(CoachTier::Fbs);
    assert_eq!(top.up(14.37), 14.37);
    assert_eq!(top.read_by(14.37, 0.3), 14.37);
    assert_eq!(seen_at(CoachTier::Nfl).up(9.1), 9.1);
    for tier in [CoachTier::HighSchool, CoachTier::SmallCollege, CoachTier::Fcs] {
        let s = seen_at(tier);
        assert!(s.shows < 1.0);
        for local in [3.0, 8.0, 12.5, 18.0] {
            assert!((s.local(s.up(local)) - local).abs() < 1e-9, "{tier:?} {local}");
        }
        assert_eq!(s.read_by(s.up(18.0), 1.0), s.up(18.0), "an FBS reader reads the trade's standing");
    }
}

/// A high school athletic director reads a high school man as his state
/// does and an FBS coordinator as the trade does; an FBS search reads the
/// trade's standing.
#[test]
fn each_reader_sees_his_own_level() {
    let mut w = tiny();
    let k = hs_head(&w);
    let hs = seen_at(CoachTier::HighSchool);
    w.coaches[k].reputation = hs.up(18.0);
    assert_eq!(earned(&w, k), Some(hs), "a high school man is read where he made his name");
    assert!((hs_standing(&w, k) - 18.0).abs() < 1e-9);
    assert_eq!(standing_by(&w, k, Seen::TOP), w.coaches[k].reputation);
    assert!(w.coaches[k].reputation < 12.0, "to the trade he is no FBS coordinator");
    let (_, o) = fbs_oc(&w);
    assert_eq!(hs_standing(&w, o), w.coaches[o].reputation);
}

/// A great high school year reaches an FBS search at three tenths of what
/// it means to a high school's.
#[test]
fn a_great_high_school_year_reaches_an_fbs_search_in_part() {
    let mut w = tiny();
    let k = hs_head(&w);
    w.coaches[k].recent = vec![0.3, 0.3];
    w.coaches[k].stat_buzz = 0.0;
    let form = 10.0 * 0.3 + 4.0 * 0.3;
    let fbs = buzz_by(&w, k, 0.0, Seen::TOP);
    assert!((fbs - (w.coaches[k].reputation + 0.3 * form)).abs() < 1e-9, "{fbs}");
    let home = buzz_by(&w, k, 0.0, seen_at(CoachTier::HighSchool));
    assert!((home - (hs_standing(&w, k) + form)).abs() < 1e-9, "{home}");
}

/// A high school man in a college job is read more as a college man with
/// each season there.
#[test]
fn where_a_standing_was_built_follows_the_seasons() {
    let mut w = tiny();
    let k = hs_head(&w);
    let (p, o) = fbs_oc(&w);
    leave(&mut w, o, "fired");
    leave(&mut w, k, "left for another job");
    hire(&mut w, k, Employer::College(p), Role::OffensiveCoordinator);
    let first = earned(&w, k).unwrap().shows;
    w.coaches[k].job.as_mut().unwrap().since -= 3;
    let later = earned(&w, k).unwrap().shows;
    assert!((first - 0.3).abs() < 1e-9, "{first}");
    assert!(later > first + 0.2 && later < 1.0, "{first} then {later}");
}

/// A file from before keeps each standing as his own level saw it: on
/// load it goes on the trade's scale, once; FBS standings don't move.
#[test]
fn an_old_file_puts_each_standing_on_the_trades_scale_once() {
    let mut w = tiny();
    let k = hs_head(&w);
    let (_, o) = fbs_oc(&w);
    w.coaches[k].reputation = 18.0;
    w.coaches[o].reputation = 15.0;
    w.standing_rev = 0;
    w.after_load();
    let want = seen_at(CoachTier::HighSchool).up(18.0);
    assert!((w.coaches[k].reputation - want).abs() < 1e-9, "{}", w.coaches[k].reputation);
    assert_eq!(w.coaches[o].reputation, 15.0);
    assert_eq!(w.standing_rev, staff::STANDING_REV);
    w.after_load();
    assert!((w.coaches[k].reputation - want).abs() < 1e-9, "only once");
}

/// Your road's standing is your standing where you start: a high school
/// start reads 6 to the schools around you, as agreed, and less to the trade.
#[test]
fn your_road_standing_is_your_standing_where_you_start() {
    let mut w = tiny();
    let mut y = super::legacy::you();
    y.reputation = 6.0;
    let h = w.high_schools.iter().position(|h| w.states[h.state].code == "TX").unwrap_or(0);
    w.start_career(&y, Job::HighSchool(h), 7);
    let me = w.career.as_ref().unwrap().coach;
    assert!((hs_standing(&w, me) - 6.0).abs() < 1e-9, "{}", hs_standing(&w, me));
    assert!((w.coaches[me].reputation - seen_at(CoachTier::HighSchool).up(6.0)).abs() < 1e-9);
}

/// The screens read a coach as your seat's level sees him: with no seat
/// the trade's standing, at a high school the high schools' own read of a
/// high school man, and an FBS man as the trade reads him anywhere.
#[test]
fn the_screens_read_standing_as_your_seat_sees_it() {
    let mut w = tiny();
    let k = hs_head(&w);
    let hs = seen_at(CoachTier::HighSchool);
    w.coaches[k].reputation = hs.up(18.0);
    assert_eq!(staff::seen_by_you(&w, k), w.coaches[k].reputation, "no seat: the trade's");
    let h = (0..w.high_schools.len()).find(|&h| w.high_schools[h].coach != Some(k)).expect("another school");
    w.start_career(&super::legacy::you(), Job::HighSchool(h), 7);
    let seen = staff::seen_by_you(&w, k);
    assert!((seen - 18.0).abs() < 1e-9, "a high school seat reads him at {seen:.2}");
    let (_, o) = fbs_oc(&w);
    assert_eq!(staff::seen_by_you(&w, o), w.coaches[o].reputation, "an FBS man reads as the trade does");
}
