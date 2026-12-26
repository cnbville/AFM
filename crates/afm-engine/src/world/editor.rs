//! The in-game editor (Cain, 2026-12-17): type over any number on any
//! player, for your own A/B tests. Apart from sandbox mode, which lifts your
//! own limits and shows the truth but never changes a player.
//!
//! Off by default. The first time it goes on, the career is marked for good
//! (`Editor::since`, on its saves too) and every edit is logged with the
//! values before and after, so each can be put back. Nothing here is
//! special-cased by the world: an edited player is read by the AI, the
//! engine and the books like any other, and the world keeps playing as it
//! always does, so a 99 speed man of 31 still declines.
//!
//! One door, `apply`, takes a batch of keys and values for one player and
//! returns the log entry. A key names a slot: `a.speed` a skill now,
//! `c.speed` its ceiling, `l.speed` its limit (the 17 skills that have
//! one), `h.*` hidden game traits, `k.0`-`k.6` knacks, `p.*` and `t.*`
//! personality, `n.<i>` tendencies, `b.*` the body he grows into, `x.age`,
//! `m.*` money and fame; `x.position`, `contract` and `nil` are whole
//! changes. `lock` puts a padlock on one skill: `keep_locks` puts it back
//! after every step of the clock. `docs/reference/how-it-works/editor.md`.

use super::World;
use crate::attributes::{Attr, Category, MIN_RATING, RATING_BOUND};
use crate::calendar::Date;
use crate::player::Trait;
use crate::positions::Position;
use crate::progression;
use crate::tendencies::Tend;
use serde_json::{Value, json};

/// The editor on your career, saved with it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Editor {
    /// The editor is on: players' pages carry its tab.
    #[serde(default)]
    pub on: bool,
    /// The day it first went on: a career that ever used it stays marked,
    /// on its saves too.
    #[serde(default)]
    pub since: Option<Date>,
    /// Every edit, oldest first.
    #[serde(default)]
    pub log: Vec<Edit>,
    /// The next edit's number.
    #[serde(default)]
    pub next: u32,
    /// Skills with a padlock: put back to their number after every step of
    /// the clock (`keep_locks`).
    #[serde(default)]
    pub locks: Vec<Lock>,
}

/// One padlocked skill of one player.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Lock {
    /// His player id.
    pub id: u32,
    /// The skill's key (`speed`).
    pub key: String,
    /// The number he is held at.
    pub value: f64,
}

/// One edit of one player: what changed, with each value before and after.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Edit {
    pub n: u32,
    pub date: Date,
    /// His player id.
    pub id: u32,
    pub name: String,
    pub changes: Vec<Change>,
    /// Put back by `undo`.
    #[serde(default)]
    pub undone: bool,
}

/// One slot's change. `old` and `new` are what `put` takes to restore or
/// repeat it; `from` and `to` are the words the log shows.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Change {
    pub key: String,
    pub label: String,
    pub old: Value,
    pub new: Value,
    pub from: String,
    pub to: String,
}

const TRAIT_KEYS: [&str; 8] =
    ["ambition", "loyalty", "greed", "temper", "ego", "leadership", "professionalism", "adaptability"];
const TRAIT_LABELS: [&str; 8] =
    ["Ambition", "Loyalty", "Greed", "Temper", "Ego", "Leadership", "Professionalism", "Adaptability"];
const KNACKS: [&str; 7] = [
    "Coverage knack",
    "Routes knack",
    "Blocking knack",
    "Rushing knack",
    "Passing mechanics knack",
    "Tackling knack",
    "Body knack",
];

/// What a key names.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Attr(Attr),
    Ceil(Attr),
    Limit(Attr),
    /// A limit's own part, in half points (the log's and the undo's form).
    Over(Attr),
    Consistency,
    Temperament,
    Recovery,
    Bloom,
    Longevity,
    Injury,
    Wear,
    Knack(usize),
    WorkEthic,
    Coachability,
    Competitiveness,
    LoveOfGame,
    Trait(usize),
    Aura,
    Aptitude,
    Tend(Tend),
    Height,
    Weight,
    Arm,
    Hand,
    Wingspan,
    Frame,
    Age,
    Brand,
    Followers,
}

fn attr_of(key: &str) -> Option<Attr> {
    Attr::ALL.iter().copied().find(|a| a.key() == key)
}

fn parse(key: &str) -> Option<Slot> {
    let (head, rest) = key.split_once('.')?;
    Some(match head {
        "a" => Slot::Attr(attr_of(rest)?),
        "c" => Slot::Ceil(attr_of(rest)?),
        "l" => Slot::Limit(attr_of(rest).filter(|&a| progression::limited_index(a).is_some())?),
        "o" => Slot::Over(attr_of(rest).filter(|&a| progression::limited_index(a).is_some())?),
        "h" => match rest {
            "consistency" => Slot::Consistency,
            "temperament" => Slot::Temperament,
            "recovery" => Slot::Recovery,
            "bloom" => Slot::Bloom,
            "longevity" => Slot::Longevity,
            "injury" => Slot::Injury,
            "wear" => Slot::Wear,
            _ => return None,
        },
        "k" => Slot::Knack(rest.parse::<usize>().ok().filter(|&i| i < 7)?),
        "p" => match rest {
            "work_ethic" => Slot::WorkEthic,
            "coachability" => Slot::Coachability,
            "competitiveness" => Slot::Competitiveness,
            "love_of_game" => Slot::LoveOfGame,
            _ => return None,
        },
        "t" => match rest {
            "aura" => Slot::Aura,
            "aptitude" => Slot::Aptitude,
            _ => Slot::Trait(TRAIT_KEYS.iter().position(|&k| k == rest)?),
        },
        "n" => Slot::Tend(*Tend::ALL.get(rest.parse::<usize>().ok()?)?),
        "b" => match rest {
            "height" => Slot::Height,
            "weight" => Slot::Weight,
            "arm" => Slot::Arm,
            "hand" => Slot::Hand,
            "wingspan" => Slot::Wingspan,
            "frame" => Slot::Frame,
            _ => return None,
        },
        "x" if rest == "age" => Slot::Age,
        "m" => match rest {
            "brand" => Slot::Brand,
            "followers" => Slot::Followers,
            _ => return None,
        },
        _ => return None,
    })
}

/// The lowest and highest number a slot takes, and its step on screen.
pub fn range(key: &str) -> (f64, f64, f64) {
    match parse(key) {
        Some(Slot::Attr(_) | Slot::Ceil(_) | Slot::Limit(_)) => (MIN_RATING, RATING_BOUND, 1.0),
        Some(Slot::Over(_)) => (0.0, 255.0, 1.0),
        Some(Slot::Consistency | Slot::Temperament | Slot::Recovery | Slot::Injury) => (1.0, 20.0, 1.0),
        Some(Slot::Bloom) => (-5.0, 5.0, 0.1),
        Some(Slot::Longevity) => (-8.0, 8.0, 0.5),
        Some(Slot::Wear) => (0.0, 30.0, 0.5),
        Some(Slot::Knack(_)) => (-3.0, 3.0, 0.1),
        Some(Slot::WorkEthic | Slot::Coachability | Slot::Competitiveness | Slot::LoveOfGame) => (1.0, 20.0, 1.0),
        Some(Slot::Trait(_) | Slot::Aura | Slot::Aptitude) => (1.0, 20.0, 1.0),
        Some(Slot::Tend(_)) => (1.0, 20.0, 1.0),
        Some(Slot::Height) => (54.0, 96.0, 0.5),
        Some(Slot::Weight | Slot::Frame) => (120.0, 450.0, 1.0),
        Some(Slot::Arm | Slot::Wingspan) => (20.0, 100.0, 0.25),
        Some(Slot::Hand) => (6.0, 14.0, 0.125),
        Some(Slot::Age) => (14.0, 45.0, 1.0),
        Some(Slot::Brand) => (0.0, 20_000_000.0, 10_000.0),
        Some(Slot::Followers) => (0.0, 50_000_000.0, 1_000.0),
        None => (0.0, 0.0, 1.0),
    }
}

/// The words for a slot.
fn label_of(s: Slot) -> String {
    match s {
        Slot::Attr(a) => a.label().to_string(),
        Slot::Ceil(a) => format!("{} ceiling", a.label()),
        Slot::Limit(a) | Slot::Over(a) => format!("{} limit", a.label()),
        Slot::Consistency => "Consistency".into(),
        Slot::Temperament => "Temperament".into(),
        Slot::Recovery => "Recovery".into(),
        Slot::Bloom => "Bloom".into(),
        Slot::Longevity => "Longevity".into(),
        Slot::Injury => "Injury proneness".into(),
        Slot::Wear => "Wear".into(),
        Slot::Knack(i) => KNACKS[i].into(),
        Slot::WorkEthic => "Work ethic".into(),
        Slot::Coachability => "Coachability".into(),
        Slot::Competitiveness => "Competitiveness".into(),
        Slot::LoveOfGame => "Love of the game".into(),
        Slot::Trait(i) => TRAIT_LABELS[i].into(),
        Slot::Aura => "Aura".into(),
        Slot::Aptitude => "Learning aptitude".into(),
        Slot::Tend(t) => t.label().into(),
        Slot::Height => "Height (grown)".into(),
        Slot::Weight => "Weight (grown)".into(),
        Slot::Arm => "Arm length".into(),
        Slot::Hand => "Hand size".into(),
        Slot::Wingspan => "Wingspan".into(),
        Slot::Frame => "Frame weight".into(),
        Slot::Age => "Age".into(),
        Slot::Brand => "Brand money a year".into(),
        Slot::Followers => "Followers".into(),
    }
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// A slot's number on a person now.
fn read(w: &World, i: usize, s: Slot) -> f64 {
    let p = &w.people[i];
    let pl = &p.player;
    match s {
        Slot::Attr(a) => pl.attributes.get(a),
        Slot::Ceil(a) => pl.ceilings.get(a),
        Slot::Limit(a) => progression::limit(pl, a).unwrap_or(pl.ceilings.get(a)),
        Slot::Over(a) => progression::limited_index(a).map_or(0.0, |li| pl.prog.over[li] as f64),
        Slot::Consistency => pl.game.consistency,
        Slot::Temperament => pl.game.temperament,
        Slot::Recovery => pl.game.recovery,
        Slot::Bloom => pl.bloom,
        Slot::Longevity => pl.longevity,
        Slot::Injury => pl.injury_proneness,
        Slot::Wear => pl.wear,
        Slot::Knack(k) => pl.prog.knack[k] as f64 / 25.0,
        Slot::WorkEthic => pl.personality.work_ethic,
        Slot::Coachability => pl.personality.coachability,
        Slot::Competitiveness => pl.personality.competitiveness,
        Slot::LoveOfGame => pl.personality.love_of_game,
        Slot::Trait(k) => pl.personality.traits.get(Trait::ALL[k]),
        Slot::Aura => pl.personality.traits.aura as f64,
        Slot::Aptitude => pl.personality.traits.aptitude as f64,
        Slot::Tend(t) => pl.tend.v[t.index()] as f64,
        Slot::Height => pl.body.height,
        Slot::Weight => pl.body.weight,
        Slot::Arm => pl.body.arm,
        Slot::Hand => pl.body.hand,
        Slot::Wingspan => pl.body.wingspan,
        Slot::Frame => pl.body.frame_weight,
        Slot::Age => p.age_on(w.today) as f64,
        Slot::Brand => p.brand as f64,
        Slot::Followers => p.followers as f64,
    }
}

/// Writes a slot (already inside its range).
fn write(w: &mut World, i: usize, s: Slot, v: f64) {
    let today = w.today;
    let p = &mut w.people[i];
    match s {
        Slot::Attr(a) => {
            p.player.attributes.set(a, v);
            // An edit or an undo of a padlocked skill moves the padlock with it.
            let (id, now) = (p.player.id, p.player.attributes.get(a));
            if let Some(l) =
                w.career.as_mut().and_then(|k| k.editor.locks.iter_mut().find(|l| l.id == id && l.key == a.key()))
            {
                l.value = now;
            }
        }
        Slot::Ceil(a) => p.player.ceilings.set(a, v),
        Slot::Limit(a) => {
            progression::set_limit(&mut p.player, a, v);
        }
        Slot::Over(a) => progression::set_over(&mut p.player, a, v as u8),
        Slot::Consistency => p.player.game.consistency = v,
        Slot::Temperament => p.player.game.temperament = v,
        Slot::Recovery => p.player.game.recovery = v,
        Slot::Bloom => p.player.bloom = v,
        Slot::Longevity => p.player.longevity = v,
        Slot::Injury => p.player.injury_proneness = v,
        Slot::Wear => p.player.wear = v,
        Slot::Knack(k) => {
            // His knacks are drawn once; draw them first so a later draw
            // never writes over this one.
            progression::ensure(&mut p.player);
            p.player.prog.knack[k] = (v * 25.0).round().clamp(-127.0, 127.0) as i8;
        }
        Slot::WorkEthic => p.player.personality.work_ethic = v,
        Slot::Coachability => p.player.personality.coachability = v,
        Slot::Competitiveness => p.player.personality.competitiveness = v,
        Slot::LoveOfGame => p.player.personality.love_of_game = v,
        Slot::Trait(k) => p.player.personality.traits.set(Trait::ALL[k], v),
        Slot::Aura => p.player.personality.traits.aura = v.round().clamp(1.0, 20.0) as u8,
        Slot::Aptitude => p.player.personality.traits.aptitude = v.round().clamp(1.0, 20.0) as u8,
        Slot::Tend(t) => p.player.tend.set(t, v),
        Slot::Height => {
            // The staffs that place him read his frame's height, which moves
            // with him.
            p.player.body.frame_height += v - p.player.body.height;
            p.player.body.height = v;
        }
        Slot::Weight => p.player.body.weight = v,
        Slot::Arm => p.player.body.arm = v,
        Slot::Hand => p.player.body.hand = v,
        Slot::Wingspan => p.player.body.wingspan = v,
        Slot::Frame => p.player.body.frame_weight = v,
        Slot::Age => {
            // Every age the game shows counts from his birth date: move it
            // by whole years, keeping the day.
            let new = v.round() as u32;
            if p.born != crate::calendar::born::UNKNOWN {
                let now = crate::calendar::born::age_on(p.born, today);
                let (y, m, d) = p.born.parts();
                let d = if m == 2 && d == 29 { 28 } else { d };
                p.born = Date::ymd(y + now as i32 - new as i32, m, d);
            }
            p.player.age = new;
        }
        Slot::Brand => p.brand = v as f32,
        Slot::Followers => p.followers = v as u32,
    }
}

fn num_text(s: Slot, v: f64) -> String {
    match s {
        Slot::Brand => super::front_office::dollars(v),
        Slot::Height => crate::body::height_text(v),
        Slot::Followers => format!("{v:.0}"),
        _ if (v - v.round()).abs() < 0.005 => format!("{v:.0}"),
        _ => format!("{:.2}", r2(v)).trim_end_matches('0').to_string(),
    }
}

// ---------- the editor on the career ----------

impl World {
    /// The editor is on (a career, and its switch).
    pub fn editor_on(&self) -> bool {
        self.career.as_ref().is_some_and(|k| k.editor.on)
    }

    /// Turns the editor on or off. The first time it goes on, the career is
    /// marked for good.
    pub fn set_editor(&mut self, on: bool) {
        let today = self.today;
        let Some(k) = self.career.as_mut() else { return };
        k.editor.on = on;
        if on {
            k.editor.since.get_or_insert(today);
        }
    }
}

fn person_of(w: &World, id: u32) -> Result<usize, String> {
    w.people.binary_search_by_key(&id, |p| p.player.id).map_err(|_| "No such player.".to_string())
}

/// The words for a position change.
fn position_named(name: &str) -> Option<Position> {
    Position::ALL.iter().copied().find(|p| p.name() == name)
}

fn money(v: f64) -> String {
    super::front_office::dollars(v)
}

// ---------- the contract ----------

/// The terms the editor's form shows for his contract: years left to pay,
/// a year's average, the signing bonus's share of the total and the share of
/// the rest guaranteed at signing.
fn contract_terms(c: &super::pro::money::Contract, year: i32) -> Value {
    let total = c.total();
    let real = c.years.iter().filter(|x| !x.void && x.year >= year).count().max(1);
    let (bonus, rest) = if total > 0.0 {
        (c.signing_bonus / total, (c.guaranteed() - c.signing_bonus).max(0.0) / total)
    } else {
        (0.0, 0.0)
    };
    json!({
        "years": real,
        "apy": c.apy().round(),
        "bonus_share": r2(bonus.clamp(0.0, 0.9)),
        "guarantee_share": r2(rest.clamp(0.0, 0.9)),
        "no_trade": c.no_trade,
        "through": c.last_year(),
        "kind": format!("{:?}", c.kind),
    })
}

fn contract_text(c: Option<&super::pro::money::Contract>) -> String {
    match c {
        None => "No contract".into(),
        Some(c) => format!(
            "{} year{} at {} a year, {} guaranteed",
            c.real_years(),
            if c.real_years() == 1 { "" } else { "s" },
            money(c.apy()),
            money(c.guaranteed())
        ),
    }
}

fn nil_text(d: Option<&super::nil_bid::NilDeal>) -> String {
    match d {
        None => "No deal".into(),
        Some(d) => format!("{} a year, through {}", money(d.amount), d.last()),
    }
}

// ---------- the view ----------

fn category_name(c: Category) -> &'static str {
    match c {
        Category::Physical => "Physical",
        Category::Passing => "Passing",
        Category::Running => "Running",
        Category::Receiving => "Receiving",
        Category::LinePlay => "Line play",
        Category::Defense => "Defense",
        Category::KickingAndSnapping => "Kicking and snapping",
        Category::Mental => "Mental",
    }
}

fn field(key: &str, label: &str, v: f64) -> Value {
    let (min, max, step) = range(key);
    json!({ "key": key, "label": label, "v": r2(v), "min": min, "max": max, "step": step })
}

fn fields(w: &World, i: usize, keys: &[String]) -> Vec<Value> {
    keys.iter()
        .filter_map(|k| {
            let s = parse(k)?;
            Some(field(k, &label_of(s), read(w, i, s)))
        })
        .collect()
}

/// Everything the editor's tab shows for one player.
pub fn view(w: &World, id: u32) -> Result<Value, String> {
    let i = person_of(w, id)?;
    let p = &w.people[i];
    let pl = &p.player;
    let locks: Vec<&Lock> = w.career.iter().flat_map(|k| k.editor.locks.iter()).filter(|l| l.id == id).collect();
    // Skills, with each one's ceiling and (for 17 of them) limit. In an open
    // career a skill coaches teach has neither, and no knack or aptitude
    // stands behind it: only his body keeps its ceilings and its knack.
    let open = w.open_development();
    let skills: Vec<Value> = Attr::ALL
        .iter()
        .map(|&a| {
            let k = a.key();
            let free = open && crate::open_learning::teachable(a);
            let lim = !free && progression::limited_index(a).is_some();
            json!({
                "key": k,
                "label": a.label(),
                "group": category_name(a.category()),
                "now": r2(pl.attributes.get(a)),
                "ceil": (!free).then(|| r2(pl.ceilings.get(a))),
                "limit": lim.then(|| r2(read(w, i, Slot::Limit(a)))),
                "locked": locks.iter().any(|l| l.key == k),
            })
        })
        .collect();
    let hidden: Vec<String> =
        ["h.consistency", "h.temperament", "h.recovery", "h.injury", "h.wear", "h.bloom", "h.longevity"]
            .map(String::from)
            .to_vec();
    let knacks: Vec<String> = (if open { 6 } else { 0 }..7).map(|k| format!("k.{k}")).collect();
    let mut hid = fields(w, i, &hidden);
    hid.extend(fields(w, i, &knacks));
    let mut pers: Vec<String> =
        ["p.work_ethic", "p.coachability", "p.competitiveness", "p.love_of_game"].map(String::from).to_vec();
    pers.extend(TRAIT_KEYS.iter().map(|k| format!("t.{k}")));
    pers.push("t.aura".into());
    if !open {
        pers.push("t.aptitude".into());
    }
    let tends: Vec<String> = Tend::ALL.iter().map(|t| format!("n.{}", t.index())).collect();
    let body: Vec<String> =
        ["b.height", "b.weight", "b.frame", "b.arm", "b.hand", "b.wingspan"].map(String::from).to_vec();
    let life: Vec<String> = ["x.age"].map(String::from).to_vec();
    let mut groups = vec![
        json!({ "name": "Hidden game traits and knacks", "note": "Consistency, temperament, recovery and injury proneness run 1 to 20. Bloom and longevity are in years. A knack is a z: 0 is typical, above 0.84 has the knack.", "fields": hid }),
        json!({ "name": "Personality", "note": "1 to 20, 10 is average.", "fields": fields(w, i, &pers) }),
        json!({ "name": "Tendencies", "note": "How often he tries it, 1 to 20.", "fields": fields(w, i, &tends) }),
        json!({ "name": "Body", "note": "The adult body he grows into: his body today follows it by his age.", "fields": fields(w, i, &body) }),
        json!({ "name": "Age", "note": "Moves his birth date by whole years. His class, eligibility and contract stay as they are.", "fields": fields(w, i, &life) }),
    ];
    if p.pro.is_none() && p.college.is_some() {
        groups.push(json!({ "name": "Fame and brand money", "note": "His own deals and following, apart from what his school and collective pay him.", "fields": fields(w, i, &["m.brand".to_string(), "m.followers".to_string()]) }));
    }
    // His contract (a pro) or NIL deal (a college man).
    let contract = p.pro.as_ref().and_then(|c| {
        let k = c.contract.as_ref()?;
        Some(json!({ "team": k.team, "terms": contract_terms(k, w.year), "text": contract_text(Some(k)) }))
    });
    let signed = p.pro.as_ref().is_some_and(|c| c.team.is_some());
    let nil = (p.pro.is_none() && p.college.is_some()).then(|| {
        let d = p.cal.more.nil_deal.as_ref();
        let year = d.map_or_else(|| super::nil_bid::deal_year(w.today), |d| d.year);
        json!({
            "amount": d.map_or(0.0, |d| d.amount.round()),
            "years": d.map_or(1, |d| d.years_left().max(1)),
            "year": year,
            "text": nil_text(d),
        })
    });
    Ok(json!({
        "id": id,
        "name": p.name,
        "position": pl.position.name(),
        "positions": Position::ALL.iter().map(|x| x.name()).collect::<Vec<_>>(),
        "age": p.age_on(w.today),
        "skills": skills,
        "groups": groups,
        "contract": contract,
        "can_sign": signed,
        "nil": nil,
    }))
}

// ---------- applying an edit ----------

fn clamp_to(key: &str, v: f64) -> f64 {
    let (lo, hi, _) = range(key);
    v.clamp(lo, hi)
}

/// Applies a batch of changes to one player: `edits` are (key, value) as the
/// editor's form sends them. `keep` leaves a skill's ceiling and limit
/// where they are (to test the limits themselves); otherwise setting a skill
/// above its ceiling lifts the ceiling to it, and a ceiling above its limit
/// lifts the limit, so the next development step doesn't pull him back down.
/// Returns the edit's log entry, or an error that changed nothing.
pub fn apply(w: &mut World, id: u32, edits: &[(String, Value)], keep: bool) -> Result<Edit, String> {
    if !w.editor_on() {
        return Err("Turn the editor on in Settings first.".into());
    }
    let i = person_of(w, id)?;
    // Check everything first: a bad key or value changes nothing.
    for (k, v) in edits {
        match k.as_str() {
            "x.position" => {
                let name = v.as_str().ok_or("Pick a position.")?;
                position_named(name).ok_or_else(|| format!("No position called {name}."))?;
            }
            "contract" => {
                let t = v.as_object().ok_or("The contract needs its terms.")?;
                if t.get("years").and_then(Value::as_f64).is_none() || t.get("apy").and_then(Value::as_f64).is_none() {
                    return Err("The contract needs its years and what it pays a year.".into());
                }
                let p = &w.people[i];
                if p.pro.as_ref().is_none_or(|c| c.team.is_none() && c.contract.is_none()) {
                    return Err("He has no club: only a player on a club's books has a contract to edit.".into());
                }
            }
            "nil" => {
                if v.get("amount").and_then(Value::as_f64).is_none() {
                    return Err("The NIL deal needs what it pays a year.".into());
                }
                let p = &w.people[i];
                if p.pro.is_some() || p.college.is_none() {
                    return Err("Only a college player has a NIL deal.".into());
                }
            }
            _ => {
                parse(k).ok_or_else(|| format!("No field called {k}."))?;
                v.as_f64().ok_or_else(|| format!("{k} needs a number."))?;
            }
        }
    }
    let mut changes: Vec<Change> = Vec::new();
    let mut touched: Vec<Slot> = Vec::new();
    for (k, v) in edits {
        match k.as_str() {
            "x.position" => {
                let new = position_named(v.as_str().unwrap_or("")).unwrap();
                let old = w.people[i].player.position;
                if old != new {
                    crate::athlete::set_position(&mut w.people[i].player, new);
                    changes.push(Change {
                        key: k.clone(),
                        label: "Position".into(),
                        old: json!(old.name()),
                        new: json!(new.name()),
                        from: old.name().into(),
                        to: new.name().into(),
                    });
                }
            }
            "contract" => change_contract(w, i, v, &mut changes),
            "nil" => change_nil(w, i, v, &mut changes),
            _ => {
                let s = parse(k).unwrap();
                let new = clamp_to(k, v.as_f64().unwrap());
                let old = read(w, i, s);
                if (old - new).abs() < 1e-9 {
                    continue;
                }
                put(w, i, s, k, old, new, &mut changes);
                touched.push(s);
            }
        }
    }
    if !keep {
        for s in touched {
            let a = match s {
                Slot::Attr(a) | Slot::Ceil(a) => a,
                _ => continue,
            };
            // A skill above its ceiling lifts the ceiling to it.
            let (now, ceil) = (read(w, i, Slot::Attr(a)), read(w, i, Slot::Ceil(a)));
            if ceil < now {
                put(w, i, Slot::Ceil(a), &format!("c.{}", a.key()), ceil, now, &mut changes);
            }
            // A ceiling above the limit lifts the limit.
            if progression::limited_index(a).is_some() {
                let (ceil, lim) = (read(w, i, Slot::Ceil(a)), read(w, i, Slot::Limit(a)));
                if lim + 1e-9 < ceil.max(now) {
                    put(w, i, Slot::Limit(a), &format!("l.{}", a.key()), lim, ceil.max(now), &mut changes);
                }
            }
        }
    }
    if changes.is_empty() {
        return Err("Nothing changed.".into());
    }
    let today = w.today;
    let name = w.people[i].name.clone();
    let k = w.career.as_mut().ok_or("Start a career first.")?;
    let n = k.editor.next + 1;
    k.editor.next = n;
    let edit = Edit { n, date: today, id, name, changes, undone: false };
    k.editor.log.push(edit.clone());
    // Every reading kept for the day reads him again (`World::moment`).
    w.people_edited += 1;
    Ok(edit)
}

/// Puts a padlock on one skill of one player, or takes it off. A locked
/// skill is put back to the number it has now after every step of the clock,
/// and its ceiling and limit never sit under it, so growth, decline,
/// training and injuries can't move it. Locking is one logged edit with its
/// own Undo.
pub fn lock(w: &mut World, id: u32, skill: &str, on: bool) -> Result<Edit, String> {
    if !w.editor_on() {
        return Err("Turn the editor on in Settings first.".into());
    }
    let i = person_of(w, id)?;
    let a = attr_of(skill).ok_or_else(|| format!("No skill called {skill}."))?;
    let held = w.career.as_ref().and_then(|k| k.editor.locks.iter().find(|l| l.id == id && l.key == skill)).cloned();
    let label = format!("Padlock: {}", a.label());
    let mut changes: Vec<Change> = Vec::new();
    match (on, held) {
        (true, Some(_)) => return Err("That skill is already locked.".into()),
        (false, None) => return Err("That skill is not locked.".into()),
        (true, None) => {
            let now = read(w, i, Slot::Attr(a));
            // Nothing under it: the ceiling and the limit rise to the number.
            let ceil = read(w, i, Slot::Ceil(a));
            if ceil < now {
                put(w, i, Slot::Ceil(a), &format!("c.{skill}"), ceil, now, &mut changes);
            }
            if progression::limited_index(a).is_some() {
                let lim = read(w, i, Slot::Limit(a));
                if lim + 1e-9 < now {
                    put(w, i, Slot::Limit(a), &format!("l.{skill}"), lim, now, &mut changes);
                }
            }
            let k = w.career.as_mut().ok_or("Start a career first.")?;
            k.editor.locks.push(Lock { id, key: skill.into(), value: now });
            changes.push(Change {
                key: format!("z.{skill}"),
                label,
                old: Value::Null,
                new: json!(now),
                from: "open".into(),
                to: format!("locked at {}", num_text(Slot::Attr(a), now)),
            });
        }
        (false, Some(l)) => {
            let k = w.career.as_mut().ok_or("Start a career first.")?;
            k.editor.locks.retain(|x| !(x.id == id && x.key == skill));
            changes.push(Change {
                key: format!("z.{skill}"),
                label,
                old: json!(l.value),
                new: Value::Null,
                from: format!("locked at {}", num_text(Slot::Attr(a), l.value)),
                to: "open".into(),
            });
        }
    }
    let today = w.today;
    let name = w.people[i].name.clone();
    let k = w.career.as_mut().ok_or("Start a career first.")?;
    let n = k.editor.next + 1;
    k.editor.next = n;
    let edit = Edit { n, date: today, id, name, changes, undone: false };
    k.editor.log.push(edit.clone());
    // Every reading kept for the day reads him again (`World::moment`).
    w.people_edited += 1;
    Ok(edit)
}

/// Puts every padlocked skill back to its number, and its ceiling and limit
/// at or above it. The clock calls it after every step and every day's end,
/// so nothing that moves a rating (growth, decline, training, injuries) holds
/// past the step. A career with no padlock pays one check.
pub(crate) fn keep_locks(w: &mut World) {
    let Some(k) = w.career.as_ref() else { return };
    if k.editor.locks.is_empty() {
        return;
    }
    let locks = k.editor.locks.clone();
    for l in &locks {
        let (Ok(i), Some(a)) = (person_of(w, l.id), attr_of(&l.key)) else { continue };
        let pl = &mut w.people[i].player;
        if (pl.attributes.get(a) - l.value).abs() > 1e-9 {
            pl.attributes.set(a, l.value);
        }
        if pl.ceilings.get(a) < l.value {
            pl.ceilings.set(a, l.value);
        }
        if progression::limited_index(a).is_some() && progression::limit(pl, a).is_some_and(|x| x + 1e-9 < l.value) {
            progression::set_limit(pl, a, l.value);
        }
    }
}

/// Writes one slot and logs it. A limit is logged as its own part so the
/// undo gives back exactly what was there.
fn put(w: &mut World, i: usize, s: Slot, key: &str, old: f64, new: f64, out: &mut Vec<Change>) {
    let label = label_of(s);
    if let Slot::Limit(a) = s {
        let o = read(w, i, Slot::Over(a));
        write(w, i, s, new);
        let n = read(w, i, Slot::Over(a));
        out.push(Change {
            key: format!("o.{}", a.key()),
            label,
            old: json!(o),
            new: json!(n),
            from: num_text(s, old),
            to: num_text(s, read(w, i, s)),
        });
        return;
    }
    write(w, i, s, new);
    // What the slot reads now (a number is rounded to what it stores).
    let now = read(w, i, s);
    out.push(Change {
        key: key.into(),
        label,
        old: json!(old),
        new: json!(now),
        from: num_text(s, old),
        to: num_text(s, now),
    });
}

/// Replaces his contract with one built from the form's terms, as of this
/// league year.
fn change_contract(w: &mut World, i: usize, v: &Value, out: &mut Vec<Change>) {
    use super::pro::money;
    let year = w.year;
    let t = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
    let years = t("years", 1.0).round().clamp(1.0, 10.0) as u32;
    let apy = t("apy", 0.0).clamp(0.0, 1.0e9);
    let bonus = t("bonus_share", 0.0).clamp(0.0, 0.9);
    let guaranteed = t("guarantee_share", 0.0).clamp(0.0, 1.0 - bonus);
    let no_trade = v.get("no_trade").and_then(Value::as_bool).unwrap_or(false);
    let pro = w.people[i].pro.as_mut().expect("checked");
    let old = pro.contract.clone();
    let (team, kind) = match &old {
        Some(c) => (c.team, c.kind),
        None => (pro.team.expect("checked"), money::Kind::Veteran),
    };
    let mut terms = money::Terms::flat(years, apy);
    terms.bonus_share = bonus;
    terms.base_guarantee = guaranteed;
    terms.no_trade = no_trade;
    let mut new = money::build(team, kind, year, &terms);
    // The checks he has had this season stay his.
    if let Some(old) = &old {
        new.takes_over(old, year);
    }
    let (from, to) = (contract_text(old.as_ref()), contract_text(Some(&new)));
    out.push(Change {
        key: "contract".into(),
        label: "Contract".into(),
        old: serde_json::to_value(&old).unwrap_or(Value::Null),
        new: serde_json::to_value(&new).unwrap_or(Value::Null),
        from,
        to,
    });
    pro.contract = Some(new);
}

/// Replaces his NIL deal for the coming money year.
fn change_nil(w: &mut World, i: usize, v: &Value, out: &mut Vec<Change>) {
    use super::nil_bid::{DealKind, NilDeal, deal_year};
    let amount = v.get("amount").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 1.0e9);
    let n = v.get("years").and_then(Value::as_f64).unwrap_or(1.0).round().clamp(1.0, 6.0) as i32;
    let today = w.today;
    let p = &mut w.people[i];
    let old = p.cal.more.nil_deal;
    let new = (amount >= 1.0).then(|| {
        let year = old.map_or_else(|| deal_year(today), |d| d.year);
        NilDeal {
            year,
            amount,
            kind: old.map_or(DealKind::Signed, |d| d.kind),
            through: if n > 1 { year + n - 1 } else { 0 },
        }
    });
    out.push(Change {
        key: "nil".into(),
        label: "NIL deal".into(),
        old: serde_json::to_value(old).unwrap_or(Value::Null),
        new: serde_json::to_value(new).unwrap_or(Value::Null),
        from: nil_text(old.as_ref()),
        to: nil_text(new.as_ref()),
    });
    p.cal.more.nil_deal = new;
}

/// Puts an edit back: every change in it, last first, to the value before.
/// What was edited since is overwritten. An edit that was undone stays on
/// the log, marked.
pub fn undo(w: &mut World, n: u32) -> Result<String, String> {
    if !w.editor_on() {
        return Err("Turn the editor on in Settings first.".into());
    }
    let k = w.career.as_ref().ok_or("Start a career first.")?;
    let edit = k.editor.log.iter().find(|e| e.n == n).cloned().ok_or("No such edit.")?;
    if edit.undone {
        return Err("That edit is already undone.".into());
    }
    let i = person_of(w, edit.id).map_err(|_| "He is no longer in the world.".to_string())?;
    for c in edit.changes.iter().rev() {
        match c.key.as_str() {
            "x.position" => {
                if let Some(pos) = c.old.as_str().and_then(position_named) {
                    crate::athlete::set_position(&mut w.people[i].player, pos);
                }
            }
            "contract" => {
                let year = w.year;
                let mut old: Option<super::pro::money::Contract> =
                    serde_json::from_value(c.old.clone()).unwrap_or(None);
                if let Some(pro) = w.people[i].pro.as_mut() {
                    if let (Some(k), Some(now)) = (old.as_mut(), pro.contract.as_ref()) {
                        k.takes_over(now, year);
                    }
                    pro.contract = old;
                }
            }
            "nil" => w.people[i].cal.more.nil_deal = serde_json::from_value(c.old.clone()).unwrap_or(None),
            key if key.starts_with("z.") => {
                // A padlock goes back to open, or to the number it held.
                let skill = &key[2..];
                if let Some(k) = w.career.as_mut() {
                    k.editor.locks.retain(|x| !(x.id == edit.id && x.key == skill));
                    if let Some(v) = c.old.as_f64() {
                        k.editor.locks.push(Lock { id: edit.id, key: skill.into(), value: v });
                    }
                }
            }
            key => {
                if let (Some(s), Some(v)) = (parse(key), c.old.as_f64()) {
                    write(w, i, s, v);
                }
            }
        }
    }
    let name = edit.name.clone();
    if let Some(e) = w.career.as_mut().and_then(|k| k.editor.log.iter_mut().find(|e| e.n == n)) {
        e.undone = true;
    }
    w.people_edited += 1;
    Ok(format!("Put {name} back as he was before that edit."))
}

/// The log, newest first, for the editor's page: all edits, or one player's.
pub fn log(w: &World, id: Option<u32>) -> Value {
    let Some(k) = w.career.as_ref() else { return json!([]) };
    let rows: Vec<Value> = k
        .editor
        .log
        .iter()
        .rev()
        .filter(|e| id.is_none_or(|x| e.id == x))
        .take(200)
        .map(|e| {
            json!({
                "n": e.n,
                "date": e.date.to_string(),
                "id": e.id,
                "name": e.name,
                "undone": e.undone,
                "changes": e.changes.iter().map(|c| json!({ "label": c.label, "from": c.from, "to": c.to })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!(rows)
}

/// What you have changed on one player by hand, for the note at the top of
/// his page: the edits still standing, what kinds of number they touched,
/// whether any touched how he develops, the latest changes and his
/// padlocks. `Null` when nothing of yours stands on him.
pub fn touched(w: &World, id: u32) -> Value {
    let Some(k) = w.career.as_ref() else { return Value::Null };
    let edits: Vec<&Edit> = k.editor.log.iter().filter(|e| e.id == id && !e.undone).collect();
    let locks: Vec<&Lock> = k.editor.locks.iter().filter(|l| l.id == id).collect();
    if edits.is_empty() && locks.is_empty() {
        return Value::Null;
    }
    let mut kinds: Vec<&'static str> = Vec::new();
    let mut development = !locks.is_empty();
    for c in edits.iter().flat_map(|e| e.changes.iter()) {
        let (kind, dev) = change_kind(&c.key);
        development |= dev;
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    // How he develops first, in the order the editor's page lists them.
    kinds.sort_by_key(|k| KIND_ORDER.iter().position(|x| x == k).unwrap_or(KIND_ORDER.len()));
    let changes: Vec<Value> = edits
        .iter()
        .rev()
        .flat_map(|e| e.changes.iter().map(move |c| (e, c)))
        .take(6)
        .map(|(e, c)| json!({ "date": crate::calendar::short_text(e.date), "label": c.label, "from": c.from, "to": c.to }))
        .collect();
    let changed = edits.iter().map(|e| e.changes.len()).sum::<usize>();
    json!({
        "development": development,
        "edits": edits.len(),
        "changes_n": changed,
        "first": edits.first().map(|e| crate::calendar::short_text(e.date)),
        "last": edits.last().map(|e| crate::calendar::short_text(e.date)),
        "kinds": kinds,
        "changes": changes,
        "locks": locks
            .iter()
            .filter_map(|l| attr_of(&l.key).map(|a| format!("{} at {}", a.label(), num_text(Slot::Attr(a), l.value))))
            .collect::<Vec<_>>(),
    })
}

/// The kinds of number in the order the note lists them.
const KIND_ORDER: [&str; 13] = [
    "skills",
    "ceilings",
    "limits",
    "padlocks",
    "development traits",
    "knacks",
    "makeup",
    "body",
    "age",
    "personality",
    "tendencies",
    "position",
    "money",
];

/// A change's kind for the note, and whether it touches how he develops
/// (his skills, their ceilings and limits, the traits and knacks growth
/// reads, his work ethic and coachability, his body and his age).
fn change_kind(key: &str) -> (&'static str, bool) {
    let head = key.split_once('.').map_or(key, |x| x.0);
    match head {
        "a" => ("skills", true),
        "c" => ("ceilings", true),
        "l" | "o" => ("limits", true),
        "z" => ("padlocks", true),
        "h" => ("development traits", true),
        "k" => ("knacks", true),
        "p" => ("makeup", true),
        "b" => ("body", true),
        "x" if key == "x.age" => ("age", true),
        "x" => ("position", false),
        "t" if key == "t.aptitude" => ("development traits", true),
        "t" => ("personality", false),
        "n" => ("tendencies", false),
        _ => ("money", false),
    }
}
