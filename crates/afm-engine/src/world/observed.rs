//! The observed draft: Codex's NFL draft system (Cain, 2026-12-24), on in
//! Open development careers (`WorldOptions::observed_draft`,
//! `grade::start`) and off in standard ones. Every
//! read the draft makes of a prospect comes from what anyone could look up.
//! No ceiling, potential, true overall, rating, star or hidden tag goes in,
//! nor any read made from them (film reads, the pro scouts' position
//! projection, character and medical reads, scheme fit, hunts, the owner's
//! 5-star override).
//!
//! What a prospect is worth comes from the combined grade (`grade`), which
//! took the place of Codex's grade and prices on 2026-12-25. Here is what
//! stays of Codex's: a season read for "strong" (a close minicamp call
//! counts a man's earlier strong seasons), the public red flags, each
//! club's camp and quarterback cover when the draft opens, and what a third
//! quarterback costs.
//!
//! How a season is read (`AFM-Draft-Claude.md`, appendix B; setting d74):
//! each position has a handful of charted rates (a passer's yards, touchdowns
//! and picks an attempt, a blocker's pressures allowed a pass block, a cover
//! man's yards allowed a coverage snap...), each set against that season's
//! FBS and FCS regulars at the position by its middle and spread, shrunk
//! toward the middle on little work, on smooth tails. Their weighted sum is
//! his profile, read again against the position's profiles that season, with
//! a lift for a full workload and a cost for a smaller school.
//!
//! The stat book keeps no receiving first downs, hits allowed, a blocker's
//! penalties or completions allowed; those rates are left out and their
//! weight goes to the rest. A lost fumble stands for a fumble. Divisions
//! below FCS take the game's own competition cost (D2 and junior college 5,
//! NAIA 6, D3 7). Sizes are Codex's, proposed, not confirmed.

use super::World;
use super::data::Division;
use super::records::{STAT_COUNT, Stat, from_line};
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use std::collections::{HashMap, HashSet};

/// Whether this world drafts on observed evidence.
pub fn on(w: &World) -> bool {
    w.options.observed_draft
}

/// One charted rate: what it counts over what it is out of, its weight (its
/// sign the good direction) and how much work it takes to trust it.
struct Rate {
    num: &'static [Stat],
    den: &'static [Stat],
    weight: f64,
    prior: f64,
}

const fn rate(num: &'static [Stat], den: &'static [Stat], weight: f64, prior: f64) -> Rate {
    Rate { num, den, weight, prior }
}

use Stat::*;

const THROW: [Rate; 5] = [
    rate(&[PassYds], &[Att], 0.30, 110.0),
    rate(&[Cmp], &[Att], 0.15, 100.0),
    rate(&[PassTd], &[Att], 0.15, 150.0),
    rate(&[Int], &[Att], -0.20, 150.0),
    rate(&[Sacked], &[Dropbacks], -0.20, 120.0),
];
const RUSH: [Rate; 5] = [
    rate(&[RushYds], &[Rush], 0.30, 50.0),
    rate(&[Yaco], &[Rush], 0.25, 45.0),
    rate(&[ForcedMissed], &[Rush, Rec], 0.20, 55.0),
    rate(&[ExplosiveRuns], &[Rush], 0.15, 55.0),
    rate(&[FumblesLost], &[Rush, Rec], -0.10, 110.0),
];
// Receiving first downs a target (0.19) is not in the stat book.
const CATCH: [Rate; 5] = [
    rate(&[RecYds], &[Routes], 0.32, 100.0),
    rate(&[Targets], &[Routes], 0.14, 100.0),
    rate(&[Drops], &[Targets], -0.14, 25.0),
    rate(&[RecTd], &[Routes], 0.14, 150.0),
    rate(&[Yac], &[Rec], 0.07, 30.0),
];
// Hits allowed (-0.18) and penalties (-0.22) are not in the stat book.
const FRONT: [Rate; 2] =
    [rate(&[PressuresAllowed], &[PbSnaps], -0.45, 125.0), rate(&[SacksAllowed], &[PbSnaps], -0.15, 200.0)];
const HOUND: [Rate; 5] = [
    rate(&[Pressures], &[RushSnaps], 0.30, 100.0),
    rate(&[QbHits], &[RushSnaps], 0.25, 100.0),
    rate(&[Sacks], &[RushSnaps], 0.15, 140.0),
    rate(&[Stops], &[SnapsDef], 0.20, 155.0),
    rate(&[Tfl], &[SnapsDef], 0.10, 175.0),
];
const INSIDE: [Rate; 5] = [
    rate(&[Stops], &[SnapsDef], 0.32, 165.0),
    rate(&[Missed], &[Tackles, Missed], -0.24, 25.0),
    rate(&[Tfl], &[SnapsDef], 0.12, 175.0),
    rate(&[YdsAllowed], &[CovSnaps], -0.19, 130.0),
    rate(&[Pressures], &[RushSnaps], 0.13, 75.0),
];
// Completions allowed a target (-0.19) is not in the stat book.
const COVER: [Rate; 4] = [
    rate(&[YdsAllowed], &[CovSnaps], -0.33, 140.0),
    rate(&[Ints, Pbus], &[TgtAllowed], 0.27, 25.0),
    rate(&[Missed], &[Tackles, Missed], -0.12, 25.0),
    rate(&[Stops], &[SnapsDef], 0.09, 185.0),
];
const KICK: [Rate; 3] = [
    rate(&[FgMade], &[FgAtt], 0.55, 14.0),
    rate(&[FgMade40s], &[FgAtt40s], 0.20, 9.0),
    rate(&[XpMade], &[XpAtt], 0.25, 25.0),
];
const PUNT: [Rate; 3] = [
    rate(&[PuntNet], &[Punts], 0.65, 22.0),
    rate(&[PuntIn20], &[Punts], 0.25, 25.0),
    rate(&[PuntTb], &[Punts], -0.10, 29.0),
];

fn role(p: Position) -> &'static [Rate] {
    use Position::*;
    match p {
        QB => &THROW,
        RB => &RUSH,
        WR | TE => &CATCH,
        OT | IOL => &FRONT,
        EDGE | DT => &HOUND,
        LB => &INSIDE,
        CB | S => &COVER,
        K => &KICK,
        P => &PUNT,
        LS => &[],
    }
}

/// A season's work at a position: what counts as his opportunities.
fn work_stats(p: Position) -> &'static [Stat] {
    use Position::*;
    match p {
        QB => &[Att],
        RB => &[Rush],
        WR | TE => &[Routes],
        OT | IOL => &[PbSnaps, RbSnaps],
        EDGE | DT | LB => &[SnapsDef],
        CB | S => &[CovSnaps],
        K => &[FgAtt],
        P => &[Punts],
        LS => &[SnapsSt],
    }
}

/// The work a season needs to count as a full one at each position.
fn min_work(p: Position) -> f64 {
    [100.0, 60.0, 115.0, 90.0, 160.0, 160.0, 150.0, 150.0, 150.0, 100.0, 100.0, 8.0, 15.0, 35.0][p.index()]
}

/// What a season at a smaller school costs on the board (FCS Codex's 1.5,
/// the rest the game's own `scouts::competition_discount`).
fn level_cost(d: Division) -> f64 {
    match d {
        Division::FBS => 0.0,
        Division::FCS => 1.5,
        Division::D2 | Division::JUCO => 5.0,
        Division::NAIA => 6.0,
        Division::D3 => 7.0,
    }
}

fn cap(x: f64, v: f64) -> f64 {
    x.clamp(-v, v)
}

/// One season as the record shows it.
#[derive(Clone, Debug)]
pub struct Card {
    pub year: i32,
    pub pos: Position,
    pub division: Division,
    pub games: f64,
    pub stats: Box<[f32; STAT_COUNT]>,
}

impl Card {
    fn val(&self, ks: &[Stat]) -> f64 {
        ks.iter().map(|&k| f64::from(self.stats[k as usize])).sum()
    }
    /// His opportunities at his position.
    pub fn work(&self) -> f64 {
        self.val(work_stats(self.pos))
    }
    /// Enough of a season to set the position's standard.
    fn enough(&self) -> bool {
        self.games >= 6.0
            && self.work() >= min_work(self.pos)
            && (!matches!(self.pos, Position::OT | Position::IOL) || self.val(&[PbSnaps]) >= 90.0)
    }
}

/// A middle and a spread for a list, or none on too little or flat data.
/// The spread is the 20th to 80th percentile as a standard deviation, at
/// least 0.8 of the plain one.
fn center(mut xs: Vec<f64>) -> Option<(f64, f64)> {
    if xs.len() < 10 {
        return None;
    }
    xs.sort_by(f64::same_cmp);
    let (lo, hi) = (xs[0], xs[xs.len() - 1]);
    if hi == lo {
        return None;
    }
    let n = xs.len();
    let at = |p: f64| {
        let x = (n - 1) as f64 * p;
        let k = x.floor() as usize;
        let f = x - k as f64;
        if k + 1 < n { xs[k] + f * (xs[k + 1] - xs[k]) } else { xs[k] }
    };
    let median = at(0.5);
    let mean = xs.iter().sum::<f64>() / n as f64;
    let sd = (xs.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / n as f64).sqrt();
    Some((median, ((at(0.8) - at(0.2)) / 1.684).max(sd * 0.8).max(1e-6)))
}

/// A season's standards: each position's rates, then its profiles.
#[derive(Default)]
struct Year {
    rates: Vec<Vec<Option<(f64, f64)>>>,
    profiles: Vec<Option<(f64, f64)>>,
}

impl Year {
    fn new(cards: &[Card]) -> Year {
        let pool: Vec<&Card> = cards
            .iter()
            .filter(|c| matches!(c.division, Division::FBS | Division::FCS) && c.pos != Position::LS && c.enough())
            .collect();
        let mut y = Year { rates: vec![Vec::new(); POSITION_COUNT], profiles: vec![None; POSITION_COUNT] };
        for pos in Position::ALL {
            let here: Vec<&&Card> = pool.iter().filter(|c| c.pos == pos).collect();
            y.rates[pos.index()] = role(pos)
                .iter()
                .map(|r| {
                    center(
                        here.iter()
                            .filter(|c| c.val(r.den) >= r.prior * 0.45)
                            .map(|c| c.val(r.num) / c.val(r.den))
                            .collect(),
                    )
                })
                .collect();
        }
        for pos in Position::ALL {
            let scores = pool.iter().filter(|c| c.pos == pos).filter_map(|c| y.profile(c)).collect();
            y.profiles[pos.index()] = center(scores);
        }
        y
    }

    /// A season's profile: its rates, weighted.
    fn profile(&self, c: &Card) -> Option<f64> {
        let rates = role(c.pos);
        let scales = self.rates.get(c.pos.index())?;
        let mut terms: Vec<(f64, f64)> = Vec::new();
        for (r, scale) in rates.iter().zip(scales) {
            let n = c.val(r.den);
            let Some((mid, sd)) = *scale else { continue };
            if n <= 0.0 {
                continue;
            }
            // Observed counts, shrunk toward the position's middle on little
            // work: smooth tails, no production cutoff.
            let z = (c.val(r.num) / n - mid) / sd;
            let strength = n / (n + r.prior);
            terms.push((r.weight, 1.65 * (z / 1.65).same_asinh() * strength));
        }
        let total: f64 = terms.iter().map(|t| t.0.abs()).sum();
        if total == 0.0 {
            return None;
        }
        Some(terms.iter().map(|t| t.0 * t.1).sum::<f64>() / total)
    }

    /// A season's production score on the board's scale, before his size
    /// or any club's own view: what history compares.
    fn production(&self, c: &Card) -> Option<f64> {
        if c.pos == Position::LS {
            return None;
        }
        let score = self.profile(c)?;
        let (mid, sd) = self.profiles[c.pos.index()]?;
        Some(64.0 + signal(score, mid, sd) + volume(c) - level_cost(c.division))
    }
}

fn signal(score: f64, mid: f64, sd: f64) -> f64 {
    6.5 * 1.9 * ((score - mid) / (1.9 * sd)).same_asinh()
}

fn volume(c: &Card) -> f64 {
    1.8 * cap((c.work().max(1.0) / (2.0 * min_work(c.pos))).same_log2(), 2.0)
}

/// One season read with its year's standards.
struct Read<'a> {
    card: &'a Card,
    year: &'a Year,
}

impl Read<'_> {
    fn production(&self) -> Option<f64> {
        self.year.production(self.card)
    }
    fn good(&self) -> bool {
        let min = (min_work(self.card.pos) * 150.0 / 115.0).round();
        self.production().is_some_and(|q| q >= 67.0) && self.card.work() >= min
    }
}

/// The evidence for a draft: every man's last three college seasons and
/// each season's standards.
struct Evidence {
    years: [Year; 3],
    cards: HashMap<u32, [Option<Card>; 3]>,
}

/// A season's rows, from the book being written or from the stat book, in
/// id order: (id, card).
fn season_rows(w: &World, year: i32, keep: &dyn Fn(u32) -> bool, all: bool) -> Vec<(u32, Card)> {
    let open = w.college.as_ref().filter(|c| c.year == year && c.started && !c.book.is_empty());
    let mut out: Vec<(u32, Card)> = match open {
        Some(cs) => {
            let mut ids: Vec<u32> =
                cs.book.iter().filter(|(_, l)| l.games > 0 && l.pos.is_some()).map(|x| x.0).collect();
            ids.sort_unstable();
            ids.into_iter()
                .filter(|&id| all || keep(id))
                .map(|id| {
                    let l = &cs.book[&id];
                    let card = Card {
                        year,
                        pos: l.pos.unwrap(),
                        division: w.programs[l.program].division,
                        games: f64::from(l.games),
                        stats: Box::new(from_line(&l.line)),
                    };
                    (id, card)
                })
                .collect()
        }
        None => w
            .stats
            .year(year)
            .iter()
            .filter(|r| r.games > 0 && (all || keep(r.id)))
            .map(|r| {
                let mut s = [0f32; STAT_COUNT];
                for (k, v) in s.iter_mut().enumerate() {
                    *v = r.s.get(k);
                }
                (r.id, Card { year, pos: r.pos, division: r.division, games: f64::from(r.games), stats: Box::new(s) })
            })
            .collect(),
    };
    // A man with two rows in one season keeps the bigger workload.
    out.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.work().same_cmp(&a.1.work())));
    out.dedup_by_key(|x| x.0);
    out
}

impl Evidence {
    /// The evidence for the draft of `draft_year` about the men `ids`.
    fn new(w: &World, draft_year: i32, ids: &[u32]) -> Evidence {
        let want: HashSet<u32> = ids.iter().copied().collect();
        let keep = |id: u32| want.contains(&id);
        let mut cards: HashMap<u32, [Option<Card>; 3]> = HashMap::new();
        let mut years: [Year; 3] = Default::default();
        for k in 0..3 {
            let year = draft_year - 1 - k as i32;
            // The standards need everybody's season; only the men asked
            // about keep their cards.
            let rows = season_rows(w, year, &keep, true);
            let cs: Vec<Card> = rows.iter().map(|r| r.1.clone()).collect();
            years[k] = Year::new(&cs);
            for (id, card) in rows {
                if want.contains(&id) {
                    cards.entry(id).or_default()[k] = Some(card);
                }
            }
        }
        Evidence { years, cards }
    }
}

/// How many strong seasons each of the men `people` (places in the people
/// list) had before his last one, for a close minicamp call: a season at 67
/// or better on the record with a full workload (Codex's history count).
pub fn strong_seasons(w: &World, draft_year: i32, people: &[usize]) -> HashMap<usize, u8> {
    let ids: Vec<u32> = people.iter().map(|&i| w.people[i].player.id).collect();
    let ev = Evidence::new(w, draft_year, &ids);
    people
        .iter()
        .filter_map(|&i| {
            let cards = ev.cards.get(&w.people[i].player.id)?;
            let n = (1..3)
                .filter(|&k| cards[k].as_ref().is_some_and(|card| Read { card, year: &ev.years[k] }.good()))
                .count() as u8;
            (n > 0).then_some((i, n))
        })
        .collect()
}

/// The public record's red flags: suspensions and dismissals, as the
/// game's December read counts them (`career::PIPELINE.red_flag_discount`).
pub fn red_flags(p: &super::Person) -> f64 {
    use crate::career::PIPELINE;
    p.player
        .history
        .iter()
        .map(|s| {
            if s.events.has(crate::player::DevelopmentEvent::Dismissed) {
                PIPELINE.red_flag_discount.dismissed
            } else if s.events.has(crate::player::DevelopmentEvent::Suspended) {
                PIPELINE.red_flag_discount.suspended
            } else {
                0.0
            }
        })
        .sum()
}

/// The draft's spring snapshot for the observed draft: each club's camp
/// when the draft opened and how well it is set at quarterback, so a pick
/// is counted once whatever night it joins the roster.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Opening {
    pub plans: Vec<super::pro::camp_jobs::CampPlan>,
    pub coverage: Vec<u8>,
    /// The middle net yards a punt among last season's punters with 30
    /// punts or more (0 when none punted).
    #[serde(default)]
    pub punt_mid: f64,
}

impl Opening {
    pub fn new(w: &World) -> Opening {
        let n = w.nfl.len();
        let last = w.year - 1;
        let mut nets: Vec<f64> = w
            .people
            .iter()
            .filter(|p| p.player.position == crate::positions::Position::P)
            .filter_map(|p| p.pro.as_ref()?.seasons.iter().find(|s| s.year == last))
            .filter(|s| s.stats.punts >= 30)
            .map(|s| s.stats.punt_net / f64::from(s.stats.punts))
            .collect();
        nets.sort_by(f64::same_cmp);
        Opening {
            plans: (0..n).map(|t| super::pro::camp_jobs::CampPlan::new(w, t)).collect(),
            coverage: (0..n).map(|t| super::pro::camp_jobs::qb_coverage(w, t)).collect(),
            punt_mid: nets.get(nets.len() / 2).copied().unwrap_or(0.0),
        }
    }

    /// Whether a club's kicker or punter shows on his public numbers as
    /// below the league's middle man: a kicker's makes over the league's
    /// rate at each distance (`kicks::read`), a punter's net a punt last
    /// season against `punt_mid`. A man the league hasn't seen, and a long
    /// snapper (no public numbers), reads as not shown either way.
    pub fn shows_below(&self, w: &World, i: usize) -> Option<bool> {
        use crate::positions::Position;
        let p = &w.people[i];
        match p.player.position {
            Position::K => {
                let r = super::pro::kicks::read(w, i);
                (r != 0.0).then_some(r < 0.0)
            }
            Position::P => {
                let s = p.pro.as_ref()?.seasons.iter().find(|s| s.year == w.year - 1 && s.stats.punts >= 30)?;
                (self.punt_mid > 0.0).then(|| s.stats.punt_net / f64::from(s.stats.punts) < self.punt_mid)
            }
            _ => None,
        }
    }
}

/// The cost of a third quarterback: with two already held, from nothing at
/// pick 1 to 3 points by pick 7 in rounds 1-2, 3.5 later (d74).
pub fn qb_depth_cost(held: usize, pick: u32, round: u32) -> f64 {
    if held < 2 {
        return 0.0;
    }
    let step = if round <= 2 { 3.0 } else { 3.5 };
    step * ((pick as f64 - 1.0) / 6.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_reads_the_middle_and_a_robust_spread() {
        let xs: Vec<f64> = (0..101).map(|x| x as f64).collect();
        let (m, sd) = center(xs).unwrap();
        assert!((m - 50.0).abs() < 1e-9);
        assert!((sd - (80.0 - 20.0) / 1.684).abs() < 1e-9);
        assert!(center(vec![1.0; 20]).is_none());
        assert!(center(vec![1.0, 2.0]).is_none());
    }

    #[test]
    fn a_third_quarterback_costs_more_the_later_he_comes() {
        assert_eq!(qb_depth_cost(1, 30, 1), 0.0);
        assert!((qb_depth_cost(2, 7, 1) - 3.0).abs() < 1e-12);
        assert!((qb_depth_cost(3, 200, 5) - 3.5).abs() < 1e-12);
    }
}
