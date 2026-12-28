//! College rosters for the test worlds. `World::empty` stands at the start
//! of a world's history: its schools have staffs and its NFL clubs have men,
//! but the colleges get theirs from the 12 spin-up years, which a unit test
//! can't afford. A test that reads a rival's room, an offer's playing time
//! or who a school needs would find nobody anywhere, every room wide open
//! and every school the same. [`fill`] puts the men a world's teams carry in
//! February on every FBS roster: the returning ones, last season's freshmen
//! to juniors, with this winter's signees still to come.
//!
//! The men are made once in a test run and copied into each world, so a
//! world costs a copy, not a build.

use crate::player::{DepthLabel, Events, Level, OptF64, OptIdx, PlayingTime, SeasonRecord};
use crate::positions::Position;
use crate::rng::Rng;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::{Person, Stage, World, pro};
use std::sync::OnceLock;

/// What a world's FBS men are rated at each place of a room, best first
/// (`afm_tools`' `league_chart.rs`, measured on worlds 661 and 659).
const FBS: [(Position, &[f64]); 14] = [
    (Position::QB, &[58.2, 52.3, 47.6, 43.6, 40.6, 38.7]),
    (Position::RB, &[64.3, 59.4, 56.5, 53.9, 51.6, 50.0, 48.1, 46.8]),
    (Position::WR, &[66.2, 62.1, 59.7, 57.9, 56.1, 54.7, 53.3, 52.1, 50.9, 49.8, 48.5, 47.4, 46.4, 45.1, 44.0, 43.2]),
    (Position::TE, &[61.6, 56.0, 52.3, 49.0, 46.4, 43.6, 42.0]),
    (Position::OT, &[63.7, 59.5, 56.4, 53.5, 51.3, 49.7, 48.2, 47.4]),
    (Position::IOL, &[63.1, 57.8, 54.7, 51.7, 49.5, 48.0, 46.7]),
    (Position::EDGE, &[64.3, 60.1, 56.9, 54.4, 52.1, 50.6, 49.4, 48.5]),
    (Position::DT, &[61.2, 56.6, 52.9, 50.6, 48.6]),
    (Position::LB, &[62.2, 58.0, 55.3, 53.1, 51.0, 49.1, 47.2, 45.8, 44.2, 42.6, 41.3, 40.0, 38.5]),
    (Position::CB, &[64.4, 60.2, 57.4, 55.0, 53.0, 51.6, 50.5, 49.6]),
    (Position::S, &[62.5, 57.9, 54.5, 52.0, 50.1, 48.5, 47.0, 46.1]),
    (Position::K, &[60.3, 52.3, 47.8]),
    (Position::P, &[59.8, 51.1]),
    (Position::LS, &[63.1, 55.9]),
];

/// How far the best and the worst team's men sit from the typical team's by
/// its name, and a room's and a man's own spread (the same worlds).
const TEAM: f64 = 5.0;
const ROOM: f64 = 3.1;
const MAN: f64 = 2.3;

/// The men, in id order, each with his program.
struct Men {
    people: Vec<Person>,
    next_person: u32,
}

/// Puts a February roster on every FBS program of a world just made by
/// `World::empty` with these options (before anyone is added to it).
pub(crate) fn fill(w: &mut World) {
    static MEN: OnceLock<Men> = OnceLock::new();
    let (first, at) = (w.next_person, w.people.len());
    let men = MEN.get_or_init(|| {
        let mut men = make(w);
        seat_men(w, &men);
        pay(w, &mut men.people, at);
        for p in &mut w.programs {
            p.roster.retain(|&i| i < at);
        }
        w.people.truncate(at);
        men
    });
    assert_eq!(first, men.people[0].player.id, "every seat world starts the same");
    seat_men(w, men);
    w.next_person = men.next_person;
}

fn seat_men(w: &mut World, men: &Men) {
    for p in &men.people {
        w.programs[p.college.unwrap()].roster.push(w.people.len());
        w.people.push(p.clone());
    }
}

/// Last July's NIL money, by the game's own split of each school's budget
/// (`college::splits_for`), so a going rate is a real one. `at` is where
/// the men start in the world's people. The budgets are the ones the
/// schools had last July; an empty world's start this year's at nothing.
fn pay(w: &mut World, men: &mut [Person], at: usize) {
    let year = w.year - 1;
    let start: Vec<f64> = w.programs.iter().map(|p| p.collective.budget).collect();
    for j in 0..w.programs.len() {
        let earned = crate::world::staff::program_earned(w, j);
        w.programs[j].collective.budget = crate::world::ncaa::nil_budget(&w.programs[j], year, earned, &w.changes);
    }
    let index: std::collections::HashMap<u32, usize> =
        w.people[at..].iter().enumerate().map(|(k, p)| (p.player.id, k)).collect();
    for j in (0..w.programs.len()).filter(|&j| !w.programs[j].roster.is_empty()) {
        for (id, school, collective, _) in crate::world::front_office::college::splits_for(w, j, year) {
            let Some(&k) = index.get(&id) else { continue };
            let p = &mut men[k];
            // He was at a high school, or not paid yet, last July.
            if p.college_seasons == 0 {
                continue;
            }
            p.cal.nil_school = school as f32;
            p.cal.nil_paid = (school + collective) as f32;
            p.nil_income = school + collective;
        }
    }
    for (p, budget) in w.programs.iter_mut().zip(start) {
        p.collective.budget = budget;
    }
}

/// Sends every man on program `j`'s roster away, for a test that builds its
/// own team there man by man.
pub(crate) fn clear(w: &mut World, j: usize) {
    for i in std::mem::take(&mut w.programs[j].roster) {
        let p = &mut w.people[i];
        p.stage = Stage::Done;
        p.college = None;
    }
}

/// [`clear`] at every school, for a test whose own men are the whole
/// comparison.
pub(crate) fn clear_all(w: &mut World) {
    for j in 0..w.programs.len() {
        clear(w, j);
    }
}

fn make(w: &mut World) -> Men {
    let next = w.next_person;
    let mut rng = Rng::new(w.options.seed ^ 0x5EA7_ED01);
    let mut fbs: Vec<usize> = (0..w.programs.len())
        .filter(|&j| w.programs[j].division == Division::FBS && w.programs[j].plays(w.year))
        .collect();
    fbs.sort_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige).then(a.cmp(&b)));
    let n = fbs.len() as f64;
    let mut people = Vec::new();
    for (rank, &j) in fbs.iter().enumerate() {
        let team = TEAM * (2.0 * (rank as f64 + 0.5) / n - 1.0);
        for (pos, places) in &FBS {
            let room = team + rng.normal(0.0, ROOM);
            for (k, place) in places.iter().enumerate() {
                let rating = (place + room + rng.normal(0.0, MAN)).clamp(30.0, 92.0);
                if let Some(p) = man(w, j, *pos, k, rating, &mut rng) {
                    people.push(p);
                }
            }
        }
    }
    let made = Men { people, next_person: w.next_person };
    w.next_person = next;
    made
}

/// The man at place `k` of a room in the fall to come, or none when that
/// place is a freshman's who hasn't arrived yet.
fn man(w: &mut World, j: usize, pos: Position, k: usize, rating: f64, rng: &mut Rng) -> Option<Person> {
    let starters = crate::league::depth_slots(pos).starters;
    // Seasons he has played: upperclassmen start, the bottom of the room is
    // young.
    let odds: [(u32, f64); 4] = match k {
        _ if k < starters => [(0, 0.03), (1, 0.22), (2, 0.35), (3, 0.40)],
        _ if k < 2 * starters => [(0, 0.12), (1, 0.36), (2, 0.32), (3, 0.20)],
        _ => [(0, 0.42), (1, 0.36), (2, 0.16), (3, 0.06)],
    };
    let seasons = rng.weighted(&odds);
    // A third of the men sat out a first year.
    let sat = (rng.next() < 0.33) as u32;
    let seed = rng.next_u32();
    if seasons == 0 && sat == 0 {
        return None;
    }
    let mut p = pro::veteran(w, pos, rating, 18 + seasons + sat, seed);
    p.stage = Stage::College;
    p.college = Some(j);
    p.path = vec![j];
    p.college_seasons = seasons;
    p.redshirt_used = sat == 1;
    // What the services had him at: his play now, less what his years added.
    p.stars = match rating - 2.0 * (seasons + sat) as f64 {
        x if x >= 72.0 => 5,
        x if x >= 62.0 => 4,
        x if x >= 46.0 => 3,
        _ => 2,
    };
    if pos.is_specialist() {
        (p.stars, p.camp_stars) = (p.stars.min(3), p.stars);
    }
    p.walk_on = p.stars == 2 && k >= 2 * starters;
    let role = match k {
        _ if seasons == 0 => PlayingTime::Redshirt,
        _ if k < starters => PlayingTime::Starter,
        _ if k < 2 * starters => PlayingTime::Rotation,
        _ => PlayingTime::Backup,
    };
    p.last_role = Some(role);
    if seasons > 0 {
        p.last_performance = Some(rating - 2.0 + rng.normal(0.0, 3.0)).into();
    }
    let row = SeasonRecord {
        age: p.player.age,
        level: Level::FBS,
        position: pos,
        playing_time: role,
        overall_start: rating - 2.0,
        overall: rating,
        potential: p.player.original_potential,
        performance: p.last_performance,
        level_rating: None,
        level_rating_end: None,
        coaching: 10.0,
        events: Events::default(),
        games_missed: 0,
        adjustment: OptF64::NONE,
        spring_gain: OptF64::NONE,
        spring_open: OptF64::NONE,
        team: OptIdx::NONE,
        depth: DepthLabel::NONE,
        situation: OptF64::NONE,
        results: OptF64::NONE,
    };
    p.player.history.push(row);
    Some(p)
}

#[test]
fn a_college_seat_has_a_team_at_every_fbs_school() {
    let (w, again) = (super::legacy::seat("scholarship"), super::legacy::seat("scholarship"));
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let mut fbs = 0;
    for (j, p) in w.programs.iter().enumerate().filter(|(_, p)| p.division == Division::FBS && p.plays(w.year)) {
        fbs += 1;
        assert!((55..=95).contains(&p.roster.len()), "{}: {} men", p.real_name, p.roster.len());
        for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
            let n = p.roster.iter().filter(|&&i| w.people[i].player.position == pos).count();
            assert!(n >= crate::league::depth_slots(pos).starters, "{}: {n} {}", p.real_name, pos.name());
        }
        for &i in &p.roster {
            let q = &w.people[i];
            assert!(q.stage == Stage::College && q.college == Some(j) && q.college_seasons <= 3, "{}", q.name);
        }
        // Two worlds hold the same men, each his own copy.
        assert_eq!(p.roster, again.programs[j].roster);
    }
    assert!(fbs > 120 && !w.programs[mine].roster.is_empty(), "{fbs}");
    assert!(w.people.windows(2).all(|x| x[0].player.id < x[1].player.id), "the people stay in id order");
    // A starter was paid last July, more at a power school.
    let paid = |power: bool| {
        let mut v: Vec<f64> = (w.people.iter())
            .filter(|p| p.stage == Stage::College && p.last_role == Some(PlayingTime::Starter))
            .filter(|p| w.programs[p.college.unwrap()].power_conference(w.year) == power)
            .map(|p| p.nil_paid())
            .collect();
        v.sort_by(f64::same_cmp);
        v[v.len() / 2]
    };
    assert!(paid(false) > 10_000.0 && paid(true) > 2.0 * paid(false), "{} and {}", paid(true), paid(false));
    // The point of it: a recruit reads a different room at each school.
    let kid = (0..w.people.len())
        .find(|&i| w.people[i].player.position == Position::WR && w.people[i].stars == 3)
        .expect("a three-star receiver");
    let rooms: Vec<f64> = (0..w.programs.len())
        .filter(|&j| !w.programs[j].roster.is_empty())
        .map(|j| crate::world::spot_room::room(&w, kid, j).size())
        .collect();
    let (low, high) = rooms.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    assert!(high - low > 0.3, "rooms from {low} to {high}");
}
