//! National recruiting lane NR8: the national convention and clinics
//! (`world/ground/scenes/coaches.rs`, "Away from home"; the trips in
//! `world/folk/network.rs`): your clinic draws by your name, the AFCA
//! convention's hallway puts your tree first, and a spring clinic in
//! another state meets that state's coaches.

use crate::calendar::{Date, Weekday};
use crate::world::World;
use crate::world::folk::scene::{self as fscene, Kind as SceneKind};
use crate::world::ground::scenes::{self, Away, Kind};
use crate::world::ground::{Holder, Memory, Who, areas, people};

fn you(w: &World) -> usize {
    w.career.as_ref().unwrap().coach
}

fn prog(w: &World) -> usize {
    w.seat.and_then(|s| s.program).unwrap()
}

/// Your memory with a man of your tree, met long ago.
fn tree_row(w: &mut World, who: Who) {
    let d = w.today;
    let yh = Holder::Coach(you(w) as u32);
    let m = w.ground.entry(who, yh, || Memory::new(who, yh, 0.0, d));
    m.points = 30.0;
    m.contacts = 6;
    m.met = d.add(-6 * 365);
    m.known_since = Some(d.add(-4 * 365));
    m.roots.tree = true;
}

/// Coached schools moved to a state's center (a town the table doesn't
/// know), so a clinic there has a room of coaches.
fn into_state(w: &mut World, st: usize, n: usize) -> Vec<usize> {
    let home = w.programs[prog(w)].state;
    let v: Vec<usize> = (0..w.high_schools.len())
        .filter(|&h| w.high_schools[h].state != home && w.high_schools[h].coach.is_some())
        .take(n)
        .collect();
    assert_eq!(v.len(), n, "schools to move");
    for &h in &v {
        w.high_schools[h].state = st;
        w.high_schools[h].town = "Nowhere Junction".into();
    }
    v
}

/// The trip the network offers a week ahead of `when`: its scene's id.
fn trip(w: &mut World, when: Date) -> u32 {
    let offer = when.add(-7);
    w.today = offer;
    crate::world::folk::network::day(w, offer);
    let s = w.folk.scenes.iter().rev().find(|s| s.kind == SceneKind::Trip && s.date == when).expect("the trip offered");
    let id = s.id;
    w.today = when;
    id
}

#[test]
fn the_convention_moves_to_february_from_2027() {
    // Charlotte, January 11 to 13, 2026; Indianapolis, February 14 to 16,
    // 2027 (the AFCA's move of 5 December 2025).
    assert_eq!(scenes::afca_day(2026), Date::ymd(2026, 1, 11));
    assert_eq!(scenes::afca_host(2026).0, "Charlotte");
    assert_eq!(scenes::afca_day(2027), Date::ymd(2027, 2, 14));
    assert_eq!(scenes::afca_host(2027).0, "Indianapolis");
    for y in 2027..2040 {
        let d = scenes::afca_day(y);
        assert_eq!((d.month(), d.weekday()), (2, Weekday::Sun), "{y}");
    }
}

#[test]
fn your_clinic_draws_by_your_name() {
    let mut w = super::legacy::seat("college");
    let p = prog(&w);
    let home = areas::campus(&w, p);
    let c = you(&w);
    let read = |w: &mut World, prestige: f64, renown: f64| {
        w.programs[p].prestige = prestige;
        w.coaches[c].renown = renown;
        let d = scenes::clinic_day(w, p, Date::ymd(w.dates.season, 3, 1)).expect("a clinic day");
        w.today = d;
        let slot = scenes::coach_slots(w, p, d.on_or_before(Weekday::Mon))
            .into_iter()
            .map(|x| x.1)
            .find(|s| s.kind == crate::world::ground::week::SlotKind::Clinic)
            .expect("the clinic's slot");
        let id = scenes::start(w, p, Kind::Clinic, &slot).expect("the clinic's scene");
        let s = fscene::open(w, id).unwrap();
        let miles: Vec<f64> = scenes::state(&s)
            .people
            .iter()
            .filter_map(|&x| people::school(w, x))
            .map(|h| crate::world::geo::miles_between(home, areas::school_place(w, h)))
            .collect();
        w.folk.scenes.retain(|x| x.id != id);
        (scenes::clinic_reach(w, p), miles)
    };
    let (small_reach, small) = read(&mut w, 0.0, 1.0);
    let (big_reach, big) = read(&mut w, 1.0, 20.0);
    // The smallest name (renown 1 of 20) and the biggest.
    assert!((159.0 - small_reach).abs() < 1e-9 && big_reach == 600.0, "{small_reach} {big_reach}");
    assert!(!small.is_empty() && !big.is_empty(), "coaches came");
    // Past about nine reaches nobody comes to a small name's clinic; a blue
    // blood's draws from beyond the old 400-mile ring.
    assert!(small.iter().all(|&m| m <= 9.3 * small_reach), "{small:?}");
    assert!(big.iter().any(|&m| m > 400.0), "{big:?}");
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    assert!(mean(&big) > mean(&small), "{} against {}", mean(&big), mean(&small));
}

#[test]
fn the_convention_hallway_puts_your_tree_first() {
    let mut w = super::legacy::seat("college");
    let p = prog(&w);
    let when = scenes::afca_day(w.dates.title_game.year());
    let came = scenes::away_crowd(&w, Away::National, when);
    assert!(came.len() >= 2, "coaches came: {}", came.len());
    let states: Vec<usize> =
        came.iter().filter_map(|&c| people::school(&w, c)).map(|h| w.high_schools[h].state).collect();
    assert!(states.iter().any(|&s| s != states[0]), "from more than one state");
    // The last man in the crowd is of your tree: the hallway finds him.
    let tree_man = *came.last().unwrap();
    tree_row(&mut w, tree_man);
    let id = trip(&mut w, when);
    let s = fscene::open(&mut w, id).unwrap();
    assert!(s.picks.iter().any(|x| x.code == 90));
    let s = fscene::answer(&mut w, id, 90).unwrap();
    assert!(s.done);
    let all = s.outcome.join(" ");
    assert!(all.contains("The convention in "), "{all}");
    assert!(all.contains("1 of your tree first"), "{all}");
    assert!(all.contains("The AFCA convention in "), "{all}");
    // He and the others in the hallway have a memory with your program now.
    assert!(w.ground.get(tree_man, Holder::Program(p as u32)).is_some(), "the tree man in the hallway");
}

#[test]
fn a_spring_clinic_in_another_state_meets_its_coaches() {
    let mut w = super::legacy::seat("college");
    let p = prog(&w);
    let when = Date::nth_weekday(w.dates.spring_practice.0.year(), 3, Weekday::Sat, 3);
    let id = trip(&mut w, when);
    let states = scenes::away_states(&w, p);
    assert!(!states.is_empty() && states.len() <= scenes::AWAY_STATES);
    assert!(!states.contains(&w.programs[p].state), "your own state has your clinic");
    let st = states[0];
    let name = scenes::state_words(st);
    let moved = into_state(&mut w, st, 30);
    let s = fscene::open(&mut w, id).unwrap();
    assert_eq!(s.title, format!("A coaching clinic in {name}"));
    for (k, &x) in states.iter().enumerate() {
        let code = [91, 93, 94][k];
        let pick = s.picks.iter().find(|q| q.code == code).expect("a talk pick a state");
        assert!(pick.label.ends_with(scenes::state_words(x)), "{}", pick.label);
    }
    let before: Vec<bool> = moved
        .iter()
        .map(|&h| {
            let c = Who::Coach(w.high_schools[h].coach.unwrap() as u32);
            w.ground.get(c, Holder::Program(p as u32)).is_some()
        })
        .collect();
    let s = fscene::answer(&mut w, id, 91).unwrap();
    assert!(s.done);
    let all = s.outcome.join(" ");
    assert!(all.contains(&format!("The {name} clinic: ")), "{all}");
    assert!(all.contains("in your session"), "{all}");
    assert!(all.contains("You talk "), "{all}");
    // The coaches in your session met you; nobody outside the state came.
    let came = scenes::away_crowd(&w, Away::Clinic(st), when);
    assert!(!came.is_empty());
    assert!(came.iter().all(|&c| people::school(&w, c).is_some_and(|h| w.high_schools[h].state == st)));
    let now = moved
        .iter()
        .filter(|&&h| {
            let c = Who::Coach(w.high_schools[h].coach.unwrap() as u32);
            w.ground.get(c, Holder::Program(p as u32)).is_some()
        })
        .count();
    assert!(now > before.iter().filter(|&&b| b).count(), "the state's coaches met you");
}
