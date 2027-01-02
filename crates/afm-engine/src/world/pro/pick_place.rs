//! Where a pick falls in its round: the worst club's first is the first pick
//! of the draft and the champion's the last, a first of 3,000 points and one
//! of 590. Until a season has set the order nobody knows the place, but every
//! club has a good idea of it: who is bad, who is good, and how much of the
//! season is left.
//!
//! Before, every pick whose order wasn't set stood in the middle of its
//! round: on 1 January a first of the worst club in the league and one of the
//! best, with a game of seventeen to play, cost the same 1,000 points.
//!
//! Real clubs, 2002-2025 (nflverse `games.csv`, 24 seasons): what the betting
//! market makes of a club in September goes with its place in the draft of
//! the next April at 0.53, with the one a year later at 0.31, and two and
//! three years later at 0.23 and 0.19. The worst fifth in September picked
//! 10th on average (half of them between 4th and 16th), the middle fifth 16th
//! (9th to 23rd) and the best fifth 24th (18th to 29th). A season's record so
//! far says more each week: 0.60 after four games, 0.76 after eight and 0.90
//! after fourteen. The sizes here give those numbers
//! (`docs/trials/trade-offers.md`); proposed, not confirmed.

use std::cell::RefCell;
use std::rc::Rc;

use crate::same::Same;
use crate::world::World;
use crate::world::franchise;
use crate::world::front_office::deals::Pick;
use crate::world::power::phi;

/// Where a pick is expected in its round, 1 the first, and the middle half
/// of where it may fall; once the order is set all three are its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub slot: f64,
    pub low: f64,
    pub high: f64,
    pub set: bool,
}

impl Place {
    fn at(slot: f64) -> Place {
        Place { slot, low: slot, high: slot, set: true }
    }

    /// Anywhere from one place to another, each as likely.
    fn between(lo: f64, hi: f64) -> Place {
        let quarter = (hi - lo) / 4.0;
        Place { slot: (lo + hi) / 2.0, low: lo + quarter, high: hi - quarter, set: false }
    }
}

/// What a roster a standard deviation better than the league's wins more, in
/// the normal curve's units: 0.6 of its games for the club a deviation up.
const STRENGTH: f64 = 0.26;
/// How far apart clubs really are, a standard deviation of the share of its
/// games a club should win: with a season's luck the records spread 0.19.
const APART: f64 = 0.155;
/// How much of what sets a club apart today is still there a year on.
const LASTS: f64 = 0.65;
/// The middle half of a normal curve: this many deviations each way.
const MIDDLE_HALF: f64 = 0.674;

/// Where the pick of club `orig` in a round of draft `year` falls: its place
/// once the season before has set the order, else what its roster today and
/// its record so far say of it.
pub fn place(w: &World, year: i32, round: u32, orig: usize) -> Place {
    Places::default().place(w, year, round, orig)
}

/// A draft, and what the league sees of each club for it today (`outlook`).
type Outlook = (i32, Rc<Vec<(usize, f64, f64)>>);

/// Places read one after another on one day: what the league sees of the clubs
/// is worked out once a draft.
#[derive(Default)]
pub(crate) struct Places(RefCell<Vec<Outlook>>);

impl Places {
    fn clubs(&self, w: &World, year: i32) -> Rc<Vec<(usize, f64, f64)>> {
        let mut known = self.0.borrow_mut();
        if let Some(x) = known.iter().find(|x| x.0 == year) {
            return x.1.clone();
        }
        let clubs = Rc::new(outlook(w, year));
        known.push((year, clubs.clone()));
        clubs
    }

    /// `place`.
    pub(crate) fn place(&self, w: &World, year: i32, round: u32, orig: usize) -> Place {
        place_in(w, year, round, orig, |year| self.clubs(w, year))
    }

    /// A pick's number in its draft as trades price it: every club one pick in
    /// each round before, then its expected place in its own. A compensatory
    /// pick stands at the end of its round, behind every club's own.
    ///
    /// Before, one was priced at its club's place in the next round: a
    /// third-round one of the best club's at 52 points and of the worst club's
    /// at 130, where each is about the 100th pick of the draft, 106 points.
    pub(crate) fn number(&self, w: &World, p: &Pick) -> f64 {
        let teams = franchise::active_teams_in(w, w.year).len().max(1);
        if p.comp {
            return (p.round as usize * teams + comp_place(w, p.year, p.round, p.orig)) as f64;
        }
        ((p.round - 1) as usize * teams) as f64 + self.place(w, p.year, p.round, p.orig).slot
    }
}

fn place_in(w: &World, year: i32, round: u32, orig: usize, clubs: impl Fn(i32) -> Rc<Vec<(usize, f64, f64)>>) -> Place {
    if let Some(k) = ordered(w, year, round, orig) {
        return Place::at(k);
    }
    // A club of the world's own in its first draft picks ahead of the rest.
    let new = franchise::first_draft_in(w, year);
    if let Some(k) = new.iter().position(|&t| t == orig) {
        return Place::at(k as f64 + 1.0);
    }
    let front = new.len() as f64;
    if let Some(p) = after_regular_season(w, year, orig) {
        return Place { slot: p.slot + front, low: p.low + front, high: p.high + front, set: p.set };
    }
    let clubs = clubs(year);
    let Some(&(_, x, s)) = clubs.iter().find(|c| c.0 == orig) else {
        return Place::between(1.0, clubs.len().max(1) as f64);
    };
    // The place at a share of games won: one behind each club that wins less.
    let behind = |x: f64, s: f64| {
        let n: f64 = clubs
            .iter()
            .filter(|c| c.0 != orig)
            .map(|&(_, other, apart)| phi((x - other) / (s * s + apart * apart).sqrt().max(1e-6)))
            .sum();
        front + 1.0 + n
    };
    Place {
        slot: behind(x, s),
        low: behind(x - MIDDLE_HALF * s, 0.0),
        high: behind(x + MIDDLE_HALF * s, 0.0),
        set: false,
    }
}

/// The place in the order a season has set: this April's from the last one,
/// and next April's once the Super Bowl is played.
fn ordered(w: &World, year: i32, round: u32, orig: usize) -> Option<f64> {
    let s = w.nfl_season.as_ref()?;
    let order = if s.year == year {
        s.last_order.as_ref()?
    } else if s.year + 1 == year && s.booked {
        s.final_order.as_ref()?
    } else {
        return None;
    };
    let new = franchise::first_draft_in(w, year);
    franchise::round_order(year, round, order, &new).iter().position(|&t| t == orig).map(|k| k as f64 + 1.0)
}

/// During the playoffs: the clubs that missed them pick by record, those
/// that have gone out by the round they went out in, and the ones still
/// playing share the places left.
fn after_regular_season(w: &World, year: i32, orig: usize) -> Option<Place> {
    let s = w.nfl_season.as_ref().filter(|s| s.year + 1 == year && s.started)?;
    if !s.active.get(orig).copied().unwrap_or(false) || !s.seed.iter().any(Option::is_some) {
        return None;
    }
    let order = crate::world::nfl_year::mock_order(w)?;
    let at = order.iter().position(|&t| t == orig)?;
    let playing = |t: usize| s.seed[t].is_some() && s.out_round[t] == 0;
    Some(if playing(orig) {
        let alive = order.iter().filter(|&&t| playing(t)).count();
        Place::between((order.len() - alive) as f64 + 1.0, order.len() as f64)
    } else {
        Place::at(at as f64 + 1.0)
    })
}

/// Each club's share of games won in the season that sets draft `year`'s
/// order as the league sees it today: the mean and its standard deviation.
/// Its roster says what it should win, less the further off the season is
/// (`LASTS`), and the games it has played correct that.
fn outlook(w: &World, year: i32) -> Vec<(usize, f64, f64)> {
    let teams = franchise::active_teams_in(w, w.year);
    let n = teams.len().max(1) as f64;
    let strength: Vec<f64> = teams.iter().map(|&t| w.nfl[t].strength()).collect();
    let mean = strength.iter().sum::<f64>() / n;
    let sd = (strength.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / n).sqrt().max(0.5);
    let years = (year - 1 - w.dates.season) as f64 + w.today.days_to(w.dates.nfl_kickoff) as f64 / 365.0;
    let holds = LASTS.same_powf(years.max(0.0));
    // What the roster's read leaves open of how good the club will be.
    let seen = STRENGTH * 0.399 * holds;
    let open = (APART * APART - seen * seen).max(1e-6);
    let games = w.rules.nfl_games.max(1) as f64;
    let season = w.nfl_season.as_ref().filter(|s| s.year + 1 == year && s.started);
    teams
        .iter()
        .zip(&strength)
        .map(|(&t, &x)| {
            let m0 = phi(STRENGTH * holds * (x - mean) / sd);
            let (won, played) = season.map_or((0.0, 0.0), |s| {
                let won = s.wins[t] as f64 + 0.5 * s.ties[t] as f64;
                (won, (s.wins[t] + s.losses[t] + s.ties[t]) as f64)
            });
            let left = (games - played).max(0.0);
            // A game's luck is 0.25, so each one played counts for 4.
            let sure = 1.0 / open + 4.0 * played;
            let p = (m0 / open + 4.0 * won) / sure;
            let share = (won + left * p) / games;
            let spread = (left * p * (1.0 - p) + left * left / sure).max(0.0).sqrt() / games;
            (t, share, spread)
        })
        .collect()
}

/// A pick's number in its draft as trades price it (`Places::number`).
pub(crate) fn number(w: &World, p: &Pick) -> f64 {
    Places::default().number(w, p)
}

/// How many picks come before a round of a draft: every club's in each round
/// before it, the compensatory ones at their ends (the real number once they
/// are awarded, else a usual year's) and none for a forfeited pick.
pub fn before_round(w: &World, year: i32, round: u32) -> usize {
    let b = &w.market.picks;
    let teams = franchise::active_teams_in(w, year.min(w.year + 1)).len();
    let awarded = b.comp.iter().any(|c| c.year == year);
    (1..round)
        .map(|r| {
            let comp = if awarded {
                b.comp.iter().filter(|c| c.year == year && c.round == r).count()
            } else {
                franchise::comp_picks(year, r, teams)
            };
            let lost = b.forfeited.iter().filter(|f| f.0 == year && f.1 == r).count();
            (teams + comp).saturating_sub(lost)
        })
        .sum()
}

/// A compensatory pick's place among those of its round, 1 the first: the
/// free agents lost by their value, then the Rooney rule's (`board_owners`).
pub(crate) fn comp_place(w: &World, year: i32, round: u32, team: usize) -> usize {
    use super::trades::CompKind;
    let mut all: Vec<&super::trades::CompPick> =
        w.market.picks.comp.iter().filter(|c| c.year == year && c.round == round).collect();
    all.sort_by(|a, b| {
        (a.kind == CompKind::Diversity).cmp(&(b.kind == CompKind::Diversity)).then(b.value.same_cmp(&a.value))
    });
    all.iter().position(|c| c.team == team).map_or(1, |k| k + 1)
}

/// The picks of the whole draft between which one is expected to fall, the
/// middle half of where it may; both the same once the order is set.
pub fn span(w: &World, p: &Pick) -> (usize, usize) {
    let before = before_round(w, p.year, p.round);
    if p.comp {
        let teams = franchise::active_teams_in(w, p.year.min(w.year + 1)).len();
        let n = before + teams + comp_place(w, p.year, p.round, p.orig);
        return (n, n);
    }
    let at = place(w, p.year, p.round, p.orig);
    let n = |x: f64| before + x.round().max(1.0) as usize;
    (n(at.low), n(at.high))
}

/// The same in words: "about 3rd to 8th", "about 35th to 41st", and "68th"
/// once the order is set.
pub fn place_words(w: &World, p: &Pick) -> String {
    use crate::world::folk::persona::review::ordinal;
    let set = p.comp || place(w, p.year, p.round, p.orig).set;
    match span(w, p) {
        (n, _) if set => ordinal(n),
        (low, high) if low == high => format!("about {}", ordinal(low)),
        (low, high) => format!("about {} to {}", ordinal(low), ordinal(high)),
    }
}
