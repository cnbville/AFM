//! Section 3, topic 8: the career stats record. Every college season of
//! every player at every division is kept forever as one line (8.6), built
//! from his game lines and tagged with his level, program and schedule
//! strength (8.4). On top of it: percentiles among his peers, each season's
//! norms for the era view, record books per division and conference with
//! streaks, the College Football Hall of Fame, coach buzz from unit stats
//! (world item 5) and the hidden-gem footprint flags (world item 9).
//!
//! High school games still run on the stand-in, which keeps no player
//! stats, so high school seasons are not in the book yet.

use crate::same::Same;
use std::collections::HashMap;

use super::data::Division;
use super::idmap::IdMap;
use super::{Stage, World};
use crate::calendar::{Event, Kind, Level as CalLevel, Loudness};
use crate::game::stats::StatLine;
use crate::positions::Position;
use crate::rng::clamp;

macro_rules! stats {
    ($($name:ident),* $(,)?) => {
        /// The numbers kept for every season: the classic box score and the
        /// advanced stats the percentiles, footprints and records read.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub enum Stat { $($name),* }
        impl Stat {
            pub const ALL: &'static [Stat] = &[$(Stat::$name),*];
            pub fn key(self) -> &'static str {
                match self { $(Stat::$name => stringify!($name)),* }
            }
        }
    };
}

stats!(
    SnapsOff,
    SnapsDef,
    SnapsSt,
    Att,
    Cmp,
    PassYds,
    PassTd,
    Int,
    Sacked,
    Dropbacks,
    Pressured,
    AirYds,
    XCmp,
    PassEpa,
    BigTime,
    TurnoverWorthy,
    Rush,
    RushYds,
    RushTd,
    RushLong,
    Yaco,
    ForcedMissed,
    ExplosiveRuns,
    RushSuccess,
    FumblesLost,
    Targets,
    Rec,
    RecYds,
    RecTd,
    RecLong,
    Drops,
    Yac,
    SepSum,
    Routes,
    PbSnaps,
    PressuresAllowed,
    SacksAllowed,
    RbSnaps,
    RbWins,
    RushSnaps,
    RushWins,
    Sacks,
    Pressures,
    Tackles,
    Tfl,
    Stops,
    Missed,
    ForcedFumbles,
    CovSnaps,
    TgtAllowed,
    YdsAllowed,
    Ints,
    Pbus,
    FgAtt,
    FgMade,
    Fg50Made,
    FgLong,
    XpMade,
    Punts,
    PuntNet,
    Returns,
    ReturnYds,
    ReturnTd,
    GradeSum,
    Graded,
    // The world reader (R1): the game line's kicking, pass rush and
    // time to throw numbers the book dropped before. New stats go last,
    // so older world files read their rows unchanged.
    XpAtt,
    FgAttU30,
    FgAtt30s,
    FgAtt40s,
    FgAtt50,
    FgMadeU30,
    FgMade30s,
    FgMade40s,
    Kickoffs,
    KickoffTb,
    PuntYds,
    PuntIn20,
    PuntTb,
    QbHits,
    Hurries,
    SpeedWins,
    PowerWins,
    FinesseWins,
    TttSum,
    // Lane NB1 (minor bug 183): a scramble's EPA, which EPA a dropback counts.
    ScrambleEpa,
    // The counts a money talk names (`negotiate::points`): every fumble,
    // lost or not, and the catches a defender gave up.
    Fumbles,
    CmpAllowed,
);

pub const STAT_COUNT: usize = Stat::ALL.len();

impl Stat {
    /// Whether the stat has fractions (yards, EPA, half sacks, sums), so a
    /// tally file keeps it in hundredths; every other is a count. A new
    /// stat with fractions goes here too.
    pub fn fraction(self) -> bool {
        use Stat::*;
        matches!(
            self,
            PassYds
                | AirYds
                | XCmp
                | PassEpa
                | RushYds
                | RushLong
                | Yaco
                | RecYds
                | RecLong
                | Yac
                | SepSum
                | SacksAllowed
                | Sacks
                | Tfl
                | YdsAllowed
                | FgLong
                | PuntNet
                | ReturnYds
                | GradeSum
                | PuntYds
                | TttSum
                | ScrambleEpa
        )
    }

    /// How a record book names it.
    pub fn name(self) -> &'static str {
        match self {
            Stat::PassYds => "passing yards",
            Stat::PassTd => "touchdown passes",
            Stat::RushYds => "rushing yards",
            Stat::RushTd => "rushing touchdowns",
            Stat::Rec => "receptions",
            Stat::RecYds => "receiving yards",
            Stat::RecTd => "touchdown catches",
            Stat::Tackles => "tackles",
            Stat::Sacks => "sacks",
            Stat::Ints => "interceptions",
            Stat::Tfl => "tackles for loss",
            Stat::FgMade => "field goals",
            Stat::ReturnTd => "return touchdowns",
            s => s.key(),
        }
    }
}

/// The stats with record books, single season and career.
pub const RECORD_STATS: [Stat; 13] = [
    Stat::PassYds,
    Stat::PassTd,
    Stat::RushYds,
    Stat::RushTd,
    Stat::Rec,
    Stat::RecYds,
    Stat::RecTd,
    Stat::Tackles,
    Stat::Sacks,
    Stat::Ints,
    Stat::Tfl,
    Stat::FgMade,
    Stat::ReturnTd,
];

/// A season's numbers from his summed game lines.
pub fn from_line(l: &StatLine) -> [f32; STAT_COUNT] {
    use Stat::*;
    let mut s = [0f32; STAT_COUNT];
    let mut set = |k: Stat, v: f64| s[k as usize] = v as f32;
    set(SnapsOff, l.snaps_off as f64);
    set(SnapsDef, l.snaps_def as f64);
    set(SnapsSt, l.snaps_st as f64);
    set(Att, l.att as f64);
    set(Cmp, l.cmp as f64);
    set(PassYds, l.pass_yds);
    set(PassTd, l.pass_td as f64);
    set(Int, l.int as f64);
    set(Sacked, l.sacked as f64);
    set(Dropbacks, l.dropbacks as f64);
    set(Pressured, l.pressured as f64);
    set(AirYds, l.air_yds_att);
    set(XCmp, l.x_cmp);
    set(PassEpa, l.pass_epa);
    set(BigTime, l.big_time as f64);
    set(TurnoverWorthy, l.turnover_worthy as f64);
    set(Rush, l.rush as f64);
    set(RushYds, l.rush_yds);
    set(RushTd, l.rush_td as f64);
    set(RushLong, l.rush_long);
    set(Yaco, l.yaco);
    set(ForcedMissed, l.forced_missed as f64);
    set(ExplosiveRuns, l.explosive_runs as f64);
    set(RushSuccess, l.rush_success as f64);
    set(FumblesLost, l.fumbles_lost as f64);
    set(Targets, l.targets as f64);
    set(Rec, l.rec as f64);
    set(RecYds, l.rec_yds);
    set(RecTd, l.rec_td as f64);
    set(RecLong, l.rec_long);
    set(Drops, l.drops as f64);
    set(Yac, l.yac);
    set(SepSum, l.sep_sum);
    set(Routes, l.routes as f64);
    set(PbSnaps, l.pb_snaps as f64);
    set(PressuresAllowed, l.pressures_allowed as f64);
    set(SacksAllowed, l.sacks_allowed);
    set(RbSnaps, l.rb_snaps as f64);
    set(RbWins, l.rb_wins as f64);
    set(RushSnaps, l.rush_snaps as f64);
    set(RushWins, l.rush_wins as f64);
    set(Sacks, l.sacks);
    set(Pressures, l.pressures as f64);
    set(Tackles, (l.tackles + l.assists) as f64);
    set(Tfl, l.tfl);
    set(Stops, l.stops as f64);
    set(Missed, l.missed as f64);
    set(ForcedFumbles, l.forced_fumbles as f64);
    set(CovSnaps, l.cov_snaps as f64);
    set(TgtAllowed, l.tgt_allowed as f64);
    set(YdsAllowed, l.yds_allowed);
    set(Ints, l.ints as f64);
    set(Pbus, l.pbus as f64);
    set(FgAtt, l.fg_att.iter().sum::<u32>() as f64);
    set(FgMade, l.fg_made.iter().sum::<u32>() as f64);
    set(Fg50Made, l.fg_made[3] as f64);
    set(FgLong, l.fg_long);
    set(XpMade, l.xp_made as f64);
    set(Punts, l.punts as f64);
    set(PuntNet, l.punt_net);
    set(Returns, (l.kr + l.pr) as f64);
    set(ReturnYds, l.kr_yds + l.pr_yds);
    set(ReturnTd, (l.kr_td + l.pr_td) as f64);
    set(GradeSum, l.grade_sum);
    set(Graded, l.graded as f64);
    set(XpAtt, l.xp_att as f64);
    for (k, (a, m)) in [(FgAttU30, FgMadeU30), (FgAtt30s, FgMade30s), (FgAtt40s, FgMade40s)].into_iter().enumerate() {
        set(a, l.fg_att[k] as f64);
        set(m, l.fg_made[k] as f64);
    }
    set(FgAtt50, l.fg_att[3] as f64);
    set(Kickoffs, l.kickoffs as f64);
    set(KickoffTb, l.ko_tb as f64);
    set(PuntYds, l.punt_yds);
    set(PuntIn20, l.punt_in20 as f64);
    set(PuntTb, l.punt_tb as f64);
    set(QbHits, l.qb_hits as f64);
    set(Hurries, l.hurries as f64);
    set(SpeedWins, l.speed_wins as f64);
    set(PowerWins, l.power_wins as f64);
    set(FinesseWins, l.finesse_wins as f64);
    set(TttSum, l.ttt);
    set(ScrambleEpa, l.scramble_epa);
    set(Fumbles, l.fumbles as f64);
    set(CmpAllowed, l.cmp_allowed as f64);
    s
}

/// A kept season's numbers as a game line again (`from_line` the other way),
/// for a reader that works on lines. Tackles hold the assists too and the
/// returns are all kickoffs', as the row keeps only their sums; what no row
/// keeps reads zero.
pub fn to_line(s: &[f32; STAT_COUNT]) -> StatLine {
    use Stat::*;
    let f = |k: Stat| s[k as usize] as f64;
    let n = |k: Stat| s[k as usize].round() as u32;
    StatLine {
        snaps_off: n(SnapsOff),
        snaps_def: n(SnapsDef),
        snaps_st: n(SnapsSt),
        att: n(Att),
        cmp: n(Cmp),
        pass_yds: f(PassYds),
        pass_td: n(PassTd),
        int: n(Int),
        sacked: n(Sacked),
        dropbacks: n(Dropbacks),
        pressured: n(Pressured),
        air_yds_att: f(AirYds),
        x_cmp: f(XCmp),
        pass_epa: f(PassEpa),
        big_time: n(BigTime),
        turnover_worthy: n(TurnoverWorthy),
        rush: n(Rush),
        rush_yds: f(RushYds),
        rush_td: n(RushTd),
        rush_long: f(RushLong),
        fumbles: n(Fumbles),
        fumbles_lost: n(FumblesLost),
        targets: n(Targets),
        rec: n(Rec),
        rec_yds: f(RecYds),
        rec_td: n(RecTd),
        rec_long: f(RecLong),
        drops: n(Drops),
        yac: f(Yac),
        routes: n(Routes),
        pb_snaps: n(PbSnaps),
        pressures_allowed: n(PressuresAllowed),
        sacks_allowed: f(SacksAllowed),
        rush_snaps: n(RushSnaps),
        sacks: f(Sacks),
        pressures: n(Pressures),
        tackles: n(Tackles),
        tfl: f(Tfl),
        stops: n(Stops),
        missed: n(Missed),
        forced_fumbles: n(ForcedFumbles),
        cov_snaps: n(CovSnaps),
        tgt_allowed: n(TgtAllowed),
        cmp_allowed: n(CmpAllowed),
        yds_allowed: f(YdsAllowed),
        ints: n(Ints),
        pbus: n(Pbus),
        fg_att: [n(FgAttU30), n(FgAtt30s), n(FgAtt40s), n(FgAtt50)],
        fg_made: [n(FgMadeU30), n(FgMade30s), n(FgMade40s), n(Fg50Made)],
        fg_long: f(FgLong),
        xp_att: n(XpAtt),
        xp_made: n(XpMade),
        punts: n(Punts),
        punt_net: f(PuntNet),
        kr: n(Returns),
        kr_yds: f(ReturnYds),
        kr_td: n(ReturnTd),
        grade_sum: f(GradeSum),
        graded: n(Graded),
        ..Default::default()
    }
}

/// One player's season at one program.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SeasonRecord {
    pub id: u32,
    pub year: i16,
    pub division: Division,
    /// His listed position that season.
    pub pos: Position,
    pub program: u16,
    pub games: u8,
    /// Hidden-gem footprint flags (bit k: `FOOTPRINT[k]` in the top 1% of
    /// his division and position; bit 15: a testing outlier).
    pub footprint: u16,
    /// His opponents' average strength against his division's average, in
    /// rating points: what the opponent-adjusted view reads.
    pub sos: f32,
    pub s: StatSet,
}

impl SeasonRecord {
    #[inline]
    pub fn get(&self, k: Stat) -> f64 {
        self.s.get(k as usize) as f64
    }
}

/// A season's numbers kept compactly (memory, final build lane 1): a
/// lineman's row has no passing or kicking numbers, so only the numbers
/// that aren't zero are stored, with a bit per stat saying which. Every
/// value reads back bit for bit (a -0.0 is kept), and the row is written
/// and read as the full list, so world files keep their shape. The
/// book holds over two million rows, each a full array before.
#[derive(Clone, Default)]
pub struct StatSet {
    mask: u128,
    v: Box<[f32]>,
}

const _: () = assert!(STAT_COUNT <= 128, "a StatSet keeps one bit per stat");

impl StatSet {
    #[inline]
    pub fn get(&self, k: usize) -> f32 {
        let bit = 1u128 << k;
        if self.mask & bit == 0 { 0.0 } else { self.v[(self.mask & (bit - 1)).count_ones() as usize] }
    }

    pub fn to_array(&self) -> [f32; STAT_COUNT] {
        std::array::from_fn(|k| self.get(k))
    }
}

impl From<[f32; STAT_COUNT]> for StatSet {
    fn from(a: [f32; STAT_COUNT]) -> Self {
        let mut mask = 0u128;
        let mut v = Vec::new();
        for (k, x) in a.iter().enumerate() {
            if x.same_bits() != 0 {
                mask |= 1 << k;
                v.push(*x);
            }
        }
        StatSet { mask, v: v.into_boxed_slice() }
    }
}

impl std::fmt::Debug for StatSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.to_array().fmt(f)
    }
}

impl serde::Serialize for StatSet {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serde_big_array::BigArray::serialize(&self.to_array(), s)
    }
}

impl<'de> serde::Deserialize<'de> for StatSet {
    /// A world file written before a stat was added has shorter rows: the
    /// missing stats read as zero.
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v: Vec<f32> = serde::Deserialize::deserialize(d)?;
        let mut a = [0f32; STAT_COUNT];
        for (x, y) in a.iter_mut().zip(v) {
            *x = y;
        }
        Ok(StatSet::from(a))
    }
}

/// The rates percentiles and footprints read, each with the volume that
/// makes a season count (proposed, not confirmed: about a third of a
/// starter's season at that job).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Metric {
    PasserRating,
    EpaPerDropback,
    Cpoe,
    YardsPerAttempt,
    YardsPerCarry,
    YacoPerCarry,
    ForcedMissedPerTouch,
    ExplosiveRunRate,
    YardsPerRouteRun,
    SeparationPerTarget,
    DropRate,
    PressureAllowedRate,
    RunBlockWinRate,
    PassRushWinRate,
    PressureRate,
    StopRate,
    MissedTackleRate,
    YardsPerCoverageSnap,
    BallsPlayedRate,
    FgPct,
    NetPunt,
    GradePerPlay,
}

impl Metric {
    pub fn name(self) -> &'static str {
        use Metric::*;
        match self {
            PasserRating => "passer rating",
            EpaPerDropback => "EPA per dropback",
            Cpoe => "completion % over expected",
            YardsPerAttempt => "yards per attempt",
            YardsPerCarry => "yards per carry",
            YacoPerCarry => "yards after contact per carry",
            ForcedMissedPerTouch => "missed tackles forced per touch",
            ExplosiveRunRate => "explosive run rate",
            YardsPerRouteRun => "yards per route run",
            SeparationPerTarget => "separation at the catch point",
            DropRate => "drop rate",
            PressureAllowedRate => "pressures allowed per pass block",
            RunBlockWinRate => "run block win rate",
            PassRushWinRate => "pass rush win rate",
            PressureRate => "pressure rate",
            StopRate => "run stops per snap",
            MissedTackleRate => "missed tackle rate",
            YardsPerCoverageSnap => "yards allowed per coverage snap",
            BallsPlayedRate => "passes defended per target",
            FgPct => "field goal %",
            NetPunt => "net punting average",
            GradePerPlay => "grade per play",
        }
    }

    pub fn higher_better(self) -> bool {
        !matches!(
            self,
            Metric::DropRate | Metric::PressureAllowedRate | Metric::MissedTackleRate | Metric::YardsPerCoverageSnap
        )
    }

    /// The season's value, or None when it is too small a sample.
    pub fn value(self, r: &SeasonRecord) -> Option<f64> {
        use Metric::*;
        use Stat as S;
        let g = |k: Stat| r.get(k);
        let rate = |num: f64, den: f64, min: f64| if den >= min { Some(num / den) } else { None };
        match self {
            PasserRating => {
                let a = g(S::Att);
                if a < 100.0 {
                    return None;
                }
                let c = |x: f64| x.clamp(0.0, 2.375);
                let p1 = c((g(S::Cmp) / a - 0.3) * 5.0);
                let p2 = c((g(S::PassYds) / a - 3.0) * 0.25);
                let p3 = c(g(S::PassTd) / a * 20.0);
                let p4 = c(2.375 - g(S::Int) / a * 25.0);
                Some((p1 + p2 + p3 + p4) / 6.0 * 100.0)
            }
            EpaPerDropback => rate(g(S::PassEpa), g(S::Dropbacks), 100.0),
            Cpoe => rate(g(S::Cmp) - g(S::XCmp), g(S::Att), 100.0),
            YardsPerAttempt => rate(g(S::PassYds), g(S::Att), 100.0),
            YardsPerCarry => rate(g(S::RushYds), g(S::Rush), 60.0),
            YacoPerCarry => rate(g(S::Yaco), g(S::Rush), 60.0),
            ForcedMissedPerTouch => rate(g(S::ForcedMissed), g(S::Rush) + g(S::Rec), 60.0),
            ExplosiveRunRate => rate(g(S::ExplosiveRuns), g(S::Rush), 60.0),
            YardsPerRouteRun => rate(g(S::RecYds), g(S::Routes), 150.0),
            // Summed on catches, so a catch's (lane NB4 fix).
            SeparationPerTarget => rate(g(S::SepSum), g(S::Rec), 30.0),
            DropRate => rate(g(S::Drops), g(S::Targets), 30.0),
            PressureAllowedRate => rate(g(S::PressuresAllowed), g(S::PbSnaps), 150.0),
            RunBlockWinRate => rate(g(S::RbWins), g(S::RbSnaps), 150.0),
            PassRushWinRate => rate(g(S::RushWins), g(S::RushSnaps), 120.0),
            PressureRate => rate(g(S::Pressures), g(S::RushSnaps), 120.0),
            StopRate => rate(g(S::Stops), g(S::SnapsDef), 250.0),
            MissedTackleRate => rate(g(S::Missed), g(S::Tackles) + g(S::Missed), 25.0),
            YardsPerCoverageSnap => rate(g(S::YdsAllowed), g(S::CovSnaps), 150.0),
            BallsPlayedRate => rate(g(S::Ints) + g(S::Pbus), g(S::TgtAllowed), 20.0),
            FgPct => rate(g(S::FgMade), g(S::FgAtt), 10.0),
            NetPunt => rate(g(S::PuntNet), g(S::Punts), 20.0),
            GradePerPlay => rate(g(S::GradeSum), g(S::Graded), 200.0),
        }
    }
}

/// The footprint metrics, by flag bit (world item 9: outliers relative to
/// level, such as yards after contact or separation).
pub const FOOTPRINT: [Metric; 15] = [
    Metric::EpaPerDropback,
    Metric::Cpoe,
    Metric::YacoPerCarry,
    Metric::ForcedMissedPerTouch,
    Metric::ExplosiveRunRate,
    Metric::SeparationPerTarget,
    Metric::YardsPerRouteRun,
    Metric::PressureAllowedRate,
    Metric::RunBlockWinRate,
    Metric::PassRushWinRate,
    Metric::PressureRate,
    Metric::StopRate,
    Metric::MissedTackleRate,
    Metric::YardsPerCoverageSnap,
    Metric::BallsPlayedRate,
];

/// The testing outlier's flag bit.
pub const TESTING: u16 = 1 << 15;

/// The footprint metrics a position is judged on.
pub fn footprint_metrics(pos: Position) -> &'static [Metric] {
    use Metric::*;
    use Position as P;
    match pos {
        P::QB => &[EpaPerDropback, Cpoe],
        P::RB => &[YacoPerCarry, ForcedMissedPerTouch, ExplosiveRunRate],
        P::WR | P::TE => &[SeparationPerTarget, YardsPerRouteRun],
        P::OT | P::IOL => &[PressureAllowedRate, RunBlockWinRate],
        P::EDGE | P::DT => &[PassRushWinRate, PressureRate],
        P::LB => &[StopRate, MissedTackleRate],
        P::CB | P::S => &[YardsPerCoverageSnap, BallsPlayedRate],
        _ => &[],
    }
}

/// The metrics a position's percentiles show first.
pub fn headline_metrics(pos: Position) -> &'static [Metric] {
    use Metric::*;
    use Position as P;
    match pos {
        P::QB => &[PasserRating, EpaPerDropback, Cpoe, YardsPerAttempt],
        P::RB => &[YardsPerCarry, YacoPerCarry, ForcedMissedPerTouch, ExplosiveRunRate],
        P::WR | P::TE => &[YardsPerRouteRun, SeparationPerTarget, DropRate],
        P::OT | P::IOL => &[PressureAllowedRate, RunBlockWinRate, GradePerPlay],
        P::EDGE | P::DT => &[PassRushWinRate, PressureRate, StopRate],
        P::LB => &[StopRate, MissedTackleRate, PressureRate],
        P::CB | P::S => &[YardsPerCoverageSnap, BallsPlayedRate, MissedTackleRate],
        P::K => &[FgPct],
        P::P => &[NetPunt],
        P::LS => &[GradePerPlay],
    }
}

/// Where a record book applies.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Scope {
    Division(Division),
    Conference(Division, String),
    /// A state's high schools: team records, and players' records from
    /// the seasons played on the match engine.
    State(usize),
    /// The NFL's own book (lane L20): the world's seasons, careers and
    /// games since its first season on the engine.
    Nfl,
}

/// Which list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Book {
    Season(usize),
    Career(usize),
    /// Consecutive games: 0 with a touchdown pass, 1 with 100 rushing
    /// yards, 2 with a catch.
    Streak(usize),
    /// A program's consecutive wins.
    WinStreak,
    /// Single game (lane L20, item 16), by `RECORD_STATS` index.
    Game(usize),
    /// Rate records with the official minimums (item 18), by
    /// `marks::RATES` index.
    RateSeason(usize),
    RateCareer(usize),
}

pub const STREAKS: [&str; 3] =
    ["straight games with a touchdown pass", "straight 100-yard rushing games", "straight games with a catch"];

impl Book {
    pub fn name(self) -> String {
        match self {
            Book::Season(k) => format!("single-season {}", RECORD_STATS[k].name()),
            Book::Career(k) => format!("career {}", RECORD_STATS[k].name()),
            Book::Streak(k) => STREAKS[k].to_string(),
            Book::WinStreak => "straight wins".to_string(),
            Book::Game(k) => format!("single-game {}", RECORD_STATS[k].name()),
            Book::RateSeason(k) => format!("single-season {}", super::marks::RATES[k]),
            Book::RateCareer(k) => format!("career {}", super::marks::RATES[k]),
        }
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct RecordEntry {
    pub value: f64,
    /// The player, or 0 for a program's streak.
    pub id: u32,
    pub name: String,
    pub program: usize,
    /// The season it was set (a career's or streak's last season).
    pub year: i32,
    /// A career's or streak's first season.
    pub from: i32,
    /// Still running (a streak, or a career still being played).
    pub live: bool,
    /// Games played: a season's or a career's (one for a game). Lane L20;
    /// zero in an older file.
    #[serde(default)]
    pub games: u16,
    #[serde(default)]
    pub pos: Option<Position>,
    /// The era column (item 19): 100 is that season's per-game average at
    /// his position and level; zero when not known.
    #[serde(default)]
    pub era: f32,
    /// A single game's date, opponent and score (item 16).
    #[serde(default)]
    pub game: Option<GameRef>,
}

/// The game a single-game record was set in.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GameRef {
    pub date: crate::calendar::Date,
    /// The opponent: a program, NFL club or high school, by the scope's level.
    pub opp: usize,
    pub home: bool,
    /// His team's points, then the opponent's.
    pub score: [u16; 2],
}

/// What a player was honored with, kept for his record and the Hall of
/// Fame ballot.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Honors {
    pub name: String,
    pub pos: Option<Position>,
    /// First-team All-America seasons and the division (the four-year
    /// schools'; a junior college's are in `named`).
    pub all_america: Vec<(i32, Division)>,
    /// Seasons on one of his league's teams, first to third (the four-year
    /// schools').
    pub all_conference: u32,
    /// Every honor team he made, first to third (`honor_teams`); none for
    /// honors from before a team was kept with them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named: Vec<super::honor_teams::Named>,
    #[serde(deserialize_with = "crate::save::leaked")]
    pub awards: Vec<(i32, &'static str)>,
    pub inducted: Option<i32>,
}

impl Honors {
    /// His all-conference seasons as those who look back on a career count
    /// them: a first team 1, a second 0.75, a third 0.5 (proposed, not
    /// confirmed). A season from before the team was kept counts 1.
    pub fn conference_worth(&self) -> f64 {
        let named = || self.named.iter().filter(|n| !n.nation && n.division != Division::JUCO);
        let missed: f64 = named().map(|n| 0.25 * (n.team - 1) as f64).sum();
        self.all_conference as f64 - missed
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct HallEntry {
    pub year: i32,
    pub name: String,
    pub coach: bool,
    pub division: Division,
    pub programs: Vec<usize>,
    pub why: String,
    /// Who it is, for links (L2): a player's id, or a coach's index.
    #[serde(default)]
    pub who: Option<u32>,
}

/// A coach's unit numbers for the season (world item 5), and how the
/// buzz from them reads (offense or defense percentile in his division).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct UnitBuzz {
    pub year: i32,
    pub coach: usize,
    pub program: usize,
    pub offense: bool,
    pub pct: f64,
    pub gain: f64,
    pub why: String,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct StatBook {
    /// Every player season, oldest first. Its own part in a save (`save.rs`).
    #[serde(serialize_with = "crate::save::in_parts")]
    pub seasons: Vec<SeasonRecord>,
    /// Player id to his seasons (indexes into `seasons`), oldest first.
    pub by_player: HashMap<u32, Vec<u32>>,
    /// Each season's first index in `seasons`.
    pub year_index: Vec<(i32, usize)>,
    /// (year, division, position) to each stat's per-game mean among the
    /// season's regulars: what the era-adjusted view divides by.
    #[serde(with = "crate::save::big_values")]
    pub norms: HashMap<(i32, Division, Position), [f32; STAT_COUNT]>,
    /// Record books: the best ten in a division, five in a conference.
    pub books: HashMap<(Scope, Book), Vec<RecordEntry>>,
    /// Records broken this season and earlier (year, division, book, holder, value).
    pub broken: Vec<(i32, Division, Book, String, f64)>,
    /// By player id, in id order (the honors and Hall of Fame walks draw
    /// in that order).
    pub honors: std::collections::BTreeMap<u32, Honors>,
    pub hall: Vec<HallEntry>,
    pub buzz: Vec<UnitBuzz>,
    /// Running streaks per player (games played in a row).
    pub(crate) streaks: HashMap<u32, [u16; 3]>,
    pub(crate) streak_from: HashMap<u32, [i32; 3]>,
    /// Streaks of five games or more ended this season, for the close:
    /// (division, kind, player, program, games, first season, last season).
    pub(crate) ended: Vec<(Division, usize, u32, usize, u32, i32, i32)>,
    /// Each program's running winning streak and the season it began.
    pub(crate) win_streak: Vec<(u32, i32)>,
    /// Each high school's.
    pub(crate) hs_streak: Vec<(u32, i32)>,
}

impl StatBook {
    /// A season's records.
    pub fn year(&self, year: i32) -> &[SeasonRecord] {
        let Some(k) = self.year_index.iter().position(|&(y, _)| y == year) else { return &[] };
        let start = self.year_index[k].1;
        let end = self.year_index.get(k + 1).map_or(self.seasons.len(), |x| x.1);
        &self.seasons[start..end]
    }

    /// A player's seasons, oldest first.
    pub fn career(&self, id: u32) -> Vec<&SeasonRecord> {
        self.by_player.get(&id).map(|v| v.iter().map(|&k| &self.seasons[k as usize]).collect()).unwrap_or_default()
    }

    /// His percentile (0-1, 1 the best) at a metric among his division's
    /// players at his position that season with enough volume.
    pub fn percentile(&self, r: &SeasonRecord, m: Metric) -> Option<f64> {
        let v = m.value(r)?;
        let peers: Vec<f64> = self
            .year(r.year as i32)
            .iter()
            .filter(|x| x.division == r.division && x.pos == r.pos)
            .filter_map(|x| m.value(x))
            .collect();
        Some(rank_pct(&peers, v, m.higher_better()))
    }

    /// The era-adjusted value (8.4): his number scaled by how the same
    /// stat ran per game for his division and position in the latest season
    /// against his own season.
    pub fn era_adjusted(&self, r: &SeasonRecord, k: Stat) -> f64 {
        let raw = r.get(k);
        let Some(&(last, _)) = self.year_index.last() else { return raw };
        let (Some(then), Some(now)) =
            (self.norms.get(&(r.year as i32, r.division, r.pos)), self.norms.get(&(last, r.division, r.pos)))
        else {
            return raw;
        };
        let (a, b) = (then[k as usize] as f64, now[k as usize] as f64);
        if a <= 0.0 || b <= 0.0 { raw } else { raw * b / a }
    }

    /// The opponent-adjusted value (8.4): a counting stat scaled by his
    /// schedule, 3% a rating point of opponent strength against his
    /// division's average (proposed, not confirmed).
    pub fn opponent_adjusted(r: &SeasonRecord, k: Stat) -> f64 {
        r.get(k) * clamp(1.0 + 0.03 * r.sos as f64, 0.7, 1.3)
    }

    /// His footprint flags in seasons from `since` on.
    pub fn footprint_since(&self, id: u32, since: i32) -> Vec<&SeasonRecord> {
        self.career(id).into_iter().filter(|r| r.year as i32 >= since && r.footprint != 0).collect()
    }
}

/// Share of `peers` he is better than (1 = the best).
fn rank_pct(peers: &[f64], v: f64, higher: bool) -> f64 {
    if peers.len() <= 1 {
        return 1.0;
    }
    let below = peers.iter().filter(|&&x| if higher { x < v } else { x > v }).count();
    below as f64 / (peers.len() - 1) as f64
}

/// What a footprint flag says, for notes.
pub fn footprint_text(r: &SeasonRecord) -> Vec<String> {
    let mut out = Vec::new();
    for (k, m) in FOOTPRINT.iter().enumerate() {
        if r.footprint & (1 << k) != 0 {
            out.push(format!("top 1% in {} among {} {}s ({})", m.name(), r.division.name(), r.pos, r.year));
        }
    }
    if r.footprint & TESTING != 0 {
        out.push(format!("a testing outlier among college {}s ({})", r.pos, r.year));
    }
    out
}

/// One in-season line for the book: his program, his listed position, his
/// summed game lines and his opponents' strength.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct BookLine {
    pub program: usize,
    pub pos: Option<Position>,
    pub line: StatLine,
    pub games: u32,
    pub opp_strength: f64,
}

/// Sets the footprint flags of a season's lines (top 1% of his division
/// and position at a footprint metric, among at least 50 with enough
/// volume; proposed, not confirmed).
pub fn set_footprints(recs: &mut [SeasonRecord]) {
    let mut groups: HashMap<(Division, Position), Vec<usize>> = HashMap::new();
    for (k, r) in recs.iter().enumerate() {
        groups.entry((r.division, r.pos)).or_default().push(k);
    }
    for ((_, pos), idx) in groups {
        for &m in footprint_metrics(pos) {
            let bit = FOOTPRINT.iter().position(|&x| x == m).unwrap();
            let mut vals: Vec<(f64, usize)> = idx.iter().filter_map(|&k| m.value(&recs[k]).map(|v| (v, k))).collect();
            if vals.len() < 50 {
                continue;
            }
            if m.higher_better() {
                vals.sort_by(|a, b| b.0.same_cmp(&a.0));
            } else {
                vals.sort_by(|a, b| a.0.same_cmp(&b.0));
            }
            let top = ((vals.len() as f64 * 0.01).round() as usize).max(1);
            for &(_, k) in vals.iter().take(top) {
                recs[k].footprint |= 1 << bit;
            }
        }
    }
}

/// The season's records from the in-season book, footprints set.
pub(crate) fn season_records(w: &World, year: i32, book: &IdMap<BookLine>) -> Vec<SeasonRecord> {
    // Each division's average opponent strength.
    let mut div_sum = [(0.0, 0.0); super::data::DIVISION_COUNT];
    for l in book.values() {
        if l.games > 0 {
            let d = w.programs[l.program].division as usize;
            div_sum[d].0 += l.opp_strength / l.games as f64;
            div_sum[d].1 += 1.0;
        }
    }
    let mut recs: Vec<SeasonRecord> = book
        .iter()
        .filter_map(|(id, l)| {
            let pos = l.pos?;
            if l.games == 0 {
                return None;
            }
            let division = w.programs[l.program].division;
            let (s, n) = div_sum[division as usize];
            let avg = if n > 0.0 { s / n } else { 0.0 };
            Some(SeasonRecord {
                id,
                year: year as i16,
                division,
                pos,
                program: l.program as u16,
                games: l.games.min(255) as u8,
                footprint: 0,
                sos: (l.opp_strength / l.games as f64 - avg) as f32,
                s: from_line(&l.line).into(),
            })
        })
        .collect();
    set_footprints(&mut recs);
    recs
}

/// Testing outliers (world item 9): the top 0.2% of college players at
/// his position nationally in the forty, or in the jumps, on a preseason
/// testing day (Feldman's Freaks list; proposed, not confirmed).
fn set_testing(w: &World, recs: &mut [SeasonRecord]) {
    let by_id: HashMap<u32, usize> =
        w.people.iter().enumerate().filter(|(_, p)| p.stage == Stage::College).map(|(i, p)| (p.player.id, i)).collect();
    let seed = w.options.seed;
    let mut groups: HashMap<Position, Vec<(usize, f64, f64)>> = HashMap::new();
    for (k, r) in recs.iter().enumerate() {
        if r.pos.is_specialist() {
            continue;
        }
        let Some(&i) = by_id.get(&r.id) else { continue };
        let mut rng = crate::rng::Rng::new(seed.wrapping_mul(0x9E37).wrapping_add(r.id) ^ (r.year as u32) << 20);
        let c = crate::body::combine(&w.people[i].player, &mut rng);
        groups.entry(r.pos).or_default().push((k, c.forty, c.vertical + c.broad / 3.0));
    }
    for (_, mut v) in groups {
        let top = ((v.len() as f64 * 0.002).round() as usize).max(1);
        v.sort_by(|a, b| a.1.same_cmp(&b.1));
        for e in v.iter().take(top) {
            recs[e.0].footprint |= TESTING;
        }
        v.sort_by(|a, b| b.2.same_cmp(&a.2));
        for e in v.iter().take(top) {
            recs[e.0].footprint |= TESTING;
        }
    }
}

/// Footprint flags of the season still being played, by player id: what
/// pro scouts see in December.
pub(crate) fn current_footprints(w: &World) -> HashMap<u32, u16> {
    let Some(cs) = w.college.as_ref() else { return HashMap::new() };
    let recs = season_records(w, cs.year, &cs.book);
    recs.into_iter().filter(|r| r.footprint != 0).map(|r| (r.id, r.footprint)).collect()
}

/// A season still being played, as a player's line so far.
pub struct SeasonSoFar {
    pub year: i32,
    pub pos: Position,
    /// The season's numbers, indexed by `Stat as usize`.
    pub stats: [f32; STAT_COUNT],
    /// The games he has played in it.
    pub games: u32,
    /// Where: college, the NFL (its regular season) or a high school.
    pub level: CalLevel,
}

/// A player's line from the season still being played. A college season
/// is filed only when the title game finishes (`close_season`), so until
/// then it is read from the in-season book; an NFL season's row is on his
/// career from the first game, so it is open until the regular season is
/// booked on Black Monday; a high school season is filed at its state's
/// final. `None` when no season is open or he has no games in it.
pub fn season_so_far(w: &World, id: u32) -> Option<SeasonSoFar> {
    if let Some(cs) = w.college.as_ref().filter(|c| c.started)
        && let Some(l) = cs.book.get(&id).filter(|l| l.games > 0)
        && let Some(pos) = l.pos
    {
        let stats = from_line(&l.line);
        return Some(SeasonSoFar { year: cs.year, pos, stats, games: l.games, level: CalLevel::College });
    }
    let i = w.people.binary_search_by_key(&id, |p| p.player.id).ok()?;
    if let Some((pos, games, s)) = super::hs_year::running_line(w, i).filter(|x| x.1 > 0) {
        let stats = super::marks::hs_all(&s);
        return Some(SeasonSoFar { year: w.year, pos, stats, games: games as u32, level: CalLevel::HighSchool });
    }
    let ns = w.nfl_season.as_ref().filter(|s| s.started && !s.booked)?;
    let s = w.people[i].pro.as_ref()?.seasons.iter().rev().find(|s| s.year == ns.year && s.games > 0)?;
    let (pos, stats) = (w.people[i].player.position, from_line(&s.stats));
    Some(SeasonSoFar { year: ns.year, pos, stats, games: s.games, level: CalLevel::Nfl })
}

/// The season is over: its lines go into the book for good, with norms,
/// record books, and the Hall of Fame vote that follows the season.
pub(crate) fn close_season(w: &mut World) {
    if w.college.as_ref().is_none_or(|cs| !cs.started || cs.book.is_empty()) {
        return;
    }
    // The season's film is solved while its lines still stand beside it (the
    // combined draft grade; nothing with the observed draft off).
    super::grade::season::close(w);
    let Some(cs) = w.college.as_mut() else { return };
    let year = cs.year;
    let book = std::mem::take(&mut cs.book);
    let mut recs = season_records(w, year, &book);
    set_testing(w, &mut recs);
    drop(book);
    norms(w, year, &recs);
    let start = w.stats.seasons.len();
    w.stats.year_index.push((year, start));
    // Exactly this season's rows more, not double the room (memory diet
    // item 7: the book holds about two million rows, and doubling left 3.49
    // million of room for 1.81 million).
    w.stats.seasons.reserve_exact(recs.len());
    for (k, r) in recs.into_iter().enumerate() {
        w.stats.by_player.entry(r.id).or_default().push((start + k) as u32);
        w.stats.seasons.push(r);
    }
    record_books(w, year, start);
    streak_books(w, year);
    super::marks::college_close(w, year, start);
    if w.recording {
        hall_of_fame(w, year);
    }
}

/// Per-game means among the season's regulars (six games or more and 15
/// snaps a game), by division and position.
fn norms(w: &mut World, year: i32, recs: &[SeasonRecord]) {
    let mut sums: HashMap<(Division, Position), ([f64; STAT_COUNT], f64)> = HashMap::new();
    for r in recs {
        let snaps = r.get(Stat::SnapsOff) + r.get(Stat::SnapsDef) + r.get(Stat::SnapsSt);
        if r.games < 6 || snaps < 15.0 * r.games as f64 {
            continue;
        }
        let e = sums.entry((r.division, r.pos)).or_insert(([0.0; STAT_COUNT], 0.0));
        for k in 0..STAT_COUNT {
            e.0[k] += r.s.get(k) as f64 / r.games as f64;
        }
        e.1 += 1.0;
    }
    for ((d, pos), (s, n)) in sums {
        let mut m = [0f32; STAT_COUNT];
        for k in 0..STAT_COUNT {
            m[k] = (s[k] / n) as f32;
        }
        w.stats.norms.insert((year, d, pos), m);
    }
}

/// A season's per-game average among the regulars at his position and
/// division, for one stat (the era column's 100).
pub(crate) fn norm_of(w: &World, r: &SeasonRecord, s: Stat) -> f64 {
    w.stats.norms.get(&(r.year as i32, r.division, r.pos)).map_or(0.0, |m| m[s as usize] as f64)
}

/// A player's name from the people still in the world, or the honors book.
fn name_of(w: &World, by_id: &HashMap<u32, usize>, id: u32) -> String {
    if let Some(&i) = by_id.get(&id) {
        return w.people[i].name.clone();
    }
    w.stats.honors.get(&id).map_or_else(|| "a former player".to_string(), |h| h.name.clone())
}

/// How deep the books go: a division's, the NFL's and a state's best 25
/// (lane L20: the stat history shows 25; it was ten), a conference's ten.
pub(crate) const DIVISION_TOP: usize = 25;
pub(crate) const CONFERENCE_TOP: usize = 10;

/// Puts an entry on a list if it makes the top `n`. Returns whether it
/// is now first, ahead of an earlier holder.
fn place(list: &mut Vec<RecordEntry>, e: RecordEntry, n: usize) -> bool {
    let was_best = list.first().map(|x| x.value);
    let pos = list.partition_point(|x| x.value >= e.value);
    if pos >= n {
        return false;
    }
    list.insert(pos, e);
    list.truncate(n);
    pos == 0 && was_best.is_some()
}

/// Puts an entry on a state's list (the best ten, like a division's).
pub(crate) fn place_entry(list: &mut Vec<RecordEntry>, e: RecordEntry) {
    place(list, e, DIVISION_TOP);
}

/// Puts a running streak or career on its list, in place of its own
/// earlier entry.
fn place_running(list: &mut Vec<RecordEntry>, e: RecordEntry, n: usize) {
    list.retain(|x| !(x.live && x.id == e.id && x.program == e.program && x.from == e.from));
    place(list, e, n);
}

/// The season's record books (8.7): single season and career per division
/// (a career counts his seasons in that division, as the NCAA's books do)
/// and single season per conference. A new division record is news once
/// the books have ten seasons behind them.
fn record_books(w: &mut World, year: i32, start: usize) {
    let by_id: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let n = w.stats.seasons.len();
    let established = w.stats.year_index.len() > 10;
    let mut news: Vec<(Division, Book, String, f64, usize, u32)> = Vec::new();
    for k in start..n {
        let r = w.stats.seasons[k].clone();
        let prog = r.program as usize;
        let conf = w.programs[prog].conference.clone();
        let name = name_of(w, &by_id, r.id);
        let still = by_id.get(&r.id).is_some_and(|&i| w.people[i].stage == Stage::College);
        let (first, totals, games, expect) = {
            let career: Vec<&SeasonRecord> =
                w.stats.career(r.id).into_iter().filter(|c| c.division == r.division).collect();
            let first = career.first().map_or(year, |s| s.year as i32);
            let games: u32 = career.iter().map(|c| c.games as u32).sum();
            // What an average regular at his position would have done in
            // the same games, season by season (the era column, item 19).
            let expect: Vec<f64> = RECORD_STATS
                .iter()
                .map(|&s| career.iter().map(|c| norm_of(w, c, s) * c.games as f64).sum::<f64>())
                .collect();
            (
                first,
                RECORD_STATS.iter().map(|&s| career.iter().map(|c| c.get(s)).sum::<f64>()).collect::<Vec<f64>>(),
                games,
                expect,
            )
        };
        for (j, &s) in RECORD_STATS.iter().enumerate() {
            let v = r.get(s);
            if v > 0.0 {
                let e = RecordEntry {
                    value: v,
                    id: r.id,
                    name: name.clone(),
                    program: prog,
                    year,
                    from: year,
                    live: false,
                    games: r.games as u16,
                    pos: Some(r.pos),
                    era: super::marks::era(v, norm_of(w, &r, s) * r.games as f64),
                    game: None,
                };
                let list = w.stats.books.entry((Scope::Division(r.division), Book::Season(j))).or_default();
                if place(list, e.clone(), DIVISION_TOP) {
                    news.push((r.division, Book::Season(j), name.clone(), v, prog, r.id));
                }
                if !conf.is_empty() {
                    let key = (Scope::Conference(r.division, conf.clone()), Book::Season(j));
                    place(w.stats.books.entry(key).or_default(), e, CONFERENCE_TOP);
                }
            }
            if totals[j] > 0.0 {
                let e = RecordEntry {
                    value: totals[j],
                    id: r.id,
                    name: name.clone(),
                    program: prog,
                    year,
                    from: first,
                    live: still,
                    games: games.min(u16::MAX as u32) as u16,
                    pos: Some(r.pos),
                    era: super::marks::era(totals[j], expect[j]),
                    game: None,
                };
                // A career entry follows him: the old one goes when it grows.
                let list = w.stats.books.entry((Scope::Division(r.division), Book::Career(j))).or_default();
                let held = list.first().is_some_and(|x| x.id == r.id);
                list.retain(|x| x.id != r.id);
                if place(list, e, DIVISION_TOP) && !held {
                    news.push((r.division, Book::Career(j), name.clone(), totals[j], prog, r.id));
                }
            }
        }
    }
    let date = w.today;
    for (d, b, name, v, prog, id) in news {
        w.stats.broken.push((year, d, b, name.clone(), v));
        if w.recording && established {
            let text =
                format!("{name} of {} sets the {} record for {}: {v:.0}.", w.program_name(prog), d.name(), b.name());
            let loud = if d == Division::FBS { Loudness::Big } else { Loudness::Medium };
            w.calendar.post(
                Event::new(date, CalLevel::College, Kind::News, loud, text)
                    .program(prog)
                    .person(id, &name)
                    .school_link(prog, w.program_name(prog)),
            );
        }
    }
}

/// A game's streaks (8.7): a player's run of games with a touchdown pass,
/// 100 rushing yards or a catch goes on while he keeps doing it and ends
/// the first game he plays without it. `players`: (id, program, played
/// the part, did it), sorted by id.
pub(crate) fn game_streaks(w: &mut World, year: i32, players: &[(u32, usize, [bool; 3], [bool; 3])]) {
    for &(id, prog, eligible, hit) in players {
        let division = w.programs[prog].division;
        let cur = w.stats.streaks.entry(id).or_insert([0; 3]);
        let from = w.stats.streak_from.entry(id).or_insert([year; 3]);
        for k in 0..3 {
            if !eligible[k] {
                continue;
            }
            if hit[k] {
                if cur[k] == 0 {
                    from[k] = year;
                }
                cur[k] += 1;
            } else if cur[k] > 0 {
                if cur[k] >= 5 {
                    w.stats.ended.push((division, k, id, prog, cur[k] as u32, from[k], year));
                }
                cur[k] = 0;
            }
        }
    }
}

/// At the season's close: ended streaks go on the books, running ones as
/// running, and a player whose college career is over ends his.
fn streak_books(w: &mut World, year: i32) {
    let by_id: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    let mut ended = std::mem::take(&mut w.stats.ended);
    let mut running: Vec<(Division, usize, u32, usize, u32, i32)> = Vec::new();
    let mut ids: Vec<u32> = w.stats.streaks.keys().copied().collect();
    ids.sort();
    // His last season's division and program.
    let last = |w: &World, id: u32| w.stats.career(id).last().map(|s| (s.division, s.program as usize));
    for id in ids {
        let still = by_id.get(&id).is_some_and(|&i| w.people[i].stage == Stage::College);
        let Some((d, prog)) = last(w, id) else { continue };
        let cur = w.stats.streaks[&id];
        let from = w.stats.streak_from[&id];
        for k in 0..3 {
            if cur[k] >= 5 {
                if still {
                    running.push((d, k, id, prog, cur[k] as u32, from[k]));
                } else {
                    ended.push((d, k, id, prog, cur[k] as u32, from[k], year));
                }
            }
        }
        if !still {
            w.stats.streaks.remove(&id);
            w.stats.streak_from.remove(&id);
        }
    }
    for (d, k, id, prog, len, from, y) in ended {
        let name = name_of(w, &by_id, id);
        let e = RecordEntry {
            value: len as f64,
            id,
            name,
            program: prog,
            year: y,
            from,
            live: false,
            ..Default::default()
        };
        place_running(w.stats.books.entry((Scope::Division(d), Book::Streak(k))).or_default(), e.clone(), DIVISION_TOP);
        // An ended streak takes the place of its running entry.
        let list = w.stats.books.get_mut(&(Scope::Division(d), Book::Streak(k))).unwrap();
        list.retain(|x| !(x.live && x.id == e.id && x.from == e.from));
    }
    for (d, k, id, prog, len, from) in running {
        let name = name_of(w, &by_id, id);
        let e =
            RecordEntry { value: len as f64, id, name, program: prog, year, from, live: true, ..Default::default() };
        place_running(w.stats.books.entry((Scope::Division(d), Book::Streak(k))).or_default(), e, DIVISION_TOP);
    }
    // High schools' running streaks.
    for school in 0..w.stats.hs_streak.len() {
        let (len, from) = w.stats.hs_streak[school];
        if len >= 15 {
            let h = &w.high_schools[school];
            let e = hs_entry(h, len, year, from, true);
            let list = w.stats.books.entry((Scope::State(h.state), Book::WinStreak)).or_default();
            list.retain(|x| !(x.live && x.id == e.id && x.from == from));
            place(list, e, DIVISION_TOP);
        }
    }
    // Programs' running winning streaks.
    for prog in 0..w.stats.win_streak.len() {
        let (len, from) = w.stats.win_streak[prog];
        if len >= 10 {
            let d = w.programs[prog].division;
            let e = RecordEntry {
                value: len as f64,
                id: 0,
                name: w.programs[prog].real_name.clone(),
                program: prog,
                year,
                from,
                live: true,
                ..Default::default()
            };
            place_running(w.stats.books.entry((Scope::Division(d), Book::WinStreak)).or_default(), e, DIVISION_TOP);
        }
    }
}

/// A program's winning streak after a game.
pub(crate) fn program_streak(w: &mut World, year: i32, prog: usize, won: bool) {
    if w.stats.win_streak.len() < w.programs.len() {
        w.stats.win_streak.resize(w.programs.len(), (0, year));
    }
    let (len, from) = w.stats.win_streak[prog];
    if won {
        w.stats.win_streak[prog] = (len + 1, if len == 0 { year } else { from });
        return;
    }
    w.stats.win_streak[prog] = (0, year);
    if len >= 10 {
        let d = w.programs[prog].division;
        let e = RecordEntry {
            value: len as f64,
            id: 0,
            name: w.programs[prog].real_name.clone(),
            program: prog,
            year,
            from,
            live: false,
            ..Default::default()
        };
        let list = w.stats.books.entry((Scope::Division(d), Book::WinStreak)).or_default();
        list.retain(|x| !(x.live && x.program == prog && x.from == from));
        place(list, e, DIVISION_TOP);
    }
}

/// A high school's winning streak after a game (the state's record book;
/// streaks of 15 or more are listed).
pub(crate) fn hs_result(w: &mut World, school: usize, won: bool) {
    let year = w.year;
    if w.stats.hs_streak.len() < w.high_schools.len() {
        w.stats.hs_streak.resize(w.high_schools.len(), (0, year));
    }
    let (len, from) = w.stats.hs_streak[school];
    if won {
        w.stats.hs_streak[school] = (len + 1, if len == 0 { year } else { from });
        return;
    }
    w.stats.hs_streak[school] = (0, year);
    if len >= 15 {
        let h = &w.high_schools[school];
        let e = hs_entry(h, len, year, from, false);
        let list = w.stats.books.entry((Scope::State(h.state), Book::WinStreak)).or_default();
        list.retain(|x| !(x.live && x.id == school as u32 && x.from == from));
        place(list, e, DIVISION_TOP);
    }
}

fn hs_entry(h: &super::high_school::HighSchool, len: u32, year: i32, from: i32, live: bool) -> RecordEntry {
    RecordEntry {
        value: len as f64,
        id: h.id as u32,
        name: format!("{} ({})", h.name, h.town),
        program: usize::MAX,
        year,
        from,
        live,
        ..Default::default()
    }
}

/// A player's page in the honors book, his name and position brought up to
/// date.
fn honors_of(w: &mut World, i: usize) -> &mut Honors {
    let p = &w.people[i];
    let h = w.stats.honors.entry(p.player.id).or_default();
    h.name = p.name.clone();
    h.pos = Some(p.player.position);
    h
}

/// Records one of the season's awards.
pub(crate) fn honor(w: &mut World, i: usize, year: i32, award: &'static str) {
    honors_of(w, i).awards.push((year, award));
}

/// Records an All-America or all-conference team. A junior college's teams
/// stay out of the counts the Hall of Fame, fame and the recruiting
/// look-backs read, as its men are still on their way to a four-year school.
pub(crate) fn honor_team(w: &mut World, i: usize, named: super::honor_teams::Named) {
    let h = honors_of(w, i);
    h.named.push(named);
    match named.division {
        Division::JUCO => {}
        d if named.nation && named.team == 1 => h.all_america.push((named.year as i32, d)),
        _ if named.nation => {}
        _ => h.all_conference += 1,
    }
}

/// The College Football Hall of Fame vote, once a season is over (the
/// National Football Foundation's rules): a first-team All-American, ten
/// full seasons after his last college season and within 50. About a
/// dozen from the top level a year and four from the divisions below; two
/// coaches, retired three years, with 100 games as a head coach and a
/// .600 record (proposed, not confirmed: the ballot score, the counts).
fn hall_of_fame(w: &mut World, year: i32) {
    let scale = w.options.scale;
    let mut fbs: Vec<(f64, u32, Division, Vec<usize>, String)> = Vec::new();
    let mut lower: Vec<(f64, u32, Division, Vec<usize>, String)> = Vec::new();
    for (&id, h) in &w.stats.honors {
        if h.inducted.is_some() || h.all_america.is_empty() {
            continue;
        }
        let seasons = w.stats.career(id);
        let Some(last) = seasons.last() else { continue };
        let last_year = last.year as i32;
        if last_year > year - 10 || last_year < year - 50 {
            continue;
        }
        // His ballot: All-America seasons, the big awards, his career's film.
        let aa = h.all_america.len() as f64;
        let awards: f64 = h.awards.iter().map(|(_, a)| if *a == "Heisman Trophy" { 5.0 } else { 2.0 }).sum::<f64>();
        let graded: f64 = seasons.iter().map(|s| s.get(Stat::Graded)).sum();
        let grade =
            if graded > 0.0 { seasons.iter().map(|s| s.get(Stat::GradeSum)).sum::<f64>() / graded } else { 0.0 };
        let score = 3.0 * aa
            + awards
            + 0.4 * h.conference_worth()
            + 8.0 * grade
            + 1.5 * super::season::key_normal(0x4A11 ^ year as u64, id as u64);
        let d = h.all_america.iter().map(|x| x.1).min().unwrap_or(Division::FBS);
        let mut programs: Vec<usize> = Vec::new();
        for s in &seasons {
            if !programs.contains(&(s.program as usize)) {
                programs.push(s.program as usize);
            }
        }
        let why = format!(
            "{} first-team All-America season{}{}, last played {last_year}",
            h.all_america.len(),
            if h.all_america.len() == 1 { "" } else { "s" },
            if h.awards.is_empty() {
                String::new()
            } else {
                format!(", {}", h.awards.iter().map(|a| format!("{} {}", a.1, a.0)).collect::<Vec<_>>().join(", "))
            }
        );
        if d == Division::FBS {
            fbs.push((score, id, d, programs, why))
        } else {
            lower.push((score, id, d, programs, why))
        }
    }
    let mut inducted: Vec<HallEntry> = Vec::new();
    for (mut list, n) in
        [(fbs, (12.0 * scale).round().max(1.0) as usize), (lower, (4.0 * scale).round().max(1.0) as usize)]
    {
        list.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, id, d, programs, why) in list.into_iter().take(n) {
            let h = w.stats.honors.get_mut(&id).unwrap();
            h.inducted = Some(year);
            inducted.push(HallEntry {
                year,
                name: h.name.clone(),
                coach: false,
                division: d,
                programs,
                why,
                who: Some(id),
            });
        }
    }
    // Coaches, on the Hall's own rule: ten seasons and 100 games as a
    // college head coach with a .600 record (.595 from the 2027 ballot),
    // three seasons after retiring or at once from 70; a coach still
    // working is eligible at 75 (update 2, lane 2).
    let inducted_coaches: Vec<String> = w.stats.hall.iter().filter(|e| e.coach).map(|e| e.name.clone()).collect();
    let mut coaches: Vec<(f64, usize, Division, Vec<usize>, String)> = Vec::new();
    let line = if year + 1 >= 2027 { 0.595 } else { 0.6 };
    for (c, coach) in w.coaches.iter().enumerate() {
        if inducted_coaches.contains(&coach.name) {
            continue;
        }
        let active = !coach.retired && coach.job.is_some();
        if active && coach.age < 75 {
            continue;
        }
        let mut wins = 0;
        let mut losses = 0;
        let mut last = 0;
        let mut titles = 0;
        let mut seasons = 0;
        let mut programs = Vec::new();
        let mut top = Division::JUCO;
        let mut stints: Vec<(super::coach::Employer, super::coach::Role, i32, i32, u32, u32, u32)> =
            coach.history.iter().map(|s| (s.employer, s.role, s.from, s.to, s.wins, s.losses, s.titles)).collect();
        if active && let Some(j) = coach.job {
            stints.push((j.employer, j.role, j.since, year + 1, coach.wins, coach.losses, coach.titles));
        }
        for (e, r, from, to, sw, sl, st) in stints {
            if let (super::coach::Employer::College(p), super::coach::Role::HeadCoach) = (e, r) {
                wins += sw;
                losses += sl;
                titles += st;
                seasons += (to - from).max(1);
                last = last.max(to);
                if !programs.contains(&p) {
                    programs.push(p);
                }
                top = top.min(w.programs[p].division);
            }
        }
        let games = wins + losses;
        let waited = active || last <= year - 3 || coach.age >= 70;
        if seasons < 10 || games < 100 || (wins as f64) < line * games as f64 || !waited || last < year - 50 {
            continue;
        }
        // A national coach of the year is half a title on the ballot
        // (proposed, not confirmed).
        let voted = super::prizes::of_coach(w, c)
            .filter(|x| x.prize.national() && matches!(x.at, super::coach::Employer::College(_)))
            .count();
        let score = wins as f64 / games as f64 * 10.0 + titles as f64 + games as f64 / 100.0 + 0.5 * voted as f64;
        let why = format!("{wins}-{losses} as a college head coach, {}", super::news::count(titles, "title"));
        coaches.push((score, c, top, programs, why));
    }
    coaches.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let n_coach = (2.0 * scale).round().max(1.0) as usize;
    for (_, c, d, programs, why) in coaches.into_iter().take(n_coach) {
        inducted.push(HallEntry {
            year,
            name: w.coaches[c].name.clone(),
            coach: true,
            division: d,
            programs,
            why,
            who: Some(c as u32),
        });
    }
    if inducted.is_empty() {
        return;
    }
    let names: Vec<String> = inducted.iter().take(6).map(|e| e.name.clone()).collect();
    let text = format!(
        "The College Football Hall of Fame announces its class: {} inductees, among them {}.",
        inducted.len(),
        names.join(", ")
    );
    let mut e = Event::new(w.today, CalLevel::College, Kind::Award, Loudness::Medium, text);
    for h in inducted.iter().take(6) {
        if let Some(who) = h.who {
            let to = if h.coach { crate::calendar::Link::Coach(who) } else { crate::calendar::Link::Person(who) };
            e = e.link(to, &h.name);
        }
    }
    w.calendar.post(e);
    w.stats.hall.extend(inducted);
}

/// Coach buzz from unit stats (world item 5): an offense or defense near
/// the top of its division in EPA a play makes its coordinator a name, and
/// the best unit in a conference adds to it. The buzz fades over two to
/// three seasons (halves each year). Proposed, not confirmed: +3 for the
/// top 1% of the division, +2 top 5%, +1.25 top 10%, +0.5 top quarter,
/// -1 bottom tenth, +0.75 for the conference's best.
pub(crate) fn unit_buzz(w: &mut World, year: i32, results: &[super::season::TeamResult]) {
    // A retired coach's buzz is read by nothing; his working part is gone.
    for c in w.coaches.iter_mut().filter(|c| c.work.is_some()) {
        c.stat_buzz *= 0.5;
    }
    // EPA a play by division, offense and defense.
    let mut by_div: HashMap<Division, Vec<(usize, f64, f64)>> = HashMap::new();
    for (p, t) in results.iter().enumerate() {
        let tot = &t.totals;
        if tot.plays < 200 || tot.plays_allowed < 200 {
            continue;
        }
        let off = tot.epa / tot.plays as f64;
        let def = tot.epa_allowed / tot.plays_allowed as f64;
        by_div.entry(w.programs[p].division).or_default().push((p, off, def));
    }
    let gain = |pct: f64| {
        if pct >= 0.99 {
            3.0
        } else if pct >= 0.95 {
            2.0
        } else if pct >= 0.9 {
            1.25
        } else if pct >= 0.75 {
            0.5
        } else if pct <= 0.1 {
            -1.0
        } else {
            0.0
        }
    };
    let mut out: Vec<UnitBuzz> = Vec::new();
    for (d, list) in by_div {
        let offs: Vec<f64> = list.iter().map(|x| x.1).collect();
        let defs: Vec<f64> = list.iter().map(|x| x.2).collect();
        // The conference's best units.
        let mut conf_best: HashMap<&str, (usize, f64, usize, f64)> = HashMap::new();
        for &(p, o, de) in &list {
            let e = conf_best.entry(w.programs[p].conference.as_str()).or_insert((p, o, p, de));
            if o > e.1 {
                e.0 = p;
                e.1 = o;
            }
            if de < e.3 {
                e.2 = p;
                e.3 = de;
            }
        }
        let conf_size: HashMap<&str, usize> = list.iter().fold(HashMap::new(), |mut m, x| {
            *m.entry(w.programs[x.0].conference.as_str()).or_insert(0) += 1;
            m
        });
        for &(p, o, de) in &list {
            let prog = &w.programs[p];
            let conf = prog.conference.as_str();
            let big_conf = !conf.is_empty() && conf_size.get(conf).copied().unwrap_or(0) >= 6;
            for (offense, value, peers, coord) in [(true, o, &offs, prog.oc), (false, de, &defs, prog.dc)] {
                let pct = rank_pct(peers, value, offense);
                let best = big_conf && conf_best.get(conf).is_some_and(|b| if offense { b.0 == p } else { b.2 == p });
                let g = gain(pct) + if best { 0.75 } else { 0.0 };
                if g == 0.0 {
                    continue;
                }
                let side = if offense { "offense" } else { "defense" };
                let why = format!(
                    "his {side} was {} in {} in EPA a play{}",
                    if pct >= 0.5 {
                        format!("in the top {:.0}%", (100.0 * (1.0 - pct)).max(1.0))
                    } else {
                        format!("in the bottom {:.0}%", (100.0 * pct).max(1.0))
                    },
                    d.name(),
                    if best { ", the best in his conference" } else { "" }
                );
                let head = prog.sideline.or(prog.head_coach);
                for (c, share) in [(coord, 1.0), (head, 0.5)] {
                    let Some(c) = c else { continue };
                    out.push(UnitBuzz { year, coach: c, program: p, offense, pct, gain: share * g, why: why.clone() });
                }
            }
        }
    }
    // order-ok: a man's two shares of one side come from one program, in order.
    out.sort_by(|a, b| a.coach.cmp(&b.coach).then(a.program.cmp(&b.program)).then(b.offense.cmp(&a.offense)));
    for b in &out {
        w.coaches[b.coach].stat_buzz += b.gain;
    }
    if w.recording {
        w.stats.buzz.extend(out);
    }
}
