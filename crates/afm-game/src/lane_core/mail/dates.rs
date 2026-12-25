//! Letters on a day put on an offer (`docs/design/exploding-offers.md`),
//! each from the store alone (`world::deadlines`):
//!
//! - he, or whoever decides for him, asks you for more time: your answer
//!   decides, and the letter waits until his day;
//! - the morning before your day, when nobody has answered yet;
//! - your day passed without his word: why, and who is next on your board;
//! - the days other schools gave your targets.
//!
//! Only the first needs an answer of its own. The others come once a day,
//! with a row for each recruit when there is more than one.
//!
//! A yes to your day and a target who chose another school have their own
//! memos (`people_mail`), with a line on the day in each.

use std::collections::BTreeMap;

use afm_engine::calendar::text::{date_words, when_words};
use afm_engine::calendar::{Date, day_text, short_text};
use afm_engine::world::background::Decider;
use afm_engine::world::deadlines::yours::{self, Guess};
use afm_engine::world::deadlines::{Deadline, Ends, State, last_on};
use afm_engine::world::front_office::college::{self as desk, VisitKind};
use afm_engine::world::{Stage, World};

use super::super::links;
use super::super::people::Job;
use super::{ABOUT_PLAYER, Mail, PLAYERS, Pen, RECRUITING, act, answer, pos_line};
use crate::lane_frontoffice::college::interest;
use crate::views::{self, TeamRef};

/// The next men named when a place comes back to your board.
const NEXT: usize = 3;

/// The letters for what happened to a date in `from..=to`.
pub(super) fn letters(pen: &mut Pen, from: Date, to: Date) {
    let w = pen.w;
    let TeamRef::College(pi) = pen.me else { return };
    let inside = |d: Date| d >= from && d <= to;
    let [mut heard, mut eve, mut over]: [BTreeMap<Date, Vec<(usize, &Deadline)>>; 3] = Default::default();
    for x in w.deadlines.dates.iter().filter(|x| x.prog == pi || x.known) {
        let Some(k) = views::person_index(w, x.id) else { continue };
        if x.prog != pi {
            if inside(x.set) {
                heard.entry(x.set).or_default().push((k, x));
            }
            continue;
        }
        // One he asked about and nobody has answered; once it is over its
        // own letter says so.
        if let Some(d) = x.asked.filter(|&d| inside(d) && yours::waits(w, x)) {
            asks(pen, k, x, d);
        }
        let before = x.by.add(-1);
        if x.open() && inside(before) && x.set.days_to(x.by) >= 3 && !yours::waits(w, x) {
            eve.entry(before).or_default().push((k, x));
        }
        if let State::Gone(d) = x.state
            && inside(d)
        {
            over.entry(d).or_default().push((k, x));
        }
    }
    for (d, list) in heard {
        rivals(pen, pi, d, &list);
    }
    for (d, list) in eve {
        match list[..] {
            [(k, x)] => tomorrow(pen, k, x, d),
            _ => tomorrow_list(pen, pi, d, &list),
        }
    }
    for (d, list) in over {
        match list[..] {
            [(k, x)] => passed(pen, pi, k, x, d),
            _ => passed_list(pen, pi, d, &list),
        }
    }
}

/// "4-star S Reggie Smith".
fn who(w: &World, k: usize) -> String {
    let p = &w.people[k];
    format!("{} {}", pos_line(w, k), links::player(p.player.id, &p.name))
}

/// What the letter is about, and how loud.
fn about(w: &World, m: &mut Mail, k: usize) {
    let p = &w.people[k];
    m.keys = RECRUITING | PLAYERS;
    m.about = Some((ABOUT_PLAYER, p.player.id));
    m.ids = vec![p.player.id];
    m.loud = if p.stars >= 4 { 2 } else { 1 };
}

/// The same for a letter with a row for each of several recruits.
fn about_all(w: &World, m: &mut Mail, list: &[(usize, &Deadline)]) {
    m.keys = RECRUITING | PLAYERS;
    m.ids = list.iter().map(|(_, x)| x.id).collect();
    m.count = list.len() as u32;
    m.loud = if list.iter().any(|(k, _)| w.people[*k].stars >= 4) { 2 } else { 1 };
}

/// The first cells of a recruit's row.
fn row(w: &World, k: usize) -> Vec<String> {
    let p = &w.people[k];
    vec![links::player(p.player.id, &p.name), p.player.position.name().into()]
}

/// A cell with nothing to say.
fn dash() -> String {
    "\u{2013}".to_string()
}

/// What the day is on, as a cell: his place, or what came on top of it.
fn stake(x: &Deadline) -> String {
    afm_engine::text::upper_first(yours::what(&x.ends))
}

/// What is gone once the day is over, as a clause.
fn after(x: &Deadline) -> String {
    match x.ends {
        Ends::Place => "his place goes to the next man".to_string(),
        Ends::Extra(_) => format!("{} {} off the table", yours::what(&x.ends), yours::is(&x.ends)),
    }
}

/// "Our read: it could go either way."
fn our_read(w: &World, x: &Deadline) -> Option<String> {
    let words = match yours::now(w, x.id)? {
        Guess::Takes => "he says yes by then as it stands",
        Guess::CoinFlip => "it could go either way",
        Guess::Leans => "held to the day, he more likely lets it pass",
        Guess::LetsItGo => "held to the day, he lets it pass",
    };
    Some(format!("Our read: {words}."))
}

/// He, or whoever decides for him, asks for a week more.
fn asks(pen: &mut Pen, k: usize, x: &Deadline, d: Date) {
    let w = pen.w;
    let p = &w.people[k];
    let caller = yours::caller(w, k);
    let subject = match p.family().decider {
        Decider::Himself => format!("{} asks for more time", p.name),
        Decider::Handler => format!("{}'s trainer asks for more time", p.name),
        _ => format!("{}'s family asks for more time", p.name),
    };
    let mut m = pen.memo(&format!("dateask|{}", x.id), d, pen.stamp(d, 21 * 60 + 5), Job::Personnel, subject);
    about(w, &mut m, k);
    let why = w.deadlines.told(x.id, d).unwrap_or("he wants to be sure before he gives his word");
    let day = format!("{} {}", x.by.weekday().name(), date_words(x.by));
    let to = x.by.add(7).min(yours::last_day(w));
    m.body.push(if p.family().decider == Decider::Himself {
        format!(
            "{}, {} called tonight about your date: {why}. He asks for a week more. The date is {day}.",
            pen.dear,
            who(w, k)
        )
    } else {
        format!(
            "{}, {} called tonight about your date for {}: {why}. The ask is a week more. The date is {day}.",
            pen.dear,
            afm_engine::text::lower_first(caller),
            who(w, k)
        )
    });
    m.body.extend(our_read(w, x));
    let gone = after(x);
    let rule = yours::extend_rule(w, x.id);
    if to > x.by && rule.is_ok() {
        m.body.push(match x.ends {
            Ends::Place => format!(
                "More time costs your word nothing when they ask for it, and they remember who gave it. But your class goes on holding his place, so until {} nobody else can have it.",
                date_words(to)
            ),
            Ends::Extra(_) => format!(
                "More time costs your word nothing when they ask for it, and they remember who gave it. Until {} {} {} still his.",
                date_words(to),
                yours::what(&x.ends),
                yours::is(&x.ends)
            ),
        });
        m.answers.push(answer(
            &format!("Give him until {}", day_text(to)),
            "The day moves back. It costs nothing, since they asked, and his family remembers it.",
            act::DATE_TIME,
            x.id,
        ));
    } else {
        // Signing day is next, or your staff runs the board now.
        m.body.extend(rule.err());
    }
    m.answers.push(answer(
        "The date stands",
        &format!("He decides by {}, or {gone}.", day_text(x.by)),
        act::DATE_STANDS,
        x.id,
    ));
    m.answer_by = Some(x.by);
    m.if_not = format!("The date stands: without his word by {}, {gone}.", day_text(x.by));
    m.loud = 2;
    pen.out.push(m);
}

/// The morning before your day: how it looks, and what there is still time
/// for.
fn tomorrow(pen: &mut Pen, k: usize, x: &Deadline, d: Date) {
    let w = pen.w;
    let TeamRef::College(pi) = pen.me else { return };
    let subject = format!("Tomorrow is {}'s day", w.people[k].name);
    let mut m = pen.memo("dateeve", d, pen.stamp(d, 7 * 60 + 20), Job::Personnel, subject);
    about(w, &mut m, k);
    m.body.push(format!(
        "{}, your date for {} runs out tomorrow night, {}. Without his word by then, {}.",
        pen.dear,
        who(w, k),
        date_words(x.by),
        after(x)
    ));
    m.body.extend(our_read(w, x));
    let next = if x.ends == Ends::Place { next_men(w, pi, k) } else { Vec::new() };
    m.body.push(match yours::now(w, x.id) {
        Some(Guess::Takes) => "Nothing more is needed from us today but to be easy to reach.".to_string(),
        Some(Guess::CoinFlip) => "A call from you today can tip it.".to_string(),
        _ if next.is_empty() => {
            "A call from you today is the last thing left to try, and nobody is lined up behind him.".to_string()
        }
        _ => format!("A call from you today is the last thing left to try. Behind him: {}.", next.join("; ")),
    });
    if x.stands {
        m.body.push("They asked for more time, and you told them the date stands.".to_string());
    } else if yours::extend_rule(w, x.id).is_ok() {
        m.body.push(
            "The day can still move, in his file, but nobody asked for it: a date that moves is believed less the next time."
                .to_string(),
        );
    }
    pen.out.push(m);
}

/// Several of your dates run out tomorrow: a row each, with our read and
/// the next man at his spot.
fn tomorrow_list(pen: &mut Pen, pi: usize, d: Date, list: &[(usize, &Deadline)]) {
    let w = pen.w;
    let subject = format!("{} of your dates run out tomorrow", list.len());
    let mut m = pen.memo("dateeve", d, pen.stamp(d, 7 * 60 + 20), Job::Personnel, subject);
    about_all(w, &mut m, list);
    m.body.push(format!(
        "{}, your dates for these recruits run out tomorrow night, {}. {}",
        pen.dear,
        date_words(d.add(1)),
        if list.iter().all(|(_, x)| x.ends == Ends::Place) {
            "Whoever hasn't given his word by then loses his place to the next man on your board."
        } else {
            "Whoever hasn't given his word by then loses what his row names."
        }
    ));
    m.table =
        vec![["Player", "Pos", "What ends", "Our read", "Next at his spot"].iter().map(|x| x.to_string()).collect()];
    let reads: Vec<Option<Guess>> = list.iter().map(|(_, x)| yours::now(w, x.id)).collect();
    for (&(k, x), read) in list.iter().zip(&reads) {
        let mut cells = row(w, k);
        let read = read.map_or_else(dash, |g| {
            match g {
                Guess::Takes => "Says yes by then",
                Guess::CoinFlip => "Could go either way",
                Guess::Leans => "More likely lets it pass",
                Guess::LetsItGo => "Lets it pass",
            }
            .to_string()
        });
        let next = if x.ends == Ends::Place { next_men(w, pi, k).into_iter().next() } else { None };
        cells.extend([
            stake(x),
            if x.stands { format!("{read}; you turned down more time") } else { read },
            next.unwrap_or_else(dash),
        ]);
        m.table.push(cells);
    }
    let any = |of: &[Guess]| reads.iter().flatten().any(|g| of.contains(g));
    m.body.push(
        if any(&[Guess::CoinFlip]) {
            "A call from you today can tip the ones that could go either way."
        } else if any(&[Guess::Leans, Guess::LetsItGo]) {
            "A call from you today is the last thing left to try with the ones who would let it pass."
        } else {
            "Nothing more is needed from us today but to be easy to reach."
        }
        .to_string(),
    );
    if list.iter().any(|(_, x)| yours::extend_rule(w, x.id).is_ok()) {
        m.body.push(
            "A day can still move, in his file, but one that moves without being asked for is believed less the next time."
                .to_string(),
        );
    }
    pen.out.push(m);
}

/// The day passed: why, and whose place it is now.
fn passed(pen: &mut Pen, pi: usize, k: usize, x: &Deadline, d: Date) {
    let w = pen.w;
    let name = &w.people[k].name;
    let mut m =
        pen.memo("dateover", d, pen.stamp(d, 21 * 60 + 25), Job::Personnel, format!("{name} lets your date pass"));
    about(w, &mut m, k);
    let why = w.deadlines.told(x.id, d).map_or(String::new(), |t| format!(": {t}"));
    m.body.push(format!("{}, {} didn't give you his word by {}{why}.", pen.dear, who(w, k), date_words(x.by)));
    if x.is_extra() {
        m.body.push(format!(
            "{} {} off the table, as you told him, and your offer stands at what it was. The race goes on.",
            afm_engine::text::upper_first(yours::what(&x.ends)),
            yours::is(&x.ends)
        ));
        pen.out.push(m);
        return;
    }
    m.body.push(
        "The offer went with the day, as you told him, and his place is open again. He stays on your board without one."
            .to_string(),
    );
    let next = next_men(w, pi, k);
    if next.is_empty() {
        m.body.push(format!(
            "Nobody else at {} is on your board and still open: the place needs a name.",
            w.people[k].player.position.name()
        ));
    } else {
        m.body.push(format!("Next at {} on your board: {}.", w.people[k].player.position.name(), next.join("; ")));
    }
    pen.out.push(m);
}

/// Several recruits let your dates pass on one day: a row each, with why
/// and who is next.
fn passed_list(pen: &mut Pen, pi: usize, d: Date, list: &[(usize, &Deadline)]) {
    let w = pen.w;
    let subject = format!("{} recruits let your dates pass", list.len());
    let mut m = pen.memo("dateover", d, pen.stamp(d, 21 * 60 + 25), Job::Personnel, subject);
    about_all(w, &mut m, list);
    m.body.push(format!("{}, these recruits didn't give you their word by {}.", pen.dear, date_words(d)));
    let places = list.iter().filter(|(_, x)| x.ends == Ends::Place).count();
    m.body.push(
        if places == list.len() {
            "The offers went with the day, as you told them, and their places are open again. They stay on your board without one."
        } else if places == 0 {
            "What the rows name is off the table, as you told them, and your offers stand at what they were. The races go on."
        } else {
            "What the rows name is gone, as you told them. A man who lost his place stays on your board without an offer; for the others your offer stands at what it was."
        }
        .to_string(),
    );
    m.table = vec![["Player", "Pos", "Why", "What ended", "Next at his spot"].iter().map(|x| x.to_string()).collect()];
    for &(k, x) in list {
        let mut cells = row(w, k);
        cells.push(w.deadlines.told(x.id, d).map_or_else(dash, afm_engine::text::upper_first));
        cells.push(stake(x));
        cells.push(if x.is_extra() {
            dash()
        } else {
            next_men(w, pi, k).into_iter().next().unwrap_or_else(|| "Nobody else is open".to_string())
        });
        m.table.push(cells);
    }
    pen.out.push(m);
}

/// The next recruits at his position on your board, in its order: the ones
/// nobody has yet, then the ones committed elsewhere. A man who just let
/// your date pass is not one of them.
fn next_men(w: &World, pi: usize, k: usize) -> Vec<String> {
    let him = &w.people[k];
    let mut next: Vec<(bool, String)> = w
        .front_office
        .college
        .board
        .iter()
        .filter(|t| t.id != him.player.id && t.pulled.is_none())
        .filter(|t| t.offered.is_some() || yours::again(w, t.id).is_none())
        .filter_map(|t| {
            let p = &w.people[views::person_index(w, t.id)?];
            let open = p.stage == Stage::HighSchool
                && p.class_of == him.class_of
                && p.player.position == him.player.position
                && p.cal.signed.is_none()
                && p.cal.commit.is_none_or(|c| c.0 != pi);
            open.then(|| {
                let has = if t.offered.is_some() { "holds your offer" } else { "no offer from you yet" };
                let where_ = match p.cal.commit {
                    Some(c) => format!("committed to {}, {has}", w.program_name(c.0)),
                    None => has.to_string(),
                };
                (p.cal.commit.is_some(), format!("{} ({where_})", links::player(t.id, &p.name)))
            })
        })
        .collect();
    next.sort_by_key(|x| x.0);
    next.into_iter().take(NEXT).map(|x| x.1).collect()
}

/// The days other schools gave your targets, as you heard them that
/// evening: whose, until when, where you stand with him and whether a visit
/// still fits before it.
fn rivals(pen: &mut Pen, pi: usize, d: Date, list: &[(usize, &Deadline)]) {
    let w = pen.w;
    let one = list.len() == 1;
    let subject = match list {
        [(k, x)] if x.is_extra() => {
            format!("{} raises for {} until {}", w.program_name(x.prog), w.people[*k].name, short_text(x.by))
        }
        [(k, x)] => format!("{} gives {} until {}", w.program_name(x.prog), w.people[*k].name, short_text(x.by)),
        _ => format!("{} of your targets have a date elsewhere", list.len()),
    };
    let mut m = pen.memo("daterivals", d, pen.stamp(d, 20 * 60 + 40), Job::Personnel, subject);
    m.keys = RECRUITING | PLAYERS;
    m.ids = list.iter().map(|(_, x)| x.id).collect();
    m.count = list.len() as u32;
    let offered =
        |id: u32| w.front_office.college.board.iter().any(|t| t.id == id && t.offered.is_some() && t.pulled.is_none());
    // The first official visit to you that is still open before the day,
    // for a man who hasn't had his.
    let visit = |k: usize, x: &Deadline| {
        let had = w.people[k].cal.visits.iter().any(|v| v.0 == pi && v.2 == afm_engine::world::Visit::Official);
        if had {
            return "had his".to_string();
        }
        if let Some(v) = w.front_office.college.visits.iter().find(|v| {
            v.id == x.id && v.kind == VisitKind::Official && v.state == desk::VisitState::Set && v.date >= w.today
        }) {
            return format!("set for {}", day_text(v.date));
        }
        match desk::visit_dates(w, x.id, VisitKind::Official).first() {
            Some((v, _)) if *v <= x.by => format!("fits on {}", day_text(*v)),
            _ => "none fits before it".to_string(),
        }
    };
    if one {
        let (k, x) = list[0];
        about(w, &mut m, k);
        let him = matches!(w.people[k].family().decider, Decider::Himself);
        m.body.push(format!(
            "{}, {} told us tonight{}: {} That is {}.",
            pen.dear,
            if him { who(w, k) } else { format!("the family of {}", who(w, k)) },
            if him { "" } else { " how it stands" },
            yours::rival_words(w, x),
            when_words(x.by, d)
        ));
        let v = visit(k, x);
        let it = interest(w, pi, k, offered(x.id));
        m.body.push(format!(
            "Where we stand with him: {}. His official visit to us: {v}.",
            afm_engine::text::lower_first(&it.words)
        ));
        let school = w.program_name(x.prog);
        m.body.push(match it.leader {
            Some(l) if l == pi => {
                "He has us first. The day only works against us if he thinks our place can run out too: tell him it's there."
                    .to_string()
            }
            Some(l) if l == x.prog => format!(
                "{school} is first with him, so its day suits it. Only something new changes his mind before then: a visit, a call from you, or more from us."
            ),
            _ => format!("{school} isn't first with him either. If he lets the day pass, it is out of the way."),
        });
    } else {
        m.body.push(format!(
            "{}, these recruits on your board were given a day by another school, as their people told us tonight:",
            pen.dear
        ));
        m.table = vec![vec![
            "Player".into(),
            "Pos".into(),
            "School".into(),
            "Until".into(),
            "Where we stand".into(),
            "Official visit to us".into(),
        ]];
        for &(k, x) in list {
            let p = &w.people[k];
            let school = links::team(w, TeamRef::College(x.prog));
            m.table.push(vec![
                links::player(x.id, &p.name),
                p.player.position.name().into(),
                if x.is_extra() { format!("{school}, its best number") } else { school },
                day_text(x.by),
                interest(w, pi, k, offered(x.id)).words,
                visit(k, x),
            ]);
        }
        m.body.push(
            "Each day makes that recruit choose sooner. A visit before then, your own call or more from us is how we stay in it."
                .to_string(),
        );
    }
    pen.out.push(m);
}

/// The line on your day in the memo of his commitment to you.
pub(super) fn yes_line(w: &World, id: u32, pi: usize, d: Date) -> Option<String> {
    let x = last_on(w, id, pi).filter(|x| x.state == State::Yes(d))?;
    Some(yours::yes_line(w, x))
}

/// The same as the first of his reasons in the letter that lists a day's
/// commitments, and whether your day pressed him into it.
pub(super) fn yes_reason(w: &World, id: u32, pi: usize, d: Date) -> Option<(String, bool)> {
    let x = last_on(w, id, pi).filter(|x| x.state == State::Yes(d))?;
    let day = date_words(x.by);
    Some(if x.was_pressed() {
        (format!("Your date of {day} pushed him"), true)
    } else {
        (format!("He was ready by your date of {day}"), false)
    })
}

/// Whether offering him again today would cost your word on dates: his
/// place went with one not long ago.
pub(super) fn too_soon(w: &World, id: u32) -> bool {
    yours::again(w, id).is_some()
}

/// The line on the days that ran when he chose another school: the one its
/// staff gave him, and yours.
pub(super) fn lost_line(w: &World, id: u32, to: usize, pi: usize, d: Date) -> Option<String> {
    let theirs = last_on(w, id, to).filter(|x| x.state == State::Yes(d)).map(|x| {
        let school = w.program_name(to);
        let by = date_words(x.by);
        let what = if x.is_extra() { "had its best number out until" } else { "had given him until" };
        if x.was_pressed() {
            format!(
                "{school} {what} {by}, and he didn't want to lose it. A yes like that is softer for a while: he may still take our call."
            )
        } else {
            format!("{school} {what} {by}, and he was ready.")
        }
    });
    let ours = last_on(w, id, pi)
        .filter(|x| x.state == State::Elsewhere(d))
        .map(|x| format!("You had given him until {}.", date_words(x.by)));
    let lines: Vec<String> = [theirs, ours].into_iter().flatten().collect();
    (!lines.is_empty()).then(|| lines.join(" "))
}
