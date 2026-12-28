//! The program's bar measure (lane PB0 of `docs/design/program-bar.md`):
//! what the bar lanes (PB1-PB5) are sized and checked against.
//!
//! - The ladder of milestones: each milestone's share of FBS team seasons
//!   by era (and its worth, -log2 of the share) in a world's own results,
//!   beside the real shares `data/real-world/program_bar.json` read from
//!   CFBD's schedules (`scripts/program_bar.py`); the NFL's ladder beside
//!   its playoff rule; the high schools' by state. Bowls, conference title
//!   games and playoff rounds are read from the world log's college games
//!   (`games-college`): the world file keeps only wins, losses and titles.
//! - The bar replayed on the real paths in `program_bar.json` (Clemson,
//!   Boise State, Vanderbilt and the rest) with the design's sizes, and on
//!   the same programs in the world with the world's own ladder.
//! - The world's FBS firing tables beside `data/real-world/coach_firings.json`
//!   (`scripts/coach_firings.py`), read the same way: the program's record
//!   over the five seasons before as a plain stand-in for the bar, share
//!   forced out by tier and record, by the gap to that record, by tenure,
//!   with and without goodwill, improving or not, and against the bowl habit.
//!
//! It only reads: no world plays differently for it. The sizes below are
//! the design's (proposed, not confirmed); lane PB1 moves the bar into the
//! world, and this measure then reads it from there.

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::Path;

use afm_engine::world::World;
use afm_engine::world::bar::{Level as BarLevel, RUNG_COUNT, Rung};
use afm_engine::world::coach::{Employer, Group, Role};
use afm_engine::world::data::Division;
use serde_json::{Map, Value as J, json};

/// The real firing tables (`scripts/coach_firings.py`).
pub const REAL_FIRINGS: &str = include_str!("../../../data/real-world/coach_firings.json");
/// The real ladder and the bar replayed on real paths (`scripts/program_bar.py`).
pub const REAL_BAR: &str = include_str!("../../../data/real-world/program_bar.json");
/// The real firings against the bar's heat (`scripts/coach_heat.py`).
pub const REAL_HEAT: &str = include_str!("../../../data/real-world/coach_heat.json");

/// The real firings below the FBS (`scripts/coach_firings_lower.py`).
pub const REAL_LOWER: &str = include_str!("../../../data/real-world/coach_firings_lower.json");
pub const REAL_CHANGES: &str = include_str!("../../../data/real-world/coach_changes_lower.json");
/// Real head coaches hired from the team's own staff, by why the job opened.
pub const REAL_PROMOTIONS: &str = include_str!("../../../data/real-world/head_coach_promotions.json");

pub fn real_lower() -> J {
    serde_json::from_str(REAL_LOWER).expect("coach_firings_lower.json parses")
}

/// Every head coach change below the FBS by why and where each hire came
/// from (`coach_changes_lower.json`).
pub fn real_changes() -> J {
    serde_json::from_str(REAL_CHANGES).expect("coach_changes_lower.json parses")
}

pub fn real_firings() -> J {
    serde_json::from_str(REAL_FIRINGS).expect("coach_firings.json parses")
}

pub fn real_bar() -> J {
    serde_json::from_str(REAL_BAR).expect("program_bar.json parses")
}

/// The bar's moves and the goodwill bank's keep, the engine's own
/// (`world::bar`, lanes PB1 and PB2).
pub use afm_engine::world::bar::{DOWN, KEEP, UP};

// ------------------------------------------------------------------ the bar

/// One season judged against the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub mark: f64,
    pub bar_before: f64,
    /// The shortfall the bank didn't cover.
    pub heat: f64,
    pub bank_after: f64,
}

/// A program's bar and its coach's goodwill bank.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bar {
    pub bar: Option<f64>,
    pub bank: f64,
}

impl Bar {
    /// A season before the judging starts (the warm-up years): the first
    /// sets the bar, the rest move it; the bank stays empty.
    pub fn warm(&mut self, mark: f64) {
        self.bar = Some(afm_engine::world::bar::moved(self.bar, mark));
    }

    /// A season judged: a season above the bar fills the bank, one under
    /// it draws on the bank first, and the bar moves 40% toward a better
    /// mark and 20% toward a worse one.
    pub fn season(&mut self, mark: f64) -> Step {
        let bar = self.bar.unwrap_or(mark);
        let (heat, bank) = afm_engine::world::bar::judged(bar, self.bank, mark);
        self.bank = bank;
        self.bar = Some(afm_engine::world::bar::moved(Some(bar), mark));
        Step { mark, bar_before: bar, heat, bank_after: self.bank }
    }
}

// --------------------------------------------------------------- the ladder

/// The FBS milestones, lowest first, as `program_bar.py` names them.
pub const MILESTONES: [&str; 13] = [
    "bowl",
    "winning season",
    "9 wins",
    "10 wins",
    "title game",
    "conference title",
    "11 wins",
    "playoff",
    "second round",
    "quarterfinal",
    "semifinal",
    "final",
    "national title",
];

/// The milestones only the postseason's games show (the world log).
const POSTSEASON: [&str; 7] = ["bowl", "title game", "playoff", "second round", "quarterfinal", "semifinal", "final"];

/// The FBS playoff's era: the BCS and before (to 2013), the four-team
/// playoff (2014-2023), twelve teams (2024-2026), twenty-four (2027 on).
pub fn fbs_era(year: i32) -> &'static str {
    match year {
        ..2014 => "bcs",
        2014..2024 => "four",
        2024..2027 => "twelve",
        _ => "twenty_four",
    }
}

/// The real ladder's key for an era (the 24-team field is projected).
fn real_era(era: &str) -> &str {
    if era == "twenty_four" { "twenty_four_projected" } else { era }
}

/// What a team's postseason reached, from the world log's college games.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Post {
    /// A bowl or a playoff game.
    pub bowl: bool,
    /// Played its conference's title game.
    pub title_game: bool,
    /// The furthest playoff stage it played: 0 the playoff, 1 the second
    /// round, 2 the quarterfinal, 3 the semifinal, 4 the final.
    pub stage: Option<u8>,
    /// Won the national title game.
    pub champion: bool,
}

/// A playoff round's stage, from the season's last round before the title
/// game: the last is the semifinal, the one before the quarterfinal, and
/// the one before that the second round when it isn't the first (the
/// 24-team field; in the 12-team field the quarterfinal is the second).
pub fn stage_of(round: u8, last: u8) -> u8 {
    match last.saturating_sub(round) {
        0 => 3,
        1 => 2,
        2 if round >= 2 => 1,
        _ => 0,
    }
}

/// The fields of a `games-college` row this reads; every field optional,
/// so no row stops the segment's reading.
#[derive(serde::Deserialize)]
struct GameRow {
    #[serde(default)]
    season: Option<i32>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    round: Option<u8>,
    #[serde(default)]
    teams: Option<[usize; 2]>,
    #[serde(default)]
    divisions: Option<Vec<String>>,
    #[serde(default)]
    score: Option<[f64; 2]>,
    #[serde(default)]
    home_won: Option<bool>,
}

/// Every FBS team's postseason by (season, program), from a world log's
/// college games, and the seasons whose FBS title game the log holds (a
/// season still going has its postseason cut short).
pub fn read_post(log: &Path) -> std::io::Result<Posts> {
    use afm_engine::world::wlog::read;
    let mut games: Vec<GameRow> = Vec::new();
    let mut seasons = std::collections::BTreeSet::new();
    for seg in read::kind(log, "games-college")? {
        read::each::<GameRow>(&seg.path, |g| {
            let fbs = g.divisions.as_ref().is_some_and(|d| d.len() == 2 && d.iter().all(|x| x == "FBS"));
            if fbs
                && g.kind.as_deref() == Some("title")
                && let Some(y) = g.season
            {
                seasons.insert(y);
            }
            if fbs && g.kind.as_deref().is_some_and(|k| k != "regular") {
                games.push(g);
            }
        })?;
    }
    Ok((post_from(&games), seasons.into_iter().collect()))
}

fn post_from(games: &[GameRow]) -> HashMap<(i32, usize), Post> {
    let mut last: HashMap<i32, u8> = HashMap::new();
    for g in games {
        if let (Some(y), Some("playoff"), Some(r)) = (g.season, g.kind.as_deref(), g.round) {
            let e = last.entry(y).or_default();
            *e = (*e).max(r);
        }
    }
    let mut out: HashMap<(i32, usize), Post> = HashMap::new();
    for g in games {
        let (Some(y), Some(kind), Some(teams)) = (g.season, g.kind.as_deref(), g.teams) else { continue };
        let home_won = match (g.score, g.home_won) {
            (Some([a, b]), _) if a != b => a > b,
            (_, Some(h)) => h,
            _ => continue,
        };
        for (side, &t) in teams.iter().enumerate() {
            let p = out.entry((y, t)).or_default();
            let won = (side == 0) == home_won;
            let stage = match kind {
                "conference title" => {
                    p.title_game = true;
                    None
                }
                "bowl" => {
                    p.bowl = true;
                    None
                }
                "playoff" => Some(stage_of(g.round.unwrap_or(1), last.get(&y).copied().unwrap_or(1))),
                "title" => {
                    p.champion |= won;
                    Some(4)
                }
                _ => None,
            };
            if let Some(s) = stage {
                p.bowl = true;
                p.stage = Some(p.stage.map_or(s, |x| x.max(s)));
            }
        }
    }
    out
}

/// One FBS team season.
#[derive(Clone, Debug, PartialEq)]
pub struct FbsSeason {
    pub program: usize,
    pub year: i32,
    /// Wins on the field (vacated wins count) and losses.
    pub w: u32,
    pub l: u32,
    pub power: bool,
    pub conference_title: bool,
    pub national_title: bool,
    /// Its postseason, when the world log was read (no row: none played).
    pub post: Option<Post>,
    /// The head coach the season is booked under.
    pub coach: Option<usize>,
}

impl FbsSeason {
    pub fn games(&self) -> u32 {
        self.w + self.l
    }
    pub fn wp(&self) -> f64 {
        f64::from(self.w) / f64::from(self.games().max(1))
    }
    pub fn bowl(&self) -> Option<bool> {
        self.post.map(|p| p.bowl)
    }

    /// The milestones it reached, lowest first (only those the world keeps:
    /// without the log, none of the postseason's).
    pub fn reached(&self) -> Vec<&'static str> {
        let mut m = Vec::new();
        let post = self.post.unwrap_or_default();
        let stage = post.stage.map_or(-1, i32::from);
        for &k in &MILESTONES {
            let got = match k {
                "bowl" => post.bowl,
                "winning season" => self.w > self.l,
                "9 wins" => self.w >= 9,
                "10 wins" => self.w >= 10,
                "11 wins" => self.w >= 11,
                "title game" => post.title_game,
                "conference title" => self.conference_title,
                "playoff" => stage >= 0,
                "second round" => stage >= 1 && fbs_era(self.year) == "twenty_four",
                "quarterfinal" => stage >= 2 && matches!(fbs_era(self.year), "twelve" | "twenty_four"),
                "semifinal" => stage >= 3,
                "final" => stage >= 4,
                "national title" => post.champion || self.national_title,
                _ => false,
            };
            if got {
                m.push(k);
            }
        }
        m
    }
}

/// A power program that season, as `coach_firings.py` reads it, with the
/// world's older league names (the Pac-10, the Big Eight, the Southwest
/// Conference) read as the engine's `voters::power_conf` reads them.
pub fn power(conf: &str, name: &str, year: i32) -> bool {
    name == "Notre Dame"
        || match conf {
            "SEC" | "Big Ten" | "Big 12" | "ACC" | "Big Eight" | "SWC" | "Southwest" => true,
            "Pac-12" | "Pac-10" => year <= 2023,
            "Big East" => year <= 2012,
            _ => false,
        }
}

/// The postseasons read from a world log, and the seasons they are whole for.
pub type Posts = (HashMap<(i32, usize), Post>, Vec<i32>);

/// Every FBS team season of a world with six games or more; with a log,
/// only the seasons whose title game it holds.
pub fn fbs_seasons(w: &World, post: Option<&Posts>) -> Vec<FbsSeason> {
    let mut out = Vec::new();
    let stored = stored_years(w);
    for p in &w.programs {
        for s in &p.seasons {
            if s.division.unwrap_or(p.division) != Division::FBS || s.wins + s.vacated + s.losses < 6 {
                continue;
            }
            if post.is_some_and(|(_, whole)| !whole.contains(&s.year)) {
                continue;
            }
            let conf = s.conference.as_deref().unwrap_or(&p.conference);
            // Without the log, a season the bar store booked kept its
            // postseason in the world file itself (lane PB1).
            let kept = (post.is_none() && stored.contains(&s.year)).then(|| kept_post(s));
            out.push(FbsSeason {
                program: p.id,
                year: s.year,
                w: s.wins + s.vacated,
                l: s.losses,
                power: power(conf, &p.real_name, s.year),
                conference_title: s.conference_title,
                national_title: s.national_title,
                post: post.map(|(m, _)| m.get(&(s.year, p.id)).copied().unwrap_or_default()).or(kept),
                coach: s.coach,
            });
        }
    }
    out
}

/// The FBS seasons whose postseason the world file keeps (the bar store
/// booked them, lane PB1).
pub fn stored_years(w: &World) -> std::collections::BTreeSet<i32> {
    w.bars.ladder.iter().filter(|r| r.level == BarLevel::College(Division::FBS)).map(|r| r.year).collect()
}

/// A season's postseason as the world file keeps it, in this measure's terms.
pub fn kept_post(s: &afm_engine::world::program::ProgramSeason) -> Post {
    Post {
        bowl: s.post.bowl,
        title_game: s.post.title_game,
        stage: s.post.playoff.map(|r| 4 - r.min(4)),
        champion: s.national_title,
    }
}

/// The world's ladder: by era, the team seasons and each milestone's count.
pub fn ladder(seasons: &[FbsSeason]) -> BTreeMap<&'static str, (u32, BTreeMap<&'static str, u32>)> {
    let mut out: BTreeMap<&'static str, (u32, BTreeMap<&'static str, u32>)> = BTreeMap::new();
    for s in seasons {
        let e = out.entry(fbs_era(s.year)).or_default();
        e.0 += 1;
        for m in s.reached() {
            *e.1.entry(m).or_default() += 1;
        }
    }
    out
}

/// Each era's milestone worths from a ladder: -log2 of the share.
pub fn worths(
    l: &BTreeMap<&'static str, (u32, BTreeMap<&'static str, u32>)>,
) -> HashMap<(&'static str, &'static str), f64> {
    let mut out = HashMap::new();
    for (era, (n, counts)) in l {
        for (m, &k) in counts {
            if k > 0 {
                out.insert((*era, *m), -(f64::from(k) / f64::from(*n)).same_log2());
            }
        }
    }
    out
}

/// A season's mark: its rarest milestone's worth in its era (0 for none).
pub fn mark(reached: &[&str], worth: impl Fn(&str) -> Option<f64>) -> f64 {
    reached.iter().filter_map(|m| worth(m)).fold(0.0, f64::max)
}

const ERA_NAMES: [(&str, &str); 4] = [
    ("bcs", "the BCS and before (to 2013)"),
    ("four", "the four-team playoff (2014-2023)"),
    ("twelve", "twelve teams (2024-2026)"),
    ("twenty_four", "twenty-four teams (2027 on; real projected from the field's size)"),
];

/// The world's FBS ladder beside the real one, era by era.
pub fn ladder_text(w: &World, seasons: &[FbsSeason], with_log: bool, real: &J) -> String {
    let mut t = String::new();
    let l = ladder(seasons);
    let years = |era: &str| {
        let ys: Vec<i32> = seasons.iter().filter(|s| fbs_era(s.year) == era).map(|s| s.year).collect();
        (ys.iter().min().copied(), ys.iter().max().copied())
    };
    let _ = writeln!(t, "## The FBS ladder\n");
    let _ = writeln!(
        t,
        "Each milestone's share of FBS team seasons (six games or more) and its worth, -log2 of the share, beside \
         the real worth from CFBD 2010-2025 (`program_bar.json`; the BCS era's real shares are 2010-2013 only, and \
         its real title game share 2022 on). A season's mark is the rarest milestone it reached."
    );
    // A program with no roster drops out of the rankings, so of the
    // bowls, the title games and the playoff (`college::ranking`).
    let fbs: Vec<_> = w.programs.iter().filter(|p| p.division == Division::FBS && p.fields_games(w.year)).collect();
    let empty = fbs.iter().filter(|p| p.roster.is_empty()).count();
    if empty > 0 {
        let _ = writeln!(
            t,
            "\n{empty} of {} FBS programs have no roster today: a program with none drops out of the rankings, so \
             of the bowls, the title games and the playoff, and the ladder's postseason shares fall with them.",
            fbs.len()
        );
    }
    if !with_log {
        let _ = writeln!(
            t,
            "\nNo world log was read and the world file keeps no postseason (a file from before lane PB1), so the \
             postseason's milestones (a bowl, the title game, the playoff's rounds) are missing."
        );
    }
    for (era, words) in ERA_NAMES {
        let Some((n, counts)) = l.get(era) else { continue };
        let (a, b) = years(era);
        let _ = writeln!(t, "\n### {words}: {n} team seasons, {}-{}\n", a.unwrap_or(0), b.unwrap_or(0));
        let _ = writeln!(t, "| Milestone | World seasons | World share | World worth | Real worth |");
        let _ = writeln!(t, "|---|---|---|---|---|");
        let rl = &real["milestone_worth"][real_era(era)];
        for m in MILESTONES {
            let k = counts.get(m).copied().unwrap_or(0);
            let real_w = rl[m].as_f64();
            if (!with_log && POSTSEASON.contains(&m)) || (k == 0 && real_w.is_none()) {
                continue;
            }
            let share = f64::from(k) / f64::from(*n);
            let ww = if k > 0 { format!("{:.2}", -share.same_log2()) } else { "-".into() };
            let rw = real_w.map_or("-".into(), |x| format!("{x:.2}"));
            let _ = writeln!(t, "| {m} | {k} | {:.1}% | {ww} | {rw} |", 100.0 * share);
        }
    }
    t
}

// ------------------------------------------------------- the NFL and high school

/// The NFL's ladder: the world's shares by era beside the playoff rule's
/// own (12 teams to 2019, 14 from 2020; 8 in the divisional round, 4 in
/// the conference finals, 2 in the Super Bowl, 1 champion).
pub fn nfl_text(w: &World) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "## The NFL ladder\n");
    let _ = writeln!(
        t,
        "From the world's NFL book (`nfl_seasons`), division titles from lane PB1 on (a file from before it keeps \
         none). The real winning-season share isn't in the repo."
    );
    let eras: [(&str, i32, i32); 3] = [
        ("before 2002", i32::MIN, 2001),
        ("2002-2019 (12 of 32 make it)", 2002, 2019),
        ("2020 on (14 of 32)", 2020, i32::MAX),
    ];
    let rungs: [(&str, u32); 5] = [
        ("the playoffs", 1),
        ("the divisional round", 2),
        ("the conference final", 3),
        ("the Super Bowl", 4),
        ("the title", 5),
    ];
    for (name, lo, hi) in eras {
        let rows: Vec<_> = w.nfl_seasons.iter().filter(|s| s.year >= lo && s.year <= hi).collect();
        if rows.is_empty() {
            continue;
        }
        let n = rows.len() as f64;
        let mut by_year: BTreeMap<i32, f64> = BTreeMap::new();
        for s in &rows {
            *by_year.entry(s.year).or_default() += 1.0;
        }
        let rule = |k: u32| -> f64 {
            by_year
                .iter()
                .map(|(&y, &teams)| {
                    let field: f64 = if y >= 2020 { 14.0 } else { 12.0 };
                    let at = match k {
                        1 => field,
                        2 => 8.0,
                        3 => 4.0,
                        4 => 2.0,
                        _ => 1.0,
                    };
                    at.min(teams)
                })
                .sum::<f64>()
                / n
        };
        let _ = writeln!(t, "\n### {name}: {} team seasons, {} seasons\n", rows.len(), by_year.len());
        let _ = writeln!(t, "| Rung | World share | World worth | By the rule | Rule's worth |");
        let _ = writeln!(t, "|---|---|---|---|---|");
        let win = rows.iter().filter(|s| s.wins > s.losses).count() as f64 / n;
        let _ = writeln!(t, "| a winning season | {:.1}% | {:.2} | - | - |", 100.0 * win, -win.same_log2());
        let div = rows.iter().filter(|s| s.division_title).count() as f64 / n;
        if div > 0.0 {
            let rule =
                by_year.iter().map(|(&y, &teams)| (if y >= 2002 { 8.0f64 } else { 6.0 }).min(teams)).sum::<f64>() / n;
            let _ = writeln!(
                t,
                "| a division title | {:.1}% | {:.2} | {:.1}% | {:.2} |",
                100.0 * div,
                -div.same_log2(),
                100.0 * rule,
                -rule.same_log2()
            );
        }
        for (rung, k) in rungs {
            let share = rows.iter().filter(|s| s.round >= k).count() as f64 / n;
            let r = rule(k);
            let ww = if share > 0.0 { format!("{:.2}", -share.same_log2()) } else { "-".into() };
            let _ =
                writeln!(t, "| {rung} | {:.1}% | {ww} | {:.1}% | {:.2} |", 100.0 * share, 100.0 * r, -r.same_log2());
        }
    }
    t
}

/// The high schools' ladder by state: the share of seasons with a
/// winning record, a playoff win, the last four and the state title, over
/// the last ten seasons the world keeps.
pub fn hs_text(w: &World) -> String {
    let mut t = String::new();
    let last = w.high_schools.iter().flat_map(|h| h.seasons.iter().map(|s| s.year)).max();
    let Some(last) = last else { return t };
    let first = last - 9;
    let _ = writeln!(t, "## The high school ladder, {first}-{last}\n");
    let _ = writeln!(
        t,
        "From each school's seasons (`HighSchool.seasons`, six games or more). The playoffs, district titles and \
         the quarterfinals are kept from lane PB1 on (a file from before it shows none). Each state's real field \
         sizes are in `hs_playoff_formats.csv`, which the world's brackets follow."
    );
    let mut by: BTreeMap<usize, [u32; 8]> = BTreeMap::new();
    for h in &w.high_schools {
        for s in h.seasons.iter().filter(|s| s.year >= first && s.wins + s.losses >= 6) {
            let e = by.entry(h.state).or_default();
            e[0] += 1;
            e[1] += u32::from(s.wins > s.losses);
            e[2] += u32::from(s.playoffs);
            e[3] += u32::from(s.district_title);
            e[4] += u32::from(s.playoff_wins > 0);
            e[5] += u32::from(s.reached.is_some_and(|r| r <= 2));
            e[6] += u32::from(s.semifinal);
            e[7] += u32::from(s.state_title);
        }
    }
    let all = by.values().fold([0u32; 8], |mut a, x| {
        for (sum, v) in a.iter_mut().zip(x) {
            *sum += v;
        }
        a
    });
    let _ = writeln!(
        t,
        "\n| State | Seasons | Winning | Playoffs | District title | A playoff win | Last eight | Last four | State \
         title | Title's worth |"
    );
    let _ = writeln!(t, "|---|---|---|---|---|---|---|---|---|---|");
    let row = |t: &mut String, name: &str, x: &[u32; 8]| {
        let n = f64::from(x[0].max(1));
        let pct = |k: usize| format!("{:.1}%", 100.0 * f64::from(x[k]) / n);
        let worth = if x[7] > 0 { format!("{:.2}", -(f64::from(x[7]) / n).same_log2()) } else { "-".into() };
        let cells: Vec<String> = (1..8).map(pct).collect();
        let _ = writeln!(t, "| {name} | {} | {} | {worth} |", x[0], cells.join(" | "));
    };
    row(&mut t, "all", &all);
    for (s, x) in &by {
        let code = w.states.get(*s).map_or("?", |r| r.code.as_str());
        row(&mut t, code, x);
    }
    t
}

// ------------------------------------------------------- the firing tables

/// How a head coach's season ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    Forced,
    Resigned,
    Retired,
    Left,
    Other,
}

/// A stint's end, read as `coach_firings.py` reads Wikipedia's reasons:
/// fired, not retained or reassigned is forced out; an interim not kept on
/// is no change at all (the real tables leave interims' rows out).
pub fn out_of(ended: &str) -> Option<Out> {
    let e = ended.to_lowercase();
    Some(if e.starts_with("fired") || e.starts_with("not retained") || e.contains("reassigned") {
        Out::Forced
    } else if e.contains("interim") {
        return None;
    } else if e.contains("retired") || e.contains("walked away") {
        Out::Retired
    } else if e.contains("resign") || e.starts_with("stepped away") {
        Out::Resigned
    } else if e.contains("another job") || e.contains("hired by") || e.contains("promoted") {
        Out::Left
    } else {
        Out::Other
    })
}

/// One FBS season with a bar, as the real tables read it.
#[derive(Clone, Debug, PartialEq)]
pub struct FireRow {
    pub year: i32,
    pub program: usize,
    pub power: bool,
    pub w: u32,
    pub l: u32,
    pub wp: f64,
    /// The program's win share over the five seasons before (three or more).
    pub bar: f64,
    /// Its share of bowl seasons over the same seasons, and this season's
    /// bowl, when the log was read.
    pub bowl_bar: Option<f64>,
    pub bowl: Option<bool>,
    pub prev_wp: Option<f64>,
    pub tenure: Option<i32>,
    /// His two seasons before against the bar, summed.
    pub banked: Option<f64>,
    pub out: Option<Out>,
    pub in_season: bool,
}

/// A head coach's job at a program: the coach, his first and last season
/// labels (none while he holds it) and why it ended.
type HeadJob<'a> = (usize, i32, Option<i32>, &'a str);

/// Every FBS season with a bar, and how its head coach's season ended.
pub fn fire_rows(w: &World, seasons: &[FbsSeason]) -> Vec<FireRow> {
    let by: HashMap<(usize, i32), &FbsSeason> = seasons.iter().map(|s| ((s.program, s.year), s)).collect();
    // The head coaches' jobs at each program.
    let mut jobs: HashMap<usize, Vec<HeadJob>> = HashMap::new();
    for c in &w.coaches {
        for s in &c.history {
            if let (Employer::College(p), Role::HeadCoach) = (s.employer, s.role) {
                jobs.entry(p).or_default().push((c.id, s.from, Some(s.to), s.ended));
            }
        }
        if let Some(j) = c.job.as_ref()
            && let (Employer::College(p), Role::HeadCoach) = (j.employer, j.role)
        {
            jobs.entry(p).or_default().push((c.id, j.since, None, ""));
        }
    }
    let bar = |p: usize, y: i32| -> Option<f64> {
        let past: Vec<&FbsSeason> = (1..=5).filter_map(|k| by.get(&(p, y - k)).copied()).collect();
        (past.len() >= 3).then(|| {
            f64::from(past.iter().map(|s| s.w).sum::<u32>()) / f64::from(past.iter().map(|s| s.games()).sum::<u32>())
        })
    };
    let mut out = Vec::new();
    for s in seasons {
        let Some(b) = bar(s.program, s.year) else { continue };
        let past: Vec<&FbsSeason> = (1..=5).filter_map(|k| by.get(&(s.program, s.year - k)).copied()).collect();
        let bowl_bar =
            s.post.map(|_| past.iter().filter(|q| q.bowl() == Some(true)).count() as f64 / past.len() as f64);
        let above = |k: i32| Some(by.get(&(s.program, s.year - k))?.wp() - bar(s.program, s.year - k)?);
        let banked = above(1).zip(above(2)).map(|(a, b)| a + b);
        let here = jobs.get(&s.program).map_or(&[][..], Vec::as_slice);
        // A forced exit ending this season first (an in-season firing's
        // interim finishes the season), else the booked coach's own.
        let forced = here.iter().find(|j| j.2 == Some(s.year) && out_of(j.3) == Some(Out::Forced));
        let booked =
            s.coach.and_then(|c| here.iter().find(|j| j.0 == c && j.1 <= s.year && j.2.is_none_or(|to| to >= s.year)));
        let who = forced.or(booked);
        let ended = who.filter(|j| j.2 == Some(s.year)).and_then(|j| out_of(j.3));
        out.push(FireRow {
            year: s.year,
            program: s.program,
            power: s.power,
            w: s.w,
            l: s.l,
            wp: s.wp(),
            bar: b,
            bowl_bar,
            bowl: s.bowl(),
            prev_wp: by.get(&(s.program, s.year - 1)).map(|q| q.wp()),
            tenure: who.map(|j| (s.year - j.1).max(1)),
            banked,
            out: ended,
            in_season: who.is_some_and(|j| j.2 == Some(s.year) && j.3 == "fired during the season"),
        });
    }
    out
}

fn rate(rows: &[&FireRow]) -> J {
    let n = rows.len();
    let k = rows.iter().filter(|r| r.out == Some(Out::Forced)).count();
    json!({ "seasons": n, "forced": k, "rate": if n > 0 { Some((k as f64 / n as f64 * 1000.0).round() / 1000.0) } else { None } })
}

fn band(lo: f64, hi: f64) -> String {
    format!("{lo:.2}-{hi:.2}")
}

const WP_EDGES: [(f64, f64); 7] =
    [(0.0, 0.25), (0.25, 0.4), (0.4, 0.5), (0.5, 0.6), (0.6, 0.7), (0.7, 0.8), (0.8, 1.01)];
const GAP_EDGES: [(f64, f64); 7] =
    [(-1.0, -0.3), (-0.3, -0.2), (-0.2, -0.1), (-0.1, 0.0), (0.0, 0.1), (0.1, 0.2), (0.2, 1.0)];
const BAR_EDGES: [(f64, f64); 4] = [(0.0, 0.4), (0.4, 0.55), (0.55, 0.7), (0.7, 1.01)];

/// The world's firing tables, in the shape of `coach_firings.json`.
pub fn fire_tables(rows: &[FireRow]) -> J {
    let all: Vec<&FireRow> = rows.iter().collect();
    let tiers = |f: &dyn Fn(&[&FireRow]) -> J| {
        let pw: Vec<&FireRow> = all.iter().copied().filter(|r| r.power).collect();
        let g5: Vec<&FireRow> = all.iter().copied().filter(|r| !r.power).collect();
        json!({ "power": f(&pw), "group_of_5": f(&g5) })
    };
    let by_band = |rows: &[&FireRow], edges: &[(f64, f64)], x: &dyn Fn(&FireRow) -> f64| {
        let mut m = Map::new();
        for &(lo, hi) in edges {
            let part: Vec<&FireRow> = rows.iter().copied().filter(|r| (lo..hi).contains(&x(r))).collect();
            m.insert(band(lo, hi), rate(&part));
        }
        m
    };
    let by_record = tiers(&|r| {
        let mut m = by_band(r, &WP_EDGES, &|r| r.wp);
        m.insert("all".into(), rate(r));
        J::Object(m)
    });
    let by_gap = tiers(&|r| J::Object(by_band(r, &GAP_EDGES, &|r| r.wp - r.bar)));
    let mut by_bar = Map::new();
    for (lo, hi) in BAR_EDGES {
        let part: Vec<&FireRow> = all.iter().copied().filter(|r| (lo..hi).contains(&r.bar)).collect();
        by_bar.insert(format!("bar {}", band(lo, hi)), J::Object(by_band(&part, &WP_EDGES, &|r| r.wp)));
    }
    let mut by_tenure = Map::new();
    for (lo, hi, name) in [(1, 2, "1"), (2, 3, "2"), (3, 4, "3"), (4, 6, "4-5"), (6, 99, "6+")] {
        let part: Vec<&FireRow> =
            all.iter().copied().filter(|r| r.tenure.is_some_and(|t| (lo..hi).contains(&t))).collect();
        let under: Vec<&FireRow> = part.iter().copied().filter(|r| r.wp - r.bar < -0.1).collect();
        let low: Vec<&FireRow> = part.iter().copied().filter(|r| r.wp < 0.4).collect();
        by_tenure.insert(
            name.into(),
            json!({ "all": rate(&part), "under_bar_0.1+": rate(&under), "record_under_0.40": rate(&low) }),
        );
    }
    let bowl_vs_bar = tiers(&|r| {
        let known: Vec<&FireRow> = r.iter().copied().filter(|r| r.bowl.is_some()).collect();
        let hi: Vec<&FireRow> = known.iter().copied().filter(|r| r.bowl_bar.is_some_and(|b| b >= 0.8)).collect();
        let lo: Vec<&FireRow> = known.iter().copied().filter(|r| r.bowl_bar.is_some_and(|b| b <= 0.4)).collect();
        let pick = |rows: &[&FireRow], made: bool| -> J {
            rate(&rows.iter().copied().filter(|r| r.bowl == Some(made)).collect::<Vec<_>>())
        };
        json!({
            "bowl_most_years_missed_bowl": pick(&hi, false),
            "bowl_most_years_made_bowl": pick(&hi, true),
            "bowl_rare_made_bowl": pick(&lo, true),
            "bowl_rare_missed_bowl": pick(&lo, false),
        })
    });
    let under: Vec<&FireRow> =
        all.iter().copied().filter(|r| r.wp - r.bar < -0.1 && r.tenure.is_none_or(|t| t >= 3)).collect();
    let banked =
        |f: &dyn Fn(f64) -> bool| rate(&under.iter().copied().filter(|r| r.banked.is_some_and(f)).collect::<Vec<_>>());
    let goodwill = json!({
        "two_seasons_before_0.2+_over_the_bar_in_sum": banked(&|b| b >= 0.2),
        "two_seasons_before_near_the_bar": banked(&|b| -0.2 < b && b < 0.2),
        "two_seasons_before_0.2+_under_the_bar_in_sum": banked(&|b| b <= -0.2),
    });
    let losing: Vec<&FireRow> =
        all.iter().copied().filter(|r| r.wp < 0.5 && r.prev_wp.is_some() && r.tenure.is_none_or(|t| t >= 2)).collect();
    let moved = |rows: &[&FireRow], f: &dyn Fn(f64) -> bool| {
        rate(&rows.iter().copied().filter(|r| r.prev_wp.is_some_and(|p| f(r.wp - p))).collect::<Vec<_>>())
    };
    let progress = json!({
        "losing_record_0.15+_better_than_last_season": moved(&losing, &|d| d >= 0.15),
        "losing_record_about_the_same": moved(&losing, &|d| -0.15 < d && d < 0.15),
        "losing_record_0.15+_worse_than_last_season": moved(&losing, &|d| d <= -0.15),
        "under_bar_but_0.15+_better_than_last_season": moved(&under, &|d| d >= 0.15),
        "under_bar_and_no_better_than_last_season": moved(&under, &|d| d <= 0.0),
    });
    let n = |o: Out| rows.iter().filter(|r| r.out == Some(o)).count();
    let counts = json!({
        "seasons": rows.len(),
        "forced": n(Out::Forced),
        "forced_in_season": rows.iter().filter(|r| r.out == Some(Out::Forced) && r.in_season).count(),
        "resigned": n(Out::Resigned),
        "retired": n(Out::Retired),
        "left_for_another_job": n(Out::Left),
        "kept_after_under_0.34_in_3rd_season_or_later":
            rows.iter().filter(|r| r.wp < 0.34 && r.out.is_none() && r.tenure.unwrap_or(9) >= 3).count(),
        "forced_with_winning_record": rows.iter().filter(|r| r.out == Some(Out::Forced) && r.wp >= 0.5).count(),
    });
    json!({
        "counts": counts,
        "by_tier_and_record": by_record,
        "by_tier_and_gap": by_gap,
        "by_bar_and_record": J::Object(by_bar),
        "by_tenure": J::Object(by_tenure),
        "bowl_vs_bar": bowl_vs_bar,
        "goodwill": goodwill,
        "progress": progress,
    })
}

/// The firing tables' sections, in the report's order, with their words.
const SECTIONS: [(&str, &str); 7] = [
    ("by_tier_and_record", "Share forced out by the season's win share"),
    ("by_tier_and_gap", "By the gap: the season's win share minus the program's five seasons before"),
    ("by_bar_and_record", "By the program's record before and the season's"),
    ("by_tenure", "By the coach's season in the job"),
    ("goodwill", "Goodwill: seasons 0.1+ under the program's record, third season on, by his two seasons before"),
    ("progress", "Progress: losing seasons by last season's record"),
    ("bowl_vs_bar", "The bowl habit: programs that went in four of five seasons (0.8+) or in two or fewer (0.4-)"),
];

fn cell(v: &J) -> String {
    match (v["forced"].as_u64(), v["seasons"].as_u64()) {
        (Some(k), Some(n)) if n > 0 => format!("{:.1}% ({k} of {n})", 100.0 * k as f64 / n as f64),
        (_, Some(0)) => "- (0 seasons)".into(),
        _ => "-".into(),
    }
}

/// Walks a real section and prints each table's row with the world's
/// figure from the same place.
fn side_by_side(t: &mut String, path: &str, real: &J, world: &J) {
    let Some(m) = real.as_object() else { return };
    if m.contains_key("seasons") {
        let _ = writeln!(t, "| {path} | {} | {} |", cell(world), cell(real));
        return;
    }
    for (k, v) in m {
        let p = if path.is_empty() { k.clone() } else { format!("{path}, {k}") };
        side_by_side(t, &p, v, &world[k]);
    }
}

/// The world's firing tables beside the real ones.
pub fn fire_text(rows: &[FireRow], real: &J) -> String {
    let world = fire_tables(rows);
    let mut t = String::new();
    let years = (rows.iter().map(|r| r.year).min().unwrap_or(0), rows.iter().map(|r| r.year).max().unwrap_or(0));
    let _ = writeln!(t, "## FBS head coaches forced out, the world beside real\n");
    let _ = writeln!(
        t,
        "The world: every FBS season {}-{} with six games or more and three or more FBS seasons in the five before; \
         real: FBS 2010-2025 the same way (`coach_firings.json`: Wikipedia's coaching changes against CFBD). Forced \
         out is fired, not retained or reassigned (an interim not kept on is no change). The world's stints carry \
         no date, so a rare summer firing for cause counts with the season before it; real leaves offseason \
         firings out ({} of them). Real tenure rows are 2014 on.\n",
        years.0, years.1, real["counts"]["offseason_firings_left_out"]
    );
    let (wc, rc) = (&world["counts"], &real["counts"]);
    let num = |v: &J| v.as_u64().unwrap_or(0);
    let share = |v: &J, n: &J| format!("{:.1}%", 100.0 * num(v) as f64 / num(n).max(1) as f64);
    let _ = writeln!(t, "| Count | World | Real |");
    let _ = writeln!(t, "|---|---|---|");
    let _ = writeln!(t, "| seasons | {} | {} |", num(&wc["seasons"]), num(&rc["seasons"]));
    for (k, words) in [
        ("forced", "forced out"),
        ("forced_in_season", "forced out in season"),
        ("resigned", "resigned"),
        ("retired", "retired"),
        ("left_for_another_job", "left for another job"),
        ("kept_after_under_0.34_in_3rd_season_or_later", "kept after a season under .34, third season on"),
    ] {
        let _ = writeln!(
            t,
            "| {words} | {} ({}) | {} ({}) |",
            num(&wc[k]),
            share(&wc[k], &wc["seasons"]),
            num(&rc[k]),
            share(&rc[k], &rc["seasons"])
        );
    }
    let real_winners = real["fired_with_winning_record"].as_array().map_or(0, Vec::len);
    let _ = writeln!(
        t,
        "| forced out after a winning season | {} | {} |",
        num(&wc["forced_with_winning_record"]),
        real_winners
    );
    for (key, words) in SECTIONS {
        let _ = writeln!(t, "\n### {words}\n");
        if key == "bowl_vs_bar" && rows.iter().all(|r| r.bowl.is_none()) {
            let _ = writeln!(t, "Needs the world log (bowls are read from its college games).");
            continue;
        }
        let _ = writeln!(t, "| Table | World | Real |");
        let _ = writeln!(t, "|---|---|---|");
        side_by_side(&mut t, "", &real[key], &world[key]);
    }
    t
}

// ------------------------------------------------------------ replays

/// The bar replayed on one real path from `program_bar.json`: the first
/// season's bar before is taken as given (its warm-up seasons, 2005-2009,
/// aren't in the file), then every season is judged with the sizes here
/// and each mark read from the era's real worths.
pub fn replay_real(real: &J, name: &str) -> Vec<(i32, String, Step, Step)> {
    let Some(rows) = real["paths"][name].as_array() else { return Vec::new() };
    let mut bar = Bar::default();
    let mut out = Vec::new();
    for r in rows {
        let year = r["season"].as_i64().unwrap_or(0) as i32;
        let worth = &real["milestone_worth"][real_era(fbs_era(year))];
        let reached: Vec<&str> = r["milestones"].as_array().into_iter().flatten().filter_map(J::as_str).collect();
        let mk = mark(&reached, |m| worth[m].as_f64());
        if bar.bar.is_none() {
            bar.bar = r["bar_before"].as_f64();
        }
        let got = bar.season(mk);
        let f = |k: &str| r[k].as_f64().unwrap_or(f64::NAN);
        let theirs =
            Step { mark: f("mark"), bar_before: f("bar_before"), heat: f("heat"), bank_after: f("bank_after") };
        out.push((year, r["record"].as_str().unwrap_or("").to_string(), got, theirs));
    }
    out
}

/// The real paths replayed, each season with its mark, the bar before and
/// the heat, and the largest gap to `program_bar.py`'s own replay.
pub fn real_paths_text(real: &J) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "## The bar replayed on real paths\n");
    let _ = writeln!(
        t,
        "CFBD's seasons 2010-2025 from `program_bar.json` with the sizes here (the bar moves {:.0}% toward a better \
         mark and {:.0}% toward a worse one, the bank keeps {:.0}% a year; proposed, not confirmed). Each row is \
         mark / bar before / heat. The last column is the largest gap to `program_bar.py`'s own replay (both \
         round to 0.01).\n",
        100.0 * UP,
        100.0 * DOWN,
        100.0 * KEEP
    );
    let names: Vec<String> = real["paths"].as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    for name in names {
        let rows = replay_real(real, &name);
        let gap = rows
            .iter()
            .flat_map(|(_, _, a, b)| {
                [a.mark - b.mark, a.bar_before - b.bar_before, a.heat - b.heat, a.bank_after - b.bank_after]
            })
            .fold(0.0f64, |m, x| m.max(x.abs()));
        let line: Vec<String> = rows
            .iter()
            .map(|(y, rec, s, _)| format!("{:02} {rec} {:.2}/{:.2}/{:.2}", y % 100, s.mark, s.bar_before, s.heat))
            .collect();
        let _ = writeln!(t, "- **{name}** (largest gap {gap:.3}): {}", line.join(", "));
    }
    t
}

/// The same programs in the world, replayed with the world's own ladder:
/// the world's seasons from the first, the first five as warm-up.
pub fn world_paths_text(w: &World, seasons: &[FbsSeason], real: &J, with_log: bool) -> String {
    let mut t = String::new();
    let worth = worths(&ladder(seasons));
    let _ = writeln!(t, "## The bar replayed on the world's programs\n");
    let _ = writeln!(
        t,
        "The same programs in the world, each season's mark from the world's own ladder above{}, the first five \
         seasons as warm-up. Each row is record, mark / bar before / heat, and an F when the head coach was forced \
         out after it.\n",
        if with_log { "" } else { " (without the log: no postseason rungs)" }
    );
    let rows = fire_rows(w, seasons);
    let forced: std::collections::HashSet<(usize, i32)> =
        rows.iter().filter(|r| r.out == Some(Out::Forced)).map(|r| (r.program, r.year)).collect();
    let names: Vec<String> = real["paths"].as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    for name in names {
        let Some(p) = w.programs.iter().find(|p| p.real_name == name) else { continue };
        let mut mine: Vec<&FbsSeason> = seasons.iter().filter(|s| s.program == p.id).collect();
        mine.sort_by_key(|s| s.year);
        let mut bar = Bar::default();
        let mut line = Vec::new();
        for (k, s) in mine.iter().enumerate() {
            let era = fbs_era(s.year);
            let mk = mark(&s.reached(), |m| worth.get(&(era, m)).copied());
            if k < 5 {
                bar.warm(mk);
                continue;
            }
            let st = bar.season(mk);
            let f = if forced.contains(&(p.id, s.year)) { " F" } else { "" };
            line.push(format!(
                "{:02} {}-{} {:.2}/{:.2}/{:.2}{f}",
                s.year % 100,
                s.w,
                s.l,
                st.mark,
                st.bar_before,
                st.heat
            ));
        }
        if !line.is_empty() {
            let _ = writeln!(t, "- **{name}**: {}", line.join(", "));
        }
    }
    t
}

/// The whole world report: the ladders, the replays and the firing tables.
pub fn world_text(w: &World, post: Option<&Posts>) -> String {
    let real_b = real_bar();
    let real_f = real_firings();
    let seasons = fbs_seasons(w, post);
    let rows = fire_rows(w, &seasons);
    let mut t = String::new();
    let _ = writeln!(t, "# The program's bar: the world beside real (lanes PB0 and PB1)\n");
    let with_post = post.is_some() || !stored_years(w).is_empty();
    t += &ladder_text(w, &seasons, with_post, &real_b);
    t += "\n";
    t += &fire_text(&rows, &real_f);
    t += "\n";
    t += &world_paths_text(w, &seasons, &real_b, with_post);
    t += "\n";
    t += &heat_text(w, &rows);
    t += "\n";
    t += &forced_text(w);
    t += "\n";
    t += &changes_text(w);
    t += "\n";
    t += &nfl_text(w);
    t += "\n";
    t += &hs_text(w);
    t += "\n";
    t += &coordinator_text(w);
    t += &rooms_text(w);
    t += "\n";
    t += &stored_text(w, &seasons);
    t
}

/// Why a coordinator's job ended, as the turnover trace groups it.
fn coord_why(ended: &str) -> &'static str {
    match ended {
        "let go by the head coach" => "let go by a kept head coach",
        "fired" => "let go by a kept head coach",
        "let go by the new staff" | "let go by the new head coach" | "let go to make room" => "let go by the new staff",
        "fired during the season" => "fired during the season",
        "left for another job" | "hired by a college" | "promoted" => "left for another job",
        e if e.contains("retired") || e.contains("stepped away") || e.contains("health") => "retired",
        _ => "other",
    }
}

const COORD_WHYS: [&str; 6] = [
    "let go by a kept head coach",
    "left for another job",
    "let go by the new staff",
    "fired during the season",
    "retired",
    "other",
];

/// FBS and NFL coordinator jobs that ended, as a share of the seats a
/// season, by why (lane PB5, beside `docs/trials/coordinator-turnover.md`),
/// and the FBS men let go by a kept head coach by their side's read
/// (`ProgramSeason::sides`) and the season's win share.
pub fn coordinator_text(w: &World) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "## Coordinators (lane PB5)\n");
    let fbs_seats = |y: i32| -> f64 {
        2.0 * w
            .programs
            .iter()
            .filter(|p| p.seasons.iter().any(|s| s.year == y && s.division.unwrap_or(p.division) == Division::FBS))
            .count() as f64
    };
    let nfl_seats = |y: i32| 2.0 * w.nfl_seasons.iter().filter(|s| s.year == y).count() as f64;
    // (level, decade label) -> why -> count; seats by decade.
    let mut ends: BTreeMap<(&str, &str), BTreeMap<&str, u32>> = BTreeMap::new();
    let mut seats: BTreeMap<(&str, &str), f64> = BTreeMap::new();
    let era = |y: i32| match y {
        ..=2005 => None,
        2006..=2015 => Some("2006-15"),
        2016..=2025 => Some("2016-25"),
        _ => Some("2026 on"),
    };
    let years: std::collections::BTreeSet<i32> =
        w.programs.iter().flat_map(|p| p.seasons.iter().map(|s| s.year)).collect();
    let last = years.iter().max().copied().unwrap_or(0);
    for &y in years.iter().filter(|&&y| y < last) {
        if let Some(e) = era(y) {
            *seats.entry(("FBS", e)).or_default() += fbs_seats(y);
            *seats.entry(("NFL", e)).or_default() += nfl_seats(y);
        }
    }
    // Let go by a kept head coach, FBS: by side read band and win share.
    let bands: [(f32, f32, &str); 5] = [
        (-99.0, -1.5, "under -1.5"),
        (-1.5, -0.5, "-1.5 to -0.5"),
        (-0.5, 0.5, "-0.5 to 0.5"),
        (0.5, 1.5, "0.5 to 1.5"),
        (1.5, 99.0, "over 1.5"),
    ];
    let mut by_band: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    let mut by_share: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    for co in &w.coaches {
        for s in &co.history {
            if !matches!(s.role, Role::OffensiveCoordinator | Role::DefensiveCoordinator) {
                continue;
            }
            let Some(e) = era(s.to).filter(|_| s.to < last) else { continue };
            let level = match s.employer {
                Employer::College(p)
                    if w.programs[p]
                        .seasons
                        .iter()
                        .any(|x| x.year == s.to && x.division.unwrap_or(w.programs[p].division) == Division::FBS) =>
                {
                    "FBS"
                }
                Employer::Nfl(_) => "NFL",
                _ => continue,
            };
            *ends.entry((level, e)).or_default().entry(coord_why(s.ended)).or_default() += 1;
        }
    }
    // Every FBS coordinator season, 2016 on, with its program's season: let
    // go by a kept head coach or not.
    for co in &w.coaches {
        let spans = co.history.iter().map(|s| (s.employer, s.role, s.from, s.to, Some(s.ended.to_string())));
        let now = co.job.map(|j| (j.employer, j.role, j.since, last, None));
        for (emp, role, from, to, ended) in spans.chain(now) {
            let side = match role {
                Role::OffensiveCoordinator => 0,
                Role::DefensiveCoordinator => 1,
                _ => continue,
            };
            let Employer::College(p) = emp else { continue };
            for y in (from + 1).max(2016)..=to.min(last - 1) {
                let Some(ps) = w.programs[p].seasons.iter().find(|x| x.year == y) else { continue };
                if ps.division.unwrap_or(w.programs[p].division) != Division::FBS {
                    continue;
                }
                let cut = y == to && ended.as_deref() == Some("let go by the head coach");
                let ended_here = y == to && ended.is_some();
                // Seasons whose head coach was replaced end for other reasons.
                if ended_here && !cut && ended.as_deref().is_some_and(|e| e.contains("new")) {
                    continue;
                }
                let band = match ps.sides {
                    Some(v) => bands.iter().find(|b| v[side] >= b.0 && v[side] < b.1).map_or("none", |b| b.2),
                    None => "none",
                };
                let e = by_band.entry(band).or_default();
                e.0 += 1;
                e.1 += u32::from(cut);
                let wp = ps.wins as f64 / f64::from((ps.wins + ps.losses).max(1));
                let k = ((wp * 10.0).floor() as u32).clamp(2, 8);
                let e = by_share.entry(k).or_default();
                e.0 += 1;
                e.1 += u32::from(cut);
            }
        }
    }
    for level in ["FBS", "NFL"] {
        let _ = writeln!(t, "{level} coordinator jobs that ended, a share of the seats a season:\n");
        let _ = writeln!(t, "| Why | 2006-15 | 2016-25 | 2026 on |\n|---|---|---|---|");
        let mut total = [0.0f64; 3];
        for why in COORD_WHYS {
            let mut row = format!("| {why} |");
            for (k, e) in ["2006-15", "2016-25", "2026 on"].iter().enumerate() {
                let n = ends.get(&(level, *e)).and_then(|m| m.get(why)).copied().unwrap_or(0) as f64;
                let d = seats.get(&(level, *e)).copied().unwrap_or(0.0);
                total[k] += n;
                row += &if d > 0.0 { format!(" {:.1}% |", 100.0 * n / d) } else { " - |".to_string() };
            }
            let _ = writeln!(t, "{row}");
        }
        let mut row = "| **All** |".to_string();
        for (k, e) in ["2006-15", "2016-25", "2026 on"].iter().enumerate() {
            let d = seats.get(&(level, *e)).copied().unwrap_or(0.0);
            row += &if d > 0.0 { format!(" **{:.1}%** |", 100.0 * total[k] / d) } else { " - |".to_string() };
        }
        let _ = writeln!(t, "{row}\n");
    }
    let _ = writeln!(
        t,
        "Real: FBS about 40% of seats a season, about 10% let go by a head coach who stays (`docs/trials/coordinator-turnover.md`, an estimate); NFL 36 of 64 coordinator seats changed in the 2026 cycle with 10 new head coaches (CBS, Fox).\n"
    );
    let _ = writeln!(t, "FBS coordinator seasons from 2016, let go by a kept head coach, by his side's read:\n");
    let _ = writeln!(t, "| Side read | Seasons | Let go |\n|---|---|---|");
    for b in bands.iter().map(|b| b.2).chain(["none"]) {
        if let Some(&(n, c)) = by_band.get(b) {
            let _ = writeln!(t, "| {b} | {n} | {:.1}% |", 100.0 * f64::from(c) / f64::from(n.max(1)));
        }
    }
    let _ = writeln!(t, "\nThe same by the season's win share:\n");
    let _ = writeln!(t, "| Win share | Seasons | Let go |\n|---|---|---|");
    for (k, (n, c)) in &by_share {
        let label = match k {
            2 => "0-29%".to_string(),
            8 => "80%+".to_string(),
            k => format!("{}-{}%", k * 10, k * 10 + 9),
        };
        let _ = writeln!(t, "| {label} | {n} | {:.1}% |", 100.0 * f64::from(*c) / f64::from((*n).max(1)));
    }
    t
}

/// FBS position coach jobs that ended, as a share of the position coach
/// seasons, by why, and the men let go by a kept head coach by their room's
/// read (`side_read::room_read`) and the season's win share (lane PB5,
/// position coaches).
pub fn rooms_text(w: &World) -> String {
    use afm_engine::world::staff::side_read;
    let mut t = String::new();
    let _ = writeln!(t, "## Position coaches (lane PB5)\n");
    let era = |y: i32| match y {
        ..=2005 => None,
        2006..=2015 => Some(0),
        2016..=2025 => Some(1),
        _ => Some(2),
    };
    let years: std::collections::BTreeSet<i32> =
        w.programs.iter().flat_map(|p| p.seasons.iter().map(|s| s.year)).collect();
    let last = years.iter().max().copied().unwrap_or(0);
    let fbs = |p: usize, y: i32| {
        w.programs[p]
            .seasons
            .iter()
            .find(|x| x.year == y)
            .filter(|x| x.division.unwrap_or(w.programs[p].division) == Division::FBS)
    };
    let bands: [(f64, f64, &str); 5] = [
        (-99.0, -1.5, "under -1.5"),
        (-1.5, -0.5, "-1.5 to -0.5"),
        (-0.5, 0.5, "-0.5 to 0.5"),
        (0.5, 1.5, "0.5 to 1.5"),
        (1.5, 99.0, "over 1.5"),
    ];
    // Seasons held (every season of a stint at an FBS program before the
    // last), ends by why, by era; cuts by band and win share from 2016.
    let mut seats = [0u32; 3];
    let mut ends: BTreeMap<&str, [u32; 3]> = BTreeMap::new();
    let mut by_band: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    let mut by_share: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    let mut by_room: BTreeMap<usize, (u32, u32)> = BTreeMap::new();
    for co in &w.coaches {
        let spans = co.history.iter().map(|s| (s.employer, s.role, s.from, s.to, Some(s.ended.to_string())));
        let now = co.job.map(|j| (j.employer, j.role, j.since, last, None));
        for (emp, role, from, to, ended) in spans.chain(now) {
            let Role::PositionCoach(g) = role else { continue };
            let Employer::College(p) = emp else { continue };
            for y in (from + 1)..=to.min(last - 1) {
                let (Some(ps), Some(e)) = (fbs(p, y), era(y)) else { continue };
                seats[e] += 1;
                let ended_here = y == to && ended.is_some();
                if ended_here {
                    ends.entry(coord_why(ended.as_deref().unwrap_or(""))).or_default()[e] += 1;
                }
                if y < 2016 {
                    continue;
                }
                let cut = ended_here && ended.as_deref() == Some("let go by the head coach");
                if ended_here && !cut && ended.as_deref().is_some_and(|e| e.contains("new")) {
                    continue;
                }
                let band = side_read::room_read(ps, g)
                    .and_then(|v| bands.iter().find(|b| v >= b.0 && v < b.1).map(|b| b.2))
                    .unwrap_or("none");
                let x = by_band.entry(band).or_default();
                x.0 += 1;
                x.1 += u32::from(cut);
                let wp = ps.wins as f64 / f64::from((ps.wins + ps.losses).max(1));
                let x = by_share.entry(((wp * 10.0).floor() as u32).clamp(2, 8)).or_default();
                x.0 += 1;
                x.1 += u32::from(cut);
                let x = by_room.entry(g as usize).or_default();
                x.0 += 1;
                x.1 += u32::from(cut);
            }
        }
    }
    let _ = writeln!(t, "FBS position coach jobs that ended, a share of the seasons held:\n");
    let _ = writeln!(t, "| Why | 2006-15 | 2016-25 | 2026 on |\n|---|---|---|---|");
    let mut total = [0u32; 3];
    let pct = |n: u32, d: u32| if d > 0 { format!("{:.1}%", 100.0 * f64::from(n) / f64::from(d)) } else { "-".into() };
    for why in COORD_WHYS {
        let n = ends.get(why).copied().unwrap_or([0; 3]);
        for (t, v) in total.iter_mut().zip(n) {
            *t += v;
        }
        let _ = writeln!(t, "| {why} | {} | {} | {} |", pct(n[0], seats[0]), pct(n[1], seats[1]), pct(n[2], seats[2]));
    }
    let _ = writeln!(
        t,
        "| **All** | **{}** | **{}** | **{}** |\n",
        pct(total[0], seats[0]),
        pct(total[1], seats[1]),
        pct(total[2], seats[2])
    );
    let _ = writeln!(
        t,
        "Real: about 40% of FBS on-field seats change a season (570 of some 1,440 in 2021-22, 247Sports via FootballScoop); no count splits out position coaches let go by a head coach who stays (an estimate: about 10-12%).\n"
    );
    let _ = writeln!(t, "FBS position coach seasons from 2016, let go by a kept head coach, by his room's read:\n");
    let _ = writeln!(t, "| Room read | Seasons | Let go |\n|---|---|---|");
    for b in bands.iter().map(|b| b.2).chain(["none"]) {
        if let Some(&(n, c)) = by_band.get(b) {
            let _ = writeln!(t, "| {b} | {n} | {} |", pct(c, n));
        }
    }
    let _ = writeln!(t, "\nThe same by the season's win share:\n");
    let _ = writeln!(t, "| Win share | Seasons | Let go |\n|---|---|---|");
    for (k, (n, c)) in &by_share {
        let label = match k {
            2 => "0-29%".to_string(),
            8 => "80%+".to_string(),
            k => format!("{}-{}%", k * 10, k * 10 + 9),
        };
        let _ = writeln!(t, "| {label} | {n} | {} |", pct(*c, *n));
    }
    let _ = writeln!(t, "\nThe same by room:\n");
    let _ = writeln!(t, "| Room | Seasons | Let go |\n|---|---|---|");
    for (g, (n, c)) in &by_room {
        let _ = writeln!(t, "| {} | {n} | {} |", Group::ALL[*g].coach_title(), pct(*c, *n));
    }
    t
}

/// The heat bands of `coach_heat.json`.
const HEAT_BANDS: [(f64, f64, &str); 7] = [
    (-1.0, 1e-9, "0"),
    (1e-9, 0.5, "0-0.5"),
    (0.5, 1.0, "0.5-1"),
    (1.0, 1.5, "1-1.5"),
    (1.5, 2.0, "1.5-2"),
    (2.0, 2.5, "2-2.5"),
    (2.5, 99.0, "2.5+"),
];

/// The world's FBS seasons by the heat the stored bar booked for their
/// coach (lane PB2), beside the real ones in `coach_heat.json`: share forced
/// out by heat, from his third season and in his first two.
pub fn heat_text(w: &World, rows: &[FireRow]) -> String {
    let real: J = serde_json::from_str(REAL_HEAT).expect("coach_heat.json");
    let mut t = String::new();
    let _ = writeln!(t, "## Forced out by heat (lane PB2)\n");
    let _ = writeln!(
        t,
        "The heat is the season's shortfall under the program's bar its coach's goodwill bank didn't cover, as \
         the world's bar booked it after the season (`World::bars`); real from `coach_heat.json` (CFBD and \
         Wikipedia, 2010-2025). A season counts from the program's fourth season with a bar."
    );
    let heat = |r: &FireRow| -> Option<f64> {
        let b = w.bars.college.get(r.program)?;
        let i = b.seasons.iter().position(|m| m.year == r.year)?;
        (i >= 3).then(|| b.seasons[i].heat.map(f64::from)).flatten()
    };
    let with: Vec<(&FireRow, f64)> = rows.iter().filter_map(|r| heat(r).map(|h| (r, h))).collect();
    let table = |name: &str, keep: &dyn Fn(i32) -> bool, real: &J| {
        let mut t = String::new();
        let _ = writeln!(t, "\n### {name}\n");
        let _ = writeln!(t, "| Heat | World | Real |");
        let _ = writeln!(t, "|---|---|---|");
        for (lo, hi, band) in HEAT_BANDS {
            let part: Vec<&FireRow> =
                with.iter().filter(|(r, h)| (lo..hi).contains(h) && r.tenure.is_some_and(keep)).map(|x| x.0).collect();
            let _ = writeln!(t, "| {band} | {} | {} |", cell(&rate(&part)), cell(&real[band]));
        }
        t
    };
    t += &table("Third season on", &|k| k >= 3, &real["by_heat_season_3_on"]);
    t += &table("First season", &|k| k == 1, &real["by_heat_and_season"]["1"]);
    t += &table("Second season", &|k| k == 2, &real["by_heat_and_season"]["2"]);
    let all: Vec<&FireRow> = with.iter().map(|x| x.0).collect();
    let _ = writeln!(t, "\nAll seasons read: {}.", cell(&rate(&all)));
    t
}

/// Head coaches forced out a season at every level: each head coach's
/// seasons in the job and the stints that ended forced out (fired, not
/// retained, not renewed), counted over the world's last 25 seasons, in
/// season (fired during the season) and after it, beside real where the
/// repo has it (`coach_firings.json` for the FBS, `coach_firings_lower.json`
/// for the FCS and Divisions II and III).
pub fn forced_text(w: &World) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "## Head coaches forced out a season, by level\n");
    let last = w.year - 1;
    let first = last - 24;
    // Seasons, forced out, of them in season.
    let mut count: BTreeMap<&'static str, (u32, u32, u32)> = BTreeMap::new();
    let level = |e: Employer| -> Option<&'static str> {
        Some(match e {
            Employer::College(p) => match w.programs[p].division {
                Division::FBS => "1 FBS",
                Division::FCS => "2 FCS",
                Division::D2 => "3 Division II",
                Division::NAIA => "4 NAIA",
                Division::D3 => "5 Division III",
                Division::JUCO => "6 Junior colleges",
            },
            Employer::Nfl(_) => "7 NFL",
            Employer::HighSchool(_) => "8 High school",
            Employer::Other(_) => return None,
        })
    };
    for c in &w.coaches {
        let stints = c.history.iter().map(|s| (s.employer, s.role, s.from, Some(s.to), s.ended));
        let now = c.job.iter().map(|j| (j.employer, j.role, j.since, None, ""));
        for (e, role, from, to, ended) in stints.chain(now) {
            let Some(l) = level(e).filter(|_| role == Role::HeadCoach) else { continue };
            let hi = to.unwrap_or(last).min(last);
            let lo = (from + 1).max(first);
            if hi < lo {
                continue;
            }
            let x = count.entry(l).or_default();
            x.0 += (hi - lo + 1) as u32;
            if to.is_some_and(|y| y <= last && y >= first) && out_of(ended) == Some(Out::Forced) {
                x.1 += 1;
                if ended.starts_with("fired during the season") {
                    x.2 += 1;
                }
            }
        }
    }
    let lower = real_lower();
    let real = |l: &str| -> String {
        let key = match l {
            "FBS" => return "9.4% (4.3% / 5.2%)".into(),
            "FCS" => "fcs",
            "Division II" => "d2",
            "Division III" => "d3",
            "NAIA" => "naia",
            _ => return "-".into(),
        };
        let d = &lower["divisions"][key];
        let pct = |k: &str| d[k].as_f64().map_or("-".into(), |x| format!("{:.1}%", 100.0 * x));
        format!("{} ({} / {})", pct("forced_share"), pct("in_season_share"), pct("after_share"))
    };
    let _ = writeln!(
        t,
        "Seasons {first}-{last}. Real: the FBS 2010-2025 (`coach_firings.json`, `coach_heat.json`); the FCS 2012-2025, \
         Divisions II and III 2022-2025 and the NAIA 2023-2025 (`coach_firings_lower.json`, Wikipedia's season pages \
         against CFBD's team counts); in season / after it in brackets. No real table for junior colleges, the NFL or \
         high schools.\n"
    );
    let _ = writeln!(t, "| Level | Head coach seasons | Forced out | A season | In season | After it | Real |");
    let _ = writeln!(t, "|---|---|---|---|---|---|---|");
    let pct = |k: u32, n: u32| if n > 0 { 100.0 * f64::from(k) / f64::from(n) } else { 0.0 };
    for (l, (n, k, i)) in count {
        let _ = writeln!(
            t,
            "| {} | {n} | {k} | {:.1}% | {:.1}% | {:.1}% | {} |",
            &l[2..],
            pct(k, n),
            pct(i, n),
            pct(k - i, n),
            real(&l[2..])
        );
    }
    let (n, titles) = w
        .high_schools
        .iter()
        .flat_map(|h| &h.seasons)
        .filter(|x| (first..=last).contains(&x.year) && x.wins + x.losses > 0)
        .fold((0, 0), |(n, k), x| (n + 1, k + u32::from(x.state_title)));
    let _ = writeln!(
        t,
        "\n{:.1}% of the high school seasons ended with a state title (about 2.5% in a full-size world). A state \
         champion is never fired, so where this is high the high school row can't size `review::HS_SHIFT`.",
        pct(titles, n)
    );
    t
}

/// Every head coach change a season by level and why, and where the men
/// who left for another job went next (the small-college market lane):
/// real all changes from Wikipedia's lists (`listed_share`).
pub fn changes_text(w: &World) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "## Head coach changes a season, by level\n");
    let last = w.year - 1;
    let first = last - 9;
    let level = |e: Employer| -> Option<&'static str> {
        Some(match e {
            Employer::College(p) => match w.programs[p].division {
                Division::FBS => "1 FBS",
                Division::FCS => "2 FCS",
                Division::D2 => "3 Division II",
                Division::NAIA => "4 NAIA",
                Division::D3 => "5 Division III",
                Division::JUCO => "6 Junior colleges",
            },
            Employer::Nfl(_) => "7 NFL",
            Employer::HighSchool(_) => "8 High school",
            Employer::Other(_) => return None,
        })
    };
    let role_name = |r: Role| match r {
        Role::HeadCoach => "head coach",
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => "coordinator",
        Role::PositionCoach(_) => "position coach",
    };
    // Level -> (seasons, [forced, left, retired, resigned, other]).
    let mut count: BTreeMap<&'static str, (u32, [u32; 5])> = BTreeMap::new();
    // Level -> where he went -> count.
    let mut went: BTreeMap<&'static str, BTreeMap<String, u32>> = BTreeMap::new();
    let mut others: BTreeMap<String, u32> = BTreeMap::new();
    let mut came: BTreeMap<&'static str, BTreeMap<&'static str, u32>> = BTreeMap::new();
    for c in &w.coaches {
        let mut jobs: Vec<(Employer, Role, i32, Option<i32>, &str)> =
            c.history.iter().map(|s| (s.employer, s.role, s.from, Some(s.to), s.ended)).collect();
        jobs.extend(c.job.iter().map(|j| (j.employer, j.role, j.since, None, "")));
        for (i, &(e, role, from, to, ended)) in jobs.iter().enumerate() {
            let Some(l) = level(e).filter(|_| role == Role::HeadCoach) else { continue };
            // Where a new head coach came from, as Wikipedia's Previous
            // position reads (a season's hire in the window).
            if from >= first && from <= last && !ended.contains("interim") {
                let prev = i.checked_sub(1).map(|k| jobs[k]);
                let g = match prev {
                    None => "new to coaching",
                    Some(q) if q.0 == e => "same school",
                    Some(q) => match q.0 {
                        Employer::College(_) if q.1 == Role::HeadCoach => "college head coach",
                        Employer::College(_) => "college assistant",
                        Employer::HighSchool(_) => "high school",
                        _ => "pro",
                    },
                };
                *came.entry(l).or_default().entry(g).or_default() += 1;
            }
            let hi = to.unwrap_or(last).min(last);
            let lo = (from + 1).max(first);
            if hi >= lo {
                count.entry(l).or_default().0 += (hi - lo + 1) as u32;
            }
            let Some(y) = to.filter(|&y| y <= last && y >= first) else { continue };
            let Some(out) = out_of(ended) else { continue };
            let k = match out {
                Out::Forced => 0,
                Out::Left => 1,
                Out::Retired => 2,
                Out::Resigned => 3,
                Out::Other => 4,
            };
            count.entry(l).or_default().1[k] += 1;
            if out == Out::Other {
                *others.entry(format!("{} {}", &l[2..], ended)).or_default() += 1;
            }
            if out == Out::Left {
                let next = jobs.get(i + 1).filter(|n| n.2 >= y);
                let to = next.map_or("nothing kept".to_string(), |n| {
                    format!("{} {}", level(n.0).map_or("another league", |x| &x[2..]), role_name(n.1))
                });
                *went.entry(l).or_default().entry(to).or_default() += 1;
            }
        }
    }
    let lower = real_changes();
    let key = |l: &str| match l {
        "FCS" => Some("fcs"),
        "Division II" => Some("d2"),
        "Division III" => Some("d3"),
        "NAIA" => Some("naia"),
        _ => None,
    };
    let real = |l: &str| -> (String, String) {
        let Some(k) = key(l) else {
            return if l == "FBS" { ("18.2%".into(), "6.3%".into()) } else { ("-".into(), "-".into()) };
        };
        let d = &lower["divisions"][k];
        let pct = |x: Option<f64>| x.map_or("-".into(), |x| format!("{:.1}%", 100.0 * x));
        (pct(d["change_share"].as_f64()), pct(d["why"]["hired elsewhere"]["share"].as_f64()))
    };
    let _ = writeln!(
        t,
        "Seasons {first}-{last}. Real: the FBS 2010-2025 (`coach_firings.json`), below it every change \
         Wikipedia's season pages list against CFBD's team counts (`coach_changes_lower.json`: the FCS 2012-2025 \
         but 2014 and 2020, Divisions II and III 2022-2025, the NAIA 2023-2025; interims left out). Real \
         resignations below the FBS (2.5-8.3% a season) hold some moves the pages don't name.\n"
    );
    let _ = writeln!(
        t,
        "| Level | Seasons | All changes | Forced out | Left for another job | Retired | Resigned | Other | Real all | Real left |"
    );
    let _ = writeln!(t, "|---|---|---|---|---|---|---|---|---|---|");
    let pct = |k: u32, n: u32| if n > 0 { 100.0 * f64::from(k) / f64::from(n) } else { 0.0 };
    for (l, (n, k)) in &count {
        let all: u32 = k.iter().sum();
        let (ra, rl) = real(&l[2..]);
        let _ = writeln!(
            t,
            "| {} | {n} | {:.1}% | {:.1}% | {:.1}% | {:.1}% | {:.1}% | {:.1}% | {ra} | {rl} |",
            &l[2..],
            pct(all, *n),
            pct(k[0], *n),
            pct(k[1], *n),
            pct(k[2], *n),
            pct(k[3], *n),
            pct(k[4], *n),
        );
    }
    let _ = writeln!(t, "\n### Where the men who left for another job went\n");
    for (l, m) in &went {
        let all: u32 = m.values().sum();
        let mut v: Vec<_> = m.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        let cells: Vec<String> = v.iter().take(8).map(|(k, n)| format!("{k} {:.0}%", pct(**n, all))).collect();
        let _ = writeln!(t, "- {} ({all}): {}", &l[2..], cells.join(", "));
    }
    let _ = writeln!(
        t,
        "\n### Where each new head coach came from\n\nReal below the FBS from the pages' Previous position \
         (`coach_changes_lower.json`; the FCS's older pages name few), the FBS from `coach_moves.json` (2021-2025: \
         head coaches 49%, assistants 37%, the same school 9%, the NFL 5%; 14% from the same school over 2010-2025, \
         `head_coach_promotions.json`).\n"
    );
    for (l, m) in &came {
        let all: u32 = m.values().sum();
        let mut v: Vec<_> = m.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        let cells: Vec<String> = v.iter().map(|(k, n)| format!("{k} {:.0}%", pct(**n, all))).collect();
        let _ = writeln!(t, "- {} ({all}): {}", &l[2..], cells.join(", "));
        if let Some(k) = key(&l[2..])
            && let Some(o) = lower["divisions"][k]["replacement_from"].as_object()
        {
            let mut r: Vec<(&String, f64)> =
                o.iter().filter(|x| x.0 != "not given").map(|(k, v)| (k, v["n"].as_f64().unwrap_or(0.0))).collect();
            let given: f64 = r.iter().map(|x| x.1).sum();
            r.sort_by(|a, b| b.1.same_cmp(&a.1));
            let cells: Vec<String> = r.iter().map(|(k, n)| format!("{k} {:.0}%", 100.0 * n / given.max(1.0))).collect();
            let _ = writeln!(t, "  - real ({given:.0} named): {}", cells.join(", "));
        }
    }
    t += &promotions_text(w, first, last, level);
    if !others.is_empty() {
        let mut v: Vec<_> = others.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        let cells: Vec<String> = v.iter().take(10).map(|(k, n)| format!("{k} ({n})")).collect();
        let _ = writeln!(t, "\nOther endings: {}", cells.join("; "));
    }
    t
}

/// New head coaches from the team's own staff, by why the job opened
/// (promotions from within): the man before him let go, or gone of his own
/// accord.
fn promotions_text(w: &World, first: i32, last: i32, level: impl Fn(Employer) -> Option<&'static str>) -> String {
    let real: J = serde_json::from_str(REAL_PROMOTIONS).expect("head_coach_promotions.json parses");
    // Each team's head coaches who left: (season, let go).
    let mut left: HashMap<Employer, Vec<(i32, bool)>> = HashMap::new();
    for s in w.coaches.iter().flat_map(|c| &c.history).filter(|s| s.role == Role::HeadCoach) {
        if let Some(out) = out_of(s.ended).filter(|&o| o != Out::Other) {
            left.entry(s.employer).or_default().push((s.to, out == Out::Forced));
        }
    }
    // Level -> [let go, his own accord] -> (hires, own staff, of them position coaches).
    let mut count: BTreeMap<&'static str, [(u32, u32, u32); 2]> = BTreeMap::new();
    for c in &w.coaches {
        let mut jobs: Vec<(Employer, Role, i32, &str)> =
            c.history.iter().map(|s| (s.employer, s.role, s.from, s.ended)).collect();
        jobs.extend(c.job.iter().map(|j| (j.employer, j.role, j.since, "")));
        for (i, &(e, role, from, ended)) in jobs.iter().enumerate() {
            // An interim the school passed over was never its hire.
            let hired = role == Role::HeadCoach && !ended.contains("interim");
            let Some(l) = level(e).filter(|_| hired && from >= first && from <= last) else { continue };
            let before = left.get(&e).and_then(|v| v.iter().filter(|x| x.0 <= from).max_by_key(|x| x.0));
            let Some(&(_, forced)) = before else { continue };
            let prev = i.checked_sub(1).map(|k| jobs[k]).filter(|p| p.0 == e);
            let n = &mut count.entry(l).or_default()[usize::from(!forced)];
            n.0 += 1;
            n.1 += u32::from(prev.is_some());
            n.2 += u32::from(prev.is_some_and(|p| matches!(p.1, Role::PositionCoach(_))));
        }
    }
    let mut t = String::from(
        "\n### Promoted from the team's own staff, by why the job opened\n\nReal from `head_coach_promotions.json`; no \
         count exists for the junior colleges and the high schools.\n\n| Level | Let go: hires | Own staff | Real | Left \
         of his own accord: hires | Own staff | Real | All | Real | Position coaches among them |\n\
         |---|---|---|---|---|---|---|---|---|---|\n",
    );
    let pct = |k: u32, n: u32| if n > 0 { format!("{:.0}%", 100.0 * f64::from(k) / f64::from(n)) } else { "-".into() };
    for (l, [fired, gone]) in &count {
        let key = match &l[2..] {
            "FBS" => "fbs",
            "FCS" => "fcs",
            "Division II" => "d2",
            "NAIA" => "naia",
            "Division III" => "d3",
            "NFL" => "nfl",
            _ => "",
        };
        let share = |forced: Option<bool>| {
            let (mut n, mut k) = (0.0, 0.0);
            for (why, x) in real["levels"][key]["why"].as_object().into_iter().flatten() {
                if why == "other" || forced.is_some_and(|f| f != (why == "forced")) {
                    continue;
                }
                n += x["hires"].as_f64().unwrap_or(0.0);
                k += x["own_staff"].as_f64().unwrap_or(0.0);
            }
            if n > 0.0 { format!("{:.0}%", 100.0 * k / n) } else { "-".to_string() }
        };
        let (n, own) = (fired.0 + gone.0, fired.1 + gone.1);
        let _ = writeln!(
            t,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            &l[2..],
            fired.0,
            pct(fired.1, fired.0),
            share(Some(true)),
            gone.0,
            pct(gone.1, gone.0),
            share(Some(false)),
            pct(own, n),
            share(None),
            pct(fired.2 + gone.2, own),
        );
    }
    t
}

/// The real side alone: the ladder by era and the replay on real paths.
pub fn real_text() -> String {
    let real = real_bar();
    let mut t = String::new();
    let _ = writeln!(t, "# The program's bar: the real side (lane PB0)\n");
    let _ = writeln!(t, "## The real FBS ladder (CFBD 2010-2025, `program_bar.json`)\n");
    let _ = writeln!(t, "| Milestone | BCS 2010-13 | Four teams | Twelve | Twenty-four (projected) |");
    let _ = writeln!(t, "|---|---|---|---|---|");
    for m in MILESTONES {
        let cells: Vec<String> = ["bcs", "four", "twelve", "twenty_four_projected"]
            .iter()
            .map(|e| real["milestone_worth"][e][m].as_f64().map_or("-".into(), |x| format!("{x:.2}")))
            .collect();
        let _ = writeln!(t, "| {m} | {} |", cells.join(" | "));
    }
    t += "\n";
    t += &real_paths_text(&real);
    t
}

// ------------------------------------------------------------ the bar store

/// A share of a sorted list.
fn quantile(v: &[f64], q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v[((v.len() - 1) as f64 * q).round() as usize]
}

/// Each era's FBS rung worths as the world's own store prices them, its
/// seasons averaged.
type EraWorths = BTreeMap<&'static str, ([f64; RUNG_COUNT], [u32; RUNG_COUNT])>;

/// What the world's own bar store keeps (lane PB1): each level's ladder as
/// the world prices it, the bars today, and the bars of the ten real paths'
/// programs season by season.
pub fn stored_text(w: &World, seasons: &[FbsSeason]) -> String {
    let mut t = String::new();
    let _ = writeln!(t, "## The world's own bars (lane PB1)\n");
    if w.bars.ladder.is_empty() {
        let _ = writeln!(t, "The world keeps no bars (a file from before lane PB1 with no seasons to replay).");
        return t;
    }
    let _ = writeln!(
        t,
        "From `World::bars`: each season's mark is its rarest milestone's worth at its level that season (a rule \
         rung's share this season, a results rung's over the level's last ten seasons), the bar moves {:.0}% toward \
         a better mark and {:.0}% toward a worse one, then drifts {:.0}% toward its means (proposed, not confirmed).",
        100.0 * UP,
        100.0 * DOWN,
        100.0 * afm_engine::world::bar::MEANS
    );
    let fbs = BarLevel::College(Division::FBS);
    let mut by_era: EraWorths = BTreeMap::new();
    for r in w.bars.ladder.iter().filter(|r| r.level == fbs) {
        let e = by_era.entry(fbs_era(r.year)).or_insert(([0.0; RUNG_COUNT], [0; RUNG_COUNT]));
        for (i, x) in w.bars.worths(fbs, r.year).iter().enumerate() {
            if let Some(x) = x {
                e.0[i] += x;
                e.1[i] += 1;
            }
        }
    }
    let eras: Vec<(&str, &str)> = ERA_NAMES.iter().copied().filter(|(e, _)| by_era.contains_key(e)).collect();
    let _ = writeln!(t, "\n### The FBS ladder as the world prices it (each era's seasons averaged)\n");
    let heads: Vec<&str> = eras.iter().map(|(_, n)| *n).collect();
    let _ = writeln!(t, "| Rung | {} |", heads.join(" | "));
    let _ = writeln!(t, "|---|{}", "---|".repeat(eras.len()));
    for i in 0..RUNG_COUNT {
        let r = Rung::of(i);
        let cells: Vec<String> = eras
            .iter()
            .map(|(e, _)| {
                let (sum, n) = &by_era[e];
                if n[i] > 0 { format!("{:.2}", sum[i] / f64::from(n[i])) } else { "-".into() }
            })
            .collect();
        if matches!(r, Rung::DivisionTitle | Rung::DistrictTitle) || cells.iter().all(|c| c == "-") {
            continue;
        }
        let _ = writeln!(t, "| {} | {} |", r.words(), cells.join(" | "));
    }
    // The bars today.
    let last = w.bars.ladder.iter().filter(|r| r.level == fbs).map(|r| r.year).max().unwrap_or(0);
    let now: Vec<&FbsSeason> = seasons.iter().filter(|s| s.year == last).collect();
    let bar_of = |p: usize| w.bars.college.get(p).and_then(|b| b.bar).map(f64::from);
    let mut tiers: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for s in &now {
        if let Some(b) = bar_of(s.program) {
            tiers.entry(if s.power { "power" } else { "group of 5" }).or_default().push(b);
        }
    }
    let _ = writeln!(t, "\n### FBS bars after {last}\n");
    let _ = writeln!(t, "| Tier | Programs | Lowest | Quarter | Middle | Three quarters | Highest |");
    let _ = writeln!(t, "|---|---|---|---|---|---|---|");
    for (tier, v) in tiers.iter_mut() {
        v.sort_by(f64::same_cmp);
        let q: Vec<String> = [0.0, 0.25, 0.5, 0.75, 1.0].iter().map(|&x| format!("{:.2}", quantile(v, x))).collect();
        let _ = writeln!(t, "| {tier} | {} | {} |", v.len(), q.join(" | "));
    }
    let mut best: Vec<(f64, &str)> =
        now.iter().filter_map(|s| Some((bar_of(s.program)?, w.programs[s.program].real_name.as_str()))).collect();
    best.sort_by(|a, b| b.0.same_cmp(&a.0));
    let top: Vec<String> = best.iter().take(10).map(|(b, n)| format!("{n} {b:.2}")).collect();
    let _ = writeln!(t, "\nThe ten highest: {}.", top.join(", "));
    // The real paths' programs.
    let _ = writeln!(t, "\n### The real paths' programs, as the world keeps them\n");
    let _ = writeln!(t, "Each season is mark / bar before / means, the last ten seasons, then the bar today.\n");
    let real = real_bar();
    let names: Vec<String> = real["paths"].as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    let f = |x: Option<f32>| x.map_or("-".into(), |x| format!("{x:.2}"));
    for name in names {
        let Some(p) = w.programs.iter().find(|p| p.real_name == name) else { continue };
        let Some(b) = w.bars.college.get(p.id) else { continue };
        let k = b.seasons.len().saturating_sub(10);
        let line: Vec<String> = b.seasons[k..]
            .iter()
            .map(|m| format!("{:02} {:.2}/{}/{}", m.year % 100, m.mark, f(m.bar), f(m.means)))
            .collect();
        let _ = writeln!(t, "- **{name}** (bar {}): {}", f(b.bar), line.join(", "));
    }
    // The NFL and high schools.
    let sorted = |v: Vec<f64>| {
        let mut v = v;
        v.sort_by(f64::same_cmp);
        v
    };
    let nfl = sorted(w.bars.nfl.iter().filter_map(|b| b.bar.map(f64::from)).collect());
    if !nfl.is_empty() {
        let _ = writeln!(
            t,
            "\nNFL clubs' bars today: {} clubs, lowest {:.2}, middle {:.2}, highest {:.2}.",
            nfl.len(),
            quantile(&nfl, 0.0),
            quantile(&nfl, 0.5),
            quantile(&nfl, 1.0)
        );
    }
    let hs = sorted(w.bars.hs.iter().filter_map(|b| b.bar.map(f64::from)).collect());
    if !hs.is_empty() {
        let _ = writeln!(
            t,
            "\nHigh schools' bars today: {} schools, quarter {:.2}, middle {:.2}, three quarters {:.2}, highest {:.2}.",
            hs.len(),
            quantile(&hs, 0.25),
            quantile(&hs, 0.5),
            quantile(&hs, 0.75),
            quantile(&hs, 1.0)
        );
    }
    t
}
