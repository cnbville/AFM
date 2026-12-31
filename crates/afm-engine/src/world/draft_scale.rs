//! What a prospect is worth to a draft board, in one place. The clubs'
//! boards, the December read and its projected rounds, the public desks'
//! boards and mocks and your staff's mock all put a man on the same scale
//! (his position at the depth the league's open places reach,
//! `PositionAligner::for_draft`) and price his position the same way
//! ([`position_value`]). They still differ in what they know: each reads
//! his grade with its own eye, and only the club knows its own board, its
//! coaches' calls and the man it hunts.

use super::recruiting::{VETERAN_MEAN, draft_top5, market_value};
use super::{Person, World};
use crate::career::round_weight;
use crate::level_rating::PositionAligner;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::clamp;
use crate::same::Same;

/// Board points per share of the cap a year (sized so the value term is
/// about the old flat premiums at the top of the board: a quarterback
/// graded 85 about 12 points, an edge graded 90 about 7).
const BOARD_PER_CAP: f64 = 140.0;

/// What a position is worth on draft day, in board points (trial 4 topic 6):
/// each team values a prospect by what his position is worth on draft day
/// (`recruiting::draft_top5`) against a player of the same grade at an average
/// position. A
/// quarterback's market is twice an edge rusher's, so a quarterback graded
/// a few points lower still goes first; a back's or a tight end's is below
/// average, so they slide. The rookie deal is the same at a pick whatever
/// the position, so what a team saves is this value too (it shows in the
/// pick's reason).
pub(crate) fn position_value(pos: Position, grade: f64) -> f64 {
    BOARD_PER_CAP * (market_value(draft_top5(pos), grade) - market_value(VETERAN_MEAN, grade))
}

/// Where the pro scouts list a prospect.
pub(crate) fn pro_spot(p: &Person) -> Position {
    p.cal.pro_position.unwrap_or(p.player.position)
}

/// One class on the draft's scale.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DraftScale {
    pub align: PositionAligner,
    /// The scale's grade in the middle of rounds 1-2, 3-4 and 5-7: how much
    /// of his position's value a man's place on the board pays.
    rounds: [f64; 3],
    /// What the class was lined up on: a club lines its own reads up on the
    /// same ([`DraftScale::lined_up`]).
    #[serde(default)]
    depths: Depths,
    /// The combined draft grade's prices (`grade::prices`): his number is
    /// where men with his grade at his position really go, so his position's
    /// value is in it already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    priced: Option<super::grade::prices::Prices>,
}

/// The depths a class is lined up on: the picks of a draft at full size and
/// of this one, and each position's share of the places clubs have to fill.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Depths {
    full: usize,
    picks: usize,
    demand: [f64; POSITION_COUNT],
}

impl DraftScale {
    /// The scale of a class (each man's pro position and raw grade) for a
    /// draft of `picks`, on the places the league has to fill today.
    pub fn of(w: &World, class: &[(Position, f64)], picks: usize) -> Self {
        if super::grade::on(w) {
            return Self::priced(w);
        }
        Self::on(class, super::recruiting::full_draft(w, picks), picks, &super::pro::demand(w))
    }

    /// [`DraftScale::of`] on a given demand, `full` the picks of a draft at
    /// full size (`recruiting::full_draft`).
    pub(crate) fn on(class: &[(Position, f64)], full: usize, picks: usize, demand: &[f64; POSITION_COUNT]) -> Self {
        let align = PositionAligner::for_draft(class, full, demand, picks);
        let mut all: Vec<f64> = class.iter().map(|&(p, x)| align.align(p, x)).collect();
        all.sort_unstable_by(|a, b| b.same_cmp(a));
        let at = |share: f64| {
            let k = (share * picks as f64).round() as usize;
            all.get(k.clamp(1, all.len().max(1)) - 1).copied().unwrap_or(0.0)
        };
        DraftScale {
            align,
            rounds: [at(0.125), at(0.375), at(0.75)],
            depths: Depths { full, picks, demand: *demand },
            priced: None,
        }
    }

    /// The combined draft grade's scale: its prices as they stand today.
    pub(crate) fn priced(w: &World) -> Self {
        DraftScale { priced: Some(super::grade::prices::Prices::of(w)), ..Self::bare() }
    }

    /// The scale a club weighs a man on whose number is worked out already
    /// ([`Self::worth`], [`Self::franchise_chance`]).
    pub fn standing(w: &World) -> Self {
        if super::grade::on(w) { Self::priced(w) } else { Self::bare() }
    }

    /// The same scale for one club's own reads of the class.
    pub(crate) fn lined_up(&self, reads: &[(Position, f64)]) -> PositionAligner {
        let d = &self.depths;
        PositionAligner::for_draft(reads, d.full, &d.demand, d.picks)
    }

    fn bare() -> Self {
        let align = PositionAligner::for_draft(&[], 0, &[0.0; POSITION_COUNT], 0);
        DraftScale { align, rounds: [0.0; 3], depths: Depths::default(), priced: None }
    }

    /// His grade on the scale: every position level at the depth clubs
    /// draft it to.
    pub fn grade(&self, pos: Position, raw: f64) -> f64 {
        if let Some(prices) = &self.priced {
            return prices.number(pos, raw);
        }
        self.align.align(pos, raw)
    }

    /// The grade on the scale of a man the scouts list at `pos`, with what the
    /// trouble on his record costs him. A standard career's raw grades have it
    /// in them already; the combined grade only says how good he is.
    pub(crate) fn of_man(&self, p: &Person, pos: Position, raw: f64) -> f64 {
        let g = self.grade(pos, raw);
        if self.priced.is_some() { super::grade::board::slid(g, super::red_flags::cost(p)) } else { g }
    }

    /// Where a man with this grade on the scale stands on a board no one
    /// club's needs touch: his grade and his position's value at the round
    /// his grade reaches.
    pub fn score(&self, pos: Position, grade: f64) -> f64 {
        if self.priced.is_some() {
            return grade;
        }
        let [early, middle, late] = self.rounds;
        let between = |hi: f64, lo: f64| if hi > lo { clamp((grade - lo) / (hi - lo), 0.0, 1.0) } else { 1.0 };
        let weight = if grade >= middle {
            round_weight(3) + (round_weight(1) - round_weight(3)) * between(early, middle)
        } else {
            round_weight(7) + (round_weight(3) - round_weight(7)) * between(middle, late)
        };
        grade + position_value(pos, grade) * weight
    }

    /// [`worth`] on this scale: where the scale's numbers hold his position's
    /// price already, the club's need moves him from there.
    pub fn worth(&self, pos: Position, g: f64, round: u32, pick: u32, need: f64, style: f64) -> Worth {
        if self.priced.is_none() {
            return worth(pos, g, round, pick, need, style);
        }
        let need = need * style;
        let total = super::grade::board::for_club(g, need, 0.0);
        Worth { total, position: position_value(pos, g) * round_weight(round), need: total - g }
    }

    /// [`franchise_chance`] on this scale: none where the class's first
    /// quarterback already goes where the first one really does.
    pub fn franchise_chance(&self, best: f64, next: f64, round: u32, need: f64) -> f64 {
        if self.priced.is_some() { 0.0 } else { franchise_chance(best, next, round, need) }
    }
}

/// What a man is worth to a club at a pick from what anyone can read: his
/// grade on the scale, his position and the club's need there. The club
/// adds what only it knows (`recruiting::draft_value`).
#[derive(Clone, Copy, Debug)]
pub struct Worth {
    pub total: f64,
    /// The part his position gives.
    pub position: f64,
    /// The part the need gives.
    pub need: f64,
}

/// Whether a club's `need` at quarterback says it has its franchise one
/// (`career::FRANCHISE_NEED`, a point of slack for what else moves a need).
fn has_franchise(need: f64) -> bool {
    need <= crate::career::FRANCHISE_NEED + 1.0
}

/// [`Worth`] at a pick. `need` is the club's need at his position in grade
/// points (`career::need_at`), `style` how far its GM drafts for need (1 the
/// typical one).
pub fn worth(pos: Position, g: f64, round: u32, pick: u32, need: f64, style: f64) -> Worth {
    // A quarterback's premium is about need: a team happy with its starter
    // doesn't spend a first-round pick on another.
    // At the very top a team without a quarterback takes the best one, as
    // far as its need says it is without one: one with a starter above the
    // league's middle isn't.
    let top_qb = clamp(need, 0.0, 1.0) * clamp(1.0 - (pick as f64 - 1.0) / 8.0, 0.0, 1.0);
    let qb_gate = if pos == Position::QB { clamp((need + 2.0) / 4.0, 0.2, 1.0).max(top_qb) } else { 1.0 };
    let position = position_value(pos, g) * round_weight(round) * qb_gate;
    // At the very top, a great player at a lesser position is worth less than
    // his grade says: a generational WR or safety rarely goes first.
    let lesser = !matches!(pos, Position::QB | Position::EDGE | Position::OT);
    let top = clamp(1.0 - (pick as f64 - 1.0) / 10.0, 0.0, 1.0);
    let damp = if lesser { 0.35 * (g - 85.0).max(0.0) * top } else { 0.0 };
    let need = need * if round <= 2 { 0.5 } else { 1.0 } * style;
    Worth { total: g + position + need - damp, position, need }
}

/// How much of the drop to the next quarterback a club without a franchise
/// quarterback adds to the class's best one on its board (proposed, not
/// confirmed: half lifted every quarterback in turn, 4.4 in round one
/// against a real 3.0, so it now stops once the first is taken).
const QB_SCARCITY: f64 = 1.0;

/// The one franchise chance (realism audit item 4). A starting quarterback
/// almost never reaches free agency, so a club without one gets him in the
/// draft or not at all, and the class's best quarterback is worth to it
/// what it loses by settling for the next one: his value over the second
/// quarterback left on its board, in grade and position value. Only the
/// best quarterback on the board (`best`, the next man's grade `next`),
/// only until the draft's first quarterback is taken (then the chance is
/// gone: the next is not the class's one), only in the first two rounds and
/// only for a club whose own starter is not a franchise quarterback
/// (`career::need`'s -8). The other positions have a market, so a club that
/// misses one signs a veteran instead.
pub fn franchise_chance(best: f64, next: f64, round: u32, need: f64) -> f64 {
    if round > 2 || has_franchise(need) {
        return 0.0;
    }
    let at = |x: f64| x + position_value(Position::QB, x) * round_weight(round);
    QB_SCARCITY * (at(best) - at(next)).max(0.0)
}
