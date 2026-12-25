//! "He's suspended", said to the press, is your ruling. Until 2026-12-25 only
//! the press room's own question about a police case ruled on him; the same
//! words in a news story (a post, a broken rule, an arrest) moved his mood
//! and suspended nobody. Now both ask here: what you can say about him
//! today that holds (`word`), and what saying it does (`carry`), which is
//! the office's own ruling (`rules::carry_out`): fair against what he did,
//! consistent with the last man, on file, in his stories and on the news.
//!
//! At a school it is an indefinite suspension, on his arrest while a case
//! runs, else on conduct. A club has no such thing: past an arrest it
//! deactivates him for a game while the league looks into it, for anything
//! else it suspends him a game for conduct detrimental to the team.
//!
//! It is on the table only when it is yours to give and would be true: you
//! run the team, he is on it and plays, his court day isn't waiting for you
//! in your office, and nobody has already punished him for it (one act, one
//! punishment). Otherwise the firm answer suspends nobody and says so.
//!
//! Which ruling each level gives, the words and one game at a club are
//! Claude's (proposed, not confirmed).

use super::Team;
use super::arrests;
use super::rules::{self, Over, Response, RuleKind};
use super::scene::{self, Kind, Scene};
use crate::calendar::Level;
use crate::world::World;

/// What the press is asking about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum About {
    /// His police case.
    Case,
    /// A team rule he broke.
    Rule,
    /// Something he posted.
    Post,
}

/// A suspension you can announce today.
#[derive(Clone, Debug)]
pub(crate) struct Word {
    resp: Response,
    over: Over,
    due: i32,
    his_due: i32,
    /// Said after "He" or his name: "is suspended indefinitely while a DUI
    /// plays out".
    says: String,
}

impl Word {
    /// The answer, about `who` ("He", "Jalen Ross").
    pub fn line(&self, who: &str) -> String {
        format!("{who} {}. We hold our players to a standard.", self.says)
    }
}

/// The firm answer when there is no suspension to announce.
pub(crate) fn firm(who: &str) -> String {
    format!("{who} let this team down, and he knows it. We hold our players to a standard.")
}

/// Under the answer that suspends him, and under the one that doesn't.
pub(crate) const HINT: &str = "This is your ruling, and he hears it from the TV first.";
pub(crate) const HINT_FIRM: &str = "Firm in public; he hears it from the TV first. It suspends nobody.";

/// The suspension you can announce for him today, or none when the words
/// would not hold.
pub(crate) fn word(w: &World, id: u32, about: About) -> Option<Word> {
    let team = Team::run(w)?;
    let i = super::person(w, id).filter(|i| team.roster(w).contains(i))?;
    let held = arrests::held_since(w, id).is_some();
    let pro = w.people[i].pro.as_ref();
    if pro.is_some_and(|c| c.suspended > 0 || c.exempt > 0) || rules::sitting(w, id, w.today) && !held {
        return None;
    }
    if arrests::court_waiting(w, id) {
        return None;
    }
    let club = matches!(team.level(), Level::Nfl);
    let case = arrests::running(w, id).filter(|_| about == About::Case);
    if let Some(c) = case {
        let ruled = arrests::last_ruling(w, id, c.opened);
        // The union would call a second punishment for one act what it is.
        if club && ruled.is_some_and(|r| r.response != Response::Wait) {
            return None;
        }
        let games = if club { 0 } else { arrests::served(w, team, id, ruled).clamp(0, u8::MAX as i32) as u8 };
        let (due, his_due) = arrests::dues(w, team.level(), i, &c);
        return Some(Word {
            resp: if club { Response::BenchGame } else { Response::Indefinite },
            says: if club {
                "won't play in our next game while the league looks into it".into()
            } else {
                format!("is suspended indefinitely while {} plays out", c.what)
            },
            over: Over::Arrest { charge: c.what, case: c.opened, court: false, held: games },
            due,
            his_due,
        });
    }
    // A man held for his arrest is ruled on for that. A case that is over, or
    // with the league, was ruled on there, and so was a matter somebody
    // already gave him games for.
    let courts = &w.folk.courts;
    let past = about == About::Case && courts.open.iter().chain(&courts.closed).any(|c| c.id == id);
    let paid = about != About::Post && w.folk.offfield.matters.get(&id).is_some_and(|m| m.games > 0);
    if held || past || paid {
        return None;
    }
    // The break your staff brought you, when you haven't ruled on it.
    let open = w.folk.cases.iter().rev().find(|v| about == About::Rule && v.id == id && v.kind == RuleKind::Conduct);
    let prior = open.map_or_else(|| rules::breaks(w, id), |v| v.prior);
    let due = rules::rule_due(RuleKind::Conduct, prior);
    Some(Word {
        resp: if club { Response::Suspend(1) } else { Response::Indefinite },
        says: if club { "is suspended for our next game" } else { "is suspended indefinitely" }.into(),
        over: Over::Rule(RuleKind::Conduct, prior),
        due,
        his_due: due,
    })
}

/// You said it: the suspension is carried out as in your office. A meeting
/// about it you never got to closes. Returns what came of it.
pub(crate) fn carry(w: &mut World, id: u32, word: Word) -> Vec<String> {
    let Some(team) = Team::run(w) else { return Vec::new() };
    let mine = |s: &Scene| s.kind == Kind::Discipline && !s.done && s.a == id as u64;
    let open: Vec<u32> = match &word.over {
        Over::Arrest { case, .. } => {
            let of = |s: &&Scene| mine(s) && arrests::interim(s) && s.c == case.0 as i64;
            w.folk.scenes.iter().filter(of).map(|s| s.id).collect()
        }
        Over::Rule(kind, _) => w.folk.cases.iter().filter(|v| v.id == id && v.kind == *kind).map(|v| v.scene).collect(),
    };
    for &sid in &open {
        scene::leave(w, sid, |_, s| s.outcome.push("You ruled on it in front of the press.".into()));
    }
    w.folk.cases.retain(|v| v.id != id || !open.contains(&v.scene));
    arrests::lift(w, id);
    // The ruling's own page: nothing of it is shown, the press room is.
    let mut s = Scene::new(Kind::Press, w.today, "");
    s.a = id as u64;
    s.team = Some(team);
    rules::carry_out(w, &mut s, id, &word.over, word.resp, false, word.due, word.his_due);
    let mut out = s.outcome;
    if word.resp == Response::Indefinite {
        out.push("He is out until you take him back: in your rules, or by telling him so.".into());
    }
    out
}

/// Why he sits, in a few words for his status: none for a family leave or a
/// rest (`offfield::status`).
pub(crate) fn short(why: &str) -> Option<&'static str> {
    if why == arrests::HELD {
        Some("Held out until you rule")
    } else if why.starts_with(arrests::INDEFINITELY) {
        Some("Suspended indefinitely")
    } else if why.starts_with("ruled ineligible") {
        Some("Ineligible")
    } else if why.contains("suspended") {
        Some("Suspended")
    } else {
        None
    }
}
