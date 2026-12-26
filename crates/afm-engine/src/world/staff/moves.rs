//! How far a job is from where a coach lives, and what taking it would cost
//! him (local high school hires, 2026-12-24).
//!
//! Leaving a job always costs something: his players, his staff, the men
//! he works for. Moving house is the bigger part, and it depends on the
//! miles. A job across town keeps his house, his children's school and his
//! wife's work; one past a commute takes them all along, in his state or
//! out of it. Every reader of a move asks here: a man weighing a search's
//! offer and the search reading him (`staff::pull_parts`,
//! `staff::interest`), your own offers (`folk::hiring::weigh`), his
//! family's part in both (`folk::coach_life::family_pull`), and a high
//! school looking for men near it.
//!
//! His house stays where it is while his next job is within a drive of it
//! (`HOUSE_MOVES`), so a man who changes schools across a city never moved
//! anyone.
//!
//! Sizes are proposed, not confirmed. What they stand on: Texas teachers
//! who change schools move 26 to 34 miles in a straight line on average
//! (Pendola and Perrone 2025, moves of 1990-2021); the IRS counted a job
//! change as a house move when the new job was 50 miles farther from the
//! old home; a study of teachers near a state line counts a move inside
//! the state as a long one from 75 miles (CALDER working paper 143).

use crate::world::World;
use crate::world::coach::Employer;
use crate::world::geo;

/// Up to here, in straight-line miles, he drives to the new job and nothing
/// at home changes.
pub const COMMUTE: f64 = 25.0;
/// Past here his house moves with the job.
pub const HOUSE_MOVES: f64 = 50.0;
/// From here on the whole life moves: nobody drives it.
pub const AWAY: f64 = 75.0;
/// Of what an average move costs him, the part that is leaving the job
/// itself; the rest is the house.
pub const LEAVING: f64 = 1.0 / 3.0;

/// Where a job is: its town's place when the towns table has it, and its
/// state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Option<(f64, f64)>,
    pub state: usize,
}

impl Spot {
    /// Where a high school is.
    pub(crate) fn of_school(h: &crate::world::high_school::HighSchool) -> Spot {
        Spot { at: geo::town(h.state, &h.town), state: h.state }
    }
}

/// Where a job at `e` was in `year`. None for another league's club: its
/// coaches keep the family home and go for the season.
pub fn spot(w: &World, e: Employer, year: i32) -> Option<Spot> {
    match e {
        Employer::HighSchool(s) => {
            let h = w.high_schools.get(s)?;
            Some(Spot { at: geo::town(h.state, &h.town), state: h.state })
        }
        Employer::College(p) => {
            let g = w.programs.get(p)?;
            Some(Spot { at: geo::campus_at(g.state, &g.city), state: g.state })
        }
        Employer::Nfl(t) => {
            // A club that has moved in this world plays where it is now.
            let now = w.finance.nfl.get(t).and_then(|c| c.city.as_ref()).filter(|_| year >= w.year);
            let (city, code) = match now {
                Some((city, code)) => (city.as_str(), code.as_str()),
                None => {
                    let era = crate::world::franchise::era_in(w, t, year)?;
                    (era.city, era.state)
                }
            };
            let state = w.states.iter().position(|s| *s.code == *code)?;
            Some(Spot { at: geo::campus_at(state, city), state })
        }
        Employer::Other(_) => None,
    }
}

/// Straight-line miles between two places; between their states' centers
/// when a town isn't in the table (60 inside a state).
pub fn miles(a: Spot, b: Spot) -> f64 {
    match (a.at, b.at) {
        (Some(x), Some(y)) => geo::miles_between(x, y),
        _ => geo::miles(a.state, b.state),
    }
}

/// How much of his life a move of `miles` uproots, 0 to 1.
pub fn uprooted(miles: f64) -> f64 {
    ((miles - COMMUTE) / (AWAY - COMMUTE)).clamp(0.0, 1.0)
}

/// A house he lived in: the job it was near and the year he came for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct House {
    pub job: Employer,
    pub since: i32,
    pub spot: Spot,
}

/// Coach `c`'s houses in order, from his stints and the job he holds: a new
/// one each time a job was past a drive from the last.
pub fn houses(w: &World, c: usize, mut each: impl FnMut(House)) {
    let co = &w.coaches[c];
    let mut last: Option<House> = None;
    let jobs = co.history.iter().map(|s| (s.employer, s.from)).chain(co.job.map(|j| (j.employer, j.since)));
    for (job, since) in jobs {
        if last.is_some_and(|h| h.job == job && !matches!(job, Employer::Nfl(_))) {
            continue;
        }
        let Some(spot) = spot(w, job, since) else { continue };
        if last.is_none_or(|h| miles(h.spot, spot) > HOUSE_MOVES) {
            let h = House { job, since, spot };
            each(h);
            last = Some(h);
        }
    }
}

/// The house coach `c` lives in. None for a man with no job on record that
/// needed one.
pub fn house(w: &World, c: usize) -> Option<House> {
    let mut last = None;
    houses(w, c, |h| last = Some(h));
    last
}

/// Miles from coach `c`'s house to a job at `to`. None when either has no
/// place (another league's club, a man with no job on record).
pub fn miles_to(w: &World, c: usize, to: Employer) -> Option<f64> {
    let there = spot(w, to, w.year)?;
    house(w, c).map(|h| miles(h.spot, there))
}

/// How much of his life a job at `to` uproots, 0 to 1: nothing across town,
/// all of it where no place is known.
pub fn uproots(w: &World, c: usize, to: Employer) -> f64 {
    miles_to(w, c, to).map_or(1.0, uprooted)
}

/// Whether a job at `to` moves his house.
pub fn moves_house(w: &World, c: usize, to: Employer) -> bool {
    miles_to(w, c, to).is_none_or(|m| m > HOUSE_MOVES)
}

/// What a move that uproots `u` of his life costs, as a share of a move
/// across the country: leaving the job, and the house by the miles.
pub fn cost(u: f64) -> f64 {
    LEAVING + (1.0 - LEAVING) * u
}

/// Straight-line miles between two high schools.
pub(crate) fn school_miles(w: &World, a: usize, b: usize) -> f64 {
    miles(Spot::of_school(&w.high_schools[a]), Spot::of_school(&w.high_schools[b]))
}

/// The town and state of a job in words: "Tyler", or its state when the
/// town isn't known.
pub fn town(w: &World, e: Employer, year: i32) -> Option<String> {
    let town = match e {
        Employer::College(p) => w.programs.get(p).map(|x| x.city.clone()),
        Employer::HighSchool(h) => w.high_schools.get(h).map(|x| x.town.clone()),
        Employer::Nfl(t) => crate::world::franchise::era_in(w, t, year).map(|x| x.city.to_string()),
        Employer::Other(_) => None,
    };
    town.filter(|x| !x.is_empty())
}
