//! A leaver's file closes (sanity check J4, seed 402 hands-on; Cain
//! 2026-12-02: "agree on all"). Before, nothing marked the point where a
//! man's time at a team ended: each store closed on its own clock or never.
//! A promise of his place lapsed on its due day, his suspension ran on and
//! his story stayed open, so on 24 January a man enrolled at Cincinnati
//! was still "Sitting now" on his old coach's Rules tab, owed a promise due
//! in December and leading an open story there.
//!
//! Now one function (`close`) closes what is keyed to a man at a team, and
//! every exit reaches it, at every level, for your team and every AI team:
//!
//! - each night, after the portal's landings (`night`), your team's books
//!   are read against last night's, so a transfer landing, a cut, a trade,
//!   a release, graduation, the draft, a mission and retirement all close
//!   the same way;
//! - every store keyed by a man at another team (an AI staff's promises,
//!   a team's own sits, the stories he leads) is read against that team's
//!   books (`on_books`, the roster count's own list);
//! - a dismissal closes the night it happens (`dismissed`): he stays on the
//!   books, and out of the games, until his next school takes him;
//! - a save from before it cleans up on load (`after_load`).
//!
//! A man in the portal hasn't left: he is on the books as the roster count
//! reads him (PR 719), his rows stay open and are marked on your screens,
//! and they close the night he lands.
//!
//! Every store keyed by a man, and what his leaving does to it:
//!
//! - Closes: your promises to him made there (a promise of his place, your
//!   word that you'd stay; `talks::he_left`), an AI staff's promises to him
//!   (`ai_promise::he_left`), the sits his team gave (a suspension, a
//!   benching, a rest, a dismissal once he lands, a club's games inside a
//!   pro's suspension; `Sat`), the stories he leads there with a closing
//!   beat (`STORIES`; the others he is in get the fact, and a cut, a release,
//!   a trade or a dismissal closes them the moment it is decided, J3's
//!   `storylines::decided::gone`), your meetings about him and their
//!   hand-offs, the
//!   "still your call" lines they left, the letters that wait on him, your
//!   lines to his position coach, the chart changes he hadn't seen, your
//!   council seat for him, your word in the roster meeting, the takeover's
//!   flight risks and claims about him, his agent's unanswered offers, his
//!   open rule cases, his practice plan and the position you set for him.
//!   The plan settings that keep a promise go with the promise (they are
//!   read from the open promises before each game, `usage::keep`).
//! - Moves with him: his court case, a league's or a state's suspension, a
//!   family leave, his record of rule breaks, an injury you rushed, his
//!   bonds, ties and moods, what you talked through and your file on him.
//!   NIL ended when he landed (`recruiting`).
//! - Stays as history: the promises judged, your rulings, the closed
//!   stories, meetings and letters, the people log.
//!
//! Which stories close and their endings, the sizes and the old-save rules
//! are Claude's, proposed, not confirmed. Whether a man in the portal is
//! still yours is the plan's pick 6 (proposed, not confirmed).

use rayon::prelude::*;

use super::Team;
use super::scene;
use crate::calendar::Date;
use crate::text::upper_first;
use crate::world::storylines;
use crate::world::{Stage, World};

/// How a man's time at a team ended: what a promise of his place comes to
/// (`sent`), a story's ending and the closing beat's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// His team dismissed him (`rules::dismiss`); he is on its books until
    /// he lands.
    Dismissed,
    /// Cut by his college staff, released by his club.
    Released,
    /// Traded by his club.
    Traded,
    /// At another school now: a transfer landed, or a move to another high
    /// school.
    Transferred,
    /// Off to the draft or into pro football.
    Declared,
    /// Out of high school, on to college or another road.
    Graduated,
    /// A pro whose deal ran out, gone as a free agent.
    Walked,
    /// Away from football for a while: a mission or a military term.
    Away,
    /// Left football.
    Retired,
    /// Off the books some other way (another league's club).
    Gone,
}

impl Exit {
    /// His team let him go: a promise of his place is broken (the promises
    /// design, section 2: "cut, traded or dismissed, it is broken").
    pub fn sent(self) -> bool {
        matches!(self, Exit::Dismissed | Exit::Released | Exit::Traded)
    }
}

/// A sit a team's own staff gave (`rules::sit`, `rules::ai_sit`,
/// `rules::club_sit`): a row in `Folk::out` or `Folk::ai_out` by his id and
/// its last day, or a club's games inside a pro's suspension count
/// (`ProCareer::suspended`; served first, `served`). His time there ending
/// ends it. A league's or a state's sit and a family leave aren't here:
/// they go with him.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sat {
    pub id: u32,
    pub team: Team,
    /// The row's last day (None: a club's games).
    pub until: Option<Date>,
    /// A club's games still to serve.
    pub games: u32,
}

/// The book's revision: a world that has run a night under J4 is at it,
/// and a save from before (0) cleans up on load (`after_load`).
pub const REV: u8 = 1;

/// What the closing reads night to night (one per world).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    /// `REV` once the world has run under J4.
    pub rev: u8,
    /// Your team and its men's ids (sorted) as of last night.
    pub team: Option<Team>,
    pub ids: Vec<u32>,
    /// The sits teams' own staffs gave that are still running.
    pub sat: Vec<Sat>,
    /// Men their team dismissed today: closed tonight (`dismissed`).
    pub dismissed: Vec<(u32, Team)>,
}

impl Book {
    pub fn is_empty(&self) -> bool {
        self.rev == 0 && self.team.is_none() && self.ids.is_empty() && self.sat.is_empty() && self.dismissed.is_empty()
    }
}

/// Whether a man is on a team's books: on its list and still in football,
/// as the roster count reads it (`counts::roster`). A man in the portal is.
pub fn on_books(w: &World, i: usize, team: Team) -> bool {
    let listed = match team {
        Team::College(p) => w.programs.get(p).is_some_and(|x| x.roster.contains(&i)),
        Team::Nfl(t) => w.clubs.get(t).is_some_and(|c| c.roster.contains(&i)),
        Team::High(h) => w.high_schools.get(h).is_some_and(|s| s.roster.contains(&i)),
        Team::Other(f) => w.others.teams.get(f).is_some_and(|t| t.roster.iter().any(|&k| k as usize == i)),
    };
    listed && w.people.get(i).is_some_and(|p| p.stage != Stage::Done)
}

/// Whether a man on your screens is in the portal: still yours until he
/// lands, and marked so.
pub fn in_portal(w: &World, id: u32) -> bool {
    super::person(w, id).is_some_and(|i| w.people[i].cal.portal.is_some())
}

/// How his time at `team` ended, read from where he is now.
pub fn how(w: &World, i: usize, team: Team) -> Exit {
    let p = &w.people[i];
    match p.stage {
        Stage::Done => return Exit::Retired,
        Stage::Away => return Exit::Away,
        _ => {}
    }
    match team {
        Team::College(c) => match p.stage {
            Stage::Declared | Stage::Pro | Stage::CflPool => Exit::Declared,
            Stage::College if p.cal.cut.is_some_and(|x| x.program as usize == c) => Exit::Released,
            Stage::College if p.college != Some(c) => Exit::Transferred,
            _ => Exit::Gone,
        },
        Team::High(h) => match p.stage {
            Stage::HighSchool if p.hs != h => Exit::Transferred,
            Stage::HighSchool => Exit::Gone,
            _ => Exit::Graduated,
        },
        Team::Nfl(c) => {
            let id = p.player.id;
            let today = w.today;
            let traded = w
                .market
                .picks
                .trades
                .iter()
                .rev()
                .take_while(|t| t.date.days_to(today) <= 7)
                .any(|t| t.player == id && t.seller == c);
            if traded {
                Exit::Traded
            } else if p.pro.as_ref().is_some_and(|x| x.expired && x.former == Some(c) && x.team.is_none()) {
                Exit::Walked
            } else if p.pro.as_ref().is_some_and(|x| x.team.is_some_and(|t| t != c)) {
                Exit::Gone
            } else {
                Exit::Released
            }
        }
        Team::Other(_) => Exit::Gone,
    }
}

/// The one function: his time at `team` is over (`exit`), so what is
/// keyed to him there closes today. A man still on its books (a dismissal)
/// keeps the sit that holds him out until he lands.
pub(crate) fn close(w: &mut World, id: u32, team: Team, exit: Exit) {
    let Some(i) = super::person(w, id) else { return };
    let gone = !on_books(w, i, team);
    super::talks::he_left(w, id, team, exit);
    if let Team::College(p) = team {
        super::ai_promise::he_left(w, id, p, exit.sent());
    }
    if gone {
        sits(w, id, team);
    }
    stories(w, i, team, exit);
    if Team::seat(w) == Some(team) {
        meetings(w, i, exit);
        letters(w, id);
        yours(w, id);
    }
}

/// Each night, after the portal's landings (`folk::step`, `hour::NIGHT`):
/// the men dismissed today, the men who left your team since last night,
/// and every man another team's store still keeps who is off its books.
pub(crate) fn night(w: &mut World) {
    w.folk.leaving.rev = REV;
    let mut gone: Vec<(u32, Team, Exit)> = Vec::new();
    for (id, t) in std::mem::take(&mut w.folk.leaving.dismissed) {
        gone.push((id, t, Exit::Dismissed));
    }
    let now = Team::seat(w);
    let mut ids: Vec<u32> = now.map_or(Vec::new(), |t| t.roster(w).iter().map(|&i| w.people[i].player.id).collect());
    ids.sort_unstable();
    if let Some(t) = now
        && w.folk.leaving.team == now
    {
        for &id in &w.folk.leaving.ids {
            if ids.binary_search(&id).is_err()
                && let Some(i) = super::person(w, id)
            {
                gone.push((id, t, how(w, i, t)));
            }
        }
    }
    w.folk.leaving.team = now;
    w.folk.leaving.ids = ids;
    strays(w, &mut gone);
    run(w, gone);
    // A sit that ran out is history.
    let today = w.today;
    w.folk.leaving.sat.retain(|s| s.games > 0 || s.until.is_some_and(|d| d >= today));
}

/// A man their team dismissed (`rules::dismiss`): closed tonight.
pub(crate) fn dismissed(w: &mut World, id: u32, team: Team) {
    if !w.folk.leaving.dismissed.contains(&(id, team)) {
        w.folk.leaving.dismissed.push((id, team));
    }
}

/// A file saved before J4: what it kept for men who had already left your
/// team closes on load, read the way each store reads him (a recruit still
/// to come and a man in the portal haven't left), and your team's books
/// start from today's. The AI's old rows run out on their own. A file from
/// since then loads as it was saved, so it plays on as it would have.
pub(crate) fn after_load(w: &mut World) {
    let old = w.folk.leaving.rev < REV;
    w.folk.leaving.rev = REV;
    if !old {
        return;
    }
    let Some(team) = Team::seat(w) else { return };
    let mut ids: Vec<u32> = team.roster(w).iter().map(|&i| w.people[i].player.id).collect();
    ids.sort_unstable();
    w.folk.leaving.team = Some(team);
    w.folk.leaving.ids = ids;
    let mut gone: Vec<(u32, Team, Exit)> = Vec::new();
    // Your promises his day would find lapsed or broken (`talks::lapsed`,
    // `sent_away`), but not a draft's, a recruit's who is still to come or
    // a man's in the portal.
    let today = w.today;
    for p in w.folk.promises.iter().filter(|p| p.kept.is_none() && p.team.is_none_or(|t| t == team)) {
        let super::talks::PromiseTo::Player(id) = p.to else { continue };
        let Some(i) = super::person(w, id) else { continue };
        let coming =
            matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool) || w.people[i].cal.portal.is_some();
        if matches!(p.kind, super::talks::PromiseKind::Draft(_)) || coming || on_books(w, i, team) {
            continue;
        }
        if super::talks::lapsed(w, p) || super::talks::sent_away(w, p) {
            gone.push((id, team, how(w, i, team)));
        }
    }
    // Your meetings about a man off your books.
    for s in w.folk.scenes.iter().filter(|s| !s.done && s.team == Some(team)) {
        let Some(id) = scene::subject_player(s) else { continue };
        let Some(i) = super::person(w, id) else { continue };
        if !on_books(w, i, team) && !matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool) {
            gone.push((id, team, how(w, i, team)));
        }
    }
    // Your sits before they kept their team: a row for a man off your
    // books goes, unless a league, the state or his family gave it (a
    // third targeting foul, the state's next game after an ejection, time
    // away for his family).
    let league = |why: &str| why.starts_with("away") || why.contains("targeting") || why.contains("state rule");
    let off = |w: &World, id: u32| super::person(w, id).is_none_or(|i| !on_books(w, i, team));
    let old: Vec<u32> = w
        .folk
        .out
        .iter()
        .filter(|x| x.1 >= today && !league(&x.2) && off(w, x.0))
        .filter(|x| !w.folk.leaving.sat.iter().any(|s| s.id == x.0 && s.until == Some(x.1)))
        .map(|x| x.0)
        .collect();
    w.folk.out.retain(|x| !(old.contains(&x.0) && !league(&x.2)));
    let benched: Vec<u32> = w.folk.benched.iter().map(|x| x.0).filter(|&id| off(w, id)).collect();
    w.folk.benched.retain(|x| !benched.contains(&x.0));
    for id in old.into_iter().chain(benched) {
        if let Some(i) = super::person(w, id)
            && !matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool)
        {
            gone.push((id, team, how(w, i, team)));
        }
    }
    // A man your team dismissed before it closed the night it happened.
    for i in team.roster(w) {
        let id = w.people[i].player.id;
        if super::rules::is_dismissed(w, id, today) {
            gone.push((id, team, Exit::Dismissed));
        }
    }
    strays(w, &mut gone);
    run(w, gone);
}

/// Every man a store keeps at a team he is off the books of: a team's own
/// sits, an AI staff's open promises (a recruit still to come hasn't left)
/// and the stories he leads there. A man still at the team by his own
/// record (`detect::team_of`) is passed over before its list is read: the
/// world's thousands of stories cost a lookup each a night.
fn strays(w: &World, gone: &mut Vec<(u32, Team, Exit)>) {
    let mut add = |i: usize, t: Team| {
        if !on_books(w, i, t) {
            gone.push((w.people[i].player.id, t, how(w, i, t)));
        }
    };
    for s in &w.folk.leaving.sat {
        if let Some(i) = super::person(w, s.id) {
            add(i, s.team);
        }
    }
    let here = |i: usize, t: crate::world::stories::TeamKey| storylines::detect::team_of(w, i) == Some(t);
    // The staffs' book of open promises is long and each one is a man to
    // find, so it is read on every core, in its order.
    let left: Vec<(usize, Team)> = (w.folk.ai_promises.promises.par_iter())
        .filter(|x| x.kept.is_none() && !x.lapsed)
        .filter_map(|x| {
            let i = super::person(w, x.to)?;
            let t = Team::College(x.prog as usize);
            let to_come = matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool);
            (!to_come && !here(i, storylines::team_key(t))).then_some((i, t))
        })
        .collect();
    for (i, t) in left {
        add(i, t);
    }
    // Only a story of these kinds is looked at, so its kind is asked before
    // its man is found.
    for s in w.storylines.open.iter().filter(|s| s.phase.open() && STORIES.contains(&s.def().key)) {
        let (Some(id), Some(t)) = (s.lead_player(), s.team) else { continue };
        let Some(i) = super::person(w, id) else { continue };
        if !here(i, t) {
            add(i, storylines::folk_team(t));
        }
    }
}

/// Closes each (man, team) once, in the order found.
fn run(w: &mut World, mut gone: Vec<(u32, Team, Exit)>) {
    let mut seen: Vec<(u32, Team)> = Vec::with_capacity(gone.len());
    gone.retain(|&(id, t, _)| {
        if seen.contains(&(id, t)) {
            false
        } else {
            seen.push((id, t));
            true
        }
    });
    for (id, t, exit) in gone {
        close(w, id, t, exit);
    }
}

/// The sits his team gave end with his time there: its rows in `out` and
/// `ai_out`, your benchings, a club's games inside his suspension count.
fn sits(w: &mut World, id: u32, team: Team) {
    let mine: Vec<Sat> = w.folk.leaving.sat.iter().filter(|s| s.id == id && s.team == team).copied().collect();
    // The games he still owed: the NCAA's go with him (`offfield`).
    super::offfield::left(w, id, team);
    if mine.is_empty() && Team::seat(w) != Some(team) {
        return;
    }
    w.folk.leaving.sat.retain(|s| !(s.id == id && s.team == team));
    for s in &mine {
        if let Some(d) = s.until {
            w.folk.out.retain(|x| !(x.0 == id && x.1 == d));
            if w.folk.ai_out.get(&id) == Some(&d) {
                w.folk.ai_out.remove(&id);
            }
        }
        if s.games > 0
            && let Some(i) = super::person(w, id)
            && let Some(c) = w.people[i].pro.as_mut()
        {
            c.suspended -= s.games.min(c.suspended);
        }
    }
    if Team::seat(w) == Some(team) {
        w.folk.benched.retain(|x| x.0 != id);
    }
}

/// A week of games served (`people::pro_trouble_week`): a club's games are
/// the first of his count. `serving` are the men whose count went down. A
/// club's games are never more than his count (an appeal that cut the
/// league's games leaves the club's whole only while they fit).
pub(crate) fn served(w: &mut World, serving: &[u32]) {
    let left: Vec<u32> = w
        .folk
        .leaving
        .sat
        .iter()
        .map(|s| {
            let owed = super::person(w, s.id).and_then(|i| w.people[i].pro.as_ref()).map_or(0, |c| c.suspended);
            let g = if serving.contains(&s.id) { s.games.saturating_sub(1) } else { s.games };
            g.min(owed)
        })
        .collect();
    for (s, g) in w.folk.leaving.sat.iter_mut().zip(left) {
        if s.until.is_none() {
            s.games = g;
        }
    }
}

/// The games a pro still owes his club, of those on his count.
pub(crate) fn club_games(w: &World, id: u32) -> u32 {
    w.folk.leaving.sat.iter().filter(|s| s.id == id && s.until.is_none()).map(|s| s.games).sum()
}

/// The men a club's games are being served for this week (before the
/// count goes down): in season, on a club, with games left.
pub(crate) fn serving(w: &World, in_season: bool) -> Vec<u32> {
    if !in_season {
        return Vec::new();
    }
    w.folk
        .leaving
        .sat
        .iter()
        .filter(|s| s.games > 0)
        .filter(|s| {
            super::person(w, s.id)
                .and_then(|i| w.people[i].pro.as_ref())
                .is_some_and(|c| c.suspended > 0 && c.team.is_some())
        })
        .map(|s| s.id)
        .collect()
}

/// The stories that end when their lead leaves the team they are about:
/// his job, his comeback, his record, his rise, his trouble and his last
/// season there. Recruiting, draft and leaving stories are answered by
/// where he goes, on their own endings; the rest aren't his. Proposed, not
/// confirmed.
pub const STORIES: &[&str] = &[
    "qb_battle",
    "qb_controversy",
    "veteran_job",
    "two_qb",
    "kicker_slump",
    "next_man_up",
    "freshman_starter",
    "position_switch",
    "injury_comeback",
    "second_chance",
    "fallen_star",
    "suspension_return",
    "record_chase",
    "career_record",
    "award_race",
    "bulletin_board",
    "revenge_game",
    "walk_on_star",
    "breakout",
    "bust",
    "late_round_gem",
    "two_way",
    "freshman_star",
    "arrest",
    "academics",
    "family_loss",
    "public_feud",
    "team_rules",
    "league_suspension",
    "nil_dispute",
    "social_storm",
    "second_opinion",
    "last_home_game",
    "final_season",
];

/// A story's ending when its lead left: the kind's own word for how he
/// went where it has one, else `left`.
pub fn ending(kind: &str, exit: Exit) -> &'static str {
    match (kind, exit) {
        ("arrest" | "team_rules", Exit::Dismissed) => "dismissed",
        ("veteran_job", Exit::Released) => "released",
        ("kicker_slump", Exit::Released) => "lost_job",
        ("second_chance", Exit::Released) => "cut_again",
        ("fallen_star", Exit::Released | Exit::Retired) => "done",
        ("injury_comeback", Exit::Retired) => "retired",
        ("final_season", Exit::Declared | Exit::Graduated | Exit::Retired) => "went_out",
        ("public_feud" | "second_opinion", _) => "split",
        _ => "left",
    }
}

/// The open stories he leads at `team` close, each with a closing beat that
/// says how he left, and your meeting about one closes with it; the other
/// stories there he is in get the fact. The same function closes them when
/// a decision sends him away (sanity check J3, `storylines::decided`).
fn stories(w: &mut World, i: usize, team: Team, exit: Exit) {
    storylines::decided::gone(w, team, i, exit);
}

/// How he left, in a sentence: "Iowa dismissed Jalen Ross.", "Jalen Ross
/// transferred to Cincinnati."
pub fn said(w: &World, i: usize, team: Team, exit: Exit) -> String {
    let name = w.people[i].name.clone();
    let here = crate::world::stories::team_in_text(w, storylines::team_key(team));
    let now = storylines::detect::team_of(w, i)
        .filter(|&t| t != storylines::team_key(team))
        .map(|t| crate::world::stories::team_in_text(w, t));
    let text = match exit {
        Exit::Dismissed => format!("{here} dismissed {name}."),
        Exit::Released if matches!(team, Team::College(_) | Team::High(_)) => format!("{here} cut {name}."),
        Exit::Released => format!("{here} released {name}."),
        Exit::Traded => match now {
            Some(to) => format!("{here} traded {name} to {to}."),
            None => format!("{here} traded {name}."),
        },
        Exit::Transferred => match now {
            Some(to) => format!("{name} transferred to {to}."),
            None => format!("{name} left {here}."),
        },
        Exit::Declared => format!("{name} left {here} for the draft."),
        Exit::Graduated => format!("{name} has moved on from {here}."),
        Exit::Walked => format!("{name} left {here} as a free agent."),
        Exit::Away => format!("{name} has stepped away from football for now."),
        Exit::Retired if let Some(e) = crate::world::career_end::ended(w, w.people[i].player.id) => {
            format!("An injury ended {name}'s career: {}.", e.why())
        }
        Exit::Retired if matches!(team, Team::College(_) | Team::High(_)) => format!("{name} has given up football."),
        Exit::Retired => format!("{name} has retired."),
        Exit::Gone => match now {
            Some(to) => format!("{name} left {here} for {to}."),
            None => format!("{name} has left {here}."),
        },
    };
    upper_first(&text)
}

/// Your meetings about him close (with their hand-offs), and the "still
/// your call" lines talks about him left stop waiting on you.
fn meetings(w: &mut World, i: usize, exit: Exit) {
    let id = w.people[i].player.id;
    let team = Team::seat(w);
    let open: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| !s.done && s.team.is_none_or(|t| Some(t) == team) && scene::subject_player(s) == Some(id))
        .map(|s| s.id)
        .collect();
    if !open.is_empty() {
        let what = team.map_or_else(String::new, |t| said(w, i, t, exit));
        for s in open {
            scene::leave(w, s, |_, s| {
                s.handed = Some("nobody: he has left".into());
                s.outcome.insert(0, format!("{what} The meeting is off."));
            });
        }
        super::persona::office::prune(w);
    }
    // His open rule cases go with the meetings that held them.
    w.folk.cases.retain(|v| v.id != id);
    let name = super::plain(&w.people[i].name);
    super::settle_player_calls(w, id, &name);
}

/// The letters waiting on him are filed to read: an answer can no longer
/// act on him.
fn letters(w: &mut World, id: u32) {
    let Some(c) = w.career.as_mut() else { return };
    for m in c.desk.mails.iter_mut().filter(|m| m.answered.is_none() && m.job.is_none()) {
        let named = m.ids.contains(&id);
        m.ids.retain(|&x| x != id);
        if (m.about == Some((PLAYER_PAGE, id)) || named) && m.ids.is_empty() {
            m.answers.clear();
            m.answer_by = None;
        }
    }
}

/// The page code of a letter about a player (the game crate's
/// `ABOUT_PLAYER`).
const PLAYER_PAGE: u8 = 0;

/// Your other stores keyed by him at your team.
fn yours(w: &mut World, id: u32) {
    let f = &mut w.folk;
    f.lines.retain(|x| x.0 != id);
    f.mine.unseen.retain(|x| x.0 != id);
    f.rules.council.retain(|&x| x != id);
    f.told.remove(&id);
    f.moves_agreed.retain(|x| x.0 != id);
    f.live.persona.ready.retain(|r| r.player != id);
    if let Some(t) = f.takeover.as_mut() {
        t.risks.retain(|x| x.0 != id);
        t.claims.retain(|x| x.1 != id);
    }
    w.training.plans.retain(|p| p.id != id);
    crate::training::word::he_left(&mut w.training, id);
    w.training.yours_moved.retain(|&x| x != id);
}
