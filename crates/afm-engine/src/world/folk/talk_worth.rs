//! What a talk with a player is worth (delegation step 2, Cain 2027-01-01,
//! `docs/design/delegation.md`): who had it, and how rare it is.
//!
//! A coach's talk counts beside an ordinary sit-down with you, by his
//! Relationships and by how close he and the player are. A great position
//! coach with a good bond does as much as you would; a weak one the player
//! barely knows does nothing, or hurts a little. Before this a hand-off
//! moved his mood by 0.004 a point of Relationships over 9 whoever the
//! player was, about a fifth of your own talk for a good coach.
//!
//! Your own talk weighs by how rare it is: the first in two months about
//! twice an ordinary one, the second in a month as one, the third half.
//! Nobody loses trust because you talk a lot.
//!
//! And where the player says "I wanted to hear it from you": he asked to
//! leave or to be traded, something happened at home, you took his place
//! for good, or you gave him your own word (`wants_you`).
//!
//! `Relationships` here is the ordinary rating every coach has
//! (`Coach::measured`), never one of your own ten attributes. Every size is
//! proposed, not confirmed, except the table's words, which Cain agreed to.

use super::claims::{self, Kind as PointKind};
use super::persona::coming::{Approach, Come};
use super::{bonds, calm, leave_it, talks};
use crate::world::World;

/// The table's rows: a coach's Relationships.
const REL: [f64; 4] = [5.0, 9.0, 13.0, 17.0];
/// A coach's talk beside an ordinary one of yours, with a good bond:
/// nothing, a third, three quarters, as much as yours.
const GOOD_BOND: [f64; 4] = [0.0, 0.33, 0.75, 1.0];
/// The same when they barely know each other: it hurts a little, next to
/// nothing, half, two thirds.
const BARELY: [f64; 4] = [-0.1, 0.05, 0.5, 0.67];
/// The closeness the two columns stand for: a man who met him this month,
/// and one who trusts him (`bonds::Step::TrustsYou`).
pub const CLOSE_BARELY: f64 = 0.05;
pub const CLOSE_GOOD: f64 = 0.35;
/// What each such step of closeness past a good bond adds, of what the
/// coach is worth.
const PAST_GOOD: f64 = 0.33;
/// How badly the worst coach's talk can go, as a share.
const WORST: f64 = -0.25;

/// What an ordinary sit-down with a head coach of ordinary Relationships
/// moves: his trust in you and his mood (measured with `talk_check`).
pub const TALK_TRUST: f32 = 0.18;
pub const TALK_MOOD: f32 = 0.10;

/// How much of his lean to leave a coach's ask to stay takes away when his
/// talk is worth as much as yours: as many FBS men leave after it as did
/// after the fixed hand-off (`talk_check`).
pub const LEAN_ASK: f64 = 0.22;

/// What a quick word does for his trust when you have it yourself: a call
/// back to his family, a night with the parents, a word in passing.
pub const WORD_TRUST: f32 = 0.03;
/// What a booster's meeting does for his trust in you when you hold it.
pub const BOOSTER_TRUST: f32 = 0.06;
/// What no answers from you cost with a reporter; a good spokesman saves
/// most of it.
pub const NO_ANSWERS: f32 = 0.05;

/// Days an earlier talk of yours counts in full, and until it no longer
/// does.
pub const FRESH_DAYS: i32 = 30;
pub const GONE_DAYS: i32 = 60;
/// What the first talk in `GONE_DAYS` weighs, what each earlier one takes
/// it by, and the least a talk weighs.
pub const RARE: f32 = 2.0;
const AGAIN: f32 = 0.5;
pub const LEAST: f32 = 0.25;

/// Straight lines between the table's rows; past them the last line runs on.
fn along(row: &[f64; 4], rel: f64) -> f64 {
    let k = (0..2).find(|&k| rel < REL[k + 1]).unwrap_or(2);
    row[k] + (row[k + 1] - row[k]) * (rel - REL[k]) / (REL[k + 1] - REL[k])
}

/// A coach's talk beside an ordinary one of yours, by his Relationships and
/// the closeness between the two (0-1): 1 as much as yours, never more.
pub fn by_rating(rel: f64, close: f64) -> f32 {
    // A weak coach gets no worse with a man who trusts him.
    let good = along(&GOOD_BOND, rel).max(0.0);
    let barely = along(&BARELY, rel);
    let t = (close - CLOSE_BARELY) / (CLOSE_GOOD - CLOSE_BARELY);
    let past = (t - 1.0).max(0.0) * PAST_GOOD * good;
    (barely + (good - barely) * t.min(1.0) + past).clamp(WORST, 1.0) as f32
}

/// How much earlier talks still count, each in full for `FRESH_DAYS` and
/// fading to nothing at `GONE_DAYS`; a check-in is half a talk.
fn lately(w: &World, id: u32, coach: usize) -> f32 {
    let fade = |d: crate::calendar::Date| {
        let days = d.days_to(w.today);
        1.0 - ((days - FRESH_DAYS) as f32 / (GONE_DAYS - FRESH_DAYS) as f32).clamp(0.0, 1.0)
    };
    let b = &w.folk.bonds;
    let mut rows = b.sat.get(&id).into_iter().flatten().filter(|s| s.coach == coach as u32).peekable();
    if rows.peek().is_some() {
        return rows.map(|s| fade(s.on) * if s.half { 0.5 } else { 1.0 }).sum();
    }
    // A save from before the days were kept knows only your last one.
    let you = w.career.as_ref().is_some_and(|c| c.coach == coach);
    b.talked.get(&id).filter(|_| you).map_or(0.0, |&d| fade(d))
}

fn rarity(n: f32) -> f32 {
    use crate::same::Same;
    (RARE * AGAIN.same_powf(n)).max(LEAST)
}

/// What your next talk with him weighs beside an ordinary one: 2 when he
/// hasn't sat down with you in two months, 1 the second time in a month,
/// a half the third.
///
/// Never more than an ordinary one when he asked to see you about leaving:
/// he is on his way out, and that you find time for him now is no gift. At
/// double weight 26 of 100 such men still left after a good talk, where 43
/// did before (`talk_check`, four programs).
pub fn yours(w: &World, id: u32) -> f32 {
    let x = w.career.as_ref().map_or(1.0, |c| rarity(lately(w, id, c.coach)));
    if talks::asked_to_leave(w, id) { x.min(1.0) } else { x }
}

/// A move of his trust or mood in a talk with you, by what the talk weighs.
/// Repeating yourself makes what you say worth less; a harsh word hurts no
/// less for it.
pub fn said(w: &World, id: u32, d: f32) -> f32 {
    let x = yours(w, id);
    if d < 0.0 { d * x.max(1.0) } else { d * x }
}

/// How rare your next talk with him is, in a sentence about him; None when
/// it is an ordinary one.
pub fn rare_words(w: &World, id: u32) -> Option<&'static str> {
    match yours(w, id) {
        x if x >= 1.6 && !w.folk.bonds.talked.contains_key(&id) => {
            Some("You two haven't sat down yet, so this one weighs about double.")
        }
        x if x >= 1.6 => Some("He hasn't sat down with you in two months, so this one weighs about double."),
        x if x >= 1.2 => Some("It has been a while since you two sat down, so this one weighs more."),
        x if x >= 0.8 => None,
        x if x >= 0.4 => Some("You have talked a lot lately, so this one weighs about half."),
        _ => Some("You have talked so often lately that one more adds little."),
    }
}

/// The man on your staff over player `i`'s room today, never you
/// (`leave_it::room_coach`).
pub fn coach_of(w: &World, i: usize) -> Option<usize> {
    leave_it::room_coach(w, i)
}

/// The man on your staff who has one-on-one `s` when you don't: the coach
/// over his room, or for one your staff took about how he is used the
/// coordinator of his side (the owner table, `calm::owner`).
pub(crate) fn holds(w: &World, s: &super::scene::Scene) -> Option<usize> {
    let i = super::person(w, s.a as u32)?;
    let usage = s.with_staff && super::talks::Topic::of(s.b).subject() == super::talks::Subject::Usage;
    usage.then(|| coordinator(w, i)).flatten().or_else(|| coach_of(w, i))
}

/// The coordinator of player `i`'s side on your college staff, never you.
fn coordinator(w: &World, i: usize) -> Option<usize> {
    let p = &w.programs[crate::world::front_office::program(w)?];
    let g = crate::world::coach::Group::of(w.people[i].player.position);
    let c = match g {
        crate::world::coach::Group::Specialists => None,
        g if g.offense() => p.oc,
        _ => p.dc,
    };
    c.filter(|&c| w.career.as_ref().is_none_or(|x| x.coach != c))
}

/// What a coach's repeats leave of his talk: his own rarity, but never more
/// than an ordinary talk.
fn repeats(w: &World, id: u32, c: usize) -> f32 {
    rarity(lately(w, id, c)).min(1.0)
}

/// Coach `c`'s talk with player `i` at a Relationships rating (your read's
/// low or high end in a projection).
pub fn share_at(w: &World, i: usize, c: usize, rel: f64) -> f32 {
    let id = w.people[i].player.id;
    let x = by_rating(rel, bonds::close(w, id, Some(c)) as f64);
    let x = if x > 0.0 { x * repeats(w, id, c) } else { x };
    // In your first month a man who gets his position coach first doesn't
    // hold it against you (`calm`).
    if calm::waits(w) { x.max(0.0) } else { x }
}

/// Coach `c`'s talk with player `i` beside an ordinary one of yours; 0 with
/// nobody to have it.
pub fn share(w: &World, i: usize, c: Option<usize>) -> f32 {
    c.map_or(0.0, |c| share_at(w, i, c, w.coaches[c].measured().relationships))
}

/// What his ask to stay makes of the player's lean to leave.
pub fn lean_kept(share: f32) -> f64 {
    1.0 - LEAN_ASK * share as f64
}

/// How a coach's talk went, after "his position coach talked to him".
pub fn landed_words(share: f32) -> &'static str {
    match share {
        x if x >= 0.9 => ", and it did as much as a talk with you would",
        x if x >= 0.6 => ", and it did him good",
        x if x >= 0.25 => ", and it helped",
        x if x > -0.02 => "; it didn't change much",
        _ => "; it only put him off",
    }
}

/// Whether his position coach looks after him: a man whose talks do him
/// good. An ordinary week without you then costs you nothing.
pub fn looked_after(w: &World, i: usize) -> bool {
    coach_of(w, i).is_some_and(|c| {
        let id = w.people[i].player.id;
        by_rating(w.coaches[c].measured().relationships, bonds::close(w, id, Some(c)) as f64) > 0.0
    })
}

/// A talk by someone in the building who isn't a coach, by how he is with
/// people (1-20), to somebody he barely knows.
pub fn by_person(c: &super::cast::Cast) -> f32 {
    by_rating((c.warmth + c.judgement) / 2.0, CLOSE_BARELY)
}

/// Whether what he came to you about is yours to answer, so a hand-off
/// costs his trust: he asked to leave or to be traded, something happened
/// at home, you took his place for good, or you gave him your own word.
pub fn wants_you(w: &World, a: &Approach) -> bool {
    match a.why {
        Come::Future | Come::TradeRequest | Come::FamilyCrisis => true,
        // Nobody else can sign for you.
        Come::AgentDeadline | Come::Pay => true,
        Come::Snaps => {
            let promised =
                w.folk.promises.iter().any(|p| p.kept.is_none() && p.to == talks::PromiseTo::Player(a.about));
            let took = || {
                super::person(w, a.about)
                    .is_some_and(|i| claims::player(w, i).get(PointKind::LostJob).is_some_and(|p| p.is("why", "play")))
            };
            promised || took()
        }
        Come::Bowl | Come::ParentTime | Come::RivalOffer => false,
    }
}
