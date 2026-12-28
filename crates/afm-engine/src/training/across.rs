//! Who stands across from him (open careers, Cain's decision D04): a snap
//! against a better man teaches more than one against a man he beats every
//! time, in practice and in games. Motor learning calls it the challenge
//! point (Guadagnoli and Lee, 2004): a task teaches most when it is hard for
//! that man and not hopeless.
//!
//! The effect is small on purpose. Of 28,970 real FBS signees of 2008 to
//! 2019, those whose class and older mates across the line were 5 recruiting
//! points better were drafted no more often than those at the same school in
//! another year (-0.5 of 100, error 0.6). A reach of 0.9 to 1.1 puts about
//! 0.06 of a spread of growth between men, inside what that allows. Who
//! faces whom and the sizes are proposed, not confirmed.

#[cfg(test)]
mod tests;

use super::plan::{Kind, Period, Tempo, Week, Who};
use super::rules::Block;
use super::work::{ROLES, Role, reps};
use crate::attributes::{Attr, Attributes};
use crate::game::GameTeam;
use crate::game::stats::{GameStats, PlayType};
use crate::game::synthetic::typical_starter;
use crate::player::Level;
use crate::positions::{POSITION_COUNT, Position, overall_for};
use crate::same::Same;
use crate::world::World;
use std::collections::HashMap;
use std::sync::LazyLock;

/// The men a player at `pos` works against, with each spot's share of his
/// snaps. A kicker, a punter and a snapper face nobody.
pub fn faces(pos: Position) -> &'static [(Position, f64)] {
    use Position::*;
    match pos {
        QB => &[(CB, 0.3), (S, 0.2), (LB, 0.2), (EDGE, 0.2), (DT, 0.1)],
        RB => &[(LB, 0.4), (S, 0.3), (DT, 0.2), (EDGE, 0.1)],
        WR => &[(CB, 0.8), (S, 0.2)],
        TE => &[(LB, 0.5), (S, 0.3), (EDGE, 0.2)],
        OT => &[(EDGE, 0.9), (LB, 0.1)],
        IOL => &[(DT, 0.8), (LB, 0.2)],
        EDGE => &[(OT, 0.8), (TE, 0.2)],
        DT => &[(IOL, 0.9), (RB, 0.1)],
        LB => &[(IOL, 0.4), (RB, 0.3), (TE, 0.3)],
        CB => &[(WR, 0.9), (TE, 0.1)],
        S => &[(WR, 0.5), (TE, 0.3), (RB, 0.2)],
        K | P | LS => &[],
    }
}

/// Where a snap happens. Practice is against his own team's unit across, so
/// a good man meets better men there than in a game against anybody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where {
    Practice,
    Game,
}

/// What a snap is worth against men `d` overall points better than he is,
/// both beside the level's typical starter at their own spot. Past 20 points
/// he loses every one and it starts to fall.
fn rep(d: f64) -> f64 {
    (0.9 + 0.2 / (1.0 + (-(d + 6.0) / 4.0).same_exp()) - 0.01 * (d - 20.0).max(0.0)).max(0.9)
}

/// By level, in practice and in games: how good the men are whom the level's
/// men meet, and how wide the curve is that gives a man's usual snap by how
/// good he is himself (`usual`). Read on 96 teams a level of the test league,
/// with a year's part of the scout team's snaps; the curve stays within 0.012
/// of what they meet.
const MEETS: [[(f64, f64); 2]; 5] = [
    [(-5.0, 6.5), (-5.5, 4.5)],
    [(-1.0, 10.0), (1.0, 5.0)],
    [(1.0, 9.0), (3.0, 4.5)],
    [(4.0, 10.0), (3.5, 5.0)],
    [(-1.5, 7.0), (-1.0, 4.5)],
];

/// What the usual snap is worth to a man `own` over the level's typical
/// starter. The better he is, the worse the men he meets, all of his life:
/// read against one number for everybody, a star's plays would teach him a
/// tenth less than before, and every season would have fewer stars.
fn usual(level: Level, at: Where, own: f64) -> f64 {
    let (men, wide) = MEETS[level as usize][at as usize];
    0.9 + 0.2 / (1.0 + (-(men - own + 6.0) / wide).same_exp())
}

/// What a snap teaches a man `own` over the level's typical starter against
/// men `across` over theirs: 1 is the usual snap of a man that good at that
/// level. So of two equal men the one who meets better men learns more, and
/// nobody learns less for being good.
pub fn worth(level: Level, at: Where, own: f64, across: f64) -> f64 {
    rep(across - own) / usual(level, at, own)
}

/// The typical starter's overall, by level and spot.
static TYPICAL: LazyLock<[[f64; POSITION_COUNT]; 5]> = LazyLock::new(|| {
    [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL].map(|level| {
        Position::ALL.map(|pos| {
            let mut a = Attributes::default();
            for k in Attr::ALL {
                a.set(k, typical_starter(level, pos, k));
            }
            overall_for(pos, &a)
        })
    })
});

/// How far a man rated `overall` at `pos` is over the level's typical
/// starter there.
pub(super) fn over(level: Level, pos: Position, overall: f64) -> f64 {
    overall - TYPICAL[level as usize][pos.index()]
}

/// How good the men at each spot are beside the level's typical starters;
/// none where nobody plays it.
type Side = [Option<f64>; POSITION_COUNT];

/// What a snap teaches a man at `pos` who is `own` over the typical starter,
/// against this side. 1 when nobody is across.
fn against(level: Level, at: Where, pos: Position, own: f64, side: &Side) -> f64 {
    let (mut sum, mut share) = (0.0, 0.0);
    for &(p, w) in faces(pos) {
        if let Some(v) = side[p.index()] {
            sum += w * v;
            share += w;
        }
    }
    if share > 0.0 { worth(level, at, own, sum / share) } else { 1.0 }
}

/// What a practice snap teaches him by who he meets: his own unit across
/// (ones against ones, twos against twos, the rest against the rest), and on
/// the opponent's looks, where the scout team plays the men who dress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Across {
    pub own: f32,
    pub scout: f32,
}

impl Default for Across {
    fn default() -> Across {
        Across { own: 1.0, scout: 1.0 }
    }
}

impl Across {
    /// His week: `scout` of his snaps are on the opponent's looks.
    pub(crate) fn week(self, scout: f64) -> f64 {
        let (own, other) = (f64::from(self.own), f64::from(self.scout));
        own + (other - own) * scout
    }
}

/// The starters, the next ones and the rest.
const UNITS: usize = 3;

/// One team's rooms: each spot's three units beside the level's typical
/// starters.
pub(super) struct Rooms {
    level: Level,
    units: [Side; UNITS],
}

/// Which unit the `k`th man of a room practises with, by rating.
fn unit(pos: Position, k: usize) -> usize {
    (k / crate::league::depth_slots(pos).starters.max(1)).min(UNITS - 1)
}

impl Rooms {
    /// `men`: every man of the team by spot, best first at each.
    pub(super) fn read(level: Level, men: impl Iterator<Item = (Position, f64)>) -> Rooms {
        let mut sums = [[(0.0, 0u32); POSITION_COUNT]; UNITS];
        let mut place = [0usize; POSITION_COUNT];
        for (pos, overall) in men {
            let k = &mut place[pos.index()];
            let x = &mut sums[unit(pos, *k)][pos.index()];
            *k += 1;
            x.0 += over(level, pos, overall);
            x.1 += 1;
        }
        let mean = |x: (f64, u32)| (x.1 > 0).then(|| x.0 / f64::from(x.1));
        let mut units = sums.map(|s| s.map(mean));
        // Too few men for a unit: the ones above fill in.
        for u in 1..UNITS {
            for p in 0..POSITION_COUNT {
                units[u][p] = units[u][p].or(units[u - 1][p]);
            }
        }
        Rooms { level, units }
    }

    /// The `k`th man at `pos`, rated `overall`.
    pub(super) fn man(&self, pos: Position, k: usize, overall: f64) -> Across {
        let own = over(self.level, pos, overall);
        let mine = unit(pos, k);
        // The two-deep meets the scout team; the scout team meets the
        // starters.
        let other = if mine < UNITS - 1 { UNITS - 1 } else { 0 };
        let rep = |u: usize| against(self.level, Where::Practice, pos, own, &self.units[u]) as f32;
        Across { own: rep(mine), scout: rep(other) }
    }
}

/// How good each man of `team` is beside the level's typical starter, what
/// his practice snaps teach him with `scout` of them on the opponent's looks,
/// and what a snap against `foe`'s starters does. For checks on whole
/// leagues.
pub fn by_standing(level: Level, team: &GameTeam, foe: &GameTeam, scout: f64) -> Vec<[f64; 3]> {
    let room = |t: &GameTeam| {
        let mut v: Vec<(Position, f64)> = t.players.iter().map(|p| (p.position, p.overall_at(p.position))).collect();
        v.sort_by(|a, b| b.1.same_cmp(&a.1));
        v
    };
    let men = room(team);
    let (rooms, foe) = (Rooms::read(level, men.iter().copied()), Rooms::read(level, room(foe).into_iter()));
    let mut place = [0usize; POSITION_COUNT];
    let mut out = Vec::new();
    for (pos, overall) in men {
        let k = place[pos.index()];
        place[pos.index()] += 1;
        if !pos.is_specialist() {
            let own = over(level, pos, overall);
            let game = against(level, Where::Game, pos, own, &foe.units[0]);
            out.push([own, rooms.man(pos, k, overall).week(scout), game]);
        }
    }
    out
}

/// Whether a period puts the starters against the scout team: a team period
/// on this week's opponent (`Period::what`).
pub(crate) fn scouts(kind: Kind, who: Who, what: u8) -> bool {
    kind == Kind::Team && who == Who::Ones && what > 0
}

/// A period's minutes of snaps against the other side of the ball; a
/// walkthrough has none.
fn snap_minutes(p: &Period) -> f64 {
    let snaps = p.tempo != Tempo::Walk && (p.kind.offense_against_defense() || p.kind == Kind::Young);
    if snaps { f64::from(p.min) } else { 0.0 }
}

/// The part of each role's snaps against a defense, or an offense, that is
/// on the opponent's looks in a planned week.
pub(crate) fn scout_share(wk: &Week, camp: bool) -> [f64; ROLES] {
    Role::ALL.map(|role| {
        let (mut all, mut scout) = (0.0, 0.0);
        for p in wk.days.iter().flat_map(|d| &d.periods) {
            let m = snap_minutes(p) * reps(p.who, role, camp);
            all += m;
            if scouts(p.kind, p.who, p.what) {
                scout += m;
            }
        }
        if all > 0.0 { scout / all } else { 0.0 }
    })
}

/// What a game's snaps taught each man by who was on the field across from
/// him, snap by snap: `worth`, averaged over his snaps.
pub(crate) fn game(level: Level, stats: &GameStats, teams: [&GameTeam; 2]) -> HashMap<u32, f32> {
    // By the spot each plays on offense and on defense: a high school's best
    // men play both.
    let men: HashMap<u32, [(Position, f64); 2]> = teams
        .iter()
        .flat_map(|t| &t.players)
        .map(|p| {
            let at = |side: usize| {
                let pos = super::jobs::spot(p, side);
                (pos, over(level, pos, p.overall_at(pos)))
            };
            (p.id, [at(0), at(1)])
        })
        .collect();
    let mut sums: HashMap<u32, (f64, u32)> = HashMap::new();
    let snap = |k: PlayType| matches!(k, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble);
    for r in stats.plays.iter().filter(|r| snap(r.kind)) {
        let side = |k: usize| -> Side {
            let mut s = [(0.0, 0u32); POSITION_COUNT];
            for (p, v) in r.on_field[k].iter().filter_map(|id| men.get(id)).map(|m| m[k]) {
                s[p.index()].0 += v;
                s[p.index()].1 += 1;
            }
            s.map(|x| (x.1 > 0).then(|| x.0 / f64::from(x.1)))
        };
        let sides = [side(0), side(1)];
        for (k, ids) in r.on_field.iter().enumerate() {
            for id in ids {
                let Some((pos, own)) = men.get(id).map(|m| m[k]) else { continue };
                let x = sums.entry(*id).or_default();
                x.0 += against(level, Where::Game, pos, own, &sides[1 - k]);
                x.1 += 1;
            }
        }
    }
    sums.into_iter().map(|(id, (s, n))| (id, (s / f64::from(n)) as f32)).collect()
}

/// Whom he mostly meets in practice, for his page.
#[derive(Clone, Debug)]
pub struct Met {
    /// Up to two of the men across from him, by their place in
    /// `World::people`, best first.
    pub men: Vec<usize>,
    /// How many of them are better than he is, at their spot and he at his.
    pub better: usize,
    /// What a snap teaches him this week beside the usual one.
    pub worth: f64,
}

/// Whom he meets in practice on your team this week, by its plan (open
/// careers). None for a man nobody lines up across from and for a week
/// without a snap against anybody.
pub fn practice(w: &World, i: usize) -> Option<Met> {
    let st = w.training_team().filter(|st| w.open_development() && st.roster.contains(&i))?;
    let pw = super::seat::planned(w, &st, w.today.on_or_before(crate::calendar::Weekday::Mon));
    let role = *super::seat::roles(w, &st).get(&i).unwrap_or(&Role::Young) as usize;
    let snaps = pw.week.days.iter().flat_map(|d| &d.periods).any(|p| snap_minutes(p) > 0.0);
    let scout = scout_share(&pw.week, pw.block == Block::Camp)[role];
    snaps.then(|| met(w, &st.roster, i, scout)).flatten()
}

/// The same on a roster, with `scout` of his snaps on the opponent's looks.
fn met(w: &World, roster: &[usize], i: usize, scout: f64) -> Option<Met> {
    let me = &w.people[i].player;
    let level = super::hours::level(&w.people[i], &w.programs)?;
    let room = |pos: Position| {
        let mut v: Vec<usize> = roster.iter().copied().filter(|&k| w.people[k].player.position == pos).collect();
        v.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()).then(a.cmp(&b)));
        v
    };
    let mine = unit(me.position, room(me.position).iter().position(|&k| k == i)?);
    let theirs = if scout <= 0.5 {
        mine
    } else if mine < UNITS - 1 {
        UNITS - 1
    } else {
        0
    };
    let &(pos, _) = faces(me.position).first()?;
    let line = room(pos);
    let of = |u: usize| line.iter().enumerate().filter(move |x| unit(pos, x.0) == u).map(|x| *x.1);
    let men: Vec<usize> = (0..=theirs).rev().map(|u| of(u).take(2).collect::<Vec<_>>()).find(|v| !v.is_empty())?;
    let own = over(level, me.position, me.overall());
    let better = men.iter().filter(|&&k| over(level, pos, w.people[k].player.overall()) > own).count();
    let spot = super::hours::team_spots(w, roster).remove(&i)?;
    Some(Met { men, better, worth: spot.across.week(scout) })
}
