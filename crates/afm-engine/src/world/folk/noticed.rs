//! What your people noticed, kept on the man (Cain 2026-12-25: "a player
//! skipped a lift, then when i confronted him about it he said he was at
//! the lift").
//!
//! The building (`building`) draws each stop's signs from keyed rolls: "X
//! missed the 6 AM lift". That was only a line on your stop card, so the man
//! himself never knew it, and asked about it he said in good faith that he
//! was there. Now every sign at a stop you stood at is kept here, said as he
//! knows it, and his card in every talk with you carries it for four weeks
//! with what was behind it, beside what your staff's notes say he skipped.
//! He can own it, play it down, give his reason or keep the reason to
//! himself; he can't say it didn't happen.
//!
//! Only your seat, and only words for talks: no roll, mood, rating or grade
//! reads it. The sizes are Claude's, proposed, not confirmed.

use super::building::{self, Cause, Eye, Moment};
use super::claims::words::when_words;
use super::life::Event;
use super::talks::Reason;
use super::{Team, claims};
use crate::calendar::Date;
use crate::text::{lower_first, upper_first};
use crate::world::World;

/// How long he and your staff still bring it up.
pub const KEEP_DAYS: i32 = 28;
/// The most a card carries, newest first.
const MOST: usize = 4;

/// One thing noticed about a man at a stop of yours.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Noticed {
    pub id: u32,
    /// Your local day and the stop (0-5).
    pub date: Date,
    pub section: u8,
    /// What he did, said to him ("you missed the 6 AM lift").
    pub did: String,
    /// The same as you were told, without his name ("missed the 6 AM lift").
    pub said: String,
    /// Who on your staff reported it, in words; empty for good news and when word
    /// of it came from a teammate, his family or himself.
    pub from: String,
    /// What was behind it, said to him; empty when the sign says it itself.
    pub why: String,
}

/// Who had it, as he knows it. A teammate or his family who told you isn't
/// named to him.
fn from(e: Eye) -> &'static str {
    match e {
        Eye::You => "the coach",
        Eye::Strength => "the strength coach",
        Eye::Adviser => "the academic adviser",
        Eye::Trainer => "the head trainer",
        Eye::Coach => "your position coach",
        Eye::Teacher => "a teacher",
        Eye::Captain | Eye::Friend | Eye::Family | Eye::Himself => "",
    }
}

/// What was behind a sign that doesn't say it.
fn why(c: Cause) -> &'static str {
    match c {
        Cause::Life(Event::ParentIll) => "a parent of yours is seriously ill",
        Cause::Life(Event::Death) => "you lost someone close to you",
        Cause::Life(Event::Divorce) => "you're going through a divorce",
        Cause::Life(Event::MoneyTrouble) => "you lost money to a bad adviser",
        Cause::Life(Event::Homesick) => "you're homesick",
        Cause::FriendGone => "a close friend of yours left the team",
        Cause::Mood(Reason::PromiseBroken) => "the coach broke a promise to you",
        Cause::Mood(Reason::CoachLeft) => "a coach you were close to is gone",
        Cause::Mood(Reason::LieSeen) => "you found out something the coach told you wasn't true",
        Cause::Mood(Reason::RecruitLie) => {
            "you found out that what the coach told you when he recruited you wasn't true"
        }
        _ => "",
    }
}

fn of(m: &Moment, date: Date, section: u8) -> Noticed {
    // The sign as told, after his linked name.
    let said = m.sign.split_once("]] ").map_or(m.sign.as_str(), |x| x.1).trim_end_matches('.').to_string();
    // Good news isn't a report on him: nobody is named as its witness.
    let from = if m.good { "" } else { from(m.eye) };
    Noticed { id: m.id, date, section, did: m.did.clone(), said, from: from.into(), why: why(m.cause).into() }
}

/// Keeps what is noticed at the stop you stand at: as you leave it
/// (`check_in::leave`) and as a talk with one of your men opens there
/// (`talks::open_one_on_one`).
pub(crate) fn keep(w: &mut World) {
    let Some(here) = building::now(w) else { return };
    let (date, section) = (w.local_now().date, here.section as u8);
    let list = &mut w.folk.checks.noticed;
    list.retain(|n| (0..=KEEP_DAYS).contains(&n.date.days_to(date)));
    for m in &here.moments {
        if !list.iter().any(|n| (n.id, n.date, n.section) == (m.id, date, section)) {
            list.push(of(m, date, section));
        }
    }
}

/// What he skipped by your staff's own notes in the same weeks: his summer
/// sessions and check-ins, and two weeks running unprepared.
fn notes(w: &World, id: u32) -> Vec<(Date, String, &'static str)> {
    w.training
        .notes
        .iter()
        .filter(|n| n.id == id && (0..=KEEP_DAYS).contains(&n.date.days_to(w.today)))
        .filter_map(|n| match n.dept.as_str() {
            "strength" | "facility" => {
                crate::training::offseason::skipped(&n.text).map(|x| (n.date, x.to_string(), "the strength coach"))
            }
            "position" if n.text.contains("prepared two weeks running") => {
                let word = if n.text.contains("underprepared") { "underprepared" } else { "unprepared" };
                Some((n.date, format!("you had been {word} for practice two weeks running"), "your position coach"))
            }
            _ => None,
        })
        .collect()
}

/// Whether man `i` is on your team, the only one these are about.
pub(crate) fn mine(w: &World, i: usize) -> bool {
    Team::seat(w).is_some_and(|t| claims::team_of(w, i) == Some(t))
}

/// What was noticed about him lately, newest first, as his own card says it.
pub fn yours(w: &World, i: usize) -> Vec<String> {
    if !mine(w, i) {
        return Vec::new();
    }
    let id = w.people[i].player.id;
    // (day, stop, what he did, who had it, what was behind it).
    let mut all: Vec<(Date, u8, String, &str, &str)> = w
        .folk
        .checks
        .noticed
        .iter()
        .filter(|n| n.id == id && (0..=KEEP_DAYS).contains(&n.date.days_to(w.today)))
        .map(|n| (n.date, n.section, n.did.clone(), n.from.as_str(), n.why.as_str()))
        .collect();
    all.extend(notes(w, id).into_iter().map(|(d, did, from)| (d, 0, did, from, "")));
    all.sort_by_key(|x| std::cmp::Reverse((x.0, x.1)));
    // The same thing noticed twice is said once, the last time it was.
    let mut said: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    let mut whys: Vec<&str> = Vec::new();
    for (d, _, did, from, why) in &all {
        if out.len() >= MOST || said.contains(&did.as_str()) {
            continue;
        }
        said.push(did);
        let had = if from.is_empty() { String::new() } else { format!(" ({from} saw it)") };
        out.push(format!("{} {did}{had}", upper_first(&when_words(*d, w.today))));
        if !why.is_empty() && !whys.contains(why) {
            whys.push(why);
        }
    }
    if out.is_empty() {
        return out;
    }
    if !whys.is_empty() {
        out.push(format!("What has been behind it: {} (private: you tell him if he asks)", whys.join("; ")));
    }
    out.push(
        "These things happened and the coach knows about them: asked about one, you never deny it or say you were there. You may own it, play it down, give your reason, or say you'd rather not get into why"
            .into(),
    );
    out
}

/// The same for whoever speaks for him (his family, his agent): only what
/// your staff saw him do, never what he told someone or the trainers.
pub fn on_him(w: &World, i: usize, him: &str) -> Vec<String> {
    if !mine(w, i) {
        return Vec::new();
    }
    let id = w.people[i].player.id;
    let staff = ["the coach", "the strength coach", "the academic adviser", "your position coach", "a teacher"];
    let mut out: Vec<String> = w
        .folk
        .checks
        .noticed
        .iter()
        .rev()
        .filter(|n| n.id == id && staff.contains(&n.from.as_str()))
        .filter(|n| (0..=KEEP_DAYS).contains(&n.date.days_to(w.today)))
        .take(MOST)
        .map(|n| {
            format!("The coach's staff had this on {him} {}: he {}", lower_first(&when_words(n.date, w.today)), n.said)
        })
        .collect();
    if !out.is_empty() {
        out.push(
            "You weren't there and he may not have told you: told about it, you don't say it didn't happen".into(),
        );
    }
    out
}
