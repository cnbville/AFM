//! "Would you take less?" (2026-12-30): a pay cut asked for in a talk, with
//! a number or without one, is an offer on the deal he has, weighed by the
//! desk that pays him and written on that deal once you confirm.
//!
//! Before, it was heard as a favor. A yes went on the scene and nothing
//! else: the request had no number, and no desk knew how to lower a deal. Put
//! as an offer it was read as a restructure, which moves an NFL salary to
//! later years and takes nothing off it.
//!
//! - **Your pro**: this league year's pay (`pro::pay_cut`), through his
//!   agent like any contract business.
//! - **Your college player**: what the school and its collective pay him
//!   from the next 1 July. He can leave for what the market pays, so his
//!   number is that, less what being here is worth to him. A deal
//!   guaranteed for years stays as written.
//! - **A coach on your staff**: his salary, down to the floor he already has
//!   when his job is on the line (`leverage::Leverage::floor`).
//!
//! Anyone else has no pay of yours to cut and says so. Sizes proposed, not
//! confirmed.

use super::super::Them;
use super::super::deals::{agreed_cut, college_discount};
use super::super::ear::Act;
use super::super::talk::store;
use super::super::terms::{Counter, DealKind, Give, Offer, Request, Weighed, money_words};
use super::super::wants::{Want, WantKind};
use super::contract::amount;
use super::{Facet, facet};
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::scene::Scene;
use crate::world::folk::staffing;
use crate::world::front_office::{self as fo, college as desk};
use crate::world::ncaa;
use crate::world::pro::pay_cut::{self as pro, Answer, Cut, No};
use crate::world::staff::deals as staff_deals;

/// Whose pay you'd be cutting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whose {
    Pro(usize),
    College(usize),
    Coach(usize),
}

/// Whose pay a cut asked of `him` in this talk is about; None when you
/// don't pay him.
pub fn whose(w: &World, s: &Scene, him: Them) -> Option<Whose> {
    match (him, facet(w, s)) {
        (Them::Coach(c), _) if super::super::office::asks::yours(w, c) => Some(Whose::Coach(c)),
        (Them::Agent(_) | Them::Player(_), Facet::Agent { client: i, .. }) | (Them::Player(_), Facet::Pro { i }) => {
            let c = w.people[i].pro.as_ref()?;
            (c.team.is_some() && c.team == fo::club(w)).then_some(Whose::Pro(i))
        }
        (Them::Player(_), Facet::Nil { i }) => Some(Whose::College(i)),
        _ => None,
    }
}

/// What he makes from you a year today: a pro's league year, a college
/// player's deal as he knows it, a coach's salary.
pub fn pay_now(w: &World, who: Whose) -> Option<f64> {
    match who {
        Whose::Pro(i) => {
            let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
            k.year(w.year).map(|y| y.pay())
        }
        Whose::College(i) => college_now(w, i),
        Whose::Coach(c) => staff_deals::of(w, c).map(|d| d.salary),
    }
    .filter(|x| *x > 0.0)
}

/// A college player's deal as he knows it: before a quiet plan, the number
/// he still thinks he makes.
fn college_now(w: &World, i: usize) -> Option<f64> {
    let id = w.people[i].player.id;
    let (s, c) = fo::quiet_cut::of(w, id).map(|q| q.was).or_else(|| desk::deal_now(w, id))?;
    Some(s + c)
}

/// Reads this line's pay cut, however it was put, into one offer: the ask
/// (`Request::PayCut`) with what else the line gives him, a restructure
/// below what he makes, or a lower number for the cut you're talking about. Money comes in as the pay he'd
/// have after it, or as a negative: dollars off, or a share off under 1.
/// Only a man you pay is asked this way; to anyone else it stays the ask it
/// was, and he says no.
pub fn read_acts(w: &World, s: &Scene, him: Them, acts: Vec<Act>) -> Vec<Act> {
    let Some(who) = whose(w, s, him) else { return acts };
    let now = pay_now(w, who);
    let less = |o: &Offer| {
        !o.gives.iter().any(|g| matches!(g, Give::Years(_)))
            && o.gives
                .iter()
                .any(|g| matches!(g, Give::Money(x) if *x < 0.0 || now.is_some_and(|n| amount(*x) < n - 0.5)))
    };
    let lower = |o: &Offer| {
        o.kind == DealKind::PayCut
            || o.back.contains(&Request::PayCut)
            || (o.kind == DealKind::Restructure && matches!(who, Whose::Pro(_)) && less(o))
    };
    // Once a cut is what you're talking about (asked on this line, or his
    // number for one on the table), a lower number or your counter in words
    // alone is about it too: "How about 320 instead?" is one offer, not two.
    let about = store::open(w, s.id)
        .and_then(|o| o.counter.as_ref())
        .and_then(|c| c.offer.as_ref())
        .is_some_and(|o| o.kind == DealKind::PayCut)
        || acts.iter().any(|a| match a {
            Act::Request(Request::PayCut) => true,
            Act::Offer(o) => lower(o),
            _ => false,
        });
    let bare = |o: &Offer| {
        let plain = Offer { words: o.words.clone(), ..Offer::default() };
        *o == plain
    };
    let lower = |o: &Offer| {
        lower(o)
            || about
                && (bare(o) || matches!(o.kind, DealKind::Nil | DealKind::Contract | DealKind::Restructure) && less(o))
    };
    let mut at = None;
    let mut one = Offer { kind: DealKind::PayCut, ..Offer::default() };
    let mut out = Vec::new();
    for a in acts {
        match a {
            Act::Request(Request::PayCut) => {}
            Act::Offer(o) if lower(&o) => {
                if one.words.is_empty() {
                    one.words = o.words;
                }
                one.gives.extend(o.gives);
                one.terms.extend(o.terms);
                one.back.extend(o.back.into_iter().filter(|r| *r != Request::PayCut));
                one.until = one.until.or(o.until);
                one.argued = one.argued.max(o.argued);
            }
            a => {
                out.push(a);
                continue;
            }
        }
        at.get_or_insert(out.len());
    }
    let Some(at) = at else { return out };
    if let Some(x) = one.gives.iter().find_map(|g| if let Give::Money(x) = g { Some(*x) } else { None }) {
        one.gives.retain(|g| !matches!(g, Give::Money(_)));
        // A share or a sum off is read against what he makes.
        let to = match (x, now) {
            (x, Some(n)) if x < 0.0 && x > -1.0 => Some(n * (1.0 + x)),
            (x, Some(n)) if x < 0.0 => Some((n - amount(-x)).max(0.0)),
            (x, _) if x > 0.0 && matches!(who, Whose::Pro(_)) => Some(amount(x)),
            (x, _) if x > 0.0 => Some(x),
            _ => None,
        };
        one.gives.extend(to.map(|x| Give::Money(x.round())));
    }
    one.words = said(&one, who);
    out.insert(at, Act::Offer(one));
    out
}

/// The cut in words, as the confirm card and the talk's list name it.
fn said(o: &Offer, who: Whose) -> String {
    let when = when(who);
    let mut v = vec![match money(o) {
        Some(x) => format!("a pay cut to {} {when}", money_words(x)),
        None => "a pay cut".to_string(),
    }];
    for g in &o.gives {
        match g {
            Give::Money(_) => {}
            Give::Guaranteed(x) => v.push(format!("{} of it guaranteed", money_words(*x))),
            Give::Incentives(x) => v.push(format!("{} he can earn back", money_words(*x))),
            g => v.push(g.words()),
        }
    }
    v.join(", with ")
}

fn when(who: Whose) -> &'static str {
    match who {
        Whose::Pro(_) => "for this league year",
        Whose::College(_) => "a year, from the next 1 July",
        Whose::Coach(_) => "a year",
    }
}

fn money(o: &Offer) -> Option<f64> {
    o.gives.iter().find_map(|g| if let Give::Money(x) = g { Some(*x) } else { None })
}

/// The pro desk's own form of it.
fn cut_of(o: &Offer) -> Cut {
    let sum = |f: fn(&Give) -> Option<f64>| o.gives.iter().filter_map(f).map(amount).sum::<f64>();
    Cut {
        pay: money(o),
        guaranteed: sum(|g| if let Give::Guaranteed(x) = g { Some(*x) } else { None }),
        incentives: sum(|g| if let Give::Incentives(x) | Give::Bonus(x) = g { Some(*x) } else { None }),
        on: o.terms.iter().filter(|u| u.season).copied().collect(),
    }
}

fn counter(asks: Vec<String>, gives: Vec<Give>) -> Weighed {
    Weighed::Counter(Counter {
        asks,
        gives,
        terms: Vec::new(),
        why: Some(Want { kind: WantKind::Money, weight: 1.0, met: false }),
    })
}

/// How a pro's side takes it, today.
pub fn pro(w: &World, i: usize, o: &Offer) -> Weighed {
    match pro::answer(w, i, &cut_of(o), o.argued as f64) {
        Answer::Yes => Weighed::Yes,
        Answer::Names(x, sure) => {
            let mut asks = vec![format!("{} for the year", money_words(x))];
            let mut gives = vec![Give::Money(x)];
            if sure >= 1_000.0 {
                asks.push(format!("{} of it guaranteed", money_words(sure)));
                gives.push(Give::Guaranteed(sure));
            }
            counter(asks, gives)
        }
        Answer::Lowball => Weighed::Lowball,
        Answer::No(_) | Answer::Cant(_) => Weighed::No,
    }
}

/// His side's words for it: the number, or the real reason he won't.
pub fn pro_words(w: &World, i: usize, o: &Offer) -> Vec<String> {
    let name = &w.people[i].name;
    vec![match pro::answer(w, i, &cut_of(o), o.argued as f64) {
        Answer::Yes => format!("\"{name} will do that. Put it in writing.\""),
        Answer::Names(x, sure) if sure >= 1_000.0 => format!(
            "\"He'd come down to {} for this year, with {} of it guaranteed. Not less.\"",
            money_words(x),
            money_words(sure)
        ),
        Answer::Names(x, _) => format!("\"He'd come down to {} for this year. Not less.\"", money_words(x)),
        Answer::Lowball => format!("\"That's an insult. If that's what you think of {name}, let him go.\""),
        Answer::No(No::Guaranteed(x)) => format!(
            "\"No. {} of what he has coming is guaranteed. He gets that whether you keep him or not.\"",
            money_words(x)
        ),
        Answer::No(No::Market(x)) => {
            format!("\"No. If you let him go, somebody pays him around {} for the year.\"", money_words(x))
        }
        Answer::No(No::NoThreat) => {
            "\"No. Letting him go would save you next to nothing, so why would he take less?\"".into()
        }
        Answer::Cant(e) => e,
    }]
}

/// Whether there is no cut to talk about with him at all.
pub fn shut(w: &World, i: usize) -> bool {
    pro::read(w, i, 0.0).is_err()
}

/// Your offer at the number his side named.
pub fn at_his_number(o: &Offer, c: &Counter) -> Offer {
    let mut o = o.clone();
    o.gives.retain(|g| !matches!(g, Give::Money(_) | Give::Guaranteed(_)));
    o.gives.extend(c.gives.iter().cloned());
    o
}

/// Writes a pro's cut on his deal and on the desk's log.
fn sign_pro(w: &mut World, i: usize, o: &Offer) -> (Vec<String>, bool) {
    // What his side saw can have changed since he said yes.
    match pro(w, i, o) {
        Weighed::Yes => {}
        _ => return (pro_words(w, i, o), false),
    }
    let cut = cut_of(o);
    match pro::apply(w, i, &cut) {
        Ok(saved) => {
            let (id, name) = (w.people[i].player.id, w.people[i].name.clone());
            let x = money_words(cut.pay.unwrap_or(0.0));
            let text = format!(
                "{name} took a pay cut: he makes {x} this league year, and your cap gets back {}.",
                fo::dollars(saved)
            );
            fo::note(w, text.clone(), Some(id));
            (vec![text], true)
        }
        Err(e) => (vec![e], false),
    }
}

// ---------------------------------------------------------------------------
// College.

/// Above his lowest number he opens this part of the way back to what he
/// makes (`pro::OPENS`, for a player who speaks for himself).
const OPENS: f64 = pro::OPENS;

/// Whether he plays for the college you coach.
fn on_mine(w: &World, i: usize) -> bool {
    matches!(Team::seat(w), Some(Team::College(j)) if w.people[i].college == Some(j))
}

/// Why there is no cut to talk about with your college player.
fn college_shut(w: &World, i: usize) -> Option<String> {
    let p = &w.people[i];
    if let Some((last, _)) = desk::contract_of(w, p.player.id) {
        return Some(format!("His deal is guaranteed through the {last} money year, and he holds you to it."));
    }
    match college_now(w, i) {
        Some(x) if x >= 1_000.0 => None,
        _ => Some("The school pays him nothing you could cut.".into()),
    }
}

/// His numbers: (what he makes, his lowest, the one he names). He can enter
/// the portal for what the market pays him, less what being here is worth
/// to him (`college_discount`); no rival's bid leaves him the going rate.
pub fn college_numbers(w: &World, i: usize) -> Option<(f64, f64, f64)> {
    let now = college_now(w, i)?;
    let id = w.people[i].player.id;
    let market = desk::market_price(w, i).or_else(|| {
        let j = w.people[i].college?;
        let s = desk::usual_deals(w, j).into_iter().find(|x| x.0 == id).map_or(0.0, |x| x.1);
        let c = desk::collective_deals(w, j).into_iter().find(|x| x.0 == id).map_or(0.0, |x| x.1);
        Some(s + c)
    })?;
    let low = (market * (1.0 - college_discount(w, i).total)).min(now);
    Some((now, low, low + OPENS * (now - low)))
}

/// How your college player takes it.
pub fn college(w: &World, i: usize, o: &Offer) -> Weighed {
    if college_shut(w, i).is_some() {
        return Weighed::No;
    }
    let Some((now, low, named)) = college_numbers(w, i) else { return Weighed::No };
    // What he makes already ("So that's a yes, 320?" once it is on his deal).
    if money(o).is_some_and(|x| x >= now - 0.5) {
        return Weighed::No;
    }
    // On his way out already, less money is no reason to stay.
    let leaving = w.people[i].cal.lean > super::super::deals::STAY_LEAN;
    if let Some(x) = money(o) {
        let x = x + cut_of(o).incentives * pro::BACK;
        if !leaving && x >= low {
            return Weighed::Yes;
        }
        if x < super::super::deals::OWN_LOWBALL * low {
            return Weighed::Lowball;
        }
    }
    if leaving || now - low < pro::NOTHING_IN_IT * now {
        return Weighed::No;
    }
    let asks = format!("he'd play for {} a year in place of the {} he makes now", money_words(named), money_words(now));
    counter(vec![asks], vec![Give::Money(named.round())])
}

/// His words for it.
pub fn college_words(w: &World, i: usize, o: &Offer) -> Vec<String> {
    if let Some(e) = college_shut(w, i) {
        return vec![e];
    }
    match college(w, i, o) {
        Weighed::Yes => vec!["He'll take less to be here.".into()],
        Weighed::Lowball => vec!["He's insulted by the number.".into()],
        Weighed::No if w.people[i].cal.lean > super::super::deals::STAY_LEAN => {
            vec!["He won't: he's thinking about leaving as it is.".into()]
        }
        Weighed::No if money(o).zip(college_now(w, i)).is_some_and(|(x, n)| x >= n - 0.5) => {
            vec!["That's no less than he makes now: nothing changes.".into()]
        }
        Weighed::No => vec!["He won't: other schools would pay him what he makes here.".into()],
        Weighed::Counter(_) | Weighed::Later(_) if money(o).is_none() => vec!["He'd take less to be here.".into()],
        Weighed::Counter(_) | Weighed::Later(_) => {
            vec!["He'd take less to be here, but not that much less.".into()]
        }
    }
}

/// What he makes a year from you, where it can be cut; why not, when the
/// deal he has shuts it.
pub fn cuttable(w: &World, id: u32) -> Result<Option<f64>, String> {
    let Some(i) = fo::index_of(w, id) else { return Ok(None) };
    if !on_mine(w, i) {
        return Ok(None);
    }
    match college_shut(w, i) {
        Some(e) => Err(e),
        None => Ok(college_now(w, i)),
    }
}

/// What his pay is and what it could be elsewhere, for a college player
/// asked to play for less: his own to answer when you raise it.
pub fn card(w: &World, i: usize) -> Option<String> {
    let id = w.people[i].player.id;
    if !on_mine(w, i) {
        return None;
    }
    let now = college_now(w, i).filter(|x| *x >= 1_000.0)?;
    let mut out = format!("The program pays you {} a year.", money_words(now));
    if let Some((last, _)) = desk::contract_of(w, id) {
        out.push_str(&format!(" That is guaranteed through the {last} money year: nobody can lower it, and it isn't yours to change in a talk."));
    } else if let Some(x) = desk::market_price(w, i) {
        out.push_str(&format!(" Players like you get about {} a year at other schools.", money_words(x)));
    } else {
        out.push_str(" No other school would start you or play you much today, so none would pay you that.");
    }
    Some(out)
}

/// Sets a cut your college player agreed to on the NIL desk: what he makes
/// a year from the next 1 July, off the school's share first (the money you
/// can hand to someone else), then the collective's. He said yes himself,
/// so nobody answers it for him, and a quiet plan for him is over.
pub fn set_college(w: &mut World, id: u32, to: f64) -> Result<String, String> {
    let i = fo::index_of(w, id).ok_or("No such player.")?;
    if !on_mine(w, i) {
        return Err("He isn't on your team.".into());
    }
    if let Some(e) = college_shut(w, i) {
        return Err(e);
    }
    let (s, c) = fo::quiet_cut::of(w, id).map(|q| q.was).or_else(|| desk::deal_now(w, id)).unwrap_or((0.0, 0.0));
    let now = s + c;
    if to < 0.0 || to >= now - 0.5 {
        return Err(format!("That isn't a pay cut: he makes {} a year.", fo::dollars(now)));
    }
    let two = ncaa::two_pots(w.today);
    let off = now - to;
    let school = (s - off).max(0.0);
    let coll = (c - (off - (s - school))).max(0.0);
    desk::put_deal(w, id, Some(school), two.then_some(coll))?;
    w.front_office.college.quiet.retain(|q| !(q.id == id && q.heard.is_none()));
    let name = w.people[i].name.clone();
    let text = format!(
        "{name} took a pay cut: {} a year from 1 July in place of {}.",
        fo::dollars(school + coll),
        fo::dollars(now)
    );
    fo::note(w, text.clone(), Some(id));
    let o = Offer { kind: DealKind::PayCut, gives: vec![Give::Money(to)], ..Offer::default() };
    agreed_cut(w, id, &o);
    Ok(text)
}

/// Makes a college player's agreed cut real.
fn sign_college(w: &mut World, i: usize, o: &Offer) -> (Vec<String>, bool) {
    if !matches!(college(w, i, o), Weighed::Yes) {
        return (college_words(w, i, o), false);
    }
    let id = w.people[i].player.id;
    match set_college(w, id, money(o).unwrap_or(0.0)) {
        Ok(t) => (vec![t], true),
        Err(e) => (vec![e], false),
    }
}

// ---------------------------------------------------------------------------

/// Makes a confirmed cut real on the deal it lowers, then what you gave him
/// for it (a start, a promise). None when nobody here is a man you pay.
pub fn make_real(w: &mut World, f: Facet, o: &Offer) -> Option<Vec<String>> {
    let (i, (mut lines, signed)) = match f {
        Facet::Agent { client: i, .. } | Facet::Pro { i } => (i, sign_pro(w, i, o)),
        Facet::Nil { i } => (i, sign_college(w, i, o)),
        _ => return None,
    };
    if !signed {
        return Some(lines);
    }
    let id = w.people[i].player.id;
    let him = Them::Player(id);
    let gives = o.gives.iter().filter(|g| !super::is_money(g)).cloned().collect::<Vec<_>>();
    let rest = Offer { gives, terms: o.terms.iter().filter(|u| !u.season).copied().collect(), ..o.clone() };
    if !rest.gives.is_empty() || !rest.terms.is_empty() {
        let a = super::super::deals::agree(w, &super::super::talk::DEALS, him, &rest);
        lines.extend(a.done);
        w.folk.live.persona.agreed.retain(|x| !(x.with == him && x.offer == rest));
    }
    w.folk.live.persona.agreed.retain(|x| !(x.with == him && x.day == w.today && x.offer.kind == DealKind::PayCut));
    agreed_cut(w, id, o);
    Some(lines)
}

/// The confirm card's line: what he makes now, what he'd make, and what your
/// cap gets back from a pro.
pub fn confirm_words(w: &World, f: Facet, o: &Offer) -> Option<String> {
    let who = match f {
        Facet::Agent { client: i, .. } | Facet::Pro { i } => Whose::Pro(i),
        Facet::Nil { i } => Whose::College(i),
        _ => return None,
    };
    let (Whose::Pro(i) | Whose::College(i) | Whose::Coach(i)) = who;
    let (now, x) = (pay_now(w, who)?, money(o)?);
    let rest = said(o, who);
    let extra = rest.split_once(", with ").map_or(String::new(), |x| format!(", with {}", x.1));
    Some(format!("Cut {}'s pay from {} to {} {}{extra}", w.people[i].name, money_words(now), money_words(x), when(who)))
}

/// A coach's cut put without a number: the least he'd take to keep his job,
/// for him to name; None when he'd take none (`Leverage::floor`).
pub fn coach_floor(w: &World, c: usize) -> Option<f64> {
    if staffing::my_junior(w, c) && staff_deals::of(w, c).is_none() {
        return None;
    }
    let s = staff_deals::of(w, c)?.salary;
    super::super::talk::leverage::read(w, None, Them::Coach(c))?.floor(w, s)
}
