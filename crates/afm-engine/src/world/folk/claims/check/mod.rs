//! Checking a typed fact (live talks, the core): one door, `fact`, and one
//! file for each lane that fills a kind of fact. A fact is checked by
//! finding its point on the fact sheet; each file adds only what the sheet
//! lacks.
//!
//! - `roster`: your own players (lane 9: snap share, touches).
//! - `recruit`: a recruit or a transfer (lane 10: the depth chart he will
//!   see, a NIL number at signing).
//! - `known`: what your player knows of his season, his room, your team
//!   and the program, in words for the talk mind's picture (WA4 on the
//!   mind), read by `roster`'s readers so the two agree.
//! - `team`: a team's own season line and its recruiting class (WA5), with
//!   its places in the conference and the country, sacks and turnovers.
//! - `results`: one game's score and the polls.
//! - `around`: everyone else you talk to: your staff, your boss, a booster,
//!   an agent, a GM, a coach elsewhere, a parent, a reporter (WA5). What he
//!   can check depends on where he stands, so it says that too.
//!
//! A fact no file reads is `Truth::Unknown` and counts for nothing, as a
//! fact that isn't on the sheet does.

pub mod around;
pub mod known;
pub mod recruit;
pub mod results;
pub mod roster;
pub mod team;

use super::truth::{Stated, Truth};
use crate::world::World;
use crate::world::folk::persona::Them;
use crate::world::folk::scene::{Kind, Scene};

/// What a talk held before a typed line landed, for `landed` (lane 10: a
/// recruit's case).
pub(crate) struct Before(Option<recruit::Before>);

/// Taken by `scene::say` just before a typed line lands.
pub(crate) fn before(w: &World, s: &Scene) -> Before {
    Before(recruit::before(w, s))
}

/// After a typed line landed (`scene::say`): what its facts cost or save,
/// in the talks that check them on the spot or on a day. A recruit's and a
/// transfer's are lane 10's (`recruit::landed`).
pub(crate) fn landed(w: &mut World, id: u32, facts: &[Stated], b: Before) {
    if let Some(r) = b.0 {
        recruit::landed(w, id, facts, r);
    }
}

/// Checks one fact stated in a typed line in a scene. A claim about where
/// your player stands is about what he'll see, so it reads "later": it is
/// heard as a promise and judged on its days (the promise design, section
/// 11), never against the staff's chart.
pub fn fact(w: &World, s: &Scene, stated: &Stated) -> Truth {
    if let Some(him) = super::truth::your_player(w, s)
        && super::truth::is_standing(stated, him)
    {
        return Truth::Later;
    }
    match s.kind {
        Kind::HomeVisit
        | Kind::PortalCall
        | Kind::PortalVisit
        | Kind::SigneeRelease
        | Kind::RecruitCall
        | Kind::RecruitMessage
        | Kind::FamilyCall
        | Kind::OfficialTalk => recruit::check(w, s, stated),
        // You, the high school coach, about your player to a college staff
        // (live talks v3, lane N5a).
        Kind::CollegeCall => crate::world::folk::persona::talk::hs_call::check(w, s, stated),
        _ => match across(w, s) {
            Some(him) => {
                let x = around::read(w, s, him, stated);
                if x.knows { x.truth } else { Truth::Unknown }
            }
            None => roster::check(w, s, stated),
        },
    }
}

/// The one person across in a talk that is with no player or recruit and is
/// no room of yours: who a fact is checked for (`around`).
fn across(w: &World, s: &Scene) -> Option<Them> {
    let room = crate::world::folk::persona::talk::channels::room_of(w, s)?;
    crate::world::folk::persona::talk::across(&room)
        .filter(|x| !matches!(x, Them::Player(_)) && !crate::world::folk::persona::crowd::plays(&room))
}
