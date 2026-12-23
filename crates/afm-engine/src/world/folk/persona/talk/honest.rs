//! Honesty that costs you (talks that weigh what you say, item 8; lane WA3,
//! `docs/design/talk-arguments.md`). Before, what you said could only lower
//! a recruit's trust: no chip raised it, so no line did, and "I'm not going
//! to make promises I can't keep" did nothing (Andreas Jones's family call,
//! 2026-12-06).
//!
//! Three kinds of line raise it a little, each once a football year for
//! each person on his case who hears it (`HONEST`, `Mark`):
//!
//! - **A hard truth about his role**: something unwelcome about his playing
//!   time at your school (the ear heard a sting or a doubt on it, or a fact
//!   that shuts him out, `shuts_out`), said as a fact the game doesn't
//!   prove false (one it can't check counts on his trust in you, as item
//!   3's do). A fact that shuts him out is backed by the room at his spot
//!   with as many men ahead of him staying as it has starting places
//!   (`spot_room`), or your staff's plan with no starting job for a
//!   transfer (`pitch::straight_backed`).
//!   A sting or a doubt with no fact stays what it was: a jab costs trust
//!   (item 4), and putting a topic off tells him nothing true.
//! - **A hard truth about your program**: the same on any other want of his
//!   your case could make a point of ("we're not a playoff team yet").
//! - **Refusing a promise you can't back**: the ear's `decline`, on a
//!   promise the room at his spot doesn't make likely (a transfer: one your
//!   staff's plan for him doesn't hold), in a line that doesn't promise
//!   that kind after all, with none of it on his case already
//!   (`pitch::unbacked`). A decline that names no promise refuses a start
//!   when the line touches his playing time ("I'm promising you a fair
//!   shot, but I'm not going to make promises I can't keep"); one that
//!   touches nothing on his case puts a topic off and refuses nothing.
//!
//! A line that tells him he won't start and won't be promised it is one
//! honest word on his playing time: the hard truth when it gives a fact,
//! the refusal when it doesn't.
//!
//! The truth must cost you: he weighs that part of his choice at least as
//! much as the rest (`HARD_CARE`) or his family called you about it
//! (`costs`), and the line makes no point for you there. An easy truth
//! that costs you nothing lifts nothing. A "hard truth" the game checks as
//! false is a lie (item 2): the claim's own cost and no lift. A hard truth
//! is the chip's "be straight" said in words (no pull, no trust lost, his
//! belief in your promises a little more), and the chip takes the same
//! lift on the same rule (lane 9's rule: lines and chips stay level).
//! Recruits and transfers only, where what you say could only lower trust.
//! Every size here is proposed, not confirmed.

use super::super::Them;
use super::super::ear::{Act, How, Item, Turn};
use super::super::room::Room;
use super::super::stores;
use super::super::wants::Want;
use super::recruit;
use crate::world::World;
use crate::world::folk::claims::{Group, Stated, Truth, check, truth::STANDING};
use crate::world::folk::pitch;
use crate::world::folk::scene::Scene;

/// What honesty that costs you adds to his trust: a quarter of the most one
/// line can cost it (`recruit::TRUST_FLOOR`). Proposed, not confirmed.
pub const HONEST: f32 = -recruit::TRUST_FLOOR / 4.0;

/// A truth costs you when he weighs its part of his choice at least this
/// much (1.0: as much as the rest, `pitch::typed_cares`). Proposed, not
/// confirmed.
pub const HARD_CARE: f32 = 1.0;

/// A promise you couldn't have backed: it looks less likely than this from
/// the room at his spot (the likelihood under which his voice says "it
/// doesn't look likely", `recruit::promise_weighed`). Proposed, not
/// confirmed.
pub const BACKED: f64 = 0.8;

/// The promise a refusal names when it names none: a start, the one a
/// recruit asks about most. Proposed, not confirmed.
const ANY_PROMISE: &str = "start";

/// The kinds of line, each lifting once a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A hard truth about his role.
    Role,
    /// A hard truth about your program.
    Program,
    /// Refusing a promise you can't back.
    Refusal,
}

impl Kind {
    /// The kind a hard truth on group `g` is.
    pub fn of(g: Group) -> Kind {
        if g == Group::PlayingTime { Kind::Role } else { Kind::Program }
    }
}

/// You were straight with him in a kind this football year (`season_now`):
/// it lifts no more until the next.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    pub with: Them,
    pub kind: Kind,
    pub year: i32,
}

/// One kind of honesty a line showed.
#[derive(Clone, Debug, PartialEq)]
pub struct Straight {
    pub kind: Kind,
    /// The part of his choice it was on (his playing time for a refusal).
    pub group: Group,
    /// The promise you wouldn't make, in its words, for a refusal.
    pub what: String,
    /// It cost you: he weighs it, and the line made no point there.
    pub costs: bool,
    /// Who it lifts: each person on his case in the room who hasn't had
    /// this kind from you this year, when it cost you.
    pub lifts: Vec<Them>,
}

/// Whether `who` hasn't had this kind from you this football year.
pub fn fresh(w: &World, who: Them, kind: Kind) -> bool {
    let year = w.season_now();
    !w.folk.live.persona.honest.iter().any(|m| m.with == who && m.kind == kind && m.year == year)
}

/// Lifts each of `who` still fresh in `kind` by `HONEST` and marks the
/// year. Returns who it lifted.
pub fn lift(w: &mut World, who: &[Them], kind: Kind) -> Vec<Them> {
    let year = w.season_now();
    let mut out = Vec::new();
    for &x in who {
        if !fresh(w, x, kind) || out.contains(&x) {
            continue;
        }
        stores::nudge_trust(w, x, HONEST);
        let marks = &mut w.folk.live.persona.honest;
        marks.retain(|m| m.year >= year - 1);
        marks.push(Mark { with: x, kind, year });
        out.push(x);
    }
    out
}

/// A fact that shuts him out of the place at his spot ("you won't start as
/// a freshman", "behind two juniors"): said against his playing time,
/// never for it, and a hard truth about his role when the room bears it
/// out (`check::recruit::shut_out`). `id`: his.
pub fn shuts_out(id: u32, f: &Stated) -> bool {
    STANDING.contains(&f.kind.as_str()) && f.about.is_none_or(|a| a == id) && check::recruit::shut_out(&f.value)
}

/// Whether a truth on part `g` of his choice costs you: he weighs it at
/// least as much as the rest (`HARD_CARE`), or his family called you about
/// it (a family call's question: "how long until I'm out there?").
pub fn costs(w: &World, s: &Scene, g: Group) -> bool {
    let cares = pitch::typed_cares(w, s).unwrap_or([1.0; 7]);
    cares[g as usize] >= HARD_CARE || crate::world::folk::reach::family_about(s).is_some_and(|x| x.1 == g)
}

/// Whoever hears a recruit's talk for his case: him, and his family in the
/// room.
fn hearers(w: &World, s: &Scene, room: &Room) -> Vec<Them> {
    let Some(x) = recruit::with(w, s) else { return Vec::new() };
    let mut out: Vec<Them> = Vec::new();
    for p in &room.present {
        if recruit::on_case(&x, p.who) && !out.contains(&p.who) {
            out.push(p.who);
        }
    }
    out
}

/// The chip's "be straight" (`pitch::straight_on`), which the caller has
/// found costs you: the lift for everyone on his case in the talk's room.
pub fn chip(w: &mut World, s: &Scene, kind: Kind) -> Vec<Them> {
    let Some(room) = recruit::room(w, s) else { return Vec::new() };
    let who = hearers(w, s, &room);
    lift(w, &who, kind)
}

/// The line's honesty, before the caps. Each sting or doubt the ear heard
/// on a want of his (or a point of yours) that your case could make a
/// point of, a fair one his standing backs included (`How::Pressed`),
/// becomes the chip's "be straight" (`How::Straight`: no pull and no trust
/// lost) when the line states a fact for that part of his choice and none
/// it gave there is false. A decline is a refusal when you couldn't have
/// backed the promise and the line doesn't make it after all (`promised`:
/// the kinds the line promises). Each kind that costs you lifts whoever on
/// his case hears it, once a kind a year, made real in `recruit::apply`.
pub fn read(w: &World, s: &Scene, room: &Room, acts: &[Act], wants: &[Want], promised: &[String], t: &mut Turn) {
    let Some(x) = recruit::with(w, s) else { return };
    let who = hearers(w, s, room);
    let group_of_want = |k: Option<u8>| k.and_then(|k| wants.get(k as usize)).and_then(|v| recruit::group_of(v.kind));
    // The promise the line refuses and couldn't have backed: the kind the
    // decline names or, naming none, a start when the line touches his
    // playing time ("I'm not getting into money today" puts a topic off).
    let on_time = t
        .hits
        .iter()
        .any(|h| recruit::on_case(&x, h.hit.on) && recruit::group_for(&h.hit.item, wants) == Some(Group::PlayingTime));
    let refused = acts
        .iter()
        .find_map(|a| match a {
            Act::Decline(k) => Some(k.trim()),
            _ => None,
        })
        .and_then(|k| if k.is_empty() { on_time.then_some(ANY_PROMISE) } else { Some(k) })
        .filter(|k| !promised.iter().any(|p| p == k))
        .and_then(|k| pitch::unbacked(w, s, k, BACKED));
    // Each part of his choice the line was straight on, and whether a fact
    // it gave backs it.
    let mut groups: Vec<(Group, bool)> = Vec::new();
    let mut add = |g: Group, fact: bool| match groups.iter_mut().find(|e| e.0 == g) {
        Some(e) => e.1 |= fact,
        None => groups.push((g, fact)),
    };
    for k in 0..t.hits.len() {
        let h = &t.hits[k].hit;
        // A jab at him or his people stays a jab (item 4).
        if !recruit::on_case(&x, h.on)
            || !matches!(h.how, How::Stung | How::Doubted | How::Pressed)
            || matches!(h.item, Item::Family | Item::Pride)
        {
            continue;
        }
        let Some(g) = recruit::group_for(&h.item, wants) else { continue };
        // The facts the line gives for it, or for nothing named: one that
        // isn't so makes it a lie, not a hard truth; one the game doesn't
        // prove false makes it one ("we're not a playoff team yet"). With
        // no fact it stays a sting ("I'm not getting into money today"),
        // unless it comes from a promise you refuse and couldn't have
        // backed: then it is that refusal's.
        let linked = |f: &Stated| f.want.is_none() || group_of_want(f.want) == Some(g);
        let lie = t.claims.iter().any(|(f, tr)| *tr == Truth::False && linked(f));
        let said = t.claims.iter().any(|(f, tr)| *tr != Truth::False && linked(f));
        let refusing = g == Group::PlayingTime && refused.is_some();
        if lie || !(said || refusing) {
            continue;
        }
        let sz = &mut t.hits[k];
        sz.hit.how = How::Straight;
        sz.trust = 0.0;
        sz.mood = 0.0;
        add(g, said);
    }
    // A fact that shuts him out, true on the room he can see, is a hard
    // truth about his role however the ear labelled the rest of the line
    // (the ear may hear it as a claim alone).
    let shut = t.claims.iter().any(|(f, tr)| *tr == Truth::True && shuts_out(x.id, f));
    if shut && pitch::straight_backed(w, s, Group::PlayingTime) {
        add(Group::PlayingTime, true);
    }
    for (g, fact) in groups {
        // "I won't promise you a starting job" stings with no fact: the
        // refusal below, not a hard truth too.
        if g == Group::PlayingTime && refused.is_some() && !fact {
            continue;
        }
        let pulls = t.hits.iter().any(|h| {
            recruit::on_case(&x, h.hit.on) && h.mood > 0.0 && recruit::group_for(&h.hit.item, wants) == Some(g)
        });
        let kind = Kind::of(g);
        push(
            w,
            t,
            &who,
            Straight { kind, group: g, what: String::new(), costs: costs(w, s, g) && !pulls, lifts: Vec::new() },
        );
    }
    // One honest word on his playing time: "you won't start as a freshman,
    // both our corners come back" is the hard truth, not a refusal too.
    if t.honest.iter().any(|x| x.kind == Kind::Role) {
        return;
    }
    if let Some(what) = refused {
        let g = Group::PlayingTime;
        push(w, t, &who, Straight { kind: Kind::Refusal, group: g, what, costs: costs(w, s, g), lifts: Vec::new() });
    }
}

/// One kind of honesty on the turn, with who it lifts when it costs you.
fn push(w: &World, t: &mut Turn, who: &[Them], mut st: Straight) {
    if t.honest.iter().any(|x| x.kind == st.kind) {
        return;
    }
    if st.costs {
        st.lifts = who.iter().copied().filter(|&p| fresh(w, p, st.kind)).collect();
    }
    t.honest.push(st);
}

/// The line's honesty made real (`recruit::apply`): each lift, marked for
/// the year. Returns what the talk's outcome should say.
pub fn apply(w: &mut World, t: &Turn) -> Vec<String> {
    let mut out = Vec::new();
    for st in &t.honest {
        if st.lifts.is_empty() {
            continue;
        }
        if lift(w, &st.lifts, st.kind).is_empty() {
            continue;
        }
        out.push(match st.kind {
            Kind::Refusal => {
                format!(
                    "You wouldn't promise him {}, because you couldn't back it: he trusts you a little more for it.",
                    st.what
                )
            }
            _ => format!(
                "{}: you were straight with him though it cost you, and he trusts you a little more for it.",
                st.group.name()
            ),
        });
    }
    out
}

/// What the part of his choice is, in the hearer's words.
fn on_words(g: Group, son: bool) -> &'static str {
    match (g, son) {
        (Group::PlayingTime, false) => "your playing time there",
        (Group::PlayingTime, true) => "his playing time there",
        (Group::Home, _) => "how far it is from home",
        (Group::League, false) => "your path to the league from there",
        (Group::League, true) => "his path to the league from there",
        (Group::Winning, _) => "where his program stands right now",
        (Group::People, false) => "the people you'd play for there",
        (Group::People, true) => "the people he'd play for there",
        (Group::School, _) => "the school and the degree there",
        (Group::Money, _) => "the money there",
    }
}

/// How he takes the line's honesty, in his terms with its reason, for the
/// voice (item 5): straight with him about something that costs the
/// coach's school, and whether it raised his trust. `son`: his family hears
/// it for him.
pub fn words(t: &Turn, hearer: Them, son: bool) -> Vec<String> {
    let mut out = Vec::new();
    for st in &t.honest {
        let lifted = st.lifts.contains(&hearer);
        let head = match st.kind {
            Kind::Refusal if son => {
                format!("The coach wouldn't promise your son {}: he couldn't back it, and he said so", st.what)
            }
            Kind::Refusal => {
                format!(
                    "The coach wouldn't promise you {}: he couldn't back it, and he said so",
                    st.what.replace("his ", "your ")
                )
            }
            _ => {
                format!("The coach was straight with you about {}, though it costs his school", on_words(st.group, son))
            }
        };
        out.push(if lifted {
            format!("{head}. You respect that: you trust him a little more for it")
        } else if st.costs {
            format!("{head}. You already know he talks straight about that")
        } else {
            format!("{head}. It isn't something you weigh much")
        });
    }
    out
}
