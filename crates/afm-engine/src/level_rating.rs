//! A level rating says how good a player is against everyone he could line up
//! with or against, on a 1-99 scale. The pro game uses the absolute rating
//! itself; high school and college get this translation so that a 60-rated
//! junior reads as the force he is against high school opponents.
//!
//! - High school: compared with every high schooler of the same age, like a
//!   national recruiting ranking.
//! - College: compared with every FBS player of any age, like EA Sports College
//!   Football. FCS and small-college players are put on the same FBS scale
//!   after the same discount NFL scouts give their tape.
//!
//! Positions mature at different ages: at 17 the best quarterbacks and
//! linemen rate lower than the best running backs and corners, though they are
//! just as far ahead of their peers. So a player is first placed against his
//! own position (see `PositionAligner`) and then ranked nationally, the way EA
//! Sports College Football's top 100 spans every position.
//!
//! The scale is anchored to national ranks, using how rare top ratings are in
//! EA College Football (about 11,000 players a season): 90+ is roughly the top
//! 100 (an All-American; for high schoolers, an All-American Bowl player), 95+
//! the top 8, and only a player about 5 points clear of the No. 2 reaches 99.
//! EA rated nobody 99 at launch in College Football 25 or 26, and one player in 27.
//!
//! In the world the anchors are pooled over the last five seasons
//! (`SCALE_SEASONS`, `pooled_level_scale`), so a loaded year shows more
//! 90s and a thin one fewer, instead of every year being squeezed into the
//! same counts (Cain, 2026-10-24). The label never feeds growth.

use crate::player::Level;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::round_half_up;
use crate::same::Same;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct LevelScale {
    /// (overall, level rating) points, ascending in overall.
    pub points: Vec<(f64, f64)>,
}

/// Rating points per overall point above the No. 2 player in the pool.
const ABOVE_TOP_SLOPE: f64 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Pool {
    College,
    HS,
}

struct Anchors {
    /// Quantile from the bottom, and the rating there.
    quantile: [(f64, f64); 2],
    /// Rank from the top in a reference-sized pool, and the rating there.
    rank: [(f64, f64); 4],
}

fn anchors(pool: Pool) -> Anchors {
    match pool {
        Pool::College => Anchors {
            quantile: [(0.01, 55.0), (0.5, 72.0)],
            rank: [(700.0, 85.0), (100.0, 90.0), (8.0, 95.0), (2.0, 96.5)],
        },
        Pool::HS => Anchors {
            quantile: [(0.01, 5.0), (0.5, 50.0)],
            rank: [(2000.0, 80.0), (100.0, 90.0), (8.0, 95.0), (2.0, 96.5)],
        },
    }
}

/// The anchors of a pool in words, bottom first, for the badge's hover
/// (minor bug 56): "Bottom 1%" 55, "The middle" 72, "No. 700" 85 and so on,
/// read from `anchors`, never typed twice.
pub fn marks(pool: Pool) -> Vec<(String, f64)> {
    let a = anchors(pool);
    let mut v: Vec<(String, f64)> = a
        .quantile
        .iter()
        .map(|&(q, r)| (if q >= 0.5 { "The middle".to_string() } else { format!("Bottom {:.0}%", q * 100.0) }, r))
        .collect();
    v.extend(a.rank.iter().map(|&(rank, r)| (format!("No. {}", thousands(rank as u64)), r)));
    v
}

fn thousands(n: u64) -> String {
    crate::numbers::num(n as i64)
}

/// One group's anchors over its last `SCALE_SEASONS` seasons, oldest first,
/// at the start and at the end of each season.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ScaleHistory {
    pub group: LevelGroup,
    pub start: Vec<SeasonAnchors>,
    pub end: Vec<SeasonAnchors>,
    /// The newest season's end-of-year position aligner, so a staff's read
    /// can be placed on the same scale (minor bug 49). Empty on an older file.
    #[serde(default)]
    pub align: Option<PositionAligner>,
}

impl ScaleHistory {
    /// Add a season, dropping the oldest past `SCALE_SEASONS`.
    pub fn push(&mut self, start: SeasonAnchors, end: SeasonAnchors) {
        for (seasons, a) in [(&mut self.start, start), (&mut self.end, end)] {
            seasons.push(a);
            if seasons.len() > SCALE_SEASONS {
                seasons.remove(0);
            }
        }
    }
}

/// Group a season is rated in: high schoolers by age, every college player together, pros not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum LevelGroup {
    HS(u32),
    College,
}

pub fn level_group(level: Level, age: u32) -> Option<LevelGroup> {
    match level {
        Level::NFL => None,
        Level::HS => Some(LevelGroup::HS(age)),
        _ => Some(LevelGroup::College),
    }
}

/// Who a group's level rating ranks him among (sanity check O3): his class
/// at high school ("seniors"), every FBS player in college (FCS and small
/// colleges are read on the FBS scale).
pub fn among(group: LevelGroup) -> &'static str {
    match group {
        LevelGroup::HS(..=14) => "freshmen",
        LevelGroup::HS(15) => "sophomores",
        LevelGroup::HS(16) => "juniors",
        LevelGroup::HS(_) => "seniors",
        LevelGroup::College => "FBS players",
    }
}

/// A level rating with where it stands (sanity check O3): "89 among
/// seniors", "73 among FBS players". The number is his place on his
/// group's 1-99 scale, not his overall, so it never goes out without its
/// words: the screens and the hover take both from here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub rating: u8,
    pub group: LevelGroup,
}

impl Standing {
    /// The words that go with the number: "among seniors".
    pub fn words(&self) -> String {
        format!("among {}", among(self.group))
    }
}

impl std::fmt::Display for Standing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.rating, self.words())
    }
}

/// Whether a season sets the scale for its group (only FBS seasons set the college scale).
pub fn sets_level_scale(level: Level) -> bool {
    matches!(level, Level::HS | Level::FBS)
}

/// Seasons a group's scale is pooled over in the world (Cain, 2026-10-24).
pub const SCALE_SEASONS: usize = 5;

/// One season's anchors for a group: (overall at the anchor, rating there),
/// always in the same order, empty when nobody set the scale.
pub type SeasonAnchors = Vec<(f64, f64)>;

/// Build the scale for one group from the overalls that set it. The top ranks
/// are national counts (the top 100 is the top 100 however big the pool is),
/// so they are only scaled when the simulated class is smaller than a real one.
pub fn build_level_scale(overalls: &[f64], pool: Pool, class_share: f64) -> LevelScale {
    scale_from(season_anchors(overalls, pool, class_share))
}

/// One season's anchors, before they are pooled or turned into a scale.
pub fn season_anchors(overalls: &[f64], pool: Pool, class_share: f64) -> SeasonAnchors {
    let mut s = overalls.to_vec();
    s.sort_unstable_by(|a, b| b.same_cmp(a));
    let n = s.len();
    if n == 0 {
        return Vec::new();
    }
    let a = anchors(pool);
    let mut points: Vec<(f64, f64)> = Vec::with_capacity(6);
    for (q, rating) in a.quantile {
        points.push((s[(n - 1).min((n as f64 * (1.0 - q)).floor() as usize)], rating));
    }
    for (rank, rating) in a.rank {
        let k = (round_half_up(rank * class_share).max(1.0) as usize) - 1;
        points.push((s[(n - 1).min(k)], rating));
    }
    points
}

/// The scale from several seasons' anchors: each anchor sits at the average
/// overall it had over those seasons, so the No. 100 is about the No. 100 of
/// a typical recent year and a strong year's best rate above the usual
/// counts. Seasons without anchors are left out.
pub fn pooled_level_scale(seasons: &[SeasonAnchors]) -> LevelScale {
    let used: Vec<&SeasonAnchors> = seasons.iter().filter(|a| !a.is_empty()).collect();
    let Some(first) = used.first() else { return LevelScale::default() };
    let n = used.len() as f64;
    let points = (0..first.len()).map(|i| (used.iter().map(|a| a[i].0).sum::<f64>() / n, first[i].1)).collect();
    scale_from(points)
}

fn scale_from(mut points: SeasonAnchors) -> LevelScale {
    if points.is_empty() {
        return LevelScale::default();
    }
    points.sort_by(|a, b| a.0.same_cmp(&b.0).then(a.1.same_cmp(&b.1)));
    // Keep the curve strictly increasing in overall: in a tiny pool two anchors can share a value.
    let mut clean: Vec<(f64, f64)> = Vec::with_capacity(points.len());
    for p in points {
        match clean.last_mut() {
            Some(last) if p.0 <= last.0 => last.1 = last.1.max(p.1),
            _ => clean.push(p),
        }
    }
    LevelScale { points: clean }
}

/// Maps an overall at one position onto the all-position scale of the same
/// group, so that the same standing among his position's peers gives the same
/// value: each position's median and 99th percentile line up with the pool's.
/// Positions with too few players to measure are left as they are.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PositionAligner {
    maps: [Option<(f64, f64)>; POSITION_COUNT],
    all_mid: f64,
    /// A draft board's positions (`by_demand`), and its kickers, punters and
    /// long snappers (`for_draft`); empty elsewhere.
    #[serde(default)]
    ladders: Vec<Ladder>,
    /// (ladder grade, board grade), best first: a draft board spreads its men
    /// as the class itself does (`by_demand`); empty elsewhere.
    #[serde(default)]
    spread: Vec<(f64, f64)>,
}

/// A position on a draft board: a man's grade read off his place in his
/// position's class.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Ladder {
    position: Position,
    /// (class grade, draft grade), best first.
    rungs: Vec<(f64, f64)>,
    /// How the grade moves past the rungs.
    slope: f64,
    /// The most any read of one is worth.
    cap: f64,
}

impl Ladder {
    fn read(&self, x: f64) -> f64 {
        climb(&self.rungs, self.slope, x).min(self.cap)
    }
}

/// A read of `x` on rungs from best to worst: between two rungs it falls
/// between their grades; past either end it moves at the slope.
fn climb(r: &[(f64, f64)], slope: f64, x: f64) -> f64 {
    let (first, last) = (r[0], r[r.len() - 1]);
    if x >= first.0 {
        return first.1 + (x - first.0) * slope;
    }
    r.windows(2)
        .find(|w| x >= w[1].0)
        .map(|w| {
            let ((hi, ghi), (lo, glo)) = (w[0], w[1]);
            if hi - lo < 1e-9 { ghi } else { glo + (ghi - glo) * (x - lo) / (hi - lo) }
        })
        .unwrap_or(last.1 + (x - last.0) * slope)
}

impl PositionAligner {
    pub fn new(samples: &[(Position, f64)]) -> Self {
        let all: Vec<f64> = samples.iter().map(|s| s.1).collect();
        let mut by_position: [Vec<f64>; POSITION_COUNT] = Default::default();
        for &(pos, x) in samples {
            by_position[pos.index()].push(x);
        }
        let (all_mid, all_high) = quantiles(all);
        let mut maps = [None; POSITION_COUNT];
        for (i, xs) in by_position.into_iter().enumerate() {
            if xs.len() < 30 {
                continue;
            }
            let (mid, high) = quantiles(xs);
            if high - mid < 0.5 {
                continue;
            }
            maps[i] = Some((mid, (all_high - all_mid) / (high - mid)));
        }
        PositionAligner { maps, all_mid, ladders: Vec::new(), spread: Vec::new() }
    }

    /// A draft class on one scale, each position at the depth the league's
    /// openings reach (`league::demand`, a share per position). Clubs draft to
    /// fill places, so a man is worth what the job he can win is: with 10% of
    /// the openings at linebacker and 6% at tackle, the tenth linebacker and
    /// the sixth tackle stand level. Real drafts follow the openings more than
    /// the class: a position group's picks swing from year to year by half to
    /// four fifths of what chance alone would give
    /// (`data/real-world/draft_demand.json`, `draft_year_sd`). Each
    /// position climbs a ladder of three rungs (`DEPTHS`), from its few best to
    /// the last man the `picks` reach, set at the whole class's grades at the
    /// same depths; a man past either end moves at the ladder's own slope. A
    /// position with too few men to reach that far keeps `new`'s line.
    /// The ladders set the order; the board's best then stand as far apart as
    /// the class's best (`spread`). The ladders' straight top left them
    /// closer together, so a club's own opinion moved men further than real
    /// clubs' do.
    pub fn by_demand(samples: &[(Position, f64)], demand: &[f64; POSITION_COUNT], picks: usize) -> Self {
        /// The rungs, as shares of the picks (proposed, not confirmed).
        const DEPTHS: [f64; 3] = [0.12, 0.35, 1.0];
        /// The fewest men a ladder reaches down to, so a small world's few
        /// picks don't set a position's scale on two men.
        const REACH: f64 = 8.0;
        let mut a = Self::new(samples);
        let sorted = |keep: &dyn Fn(Position) -> bool| {
            let mut v: Vec<f64> = samples.iter().filter(|s| keep(s.0)).map(|s| s.1).collect();
            v.sort_unstable_by(|x, y| y.same_cmp(x));
            v
        };
        let all = sorted(&|p| !p.is_specialist());
        // The grade at a depth (1 is the best man), between two men by share.
        let at = |v: &[f64], depth: f64| {
            let d = (depth - 1.0).clamp(0.0, (v.len() - 1) as f64);
            let (k, part) = (d.floor() as usize, d.fract());
            v[k] + part * (v[(k + 1).min(v.len() - 1)] - v[k])
        };
        for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
            let his = sorted(&|p| p == pos);
            let share = demand[pos.index()];
            let reach = (share * picks as f64).max(REACH);
            if share <= 0.0 || (his.len() as f64) < reach {
                continue;
            }
            let rungs: Vec<(f64, f64)> = DEPTHS
                .into_iter()
                .map(|d| (d * reach).max(1.0))
                .map(|rank| (at(&his, rank), at(&all, rank / share)))
                .collect();
            let (first, last) = (rungs[0], rungs[rungs.len() - 1]);
            if first.0 - last.0 < 0.5 {
                continue;
            }
            let slope = (first.1 - last.1) / (first.0 - last.0);
            a.ladders.push(Ladder { position: pos, rungs, slope, cap: f64::MAX });
        }
        if !a.ladders.is_empty() {
            let mut board: Vec<f64> =
                samples.iter().filter(|s| !s.0.is_specialist()).map(|&(p, x)| a.align(p, x)).collect();
            board.sort_unstable_by(|x, y| y.same_cmp(x));
            let ranks = std::iter::successors(Some(1), |r| Some(r * 2)).take_while(|&r| r < picks).chain([picks]);
            a.spread = ranks.map(|r| (at(&board, r as f64), at(&all, r as f64))).collect();
        }
        a
    }

    /// The draft board's scale: aligned like `by_demand`, but a kicker, punter or
    /// long snapper is worth the pick clubs take him at, not his standing
    /// among his own. Lining up every position's best put the best punter
    /// in the top 20. Each specialist position is read off its own class in
    /// order instead: its best at the class's grade at 45% of the draft's
    /// `slots` (kickers), 50% (punters) or 70% (long snappers), each next
    /// one a quarter of the draft lower, the rest past the draft (Claude's
    /// pick, logged). A read between two of his class falls between their
    /// grades, so one great kicker doesn't push the rest out of the draft;
    /// a read above the class's best rises at the position's usual slope to
    /// at most the grade at 18% of the draft (kickers), 27% (punters) or 70%
    /// (long snappers). Clubs then take them a round or two later than that,
    /// only with a need: about two kickers and two punters a draft, as real
    /// clubs do (2000-2025: one kicker in round one, no punter before pick
    /// 70).
    pub fn for_draft(samples: &[(Position, f64)], slots: usize, demand: &[f64; POSITION_COUNT], picks: usize) -> Self {
        let mut a = Self::by_demand(samples, demand, picks);
        let mut all: Vec<f64> = samples.iter().filter(|s| !s.0.is_specialist()).map(|&(p, x)| a.align(p, x)).collect();
        all.sort_unstable_by(|x, y| y.same_cmp(x));
        if all.is_empty() {
            return a;
        }
        let at = |share: f64| all[((slots as f64 * share).round() as usize).clamp(1, all.len()) - 1];
        for (pos, first, rungs, cap) in
            [(Position::K, 0.45, 4, 0.18), (Position::P, 0.50, 4, 0.27), (Position::LS, 0.70, 2, 0.70)]
        {
            let mut raw: Vec<f64> = samples.iter().filter(|s| s.0 == pos).map(|s| s.1).collect();
            if raw.is_empty() {
                continue;
            }
            raw.sort_unstable_by(|x, y| y.same_cmp(x));
            let slope = a.maps[pos.index()].map_or(1.0, |m| m.1);
            let rungs = raw.iter().take(rungs).enumerate().map(|(k, &x)| (x, at(first + 0.25 * k as f64))).collect();
            a.ladders.push(Ladder { position: pos, rungs, slope, cap: at(cap) });
        }
        a
    }

    #[inline]
    pub fn align(&self, position: Position, overall: f64) -> f64 {
        let g = match self.ladders.iter().find(|l| l.position == position) {
            Some(l) => l.read(overall),
            None => match self.maps[position.index()] {
                Some((mid, slope)) => self.all_mid + (overall - mid) * slope,
                None => overall,
            },
        };
        if self.spread.is_empty() || position.is_specialist() { g } else { climb(&self.spread, 1.0, g) }
    }
}

/// Median and 99th percentile.
fn quantiles(mut xs: Vec<f64>) -> (f64, f64) {
    if xs.is_empty() {
        return (0.0, 0.0);
    }
    xs.sort_unstable_by(f64::same_cmp);
    let at = |q: f64| xs[(xs.len() - 1).min((q * (xs.len() - 1) as f64).floor() as usize)];
    (at(0.5), at(0.99))
}

pub fn level_rating(overall: f64, level: Level, scale: Option<&LevelScale>) -> u8 {
    let scale = match scale {
        Some(s) if level != Level::NFL && !s.points.is_empty() => s,
        _ => return clamp_rating(overall),
    };
    let pts = &scale.points;
    let top = pts[pts.len() - 1];
    if overall >= top.0 {
        return clamp_rating(top.1 + ABOVE_TOP_SLOPE * (overall - top.0));
    }
    let bottom = pts[0];
    if overall <= bottom.0 {
        let slope = pts.get(1).map_or(1.0, |next| (next.1 - bottom.1) / (next.0 - bottom.0));
        return clamp_rating(bottom.1 - slope * (bottom.0 - overall));
    }
    for i in 1..pts.len() {
        let (x1, y1) = pts[i];
        if overall <= x1 {
            let (x0, y0) = pts[i - 1];
            return clamp_rating(y0 + ((overall - x0) / (x1 - x0)) * (y1 - y0));
        }
    }
    clamp_rating(top.1)
}

fn clamp_rating(x: f64) -> u8 {
    round_half_up(x).clamp(1.0, 99.0) as u8
}
