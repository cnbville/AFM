//! Donors on the mind (lane MT1 of `docs/design/talk-understanding.md`,
//! sections 5, 6, 7 and 9).
//!
//! A typed line to one of your college's boosters, in a sit-down or a
//! booster meeting, is one call to his own mind, on the same steps as your
//! players' (`super::player`). This file gives what is his: the talk's
//! frame (`mind_donor::frame`: his means, what he can decide, his dates),
//! his picture (who he is, the program's money and drive, the recruits his
//! money could wait on, his own book and the rules of the era), the words
//! "Heard as" uses for what he booked, and the stand-in mind for the
//! browser build.
//!
//! What he decides is carried out by the world (`mind_donor::carry_out`):
//! each part of his money onto his book once, given at once or held on its
//! condition. Sizes are proposed, not confirmed.

use afm_engine::calendar::Date;
use afm_engine::world::World;
use afm_engine::world::capital::book::{self, Gift, Part, State, Way};
use afm_engine::world::capital::donors::{Money, ROOMS};
use afm_engine::world::folk;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::mind::{Decision, Frame, Move, Turn, WordState, spoken};
use afm_engine::world::folk::persona::mind_donor as md;
use afm_engine::world::folk::persona::room::{Channel, Room};
use afm_engine::world::folk::persona::speech;
use afm_engine::world::folk::persona::talk::{self, between, leverage, who};
use afm_engine::world::folk::scene::{Kind, Scene};
use serde_json::{Value, json};

use super::Picture;
use crate::Game;
use crate::live_talk::persona::cards;

/// Whose mind plays a scene's typed lines, when it is a donor's: a
/// sit-down or a booster meeting with one of your college's boosters who
/// is a donor, while the mind is on (the takeover's locker room test keeps
/// its own route). A talk begun on the old route stays on it.
pub fn plays(g: &Game, s: &Scene) -> Option<Them> {
    if !(g.ai.minds && g.ai.persona_talks) || !matches!(s.kind, Kind::Sitdown | Kind::Booster) {
        return None;
    }
    if folk::backers::is_pass_test(s) {
        return None;
    }
    let w = g.world.as_ref()?;
    if talk::store::open(w, s.id).is_some_and(|o| o.lines > 0) {
        return None;
    }
    let him = afm_engine::world::folk::persona::office::across(w, s)?;
    md::donor_of(w, him).map(|_| him)
}

/// The talk's frame (`mind_donor::frame`).
pub fn frame(w: &World, him: Them, coach_lines: Vec<String>) -> Option<Frame> {
    md::frame(w, him, coach_lines)
}

/// Dollars as people say them: "$250,000", "$1.5 million".
pub fn dollars(x: f64) -> String {
    let x = x.max(0.0);
    if x >= 1e6 {
        let m = format!("{:.1}", x / 1e6);
        format!("${} million", m.trim_end_matches(".0"))
    } else {
        let n = x.round() as u64;
        let s = n.to_string();
        let mut out = String::new();
        for (k, c) in s.chars().enumerate() {
            if k > 0 && (s.len() - k).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        format!("${out}")
    }
}

fn name_of(w: &World, id: u32) -> String {
    folk::person(w, id).map_or_else(|| "the recruit".to_string(), |i| w.people[i].name.clone())
}

fn room_name(r: Option<u8>) -> String {
    r.and_then(|r| ROOMS.get(r as usize)).map_or_else(|| "the building".to_string(), |x| format!("the {x}"))
}

/// One part of his money in words.
fn part_words(w: &World, p: &Part) -> String {
    let mut x = match p.way {
        Way::Now => format!("{} to the collective now", dollars(p.amount)),
        Way::Yearly => format!("{} a year to the collective for {} years", dollars(p.amount), p.years),
        Way::Pledge if p.years > 1 => {
            format!("a pledge of {} to {} over {} years", dollars(p.amount), room_name(p.room), p.years)
        }
        Way::Pledge => format!("a pledge of {} to {}", dollars(p.amount), room_name(p.room)),
    };
    if let Some(wt) = p.waits {
        x.push_str(&format!(", waiting on {} signing with the program by {}", name_of(w, wt.recruit), spoken(wt.by)));
    }
    x
}

/// A gift on his book in words, for his picture.
fn gift_words(w: &World, g: &Gift) -> String {
    let what = part_words(w, &Part { waits: None, ..g.part });
    match (g.state, g.part.waits) {
        (State::Held, Some(wt)) => format!(
            "On {} you set aside {what}, waiting on {} signing with the program by {}: not given yet",
            spoken(g.made),
            name_of(w, wt.recruit),
            spoken(wt.by)
        ),
        (State::Freed, Some(wt)) => format!(
            "On {} you set aside {what}, waiting on {} signing; he didn't, so the money stayed yours",
            spoken(g.made),
            name_of(w, wt.recruit)
        ),
        _ if g.part.way == Way::Yearly => {
            format!("On {} you gave {what}; {} of the {} years paid so far", spoken(g.made), g.paid_years, g.part.years)
        }
        _ => format!("On {} you gave {what}", spoken(g.made)),
    }
}

/// The rules about money in college football as a booster knows them on
/// a day (the real ones by era).
fn rules(today: Date) -> String {
    let nil = Date::ymd(2021, 7, 1);
    let injunction = Date::ymd(2024, 2, 23);
    let house = Date::ymd(2025, 7, 1);
    let mut out = vec![
        "You are a booster: NCAA rules forbid boosters from contacting recruits or their families to recruit them. The coaches recruit."
            .to_string(),
        "A gift to a building is a gift to the school. You can set any condition on your own gift, and the school can take it or not."
            .to_string(),
    ];
    if today < nil {
        out.push(
            "College players can't be paid. Money or benefits from a booster to a recruit or a player break NCAA rules, and the program pays for it if it comes out."
                .into(),
        );
    } else if today < injunction {
        out.push(
            "Since July 2021 players may earn money from their name, image and likeness (NIL), much of it through the program's collective. NCAA rules forbid NIL money used to induce a recruit to choose a school: money that rides on a recruit signing is an inducement, and the program pays for it if it comes out."
                .into(),
        );
    } else if today < house {
        out.push(
            "Players earn money from their name, image and likeness (NIL), much of it through the program's collective. Since a court order in February 2024 the NCAA doesn't enforce its rules against NIL money in recruiting."
                .into(),
        );
    } else {
        out.push(
            "Since July 2025 schools pay their players directly from their own revenue, up to a cap. Players still earn NIL money from collectives and businesses, and the College Sports Commission reviews those deals for a real business purpose at a fair rate."
                .into(),
        );
    }
    out.join("\n")
}

/// His picture (section 5): what a booster of your college knows today.
pub fn picture(w: &World, him: Them, opening: &[String]) -> Picture {
    let Some((donor, p)) = md::donor_of(w, him) else { return Picture::default() };
    let Some(d) = w.capital.donor(donor) else { return Picture::default() };
    let m = md::means(w, donor, p);
    let room = Room { channel: Channel::Phone, present: Vec::new() };
    let wh = who::who(w, him, &room);
    let you = folk::scene::your_name(w);
    let school = w.program_name(p).to_string();

    // Who he is. His giving comes from his own book below, never the
    // card's yearly figure (section 2.6).
    let mut who_lines = vec![cards::person(w, him)];
    let own: Vec<&str> =
        wh.background.split("; ").filter(|x| !x.starts_with("you give the program about") && !x.is_empty()).collect();
    if !own.is_empty() {
        who_lines.push(afm_engine::text::upper_first(&own.join("; ")));
    }
    who_lines.push(format!("You are {}.", d.age(w.today.parts().0)));
    who_lines.push(match d.money {
        Money::Old => "Your money is family money, a business two generations old: you move in circles and hear what your friends hear.".into(),
        Money::New => "You made your money yourself: you keep your own counsel.".into(),
    });
    if d.alum {
        who_lines.push(format!("You graduated from {school}."));
    }
    who_lines.extend(wh.personality.iter().cloned());
    who_lines.extend(speech::habits(w, him, &you).into_iter().map(|x| format!("How you talk: {x}")));

    // His situation: his hand with the program, the program's money and
    // the recruits it is after.
    let mut sit = Vec::new();
    if let Some(l) = leverage::read(w, None, him) {
        sit.extend(l.facts());
    }
    if let Some(prog) = w.programs.get(p)
        && m.collective
    {
        sit.push(format!(
            "The program's collective pays its players for their name, image and likeness. It has {} to spend this money year.",
            dollars(prog.collective.budget)
        ));
    }
    if let Some(k) = afm_engine::world::capital::drive::open_drive(&w.capital, p)
        && !m.rooms.is_empty()
    {
        let dr = &w.capital.drives[k];
        let rooms: Vec<&str> = m.rooms.iter().map(|r| r.1.as_str()).collect();
        sit.push(format!(
            "The program's drive for a new {} is asking for gifts now: goal {}, raised {}. Its rooms: {}.",
            dr.kind,
            dollars(dr.goal),
            dollars(afm_engine::world::capital::drive::raised(&w.capital, dr)),
            rooms.join(", ")
        ));
    }
    if !m.recruits.is_empty() {
        let mut r = vec!["The recruits of the coming class the program is after, as you follow them:".to_string()];
        for (id, name) in &m.recruits {
            let Some(i) = folk::person(w, *id) else { continue };
            let x = &w.people[i];
            let pos = afm_engine::text::lower(x.player.position.name());
            let stars = if x.stars > 0 { format!("a {}-star ", x.stars) } else { "a ".to_string() };
            let at = match x.cal.commit {
                Some(c) if c.0 == p => "committed to the program",
                Some(_) => "committed elsewhere",
                None => "not committed",
            };
            r.push(format!("- {name}, {stars}{pos}, {at}"));
        }
        sit.push(r.join("\n"));
    }
    if !opening.is_empty() {
        sit.push(format!("How this conversation began:\n{}", opening.join("\n")));
    }

    // Him and the coach: who the coach is, their history, his notes, the
    // words between them and what he decided before.
    let mut btw = vec![format!("The coach: {}.", cards::coach(w))];
    let style = cards::coach_style(w, him, "you", "have");
    if !style.is_empty() {
        btw.push(format!("How the coach talks: {style}."));
    }
    btw.extend(between::words(w, him));
    let mm = &w.folk.live.persona.minds;
    let mut notes: Vec<_> = mm.notes.iter().filter(|n| n.with == him).collect();
    notes.sort_by_key(|n| n.ticket);
    for n in notes.iter().rev().take(4).rev() {
        btw.push(format!("Your own note after talking with him on {}: {}", spoken(n.day), n.words));
    }
    for wd in mm.words.iter().filter(|x| x.with == him) {
        let q = wd.quote.trim();
        btw.push(match (wd.state, wd.judged) {
            (WordState::WentBack, _) => format!("The coach went back on his word to you: \"{q}\""),
            (_, Some(true)) => format!("The coach gave you his word on {}, and it held: \"{q}\"", spoken(wd.day)),
            (_, Some(false)) => {
                format!("The coach gave you his word on {}, and it didn't hold: \"{q}\"", spoken(wd.day))
            }
            (WordState::Open, None) => format!("The coach gave you his word on {}: \"{q}\"", spoken(wd.day)),
            _ => continue,
        });
    }
    let mut past: Vec<&Decision> = mm.decisions.iter().filter(|x| x.with == him && !x.replaced).collect();
    past.sort_by_key(|x| x.ticket);
    for x in past.iter().rev().take(3).rev() {
        let mut t = format!("On {} you decided to {}", spoken(x.day), x.mv.key().replace('_', " "));
        if let Some(wt) = x.wait.as_ref() {
            t.push_str(&format!(", waiting to see {} until {}", wt.to_see.trim_end_matches('.'), spoken(wt.last)));
        }
        if !x.reason.is_empty() {
            t.push_str(&format!(": {}", x.reason.trim_end_matches('.')));
        }
        btw.push(t);
    }

    // His money: his book here, what he has left, and how a decision
    // carries it.
    let mut money = Vec::new();
    for g in book::of(w, donor, p as u32) {
        if g.part.way == Way::Pledge && g.pledge.is_some() {
            continue;
        }
        money.push(gift_words(w, g));
    }
    for x in w.capital.pledges.iter().filter(|x| x.donor == donor && x.program == p as u32) {
        let when = x.made.map_or_else(String::new, |d| format!("On {} y", spoken(d)));
        let lead = if when.is_empty() { "Y".to_string() } else { when };
        money.push(format!(
            "{lead}ou pledged {} to {}: {} paid so far",
            dollars(x.total),
            room_name(x.room),
            dollars(x.paid)
        ));
    }
    if money.is_empty() {
        money.push(format!("You have no gift on the books at {school} in recent years."));
    }
    money.push(format!(
        "What you could still give {school} over the next five years, as you know your own means: about {}. That figure is yours alone; you say it only if you choose to.",
        dollars(md::round_money(m.left))
    ));
    money.push(
        "When you decide to give, the decision's money lists every part of it: the amount in dollars (for a yearly gift, what you give each year), the way (now: a gift to the collective today; yearly: to the collective each year for its years, 2 to 5; pledge: a gift to a room of the drive, paid over its years, 5 at most), the room's name for a pledge, and the recruit's full name when the money waits on him signing with the program, else null. Money that waits on a recruit is given only if he signs by the signing day; if he doesn't, it stays yours. A figure you say aloud is one your money holds."
            .into(),
    );
    money.push(
        "Coach_word's will_sign names a recruit only when the coach gives you his word that this recruit will sign with the program; otherwise it is null. A word that only depends on a recruit signing, as in what happens if he signs, has will_sign null and its condition is if_recruit_signs.".into(),
    );

    Picture {
        who: who_lines.join("\n"),
        situation: sit.join("\n"),
        life: String::new(),
        between: btw.join("\n"),
        rules: rules(w.today),
        money: money.join("\n"),
    }
}

/// A part of his money as sent back to him with the talk so far.
pub fn part_json(w: &World, p: &Part) -> Value {
    json!({
        "amount": p.amount,
        "way": p.way.key(),
        "years": p.years,
        "room": p.room.and_then(|r| ROOMS.get(r as usize)).map(|x| x.to_string()),
        "recruit": p.waits.map(|wt| name_of(w, wt.recruit)),
    })
}

/// "Heard as" for what a donor decided; None for anyone else's decision.
pub fn decided_words(w: &World, d: &Decision) -> Option<String> {
    if !matches!(d.with, Them::Cast(..)) {
        return None;
    }
    Some(match d.mv {
        m if m.gives() => {
            let parts: Vec<String> = d.money.iter().map(|p| part_words(w, p)).collect();
            format!("He decided to give: {}.", parts.join("; "))
        }
        Move::HoldOff => match d.wait.as_ref() {
            Some(wt) => format!(
                "He decided to hold off, waiting to see {}, until {}.",
                afm_engine::text::lower_first(wt.to_see.trim_end_matches('.')),
                spoken(wt.last)
            ),
            None => "He decided to hold off.".into(),
        },
        Move::Refuse => "He decided: no to what you asked.".into(),
        m => format!("He decided: {}.", m.words()),
    })
}

/// "Heard as" for your word to a donor: judged on a recruit signing, or
/// kept as said.
pub fn word_words(w: &World, t: &Turn) -> Vec<String> {
    let m = &w.folk.live.persona.minds;
    let Some(wd) = t.word.and_then(|k| m.words.get(k as usize)).filter(|wd| wd.source == t.source) else {
        return Vec::new();
    };
    vec![match wd.recruit {
        Some(wt) => format!(
            "The game judges it on {} signing with you by {}: kept if he does, a broken word on his memory of you if he doesn't.",
            name_of(w, wt.recruit),
            spoken(wt.by)
        ),
        None => "It is kept as you said it: the game holds no fact to judge it by.".into(),
    }]
}

/// The browser build's stand-in donor (`AFM_AI_FAKE=1`): a line that asks
/// him to give gets a tenth of what he has left, now to the collective (or
/// pledged, before the NIL era); anything else decides nothing.
pub fn stand_in(frame: &Frame, line: &str) -> Value {
    let low = line.to_lowercase();
    let asks = low.contains("give") || low.contains("donat") || low.contains('$');
    let m = frame.means.as_ref();
    let amount = m.map_or(0.0, |m| (m.left / 10.0 / 1000.0).floor() * 1000.0);
    let way = if frame.moves.contains(&Move::Give) {
        Some(("give", "now"))
    } else if frame.moves.contains(&Move::Pledge) {
        Some(("pledge", "pledge"))
    } else {
        None
    };
    let decision = match way {
        Some((mv, way)) if asks && amount >= 1000.0 => json!({
            "move": mv, "terms": "", "reason": "the coach asked me straight", "wait": null,
            "money": [{ "amount": amount, "way": way, "years": 1, "room": null, "recruit": null }],
        }),
        _ => Value::Null,
    };
    let v = json!({
        "line": if decision.is_null() { "Good to see you, Coach. Tell me more." } else { "Count me in, Coach." },
        "note": "He asked me straight.",
        "decision": decision,
        "coach_word": null,
        "my_word": null,
        "claims": [],
        "standing": { "trust": "higher", "trust_by": "a little", "mood": "same", "mood_by": "none" },
        "motive": null,
        "came_across": { "heat": "calm", "language": "clean", "aimed_at": "the work", "care": "some", "style": "told" }
    });
    afm_ai::fake::body(&v.to_string(), 900, 60)
}

#[cfg(test)]
#[path = "donor_tests.rs"]
mod tests;
