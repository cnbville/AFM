//! Your high school assistants as people in your talks. Your coordinators
//! are the school's own coaches of the world (`Them::Coach`). Your position
//! coaches are teachers kept only on your own staff list
//! (`Career::hs_staff`, `world::hs_assistants`): making every school's into
//! coaches of the world would add tens of thousands of people, so a talk
//! seats yours from that list, by a key of his own kept from his first day
//! to his last. Nothing new is stored: his trust in you, how you've talked
//! with him and his place in a room are kept by that key, as for anyone
//! else the world draws (`Them::Drawn`).

use super::Them;
use super::wants::Kind;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Group, Role};
use crate::world::folk::{self as folk, Team};
use crate::world::seat::HsAssistant;

/// Marks a drawn man of your staff as one of your assistants: a bit above
/// the other drawn staff's keys (`draft::SECURITY_KEY`), inside the 40 bits
/// every store of a drawn man keeps (`talk::store::word_key`).
const MARK: u64 = 1 << 39;

/// The man on your list as someone a talk can seat.
pub fn them(a: &HsAssistant) -> Them {
    match a.coach {
        Some(c) => Them::Coach(c),
        None => Them::Drawn(Kind::Staff, MARK | (a.key() & (MARK - 1))),
    }
}

/// Your assistant behind a seat in a talk, while he is on your staff; None
/// for anyone else, a coach of the world too.
pub fn of(w: &World, who: Them) -> Option<&HsAssistant> {
    let Them::Drawn(Kind::Staff, k) = who else { return None };
    if k & MARK == 0 {
        return None;
    }
    w.career.as_ref()?.hs_staff.iter().find(|a| them(a) == who)
}

/// Your high school staff, when this team is the one you run.
fn staff(w: &World, team: Team) -> &[HsAssistant] {
    match (team, w.career.as_ref()) {
        (Team::High(h), Some(k)) if w.seat_school() == Some(h) => &k.hs_staff,
        _ => &[],
    }
}

/// Barred from coaching by the state association (infractions lane IF7):
/// he is in no meeting until it ends. A man out for a few games still
/// coaches the week.
fn barred(w: &World, a: &HsAssistant) -> bool {
    w.infractions.held.assistant(a.key(), w.today).is_some_and(|x| x.barred())
}

/// Your position coaches on the list, as talks seat them.
pub fn position_coaches(w: &World, team: Team) -> Vec<Them> {
    staff(w, team).iter().filter(|a| a.coach.is_none() && !barred(w, a)).map(them).collect()
}

/// The position coaches the last staff left you.
pub fn held_over(w: &World, team: Team) -> Vec<Them> {
    staff(w, team).iter().filter(|a| a.coach.is_none() && !a.hired).map(them).collect()
}

/// Who coaches a room of your high school: its own coach, else the
/// coordinator on its side, who covers it (`seat::room_without`, the rule
/// his players' growth reads). Nobody covers the specialists.
pub fn room_coach(w: &World, team: Team, g: Group) -> Option<Them> {
    let here = || staff(w, team).iter().filter(|a| !barred(w, a));
    here()
        .filter(|a| a.coordinator.is_none() && a.group == g as u8)
        .max_by(|a, b| a.teaching.same_cmp(&b.teaching).then(b.slot.cmp(&a.slot)))
        .or_else(|| here().find(|a| g != Group::Specialists && a.coordinator == Some(g.offense())))
        .map(them)
}

/// His group on your staff.
pub fn group(a: &HsAssistant) -> Group {
    Group::ALL[a.group as usize % Group::ALL.len()]
}

/// His job on your staff in words ("running backs coach").
pub fn role_words(w: &World, who: Them) -> Option<String> {
    match who {
        Them::Coach(c) => Some(folk::facts::coach_role(w, c)),
        _ => of(w, who).map(|a| group(a).coach_title().to_string()),
    }
}

/// His job, his team and his first season with it, as a coach of the
/// world's job gives them (`review`).
pub fn job(w: &World, who: Them) -> Option<(Team, Role, i32)> {
    let a = of(w, who)?;
    Some((Team::seat(w)?, Role::PositionCoach(group(a)), a.since))
}

/// What the building knows of him, for his own card: his age, what he
/// teaches, his room and how long he has coached it here.
pub fn background(w: &World, a: &HsAssistant) -> String {
    let class = match &a.subject {
        Some(s) => format!("teaches {s} at the school and coaches for a stipend on top"),
        None => "a walk-on coach: he doesn't teach at the school".to_string(),
    };
    let here = match w.year - a.since {
        x if x <= 0 => "new to this staff".to_string(),
        1 => "one season on this staff".to_string(),
        n => format!("{n} seasons on this staff"),
    };
    format!("{}, coaches the {}; {class}; {here}", a.age_on(w.today), group(a).name())
}

/// He is a coach of the world from today (`hs_assistants::to_world`): his
/// trust in you goes with him.
pub(crate) fn now_coach(w: &mut World, was: Them, c: usize) {
    let k = super::makeup::key(was);
    if let Some(t) = w.folk.mine.trust_of(k) {
        w.folk.mine.trust.retain(|x| x.0 != k);
        w.folk.mine.set_trust(folk::coach_key(c), t);
    }
}
