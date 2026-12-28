//! When a college season's games are played (final college list, piece 8).
//! The opponents and the sites are settled first (`league_rota`, `deals`);
//! this deals the dates, as a league office does, reading every school's
//! whole season: how many games in a row it plays on the road or at home,
//! where it opens and finishes, its open weeks, and when leagues play.
//!
//! Two weeks change places along a chain of games: a game moves to another
//! week, the games in its way come back to the week it left, and so on
//! until nobody plays twice. Every school keeps its opponents, its sites
//! and its number of games; a rivalry, a neutral-site game and a Week 0
//! game keep their dates. What a season looks like is worth points
//! (`Habits`), each in natural logs of how much rarer real schedules have
//! it than chance does, and a chain is taken by the odds of the season
//! after it against the season before. So a run of three road games stays
//! as rare as it really is at that level: almost never at a Power 4
//! school, one team in five in the FCS.

use crate::same::Same;
/// A game on its way to a date.
pub(super) struct Fixture {
    pub home: usize,
    pub away: usize,
    pub week: usize,
    /// Keeps its date.
    pub fixed: bool,
    pub neutral: bool,
    pub league: bool,
}

/// What real schedules at a level avoid, in natural logs.
pub(super) struct Habits {
    /// A run of three, four and five or more road games.
    road: [f32; 3],
    /// A run of three, four and five or more home games.
    home: [f32; 3],
    /// Opening away from home, and playing neither of the first two there.
    open_away: f32,
    first_two_away: f32,
    /// Neither of the last two at home, and both.
    last_two_away: f32,
    last_two_home: f32,
    /// A league game in each of the first four weeks.
    league_early: [f32; 4],
    /// Another game in week 4, after it, and in the last three weeks.
    other_fourth: f32,
    other_late: f32,
    other_end: f32,
    /// Its first week gone by before it has opened, and each week after
    /// that one. Outside the Ivy League and the NESCAC, whose leagues start
    /// late, nine of 5,104 real teams in 2014-2026 opened later than their
    /// second week (`schedule_runs.json`, `opens`).
    open_late: [f32; 2],
    /// An open week in each of the first four weeks once it has opened, and
    /// two together.
    open_early: [f32; 4],
    open_twice: f32,
}

/// A Power 4 school (the leagues that were it in their day).
pub(super) const POWER: Habits = Habits {
    road: [3.8, 6.0, 8.0],
    home: [0.3, 1.0, 1.0],
    open_away: 0.8,
    first_two_away: 1.5,
    last_two_away: 0.9,
    last_two_home: 0.1,
    league_early: [3.4, 3.4, 2.4, 0.6],
    other_fourth: 0.5,
    other_late: 2.5,
    other_end: 1.2,
    open_late: [6.0, 9.0],
    open_early: [3.0, 1.0, 0.5, 0.0],
    open_twice: 6.0,
};
/// The rest of the FBS.
pub(super) const GROUP: Habits = Habits {
    road: [1.8, 3.0, 6.0],
    home: [1.3, 1.6, 4.0],
    open_away: 0.0,
    first_two_away: 0.8,
    last_two_away: 0.8,
    last_two_home: 0.8,
    league_early: [4.4, 2.8, 2.4, 1.2],
    other_fourth: 0.0,
    other_late: 2.2,
    other_end: 1.8,
    open_late: [6.0, 9.0],
    open_early: [3.0, 1.0, 0.5, 0.0],
    open_twice: 5.0,
};
/// The FCS.
pub(super) const FCS: Habits = Habits {
    road: [1.8, 1.2, 2.0],
    home: [0.6, 0.5, 3.0],
    open_away: 0.0,
    first_two_away: 0.0,
    last_two_away: 0.6,
    last_two_home: 0.9,
    league_early: [5.0, 4.3, 3.3, 1.3],
    other_fourth: 0.0,
    other_late: 1.0,
    other_end: 1.2,
    open_late: [3.0, 7.0],
    open_early: [3.0, 1.0, 0.3, 0.0],
    open_twice: 2.0,
};
/// Division II, and the NAIA and junior colleges, which have no real
/// schedules on file.
pub(super) const SMALL: Habits = Habits {
    road: [1.4, 0.8, 1.5],
    home: [1.3, 1.0, 1.5],
    open_away: 0.0,
    first_two_away: 0.0,
    last_two_away: 0.1,
    last_two_home: 0.4,
    league_early: [4.0, 2.4, 1.1, 0.0],
    other_fourth: 0.0,
    other_late: 0.8,
    other_end: 0.3,
    // With a week to spare, one Division II team in two to one in four
    // opens a week late (2024: 51%, 2025: 29%, 2026: 26%).
    open_late: [-0.2, 5.0],
    open_early: [3.0, 0.5, 0.3, 0.0],
    open_twice: 2.0,
};
/// Division III.
pub(super) const D3: Habits = Habits {
    road: [1.8, 1.8, 3.0],
    home: [1.4, 1.8, 4.0],
    open_away: 0.0,
    first_two_away: 0.1,
    last_two_away: 0.1,
    last_two_home: 0.5,
    league_early: [5.0, 3.4, 2.0, 1.1],
    other_fourth: 0.0,
    other_late: 1.0,
    other_end: 0.7,
    // One team in twenty really opens a week late.
    open_late: [1.2, 5.0],
    open_early: [0.0, 0.3, 0.1, 0.0],
    open_twice: 3.0,
};

/// A school's season as the dates see it.
pub(super) struct Side {
    /// The first week it can play (0 is the Saturday before Labor Day
    /// weekend); a Week 0 game before it keeps its date.
    pub first: usize,
    /// The last week it can play.
    pub last: usize,
    pub habits: &'static Habits,
}

/// How many times each game is tried in another week. At 40 the dates hadn't
/// always settled: twelve dealings of the 2027 season left nine schools
/// opening a week late, three of them in one dealing; at 120 three.
const TRIES: usize = 120;
/// The share of the tries while the dates still settle, and how loose
/// they are at the start (1: the odds as they are).
const SETTLING: f32 = 0.4;
const LOOSE: f32 = 3.0;

#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Open,
    Home,
    Road,
    Neutral,
}

struct Dates<'a> {
    games: &'a mut [Fixture],
    sides: &'a [Side],
    weeks: usize,
    /// Each school's game in each week.
    grid: Vec<Option<u32>>,
    /// Each school's season as it stands, in points.
    now: Vec<f32>,
}

impl Dates<'_> {
    fn at(&self, p: usize, wk: usize) -> Option<usize> {
        self.grid[p * self.weeks + wk].map(|k| k as usize)
    }

    /// A school's season in points: the fewer, the more it looks like a
    /// real one.
    fn season(&self, p: usize) -> f32 {
        let (h, first, last) = (self.sides[p].habits, self.sides[p].first, self.sides[p].last);
        let mut points = 0.0;
        // The runs, whatever open weeks they have in them.
        let (mut run, mut of) = (0usize, Spot::Open);
        let (mut n, mut home_early, mut tail) = (0usize, 0, [Spot::Open; 2]);
        let mut open_before = false;
        for at in 0..=last {
            // Its own season's week: 1 is the first it can play.
            let wk = (at + 1).saturating_sub(first);
            let Some(k) = self.at(p, at) else {
                if n == 0 && wk > 0 {
                    // It hasn't opened yet: every week of it counts.
                    points += h.open_late[(wk - 1).min(1)];
                } else if wk > 0 {
                    points += h.open_early.get(wk - 1).copied().unwrap_or(0.0);
                    if open_before {
                        points += h.open_twice;
                    }
                    open_before = true;
                }
                continue;
            };
            open_before = false;
            let g = &self.games[k];
            let spot = match (g.neutral, g.home == p) {
                (true, _) => Spot::Neutral,
                (_, true) => Spot::Home,
                _ => Spot::Road,
            };
            run = if spot == of { run + 1 } else { 1 };
            of = spot;
            let long = match spot {
                Spot::Road => h.road,
                Spot::Home => h.home,
                _ => [0.0; 3],
            };
            if run >= 3 {
                points += long[(run - 3).min(2)];
            }
            if n == 0 && spot == Spot::Road {
                points += h.open_away;
            }
            if n < 2 {
                home_early += (spot == Spot::Home) as u32;
                if n == 1 && home_early == 0 {
                    points += h.first_two_away;
                }
            }
            tail = [tail[1], spot];
            n += 1;
            // Half of a game's own points on each of its sides.
            points += 0.5
                * if g.league {
                    if wk == 0 { 0.0 } else { h.league_early.get(wk - 1).copied().unwrap_or(0.0) }
                } else if wk == 4 {
                    h.other_fourth
                } else if at + 3 > last {
                    h.other_end
                } else if wk > 4 {
                    h.other_late
                } else {
                    0.0
                };
        }
        if n >= 2 {
            match tail {
                [Spot::Home, Spot::Home] => points += h.last_two_home,
                [a, b] if a != Spot::Home && b != Spot::Home => points += h.last_two_away,
                _ => {}
            }
        }
        points
    }

    /// The games that change weeks when game `k` goes to week `to`, into
    /// `chain`; false when one of them can't.
    fn chain(&self, k: usize, to: usize, chain: &mut Vec<usize>) -> bool {
        chain.clear();
        chain.push(k);
        let from = self.games[k].week;
        let mut i = 0;
        while i < chain.len() {
            let g = &self.games[chain[i]];
            let other = if g.week == from { to } else { from };
            if g.fixed {
                return false;
            }
            for p in [g.home, g.away] {
                if other > self.sides[p].last || other < self.sides[p].first {
                    return false;
                }
                if let Some(j) = self.at(p, other)
                    && !chain.contains(&j)
                {
                    chain.push(j);
                }
            }
            i += 1;
        }
        true
    }

    fn swap(&mut self, chain: &[usize], from: usize, to: usize) {
        for &k in chain {
            let g = &self.games[k];
            for p in [g.home, g.away] {
                self.grid[p * self.weeks + g.week] = None;
            }
        }
        for &k in chain {
            let g = &mut self.games[k];
            g.week = from + to - g.week;
            for p in [g.home, g.away] {
                self.grid[p * self.weeks + g.week] = Some(k as u32);
            }
        }
    }
}

/// Deals the season's dates: `games` come in with a week each, no school
/// playing twice in one, and go out the same way.
pub(super) fn deal(games: &mut [Fixture], sides: &[Side], weeks: usize, seed: u64) {
    let mut grid = vec![None; sides.len() * weeks];
    for (k, g) in games.iter().enumerate() {
        grid[g.home * weeks + g.week] = Some(k as u32);
        grid[g.away * weeks + g.week] = Some(k as u32);
    }
    let free: Vec<usize> = (0..games.len()).filter(|&k| !games[k].fixed).collect();
    if free.is_empty() {
        return;
    }
    let open = sides.iter().map(|s| s.first).min().unwrap_or(0);
    let mut d = Dates { games, sides, weeks, grid, now: vec![0.0; sides.len()] };
    for p in 0..sides.len() {
        d.now[p] = d.season(p);
    }
    // SplitMix64: one stream of its own.
    let mut state = seed;
    let mut next = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let (mut chain, mut touched, mut after) = (Vec::new(), Vec::new(), Vec::new());
    let tries = free.len() * TRIES;
    for t in 0..tries {
        let k = free[(next() % free.len() as u64) as usize];
        let from = d.games[k].week;
        let to = open + (next() % (weeks - open) as u64) as usize;
        let dice = ((next() >> 40) as f32 + 0.5) / (1u64 << 24) as f32;
        if to == from || !d.chain(k, to, &mut chain) {
            continue;
        }
        touched.clear();
        for &j in &chain {
            for p in [d.games[j].home, d.games[j].away] {
                if !touched.contains(&p) {
                    touched.push(p);
                }
            }
        }
        d.swap(&chain, from, to);
        after.clear();
        after.extend(touched.iter().map(|&p| d.season(p)));
        let worse: f32 = after.iter().zip(&touched).map(|(a, &p)| a - d.now[p]).sum();
        let done = t as f32 / tries as f32;
        let loose = if done < SETTLING { LOOSE + (1.0 - LOOSE) * done / SETTLING } else { 1.0 };
        if worse <= 0.0 || dice < (-worse / loose).same_exp() {
            for (&p, &a) in touched.iter().zip(&after) {
                d.now[p] = a;
            }
        } else {
            d.swap(&chain, from, to);
        }
    }
}
