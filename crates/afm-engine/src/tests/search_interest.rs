//! Searches that read interest (Cain 2026-12-10,
//! `docs/trials/sitting-head-coaches.md`): before a college or NFL search
//! calls a man it reads what the job would be to him. A clear step down
//! isn't called unless his seat is hot; a man the job is a step up for, or
//! one out of work, is.

use std::collections::HashSet;

use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::staffing::{Seat, SeatAt};
use crate::world::staff::{Interest, Opening, candidate_pool, employer_prestige, interest, leave};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// The programs of division `d` with a head coach, least prestige first.
fn by_prestige(w: &World, d: Division) -> Vec<usize> {
    let mut v: Vec<usize> =
        (0..w.programs.len()).filter(|&p| w.programs[p].division == d && w.programs[p].head_coach.is_some()).collect();
    v.sort_by(|&a, &b| w.programs[a].prestige.total_cmp(&w.programs[b].prestige));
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
