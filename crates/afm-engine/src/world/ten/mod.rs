//! The ten coaching attributes: what every coach in the world is rated in,
//! you, your staff and every rival on one scale of 1 to 20 (5 is weak, 10
//! ordinary, 16 stands out). Each changes one direct thing, and how much is
//! in one file (`ten::sizes`). An archetype (`ten::archetype`) only sets
//! where a coach starts and gives him two abilities nobody else has; every
//! coach can grow all ten, by doing them (`ten::growth`).
//!
//! Recruiting is no attribute: it comes out of judging right, winning trust
//! and paying (`Ability::recruiting`).

pub mod archetype;
pub(crate) mod field;
pub mod growth;
pub mod headhunter;
pub mod old;
pub mod sizes;

use super::coach::{Group, Role};
use crate::rng::clamp;

/// One of the ten.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Attr {
    Evaluation,
    Relationships,
    Negotiation,
    Development,
    Leadership,
    Scheme,
    Preparation,
    Adjustments,
    GameManagement,
    Discipline,
}

pub const ATTRS: usize = 10;

impl Attr {
    /// Five that build your team, then five that win you games.
    pub const ALL: [Attr; ATTRS] = [
        Attr::Evaluation,
        Attr::Relationships,
        Attr::Negotiation,
        Attr::Development,
        Attr::Leadership,
        Attr::Scheme,
        Attr::Preparation,
        Attr::Adjustments,
        Attr::GameManagement,
        Attr::Discipline,
    ];

    /// The key the screens and the world log use.
    pub fn key(self) -> &'static str {
        match self {
            Attr::Evaluation => "evaluation",
            Attr::Relationships => "relationships",
            Attr::Negotiation => "negotiation",
            Attr::Development => "development",
            Attr::Leadership => "leadership",
            Attr::Scheme => "scheme",
            Attr::Preparation => "preparation",
            Attr::Adjustments => "adjustments",
            Attr::GameManagement => "game_management",
            Attr::Discipline => "discipline",
        }
    }

    pub fn by_key(k: &str) -> Option<Attr> {
        Attr::ALL.into_iter().find(|a| a.key() == k)
    }

    pub fn name(self) -> &'static str {
        match self {
            Attr::Evaluation => "Evaluation",
            Attr::Relationships => "Relationships",
            Attr::Negotiation => "Negotiation",
            Attr::Development => "Player Development",
            Attr::Leadership => "Leadership",
            Attr::Scheme => "Scheme",
            Attr::Preparation => "Preparation",
            Attr::Adjustments => "Adjustments",
            Attr::GameManagement => "Game Management",
            Attr::Discipline => "Discipline",
        }
    }

    /// Whether it builds your team (the first five) or wins you games.
    pub fn builds(self) -> bool {
        (self as usize) < 5
    }
}

/// A coach's ten attributes, 1-20 each. Yours are shown to you; anybody
/// else's come as your staff's read of him.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(from = "AbilityFile")]
pub struct Ability {
    /// Judging players and coaches.
    pub evaluation: f64,
    /// Winning a man's trust.
    pub relationships: f64,
    /// What a man signs for.
    pub negotiation: f64,
    /// How much better his players get.
    pub development: f64,
    /// How soon a team is over a loss.
    pub leadership: f64,
    /// How many of his players fit what he runs.
    pub scheme: f64,
    /// How much of the next opponent he knows before the game.
    pub preparation: f64,
    /// How soon he answers what hurts him in a game.
    pub adjustments: f64,
    /// The hard decisions: fourth downs, the clock, timeouts.
    pub game_management: f64,
    /// How few flags his team draws.
    pub discipline: f64,
}

impl Ability {
    pub fn all(v: f64) -> Ability {
        Ability::from([v; ATTRS])
    }

    pub fn get(&self, a: Attr) -> f64 {
        self.parts()[a as usize]
    }

    pub fn set(&mut self, a: Attr, v: f64) {
        *self.part_mut(a) = clamp(v, 1.0, 20.0);
    }

    pub fn parts(&self) -> [f64; ATTRS] {
        [
            self.evaluation,
            self.relationships,
            self.negotiation,
            self.development,
            self.leadership,
            self.scheme,
            self.preparation,
            self.adjustments,
            self.game_management,
            self.discipline,
        ]
    }

    pub(crate) fn part_mut(&mut self, a: Attr) -> &mut f64 {
        match a {
            Attr::Evaluation => &mut self.evaluation,
            Attr::Relationships => &mut self.relationships,
            Attr::Negotiation => &mut self.negotiation,
            Attr::Development => &mut self.development,
            Attr::Leadership => &mut self.leadership,
            Attr::Scheme => &mut self.scheme,
            Attr::Preparation => &mut self.preparation,
            Attr::Adjustments => &mut self.adjustments,
            Attr::GameManagement => &mut self.game_management,
            Attr::Discipline => &mut self.discipline,
        }
    }

    /// Overall coaching strength as a head coach would show it on Saturdays.
    pub fn head_coach_value(&self) -> f64 {
        sizes::HEAD_COACH.iter().zip(self.parts()).map(|(w, v)| w * v).sum()
    }

    /// How well he brings players in, 1-20. No attribute of its own: it
    /// comes out of winning trust, judging right and paying.
    pub fn recruiting(&self) -> f64 {
        sizes::RECRUIT_TRUST * self.relationships
            + sizes::RECRUIT_JUDGE * self.evaluation
            + sizes::RECRUIT_PAY * self.negotiation
    }

    /// How well he calls plays, 1-20: his scheme.
    pub fn calling(&self) -> f64 {
        self.scheme
    }
}

impl From<[f64; ATTRS]> for Ability {
    fn from(p: [f64; ATTRS]) -> Ability {
        let [evaluation, relationships, negotiation, development, leadership, scheme, preparation, adjustments, game_management, discipline] =
            p.map(|v| clamp(v, 1.0, 20.0));
        Ability {
            evaluation,
            relationships,
            negotiation,
            development,
            leadership,
            scheme,
            preparation,
            adjustments,
            game_management,
            discipline,
        }
    }
}

/// Ratings as any world file holds them: the ten, or what a file from
/// before them had (teaching by position group, motivation, recruiting,
/// network and, for your own coach, four numbers kept apart). Only the load
/// reads this.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub(crate) struct AbilityFile {
    evaluation: Option<f64>,
    relationships: Option<f64>,
    negotiation: Option<f64>,
    development: Option<f64>,
    leadership: Option<f64>,
    scheme: Option<f64>,
    preparation: Option<f64>,
    adjustments: Option<f64>,
    game_management: Option<f64>,
    discipline: Option<f64>,
    // Before the ten.
    teaching: Option<Vec<f64>>,
    motivation: Option<f64>,
    recruiting: Option<f64>,
    network: Option<f64>,
}

/// The four numbers a file from before the ten kept for your own coach only.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub(crate) struct OldYours {
    pub(crate) adaptation: Option<f64>,
    pub(crate) evaluation: Option<f64>,
    pub(crate) negotiating: Option<f64>,
    pub(crate) play_calling: Option<f64>,
}

impl AbilityFile {
    /// Whether the file is from before the ten.
    pub(crate) fn old(&self) -> bool {
        self.development.is_none()
    }

    /// His contacts, which were a rating before the ten.
    pub(crate) fn contacts(&self) -> Option<f64> {
        self.network
    }

    /// The ten from a file. `id` keys the parts an AI coach never had as
    /// numbers, `came_up` and `role` say which room his old teaching is read
    /// in, `yours` your own four.
    pub(crate) fn read(&self, id: u64, came_up: Option<Group>, role: Option<Role>, yours: Option<OldYours>) -> Ability {
        let v = |x: Option<f64>| x.unwrap_or(10.0);
        if !self.old() {
            return Ability::from([
                v(self.evaluation),
                v(self.relationships),
                v(self.negotiation),
                v(self.development),
                v(self.leadership),
                v(self.scheme),
                v(self.preparation),
                v(self.adjustments),
                v(self.game_management),
                v(self.discipline),
            ]);
        }
        let n = |k: u64| super::season::key_normal(k, id);
        let mean = |l: &[f64]| if l.is_empty() { 10.0 } else { l.iter().sum::<f64>() / l.len() as f64 };
        let teaching = self.teaching.clone().unwrap_or_default();
        let taught = mean(&teaching);
        // What his players got from him is what stays the same: a position
        // coach's own room, a coordinator's own side, a head coach's all.
        let fam = |g: Group| came_up.map_or(0.0, |up| sizes::familiar(up, g));
        let own = |f: &dyn Fn(Group) -> bool| {
            let l: Vec<f64> =
                Group::ALL.into_iter().filter(|g| f(*g)).filter_map(|g| Some(teaching.get(g as usize)? - fam(g))).collect();
            mean(&l)
        };
        let development = match role {
            Some(Role::PositionCoach(g)) => own(&|x| x == g),
            Some(Role::OffensiveCoordinator) => own(&|x| x.offense() && x != Group::Specialists),
            Some(Role::DefensiveCoordinator) => own(&|x| !x.offense() && x != Group::Specialists),
            _ => taught,
        };
        let (scheme, gm, recruiting) = (v(self.scheme), v(self.game_management), v(self.recruiting));
        let core = mean(&[taught, scheme, gm, v(self.motivation), v(self.discipline), v(self.relationships)]);
        let y = yours.unwrap_or_default();
        let mine = yours.is_some();
        // An AI coach's eye as he always had it, and his other new parts
        // near what he already was.
        let near = |x: f64, k: u64| if mine { x } else { 0.5 * x + 0.5 * core + 1.5 * n(k) };
        let evaluation = y
            .evaluation
            .unwrap_or_else(|| 10.0 + 0.3 * (recruiting - 10.0) + 0.3 * (taught - 10.0) + 3.0 * n(0xE7A1));
        Ability::from([
            evaluation,
            0.5 * (v(self.relationships) + recruiting),
            y.negotiating.unwrap_or_else(|| near(recruiting, 0x4E60)),
            development,
            v(self.motivation),
            y.play_calling.map_or(scheme, |c| 0.5 * (c + scheme)),
            near(scheme, 0x97EB),
            y.adaptation.unwrap_or_else(|| near(gm, 0xAD15)),
            gm,
            v(self.discipline),
        ])
    }
}

impl From<AbilityFile> for Ability {
    fn from(f: AbilityFile) -> Ability {
        f.read(0, None, None, Some(OldYours::default()))
    }
}
