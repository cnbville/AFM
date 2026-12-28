//! Draft data (`draft_class`): the coming NFL draft's whole class with the
//! college numbers the public keeps, for leaderboards and a stat finder.
//! The class is the engine's own (`scouting::public::class`): every declared
//! player and every college player who could still declare, whatever any
//! board or staff thinks of him. Nothing here reads a hidden rating; the
//! public rank shows only as deep as the public's board is published
//! (`board::published_ranks`).
//!
//! The class runs to tens of thousands of men in the fall, so the game
//! filters, ranks and pages it and the screen gets one page: the boards'
//! top four each, or 40 rows of the finder. Each man's numbers for a season
//! are worked out once and kept until a game changes them (`KEPT`,
//! `public::lines_stamp`).
//!
//! `draft_class` takes `season` (a college season; the class stays the
//! coming draft's), `status` ("", "Declared", "Eligible"), `pos`,
//! `division`, `conf`, `q` (name or school), then either `boards` (stat
//! keys) with `qualified`, or `rules` (`{k, op, v}`), `mode` ("all" or
//! "any"), `sort`, `dir` (1 lowest first, -1 highest), `cols` and `page`;
//! `csv` gives every match as a CSV file's text; `catalog` adds the stats'
//! list. Season lines come from the stat book and the open season's
//! charting, as Player analytics reads them: full charting for FBS and FCS,
//! box scores below, a missing number never a zero.

use afm_engine::same::Same;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex};

use afm_engine::calendar::Date;
use afm_engine::world::analytics::{self, Cm};
use afm_engine::world::marks::Tier;
use afm_engine::world::records::Stat;
use afm_engine::world::scouting::{board, public};
use afm_engine::world::tally::depth::Dc;
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use super::{charting, deep, season_place};

/// Every stat Draft data searches: a key, a short label and a title; the
/// workload it needs on a leaderboard and its minimum there; its unit ("r"
/// a rate with two decimals, "%" a percentage, "h" half counts); a minus
/// sign before the key sorts it low first. Lines under `#` are its group.
const CATALOG: &str = r#"
# Receiving
Yac|YAC|Yards after catch|Rec 1
Rec|REC|Receptions|Targets 1
RecYds|YDS|Receiving yards|Targets 1
RecTd|TD|Receiving touchdowns|Targets 1
Yprr|YPRR|Yards per route run|Routes 100|r
CatchRate|Catch %|Catch rate|Targets 25|%
YacR|YAC/R|Yards after catch per reception|Rec 15|r
Yacoe|YACOE|YAC over expected per catch|Rec 15|r
Ypr|Y/REC|Yards per reception|Rec 15|r
Targets|TGT|Receiving targets|Targets 1
TgtShare|TGT %|Team target share|Targets 25|%
TgtRoute|TPRR|Targets per route|Routes 100|%
ContRate|CT %|Contested catch rate|ContTgt 8|%
RAdot|aDOT|Average depth of target|Targets 25|r
AirShare|Air %|Share of team air yards|Targets 25|%
Sep|SEP|Separation at catch|Rec 15|r
EpaTgt|EPA/T|EPA per target|Targets 25|r
-Drop|Drop %|Drop rate|Targets 25|%
-Drops|Drops|Dropped passes|Targets 25
Routes|Routes|Routes run|Routes 1
RecLong|Long|Longest reception|Rec 1
RecYdsG|YDS/G|Receiving yards per game|Games 5|r
ContTgt|Cont TGT|Contested targets|Targets 1
Separation|SEP/T|Separation when targeted|Targets 25|r
FdRoute|1D/RR|First downs per route run|Routes 100|r
TgtRating|RTG/T|Passer rating when targeted|Targets 25|r
# Passing
DeepCmp|Deep %|Deep completion rate|NDeepAtt 20|%
NDeepCmp|Deep CMP|Deep completions|NDeepAtt 1
NDeepAtt|Deep ATT|Deep attempts|Att 1
DeepRate|Deep ATT %|Deep throw rate|Att 75|%
DeepCpoe|Deep CPOE|Deep completion over expected|NDeepAtt 20|%
DeepYpa|Deep Y/A|Yards per deep attempt|NDeepAtt 20|r
CmpPct|CMP %|Completion percentage|Att 75|%
Cmp|CMP|Pass completions|Att 1
Att|ATT|Pass attempts|Att 1
PassYds|YDS|Passing yards|Att 1
PassTd|TD|Passing touchdowns|Att 1
-Int|INT|Interceptions thrown|Att 75
-IntPct|INT %|Interception rate|Att 75|%
TdPct|TD %|Touchdown pass rate|Att 75|%
Ypa|Y/A|Yards per attempt|Att 75|r
Rating|Rating|Passer rating|Att 75|r
Anya|ANY/A|Adjusted net yards per attempt|Att 75|r
EpaDb|EPA/DB|EPA per dropback|Dropbacks 75|r
Cpoe|CPOE|Completion over expected|Att 75|%
Adot|aDOT|Average throw depth|Att 75|r
DbSucc|Success %|Dropback success rate|Dropbacks 75|%
PrsCmp|Prs CMP %|Completion under pressure|Pressured 20|%
PrsYpa|Prs Y/A|Yards per attempt under pressure|Pressured 20|r
-PressSack|P2S %|Pressures converted to sacks|Pressured 20|%
-SackRate|Sack %|Sacks per dropback|Dropbacks 75|%
-TurnoverWorthy|TWP|Turnover-worthy plays|Dropbacks 75
-Twp|TWP %|Turnover-worthy play rate|Dropbacks 75|%
Btt|BTT %|Big-time throw rate|Dropbacks 75|%
-Ttt|TTT|Time to throw in seconds|Att 75|r
PassYdsG|YDS/G|Passing yards per game|Games 5|r
Dropbacks|DB|Dropbacks|Dropbacks 1
Pressured|Prs|Pressured dropbacks|Dropbacks 1
-Sacked|Sacked|Times sacked|Dropbacks 75
Aggr|Tight %|Tight-window throw rate|Att 75|%
Cay|CAY|Air yards per completion|Cmp 50|r
PaRate|PA %|Play-action rate|Dropbacks 75|%
PaEpaDb|PA EPA|Play-action EPA per dropback|Dropbacks 75|r
BlitzRate|Blitz %|Dropbacks against the blitz|Dropbacks 75|%
BlitzEpaDb|Blitz EPA|EPA per dropback against the blitz|Dropbacks 75|r
CleanEpaDb|Clean EPA|EPA from a clean pocket|Dropbacks 75|r
PrsEpaDb|Prs EPA|EPA under pressure|Pressured 20|r
ScrRate|SCR %|Scramble rate|Dropbacks 75|%
ScrYds|SCR YDS|Scramble yards|Dropbacks 1
-PressRate|Prs %|Pressure rate faced|Dropbacks 75|%
# Rushing
RushYds|YDS|Rushing yards|Rush 1
Rush|CAR|Carries|Rush 1
RushTd|TD|Rushing touchdowns|Rush 1
Ypc|Y/C|Yards per carry|Rush 40|r
Yaco|YCO|Yards after contact|Rush 1
YacoC|YCO/C|Yards after contact per carry|Rush 40|r
ForcedMissed|MTF|Missed tackles forced|Touches 1
ExplosiveRuns|EXP|Explosive runs|Rush 1
Explosive|EXP %|Explosive run rate|Rush 40|%
Success|Success %|Rush success rate|Rush 40|%
RFirst|1D %|First downs per carry|Rush 40|%
REpa|EPA/C|EPA per carry|Rush 40|r
Ryoe|RYOE|Yards over expected per carry|Rush 40|r
-Stuff|Stuff %|Stuffed run rate|Rush 40|%
RushLong|Long|Longest run|Rush 1
RushYdsG|YDS/G|Rushing yards per game|Games 5|r
-FumblesLost|FL|Fumbles lost|Touches 30
ScrimYds|YFS|Yards from scrimmage|Touches 1
Touches|Touches|Total carries and catches|Touches 1
RyoeTot|RYOE|Total rush yards over expected|Rush 1
RyoeRate|ROE %|Carries beating expected yards|Rush 40|%
Breakaway|BA %|Share of yards from runs of 15+|Rush 40|%
Elusive|Elusive|Elusive rating|Touches 40|r
Box8Rate|8+ box %|Carries against eight in the box|Rush 40|%
Box8Ypc|8+ Y/C|Yards per carry against a stacked box|Rush 40|r
# Pass rush
Pressure|PR %|Pressure rate|RushSnaps 75|%
Pressures|PR|Pressures|RushSnaps 1
Sacks|Sacks|Sacks|SnapsDef 1|h
SackPerRush|Sack %|Sacks per rush|RushSnaps 75|%
PrWin|Win %|Pass rush win rate|RushSnaps 75|%
QbHits|Hits|Quarterback hits|RushSnaps 1
Hurries|Hurries|Quarterback hurries|RushSnaps 1
-GetOff|Get-off|Get-off time in seconds|RushSnaps 75|r
-Ttp|TTP|Time to pressure in seconds|Pressures 10|r
RushSnaps|Rush|Pass rush snaps|RushSnaps 1
RushWins|Wins|Pass rush wins|RushSnaps 1
Prp|PRP|Pass rush productivity|RushSnaps 75|r
-Unblocked|Free %|Unblocked share of pressures|Pressures 10|%
SpeedShare|Speed %|Rush wins with speed|RushWins 10|%
PowerShare|Power %|Rush wins with power|RushWins 10|%
FinesseShare|Move %|Rush wins with a move|RushWins 10|%
# Coverage
Defended|PD|Passes defended|SnapsDef 1
Pbus|PBU|Pass breakups|SnapsDef 1
Ints|INT|Interceptions caught|SnapsDef 1
BallsPlayed|PD %|Passes defended per target|TgtAllowed 20|%
-CmpA|CMP %|Completion rate allowed|TgtAllowed 20|%
-YdsTgtA|Y/T|Yards allowed per target|TgtAllowed 20|r
-RatingA|Rating|Passer rating allowed|TgtAllowed 20|r
-YdsCov|Y/Cov|Yards per coverage snap|CovSnaps 100|r
-YacA|YAC A|YAC allowed per catch|TgtAllowed 20|r
-TdA|TD A|Touchdowns allowed|TgtAllowed 20
-YdsAllowed|YDS A|Yards allowed|CovSnaps 100
TgtAllowed|TGT|Targets in coverage|CovSnaps 1
CovSnaps|Cov|Coverage snaps|CovSnaps 1
-TgtCov|TGT %|Targets per coverage snap|CovSnaps 100|%
-EpaTgtA|EPA/T A|EPA allowed per target|TgtAllowed 20|r
AdotA|aDOT A|Average target depth in coverage|TgtAllowed 20|r
# Defense
Tackles|TKL|Tackles|SnapsDef 1
Tfl|TFL|Tackles for loss|SnapsDef 1|h
Stops|Stops|Defensive stops|SnapsDef 1
ForcedFumbles|FF|Forced fumbles|SnapsDef 1
Stop|Stop %|Stop rate|SnapsDef 100|%
RunStop|Run stop %|Run stop rate|SnapsDef 100|%
-Miss|Miss %|Missed tackle rate|TackleChances 25|%
-Missed|Missed|Tackles missed|TackleChances 25
TackleChances|Chances|Tackle attempts|SnapsDef 1
# Blocking
Pbe|PBE|Pass blocking efficiency|PbSnaps 100|r
PbWr|PBW %|Pass block win rate|PbSnaps 100|%
-PressAllowed|PR %|Pressure rate allowed|PbSnaps 100|%
-SackAllowed|Sack %|Sack rate allowed|PbSnaps 100|%
RbWin|RBW %|Run block win rate|RbSnaps 100|%
-PressuresAllowed|PR A|Pressures allowed|PbSnaps 100
-SacksAllowed|SK A|Sacks allowed|PbSnaps 100|h
RbWins|RBW|Run block wins|RbSnaps 1
PbSnaps|PB|Pass block snaps|PbSnaps 1
RbSnaps|RB|Run block snaps|RbSnaps 1
# Special teams
ReturnYds|YDS|Return yards|Returns 1
Returns|RET|Kick and punt returns|Returns 1
ReturnTd|TD|Return touchdowns|Returns 1
RetAvg|Y/RET|Yards per return|Returns 5|r
FgPct|FG %|Field goal percentage|FgAtt 5|%
FgAtt|FGA|Field goal attempts|FgAtt 1
FgMade|FGM|Field goals made|FgAtt 1
NetPunt|Net|Net yards per punt|Punts 10|r
Punts|Punts|Punts|Punts 1
# Alignment
SlotRate|Slot %|Offensive snaps in the slot|SnapsOff 100|%
WideRate|Wide %|Offensive snaps split wide|SnapsOff 100|%
InlineRate|Inline %|Inline tight end snaps|SnapsOff 100|%
BackRate|Back %|Snaps in the backfield|SnapsOff 100|%
TackleRate|OT %|Snaps at tackle|SnapsOff 100|%
GuardRate|G %|Snaps at guard|SnapsOff 100|%
CenterRate|C %|Snaps at center|SnapsOff 100|%
BoxRate|Box %|Defensive snaps in the box|SnapsDef 100|%
DSlotRate|Slot %|Snaps over the slot|SnapsDef 100|%
DWideRate|Wide %|Snaps aligned outside|SnapsDef 100|%
DeepSpot|Deep %|Snaps as a deep defender|SnapsDef 100|%
LineRate|Line %|Snaps on the defensive line|SnapsDef 100|%
# Workload
Games|G|Games played|Games 1
SnapsOff|OFF|Offensive snaps|SnapsOff 1
SnapsDef|DEF|Defensive snaps|SnapsDef 1
SnapsSt|ST|Special teams snaps|SnapsSt 1
"#;

#[derive(Clone, Copy)]
enum From {
    Games,
    Stat(Stat),
    Cm(Cm),
    Deep(Dc),
    /// Two numbers added; the bool: the second must be there.
    Sum(&'static str, &'static str, bool),
    None,
}

pub(super) struct Def {
    pub key: &'static str,
    pub short: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    base: usize,
    pub min: f64,
    pub unit: &'static str,
    pub low: bool,
    from: From,
}

/// The rates Draft data reads off a line.
const RATES: &[Cm] = {
    use Cm::*;
    &[
        CmpPct,
        Ypa,
        Rating,
        EpaDb,
        Cpoe,
        Adot,
        TdPct,
        IntPct,
        SackRate,
        Btt,
        Twp,
        PressRate,
        PressSack,
        DeepRate,
        DeepCmp,
        DeepCpoe,
        DeepYpa,
        Anya,
        PrsCmp,
        PrsYpa,
        Ttt,
        DbSucc,
        Ypc,
        YacoC,
        Explosive,
        Success,
        RFirst,
        REpa,
        Stuff,
        Ryoe,
        CatchRate,
        Yprr,
        Ypr,
        Drop,
        YacR,
        TgtRoute,
        RAdot,
        EpaTgt,
        TgtShare,
        AirShare,
        ContRate,
        Yacoe,
        Sep,
        RecYdsG,
        PassYdsG,
        RushYdsG,
        Pressure,
        PrWin,
        SackPerRush,
        Stop,
        Miss,
        RunStop,
        GetOff,
        Ttp,
        YdsCov,
        TgtCov,
        BallsPlayed,
        CmpA,
        RatingA,
        YdsTgtA,
        TdA,
        YacA,
        PressAllowed,
        SackAllowed,
        RbWin,
        PbWr,
        Pbe,
        RetAvg,
        FgPct,
        NetPunt,
        Aggr,
        Cay,
        PaRate,
        PaEpaDb,
        BlitzRate,
        BlitzEpaDb,
        CleanEpaDb,
        PrsEpaDb,
        ScrRate,
        ScrYds,
        RyoeTot,
        RyoeRate,
        Breakaway,
        Elusive,
        Box8Rate,
        Box8Ypc,
        Separation,
        FdRoute,
        TgtRating,
        SlotRate,
        WideRate,
        InlineRate,
        BackRate,
        Prp,
        Unblocked,
        SpeedShare,
        PowerShare,
        FinesseShare,
        EpaTgtA,
        AdotA,
        BoxRate,
        DSlotRate,
        DWideRate,
        DeepSpot,
        LineRate,
        TackleRate,
        GuardRate,
        CenterRate,
    ]
};

/// The rates a box score gives at a level with no charting.
const BOX_RATES: &[Cm] = {
    use Cm::*;
    &[CmpPct, Ypa, Rating, IntPct, TdPct, Ypc, CatchRate, Ypr, RecYdsG, RushYdsG, PassYdsG, FgPct, RetAvg]
};

/// The charting depth a stat-book count needs (Player analytics' rule).
fn required(s: Stat) -> u8 {
    use Stat::*;
    match s {
        SepSum | RushWins | RbWins | SpeedWins | PowerWins | FinesseWins => 3,
        Pressures | PressuresAllowed | RushSnaps | PbSnaps | RbSnaps | SacksAllowed | CovSnaps | TgtAllowed
        | YdsAllowed | Missed | Stops | QbHits | Hurries | Routes | Drops | Pressured | BigTime | TurnoverWorthy
        | XCmp | AirYds | ForcedMissed | Yaco | Yac => 2,
        RushSuccess | ExplosiveRuns | PassEpa | ScrambleEpa | Dropbacks => 1,
        _ => 0,
    }
}

fn from_key(key: &'static str) -> From {
    match key {
        "Games" => return From::Games,
        "NDeepAtt" => return From::Deep(Dc::DeepAtt),
        "NDeepCmp" => return From::Deep(Dc::DeepCmp),
        "ContTgt" => return From::Deep(Dc::ContTgt),
        "Touches" => return From::Sum("Rush", "Rec", false),
        "ScrimYds" => return From::Sum("RushYds", "RecYds", false),
        "Defended" => return From::Sum("Pbus", "Ints", false),
        "TackleChances" => return From::Sum("Tackles", "Missed", true),
        _ => {}
    }
    if let Some(&s) = Stat::ALL.iter().find(|s| s.key() == key) {
        return From::Stat(s);
    }
    if let Some(&cm) = RATES.iter().find(|cm| format!("{cm:?}") == key) {
        return From::Cm(cm);
    }
    From::None
}

pub(super) static DEFS: LazyLock<Vec<Def>> = LazyLock::new(|| {
    let mut group = "";
    let mut out: Vec<(Def, &'static str)> = Vec::new();
    for line in CATALOG.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(g) = line.strip_prefix("# ") {
            group = g;
            continue;
        }
        let mut f = line.split('|');
        let raw = f.next().unwrap_or("");
        let (short, title) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
        let mut work = f.next().unwrap_or("").split(' ');
        let (base, min) = (work.next().unwrap_or(""), work.next().and_then(|m| m.parse().ok()).unwrap_or(0.0));
        let unit = f.next().unwrap_or("");
        let key = raw.trim_start_matches('-');
        let def = Def { key, short, title, group, base: 0, min, unit, low: raw.starts_with('-'), from: from_key(key) };
        out.push((def, base));
    }
    let index: HashMap<&str, usize> = out.iter().enumerate().map(|(k, d)| (d.0.key, k)).collect();
    out.into_iter()
        .enumerate()
        .map(|(k, (mut d, base))| {
            d.base = index.get(base).copied().unwrap_or(k);
            d
        })
        .collect()
});

fn def_index(key: &str) -> Option<usize> {
    DEFS.iter().position(|d| d.key == key)
}

/// The stats' list for the screen, in group order.
fn catalog() -> Value {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for d in DEFS.iter() {
        match groups.last_mut() {
            Some(g) if g.0 == d.group => g.1.push(d.key),
            _ => groups.push((d.group, vec![d.key])),
        }
    }
    json!({
        "groups": groups.iter().map(|g| json!({"name": g.0, "keys": g.1})).collect::<Vec<_>>(),
        "stats": DEFS.iter().map(|d| (d.key.to_string(), json!({
            "short": d.short, "title": d.title, "group": d.group, "base": DEFS[d.base].key,
            "min": d.min, "unit": d.unit, "low": d.low,
        }))).collect::<serde_json::Map<_, _>>(),
    })
}

/// A season's numbers for one man, in `DEFS` order (NaN: not there).
fn values(all: &dyn Fn(Stat) -> f64, games: u32, depth: u8, one: Option<&deep::One<'_>>) -> Box<[f32]> {
    let one = one.filter(|o| !o.depth.is_empty());
    let raw: Vec<f64> = DEFS
        .iter()
        .map(|d| {
            let x = match d.from {
                From::Games => Some(games as f64),
                From::Stat(s) => (required(s) <= depth).then(|| all(s)).map(|v| if v.is_finite() { v } else { 0.0 }),
                From::Cm(cm) => {
                    if analytics::depth(cm) > depth && !(depth == 0 && BOX_RATES.contains(&cm)) {
                        None
                    } else if cm.deep() {
                        one.and_then(|o| cm.value_d(&|k| o.get(k)))
                    } else {
                        cm.value(all, games as f64)
                    }
                }
                From::Deep(dc) => {
                    one.filter(|_| depth > 0 && (dc != Dc::ContTgt || depth >= 2)).map(|o| o.get(dc as u16))
                }
                From::Sum(..) | From::None => None,
            };
            x.filter(|v| v.is_finite()).unwrap_or(f64::NAN)
        })
        .collect();
    let got = |key: &str| def_index(key).map_or(f64::NAN, |k| raw[k]);
    let mut v = raw.clone();
    for (k, d) in DEFS.iter().enumerate() {
        if let From::Sum(a, b, need) = d.from {
            let (x, y) = (got(a), got(b));
            if (need && y.is_nan()) || (x.is_nan() && y.is_nan()) {
                continue;
            }
            v[k] = (if x.is_nan() { 0.0 } else { x }) + (if y.is_nan() { 0.0 } else { y });
        }
    }
    // A man who never blocked or covered a pass allowed nothing: no false
    // "zero allowed" sorting first on a low-first board.
    let sums = v.clone();
    for (k, d) in DEFS.iter().enumerate() {
        if d.low && d.base != k && (sums[d.base].is_nan() || sums[d.base] <= 0.0) {
            v[k] = f64::NAN;
        }
    }
    v.into_iter().map(|x| x as f32).collect()
}

/// One man of the class in a season: where he played it and his numbers.
struct Line {
    school: String,
    conf: String,
    division: &'static str,
    vals: Option<Box<[f32]>>,
}

/// The class's lines for one season, kept until a game changes them.
struct Kept {
    key: (usize, i32, (i32, i32, usize, u64)),
    seasons: Vec<i32>,
    season: i32,
    lines: HashMap<u32, Arc<Line>>,
}

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

/// A world opened: its kept lines go.
pub(super) fn forget() {
    if let Ok(mut k) = KEPT.lock() {
        *k = None;
    }
}

fn world_key(w: &World) -> usize {
    w as *const World as usize ^ w.tally_dir().map_or(0, |p| p.as_os_str().len())
}

/// The college seasons the class has lines in, newest first (seven at most):
/// the season under way first once it has games.
fn seasons_of(w: &World, year: i32, ids: &HashSet<u32>, now_any: bool) -> Vec<i32> {
    let mut years: Vec<i32> = w
        .stats
        .year_index
        .iter()
        .rev()
        .map(|r| r.0)
        .filter(|&y| y < year && w.stats.year(y).iter().any(|r| ids.contains(&r.id) && r.games > 0))
        .take(7)
        .collect();
    if now_any && w.year < year && !years.contains(&w.year) {
        years.insert(0, w.year);
        years.truncate(7);
    }
    years
}

/// The lines of `class` for `season`, from the keep or worked out.
fn lines_for(w: &World, class: &[usize], year: i32, asked: Option<i32>) -> (Vec<i32>, i32, Vec<Arc<Line>>) {
    let ids: HashSet<u32> = class.iter().map(|&i| w.people[i].player.id).collect();
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let key = (world_key(w), year, public::lines_stamp(w));
    if kept.as_ref().is_none_or(|k| k.key != key) {
        let now_any = afm_engine::world::marks::season_now(w, Tier::College, None)
            .iter()
            .any(|l| l.games > 0 && ids.contains(&l.id));
        let seasons = seasons_of(w, year, &ids, now_any);
        *kept =
            Some(Kept { key, season: seasons.first().copied().unwrap_or(year - 1), seasons, lines: HashMap::new() });
    }
    let k = kept.as_mut().expect("kept");
    let season = asked.filter(|s| k.seasons.contains(s)).or_else(|| k.seasons.first().copied()).unwrap_or(year - 1);
    if season != k.season {
        k.season = season;
        k.lines.clear();
    }
    let missing: Vec<usize> =
        class.iter().copied().filter(|&i| !k.lines.contains_key(&w.people[i].player.id)).collect();
    if !missing.is_empty() {
        for (id, line) in work_out(w, &missing, season, year) {
            k.lines.insert(id, Arc::new(line));
        }
    }
    let out = class.iter().filter_map(|&i| k.lines.get(&w.people[i].player.id).cloned()).collect();
    (k.seasons.clone(), season, out)
}

/// Every missing man's line for the season.
fn work_out(w: &World, who: &[usize], season: i32, year: i32) -> Vec<(u32, Line)> {
    let want: HashSet<u32> = who.iter().map(|&i| w.people[i].player.id).collect();
    let open = season == w.tally_open_season();
    let now: HashMap<u32, afm_engine::world::marks::NowLine> = if w.year == season {
        super::analytics::college_now(w)
            .into_iter()
            .filter(|l| want.contains(&l.id) && l.games > 0)
            .map(|l| (l.id, l))
            .collect()
    } else {
        HashMap::new()
    };
    let book: HashMap<u32, &afm_engine::world::records::SeasonRecord> =
        w.stats.year(season).iter().filter(|r| want.contains(&r.id) && r.games > 0).map(|r| (r.id, r)).collect();
    let since: Option<Date> = open.then_some(w.today);
    // A closed season's depth counts are read once for everyone who could
    // be in this draft's class, so a man who declares later is in it.
    let could: HashSet<u32> = w
        .people
        .iter()
        .filter(|p| matches!(p.stage, Stage::College | Stage::Declared) && public::old_enough(p, year))
        .map(|p| p.player.id)
        .collect();
    let src = deep::src(w, Tier::College, season, since, &format!("draft_class {year}"), &|s| could.contains(&s.id));
    who.iter()
        .map(|&i| {
            let p = &w.people[i];
            let id = p.player.id;
            let old = book.get(&id);
            let current = now.get(&id).filter(|_| old.is_none());
            let team = old.map(|r| r.program as usize).or_else(|| current.map(|l| l.team)).or(p.college);
            let place = team.map(|t| season_place(w, t, season));
            let depth = place.and_then(|(d, _)| charting(w, Tier::College, Some(d))).map_or(0, |c| c.depth);
            let one = (depth > 0).then(|| src.one(id)).flatten();
            let vals = if let Some(r) = old {
                Some(values(&|s| r.get(s), r.games as u32, depth, one.as_ref()))
            } else {
                current.map(|l| values(&|s| l.all[s as usize] as f64, l.games, depth, one.as_ref()))
            };
            let line = Line {
                school: team.map_or("Independent".to_string(), |t| w.program_name(t).to_string()),
                conf: place.map(|(_, c)| w.conference_name(c)).unwrap_or_default(),
                division: place.map_or("", |(d, _)| d.name()),
                vals,
            };
            (id, line)
        })
        .collect()
}

/// A man of the class with his season line.
struct Row<'a> {
    i: usize,
    line: &'a Line,
    rank: Option<usize>,
}

impl Row<'_> {
    fn get(&self, k: usize) -> Option<f64> {
        self.line.vals.as_ref().map(|v| v[k] as f64).filter(|x| !x.is_nan())
    }
}

/// A number as the screen shows it, for ties and conditions: two decimals
/// for a rate, one for a percentage or a half count, none for a count.
fn rounded(v: f64, d: &Def) -> f64 {
    let places = match d.unit {
        "r" => 2,
        "" => 0,
        _ => 1,
    };
    let m = 10f64.same_powi(places);
    (v * m).round() / m
}

fn name_order(w: &World, a: &Row, b: &Row) -> std::cmp::Ordering {
    let (p, q) = (&w.people[a.i], &w.people[b.i]);
    p.name.cmp(&q.name).then(p.player.id.cmp(&q.player.id))
}

/// Rows by one stat, the missing last, then by name.
fn order(w: &World, rows: &mut [&Row], k: usize, low_first: bool) {
    rows.sort_by(|a, b| match (a.get(k), b.get(k)) {
        (Some(x), Some(y)) => {
            let o = if low_first { x.same_cmp(&y) } else { y.same_cmp(&x) };
            o.then_with(|| name_order(w, a, b))
        }
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => name_order(w, a, b),
    });
}

struct Rule {
    k: usize,
    op: String,
    v: f64,
}

impl Rule {
    fn holds(&self, r: &Row) -> bool {
        let Some(x) = r.get(self.k) else { return false };
        let x = rounded(x, &DEFS[self.k]);
        match self.op.as_str() {
            "present" => true,
            ">=" => x >= self.v,
            "<=" => x <= self.v,
            ">" => x > self.v,
            "<" => x < self.v,
            "=" => x == self.v,
            _ => false,
        }
    }
}

fn rules_of(args: &Value) -> Vec<Rule> {
    args["rules"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|r| {
                    let k = def_index(r["k"].as_str()?)?;
                    let op = r["op"].as_str()?.to_string();
                    let v = match &r["v"] {
                        Value::Number(n) => n.as_f64(),
                        Value::String(s) => s.trim().parse().ok(),
                        _ => None,
                    };
                    match (op.as_str(), v) {
                        ("present", _) => Some(Rule { k, op, v: 0.0 }),
                        (_, Some(v)) if v.is_finite() => Some(Rule { k, op, v }),
                        _ => None,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

fn keys_of(args: &Value, field: &str) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for k in args[field].as_array().into_iter().flatten().filter_map(|k| k.as_str().and_then(def_index)) {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

fn status_of(w: &World, i: usize) -> &'static str {
    if w.people[i].stage == Stage::Declared { "Declared" } else { "Eligible" }
}

fn brief(w: &World, r: &Row) -> Value {
    let p = &w.people[r.i];
    json!({
        "id": p.player.id, "name": p.name, "pos": p.player.position.name(),
        "school": r.line.school, "conf": r.line.conf, "division": r.line.division,
        "status": status_of(w, r.i), "rank": r.rank.map(|n| n + 1),
    })
}

fn num(v: Option<f64>, d: &Def) -> Value {
    v.map_or(Value::Null, |x| json!(rounded(x, d)))
}

/// A CSV cell: quoted, and a text that a spreadsheet would read as a
/// formula starts with an apostrophe.
fn cell(s: &str) -> String {
    let s = if s.trim_start().starts_with(['=', '+', '@', '-']) { format!("'{s}") } else { s.to_string() };
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// The rows on one page of the finder.
const PER_PAGE: usize = 40;

pub fn read(w: &World, args: &Value) -> Value {
    let year = public::draft_year(w);
    let class = public::class(w);
    let asked =
        args["season"].as_i64().filter(|_| args["year"].as_i64().is_none_or(|y| y == year as i64)).map(|s| s as i32);
    let (seasons, season, lines) = lines_for(w, &class, year, asked);
    let ranks = board::published_ranks(w);
    let rows: Vec<Row> = class
        .iter()
        .zip(&lines)
        .map(|(&i, line)| Row { i, line, rank: ranks.get(&w.people[i].player.id).copied() })
        .collect();
    let declared = class.iter().filter(|&&i| w.people[i].stage == Stage::Declared).count();
    let with = rows.iter().filter(|r| r.line.vals.is_some()).count();
    // The menus' choices, from the whole class.
    let choices = |f: &dyn Fn(&Row) -> String| {
        let mut v: Vec<String> =
            rows.iter().map(f).filter(|s| !s.is_empty()).collect::<HashSet<_>>().into_iter().collect();
        v.sort();
        v
    };
    let mut divisions: Vec<&str> =
        rows.iter().map(|r| r.line.division).filter(|s| !s.is_empty()).collect::<HashSet<_>>().into_iter().collect();
    divisions.sort_by_key(|n| (afm_engine::world::data::Division::parse(n).map_or(9, |x| x as usize), *n));
    let options = json!({
        "pos": choices(&|r| w.people[r.i].player.position.name().to_string()),
        "division": divisions,
        "conf": choices(&|r| r.line.conf.clone()),
    });
    let text = |f: &str| args[f].as_str().unwrap_or("").to_string();
    let (status, pos, division, conf) = (text("status"), text("pos"), text("division"), text("conf"));
    let q = text("q").trim().to_lowercase();
    let picked: Vec<&Row> = rows
        .iter()
        .filter(|r| {
            let p = &w.people[r.i];
            (status.is_empty() || status_of(w, r.i) == status)
                && (pos.is_empty() || p.player.position.name() == pos)
                && (division.is_empty() || r.line.division == division)
                && (conf.is_empty() || r.line.conf == conf)
                && (q.is_empty() || format!("{} {}", p.name, r.line.school).to_lowercase().contains(&q)) // text: a search matches without case
        })
        .collect();
    let mut out = json!({
        "year": year, "season": season, "seasons": seasons, "count": rows.len(), "declared": declared,
        "with_stats": with, "shown": picked.len(), "options": options,
    });
    if args["catalog"].as_bool() == Some(true) {
        out["catalog"] = catalog();
    }
    if let Some(boards) = args.get("boards").filter(|b| b.is_array()) {
        let qualified = args["qualified"].as_bool().unwrap_or(true);
        let list: Vec<Value> = keys_of(&json!({ "b": boards }), "b")
            .into_iter()
            .map(|k| {
                let d = &DEFS[k];
                let need = if qualified { d.min } else { d.min.min(1.0) };
                let mut on: Vec<&Row> = picked
                    .iter()
                    .copied()
                    .filter(|r| r.get(k).is_some() && r.get(d.base).is_some_and(|b| b >= need))
                    .collect();
                order(w, &mut on, k, d.low);
                let top: Vec<Value> = on
                    .iter()
                    .take(4)
                    .map(|r| json!({ "p": brief(w, r), "v": num(r.get(k), d), "base": num(r.get(d.base), &DEFS[d.base]) }))
                    .collect();
                json!({ "key": d.key, "n": on.len(), "need": need, "top": top })
            })
            .collect();
        out["boards"] = Value::Array(list);
        return out;
    }
    // The finder: conditions, one stat to rank by, the columns to show.
    let rules = rules_of(args);
    let any = args["mode"].as_str() == Some("any");
    let mut found: Vec<&Row> = picked
        .into_iter()
        .filter(|r| {
            rules.is_empty() || if any { rules.iter().any(|x| x.holds(r)) } else { rules.iter().all(|x| x.holds(r)) }
        })
        .collect();
    let sort = args["sort"].as_str().and_then(def_index).unwrap_or(0);
    let low_first = args["dir"].as_i64().map_or(DEFS[sort].low, |d| d > 0);
    order(w, &mut found, sort, low_first);
    let mut cols = keys_of(args, "cols");
    if cols.is_empty() {
        cols.push(sort);
    }
    if args["csv"].as_bool() == Some(true) {
        let mut head: Vec<String> =
            ["Draft", "Season", "Player", "Position", "School", "Division", "Conference", "Status", "Public rank"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        head.extend(
            cols.iter().map(|&k| format!("{}{}", DEFS[k].title, if DEFS[k].unit == "%" { " (%)" } else { "" })),
        );
        let mut csv: Vec<String> = vec![head.iter().map(|s| cell(s)).collect::<Vec<_>>().join(",")];
        for r in &found {
            let p = &w.people[r.i];
            let mut f: Vec<String> = vec![
                year.to_string(),
                season.to_string(),
                p.name.clone(),
                p.player.position.name().to_string(),
                r.line.school.clone(),
                r.line.division.to_string(),
                r.line.conf.clone(),
                status_of(w, r.i).to_string(),
                r.rank.map_or(String::new(), |n| (n + 1).to_string()),
            ];
            f.extend(cols.iter().map(|&k| r.get(k).map_or(String::new(), |v| rounded(v, &DEFS[k]).to_string())));
            csv.push(f.iter().map(|s| cell(s)).collect::<Vec<_>>().join(","));
        }
        out["csv"] = Value::String(csv.join("\r\n"));
        return out;
    }
    let total = found.len();
    let pages = total.div_ceil(PER_PAGE).max(1);
    let page = (args["page"].as_u64().unwrap_or(0) as usize).min(pages - 1);
    let shown: Vec<Value> = found
        .iter()
        .skip(page * PER_PAGE)
        .take(PER_PAGE)
        .map(|r| json!({ "p": brief(w, r), "vals": cols.iter().map(|&k| num(r.get(k), &DEFS[k])).collect::<Vec<_>>() }))
        .collect();
    out["total"] = total.into();
    out["page"] = page.into();
    out["per"] = PER_PAGE.into();
    out["cols"] = cols.iter().map(|&k| DEFS[k].key).collect::<Vec<_>>().into();
    out["rows"] = Value::Array(shown);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every stat in the list is read from something, and every workload
    /// it names is a stat in the list.
    #[test]
    fn every_stat_resolves() {
        assert_eq!(DEFS.len(), 171);
        for d in DEFS.iter() {
            assert!(!matches!(d.from, From::None), "{} reads nothing", d.key);
        }
        let mut keys = HashSet::new();
        for line in CATALOG.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let base = line.split('|').nth(3).and_then(|w| w.split(' ').next()).unwrap_or("");
            assert!(def_index(base).is_some(), "{line}: its workload {base} isn't a stat");
            assert!(keys.insert(line.split('|').next().unwrap_or("").trim_start_matches('-')), "{line} twice");
        }
    }

    /// A box-score line keeps its zeros, leaves the charted numbers out,
    /// adds the sums and never shows a "zero allowed" for a man who never
    /// blocked.
    #[test]
    fn a_box_score_line() {
        let all = |s: Stat| match s {
            Stat::Rush => 10.0,
            Stat::RushYds => 50.0,
            Stat::Rec => 0.0,
            Stat::Tackles => 3.0,
            _ => 0.0,
        };
        let v = values(&all, 4, 0, None);
        let at = |k: &str| v[def_index(k).expect(k)] as f64;
        assert_eq!(at("Rush"), 10.0);
        assert_eq!(at("Rec"), 0.0);
        assert_eq!(at("Touches"), 10.0);
        assert_eq!(at("ScrimYds"), 50.0);
        assert_eq!(at("Games"), 4.0);
        assert!(at("Yaco").is_nan(), "yards after contact need charting");
        assert!(at("TackleChances").is_nan(), "missed tackles need charting");
        assert!(at("SacksAllowed").is_nan());
        assert!(at("Ypc") > 4.99 && at("Ypc") < 5.01);
    }

    #[test]
    fn a_csv_cell_never_runs_as_a_formula() {
        assert_eq!(cell("=SUM(A1)"), "\"'=SUM(A1)\"");
        assert_eq!(cell("O\"Neil"), "\"O\"\"Neil\"");
        assert_eq!(cell("-3.5"), "\"'-3.5\"");
    }
}
