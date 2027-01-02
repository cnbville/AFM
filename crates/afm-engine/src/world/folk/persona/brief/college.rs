//! A college program's business as its people know it: the class, the
//! board and where each recruit stands, the needs, the money and the portal.

use crate::calendar::text::date_words;
use crate::numbers::money_said;
use crate::positions::Position;
use crate::same::Same;
use crate::world::folk::claims::words::spot;
use crate::world::front_office::college as desk;
use crate::world::{Stage, World};

/// How many men each list holds.
const BOARD: usize = 25;
const PORTAL: usize = 15;

fn recruit(w: &World, i: usize) -> String {
    let p = &w.people[i];
    let from = w.states.get(p.home_state).map_or("", |s| s.code.as_str());
    let stars = match p.stars {
        0 => "not ranked".to_string(),
        n => format!("{n} stars"),
    };
    format!("{} ({}, {stars}, {from})", p.name, spot(p.player.position))
}

/// The players signed or committed for the coming class.
fn class(w: &World, j: usize) -> (Vec<String>, Vec<String>) {
    let (mut signed, mut committed) = (Vec::new(), Vec::new());
    for (i, p) in w.people.iter().enumerate() {
        if let Some(s) = p.cal.signed.as_ref().filter(|s| s.program == j && p.college != Some(j)) {
            signed.push((p.stars, i, s.walk_on));
        } else if p.cal.signed.is_none()
            && let Some(c) = p.cal.commit.filter(|c| c.0 == j)
        {
            committed.push((p.stars, i, c.2));
        }
    }
    let say = |mut v: Vec<(u8, usize, bool)>| -> Vec<String> {
        v.retain(|x| !x.2);
        v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        v.into_iter().map(|x| recruit(w, x.1)).collect()
    };
    (say(signed), say(committed))
}

/// The class as anyone who follows the program knows it.
pub(super) fn public_class(w: &World, j: usize, v: &mut Vec<String>) {
    let (signed, committed) = class(w, j);
    let mut l = Vec::new();
    if !signed.is_empty() {
        l.push(format!("Signed: {}", signed.join("; ")));
    }
    if !committed.is_empty() {
        l.push(format!("Committed, not signed: {}", committed.join("; ")));
    }
    super::part(v, "The recruiting class", l);
}

pub(super) fn program(w: &World, j: usize, v: &mut Vec<String>) {
    public_class(w, j, v);
    let mut l = Vec::new();
    let o = desk::outlook(w, j);
    let mut need: Vec<(Position, usize)> =
        Position::ALL.iter().map(|&p| (p, o.need[p.index()])).filter(|x| x.1 > 0).collect();
    need.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.index().cmp(&b.0.index())));
    if !need.is_empty() {
        l.push(format!(
            "Places still to fill in the {} class, by position: {}",
            o.sign_year,
            need.iter().map(|x| format!("{} {}", x.1, spot(x.0))).collect::<Vec<_>>().join(", ")
        ));
    }
    l.push(format!("Room for {} more in the class, {} on the roster", o.slots, o.room));
    if let Some((d, what)) = desk::next_signing(w) {
        l.push(format!("{what}: {}", date_words(d)));
    }
    let b = desk::budget(w, j);
    if b.total > 0.0 {
        l.push(format!(
            "Player money a year: {} in all, {} on the roster's deals, {} promised to recruits, {} offered in the portal, {} left",
            money_said(b.total),
            money_said(b.roster),
            money_said(b.recruits),
            money_said(b.portal),
            money_said(b.left)
        ));
    }
    super::part(v, "The class and the money", l);
    // Who might leave, as the portal desk reads each man.
    let seer = crate::world::stay_seen::Seer::new(w);
    let mut risk: Vec<(u8, usize, String)> = w.programs[j]
        .roster
        .iter()
        .filter_map(|&i| {
            let s = seer.read(w, i).filter(|s| s.rank < 4)?;
            let p = &w.people[i];
            let why = if s.pushes.is_empty() { String::new() } else { format!(" ({})", s.pushes.join(", ")) };
            Some((s.rank, i, format!("{}, {}: {}{why}", p.name, spot(p.player.position), crate::text::lower(s.word))))
        })
        .collect();
    risk.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    let mut l: Vec<String> = risk.into_iter().take(BOARD).map(|x| x.2).collect();
    if l.is_empty() {
        l.push("Nobody the staff has heard of wants to leave".into());
    }
    super::part(v, "Players who might leave, likeliest first, as the staff reads them", l);
    // The academic report's men by name: it is the coach's to hear.
    let mut l: Vec<String> = w.programs[j]
        .roster
        .iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            Some(format!("{} ({}): {}", p.name, spot(p.player.position), crate::world::grades::report_line(w, p)?))
        })
        .collect();
    if l.is_empty() {
        l.push("Nobody on the roster is out for grades or at risk of it".into());
    }
    super::part(v, "Grades: every player who is out or at risk, by name (the coach is entitled to the names)", l);
    board(w, j, v);
    portal(w, v);
}

/// The recruiting board, the men who matter most first: whether they hold
/// our offer, who has them, and how it stands with us.
fn board(w: &World, j: usize, v: &mut Vec<String>) {
    let d = &w.front_office.college;
    let mut rows: Vec<(bool, bool, u8, usize, String)> = Vec::new();
    for t in d.board.iter().filter(|t| t.pulled.is_none()) {
        let Some(i) = crate::world::folk::person(w, t.id) else { continue };
        let p = &w.people[i];
        if p.cal.signed.is_some() || p.cal.commit.is_some_and(|c| c.0 == j) {
            continue;
        }
        let mut x = vec![recruit(w, i)];
        x.push(if t.offered.is_some() { "has our offer".into() } else { "no offer from us yet".to_string() });
        if let Some(c) = p.cal.commit {
            x.push(format!("committed to {}", w.program_name(c.0)));
        }
        if t.offered.is_some()
            && let Some(s) = desk::hs_read(w, i)
        {
            x.push(s.words);
        }
        rows.push((t.priority, t.offered.is_some(), p.stars, i, x.join(", ")));
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)).then(a.3.cmp(&b.3)));
    let l: Vec<String> =
        rows.into_iter().take(BOARD).map(|r| if r.0 { format!("{} (your top target)", r.4) } else { r.4 }).collect();
    super::part(v, "The recruiting board and where each one stands with us", l);
}

/// The best men in the portal now by what they have done and where.
fn portal(w: &World, v: &mut Vec<String>) {
    let mut all: Vec<(f64, usize)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p.stage == Stage::College
                && p.cal.signed.is_none()
                && p.cal.portal.as_ref().is_some_and(|x| x.open(w.today))
                && p.college != crate::world::front_office::program(w)
        })
        .filter_map(|(i, _)| Some((desk::market_price(w, i)?, i)))
        .collect();
    all.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let l: Vec<String> = all
        .iter()
        .take(PORTAL)
        .map(|&(m, i)| {
            let p = &w.people[i];
            format!(
                "{} ({}, {}, from {}): market about {} a year",
                p.name,
                spot(p.player.position),
                crate::world::folk::facts::class_words(w, i),
                p.college.map_or("", |c| w.program_name(c)),
                money_said(m)
            )
        })
        .collect();
    super::part(v, "The best players in the portal today", l);
}
