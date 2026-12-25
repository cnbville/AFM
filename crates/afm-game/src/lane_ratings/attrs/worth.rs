//! What each skill is worth at his job (value model step 6, the screens):
//! the Attributes tab reads the nightly value tables
//! (`crates/afm-engine/data/value/`, `docs/reference/how-it-works/value-tables.md`)
//! for the job he plays, in your systems or another, at your level.
//!
//! - Each skill in play: what 10 more points would add at the job, in team
//!   points a game, along his own rating's curve (the table's slope and bend
//!   about the tables' typical starter's number), and the coordinator's word for how
//!   much the skill matters at the job (A lot, Some, Little), read at the
//!   level's own typical starter's rating (`tab::world_anchor`).
//! - Why: what the engine does with the skill at his position
//!   (`lane_help::job_line`) and how often the engine read it and how often
//!   10 more points changed something in how one of his snaps played out
//!   (`engine_reads.csv`, the nightly's `fit_check worth-engine-reads`).
//! - His whole worth at the job: the tables' typical starter's worth above
//!   their typical backup, plus each input's worth over his gap to that
//!   starter, in the picked systems, read over the level's own next man up
//!   in the world, with the words against its own typical starter
//!   (`tab::world_anchor`), as the Worth tab reads.
//! - With a second player: the gap in worth at the first man's job, skill
//!   by skill.
//!
//! Exact numbers come from his true ratings and only while the sandbox's
//! truth switch is on (`World::truth_on`). Without it every number is left
//! out and the words stand: the skills' words are the job's, and his whole
//! worth's word reads the same read that judges his bars.

use std::collections::HashMap;
use std::sync::OnceLock;

use afm_engine::attributes::Attr;
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::spots::Spot;
use afm_engine::world::systems::Installed;
use afm_engine::world::{World, division_level};
use serde_json::{Value, json};

use crate::views::{self, TeamRef};

pub(super) mod tab;

const INPUTS: &str = include_str!("../../../../afm-engine/data/value/inputs.csv");
const SYSTEMS: &str = include_str!("../../../../afm-engine/data/value/systems.csv");
const MEN: &str = include_str!("../../../../afm-engine/data/value/men.csv");
const MEN_SYSTEMS: &str = include_str!("../../../../afm-engine/data/value/men_systems.csv");
const READS: &str = include_str!("../../../../afm-engine/data/value/engine_reads.csv");
const MEASURED: &str = include_str!("../../../../afm-engine/data/value/measured.csv");

/// How far the measure moved each kind of input, either way: the reach a
/// bend was read over (`afm-tools`, `fit::worth`, `RATING`, `HEIGHT`, `ARM`;
/// a man's weight moved by `WEIGHT` of itself).
const RATING_REACH: f64 = 20.0;
const HEIGHT_REACH: f64 = 2.5;
const ARM_REACH: f64 = 1.0;
const WEIGHT_SHARE: f64 = 0.08;

/// The coordinator's words for a skill at a job, by its worth against the
/// job's most valuable skill in play (proposed, not confirmed): at least
/// `LOT` of it "A lot", at least `SOME` "Some", else "Little". A skill whose
/// worth is inside `SURE` noises of nothing is "Little" whatever its size.
const LOT: f64 = 0.4;
const SOME: f64 = 0.12;
const SURE: f64 = 2.0;

/// His whole worth's words, by his worth against the typical starter's at
/// the job (proposed, not confirmed).
const MAN_WORDS: [(f64, &str); 5] = [
    (1.35, "Well above a typical starter"),
    (1.1, "Above a typical starter"),
    (0.9, "About a typical starter"),
    (0.5, "Short of a typical starter"),
    (0.0, "About a typical backup"),
];

/// A second player's gap in worth at the first man's job, against the
/// typical starter's worth there (proposed, not confirmed).
const GAP_LOT: f64 = 0.25;
const GAP_SOME: f64 = 0.08;

#[derive(Clone, Copy)]
struct In {
    starter: f64,
    slope: f64,
    noise: f64,
    bend: f64,
}

struct Man {
    level: String,
    role: String,
    position: String,
    worth: f64,
}

#[derive(Default)]
struct Tables {
    inputs: HashMap<(String, String, String), In>,
    /// (level, kind, system, role, input): the slope where a system plays
    /// differently past its noise.
    systems: HashMap<(String, String, String, String, String), f64>,
    men: Vec<Man>,
    /// (level, role, kind, system): the shift of the job's worth.
    shifts: HashMap<(String, String, String, String), f64>,
    /// (level, position, input): snaps, read share, moved share.
    reads: HashMap<(String, String, String), (f64, f64, f64)>,
    measured: HashMap<String, String>,
}

/// A table's rows by column name, its first comment line left out.
fn rows(text: &str) -> Vec<HashMap<&str, &str>> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    let Some(head) = lines.next() else { return Vec::new() };
    let head: Vec<&str> = head.split(',').collect();
    lines.map(|l| head.iter().copied().zip(l.split(',')).collect()).collect()
}

fn num(r: &HashMap<&str, &str>, k: &str) -> f64 {
    r.get(k).and_then(|v| v.parse().ok()).unwrap_or(0.0)
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Tables::default();
        for r in rows(INPUTS) {
            let k = (r["level"].to_string(), r["role"].to_string(), r["input"].to_string());
            t.inputs.insert(
                k,
                In {
                    starter: num(&r, "starter"),
                    slope: num(&r, "slope"),
                    noise: num(&r, "noise"),
                    bend: num(&r, "bend"),
                },
            );
        }
        for r in rows(SYSTEMS) {
            let k = (
                r["level"].to_string(),
                r["kind"].to_string(),
                r["system"].to_string(),
                r["role"].to_string(),
                r["input"].to_string(),
            );
            t.systems.insert(k, num(&r, "slope"));
        }
        for r in rows(MEN) {
            t.men.push(Man {
                level: r["level"].to_string(),
                role: r["role"].to_string(),
                position: r["position"].to_string(),
                worth: num(&r, "worth_above_backup"),
            });
        }
        for r in rows(MEN_SYSTEMS) {
            let k = (r["level"].to_string(), r["role"].to_string(), r["kind"].to_string(), r["system"].to_string());
            t.shifts.insert(k, num(&r, "shift"));
        }
        for r in rows(READS) {
            let k = (r["level"].to_string(), r["position"].to_string(), r["input"].to_string());
            t.reads.insert(k, (num(&r, "snaps"), num(&r, "read"), num(&r, "moved")));
        }
        for r in rows(MEASURED) {
            t.measured.insert(r["level"].to_string(), r["measured"].to_string());
        }
        t
    })
}

/// The systems, by kind, as the tables name them and as the page says them.
const OFFENSE: [(&str, &str); 5] = [
    ("WestCoast", "West Coast"),
    ("AirRaid", "Air Raid"),
    ("WideZone", "Wide Zone"),
    ("PowerGap", "Power Gap"),
    ("SpreadOption", "Spread Option"),
];
const FRONT: [(&str, &str); 2] = [("FourThree", "4-3 front"), ("ThreeFour", "3-4 front")];
const SHELL: [(&str, &str); 4] =
    [("Cover3", "Cover 3"), ("Quarters", "Quarters"), ("ManPressure", "Man pressure"), ("Cover2", "Cover 2")];

/// A kind of system: its key, its words and its systems.
type KindList = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

fn kinds_of(offense: bool) -> Vec<KindList> {
    if offense {
        vec![("offense", "Offense", &OFFENSE[..])]
    } else {
        vec![("front", "Front", &FRONT[..]), ("shell", "Coverage", &SHELL[..])]
    }
}

const ROLE_WORDS: [(&str, &str); 24] = [
    ("QB1", "Quarterback"),
    ("RB1", "Running back"),
    ("FB", "Fullback"),
    ("X", "X receiver"),
    ("Z", "Z receiver"),
    ("SLOT", "Slot receiver"),
    ("TE1", "Tight end"),
    ("LT", "Left tackle"),
    ("LG", "Left guard"),
    ("C", "Center"),
    ("RG", "Right guard"),
    ("RT", "Right tackle"),
    ("EDGE1", "First edge"),
    ("EDGE2", "Second edge"),
    ("DT1", "First tackle"),
    ("DT2", "Second tackle"),
    ("SAM", "Sam linebacker"),
    ("MIKE", "Mike linebacker"),
    ("WILL", "Will linebacker"),
    ("CB1", "First corner"),
    ("CB2", "Second corner"),
    ("NCB", "Nickel corner"),
    ("FS", "Free safety"),
    ("SS", "Strong safety"),
];

fn role_words(r: &str) -> &'static str {
    ROLE_WORDS.iter().find(|x| x.0 == r).map_or("", |x| x.1)
}

/// His job from the spot he is listed at, when the tables have it for his
/// position.
fn role_of_spot(s: Spot) -> &'static str {
    match s {
        Spot::QB => "QB1",
        Spot::RB => "RB1",
        Spot::FB => "FB",
        Spot::WR => "X",
        Spot::TE => "TE1",
        Spot::LT => "LT",
        Spot::RT => "RT",
        Spot::G => "RG",
        Spot::C => "C",
        Spot::EDGE => "EDGE1",
        Spot::DT | Spot::NT => "DT1",
        Spot::MLB => "MIKE",
        Spot::OLB => "WILL",
        Spot::SAM => "SAM",
        Spot::CB => "CB1",
        Spot::NB => "NCB",
        Spot::FS => "FS",
        Spot::SS => "SS",
        Spot::K | Spot::P | Spot::LS => "",
    }
}

fn level_name(l: Level) -> &'static str {
    match l {
        Level::NFL => "NFL",
        Level::HS => "HS",
        Level::FBS => "FBS",
        // The small colleges read the FCS table, the nearest level measured.
        Level::FCS | Level::SmallCollege => "FCS",
    }
}

fn level_words(l: &str) -> &'static str {
    match l {
        "NFL" => "the NFL",
        "HS" => "high school",
        "FCS" => "the FCS",
        _ => "FBS college",
    }
}

/// Your level and systems where you have a team, else his.
fn seat(w: &World, k: usize) -> (&'static str, Option<Installed>) {
    let team = views::mine(w).or_else(|| views::team_of(w, &w.people[k]));
    match team {
        Some(TeamRef::Nfl(t)) => ("NFL", w.clubs.get(t).map(|c| c.installed)),
        Some(TeamRef::College(j)) => {
            (level_name(division_level(w.programs[j].division)), Some(w.programs[j].installed))
        }
        Some(TeamRef::HighSchool(_)) => ("HS", None),
        _ => match w.people[k].stage {
            afm_engine::world::Stage::Pro => ("NFL", None),
            afm_engine::world::Stage::College | afm_engine::world::Stage::Declared => ("FBS", None),
            _ => ("HS", None),
        },
    }
}

/// The systems picked: one key per kind, or "all" for every system pooled.
struct Pick {
    by_kind: Vec<(&'static str, String)>,
}

impl Pick {
    fn of(args: &Value, offense: bool, inst: Option<Installed>) -> Pick {
        let yours = |kind: &str| -> String {
            match (kind, inst) {
                // The tables hold no games in the triple option yet: every
                // system pooled.
                ("offense", Some(i)) => OFFENSE.get(i.off).map_or("all", |o| o.0).to_string(),
                ("front", Some(i)) => FRONT[i.front.min(1)].0.to_string(),
                ("shell", Some(i)) => SHELL[i.shell.min(3)].0.to_string(),
                _ => "all".to_string(),
            }
        };
        let by_kind = kinds_of(offense)
            .into_iter()
            .map(|(kind, _, list)| {
                let asked = args.get(format!("sys_{kind}")).and_then(Value::as_str);
                let v = match asked {
                    Some("all") => "all".to_string(),
                    Some(s) if list.iter().any(|x| x.0 == s) => s.to_string(),
                    _ => yours(kind),
                };
                (kind, v)
            })
            .collect();
        Pick { by_kind }
    }
}

/// One job at one level in the picked systems.
struct Job<'a> {
    t: &'a Tables,
    level: &'static str,
    role: String,
    pick: &'a Pick,
}

impl Job<'_> {
    fn input(&self, name: &str) -> Option<In> {
        let mut i = *self.t.inputs.get(&(self.level.to_string(), self.role.clone(), name.to_string()))?;
        for (kind, sys) in &self.pick.by_kind {
            if sys == "all" {
                continue;
            }
            let k = (self.level.to_string(), kind.to_string(), sys.clone(), self.role.clone(), name.to_string());
            if let Some(&s) = self.t.systems.get(&k) {
                i.slope += s - self.t.inputs[&(self.level.to_string(), self.role.clone(), name.to_string())].slope;
            }
        }
        Some(i)
    }

    /// The typical starter's worth above a typical backup at the job.
    fn typical(&self) -> f64 {
        let base = self.t.men.iter().find(|m| m.level == self.level && m.role == self.role).map_or(0.0, |m| m.worth);
        let shift: f64 = self
            .pick
            .by_kind
            .iter()
            .filter(|(_, s)| s != "all")
            .filter_map(|(kind, s)| {
                self.t.shifts.get(&(self.level.to_string(), self.role.clone(), kind.to_string(), s.clone()))
            })
            .sum();
        base + shift
    }
}

/// What a bend adds over a gap (`fit::worth::bend_over`): the gap squared
/// inside the moves' reach, past it the square's tangent at the reach.
fn bend_over(gap: f64, reach: f64) -> f64 {
    let a = gap.abs();
    if reach <= 0.0 || a <= reach { gap * gap } else { reach * (2.0 * a - reach) }
}

/// An input's worth at `x`, against the typical starter's number there.
fn curve(i: In, x: f64, reach: f64) -> f64 {
    let d = x - i.starter;
    i.slope * d + i.bend * bend_over(d, reach)
}

/// What 10 more points add at `x`.
fn ten_at(i: In, x: f64) -> f64 {
    curve(i, x + 10.0, RATING_REACH) - curve(i, x, RATING_REACH)
}

/// His body's inputs as the tables name them, with his number and reach.
fn body_of(w: &World, k: usize) -> [(&'static str, f64, f64); 3] {
    // His body today: a boy still growing plays at his height now, not
    // his grown one (`body::body_now`).
    let b = &afm_engine::body::body_now(&w.people[k].player);
    [("Height", b.height, HEIGHT_REACH), ("Weight", b.weight, WEIGHT_SHARE * b.weight), ("Arm", b.arm, ARM_REACH)]
}

/// His worth above the tables' typical starter, input by input, from the
/// ratings given (a missing one counts as the tables' typical starter's)
/// and his body.
fn over_typical(job: &Job, ratings: &dyn Fn(Attr) -> Option<f64>, body: Option<[(&str, f64, f64); 3]>) -> f64 {
    let mut s = 0.0;
    for a in Attr::ALL {
        if let (Some(i), Some(x)) = (job.input(&format!("{a:?}")), ratings(a)) {
            s += curve(i, x, RATING_REACH);
        }
    }
    for (name, x, reach) in body.into_iter().flatten() {
        if let Some(i) = job.input(name) {
            s += curve(i, x, reach);
        }
    }
    s
}

fn man_word(worth: f64, typical: f64) -> &'static str {
    let r = if typical > 0.0 { worth / typical } else { 1.0 };
    MAN_WORDS.iter().find(|(at, _)| r >= *at).map_or("Below a typical backup", |x| x.1)
}

fn skill_word(ten: f64, noise10: f64, top: f64) -> &'static str {
    if ten.abs() < SURE * noise10 || top <= 0.0 {
        return "Little";
    }
    let r = ten / top;
    if r >= LOT {
        "A lot"
    } else if r >= SOME {
        "Some"
    } else {
        "Little"
    }
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// The engine's own record of a skill at his position: how often it read
/// it and how often 10 more points changed how a snap played out.
fn read_line(t: &Tables, level: &str, pos: Position, a: Attr) -> Option<String> {
    let any = t.reads.keys().any(|k| k.0 == level);
    if !any {
        return None;
    }
    let Some(&(_, read, moved)) = t.reads.get(&(level.to_string(), pos.name().to_string(), format!("{a:?}"))) else {
        return Some("On the engine's test games it never read this for him.".into());
    };
    let pct = (read * 100.0).round().max(1.0);
    // The probe marks any change in how the snap played out, a yard, a
    // step or who made the tackle (`game::reads::probe`).
    let changed = if moved < 0.005 {
        "10 more points almost never changed how one played out".to_string()
    } else {
        format!("10 more points changed something in how {:.0}% of them played out", (moved * 100.0).round().max(1.0))
    };
    Some(format!("The engine read it on {pct:.0}% of his snaps, and {changed}."))
}

/// The worth block of `attr_view`: for the player at `k`, with the reads'
/// middles that judge his bars, and a second player's for Compare.
pub(super) fn view(
    w: &World,
    k: usize,
    mids: &[Option<f64>],
    in_play: &[bool],
    with: Option<(usize, &[Option<f64>])>,
    args: &Value,
) -> Value {
    let t = tables();
    let p = &w.people[k].player;
    let pos = p.position;
    let (level, inst) = seat(w, k);
    let roles: Vec<&Man> = t.men.iter().filter(|m| m.level == level && m.position == pos.name()).collect();
    if roles.is_empty() {
        return Value::Null;
    }
    let asked = args.get("role").and_then(Value::as_str);
    let role = match asked {
        Some(r) if roles.iter().any(|m| m.role == r) => r.to_string(),
        _ => {
            let r = role_of_spot(p.spot);
            if roles.iter().any(|m| m.role == r) { r.to_string() } else { roles[0].role.clone() }
        }
    };
    let offense =
        matches!(pos, Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL);
    let pick = Pick::of(args, offense, inst);
    let job = Job { t, level, role: role.clone(), pick: &pick };
    let truth = w.truth_on();
    // Over the world's own men (`tab::world_anchor`): the tables measure on
    // a rig built at the level's typical ratings, and every number and word
    // here reads over the level's own next man up, with its own typical
    // starter for "a typical starter", as the Worth tab does: his worth in
    // each skill, and a skill nobody of yours has seen, read at that
    // starter's own rating in it.
    let typical = job.typical();
    let (zero, start, at) = tab::world_anchor(w, k, t, &role, &pick, pos);
    let start_of = |a: Attr| at.iter().find(|x| x.0 == a).map(|x| x.1);

    // The skills: the job's worth of 10 points at the level's own typical
    // starter's rating, for the words; his own along his true rating, under
    // the truth switch.
    let tens: Vec<Option<(f64, f64)>> = Attr::ALL
        .iter()
        .map(|&a| job.input(&format!("{a:?}")).map(|i| (ten_at(i, start_of(a).unwrap_or(i.starter)), 10.0 * i.noise)))
        .collect();
    let top = Attr::ALL
        .iter()
        .enumerate()
        .filter(|(i, _)| in_play.get(*i).copied().unwrap_or(false))
        .filter_map(|(i, _)| tens[i].map(|x| x.0))
        .fold(0.0, f64::max);
    let mut skills = serde_json::Map::new();
    for (i, &a) in Attr::ALL.iter().enumerate() {
        let Some((ten, noise10)) = tens[i] else { continue };
        let mut why: Vec<String> = Vec::new();
        if let Some(l) = crate::lane_help::job_line(a, pos) {
            why.push(l);
        }
        if let Some(l) = read_line(t, level, pos, a) {
            why.push(l);
        }
        let his = truth.then(|| job.input(&format!("{a:?}")).map(|inp| round2(ten_at(inp, p.attributes.get(a)))));
        skills.insert(
            a.key().to_string(),
            json!({
                "word": skill_word(ten, noise10, top),
                "why": why.join(" "),
                "ten": his.flatten(),
            }),
        );
    }

    // His whole worth: words from the read that judges his bars, the
    // number from his true ratings.
    let by_read = typical - zero
        + over_typical(&job, &|a| mids.get(a.index()).copied().flatten().or(start_of(a)), Some(body_of(w, k)));
    let true_worth =
        truth.then(|| typical - zero + over_typical(&job, &|a| Some(p.attributes.get(a)), Some(body_of(w, k))));
    let body: Vec<Value> = if truth {
        body_of(w, k)
            .iter()
            .filter_map(|&(name, x, reach)| {
                let i = job.input(name)?;
                let (step, label) = match name {
                    "Weight" => (10.0, "10 more pounds"),
                    "Height" => (1.0, "An inch taller"),
                    _ => (1.0, "An inch more arm"),
                };
                Some(json!({ "label": label, "ten": round2(curve(i, x + step, reach) - curve(i, x, reach)) }))
            })
            .collect()
    } else {
        Vec::new()
    };

    // The systems, with his worth in each under the truth switch.
    let systems: Vec<Value> = kinds_of(offense)
        .into_iter()
        .map(|(kind, label, list)| {
            let picked = pick.by_kind.iter().find(|x| x.0 == kind).map_or("all".to_string(), |x| x.1.clone());
            let yours = inst.map(|i| match kind {
                "offense" => OFFENSE[i.off.min(4)].0,
                "front" => FRONT[i.front.min(1)].0,
                _ => SHELL[i.shell.min(3)].0,
            });
            let mut opts: Vec<Value> = vec![json!({ "key": "all", "label": "Every system" })];
            for (key, name) in list {
                let mut alt = Pick { by_kind: pick.by_kind.clone() };
                for x in alt.by_kind.iter_mut().filter(|x| x.0 == kind) {
                    x.1 = key.to_string();
                }
                let j = Job { t, level, role: role.clone(), pick: &alt };
                let his = truth.then(|| {
                    // Each system over its own next man up, as on the Worth tab.
                    let (z, _, _) = tab::world_anchor(w, k, t, &role, &alt, pos);
                    round2(j.typical() - z + over_typical(&j, &|a| Some(p.attributes.get(a)), Some(body_of(w, k))))
                });
                let label = if yours == Some(*key) { format!("{name} (yours)") } else { name.to_string() };
                opts.push(json!({ "key": key, "label": label, "pts": his }));
            }
            json!({ "kind": kind, "label": label, "picked": picked, "options": opts })
        })
        .collect();

    // Compare: the second man at the first man's job, skill by skill.
    let compare = with.map(|(ok, wmids)| {
        let q = &w.people[ok].player;
        let read_gap = by_read
            - (typical - zero
                + over_typical(
                    &job,
                    &|a| wmids.get(a.index()).copied().flatten().or(start_of(a)),
                    Some(body_of(w, ok)),
                ));
        let word = {
            let r = if start > 0.0 { read_gap.abs() / start } else { 0.0 };
            if r >= GAP_LOT {
                "A lot"
            } else if r >= GAP_SOME {
                "Some"
            } else {
                "About the same"
            }
        };
        let mut gaps = serde_json::Map::new();
        let mut net = None;
        if truth {
            let mut s = 0.0;
            for a in Attr::ALL {
                if let Some(i) = job.input(&format!("{a:?}")) {
                    let g = curve(i, p.attributes.get(a), RATING_REACH) - curve(i, q.attributes.get(a), RATING_REACH);
                    s += g;
                    gaps.insert(a.key().to_string(), json!(round2(g)));
                }
            }
            let (mine, theirs) = (body_of(w, k), body_of(w, ok));
            for n in 0..3 {
                if let Some(i) = job.input(mine[n].0) {
                    s += curve(i, mine[n].1, mine[n].2) - curve(i, theirs[n].1, theirs[n].2);
                }
            }
            net = Some(round2(s));
        }
        json!({
            "ahead": if read_gap >= 0.0 { "him" } else { "other" },
            "word": word,
            "net": net,
            "gaps": gaps,
        })
    });

    json!({
        "level": level,
        "level_words": level_words(level),
        "measured": t.measured.get(level),
        "role": role,
        "role_words": role_words(&role),
        "roles": roles.iter().map(|m| json!({ "key": m.role, "label": role_words(&m.role) })).collect::<Vec<_>>(),
        "systems": systems,
        "truth": truth,
        "word": man_word(by_read, start),
        "pts": true_worth.map(round2),
        "typical": truth.then(|| round2(start)),
        "body": body,
        "skills": skills,
        "compare": compare,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_load_every_job_at_every_level() {
        let t = tables();
        for l in ["FBS", "FCS", "NFL", "HS"] {
            assert_eq!(t.men.iter().filter(|m| m.level == l).count(), 24, "{l}");
            for r in ROLE_WORDS {
                assert!(t.men.iter().any(|m| m.level == l && m.role == r.0), "{l} {}", r.0);
                assert!(t.inputs.contains_key(&(l.to_string(), r.0.to_string(), "Speed".to_string())), "{l} {}", r.0);
            }
            assert!(t.measured.contains_key(l), "{l}");
        }
    }

    #[test]
    fn ten_points_follow_the_slope_and_the_bend() {
        let i = In { starter: 60.0, slope: 0.015, noise: 0.0008, bend: 0.0 };
        assert!((ten_at(i, 60.0) - 0.15).abs() < 1e-9);
        // A bend that pays less near the top: 10 more points from 80 are
        // worth less than from 50.
        let b = In { bend: -0.0003, ..i };
        assert!(ten_at(b, 80.0) < ten_at(b, 50.0));
        // Past the reach the bend goes on straight.
        assert!((bend_over(30.0, 20.0) - 20.0 * 40.0).abs() < 1e-9);
    }

    #[test]
    fn a_guard_pays_his_run_blocking_more_than_his_strength() {
        // Cain's question (2026-12-13): a run-blocking guard who is weak in
        // body, in a heavy run scheme.
        let t = tables();
        let pick = Pick { by_kind: vec![("offense", "PowerGap".to_string())] };
        let job = Job { t, level: "FBS", role: "RG".into(), pick: &pick };
        let run = job.input("RunBlocking").unwrap();
        let str = job.input("Strength").unwrap();
        assert!(ten_at(run, run.starter) > ten_at(str, str.starter));
        assert!(job.typical() > 0.0);
    }

    #[test]
    fn words_sit_against_the_jobs_top_skill() {
        assert_eq!(skill_word(0.15, 0.01, 0.2), "A lot");
        assert_eq!(skill_word(0.03, 0.01, 0.2), "Some");
        assert_eq!(skill_word(0.01, 0.001, 0.2), "Little");
        // Inside its noise a big number is still "Little".
        assert_eq!(skill_word(0.15, 0.1, 0.2), "Little");
        assert_eq!(man_word(1.0, 0.72), "Well above a typical starter");
        assert_eq!(man_word(0.7, 0.72), "About a typical starter");
        assert_eq!(man_word(-0.1, 0.72), "Below a typical backup");
    }

    #[test]
    fn every_spot_names_a_job_the_tables_have() {
        let t = tables();
        for s in Spot::ALL {
            let r = role_of_spot(s);
            if r.is_empty() {
                continue;
            }
            assert!(t.men.iter().any(|m| m.role == r), "{s:?} {r}");
        }
    }
}
