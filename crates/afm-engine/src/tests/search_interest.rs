//! Searches that read interest (Cain 2026-12-10,
//! `docs/trials/sitting-head-coaches.md`): before a college or NFL search
//! calls a man it reads what the job would be to him. A clear step down
//! isn't called unless his seat is hot; a man the job is a step up for, or
//! one out of work, is.

use crate::same::Same;
use std::collections::HashSet;

use crate::world::coach::{Employer, Role, Stint};
use crate::world::data::Division;
use crate::world::folk::staffing::{Seat, SeatAt};
use crate::world::staff::{self, Interest, Opening, candidate_pool, employer_prestige, interest, leave};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// The programs of division `d` with a head coach, least prestige first.
fn by_prestige(w: &World, d: Division) -> Vec<usize> {
    let mut v: Vec<usize> =
        (0..w.programs.len()).filter(|&p| w.programs[p].division == d && w.programs[p].head_coach.is_some()).collect();
    v.sort_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige));
    v
}

/// Program `p`'s head coach, three seasons in the job.
fn settled_head(w: &mut World, p: usize) -> usize {
    let c = w.programs[p].head_coach.expect("a head coach");
    let year = w.year;
    w.coaches[c].job.as_mut().expect("his job").since = year - 3;
    c
}

#[test]
fn a_search_calls_the_men_its_job_is_a_step_up_for_and_skips_a_clear_step_down() {
    let mut w = tiny();
    let fbs = by_prestige(&w, Division::FBS);
    let fcs = by_prestige(&w, Division::FCS);
    let (small, big) = (fbs[0], *fbs.last().unwrap());
    assert!(w.programs[big].prestige > w.programs[small].prestige + 0.3, "a real gap between the two");
    let e = Employer::College(small);
    let job = Opening { employer: e, role: Role::HeadCoach, prestige: employer_prestige(&w, e) };

    // The head coach of the biggest program: the smallest program's job is
    // a clear step down, so its search doesn't call him...
    let star = settled_head(&mut w, big);
    assert_eq!(interest(&w, star, job), Interest::No, "a clear step down");
    // ...until his seat goes hot: then he listens.
    let since = w.today;
    w.folk.staff.seats.push(Seat { team: big as u32, coach: star as u32, since, carried: false, at: SeatAt::College });
    assert_eq!(interest(&w, star, job), Interest::Listens, "a hot seat listens");

    // An FCS head coach at a small program: the FBS job is a step up.
    let riser = settled_head(&mut w, fcs[0]);
    assert_eq!(interest(&w, riser, job), Interest::StepUp, "a level up");
    // Hired this cycle, he can't come.
    let year = w.year;
    w.coaches[riser].job.as_mut().unwrap().since = year;
    assert_eq!(interest(&w, riser, job), Interest::No, "hired this cycle");

    // A man out of work takes a job: a step up whatever it is.
    leave(&mut w, riser, "fired");
    assert_eq!(interest(&w, riser, job), Interest::StepUp, "out of work");
}

#[test]
fn a_head_search_looks_at_the_schools_own_coordinators() {
    let mut w = tiny();
    let p = by_prestige(&w, Division::FBS)[0];
    let own: Vec<usize> = [w.programs[p].oc, w.programs[p].dc].into_iter().flatten().collect();
    assert!(!own.is_empty(), "the school has coordinators");
    let year = w.year;
    for &c in &own {
        w.coaches[c].job.as_mut().expect("his job").since = year - 3;
    }
    let e = Employer::College(p);
    let job = Opening { employer: e, role: Role::HeadCoach, prestige: employer_prestige(&w, e) };
    let pool = candidate_pool(&mut w, job, &HashSet::new(), &[]);
    for c in own {
        assert_ne!(interest(&w, c, job), Interest::No, "a head job at his own school is no step down");
        assert!(pool.contains(&c), "the school's own coordinator is on its list");
    }
}

#[test]
fn a_head_search_looks_at_the_schools_own_position_coaches() {
    let mut w = tiny();
    let p = by_prestige(&w, Division::D3)[0];
    let e = Employer::College(p);
    let own: Vec<usize> = staff::college_roles().skip(3).filter_map(|r| staff::slot(&w.programs[p], r)).collect();
    assert!(!own.is_empty(), "the school has position coaches");
    let year = w.year;
    for &c in &own {
        w.coaches[c].job.as_mut().expect("his job").since = year - 3;
    }
    let job = Opening { employer: e, role: Role::HeadCoach, prestige: employer_prestige(&w, e) };
    let pool = candidate_pool(&mut w, job, &HashSet::new(), &[]);
    for &c in &own {
        assert!(pool.contains(&c), "his own school's list has him");
    }
    // Another school's head search doesn't call him, and he counts for less
    // at home than a coordinator, who has run a side.
    let other = Employer::College(by_prestige(&w, Division::D3)[1]);
    let theirs = Opening { employer: other, role: Role::HeadCoach, prestige: employer_prestige(&w, other) };
    let pool = candidate_pool(&mut w, theirs, &HashSet::new(), &[]);
    assert!(own.iter().all(|c| !pool.contains(c)), "a position coach elsewhere isn't a name for a head job");
    let oc = w.programs[p].oc.expect("a coordinator");
    assert!(staff::at_home(&w, oc, e, 0.0) > staff::at_home(&w, own[0], e, 0.0), "he has run a side");
    assert_eq!(staff::at_home(&w, oc, other, 3.0), 0.0, "an outsider at any other school");
    assert!(staff::at_home(&w, own[0], other, 3.0) < 0.0, "a man who has only run a room, wherever he works");
}

#[test]
fn a_head_search_calls_the_assistants_a_level_up() {
    let mut w = tiny();
    let p = by_prestige(&w, Division::D2)[0];
    let e = Employer::College(p);
    let year = w.year;
    for c in 0..w.coaches.len() {
        if let Some(j) = w.coaches[c].job.as_mut() {
            j.since = year - 3;
        }
    }
    let job = Opening { employer: e, role: Role::HeadCoach, prestige: employer_prestige(&w, e) };
    let pool = candidate_pool(&mut w, job, &HashSet::new(), &[]);
    let at = |c: usize, d: Division| {
        w.coaches[c].job.is_some_and(|j| {
            j.role != Role::HeadCoach && matches!(j.employer, Employer::College(q) if w.programs[q].division == d)
        })
    };
    assert!(pool.iter().any(|&c| at(c, Division::FCS)), "an FCS assistant is on a Division II head list");
    assert!(!pool.iter().any(|&c| at(c, Division::FBS)), "two levels up he isn't");
}

#[test]
fn a_school_whose_head_coach_left_on_his_own_carries_on_with_its_own_man() {
    let mut w = tiny();
    let mut schools = by_prestige(&w, Division::D3).into_iter();
    let mut search = |why: &'static str| {
        let p = schools.next().expect("a school for each ending");
        let hc = settled_head(&mut w, p);
        leave(&mut w, hc, why);
        staff::carry_on(&w, Employer::College(p))
    };
    // Let go: a school wants a change, whoever his coordinators are.
    for why in ["fired", "fired during the season", "fired for cause", "left under an NCAA show-cause order"] {
        assert_eq!(search(why), 0.0, "{why}");
    }
    // Gone on his own: it wants to carry on.
    for why in ["left for another job", "retired", "resigned", "stepped away, burned out", "retired for his health"] {
        assert!(search(why) > 0.0, "{why}");
    }
}

#[test]
fn a_promotion_at_home_is_no_move() {
    let mut w = tiny();
    let d3 = by_prestige(&w, Division::D3);
    let (p, q) = (d3[0], d3[1]);
    let year = w.year;
    let oc = w.programs[p].oc.expect("a coordinator");
    let job = w.coaches[oc].job.as_mut().expect("his job");
    job.since = year - 9;
    w.coaches[oc].age = 57;
    w.coaches[oc].personality.ambition = 10.0;
    w.coaches[oc].personality.loyalty = 16.0;
    let mut yes = |e: Employer| {
        let job = Opening { employer: e, role: Role::HeadCoach, prestige: 0.25 };
        (0..300).filter(|_| staff::weigh_offer_at(&mut w, oc, job, 0).is_some()).count()
    };
    let (home, away) = (yes(Employer::College(p)), yes(Employer::College(q)));
    // Loyal, long in his job and near sixty: he seldom packs up, and seldom
    // turns down his own program.
    assert!(home > 240, "{home} of 300 at home");
    assert!(away < 150, "{away} of 300 elsewhere");
}

#[test]
fn an_interims_spell_is_not_why_the_job_opened() {
    let mut w = tiny();
    let p = by_prestige(&w, Division::FCS)[0];
    let e = Employer::College(p);
    let hc = settled_head(&mut w, p);
    leave(&mut w, hc, "left for another job");
    let year = w.year;
    let interim = w.programs[p].oc.expect("a coordinator");
    w.coaches[interim].history.push(Stint {
        employer: e,
        role: Role::HeadCoach,
        from: year,
        to: year + 1,
        wins: 2,
        losses: 3,
        titles: 0,
        ended: "not kept on after his interim spell",
    });
    assert_eq!(staff::last_head(&w, e), Some("left for another job"));
}

#[test]
fn the_naia_and_division_iii_sit_side_by_side_on_the_ladder() {
    use crate::world::staff::ladder;
    assert!(ladder(Division::FCS) < ladder(Division::D2) && ladder(Division::D2) < ladder(Division::NAIA));
    assert_eq!(ladder(Division::NAIA), ladder(Division::D3), "neither is a step above the other");
    assert!(ladder(Division::D3) < ladder(Division::JUCO));
    let mut w = tiny();
    let naia = by_prestige(&w, Division::NAIA)[0];
    let d3 = by_prestige(&w, Division::D3)[0];
    assert!((employer_prestige(&w, Employer::College(naia)) - 0.45 * w.programs[naia].prestige - 0.2).abs() < 1e-9);
    assert!((employer_prestige(&w, Employer::College(d3)) - 0.45 * w.programs[d3].prestige - 0.2).abs() < 1e-9);
    // An NAIA head search calls no Division III head coach: neither is the
    // other's level below.
    let e = Employer::College(naia);
    let job = Opening { employer: e, role: Role::HeadCoach, prestige: employer_prestige(&w, e) };
    let pool = candidate_pool(&mut w, job, &HashSet::new(), &[]);
    let d3_heads: HashSet<usize> = (0..w.programs.len())
        .filter(|&q| w.programs[q].division == Division::D3)
        .filter_map(|q| w.programs[q].head_coach)
        .collect();
    assert!(pool.iter().all(|c| !d3_heads.contains(c)), "a Division III head coach on an NAIA head list");
}
