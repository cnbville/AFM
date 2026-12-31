//! What a rating means at a player's level (update 2, RR1): every range on
//! screen is read against the world's own players at his level and
//! position this season. A team's two-deep is its best players at the
//! position by their rating there (`game::roster::starters` a side: three
//! receivers, two corners, one quarterback); "a typical starter" is the
//! middle starter in the pool, "a typical backup" the middle backup, and
//! elite starts where the best tenth of the starters does.
//!
//! High school is read against his graduating class and position across the
//! country (a junior against the juniors nationally, Cain 2026-11-14: no one
//! should have to learn every state's leagues), with his state classification
//! as a second, smaller read (`local_pool_of`: a junior against the juniors in
//! Texas 6A, widened to the whole state and then the nation when a pool has
//! too few starters to say anything); college by FBS, FCS and the smaller
//! colleges; the NFL as one league.
//!
//! These are true values of the world's players, read in bulk: a mark
//! tells what a rating means, never what any one player has. Sizes are
//! Claude's picks (proposed, not confirmed): 12 starters at least before a
//! pool is used, the 90th percentile of starters as the elite line, and
//! about 1,500 schools sampled for a national high school pool.

use super::data::Division;
use super::{Stage, World};
use crate::attributes::Attr;
use crate::game::roster::starters;
use crate::player::Player;
use crate::positions::{Position, overall_for};
use crate::same::Same;

/// The fewest starters a pool needs before its marks are used.
const MIN_STARTERS: usize = 12;
/// About this many schools are read for a national high school pool.
const NATIONAL_SCHOOLS: usize = 1500;

/// The players a rating is read against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pool {
    /// High school: a state (None for the nation), a classification within
    /// it (0 = its biggest; None for every class) and a graduating class
    /// (0: every class, a whole varsity's starters).
    Hs {
        state: Option<usize>,
        class: Option<u32>,
        grade: i32,
    },
    /// College: 0 FBS, 1 FCS, 2 the smaller colleges (Division II, III,
    /// the NAIA and junior colleges).
    College(u8),
    Nfl,
}

/// What is read: his overall at his position, one attribute, or his
/// overall at another spot (the "where else he could play" reads).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rated {
    Overall,
    Attr(Attr),
    At(Position),
}

/// A pool's marks for one rating at one position, on the 1-99 scale.
#[derive(Clone, Debug)]
pub struct Marks {
    /// The pool used (wider than asked when the narrow one was too small).
    pub pool: Pool,
    pub pos: Position,
    /// The middle backup, the middle starter and where the best tenth of
    /// the starters begins.
    pub backup: f64,
    pub starter: f64,
    pub elite: f64,
    /// Every starter's value, low to high.
    pub starters: Vec<f32>,
    pub backups: usize,
    pub teams: usize,
}

impl Marks {
    /// The share of the pool's starters below a value, 0-1.
    pub fn below(&self, v: f64) -> f64 {
        if self.starters.is_empty() {
            return 0.0;
        }
        let n = self.starters.partition_point(|&x| (x as f64) < v);
        n as f64 / self.starters.len() as f64
    }
}

/// The pool a person's ratings are read against, by where he plays now. A
/// high schooler is read against his graduating class across the country.
pub fn pool_of(w: &World, k: usize) -> Option<Pool> {
    let p = w.people.get(k)?;
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Some(Pool::Hs { state: None, class: None, grade: p.class_of }),
        Stage::College => Some(Pool::College(tier(w.programs.get(p.college?)?.division))),
        Stage::Pro | Stage::Declared => Some(Pool::Nfl),
        _ => None,
    }
}

/// A high schooler's second read: his graduating class in his state's
/// classification (None for anyone else).
pub fn local_pool_of(w: &World, k: usize) -> Option<Pool> {
    let p = w.people.get(k)?;
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => {
            let s = w.high_schools.get(p.hs)?;
            Some(Pool::Hs { state: Some(s.state), class: Some(s.classification), grade: p.class_of })
        }
        _ => None,
    }
}

/// How many starters the world has at a position in a national high school
/// pool, counted from the sampled schools (`NATIONAL_SCHOOLS`).
pub fn national_starters(w: &World, m: &Marks) -> f64 {
    m.starters.len() as f64 * w.high_schools.len() as f64 / m.teams.max(1) as f64
}

/// A college division's tier: FBS, FCS or the smaller colleges.
pub fn tier(d: Division) -> u8 {
    match d {
        Division::FBS => 0,
        Division::FCS => 1,
        _ => 2,
    }
}

fn value(p: &Player, pos: Position, rated: Rated) -> f64 {
    match rated {
        Rated::Attr(a) => p.attributes.get(a),
        Rated::Overall | Rated::At(_) => overall_for(pos, &p.attributes),
    }
}

/// One team's two-deep at a position, by the rating there: its starters'
/// and backups' values, counting only those `keep` lets in.
fn two_deep(
    w: &World,
    roster: &[usize],
    stage: Stage,
    pos: Position,
    rated: Rated,
    keep: &dyn Fn(usize) -> bool,
    out: &mut (Vec<f32>, Vec<f32>),
) {
    let n = starters(pos);
    for (rank, i) in seated(w, roster, stage, pos).into_iter().enumerate().take(2 * n) {
        if keep(i) {
            let v = value(&w.people[i].player, pos, rated) as f32;
            if rank < n { out.0.push(v) } else { out.1.push(v) }
        }
    }
}

/// A team's men at a position, the best there first.
fn seated(w: &World, roster: &[usize], stage: Stage, pos: Position) -> Vec<usize> {
    let mut at: Vec<(f64, usize)> = roster
        .iter()
        .filter_map(|&i| w.people.get(i).map(|p| (i, p)))
        .filter(|(_, p)| p.stage == stage && p.player.position == pos)
        .map(|(i, p)| (overall_for(pos, &p.player.attributes), i))
        .collect();
    at.sort_by(|a, b| b.0.same_cmp(&a.0));
    at.into_iter().map(|x| x.1).collect()
}

/// The starters at a position in a pool (people indexes), team by team: the
/// men its marks are read from.
pub(crate) fn starters_in(w: &World, pool: Pool, pos: Position) -> Vec<usize> {
    let mut out = Vec::new();
    each_team(w, pool, &mut |roster, stage| {
        out.extend(seated(w, roster, stage, pos).into_iter().take(starters(pos)));
    });
    if let Pool::Hs { grade, .. } = pool {
        out.retain(|&i| grade == 0 || w.people[i].class_of == grade);
    }
    out
}

/// A team's starters at a position, whatever league it plays in.
pub(crate) fn starters_of(w: &World, roster: &[usize], stage: Stage, pos: Position) -> Vec<usize> {
    let mut men = seated(w, roster, stage, pos);
    men.truncate(starters(pos));
    men
}

/// The marks for a rating at a position in a pool. A high school pool too
/// small to say anything widens to the state, then the nation; None when
/// even that has no starters.
pub fn marks(w: &World, pool: Pool, pos: Position, rated: Rated) -> Option<Marks> {
    let pos = match rated {
        Rated::At(p) => p,
        _ => pos,
    };
    let mut tries = vec![pool];
    if let Pool::Hs { state, class, grade } = pool {
        if class.is_some() {
            tries.push(Pool::Hs { state, class: None, grade });
        }
        if state.is_some() {
            tries.push(Pool::Hs { state: None, class: None, grade });
        }
    }
    let last = tries.len() - 1;
    for (k, &p) in tries.iter().enumerate() {
        let (mut st, bk, teams) = collect(w, p, pos, rated);
        if st.len() >= MIN_STARTERS || (k == last && !st.is_empty()) {
            st.sort_by(|a, b| a.same_cmp(b));
            let mut b = bk;
            b.sort_by(|a, b| a.same_cmp(b));
            let at = |v: &[f32], q: f64| v[((v.len() - 1) as f64 * q).round() as usize] as f64;
            let starter = at(&st, 0.5);
            return Some(Marks {
                pool: p,
                pos,
                backup: if b.is_empty() { starter } else { at(&b, 0.5) },
                starter,
                elite: at(&st, 0.9),
                backups: b.len(),
                starters: st,
                teams,
            });
        }
    }
    None
}

fn collect(w: &World, pool: Pool, pos: Position, rated: Rated) -> (Vec<f32>, Vec<f32>, usize) {
    let mut out = (Vec::new(), Vec::new());
    let mut teams = 0;
    let keep = |i: usize| match pool {
        Pool::Hs { grade, .. } => grade == 0 || w.people[i].class_of == grade,
        _ => true,
    };
    each_team(w, pool, &mut |roster, stage| {
        two_deep(w, roster, stage, pos, rated, &keep, &mut out);
        teams += 1;
    });
    (out.0, out.1, teams)
}

/// Every team a pool is read from: its roster, and the stage its men are at.
fn each_team(w: &World, pool: Pool, f: &mut dyn FnMut(&[usize], Stage)) {
    match pool {
        Pool::Nfl => {
            for t in 0..w.clubs.len() {
                if super::franchise::active_in(w, t, w.year) {
                    f(&w.clubs[t].roster, Stage::Pro);
                }
            }
        }
        Pool::College(t) => {
            for prog in w.programs.iter().filter(|p| tier(p.division) == t && p.plays(w.year)) {
                f(&prog.roster, Stage::College);
            }
        }
        Pool::Hs { state, class, .. } => {
            let schools: Vec<usize> = match state {
                Some(s) => w.states[s].schools.clone(),
                None => {
                    let step = (w.high_schools.len() / NATIONAL_SCHOOLS).max(1);
                    (0..w.high_schools.len()).step_by(step).collect()
                }
            };
            for h in schools {
                let s = &w.high_schools[h];
                if class.is_none_or(|c| s.classification == c) {
                    f(&s.roster, Stage::HighSchool);
                }
            }
        }
    }
}
