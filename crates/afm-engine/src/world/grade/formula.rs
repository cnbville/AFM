//! The draft grade's arithmetic: an evidence card and a table of weights in,
//! a grade out. It takes no `Player` and no `Person` and must never take
//! one: then no rating can reach it unless somebody changes the card.

use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Every measure a table may name, with its name there.
macro_rules! measures {
    ($($m:ident $s:literal),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        #[repr(u8)]
        pub enum M { $($m),* }
        impl M {
            pub const ALL: &'static [M] = &[$(M::$m),*];
            pub fn name(self) -> &'static str {
                match self { $(M::$m => $s),* }
            }
        }
    };
}

measures! {
    // Film: read from every play (`film`).
    CpShort "cp_s", CpMiddle "cp_m", CpDeep "cp_d", QuickThrow "tq", SackSaved "psk", OwnPressure "pro",
    AirYards "air", Missed "fmt", ScrambleYards "scr",
    AfterContact "lra", ManOpen "lrt", PassBlock "lpb", Fumbles "fum", RunBlock "lrb", PressureAllowed "pbp",
    Contested "cont",
    RushWins "prw", RunDefense "lrd", Doubled "dbl", TackleSaved "lda", PassRush "lpr", RunBlockBeaten "rdw",
    Busts "bust", ManClosed "cv2", BallPlays "ball", RunGrade "grun", CatchStopped "cdep",
    KickoffHang "koh", FieldGoals "fge", PuntHang "puh", PuntPlaced "pus", PuntDistance "pud",
    // The stat line.
    RushTd "rtd", YardsRoute "yprr", TdRoute "rtdr", EpaRoute "recepa", FirstsRoute "fdr",
    LossTackles "tflr", BrokenUp "pbu", SacksRush "prs", Tackles "tkl", TargetsSaved "tca",
    // The second table's own (a save with no film yet): the stat book only.
    OverExpected "acc", PressureRate "prate", Picked "intr", YardsAfter "yaco", GradeAll "gall", RunBlockWins "rbw",
    TargetsRoute "tprr", Separation "sept", Stops "stop", KicksOver "fgx", Touchbacks "kotb", PuntAverage "pavg",
    PuntInside "pin",
    // A long snapper's: how fast his punt snaps get there and how few of all
    // his snaps go wrong.
    SnapSpeed "sns", SnapsOff "snb",
}

impl M {
    pub fn by_name(s: &str) -> Option<M> {
        M::ALL.iter().copied().find(|m| m.name() == s)
    }
}

/// The test day's numbers a table may read, in `Tests`' order.
pub const TESTS: [&str; 10] =
    ["forty", "split", "vertical", "broad", "cone", "shuttle", "bench", "height", "weight", "arm"];
/// How many of `TESTS` are timed: a table reads minus the time.
const TIMED: [bool; 10] = [true, true, false, false, true, true, false, false, false, false];

const fn place_of(name: &str) -> usize {
    let mut k = 0;
    while k < TESTS.len() {
        let (a, b) = (TESTS[k].as_bytes(), name.as_bytes());
        let mut same = a.len() == b.len();
        let mut j = 0;
        while same && j < a.len() {
            same = a[j] == b[j];
            j += 1;
        }
        if same {
            return k;
        }
        k += 1;
    }
    panic!("no such test")
}

pub(super) const HEIGHT: usize = place_of("height");
pub(super) const WEIGHT: usize = place_of("weight");
pub(super) const FORTY: usize = place_of("forty");
pub(super) const ARM: usize = place_of("arm");

/// What he ran, jumped, lifted and measured; None for what he hasn't done.
pub type Tests = [Option<f64>; 10];

/// The seasons a grade reads: the last one, the one before, two back.
pub const SEASONS: usize = 3;

/// One season's place on the card.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Season {
    /// Snaps at his position's own count (`Table::snaps_are`).
    pub snaps: f64,
    /// His team's points a game against the average FBS team, and those of
    /// the teams it met, from final scores only.
    pub team: f64,
    pub schedule: f64,
    /// 1 for a season below the FBS.
    pub below: f64,
}

/// The snaps on the card of a man who never played: his school's level
/// counts and his playing time stays nothing.
pub const NEVER_PLAYED: f64 = 1e-6;

/// A national player of the year award.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Award {
    Other,
    Heisman,
}

/// Everything a grade is made of. Nothing in here is a rating, a ceiling, a
/// potential or a star count, and nothing may be added that is.
#[derive(Clone, Debug, PartialEq)]
pub struct Evidence {
    pub position: Position,
    /// Each measure's three seasons, last first: his rate minus the typical
    /// FBS rate at the position that season, turned so good is up, and his
    /// chances.
    pub measures: Vec<(M, [[f64; 2]; SEASONS])>,
    pub seasons: [Season; SEASONS],
    pub tests: Tests,
    /// Years on draft day.
    pub age: f64,
    /// Seasons ago (1 the last one) and which.
    pub awards: Vec<(u8, Award)>,
}

impl Evidence {
    /// A man nobody has seen.
    pub fn blank(position: Position, age: f64) -> Evidence {
        Evidence {
            position,
            measures: Vec::new(),
            seasons: [Season::default(); SEASONS],
            tests: [None; 10],
            age,
            awards: Vec::new(),
        }
    }
}

/// The grade's points by where they come from, against the typical man who
/// might be drafted at his position.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parts {
    pub film: f64,
    pub stats: f64,
    pub tests: f64,
    pub level: f64,
    pub playing: f64,
    pub age: f64,
    pub awards: f64,
}

impl Parts {
    /// The production part his page shows: the stat line, the level, how
    /// much he played and his awards.
    pub fn production(&self) -> f64 {
        self.stats + self.level + self.playing + self.awards
    }
}

/// A man's grade: 60 is the average man who might be drafted at his
/// position, 3 points are one spread among them. Not the game's overall.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grade {
    pub grade: f64,
    pub parts: Parts,
    /// How much of what counts at his position has been seen, 0 to 1.
    pub seen: f64,
    /// How far a man seen this much lands from his grade.
    pub unsure: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FilmPart {
    Film,
    Stats,
}

#[derive(Clone, Copy, Debug)]
pub struct Measure {
    pub m: M,
    pub part: FilmPart,
    pub weight: f64,
    /// Chances at which it is half trusted.
    pub trust_at: f64,
    /// What it is worth among his measures (for `Grade::seen`).
    pub share: f64,
}

#[derive(Clone, Copy, Debug)]
struct Test {
    k: usize,
    weight: f64,
    typical: f64,
    until_tested: f64,
}

/// One position's weights.
#[derive(Clone, Debug, Default)]
pub struct Weights {
    start: f64,
    pub measures: Vec<Measure>,
    tests: Vec<Test>,
    /// (weight, typical) of the team, the schedule, a season below the FBS
    /// (as minus its share), the logged snaps and youth (minus his age).
    level: [Option<(f64, f64)>; 3],
    playing: Option<(f64, f64)>,
    young: Option<(f64, f64)>,
}

/// A table of weights (`data/draft_grade/`).
#[derive(Clone, Debug)]
pub struct Table {
    counts: [f64; SEASONS],
    award: [f64; 2],
    unsure: [f64; 2],
    positions: Vec<Option<Weights>>,
}

#[derive(serde::Deserialize)]
struct RawTable {
    seasons: [f64; SEASONS],
    award: BTreeMap<String, f64>,
    unsure: [f64; 2],
    positions: BTreeMap<String, RawPosition>,
}

#[derive(serde::Deserialize)]
struct RawPosition {
    start: f64,
    measures: Vec<RawMeasure>,
    other: Vec<RawOther>,
}

#[derive(serde::Deserialize)]
struct RawMeasure {
    name: String,
    part: String,
    weight: f64,
    trust_at: f64,
    share: f64,
}

#[derive(serde::Deserialize)]
struct RawOther {
    name: String,
    part: String,
    weight: f64,
    typical: f64,
    #[serde(default)]
    until_tested: Option<f64>,
}

/// The position a table's key names.
pub(crate) fn position_named(s: &str) -> Option<Position> {
    Position::ALL.iter().copied().find(|p| p.name() == s)
}

impl Table {
    fn parse(text: &str) -> Table {
        let raw: RawTable = serde_json::from_str(text).expect("a draft grade table");
        let mut positions: Vec<Option<Weights>> = vec![None; POSITION_COUNT];
        for (name, r) in &raw.positions {
            let pos = position_named(name).expect("a position's name");
            let mut w = Weights { start: r.start, ..Default::default() };
            for m in &r.measures {
                w.measures.push(Measure {
                    m: M::by_name(&m.name).expect("a known measure"),
                    part: if m.part == "film" { FilmPart::Film } else { FilmPart::Stats },
                    weight: m.weight,
                    trust_at: m.trust_at,
                    share: m.share,
                });
            }
            for o in &r.other {
                let pair = Some((o.weight, o.typical));
                match (o.part.as_str(), o.name.as_str()) {
                    ("tests" | "size", name) => w.tests.push(Test {
                        k: TESTS.iter().position(|t| *t == name).expect("a known test"),
                        weight: o.weight,
                        typical: o.typical,
                        until_tested: o.until_tested.unwrap_or(o.typical),
                    }),
                    ("level", "team") => w.level[0] = pair,
                    ("level", "sched") => w.level[1] = pair,
                    ("level", "fbs") => w.level[2] = pair,
                    ("playing time", _) => w.playing = pair,
                    ("age", _) => w.young = pair,
                    (part, name) => panic!("an unknown line in the grade table: {part}, {name}"),
                }
            }
            positions[pos.index()] = Some(w);
        }
        let award = |k: &str| raw.award.get(k).copied().unwrap_or(0.0);
        Table { counts: raw.seasons, award: [award("other"), award("Heisman")], unsure: raw.unsure, positions }
    }

    /// The grade's table: every measure of a filmed season.
    pub fn film() -> &'static Table {
        static T: OnceLock<Table> = OnceLock::new();
        T.get_or_init(|| {
            Table::parse(&super::data("grade_table.json", include_str!("../../../data/draft_grade/grade_table.json")))
        })
    }

    /// The second table, for a man none of whose seasons were filmed (a
    /// career that was running before the film was kept): the stat book.
    pub fn book() -> &'static Table {
        static T: OnceLock<Table> = OnceLock::new();
        T.get_or_init(|| {
            Table::parse(&super::data(
                "first_grade_table.json",
                include_str!("../../../data/draft_grade/first_grade_table.json"),
            ))
        })
    }

    /// The weights at a position.
    pub fn at(&self, pos: Position) -> Option<&Weights> {
        self.positions[pos.index()].as_ref()
    }

    /// What a season counts, the last first.
    pub fn counts(&self) -> [f64; SEASONS] {
        self.counts
    }

    /// `spread` of a man seen this much: how far such men land from their
    /// grades.
    pub fn unsure(&self, seen: f64) -> f64 {
        (self.unsure[0] + self.unsure[1] * (1.0 - seen)).max(0.0).sqrt()
    }
}

/// Three seasons of one measure as one rate, and how many chances of a
/// single season that is worth.
pub fn joined(seasons: &[[f64; 2]; SEASONS], counts: &[f64; SEASONS]) -> (f64, f64) {
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    for (&[x, n], &w) in seasons.iter().zip(counts) {
        a += w * n * x;
        b += w * n;
        c += w * w * n;
    }
    if b > 0.0 { (a / b, b * b / c) } else { (0.0, 0.0) }
}

/// The grade of a card. None at a position the table has no weights for.
pub fn grade(man: &Evidence, table: &Table) -> Option<Grade> {
    let t = table.at(man.position)?;
    let counts = table.counts;
    let mut parts = Parts::default();
    let mut total = t.start;
    let (mut said, mut could) = (0.0, 0.0);
    // 1. Film and stat line: every rate pulled toward typical by how few
    // chances stand behind it.
    for m in &t.measures {
        let none = [[0.0; 2]; SEASONS];
        let s = man.measures.iter().find(|x| x.0 == m.m).map_or(&none, |x| &x.1);
        let (x, n) = joined(s, &counts);
        let r = n / (n + m.trust_at);
        let v = m.weight * r * x;
        total += v;
        match m.part {
            FilmPart::Film => parts.film += v,
            FilmPart::Stats => parts.stats += v,
        }
        said += r * m.share;
        could += m.share;
    }
    let seen = if could > 0.0 { said / could } else { 0.0 };
    // 2. Tests and size: the same points for everyone. A test he hasn't done
    // reads as the typical draftable man's until he does it.
    for o in &t.tests {
        let v = match man.tests[o.k] {
            Some(v) if TIMED[o.k] => -v,
            Some(v) => v,
            None => o.until_tested,
        };
        total += o.weight * v;
        parts.tests += o.weight * (v - o.typical);
    }
    // 3. The level he played at, how much he played, his age.
    let w: Vec<f64> = man.seasons.iter().zip(&counts).map(|(s, k)| s.snaps * k).collect();
    let snaps: f64 = w.iter().sum();
    let d = snaps.max(1e-9);
    let mean = |f: &dyn Fn(&Season) -> f64| w.iter().zip(&man.seasons).map(|(a, s)| a * f(s)).sum::<f64>() / d;
    let level = [mean(&|s| s.team), mean(&|s| s.schedule), -mean(&|s| s.below)];
    for (o, v) in t.level.iter().zip(level) {
        if let Some((weight, typical)) = o {
            total += weight * v;
            parts.level += weight * (v - typical);
        }
    }
    if let Some((weight, typical)) = t.playing {
        let v = (snaps / 50.0).same_ln_1p();
        total += weight * v;
        parts.playing += weight * (v - typical);
    }
    if let Some((weight, typical)) = t.young {
        let weight = weight + crate::tune::get("YOUNG", 0.0);
        total += crate::tune::get("YOUNG", 0.0) * -typical;
        total += weight * -man.age;
        parts.age += weight * (-man.age - typical);
    }
    // 4. National awards: the best one, faded like the season it came in.
    parts.awards = man
        .awards
        .iter()
        .filter(|a| (1..=SEASONS as u8).contains(&a.0))
        .map(|&(ago, k)| table.award[k as usize] * counts[ago as usize - 1])
        .fold(0.0, f64::max);
    Some(Grade { grade: total + parts.awards, parts, seen, unsure: table.unsure(seen) })
}

/// What a card says beyond its measures and its test day, by name.
const REST: [&str; 6] = ["team", "sched", "fbs", "ln_snaps", "young", "award"];

/// Everything a card can say, by name and place: the measures, the test
/// day's numbers and the rest.
pub fn fact_names() -> Vec<&'static str> {
    M::ALL.iter().map(|m| m.name()).chain(TESTS).chain(REST).collect()
}

/// Everything this card says, in `fact_names`' order: each measure pulled
/// toward typical by how few chances stand behind it, as the grade reads it.
/// None for what the table doesn't read and what nobody has measured.
pub fn facts(man: &Evidence, table: &Table) -> Option<Vec<Option<f64>>> {
    let t = table.at(man.position)?;
    let mut out = vec![None; M::ALL.len()];
    for m in &t.measures {
        let (x, n) = man.measures.iter().find(|x| x.0 == m.m).map_or((0.0, 0.0), |x| joined(&x.1, &table.counts));
        out[m.m as usize] = Some(n / (n + m.trust_at) * x);
    }
    out.extend(man.tests);
    let snaps: Vec<f64> = man.seasons.iter().zip(&table.counts).map(|(s, k)| s.snaps * k).collect();
    let all: f64 = snaps.iter().sum();
    let mean =
        |f: &dyn Fn(&Season) -> f64| snaps.iter().zip(&man.seasons).map(|(a, s)| a * f(s)).sum::<f64>() / all.max(1e-9);
    let award = man.awards.iter().filter(|a| (1..=SEASONS as u8).contains(&a.0));
    let award = award.map(|&(ago, k)| table.award[k as usize] * table.counts[ago as usize - 1]).fold(0.0, f64::max);
    let rest =
        [mean(&|s| s.team), mean(&|s| s.schedule), -mean(&|s| s.below), (all / 50.0).same_ln_1p(), -man.age, award];
    out.extend(rest.map(Some));
    Some(out)
}

/// What each measure of a card adds to its grade.
pub fn points(man: &Evidence, table: &Table) -> Vec<(M, f64)> {
    let Some(t) = table.at(man.position) else { return Vec::new() };
    t.measures
        .iter()
        .filter_map(|m| {
            let s = man.measures.iter().find(|x| x.0 == m.m)?;
            let (x, n) = joined(&s.1, &table.counts);
            Some((m.m, m.weight * n / (n + m.trust_at) * x))
        })
        .collect()
}

/// The log of the pick a man with this grade goes at on a position's curve
/// (`prices`): the k-th best grade at a position is priced at the pick the
/// k-th man there really goes at. None on an empty curve.
pub fn price_on(curve: &[[f64; 2]], g: f64) -> Option<f64> {
    let (first, last) = (curve.first()?, curve.last()?);
    if g > first[0] {
        let k = 3.min(curve.len() - 1);
        let rise = (curve[k][1] - first[1]) / 3.0 / ((first[0] - curve[k][0]) / 3.0).max(1e-6);
        return Some(first[1] - (g - first[0]) * rise.min(1.0));
    }
    if g < last[0] {
        return Some(last[1] + (last[0] - g) * 0.1);
    }
    curve.windows(2).find(|w| g >= w[1][0]).map_or(Some(last[1]), |w| {
        let ([g1, y1], [g2, y2]) = (w[0], w[1]);
        Some(if g1 == g2 { y1 } else { y2 + (y1 - y2) * (g - g2) / (g1 - g2) })
    })
}
