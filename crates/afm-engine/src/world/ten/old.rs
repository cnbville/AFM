//! Careers from before the ten attributes. Your setup numbers were a flat
//! list of 19 then (teaching by position group, motivation, recruiting,
//! network and four of your own); a file that has them turns into the ten as
//! it loads, and is written with the ten from then on.
//!
//! And the way back for everybody else: from 31 December 2026 to 1 January
//! 2027 every coach in the world was written with the ten. They were only
//! ever meant for you, so another coach's turn back into his ratings as the
//! file loads (`AbilityFile::ratings`).

use super::archetype::Path;
use super::{AbilityFile, Attr, OldYours, sizes};
use crate::calendar::Date;
use crate::rng::clamp;
use crate::world::World;
use crate::world::coach::{Ability, GROUP_COUNT, Group, Ratings, Role, Yours};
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
            .read(f.came_up, Some(Role::HeadCoach), old)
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

/// A number of the ten back on the scale ratings are on: the way back from
/// `sizes::from_file`.
fn rating(a: Attr, v: f64) -> f64 {
    let top = sizes::from_measured(a, 17.0);
    clamp(sizes::measured(a, if v > top { top + (v - top) * 0.75 } else { v }), 1.0, 20.0)
}

/// Another coach's learning ceiling, from a file that had it on the ten.
pub(crate) fn ceiling(top: f64) -> f64 {
    rating(Attr::Development, top)
}

impl AbilityFile {
    /// Another coach's ratings from a file: his own, or back from the ten he
    /// was written with. What his players got from him, what he called and
    /// whom he brought in stay what they were; how well he knows the other
    /// rooms is his own again (keyed by `id`, the same at every load).
    pub(crate) fn ratings(&self, id: u64, came_up: Group) -> Ratings {
        let v = |x: Option<f64>| x.unwrap_or(10.0);
        if self.old() {
            let t = self.teaching.as_deref().unwrap_or_default();
            return Ratings {
                teaching: std::array::from_fn(|g| t.get(g).copied().unwrap_or(10.0)),
                scheme: v(self.scheme),
                game_management: v(self.game_management),
                motivation: v(self.motivation),
                discipline: v(self.discipline),
                recruiting: v(self.recruiting),
                relationships: v(self.relationships),
            };
        }
        let at = |a: Attr, x: Option<f64>| rating(a, v(x));
        let taught = at(Attr::Development, self.development);
        let teaching: [f64; GROUP_COUNT] = std::array::from_fn(|g| {
            let g = Group::ALL[g];
            let own = if g == came_up { 0.0 } else { crate::world::season::key_normal(0x7EAC + g as u64, id) };
            clamp(taught + sizes::familiar(came_up, g) + own, 1.0, 20.0)
        });
        let relationships = at(Attr::Relationships, self.relationships);
        Ratings {
            teaching,
            scheme: at(Attr::Scheme, self.scheme),
            game_management: at(Attr::GameManagement, self.game_management),
            motivation: at(Attr::Leadership, self.leadership),
            discipline: at(Attr::Discipline, self.discipline),
            recruiting: sizes::RECRUIT_TRUST * relationships
                + sizes::RECRUIT_JUDGE * at(Attr::Evaluation, self.evaluation)
                + sizes::RECRUIT_PAY * at(Attr::Negotiation, self.negotiation),
            relationships,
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
    crate::world::staff_read::settle(&mut c.staff_book);
    let me = c.coach;
    crate::world::folk::coach_look::settle(w);
    let Some(ten) = w.coaches.get_mut(me).and_then(|co| co.ten_mut()) else { return };
    let mut give = |a: Attr, by: f32| {
        if by > 0.0 {
            ten.set(a, ten.get(a) + by as f64);
        }
    };
    for (x, (_, a)) in bank.iter().zip(NAMES) {
        give(a, *x);
    }
    // The bank was by position group; a point there was one of eight.
    give(Attr::Development, teach.iter().sum::<f32>() / 8.0);
}
