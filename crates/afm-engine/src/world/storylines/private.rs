//! A private move opens the talk (sanity check J9, seed 402 hands-on; Cain
//! 2026-12-02: "agree on all"). Before, a story's private move ("Sit down
//! with {coach}", "Talk to {player} before anyone else does", "Call {recruit}
//! tonight yourself") was made in `moves::make`: it wrote a beat, moved two
//! numbers and returned a line, and the screen showed a confirm and a toast.
//! The scene engine that runs every other meeting was not used for it, so on
//! 19 January a sit-down with a coordinator about his job was a toast.
//!
//! Now a private move that is a word with one person opens the meeting you
//! would hold anyway: a one-on-one with a player of yours (`talks::start_talk`
//! on the story's subject), a sit-down with a coach on your staff
//! (`office::sit::start`) or your call to a recruit (`reach::call`, on the
//! era's contact rules). They run on the game's own moves with no key and as
//! a live talk with one, and he answers as himself. The story is told when the
//! talk ends (`ended`, from `scene::log_scene`, so a talk held, handed on or
//! lapsed all reach it): the beat is written from how the talk went, read off
//! his trust and mood across it (a coach's trust in you for a sit-down), and
//! the move's numbers on the story follow the talk (`moves::make_after`).
//! A move that is not a conversation (the leaders in, two men in a room, a
//! coach who is not yours) stays instant, as does every public word.
//!
//! The cut-offs for "went well" and "went badly" and what each does to your
//! record on the story are Claude's picks (proposed, not confirmed).

use super::{Family, K, Story, Who, moves};
use crate::calendar::Date;
use crate::world::World;
use crate::world::folk::persona::{Them, office};
use crate::world::folk::scene::{Kind, Scene};
use crate::world::folk::talks::{self, Subject};
use crate::world::folk::{self, Team, coach_key, reach};
use crate::world::stories::seat_coach;

/// Whom a private move sits down with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Whom {
    /// A player on your roster: a one-on-one.
    Player(u32),
    /// A coach on your staff: a sit-down.
    Coach(usize),
    /// A recruit you are allowed to call: a call.
    Recruit(u32),
}

/// A talk a story's private move opened, waiting to be told.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Link {
    /// The talk's scene.
    pub scene: u32,
    pub story: u32,
    pub whom: Whom,
    pub mv: u32,
    /// The words on the move you picked ("Sit down with Ross.").
    pub said: String,
    /// His trust in you and his mood when it opened.
    pub trust: f32,
    pub mood: f32,
    /// The story meeting it was picked from, when it was.
    pub from: Option<u32>,
    pub on: Date,
}

/// How the talk went, from what moved in him across it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    Well,
    Plain,
    Badly,
    /// Your staff held it for you, or it lapsed.
    Handed,
}

/// The change in trust and mood (together) that counts as well or badly:
/// a player's trust moves a few hundredths in one good talk.
const WELL: f32 = 0.02;
const BADLY: f32 = -0.02;

/// A story's record moves by how the talk went (the old private move's
/// fixed 0.15 plus the coach's skill, now read off the talk itself).
const Q_WELL: f32 = 0.18;
const Q_PLAIN: f32 = 0.06;
const Q_BADLY: f32 = -0.10;

/// His name in the story's own words, for a label's match.
fn named(w: &World, who: Who) -> Option<String> {
    match who {
        Who::Player(id) => super::pi(w, id).map(|i| w.people[i].name.clone()),
        Who::Coach(c) => w.coaches.get(c as usize).map(|c| c.name.clone()),
        _ => None,
    }
}

/// Whether the label names this man: the story's fill carries his short or
/// his full name.
fn names(w: &World, s: &Story, label: &str, who: Who) -> bool {
    let Some(full) = named(w, who) else { return false };
    let f = super::tell::fill(w, s);
    let key = if s.lead() == Some(who) { "lead" } else { "rival" };
    let said = f.get(key).map(str::to_string);
    said.is_some_and(|n| !n.is_empty() && n != "him" && label.contains(&n)) || label.contains(&full)
}

/// Whom a private answer sits down with, when it is a word with one person
/// the game can seat across from you: the lead or the rival the label names
/// (never both: two men in a room, or the leaders in, is no one talk), on
/// your roster, your staff or the recruit list.
pub fn with(w: &mut World, s: &Story, label: &str) -> Option<Whom> {
    let team = Team::seat(w)?;
    let (lead, rival) = (s.lead(), s.rival());
    let by_label = |w: &World, x: Option<Who>| x.filter(|&x| names(w, s, label, x));
    let (a, b) = (by_label(w, lead), by_label(w, rival));
    let who = match (a, b) {
        (Some(_), Some(_)) => return None,
        (Some(x), None) | (None, Some(x)) => x,
        // A move whose words name no one ("Call the leaders in.") is no
        // one talk.
        (None, None) => return None,
    };
    match who {
        Who::Player(id) => {
            let i = super::pi(w, id)?;
            if team.roster(w).contains(&i) {
                Some(Whom::Player(id))
            } else if s.family() == Family::Recruiting {
                // A recruit of a college seat: your call.
                matches!(team, Team::College(_)).then_some(Whom::Recruit(id))
            } else {
                None
            }
        }
        Who::Coach(c) => {
            let c = c as usize;
            let me = seat_coach(w);
            (Some(c) != me && office::sit::can_sit(w, Them::Coach(c))).then_some(Whom::Coach(c))
        }
        _ => None,
    }
}

/// What a story is about, as the subject you'd raise with a player.
fn subject(s: &Story) -> Subject {
    match (s.family(), K::ALL.get(s.kind as usize).copied()) {
        (_, Some(K::FamilyLoss)) => Subject::Life,
        (_, Some(K::NilDispute)) => Subject::Money,
        (_, Some(K::Academics | K::SecondOpinion)) => Subject::Behavior,
        (_, Some(K::RoomRift | K::PublicFeud)) => Subject::Team,
        (Family::Battle, _) => Subject::Role,
        (Family::OffField, _) => Subject::Behavior,
        (Family::Draft | Family::Leaving | Family::Wanted | Family::Comeback | Family::Ending, _) => Subject::Future,
        _ => Subject::Role,
    }
}

/// His trust in you and his mood now: a player's own, a coach's trust as you
/// read it (`Mine.trust`), a coach having no mood.
fn feel(w: &World, whom: Whom) -> (f32, f32) {
    match whom {
        Whom::Player(id) | Whom::Recruit(id) => {
            folk::person(w, id).map_or((0.5, 0.5), |i| (w.people[i].trust, w.people[i].mood))
        }
        Whom::Coach(c) => (w.folk.mine.trust_of(coach_key(c)).unwrap_or(0.5), 0.0),
    }
}

/// His name for the talk's own words.
fn who_is(w: &World, whom: Whom) -> String {
    match whom {
        Whom::Player(id) | Whom::Recruit(id) => {
            super::pi(w, id).map_or_else(|| "him".into(), |i| w.people[i].name.clone())
        }
        Whom::Coach(c) => w.coaches.get(c).map_or_else(|| "him".into(), |c| c.name.clone()),
    }
}

/// Opens the talk a private answer stands for, or returns the scene it
/// already has open. Err carries why you can't: no hours left, or the era's
/// contact rule for a call.
pub(crate) fn start(
    w: &mut World,
    id: u32,
    mv: moves::Move,
    said: &str,
    whom: Whom,
    from: Option<u32>,
) -> Result<u32, String> {
    // Not while you're out or suspended.
    let kind = match whom {
        Whom::Player(_) => Kind::OneOnOne,
        Whom::Coach(_) => Kind::Sitdown,
        Whom::Recruit(_) => Kind::RecruitCall,
    };
    folk::scene::can_hold(w, kind)?;
    // The same word already open on this story: that talk.
    if let Some(l) = w.storylines.talks.iter().find(|l| l.story == id && l.whom == whom) {
        return Ok(l.scene);
    }
    let (trust, mood) = feel(w, whom);
    let s = w.storylines.get(id).cloned().ok_or("That story is over.")?;
    let scene = match whom {
        Whom::Player(p) => talks::start_talk(w, p, subject(&s))?,
        Whom::Coach(c) => office::sit::start(w, Them::Coach(c), None)?,
        Whom::Recruit(p) => reach::call(w, p)?,
    };
    let on = w.today;
    w.storylines.talks.push(Link {
        scene,
        story: id,
        whom,
        mv: mv.code(),
        said: said.to_string(),
        trust,
        mood,
        from,
        on,
    });
    Ok(scene)
}

/// The talk a story meeting opened, for the screen to go to.
pub fn opened_by(w: &World, meeting: u32) -> Option<u32> {
    w.storylines.talks.iter().find(|l| l.from == Some(meeting)).map(|l| l.scene)
}

/// How a held talk went: what moved in him across it.
fn went(w: &World, l: &Link) -> Went {
    let (t, m) = feel(w, l.whom);
    let d = (t - l.trust) + (m - l.mood);
    if d >= WELL {
        Went::Well
    } else if d <= BADLY {
        Went::Badly
    } else {
        Went::Plain
    }
}

/// The beat's words: what you did and how it went.
fn words(w: &World, l: &Link, went: Went) -> String {
    let n = who_is(w, l.whom);
    let did = match l.whom {
        Whom::Player(_) | Whom::Coach(_) => format!("You sat down with {n}"),
        Whom::Recruit(_) => format!("You called {n}"),
    };
    match went {
        Went::Well => format!("{did}. It went well: he left knowing where he stands."),
        Went::Plain => format!("{did}. He heard you out; not much moved."),
        Went::Badly => format!("{did}. It went badly: he left unhappy."),
        Went::Handed => format!("{did}, or meant to: your staff held it for you."),
    }
}

/// A talk ended (held, handed on or lapsed): tell its story. Called by
/// `scene::log_scene` for every scene that ends, so the link is dropped
/// whichever way it closed.
pub(crate) fn ended(w: &mut World, sc: &Scene) {
    let Some(k) = w.storylines.talks.iter().position(|l| l.scene == sc.id) else { return };
    let l = w.storylines.talks.remove(k);
    if w.storylines.get(l.story).is_none_or(|s| !s.phase.open()) {
        return;
    }
    // A talk with no word of yours in it was never held: your staff took it
    // (a hand-off), or it lapsed.
    let went = if sc.handed.is_some() || sc.step == 0 { Went::Handed } else { went(w, &l) };
    let text = words(w, &l, went);
    moves::make_after(w, l.story, moves::Move::from_code(l.mv), &l.said, &text, went);
}

/// What the talk adds to your record on the story, by how it went.
pub(crate) fn quality(went: Went) -> f32 {
    match went {
        Went::Well => Q_WELL,
        Went::Plain => Q_PLAIN,
        Went::Badly => Q_BADLY,
        Went::Handed => 0.0,
    }
}

/// Every day: a link whose talk is gone (its man left, a job ended) is
/// dropped; a talk still waiting a week lapses with the scene itself.
pub(crate) fn day(w: &mut World) {
    let open: Vec<u32> = w.folk.scenes.iter().filter(|s| !s.done).map(|s| s.id).collect();
    w.storylines.talks.retain(|l| open.contains(&l.scene));
}

/// Who it sits you down with, for the answer's confirm: his name.
pub fn across(w: &mut World, s: &Story, label: &str) -> Option<String> {
    with(w, s, label).map(|x| who_is(w, x))
}
