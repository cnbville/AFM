//! The captain promise (2026-11-18, GAPS "You'll be a captain"): telling
//! your player he'll be a captain is a promise the game holds you to.
//!
//! Real captains are named once camp is nearly done, at college usually by
//! a team vote (some head coaches pick their own), and in the NFL by the
//! players' vote once the 53 is set (`naming_day`). So the promise is
//! judged the day your room names its captains (`vote_day`), never on
//! games. Until 2026-12-31 both voted on camp's first day, so a man hurt in
//! camp or cut at the end of it had already been named; and last year's
//! captains who are back still lead the room until the vote.
//!
//! - The room names men who play the season (`plays`): not a man sitting it
//!   for grades or as a transfer, holding out, hurt or shut down past its last game, or
//!   with half of it or more still to sit (2026-12-30: before, camp's vote
//!   asked only his year in school, so rooms named men who couldn't play).
//!   A short injury or suspension keeps nobody off.
//! - The room votes as it always does. Voted in, the promise is kept.
//! - Not voted in, you keep your word: a head coach has the last say on
//!   his captains, so you name him one more captain beside the men the
//!   room voted. The room sees it: your name with the room drops by how
//!   far down its vote he was, and the men it put ahead of him who aren't
//!   captains feel passed over. A coach who picks his own captains anyway
//!   pays half: his room expects his picks.
//! - Turned off (the agenda's plan setting, `usage::set_off`), you let the
//!   vote stand: voted in he has it, else you broke it.
//! - A condition he missed ("if you keep your grades up") releases you: you
//!   don't name him over the vote.
//! - Promised where the room can hear (he tells his friends, a loud
//!   parent, a press conference), the room learns you promised a captaincy
//!   before the vote, and your name with the room drops a little.
//!
//! What he believes of it reads the vote as he sees it: his own place in
//! the room (ego lifts it), against how many captains it names; under a
//! coach who picks his own, the coach can deliver it.
//!
//! A captain's place that opens in season (2026-12-23, the people gap
//! read's gap 9: 100 captains had left their teams by December and all were
//! still listed, because camp's vote was the only thing that ever set the
//! list). Every morning a man who left his team (cut, traded, dismissed, in
//! the portal, out of football) comes off its captains (`day`). In season,
//! at the week's team meeting (Monday in college, Wednesday in the NFL), a
//! team short of captains fills the place, while it has games enough left.
//! A captain lost for the season stays one, as real ones do, and another
//! man steps in beside him (the Patriots named Dugger for Bentley and Henry
//! for Andrews in 2024, Indiana named Ramsey for Cronk in 2019, Denver's
//! room voted Welker in for Clady in 2013).
//!
//! - The man is the next in the same vote as camp's, on the roles they play
//!   now: a strict head coach picks him, else the room votes. An offense or
//!   a defense left with no captain gets its own man first (why Mayo named
//!   Dugger: a voice on that side of the ball).
//! - Your team: a captain comes by your office (`scene::Kind::Captains`).
//!   Let the room vote, name your own man (over the room's order it costs
//!   what it costs at camp), or play on with the captains you have. Missed
//!   or handed on, the room votes.
//! - Out of season nobody votes: the place waits for the next camp.
//!
//! A captaincy taken away for misconduct is `taken`.
//!
//! Every size here is Claude's (proposed, not confirmed).

pub mod taken;

use super::scene::{self, Kind, Scene, Who};
use super::talks::{PromiseKind, PromiseTo, Reason};
use super::{Name, Team};
use crate::calendar::{Date, Weekday, YearDates};
use crate::player::Trait;
use crate::same::Same;
use crate::world::{Stage, World, people};

/// Days past the naming before a captain promise that never met a vote is
/// judged on the captains as they stand (he left, the room never voted).
pub const GRACE: i32 = 14;

/// Your name with the room for each man the room put ahead of him that you
/// passed to name him (at most `PASSED_MAX`). Proposed, not confirmed.
pub const OVER_ROOM: f32 = 0.02;

/// The most men passed that count against you.
pub const PASSED_MAX: usize = 6;

/// The men passed over who feel it: the first few ahead of him.
pub const FELT: usize = 3;

/// What a passed-over man loses: trust in you and mood.
pub const PASSED_TRUST: f32 = 0.02;
pub const PASSED_MOOD: f32 = -0.03;

/// Your name with the room when it hears you promised a captaincy before
/// the vote.
pub const HEARD_ROOM: f32 = 0.03;

/// The day a college program names this season's captains: the Monday
/// before its opener's week, 9 to 12 days before a Thursday to Sunday
/// opener. Twenty real votes of 2022-26 were announced a median 11 days
/// before the team's own opener, the middle half 8 to 14 (Penn State,
/// Illinois and Ohio State 14, Missouri 12, Michigan State and NC State 11,
/// Michigan and NDSU 9, Purdue and Pitt 8, Duke 3; a few before camp).
fn college_day(opener: Date) -> Date {
    let d = opener.add(-7);
    d.add(-((d.weekday() as i32 - Weekday::Mon as i32).rem_euclid(7)))
}

/// The day the NFL's clubs name theirs: the Monday of the opening week,
/// with the 53 set (the 2025 and 2026 clubs' announcements ran from the day
/// after the final cuts to that Wednesday).
fn nfl_day(y: &YearDates) -> Date {
    let d = y.nfl_kickoff.on_or_after(Weekday::Sun).add(-6);
    d.max(y.cutdown.date.add(1))
}

/// Each college program's first game this season, by its place in the list.
fn openers(w: &World) -> Vec<Option<Date>> {
    let mut v = vec![None; w.programs.len()];
    if let Some(cs) = w.college.as_ref().filter(|c| c.year == w.dates.season) {
        for g in &cs.games {
            for t in [g.home, g.away] {
                if let Some(x) = v.get_mut(t)
                    && x.is_none_or(|d| g.date < d)
                {
                    *x = Some(g.date);
                }
            }
        }
    }
    v
}

/// The vote's day in a year whose schedule isn't out: a college's from the
/// season's opening Saturday.
fn usual_day(team: Team, y: &YearDates) -> Option<Date> {
    match team {
        Team::College(_) => Some(college_day(y.cfb_opener().unwrap_or(y.fall_camp.add(25))).max(y.fall_camp.add(1))),
        Team::Nfl(_) => Some(nfl_day(y)),
        _ => None,
    }
}

/// The day `team` names this season's captains, from its own schedule;
/// never before camp's second day. None where the world names no captains
/// (a high school, another league).
pub fn naming_day(w: &World, team: Team) -> Option<Date> {
    if let Team::College(p) = team
        && let Some(o) = openers(w).get(p).copied().flatten()
    {
        return Some(college_day(o).max(w.dates.fall_camp.add(1)));
    }
    usual_day(team, &w.dates)
}

/// The last season `team` named captains for (0: never).
fn named_for(w: &World, team: Team) -> i32 {
    match team {
        Team::College(p) => w.programs.get(p).map_or(0, |x| x.captains_for),
        Team::Nfl(t) => w.clubs.get(t).map_or(0, |c| c.captains_for),
        _ => 0,
    }
}

/// Whether `team` has named this season's captains: until it does, its list
/// holds last year's who are back.
pub fn named_this_year(w: &World, team: Team) -> bool {
    named_for(w, team) >= w.dates.season
}

/// Whether he is a captain by a vote or a pick: never a man who only leads
/// a room that has none (`takeover::captains_of` fills those in). A high
/// school names none in the world, so its leaders are its captains.
pub fn is_captain(w: &World, team: Team, i: usize) -> bool {
    match team {
        Team::College(_) | Team::Nfl(_) => list(w, team).contains(&i),
        _ => super::takeover::captains_of(w, team).contains(&i),
    }
}

/// The day your room next names its captains (`naming_day`), next year's
/// once this year's are named. None where the world names no captains.
pub fn next_naming(w: &World) -> Option<Date> {
    let team = Team::seat(w)?;
    let d = naming_day(w, team)?;
    if named_this_year(w, team) || d < w.today { usual_day(team, &YearDates::new(w.dates.season + 1)) } else { Some(d) }
}

/// Whether you can promise him a captaincy: the college or NFL team you run,
/// and he's on it.
pub fn open(w: &World, i: usize) -> bool {
    Team::run(w).is_some_and(|t| matches!(t, Team::College(_) | Team::Nfl(_)) && t.roster(w).contains(&i))
}

/// How likely it looks to him: within the captains his read of the vote
/// names (his own score lifted by his ego), 0.9; each place beyond them
/// 0.1 less, to 0.35. A man the room can't vote yet (a college first-year)
/// reads it at the floor. Under a coach who picks his own captains, it's
/// the coach's to give: 0.9.
pub fn likely(w: &World, i: usize) -> f64 {
    let Some(team) = Team::seat(w) else { return 0.5 };
    let Some(crate::world::people::RoomRead { votes, strict, n }) = crate::world::people::room_read(w, team) else {
        return 0.5;
    };
    if taken::barred(w, i) {
        return 0.35;
    }
    if strict {
        return 0.9;
    }
    let Some(mine) = votes.iter().find(|v| v.0 == i).map(|v| v.1) else { return 0.35 };
    let ego = w.people[i].player.personality.traits.z(Trait::Ego).max(0.0);
    let me = mine + 1.5 * ego;
    let ahead = votes.iter().filter(|v| v.0 != i && v.1 > me).count();
    if ahead < n { 0.9 } else { (0.9 - 0.1 * (ahead + 1 - n) as f64).max(0.35) }
}

/// Your open captain promises to men on `team`'s roster: (promise index,
/// his index).
fn open_promises(w: &World, team: Team) -> Vec<(usize, usize)> {
    let roster = team.roster(w);
    (0..w.folk.promises.len())
        .filter_map(|k| {
            let p = &w.folk.promises[k];
            let PromiseTo::Player(id) = p.to else { return None };
            if p.kind != PromiseKind::Captain || p.kept.is_some() || p.made > w.today {
                return None;
            }
            let i = super::person(w, id)?;
            roster.contains(&i).then_some((k, i))
        })
        .collect()
}

/// When your room names its captains: each man you promised a captaincy
/// whom the vote left out, you name beside them, unless you turned the
/// promise's plan setting off or he missed its condition. `votes` is the
/// room's vote, best first; `captains` the men it named, to which he is
/// added. The room's costs land here.
pub(crate) fn name(w: &mut World, team: Team, votes: &[(usize, f64)], strict: bool, captains: &mut Vec<usize>) {
    let n = captains.len();
    let last = season_end(w, team);
    for (k, i) in open_promises(w, team) {
        // One who lost it over what he did and hasn't earned it back is
        // released or broken by its verdict, never named over the room.
        if captains.contains(&i) || taken::barred(w, i) {
            continue;
        }
        let p = w.folk.promises[k].clone();
        if p.terms.off || super::promise::cond_now(w, i, &p) == Some(false) {
            continue;
        }
        // The men the room put ahead of him who aren't captains: all of the
        // rest for a man it couldn't vote (a first-year).
        let rank = votes.iter().position(|v| v.0 == i).unwrap_or(votes.len());
        let passed: Vec<usize> = votes[n.min(rank)..rank]
            .iter()
            .map(|v| v.0)
            .filter(|&j| !captains.contains(&j) && plays(w, team, j, last))
            .collect();
        let over = if rank >= votes.len() { PASSED_MAX } else { passed.len().min(PASSED_MAX) };
        pass_over(w, &passed, over, strict);
        captains.push(i);
        let who = super::player_link(w, i);
        let how = if !plays(w, team, i, last) {
            "He can't play this season, so the room passed over him; you named him a captain anyway, as you told him."
                .to_string()
        } else if strict {
            "You named your captains, and he is one of them, as you told him.".to_string()
        } else if over == 0 {
            "The room's vote left him just outside; you named him a captain beside the men it voted, as you told him."
                .to_string()
        } else {
            let first = passed.first().map(|&j| super::player_link(w, j));
            match first {
                Some(f) if passed.len() > 1 => format!(
                    "The room's vote left him out; you named him a captain beside the men it voted, as you told him. The room noticed: {f} and others got more votes."
                ),
                Some(f) => format!(
                    "The room's vote left him out; you named him a captain beside the men it voted, as you told him. The room noticed: {f} got more votes."
                ),
                None => "The room couldn't vote him yet; you named him a captain yourself, as you told him. The room noticed."
                    .to_string(),
            }
        };
        super::note(w, "talk", "Your promises".into(), format!("{who}: {how}"), None);
    }
}

/// You named a man over the room: your name with it drops by how many men
/// it had ahead of him (`over`), and the first of them feel it. A coach who
/// picks his own pays half.
fn pass_over(w: &mut World, passed: &[usize], over: usize, strict: bool) {
    let half = if strict { 0.5 } else { 1.0 };
    w.folk.mine.word(Name::Room, -OVER_ROOM * over as f32 * half);
    for &j in passed.iter().take(FELT) {
        let q = &mut w.people[j];
        q.trust = (q.trust - PASSED_TRUST * half).max(0.0);
        let id = q.player.id;
        super::talks::mood_event(w, id, Reason::Room, PASSED_MOOD * half);
    }
}

/// After your room named its captains: every open captain promise to a man
/// on it is judged today (`promise::judge`, `talks::check_promises`).
pub(crate) fn named(w: &mut World, team: Team) {
    // A new year's captains: no place is open.
    w.folk.captains = Book { team: Some(team), ..Default::default() };
    let due: Vec<usize> = open_promises(w, team).into_iter().map(|x| x.0).collect();
    judge(w, due);
}

/// Judges these captain promises today.
fn judge(w: &mut World, due: Vec<usize>) {
    let today = w.today;
    if due.is_empty() {
        return;
    }
    for k in due {
        w.folk.promises[k].due = today;
    }
    super::talks::check_promises(w, today);
}

/// How a captain promise came out, from the captains your room has now:
/// named, kept; else released when he missed its condition; else broken.
pub fn verdict(w: &World, p: &super::talks::Promise, i: usize) -> super::promise::Verdict {
    use super::promise::Verdict;
    let named = Team::seat(w).is_some_and(|t| t.roster(w).contains(&i) && is_captain(w, t, i));
    if named {
        Verdict::Kept
    } else if super::promise::cond_now(w, i, p) == Some(false) || taken::fair(w, w.people[i].player.id) {
        Verdict::Released(0.0)
    } else {
        Verdict::Broken(1.0)
    }
}

/// The room hears you promised a captaincy before the vote (the promised
/// man told his friends, a loud parent, a press conference): your name with
/// the room drops. Returns what happened, in words.
pub(crate) fn heard(w: &mut World, name: &str) -> String {
    w.folk.mine.word(Name::Room, -HEARD_ROOM);
    format!("Word got around the room that you promised {name} a captaincy before the vote.")
}

// --- A place that opens in season ---------------------------------------------------------

/// The games a team must still have to play for a captain's place to be
/// filled: with one left, nobody holds a vote.
pub const GAMES_LEFT: usize = 2;

/// A season's length from camp, where no schedule says.
const SEASON_DAYS: i32 = 120;

/// What being named in season does to his mood.
pub const NAMED_MOOD: f32 = 0.05;

/// The men your office offers by name, the room's order first.
const OFFERED: usize = 5;

/// The meeting's answers: the room votes, play on, or a man by his place
/// among the scene's people (`NAME` + k).
const VOTE: u32 = 90;
const PLAY_ON: u32 = 91;
const NAME: u32 = 100;

/// Your team's open places this season.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    pub team: Option<Team>,
    /// Captains who left since your last answer: name and what became of him.
    pub gone: Vec<(String, String)>,
    /// Places you chose to leave open.
    pub open: usize,
}

impl Book {
    pub fn is_empty(&self) -> bool {
        *self == Book::default()
    }
}

fn list(w: &World, team: Team) -> &[usize] {
    match team {
        Team::College(p) => w.programs.get(p).map_or(&[], |x| &x.captains),
        Team::Nfl(t) => w.clubs.get(t).map_or(&[], |c| &c.captains),
        _ => &[],
    }
}

fn list_mut(w: &mut World, team: Team) -> Option<&mut Vec<usize>> {
    match team {
        Team::College(p) => w.programs.get_mut(p).map(|x| &mut x.captains),
        Team::Nfl(t) => w.clubs.get_mut(t).map(|c| &mut c.captains),
        _ => None,
    }
}

/// Whether he has left the team. A man in the portal, cut or dismissed is
/// on a college's books until he lands, and no longer its captain.
fn left(w: &World, team: Team, i: usize) -> bool {
    if !super::leaving::on_books(w, i, team) {
        return true;
    }
    let p = &w.people[i];
    matches!(team, Team::College(_))
        && (p.stage != Stage::College
            || p.cal.portal.is_some()
            || p.cut_here().is_some()
            || super::rules::is_dismissed(w, p.player.id, w.today))
}

/// What became of a captain who left, in words after his name.
fn left_why(w: &World, i: usize) -> String {
    let p = &w.people[i];
    if p.stage == Stage::Done && crate::world::career_end::ended(w, p.player.id).is_some() {
        "had his career ended by an injury".into()
    } else if p.stage == Stage::Done {
        "left football".into()
    } else if let Some(c) = p.pro.as_ref() {
        match c.team {
            Some(t) => format!("is with the {} now", w.nfl_team_name(t)),
            None => "was let go".into(),
        }
    } else if super::rules::is_dismissed(w, p.player.id, w.today) {
        "was dismissed".into()
    } else if p.cut_here().is_some() {
        "was cut".into()
    } else if p.cal.portal.is_some() {
        "is in the transfer portal".into()
    } else {
        "is no longer on the team".into()
    }
}

/// Whether he is lost for the season, whose last game is on `last`: hurt,
/// suspended or shut down past it. Why, in words after his name.
fn lost(w: &World, i: usize, last: Date) -> Option<&'static str> {
    let p = &w.people[i];
    let id = p.player.id;
    let pro = p.pro.as_ref();
    if w.training.hurt_out(id, w.today) && w.training.hurt_out(id, last)
        || pro.is_some_and(|c| c.ir_out || c.out_days > 0 && w.today.add(c.out_days as i32) > last)
    {
        return Some("is out hurt for the season");
    }
    if w.folk.out.iter().any(|x| x.0 == id && x.1 >= last) || w.folk.ai_out.get(&id).is_some_and(|&x| x >= last) {
        return Some("is out for the rest of the season");
    }
    (pro.is_none() && w.college.as_ref().is_some_and(|c| c.out.contains_key(&id))).then_some("is done for the season")
}

/// The days of the games a team still has on its schedule.
fn games_left(w: &World, team: Team) -> Vec<Date> {
    let mut v: Vec<Date> = match team {
        Team::College(p) => w.college.as_ref().map_or_else(Vec::new, |cs| {
            cs.games
                .iter()
                .filter(|g| (g.home == p || g.away == p) && g.played.is_none() && g.date >= w.today)
                .map(|g| g.date)
                .collect()
        }),
        Team::Nfl(_) => super::facts::team_games(w, team).into_iter().map(|g| g.0).filter(|&g| g >= w.today).collect(),
        _ => Vec::new(),
    };
    v.sort_unstable();
    v
}

/// Whether he plays this season, which ends on `last`, as the room knows
/// it the day it names a captain: a man sitting it for grades or as a
/// transfer, cut, holding out, hurt or shut down past its last game, or
/// with `offfield::LONG` games or more still to sit isn't named.
pub(crate) fn plays(w: &World, team: Team, i: usize, last: Date) -> bool {
    let p = &w.people[i];
    if matches!(team, Team::College(_))
        && (p.stage != Stage::College || crate::world::season::sits_fall(p) || p.cut_here().is_some())
    {
        return false;
    }
    let away = p
        .pro
        .as_ref()
        .is_some_and(|c| c.suspended >= super::offfield::LONG as u32 || c.hold == crate::world::pro::market::Hold::Out);
    !away && !super::offfield::sits_long(w, p.player.id) && lost(w, i, last).is_none()
}

/// The last game on the schedule of the season coming or under way; with no
/// games scheduled, `SEASON_DAYS` from today.
pub(crate) fn season_end(w: &World, team: Team) -> Date {
    games_left(w, team).last().copied().unwrap_or_else(|| w.today.add(SEASON_DAYS))
}

/// The last game of a season worth naming a captain for: this year's
/// captains are named and enough games are left.
fn season(w: &World, team: Team) -> Option<Date> {
    if !matches!(team, Team::College(_) | Team::Nfl(_)) || !named_this_year(w, team) {
        return None;
    }
    let v = games_left(w, team);
    (v.len() >= GAMES_LEFT).then(|| v[v.len() - 1])
}

fn full(team: Team) -> usize {
    if matches!(team, Team::Nfl(_)) { people::CAPTAINS.1 } else { people::CAPTAINS.0 }
}

/// The places open on a team whose season ends on `last`.
fn short(w: &World, team: Team, last: Date) -> usize {
    let here = list(w, team).iter().filter(|&&i| lost(w, i, last).is_none()).count();
    full(team).saturating_sub(here + taken::held(w, team))
}

/// His side of the ball: offense, defense, or neither (a specialist).
fn side(w: &World, i: usize) -> Option<bool> {
    let pos = w.people[i].player.position;
    (!pos.is_specialist()).then(|| crate::world::systems::offense(pos))
}

/// The side of the ball no captain speaks for (true: the offense).
fn bare(w: &World, team: Team, last: Date) -> Option<bool> {
    let has = |o: bool| list(w, team).iter().any(|&i| side(w, i) == Some(o) && lost(w, i, last).is_none());
    if !has(true) {
        Some(true)
    } else if !has(false) {
        Some(false)
    } else {
        None
    }
}

/// Who can take the place, best first: the vote, with a side that has no
/// captain first.
fn order(w: &World, team: Team, last: Date, strict: bool, ballots: bool) -> Vec<usize> {
    let caps = list(w, team);
    let mut v = people::room_vote(w, team, strict, ballots);
    v.retain(|&i| !caps.contains(&i) && !left(w, team, i) && plays(w, team, i, last) && !taken::barred(w, i));
    if let Some(o) = bare(w, team, last) {
        v.sort_by_key(|&i| side(w, i) != Some(o));
    }
    v
}

/// He is a captain from today. At your team a captaincy you promised him is
/// kept.
fn seat_one(w: &mut World, team: Team, i: usize) {
    let Some(v) = list_mut(w, team) else { return };
    v.push(i);
    let id = w.people[i].player.id;
    w.folk.taken.retain(|t| t.id != id);
    super::talks::mood_event(w, id, Reason::Room, NAMED_MOOD);
    if Team::seat(w) == Some(team) {
        let due = open_promises(w, team).into_iter().filter(|x| x.1 == i).map(|x| x.0).collect();
        judge(w, due);
    }
}

/// Fills every open place by the vote. Returns the men named.
fn fill(w: &mut World, team: Team, last: Date, strict: bool, places: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for _ in 0..places {
        let Some(&i) = order(w, team, last, strict, true).first() else { break };
        seat_one(w, team, i);
        out.push(i);
    }
    out
}

fn strict(w: &World, team: Team) -> bool {
    team.head_coach(w).is_some_and(|c| w.coaches[c].measured().discipline >= people::STRICT)
}

/// The year's vote (or a strict head coach's picks), on `naming_day`: the
/// best of the room's vote who play the season (`plays`), each on the role
/// camp gave him; at your team the men you promised it beside them.
fn vote_day(w: &mut World, team: Team) {
    let pick = strict(w, team);
    let votes = people::room_ballots(w, team, pick, true);
    if votes.is_empty() {
        return;
    }
    let last = season_end(w, team);
    let can = |i: usize| plays(w, team, i, last) && !taken::barred(w, i);
    let mut men: Vec<usize> = votes.iter().map(|x| x.0).filter(|&i| can(i)).take(full(team)).collect();
    let yours = Team::seat(w) == Some(team);
    if yours {
        name(w, team, &votes, pick, &mut men);
    }
    let season = w.dates.season;
    match team {
        Team::College(p) => {
            w.programs[p].captains = men.clone();
            w.programs[p].captains_for = season;
        }
        Team::Nfl(t) => {
            w.clubs[t].captains = men.clone();
            w.clubs[t].captains_for = season;
        }
        _ => return,
    }
    // The room is read again with the men who hold it.
    super::season_mood::reread(w, team);
    if yours {
        let names: Vec<String> = men.iter().map(|&i| w.people[i].name.clone()).collect();
        let how = if pick { "You named your captains for the season" } else { "The room voted its captains" };
        let text = format!("{how}: {}.", crate::text::list(&names));
        let today = w.today;
        super::post_mine(w, today, crate::calendar::Loudness::Small, false, "people: captains", &text);
        named(w, team);
    }
}

/// Your promises of a captaincy wait for this season's vote: one due before
/// it (made when your schedule wasn't out, or in a career from when the
/// room voted on camp's first day) is judged with it.
fn wait_for_vote(w: &mut World) {
    let Some(team) = Team::seat(w) else { return };
    if named_this_year(w, team) {
        return;
    }
    let Some(day) = naming_day(w, team).filter(|&d| d >= w.today) else { return };
    let due = day.add(GRACE);
    for p in w.folk.promises.iter_mut().filter(|p| p.kept.is_none()) {
        if p.kind == PromiseKind::Captain && p.due < due {
            p.due = due;
        }
        let Some(s) = p.shape.as_deref_mut() else { continue };
        let mut moved = false;
        for x in s.parts.iter_mut() {
            if x.fact == super::parts::Fact::Captain && x.done.is_none() && x.day < due {
                x.day = due;
                p.due = p.due.max(due);
                moved = true;
            }
        }
        // His side of it runs as long as yours.
        for x in s.side.iter_mut().filter(|x| moved && x.done.is_none() && x.day < due) {
            x.day = due;
        }
    }
}

/// A file from before the vote moved to the end of camp (2026-12-31): a
/// team whose camp has opened has already named this season's captains, and
/// keeps them; the rest vote on the new day.
pub(crate) fn after_load(w: &mut World) {
    let season = w.dates.season;
    let camp = w.college.as_ref().is_some_and(|c| c.year == season && c.started);
    for p in w.programs.iter_mut().filter(|p| p.captains_for == 0 && !p.captains.is_empty()) {
        p.captains_for = if camp { season } else { season - 1 };
    }
    let camp = w.today >= w.dates.veterans_report;
    for c in w.clubs.iter_mut().filter(|c| c.captains_for == 0 && !c.captains.is_empty()) {
        c.captains_for = if camp { season } else { season - 1 };
    }
}

/// Every morning: the men who left come off their team's captains, a team
/// whose day it is names the year's captains, and on
/// the day of the week's team meeting a team short of captains fills the
/// place. The team you run comes to you; an assistant's head coach sees to
/// his own.
pub(crate) fn day(w: &mut World, d: Date) {
    let mine = Team::run(w);
    if w.folk.captains.team != mine {
        w.folk.captains = Book { team: mine, ..Default::default() };
    }
    wait_for_vote(w);
    taken::day(w, d);
    // The schedule is read only while camps are on.
    let camp = d > w.dates.fall_camp && d <= w.dates.fbs_regular_end;
    let opens = if camp { openers(w) } else { Vec::new() };
    let usual = [usual_day(Team::College(0), &w.dates), usual_day(Team::Nfl(0), &w.dates)];
    let teams = (0..w.programs.len()).map(Team::College).chain((0..w.clubs.len()).map(Team::Nfl));
    for team in teams.collect::<Vec<_>>() {
        let gone: Vec<usize> = list(w, team).iter().copied().filter(|&i| left(w, team, i)).collect();
        if !gone.is_empty() {
            if mine == Some(team) {
                for &i in &gone {
                    let x = (super::player_link(w, i), left_why(w, i));
                    w.folk.captains.gone.push(x);
                }
            }
            if let Some(v) = list_mut(w, team) {
                v.retain(|i| !gone.contains(i));
            }
        }
        // The day itself, or the first morning past it while there is a
        // season left (a career or a team that starts late).
        if !named_this_year(w, team) {
            let day = match team {
                Team::College(p) if camp => opens[p].map(|o| college_day(o).max(w.dates.fall_camp.add(1))).or(usual[0]),
                Team::Nfl(_) => usual[1],
                _ => None,
            };
            if day.is_some_and(|x| d == x || d > x && games_left(w, team).len() >= GAMES_LEFT) {
                vote_day(w, team);
            }
            continue;
        }
        let meets = match team {
            Team::Nfl(_) => Weekday::Wed,
            _ => Weekday::Mon,
        };
        if d.weekday() != meets {
            continue;
        }
        // A full list with nobody hurt or sitting has no place open: the
        // schedule is read only for the few that might.
        let far = d.add(1);
        if list(w, team).iter().filter(|&&i| lost(w, i, far).is_none()).count() >= full(team) {
            continue;
        }
        let Some(last) = season(w, team) else { continue };
        let places = short(w, team, last);
        if mine != Some(team) {
            let pick = strict(w, team);
            // It plays on without a man who lost it for misconduct, unless a
            // side of the ball has nobody left.
            let quiet = if bare(w, team, last).is_some() { 0 } else { taken::quiet(w, team) };
            fill(w, team, last, pick, places.saturating_sub(quiet));
        } else if places > w.folk.captains.open && !w.folk.scenes.iter().any(|s| s.kind == Kind::Captains && !s.done) {
            let mut s = Scene::new(Kind::Captains, d, "The room is a captain short");
            s.place = "Your office".into();
            s.team = Some(team);
            s.his_ask = true;
            scene::add(w, s);
        }
    }
    // Your captains ask for a man who has earned his place back.
    if let Some(team) = mine {
        let meets = if matches!(team, Team::Nfl(_)) { Weekday::Wed } else { Weekday::Mon };
        if d.weekday() == meets && !w.folk.scenes.iter().any(|s| s.kind == Kind::Captains && !s.done) {
            taken::asks(w, team, d);
        }
    }
}

/// Your places still to answer for, with the season's last game.
fn yours(w: &World, s: &Scene) -> Option<(Team, Date, usize)> {
    let team = s.team.filter(|&t| Team::run(w) == Some(t))?;
    let last = season(w, team)?;
    let n = short(w, team, last).saturating_sub(w.folk.captains.open);
    (n > 0).then_some((team, last, n))
}

/// The captains who are gone or lost for the season, in words.
fn missing(w: &World, team: Team, last: Date) -> Vec<String> {
    let mut v: Vec<String> = w.folk.captains.gone.iter().map(|(n, why)| format!("{n} {why}")).collect();
    v.extend(
        list(w, team).iter().filter_map(|&i| lost(w, i, last).map(|why| format!("{} {why}", super::player_link(w, i)))),
    );
    v
}

/// The men you can name, the room's order first, with a man you promised it
/// among them; and how many the room has ahead of each.
fn offer(w: &World, team: Team, last: Date) -> Vec<(usize, Vec<usize>, usize)> {
    let v = order(w, team, last, false, false);
    let mut out: Vec<usize> = v.iter().copied().take(OFFERED).collect();
    for (_, i) in open_promises(w, team) {
        let free = !list(w, team).contains(&i) && !taken::barred(w, i);
        if free && !out.contains(&i) && !left(w, team, i) && lost(w, i, last).is_none() {
            out.push(i);
        }
    }
    out.into_iter()
        .map(|i| match v.iter().position(|&j| j == i) {
            Some(k) => (i, v[..k].to_vec(), k.min(PASSED_MAX)),
            // The room can't vote him yet (a first-year): over everyone.
            None => (i, v.clone(), PASSED_MAX),
        })
        .collect()
}

/// Puts today's choices on the meeting.
fn choices(w: &World, s: &mut Scene, team: Team, last: Date) {
    s.picks.clear();
    s.who.truncate(1);
    s.pick(
        VOTE,
        "Let the room vote",
        "Listen",
        "calm",
        "The players choose. Nobody is passed over, and it may not be the man you'd pick.",
    );
    let half = strict(w, team);
    for (k, (i, ahead, _)) in offer(w, team, last).into_iter().enumerate() {
        let name = super::plain(&w.people[i].name);
        let promised = open_promises(w, team).iter().any(|x| x.1 == i);
        let mut hint = match ahead.first() {
            None => "The man the room looks to next. Nobody is passed over.".to_string(),
            Some(&j) => {
                let first = super::plain(&w.people[j].name);
                let who = match ahead.len() {
                    1 => first,
                    n => format!("{first} and {} {}", super::count_words(n - 1), super::noun(n - 1, "other")),
                };
                format!(
                    "The room has {who} ahead of him. They'd feel passed over, and your name with the room drops{}.",
                    if half { " a little: it knows you pick your own" } else { "" }
                )
            }
        };
        if promised {
            hint.push_str(" You told him he'd be a captain.");
        }
        let label = format!("Name {name}, {}", super::claims::rooms::class_phrase(w, i));
        s.pick(NAME + k as u32, label, "Tell it straight", "firm", &hint);
        s.who.push(Who::Player(w.people[i].player.id));
    }
    s.pick(
        PLAY_ON,
        "Play on with the captains we have",
        "Tell it straight",
        "calm",
        "Nobody steps in. You're asked again only if you lose another.",
    );
}

/// A captain at your door: who is gone, who the room looks to, and your
/// choices.
pub(crate) fn meet(w: &mut World, s: &mut Scene) {
    if s.b == taken::ASKS {
        return taken::meet(w, s);
    }
    let Some((team, last, n)) = yours(w, s) else {
        s.outcome.push("The captains are all here: nothing to settle.".into());
        s.end();
        return;
    };
    // The captain with the most say left brings it; with none left, the
    // man the room looks to next.
    let lead = |i: &usize| w.people[*i].player.personality.traits.get(Trait::Leadership);
    let order = order(w, team, last, false, false);
    let from = list(w, team)
        .iter()
        .copied()
        .filter(|&i| lost(w, i, last).is_none())
        .max_by(|a, b| lead(a).same_cmp(&lead(b)))
        .or(order.first().copied());
    let Some(from) = from else {
        s.end();
        return;
    };
    s.who = vec![Who::Player(w.people[from].player.id)];
    let gone = missing(w, team, last);
    if !gone.is_empty() {
        s.narrate(format!("{}.", gone.join("; ")));
    }
    if let Some(o) = bare(w, team, last) {
        s.narrate(format!("The {} has no captain left.", if o { "offense" } else { "defense" }));
    }
    let name = w.people[from].name.clone();
    let next: Vec<String> =
        order.iter().filter(|&&i| i != from).take(2).map(|&i| super::plain(&w.people[i].name)).collect();
    let talk = match next.as_slice() {
        [a, b] => format!(" Guys are talking about {a}, and some say {b}."),
        [a] => format!(" Guys are talking about {a}."),
        _ => String::new(),
    };
    let short = if n == 1 { "a captain".to_string() } else { format!("{} captains", super::count_words(n)) };
    s.them(
        &name,
        format!("Coach, we're {short} short.{talk} You want us to vote, or do you have a man in mind?"),
        None,
    );
    choices(w, s, team, last);
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    if s.b == taken::ASKS {
        return taken::answer_ask(w, s, code);
    }
    let Some((team, last, n)) = yours(w, s) else {
        s.outcome.push("The captains are all here: nothing to settle.".into());
        s.end();
        return;
    };
    match code {
        VOTE => vote(w, s, team, last, n),
        PLAY_ON => {
            w.folk.captains.open += n;
            w.folk.captains.gone.clear();
            s.outcome.push("You play on with the captains you have.".into());
            s.end();
        }
        _ => {
            // Read again on the day: a man who left since can't be named.
            let id = match s.who.get((code.saturating_sub(NAME)) as usize + 1) {
                Some(Who::Player(id)) if code >= NAME => *id,
                _ => return,
            };
            let man = offer(w, team, last).into_iter().find(|x| w.people[x.0].player.id == id);
            let Some((i, ahead, over)) = man else {
                s.narrate("He can't be a captain now.");
                choices(w, s, team, last);
                return;
            };
            let half = strict(w, team);
            pass_over(w, &ahead, over, half);
            seat_one(w, team, i);
            let him = super::player_link(w, i);
            s.outcome.push(match ahead.first() {
                None => format!("You named {him} a captain, the man the room looks to next."),
                Some(&j) => format!(
                    "You named {him} a captain. The room noticed: it had {} ahead of him.",
                    if ahead.len() > 1 {
                        format!("{} and others", super::player_link(w, j))
                    } else {
                        super::player_link(w, j)
                    }
                ),
            });
            if yours(w, s).is_some() {
                s.narrate("One more place is open.");
                choices(w, s, team, last);
            } else {
                w.folk.captains.gone.clear();
                s.end();
            }
        }
    }
}

/// The room votes the open places.
fn vote(w: &mut World, s: &mut Scene, team: Team, last: Date, n: usize) {
    let men = fill(w, team, last, false, n);
    w.folk.captains.gone.clear();
    s.outcome.push(if men.is_empty() {
        "The room had nobody to vote for: it plays on with the captains it has.".into()
    } else {
        let names: Vec<String> = men.iter().map(|&i| super::player_link(w, i)).collect();
        format!("The room voted {} a captain.", names.join(" and "))
    });
    s.end();
}

/// You didn't hold it: the room votes.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    if s.b == taken::ASKS {
        return taken::hand(w, s);
    }
    s.handed = Some("the room".into());
    if let Some((team, last, n)) = yours(w, s) {
        vote(w, s, team, last, n);
    }
}
