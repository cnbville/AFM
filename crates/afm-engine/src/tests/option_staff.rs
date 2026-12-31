//! Who runs the option (option offense, lane OP2; `world/option_staff.rs`,
//! `docs/design/option-offense.md`): the schools that ran it start with
//! staffs who know it and nobody else puts it in; an academy's search puts
//! the men who run it first; a file from before it loads and the academies
//! switch at the next spring install, at the cost of learning it; each
//! staff has its own flavor; an option team starts three backs and two
//! receivers; and an option staff carries its own squad and draws its own
//! recruits. The offer at your own academy is tested with the
//! install meeting (`install_meet`).

use crate::game::guide::{Firm, Guidelines};
use crate::game::{GameTeam, OffScheme, Staff};
use crate::league::{DepthSlots, depth_slots};
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::coach::{Employer, Group, Role};
use crate::world::data::Division;
use crate::world::option_staff as opt;
use crate::world::season::depth_chart;
use crate::world::spot_room::from_men;
use crate::world::staff;
use crate::world::systems::{self, Installed, Kind, OFFENSES, OPTION, OPTION_SLOT, PerSystem, SLOTS};
use crate::world::{SPIN_UP_YEARS, World, WorldOptions, ncaa};

/// A world before its first season, `year`.
fn world(year: i32) -> World {
    world_of(year, WorldOptions::default().seed)
}

fn world_of(year: i32, seed: u32) -> World {
    let start_year = year + SPIN_UP_YEARS as i32;
    let w = World::empty(WorldOptions { seed, scale: 0.001, history_years: 0, start_year, ..Default::default() });
    assert_eq!(w.year, year);
    w
}

fn find(w: &World, name: &str) -> usize {
    w.programs.iter().position(|p| p.real_name == name).unwrap_or_else(|| panic!("{name} is in the world"))
}

/// The FBS schools that have the option in, by name.
fn running(w: &World) -> Vec<String> {
    let mut v: Vec<String> = w
        .programs
        .iter()
        .filter(|p| p.division == Division::FBS && p.plays(w.year) && opt::runs_it(p))
        .map(|p| p.real_name.clone())
        .collect();
    v.sort();
    v
}

fn academies(w: &World) -> Vec<usize> {
    (0..w.programs.len()).filter(|&p| ncaa::service_academy(&w.programs[p])).collect()
}

#[test]
fn the_schools_that_ran_it_start_with_staffs_who_know_it_and_nobody_else_puts_it_in() {
    for (year, others) in [(1996, &["Nebraska", "Ohio", "Rice"][..]), (2010, &["Georgia Tech"][..]), (2026, &[][..])] {
        let mut w = world(year);
        for name in opt::schools() {
            find(&w, name);
        }
        let mut want: Vec<String> = ["Air Force", "Army", "Navy"].iter().chain(others).map(|s| s.to_string()).collect();
        want.sort();
        assert_eq!(running(&w), want, "{year}");
        for prog in w.programs.iter().filter(|p| opt::runs_it(p)) {
            for c in [prog.head_coach, prog.oc].into_iter().flatten() {
                assert!(opt::from_it(&w, c), "{} {year}: his own offense", prog.real_name);
                assert!(w.coaches[c].systems.know[OPTION_SLOT] >= 0.85);
            }
        }
        // Every other coach knows only a little of it, and no pro or high
        // school staff has it in.
        assert!(w.coaches.iter().all(|c| c.systems.option.is_some() || c.systems.know[OPTION_SLOT] <= 0.3));
        assert!(w.clubs.iter().all(|c| c.installed.off != OPTION));
        // Another spring changes nothing by itself.
        systems::spring_install(&mut w);
        assert_eq!(running(&w), want, "{year}, a spring on");
        assert_eq!(w.log.fbs_systems[OPTION_SLOT] as usize, want.len());
    }
}

#[test]
fn recorded_history_begins_with_the_real_option_schools_whatever_the_spin_up_made() {
    let mut w = world(1984);
    assert_eq!(running(&w), ["Air Force", "Army", "Nebraska"]);
    // In the spin-up a school that never ran it hired a man who brought it.
    let (army, p) = (find(&w, "Army"), find(&w, "Purdue"));
    let man = w.coaches[w.programs[army].oc.unwrap()].systems;
    for c in [w.programs[p].head_coach, w.programs[p].oc].into_iter().flatten() {
        w.coaches[c].systems = man;
    }
    w.programs[p].installed.off = OPTION;
    w.year = 1996;
    systems::spring_install(&mut w);
    assert!(opt::runs_it(&w.programs[p]));
    let real = ["Air Force", "Army", "Navy", "Nebraska", "Ohio", "Rice"];
    w.start_recording();
    assert_eq!(running(&w), real, "from its first day");
    systems::spring_install(&mut w);
    assert_eq!(running(&w), real, "and the spring's install keeps it");
}

#[test]
fn each_staff_plays_its_own_mix_and_the_gun_came_with_the_times() {
    let mix = |w: &World, name: &str| opt::mix(w, &w.programs[find(w, name)]);
    // The wishbones and flexbones of the 1990s stood under center.
    let old = world(1996);
    for name in ["Air Force", "Army", "Navy"] {
        let m = mix(&old, name);
        assert!(m.gun <= 0.1 && m.wing == 0.0, "{name} 1996: {m:?}");
    }
    let now = world(2026);
    let guns: Vec<f64> = ["Air Force", "Army", "Navy"].iter().map(|n| mix(&now, n).gun).collect();
    assert!(guns.iter().all(|g| (0.15..=0.9).contains(g)), "both looks today: {guns:?}");
    assert!(guns[0] != guns[1] && guns[1] != guns[2], "each its own: {guns:?}");
    // Navy's staff since 2024 comes out of the Wing-T as well.
    assert!(mix(&now, "Navy").wing > 0.2 && mix(&now, "Army").wing == 0.0);
    // A school that doesn't run it asks the game for nothing.
    assert_eq!(mix(&now, "Alabama"), crate::game::option::Mix::default());
}

/// The world as a file from before staffs could run the option holds it:
/// nobody knows it, no fit reads it, and the academies run a common offense.
fn before_it(w: &mut World) {
    for c in w.coaches.iter_mut() {
        c.systems.know[OPTION_SLOT] = 0.0;
        c.systems.option = None;
    }
    for n in w.system_norms.iter_mut() {
        n.score[OPTION_SLOT] = 0.0;
    }
    for p in w.programs.iter_mut().filter(|p| p.installed.off == OPTION) {
        p.installed.off = 4;
    }
    w.option_rev = 0;
}

#[test]
fn a_file_from_before_it_loads_and_the_academies_switch_next_spring() {
    // Eleven numbers a coach, a job and a season, as those files hold them.
    #[derive(serde::Serialize)]
    struct Old {
        know: [f64; 11],
    }
    let bytes = rmp_serde::to_vec_named(&Old { know: [0.5; 11] }).unwrap();
    let s: systems::Systems = crate::save::from_bytes(&bytes).expect("eleven numbers read as twelve");
    assert_eq!((s.know[10], s.know[OPTION_SLOT], s.option), (0.5, 0.0, None));

    let mut w = crate::tests::legacy::seat("scholarship");
    before_it(&mut w);
    let f = std::env::temp_dir().join(format!("afm_before_option_{}.afm", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let mut w = crate::save::read_world(&f).unwrap();
    std::fs::remove_file(&f).unwrap();
    w.after_load();
    assert_eq!(w.option_rev, opt::REV);
    let three = academies(&w);
    assert_eq!(three.len(), 3);
    // The others know a little of it at most; the academies' staffs run
    // it, and know it no worse than what they ran.
    let little: Vec<f64> = (w.coaches.iter().filter(|c| !c.retired && c.systems.option.is_none()))
        .map(|c| c.systems.know[OPTION_SLOT])
        .collect();
    let mean = little.iter().sum::<f64>() / little.len() as f64;
    assert!(little.iter().all(|k| *k <= 0.3) && (0.03..0.2).contains(&mean), "{mean:.3}");
    for &p in &three {
        for c in [w.programs[p].head_coach, w.programs[p].oc].into_iter().flatten() {
            let know = w.coaches[c].systems.know;
            assert!(opt::from_it(&w, c));
            assert!(Kind::Offense.common().iter().all(|&s| know[s] <= know[OPTION_SLOT]), "{know:?}");
        }
        assert_ne!(w.programs[p].installed.off, OPTION, "not in the middle of a season");
    }
    assert!(w.system_norms.iter().any(|n| n.score[OPTION_SLOT] != 0.0), "the fits read it");
    // Loaded again, nothing more changes.
    let know: Vec<PerSystem> = w.coaches.iter().map(|c| c.systems.know).collect();
    w.after_load();
    assert!(know.iter().zip(&w.coaches).all(|(k, c)| *k == c.systems.know));

    w.year += 1;
    systems::spring_install(&mut w);
    for (p, prog) in w.programs.iter().enumerate() {
        assert_eq!(opt::runs_it(prog), three.contains(&p), "{}", prog.real_name);
    }
    for &p in &three {
        assert!(w.programs[p].installed.off_known < 1.0, "a new offense costs what it always costs");
    }
}

#[test]
fn an_academys_search_puts_the_men_who_run_it_first() {
    let mut w = world(2026);
    let army = find(&w, "Army");
    let other = find(&w, "Purdue");
    let man = w.programs[find(&w, "Navy")].oc.expect("a coordinator");
    let plain = w.programs[other].oc.expect("a coordinator");
    let at = |w: &World, c: usize, p: usize, r: Role| opt::edge(w, c, Employer::College(p), r, 0.0);
    assert!(at(&w, man, army, Role::HeadCoach) > 0.0 && at(&w, plain, army, Role::HeadCoach) == 0.0);
    assert!(at(&w, man, army, Role::OffensiveCoordinator) > 0.0);
    assert!(at(&w, man, army, Role::PositionCoach(Group::OL)) > 0.0);
    // Elsewhere his offense is held against him, and nobody else's is.
    assert!(at(&w, man, other, Role::HeadCoach) < 0.0 && at(&w, plain, other, Role::HeadCoach) == 0.0);
    assert_eq!(at(&w, man, army, Role::DefensiveCoordinator), 0.0);
    assert!(opt::men(&w, Employer::College(army), Role::HeadCoach).contains(&man));
    // But not the head coach of a rival academy, in the job or out of it.
    let navy = find(&w, "Navy");
    let rival = w.programs[navy].head_coach.expect("a head coach");
    for _ in 0..2 {
        assert_eq!(at(&w, rival, army, Role::HeadCoach), 0.0);
        assert!(!opt::men(&w, Employer::College(army), Role::HeadCoach).contains(&rival));
        if w.coaches[rival].job.is_some() {
            staff::leave(&mut w, rival, "fired");
        }
    }
    staff::fill_now(&mut w, Employer::College(navy), Role::HeadCoach, 0.5);

    // Search after search at the three, in five worlds: most hire a man from
    // it, and what he runs follows from who was hired.
    let mut from = 0;
    let mut n = 0;
    for seed in [1, 2, 3, 4, 5] {
        let mut w = world_of(2026, seed);
        for _ in 0..4 {
            for p in academies(&w) {
                let old = w.programs[p].head_coach.expect("a head coach");
                staff::leave(&mut w, old, "fired");
                let prestige = w.programs[p].prestige;
                staff::fill_now(&mut w, Employer::College(p), Role::HeadCoach, prestige);
                let new = w.programs[p].head_coach.expect("a new head coach");
                n += 1;
                from += opt::from_it(&w, new) as i32;
            }
            w.year += 1;
            systems::spring_install(&mut w);
            for p in academies(&w) {
                let prog = &w.programs[p];
                if opt::from_it(&w, prog.head_coach.unwrap()) {
                    assert!(opt::runs_it(prog), "{} hired him to run it", prog.real_name);
                }
            }
        }
    }
    println!("{from} of {n} searches hired a man from the option");
    assert!(from * 2 > n, "{from} of {n} searches hired a man from the option");
}

#[test]
fn an_option_school_carries_on_with_it_when_its_head_coach_left_on_his_own() {
    // What Nebraska's search gives a man from the option and one who isn't,
    // and whether it calls them by name.
    let after = |why: &'static str| {
        let mut w = world(1996);
        let p = find(&w, "Nebraska");
        let man = w.programs[find(&w, "Rice")].oc.expect("a coordinator");
        let plain = w.programs[find(&w, "Purdue")].oc.expect("a coordinator");
        let old = w.programs[p].head_coach.expect("a head coach");
        staff::leave(&mut w, old, why);
        let e = Employer::College(p);
        let carry = staff::carry_on(&w, e);
        let at = |c: usize| opt::edge(&w, c, e, Role::HeadCoach, carry);
        (at(man), at(plain), opt::calls_them(&w, e, Role::HeadCoach))
    };
    let (his, other, calls) = after("left for another job");
    assert!(his > 0.0 && other == 0.0 && calls);
    // After a firing it wants a change.
    assert_eq!(after("fired"), (0.0, 0.0, false));
}

#[test]
fn the_offense_a_coach_knows_best_after_years_of_coaching_it_is_his() {
    let mut w = world(2026);
    let navy = find(&w, "Navy");
    let head = w.programs[navy].head_coach.unwrap();
    let c = w.programs[navy].oc.unwrap();
    let from = w.coaches[c].systems;
    // How many years until he comes from the option, or no longer does.
    let years = |w: &mut World, c: usize, head: Option<usize>| {
        let before = opt::from_it(w, c);
        (1..=12).find(|_| {
            w.year += 1;
            opt::a_year_on(w, c, head);
            opt::from_it(w, c) != before
        })
    };
    // Where it is run, it stays his.
    assert_eq!(years(&mut w, c, Some(head)), None);
    // A coordinator from another offense, under a head coach who doesn't
    // know the option: he learns it by coaching it.
    w.coaches[head].systems.option = None;
    w.coaches[head].systems.know[OPTION_SLOT] = 0.1;
    w.coaches[c].systems.option = None;
    w.coaches[c].systems.know = [0.2; SLOTS];
    w.coaches[c].systems.know[1] = 0.9;
    let n = years(&mut w, c, Some(head)).expect("he takes it up");
    assert!((5..=9).contains(&n), "after {n} years");
    // Under one who comes from it, played the way he plays it.
    w.coaches[head].systems = from;
    w.coaches[c].systems.option = None;
    w.coaches[c].systems.know[OPTION_SLOT] = 0.95;
    assert_eq!(years(&mut w, c, Some(head)), Some(1));
    assert_eq!(w.coaches[c].systems.option, from.option);
    // Men from it at schools that run something else adapt in a few years,
    // sooner where they know that offense already.
    let away: Vec<usize> = (0..w.programs.len())
        .filter(|&p| w.programs[p].division == Division::FBS && !opt::runs_it(&w.programs[p]))
        .filter_map(|p| w.programs[p].oc)
        .take(60)
        .collect();
    let mut all = Vec::new();
    for &g in &away {
        w.coaches[g].systems = from;
        all.push(years(&mut w, g, None).expect("he adapts"));
        let know = w.coaches[g].systems.know;
        assert!(Kind::Offense.common().iter().any(|&s| know[s] >= know[OPTION_SLOT]), "{know:?}");
    }
    let mean = all.iter().sum::<i32>() as f64 / all.len() as f64;
    assert!(all.iter().all(|&n| (2..=9).contains(&n)) && (3.0..=8.0).contains(&mean), "{all:?}");
}

#[test]
fn it_goes_in_elsewhere_only_with_a_coach_who_brings_it() {
    // A firm guideline for something else keeps an option coach's offense
    // out, and one for the option brings it in anywhere in college.
    let mut w = world(2026);
    let p = find(&w, "Purdue");
    let c = w.programs[p].oc.unwrap();
    let value = [0.0; SLOTS];
    let inst = w.programs[p].installed;
    let pick = |w: &World, g: &Guidelines| {
        systems::weigh(w, &w.programs[p], &inst, Kind::Offense, c, &value, g, 7).expect("a pick").pick
    };
    assert_ne!(pick(&w, &Guidelines::default()), OPTION);
    let mut asks = Guidelines::default();
    asks.system.to = Some(OffScheme::Option);
    asks.system.firm = Firm::Firm;
    assert_eq!(pick(&w, &asks), OPTION, "asked for, a staff learns it");
    // Knowing it well is not enough to put it in: it must be his offense.
    w.coaches[c].systems.know[OPTION_SLOT] = 1.0;
    assert_ne!(pick(&w, &Guidelines::default()), OPTION);
    // At an academy a man from it runs it.
    let army = find(&w, "Army");
    let oc = w.programs[army].oc.unwrap();
    let at = Installed { off: 0, by: [None; 3], ..w.programs[army].installed };
    let x = systems::weigh(&w, &w.programs[army], &at, Kind::Offense, oc, &value, &Guidelines::default(), 7).unwrap();
    assert_eq!(x.pick, OPTION);
    let mut other = Guidelines::default();
    other.system.to = Some(OffScheme::SpreadOption);
    other.system.firm = Firm::Firm;
    let x = systems::weigh(&w, &w.programs[army], &at, Kind::Offense, oc, &value, &other, 7).unwrap();
    assert_ne!(x.pick, OPTION, "his head coach wants another");
}

#[test]
fn an_academys_head_coach_from_the_defense_keeps_the_option_and_one_with_his_own_offense_does_not() {
    let mut w = world(2026);
    let navy = find(&w, "Navy");
    let head = w.programs[navy].head_coach.unwrap();
    let oc = w.programs[navy].oc.unwrap();
    // A defensive man with a leaning of his own to a common offense.
    w.coaches[head].systems.option = None;
    w.coaches[head].systems.know = [0.2; SLOTS];
    w.coaches[head].systems.know[0] = 1.0;
    let asks = |w: &World| crate::world::guide::program_guidelines(w, &w.programs[navy]).system.to;
    w.coaches[head].came_up = Group::DB;
    assert!(opt::seeks_it(&w, navy), "he looks for a coordinator who runs it");
    assert_eq!(asks(&w), None, "the offense is left to the option's men");
    w.programs[navy].installed.off = 0;
    w.programs[navy].installed.by = [Some(oc); 3];
    systems::spring_install(&mut w);
    assert!(opt::runs_it(&w.programs[navy]), "his coordinator runs it");
    w.programs[navy].oc = None;
    systems::spring_install(&mut w);
    assert!(opt::runs_it(&w.programs[navy]), "and it stays in while that job is open");
    // A defensive man who comes from it puts it in himself.
    w.coaches[head].systems.option = w.coaches[oc].systems.option;
    w.programs[navy].installed.off = 0;
    systems::spring_install(&mut w);
    assert!(!opt::leaves_it(&w, head) && opt::runs_it(&w.programs[navy]), "he comes from it");
    w.coaches[head].systems.option = None;
    w.programs[navy].oc = Some(oc);
    // One who came up on offense runs his own, as at Army from 2000.
    w.coaches[head].came_up = Group::QB;
    assert!(!opt::seeks_it(&w, navy));
    assert_ne!(asks(&w), Some(OffScheme::Option));
}

#[test]
fn an_option_staff_carries_its_own_squad_and_draws_its_own_recruits() {
    let w = world(2026);
    let (army, other) = (&w.programs[find(&w, "Army")], &w.programs[find(&w, "Purdue")]);
    let men = |prog, pos| opt::squad(prog, pos);
    assert!(men(army, Position::RB) > 1.4 * men(other, Position::RB));
    assert!(men(army, Position::WR) < 0.9 * men(other, Position::WR));
    assert!(men(army, Position::TE) < 0.6 * men(other, Position::TE));
    let all = |prog| Position::ALL.iter().map(|&p| opt::squad(prog, p)).sum::<f64>();
    assert!((all(army) / all(other) - 1.0).abs() < 0.03, "{} against {}", all(army), all(other));
    // A receiver, a passer and a tackle see an offense that hides them; a
    // back sees the ball.
    let flat: PerSystem = [0.0; SLOTS];
    let show = |pos, off| systems::showcase(&flat, pos, &Installed { off, ..Default::default() });
    for pos in [Position::WR, Position::OT, Position::QB] {
        for off in 0..OPTION {
            assert!(show(pos, OPTION) < show(pos, off) + 1e-9, "{pos:?} against offense {off}");
        }
    }
    assert!(show(Position::TE, OPTION) < show(Position::TE, 0));
    assert!(show(Position::RB, OPTION) > show(Position::RB, 0));
}

#[test]
fn an_option_team_starts_three_backs_and_two_receivers() {
    for (off, &offense) in OFFENSES.iter().enumerate() {
        let inst = Installed { off, ..Default::default() };
        let team = GameTeam::new("Team".into(), Vec::new(), Staff::average(offense));
        for pos in Position::ALL {
            let starts = match pos {
                Position::RB if off == OPTION => 3,
                Position::WR if off == OPTION => 2,
                _ => depth_slots(pos).starters,
            };
            assert_eq!(inst.places(pos).starters, starts, "{pos:?} in {offense:?}");
            assert_eq!(team.places(pos).starters, starts, "{pos:?} in a {offense:?} game");
        }
    }
    let (runs, typical) = (Installed { off: OPTION, ..Default::default() }, Installed::default());
    // The camp's chart has three starting backs and three behind them.
    let roles = |places: &dyn Fn(Position) -> DepthSlots| {
        let mut men: Vec<(usize, Position, f64)> = (0..8).map(|k| (k, Position::RB, 80.0 - k as f64)).collect();
        let chart = depth_chart(&mut men, None, &|_| false, &|_| false, places);
        [PlayingTime::Starter, PlayingTime::Rotation].map(|r| chart.iter().filter(|x| x.1 == r).count())
    };
    assert_eq!(roles(&|pos| runs.places(pos)), [3, 3]);
    assert_eq!(roles(&|pos| typical.places(pos)), [1, 1]);
    // With two better men there a back still sees a job, and a receiver
    // sees one place fewer.
    let men = [(84.0, 3, 1), (82.0, 3, 2), (70.0, 3, 3)];
    let room = |inst: &Installed, pos| from_men(pos, inst.places(pos).starters, &men, 9, 76.0);
    assert!(!room(&runs, Position::RB).shut() && room(&typical, Position::RB).shut());
    assert!(room(&runs, Position::RB).as_grade() > room(&typical, Position::RB).as_grade() + 0.1);
    assert!(room(&runs, Position::WR).as_grade() < room(&typical, Position::WR).as_grade());
}
