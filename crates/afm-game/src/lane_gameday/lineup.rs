//! Changing your lineup during a live game (game day topics 5, 8 and 9,
//! `game::pull`): the change your staff wants, your men with their day so
//! far, who is sitting, and your own change.

use afm_engine::game::live::{Ask, Input, Pending};
use afm_engine::game::pull::{Change, Man, Note, Offer, Span, State, Today, Why};
use afm_engine::positions::Position;
use serde_json::{Value, json};

use super::film::Names;

fn name(names: &Names, id: u32) -> String {
    names.get(&id).map_or(format!("No. {id}"), |x| x.0.clone())
}

fn many(n: impl Into<i64>, one: &str) -> String {
    let n = n.into();
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// His day in a few words, what a coach would point at; empty when there is
/// nothing to say yet.
pub(super) fn today_text(t: &Today, pos: Position) -> String {
    let mut out: Vec<String> = Vec::new();
    if pos == Position::QB {
        if t.dropbacks == 0 {
            return String::new();
        }
        out.push(format!("{} of {}", t.completions, t.attempts));
        if t.interceptions > 0 {
            out.push(many(t.interceptions, "interception"));
        }
    }
    if t.targets > 0 {
        out.push(format!("{} of {} caught on him for {}", t.allowed, t.targets, many(t.yards, "yard")));
    }
    for (n, one, more) in [
        (t.fumbles, "lost fumble", "lost fumbles"),
        (t.busts, "blown assignment", "blown assignments"),
        (t.missed_tackles, "missed tackle", "missed tackles"),
        (t.drops, "drop", "drops"),
        (t.sacks_allowed, "sack given up", "sacks given up"),
        (t.pressures_allowed - t.sacks_allowed.min(t.pressures_allowed), "pressure given up", "pressures given up"),
        (t.personal_fouls, "personal foul", "personal fouls"),
    ] {
        if n > 0 {
            out.push(format!("{n} {}", if n == 1 { one } else { more }));
        }
    }
    out.join(", ")
}

fn why_text(o: &Offer, names: &Names, pos: Position) -> String {
    let who = o.inn.map(|i| name(names, i));
    let long = match o.span {
        Span::Series => "for a series",
        Span::Game => "for the rest of the game",
    };
    let him = who.map_or("sits".to_string(), |n| format!("sits and {n} plays"));
    match o.why {
        Why::Fumble => format!("He lost the ball. Your staff wants to sit him {long}: he {him}."),
        Why::Foul => format!("A personal foul. Your staff wants to sit him {long}: he {him}."),
        _ if pos == Position::QB => format!("Your staff wants to change quarterbacks: he {him}."),
        _ => format!("He is hurting you today. Your staff wants to sit him {long}: he {him}."),
    }
}

/// How much wind he has left, in a word.
fn wind(e: f32) -> &'static str {
    match e {
        e if e >= 0.85 => "fresh",
        e if e >= 0.7 => "breathing hard",
        e if e >= 0.55 => "tired",
        _ => "gassed",
    }
}

/// The lineup part of your live game: none at a stop with no lineup to
/// change (a try, the toss).
pub(super) fn json(p: &Pending, notes: &[Note], mine: usize, names: &Names) -> Value {
    if !matches!(p.ask, Ask::Snap | Ask::Defense | Ask::Halftime) {
        return Value::Null;
    }
    let man = |id: u32| p.men.iter().find(|m| m.id == id);
    let pos_of = |id: u32| man(id).map_or(Position::QB, |m| m.pos);
    let offers: Vec<Value> = p
        .offers
        .iter()
        .map(|o| {
            let pos = pos_of(o.out);
            json!({
                "out": o.out,
                "name": name(names, o.out),
                "pos": pos.name(),
                "in": o.inn,
                "in_name": o.inn.map(|i| name(names, i)),
                "span": if o.span == Span::Series { "series" } else { "game" },
                "why": why_key(o.why),
                "text": why_text(o, names, pos),
                "today": today_text(&o.today, pos),
            })
        })
        .collect();
    let men: Vec<Value> = p
        .men
        .iter()
        .map(|m: &Man| {
            json!({
                "id": m.id,
                "name": name(names, m.id),
                "pos": m.pos.name(),
                "starter": m.starter,
                "wind": wind(m.energy),
                "up": m.state == State::Up,
                "today": today_text(&m.today, m.pos),
                // The room would see why, or not yet.
                "earned": m.today.earned(m.pos) >= 0.3,
            })
        })
        .collect();
    // Who sits now, by the change that put him there.
    let sitting: Vec<Value> = p
        .men
        .iter()
        .filter(|m| m.state == State::Sat)
        .map(|m| {
            let n = notes.iter().rev().find(|n| n.team as usize == mine && n.out == m.id);
            json!({
                "id": m.id,
                "name": name(names, m.id),
                "pos": m.pos.name(),
                "for": n.and_then(|n| n.inn).map(|i| name(names, i)),
                "long": n.map_or("", |n| if n.span == Span::Series { "back after the series" } else { "out for the game" }),
                "wind": wind(m.energy),
            })
        })
        .collect();
    json!({ "offers": offers, "men": men, "sitting": sitting })
}

fn why_key(w: Why) -> &'static str {
    match w {
        Why::Struggling => "bench",
        Why::Fumble => "fumble",
        Why::Foul => "foul",
        Why::Rest => "rest",
        Why::Look => "look",
    }
}

/// Your change: `do` is swap (out, in, span, why), back or keep (id).
pub(super) fn input(a: &Value, p: &Pending) -> Result<Input, String> {
    if !matches!(p.ask, Ask::Snap | Ask::Defense | Ask::Halftime) {
        return Err("You change your lineup before a snap or at halftime.".into());
    }
    let id = |k: &str| a.get(k).and_then(Value::as_u64).map(|x| x as u32);
    let find = |id: u32| p.men.iter().find(|m| m.id == id).ok_or("He isn't one of your men dressed today.");
    Ok(Input::Lineup(match a.get("do").and_then(Value::as_str) {
        Some("back") => {
            let m = find(id("id").ok_or("Pick a player.")?)?;
            if m.state != State::Sat {
                return Err("He isn't sitting.".into());
            }
            Change::Back { id: m.id }
        }
        Some("keep") => Change::Keep { id: find(id("id").ok_or("Pick a player.")?)?.id },
        _ => {
            let out = find(id("out").ok_or("Pick who comes out.")?)?;
            if out.state != State::Up {
                return Err("He isn't playing now.".into());
            }
            let inn = match id("in") {
                Some(i) => {
                    let m = find(i)?;
                    if m.id == out.id || m.state == State::Out {
                        return Err("He can't come in.".into());
                    }
                    Some(m.id)
                }
                // The next man up who isn't starting.
                None => p
                    .men
                    .iter()
                    .filter(|m| m.pos == out.pos && m.state == State::Up && !m.starter && m.rank > out.rank)
                    .map(|m| m.id)
                    .next(),
            };
            if inn.is_none() && p.men.iter().filter(|m| m.pos == out.pos && m.state == State::Up).count() < 2 {
                return Err("Nobody is left to come in for him.".into());
            }
            let span = if a.get("span").and_then(Value::as_str) == Some("series") { Span::Series } else { Span::Game };
            let why = match a.get("why").and_then(Value::as_str) {
                Some("rest") => Why::Rest,
                Some("look") => Why::Look,
                Some("fumble") => Why::Fumble,
                Some("foul") => Why::Foul,
                _ => Why::Struggling,
            };
            Change::Swap { out: out.id, inn, span, why }
        }
    }))
}
