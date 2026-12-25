//! A promise in your own words heard in a talk (custom promises lane PW2,
//! `docs/design/custom-promises.md`, sections 6 and 10).
//!
//! The ear reads a typed promise that none of the built kinds names onto
//! one fact of the catalogue (`FactRead`): the fact's key, what it's about,
//! the mark and number, the seasons it covers, his side and in writing. The
//! game checks the reading (the fact fits him at your seat today, the
//! argument is one the world keeps, the dates make sense) and turns it into
//! the builder's `Draft`, so a typed promise and a built one are the same
//! promise (`parts::make`). The ear decides nothing else.
//!
//! A real promise on something the world doesn't keep ("you'll wear #1")
//! comes back as "no fact" with a short label: no promise, a talking point
//! (agreed item 9), "Heard as" says what's missing, and the label goes on a
//! list kept with your save (`Folk::missing_facts`), so the facts people
//! promise most can be added later, each in its own small lane. Every pick
//! here is proposed, not confirmed.

use super::catalogue::{self, CATALOGUE, Fact, installed, role_code, staff, system_code, system_words, systems};
use super::{Ctx, Draft, Mark};
use crate::calendar::Date;
use crate::positions::Position;
use crate::world::World;
use crate::world::capital::rooms::Room;
use crate::world::coach::{Group, Role};
use crate::world::folk::talks::PromiseTo;
use crate::world::folk::{Team, terms};

/// A promise of care: vague words with nothing to check (agreed point 3).
pub const CARE: &str = "care";
/// A promise on a fact the world doesn't keep.
pub const NO_FACT: &str = "no_fact";

/// The catalogue facts the ear may name for a promise none of the built
/// kinds names (`say::PROMISE_KINDS` keeps a start, a role, touches, who
/// he's ahead of, a position, his place, a contract, that you'd stay, an
/// early chance, no redshirt, usage, the draft and a captaincy), then care
/// and no fact. Proposed, not confirmed.
pub const EAR_FACTS: [&str; 13] = [
    "practice",
    "snaps",
    "season",
    "scholarship",
    "school_pay",
    "graduates",
    "club",
    "coach_job",
    "system",
    "signings",
    "room",
    CARE,
    NO_FACT,
];

/// The longest missing-fact label kept, in characters.
pub const LABEL_MAX: usize = 60;
/// The most missing facts kept with a save (the least said go first).
pub const MISSING_MAX: usize = 40;

/// A promise on one fact as the ear heard it: codes the game resolved from
/// the ear's labels, for the game to check (`draft`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FactRead {
    /// The ear's key: one of `EAR_FACTS`.
    pub key: String,
    /// What was promised, when the world keeps no fact for it ("his jersey
    /// number"); empty otherwise.
    pub missing: String,
    /// A coach the line named, by index.
    pub coach: Option<u32>,
    /// The argument as said (a position, a job, a system, a room, a season
    /// line), in the ear's labels; empty when it named none.
    pub arg: String,
    pub mark: Option<Mark>,
    pub n: Option<f32>,
    /// The number multiplies what he has now ("doubles" is 2).
    pub times: bool,
    /// The last season it covers: 0 this season, 1 next season, and on.
    pub span: u8,
    /// His side: `Fact::Clean` or `Fact::Eligible`.
    pub side: Option<Fact>,
    pub written: bool,
}

/// One promise the world couldn't hold you to, counted with your save.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Missing {
    pub label: String,
    pub count: u32,
    pub first: Date,
    pub last: Date,
}

/// The names a fact's argument takes in the ear's labels, with its code:
/// a position's short name, a coach's job, a system, a room, a season line.
pub fn arg_names(f: Fact) -> Vec<(u16, String)> {
    match f {
        Fact::Position | Fact::Signings => Position::ALL.iter().map(|p| (p.index() as u16, p.name().into())).collect(),
        Fact::CoachJob => {
            let mut v = vec![
                (role_code(Role::OffensiveCoordinator), "oc".to_string()),
                (role_code(Role::DefensiveCoordinator), "dc".to_string()),
            ];
            v.extend(Group::ALL.iter().map(|&g| (role_code(Role::PositionCoach(g)), format!("{} coach", g.name()))));
            v
        }
        Fact::System => systems().into_iter().map(|(c, t)| (c, system_name(&t))).collect(),
        Fact::Room => Room::ALL.iter().map(|r| (*r as u16, r.words().to_string())).collect(),
        Fact::Season => {
            // The builder's order (`catalogue::season_key`): the season
            // keys, then the lines.
            terms::SEASON_KEYS
                .iter()
                .map(|k| k.0)
                .chain(terms::LINES.iter().map(|l| l.key))
                .enumerate()
                .map(|(k, x)| (k as u16, x.to_string()))
                .collect()
        }
        _ => Vec::new(),
    }
}

/// A system's name as the ear says it: "Air Raid", "4-3 front", "Cover 3".
fn system_name(words: &str) -> String {
    let t = ["the ", "a "].iter().fold(words, |t, x| t.strip_prefix(x).unwrap_or(t));
    t.strip_suffix(" offense").unwrap_or(t).to_string()
}

/// Every argument name the ear may give, once each, in order (the ear's
/// form takes them as one list).
pub fn all_arg_names() -> Vec<String> {
    let mut v = vec![String::new()];
    for f in [Fact::Position, Fact::CoachJob, Fact::System, Fact::Room, Fact::Season] {
        for (_, n) in arg_names(f) {
            if !v.contains(&n) {
                v.push(n);
            }
        }
    }
    v
}

/// The fact an ear key names, if it's one the ear may name.
pub fn fact_of(key: &str) -> Option<Fact> {
    EAR_FACTS.contains(&key).then(|| CATALOGUE.iter().find(|e| e.key == key).map(|e| e.fact)).flatten()
}

/// "Heard as" for a promise on a fact the world doesn't keep.
pub fn missing_words(label: &str) -> String {
    if label.is_empty() {
        "the game doesn't keep what you promised".into()
    } else {
        format!("the game doesn't keep {label}")
    }
}

/// A missing fact's label, plain and short.
pub fn label(s: &str) -> String {
    let t: String = s.trim().trim_end_matches('.').to_lowercase().chars().take(LABEL_MAX).collect();
    t.trim().to_string()
}

/// The builder's draft for a promise the ear heard, or why the game can't
/// hold you to it (in words for "Heard as").
pub fn draft(w: &World, c: &Ctx, r: &FactRead, words: &str, public: bool) -> Result<Draft, String> {
    if r.key == NO_FACT {
        return Err(missing_words(&label(&r.missing)));
    }
    let mut d = Draft { written: r.written, public, words: super::trim_words(words), ..Draft::default() };
    if r.key == CARE {
        let PromiseTo::Player(_) = c.to else { return Err("a promise of care is made to a player".into()) };
        super::build(w, c, &d)?;
        return Ok(d);
    }
    let fact = fact_of(&r.key).ok_or_else(|| missing_words(""))?;
    let e = catalogue::entry(fact);
    let team = Team::seat(w).ok_or("you have no team")?;
    if !catalogue::fits(w, c, team, fact) {
        return Err(format!(
            "{} isn't something you can promise him at your seat today",
            crate::text::lower_first(e.name)
        ));
    }
    let i = match c.to {
        PromiseTo::Player(id) => crate::world::folk::person(w, id),
        _ => None,
    };
    let arg = arg_names(fact).into_iter().find(|(_, n)| n.eq_ignore_ascii_case(r.arg.trim())).map(|x| x.0);
    let said = r.arg.trim();
    let unkept = || if said.is_empty() { missing_words("") } else { missing_words(said) };
    d.fact = e.code;
    d.mark = r.mark.filter(|m| e.marks.contains(m)).unwrap_or(e.marks[0]) as u8;
    d.span = r.span.min(5);
    match fact {
        Fact::Snaps => {
            let now = i.map_or(0.5, |i| crate::world::folk::promise::share_now(w, i) as f32);
            let n = r.n.map_or(now.max(0.25), |n| if n > 1.0 { n / 100.0 } else { n });
            d.n = n.clamp(0.05, 1.0);
        }
        Fact::Season => {
            d.arg = arg.ok_or_else(unkept)?;
            // A title or the postseason is its own mark (`terms::read`
            // reads 1 for it); any other line needs the number you said.
            let own_mark = catalogue::season_key(d.arg).is_some_and(|k| terms::read(None, k, None, false).is_some());
            d.n = r.n.or(own_mark.then_some(1.0)).ok_or("you gave him no number to hold you to")?;
        }
        Fact::SchoolPay => {
            let now = i.map_or(0.0, |i| w.people[i].nil_paid() as f32);
            d.n = match (r.n, r.times) {
                (Some(x), true) => now * x,
                (Some(x), false) => x,
                (None, _) => 0.0,
            };
            if r.times && now <= 0.0 {
                return Err("the school pays him nothing now, so there is nothing to multiply".into());
            }
        }
        // Said to a coach, it's his own job; else the coach named, or the
        // one in the job named.
        Fact::CoachJob => match (c.to, r.coach) {
            (PromiseTo::Coach(_), _) => {}
            (_, Some(k)) => d.about = k,
            _ => {
                let role = arg.ok_or_else(|| "you named no coach on your staff".to_string())?;
                let k = staff(w, team).into_iter().find(|x| role_code(x.1) == role).map(|x| x.0).ok_or_else(|| {
                    format!("you have no {} on your staff", catalogue::role_of(role).map_or("such coach", |x| x.name()))
                })?;
                d.about = k as u32;
            }
        },
        Fact::System => {
            d.arg = match arg {
                Some(a) => a,
                None if said.is_empty() => installed(w, team).map(|x| system_code(0, x.off)).ok_or_else(unkept)?,
                None => return Err(unkept()),
            };
            system_words(d.arg).ok_or_else(unkept)?;
        }
        Fact::Signings => {
            d.arg = match arg {
                Some(a) => a,
                None if said.is_empty() => i.map(|i| w.people[i].player.position as u16).ok_or_else(unkept)?,
                None => return Err(unkept()),
            };
            let most = d.mark == Mark::AtMost as u8;
            d.n = r.n.map_or(if most { 0.0 } else { 1.0 }, |n| n.round().max(0.0));
        }
        Fact::Room => {
            d.arg = arg.ok_or_else(unkept)?;
            d.n = r.n.map_or(3.0, |n| n.round().clamp(1.0, 5.0));
        }
        _ => {}
    }
    if let Some(sf) = r.side
        && catalogue::sides(w, c).iter().any(|x| x.0 == sf.code())
    {
        d.side = sf.code();
    }
    super::build(w, c, &d)?;
    Ok(d)
}

/// Counts a promise the world couldn't hold you to on the list kept with
/// your save.
pub fn note_missing(w: &mut World, said: &str) {
    let l = label(said);
    if l.is_empty() {
        return;
    }
    let today = w.today;
    let list = &mut w.folk.missing_facts;
    if let Some(m) = list.iter_mut().find(|m| m.label == l) {
        m.count += 1;
        m.last = today;
        return;
    }
    if list.len() >= MISSING_MAX
        && let Some(k) = list.iter().enumerate().min_by_key(|(_, m)| (m.count, m.last)).map(|x| x.0)
    {
        list.remove(k);
    }
    list.push(Missing { label: l, count: 1, first: today, last: today });
}

/// The list, most said first.
pub fn missing(w: &World) -> Vec<Missing> {
    let mut v = w.folk.missing_facts.clone();
    v.sort_by(|a, b| b.count.cmp(&a.count).then(b.last.cmp(&a.last)));
    v
}
