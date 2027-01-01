//! Coaches as world files hold them (memory diet, lane M2, item 9): every
//! field flat, by name, in the order files always had, while in memory a
//! coach's working part (`coach::Work`) sits behind a box that a retired
//! coach no longer keeps. A retired coach is written without the working
//! part's fields; a file that has them (every world written before) reads
//! them back, and a retired coach's are dropped as he loads. Both forms
//! name every field, so a field added to `Coach` or `Work` without them
//! doesn't build.

use std::collections::HashMap;

use super::coach::*;
use super::ethnicity::Ethnicity;
use super::ten::{AbilityFile, OldYours, old};

/// A coach as world files hold him.
#[derive(serde::Deserialize)]
#[serde(rename = "Coach")]
pub(crate) struct File {
    id: usize,
    name: String,
    ethnicity: Ethnicity,
    age: u32,
    #[serde(default = "crate::calendar::born::unknown")]
    born: crate::calendar::Date,
    ability: AbilityFile,
    /// Not in a file from before 31 December 2026: his network rating then.
    #[serde(default)]
    contacts: Option<f64>,
    #[serde(default)]
    learning_ceiling: Option<f64>,
    reputation: f64,
    personality: CoachPersonality,
    mentor: Option<usize>,
    ex_pro: bool,
    job: Option<Job>,
    history: Vec<Stint>,
    #[serde(default)]
    recent: Option<Vec<f64>>,
    wins: u32,
    losses: u32,
    titles: u32,
    career_titles: u32,
    retired: bool,
    #[serde(default)]
    prove_it: Option<i32>,
    #[serde(default)]
    ties: Option<HashMap<usize, f64>>,
    came_up: Group,
    #[serde(default)]
    units: Option<[UnitRecord; GROUP_COUNT]>,
    #[serde(default)]
    sportsmanship: Option<f64>,
    home_state: Option<usize>,
    #[serde(default)]
    decline_from: Option<f64>,
    #[serde(default)]
    decline_rate: Option<f64>,
    show_cause: Option<i32>,
    #[serde(default)]
    contract: Option<Contract>,
    #[serde(default)]
    systems: Option<super::systems::Systems>,
    #[serde(default)]
    stat_buzz: Option<f64>,
    #[serde(default)]
    style_set: Option<crate::tendencies::Style>,
    #[serde(default)]
    freedom_norm: Option<f64>,
    #[serde(default)]
    yours: Option<YoursFile>,
    #[serde(default)]
    played: Option<super::former::Played>,
    #[serde(default)]
    renown: f64,
    #[serde(default)]
    fame: f64,
    #[serde(default)]
    junior: Option<Junior>,
    #[serde(default)]
    strain: Option<crate::world::folk::coach_life::Strain>,
    #[serde(default)]
    away: Option<Away>,
    #[serde(default)]
    calls: super::staff::calls::Calls,
}

/// What only your own coach has, as files hold it: the plays he calls and,
/// before the ten attributes, four ratings of his own. His ability is the
/// ten; every other coach's is his ratings.
#[derive(serde::Deserialize)]
struct YoursFile {
    #[serde(flatten)]
    old: OldYours,
    #[serde(default)]
    calls_offense: bool,
    #[serde(default)]
    calls_defense: bool,
}

impl From<File> for Coach {
    fn from(f: File) -> Coach {
        let b = Work::default();
        let role = f.job.map(|j| j.role);
        let was_old = f.ability.old();
        let skill = match &f.yours {
            // Yours from before the ten turn into them.
            Some(y) => Skill::Yours(f.ability.read(Some(f.came_up), role, y.old)),
            // From 31 December 2026 to 1 January 2027 every coach was written
            // with the ten; his own ratings come back from them.
            None => Skill::His(f.ability.ratings(f.id as u64, f.came_up)),
        };
        let contacts = f.contacts.or(f.ability.contacts()).unwrap_or(10.0);
        // A file written without the working part (a retired coach) gives
        // a coach without one.
        let work = f.learning_ceiling.map(|top| {
            // Written with the ten, it stood on their scale.
            let learning_ceiling = if was_old || f.yours.is_some() { top } else { old::ceiling(top) };
            Box::new(Work {
                learning_ceiling,
                recent: f.recent.unwrap_or_default(),
                prove_it: f.prove_it,
                ties: f.ties.unwrap_or_default(),
                units: f.units.unwrap_or(b.units),
                sportsmanship: f.sportsmanship.unwrap_or(b.sportsmanship),
                decline_from: f.decline_from.unwrap_or(b.decline_from),
                decline_rate: f.decline_rate.unwrap_or(b.decline_rate),
                contract: f.contract,
                systems: f.systems.unwrap_or(b.systems),
                stat_buzz: f.stat_buzz.unwrap_or(b.stat_buzz),
                style_set: f.style_set,
                freedom_norm: f.freedom_norm.unwrap_or(b.freedom_norm),
                yours: f.yours.map(|y| Yours { calls_offense: y.calls_offense, calls_defense: y.calls_defense }),
                strain: f.strain.unwrap_or_default(),
                away: f.away,
                calls: f.calls,
            })
        });
        let mut c = Coach {
            id: f.id,
            name: f.name,
            ethnicity: f.ethnicity,
            age: f.age,
            born: f.born,
            reputation: f.reputation,
            mentor: f.mentor,
            ex_pro: f.ex_pro,
            job: f.job,
            history: f.history,
            wins: f.wins,
            losses: f.losses,
            titles: f.titles,
            career_titles: f.career_titles,
            retired: f.retired,
            came_up: f.came_up,
            home_state: f.home_state,
            show_cause: f.show_cause,
            played: f.played,
            renown: f.renown,
            fame: f.fame,
            junior: f.junior,
            contacts,
            skill,
            personality: f.personality,
            work,
        };
        c.retire_work();
        c
    }
}

impl<'de> serde::Deserialize<'de> for Coach {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Coach, D::Error> {
        File::deserialize(d).map(Coach::from)
    }
}

/// A coach as he is written. A retired coach without his working part
/// writes it blank, so older games of the same format still read the file.
#[derive(serde::Serialize)]
#[serde(rename = "Coach")]
struct View<'a> {
    id: usize,
    name: &'a str,
    ethnicity: Ethnicity,
    age: u32,
    born: crate::calendar::Date,
    ability: &'a Skill,
    contacts: f64,
    learning_ceiling: f64,
    reputation: f64,
    personality: &'a CoachPersonality,
    mentor: Option<usize>,
    ex_pro: bool,
    job: &'a Option<Job>,
    history: &'a Vec<Stint>,
    recent: &'a Vec<f64>,
    wins: u32,
    losses: u32,
    titles: u32,
    career_titles: u32,
    retired: bool,
    prove_it: &'a Option<i32>,
    ties: &'a HashMap<usize, f64>,
    came_up: Group,
    units: &'a [UnitRecord; GROUP_COUNT],
    sportsmanship: f64,
    home_state: Option<usize>,
    decline_from: f64,
    decline_rate: f64,
    show_cause: Option<i32>,
    contract: &'a Option<Contract>,
    systems: &'a super::systems::Systems,
    stat_buzz: f64,
    style_set: &'a Option<crate::tendencies::Style>,
    freedom_norm: f64,
    yours: &'a Option<Yours>,
    played: &'a Option<super::former::Played>,
    renown: f64,
    fame: f64,
    junior: &'a Option<Junior>,
    /// Written only once his first week has turned (lane CL7).
    #[serde(skip_serializing_if = "no_strain")]
    strain: &'a crate::world::folk::coach_life::Strain,
    /// Written only for a coach on a road out of a job (`staff::roads`).
    #[serde(skip_serializing_if = "Option::is_none")]
    away: Option<Away>,
    /// Written only once a head coach has settled it (`staff::calls`).
    #[serde(skip_serializing_if = "no_calls")]
    calls: super::staff::calls::Calls,
}

/// Nothing settled about calling plays: the file skips it.
fn no_calls(c: &super::staff::calls::Calls) -> bool {
    *c == Default::default()
}

/// No stress kept yet (a coach outside lane CL7's men, or before his
/// first week turned): the file skips it.
fn no_strain(s: &&crate::world::folk::coach_life::Strain) -> bool {
    !s.set
}

impl serde::Serialize for Coach {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let w = self.work.as_deref().unwrap_or_else(|| super::coach::blank_work());
        View {
            id: self.id,
            name: &self.name,
            ethnicity: self.ethnicity,
            age: self.age,
            born: self.born,
            ability: &self.skill,
            contacts: self.contacts,
            learning_ceiling: w.learning_ceiling,
            reputation: self.reputation,
            personality: &self.personality,
            mentor: self.mentor,
            ex_pro: self.ex_pro,
            job: &self.job,
            history: &self.history,
            recent: &w.recent,
            wins: self.wins,
            losses: self.losses,
            titles: self.titles,
            career_titles: self.career_titles,
            retired: self.retired,
            prove_it: &w.prove_it,
            ties: &w.ties,
            came_up: self.came_up,
            units: &w.units,
            sportsmanship: w.sportsmanship,
            home_state: self.home_state,
            decline_from: w.decline_from,
            decline_rate: w.decline_rate,
            show_cause: self.show_cause,
            contract: &w.contract,
            systems: &w.systems,
            stat_buzz: w.stat_buzz,
            style_set: &w.style_set,
            freedom_norm: w.freedom_norm,
            yours: &w.yours,
            played: &self.played,
            renown: self.renown,
            fame: self.fame,
            junior: &self.junior,
            strain: &w.strain,
            away: w.away,
            calls: w.calls,
        }
        .serialize(s)
    }
}
