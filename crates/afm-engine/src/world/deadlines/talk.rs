//! What he says to a day as you name it in a talk, and how he comes to tell
//! you of other schools' days (`docs/design/exploding-offers.md`, "In a
//! talk").
//!
//! His answer is his own read, the one that decides on the day
//! ([`super::Weighed`]), never your staff's: so what he says tonight and
//! what he does then agree, as long as nothing changes in between. He never
//! gives his word in it, for people use the time they are given; only an
//! offer that is his number today is a yes today (the recruiting desk's own
//! rule).

use super::yours::{self, Ask, before};
use super::*;
use crate::same::Same;
use crate::world::front_office::offer_read::OfferRead;

/// What he says to a day.
#[derive(Clone, Debug, Default)]
pub(crate) struct Heard {
    /// In the third person, where he stands on it first.
    pub lines: Vec<String>,
    /// As it stands he'd say yes by then.
    pub yes: bool,
}

/// His answer to a day you haven't set yet. `fresh` is where an offer you
/// make in the same line would stand.
pub(crate) fn hear(w: &World, id: u32, by: Date, ask: Ask, fresh: Option<OfferRead>) -> Heard {
    let (Some(i), Some(j)) = (w.person_at(id), fo::program(w)) else { return Heard::default() };
    match before(w, i, j, by, ask, fresh) {
        Ok(b) => Heard { lines: said(w, i, &b.x, &b.wg), yes: b.wg.yes() },
        Err(_) => Heard::default(),
    }
}

/// The same for the day he has from you already.
pub(crate) fn of_yours(w: &World, x: &Deadline) -> Heard {
    let Some(i) = w.person_at(x.id) else { return Heard::default() };
    yours::weigh(w, i, x).map(|r| Heard { lines: said(w, i, x, &r), yes: r.yes() }).unwrap_or_default()
}

/// Where he stands on a day, then what he minds about it: at most three
/// lines.
fn said(w: &World, i: usize, x: &Deadline, r: &Weighed) -> Vec<String> {
    let p = &w.people[i];
    let id = p.player.id;
    let by = date_words(x.by);
    let one = |v: Vec<String>| {
        let k = pick(w.options.seed as u64 ^ (w.today.0 as u64) << 20 ^ 0x7A1C, id, v.len());
        v.into_iter().nth(k).unwrap_or_default()
    };
    let next = r.next.map(|k| w.program_name(k).to_string());
    let home = p.family.decider != Decider::Himself;
    // He asks for more time on it, with his reason.
    let asks = wants_time(w, i, x, r);
    let mut out = vec![if r.yes() {
        match (x.is_extra(), &next) {
            (true, _) => one(vec![
                format!(
                    "What you're adding matters to him. He won't say yes now, but he'll have an answer for you by {by}, and he's leaning your way."
                ),
                format!(
                    "He hears the difference it makes. You'll have his answer by {by}, and he sounds like a man who could say yes."
                ),
            ]),
            (false, None) => one(vec![
                format!(
                    "Yours is the offer he holds, and he doesn't want to lose it. He'll have his answer for you by {by}."
                ),
                format!(
                    "Nobody else has offered him, and he knows what this place is worth. He'll tell you by {by}, and he's leaning your way."
                ),
            ]),
            (false, Some(n)) => one(vec![
                format!(
                    "He doesn't want to lose his place with you. He won't say yes now, but he'll have an answer for you by {by}, and he's leaning your way."
                ),
                format!(
                    "He takes the day seriously. {n} is still in it, but you're where he'd like to be, and he'll tell you by {by}."
                ),
            ]),
        }
    } else if let Some(n) = next.as_ref().filter(|_| r.lead < -0.03) {
        one(vec![
            format!(
                "He's honest with you: {n} is ahead for him, and a day doesn't change that. If it has to be by {by}, he wouldn't count on a yes in your place."
            ),
            format!(
                "He tells you straight that {n} is first with him right now. A yes by {by} isn't likely, and he says so."
            ),
        ])
    } else if asks {
        let why = why_time(w, i, r);
        one(vec![
            format!("He says {by} is soon for him: {why}. He promises nothing."),
            format!(
                "That day doesn't leave him much time: {why}. He tells you so, and he doesn't give his word on anything."
            ),
        ])
    } else {
        one(vec![
            format!("He'll think it over and tell you by {by}. He doesn't say which way he leans."),
            format!("He hears you: you'll have an answer by {by}. He doesn't promise it's a yes."),
        ])
    }];
    // What he minds about it, the loudest first.
    let mut minds: Vec<(f64, String)> = Vec::new();
    if r.push.pride >= 0.008 {
        minds.push((
            r.push.pride / 0.016,
            one(vec![
                "He doesn't like being told when to decide, and he lets you know it.".into(),
                "It rubs him the wrong way to be put on a clock, and you can hear it.".into(),
            ]),
        ));
    }
    if r.push.notice >= 0.025 {
        minds.push((
            r.push.notice / 0.02,
            "So few days for the next four years of his life: he says that isn't fair to him.".into(),
        ));
    }
    if r.belief < 0.4 {
        minds.push(((0.45 - r.belief) / 0.3, doubt(w, i, x)));
    }
    if let Some(n) = next.as_ref().filter(|_| r.push.unseen > 0.0 && !asks) {
        minds.push((
            r.push.unseen / 0.012,
            one(vec![
                format!("He hasn't had his official visit to {n} yet, and he'd like to have it before he decides."),
                format!("He tells you he still wants his official visit to {n}."),
            ]),
        ));
    }
    if r.push.early >= 2.0 * EARLY_WEEK {
        minds.push((
            r.push.early / 0.016,
            "It's early for him to choose, and he'd like his official visit with you first.".into(),
        ));
    }
    if home {
        let who = crate::world::folk::dialogue::decider_words(w, i);
        let has = if who.ends_with("parents") { "have" } else { "has" };
        minds.push((
            r.push.family / 0.012,
            format!("It isn't his call alone: {} {has} the last word.", crate::text::lower_first(who)),
        ));
    }
    minds.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    out.extend(minds.into_iter().take(2).map(|x| x.1));
    out
}

/// Why he doubts your day means it, as he'd put it.
fn doubt(w: &World, i: usize, x: &Deadline) -> String {
    let p = &w.people[i];
    if record(w, x.coach) < 0.5 {
        "He isn't sure you mean it: people say your days have a way of moving.".into()
    } else if rec::recruiting_stars(p) as f64 - usual_stars(w, x.prog) > 0.8 {
        "He doubts you'd walk away from him when the day comes.".into()
    } else if x.left >= 3 {
        format!("He can count: you still have {} places at {}, and he says so.", x.left, p.player.position.name())
    } else {
        "He doesn't know yet what your word on a day is worth.".into()
    }
}

/// He or his people talk with you: the days other schools gave him come up,
/// and you know them from now on.
pub(crate) fn told_you(w: &mut World, id: u32) {
    let mine = fo::program(w);
    let a = w.deadlines.dates.partition_point(|x| x.id < id);
    for x in w.deadlines.dates[a..].iter_mut().take_while(|x| x.id == id) {
        x.known |= x.open() && Some(x.prog) != mine;
    }
}
