//! The offseason roster as a club would count it at the moment it commits
//! to a man (Codex's NFL draft system, ported 2026-12-24 for the observed
//! draft, `world::observed`; only read while it is on): every man under
//! contract for the coming season, every agreement waiting to be signed,
//! each pick and undrafted signing once, by position, against a camp's
//! limits. The depth chart is refreshed after a batch of moves and can't see
//! other offers in flight, so the commitment routes read this instead.
//!
//! Sizes are Codex's tested ones (`AFM-Draft-Claude.md`, appendices C and
//! D, setting d74), proposed, not confirmed.

use super::{Status, money};
use crate::league::depth_slots;
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use crate::world::World;

/// One position's room in a club's camp.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Jobs {
    pub players: usize,
    /// Starting jobs promised to men on the books or coming.
    pub promised: usize,
    /// This year's draft picks and undrafted signings.
    pub rookies: usize,
}

impl Jobs {
    /// The most men a club takes to camp at a position: room for
    /// competition, tighter at the single jobs (four quarterbacks, two of
    /// each specialist).
    pub fn camp_limit(pos: Position) -> usize {
        match pos {
            Position::QB => 4,
            p if p.is_specialist() => 2,
            _ => {
                let n = depth_slots(pos).roster;
                n + n / 2 + 1
            }
        }
    }

    /// Whether a club still has a place for a rookie here: always while a
    /// starting job is empty, otherwise under the camp limit and a cap on
    /// rookies at the position.
    pub fn wants_rookie(self, pos: Position) -> bool {
        let slots = depth_slots(pos);
        if self.players < slots.starters {
            return true;
        }
        let max_rookies = match pos {
            Position::QB if self.players < 2 => 2,
            Position::QB => 1,
            p if p.is_specialist() => 1,
            _ => slots.starters + 1,
        };
        self.players < Self::camp_limit(pos) && self.rookies < max_rookies
    }
}

/// A club's camp as it stands: the total and each position's room.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CampPlan {
    pub total: usize,
    pub jobs: [Jobs; POSITION_COUNT],
}

impl CampPlan {
    /// The places the undrafted rush may fill: a place kept for a minicamp
    /// find per six openings, up to two. A short-handed club spends its
    /// last few places at once.
    pub fn rush_room(&self, limit: usize) -> usize {
        let open = limit.saturating_sub(self.total);
        open - (open / 6).min(2)
    }

    /// Club `t`'s camp today: men under contract through this league year
    /// (reserves count toward the total, only active men take a job), the
    /// agreements waiting to be signed, and the trades agreed for March.
    pub fn new(w: &World, t: usize) -> Self {
        let mut plan = Self::default();
        let Some(club) = w.clubs.get(t) else { return plan };
        for &i in &club.roster {
            let p = &w.people[i];
            let Some(c) = &p.pro else { continue };
            // In the negotiating window, project through contract expiry.
            if c.contract.as_ref().is_some_and(|k| k.last_year() < w.year) {
                continue;
            }
            // A trade agreed for March takes him away and brings others.
            if super::handshake::spoken(w, p.player.id) {
                continue;
            }
            plan.total += 1;
            if c.status == Status::Roster {
                let spot = &mut plan.jobs[p.player.position.index()];
                spot.players += 1;
                spot.promised += usize::from(c.promise == Some((t, w.year)));
                if c.contract.as_ref().is_some_and(|k| {
                    k.signed == w.year && matches!(k.kind, money::Kind::Rookie | money::Kind::Undrafted)
                }) {
                    spot.rookies += 1;
                }
            }
        }
        for deal in w.market.pending.iter().filter(|d| d.offer.team == t) {
            let spot = &mut plan.jobs[w.people[deal.person].player.position.index()];
            plan.total += 1;
            spot.players += 1;
            spot.promised += usize::from(deal.offer.start);
        }
        for pos in Position::ALL {
            let coming = super::handshake::coming(w, t, pos).count();
            plan.total += coming;
            plan.jobs[pos.index()].players += coming;
        }
        plan
    }

    pub fn add_rookie(&mut self, pos: Position) {
        self.total += 1;
        let spot = &mut self.jobs[pos.index()];
        spot.players += 1;
        spot.rookies += 1;
    }
}

/// Quarterbacks an AI club adds by the usual veteran routes before the
/// draft, at most: it stops at two projected, though a room of three or four
/// already there stays together (Codex's spring setting 2).
pub const SPRING_QBS: usize = 2;

/// Whether club `t`'s quarterback room is full for a veteran added before
/// the draft (the observed draft only): two projected, counting men under
/// contract and agreements waiting. Every other position, and every date
/// from the draft on, keeps the game's own rules.
pub(crate) fn spring_full(w: &World, t: usize, pos: Position) -> bool {
    pos == Position::QB
        && crate::world::observed::on(w)
        && w.dates.draft.first().is_some_and(|d| w.today < d.date)
        && CampPlan::new(w, t).jobs[Position::QB.index()].players >= SPRING_QBS
}

/// Whether a reserve/futures deal for man `i` at club `t` for `year` leaves
/// it with no more than four quarterbacks: next year's men on the roster or
/// on reserve under contract count. Other positions always have room.
pub(crate) fn future_room(w: &World, t: usize, i: usize, year: i32) -> bool {
    if !crate::world::observed::on(w) || w.people[i].player.position != Position::QB {
        return true;
    }
    let held = w.clubs[t]
        .roster
        .iter()
        .filter(|&&j| {
            j != i
                && w.people[j].player.position == Position::QB
                && w.people[j].pro.as_ref().is_some_and(|c| {
                    matches!(c.status, Status::Roster | Status::Reserve)
                        && c.contract.as_ref().is_some_and(|k| k.last_year() >= year)
                })
        })
        .count();
    held < Jobs::camp_limit(Position::QB)
}

/// How well club `t` is set at quarterback for the draft, from what anyone
/// can see of its men on the roster under contract: last season's starts,
/// attempts and adjusted net yards an attempt against the league's middle
/// passer with 200 attempts, honors, age and years left. 2: a proven or
/// established starter tied to the club (no quarterback in rounds 1-3);
/// 1: a starter or a young man with real work and years left (a quarter
/// of the premium, need at most -1.5); 0: an open job.
pub(crate) fn qb_coverage(w: &World, t: usize) -> u8 {
    let year = w.year;
    let last = |i: usize| w.people[i].pro.as_ref()?.seasons.iter().find(|s| s.year == year - 1);
    let efficiency = |s: &super::ProSeason| {
        let a = &s.stats;
        (a.pass_yds - a.sack_yds + 20.0 * a.pass_td as f64 - 45.0 * a.int as f64) / (a.att + a.sacked).max(1) as f64
    };
    let mut league: Vec<f64> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.player.position == Position::QB)
        .filter_map(|(i, _)| last(i))
        .filter(|s| s.stats.att >= 200)
        .map(efficiency)
        .collect();
    league.sort_by(f64::same_cmp);
    let median = league.get(league.len() / 2).copied().unwrap_or(6.0);
    let Some(club) = w.clubs.get(t) else { return 0 };
    let mut best = 0;
    for &i in &club.roster {
        let p = &w.people[i];
        if p.player.position != Position::QB {
            continue;
        }
        let Some(pro) = p.pro.as_ref() else { continue };
        if pro.status != Status::Roster {
            continue;
        }
        let years = pro.contract.as_ref().map_or(1, |k| k.last_year() - year + 1);
        if years <= 0 {
            continue;
        }
        let season = last(i);
        let (starts, att, anya) =
            season.map_or((0, 0, 0.0), |s| (s.field_starts.unwrap_or(s.starts), s.stats.att, efficiency(s)));
        let honor = season.is_some_and(|s| s.pro_bowl || s.all_pro > 0)
            || w.nfl_book.pro_bowls.iter().any(|&(y, id, _)| y == year - 1 && id == p.player.id);
        let age = p.player.age;
        let proven = honor
            || (starts >= 10 && att >= 250 && anya >= median)
            || (starts >= 8 && att >= 200 && anya >= median + 0.75);
        let established = starts >= 10 && att >= 250 && anya >= median - 0.65;
        let tied = age <= 31 || (years >= 2 && age <= 33);
        let tag = if tied && (proven || (established && years >= 2)) {
            2
        } else if established || proven || (age <= 26 && years >= 2 && starts >= 6 && att >= 150) {
            1
        } else {
            0
        };
        best = best.max(tag);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarterback_room_takes_two_rookies_only_when_thin() {
        let j = |players, rookies| Jobs { players, promised: 0, rookies };
        assert!(j(0, 0).wants_rookie(Position::QB));
        assert!(j(1, 1).wants_rookie(Position::QB));
        assert!(!j(2, 1).wants_rookie(Position::QB));
        assert!(j(3, 0).wants_rookie(Position::QB));
        assert!(!j(4, 0).wants_rookie(Position::QB));
        assert!(!j(2, 1).wants_rookie(Position::LS));
    }

    #[test]
    fn the_rush_keeps_a_place_or_two_for_minicamp() {
        let plan = |total| CampPlan { total, jobs: Default::default() };
        assert_eq!(plan(90).rush_room(90), 0);
        assert_eq!(plan(85).rush_room(90), 5);
        assert_eq!(plan(78).rush_room(90), 10);
        assert_eq!(plan(60).rush_room(90), 28);
    }
}
