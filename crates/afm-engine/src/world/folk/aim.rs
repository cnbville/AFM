//! What you want from a meeting you hand on (sanity check J12, Cain
//! 2026-12-02): before it, a handed stay-or-go talk had one built-in aim,
//! "his position coach asks him to stay", and nothing on the hand-off said
//! what you wanted from it.
//!
//! A stay-or-go talk (a man who asked to see you before he enters the
//! portal) has three real aims: keep him, let him go, or find out what he
//! wants. The aim only picks which of his moves the coach makes; what the
//! talk does to his trust and his mood stays the coach's Relationships
//! rating, as before (`talks::hand`). Keeping him is the old talk: the
//! coach asks him to stay and his lean to leave moves by the coach's
//! Relationships (`takeover::position_coach_word`). Letting him go tells him
//! the staff won't stand in his way and leaves his lean alone. Finding out
//! asks what he is after without pushing: his lean is left alone, and the
//! coach brings back his reason and your staff's read of where he stands
//! and what would keep him (sanity check J1, `stay_seen`).
//!
//! A meeting handed on without the sheet (Continue's "Hand all waiting
//! on", a holiday, the day's end) carries your standing order
//! (`Folk.hand_aim`), which the sheet sets. Every other kind of meeting
//! has one aim today (a recruit's call sells, a parent's call is returned,
//! a briefing takes notes), so only the stay-or-go talk asks. Proposed, not
//! confirmed: the three aims' words and that a standing order covers every
//! hand-off without the sheet.

use super::scene::{Kind, Scene};
use crate::world::World;
use serde::{Deserialize, Serialize};

/// What you want from a handed stay-or-go talk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aim {
    /// The coach asks him to stay (the talk before J12).
    #[default]
    Keep,
    /// The coach tells him the staff won't stand in his way.
    LetGo,
    /// The coach asks what he is after and brings it back.
    FindOut,
}

impl Aim {
    pub const ALL: [Aim; 3] = [Aim::Keep, Aim::LetGo, Aim::FindOut];

    pub fn key(self) -> &'static str {
        match self {
            Aim::Keep => "keep",
            Aim::LetGo => "let_go",
            Aim::FindOut => "find_out",
        }
    }

    pub fn from_key(k: &str) -> Option<Aim> {
        Aim::ALL.into_iter().find(|a| a.key() == k)
    }

    /// The choice's words on the sheet.
    pub fn label(self) -> &'static str {
        match self {
            Aim::Keep => "Keep him",
            Aim::LetGo => "Let him go",
            Aim::FindOut => "Find out what he wants",
        }
    }

    /// What the coach does, after his name ("asks him to stay").
    pub fn does(self) -> &'static str {
        match self {
            Aim::Keep => "asks him to stay",
            Aim::LetGo => "tells him the staff won't stand in his way",
            Aim::FindOut => "asks what he's after and brings it back",
        }
    }

    pub fn is_keep(&self) -> bool {
        *self == Aim::Keep
    }
}

/// Whether a meeting takes an aim: a one-on-one with a man who asked to see
/// you before he enters the portal, not yet over.
pub fn takes_aim(w: &World, s: &Scene) -> bool {
    s.kind == Kind::OneOnOne && !s.done && w.portal_intents.iter().any(|t| t.is(s.a as u32))
}

/// The aim a meeting is handed with: the one you picked on the sheet, else
/// your standing order. None for a meeting that takes no aim.
pub fn for_hand(w: &World, s: &Scene, picked: Option<Aim>) -> Option<Aim> {
    takes_aim(w, s).then(|| picked.unwrap_or(w.folk.hand_aim))
}
