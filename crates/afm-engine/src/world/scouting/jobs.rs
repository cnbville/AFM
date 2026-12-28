//! Your club's open jobs (`docs/design/nfl-ground.md`, lane NF2): what the
//! real depth chart, the contracts and the men's ages leave open, as the
//! draft room reads them, with your word on top.
//!
//! The jobs are the needs map's starting spots (`needs::SPOTS`) and the
//! first place behind the starters at each position (the swing tackle, the
//! third safety). A starting job asks for a man by the verdict on whoever
//! has it in the fall still to come and in the one after (`Map::need`). A
//! place behind the starters asks by how the next man up stands beside the
//! league's middle man there, as far as that place plays, the way a club
//! reads its depth in the draft (`career::depth_need`).
//!
//! You can put a job in your own words, close it, or open one the chart
//! calls settled, and call a prospect a luxury. Sign a veteran and his job
//! asks for less the same day, because the map reads the roster; no
//! prospect's file changes. Your word changes what the draft room shows
//! you. It never picks: a club's staff drafts from its own board.

use crate::same::Same;
use std::borrow::Cow;

use super::pools::club;
use crate::calendar::Date;
use crate::league::{depth_lines, depth_slots};
use crate::positions::Position;
use crate::world::World;
use crate::world::needs::{self, Map, SPOTS};
use crate::world::norms::Marks;

/// How long a job in your own words can be.
pub const WORDS: usize = 80;

/// How much a job asks for (0-100) before it is open. A starting job gets
/// there with nobody good enough in the fall still to come: a hole, a thin
/// man with none better due the year after, or an average one who is gone by
/// then. A solid starter in the last year of his deal leaves no open job
/// yet. A place behind the starters gets there thin or empty.
pub const OPEN: f64 = 60.0;

/// What an assistant hears is his head coach's to change (`Team::to_run`).
pub const WHAT: &str = "The list of needs";

/// The first place behind the starters at each position a club keeps depth
/// at: key, position, words.
pub const BEHIND: [(&str, Position, &str); 11] = {
    use Position::*;
    [
        ("QB+", QB, "Backup quarterback"),
        ("RB+", RB, "Third running back"),
        ("WR+", WR, "Fourth receiver"),
        ("TE+", TE, "Second tight end"),
        ("OT+", OT, "Swing tackle"),
        ("IOL+", IOL, "Swing guard and center"),
        ("EDGE+", EDGE, "Third edge rusher"),
        ("DT+", DT, "Third defensive tackle"),
        ("LB+", LB, "Fourth linebacker"),
        ("CB+", CB, "Fourth cornerback"),
        ("S+", S, "Third safety"),
    ]
};

/// What you said about your club's jobs and the class.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Jobs {
    #[serde(default)]
    pub says: Vec<Say>,
    /// Prospects you call a luxury: good enough to want with no job open
    /// for them (player ids).
    #[serde(default)]
    pub luxury: Vec<u32>,
}

/// What you said about one job.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Say {
    /// The job (`Job::key`).
    pub key: String,
    /// The job in your own words; empty: your staff's.
    #[serde(default)]
    pub words: String,
    /// You closed it, or opened it, whatever the depth chart says; None
    /// follows the chart.
    #[serde(default)]
    pub open: Option<bool>,
    /// The day you closed or opened it, and what it asked for then (0-100).
    #[serde(default)]
    pub on: Option<Date>,
    #[serde(default)]
    pub then: u8,
}

/// A job at your club as it stands today.
#[derive(Clone, Debug)]
pub struct Job {
    pub key: &'static str,
    pub pos: Position,
    /// Its spot on the needs map; None: the first place behind the starters.
    pub spot: Option<usize>,
    /// Your staff's words for it.
    pub staff_words: &'static str,
    /// Who has it in the fall still to come and in the one after (places in
    /// the map's `men`), and the verdict on each.
    pub men: [Option<usize>; 2],
    pub verdicts: [&'static str; 2],
    /// How much the depth chart asks for a new man, 0-100.
    pub need: f64,
    /// The depth chart calls it open (`OPEN`).
    pub chart: bool,
    /// The man you drafted for it in the draft under way (his place in the
    /// people list, `list`).
    pub drafted: Option<usize>,
    pub said: Option<Say>,
}

impl Job {
    /// Whether it is on your list of open jobs: the chart's word unless you
    /// closed or opened it, and settled once you have drafted a man for it.
    pub fn open(&self) -> bool {
        self.drafted.is_none() && self.yours().unwrap_or(self.chart)
    }

    /// What you said of it: open, closed or nothing.
    pub fn yours(&self) -> Option<bool> {
        self.said.as_ref().and_then(|s| s.open)
    }

    /// The job in your words, else your staff's.
    pub fn words(&self) -> &str {
        self.said.as_ref().map(|s| s.words.as_str()).filter(|w| !w.is_empty()).unwrap_or(self.staff_words)
    }

    /// You closed it, and it asks for more today than it did then: the man
    /// you had there left, got older or was passed.
    pub fn worse(&self) -> bool {
        self.said.as_ref().is_some_and(|s| s.open == Some(false) && self.need.round() > s.then as f64)
    }

    /// How much it asks for with your word on top: a job you closed or
    /// drafted a man for asks for nothing a strength wouldn't, one you
    /// opened for at least what a thin one does.
    pub fn asks(&self) -> f64 {
        match self.yours() {
            _ if self.drafted.is_some() => needs::need("Strength"),
            Some(false) => needs::need("Strength"),
            Some(true) => self.need.max(needs::need(needs::THIN)),
            None => self.need,
        }
    }
}

/// Your staff's words for a job: the map's, with the corners told apart.
fn staff_words(spot: usize) -> &'static str {
    match SPOTS[spot].0 {
        "CB1" | "CB2" => "Outside corner",
        _ => SPOTS[spot].2,
    }
}

/// The marks the first place behind the starters at a position is read
/// against: the league's middle man there and at the place below him, a
/// middle starter above. None where the map has no marks.
fn marks_behind(map: &Map, pos: Position, lines: &[f64]) -> Option<(Marks, usize)> {
    let m = map.marks_at(pos)?;
    // The map starts more men than the depth chart does at some positions
    // (the third-down back, the nickel): the place is the one after them.
    let k = SPOTS.iter().filter(|s| s.1 == pos).count().saturating_sub(depth_slots(pos).starters);
    let line = *lines.get(k)?;
    let below = lines.get(k + 1).copied().unwrap_or(line);
    let marks = Marks {
        pool: m.pool,
        pos,
        backup: below,
        starter: line,
        elite: m.starter,
        starters: Vec::new(),
        backups: 0,
        teams: m.teams,
    };
    Some((marks, k))
}

/// The men your club has drafted in the draft under way, in the order they
/// went: place in the people list and round.
fn drafted(w: &World, map: &Map) -> Vec<(usize, u32)> {
    let (crate::world::folk::Team::Nfl(t), Some(l)) = (map.team, &w.scouting.live) else { return Vec::new() };
    let round = |pick: u32| l.run.board.get(pick as usize - 1).map_or(7, |s| s.1);
    l.run.picked.iter().filter(|x| x.2 == t).map(|x| (x.0, round(x.1))).collect()
}

/// The club's map without the men it has drafted in the draft under way.
/// They join the roster as each night ends, but until the draft is over
/// each is the plan for a job and not yet the man who has it.
pub fn before_draft<'a>(w: &World, map: &'a Map) -> Cow<'a, Map> {
    let new: Vec<usize> = drafted(w, map).into_iter().map(|x| x.0).collect();
    match map.men.iter().any(|m| new.contains(&m.i) && m.vals.iter().any(Option::is_some)) {
        true => Cow::Owned(map.without(&new)),
        false => Cow::Borrowed(map),
    }
}

/// Your club's jobs on its needs map, the starting spots first, then the
/// places behind them, each with what you said and, in the draft under way,
/// the man you drafted for it (`before_draft`).
pub fn list(w: &World, map: &Map) -> Vec<Job> {
    let new = drafted(w, map);
    let map = &*before_draft(w, map);
    let falls = [map.coming, map.coming + 1];
    let said = |key: &str| w.scouting.jobs.says.iter().find(|s| s.key == key).cloned();
    let mut out: Vec<Job> = Vec::with_capacity(SPOTS.len() + BEHIND.len());
    for (k, s) in SPOTS.iter().enumerate() {
        let need = map.need(k);
        out.push(Job {
            key: s.0,
            pos: s.1,
            spot: Some(k),
            staff_words: staff_words(k),
            men: falls.map(|n| map.starters[k][n]),
            verdicts: falls.map(|n| map.verdict(k, n)),
            need,
            chart: need >= OPEN,
            drafted: None,
            said: said(s.0),
        });
    }
    let lines = depth_lines(&w.nfl);
    for &(key, pos, words) in &BEHIND {
        let Some((marks, k)) = marks_behind(map, pos, &lines[pos.index()]) else { continue };
        let men = falls.map(|n| map.next_up(pos, n));
        let read = |f: usize| needs::verdict(men[f].and_then(|j| map.men[j].vals[falls[f]]), Some(&marks));
        let verdicts = [read(0), read(1)];
        // Clubs fill these places a year at a time, so only the fall still
        // to come counts.
        let short = needs::need(verdicts[0]);
        let plays = crate::career::backup_snaps(pos).get(k).copied().unwrap_or(0.0);
        out.push(Job {
            key,
            pos,
            spot: None,
            staff_words: words,
            men,
            verdicts,
            need: short * plays,
            chart: short >= OPEN,
            drafted: None,
            said: said(key),
        });
    }
    // A man from the rounds clubs draft to start is the plan for the job
    // that asks most at his position, as the clubs themselves count it
    // (`career::need_planned`). One from the rounds after is for the place
    // behind the starters: a tackle in the sixth doesn't settle an empty
    // left side. A kicker has nobody behind him.
    for (i, round) in new {
        let pos = w.people[i].player.position;
        let starts = crate::career::drafts_starters(round) || !BEHIND.iter().any(|b| b.1 == pos);
        let mut left: Vec<&mut Job> =
            out.iter_mut().filter(|j| j.pos == pos && j.drafted.is_none() && (starts || j.spot.is_none())).collect();
        // The first in the list's order on a tie.
        left.sort_by(|a, b| b.need.same_cmp(&a.need));
        if let Some(j) = left.into_iter().next() {
            j.drafted = Some(i);
        }
    }
    out
}

/// Your club's jobs on a map drawn now (`needs::seat_map`), for the world's
/// own steps; the screens pass their kept one to `list`.
pub fn now(w: &World) -> Vec<Job> {
    if club(w).is_err() {
        return Vec::new();
    }
    needs::seat_map(w).map_or(Vec::new(), |m| list(w, &m))
}

/// Whether a man plays where a job is: at the position the clubs read him
/// at, which can be another than his college one.
pub fn plays_there(w: &World, j: &Job, i: usize) -> bool {
    j.pos == crate::world::draft_scale::pro_spot(&w.people[i])
}

/// The open jobs a man could fill, the one that asks most first.
pub fn for_man<'a>(w: &World, jobs: &'a [Job], i: usize) -> Vec<&'a Job> {
    let mut v: Vec<&Job> = jobs.iter().filter(|j| j.open() && plays_there(w, j, i)).collect();
    v.sort_by(|a, b| b.asks().same_cmp(&a.asks()));
    v
}

/// What you said about a job, a row for it if you hadn't yet.
fn say<'a>(w: &'a mut World, key: &str) -> Result<&'a mut Say, String> {
    club(w)?;
    crate::world::folk::Team::to_run(w, WHAT)?;
    if !SPOTS.iter().any(|s| s.0 == key) && !BEHIND.iter().any(|s| s.0 == key) {
        return Err("Your club has no such job.".into());
    }
    let says = &mut w.scouting.jobs.says;
    let at = says.iter().position(|s| s.key == key).unwrap_or_else(|| {
        says.push(Say { key: key.to_string(), words: String::new(), open: None, on: None, then: 0 });
        says.len() - 1
    });
    Ok(&mut says[at])
}

/// A row that says nothing goes.
fn tidy(w: &mut World) {
    w.scouting.jobs.says.retain(|s| s.open.is_some() || !s.words.is_empty());
}

/// Puts a job in your own words; nothing gives it your staff's again.
pub fn reword(w: &mut World, key: &str, words: &str) -> Result<(), String> {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() > WORDS {
        return Err(format!("Keep the job to {WORDS} letters."));
    }
    say(w, key)?.words = words;
    tidy(w);
    Ok(())
}

/// Closes a job, opens it, or lets it follow the depth chart again (None).
/// `asks`: what it asks for today (`Job::need`).
pub fn settle(w: &mut World, key: &str, open: Option<bool>, asks: f64) -> Result<(), String> {
    let today = w.today;
    let s = say(w, key)?;
    s.open = open;
    s.on = open.map(|_| today);
    s.then = if open.is_some() { asks.round().clamp(0.0, 100.0) as u8 } else { 0 };
    tidy(w);
    Ok(())
}

/// Calls a prospect a luxury, or takes it back.
pub fn set_luxury(w: &mut World, man: u32, on: bool) -> Result<(), String> {
    club(w)?;
    if on && w.person_at(man).is_none() {
        return Err("That player is no longer in football.".into());
    }
    let l = &mut w.scouting.jobs.luxury;
    l.retain(|&x| x != man);
    if on {
        l.push(man);
    }
    Ok(())
}

/// The draft and the rush are over: what you closed, opened and called a
/// luxury was for that class. The jobs keep your words.
pub(crate) fn turn(w: &mut World) {
    w.scouting.jobs.luxury.clear();
    for s in &mut w.scouting.jobs.says {
        (s.open, s.on, s.then) = (None, None, 0);
    }
    tidy(w);
}

/// You left the club: its jobs and what you said about them stay there.
pub(crate) fn left(w: &mut World) {
    w.scouting.jobs = Jobs::default();
}
