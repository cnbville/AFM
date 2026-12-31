//! Decisions as story beats (sanity check J3, seed 402 hands-on; Cain
//! 2026-12-02: "agree on all"). Before, a story moved only on what its
//! detectors noticed in the world and on the moves you made on its own page
//! (`moves::make`). A ruling, a cut, a signing or a promise made on another
//! screen never reached the story about that man, and the next step was one
//! fixed line for its family (`view::next`: "the decision on his status").
//! So on 21 January a man you had suspended indefinitely after his arrest on
//! 2 January still read "Next: the decision on his status".
//!
//! Now every place where a team decides on a man in a story, or on a coach
//! in one, calls one function here, for your team and every AI team alike,
//! and the story gets a beat dated that day that says what was decided:
//!
//! - A ruling (`ruled`): yours on a team rule broken, an arrest or his court
//!   day (`folk::rules::carry_out`), every other head coach's on a team rule
//!   (`folk::rules::ai_week`), a game-day sit (`persona::gameday::decide`).
//!   A ruling the public sees (the start, a game or more, every ruling on an
//!   arrest) is a fact on the record, told as loud as the story's own heat
//!   (`tell::post_beat`). A lighter one at your team is a private note on
//!   your copy; at another team nobody outside the building hears it. His
//!   off-field stories move on: the beat keeps what comes next (`Next`: his
//!   return, his case, his next game), a dismissal ends them, and a
//!   suspension answers a storm over what he posted.
//! - A man gone (`gone`): cut by his college staff, released by his club,
//!   traded, dismissed. The stories he leads there close on their own
//!   endings (J4's `leaving::STORIES`); the others he is in get the fact.
//!   J4's night closing reaches the same function, so an exit nobody
//!   decided (a transfer landing, graduation) closes the same way.
//! - A man joined (`joined`): signed, claimed, traded for, landed from the
//!   portal. The stories at his new team about his position (a quarterback
//!   battle, a kicker's slump, a quarterback need, a holdout) get the fact.
//! - Your promise (`promised`, from `folk::talks::promise`): a private note
//!   in the stories of the man you gave your word to. An AI staff's promise
//!   stays inside its building.
//! - A staff move (`staff`, from `staff::leave` and `staff::hire`): the
//!   carousel's own look at that team (`detect::daily::look`) runs at once,
//!   so a firing closes his hot seat or his coordinator's heat that day as
//!   "fired", not at the next morning's look.
//!
//! The next-step line reads the newest beat with a `Next` (`after`). Which
//! rulings the public sees, the words and the endings are Claude's,
//! proposed, not confirmed.

use super::{BeatKind, Family, K, Part, Story, Voice, Who};
use crate::calendar::{Date, Level};
use crate::positions::Position;
use crate::text::upper_first;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::folk::Team;
use crate::world::folk::courts::{Case, Step};
use crate::world::folk::leaving::{self, Exit};
use crate::world::folk::rules::{Response, RuleKind};
use crate::world::folk::scene::{self, Kind};
use crate::world::stories::{TeamKey, team_in_text};

/// What a decision on him left next for a story, kept on its beat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Next {
    #[default]
    None,
    /// He sits until this day: his return.
    Back(Date),
    /// His team has ruled and waits on his case: the courts' next step,
    /// then the league's ruling at a club.
    Case,
    /// His team has ruled and he plays: his next game.
    Plays,
    /// He sits until his coach takes him back, with no case to wait on.
    Word,
}

impl Next {
    pub fn is_none(&self) -> bool {
        *self == Next::None
    }
}

/// What a ruling answers, as the record words it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// A team rule he broke.
    Rule(RuleKind),
    /// An arrest, the night it opened.
    Arrest,
    /// His court day: the case is settled. `out`: he sat until it.
    Court { out: bool },
    /// The coach's own call on game day.
    Coach,
}

/// How a man joined a team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Signed,
    Squad,
    Claimed,
    Traded,
    Undrafted,
    Transfer,
}

/// The open stories at `team` that `who` is in, with his part.
fn stories_of(w: &World, team: TeamKey, who: Who) -> Vec<(u32, Part)> {
    w.storylines
        .open
        .iter()
        .filter(|s| s.phase.open() && s.team == Some(team))
        .filter_map(|s| s.cast.iter().find(|m| m.who == who).map(|m| (s.id, m.part)))
        .collect()
}

/// His place in a story's cast (255: not in it), kept on the beat as the
/// member it is about.
fn at(s: &Story, who: Who) -> u8 {
    s.cast.iter().position(|m| m.who == who).map_or(255, |k| k as u8)
}

/// The story already holds a fact on the record about him today: a ruling
/// and the closing that follows it the same night are one fact.
fn noted(s: &Story, who: u8, d: Date) -> bool {
    who != 255 && s.beats.iter().rev().take_while(|b| b.date == d).any(|b| b.who == who && b.by == Voice::World)
}

/// Whether the story's newest beat reached the calendar.
fn heard(w: &World, id: u32) -> bool {
    w.storylines.get(id).is_some_and(|s| s.public && s.beats.last().is_some_and(|b| super::tell::loud(s, b.what)))
}

// --- Rulings ------------------------------------------------------------------------------

/// A ruling on a man by his team: yours, another head coach's, a game-day
/// sit. `until` is the day he is back from a sit of a game or more. Returns
/// whether a story told it, so `carry_out` posts no second line of news.
pub(crate) fn ruled(w: &mut World, team: Team, id: u32, resp: Response, why: Why, until: Option<Date>) -> bool {
    if w.storylines.open.is_empty() {
        return false;
    }
    let key = super::team_key(team);
    let who = Who::Player(id);
    let list = stories_of(w, key, who);
    let Some(i) = super::pi(w, id).filter(|_| !list.is_empty()) else { return false };
    let level = team.level();
    // The public sees the start, a game or more, his return from it, and
    // every answer to an arrest (the press asks); a talk, a fine or the
    // running stay inside.
    let public = !matches!(why, Why::Rule(_)) || resp.severity() >= 2 || resp == Response::Reinstate;
    if !public && Team::seat(w) != Some(team) {
        return false;
    }
    let text = if public { record(w, i, key, resp, why, level) } else { note(w, i, resp, why, level) };
    if resp == Response::Dismiss {
        let exit = if level == Level::Nfl { Exit::Released } else { Exit::Dismissed };
        return gone_with(w, team, i, exit, text);
    }
    let today = w.today;
    let mut told = false;
    for (sid, part) in list {
        let Some(s) = w.storylines.get(sid) else { continue };
        let off = s.family() == Family::OffField && part == Part::Lead;
        let next = if off { next_of(resp, why, until) } else { Next::None };
        let me = at(s, who);
        if !public {
            super::beat(w, sid, BeatKind::Private, Voice::You, me, 0.0, text.clone(), next);
            continue;
        }
        // A suspension is the team's answer to a storm over what he posted.
        if off && s.kind == K::SocialStorm.id() && resp.severity() >= 3 {
            super::close(w, sid, "suspended", Some(text.clone()));
            told |= heard(w, sid);
            continue;
        }
        // Taken back: the story of the rule he broke is over.
        if off && s.kind == K::TeamRules.id() && resp == Response::Reinstate {
            super::close(w, sid, "reinstated", Some(text.clone()));
            told |= heard(w, sid);
            continue;
        }
        if !off && noted(s, me, today) {
            continue;
        }
        let public_story = s.public;
        super::beat(w, sid, BeatKind::Fact, Voice::World, me, BeatKind::Fact.heat(), text.clone(), next);
        if public_story {
            super::tell::post_beat(w, sid);
            told |= heard(w, sid);
        }
    }
    told
}

/// Your staff holds him out of team activities while you are away, with
/// no ruling (hands-on J19): a fact on the record in the stories he is in.
/// It decides nothing, so his off-field story still waits on the decision
/// on his status (no `Next`). Returns whether a story told it.
pub(crate) fn held(w: &mut World, team: Team, id: u32) -> bool {
    if w.storylines.open.is_empty() {
        return false;
    }
    let key = super::team_key(team);
    let who = Who::Player(id);
    let list = stories_of(w, key, who);
    let Some(i) = super::pi(w, id).filter(|_| !list.is_empty()) else { return false };
    let text = upper_first(&format!(
        "{} held {} out of team activities following his arrest; a decision on his status is pending.",
        team_in_text(w, key),
        w.people[i].name
    ));
    let today = w.today;
    let mut told = false;
    for (sid, _) in list {
        let Some(s) = w.storylines.get(sid) else { continue };
        let me = at(s, who);
        if noted(s, me, today) {
            continue;
        }
        let public_story = s.public;
        super::beat(w, sid, BeatKind::Fact, Voice::World, me, BeatKind::Fact.heat(), text.clone(), Next::None);
        if public_story {
            super::tell::post_beat(w, sid);
            told |= heard(w, sid);
        }
    }
    told
}

/// His captaincy taken away or given back (`folk::captain::taken`): a fact on
/// the record in his off-field stories there. Returns whether a story told
/// it.
pub(crate) fn captaincy(w: &mut World, team: Team, id: u32, text: &str) -> bool {
    let who = Who::Player(id);
    let mut told = false;
    for (sid, part) in stories_of(w, super::team_key(team), who) {
        let Some(s) = w.storylines.get(sid) else { continue };
        if part != Part::Lead || s.family() != Family::OffField {
            continue;
        }
        let (me, public) = (at(s, who), s.public);
        super::beat(w, sid, BeatKind::Fact, Voice::World, me, BeatKind::Fact.heat(), text.to_string(), Next::None);
        if public {
            super::tell::post_beat(w, sid);
            told |= heard(w, sid);
        }
    }
    told
}

/// What a ruling leaves next for his off-field story.
fn next_of(resp: Response, why: Why, until: Option<Date>) -> Next {
    match resp {
        Response::Wait if matches!(why, Why::Court { .. }) => Next::Plays,
        Response::Indefinite if matches!(why, Why::Rule(_)) => Next::Word,
        Response::Reinstate if matches!(why, Why::Rule(_)) => Next::Plays,
        Response::Indefinite | Response::Wait | Response::Reinstate => Next::Case,
        Response::BenchGame | Response::Suspend(_) => until.map_or(Next::Plays, Next::Back),
        _ => Next::Plays,
    }
}

/// A ruling as the record has it: "Iowa suspended Jalen Ross 2 games for a
/// violation of team rules."
fn record(w: &World, i: usize, team: TeamKey, resp: Response, why: Why, level: Level) -> String {
    let name = w.people[i].name.clone();
    let here = team_in_text(w, team);
    let nfl = level == Level::Nfl;
    let over = match why {
        Why::Rule(_) => " for a violation of team rules",
        Why::Arrest => " following his arrest",
        Why::Court { .. } => " now that his case is settled",
        Why::Coach => "",
    };
    let text = match resp {
        Response::Suspend(n) => format!("{here} suspended {name} {}{over}.", crate::world::news::count(n, "game")),
        Response::BenchGame if nfl => format!("{here} deactivated {name} for a game{over}."),
        Response::BenchGame => format!("{here} sat {name} for a game{over}."),
        Response::BenchStart => format!("{here} benched {name} for the start of the next game{over}."),
        Response::Indefinite => format!("{here} suspended {name} indefinitely{over}."),
        Response::Reinstate if matches!(why, Why::Rule(_)) => format!("{here} reinstated {name}."),
        Response::Reinstate => format!("{here} reinstated {name}, with his case still open."),
        Response::Dismiss if nfl => format!("{here} released {name}{over}."),
        Response::Dismiss => format!("{here} dismissed {name}{over}."),
        Response::Wait => match why {
            Why::Court { out: true } => format!("{here} reinstated {name}{over}."),
            Why::Court { .. } => format!("{name} is cleared to play for {here}{over}."),
            _ if nfl => format!("{here} kept {name} on the roster and left his case to the league."),
            _ => format!("{here} kept {name} with the team while the legal process runs its course."),
        },
        Response::Fine => format!("{here} fined {name}{over}."),
        Response::Talk | Response::Running | Response::Council => format!("{here} kept {name} in the lineup{over}."),
    };
    upper_first(&text)
}

/// A light ruling on your own copy: "Your ruling on Jalen Ross (curfew): a
/// talk and a warning."
fn note(w: &World, i: usize, resp: Response, why: Why, level: Level) -> String {
    let name = &w.people[i].name;
    let over = match why {
        Why::Rule(k) => format!(" ({})", crate::text::lower(k.name())),
        _ => String::new(),
    };
    format!("Your ruling on {name}{over}: {}.", resp.words(level))
}

// --- Men gone and men joined --------------------------------------------------------------

/// A man is gone from `team`: cut, released, traded or dismissed by a
/// decision, or (J4's night closing) any other way.
pub(crate) fn gone(w: &mut World, team: Team, i: usize, exit: Exit) {
    let key = super::team_key(team);
    let who = Who::Player(w.people[i].player.id);
    if !w.storylines.open.iter().any(|s| s.phase.open() && s.team == Some(key) && s.has(who)) {
        return;
    }
    let said = leaving::said(w, i, team, exit);
    gone_with(w, team, i, exit, said);
}

/// `gone` with how he left in a sentence: the stories he leads there close
/// on their ending for how he went, with your meetings about them; the
/// others he is in get the fact. Returns whether a story told it.
fn gone_with(w: &mut World, team: Team, i: usize, exit: Exit, said: String) -> bool {
    let id = w.people[i].player.id;
    let key = super::team_key(team);
    let who = Who::Player(id);
    let list = stories_of(w, key, who);
    if list.is_empty() {
        return false;
    }
    let here = team_in_text(w, key);
    let today = w.today;
    let mut told = false;
    for (sid, part) in list {
        let Some(s) = w.storylines.get(sid) else { continue };
        let kind = s.def().key;
        if part == Part::Lead {
            // His recruiting, draft and leaving stories are answered by where
            // he goes, on their own endings.
            if !leaving::STORIES.contains(&kind) {
                continue;
            }
            super::close(w, sid, leaving::ending(kind, exit), Some(format!("{said} That ends it at {here}.")));
            meetings_off(w, sid, &said);
        } else {
            let me = at(s, who);
            if noted(s, me, today) {
                continue;
            }
            let public_story = s.public;
            super::beat(w, sid, BeatKind::Fact, Voice::World, me, BeatKind::Fact.heat(), said.clone(), Next::None);
            if public_story {
                super::tell::post_beat(w, sid);
            }
        }
        told |= heard(w, sid);
    }
    told
}

/// Your meetings about a story that closed because he left.
fn meetings_off(w: &mut World, sid: u32, said: &str) {
    let open: Vec<u32> =
        w.folk.scenes.iter().filter(|s| !s.done && s.kind == Kind::Story && s.a == sid as u64).map(|s| s.id).collect();
    for s in open {
        scene::leave(w, s, |_, s| {
            s.handed = Some("nobody: he has left".into());
            s.outcome.insert(0, format!("{said} The meeting is off."));
        });
    }
}

/// A man traded from club `from` to club `to`.
pub(crate) fn traded(w: &mut World, i: usize, from: usize, to: usize) {
    gone(w, Team::Nfl(from), i, Exit::Traded);
    joined(w, Team::Nfl(to), i, How::Traded);
}

/// A man joined `team`: the stories there about his position get the fact.
pub(crate) fn joined(w: &mut World, team: Team, i: usize, how: How) {
    if w.storylines.open.is_empty() {
        return;
    }
    let key = super::team_key(team);
    let id = w.people[i].player.id;
    let pos = w.people[i].player.position;
    let ids: Vec<(u32, bool)> = w
        .storylines
        .open
        .iter()
        .filter(|s| s.phase.open() && s.team == Some(key) && !s.has(Who::Player(id)))
        .filter(|s| spot(w, s) == Some(pos))
        .map(|s| (s.id, s.public))
        .collect();
    if ids.is_empty() {
        return;
    }
    let text = joined_words(w, i, key, how);
    for (sid, public) in ids {
        super::beat(w, sid, BeatKind::Fact, Voice::World, 255, BeatKind::Fact.heat(), text.clone(), Next::None);
        if public {
            super::tell::post_beat(w, sid);
        }
    }
}

/// The position a story is about, for a man signed there: a quarterback
/// need, a battle's job, an injured man's, a holdout's, a contract year's.
fn spot(w: &World, s: &Story) -> Option<Position> {
    if s.kind == K::QbNeed.id() {
        return Some(Position::QB);
    }
    let about = s.family() == Family::Battle
        || [K::InjuryComeback, K::Holdout, K::TradeRequest, K::TagStandoff, K::ContractYear]
            .iter()
            .any(|k| k.id() == s.kind);
    if !about {
        return None;
    }
    let i = super::pi(w, s.lead_player()?)?;
    Some(w.people[i].player.position)
}

fn joined_words(w: &World, i: usize, team: TeamKey, how: How) -> String {
    let name = &w.people[i].name;
    let pos = super::tell::pos_word(w.people[i].player.position.name());
    let here = team_in_text(w, team);
    upper_first(&match how {
        How::Signed => format!("{here} signed {pos} {name}."),
        How::Squad => format!("{here} signed {pos} {name} to the practice squad."),
        How::Claimed => format!("{here} claimed {pos} {name} off waivers."),
        How::Traded => format!("{here} traded for {pos} {name}."),
        How::Undrafted => format!("{here} signed {pos} {name} as an undrafted free agent."),
        How::Transfer => format!("{here} landed {pos} {name} from the transfer portal."),
    })
}

// --- Promises and staff moves -------------------------------------------------------------

/// Your promise to a man or a coach: a private note in the open stories he
/// is in at your team. A promise made by a move on the story itself is that
/// move's beat already.
pub(crate) fn promised(w: &mut World, who: Who, words: &str) {
    if w.storylines.open.is_empty() {
        return;
    }
    let Some(team) = Team::seat(w) else { return };
    let today = w.today;
    for (sid, _) in stories_of(w, super::team_key(team), who) {
        let Some(s) = w.storylines.get(sid) else { continue };
        if s.beats.iter().rev().take_while(|b| b.date == today).any(|b| b.by == Voice::You) {
            continue;
        }
        let me = at(s, who);
        super::beat(w, sid, BeatKind::Private, Voice::You, me, 0.0, format!("You promised him {words}."), Next::None);
    }
}

/// A staff move at `employer`: the carousel's look at that team runs now
/// (only a team it watches), so the stories of the coach who left or came
/// move on today, on the endings it names (fired, resigned, left, hired,
/// promoted).
pub(crate) fn staff(w: &mut World, employer: Employer) {
    let t = super::detect::weekly::team_of_employer(employer);
    super::detect::daily::look(w, t);
    super::recast(w, t);
}

// --- The next step ------------------------------------------------------------------------

/// What comes next for a story a decision moved on, from the newest beat
/// with a `Next`: his return while he sits, else the courts' next step
/// while his case is open, else the league at a club, else his next game.
/// A suspension over a rule he broke ends on his coach's word alone.
/// None: nothing was decided on it yet (the family's own line).
pub(crate) fn after(w: &World, s: &Story) -> Option<(String, Option<Date>)> {
    let next = s.beats.iter().rev().map(|b| b.next).find(|n| !n.is_none())?;
    let his = if super::tell::lead_pro(w, s).she { "her" } else { "his" };
    let today = w.today;
    if let Next::Back(d) = next
        && d >= today
    {
        return Some((format!("{his} return"), Some(d)));
    }
    if next == Next::Word {
        return Some((format!("{his} coach's word on {his} return"), None));
    }
    if let Some(c) = case(w, s) {
        return Some((case_words(c.step, his), Some(c.next).filter(|&d| d >= today)));
    }
    if next == Next::Case && s.level == Level::Nfl {
        return Some(("the league's ruling".into(), None));
    }
    Some((format!("{his} next game"), s.team.and_then(|t| next_game(w, t))))
}

/// Whether his team has ruled on an off-field story: it no longer waits on
/// that decision.
pub fn settled(s: &Story) -> bool {
    s.family() == Family::OffField && s.beats.iter().any(|b| !b.next.is_none())
}

/// The lead's open case in the courts or before the league.
fn case<'a>(w: &'a World, s: &Story) -> Option<&'a Case> {
    let id = s.lead_player()?;
    w.folk.courts.open.iter().find(|c| c.id == id && !matches!(c.step, Step::FineAppeal { .. } | Step::Closed))
}

fn case_words(step: Step, his: &str) -> String {
    match step {
        Step::Arrest => "the charging decision".into(),
        Step::Charged => format!("{his} first court date"),
        Step::Court => format!("{his} day in court"),
        Step::Appeal { .. } => format!("the ruling on {his} appeal"),
        Step::Grievance { .. } => "the arbitrator's ruling".into(),
        Step::FineAppeal { .. } | Step::Closed => format!("the end of {his} case"),
    }
}

/// The team's next game from today.
fn next_game(w: &World, t: TeamKey) -> Option<Date> {
    let today = w.today;
    crate::world::folk::facts::team_games(w, super::folk_team(t)).iter().map(|g| g.0).filter(|&d| d >= today).min()
}
