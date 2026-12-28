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
use super::super::crowd;
use super::super::ear::{Act, Argued, Hit, How, Item, Moved, Sized, Turn, Verdict};
use super::super::gameday::group::ROOM_WEIGHT;
use super::super::makeup;
use super::super::room::Room;
use super::super::wants::{Kind, Want, WantKind, Wanting};
use super::hits::{self, PLAYER_BARS, SMALL};
use super::recruit;
use super::store::Open;
use crate::same::Same;
use crate::world::World;
use crate::world::folk::claims::{Group, Stated, Truth};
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
    matches!(how, How::Reassured | How::Respected | How::Staked | How::Flattered) || how.lifting()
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
        // A fact said against that want (the ear heard a sting or a doubt
        // on it) is no argument for it: a hard truth, which `honest` weighs
        // (lane WA3). Before, a true "we went 4-8 last year" said for his
        // wish to win made a point on it.
        let against = t.hits[..ear_hits].iter().any(|h| {
            recruit::on_case(&x, h.hit.on)
                && matches!(h.hit.how, How::Stung | How::Doubted | How::Pressed)
                && !matches!(h.hit.item, Item::Family | Item::Pride)
                && recruit::group_for(&h.hit.item, wants) == Some(g)
        }) || (g == Group::PlayingTime && super::honest::shuts_out(x.id, st));
        if against {
            continue;
        }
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
        t.argued.push(Argued { fact: st.clone(), want: k, verdict, moved: Moved::Nothing, hit, reached: None });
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
        .min_by(|a, b| a.trust.same_cmp(&b.trust))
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
        // A want the coach has spoken to in this talk is answered, whatever
        // the answer: he knows where it stands, so it is no longer what he
        // wants to hear about next. Before this a straight "he earns it in
        // camp" left playing time open on every line, and the family asked
        // it again and again (Cain 2026-12-20: "nothing is ever enough, no
        // matter what i say").
        let answered: Vec<Group> = super::store::open(w, s.id)
            .map(|o| o.hits.iter().map(|(on, item, _)| (*on, item.clone())).collect::<Vec<_>>())
            .unwrap_or_default()
            .into_iter()
            .chain(t.hits.iter().map(|h| (h.hit.on, h.hit.item.clone())))
            .filter(|(on, _)| recruit::on_case(&x, *on))
            .filter_map(|(_, item)| recruit::group_for(&item, wants))
            .collect();
        let mut open: Vec<Group> = Group::ALL
            .into_iter()
            .filter(|g| case.is_none_or(|c| c.groups[*g as usize] <= 0.0) && !answered.contains(g))
            .collect();
        open.sort_by(|a, b| cares[*b as usize].same_cmp(&cares[*a as usize]));
        let named: Vec<String> = open.into_iter().take(OPEN_WANTS).map(|g| group_words(g, son)).collect();
        if !named.is_empty() {
            let who = if son { "him" } else { "you" };
            out.push(format!("Still open for {who}, most pressing first: {}", named.join("; ")));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Your players (lane WA4): a one-on-one, and a room of them, and everyone
// else one on one (lane WA5, below). A player knows
// his snaps and the chart, his own season and the team's, so every claim
// the game checks for him (`claims::check::roster`) is one he can check as
// you say it: true and he knows it, or a lie he catches. Nothing rests on
// his trust here, and your private plans are promises, never facts.
//
// Everyone else who is no recruit (lane WA5: your staff, your boss, a
// booster, an agent, a GM, a coach elsewhere, a parent) is weighed by the
// same read. What he can't check himself rests on his trust in you, and the
// money points of a contract talk count on the number (`money`).
//
// The point is his mood and trust, as any hit on a player is (`hits::size`),
// held inside the line's caps (`hits::cap`). Every size here is proposed,
// not confirmed.

/// A true argument against the same warm words with no fact behind them:
/// what a chip on a true fact counts against its plain version on his
/// fact sheet (`claims::sheet::TRUE_FACT` over `PLAIN`, about 1.43).
pub const ARGUED: f32 = claims::sheet::TRUE_FACT / claims::sheet::PLAIN;

/// The least share of a room that holds a want for the room's card to name
/// it (each man counted by his weight on it against his heaviest), and the
/// most wants the card names.
pub const ROOM_WANT_SHARE: f32 = 0.25;
pub const ROOM_WANTS: usize = 6;

/// The warm words an argument for a want is said in. A stake keeps its own
/// size (`hits::stake`) beside it.
fn wording(how: How) -> bool {
    matches!(how, How::Reassured | How::Respected | How::Flattered)
}

/// What a room of your players wants (lane WA4): each want its men hold,
/// by the share of the room that holds it, the most held first. The room's
/// ear card names them in this order (`Item::Want` is a place in this list
/// in a room), so the ear can say which one an argument speaks to.
pub fn room_wants(w: &World, room: &Room, wanting: &dyn Wanting) -> Vec<(WantKind, f32)> {
    let men: Vec<Them> = crowd::listeners(room).filter(|x| matches!(x, Them::Player(_))).collect();
    if men.is_empty() {
        return Vec::new();
    }
    let mut sum: Vec<(WantKind, f32)> = Vec::new();
    for x in &men {
        let ws = wanting.wants(w, *x);
        let top = ws.iter().map(|v| v.weight).fold(0.0f32, f32::max).max(1e-3);
        for v in &ws {
            match sum.iter_mut().find(|s| s.0 == v.kind) {
                Some(s) => s.1 += v.weight / top,
                None => sum.push((v.kind, v.weight / top)),
            }
        }
    }
    let n = men.len() as f32;
    let mut out: Vec<(WantKind, f32)> =
        sum.into_iter().map(|(k, s)| (k, s / n)).filter(|x| x.1 >= ROOM_WANT_SHARE).collect();
    out.sort_by(|a, b| b.1.same_cmp(&a.1));
    out.truncate(ROOM_WANTS);
    out
}

/// A room's want in its men's terms, for the ear's card ("their role:
/// playing time, the jobs they see for themselves").
pub fn room_want_words(k: WantKind) -> String {
    match k {
        WantKind::Role => "their roles: playing time, the jobs they see for themselves".into(),
        WantKind::Winning => "winning, and being somewhere that matters".into(),
        WantKind::Development => "getting better, a path to the next level".into(),
        WantKind::Draft => "the draft".into(),
        WantKind::Friends => "their friends on the team".into(),
        WantKind::Family => "their families' good".into(),
        _ => super::items::want_words(k).replace("his ", "their "),
    }
}

/// A hit the ear put on one man in a room on one of the room's wants: on
/// his own want of that kind, or nothing when he doesn't hold it (a hit
/// that names nothing of his counts for nothing, section 14). Any other
/// hit as heard.
pub fn room_item(w: &World, rw: &[(WantKind, f32)], wanting: &dyn Wanting, h: &Hit) -> Option<Hit> {
    let Item::Want(k) = h.item else { return Some(h.clone()) };
    let kind = rw.get(k as usize)?.0;
    let kx = wanting.wants(w, h.on).iter().position(|x| x.kind == kind)?;
    Some(Hit { on: h.on, item: Item::Want(kx as u8), how: h.how })
}

/// Drops the hits marked, keeping every index the weighing handed out
/// (`Argued::hit`, a room's reached men) on the hit it named.
fn drop_marked(t: &mut Turn, gone: &[usize], reached: &mut [Vec<usize>]) {
    if gone.is_empty() {
        return;
    }
    let map: Vec<Option<usize>> = {
        let mut k = 0;
        (0..t.hits.len())
            .map(|j| {
                if gone.contains(&j) {
                    None
                } else {
                    k += 1;
                    Some(k - 1)
                }
            })
            .collect()
    };
    let mut j = 0;
    t.hits.retain(|_| {
        j += 1;
        !gone.contains(&(j - 1))
    });
    for a in t.argued.iter_mut() {
        a.hit = a.hit.and_then(|k| map[k]);
    }
    for r in reached.iter_mut() {
        *r = r.iter().filter_map(|&k| map[k]).collect();
    }
}

/// Each argument in a line to your player (lane WA4) or to anyone else who
/// is no recruit (lane WA5), one on one, before the caps: its verdict, and
/// in place of the ear's warm words on that want one point on it at a true
/// fact's size (`ARGUED` times what the words alone would count, faded as
/// any repeat in the talk). A lie he knows is false reassures nothing; what
/// it costs is the claim's (`talk::turn`). A fact said against a want (the
/// ear heard a sting or a challenge on it) is a claim beside that
/// challenge, which leverage weighs on his numbers (`leverage::judge`).
/// Except across a negotiating table, from an agent or a GM: there a hard
/// fact is how you argue, so a true one counts and the sting on that want
/// was its wording.
///
/// Someone on your staff, your boss, an agent can't check everything you
/// say (`Turn::unseen`): that point counts times his trust in you, and it
/// never moves him past that share of the most a line can (`most`), true
/// or not. The world keeps no mood for them, so the point is trust alone.
/// And warm words with no fact behind them never do all a line can
/// (`words_alone`).
/// `counted` are the facts already weighed on the money (`money`), said to
/// his agent: they move the number, not his trust. `from` is where the
/// line's own sized hits start.
#[allow(clippy::too_many_arguments)]
pub fn one_on_one(
    w: &World,
    him: Them,
    acts: &[Act],
    wants: &[Want],
    open: &Open,
    from: usize,
    counted: &[Stated],
    t: &mut Turn,
) {
    let yours = matches!(him, Them::Player(_));
    let table = matches!(makeup::kind(w, him), Kind::Agent | Kind::Gm);
    let trust = super::trust_of(w, him).clamp(0.0, 1.0);
    let ear_end = t.hits.len();
    let mut gone: Vec<usize> = Vec::new();
    let mut made: Vec<(u8, usize)> = Vec::new();
    for act in acts {
        let Act::Claim(st) = act else { continue };
        let Some(k) = st.want.filter(|k| wants.get(*k as usize).is_some()) else { continue };
        if !yours && counted.contains(st) {
            continue;
        }
        let on = |h: &Sized| h.hit.on == him && h.hit.item == Item::Want(k);
        // The line only stung or doubted him, on his pride or any want: the
        // fact was said against him, whatever want it is about. At a
        // negotiating table that is how a fact is argued.
        let his = |h: &&Sized| h.hit.on == him;
        let mut heard = t.hits[from..ear_end].iter().filter(his).peekable();
        if !table && heard.peek().is_some() && heard.all(|h| !warm(h.hit.how)) {
            continue;
        }
        let at = t.claims.iter().position(|(f, _)| f == st);
        let truth = at.map_or(Truth::Unknown, |n| t.claims[n].1);
        let cold: Vec<usize> = (from..ear_end).filter(|&j| on(&t.hits[j]) && !warm(t.hits[j].hit.how)).collect();
        // Across a negotiating table a hard fact is the argument: "you went
        // 5-12", "nobody else has called on him". True, it presses the want
        // it is about, and the sting the ear heard there was the fact's.
        if !cold.is_empty() {
            // The ear's sting on a line that levels with him reaches here as
            // candor (`purpose::recast`).
            let pressure =
                |j: &usize| matches!(t.hits[*j].hit.how, How::Stung | How::Doubted | How::Pressed | How::Candid);
            if !(table && truth == Truth::True && cold.iter().all(pressure)) {
                continue;
            }
            gone.extend(cold.iter().copied().filter(|j| !gone.contains(j)).collect::<Vec<_>>());
        }
        let mut verdict = match truth {
            Truth::True | Truth::False if at.is_some_and(|n| t.unseen.contains(&n)) => Verdict::Trust,
            Truth::True => Verdict::Known,
            Truth::False => Verdict::Caught,
            _ => continue,
        };
        let words: Vec<usize> =
            (from..ear_end).filter(|&j| on(&t.hits[j]) && wording(t.hits[j].hit.how) && !gone.contains(&j)).collect();
        let mut hit = None;
        if verdict != Verdict::Caught {
            // One line, one point on a want: a second fact for it in the
            // same line adds to the case, not to his mood.
            if let Some(&(_, j)) = made.iter().find(|m| m.0 == k) {
                hit = Some(j);
            } else {
                let h = Hit { on: him, item: Item::Want(k), how: How::Reassured };
                if let Some(mut sz) = hits::size(w, &h, wants, open) {
                    sz.trust *= ARGUED;
                    sz.mood *= ARGUED;
                    if !yours {
                        sz.mood = 0.0;
                    }
                    if verdict == Verdict::Trust {
                        sz.trust = (sz.trust * trust).min(most(him) * trust);
                        sz.mood *= trust;
                    } else if open.times(&h) > 0 {
                        verdict = Verdict::Made;
                    }
                    let j = match words.first() {
                        Some(&j) => {
                            t.hits[j] = sz;
                            j
                        }
                        None => {
                            t.hits.push(sz);
                            t.hits.len() - 1
                        }
                    };
                    made.push((k, j));
                    hit = Some(j);
                }
            }
        }
        // The ear's own warm words on that want were the argument's
        // wording (or the lie's), not a second point beside it.
        for j in words {
            if Some(j) != hit && !made.iter().any(|m| m.1 == j) {
                gone.push(j);
            }
        }
        t.argued.push(Argued { fact: st.clone(), want: k, verdict, moved: Moved::Nothing, hit, reached: None });
    }
    drop_marked(t, &gone, &mut []);
    if !yours {
        words_alone(him, from, t);
    }
}

/// The most one line moves the trust of anyone but a player, up: twice what
/// reads as landed with him (`hits::landed_bars`, half of it).
fn most(him: Them) -> f32 {
    2.0 * hits::landed_bars(him).0
}

/// Warm words on his wants with no fact behind them, held to what they are
/// worth against a true one (one part in `ARGUED` of the most a line can
/// do for him). A line's cap is small for these people, and the warm words
/// on his first want alone reached it, so a true fact had no room to count
/// for more.
fn words_alone(him: Them, from: usize, t: &mut Turn) {
    let bare: Vec<usize> = (from..t.hits.len())
        .filter(|&j| {
            let h = &t.hits[j].hit;
            h.on == him && wording(h.how) && matches!(h.item, Item::Want(_)) && t.hits[j].trust > 0.0
        })
        .filter(|&j| !t.argued.iter().any(|a| a.hit == Some(j)))
        .collect();
    let sum: f32 = bare.iter().map(|&j| t.hits[j].trust).sum();
    let hold = most(him) / ARGUED;
    if sum > hold {
        for j in bare {
            t.hits[j].trust *= hold / sum;
        }
    }
}

/// Each argument in a line to a room of your players (lane WA4), before
/// the caps. `rw` is the room's wants, which an argument's want names a
/// place in. Every man who holds that want takes the point on his own want,
/// at his own weight as one of the room (`ROOM_WEIGHT`), in place of the
/// room's warm words to him on that line; a man the line stung or
/// challenged on that same want takes it as the ear heard it, and a man
/// stung on the room beside it takes both. A lie costs every man who heard
/// it (`talk::turn`) and the line's warm words reassure nobody.
/// Returns each argument's reached hits, in `Turn::argued`'s order.
#[allow(clippy::too_many_arguments)]
pub fn room(
    w: &World,
    room: &Room,
    rw: &[(WantKind, f32)],
    wanting: &dyn Wanting,
    acts: &[Act],
    open: &Open,
    from: usize,
    t: &mut Turn,
) -> Vec<Vec<usize>> {
    let ear_end = t.hits.len();
    let men: Vec<Them> = crowd::listeners(room).filter(|x| matches!(x, Them::Player(_))).collect();
    let mut gone: Vec<usize> = Vec::new();
    let mut reached: Vec<Vec<usize>> = Vec::new();
    // (man, want kind) points already made in this line.
    let mut made: Vec<(Them, WantKind, usize)> = Vec::new();
    for act in acts {
        let Act::Claim(st) = act else { continue };
        let Some((k, kind)) = st.want.and_then(|k| rw.get(k as usize).map(|x| (k, x.0))) else { continue };
        let truth = t.claims.iter().find(|(f, _)| f == st).map_or(Truth::Unknown, |c| c.1);
        let mut verdict = match truth {
            Truth::True => Verdict::Known,
            Truth::False => Verdict::Caught,
            _ => continue,
        };
        let mut mine: Vec<usize> = Vec::new();
        let mut again = false;
        for &x in &men {
            let ws = wanting.wants(w, x);
            let his = ws.iter().position(|v| v.kind == kind).map(|k| Item::Want(k as u8));
            // The line's words to him: to the room, his group, or (said to
            // him by name) on his own want of that kind.
            let to_him = |h: &Sized| {
                h.hit.on == x
                    && (matches!(h.hit.item, Item::Room | Item::Group(_)) || his.as_ref() == Some(&h.hit.item))
            };
            let words: Vec<usize> = (from..ear_end)
                .filter(|&j| to_him(&t.hits[j]) && wording(t.hits[j].hit.how) && !gone.contains(&j))
                .collect();
            // A lie told to the room reassures nobody in it: the line's warm
            // words to each man were its wording.
            if verdict == Verdict::Caught {
                gone.extend(words.into_iter().filter(|j| !made.iter().any(|m| m.2 == *j)));
                continue;
            }
            // A man who doesn't hold the want hears only the words.
            let Some(&Item::Want(kx)) = his.as_ref() else { continue };
            // A sting on that same want of his is the claim said against it
            // (leverage weighs it). A sting on the room or his group beside
            // it leaves the true point standing on his want (the ear's
            // purpose, item 21: "made me sick" stung the room, and the 2-10
            // record argued for winning reached nobody).
            if t.hits[from..ear_end].iter().any(|h| {
                h.hit.on == x && his.as_ref() == Some(&h.hit.item) && !wording(h.hit.how) && h.hit.how != How::Staked
            }) {
                continue;
            }
            // One line, one point on a man's want.
            let mut hit = made.iter().find(|m| m.0 == x && m.1 == kind).map(|m| m.2);
            let h = Hit { on: x, item: Item::Want(kx), how: How::Reassured };
            if hit.is_none()
                && let Some(mut sz) = hits::size(w, &h, &ws, open)
            {
                sz.trust *= ARGUED * ROOM_WEIGHT;
                sz.mood *= ARGUED * ROOM_WEIGHT;
                again |= open.times(&h) > 0;
                let j = match words.first() {
                    Some(&j) => {
                        t.hits[j] = sz;
                        j
                    }
                    None => {
                        t.hits.push(sz);
                        t.hits.len() - 1
                    }
                };
                made.push((x, kind, j));
                hit = Some(j);
            }
            if let Some(j) = hit {
                mine.push(j);
            }
            for j in words {
                if Some(j) != hit && !made.iter().any(|m| m.2 == j) {
                    gone.push(j);
                }
            }
        }
        if verdict == Verdict::Known && again {
            verdict = Verdict::Made;
        }
        let n = u16::try_from(mine.len()).unwrap_or(u16::MAX);
        reached.push(mine);
        t.argued.push(Argued {
            fact: st.clone(),
            want: k,
            verdict,
            moved: Moved::Nothing,
            hit: None,
            reached: Some(n),
        });
    }
    drop_marked(t, &gone, &mut reached);
    reached
}

/// How far an argument's point moved a man, on his landing bar (a player's
/// `PLAYER_BARS`; anyone else moves less in a line, `hits::landed_bars`).
fn moved_by(net: f32, bar: f32) -> Moved {
    if net > bar {
        Moved::ALot
    } else if net > SMALL * bar {
        Moved::Some
    } else {
        Moved::Nothing
    }
}

/// After the caps: how far each argument moved him (one on one: its own
/// point; in a room: the men it reached, on average). `him` is the man
/// across.
pub fn settle_yours(him: Them, t: &mut Turn, reached: &[Vec<usize>]) {
    let room = !reached.is_empty();
    let bar = if room { PLAYER_BARS.0 } else { hits::landed_bars(him).0 };
    for (n, a) in t.argued.iter_mut().enumerate() {
        let net = if room {
            let r = reached.get(n).map(Vec::as_slice).unwrap_or(&[]);
            if r.is_empty() {
                continue;
            }
            r.iter().map(|&k| t.hits[k].trust + t.hits[k].mood).sum::<f32>() / r.len() as f32
        } else {
            let Some(k) = a.hit else { continue };
            t.hits[k].trust + t.hits[k].mood
        };
        a.moved = moved_by(net, bar);
    }
}

/// What the line argued and how the man across weighs it (your player, or
/// anyone else who is no recruit), in his terms, for the voice (item 5): each argument's verdict and how far it moved him,
/// and the jab beside it, among the hits the ear heard (from `from`: a
/// lie's own cost is no jab). What is still open for him isn't said: his
/// own concerns are his asks', in their moment.
pub fn one_on_one_words(w: &World, him: Them, wants: &[Want], from: usize, t: &Turn) -> Vec<String> {
    let mut out = Vec::new();
    let trust = super::trust_of(w, him);
    for a in &t.argued {
        let fact = folk::plain(&a.fact.value);
        let head = format!("The coach argued \"{fact}\", for {}", want_words(wants, a.want, false));
        out.push(match a.verdict {
            Verdict::Caught => format!("{head}. That isn't so, and you know it: it does him no good with you"),
            Verdict::Made => {
                format!(
                    "{head}. True, but he has made that point to you already in this talk: {}",
                    moved_words(a.moved)
                )
            }
            Verdict::Trust => format!(
                "{head}. You can't check that yourself, so it rests on your trust in him, and {}: {}",
                trust_words(trust),
                moved_words(a.moved)
            ),
            Verdict::Known => format!("{head}. True, and you know it: {}", moved_words(a.moved)),
        });
    }
    if out.is_empty() {
        return out;
    }
    let took = t.argued.iter().any(|a| a.verdict != Verdict::Caught && a.moved != Moved::Nothing);
    if let Some(j) = t
        .hits
        .iter()
        .skip(from)
        .filter(|h| h.hit.on == him && h.trust < 0.0)
        .min_by(|a, b| a.trust.same_cmp(&b.trust))
        .and_then(|h| jab_words(w, h, wants, false))
    {
        out.push(if took {
            format!("You take the point, but {j} stings, and it costs him some of your trust")
        } else {
            format!("{} stings, and it costs him some of your trust", crate::text::upper_first(&j))
        });
    }
    out
}

/// What the line argued to the room and how the room weighs it, for the
/// voice of whoever answers: each argument's verdict, how many in the room
/// it spoke to, and how far it moved them.
pub fn room_words(rw: &[(WantKind, f32)], men: usize, reached: &[Vec<usize>], t: &Turn) -> Vec<String> {
    let mut out = Vec::new();
    for (n, a) in t.argued.iter().enumerate() {
        let fact = folk::plain(&a.fact.value);
        let on = rw.get(a.want as usize).map(|x| room_want_words(x.0)).unwrap_or_default();
        let head = format!("The coach argued to the room \"{fact}\", for {on}");
        let many = match reached.get(n).map_or(0, Vec::len) {
            // Nobody holds the want, or the line stung each man who does
            // on it.
            0 => "it reaches nobody here".to_string(),
            r => {
                let moved = match a.moved {
                    Moved::ALot => "it moves them a lot",
                    Moved::Some => "it moves them some",
                    Moved::Nothing => "it adds nothing more for them this time",
                };
                format!("{r} of the {men} of you want that, and {moved}")
            }
        };
        out.push(match a.verdict {
            Verdict::Caught => {
                format!("{head}. That isn't so, and every man here knows it: it costs him the room's trust")
            }
            Verdict::Made => format!("{head}. True, but he has made that point to the room already: {many}"),
            _ => format!("{head}. True, and the room knows it: {many}"),
        });
    }
    out
}

// ---------------------------------------------------------------------------
// The money (lane WA5): the true points that move a contract or an NIL
// number (negotiation arguments lanes NG3 and NG5, `negotiate::points`).
// They were read in a loop of their own in the turn, beside the weighing,
// with stock lines for his side's answer; the sizes and what each costs are
// NG3's, unchanged.

/// Whether money is on the table: a call about a man's deal, or a line or a
/// talk that has come to it (an offer, his counter, a question on it, a
/// want of money raised, touched or argued for). A stat said to your pro
/// about his role is no haggling over his price. Before this every
/// one-on-one with a man whose deal you could talk was a money talk.
pub fn on_the_table(s: &Scene, acts: &[Act], wants: &[Want], open: &Open) -> bool {
    use super::super::knows::Topic;
    use super::direction::Subject;
    let money = |k: u8| wants.get(k as usize).is_some_and(|x| matches!(x.kind, WantKind::Money | WantKind::Fee));
    let topic = |x: Topic| matches!(x, Topic::Nil | Topic::Money | Topic::Market);
    s.kind == crate::world::folk::scene::Kind::Negotiation
        || acts.iter().any(|a| match a {
            Act::Offer(_) => true,
            Act::Question { topic: x, .. } => topic(*x),
            Act::Claim(st) => st.want.is_some_and(money),
            _ => false,
        })
        || open.counter.is_some()
        || open.direction.now == Some(Subject::Money)
        || open.raised.contains(&WantKind::Money)
        || open.questions.iter().any(|q| topic(q.0))
        || open.hits.iter().any(|h| matches!(h.1, Item::Want(k) if money(k)))
}

/// Each true point about a man's season in a money talk (`i` the man whose
/// deal it is): what it adds to the pull on his number for an offer in this
/// line, and his side's verdict on it for the voice. Returns the pull and
/// the facts it weighed.
pub fn money(w: &World, i: usize, acts: &[Act], t: &mut Turn) -> (f64, Vec<Stated>) {
    use super::super::negotiate::points;
    let id = w.people[i].player.id;
    let side = points::side(w, i);
    let skill = points::skill(w, i, side);
    let number = match side {
        Them::Agent(_) => "the number you'd take for him",
        _ => "the number you'd take",
    };
    let (mut pull, mut counted) = (0.0f64, Vec::new());
    for act in acts {
        let Act::Claim(st) = act else { continue };
        if st.kind != "stat" || st.about.is_some_and(|a| a != id) {
            continue;
        }
        let Some(rd) = points::read(w, i, st) else { continue };
        let adds = points::adds(w, i, &rd, skill);
        pull += adds;
        if rd.true_ {
            let head = format!("The coach argued \"{}\", on {number}", folk::plain(&st.value));
            t.say.weighed.push(if rd.cherry && points::caught(w, i, skill) {
                format!("{head}. True, but it's one number picked out of a good season, and you know the rest of it: it moves nothing, and you point that out")
            } else if adds > 0.0 {
                let much = if adds >= MONEY_A_LOT { "a lot" } else { "some" };
                match rd.back {
                    Some(b) => format!("{head}. True, and it brings the number down {much}, but not all of it is on him: {b}"),
                    None => format!("{head}. True, and it brings the number down {much}"),
                }
            } else if rd.bad <= 0.0 {
                format!("{head}. True, but that's no weak spot next to other men at his position: it takes nothing off the number")
            } else {
                format!("{head}. True, but he has made that point to you already: nothing new")
            });
            counted.push(st.clone());
        }
        t.points.push(rd);
    }
    (pull, counted)
}

/// A point that takes this much of the way from his ask to his market moved
/// the number a lot (the most one point can is `points::POINT_PULL`). The
/// words only. Proposed, not confirmed.
const MONEY_A_LOT: f64 = 0.25;

/// The true points about a high school recruit's film or his place on your
/// depth chart, which count for the money in this line too (negotiation
/// item 7): 1 when the line makes one.
pub fn recruit_money(w: &World, i: usize, j: usize, acts: &[Act], t: &mut Turn) -> f64 {
    use super::super::negotiate::points;
    let id = w.people[i].player.id;
    let mut pull = 0.0;
    for act in acts {
        let Act::Claim(st) = act else { continue };
        if st.about.is_some_and(|a| a != id) {
            continue;
        }
        if let Some((rp, true)) = points::recruit_read(w, i, j, st)
            && !t.recruit_points.contains(&rp)
        {
            t.recruit_points.push(rp);
            pull = 1.0;
        }
    }
    pull
}

/// What checking a fact finds where the money's own read answers it: a stat
/// on his season (`money` the man whose deal it is), a recruit's film
/// (`recruit`, he and your program). None for any other fact.
pub fn money_truth(w: &World, money: Option<usize>, recruit: Option<(usize, usize)>, st: &Stated) -> Option<Truth> {
    use super::super::negotiate::points;
    let is = |b: bool| if b { Truth::True } else { Truth::False };
    if let Some(rd) = money.filter(|_| st.kind == "stat").and_then(|i| points::read(w, i, st)) {
        return Some(is(rd.true_));
    }
    recruit
        .and_then(|(i, j)| points::recruit_read(w, i, j, st))
        .filter(|(rp, _)| *rp == points::RecruitPoint::Film)
        .map(|(_, ok)| is(ok))
}
