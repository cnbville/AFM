//! The ten coaching attributes: what you are rated in, and only you (Cain,
//! 2027-01-01: "my new coach system was only meant for me, the user player.
//! Never for the coaches in the game"). 1 to 20: 5 is weak, 10 ordinary, 16
//! stands out. Each changes one direct thing, and how much is in one file
//! (`ten::sizes`). An archetype (`ten::archetype`) only sets where you start
//! and gives you two abilities nobody else has; you can grow all ten, by
//! doing them (`ten::growth`). Every other coach, your own staff included,
//! has the ratings coaches always had (`coach::Ratings`).
//!
//! Recruiting is no attribute: it comes out of judging right, winning trust
//! and paying (`Ability::recruiting`).

pub mod archetype;
pub(crate) mod field;
pub mod growth;
pub mod headhunter;
pub mod old;
pub mod sizes;
pub mod usual;
pub mod words;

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

/// Your ten attributes, 1-20 each.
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

    /// The ten as the world's formulas read a coach (`sizes::measured`).
    pub(crate) fn measured(&self) -> Ability {
        let p = self.parts();
        Ability::exact(std::array::from_fn(|k| sizes::measured(Attr::ALL[k], p[k])))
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

impl Ability {
    /// A year past your prime: the energy for people and for the road goes
    /// first, then the sideline sharpness; what you know about teaching
    /// holds longest. `d` is the year's size (`Coach::age_one_year`).
    pub(crate) fn ages(&mut self, d: f64) {
        for (a, k) in [
            (Attr::Relationships, 0.9),
            (Attr::Leadership, 1.0),
            (Attr::GameManagement, 0.8),
            (Attr::Adjustments, 0.8),
            (Attr::Evaluation, 0.4),
            (Attr::Negotiation, 0.4),
            (Attr::Preparation, 0.4),
            (Attr::Discipline, 0.5),
            (Attr::Development, 0.4),
        ] {
            self.set(a, self.get(a) - k * d);
        }
    }
}

impl From<[f64; ATTRS]> for Ability {
    fn from(p: [f64; ATTRS]) -> Ability {
        Ability::exact(p.map(|v| clamp(v, 1.0, 20.0)))
    }
}

impl Ability {
    fn exact(p: [f64; ATTRS]) -> Ability {
        let [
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
        ] = p;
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

/// What a man's trust in you moves by when a talk of yours moves it by `d`:
/// your Relationships make every gain come sooner. What you break breaks as
/// fast for anybody.
pub(crate) fn trust_won(w: &crate::world::World, d: f32) -> f32 {
    let r = w.your_ability().map_or(sizes::ORDINARY, |a| a.relationships);
    if d > 0.0 { d * sizes::trust_speed(r) as f32 } else { d }
}

/// The level's typical head coach on the formulas' scale (`sizes::measured`),
/// as the match engine and the growth sums know him.
pub(crate) fn measured_head(tier: crate::world::coach::CoachTier) -> f64 {
    use crate::player::Level;
    use crate::world::coach::CoachTier as T;
    crate::game::rules::coach_norm(match tier {
        T::Nfl => Level::NFL,
        T::Fbs => Level::FBS,
        T::Fcs => Level::FCS,
        T::SmallCollege => Level::SmallCollege,
        T::HighSchool => Level::HS,
    })
}

/// What a dollar from program `j` is to a player: at your program your
/// Negotiation, so an offer of yours does what a bigger one from another man
/// would. Everybody else's is a dollar.
pub(crate) fn said(w: &crate::world::World, j: usize) -> f64 {
    let yours = crate::world::front_office::program(w) == Some(j);
    w.your_ability().filter(|_| yours).map_or(1.0, |a| 1.0 / sizes::price(a.negotiation))
}

/// [`said`] for NFL club `t`: yours at the club you run. The other clubs'
/// general managers bargain by their own skill (`pro::market`).
pub(crate) fn said_pro(w: &crate::world::World, t: usize) -> f64 {
    let yours = w.seat.is_some_and(|s| s.nfl_team == Some(t));
    w.your_ability().filter(|_| yours).map_or(1.0, |a| 1.0 / sizes::price(a.negotiation))
}

/// What a world file holds as a coach's ability: your ten, or ratings
/// (teaching by position group, motivation, recruiting). A file written from
/// 31 December 2026 to 1 January 2027 has the ten for every coach, and one
/// from before them ratings for you too, with four numbers kept apart. Only
/// the load reads this.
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
    /// Whether these are ratings, not the ten.
    pub(crate) fn old(&self) -> bool {
        self.development.is_none()
    }

    /// His contacts, which were a rating before the ten.
    pub(crate) fn contacts(&self) -> Option<f64> {
        self.network
    }

    /// Your ten from a file. `came_up` and `role` say which room your old
    /// teaching is read in, `y` has the four numbers only you had.
    pub(crate) fn read(&self, came_up: Option<Group>, role: Option<Role>, y: OldYours) -> Ability {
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
        let mean = |l: &[f64]| if l.is_empty() { 10.0 } else { l.iter().sum::<f64>() / l.len() as f64 };
        let teaching = self.teaching.clone().unwrap_or_default();
        let taught = mean(&teaching);
        // What your players got from you is what stays the same: a position
        // coach's own room, a coordinator's own side, a head coach's all.
        let fam = |g: Group| came_up.map_or(0.0, |up| sizes::familiar(up, g));
        let own = |f: &dyn Fn(Group) -> bool| {
            let l: Vec<f64> = Group::ALL
                .into_iter()
                .filter(|g| f(*g))
                .filter_map(|g| Some(teaching.get(g as usize)? - fam(g)))
                .collect();
            mean(&l)
        };
        let development = match role {
            Some(Role::PositionCoach(g)) => own(&|x| x == g),
            Some(Role::OffensiveCoordinator) => own(&|x| x.offense() && x != Group::Specialists),
            Some(Role::DefensiveCoordinator) => own(&|x| !x.offense() && x != Group::Specialists),
            _ => taught,
        };
        let (scheme, gm, recruiting) = (v(self.scheme), v(self.game_management), v(self.recruiting));
        let m = [
            y.evaluation.unwrap_or(10.0 + 0.3 * (recruiting - 10.0) + 0.3 * (taught - 10.0)),
            0.5 * (v(self.relationships) + recruiting),
            y.negotiating.unwrap_or(recruiting),
            development,
            v(self.motivation),
            y.play_calling.map_or(scheme, |c| 0.5 * (c + scheme)),
            scheme,
            y.adaptation.unwrap_or(gm),
            gm,
            v(self.discipline),
        ];
        Ability::from(std::array::from_fn(|k| sizes::from_file(Attr::ALL[k], m[k])))
    }
}

impl From<AbilityFile> for Ability {
    fn from(f: AbilityFile) -> Ability {
        f.read(None, None, OldYours::default())
    }
}
