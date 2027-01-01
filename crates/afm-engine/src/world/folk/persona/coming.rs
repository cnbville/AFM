//! People coming to you (lane N1, sections 1 and 6, question 12): who
//! wants a word today and why, read from the world. A player wants to talk
//! snaps, a pro asks out, a family crisis, a parent about playing time, an
//! agent with another club's deadline, a recruit with a rival's offer (once
//! his recruiting is open, urgent when his decision is near and the race
//! close, as his family's calls: `reach::urgent`). The urgent ones stop
//! Continue (the game's side, lane N4 and the screens); the rest wait in
//! the inbox. Ignored, he remembers (`Treated::Ignored`) and it costs a
//! little: a player's mood, anyone's trust.
//!
//! Reading changes nothing. Each office hour `day` keeps the book of who
//! asked (`Memory::asked`): an urgent ask becomes a meeting that waits for
//! you (a one-on-one in your office, his call, his agent's call), unless
//! one with him is already set, so Continue holds for it as for any
//! meeting; handed to your staff, or left to the night's sweep, he takes
//! it as being left waiting (`handed`). An ask that isn't urgent and that
//! you can answer with a talk from the list (your man's snaps or contract,
//! a call back to his family about his playing time or to a recruit with a
//! rival's offer) costs the same once it has waited a week with no talk.
//!
//! A player never comes about his pay himself (`own_pay`): his agent, or
//! his family while he is in school, takes it to the people who run the
//! money, and it reaches you as their report. It stays on your list until
//! you talk it out or tell them not now (`pay_not_now`): nobody settles it
//! or drops it for you.
//! Every size here is Claude's (proposed, not confirmed).

use super::Them;
use super::makeup;
use super::memory::Treated;
use super::own_pay;
use crate::calendar::Date;
use crate::same::Same;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::claims::{self, Kind as Pk};
use crate::world::folk::leave_it::{self, Leave};
use crate::world::folk::reach;
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::folk::talk_worth;
use crate::world::folk::talks::{self, Subject, Topic};
use crate::world::pro::asks;

/// Why he comes to you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Come {
    /// He lost his job or is buried, and he wants to talk about it.
    Snaps,
    /// A pro wants out: a trade.
    TradeRequest,
    /// More money for one of your players, asked for by whoever speaks for
    /// him (`own_pay::speaker`).
    Pay,
    /// The portal is on his mind and he asked to see you.
    Future,
    /// He thinks of sitting out the bowl (`bowl_talk`).
    Bowl,
    /// A death or a sick parent at home.
    FamilyCrisis,
    /// His parent, about playing time.
    ParentTime,
    /// An agent with another club's offer on its last days.
    AgentDeadline,
    /// A recruit with an offer from a school he likes more than yours.
    RivalOffer,
}

/// One person who wants a word.
#[derive(Clone, Debug, PartialEq)]
pub struct Approach {
    pub who: Them,
    pub why: Come,
    /// The man it is about: the player himself, his family's son, an
    /// agent's client.
    pub about: u32,
    /// It stops Continue.
    pub urgent: bool,
    /// What it's about, in words for your screen.
    pub words: String,
}

/// The days left on an agent's deadline that make it urgent.
pub const DEADLINE_DAYS: i32 = 3;

/// The mood under which a player who lost his job comes to you.
pub const SNAPS_MOOD: f32 = -0.15;

/// What reaches an assistant: a man he coaches about his snaps or trouble at
/// home, and a recruit at a spot he coaches. Contracts, trades, leaving and
/// a family's complaint go to the head coach.
fn brought_to_assistant(w: &World, a: &Approach) -> bool {
    matches!(a.why, Come::Snaps | Come::FamilyCrisis | Come::RivalOffer) && w.may_plan(a.about)
}

/// Who wants a word today.
pub fn comes(w: &World) -> Vec<Approach> {
    let mut out = Vec::new();
    let Some(team) = Team::seat(w) else { return out };
    for sheet in claims::roster(w, team) {
        let Some(id) = sheet.about else { continue };
        let Some(i) = crate::world::folk::person(w, id) else { continue };
        let p = &w.people[i];
        let name = p.name.clone();
        let m = makeup::makeup(w, Them::Player(id));
        for pt in &sheet.points {
            match pt.kind {
                Pk::LostJob | Pk::Buried if p.mood <= SNAPS_MOOD && m.ambition >= 11.0 => {
                    out.push(Approach {
                        who: Them::Player(id),
                        why: Come::Snaps,
                        about: id,
                        urgent: false,
                        words: format!("{name} wants to talk about his snaps."),
                    });
                }
                // Until you answer him, or a while after you told him no.
                Pk::WantsOut
                    if pt.is("trade", "yes") && p.pro.as_ref().is_none_or(|c| asks::wants_answer(c, w.today)) =>
                {
                    let why = p.pro.as_ref().and_then(|c| c.open_ask()).map(|a| a.why.words());
                    // Over his pay his agent asks; for any other reason he
                    // comes himself.
                    let over_pay =
                        p.pro.as_ref().and_then(|c| c.open_ask()).is_some_and(|a| a.why == asks::Reason::Pay);
                    let who =
                        if over_pay && own_pay::can_ask(w, i) { own_pay::speaker(w, i) } else { Them::Player(id) };
                    out.push(Approach {
                        who,
                        why: Come::TradeRequest,
                        about: id,
                        urgent: true,
                        words: match why {
                            Some(why) => format!("{name} wants to be traded: {why}."),
                            None => format!("{name} wants to be traded."),
                        },
                    })
                }
                // His people ask when he is well under what players like him
                // get and cares about it, or it is what sours him.
                Pk::Pay if pt.is("gap", "big") && (m.greed >= 12.0 || sour_on_pay(w, i)) && own_pay::can_ask(w, i) => {
                    out.push(Approach {
                        who: own_pay::speaker(w, i),
                        why: Come::Pay,
                        about: id,
                        urgent: false,
                        words: own_pay::report(w, i, pt.get("mate")),
                    })
                }
                Pk::Portal if pt.is("asked", "yes") => out.push(Approach {
                    who: Them::Player(id),
                    why: Come::Future,
                    about: id,
                    urgent: true,
                    words: format!("{name} asked to see you about his future."),
                }),
                Pk::Death | Pk::SickParent if !pt.known && p.trust >= 0.4 => out.push(Approach {
                    who: Them::Player(id),
                    why: Come::FamilyCrisis,
                    about: id,
                    urgent: true,
                    words: format!("{name} needs a word. Something at home."),
                }),
                _ => {}
            }
        }
        // His parent calls about playing time when the family weighs it
        // most and he isn't playing.
        let f = &p.family;
        let wants_time = f.decider_wants.playing_time >= 0.3;
        let not_playing =
            matches!(p.last_role, Some(crate::player::PlayingTime::Backup | crate::player::PlayingTime::Redshirt));
        let loud = matches!(f.parent_style, crate::world::background::ParentStyle::LoudAtGames);
        if wants_time && not_playing && (loud || p.mood <= SNAPS_MOOD) && !matches!(p.stage, crate::world::Stage::Pro) {
            out.push(Approach {
                who: Them::Kin(id, 0),
                why: Come::ParentTime,
                about: id,
                urgent: false,
                words: format!("{name}'s family wants to talk about his playing time."),
            });
        }
    }
    // Men headed for the draft who think of sitting out the bowl.
    let bowl = crate::world::bowl_talk::game_name(w);
    for id in crate::world::bowl_talk::asking(w) {
        let Some(i) = crate::world::folk::person(w, id) else { continue };
        out.push(Approach {
            who: Them::Player(id),
            why: Come::Bowl,
            about: id,
            urgent: true,
            words: format!(
                "{} is thinking about sitting out the {bowl} and wants to talk to you first.",
                w.people[i].name
            ),
        });
    }
    // Agents with another club's offer on a man you want.
    for pd in &w.market.pending {
        let Some(p) = w.people.get(pd.person) else { continue };
        let Some(a) = p.pro.as_ref().and_then(|c| c.agent) else { continue };
        let ours = matches!(team, Team::Nfl(t) if pd.offer.team != t && p.pro.as_ref().and_then(|c| c.teams.last().copied()) == Some(t));
        let left = w.today.days_to(pd.until);
        if ours && (0..=DEADLINE_DAYS).contains(&left) {
            out.push(Approach {
                who: Them::Agent(a),
                why: Come::AgentDeadline,
                about: p.player.id,
                urgent: true,
                words: format!(
                    "{}'s agent has an offer from {} and needs your answer by {}.",
                    p.name,
                    w.nfl_team_name(pd.offer.team),
                    claims::words::date_words(pd.until)
                ),
            });
        }
    }
    // Recruits with a rival's offer they like more than yours: once his
    // recruiting is open (June 15 after his sophomore year), urgent when
    // his decision is near and the race is close, as his family's calls
    // (`reach::calls_open`, `reach::urgent`; Cain, 2026-12-05).
    if let Team::College(prog) = team {
        let rows = w.people_where(|r| {
            r.stage == crate::world::Stage::HighSchool
                && r.has(crate::world::scan::Row::HAS_OFFERS)
                && r.commit == crate::world::scan::Row::NONE
        });
        for (i, p) in rows {
            if !matches!(p.stage, crate::world::Stage::HighSchool)
                || !p.cal.offers.contains(&prog)
                || p.cal.commit.is_some()
                || p.cal.signed.is_some()
                || !reach::calls_open(p.class_of, w.today)
            {
                continue;
            }
            let mine = crate::world::folk::case::pull(p, prog);
            let Some((rival, best)) = p
                .cal
                .offers
                .iter()
                .filter(|&&j| j != prog)
                .map(|&j| (j, crate::world::folk::case::pull(p, j)))
                .max_by(|a, b| a.1.same_cmp(&b.1))
            else {
                continue;
            };
            // He calls when a rival's case is clearly ahead and he still
            // wants you in it.
            if best > mine + 0.03 && mine > 0.0 {
                let urgent = reach::urgent(w, i, prog);
                let soon = if urgent { ", and he's close to a decision" } else { "" };
                out.push(Approach {
                    who: Them::Player(p.player.id),
                    why: Come::RivalOffer,
                    about: p.player.id,
                    urgent,
                    words: format!(
                        "{} says {} is pushing hard{soon}. Can you match it?",
                        p.name,
                        w.program_name(rival)
                    ),
                });
            }
        }
    }
    if Team::run(w).is_none() {
        out.retain(|a| brought_to_assistant(w, a));
    }
    // A trade request over his deal is the same ask, pressed harder.
    let pressed: Vec<u32> = out.iter().filter(|a| a.why == Come::TradeRequest).map(|a| a.about).collect();
    out.retain(|a| a.why != Come::Pay || !pressed.contains(&a.about));
    // One approach a man: the urgent one first. An agent asks for each of
    // his clients, and a family's word on money is its own.
    out.sort_by_key(|a| !a.urgent);
    let mut seen = Vec::new();
    out.retain(|a| {
        let k = (makeup::key(a.who), a.about, a.why == Come::Pay);
        if seen.contains(&k) {
            false
        } else {
            seen.push(k);
            true
        }
    });
    out
}

/// Whether his pay is what sours him.
fn sour_on_pay(w: &World, i: usize) -> bool {
    use crate::world::people::Why;
    let p = &w.people[i];
    p.mood <= SNAPS_MOOD && Why::from_u8(p.mood_why) == Why::Money
}

/// You let an approach go: he remembers it, and it costs a little trust
/// (and a player's mood). Asked through his agent or his family about his
/// pay, it is still the player you left waiting.
pub fn ignored(w: &mut World, a: &Approach) {
    // In your first month nobody holds it against you (`calm::waits`).
    if crate::world::folk::calm::waits(w) {
        return;
    }
    let who = match a.why {
        Come::Pay | Come::TradeRequest => Them::Player(a.about),
        _ => a.who,
    };
    super::stores::treat(w, who, Treated::Ignored);
    let m = makeup::makeup(w, who);
    let cost = (0.02 + 0.02 * super::makeup::Makeup::z(m.ego).max(0.0) + if a.urgent { 0.02 } else { 0.0 }) as f32;
    super::stores::nudge_trust(w, who, -cost);
    if let Them::Player(id) = who {
        crate::world::folk::talks::mood_event(w, id, crate::world::folk::talks::Reason::Talk, -cost);
    }
}

// ---------------------------------------------------------------------------
// The book of who asked.

/// Days after you talked it through before he asks again, if it still
/// stands (proposed, not confirmed).
pub const AGAIN_HEARD: i32 = 30;

/// Days after you let it go before he asks again, if it still stands
/// (proposed, not confirmed).
pub const AGAIN_LEFT: i32 = 7;

/// Days back a meeting with him you held counts as his word with you on
/// an urgent ask that comes up now (the portal talk he asked for stands
/// until he decides the day after; proposed, not confirmed).
pub const HEARD_DAYS: i32 = 3;

/// Days an ask that isn't urgent waits in your inbox, with no talk with
/// him, before his position coach sits down with him, or, with nobody who
/// looks after him or an ask only you can answer, he takes it as being left
/// waiting (proposed, not confirmed).
pub const WAIT_DAYS: i32 = 7;

/// One ask in the book (`Memory::asked`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Asked {
    pub who: Them,
    pub why: Come,
    pub about: u32,
    pub urgent: bool,
    /// The day he asked.
    pub since: Date,
    /// The meeting that holds Continue for it, 0 for none.
    pub scene: u32,
    /// The day it was settled and whether you heard him yourself (else you
    /// left him waiting): he asks again only after `AGAIN_HEARD` or
    /// `AGAIN_LEFT` days.
    pub done: Option<(Date, bool)>,
    /// The last day leaving it unanswered cost you, for an ask that stays
    /// on your list all the same (his pay).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Date>,
}

impl Asked {
    fn approach(&self) -> Approach {
        Approach { who: self.who, why: self.why, about: self.about, urgent: self.urgent, words: String::new() }
    }
    fn is(&self, a: &Approach) -> bool {
        self.who == a.who && self.why == a.why && self.about == a.about
    }
}

/// The scene kinds that answer an ask: a one-on-one with your own man, a
/// recruit's call or visit, his agent's call.
fn answers(a: &Approach, s: &Scene) -> bool {
    if s.a != a.about as u64 {
        return false;
    }
    match a.why {
        Come::RivalOffer => s.kind.is_pitch(),
        Come::AgentDeadline => s.kind == Kind::Negotiation,
        Come::Pay => s.kind == Kind::Negotiation || s.kind == Kind::ParentCall && talks::pay_call(s),
        Come::TradeRequest => s.kind == Kind::Negotiation || s.kind == Kind::OneOnOne && !talks::is_check_in(s),
        Come::ParentTime => s.kind == Kind::Parents || s.kind == Kind::ParentCall && !talks::pay_call(s),
        _ => s.kind == Kind::OneOnOne && !talks::is_check_in(s),
    }
}

/// The meeting with him already open (set or under way) that answers it.
fn open_with(w: &World, a: &Approach) -> Option<u32> {
    w.folk.scenes.iter().find(|s| !s.done && answers(a, s)).map(|s| s.id)
}

/// A meeting that answers it, held by you, since `since`.
fn held_since(w: &World, a: &Approach, since: Date) -> bool {
    w.folk
        .scenes
        .iter()
        .any(|s| s.done && s.handed.is_none() && answers(a, s) && s.born.map_or(s.date, |b| b.date) >= since)
}

/// Whether he has had his word with you since he asked: a meeting that
/// answers it held by you, or (your own player) any talk with you.
fn heard_since(w: &World, a: &Approach, since: Date) -> bool {
    if a.why == Come::Pay {
        // Terms you put to his agent from the desk are your word on it; a
        // talk with the player about anything else isn't.
        return held_since(w, a, since)
            || w.front_office.nfl.talk(a.about).is_some_and(|t| t.lines.iter().any(|l| l.ours && l.date >= since));
    }
    held_since(w, a, since)
        || (matches!(a.who, Them::Player(_)) && w.folk.bonds.talked.get(&a.about).is_some_and(|&d| d >= since))
}

/// An ask that isn't urgent which you answer with a talk you can open
/// from the list: your own man's snaps or contract, a call back to his
/// family about his playing time (`call_family`), a call back to a recruit
/// with a rival's offer, on a day the contact rules let you call or write
/// to him (`reach::call_rule`, `reach::message_rule`: under an NCAA case's
/// ban on calls a message answers him, and a day nothing is allowed waits
/// with no cost).
fn answerable(w: &World, b: &Asked) -> bool {
    match (b.who, b.why) {
        (Them::Player(_), Come::Snaps) | (Them::Kin(..), Come::ParentTime) | (_, Come::Pay) => true,
        (Them::Player(_), Come::RivalOffer) => {
            reach::call_rule(w, b.about).is_ok() || reach::message_rule(w, b.about).is_ok()
        }
        _ => false,
    }
}

/// The meeting already open (set or under way) that answers an ask: the
/// Inbox card's "Take it now" for any ask, his family's call that rang
/// today included.
pub fn open_meeting(w: &World, a: &Approach) -> Option<u32> {
    open_with(w, a)
}

/// You call his family back from the list, about his playing time or about
/// his money: a call on your calendar today, opened on its page (`talks`'s
/// parent call, its opening said as your call back). A call with them
/// already open about it is the same call.
pub fn call_family(w: &mut World, id: u32, about_pay: bool) -> Result<u32, String> {
    let why = if about_pay { Come::Pay } else { Come::ParentTime };
    let a = comes(w)
        .into_iter()
        .find(|a| a.why == why && a.about == id && matches!(a.who, Them::Kin(..)))
        .ok_or("His family isn't waiting on a call from you.")?;
    if let Some(sid) = open_with(w, &a) {
        return Ok(sid);
    }
    let i = crate::world::folk::person(w, id).ok_or("No such player.")?;
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::ParentCall, w.today, format!("You call {name}'s family back"));
    s.a = id as u64;
    s.c = if about_pay { talks::PARENT_PAY_BACK } else { talks::PARENT_CALL_BACK };
    s.stops = false;
    s.place = "On the phone".into();
    Ok(scene::add(w, s))
}

/// You tell whoever asked for more money for him that it's not now. It
/// changes nothing about his deal and it isn't leaving them waiting: you
/// gave an answer, and they may ask again once `AGAIN_HEARD` days have
/// passed and it still stands.
pub fn pay_not_now(w: &mut World, id: u32) -> Result<String, String> {
    let a = comes(w)
        .into_iter()
        .find(|a| a.why == Come::Pay && a.about == id)
        .ok_or("Nobody is asking about his money.")?;
    let today = w.today;
    let book = &mut w.folk.live.persona.asked;
    match book.iter_mut().find(|b| b.is(&a)) {
        Some(b) => b.done = Some((today, true)),
        None => book.push(Asked {
            who: a.who,
            why: a.why,
            about: a.about,
            urgent: false,
            since: today,
            scene: 0,
            done: Some((today, true)),
            left: None,
        }),
    }
    let name = crate::world::folk::person(w, id).map_or_else(String::new, |i| w.people[i].name.clone());
    let to = match a.who {
        Them::Agent(_) => format!("{name}'s agent"),
        Them::Kin(..) => format!("{name}'s family"),
        _ => name,
    };
    Ok(format!("You told {to} not now. His deal stays as it is. They can ask again in a month."))
}

/// The meeting an urgent ask becomes: in your office after practice for
/// your own man, his call for a recruit, his agent's call. None where no
/// talk can hold it.
fn file(w: &mut World, a: &Approach) -> Option<u32> {
    let team = Team::seat(w)?;
    let i = crate::world::folk::person(w, a.about)?;
    let name = w.people[i].name.clone();
    let first = name.split_whitespace().next().unwrap_or(&name).to_string();
    let today = w.today;
    let mut s = match (a.who, a.why) {
        (Them::Player(_), Come::RivalOffer) => {
            let Team::College(prog) = team else { return None };
            let mut s = Scene::new(Kind::RecruitCall, today, format!("{name} calls"));
            s.place = format!("On the phone with {first}");
            s.b = prog as u64;
            s
        }
        (Them::Agent(ag), Come::AgentDeadline | Come::TradeRequest) => {
            crate::world::front_office::nfl::negotiable(w, i)?;
            let agent = w.market.agents.get(ag).map_or_else(|| "His agent".to_string(), |x| x.name.clone());
            let mut s = Scene::new(Kind::Negotiation, today, format!("{agent} calls about {name}"));
            s.place = "On the phone".into();
            s.b = super::negotiate::AGENT;
            s.c = ag as i64;
            s
        }
        (Them::Player(_), why) => {
            if !team.roster(w).contains(&i) {
                return None;
            }
            let (title, subject) = match why {
                Come::TradeRequest => (format!("{name} wants to be traded"), Subject::Future),
                Come::Future => (format!("{name} wants to talk about his future"), Subject::Future),
                Come::Bowl => (
                    format!("{name} wants to talk about the {}", crate::world::bowl_talk::game_name(w)),
                    Subject::Future,
                ),
                Come::FamilyCrisis => (format!("{name} needs a word: something at home"), Subject::Life),
                _ => (format!("{name} wants to talk about his snaps"), Subject::Role),
            };
            let mut s = Scene::new(Kind::OneOnOne, today, title);
            s.b = Topic::Subject(subject).code();
            s.place = match team {
                Team::High(_) => "The coaches' office, after school".into(),
                Team::Nfl(_) | Team::Other(_) => "Your office at the facility".into(),
                Team::College(_) => "Your office in the football building".into(),
            };
            s
        }
        _ => return None,
    };
    s.a = a.about as u64;
    s.stops = true;
    s.his_ask = true;
    s.who = vec![Who::Player(a.about)];
    Some(scene::add(w, s))
}

/// Each office hour at your seat: the book of who asked kept with the
/// world. A new urgent ask becomes a meeting that waits for you, or is held
/// by the one with him already set; an ask he has had his word on, or that
/// you let go, comes back only once its days have passed and it still
/// stands; an answerable one left a week with no talk costs as being left
/// waiting.
pub(crate) fn day(w: &mut World) {
    let list = comes(w);
    let today = w.today;
    let mut book = std::mem::take(&mut w.folk.live.persona.asked);
    // What he came about no longer stands.
    book.retain(|b| list.iter().any(|a| b.is(a)));
    for b in book.iter_mut().filter(|b| b.done.is_none()) {
        let a = b.approach();
        if b.scene != 0 {
            // Its meeting ended: held by you, or handed on (`handed` paid).
            match w.folk.scenes.iter().find(|s| s.id == b.scene) {
                Some(s) if s.done => b.done = Some((today, s.handed.is_none() || s.with_staff)),
                Some(_) => {}
                None => b.done = Some((today, true)),
            }
        } else if heard_since(w, &a, b.since) {
            b.done = Some((today, true));
        }
    }
    book.retain(|b| match b.done {
        Some((d, heard)) => d.days_to(today) < if heard { AGAIN_HEARD } else { AGAIN_LEFT },
        None => true,
    });
    let mut left = Vec::new();
    let mut his = Vec::new();
    // A week of waiting counts from the end of a calm first month.
    let from = crate::world::folk::calm::counts_from(w);
    for b in book.iter_mut() {
        let since = from.map_or(b.since, |f| b.since.max(f));
        if b.done.is_none() && b.scene == 0 && !b.urgent && answerable(w, b) && since.days_to(today) >= WAIT_DAYS {
            // His pay stays on your list: only you answer it. Left again,
            // it costs again as often as a man who asks anew would.
            if b.why == Come::Pay {
                if b.left.is_none_or(|d| d.days_to(today) >= WAIT_DAYS + AGAIN_LEFT) {
                    b.left = Some(today);
                    left.push(b.approach());
                }
                continue;
            }
            let a = b.approach();
            // His position coach looks after him, and it is something he can
            // answer: he sits down with him (delegation step 2).
            if let Some(how) = coach_has_it(w, &a) {
                b.done = Some((today, true));
                his.push((a.about, how));
                continue;
            }
            b.done = Some((today, false));
            left.push(a);
        }
    }
    // Asks new today, and ones that turned urgent with no meeting yet.
    let mut fresh = Vec::new();
    let mut theirs = Vec::new();
    for a in &list {
        match book.iter_mut().find(|b| b.is(a)) {
            Some(b) => {
                if a.urgent && b.done.is_none() && b.scene == 0 {
                    b.urgent = true;
                    fresh.push(a.clone());
                }
            }
            None => {
                book.push(Asked {
                    who: a.who,
                    why: a.why,
                    about: a.about,
                    urgent: a.urgent,
                    since: today,
                    scene: 0,
                    done: None,
                    left: None,
                });
                if a.urgent {
                    fresh.push(a.clone());
                } else if crate::world::folk::calm::takes(w, a) {
                    theirs.push(a.clone());
                }
            }
        }
    }
    w.folk.live.persona.asked = book;
    for a in &left {
        ignored(w, a);
    }
    for (id, how) in his {
        leave_it::carry(w, &[id], how);
    }
    // In your calm first month your staff answers what can wait (`calm`).
    for a in &theirs {
        if open_with(w, a).is_some() {
            continue;
        }
        let Some(id) = crate::world::folk::calm::answers(w, a) else { continue };
        // Money comes back to you one man at a time, over the month after.
        let back = today.add((a.about % crate::world::folk::calm::MONTH as u32) as i32);
        if let Some(b) = w.folk.live.persona.asked.iter_mut().find(|b| b.is(a)) {
            if id == 0 { b.done = Some((back, true)) } else { b.scene = id }
        }
    }
    for a in &fresh {
        // A meeting with him you held in the last days (the portal talk he
        // asked for, the day before he decides) is his word with you
        // already.
        let heard = held_since(w, a, today.add(-HEARD_DAYS));
        let open = open_with(w, a);
        let id = if heard && open.is_none() { None } else { open.or_else(|| file(w, a)) };
        if let Some(b) = w.folk.live.persona.asked.iter_mut().find(|b| b.is(a)) {
            match id {
                Some(id) => b.scene = id,
                None if heard => b.done = Some((today, true)),
                None => {}
            }
        }
    }
}

/// Whether his position coach takes the ask once it waited a week, so the
/// wait costs you nothing.
pub fn his_coach_takes(w: &World, a: &Approach) -> bool {
    coach_has_it(w, a).is_some()
}

/// How his position coach takes an ask of your own man (or his family) that
/// waited a week: None when it is yours to answer (`talk_worth::wants_you`)
/// or nobody on your staff looks after him.
fn coach_has_it(w: &World, a: &Approach) -> Option<Leave> {
    let how = match a.why {
        Come::ParentTime => Leave::Family,
        Come::Snaps | Come::Bowl => Leave::Asked,
        _ => return None,
    };
    let i = crate::world::folk::person(w, a.about)?;
    (!talk_worth::wants_you(w, a) && talk_worth::looked_after(w, i)).then_some(how)
}

/// The open meeting that holds an ask, for the Inbox's card.
pub fn meeting(w: &World, a: &Approach) -> Option<u32> {
    w.folk
        .live
        .persona
        .asked
        .iter()
        .find(|b| b.is(a) && b.done.is_none() && b.scene != 0)
        .map(|b| b.scene)
        .filter(|id| w.folk.scenes.iter().any(|s| s.id == *id && !s.done))
}

/// Where an ask stands with you today, for the list of who asks for you
/// (screen gaps 12-22, gap 8: every urgent row said "Continue holds for
/// it" while Continue held for three of nineteen). Read from the book of
/// who asked (`Memory::asked`) and the meeting it holds, never from the
/// ask alone: an ask stays urgent in `comes` as long as what he came about
/// stands (a portal talk until the day he decides), long after you heard
/// him or your staff took it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    /// A meeting that stops you has rung: Continue holds for it.
    Now(u32),
    /// A meeting is set for it, at a later hour or day; `stops` when it
    /// will hold Continue on its hour.
    Set { scene: u32, date: Date, minute: Option<u16>, stops: bool },
    /// Urgent, and no meeting yet: your office sets one at its next hour
    /// (`day`), if a talk can hold it.
    Pending,
    /// It waits on you with no meeting: an answer from this list, a call
    /// back, or a week before his coach takes it or he takes it as being
    /// left waiting.
    Waits,
    /// You've had your word with him on it since he asked; what he came
    /// about still stands (he hasn't decided). Off the list until he asks
    /// again (`AGAIN_HEARD`).
    Heard,
    /// It went to your staff or waited too long: he was left waiting. Off
    /// the list until he asks again (`AGAIN_LEFT`).
    Left,
}

impl Wait {
    /// Whether it still waits on you: it belongs on the list.
    pub fn open(self) -> bool {
        !matches!(self, Wait::Heard | Wait::Left)
    }
}

/// Where an ask stands with you today ([`Wait`]).
pub fn wait(w: &World, a: &Approach) -> Wait {
    let book = w.folk.live.persona.asked.iter().find(|b| b.is(a));
    if let Some(b) = book {
        if let Some((_, heard)) = b.done {
            return if heard { Wait::Heard } else { Wait::Left };
        }
        if b.scene != 0 {
            return match w.folk.scenes.iter().find(|s| s.id == b.scene) {
                Some(s) if s.done => {
                    if s.handed.is_none() {
                        Wait::Heard
                    } else {
                        Wait::Left
                    }
                }
                Some(s) => set_wait(w, s),
                None => Wait::Heard,
            };
        }
    }
    // A meeting with him already open answers it (his family's call that
    // rang today, a call back you set).
    if let Some(s) = open_with(w, a).and_then(|id| w.folk.scenes.iter().find(|s| s.id == id)) {
        return set_wait(w, s);
    }
    if a.urgent { Wait::Pending } else { Wait::Waits }
}

/// An open meeting's wait: rung and stopping you, or set ahead.
fn set_wait(w: &World, s: &Scene) -> Wait {
    if s.stops && scene::waiting(w).iter().any(|x| x.id == s.id) {
        Wait::Now(s.id)
    } else {
        Wait::Set { scene: s.id, date: s.date, minute: s.minute, stops: s.stops }
    }
}

/// Who still waits on you today: `comes`, less the asks you've heard or
/// left (they come back when they ask again). The Inbox's list and count.
pub fn waiting(w: &World) -> Vec<(Approach, Wait)> {
    // What your staff has in your calm first month doesn't wait on you.
    let staffs = |k: &Wait| match *k {
        Wait::Set { scene, .. } => w.folk.scenes.iter().any(|s| s.id == scene && s.with_staff),
        _ => false,
    };
    comes(w)
        .into_iter()
        .map(|a| {
            let k = wait(w, &a);
            (a, k)
        })
        .filter(|(_, k)| k.open() && !staffs(k))
        .collect()
}

/// Who he is, as your staff knows him, for the list of who asks for you
/// and its letters (screen gaps 12-22, gap 8: each ask was a name and one
/// sentence). Your own man: "Junior linebacker, a starter last season" (his
/// year, his spot, his role). A recruit: "Five-star edge, a senior at
/// Lincoln High, committed to you" (his public stars, his spot, his year
/// and school, his word). Public and your own records only, never a hidden
/// rating.
pub fn him_words(w: &World, i: usize) -> String {
    let p = &w.people[i];
    let spot = claims::words::spot(p.player.position);
    let year = crate::world::folk::facts::class_words(w, i);
    match p.stage {
        crate::world::Stage::HighSchool | crate::world::Stage::PrepSchool => {
            let stars = reach::star_words(p.stars).map_or_else(|| "Unrated".to_string(), crate::text::upper_first);
            let mine = Team::seat(w).and_then(|t| match t {
                Team::College(j) => Some(j),
                _ => None,
            });
            let word = match p.cal.commit {
                Some(c) if Some(c.0) == mine => ", committed to you".to_string(),
                Some(c) => format!(", committed to {}", w.program_name(c.0)),
                None => ", uncommitted".to_string(),
            };
            format!("{stars} {spot}, a {year} at {}{word}", w.school_name(p.hs))
        }
        _ => {
            let role = crate::world::folk::facts::role_words(p.last_role);
            let role = if role == "new" { "new here".to_string() } else { format!("{role} last season") };
            format!("{} {spot}, {role}", crate::text::upper_first(&year))
        }
    }
}

/// Your staff's read of where he stands, in one line for a letter: on
/// staying, for your own man who asked to see you about his future
/// (`stay_seen`), with the reason he gave and what would keep him.
pub fn stay_words(w: &World, i: usize) -> Option<String> {
    let st = crate::world::stay_seen::Seer::new(w).read(w, i)?;
    let mut out = format!("Your staff's read: {} ({}).", crate::text::lower(st.word), crate::text::lower(st.sure));
    if let Some(t) = st.told {
        out.push_str(&format!(" He says: {}.", crate::text::lower_first(t)));
    }
    if let Some(k) = st.keep.first() {
        out.push_str(&format!(" What would keep him: {}.", crate::text::lower(k)));
    }
    Some(out)
}

/// You answered his trade request from the screens: the meeting he asked
/// for, if you hadn't opened it, has nothing left to settle.
pub(crate) fn trade_answered(w: &mut World, id: u32, words: &str) {
    // Asked by him or, over his pay, by his agent.
    let asked = w.folk.live.persona.asked.iter().find(|b| b.why == Come::TradeRequest && b.about == id);
    let Some(sid) = asked.map(Asked::approach).and_then(|a| meeting(w, &a)) else { return };
    if w.folk.scenes.iter().any(|s| s.id == sid && !s.opened) {
        scene::leave(w, sid, |_, s| s.outcome.push(words.to_string()));
    }
}

/// Whether a meeting holds an ask only you can answer: handed on, it costs
/// his trust (the cost line of the open-decisions list and the hand-off
/// sheet).
pub fn holds_ask(w: &World, scene: u32) -> bool {
    scene != 0
        && w.folk
            .live
            .persona
            .asked
            .iter()
            .any(|b| b.scene == scene && b.done.is_none() && talk_worth::wants_you(w, &b.approach()))
}

/// A meeting that held someone's ask was handed to your staff, by you or
/// by the night's sweep. Something his coach can answer, his coach has
/// answered: what it was worth is the coach's (`talks::hand`). Something
/// only you can answer (`talk_worth::wants_you`), he takes as being left
/// waiting (`ignored`), once.
pub(crate) fn handed(w: &mut World, s: &mut Scene) {
    let today = w.today;
    let Some(b) = w.folk.live.persona.asked.iter_mut().find(|b| b.scene == s.id && b.done.is_none()) else {
        return;
    };
    // The man your staff had it for in your calm first month has his
    // answer; anyone else was left waiting.
    b.done = Some((today, s.with_staff));
    let a = b.approach();
    if !talk_worth::wants_you(w, &a) {
        if let Some(b) = w.folk.live.persona.asked.iter_mut().find(|b| b.scene == s.id) {
            b.done = Some((today, true));
        }
        return;
    }
    ignored(w, &a);
    if crate::world::folk::calm::waits(w) {
        return;
    }
    s.outcome.push("He wanted to hear it from you. He'll remember it.".into());
}
