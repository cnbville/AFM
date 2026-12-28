//! The player page's Worth tab (`worth_view`, value model step 6): what a
//! man is worth in team points a game over the next man up, read from the
//! nightly value tables (`crates/afm-engine/data/value/`) and your staff's
//! reads of him, at your level, at his job, in your systems.
//!
//! - His worth: your staff's read of every skill the job counts, each along
//!   the table's curve, as a range (how far the reads can be off, added up),
//!   with the ladder's word and how sure the read is.
//! - The ladder: the real starters at his position across your level, each
//!   at his job by his true ratings, cut at 25%, 60%, 90% and 98% (proposed,
//!   not confirmed).
//! - What sets him apart: each skill against a typical starter at the job,
//!   in points a game, with "Elite at the job" at or above the level's elite
//!   mark (`norms`); the pairs the tables hold past luck at his job.
//! - The same man in your other systems, and why, from the same numbers.
//! - To your team: his worth minus his own backup's at the job (or, for a
//!   man who isn't yours, against the man who holds the job for you).
//! - Your room at his position, and every starter of yours over his own
//!   next man up.
//!
//! Exact numbers come from his true ratings and only under the sandbox's
//! truth switch (`World::truth_on`).

use afm_engine::same::Same;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use afm_engine::attributes::Attr;
use afm_engine::body::{Body, body_now};
use afm_engine::player::{Level, Player};
use afm_engine::positions::Position;
use afm_engine::spots::Spot;
use afm_engine::world::coach::Group;
use afm_engine::world::norms::{self, Pool, Rated};
use afm_engine::world::systems::Installed;
use afm_engine::world::{World, division_level};
use serde_json::{Value, json};

use super::{FRONT, Job, OFFENSE, Pick, RATING_REACH, SHELL, Tables, curve, kinds_of, level_name, level_words, tables};
use crate::lane_ratings::attrs::in_play;
use crate::reads;
use crate::views::{self, TeamRef};
use crate::{Reply, lane_ratings::marks_cached};
use afm_engine::text::lower;

const SPREADS: &str = include_str!("../../../../../afm-engine/data/value/spreads.csv");
const SECOND: &str = include_str!("../../../../../afm-engine/data/value/second.csv");

/// How far a read's middle can sit from the truth, as a share of its half
/// width: the reads lean up to 0.6 of it (`reads::range`). Each skill's
/// lean is its own, so the range adds them as independent errors
/// (proposed, not confirmed).
const READ_LEAN: f64 = 0.6;
/// The ladder's marks: shares of the level's starters at his position
/// below each (proposed, not confirmed).
const LADDER: [f64; 4] = [0.25, 0.60, 0.90, 0.98];
/// How much of the way from "good" to the third mark reads as "near" it.
const NEAR: f64 = 0.6;
/// A skill that moves his worth by less than this (points a game) isn't
/// named as setting him apart.
const APART: f64 = 0.02;

/// One job's words: the job, the room's short tag and the bar's label.
const JOBS: [(&str, &str, &str, &str); 24] = [
    ("QB1", "quarterback", "starter", "QB"),
    ("RB1", "running back", "starter", "RB"),
    ("FB", "fullback", "fullback", "FB"),
    ("X", "X receiver", "X", "X"),
    ("Z", "Z receiver", "Z", "Z"),
    ("SLOT", "slot receiver", "slot", "SLOT"),
    ("TE1", "tight end", "starter", "TE"),
    ("LT", "left tackle", "left", "LT"),
    ("LG", "left guard", "left", "LG"),
    ("C", "center", "center", "C"),
    ("RG", "right guard", "right", "RG"),
    ("RT", "right tackle", "right", "RT"),
    ("EDGE1", "edge rusher", "edge", "EDGE"),
    ("EDGE2", "edge rusher", "edge", "EDGE"),
    ("DT1", "defensive tackle", "tackle", "DT"),
    ("DT2", "defensive tackle", "tackle", "DT"),
    ("SAM", "Sam linebacker", "Sam", "SAM"),
    ("MIKE", "Mike linebacker", "Mike", "MIKE"),
    ("WILL", "Will linebacker", "Will", "WILL"),
    ("CB1", "outside corner", "outside", "CB"),
    ("CB2", "outside corner", "outside", "CB"),
    ("NCB", "nickel corner", "slot", "NCB"),
    ("FS", "free safety", "free", "FS"),
    ("SS", "strong safety", "strong", "SS"),
];

fn job_words(role: &str) -> (&'static str, &'static str, &'static str) {
    JOBS.iter().find(|j| j.0 == role).map_or(("his job", "", ""), |j| (j.1, j.2, j.3))
}

/// The level's starters at a position, as the ladder's heading says them.
fn starters_words(pos: Position) -> &'static str {
    match pos {
        Position::QB => "starting quarterbacks",
        Position::RB => "starting backs",
        Position::WR => "starting receivers",
        Position::TE => "starting tight ends",
        Position::OT => "starting tackles",
        Position::IOL => "starting interior linemen",
        Position::EDGE => "starting edge rushers",
        Position::DT => "starting defensive tackles",
        Position::LB => "starting linebackers",
        Position::CB => "starting corners",
        Position::S => "starting safeties",
        _ => "starters",
    }
}

fn room_words(pos: Position) -> &'static str {
    match pos {
        Position::QB => "Quarterback room",
        Position::RB => "Running back room",
        Position::WR => "Receiver room",
        Position::TE => "Tight end room",
        Position::OT => "Tackle room",
        Position::IOL => "Interior line room",
        Position::EDGE => "Edge room",
        Position::DT => "Defensive tackle room",
        Position::LB => "Linebacker room",
        Position::CB => "Corner room",
        Position::S => "Safety room",
        _ => "Room",
    }
}

/// The third and fourth marks' names by level.
fn top_marks(level: Level) -> [&'static str; 2] {
    match level {
        Level::NFL => ["Pro Bowl", "All-Pro"],
        Level::HS => ["All-state", "Elite"],
        _ => ["All-conference", "Elite"],
    }
}

// ---- the tables this tab reads on top of `worth.rs`'s ----

#[derive(Default)]
struct More {
    /// (level, position, input): the starters' spread.
    spreads: HashMap<(String, String, String), f64>,
    /// Pairs that hold past luck: (level, what, lean).
    pairs: Vec<(String, String, f64)>,
}

fn more() -> &'static More {
    static M: OnceLock<More> = OnceLock::new();
    M.get_or_init(|| {
        let mut m = More::default();
        for r in super::rows(SPREADS) {
            m.spreads.insert(
                (r["level"].to_string(), r["position"].to_string(), r["input"].to_string()),
                super::num(&r, "sd"),
            );
        }
        // `what` is quoted and has no commas inside it.
        for l in SECOND.lines().filter(|l| !l.starts_with('#') && !l.starts_with("level,")) {
            let parts: Vec<&str> = l.split(',').collect();
            if parts.len() < 9 || parts[8].trim() != "yes" {
                continue;
            }
            let lean = parts[5].parse::<f64>().unwrap_or(0.0);
            m.pairs.push((parts[0].to_string(), parts[1].trim_matches('"').to_string(), lean));
        }
        m
    })
}

// ---- one job made ready to read many men ----

/// A job's inputs, looked up once: every rating's curve, the body's, and
/// the job's worth for a typical starter over a typical backup.
#[derive(Clone)]
struct Ready {
    role: String,
    pos: Position,
    typical: f64,
    /// The level's own next man up at this job in the world, over the
    /// tables' typical backup (`ladder`): every number shown is over him.
    zero: f64,
    /// The level's own typical starter at this job in the world, over its
    /// next man up (`ladder`): what "a typical starter" means in the words.
    /// The tables' typical starter over their backup where the level has
    /// too few men to read.
    start: f64,
    attrs: Vec<(Attr, super::In, f64)>,
    /// The level's own typical starter's rating in each of `attrs`, in its
    /// order: the middle of the same starters the ladder reads. Every skill
    /// shown "against a typical starter" reads against him, and a skill
    /// nobody of yours has seen counts as his. The tables' typical starter
    /// (the rig's) where the level has too few men to read.
    at: Vec<f64>,
    body: Vec<(usize, super::In)>,
}

fn ready(t: &Tables, level: &'static str, role: &str, pick: &Pick, pos: Position) -> Ready {
    let job = Job { t, level, role: role.to_string(), pick };
    let m = more();
    let attrs: Vec<(Attr, super::In, f64)> = Attr::ALL
        .iter()
        .filter_map(|&a| {
            let name = format!("{a:?}");
            let i = job.input(&name)?;
            let sd = m.spreads.get(&(level.to_string(), pos.name().to_string(), name)).copied().unwrap_or(0.0);
            Some((a, i, sd))
        })
        .collect();
    let body = ["Height", "Weight", "Arm"].iter().enumerate().filter_map(|(n, b)| Some((n, job.input(b)?))).collect();
    let typical = job.typical();
    let at = attrs.iter().map(|y| y.1.starter).collect();
    Ready { role: role.to_string(), pos, typical, zero: 0.0, start: typical, attrs, at, body }
}

/// His body's numbers and their reaches, in the tables' order.
fn body_x(b: &Body) -> [(f64, f64); 3] {
    [(b.height, super::HEIGHT_REACH), (b.weight, super::WEIGHT_SHARE * b.weight), (b.arm, super::ARM_REACH)]
}

impl Ready {
    fn body_sum(&self, b: &Body) -> f64 {
        let x = body_x(b);
        self.body.iter().map(|&(n, i)| curve(i, x[n].0, x[n].1)).sum()
    }

    /// His true worth at the job, over the level's next man up.
    fn truth(&self, p: &Player) -> f64 {
        self.raw(p) - self.zero
    }

    /// The level's own typical starter's rating in a skill the job counts.
    fn start_at(&self, a: Attr) -> Option<f64> {
        self.attrs.iter().position(|y| y.0 == a).map(|n| self.at[n])
    }

    /// A rating's worth at the job over the level's own typical starter's
    /// rating in that skill.
    fn over_start(&self, a: Attr, x: f64) -> Option<f64> {
        let n = self.attrs.iter().position(|y| y.0 == a)?;
        let i = self.attrs[n].1;
        Some(curve(i, x, RATING_REACH) - curve(i, self.at[n], RATING_REACH))
    }

    /// His true worth at the job over the tables' typical backup.
    fn raw(&self, p: &Player) -> f64 {
        let b = body_now(p);
        self.typical
            + self.attrs.iter().map(|&(a, i, _)| curve(i, p.attributes.get(a), RATING_REACH)).sum::<f64>()
            + self.body_sum(&b)
    }

    /// Your read of his worth at the job, None when nobody of yours has
    /// seen a skill the job counts.
    fn read(&self, w: &World, k: usize) -> Option<Est> {
        let s = reads::seen(w, k);
        let b = body_now(&w.people[k].player);
        let (mut mid, mut var, mut seen, mut mine) = (self.typical - self.zero, 0.0, 0usize, 0usize);
        let mut parts: Vec<(Attr, f64, f64)> = Vec::new();
        for (&(a, i, sd), &at) in self.attrs.iter().zip(&self.at) {
            let ix = a.index();
            let own = s.mine_attrs.get(ix).copied().flatten();
            let r = own.or(s.attrs.get(ix).copied().flatten());
            match r {
                Some((lo, hi)) => {
                    seen += 1;
                    mine += usize::from(own.is_some());
                    let x = (lo as f64 + hi as f64) / 2.0;
                    let h = READ_LEAN * (hi as f64 - lo as f64) / 2.0;
                    let c = curve(i, x, RATING_REACH);
                    mid += c;
                    let e = (curve(i, x + h, RATING_REACH) - curve(i, x - h, RATING_REACH)) / 2.0;
                    var += e * e;
                    parts.push((a, x, c - curve(i, at, RATING_REACH)));
                }
                None => {
                    // Not seen: the level's own typical starter's number, as
                    // unsure as the starters at his position are spread.
                    mid += curve(i, at, RATING_REACH);
                    let e = i.slope.abs() * sd;
                    var += e * e;
                }
            }
        }
        if seen == 0 {
            return None;
        }
        mid += self.body_sum(&b);
        Some(Est { mid, half: var.sqrt(), seen, mine: mine * 2 > seen, parts })
    }
}

/// A read of a man's worth: its middle, how far it can be off, how many of
/// the job's skills were seen (and whether most were your own reads), and
/// each seen skill's read and its worth over the level's own typical
/// starter's rating in it (`Ready::at`).
struct Est {
    mid: f64,
    half: f64,
    seen: usize,
    mine: bool,
    parts: Vec<(Attr, f64, f64)>,
}

fn r2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn range(e: &Est) -> Value {
    json!([r2(e.mid - e.half), r2(e.mid + e.half)])
}

/// A difference of two reads: the middles' gap, the errors added.
fn gap(a: &Est, b: &Est) -> Value {
    let (m, h) = (a.mid - b.mid, (a.half * a.half + b.half * b.half).sqrt());
    json!([r2(m - h), r2(m + h)])
}

// ---- the seat ----

struct Seat {
    lvl: Level,
    level: &'static str,
    inst: Option<Installed>,
    team: Option<TeamRef>,
}

fn seat(w: &World, k: usize) -> Seat {
    let mine = views::mine(w);
    let team = mine.or_else(|| views::team_of(w, &w.people[k]));
    let (lvl, inst) = match team {
        Some(TeamRef::Nfl(t)) => (Level::NFL, w.clubs.get(t).map(|c| c.installed)),
        Some(TeamRef::College(j)) => (division_level(w.programs[j].division), Some(w.programs[j].installed)),
        Some(TeamRef::HighSchool(_)) => (Level::HS, None),
        _ => match w.people[k].stage {
            afm_engine::world::Stage::Pro => (Level::NFL, None),
            afm_engine::world::Stage::College | afm_engine::world::Stage::Declared => (Level::FBS, None),
            _ => (Level::HS, None),
        },
    };
    let team = mine.filter(|t| !matches!(t, TeamRef::Other(_)));
    Seat { lvl, level: level_name(lvl), inst, team }
}

/// The level's own pool for the attribute marks.
fn pool(w: &World, s: &Seat, k: usize) -> Option<Pool> {
    match s.team {
        Some(TeamRef::College(j)) => Some(Pool::College(norms::tier(w.programs[j].division))),
        Some(TeamRef::Nfl(_)) => Some(Pool::Nfl),
        _ => norms::pool_of(w, k),
    }
}

fn yours_pick(inst: Option<Installed>, offense: bool) -> Pick {
    let by_kind = kinds_of(offense)
        .into_iter()
        .map(|(kind, _, _)| {
            let v = match (kind, inst) {
                ("offense", Some(i)) => OFFENSE[i.off.min(4)].0.to_string(),
                ("front", Some(i)) => FRONT[i.front.min(1)].0.to_string(),
                ("shell", Some(i)) => SHELL[i.shell.min(3)].0.to_string(),
                _ => "all".to_string(),
            };
            (kind, v)
        })
        .collect();
    Pick { by_kind }
}

fn pick_key(p: &Pick) -> String {
    p.by_kind.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(";")
}

fn offense(pos: Position) -> bool {
    matches!(pos, Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL)
}

/// The jobs the tables have at a position, in the tables' order.
fn roles_at(t: &Tables, level: &str, pos: Position) -> Vec<String> {
    t.men.iter().filter(|m| m.level == level && m.position == pos.name()).map(|m| m.role.clone()).collect()
}

// ---- the ladder ----

/// How many of each team's men at the position the ladder reads for this
/// job: the jobs that share its name (both outside corners, both edges),
/// or every job at the position where each has its own (the three
/// interior linemen, the three linebackers).
fn ladder_n(roles: &[String], role: &str) -> usize {
    let name = job_words(role).0;
    let same = roles.iter().filter(|x| job_words(x).0 == name).count();
    if same > 1 { same } else { roles.len().max(1) }
}

/// The level's starters at this job by their true ratings: each team's
/// best men at his position (`ladder_n`), cut at `LADDER`, the level's own
/// next man up (the middle of each team's next men after them) and its own
/// typical starter (the middle of the starters, in worth and in each skill
/// the job counts). The tables measure worth
/// over a typical backup on a typical team, a rig built at the level's
/// typical ratings, and a world's men sit where its own recruiting and
/// growth put them (a small world's classes feed every college roster from
/// a fraction of the boys), so the marks, the words and every number shown
/// read the world's own men. The marks never sit below the next man up and
/// always climb. Kept for the day.
#[derive(Clone)]
struct Ladder {
    marks: [f64; 4],
    zero: f64,
    /// The middle starter, over the next man up.
    start: f64,
    /// The starters' middle rating in each skill the job counts, in the
    /// order of `Ready::attrs`.
    at: Vec<f64>,
}

fn ladder(w: &World, s: &Seat, r: &Ready, pick: &Pick, starters: usize) -> Option<Ladder> {
    static CACHE: Mutex<Option<HashMap<String, Option<Ladder>>>> = Mutex::new(None);
    let key = format!("{}|{:?}|{:?}|{}|{}|{}", w.options.seed, w.moment(), s.lvl, r.role, r.pos.name(), pick_key(pick));
    {
        let g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = g.as_ref().and_then(|m| m.get(&key)) {
            return v.clone();
        }
    }
    let teams: Vec<TeamRef> = match s.lvl {
        Level::NFL => (0..w.clubs.len()).map(TeamRef::Nfl).collect(),
        Level::HS => (0..w.high_schools.len()).map(TeamRef::HighSchool).collect(),
        l => (0..w.programs.len())
            .filter(|&j| division_level(w.programs[j].division) == l)
            .map(TeamRef::College)
            .collect(),
    };
    let n = starters.max(1);
    let (mut all, mut next): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut skills: Vec<Vec<f64>> = vec![Vec::new(); r.attrs.len()];
    for t in teams {
        let mut men: Vec<(f64, usize)> = views::roster_people(w, t)
            .into_iter()
            .filter(|&k| w.people[k].player.position == r.pos)
            .map(|k| (r.raw(&w.people[k].player), k))
            .collect();
        men.sort_by(|a, b| b.0.same_cmp(&a.0));
        next.extend(men.iter().skip(n).take(n).map(|x| x.0));
        for &(v, k) in men.iter().take(n) {
            all.push(v);
            let a = &w.people[k].player.attributes;
            for (col, y) in skills.iter_mut().zip(&r.attrs) {
                col.push(a.get(y.0));
            }
        }
    }
    let out = (all.len() >= 20 && next.len() >= 10).then(|| {
        let at = skills
            .iter_mut()
            .map(|col| {
                col.sort_by(|a, b| a.same_cmp(b));
                col[col.len() / 2]
            })
            .collect();
        all.sort_by(|a, b| a.same_cmp(b));
        next.sort_by(|a, b| a.same_cmp(b));
        let zero = next[next.len() / 2];
        let start = all[all.len() / 2] - zero;
        let mut marks = LADDER.map(|q| all[((all.len() - 1) as f64 * q).round() as usize] - zero);
        let mut floor = 0.0_f64;
        for x in marks.iter_mut() {
            *x = x.max(floor);
            floor = *x + 0.05;
        }
        Ladder { marks, zero, start, at }
    });
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() > 256 {
        m.clear();
    }
    m.insert(key, out.clone());
    out
}

/// A job read over the world's own next man up, and its ladder's marks.
type Anchored = (Ready, Option<[f64; 4]>);

/// A job read over the world's own next man up, and its ladder.
fn anchored(w: &World, s: &Seat, t: &Tables, role: &str, pick: &Pick, pos: Position) -> Anchored {
    let mut r = ready(t, s.level, role, pick, pos);
    let l = ladder(w, s, &r, pick, ladder_n(&roles_at(t, s.level, pos), role));
    let marks = l.as_ref().map(|l| l.marks);
    if let Some(l) = l {
        r.zero = l.zero;
        r.start = l.start;
        r.at = l.at;
    }
    (r, marks)
}

/// The world's own next man up at a job and its typical starter over him
/// (`ladder`), with that starter's rating in each skill the job counts,
/// for the man at `k` read from your seat: the one anchor the Attributes
/// tab and the Worth tab both read.
pub(super) fn world_anchor(
    w: &World,
    k: usize,
    t: &Tables,
    role: &str,
    pick: &Pick,
    pos: Position,
) -> (f64, f64, Vec<(Attr, f64)>) {
    let r = anchored(w, &seat(w, k), t, role, pick, pos).0;
    let at = r.attrs.iter().zip(&r.at).map(|(y, &x)| (y.0, x)).collect();
    (r.zero, r.start, at)
}

/// Every job at every level, every system pooled: the tables' typical
/// starter over their typical backup, and the world's own next man up and
/// typical starter over the same backup (`worth_anchor_check`).
pub(crate) fn anchors_report(w: &World) -> String {
    let t = tables();
    let mut out = String::from("level,role,position,tables_starter,world_next,world_starter,world_starter_over_next\n");
    for lvl in [Level::FBS, Level::FCS, Level::NFL, Level::HS] {
        let s = Seat { lvl, level: level_name(lvl), inst: None, team: None };
        for m in t.men.iter().filter(|m| m.level == s.level) {
            let Some(pos) = Position::ALL.into_iter().find(|p| p.name() == m.position) else { continue };
            let pick = yours_pick(None, offense(pos));
            let (r, l) = anchored(w, &s, t, &m.role, &pick, pos);
            let (next, start) = if l.is_some() { (r.zero, r.zero + r.start) } else { (f64::NAN, f64::NAN) };
            out.push_str(&format!(
                "{},{},{},{:.2},{:.2},{:.2},{:.2}\n",
                s.level,
                m.role,
                m.position,
                r.typical,
                next,
                start,
                start - next
            ));
        }
    }
    out
}

fn ladder_word(v: f64, m: &[f64; 4], lvl: Level) -> String {
    let [third, fourth] = top_marks(lvl);
    if v < 0.0 {
        "Below the next man up".into()
    } else if v < m[0] {
        "Backup level".into()
    } else if v < m[1] {
        "Okay starter".into()
    } else if v < m[2] {
        if v >= m[1] + NEAR * (m[2] - m[1]) {
            format!("Good starter, near {}", lower(third))
        } else {
            "Good starter".into()
        }
    } else if v < m[3] {
        third.into()
    } else {
        fourth.into()
    }
}

// ---- your room ----

/// Your men at a position in your depth chart's order, with the jobs the
/// first ones play and the next man up.
struct Room {
    men: Vec<usize>,
    /// The job each man is read at: a starter's own, a backup's by his spot.
    role: Vec<String>,
    starters: usize,
}

/// A spot that names one job outright.
fn spot_role(s: Spot) -> Option<&'static str> {
    match s {
        Spot::QB => Some("QB1"),
        Spot::RB => Some("RB1"),
        Spot::FB => Some("FB"),
        Spot::C => Some("C"),
        Spot::LT => Some("LT"),
        Spot::RT => Some("RT"),
        Spot::NB => Some("NCB"),
        Spot::SAM => Some("SAM"),
        Spot::MLB => Some("MIKE"),
        Spot::OLB => Some("WILL"),
        Spot::FS => Some("FS"),
        Spot::SS => Some("SS"),
        _ => None,
    }
}

fn depth_ids(w: &World) -> HashMap<String, Vec<u32>> {
    let d = views::depth(w);
    let mut out = HashMap::new();
    for p in d["positions"].as_array().into_iter().flatten() {
        let ids = p["players"].as_array().into_iter().flatten().filter_map(|r| r["id"].as_u64()).map(|x| x as u32);
        out.insert(p["pos"].as_str().unwrap_or("").to_string(), ids.collect());
    }
    out
}

fn room(w: &World, t: &Tables, level: &str, pos: Position, depth: &HashMap<String, Vec<u32>>) -> Room {
    let roles = roles_at(t, level, pos);
    let men: Vec<usize> =
        depth.get(pos.name()).into_iter().flatten().filter_map(|&id| views::person_index(w, id)).collect();
    let starters = roles.len().min(men.len());
    let mut role: Vec<Option<String>> = vec![None; men.len()];
    let mut free: Vec<String> = roles.clone();
    // Starters whose spot names a job take it, the rest fill in order.
    for i in 0..starters {
        if let Some(r) = spot_role(w.people[men[i]].player.spot)
            && let Some(at) = free.iter().position(|x| x == r)
        {
            role[i] = Some(free.remove(at));
        }
    }
    for slot in role.iter_mut().take(starters) {
        if slot.is_none() && !free.is_empty() {
            *slot = Some(free.remove(0));
        }
    }
    let role = role
        .into_iter()
        .enumerate()
        .map(|(i, r)| {
            r.unwrap_or_else(|| {
                let s = super::role_of_spot(w.people[men[i]].player.spot);
                if roles.iter().any(|x| x == s) { s.to_string() } else { roles.first().cloned().unwrap_or_default() }
            })
        })
        .collect();
    Room { men, role, starters }
}

/// A name's suffix (Jr., III) stays with the last name.
fn is_suffix(x: &str) -> bool {
    matches!(x.trim_end_matches('.').to_ascii_lowercase().as_str(), "jr" | "sr" | "ii" | "iii" | "iv" | "v")
}

fn short_name(n: &str) -> String {
    let words: Vec<&str> = n.split_whitespace().collect();
    match words.as_slice() {
        [f, rest @ ..] if !rest.is_empty() && !rest.iter().all(|x| is_suffix(x)) => {
            format!("{}. {}", f.chars().next().unwrap_or(' '), rest.join(" "))
        }
        _ => n.to_string(),
    }
}

fn last_name(n: &str) -> String {
    let words: Vec<&str> = n.split_whitespace().collect();
    let cut = words.iter().rposition(|x| !is_suffix(x)).unwrap_or(0);
    words.get(cut).map_or_else(|| n.to_string(), |x| x.to_string())
}

// ---- the view ----

struct Ctx<'a> {
    w: &'a World,
    t: &'a Tables,
    s: &'a Seat,
    pick: &'a Pick,
    readies: HashMap<(String, Position), Anchored>,
}

impl Ctx<'_> {
    fn ready(&mut self, role: &str, pos: Position) -> &Ready {
        &self.anchor(role, pos).0
    }

    /// The ladder's marks for a job, over the world's next man up.
    fn marks(&mut self, role: &str, pos: Position) -> Option<[f64; 4]> {
        self.anchor(role, pos).1
    }

    fn anchor(&mut self, role: &str, pos: Position) -> &Anchored {
        let (w, s, t, pick) = (self.w, self.s, self.t, self.pick);
        self.readies.entry((role.to_string(), pos)).or_insert_with(|| anchored(w, s, t, role, pick, pos))
    }
}

fn skill_short(a: Attr, pos: Position) -> String {
    crate::lane_help::job_short(a, pos).map_or_else(|| lower(a.label()), str::to_string)
}

fn and_list(v: &[String]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        _ => format!("{} and {}", v[..v.len() - 1].join(", "), v[v.len() - 1]),
    }
}

fn pts(x: f64) -> String {
    format!("{}{:.1}", if x >= 0.0 { "+" } else { "−" }, x.abs())
}

/// The job he is read at: the one asked for, his own in your room, else
/// the one his spot names.
fn role_for(w: &World, args: &Value, roles: &[String], k: usize, my_room: Option<&Room>) -> String {
    let at = my_room.and_then(|r| r.men.iter().position(|&m| m == k));
    let asked = args.get("role").and_then(Value::as_str).filter(|r| roles.iter().any(|x| x == r));
    match (asked, at, my_room) {
        (Some(r), _, _) => r.to_string(),
        (None, Some(i), Some(rm)) => rm.role[i].clone(),
        _ => {
            let r = super::role_of_spot(w.people[k].player.spot);
            if roles.iter().any(|x| x == r) { r.to_string() } else { roles[0].clone() }
        }
    }
}

/// How many skills the note at the top of his page names.
const LOWEST: usize = 3;

/// The note at the top of the player page (`worth_low`, Cain 2026-12-20:
/// "a small pop-up at the top profile page that tells me the lowest
/// attribute worths"): the skills in play at his job that are worth least
/// against the level's own typical starter there (`Ready::at`), by your
/// staff's reads, the same numbers as the Worth tab's "What sets him
/// apart". Under the truth switch it also sends the lowest by his true
/// ratings, which can be other skills. Only the job's own tables and the
/// day's kept ladder are read, so it is quick enough for every page.
pub(crate) fn low(w: &World, args: &Value) -> Reply {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    let k = views::person_index(w, id).ok_or("That player is no longer in football.")?;
    let p = &w.people[k];
    let pos = p.player.position;
    if pos.is_specialist() {
        return Ok(
            json!({ "none": "The value tables measure the 24 jobs of the offense and defense, not the kickers, punters and snappers." }),
        );
    }
    let t = tables();
    let s = seat(w, k);
    let roles = roles_at(t, s.level, pos);
    if roles.is_empty() {
        return Ok(json!({ "none": "The value tables have no job for his position." }));
    }
    let pick = yours_pick(s.inst, offense(pos));
    let my_room = s.team.map(|_| room(w, t, s.level, pos, &depth_ids(w)));
    let role = role_for(w, args, &roles, k, my_room.as_ref());
    let (job, _, _) = job_words(&role);
    let r = anchored(w, &s, t, &role, &pick, pos).0;
    let play = in_play(pos);
    let starter = |a: Attr| r.start_at(a).unwrap_or(0.0);
    let row = |a: Attr, his: f64, c: f64| {
        json!({
            "key": a.key(),
            "label": a.label(),
            "what": crate::lane_help::job_short(a, pos),
            "his": his.round(),
            "starter": starter(a).round(),
            "pts": r2(c),
        })
    };
    let read: Option<Vec<Value>> = r.read(w, k).map(|e| {
        let mut v: Vec<&(Attr, f64, f64)> = e.parts.iter().filter(|x| play.contains(&x.0)).collect();
        v.sort_by(|a, b| a.2.same_cmp(&b.2));
        v.into_iter().take(LOWEST).map(|&(a, x, c)| row(a, x, c)).collect()
    });
    let truth = w.truth_on().then(|| {
        let mut v: Vec<(Attr, f64, f64)> = r
            .attrs
            .iter()
            .filter(|x| play.contains(&x.0))
            .map(|&(a, _, _)| {
                let x = p.player.attributes.get(a);
                (a, x, r.over_start(a, x).unwrap_or(0.0))
            })
            .collect();
        v.sort_by(|a, b| a.2.same_cmp(&b.2));
        v.into_iter().take(LOWEST).map(|(a, x, c)| row(a, x, c)).collect::<Vec<_>>()
    });
    Ok(json!({
        "id": id,
        "job": job,
        "role": role,
        "level_words": level_words(s.level),
        "low": read,
        "truth": truth,
    }))
}

pub(crate) fn view(w: &World, args: &Value) -> Reply {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    let k = views::person_index(w, id).ok_or("That player is no longer in football.")?;
    let p = &w.people[k];
    let pos = p.player.position;
    if pos.is_specialist() {
        return Ok(
            json!({ "none": "The value tables measure the 24 jobs of the offense and defense, not the kickers, punters and snappers." }),
        );
    }
    let t = tables();
    let s = seat(w, k);
    let roles = roles_at(t, s.level, pos);
    if roles.is_empty() {
        return Ok(json!({ "none": "The value tables have no job for his position." }));
    }
    let off = offense(pos);
    let pick = yours_pick(s.inst, off);
    let truth = w.truth_on();
    let mut cx = Ctx { w, t, s: &s, pick: &pick, readies: HashMap::new() };

    // Your room at his position and his place in it.
    let depth = s.team.map(|_| depth_ids(w)).unwrap_or_default();
    let my_room = s.team.map(|_| room(w, t, s.level, pos, &depth));
    let role = role_for(w, args, &roles, k, my_room.as_ref());
    let (job, _, _) = job_words(&role);
    let r = cx.ready(&role, pos);
    let est = r.read(w, k);
    let truth_pts = truth.then(|| r2(r.truth(&p.player)));
    let marks = cx.marks(&role, pos);
    let (typical, zero, start) = (cx.ready(&role, pos).typical, cx.ready(&role, pos).zero, cx.ready(&role, pos).start);

    // The read box: whose, the range, the word, how sure.
    let seen = reads::seen(w, k);
    let reader = match (&est, s.team) {
        (Some(e), _) if e.mine => "Your own read".to_string(),
        (_, Some(TeamRef::College(j))) if views::team_of(w, p) == s.team => w.programs[j].position_coaches
            [Group::of(pos) as usize]
            .map_or("Your staff's read".to_string(), |_| format!("Your {}'s read", Group::of(pos).coach_title())),
        _ => "Your staff's read".to_string(),
    };
    let step = marks.map_or(start * 0.4, |m| (m[1] - m[0]).max(0.1));
    let looks = seen.looks + seen.mine_looks;
    let sure = est.as_ref().map(|e| {
        let r = e.half / step;
        let word = if r < 0.3 {
            "high"
        } else if r < 0.7 {
            "medium"
        } else {
            "low"
        };
        let n = cx.ready(&role, pos).attrs.iter().filter(|x| in_play(pos).contains(&x.0)).count();
        let why = if looks > 0 {
            format!("{looks} look{} in his file", if looks == 1 { "" } else { "s" })
        } else {
            format!("{} of the job's skills read", e.seen.min(n.max(e.seen)))
        };
        json!({ "word": word, "why": why })
    });
    let word = est.as_ref().map(|e| match &marks {
        Some(m) => ladder_word(e.mid, m, s.lvl),
        None => super::man_word(e.mid, start).to_string(),
    });
    let truth_word = truth
        .then(|| marks.as_ref().map(|m| ladder_word(r2(r_truth(&mut cx, &role, pos, &p.player)), m, s.lvl)))
        .flatten();
    let [third, fourth] = top_marks(s.lvl);
    let ladder_json = marks.map(|m| {
        json!({
            "marks": [
                { "at": 0.0, "label": "Next man up" },
                { "at": r2(m[0]), "label": "Okay starter" },
                { "at": r2(m[1]), "label": "Good starter" },
                { "at": r2(m[2]), "label": third },
                { "at": r2(m[3]), "label": fourth },
            ],
            "among": format!("{} {}", level_words_short(s.lvl), starters_words(pos)),
        })
    });

    // What sets him apart: each seen skill in play against a typical
    // starter at the job, and the pairs that hold at it.
    let pool = pool(w, &s, k);
    let play = in_play(pos);
    let apart: Vec<Value> = est
        .as_ref()
        .map(|e| {
            let mut v: Vec<&(Attr, f64, f64)> =
                e.parts.iter().filter(|x| play.contains(&x.0) && x.2.abs() >= APART).collect();
            v.sort_by(|a, b| b.2.same_cmp(&a.2));
            let up = v.iter().filter(|x| x.2 > 0.0).take(5);
            let down = v.iter().rev().filter(|x| x.2 < 0.0).take(3).collect::<Vec<_>>().into_iter().rev();
            let r = &cx.readies.get(&(role.clone(), pos)).expect("ready").0;
            up.chain(down)
                .map(|&&(a, x, c)| {
                    let starter = r.start_at(a).unwrap_or(0.0);
                    let elite = pool.and_then(|pl| marks_cached(w, pl, pos, Rated::Attr(a))).map(|m| m.elite);
                    let his = truth.then(|| r.over_start(a, p.player.attributes.get(a)).map(r2));
                    json!({
                        "key": a.key(),
                        "label": a.label(),
                        "what": crate::lane_help::job_short(a, pos),
                        "his": x.round(),
                        "starter": starter.round(),
                        "elite": elite.is_some_and(|m| x >= m),
                        "pts": r2(c),
                        "truth": his.flatten(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let pairs = pairs_at(&mut cx, &role, pos, k, est.as_ref(), my_room.as_ref());

    // The same man in your other systems.
    let mut systems: Vec<Value> = Vec::new();
    // The kind of system that swings him most: (kind, best, worst, yours).
    #[derive(Clone)]
    struct Alt {
        name: String,
        mid: f64,
        through: String,
    }
    let mut swing: Option<(String, Alt, Alt, Option<f64>)> = None;
    for (kind, label, list) in kinds_of(off) {
        let yours = pick.by_kind.iter().find(|x| x.0 == kind).map(|x| x.1.clone()).unwrap_or_default();
        let mut rows = Vec::new();
        let mut alts: Vec<Alt> = Vec::new();
        let mut your_mid = None;
        for (key, name) in list {
            let mut alt = Pick { by_kind: pick.by_kind.clone() };
            for x in alt.by_kind.iter_mut().filter(|x| x.0 == kind) {
                x.1 = key.to_string();
            }
            let (ra, _) = anchored(w, &s, t, &role, &alt, pos);
            let e = ra.read(w, k);
            let tr = truth.then(|| r2(ra.truth(&p.player)));
            if let (Some(e), Some(ey)) = (&e, &est) {
                // Which of his skills in play moves most between yours and this one.
                // The job's own swing there, over that system's next man up.
                let shift = (ra.typical - ra.zero) - (typical - zero);
                let mut through = format!(
                    "because {} {job} counts for {} there",
                    if job.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" },
                    if shift > 0.0 { "more" } else { "less" }
                );
                let mut top = shift.abs();
                let here = &cx.ready(&role, pos).attrs;
                for &(a, x, _) in ey.parts.iter().filter(|x| play.contains(&x.0)) {
                    if let (Some(i), Some(h)) = (ra.attrs.iter().find(|y| y.0 == a), here.iter().find(|y| y.0 == a)) {
                        let d = curve(i.1, x, RATING_REACH) - curve(h.1, x, RATING_REACH);
                        if d.abs() > top {
                            top = d.abs();
                            through = format!("through his {}", lower(a.label()));
                        }
                    }
                }
                if *key == yours {
                    your_mid = Some(e.mid);
                }
                alts.push(Alt { name: name.to_string(), mid: e.mid, through });
            }
            rows.push(json!({
                "label": name,
                "yours": *key == yours,
                "range": e.as_ref().map(range),
                "truth": tr,
            }));
        }
        let hi = alts.iter().enumerate().max_by(|a, b| a.1.mid.same_cmp(&b.1.mid)).map(|x| x.0);
        let lo = alts.iter().enumerate().min_by(|a, b| a.1.mid.same_cmp(&b.1.mid)).map(|x| x.0);
        if let (Some(hi), Some(lo)) = (hi, lo) {
            let gap = alts[hi].mid - alts[lo].mid;
            if swing.as_ref().is_none_or(|x| gap > x.1.mid - x.2.mid) {
                swing = Some((lower(label), alts[hi].clone(), alts[lo].clone(), your_mid));
            }
        }
        systems.push(json!({ "kind": kind, "label": label, "rows": rows }));
    }

    // Why, in your staff's words, from the same numbers.
    let mut why: Vec<String> = Vec::new();
    if let Some(e) = &est {
        let mut v: Vec<&(Attr, f64, f64)> = e.parts.iter().filter(|x| play.contains(&x.0)).collect();
        v.sort_by(|a, b| b.2.same_cmp(&a.2));
        let up: Vec<String> = v
            .iter()
            .filter(|x| x.2 >= APART)
            .take(2)
            .map(|x| format!("{} ({})", lower(x.0.label()), skill_short(x.0, pos)))
            .collect();
        let down: Vec<String> = v.iter().rev().filter(|x| x.2 <= -APART).take(2).map(|x| lower(x.0.label())).collect();
        if up.is_empty() {
            why.push(format!("Nowhere above a typical starter at {job} by enough to count."));
        } else {
            why.push(format!("Above a typical starter at {job} most in his {}.", and_list(&up)));
        }
        if !down.is_empty() {
            why.push(format!("Short of one in his {}.", and_list(&down)));
        }
        if let Some((kind, best, worst, yours)) = &swing {
            let gap = best.mid - worst.mid;
            match yours {
                _ if gap < 0.1 => why.push(format!("He is worth about the same in every {kind} system.")),
                Some(y) if best.mid - y >= 0.1 => why.push(format!(
                    "Of the {kind} systems, {} would get about {:.1} a game more out of him than yours, mostly {}.",
                    best.name,
                    best.mid - y,
                    best.through
                )),
                Some(y) => why.push(format!(
                    "Of the {kind} systems, yours suits him about best; {} would take about {:.1} a game off him, mostly {}.",
                    worst.name,
                    y - worst.mid,
                    worst.through
                )),
                None => why.push(format!(
                    "Of the {kind} systems, {} suits him best and {} least, about {:.1} a game apart.",
                    best.name, worst.name, gap
                )),
            }
        }
    }

    // To your team.
    let to_team = to_team(&mut cx, &role, pos, k, est.as_ref(), my_room.as_ref());

    // Your room and every starter of yours.
    let room_json = my_room.as_ref().map(|rm| room_view(&mut cx, pos, k, rm, est.as_ref(), &role));
    let across = s.team.map(|_| across(&mut cx, k, &depth));

    let m = t.measured.get(s.level).cloned();
    Ok(json!({
        "id": id,
        "name": p.name,
        "level": s.level,
        "level_words": level_words(s.level),
        "measured": m,
        "truth": truth,
        "job": job,
        "role": role,
        "roles": roles.iter().map(|r| json!({ "key": r, "label": super::role_words(r) })).collect::<Vec<_>>(),
        "reader": reader,
        "range": est.as_ref().map(range),
        "pts": truth_pts,
        "word": word,
        "truth_word": truth_word,
        "sure": sure,
        "over": format!("Over the typical {} next man up at {job}{}", level_words_short(s.lvl), if s.inst.is_some() { ", in your systems" } else { "" }),
        "ladder": ladder_json,
        "apart": apart,
        "pairs": pairs,
        "systems": systems,
        "why": why,
        "to_team": to_team,
        "room": room_json,
        "across": across,
    }))
}

fn r_truth(cx: &mut Ctx, role: &str, pos: Position, p: &Player) -> f64 {
    cx.ready(role, pos).truth(p)
}

fn level_words_short(l: Level) -> &'static str {
    match l {
        Level::NFL => "NFL",
        Level::HS => "high school",
        Level::FBS => "FBS",
        Level::FCS => "FCS",
        Level::SmallCollege => "small college",
    }
}

/// The pairs that hold past luck at his job: his own two skills, or his
/// with a teammate's at the job beside him (the man who holds it for you).
fn pairs_at(cx: &mut Ctx, role: &str, pos: Position, k: usize, est: Option<&Est>, room: Option<&Room>) -> Vec<Value> {
    let w = cx.w;
    let level = cx.s.level;
    let truth = w.truth_on();
    let mut out = Vec::new();
    let label = |input: &str| -> String {
        Attr::ALL.iter().find(|a| format!("{a:?}") == input).map_or_else(
            || match input {
                "Height" => "height".to_string(),
                "Weight" => "weight".to_string(),
                "Arm" => "arm length".to_string(),
                x => x.to_string(),
            },
            |a| a.label().to_string(),
        )
    };
    let group = match pos {
        Position::CB => "the corners'",
        Position::WR => "the receivers'",
        Position::S => "the safeties'",
        Position::LB => "the linebackers'",
        _ => "",
    };
    for (lv, what, lean) in &more().pairs {
        if lv != level {
            continue;
        }
        // "the corners' spread in ManCoverage": the room's together.
        if what.starts_with("the ") {
            if group.is_empty() || !what.starts_with(group) {
                continue;
            }
            let words = what
                .split_whitespace()
                .map(|x| if x.chars().any(|c| c.is_uppercase()) { label(x) } else { x.to_string() })
                .collect::<Vec<_>>()
                .join(" ");
            let line = if what.contains(" spread in ") {
                let skill = label(what.rsplit(' ').next().unwrap_or(""));
                if *lean > 0.0 {
                    format!(
                        "{}: a room even in {skill} pays more than one with the same total bunched in one man.",
                        upper(&words)
                    )
                } else {
                    format!("{}: one more man good at {skill} adds a little less once the others are.", upper(&words))
                }
            } else {
                format!("{}.", upper(&words))
            };
            out.push(json!({ "line": line, "pts": Value::Null, "truth": Value::Null }));
            continue;
        }
        let Some((a, b)) = what.split_once(" with ") else { continue };
        let (Some((ra, ia)), Some((rb, ib))) = (a.split_once(' '), b.split_once(' ')) else { continue };
        if ia.contains(':') || ib.contains(':') || (ra != role && rb != role) {
            continue;
        }
        // The other man: himself, or the one who holds that job for you.
        let mate = if ra == rb {
            Some(k)
        } else {
            let other = if ra == role { rb } else { ra };
            room.and_then(|_| holder(cx, other))
        };
        let both = |cx: &mut Ctx, use_truth: bool| -> Option<f64> {
            let (ka, kb) = if ra == role { (k, mate?) } else { (mate?, k) };
            let da = dev(cx, ra, ia, ka, use_truth, est.filter(|_| ka == k))?;
            let db = dev(cx, rb, ib, kb, use_truth, est.filter(|_| kb == k))?;
            Some(lean * da * db)
        };
        let v = both(cx, false);
        let tv = if truth { both(cx, true) } else { None };
        let line = if ra == rb {
            format!(
                "His {} with his {}: {}",
                lower(&label(ia)),
                lower(&label(ib)),
                if *lean > 0.0 {
                    "each pays more when the other is there too."
                } else {
                    "they cover some of the same plays, so the second adds a little less."
                }
            )
        } else {
            let other = if ra == role { rb } else { ra };
            let who = mate.map_or_else(|| format!("your {}", job_words(other).0), |m| short_name(&w.people[m].name));
            format!(
                "His {} with {}'s {}: {}",
                lower(&label(if ra == role { ia } else { ib })),
                who,
                lower(&label(if ra == role { ib } else { ia })),
                if *lean > 0.0 {
                    "they pay more together than apart."
                } else {
                    "the two overlap, so together they add a little less."
                }
            )
        };
        out.push(json!({ "line": line, "pts": v.map(r2), "truth": tv.map(r2) }));
    }
    out
}

fn upper(s: &str) -> String {
    afm_engine::text::upper_first(s)
}

/// The man who holds a job for you now.
fn holder(cx: &mut Ctx, role: &str) -> Option<usize> {
    let w = cx.w;
    let pos = cx.t.men.iter().find(|m| m.level == cx.s.level && m.role == role)?.position.clone();
    let pos = Position::ALL.into_iter().find(|p| p.name() == pos)?;
    let depth = depth_ids(w);
    let rm = room(w, cx.t, cx.s.level, pos, &depth);
    (0..rm.starters).find(|&i| rm.role[i] == role).map(|i| rm.men[i])
}

/// How far a man's input sits from the typical starter's at a job: his
/// read's middle (or his truth), or his body.
fn dev(cx: &mut Ctx, role: &str, input: &str, k: usize, truth: bool, est: Option<&Est>) -> Option<f64> {
    let w = cx.w;
    let pos = w.people[k].player.position;
    let r = cx.ready(role, pos);
    let b = body_now(&w.people[k].player);
    if let Some(n) = ["Height", "Weight", "Arm"].iter().position(|x| *x == input) {
        let i = r.body.iter().find(|x| x.0 == n)?.1;
        return Some(body_x(&b)[n].0 - i.starter);
    }
    let &(a, i, _) = r.attrs.iter().find(|x| format!("{:?}", x.0) == input)?;
    if truth {
        return Some(w.people[k].player.attributes.get(a) - i.starter);
    }
    if let Some(e) = est {
        return e.parts.iter().find(|x| x.0 == a).map(|x| x.1 - i.starter);
    }
    let s = reads::seen(w, k);
    let (lo, hi) = s.mine_attrs.get(a.index()).copied().flatten().or(s.attrs.get(a.index()).copied().flatten())?;
    Some((lo as f64 + hi as f64) / 2.0 - i.starter)
}

/// What he is to your team: over your own backup at the job, or for a man
/// who isn't yours, against the man who holds it for you.
fn to_team(cx: &mut Ctx, role: &str, pos: Position, k: usize, est: Option<&Est>, room: Option<&Room>) -> Option<Value> {
    let w = cx.w;
    let rm = room?;
    let e = est?;
    let truth = w.truth_on();
    let me = rm.men.iter().position(|&m| m == k);
    let read_at = |cx: &mut Ctx, m: usize| cx.ready(role, pos).read(w, m);
    let truth_at = |cx: &mut Ctx, m: usize| cx.ready(role, pos).truth(&w.people[m].player);
    let him_truth = truth.then(|| truth_at(cx, k));
    let (line, other) = match me {
        Some(i) if i < rm.starters => match rm.men.get(rm.starters) {
            Some(&n) => {
                (format!("To your team, with your own backup ({}) behind him", short_name(&w.people[n].name)), Some(n))
            }
            None => (format!("To your team: nobody behind him at {}", job_words(role).0), None),
        },
        Some(i) => match rm.men.get(i + 1) {
            Some(&n) => (
                format!(
                    "Behind your starters; as the next man up, over the man behind him ({})",
                    short_name(&w.people[n].name)
                ),
                Some(n),
            ),
            None => ("Last on your chart at his position: all of it if he plays".to_string(), None),
        },
        None => {
            let h = (0..rm.starters).find(|&i| rm.role[i] == role).map(|i| rm.men[i]);
            let next = rm.men.get(rm.starters).copied();
            match h {
                Some(h) => {
                    let eh = read_at(cx, h);
                    if eh.as_ref().is_none_or(|x| e.mid > x.mid) {
                        (
                            format!(
                                "To your team, in place of {} at {}",
                                short_name(&w.people[h].name),
                                job_words(role).0
                            ),
                            Some(h),
                        )
                    } else {
                        match next {
                            Some(n) => (
                                format!(
                                    "Behind {} at {} for you; over your next man up ({})",
                                    short_name(&w.people[h].name),
                                    job_words(role).0,
                                    short_name(&w.people[n].name)
                                ),
                                Some(n),
                            ),
                            None => (
                                format!("Behind {} at {} for you", short_name(&w.people[h].name), job_words(role).0),
                                None,
                            ),
                        }
                    }
                }
                None => (format!("To your team: nobody of yours at {}", job_words(role).0), None),
            }
        }
    };
    let (range, tr) = match other {
        Some(o) => {
            let eo = read_at(cx, o);
            let r = eo.as_ref().map_or_else(|| range(e), |x| gap(e, x));
            let tr = him_truth.map(|h| r2(h - truth_at(cx, o)));
            (r, tr)
        }
        None => (range(e), him_truth.map(r2)),
    };
    Some(json!({ "line": line, "range": range, "truth": tr }))
}

fn room_view(cx: &mut Ctx, pos: Position, k: usize, rm: &Room, him: Option<&Est>, his_role: &str) -> Value {
    let w = cx.w;
    let truth = w.truth_on();
    let mut rows: Vec<Value> = Vec::new();
    let mut reads: Vec<(usize, String, Option<f64>, Option<Est>)> = Vec::new();
    for (i, &m) in rm.men.iter().enumerate() {
        let role = &rm.role[i];
        let e = cx.ready(role, pos).read(w, m);
        let ovr = reads::seen(w, m).overall().mid();
        let marks = cx.marks(role, pos);
        let word = e.as_ref().map(|e| match &marks {
            Some(mk) => ladder_word(e.mid, mk, cx.s.lvl),
            None => super::man_word(e.mid, cx.ready(role, pos).start).to_string(),
        });
        let tr = truth.then(|| r2(cx.ready(role, pos).truth(&w.people[m].player)));
        let p = &w.people[m];
        rows.push(json!({
            "id": p.player.id,
            "name": short_name(&p.name),
            "class": views::class_text(w, p),
            "tag": job_words(role).1,
            "starter": i < rm.starters,
            "him": m == k,
            "ovr": ovr.map(f64::round),
            "ovr_truth": truth.then(|| p.player.overall().round()),
            "range": e.as_ref().map(range),
            "mid": e.as_ref().map(|e| r2(e.mid)),
            "truth": tr,
            "word": word,
        }));
        reads.push((m, role.clone(), ovr, e));
    }
    // A man from elsewhere: where he would sit in your room.
    if !rm.men.contains(&k)
        && let Some(e) = him
    {
        let p = &w.people[k];
        let marks = cx.marks(his_role, pos);
        let (start, lvl) = (cx.ready(his_role, pos).start, cx.s.lvl);
        rows.push(json!({
            "id": p.player.id,
            "name": short_name(&p.name),
            "class": views::class_text(w, p),
            "tag": job_words(his_role).1,
            "starter": false,
            "him": true,
            "elsewhere": true,
            "ovr": reads::seen(w, k).overall().mid().map(f64::round),
            "ovr_truth": truth.then(|| p.player.overall().round()),
            "range": range(e),
            "mid": r2(e.mid),
            "truth": truth.then(|| r2(cx.ready(his_role, pos).truth(&p.player))),
            "word": marks.map_or_else(|| super::man_word(e.mid, start).to_string(), |m| ladder_word(e.mid, &m, lvl)),
        }));
    }
    // A note on what the overall misses: two men near in overall and far
    // apart in worth, and a backup who reads worth more than a starter.
    let mut notes: Vec<String> = Vec::new();
    let mut best: Option<(f64, usize, usize)> = None;
    for a in 0..reads.len() {
        for b in a + 1..reads.len() {
            let (Some(oa), Some(ob), Some(ea), Some(eb)) = (reads[a].2, reads[b].2, &reads[a].3, &reads[b].3) else {
                continue;
            };
            let gap = (ea.mid - eb.mid).abs();
            if (oa - ob).abs() <= 3.0 && gap >= 0.4 && best.is_none_or(|x| gap > x.0) {
                best = Some((gap, a, b));
            }
        }
    }
    if let Some((g, a, b)) = best {
        let (hi, lo) =
            if reads[a].3.as_ref().map(|e| e.mid) > reads[b].3.as_ref().map(|e| e.mid) { (a, b) } else { (b, a) };
        let ehi = reads[hi].3.as_ref().expect("read");
        let elo = reads[lo].3.as_ref().expect("read");
        let mut diffs: Vec<(Attr, f64)> = ehi
            .parts
            .iter()
            .filter(|x| in_play(pos).contains(&x.0))
            .map(|x| (x.0, x.2 - elo.parts.iter().find(|y| y.0 == x.0).map_or(0.0, |y| y.2)))
            .collect();
        diffs.sort_by(|x, y| y.1.same_cmp(&x.1));
        let skills: Vec<String> = diffs.iter().take(2).filter(|x| x.1 > 0.0).map(|x| x.0.label().to_string()).collect();
        let (na, nb) = (last_name(&w.people[reads[hi].0].name), last_name(&w.people[reads[lo].0].name));
        let od = (reads[hi].2.unwrap_or(0.0) - reads[lo].2.unwrap_or(0.0)).abs().round();
        notes.push(format!(
            "{na} and {nb} are {} apart in overall but {g:.1} points a game apart{}",
            if od == 0.0 { "nothing".to_string() } else { format!("{od}") },
            if skills.is_empty() { ".".to_string() } else { format!(": {na}'s {} pay at the job.", and_list(&skills)) }
        ));
    }
    for i in rm.starters..reads.len() {
        if reads[i].3.is_none() {
            continue;
        }
        for j in 0..rm.starters {
            let Some(es) = &reads[j].3 else { continue };
            if reads[j].1 == reads[i].1 || job_words(&reads[j].1).0 == job_words(&reads[i].1).0 {
                // Compare at the starter's job.
                let eb2 = cx.ready(&reads[j].1, pos).read(w, reads[i].0);
                if eb2.as_ref().is_some_and(|x| x.mid > es.mid + 0.2) {
                    notes.push(format!(
                        "{} reads worth more at {} than {}, who is ahead of him on your chart.",
                        last_name(&w.people[reads[i].0].name),
                        job_words(&reads[j].1).0,
                        last_name(&w.people[reads[j].0].name)
                    ));
                    break;
                }
            }
        }
        if notes.len() >= 2 {
            break;
        }
    }
    let sys = cx
        .pick
        .by_kind
        .iter()
        .filter(|x| x.1 != "all")
        .filter_map(|(kind, key)| {
            let list = match *kind {
                "offense" => &OFFENSE[..],
                "front" => &FRONT[..],
                _ => &SHELL[..],
            };
            list.iter().find(|x| x.0 == key).map(|x| x.1.to_string())
        })
        .collect::<Vec<_>>()
        .join(", ");
    json!({ "title": room_words(pos), "systems": sys, "rows": rows, "notes": notes })
}

/// Every starter of yours over his own next man up.
fn across(cx: &mut Ctx, k: usize, depth: &HashMap<String, Vec<u32>>) -> Value {
    let w = cx.w;
    let truth = w.truth_on();
    let mut rows: Vec<(f64, Value, String, String, String, f64)> = Vec::new();
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let rm = room(w, cx.t, cx.s.level, pos, depth);
        let next = rm.men.get(rm.starters).copied();
        for i in 0..rm.starters {
            let (m, role) = (rm.men[i], rm.role[i].clone());
            let Some(e) = cx.ready(&role, pos).read(w, m) else { continue };
            let en = next.and_then(|n| cx.ready(&role, pos).read(w, n));
            let mid = e.mid - en.as_ref().map_or(0.0, |x| x.mid);
            let tr = truth.then(|| {
                let r = cx.ready(&role, pos);
                r.truth(&w.people[m].player) - next.map_or(0.0, |n| r.truth(&w.people[n].player))
            });
            let p = &w.people[m];
            rows.push((
                mid,
                json!({
                    "id": p.player.id,
                    "label": job_words(&role).2,
                    "name": short_name(&p.name),
                    "him": m == k,
                    "mid": r2(mid),
                    "truth": tr.map(r2),
                }),
                last_name(&p.name).to_string(),
                job_words(&role).2.to_string(),
                next.map_or(String::new(), |n| short_name(&w.people[n].name)),
                e.mid,
            ));
        }
    }
    rows.sort_by(|a, b| b.0.same_cmp(&a.0));
    let mut notes = Vec::new();
    if let Some(top) = rows.first() {
        notes.push(format!(
            "{} is the hardest man to replace: {} a game over {}.",
            top.2,
            pts(top.0),
            if top.4.is_empty() {
                format!("nobody behind him at {}", top.3)
            } else {
                format!("your next {} ({})", top.3, top.4)
            }
        ));
    }
    if rows.len() > 2
        && let Some(low) = rows.last()
        && !low.4.is_empty()
        && low.0 < 0.3
    {
        notes.push(format!("{}'s backup ({}) reads nearly as good, so losing {} costs little.", low.2, low.4, low.2));
    }
    // The biggest name with the smallest drop: the next man gets most of it.
    if let Some(x) =
        rows.iter().filter(|x| x.5 > 0.0 && x.0 < 0.4 * x.5 && !x.4.is_empty()).max_by(|a, b| a.5.same_cmp(&b.5))
        && rows.first().is_none_or(|t| t.2 != x.2)
    {
        notes.push(format!(
            "{} reads {} over the level's typical next man up, but your next {} ({}) gets most of that back.",
            x.2,
            pts(x.5),
            x.3,
            x.4
        ));
    }
    json!({ "rows": rows.into_iter().map(|x| x.1).collect::<Vec<_>>(), "notes": notes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extra_tables_load() {
        let m = more();
        assert!(m.spreads.contains_key(&("FBS".into(), "CB".into(), "Speed".into())));
        assert!(m.pairs.iter().any(|p| p.0 == "FBS" && p.1 == "QB1 ArmStrength with QB1 DeepAccuracy" && p.2 > 0.0));
        assert!(m.pairs.iter().all(|p| p.2 != 0.0 || p.1.contains(':')));
    }

    #[test]
    fn a_suffix_stays_with_the_name() {
        assert_eq!(last_name("Marcus Hill Jr."), "Hill");
        assert_eq!(last_name("Tom Brady"), "Brady");
        assert_eq!(short_name("Marcus Hill III"), "M. Hill III");
    }

    #[test]
    fn the_ladder_reads_in_order() {
        let m = [0.9, 1.8, 2.8, 3.8];
        assert_eq!(ladder_word(-0.1, &m, Level::FBS), "Below the next man up");
        assert_eq!(ladder_word(0.5, &m, Level::FBS), "Backup level");
        assert_eq!(ladder_word(1.2, &m, Level::FBS), "Okay starter");
        assert_eq!(ladder_word(2.0, &m, Level::FBS), "Good starter");
        assert_eq!(ladder_word(2.5, &m, Level::FBS), "Good starter, near all-conference");
        assert_eq!(ladder_word(3.0, &m, Level::NFL), "Pro Bowl");
        assert_eq!(ladder_word(4.0, &m, Level::NFL), "All-Pro");
    }

    #[test]
    fn every_job_has_its_words() {
        for (r, _) in super::super::ROLE_WORDS {
            assert!(JOBS.iter().any(|j| j.0 == r), "{r}");
        }
    }
}
