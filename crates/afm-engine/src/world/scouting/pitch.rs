//! A high school coach recruiting to his school, at a risk (scouting
//! update SK42). Most states ban it: recruiting a kid from another school
//! for athletics is undue influence. Private schools draw from wider areas.
//! You can try: the kid and his family listen, and decide by the June
//! transfer season.
//!
//! Every pitch is an act of undue influence by your state's own rule from
//! the day you make it (infractions lane IF7), kept with who knows of it:
//! the boy, his family, and his coach when he hears of it, likelier the
//! louder your hunt. Whether it comes out is up to them; the ruling is the
//! association's (`infractions::association`), in weeks.
//!
//! Proposed, not confirmed: four pitches a season; a yes from about 20%
//! (more for a backup at a weaker school, less for a starter, far less
//! when a public school's family would have to move into your zone). While
//! suspended your school's games are coached without you.

use crate::calendar::Date;
use crate::calendar::infractions::RuleId;
use crate::world::infractions::{self, Channel, Gain, Knower, Org, Part, Party};
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

pub const PER_SEASON: usize = 4;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Pitch {
    pub id: u32,
    pub date: Date,
    pub from: usize,
    /// The family's answer, kept until June.
    pub yes: bool,
    /// He moved to your school.
    pub moved: bool,
    /// The day it comes out, in a file from before lane IF7 only.
    pub caught: Option<Date>,
    pub done: bool,
    /// Its act on the store of infractions (`World::infractions`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<u32>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Pitches {
    pub list: Vec<Pitch>,
    /// You are off the sideline until this day, by a case from before lane
    /// IF7 (`infractions::association` holds today's).
    pub suspended: Option<Date>,
}

/// Your school when you coach one.
fn yours(w: &World) -> Option<usize> {
    crate::world::front_office::school::your_school(w)
}

/// Whether your school's games go on without you today, by a case from
/// before lane IF7 (`association::head_out` reads both).
pub fn sits(w: &World, h: usize) -> bool {
    yours(w) == Some(h) && w.scouting.pitches.suspended.is_some_and(|d| w.today < d)
}

/// How likely he and his family say yes.
fn chance(w: &World, h: usize, i: usize) -> f64 {
    let p = &w.people[i];
    let (mine, his) = (&w.high_schools[h], &w.high_schools[p.hs]);
    let role = match p.last_role {
        Some(crate::player::PlayingTime::Backup) | None => 0.15,
        Some(crate::player::PlayingTime::Rotation) => 0.05,
        Some(_) => -0.1,
    };
    let near = if mine.county == his.county {
        0.0
    } else if mine.private {
        -0.05
    } else {
        -0.3
    };
    // Your hunt (SK67): the family's trust you built over the off-season.
    let warmth = crate::world::hunt::yours(w).filter(|x| x.id == p.player.id).map_or(0.0, |x| x.warmth as f64);
    (0.2 + 0.8 * (mine.prestige - his.prestige) + role + near + 0.25 * warmth).clamp(0.02, 0.7 + 0.15 * warmth)
}

/// How likely a pitch is to be said yes to now (the hunt's page).
pub fn chance_now(w: &World, id: u32) -> Option<f64> {
    let h = yours(w)?;
    let i = super::place(w, id)?;
    Some(chance(w, h, i))
}

/// You go after a kid at another school.
pub fn pitch(w: &mut World, id: u32) -> Result<String, String> {
    let h = yours(w).ok_or("Only a high school head coach recruits to his school.")?;
    let i = super::place(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.stage != Stage::HighSchool || p.class_of <= w.dates.season {
        return Err("Only a kid with a season of high school left.".into());
    }
    if p.hs == h {
        return Err("He plays for you already.".into());
    }
    if w.high_schools[p.hs].state != w.high_schools[h].state {
        return Err("Out of state: his family would have to move, and nobody moves for that.".into());
    }
    let season = w.dates.season;
    // Sandbox mode's contact rules: no count of families a year.
    let lift = w.sandbox(crate::world::sandbox::Switch::ContactRules);
    let list = &w.scouting.pitches.list;
    if list.iter().any(|x| x.id == id && !x.done) {
        return Err("You've made your pitch to his family already.".into());
    }
    if !lift && list.iter().filter(|x| x.date >= Date::ymd(season, 1, 1).add(-150)).count() >= PER_SEASON {
        return Err(format!("{PER_SEASON} families this year already: any more and people talk."));
    }
    let c = chance(w, h, i);
    let yes = key_uniform(0x5C42 ^ (w.options.seed as u64) << 16 ^ w.today.0 as u64, id as u64) < c;
    let (from, name) = (p.hs, p.name.clone());
    let act = Some(influence(w, h, id, from));
    w.scouting.pitches.list.push(Pitch { id, date: w.today, from, yes, moved: false, caught: None, done: false, act });
    let code = &w.states[w.high_schools[h].state].code;
    Ok(format!(
        "You talked to {name}'s family about coming to play for you. They'll decide by the June transfer season. {code}'s association bars recruiting: if it comes out, it costs you."
    ))
}

/// The chance the boy's coach hears you are after him, past what he hears
/// anyway: at your hunt's loudest (proposed, not confirmed).
const HEARD: f64 = 0.5;

/// Your talk with a family as an act: undue influence, with his coach
/// hearing of it the likelier the more people know you want him (your hunt,
/// SK67).
fn influence(w: &mut World, h: usize, id: u32, from: usize) -> u32 {
    let mut a = infractions::Act::new(w, RuleId::UndueInfluence, Org::School(h), Party::You);
    a.other = Some(Party::Player(id));
    a.against = Some(Org::School(from));
    a.head = w.career.as_ref().map(|c| c.coach);
    a.what.push("talked with his family about coming to play for you".into());
    let k = infractions::act(w, a);
    let heat = crate::world::hunt::yours(w).filter(|x| x.id == id).map_or(0.0, |x| crate::world::hunt::heat(w, x).0);
    if let Some(c) = w.high_schools[from].coach
        && !w.infractions.acts[k as usize].knew.iter().any(|x| x.who == Party::Coach(c))
        && key_uniform(0xCA06 ^ (w.options.seed as u64) << 16, k as u64) < HEARD * heat
    {
        w.infractions.acts[k as usize].knew.push(Knower { who: Party::Coach(c), part: Part::Rival });
    }
    k
}

/// June 15: the families who said yes move.
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(h) = yours(w) else { return };
    if w.scouting.pitches.list.iter().all(|x| x.done) {
        return;
    }
    let (_, m, dd) = d.parts();
    if m == 6 && dd == 15 {
        moves(w, h, d);
    }
    // A file from before lane IF7 that already knew the day it comes out:
    // his old coach reports it to the association then.
    let due: Vec<usize> = (0..w.scouting.pitches.list.len())
        .filter(|&k| {
            let x = &w.scouting.pitches.list[k];
            !x.done && x.caught == Some(d)
        })
        .collect();
    for k in due {
        let x = w.scouting.pitches.list[k].clone();
        w.scouting.pitches.list[k].done = true;
        let act = influence(w, h, x.id, x.from);
        w.infractions.acts[act as usize].gained = Gain::Moved;
        w.scouting.pitches.list[k].act = Some(act);
        let who = w.high_schools[x.from].coach.map(|c| (Party::Coach(c), Part::Rival));
        infractions::knowers::lead(w, act, Channel::Rival, who);
    }
    // A pitch that came to nothing, or a move that never came out, closes
    // after a season.
    for x in w.scouting.pitches.list.iter_mut() {
        if !x.done && x.caught.is_none() && x.date.add(400) <= d {
            x.done = true;
        }
    }
}

fn moves(w: &mut World, h: usize, d: Date) {
    let st = w.high_schools[h].state;
    let texas = w.states[st].code == "TX";
    let rule = w.states[st].transfer;
    let to_name = w.school_name(h).to_string();
    let mut landed = false;
    let mut lines: Vec<String> = Vec::new();
    let ks: Vec<usize> = (0..w.scouting.pitches.list.len()).filter(|&k| !w.scouting.pitches.list[k].done).collect();
    for k in ks {
        let x = w.scouting.pitches.list[k].clone();
        if x.moved || x.date.add(365) < d {
            continue;
        }
        let Some(i) = super::place(w, x.id) else { continue };
        if !x.yes || w.people[i].stage != Stage::HighSchool || w.people[i].hs != x.from {
            w.scouting.pitches.list[k].done = true;
            let name = w.people[i].name.clone();
            lines.push(format!("{name}'s family decided to stay put."));
            continue;
        }
        // The association already has it: they stay out of it.
        if x.act.is_some_and(|k| w.infractions.acts[k as usize].case.is_some()) {
            w.scouting.pitches.list[k].done = true;
            let name = w.people[i].name.clone();
            lines.push(format!("{name}'s family backed out once the association asked about it."));
            continue;
        }
        let from_name = w.school_name(x.from).to_string();
        let today = w.today;
        let p = &mut w.people[i];
        // An athletic transfer: Texas sits him a year; elsewhere the
        // state's rule.
        p.sit_out = if texas { 1.0 } else { rule.sit_out.max(0.5) };
        p.hs_transfers = p.hs_transfers.saturating_add(1);
        p.move_school(h, today);
        let age = p.player.age;
        p.note(format!("At {age} he transferred from {from_name} to {to_name}."));
        let name = p.name.clone();
        w.note_talent(i);
        lines.push(format!("{name} transferred in from {from_name}."));
        w.scouting.pitches.list[k].moved = true;
        w.scouting.pitches.list[k].done = true;
        if let Some(k) = x.act {
            w.infractions.acts[k as usize].gained = Gain::Moved;
        }
        landed = true;
    }
    if landed {
        w.rebuild_rosters();
    }
    if !lines.is_empty() {
        crate::world::front_office::tell(w, d, lines.join(" "), false);
    }
}
