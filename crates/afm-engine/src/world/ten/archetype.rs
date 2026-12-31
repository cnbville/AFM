//! Archetypes: who you are as a coach. Every coach shares the ten
//! attributes; an archetype sets where you start in them and gives you two
//! abilities no other coach can learn, each strong from the first day and
//! better twice as you use it.
//!
//! One is built, the Headhunter. Another is one more row in `Archetype`,
//! its text here, its start in `sizes`, and its two abilities in a file of
//! their own beside `headhunter.rs`; nothing else asks which one you are.

use super::growth::Learning;
use super::headhunter::{self, Hunter};
use super::{ATTRS, Ability, sizes};
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Archetype {
    Headhunter,
}

/// One step of an ability: what it does in college and in the NFL, and how
/// it is earned (empty on the first: you have it the day you take a job).
pub struct Step {
    pub college: &'static str,
    pub nfl: &'static str,
    pub earn_college: &'static str,
    pub earn_nfl: &'static str,
}

/// An ability, in words for the screens.
pub struct Gift {
    pub key: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    pub steps: [Step; 3],
}

/// An archetype, in words for the screens.
pub struct Kind {
    pub key: &'static str,
    pub name: &'static str,
    /// Who he is, in a line.
    pub line: &'static str,
    /// Where he starts high, and what he pays for it.
    pub strong: &'static str,
    pub price: &'static str,
    /// The real coach he is modelled on.
    pub like: &'static str,
    pub start: [f64; ATTRS],
    pub gifts: [&'static Gift; 2],
}

impl Archetype {
    pub const ALL: [Archetype; 1] = [Archetype::Headhunter];

    pub fn kind(self) -> &'static Kind {
        match self {
            Archetype::Headhunter => &headhunter::KIND,
        }
    }

    pub fn by_key(k: &str) -> Option<Archetype> {
        Archetype::ALL.into_iter().find(|a| a.kind().key == k)
    }

    /// Where he starts in the ten.
    pub fn start(self) -> Ability {
        Ability::from(self.kind().start)
    }
}

/// Where a coach without an archetype starts: ordinary in all ten.
pub fn plain_start() -> Ability {
    Ability::all(sizes::ORDINARY)
}

/// Your archetype and what you have done with it, kept with your career.
/// Your ten themselves are on your coach record, like everyone's.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Path {
    pub archetype: Option<Archetype>,
    pub learning: Learning,
    /// What the Headhunter's two abilities have won you.
    pub hunter: Hunter,
}

impl World {
    /// Your archetype, when you have one and hold a job as a coach.
    pub fn your_archetype(&self) -> Option<Archetype> {
        self.career.as_ref()?.you.path.archetype
    }
}

/// A career from before the archetypes picks one, once: from then on you
/// have its abilities. Your ten stay where your career brought them.
pub fn choose(w: &mut World, a: Archetype) -> Result<(), String> {
    let c = w.career.as_mut().ok_or("No career is open.")?;
    if let Some(is) = c.you.path.archetype {
        return Err(format!("You are a {} already.", is.kind().name));
    }
    c.you.path.archetype = Some(a);
    Ok(())
}
