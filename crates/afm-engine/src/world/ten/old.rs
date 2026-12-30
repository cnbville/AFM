//! Careers from before the ten attributes. Your setup numbers were a flat
//! list of 19 then (teaching by position group, motivation, recruiting,
//! network and four of your own); a file that has them turns into the ten as
//! it loads, and is written with the ten from then on.

use super::archetype::Path;
use super::{AbilityFile, Attr, OldYours};
use crate::world::World;
use crate::calendar::Date;
use crate::world::coach::{Ability, Group, Role, Yours};
use crate::world::ethnicity::Ethnicity;
use crate::world::seat::{Profile, You};

/// `You` as any file holds it.
#[derive(serde::Deserialize)]
pub(crate) struct YouFile {
    name: String,
    age: u32,
    #[serde(default = "crate::calendar::born::unknown")]
    born: Date,
    ethnicity: Ethnicity,
    home_state: usize,
    ex_pro: bool,
    reputation: f64,
    /// The ten; in a file from before them the numbers lie beside the rest.
    #[serde(default)]
    ability: Option<Ability>,
    #[serde(default)]
    contacts: Option<f64>,
    #[serde(default)]
    path: Path,
    #[serde(default)]
    teaching: Option<Vec<f64>>,
    #[serde(default)]
    scheme: Option<f64>,
    #[serde(default)]
    game_management: Option<f64>,
    #[serde(default)]
    motivation: Option<f64>,
    #[serde(default)]
    discipline: Option<f64>,
    #[serde(default)]
    recruiting: Option<f64>,
    #[serde(default)]
    network: Option<f64>,
    #[serde(default)]
    relationships: Option<f64>,
    style: crate::tendencies::Style,
    #[serde(default)]
    road: String,
    #[serde(default)]
    yours: YoursNow,
    #[serde(default)]
    profile: Profile,
    #[serde(default)]
    aura: f64,
    #[serde(default)]
    came_up: Option<Group>,
    #[serde(default)]
    renown: f64,
    #[serde(default)]
    played: Option<u8>,
    #[serde(default)]
    she: bool,
}

#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct YoursNow {
    calls_offense: bool,
    calls_defense: bool,
    play_calling: Option<f64>,
    adaptation: Option<f64>,
    evaluation: Option<f64>,
    negotiating: Option<f64>,
}

impl From<YouFile> for You {
    fn from(f: YouFile) -> You {
        let old = OldYours {
            adaptation: f.yours.adaptation,
            evaluation: f.yours.evaluation,
            negotiating: f.yours.negotiating,
            play_calling: f.yours.play_calling,
        };
        let ability = f.ability.unwrap_or_else(|| {
            AbilityFile {
                teaching: f.teaching,
                scheme: f.scheme,
                game_management: f.game_management,
                motivation: f.motivation,
                discipline: f.discipline,
                recruiting: f.recruiting,
                relationships: f.relationships,
                ..Default::default()
            }
            .read(0, f.came_up, Some(Role::HeadCoach), Some(old))
        });
        You {
            name: f.name,
            age: f.age,
            born: f.born,
            ethnicity: f.ethnicity,
            home_state: f.home_state,
            ex_pro: f.ex_pro,
            reputation: f.reputation,
            ability,
            contacts: f.contacts.or(f.network).unwrap_or(10.0),
            path: f.path,
            style: f.style,
            road: f.road,
            yours: Yours { calls_offense: f.yours.calls_offense, calls_defense: f.yours.calls_defense },
            profile: f.profile,
            aura: f.aura,
            came_up: f.came_up,
            renown: f.renown,
            played: f.played,
            she: f.she,
        }
    }
}

/// An attribute as a career's file names it: one of the ten, or what a file
/// from before them had (a rating of its own eleven, or teaching a group).
pub(crate) fn attr<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Attr, D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Any {
        Now(Attr),
        Rating {
            #[serde(rename = "Rating")]
            name: String,
        },
        Teach {
            #[serde(rename = "Teach")]
            _group: usize,
        },
    }
    use serde::Deserialize;
    Ok(match Any::deserialize(d)? {
        Any::Now(a) => a,
        Any::Rating { name } => NAMES.iter().find(|x| x.0 == name).map_or(Attr::Leadership, |x| x.1),
        Any::Teach { .. } => Attr::Development,
    })
}

/// The eleven ratings lesson points went into before the ten, in the order
/// the bank kept them, and the attribute each is part of now.
const NAMES: [(&str, Attr); 11] = [
    ("Motivation", Attr::Leadership),
    ("Discipline", Attr::Discipline),
    ("Relationships", Attr::Relationships),
    ("Recruiting", Attr::Evaluation),
    ("Network", Attr::Relationships),
    ("GameManagement", Attr::GameManagement),
    ("Scheme", Attr::Scheme),
    ("PlayCalling", Attr::Scheme),
    ("Adaptation", Attr::Adjustments),
    ("Evaluation", Attr::Evaluation),
    ("Negotiating", Attr::Negotiation),
];

/// What a career from before the ten had earned and not placed goes where
/// it was earned, and the letter that asked where is closed. Runs after a
/// file loads and finds nothing in a newer one.
pub(crate) fn settle(w: &mut World) {
    let bank = std::mem::take(&mut w.storylines.credit.bank);
    let teach = std::mem::take(&mut w.legacy.teach);
    let letter = w.storylines.credit.letter.take();
    let Some(c) = w.career.as_mut() else { return };
    if let Some(m) = letter.and_then(|id| c.desk.mails.iter_mut().find(|m| m.id == id)) {
        m.answers.clear();
        m.answer_by = None;
        m.if_not.clear();
    }
    let Some(co) = w.coaches.get_mut(c.coach) else { return };
    let mut give = |a: Attr, by: f32| {
        if by > 0.0 {
            co.ability.set(a, co.ability.get(a) + by as f64);
        }
    };
    for (x, (_, a)) in bank.iter().zip(NAMES) {
        give(a, *x);
    }
    // The bank was by position group; a point there was one of eight.
    give(Attr::Development, teach.iter().sum::<f32>() / 8.0);
    crate::world::staff_read::settle(&mut c.staff_book);
    crate::world::folk::coach_look::settle(w);
}
