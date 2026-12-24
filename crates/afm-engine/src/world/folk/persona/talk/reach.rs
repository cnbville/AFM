//! Threats and reach (talk direction lane TD11, items 23 and 24,
//! `docs/design/talk-direction.md`, section 12).
//!
//! - **A threat to her job is heard as one (item 23).** A support head's
//!   job is on her card: keeping it is one of her wants, a little in an
//!   ordinary talk and at `JOB_AT_STAKE` when the talk can touch it (a
//!   report on her work, a firing, or an earlier line of yours that put it
//!   at stake). So the ear files "fix it or you're out" as a threat to the
//!   job, not an insult to her pride, and once the talk is about the job it
//!   is on the line: a threat her record backs is a fair challenge
//!   (`leverage::judge`, as LV1 judges a coach's).
//! - **The head coach's reach (item 24).** Her read of her exposure counts
//!   your real sway, not only whom she reports to: academic support, the
//!   communications director, an NFL club's cap manager and its scouting
//!   director answer above you on paper, but a head coach who wants one of
//!   them gone can usually get it done through his boss, by how strong his
//!   hand is with that boss (`leverage::boss::yours`, lane LV5). Your own
//!   picks (the strength coach, operations, the chief of staff, a college's
//!   personnel director) are yours outright. The rules' own calls stay out
//!   of reach: a college or high school trainer's job under the NCAA's
//!   independent medical care rule (and a school's own medical staff), a
//!   high school counselor, who is the school's, and every eligibility
//!   ruling and medical hold.
//!
//! Every size is Claude's (proposed, not confirmed; the spec's "Sizes").

use super::super::Them;
use super::super::ear::{How, Item};
use super::super::wants::WantKind;
use super::leverage::{Hand, boss};
use super::stakes;
use super::store;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::cast::{CastRef, Role as CastRole};
use crate::world::folk::scene::{Kind as SceneKind, Scene, Who};

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed.

/// Keeping her job, before your say on it, when the talk can touch it.
pub const JOB_AT_STAKE: f32 = 0.5;
/// Keeping her job in any other talk: on the card, so a line that names it
/// is heard as being about it.
pub const JOB_QUIET: f32 = 0.1;
/// Your say on a support head's job that answers above you, by your hand
/// with your boss: strong, even, weak.
pub const REACH_STRONG: f32 = 0.75;
pub const REACH_EVEN: f32 = 0.5;
pub const REACH_WEAK: f32 = 0.25;

// ---------------------------------------------------------------------------
// Your say.

/// How a support head's job is decided, as she reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whose {
    /// Yours outright: a head coach's own pick.
    Yours,
    /// Above you on paper, through your boss: your say is `reach`.
    Through(f32),
    /// Out of your reach: the rules' own call or the school's.
    Out,
}

impl Whose {
    /// Your say on it, 0-1.
    pub fn say(self) -> f32 {
        match self {
            Whose::Yours => 1.0,
            Whose::Through(x) => x,
            Whose::Out => 0.0,
        }
    }
}

/// Your reach through your boss: how strong your hand is with him (his
/// hand against yours, LV5's read). An even read when there's none.
pub fn reach(w: &World, team: Team) -> f32 {
    match boss::yours(w, team).map(|l| l.hand) {
        Some(Hand::Weak) => REACH_STRONG,
        Some(Hand::Strong) => REACH_WEAK,
        _ => REACH_EVEN,
    }
}

/// Whose call a support head's job is, when you're the head coach at her
/// team. `Out` for anyone else, and for everyone when you're not.
pub fn whose(w: &World, r: CastRef) -> Whose {
    if stakes::your_role(w) != "head coach" || Team::seat(w) != Some(r.team) {
        return Whose::Out;
    }
    let nfl = matches!(r.team, Team::Nfl(_));
    let college = matches!(r.team, Team::College(_));
    match r.role {
        CastRole::Strength | CastRole::Ops | CastRole::ChiefOfStaff => Whose::Yours,
        CastRole::Personnel if !nfl => Whose::Yours,
        CastRole::Academic if college => Whose::Through(reach(w, r.team)),
        CastRole::Comms | CastRole::CapManager | CastRole::Personnel => Whose::Through(reach(w, r.team)),
        // An NFL club's head trainer works for the club; the medical calls
        // stay the doctors' and his.
        CastRole::Trainer if nfl => Whose::Through(reach(w, r.team)),
        _ => Whose::Out,
    }
}

// ---------------------------------------------------------------------------
// When the talk touches her job.

/// A report on her work, a firing, or an earlier line of yours in this
/// talk that put her job at stake.
pub fn touched(w: &World, s: Option<&Scene>, him: Them, r: CastRef) -> bool {
    let Some(s) = s else { return false };
    let report = match s.kind {
        SceneKind::Firing => true,
        SceneKind::Academic => r.role == CastRole::Academic,
        SceneKind::Trainer | SceneKind::SecondOpinion => r.role == CastRole::Trainer,
        SceneKind::StaffReport => s.who.iter().any(|x| matches!(x, Who::Cast(t) if *t == r.token())),
        _ => false,
    };
    report || threatened_before(w, s.id, him)
}

/// The open talk he's in now touches his job (for his wants, which read no
/// scene).
pub fn touched_now(w: &World, him: Them, r: CastRef) -> bool {
    let Some(o) = w.folk.live.persona.open.iter().rev().find(|o| o.room.present.iter().any(|p| p.who == him)) else {
        return false;
    };
    let s = w.folk.scenes.iter().find(|s| s.id == o.scene);
    touched(w, s, him, r)
}

/// An earlier line in this talk threatened his job, or pressed it fairly.
/// The hit's want is read on his wants as they stood before the talk
/// touched it, the list the ear read the line against.
fn threatened_before(w: &World, scene: u32, him: Them) -> bool {
    let Some(o) = store::open(w, scene) else { return false };
    let on_job = |h: &(Them, Item, How)| h.0 == him && matches!(h.2, How::Threatened | How::Pressed);
    if !o.hits.iter().any(on_job) {
        return false;
    }
    let before = super::super::wanting::raw_in(w, him, Some(false));
    o.hits
        .iter()
        .filter(|h| on_job(h))
        .any(|h| matches!(h.1, Item::Want(k) if before.get(k as usize).is_some_and(|x| x.0 == WantKind::Security)))
}

/// Keeping her job as one of her wants, before the weights are summed:
/// none when it's out of your reach.
pub fn job_want(w: &World, him: Them, r: CastRef, at_stake: Option<bool>) -> Option<f32> {
    let say = whose(w, r).say();
    if say <= 0.0 {
        return None;
    }
    let at = at_stake.unwrap_or_else(|| touched_now(w, him, r));
    Some(say * if at { JOB_AT_STAKE } else { JOB_QUIET })
}

// ---------------------------------------------------------------------------
// The card's words.

/// The reach factor's size on her hand: positive holds, negative exposes.
/// An even reach counts nothing either way; the org chart alone isn't
/// power.
pub fn reach_by(reach: f32, above: f32) -> f32 {
    2.0 * (REACH_EVEN - reach) * above
}

/// Her read of your reach, in her second person, for a job that answers
/// above you (`who` is whom she answers to).
pub fn reach_words(reach: f32, who: &str) -> String {
    if reach >= REACH_STRONG {
        format!(
            "on paper you answer to {who}, not to him, but his record carries weight upstairs: if he wants you gone, he can usually get it done"
        )
    } else if reach <= REACH_WEAK {
        format!("you answer to {who}, not to him, and with his own standing shaky upstairs he can't easily move you")
    } else {
        format!("you answer to {who}, not to him, but a head coach who wants you gone has an ear upstairs")
    }
}

// ---------------------------------------------------------------------------
// Academic support's record: players behind against the level's.

/// A share this far from the level's usual either way counts.
pub const BEHIND_OFF: f64 = 0.05;
/// What it counts on her case.
pub const BEHIND_BY: f32 = 0.75;

/// Players on a college roster the academic report names (out for grades,
/// or at risk of it), and the roster's size.
pub fn behind(w: &World, p: usize) -> (usize, usize) {
    let roster = Team::College(p).roster(w);
    let n = roster.iter().filter(|&&i| crate::world::grades::report_line(w, &w.people[i]).is_some()).count();
    (n, roster.len())
}

/// The usual share behind at a program's level: the mean over its
/// division's programs with a roster.
pub fn typical_behind(w: &World, p: usize) -> Option<f64> {
    let d = w.programs.get(p)?.division;
    let shares: Vec<f64> = (0..w.programs.len())
        .filter(|&q| w.programs[q].division == d)
        .filter_map(|q| {
            let (n, all) = behind(w, q);
            (all > 0).then_some(n as f64 / all as f64)
        })
        .collect();
    (!shares.is_empty()).then(|| shares.iter().sum::<f64>() / shares.len() as f64)
}

/// The grades record on her case, in her second person: (size, words).
pub fn grades_case(w: &World, p: usize) -> Option<(f32, String)> {
    let (n, all) = behind(w, p);
    if all == 0 {
        return None;
    }
    let share = n as f64 / all as f64;
    let typical = typical_behind(w, p)?;
    if share >= typical + BEHIND_OFF {
        Some((
            -BEHIND_BY,
            format!(
                "{n} of the {all} players are behind in class or out for grades, more than at most programs at this level"
            ),
        ))
    } else if share <= typical - BEHIND_OFF {
        Some((
            BEHIND_BY,
            format!(
                "only {n} of the {all} players are behind in class or out for grades, fewer than at most programs at this level"
            ),
        ))
    } else {
        Some((
            0.0,
            format!("{n} of the {all} players are behind in class or out for grades, about the usual at this level"),
        ))
    }
}
