//! The watcher: big for you's first teller (screen gaps of 2026-12-22,
//! gap 6). At every stop it looks at your team and tells what changed
//! since its last look: your games with your record after each, players
//! out for weeks, players who entered the portal, left or joined, the men
//! on your staff who came and went, your job (your deal, the interim
//! tag, your athletic director) and your own recruiting targets who chose
//! another school (Next for you stands for those, `News::gear`). All at
//! `Weight::Recap`: when you are
//! there the game page, the roster and the letters already show it; when
//! you were away the recap is the one place that does.
//!
//! It reads what the world already keeps, so nothing a part of the game
//! forgets to tell is lost. A new job starts a fresh look with nothing
//! told (the hire's own moment says it).

use super::{Group, News, tell};
use crate::calendar::Date;
use crate::world::folk::{Team, claims};
use crate::world::front_office::college::{Standing, standing};
use crate::world::{Stage, World};

/// How long a man is out before the recap names him: four weeks for
/// anyone, two for a starter (proposed, not confirmed).
const OUT_DAYS: i32 = 28;
const STARTER_OUT_DAYS: i32 = 14;

/// One man on your roster as the watcher saw him.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Man {
    pub id: u32,
    pub name: String,
    pub pos: String,
    /// A starter or a captain: named on his own row.
    pub key: bool,
}

/// Your team as the watcher last saw it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Seen {
    pub team: Team,
    /// The day it looked (a man's starter flag is read once a day).
    pub day: Date,
    /// Your kept games so far.
    pub games: usize,
    /// The roster, by id.
    pub roster: Vec<Man>,
    /// The ids in the transfer portal.
    pub portal: Vec<u32>,
    /// The ids out hurt long enough to name.
    pub hurt: Vec<u32>,
    /// Your staff: each job's title and its man (a coach's index, or a
    /// support head's name), you left out.
    pub staff: Vec<(String, String, Option<usize>)>,
    /// Your deal's last season, the interim tag, and your boss's name.
    pub deal: Option<i32>,
    pub interim: bool,
    pub boss: String,
    /// The recruits and transfers you work yourself, by id, and whether
    /// each was committed to you (`targets`). None in a save from before it
    /// was kept: the first look tells nothing.
    #[serde(default)]
    pub targets: Option<Vec<(u32, bool)>>,
}

/// Looks at your team and tells what changed since the last look.
pub fn watch(w: &mut World) {
    let Some(c) = w.career.as_ref() else { return };
    let Some(team) = Team::seat(w) else {
        if let Some(c) = w.career.as_mut() {
            c.yours.seen = None;
        }
        return;
    };
    let prev = c.yours.seen.clone().filter(|s| s.team == team);
    let now = look(w, team, prev.as_ref());
    if let Some(prev) = &prev {
        for n in compare(w, prev, &now) {
            tell(w, n);
        }
        if let Team::College(p) = team
            && let Some(n) = super::selection::news(w, p).or_else(|| super::selection::late(w, p))
        {
            tell(w, n);
        }
    }
    if let Some(c) = w.career.as_mut() {
        c.yours.seen = Some(now);
    }
}

fn player_link(id: u32, name: &str) -> String {
    format!("[[p:{id}|{name}]]")
}

fn coach_link(w: &World, k: usize) -> String {
    w.coaches.get(k).map_or_else(String::new, |c| format!("[[c:{k}|{}]]", c.name))
}

/// The men on your staff by job, you left out.
fn staff_of(w: &World, team: Team) -> Vec<(String, String, Option<usize>)> {
    let me = w.career.as_ref().map(|c| c.coach);
    let mut out: Vec<(String, String, Option<usize>)> = Vec::new();
    let mut coach = |title: &str, k: Option<usize>| {
        if let Some(k) = k.filter(|&k| Some(k) != me && k < w.coaches.len()) {
            out.push((title.to_string(), w.coaches[k].name.clone(), Some(k)));
        }
    };
    let support = |out: &mut Vec<(String, String, Option<usize>)>, s: &crate::world::people::Support| {
        for (title, x) in [("head trainer", &s.medical), ("strength coach", &s.strength)] {
            if !x.name.is_empty() {
                out.push((title.to_string(), x.name.clone(), None));
            }
        }
    };
    match team {
        Team::College(p) => {
            let pr = &w.programs[p];
            coach("head coach", pr.head_coach);
            coach("offensive coordinator", pr.oc);
            coach("defensive coordinator", pr.dc);
            for g in crate::world::coach::Group::ALL {
                coach(g.coach_title(), pr.position_coaches[g as usize]);
            }
            support(&mut out, &pr.support);
        }
        Team::Nfl(t) => {
            let tm = &w.nfl[t];
            coach("head coach", tm.head_coach);
            coach("offensive coordinator", tm.oc);
            coach("defensive coordinator", tm.dc);
            if let Some(cl) = w.clubs.get(t) {
                support(&mut out, &cl.support);
            }
        }
        Team::High(h) => {
            let s = &w.high_schools[h];
            coach("head coach", s.coach);
            coach("offensive coordinator", s.oc);
            coach("defensive coordinator", s.dc);
        }
        Team::Other(_) => {}
    }
    out
}

/// How long a man is out from today, and what with: None when he isn't,
/// or not for long enough to matter.
fn out_days(w: &World, i: usize) -> Option<(i32, String)> {
    let p = &w.people[i];
    if let Some(c) = p.pro.as_ref().filter(|c| c.out_weeks > 0) {
        return Some((c.out_weeks as i32 * 7, "Injured".to_string()));
    }
    let id = p.player.id;
    w.training.hurt.iter().find(|h| h.id == id && h.from <= w.today && h.until > w.today).map(|h| {
        let what = match h.kind {
            Some(k) => format!("{} (hurt in {})", k.name(), h.how),
            None => "On the non-football injury list".to_string(),
        };
        (w.today.days_to(h.until), what)
    })
}

/// Whose choice stops you (proposed, not confirmed): on your board, the
/// targets you give your own time (`Target::priority`) who hold your offer,
/// and any recruit committed to you; in the portal, a man with your offer
/// you called, hosted or promised a role. The rest of a board of a hundred
/// offers is your staff's: their memos say it, and June would stop every day.
/// Only the ones still to choose, or yours.
fn targets(w: &World, p: usize) -> Vec<(u32, bool)> {
    let desk = &w.front_office.college;
    if desk.program != Some(p) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for t in desk.board.iter().filter(|t| t.offered.is_some() && t.pulled.is_none()) {
        let Some(i) = w.person_at(t.id) else { continue };
        match standing(&w.programs, &w.people[i], p) {
            Standing::CommittedHere => out.push((t.id, true)),
            Standing::Open if t.priority => out.push((t.id, false)),
            _ => {}
        }
    }
    for t in desk.portal.iter().filter(|t| t.offered.is_some() && !t.settled) {
        let worked = t.called.is_some() || !t.visits.is_empty() || t.promise.is_some();
        if worked && w.person_at(t.id).is_some_and(|i| w.people[i].cal.portal.is_some()) {
            out.push((t.id, false));
        }
    }
    out
}

/// The school a man you were after chose, when it isn't yours: None while
/// he is still open, chose you, or you pulled your offer.
fn chose(w: &World, p: usize, id: u32) -> Option<usize> {
    let desk = &w.front_office.college;
    let who = &w.people[w.person_at(id)?];
    if let Some(t) = desk.board.iter().find(|t| t.id == id) {
        if t.pulled.is_some() {
            return None;
        }
        return match standing(&w.programs, who, p) {
            Standing::CommittedElsewhere => who.cal.commit.map(|c| c.0),
            Standing::SignedElsewhere => who.cal.signed.map(|s| s.program),
            _ => None,
        };
    }
    let t = desk.portal.iter().find(|t| t.id == id)?;
    (who.cal.portal.is_none() && who.stage == Stage::College)
        .then_some(who.college)
        .flatten()
        .filter(|&c| c != p && c != t.from)
}

fn look(w: &World, team: Team, prev: Option<&Seen>) -> Seen {
    let roster_ix = crate::world::counts::roster(w, team);
    // A man's place is read once a day: the same day's look keeps it.
    let same_day = prev.filter(|p| p.day == w.today);
    let captains: &[usize] = match team {
        Team::College(p) => &w.programs[p].captains,
        _ => &[],
    };
    let mut roster: Vec<Man> = roster_ix
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            let id = p.player.id;
            let key = same_day
                .and_then(|s| s.roster.iter().find(|m| m.id == id))
                .map_or_else(|| captains.contains(&i) || crate::world::folk::seen::starter(w, i), |m| m.key);
            Man { id, name: p.name.clone(), pos: p.player.position.name().to_string(), key }
        })
        .collect();
    roster.sort_by_key(|m| m.id);
    let mut portal: Vec<u32> =
        roster_ix.iter().filter(|&&i| w.people[i].cal.portal.is_some()).map(|&i| w.people[i].player.id).collect();
    portal.sort_unstable();
    let mut hurt: Vec<u32> = roster_ix
        .iter()
        .filter(|&&i| {
            let key = roster.iter().find(|m| m.id == w.people[i].player.id).is_some_and(|m| m.key);
            out_days(w, i).is_some_and(|(d, _)| d >= if key { STARTER_OUT_DAYS } else { OUT_DAYS })
        })
        .map(|&i| w.people[i].player.id)
        .collect();
    hurt.sort_unstable();
    let career = w.career.as_ref();
    Seen {
        team,
        day: w.today,
        games: w.seat_games().len(),
        roster,
        portal,
        hurt,
        staff: staff_of(w, team),
        deal: career.and_then(|c| w.coaches.get(c.coach)).and_then(|c| c.contract).map(|k| k.through),
        interim: career.is_some_and(|c| c.interim.is_some()),
        boss: match team {
            Team::College(p) => w.programs[p].ad.as_ref().map_or_else(String::new, |a| a.name.clone()),
            _ => String::new(),
        },
        targets: Some(match team {
            Team::College(p) => targets(w, p),
            _ => Vec::new(),
        }),
    }
}

/// Where a man who left your roster is now, in words.
fn gone_to(w: &World, team: Team, id: u32) -> String {
    let Some(i) = crate::world::folk::person(w, id) else { return "Done with football.".to_string() };
    let p = &w.people[i];
    if p.stage == Stage::Done {
        if let Some(e) = crate::world::career_end::ended(w, id) {
            return format!("{}.", crate::text::upper_first(&e.why()));
        }
        return "Done with football.".to_string();
    }
    match claims::team_of(w, i) {
        Some(t) if t == team => {
            if p.cal.portal.is_some() {
                "In the transfer portal, looking for a school.".to_string()
            } else {
                "Off the roster.".to_string()
            }
        }
        Some(t) => format!("Now with {}.", t.name(w)),
        None if p.stage == Stage::Pro => "A free agent.".to_string(),
        None => "Off the roster.".to_string(),
    }
}

/// Your record in the season of game `k`, through it: "3-2".
fn record_through(w: &World, team: Team, k: usize) -> String {
    let games = w.seat_games();
    let season = w.season_of(games[k].date);
    let (mut won, mut lost, mut tied) = (0, 0, 0);
    for g in games[..=k].iter().filter(|g| w.season_of(g.date) == season) {
        let Some(side) = claims::side_of(g, team) else { continue };
        let (us, them) = (g.stats.score[side], g.stats.score[1 - side]);
        match us.cmp(&them) {
            std::cmp::Ordering::Greater => won += 1,
            std::cmp::Ordering::Less => lost += 1,
            std::cmp::Ordering::Equal => tied += 1,
        }
    }
    if tied > 0 { format!("{won}-{lost}-{tied}") } else { format!("{won}-{lost}") }
}

fn compare(w: &World, prev: &Seen, now: &Seen) -> Vec<News> {
    let team = now.team;
    let today = w.today;
    let mut out = Vec::new();
    // Your games, each with the record after it.
    let games = w.seat_games();
    for (k, g) in games.iter().enumerate().skip(prev.games) {
        let Some(side) = claims::side_of(g, team) else { continue };
        let (us, them) = (g.stats.score[side], g.stats.score[1 - side]);
        let opp = &g.names[1 - side];
        let verb = match us.cmp(&them) {
            std::cmp::Ordering::Greater => "Beat",
            std::cmp::Ordering::Less => "Lost to",
            std::cmp::Ordering::Equal => "Tied",
        };
        let place = w.game_setting(g, side);
        let mut n = News::new(w, format!("game:{k}"), Group::Results, format!("[[g:{k}|{verb} {opp}, {us}-{them}]]"))
            .note(format!("{}, {place}.", record_through(w, team, k)))
            .about(3, k as u32);
        if let Some(at) = g.whistle {
            n.at = at.min(w.now());
        }
        out.push(n);
    }
    let man = |id: u32| now.roster.iter().chain(prev.roster.iter()).find(|m| m.id == id);
    let who = |m: &Man| {
        if m.key {
            format!("{} ({}, a starter)", player_link(m.id, &m.name), m.pos)
        } else {
            format!("{} ({})", player_link(m.id, &m.name), m.pos)
        }
    };
    let rank = |m: &Man| if m.key { 0 } else { 1 };
    let short = |m: &Man| format!("{} ({})", player_link(m.id, &m.name), m.pos);
    // Out for weeks.
    for &id in now.hurt.iter().filter(|id| !prev.hurt.contains(id)) {
        let (Some(m), Some(i)) = (man(id), crate::world::folk::person(w, id)) else { continue };
        let Some((days, what)) = out_days(w, i) else { continue };
        let weeks = (days + 6) / 7;
        out.push(
            News::new(
                w,
                format!("hurt:{id}:{}", today.0),
                Group::Hurt,
                format!("{} is out about {weeks} weeks", who(m)),
            )
            .note(format!("{what}."))
            .short(short(m))
            .rank(rank(m))
            .about(0, id),
        );
    }
    // Your own targets who chose another school.
    if let Team::College(p) = team {
        for &(id, ours) in prev.targets.iter().flatten() {
            let (Some(to), Some(i)) = (chose(w, p, id), crate::world::folk::person(w, id)) else { continue };
            let m = &w.people[i];
            let stars = crate::world::recruiting::recruiting_stars(m);
            let kind = if m.stage == Stage::HighSchool && stars > 0 {
                format!("{}, {stars}-star", m.player.position.name())
            } else {
                m.player.position.name().to_string()
            };
            let who = format!("{} ({kind})", player_link(id, &m.name));
            let school = w.program_name(to);
            let (line, note) = if ours {
                (format!("{who} flipped from you to {school}"), "He was committed to you.")
            } else {
                (format!("{who} chose {school}"), "One of your own targets, with your offer in hand.")
            };
            out.push(
                News::new(w, format!("missed:{id}:{}", today.0), Group::Missed, line)
                    .note(note)
                    .short(format!("{} to {school}", player_link(id, &m.name)))
                    .about(0, id)
                    .gear(),
            );
        }
    }
    // Into the portal, and off the roster (one line a man: leaving takes
    // over his portal line).
    for &id in now.portal.iter().filter(|id| !prev.portal.contains(id)) {
        let Some(m) = man(id) else { continue };
        let why = crate::world::folk::person(w, id)
            .and_then(|i| w.people[i].cal.portal.as_ref().map(|e| e.why.to_string()))
            .unwrap_or_default();
        out.push(
            News::new(w, format!("out:{id}"), Group::Lost, format!("{} entered the transfer portal", who(m)))
                .note(why)
                .short(short(m))
                .rank(rank(m))
                .about(0, id),
        );
    }
    for m in prev.roster.iter().filter(|m| now.roster.binary_search_by_key(&m.id, |x| x.id).is_err()) {
        out.push(
            News::new(w, format!("out:{}", m.id), Group::Lost, format!("{} left your team", who(m)))
                .note(gone_to(w, team, m.id))
                .short(short(m))
                .rank(rank(m))
                .about(0, m.id),
        );
    }
    for m in now.roster.iter().filter(|m| prev.roster.binary_search_by_key(&m.id, |x| x.id).is_err()) {
        out.push(
            News::new(w, format!("in:{}:{}", m.id, today.0), Group::Gained, format!("{} joined your team", who(m)))
                .short(short(m))
                .rank(rank(m))
                .about(0, m.id),
        );
    }
    // Your staff: a job with a new man, or none.
    let line = |s: &(String, String, Option<usize>)| match s.2 {
        Some(k) => coach_link(w, k),
        None => s.1.clone(),
    };
    for s in &now.staff {
        let old = prev.staff.iter().find(|x| x.0 == s.0);
        if old.is_some_and(|o| o.1 == s.1) {
            continue;
        }
        let n =
            News::new(w, format!("staff:{}:{}", s.0, s.1), Group::Staff, format!("{} is your new {}", line(s), s.0));
        out.push(match old {
            Some(o) => n.note(format!("{} is gone.", o.1)),
            None => n,
        });
        if let Some(k) = s.2 {
            let last = out.len() - 1;
            out[last].about = Some((1, k as u32));
        }
    }
    for o in prev.staff.iter().filter(|o| !now.staff.iter().any(|s| s.0 == o.0)) {
        out.push(
            News::new(
                w,
                format!("staff:{}:open:{}", o.0, today.0),
                Group::Staff,
                format!("{} left: no {} yet", line(o), o.0),
            )
            .note("The job is open."),
        );
    }
    // Your job.
    let season = w.season_of(today);
    if prev.interim && !now.interim {
        let deal = now.deal.map_or_else(String::new, |y| format!(" Your deal runs through {y}."));
        out.push(
            News::new(w, format!("job:interim:{season}"), Group::Job, "The interim tag is off: the job is yours")
                .note(format!("The school made you its head coach.{deal}")),
        );
    } else if let (Some(a), Some(b)) = (prev.deal, now.deal)
        && a != b
    {
        out.push(
            News::new(w, format!("job:deal:{b}"), Group::Job, format!("Your deal now runs through {b}"))
                .note(format!("It ran through {a}.")),
        );
    }
    if !prev.boss.is_empty() && !now.boss.is_empty() && prev.boss != now.boss {
        out.push(
            News::new(
                w,
                format!("job:boss:{}", now.boss),
                Group::Job,
                format!("{} is your new athletic director", now.boss),
            )
            .note(format!("{} is out. A new boss reads your goals afresh.", prev.boss)),
        );
    }
    out
}
