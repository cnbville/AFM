//! A world whose own past was played on Open development (Gen 2; Cain,
//! 2026-12-31: "build new worlds on gen 2"): `WorldOptions::open_history`.
//! Its first boys already learn without a ceiling, so everybody in it grew up
//! that way by the time a career starts, and every career from it is an open
//! one. What an open career keeps from Monday to Monday is on the career
//! (`seat::Career`); before there is one, the world keeps it here.

use super::World;
use crate::calendar::Date;
use crate::training::hours::Usual;
use crate::training::room::Rooms;

/// The open weeks' own notes before anybody's career. Each is what the field
/// of the same name on `Career` is for an open career.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct OpenPast {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_instruction: Option<Date>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    usual_drive: Option<Usual>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    usual_fire: Option<Usual>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rooms: Option<Rooms>,
}

impl OpenPast {
    pub(crate) fn is_empty(&self) -> bool {
        self.last_instruction.is_none() && self.usual_drive.is_none() && self.rooms.is_none()
    }
}

/// The history starts open: before its first boy is made.
pub(super) fn begin(w: &mut World) {
    if !w.options.open_history {
        return;
    }
    assert!(!w.options.yearly_growth, "an open history needs weekly practice");
    super::grade::start(w);
}

/// A career starts in an open world: it takes the notes over. Everybody's
/// past, log and season on film are his own already, so nothing is drawn or
/// read back. False in any other world.
pub(super) fn hand_over(w: &mut World) -> bool {
    if !w.options.open_history {
        return false;
    }
    if let Some(career) = &mut w.career {
        let past = std::mem::take(&mut w.open_past);
        career.open_development = true;
        career.last_instruction = past.last_instruction;
        career.usual_drive = past.usual_drive;
        career.usual_fire = past.usual_fire;
        career.rooms = past.rooms;
        career.logs_begun = true;
    }
    true
}

impl World {
    /// The last Monday an open week was paid.
    pub(crate) fn last_instruction(&self) -> Option<Date> {
        self.career.as_ref().map_or(self.open_past.last_instruction, |c| c.last_instruction)
    }

    /// How hard the usual man of each level works on his own this week.
    pub(crate) fn usual_drive(&self) -> Option<Usual> {
        self.career.as_ref().map_or(self.open_past.usual_drive, |c| c.usual_drive)
    }

    /// And his Competitiveness.
    pub(crate) fn usual_fire(&self) -> Option<Usual> {
        self.career.as_ref().map_or(self.open_past.usual_fire, |c| c.usual_fire)
    }

    /// And what the men beside him do to his hours.
    pub(crate) fn open_rooms(&self) -> Option<&Rooms> {
        self.career.as_ref().map_or(self.open_past.rooms.as_ref(), |c| c.rooms.as_ref())
    }

    /// An open week begins: paid once, read beside its usual men.
    pub(crate) fn open_week(&mut self, d: Date, usual: Usual, fire: Usual) {
        if let Some(c) = &mut self.career {
            c.last_instruction = Some(d);
            c.open_sessions.clear();
            c.usual_drive = Some(usual);
            c.usual_fire = Some(fire);
        } else {
            self.open_past.last_instruction = Some(d);
            self.open_past.usual_drive = Some(usual);
            self.open_past.usual_fire = Some(fire);
        }
    }

    pub(crate) fn set_open_rooms(&mut self, rooms: Rooms) {
        match &mut self.career {
            Some(c) => c.rooms = Some(rooms),
            None => self.open_past.rooms = Some(rooms),
        }
    }
}
