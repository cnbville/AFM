//! Trade offers for your players are letters of their own, from your
//! director of player personnel: one for each trade finder request and one
//! for each player other clubs call about. A letter says who offers what for
//! whom and until when, and links to where you accept, refuse or counter.
//!
//! Before, an offer was only a line on the calendar, which the inbox filed in
//! the next morning's press clippings (the trade finder) or among the league
//! office's calendar notices (a club's own call).
//!
//! The letters are written from the offers as they stand, so a career saved
//! with offers on the table gets them too. A club's news (a new offer, one
//! withdrawn or run out, the deal closing or falling through) files the
//! letter again, unread, in place of the old one; your own answer only
//! corrects the words of the letter you have.

use afm_engine::calendar::{Event, date_text};
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::desk::{Desk, Mail};
use afm_engine::world::front_office::{self as fo, deals, finder};
use afm_engine::world::pro::bargain::Package;

use super::super::links;
use super::super::people::Job;
use super::{ABOUT_PLAYER, PLAYERS, Pen, fnv};
use crate::views::{self, TeamRef};

/// A request's letter, and a call's: their subjects start with these.
const FINDER: &str = "Trade finder: ";
const CALL: &str = "Trade call: ";

/// Days back a club's news still brings a letter you don't have yet (a
/// holiday, or a career saved before these letters).
const FRESH: i32 = 3;

/// The calendar's lines these letters cover, left out of the clippings and
/// the calendar notices.
pub(super) fn covered(e: &Event) -> bool {
    let t = e.text.as_str();
    e.rule == "Your front office"
        && (t.contains(" in Trade finder")
            || t.starts_with("Trade finder received ")
            || t.starts_with("No club made an offer for ")
            || (t.starts_with("Trade offers for ") && t.ends_with(" have expired."))
            || (t.contains(" call about ") && t.contains(": they offer "))
            || t.contains("'s physical turned something up")
            || (t.starts_with("The trade of ") && t.contains(" fell through: ")))
}

/// A letter as the offers stand now.
struct Found {
    mail: Mail,
    player: u32,
    kind: &'static str,
    /// Worth filing when you have no letter about him yet.
    fresh: bool,
}

/// Files and corrects the letters. `seen`: you just acted on the offers
/// yourself, so a new letter arrives read.
pub(crate) fn sync(w: &mut World, seen: bool) {
    let Some(me @ TeamRef::Nfl(_)) = views::mine(w) else { return };
    if w.career.is_none() {
        return;
    }
    let (dear, to, _) = super::your_names(w);
    let pen = Pen { w, me, dear, to, out: Vec::new() };
    let shops = &w.front_office.trades.shops;
    let found: Vec<Found> = shops.iter().filter_map(|s| request(&pen, s)).chain(calls(&pen)).collect();
    let Some(c) = w.career.as_mut() else { return };
    for f in found {
        file(&mut c.desk, f, seen);
    }
    c.desk.mails.sort_by_key(|m| (m.date, m.minute));
}

fn file(desk: &mut Desk, f: Found, seen: bool) {
    let Found { mut mail, player, kind, fresh } = f;
    if let Some(old) = desk.mails.iter_mut().find(|m| m.id == mail.id) {
        if old.job.is_none() {
            (old.subject, old.body, old.table, old.ids) = (mail.subject, mail.body, mail.table, mail.ids);
        }
        return;
    }
    if desk.gone.iter().any(|g| g.0 == mail.id) {
        return;
    }
    let same = |m: &Mail| m.job.is_none() && m.about == Some((ABOUT_PLAYER, player)) && m.subject.starts_with(kind);
    if !fresh && !desk.mails.iter().any(same) {
        return;
    }
    desk.mails.retain(|m| m.saved || !same(m));
    mail.read = seen;
    desk.mails.push(mail);
}

/// The letter's frame. `tag` names the news it carries: new news, new id.
fn frame(pen: &Pen, tag: &str, player: u32, subject: String, body: Vec<String>) -> Mail {
    let at = pen.w.local_now();
    let mut m = pen.memo(tag, at.date, at.minute, Job::Personnel, subject);
    m.id = fnv(tag);
    m.keys = PLAYERS;
    m.loud = 2;
    m.about = Some((ABOUT_PLAYER, player));
    m.ids = super::ids_in(&body.join(" "));
    m.body = body;
    m
}

fn club(w: &World, t: usize) -> String {
    links::team_as(TeamRef::Nfl(t), w.nfl[t].name)
}

/// What a club offers for him, as a sentence.
fn offer(w: &World, t: usize, pk: &Package, him: &str) -> String {
    let words = finder::package_words(w, pk, t);
    // With a pick of yours going along, the words already say "for him".
    let for_him = if pk.change.is_some() { String::new() } else { format!(" for {him}") };
    format!("The {} offer {words}{for_him}.", club(w, t))
}

/// The trade finder request for one of your players, open or closed.
fn request(pen: &Pen, s: &finder::Shop) -> Option<Found> {
    use finder::State;
    let w = pen.w;
    let i = fo::index_of(w, s.player)?;
    let name = w.people[i].name.clone();
    let him = links::player(s.player, &name);
    // The news so far: what clubs (and the deadline) did, not what you did.
    let news: Vec<&finder::Line> =
        s.log.iter().filter(|l| !l.you && (l.club.is_some() || l.text.starts_with("Every offer is off."))).collect();
    let last = news.iter().map(|l| l.date).max()?;

    let mut offers: Vec<&finder::Bid> =
        s.bids.iter().filter(|b| b.state == State::Offer && b.package.is_some()).collect();
    offers.sort_by(|a, b| {
        let worth = |x: &finder::Bid| x.package.as_ref().map_or(0.0, |p| p.worth);
        worth(b).same_cmp(&worth(a)).then(a.club.cmp(&b.club))
    });
    let mut body = vec![format!("{},", pen.dear)];
    // The offers on the table, one row a club.
    let mut table = Vec::new();
    if !offers.is_empty() {
        let n = offers.len();
        let who = if n == 1 { "One club has".to_string() } else { format!("{n} clubs have") };
        let order = if n == 1 { "" } else { ", the best on your chart first" };
        body.push(format!("{who} an offer in for {him}, below{order}."));
        table.push(vec!["Club".to_string(), "Offers you".to_string(), "Stands until".to_string()]);
        for b in &offers {
            let Some(pk) = &b.package else { continue };
            let deal = if b.ext.is_some() { " (only if he signs a new deal with them)" } else { "" };
            let words = finder::package_words(w, pk, b.club);
            table.push(vec![club(w, b.club), format!("{words}{deal}"), date_text(b.until)]);
        }
    }
    // Offers that were made and are gone, and why.
    for b in s.bids.iter().filter(|b| b.package.is_some()) {
        let turned_down = s
            .log
            .iter()
            .any(|l| l.you && l.club == Some(b.club) && (l.text.contains("let lapse") || l.text.contains("walk away")));
        let what = format!("The {} offer", club(w, b.club));
        match &b.state {
            State::Lapsed if turned_down => body.push(format!("{what} is off: you turned it down.")),
            State::Lapsed if b.until < w.today => body.push(format!("{what} ran out on {}.", date_text(b.until))),
            State::Lapsed => body.push(format!("{what} is off.")),
            State::Ended(_) if turned_down => body.push(format!("{what} is off: you walked away.")),
            State::Ended(why) => body.push(format!("{what} was withdrawn. {}.", why.trim_end_matches('.'))),
            State::Dropped => body.push(format!("The {} dropped out.", club(w, b.club))),
            _ => {}
        }
    }
    let passed = s.bids.iter().filter(|b| b.package.is_none() && matches!(b.state, State::Passed(_))).count();
    let waiting = s.bids.iter().filter(|b| b.state == State::Waiting).count();
    match passed {
        0 => {}
        1 => body.push("One club passed.".into()),
        n => body.push(format!("{n} clubs passed.")),
    }
    match waiting {
        0 => {}
        1 => body.push("One club hasn't answered yet.".into()),
        n => body.push(format!("{n} clubs haven't answered yet.")),
    }
    let closing = s.closing.as_ref();
    let revised = closing.and_then(|c| c.revised.as_ref().map(|pk| (c.club, pk)));
    let result = closing.and_then(|c| c.result.as_deref().map(|r| (c.club, r)));
    if let Some((t, pk)) = revised {
        body.push(format!(
            "The {} doctors found something. Their new terms: {} The trade waits on your answer.",
            club(w, t),
            offer(w, t, pk, &him)
        ));
    } else if let Some((t, result)) = result {
        body.push(match result {
            finder::DONE => format!("The trade with the {} is done.", club(w, t)),
            finder::AGREED => {
                format!("The trade with the {} is agreed. It becomes official in the new league year.", club(w, t))
            }
            why => format!("The trade with the {} fell through. {why}", club(w, t)),
        });
    } else if let Some(c) = closing {
        body.push(format!("You accepted the {} offer. It is closing.", club(w, c.club)));
    } else if s.closed {
        body.push("The request is closed.".into());
    }
    let (tab, label) = if revised.is_some() {
        ("closing", "Answer their new terms")
    } else if !offers.is_empty() && closing.is_none_or(|c| c.result.is_some()) {
        ("offers", "Open the offers: accept, decline or counter")
    } else {
        ("offers", "Open your request")
    };
    body.push(links::screen(&format!("fo_finder?id={}&tab={tab}", s.player), label));

    let subject = match (offers.as_slice(), result) {
        _ if revised.is_some() => format!("new terms for {name}"),
        (_, Some((_, finder::DONE | finder::AGREED))) => format!("{name} is traded"),
        ([b], _) => format!("the {} offer for {name}", w.nfl[b.club].name),
        ([_, _, ..], _) => format!("{} offers for {name}", offers.len()),
        ([], _) if s.closed => format!("the offers for {name} are off"),
        ([], _) if waiting > 0 => format!("no offer for {name} yet"),
        ([], _) => format!("no offers for {name}"),
    };
    // The words too: a request closed and opened again the same day has the
    // same date and count, and its offers are still new to you.
    let words: Vec<&str> = news.iter().map(|l| l.text.as_str()).collect();
    let tag = format!("trade-finder|{}|{}|{}|{}", s.player, s.opened.0, news.len(), fnv(&words.join("|")));
    let fresh = (!s.closed && !offers.is_empty()) || revised.is_some() || last.days_to(w.today) <= FRESH;
    let mut mail = frame(pen, &tag, s.player, format!("{FINDER}{subject}"), body);
    mail.table = table;
    Some(Found { mail, player: s.player, kind: FINDER, fresh })
}

/// The calls other clubs made about your players, a letter a player.
fn calls(pen: &Pen) -> Vec<Found> {
    let w = pen.w;
    let mine = match pen.me {
        TeamRef::Nfl(t) => Some(t),
        _ => None,
    };
    let mut players: Vec<u32> = w.front_office.trades.calls.iter().map(|c| c.player).collect();
    players.sort_unstable();
    players.dedup();
    let mut out = Vec::new();
    for id in players {
        let Some(i) = fo::index_of(w, id) else { continue };
        let name = w.people[i].name.clone();
        let him = links::player(id, &name);
        let his = w.people[i].pro.as_ref().and_then(|p| p.team);
        // Open calls, and the ones of the last week.
        let list: Vec<&deals::Call> = w
            .front_office
            .trades
            .calls
            .iter()
            .filter(|c| c.player == id && (!c.answered || c.until.days_to(w.today) <= 7))
            .collect();
        let Some(newest) = list.iter().max_by_key(|c| (c.date, c.buyer)) else { continue };
        let open: Vec<&&deals::Call> = list.iter().filter(|c| !c.answered && his == mine).collect();
        let ran_out = |c: &deals::Call| c.answered && !c.declined && c.until < w.today && his == mine;
        let mut body = vec![format!("{},", pen.dear)];
        for c in &list {
            let pk = Package { picks: c.picks.clone(), ..Default::default() };
            let said = offer(w, c.buyer, &pk, &him);
            let then = if his == Some(c.buyer) {
                "You took it: the trade is made.".to_string()
            } else if his != mine {
                "He's no longer yours.".to_string()
            } else if !c.answered {
                format!("Answer by {}.", date_text(c.until))
            } else if c.declined {
                "You turned it down.".to_string()
            } else if c.until < w.today {
                format!("It ran out on {}.", date_text(c.until))
            } else {
                "It is off the table.".to_string()
            };
            body.push(format!("{said} {then}"));
        }
        if !open.is_empty() {
            body.push(links::screen("fo_trades?tab=calls", "Open the calls: accept, turn down or counter"));
        }
        let subject = match open.as_slice() {
            [c] => format!("the {} offer for {name}", w.nfl[c.buyer].name),
            [_, _, ..] => format!("{} offers for {name}", open.len()),
            [] if ran_out(newest) => format!("the {} offer for {name} ran out", w.nfl[newest.buyer].name),
            [] => format!("no offer left for {name}"),
        };
        let lapsed = list.iter().filter(|c| ran_out(c)).count();
        let tag = format!("trade-call|{id}|{}|{}|{lapsed}", newest.date.0, newest.buyer);
        let fresh = !open.is_empty() || list.iter().any(|c| ran_out(c) && c.until.days_to(w.today) <= FRESH);
        let mail = frame(pen, &tag, id, format!("{CALL}{subject}"), body);
        out.push(Found { mail, player: id, kind: CALL, fresh });
    }
    out
}
