//! What each state is of the country: its share of the boys who play, how
//! good they are, its share of the pros and its share of the people.
//!
//! A state's boys are its real high school players (the NFHS participation
//! survey of 2023-24, `data/real-world/hs_participation.csv`), not its count
//! of programs: Texas has 171,246 of the country's 1,031,508 boys in
//! 11-player football, about 155 a school, and Pennsylvania 27,850, 50 a
//! school.

use super::{data, geo, high_school};
use crate::athlete::phi;
use std::sync::LazyLock;

/// Boys at a school the survey doesn't count: the private leagues outside
/// the state associations (Alabama, Georgia, Maryland, Mississippi, the
/// Carolinas, Virginia), one varsity each at most, so the median varsity
/// roster on MaxPreps (`hs_games.json`, 43) or the state's average school
/// when that is smaller. Proposed, not confirmed.
const UNCOUNTED_SCHOOL: f64 = 43.0;

/// The two talent bars the states' real counts are held at, in standard
/// deviations over the country's average boy: a Division I roster spot
/// (about the top 2.2% of a class) and the draft (about the top 0.1%).
/// Proposed, not confirmed.
const BARS: (f64, f64) = (2.0, 3.1);

/// One state's place in the country.
#[derive(Clone, Copy, Debug)]
pub struct StateShare {
    /// Its share of the boys who play 11-player football.
    pub boys: f64,
    /// Its boys' talent at 14: the middle and the spread of the draw.
    pub talent: (f64, f64),
    /// Its share of the drafted players, 2022-26.
    pub pros: f64,
    /// Its share of the people.
    pub people: f64,
}

/// A state's boys in 11-player football: the survey's, and a varsity's worth
/// for each of the world's programs the survey counts at no size.
fn boys(row: &data::StateRow) -> f64 {
    let average = row.boys as f64 / f64::from(row.surveyed.max(1));
    let uncounted = row.programs.saturating_sub(row.surveyed + row.small_sided);
    row.boys as f64 + f64::from(uncounted) * average.min(UNCOUNTED_SCHOOL)
}

/// How good a state's boys are, given how many of them play. The country's
/// best players from each state are real counts (`super::state_culture`, set
/// with every program having the same number of boys), and more boys playing
/// in a state doesn't make more of them: the ones who come out where nearly
/// every boy plays are ordinary players. So the state keeps its count over
/// both bars, and what gives is the rest: Texas's typical boy is lower and
/// its boys further apart, Pennsylvania's the other way round.
/// `culture` is the state's shift with `programs` of the class, `boys` its
/// real share of it.
fn talent(culture: f64, programs: f64, boys: f64) -> (f64, f64) {
    let at = |bar: f64| {
        let over = (1.0 - phi(bar - culture)) * programs / boys;
        super::finance::probit(1.0 - over)
    };
    let (low, high) = (at(BARS.0), at(BARS.1));
    let spread = (BARS.1 - BARS.0) / (high - low);
    (BARS.0 - spread * low, spread)
}

static SHARES: LazyLock<Vec<StateShare>> = LazyLock::new(|| {
    let rows = &*data::STATES;
    let programs: f64 = rows.iter().map(|r| f64::from(r.programs)).sum();
    let signees: f64 = rows.iter().map(|r| r.fbs_signees_per_year).sum();
    let all_boys: f64 = rows.iter().map(boys).sum();
    let pros: f64 = rows.iter().map(|r| r.draftees_per_year).sum();
    let people =
        |r: &data::StateRow| -> f64 { high_school::state_towns(&r.code).iter().map(|t| f64::from(t.population)).sum() };
    let all_people: f64 = rows.iter().map(people).sum();
    let mut out = vec![StateShare { boys: 0.0, talent: (0.0, 1.0), pros: 0.0, people: 0.0 }; geo::STATE_CENTERS.len()];
    for r in rows {
        let Some(s) = geo::state_index(&r.code) else { continue };
        let was = f64::from(r.programs) / programs;
        let share = boys(r) / all_boys;
        out[s] = StateShare {
            boys: share,
            talent: talent(super::state_culture(r, signees, was), was, share),
            pros: r.draftees_per_year / pros,
            people: people(r) / all_people,
        };
    }
    out
});

/// Every state, in the order of `geo::STATE_CENTERS`.
pub fn all() -> &'static [StateShare] {
    &SHARES
}

/// One state.
pub fn of(state: usize) -> StateShare {
    SHARES[state]
}
