//! "Leave it to..." (hands-on sanity check J13): three of your letters
//! offer to leave a word to your staff, and before this the answer did
//! nothing at all. Now each is a real hand-off on the handed meeting's own
//! engine (`talks::hand`): the man's position coach (or the coordinator or
//! head coach covering his room) sits down with him after the morale memo,
//! calls him on draft day, or checks on him with the head trainer after the
//! trainers' memo.
//!
//! The word lands by the coach, not by you: the handed one-on-one's size
//! for his Relationships (`talks::hand_step`), more with a man close to him,
//! less with a man closer to you who wanted to hear it from the head coach
//! (`bonds`). It counts as a week of contact for their bond, as a handed
//! talk does, and each one is written to your staff's morning report
//! (`front_office::report`, J10). The two bond sizes are proposed, not
//! confirmed.

use super::{Team, bonds, talks};
use crate::world::World;
use crate::world::coach::Group;
use crate::world::front_office::report::{self, Door};

/// How much his closeness to the coach adds: a man as close as can be
/// (1.0) hears it 0.04 of mood better (proposed, not confirmed).
pub const CLOSE_LIFT: f32 = 0.04;

/// How much his closeness to you takes off: he wanted it from you
/// (proposed, not confirmed).
pub const WANTED_YOU: f32 = 0.03;

/// Which letter you left it to the staff from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    /// The Monday morale memo: his coach sits down with him this week.
    SitDown,
    /// The draft-day memo: his coach calls him tonight.
    DraftCall,
    /// The trainers' memo after a game: his coach checks on him with the
    /// head trainer.
    Injury,
}

impl Leave {
    /// The letter, for the reason's sentence.
    fn letter(self) -> &'static str {
        match self {
            Leave::SitDown => "the morale memo",
            Leave::DraftCall => "the draft-day memo",
            Leave::Injury => "the trainers' memo",
        }
    }

    /// What the coach did, in a sentence about the man.
    fn did(self, name: &str) -> String {
        match self {
            Leave::SitDown => format!("sat down with {name} about his mood"),
            Leave::DraftCall => format!("called {name} on being drafted"),
            Leave::Injury => format!("checked on {name} with the head trainer"),
        }
    }
}

/// What one hand-off did.
#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    pub id: u32,
    /// The coach who did it; None with nobody on your staff over his room.
    pub coach: Option<usize>,
    /// His mood's move.
    pub mood: f32,
}

/// You, as a coach index.
fn you(w: &World) -> Option<usize> {
    w.career.as_ref().map(|c| c.coach)
}

/// The man on your staff over person `i`'s room today: a college seat's
/// position coach (or the coordinator or head coach covering an empty
/// seat, `talks::position_coach_now`); an NFL club's or a high school's
/// coordinator on his side of the ball, else its head coach. Never you.
pub fn room_coach(w: &World, i: usize) -> Option<usize> {
    let me = you(w);
    let here = |c: Option<usize>| c.filter(|&c| c < w.coaches.len() && Some(c) != me);
    let group = Group::of(w.people.get(i)?.player.position);
    let side = |oc: Option<usize>, dc: Option<usize>| match group {
        Group::Specialists => None,
        g if g.offense() => oc,
        _ => dc,
    };
    match Team::seat(w)? {
        Team::College(_) => talks::position_coach_now(w, i),
        Team::Nfl(t) => {
            let club = w.nfl.get(t)?;
            here(side(club.oc, club.dc)).or_else(|| here(club.head_coach))
        }
        Team::High(h) => {
            let s = w.high_schools.get(h)?;
            here(side(s.oc, s.dc)).or_else(|| here(s.coach))
        }
        Team::Other(_) => None,
    }
}

/// How far coach `c`'s word moves person `i`'s mood: the handed talk's
/// step for his Relationships, plus his closeness to the coach, less his
/// closeness to you.
pub fn size(w: &World, i: usize, c: usize) -> f32 {
    let id = w.people[i].player.id;
    let rel = w.coaches[c].measured().relationships;
    talks::hand_step(rel) + CLOSE_LIFT * bonds::close(w, id, Some(c)) - WANTED_YOU * bonds::close(w, id, you(w))
}

/// His closeness to the coach, in words.
fn close_words(close: f32) -> &'static str {
    match close {
        x if x >= 0.35 => "they are close",
        x if x >= 0.15 => "he knows him well",
        _ => "they aren't close yet",
    }
}

/// What it did, in words.
fn moved_words(d: f32) -> &'static str {
    match d {
        x if x >= 0.02 => "it lifted him",
        x if x >= 0.005 => "it helped a little",
        x if x > -0.005 => "it barely moved him",
        _ => "it left him lower",
    }
}

/// Carries out the hand-off for every man the letter named, and writes
/// each to your staff's morning report.
pub fn carry(w: &mut World, ids: &[u32], how: Leave) -> Vec<Done> {
    let me = you(w);
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let Some(i) = super::person(w, id) else { continue };
        let name = w.people[i].name.clone();
        let door = match how {
            // A drafted man has left your college program: there is no
            // door left to him.
            Leave::DraftCall if matches!(Team::seat(w), Some(Team::College(_))) => Door::default(),
            Leave::DraftCall => Door::to("people", "Call him yourself"),
            _ => Door::to("people", "Talk to him yourself"),
        };
        let Some(c) = room_coach(w, i) else {
            report::players(
                w,
                i,
                format!("Nobody {}", how.did(&name)),
                format!("you left it to the staff from {}, and nobody on your staff is over his room", how.letter()),
                door,
            );
            out.push(Done { id, coach: None, mood: 0.0 });
            continue;
        };
        let d = size(w, i, c);
        let step = talks::hand_step(w.coaches[c].measured().relationships);
        talks::mood_event(w, id, talks::Reason::StaffWord, d);
        // His trust in you moves by half the coach's step, as a handed
        // talk's does; only when it is you he trusts.
        if me.is_some_and(|m| w.people[i].trust_in == m as u32) {
            let p = &mut w.people[i];
            p.trust = (p.trust + step * 0.5).clamp(0.0, 1.0);
        }
        bonds::staff_talk(w, id, Some(c));
        let close = bonds::close(w, id, Some(c));
        let yours = bonds::close(w, id, me);
        let coach = &w.coaches[c];
        let title = coach.job.map_or("coach", |j| j.role.name());
        let mut why = format!("you left it to him from {}; {}", how.letter(), close_words(close));
        if yours >= 0.15 && yours > close {
            why.push_str(", and he is closer to you and wanted to hear it from you");
        }
        why.push_str(&format!("; {}", moved_words(d)));
        let what = format!("{} ({title}) {}", coach.name, how.did(&name));
        report::players(w, i, what, why, door);
        out.push(Done { id, coach: Some(c), mood: d });
    }
    out
}
