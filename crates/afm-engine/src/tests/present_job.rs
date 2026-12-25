//! A coach's heat is what he has done lately in the job he holds
//! (`staff::lately`): the seasons that got him the job are in his standing
//! from then on, and don't sell him to the next school a year later. And a
//! head coach answers a bigger program on the pull and his makeup, as any
//! coach does, but seldom leaves the chair in his first year there.

use crate::world::coach::{Employer, Role, Seen};
use crate::world::data::Division;
use crate::world::program::ProgramSeason;
use crate::world::staff::{Interest, Opening, employer_prestige, hotness, interest, lately, leave, weigh_offer};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

fn season(year: i32, coach: usize) -> ProgramSeason {
    ProgramSeason {
        year,
        wins: 9,
        losses: 3,
        conference_title: false,
        national_title: false,
        coach: Some(coach),
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: None,
        points: [0, 0],
        share: None,
        vacated: 0,
        post: Default::default(),
        sides: None,
        rooms: None,
    }
}

/// An FBS head coach after three good seasons, 2034 to 2036, the first of
/// them in the job he holds `first`.
fn after_three(w: &mut World, first: i32) -> usize {
    let p = (0..w.programs.len())
        .find(|&p| w.programs[p].division == Division::FBS && w.programs[p].head_coach.is_some())
        .expect("an FBS head coach");
    let c = w.programs[p].head_coach.unwrap();
    w.programs[p].seasons = (2034..=2036).map(|y| season(y, c)).collect();
    let job = w.coaches[c].job.as_mut().unwrap();
    assert_eq!((job.role, job.employer), (Role::HeadCoach, Employer::College(p)));
    (job.since, job.first) = (first - 1, first);
    w.coaches[c].recent = vec![0.1, 0.2, 0.3];
    c
}

#[test]
fn the_seasons_that_got_him_the_job_dont_sell_him_again() {
    let mut w = tiny();
    let mut heat = |first: i32| {
        let c = after_three(&mut w, first);
        (lately(&w, c), hotness(&w, c, Seen::TOP))
    };
    let (settled, one_in, just_hired) = (heat(2034), heat(2036), heat(2037));
    assert_eq!((settled.0, one_in.0, just_hired.0), ([0.3, 0.2, 0.1], [0.3, 0.0, 0.0], [0.0; 3]));
    // The same three seasons: made here they are his heat, made elsewhere
    // they are only in his standing.
    assert!((settled.1 - one_in.1 - (4.0 * 0.2 + 6.0 * 0.3)).abs() < 1e-9, "{settled:?} {one_in:?}");
    assert!((one_in.1 - just_hired.1 - (10.0 * 0.3 + 6.0 * 0.3)).abs() < 1e-9, "{one_in:?} {just_hired:?}");
}

#[test]
fn a_man_between_jobs_shows_his_last_seasons_until_they_are_old() {
    let mut w = tiny();
    let c = after_three(&mut w, 2036);
    let Employer::College(p) = w.coaches[c].job.unwrap().employer else { unreachable!() };
    leave(&mut w, c, "resigned");
    let to = w.coaches[c].history.last().unwrap().to;
    let mut out_for = |seasons: i32| {
        w.programs[p].seasons.last_mut().unwrap().year = to + seasons;
        lately(&w, c)
    };
    assert_eq!(out_for(0), [0.3, 0.2, 0.1]);
    assert_eq!(out_for(2), [0.0, 0.0, 0.3]);
    assert_eq!(out_for(3), [0.0; 3]);
}

#[test]
fn a_small_program_s_head_coach_takes_a_top_program_s_call() {
    let mut w = tiny();
    let c = after_three(&mut w, 2034);
    let Employer::College(from) = w.coaches[c].job.unwrap().employer else { unreachable!() };
    let to = (0..w.programs.len()).find(|&p| p != from && w.programs[p].division == Division::FBS).unwrap();
    (w.programs[from].prestige, w.programs[to].prestige) = (0.3, 0.95);
    (w.coaches[c].age, w.coaches[c].personality.ambition, w.coaches[c].personality.loyalty) = (45, 10.0, 10.0);
    let e = Employer::College(to);
    let o = Opening { employer: e, role: Role::HeadCoach, prestige: employer_prestige(&w, e) };
    let yes = (0..2000).filter(|_| weigh_offer(&mut w, c, o).is_some()).count() as f64 / 2000.0;
    assert!(yes > 0.75, "{yes}");
}

#[test]
fn a_head_coach_in_his_first_year_takes_a_bigger_step_to_call_away() {
    let mut w = tiny();
    // How much bigger a program has to be for a search to read its job as
    // a step up for him.
    let mut step = |first: i32| {
        let c = after_three(&mut w, first);
        let Employer::College(from) = w.coaches[c].job.unwrap().employer else { unreachable!() };
        let to = (0..w.programs.len()).find(|&p| p != from && w.programs[p].division == Division::FBS).unwrap();
        let e = Employer::College(to);
        w.programs[from].prestige = 0.3;
        (0..70).map(|k| 0.01 * k as f64).find(|by| {
            w.programs[to].prestige = 0.3 + by;
            let o = Opening { employer: e, role: Role::HeadCoach, prestige: employer_prestige(&w, e) };
            interest(&w, c, o) == Interest::StepUp
        })
    };
    let (settled, first_year) = (step(2034).unwrap(), step(2036).unwrap());
    assert!(first_year > settled + 0.04, "{settled} {first_year}");
}
