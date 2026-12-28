//! What an agent and another club's GM hold on a negotiation call (leverage
//! lane LV6, `docs/design/leverage.md`, "Agents and GMs"), read from the
//! numbers the desk already deals by, so his card says what his answers do:
//!
//! - **An agent**, or a pro who handles his own deal (read as his own
//!   agent): where the market's pay ladder puts his client and his number
//!   against what the market really pays him (`market::market_apy`, the
//!   number `nfl::judge` and `propose` price him by); the other clubs that
//!   would bid (`market::make_offer`, counted as his claim of other
//!   interest and his read before the market count them) and an offer on
//!   the table; your depth at his spot, the franchise tag (`nfl::tag_bar`,
//!   the tag button's own rules) or your tender, your cap against his
//!   number in year one (`nfl::year_one`, as your cap manager reads it);
//!   the market's clock; what his client wants besides money, read the way
//!   his number reads it (`nfl::want_fit`).
//! - **Another club's GM**: the man the call is about against the AI's own
//!   trade rule (`trade::moves`) or his club's need at the man's spot
//!   (`career::need`, at the bars his offers and his own words use), the
//!   other buyers and sellers around the league, your need, his cap room
//!   (`knows::room_share`), what your clubs' past trades left between you
//!   (`deals::margin`'s parts) and the trade deadline.
//!
//! The words are his, in the second person: "he" is the coach, the client
//! goes by his name (or "you" on his own deal), and no dollar figure or
//! hidden value. Nothing in the world changes: only the card, his stance
//! and a fair challenge read it. Every size is Claude's (proposed, not
//! confirmed).

use super::super::Them;
use super::super::ear::{Hit, How, Item};
use super::super::makeup::Makeup;
use super::super::talk::leverage::{CASE_BAR, Decides, Factor, Frame, HAND_BAR, Hand, Leverage, Part, push, sum};
use super::super::wants::WantKind;
use super::trade::{self, Move};
use super::{Facet, facet, gm_club, knows};
use crate::calendar::text::date_words;
use crate::positions::Position;
use crate::same::Same;
use crate::world::World;
use crate::world::folk::claims::rooms::{self, Want};
use crate::world::folk::claims::words::spot;
use crate::world::folk::scene::Scene;
use crate::world::front_office::nfl::{self, TagBar, TalkKind};
use crate::world::front_office::{self as fo, deals};
use crate::world::pro::{self, handshake, market, office::Mode};

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed (the spec's "Sizes").

/// The market's pay ladder (`market::market_grade`): under `LADDER_FLOOR`
/// the market pays the minimum, from `STARTER_PAY` a starter's money.
pub const LADDER_FLOOR: f64 = 66.0;
pub const STARTER_PAY: f64 = 72.0;
/// His number at most this far over what the market pays his client is
/// backed by the market; up to `NUMBER_ROOM` over is the usual room to come
/// down; past `NUMBER_FAR` it's far over anything the market pays.
pub const NUMBER_BACKED: f64 = 1.05;
pub const NUMBER_ROOM: f64 = 1.15;
pub const NUMBER_FAR: f64 = 1.3;
pub const NUMBER_BY: f32 = 1.0;
pub const NUMBER_OVER_BY: f32 = 0.5;
/// Other clubs that would bid for him: this many or more is a market (a
/// man paid like a backup gets `BIDDER_BY` at most; one paid the minimum
/// none, since any club finds another like him).
pub const BIDDERS_MANY: usize = 3;
pub const BIDDERS_BY: f32 = 1.0;
pub const BIDDER_BY: f32 = 0.5;
pub const NO_BIDDER_BY: f32 = 1.0;
/// Another club's offer on the table.
pub const OFFER_BY: f32 = 1.0;
/// Your depth at his spot: starters ahead of him, a man within `STEP_IN`
/// grade points behind him, or nobody who could start.
pub const DEPTH_BY: f32 = 1.0;
pub const STEP_IN: f64 = 3.0;
pub const STEP_IN_BY: f32 = 0.5;
pub const NOBODY_BY: f32 = 0.5;
/// The franchise tag still open to you, or gone: only for a man a club
/// would tag (`market::tag_worthy`).
pub const TAG_BY: f32 = 1.0;
pub const NO_TAG_BY: f32 = 0.5;
/// A tender you can match on, or his club's.
pub const TENDER_BY: f32 = 1.0;
/// Free agents at his spot within `PEER` of the market's read of him:
/// this many or more.
pub const PEERS_MANY: usize = 2;
pub const PEER: f64 = 1.0;
pub const PEERS_BY: f32 = 0.5;
/// Your cap can't fit his number in year one, or fits it this many times.
pub const CAP_SHORT_BY: f32 = 0.5;
pub const CAP_EASY: f64 = 2.0;
pub const CAP_EASY_BY: f32 = 0.25;
/// The market's clock: it opens within `MARKET_NEAR` days; free agency is
/// at most `FRESH_DAYS` old, or more than `STALE_DAYS`; camps or the season.
pub const MARKET_NEAR: i32 = 30;
pub const FRESH_DAYS: i32 = 7;
pub const STALE_DAYS: i32 = 30;
pub const CLOCK_BY: f32 = 0.5;
pub const LATE_BY: f32 = 1.0;
/// An extension with this many seasons or more left after this one.
pub const YEARS_LEFT: i32 = 2;
/// What his client wants besides money, met or missed at your club this
/// well (`nfl::want_fit`, -1 to 1).
pub const WANT_FIT: f64 = 0.5;
pub const WANT_BY: f32 = 0.5;
/// A GM's reasons to move his man: none, one, more.
pub const KEEP_BY: f32 = 1.0;
pub const REASON_BY: f32 = 0.5;
pub const REASONS_BY: f32 = 1.0;
/// A club's need at a spot: badly (`market::EAGER_NEED`), a hole
/// (`knows::HOLE`), or set (none at all).
pub const NEED_BY: f32 = 1.0;
pub const HOLE_BY: f32 = 0.5;
pub const SET_BY: f32 = 0.5;
/// Other buyers or sellers around the league: this many or more.
pub const OTHERS_MANY: usize = 3;
pub const SELLERS_MANY: usize = 2;
pub const OTHERS_BY: f32 = 0.5;
/// Another club's man is like yours within this many points of the
/// league's read.
pub const ALIKE: f64 = 3.0;
/// A GM's cap room (`knows::ROOM_PLENTY`, `knows::ROOM_SOME`).
pub const ROOM_TIGHT_BY: f32 = 0.5;
pub const ROOM_PLENTY_BY: f32 = 0.25;
/// What your clubs' past trades left between you (`deals::margin`: this
/// much is 40 more points on his chart, twice his usual margin).
pub const FLEECED: f64 = 500.0;
pub const HISTORY_BY: f32 = 0.5;
/// The trade deadline is this close.
pub const DEADLINE_DAYS: i32 = 14;

// ---------------------------------------------------------------------------
// The read.

/// What the man across the desk holds on a negotiation call: the agent (or
/// the pro on his own deal) on an agent's call, the GM on a GM's. None for
/// anyone else, and on the calls not read yet (the undrafted rush, your
/// own pro's one-on-one: `GAPS.md`).
pub fn read(w: &World, s: &Scene, him: Them) -> Option<Leverage> {
    if !super::is_call(s) {
        return None;
    }
    match facet(w, s) {
        Facet::Agent { client, agent } => {
            let across = agent.map_or(Them::Player(w.people[client].player.id), Them::Agent);
            if him == across { agent_read(w, client, him) } else { None }
        }
        Facet::Gm { club, about } if gm_club(w, him) == Some(club) => gm_read(w, club, about, him),
        _ => None,
    }
}

/// The client as the card says him: by name to his agent, "you" to a pro
/// on his own deal.
struct Client {
    name: String,
    own: bool,
}

impl Client {
    fn who(&self) -> String {
        if self.own { "you".into() } else { self.name.clone() }
    }

    fn whose(&self) -> String {
        if self.own { "your".into() } else { format!("{}'s", self.name) }
    }
}

fn agent_read(w: &World, i: usize, him: Them) -> Option<Leverage> {
    let t = fo::club(w)?;
    let kind = nfl::negotiable(w, i)?;
    let p = &w.people[i];
    let c = p.pro.as_ref()?;
    let ask = nfl::asking(w, p.player.id).ok()?;
    let ideal = nfl::ideal_argued(w, i, kind, 0.0);
    let cl = Client { name: p.name.clone(), own: !matches!(him, Them::Agent(_)) };
    let (who, whose) = (cl.who(), cl.whose());
    let club = w.nfl[t].name;
    let pos = p.player.position;
    let at = spot(pos);
    let (year, today) = (w.year, w.today);
    let stake = match kind {
        TalkKind::ReSign => format!("{whose} new deal with the {club}"),
        TalkKind::Extension => format!("an extension of {whose} deal with the {club}"),
        TalkKind::FreeAgent => format!("a deal for {who} with the {club} in free agency"),
        TalkKind::OfferSheet => format!("an offer sheet for {who} from the {club}"),
    };
    let mut f: Vec<Factor> = Vec::new();

    // His case: where the market's pay ladder puts him (the read his price
    // is built on, `market::ideal`), then his number against what the
    // market really pays him.
    let view = market::market_grade(w, pos, market::consensus(w, i));
    let tier = match view {
        v if v >= 90.0 => "like one of the five best",
        v if v >= 85.0 => "like one of the better starters",
        v if v >= 78.0 => "like a good starter",
        v if v >= STARTER_PAY => "like a starter",
        v if v >= LADDER_FLOOR => "like a backup",
        _ => "no more than the minimum",
    };
    push(&mut f, Part::Case, 0.0, format!("the market pays {who} {tier} at {at}"));
    let r = ask.apy / market::market_apy(w, i, &ideal).max(1.0);
    let (by, words) = if r <= NUMBER_BACKED {
        (NUMBER_BY, format!("the market backs {whose} number"))
    } else if r <= NUMBER_ROOM {
        (0.0, format!("{whose} number sits a little over what the market pays: the usual room to come down"))
    } else if r <= NUMBER_FAR {
        (-NUMBER_OVER_BY, format!("{whose} number sits well over what the market pays"))
    } else {
        (-NUMBER_BY, format!("{whose} number sits far over anything the market pays"))
    };
    push(&mut f, Part::Case, by, words);
    let case = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);

    // His way out: the other clubs, and an offer on the table.
    let tender = c.rfa.is_some() && kind == TalkKind::ReSign;
    let bidders = bidders(w, i, t, kind, &ideal);
    match kind {
        TalkKind::OfferSheet => {
            let old = c.team.map_or("his club", |o| w.nfl[o].name);
            push(
                &mut f,
                Part::WayOut,
                -TENDER_BY,
                format!("{who} can only leave the {old} on an offer sheet they can match, so few clubs make one"),
            );
        }
        _ if tender => {}
        // Paid the minimum, his other bidders are no leverage: you'd find
        // another like him as easily.
        _ if view < LADDER_FLOOR && bidders > 0 => {}
        _ => {
            let words = match bidders {
                0 => format!("no other club would bid near {whose} number"),
                1 => format!("one other club would bid for {who}"),
                2 => format!("two other clubs would bid for {who}"),
                n => format!("{n} other clubs would bid for {who}"),
            };
            let by = match bidders {
                0 => -NO_BIDDER_BY,
                n if n >= BIDDERS_MANY && view >= STARTER_PAY => BIDDERS_BY,
                _ => BIDDER_BY,
            };
            let words = if kind == TalkKind::FreeAgent { words } else { format!("{words} on the market") };
            push(&mut f, Part::WayOut, by, words);
        }
    }
    if let Some(x) = w.market.pending.iter().find(|x| x.person == i && x.offer.team != t) {
        let other = w.nfl[x.offer.team].name;
        let words = if x.verbal {
            format!("{who} agreed terms with the {other}, to sign when the league year opens")
        } else {
            format!("the {other} have an offer on the table for {who}, open until {}", date_words(x.until))
        };
        push(&mut f, Part::WayOut, OFFER_BY, words);
    }

    // Your way out: your depth at his spot, the tag or your tender, the
    // other free agents, your cap.
    let mine = pro::grade(w, t, i);
    let grades: Vec<f64> = w.clubs[t]
        .depth
        .get(pos.index())
        .map(|d| d.iter().filter(|&&j| j != i).map(|&j| pro::grade(w, t, j)).collect())
        .unwrap_or_default();
    let ahead = grades.iter().filter(|&&g| g > mine).count();
    let close = grades.iter().filter(|&&g| g <= mine && g > mine - STEP_IN).count();
    let starters = crate::league::depth_slots(pos).starters;
    if ahead >= starters {
        push(&mut f, Part::YourWayOut, -DEPTH_BY, format!("the {club} would start other men ahead of {who} at {at}"));
    } else if ahead + close >= starters {
        push(
            &mut f,
            Part::YourWayOut,
            -STEP_IN_BY,
            format!("the {club} have a man who could step in for {who} at {at}"),
        );
    } else {
        push(
            &mut f,
            Part::YourWayOut,
            NOBODY_BY,
            format!("the {club} have nobody behind {who} at {at} who could start"),
        );
    }
    if tender {
        push(
            &mut f,
            Part::YourWayOut,
            -TENDER_BY,
            format!("the {club} have tendered {who}: they can match any offer sheet"),
        );
    } else if kind == TalkKind::ReSign && year >= 1993 && market::tag_worthy(w, t, i, nfl::tag_prices(w, i).0) {
        let deadline = w.dates.tag_deadline.date;
        match (today <= deadline, nfl::tag_bar(w, t, i, "franchise")) {
            (true, Ok(_)) => push(
                &mut f,
                Part::YourWayOut,
                -TAG_BY,
                format!("the {club} can still put the franchise tag on {who} until {}", date_words(deadline)),
            ),
            (false, _) => push(
                &mut f,
                Part::Clock,
                NO_TAG_BY,
                format!("the tag deadline has passed: the {club} can't tag {who} this year"),
            ),
            (true, Err(TagBar::Used)) => {
                push(&mut f, Part::YourWayOut, NO_TAG_BY, format!("the {club} have used this year's tag"))
            }
            (true, Err(TagBar::Room(_))) => {
                push(&mut f, Part::YourWayOut, NO_TAG_BY, format!("the {club} don't have the cap room to tag {who}"))
            }
            (true, Err(_)) => {}
        }
    }
    if kind == TalkKind::FreeAgent {
        let tampering = today < w.dates.league_year.date;
        let read = market::consensus(w, i);
        let peers = (0..w.people.len())
            .filter(|&j| j != i && w.people[j].player.position == pos && market::on_market(w, j, tampering))
            .filter(|&j| market::consensus(w, j) >= read - PEER)
            .count();
        if peers >= PEERS_MANY {
            push(
                &mut f,
                Part::YourWayOut,
                -PEERS_BY,
                format!("{peers} other free agents at {at} as good as {who} are still out there"),
            );
        }
    }
    if let Some((hit, room)) = nfl::year_one(w, t, i, &ask, kind) {
        if hit > room + 1.0 {
            push(
                &mut f,
                Part::YourWayOut,
                -CAP_SHORT_BY,
                format!("the {club} don't have the cap room for {whose} number in year one as it stands"),
            );
        } else if room >= CAP_EASY * hit {
            push(&mut f, Part::YourWayOut, CAP_EASY_BY, format!("the {club} have the cap room to pay {whose} number"));
        }
    }

    // The clock.
    let league_year = w.dates.league_year.date;
    let opens = w.dates.tampering_open.map_or(league_year, |m| m.date);
    match kind {
        TalkKind::ReSign if !tender => {
            if (0..=MARKET_NEAR).contains(&today.days_to(opens)) && bidders > 0 {
                push(
                    &mut f,
                    Part::Clock,
                    CLOCK_BY,
                    format!("the market opens on {}: other clubs can talk to {who} then", date_words(opens)),
                );
            }
        }
        TalkKind::Extension => {
            if let Some(k) = c.contract.as_ref() {
                let left = k.last_year() - year;
                if left >= YEARS_LEFT {
                    push(
                        &mut f,
                        Part::Clock,
                        -CLOCK_BY,
                        format!(
                            "{whose} deal runs through the {} season: no other club can talk to {who} before then",
                            k.last_year()
                        ),
                    );
                } else if left <= 0 && bidders > 0 {
                    push(
                        &mut f,
                        Part::Clock,
                        CLOCK_BY,
                        format!("{whose} deal is up after this season, and other clubs would bid then"),
                    );
                }
            }
        }
        TalkKind::FreeAgent => {
            let since = league_year.days_to(today);
            if today >= w.dates.cutdown.date {
                push(
                    &mut f,
                    Part::Clock,
                    -LATE_BY,
                    "the season is under way: clubs only sign free agents now to fill holes",
                );
            } else if today >= w.dates.veterans_report {
                push(
                    &mut f,
                    Part::Clock,
                    -LATE_BY,
                    "camps have opened: most clubs have spent their money and set their rosters",
                );
            } else if today >= opens && today < league_year {
                push(
                    &mut f,
                    Part::Clock,
                    CLOCK_BY,
                    format!("the negotiating window is open: every club can talk to {who} before the market opens"),
                );
            } else if (0..=FRESH_DAYS).contains(&since) {
                push(&mut f, Part::Clock, CLOCK_BY, "free agency just opened: most clubs still have money to spend");
            } else if since > STALE_DAYS {
                push(&mut f, Part::Clock, -CLOCK_BY, "free agency is weeks old: most clubs have spent their money");
            }
        }
        _ => {}
    }

    // Others with a say: what his client wants besides money, met or
    // missed at your club, as his number already reads it.
    let own_club = matches!(kind, TalkKind::ReSign | TalkKind::Extension);
    if let (Some(want), Some((fit, _))) = (rooms::top_want(w, i, own_club), nfl::want_fit(w, i, t, kind)) {
        let what = match want {
            Want::Role => Some("a starting job"),
            Want::Winning => Some("a winner"),
            Want::City => Some("the right city"),
            Want::Home => Some("to play close to home"),
            Want::Loyalty if cl.own => Some("to stay where you've been treated right"),
            Want::Loyalty => Some("to stay where he's been treated right"),
            Want::Security => None,
        };
        if let Some(what) = what {
            if fit >= WANT_FIT {
                push(
                    &mut f,
                    Part::Say,
                    -WANT_BY,
                    format!(
                        "what {who} wants most besides money is {what}, and the {club} offer that: it brings the number down"
                    ),
                );
            } else if fit <= -WANT_FIT {
                push(
                    &mut f,
                    Part::Say,
                    WANT_BY,
                    format!(
                        "what {who} wants most besides money is {what}, and the {club} can't offer that: it pushes the number up"
                    ),
                );
            }
        }
    }

    let hand = Hand::of(sum(&f, None), HAND_BAR);
    Some(Leverage { him, stake, decides: Decides::Both, on_the_line: true, case, hand, factors: f, frame: Frame::Deal })
}

/// The other clubs that would bid for him, as the desk counts them: on the
/// market, the clubs his agent's claim of other interest reads
/// (`make_offer` 20 days in); before it, the ones his read of the market
/// reads (`market::agent_read`: a month in, for the year his new money
/// starts). None on an offer sheet (the old club's tender is his market).
fn bidders(w: &World, i: usize, t: usize, kind: TalkKind, ideal: &market::Ideal) -> usize {
    let year = w.year;
    match kind {
        TalkKind::FreeAgent => (0..w.clubs.len())
            .filter(|&o| o != t && crate::world::franchise::active_in(w, o, year))
            .filter(|&o| market::make_offer(w, o, i, ideal, 20, 0.0, year).is_some())
            .count(),
        TalkKind::ReSign | TalkKind::Extension => {
            let cap_year = if kind == TalkKind::Extension { market::extension_start(w, i) } else { year };
            (0..w.nfl.len())
                .filter(|&o| o != t && market::make_offer(w, o, i, ideal, 30, 0.0, cap_year).is_some())
                .count()
        }
        TalkKind::OfferSheet => 0,
    }
}

/// The other clubs that would bid for a man you can talk a deal with, as
/// his agent's hand counts them: what a fact about his market is checked on
/// (talk arguments lane WA5).
pub fn other_bidders(w: &World, i: usize) -> Option<usize> {
    let t = fo::club(w)?;
    let kind = nfl::negotiable(w, i)?;
    Some(bidders(w, i, t, kind, &nfl::ideal_argued(w, i, kind, 0.0)))
}

/// The clubs besides yours and `club` that need a man at his spot: who
/// would call about him (talk arguments lane WA5).
pub fn buyers(w: &World, club: usize, i: usize) -> Option<usize> {
    let me = fo::club(w)?;
    Some(needing(w, w.people[i].player.position, &[club, me]))
}

fn gm_read(w: &World, club: usize, about: Option<usize>, him: Them) -> Option<Leverage> {
    let me = fo::club(w)?;
    let mine = w.nfl[me].name;
    let man = about.and_then(|i| Some((i, w.people[i].pro.as_ref()?.team?)));
    let mut f: Vec<Factor> = Vec::new();
    let open = deals::window_open(w);
    let near = open && (0..=DEADLINE_DAYS).contains(&w.today.days_to(w.dates.trade_deadline.date));
    let deadline = date_words(w.dates.trade_deadline.date);
    let stake = match man {
        // His man: you'd buy.
        Some((i, t)) if t == club => {
            let name = w.people[i].name.clone();
            let pos = w.people[i].player.position;
            let at = spot(pos);
            let moves = trade::moves(w, club, i);
            match moves.as_slice() {
                [] => push(
                    &mut f,
                    Part::Case,
                    KEEP_BY,
                    format!("you aren't looking to move {name}: he's part of your plans"),
                ),
                [m] => push(&mut f, Part::Case, -REASON_BY, his_words(*m, &name)),
                v => push(
                    &mut f,
                    Part::Case,
                    -REASONS_BY,
                    v.iter().map(|m| his_words(*m, &name)).collect::<Vec<_>>().join(", and "),
                ),
            }
            let buyers = needing(w, pos, &[club, me]);
            if buyers >= OTHERS_MANY {
                push(&mut f, Part::WayOut, OTHERS_BY, format!("{buyers} other clubs need a {at}"));
            } else if buyers == 0 {
                push(&mut f, Part::WayOut, -OTHERS_BY, format!("no other club needs a {at} right now"));
            }
            let need = handshake::need(w, me, pos);
            if need >= market::EAGER_NEED {
                push(&mut f, Part::YourWayOut, NEED_BY, format!("the {mine} need a {at} badly"));
            } else if need >= knows::HOLE {
                push(&mut f, Part::YourWayOut, HOLE_BY, format!("the {mine} could use a {at}"));
            } else if need <= 0.0 {
                push(&mut f, Part::YourWayOut, -SET_BY, format!("the {mine} are set at {at}: they don't need {name}"));
            }
            let sellers = selling(w, i, &[club, me]);
            if sellers >= SELLERS_MANY {
                push(
                    &mut f,
                    Part::YourWayOut,
                    -OTHERS_BY,
                    format!("{sellers} other clubs have a {at} like {name} they'd move"),
                );
            }
            if near && !moves.is_empty() {
                push(
                    &mut f,
                    Part::Clock,
                    -CLOCK_BY,
                    format!(
                        "the trade deadline is {deadline}: after it a trade of {name} only counts from the new league year"
                    ),
                );
            } else if near && need >= knows::HOLE {
                push(
                    &mut f,
                    Part::Clock,
                    CLOCK_BY,
                    format!("the trade deadline is {deadline}, and the {mine} need a {at} before it"),
                );
            }
            format!("a trade for {name}, one of your players")
        }
        // Your man: he'd buy.
        Some((i, t)) if t == me => {
            let name = w.people[i].name.clone();
            let pos = w.people[i].player.position;
            let at = spot(pos);
            let need = handshake::need(w, club, pos);
            if need >= market::EAGER_NEED {
                push(&mut f, Part::Case, -NEED_BY, format!("you need a {at} badly"));
            } else if need >= knows::HOLE {
                push(&mut f, Part::Case, -HOLE_BY, format!("you could use help at {at}"));
            } else if need <= 0.0 {
                push(&mut f, Part::Case, NEED_BY, format!("you're set at {at}: you don't need {name}"));
            } else {
                push(&mut f, Part::Case, 0.0, format!("you're solid at {at}"));
            }
            let sellers = selling(w, i, &[club, me]);
            if sellers >= SELLERS_MANY {
                push(
                    &mut f,
                    Part::WayOut,
                    OTHERS_BY,
                    format!("{sellers} other clubs have a {at} like {name} they'd move"),
                );
            } else if sellers == 0 {
                push(&mut f, Part::WayOut, -OTHERS_BY, format!("nobody else has a {at} like {name} they'd move"));
            }
            let buyers = needing(w, pos, &[club, me]);
            if buyers >= OTHERS_MANY {
                push(&mut f, Part::YourWayOut, -OTHERS_BY, format!("{buyers} other clubs need a {at} too"));
            }
            let theirs = trade::moves(w, me, i);
            if let Some(&m) = theirs.first() {
                push(&mut f, Part::YourWayOut, REASON_BY, their_words(m, &name, mine));
            }
            if near && need >= knows::HOLE {
                push(
                    &mut f,
                    Part::Clock,
                    -CLOCK_BY,
                    format!("the trade deadline is {deadline}, and you need a {at} before it"),
                );
            } else if near && !theirs.is_empty() {
                push(
                    &mut f,
                    Part::Clock,
                    CLOCK_BY,
                    format!(
                        "the trade deadline is {deadline}: after it a trade of {name} only counts from the new league year"
                    ),
                );
            }
            format!("a trade for {name}, one of his players")
        }
        // Just talking: where his club stands.
        _ => {
            let mode = match w.clubs[club].office.mode {
                Mode::Contend => "you're going for it this year",
                Mode::Middle => "you're somewhere in the middle this year",
                Mode::Rebuild => "you're rebuilding: young players and picks",
            };
            push(&mut f, Part::Case, 0.0, mode);
            let mut holes: Vec<(Position, f64)> = Position::ALL
                .iter()
                .filter(|p| !p.is_specialist())
                .map(|&p| (p, handshake::need(w, club, p)))
                .filter(|x| x.1 >= knows::HOLE)
                .collect();
            holes.sort_by(|a, b| b.1.same_cmp(&a.1));
            if !holes.is_empty() {
                let spots: Vec<&str> = holes.iter().take(2).map(|x| spot(x.0)).collect();
                push(&mut f, Part::Case, 0.0, format!("you need help at {}", spots.join(" and ")));
            }
            format!("a trade with the {mine}")
        }
    };
    // His own needs: his cap, and what your clubs' past trades left.
    if let Some(room) = knows::room_share(w, club) {
        if room > knows::ROOM_PLENTY {
            push(&mut f, Part::Needs, ROOM_PLENTY_BY, "you have plenty of cap room");
        } else if room <= knows::ROOM_SOME {
            push(&mut f, Part::Needs, -ROOM_TIGHT_BY, "you're tight against the cap");
        }
    }
    if w.market.fleece.get(club).and_then(|v| v.get(me)).is_some_and(|&x| x >= FLEECED) {
        push(
            &mut f,
            Part::Needs,
            HISTORY_BY,
            format!("the {mine} got the better of your clubs' past trades: you want more from them this time"),
        );
    }
    if let Some(until) =
        w.front_office.trades.distrust.iter().filter(|x| x.0 == club && w.today <= x.1).map(|x| x.1).max()
    {
        push(
            &mut f,
            Part::Needs,
            HISTORY_BY,
            format!("you caught him bluffing you: you want more from him until {}", date_words(until)),
        );
    }
    if let Some(day) = handshake::official(w) {
        push(
            &mut f,
            Part::Clock,
            0.0,
            format!(
                "a trade you agree now becomes official on {}, when the new league year opens: until then either of you can still back out",
                date_words(day)
            ),
        );
    }
    let case = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    let hand = Hand::of(sum(&f, None), HAND_BAR);
    Some(Leverage {
        him,
        stake,
        decides: Decides::Both,
        on_the_line: true,
        case,
        hand,
        factors: f,
        frame: Frame::Trade,
    })
}

/// The other active clubs, not `skip`, that need a man at `pos`
/// (`knows::HOLE`, the bar his own words use).
fn needing(w: &World, pos: Position, skip: &[usize]) -> usize {
    (0..w.clubs.len())
        .filter(|o| !skip.contains(o) && crate::world::franchise::active_in(w, *o, w.year))
        .filter(|&o| handshake::need(w, o, pos) >= knows::HOLE)
        .count()
}

/// The other active clubs, not `skip`, with a man like `i` at his spot
/// (within `ALIKE` of the league's read of him) they'd move by the AI's
/// own trade rule.
fn selling(w: &World, i: usize, skip: &[usize]) -> usize {
    let pos = w.people[i].player.position;
    let read = market::consensus(w, i);
    (0..w.clubs.len())
        .filter(|o| !skip.contains(o) && crate::world::franchise::active_in(w, *o, w.year))
        .filter(|&o| {
            w.clubs[o].depth.get(pos.index()).is_some_and(|d| {
                d.iter()
                    .any(|&j| j != i && market::consensus(w, j) >= read - ALIKE && !trade::moves(w, o, j).is_empty())
            })
        })
        .count()
}

/// A reason to move one of his own men, as the GM knows it.
fn his_words(m: Move, name: &str) -> String {
    match m {
        Move::Rebuilding => format!("you're rebuilding, and {name} is past the age you're building around"),
        Move::Backup => format!("{name} isn't a starter for you"),
        Move::AskedOut => format!("{name} has asked you to trade him"),
        Move::Costly => format!("{name} costs you more than his play is worth to you"),
    }
}

/// A reason the coach's club would move its man, as the league sees it.
fn their_words(m: Move, name: &str, club: &str) -> String {
    match m {
        Move::Rebuilding => format!("the {club} are rebuilding, and {name} is past the age they're building around"),
        Move::Backup => format!("{name} isn't a starter for the {club}"),
        Move::AskedOut => format!("{name} has asked the {club} to trade him"),
        Move::Costly => format!("{name} costs the {club} more than his play is worth to them"),
    }
}

// ---------------------------------------------------------------------------
// How he carries himself.

/// A fair challenge on a negotiation call (`talk::leverage::judge`, lane
/// LV6): his work is the deal. An agent's is his client (the client the
/// call's card names) and his client's money and guarantees, a GM's his
/// club and its winning. A doubt or a sting on them hits home while his own
/// numbers are against him (`backed`), and so does a threat to walk away
/// while the deal is on the line. Whether a claim of his is a bluff is the
/// desk's call (his lies store), never his hand's, so a doubt on his word
/// stays as the ear heard it.
pub fn judge(l: &Leverage, backed: bool, wants: &[super::super::wants::Want], h: &Hit) -> Hit {
    let want = |k: u8| wants.get(k as usize).map(|x| x.kind);
    let work = match (l.frame, &h.item) {
        (_, Item::Pride) => true,
        (Frame::Deal, Item::Friend(_)) => matches!(l.him, Them::Agent(_)),
        (Frame::Deal, Item::Want(k)) => matches!(want(*k), Some(WantKind::Money | WantKind::Security)),
        (Frame::Trade, Item::Want(k)) => matches!(want(*k), Some(WantKind::Club | WantKind::Winning)),
        _ => false,
    };
    let fair = match h.how {
        How::Doubted if h.item == Item::HisWord => false,
        How::Doubted | How::Stung => work && backed,
        How::Threatened => work && backed && l.on_the_line,
        _ => false,
    };
    if fair { Hit { how: How::Pressed, ..h.clone() } } else { h.clone() }
}

/// An agent's or a GM's stance on the card, by his hand, coloured by his
/// makeup (never what his hand is). Whether a claim of his is a bluff is
/// the desk's (his claim line), never the stance's.
pub fn stance(l: &Leverage, m: &Makeup) -> String {
    if l.frame == Frame::Trade {
        return gm_stance(l, m);
    }
    let own = !matches!(l.him, Them::Agent(_));
    let base = match (l.hand, own) {
        (Hand::Weak, false) => {
            "Your hand is weak here, and you know it. You make your client's case on what he really does and why he fits this club, without overselling him, and you move toward a number the market backs. You look for terms that work for both sides: the years, the guarantee, incentives. You don't threaten to take him elsewhere unless you mean it"
        }
        (Hand::Weak, true) => {
            "Your hand is weak here, and you know it. You make your case on what you really do and why you fit this club, without overselling yourself, and you move toward a number the market backs. You look for terms that work for both sides: the years, the guarantee, incentives. You don't threaten to sign elsewhere unless you mean it"
        }
        (Hand::Even, false) => {
            "It could go either way, and you know it. You make your client's case on the facts, hold where the market backs you and give where it doesn't, and you trade terms for money: years for guarantees, incentives for a lower base. Firm, never hostile"
        }
        (Hand::Even, true) => {
            "It could go either way, and you know it. You make your case on the facts, hold where the market backs you and give where it doesn't, and you trade terms for money: years for guarantees, incentives for a lower base. Firm, never hostile"
        }
        (Hand::Strong, false) => {
            "Your hand is strong, and you know it. You hold your number with confidence, on the facts, and you can let him know your client has options, without a threat you don't mean"
        }
        (Hand::Strong, true) => {
            "Your hand is strong, and you know it. You hold your number with confidence, on the facts, and you can let him know you have options, without a threat you don't mean"
        }
    };
    let then = if m.temper >= 14.0 {
        "A lowball gets under your skin, and he hears it, but you stay a pro"
    } else if m.ego >= 14.0 && own {
        "You won't be talked down to: a slight on your play gets answered with your record"
    } else if m.ego >= 14.0 {
        "You won't be talked down to: a slight on your client gets answered with his record"
    } else {
        "You stay even and businesslike, whatever he says"
    };
    format!("{base}. {then}")
}

fn gm_stance(l: &Leverage, m: &Makeup) -> String {
    let base = match l.hand {
        Hand::Weak => {
            "Your hand is weak here, and you know it. You're open to a deal: you say plainly what you'd need back, and you listen"
        }
        Hand::Even => {
            "It could go either way, and you know it. You deal value for value: you say what you'd want back and why, and you move off your first number only for something real"
        }
        Hand::Strong => {
            "Your hand is strong, and you know it. You don't need this deal: you say what it would take and let him come to you, without chasing it"
        }
    };
    let then = if m.temper >= 14.0 {
        "A lowball gets a short answer"
    } else if m.ego >= 14.0 {
        "You don't like being told what your own players are worth"
    } else {
        "You stay businesslike: it's a trade, not a fight"
    };
    format!("{base}. {then}")
}
