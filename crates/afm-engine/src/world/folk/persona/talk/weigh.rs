//! The weighing (talks that weigh what you say, `docs/design/talk-arguments.md`,
//! items 1 to 5; lane WA1, a recruit's talks first). The root it fixes
//! (agreed by Cain 2026-12-06): people answered the label the game put on
//! a line, never whether the argument was true, answered the worry or
//! changed his options.
//!
//! Each argument in a line is a fact said for one of his wants
//! (`Stated::want`, read by the ear). It is checked against the world and
//! against what he knows (`claims::check::recruit::read`), and counts on
//! that want at the size a chip makes there (`recruit::size`), inside the
//! line's caps (`recruit::cap`):
//!
//! - true, and he knows it: in full;
//! - he can't check it yet (true, or a lie that waits for its day): times
//!   his trust in you, and a lie is judged on its day (lane 10's `landed`);
//! - false, and he knows it: a lie he caught, lane 10's cost, and nothing;
//! - a point your case already holds: nothing new, and he says so.
//!
//! A jab beside it (a sting, an insult, a doubt about him or his people)
//! costs his trust and is never a point on a want (`recruit::size`). The
//! voice gets the verdict, how far it moved him, the jab and what is still
//! open for him (`Say::weighed`), never a stock line. Every size here is
//! proposed, not confirmed.

use super::super::Them;
use super::super::ear::{Act, Argued, Hit, How, Item, Moved, Sized, Turn, Verdict};
use super::super::wants::Want;
use super::recruit;
use super::store::Open;
use crate::world::World;
use crate::world::folk::claims::{Group, Truth};
use crate::world::folk::pulls::Ev;
use crate::world::folk::scene::Scene;
use crate::world::folk::{self as folk, case, claims, pitch};
use crate::world::front_office::portal;

/// The trust in you past which he takes your word as good, and under which
/// he barely knows you well enough to (the words only; the size is his
/// trust itself). Proposed, not confirmed.
const TRUSTS: (f32, f32) = (0.7, 0.45);

/// The most of his open wants the voice hears, most pressing first.
const OPEN_WANTS: usize = 2;

fn warm(how: How) -> bool {
    matches!(how, How::Reassured | How::Respected | How::Staked | How::Flattered)
}

/// Each argument in a recruit's line, before the caps: its verdict, and the
/// point it can make (a hit on its want, sized as a chip there, times his
/// trust when he can't check it). The ear's own warm hits on the same group
/// are the argument's wording, not a second point beside it.
/// `trust` is the trust of whoever hears the line for him.
pub fn arguments(w: &World, s: &Scene, acts: &[Act], wants: &[Want], open: &Open, trust: f32, t: &mut Turn) {
    let Some(x) = recruit::with(w, s) else { return };
    let him = Them::Player(x.id);
    let ear_hits = t.hits.len();
    for act in acts {
        let Act::Claim(st) = act else { continue };
        let Some(k) = st.want else { continue };
        let Some(g) = wants.get(k as usize).and_then(|v| recruit::group_of(v.kind)) else { continue };
        let truth = t.claims.iter().find(|(f, _)| f == st).map_or(Truth::Unknown, |c| c.1);
        let sees = claims::check::recruit::read(w, s, st).sees;
        let mut verdict = match (truth, sees) {
            (Truth::True, None) => Verdict::Known,
            (Truth::True | Truth::False, Some(_)) => Verdict::Trust,
            (Truth::False, None) => Verdict::Caught,
            _ => continue,
        };
        for h in t.hits.iter_mut().take(ear_hits) {
            if recruit::on_case(&x, h.hit.on) && warm(h.hit.how) && recruit::group_for(&h.hit.item, wants) == Some(g) {
                h.mood = 0.0;
            }
        }
        let mut hit = None;
        if verdict != Verdict::Caught {
            let h = Hit { on: him, item: Item::Want(k), how: How::Reassured };
            if let Some(mut sz) = recruit::size(w, s, &h, wants, open) {
                if verdict == Verdict::Trust {
                    sz.mood *= trust.clamp(0.0, 1.0);
                }
                // Your case already holds that point as well or better.
                let covered = recruit::target(w, s, &h.item, wants)
                    .is_some_and(|p| pitch::typed_moves(w, s, &p, sz.mood.min(p.lean.max(0.0))) <= recruit::MOVED);
                if covered && sz.mood > 0.0 {
                    verdict = Verdict::Made;
                }
                hit = Some(t.hits.len());
                t.hits.push(sz);
            }
        }
        t.argued.push(Argued { fact: st.clone(), want: k, verdict, moved: Moved::Nothing, hit });
    }
}

/// After the caps: how far the argument the line kept moved him, on the
/// landing read's yardstick.
pub fn settle(w: &World, s: &Scene, wants: &[Want], t: &mut Turn) {
    let best = recruit::best_now(w, s, wants);
    for a in t.argued.iter_mut() {
        let Some(h) = a.hit.map(|k| &t.hits[k]).filter(|h| h.mood > 0.0) else { continue };
        let Some(p) = recruit::target(w, s, &h.hit.item, wants) else { continue };
        let moved = pitch::typed_moves(w, s, &p, h.mood.min(p.lean.max(0.0)));
        a.moved = if moved <= recruit::MOVED {
            Moved::Nothing
        } else if moved >= recruit::LANDED_SHARE * best {
            Moved::ALot
        } else {
            Moved::Some
        };
    }
}

/// A want of his in his own terms ("your role", "being close to home").
/// A want of his in the hearer's words: "your playing time" to him, "his
/// playing time" to his family (lane WA2).
fn want_words(wants: &[Want], k: u8, son: bool) -> String {
    wants
        .get(k as usize)
        .map(|x| {
            let w = super::items::want_words(x.kind).split(':').next().unwrap_or("").to_string();
            if son { w } else { w.replace("his ", "your ") }
        })
        .unwrap_or_default()
}

fn group_words(g: Group, son: bool) -> String {
    match (g, son) {
        (Group::PlayingTime, _) => "playing time".into(),
        (Group::Home, false) => "staying close to home".into(),
        (Group::Home, true) => "him staying close to home".into(),
        (Group::League, _) => "getting to the league".into(),
        (Group::Winning, _) => "winning and the school's name".into(),
        (Group::People, false) => "the people you'd play for".into(),
        (Group::People, true) => "the people he'd play for".into(),
        (Group::School, false) => "school and your degree".into(),
        (Group::School, true) => "school and his degree".into(),
        (Group::Money, _) => "money".into(),
    }
}

fn moved_words(m: Moved) -> &'static str {
    match m {
        Moved::ALot => "it moves you a lot",
        Moved::Some => "it moves you some",
        Moved::Nothing => "it adds nothing more this time",
    }
}

/// How he takes a point that landed, as a reason, never a quote.
fn reaction(ev: Option<Ev>) -> &'static str {
    match ev {
        Some(Ev::TookWell) => ": it's what you're looking for",
        Some(Ev::Cool) => ", though it isn't high on your list",
        Some(Ev::Doubted) => ", though you doubt his school can back it up",
        _ => "",
    }
}

fn trust_words(trust: f32) -> &'static str {
    if trust >= TRUSTS.0 {
        "you trust him"
    } else if trust >= TRUSTS.1 {
        "you half trust him"
    } else {
        "you don't know him well enough yet to take his word"
    }
}

/// A jab and what it was on, in his terms ("the dig at your family").
fn jab_words(w: &World, h: &Sized, wants: &[Want], son: bool) -> Option<String> {
    let what = match h.hit.how {
        How::Stung => "dig",
        How::Insulted => "insult",
        How::Threatened => "threat",
        How::Doubted if matches!(h.hit.item, Item::Family | Item::Pride) => "doubt",
        _ => return None,
    };
    let at = match &h.hit.item {
        Item::Family => "at your family".to_string(),
        Item::Pride if son => "at him".to_string(),
        Item::Pride => "at you".to_string(),
        Item::Want(k) => format!("on {}", want_words(wants, *k, son)),
        Item::Friend(id) => format!("at {}", folk::plain(&super::channels::name(w, Them::Player(*id)))),
        _ => return None,
    };
    Some(format!("the coach's {what} {at}"))
}

/// What the line argued and how he weighs it, in his terms, for the voice
/// (item 5): each argument's verdict and how far it moved him, else the
/// point the line made, the jab beside it, and what is still open for him,
/// most pressing first. `son`: his family hears it for him, so his wants
/// are "his" and what is open is open for their son (lane WA2).
pub fn words(w: &World, s: &Scene, wants: &[Want], trust: f32, pitched: bool, son: bool, t: &Turn) -> Vec<String> {
    let Some(x) = recruit::with(w, s) else { return Vec::new() };
    let mut out = Vec::new();
    let landed = |h: Option<usize>| h.map(|k| &t.hits[k]).filter(|h| h.mood > 0.0);
    let ev =
        |h: &Sized| recruit::target(w, s, &h.hit.item, wants).and_then(|p| pitch::typed_reaction(w, s, &p, h.mood));
    for a in &t.argued {
        let fact = folk::plain(&a.fact.value);
        let on = want_words(wants, a.want, son);
        let head = format!("The coach argued \"{fact}\", for {on}");
        out.push(match a.verdict {
            Verdict::Caught => format!("{head}. That isn't so, and you know it: it does him no good with you"),
            Verdict::Made => format!("{head}. True, but his school has made that point to you already: nothing new"),
            Verdict::Known => match landed(a.hit) {
                Some(h) => format!("{head}. True, and you know it: {}{}", moved_words(a.moved), reaction(ev(h))),
                None => format!("{head}. True, and you know it, but {}", moved_words(Moved::Nothing)),
            },
            Verdict::Trust => {
                let base = format!(
                    "{head}. You can't check that yet, so it rests on your trust in him, and {}",
                    trust_words(trust)
                );
                match landed(a.hit) {
                    Some(h) => format!("{base}: {}{}", moved_words(a.moved), reaction(ev(h))),
                    None => format!("{base}: {}", moved_words(Moved::Nothing)),
                }
            }
        });
    }
    // A point the line made with no fact to check: how far it moved him.
    let kept = t.hits.iter().enumerate().find(|(k, h)| h.mood != 0.0 && !t.argued.iter().any(|a| a.hit == Some(*k)));
    if pitched
        && let Some((_, h)) = kept
        && let Some(p) = recruit::target(w, s, &h.hit.item, wants)
    {
        let moved = pitch::typed_moves(w, s, &p, if h.mood > 0.0 { h.mood.min(p.lean.max(0.0)) } else { h.mood });
        let best = recruit::best_now(w, s, wants);
        let m = if moved < -recruit::MOVED {
            "it counts against his school with you"
        } else if moved <= recruit::MOVED {
            "nothing new: his school has made that point to you already"
        } else if moved >= recruit::LANDED_SHARE * best {
            "it moves you a lot"
        } else {
            "it moves you some"
        };
        out.push(format!("The coach made his case on {}: {m}{}", group_words(p.group, son), reaction(ev(h))));
    }
    // The jab beside it: his trust, never a point.
    let took = t.argued.iter().any(|a| landed(a.hit).is_some()) || kept.is_some_and(|(_, h)| h.mood > 0.0);
    if let Some(j) = t
        .hits
        .iter()
        .filter(|h| recruit::on_case(&x, h.hit.on) && h.trust < 0.0)
        .min_by(|a, b| a.trust.total_cmp(&b.trust))
        .and_then(|h| jab_words(w, h, wants, son))
    {
        out.push(if took {
            format!("You take the point, but {j} stings, and it costs him some of your trust")
        } else {
            format!("{} stings, and it costs him some of your trust", crate::text::upper_first(&j))
        });
    }
    // What is still open for him: the wants your case holds no point on
    // yet, most pressing first.
    if !out.is_empty() {
        let case = if x.transfer { portal::case_of(w, x.id).copied() } else { case::of(&w.people[x.i], x.j).copied() };
        let cares = pitch::typed_cares(w, s).unwrap_or([1.0; 7]);
        let mut open: Vec<Group> =
            Group::ALL.into_iter().filter(|g| case.is_none_or(|c| c.groups[*g as usize] <= 0.0)).collect();
        open.sort_by(|a, b| cares[*b as usize].total_cmp(&cares[*a as usize]));
        let named: Vec<String> = open.into_iter().take(OPEN_WANTS).map(|g| group_words(g, son)).collect();
        if !named.is_empty() {
            let who = if son { "him" } else { "you" };
            out.push(format!("Still open for {who}, most pressing first: {}", named.join("; ")));
        }
    }
    out
}
