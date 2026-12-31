//! A college head coach's suspension, served in games (the gaps of 24
//! December 2026): who sits, from which game, how many he has sat, and when
//! he is back.
//!
//! - **Games, not weeks.** It counts his team's games as they are played,
//!   from the season's first one: a late August opener counts and an open
//!   week doesn't. The stand-in has the team only on the days the ban holds
//!   (`bars`): from the first game he misses to the last (since January 2024
//!   the NCAA's cover the days between games too), game days only for a
//!   conference's. Before and between them the man is at work.
//! - **A stand-in is no interim hire.** He is on `Program::sideline` like
//!   one, so anything that means an interim hire asks `interim_hire`.
//! - **It is the man's.** One who is no college head coach when the season
//!   comes still owes it: it waits for the first season he is, as long as
//!   the ruling runs (`last_season`), at whatever school. The NCAA writes it
//!   that way: "should he become employed" at a member school, he sits its
//!   first games (Jeremy Pruitt in 2023, Jim Harbaugh in 2024).
//! - **His school's own** (`charged`): facing a notice that charges him, a
//!   school sits its head coach itself before the ruling (Michigan, three
//!   games of Harbaugh's in 2023 and two of Sherrone Moore's in 2025), and
//!   the NCAA takes those games off its own (Moore: three, two of them
//!   sat).
//! - **His conference's** (`conference_step`): a staff caught scouting
//!   opponents in person during the season (the Big Ten and Harbaugh,
//!   November 2023).
//! - **Until he answers** (`until_he_answers`): under the College Sports
//!   Commission's participation agreement a school has to suspend anyone who
//!   won't cooperate until he does.
//!
//! Whose record the games go on is `led`'s: the stand-in's, but for a
//! conference's, which Michigan left with Harbaugh. Every size is proposed,
//! not confirmed.

use super::{Act, Case, Channel, Forum, Org, Part, Party, Penalty, case, coach_of};
use crate::calendar::infractions::{Body, Pending, RuleId as R};
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::claims::words::counted;
use crate::world::season::key_uniform;

/// Who sat him.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum By {
    /// The body that ruled on the case.
    #[default]
    Ruling,
    /// His school, before any ruling.
    School,
    /// His conference.
    Conference,
}

impl By {
    pub(crate) fn is_ruling(&self) -> bool {
        *self == By::Ruling
    }
}

/// `games` of a suspension with no number: until he answers.
pub const UNTIL_HE_ANSWERS: u8 = u8::MAX;

/// `served` in a file from before games were counted (`after_load`).
pub(crate) fn not_counted() -> u8 {
    u8::MAX
}

// --- Sizes (proposed, not confirmed) ------------------------------------------------

/// The share of schools that sit a head coach the notice charges before the
/// NCAA rules. Of six in football since 2013 whose head coach was still
/// there, Michigan's two did.
const SCHOOL_SITS: f64 = 0.3;
/// How much of the games it expects from the NCAA a school takes itself
/// (Michigan in 2025: two of three).
const SCHOOL_SHARE: f64 = 0.65;
/// A conference's: the first one in the sport came on this day, 23 days
/// after the NCAA told the Big Ten, for three games.
const CONFERENCE_FROM: (i32, u32, u32) = (2023, 11, 10);
const CONFERENCE_DAYS: i32 = 23;
const CONFERENCE_GAMES: usize = 3;
/// How sure the record has to be for a commissioner to act before the NCAA.
const CONFERENCE_SURE: f64 = 0.5;
/// The days an AI head coach holds out against the Commission.
const HOLDS_OUT: (i32, i32) = (7, 28);
/// A man who sat this many games of a season sat it out: a short schedule
/// owes nothing more.
const WHOLE_SEASON: u8 = 10;

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F5_0000_0000 ^ salt
}

// --- Who sits -----------------------------------------------------------------------------

/// One head coach suspension at the program he sits at.
#[derive(Clone, Copy, Debug)]
pub struct Sits {
    /// The case and the penalty's place in it.
    pub case: usize,
    pub n: usize,
    pub at: usize,
    pub season: i32,
    pub interim: Option<usize>,
    pub games: u8,
    pub served: u8,
    pub from: Option<Date>,
    pub by: By,
}

/// The head coach suspensions for a season. A suspended man sits where he
/// is a college head coach today; one who is none, or who was hired during
/// the season and leaves its games to the interim, sits nowhere.
pub fn of_season(w: &World, season: i32) -> Vec<Sits> {
    let mut v = Vec::new();
    for (k, c) in w.infractions.cases.iter().enumerate() {
        for (n, p) in c.penalties.iter().enumerate() {
            if let Penalty::Suspension { program, season: s, interim, games, coach, from, served, by } = *p
                && s == season
                && let Some(at) = coach.map_or(Some(program), |c| head_at(w, c))
                && (by.is_ruling() || at == program)
                && w.programs[at].head_coach.and_then(|h| w.coaches[h].job).is_none_or(|j| j.first_season() <= season)
            {
                v.push(Sits { case: k, n, at, season, interim, games, served, from, by });
            }
        }
    }
    v
}

/// The college program coach `c` is head coach of today.
pub(crate) fn head_at(w: &World, c: usize) -> Option<usize> {
    let j = w.coaches.get(c)?.job.as_ref()?;
    let Employer::College(p) = j.employer else { return None };
    (j.role == Role::HeadCoach && w.programs[p].head_coach == Some(c)).then_some(p)
}

/// The days of a program's games in a season, in order, none cancelled; the
/// ones a schedule on file has.
fn game_days(w: &World, p: usize, season: i32) -> Vec<Date> {
    let on_file = [w.college.as_ref(), w.college_prev.as_ref()];
    let Some(cs) = on_file.into_iter().flatten().find(|cs| cs.year == season) else { return Vec::new() };
    let mut v: Vec<Date> =
        cs.games.iter().filter(|g| g.involves(p) && g.played.is_none_or(|x| !x.cancelled)).map(|g| g.date).collect();
    v.sort_unstable();
    v
}

/// Whether he is out today: his team's season is on, the ban has begun and
/// he hasn't sat it all. A conference's holds its game days only (`bars`).
/// With no game of it on file yet, from September 1.
fn runs(w: &World, s: &Sits) -> bool {
    let Some(cs) = w.college.as_ref().filter(|cs| cs.started && !cs.finished && cs.year == s.season) else {
        return false;
    };
    if s.served >= s.games {
        return false;
    }
    match game_days(w, s.at, cs.year).into_iter().find(|&d| s.from.is_none_or(|f| d >= f)) {
        Some(_) if s.by == By::Conference => bars(w, s, w.today),
        Some(first) => w.today >= first,
        None => w.today >= s.from.unwrap_or(Date::ymd(cs.year, 9, 1)),
    }
}

/// Whether day `d` is one he is barred from the job on: from 12:01 a.m. of
/// the first game he misses to 11:59 p.m. of the last, the days between
/// too (the NCAA's since January 2024, and a school's own); a conference's
/// takes the game days only (Harbaugh ran practice, November 2023).
pub(crate) fn bars(w: &World, s: &Sits, d: Date) -> bool {
    let Some(cs) = w.college.as_ref().filter(|cs| cs.year == s.season && !cs.finished) else { return false };
    if s.served >= s.games {
        return false;
    }
    let from = |x: Date| s.from.is_none_or(|f| x >= f);
    let days: Vec<Date> = game_days(w, s.at, s.season).into_iter().filter(|&x| from(x)).collect();
    let Some(&first) = days.first() else { return false };
    // What he sat in an earlier season comes off what he misses in this one.
    let here =
        cs.games.iter().filter(|g| g.involves(s.at) && from(g.date) && g.played.is_some_and(|x| !x.cancelled)).count();
    let n = (s.games as usize).saturating_sub((s.served as usize).saturating_sub(here)).max(1);
    if s.by == By::Conference {
        return days.iter().take(n).any(|&x| x == d);
    }
    let last = days.get(n - 1).copied().unwrap_or_else(|| after_games(w, s.at, s.season, s.from, n as u8).add(-1));
    first <= d && d <= last
}

/// The suspensions running today.
pub(crate) fn today(w: &World) -> Vec<Sits> {
    let Some(season) = w.college.as_ref().filter(|cs| cs.started && !cs.finished).map(|cs| cs.year) else {
        return Vec::new();
    };
    let mut v = of_season(w, season);
    v.retain(|s| runs(w, s));
    v
}

/// Whether coach `i`, on a program's sideline, is there only while its
/// head coach is suspended.
pub(crate) fn stands_in(w: &World, p: usize, i: usize) -> bool {
    w.programs[p].head_coach.is_some_and(|h| h != i)
        && w.college.as_ref().is_some_and(|cs| of_season(w, cs.year).iter().any(|s| s.at == p && s.interim == Some(i)))
}

/// The interim hired to a program's sideline: a suspension's stand-in is
/// none.
pub(crate) fn interim_hire(w: &World, p: usize) -> Option<usize> {
    w.programs[p].sideline.filter(|&i| !stands_in(w, p, i))
}

// --- When ----------------------------------------------------------------------------------

/// The first season a program has all of still to play.
pub(crate) fn next_season(w: &World, p: usize) -> i32 {
    let s = w.dates.season;
    let first = game_days(w, p, s).first().copied().unwrap_or(Date::ymd(s, 9, 1));
    if w.today < first { s } else { s + 1 }
}

/// The day after a team's `games`-th game of a season from `from` on; by
/// weeks from the opener, or September 1, where the schedule isn't out or
/// has fewer games.
pub(crate) fn after_games(w: &World, p: usize, season: i32, from: Option<Date>, games: u8) -> Date {
    let days = game_days(w, p, season);
    let left: Vec<Date> = days.iter().copied().filter(|&d| from.is_none_or(|f| d >= f)).collect();
    let n = games.max(1) as usize;
    match left.get(n - 1) {
        Some(d) => d.add(1),
        None => {
            let last = left.last().map(|d| (*d, left.len()));
            let (d, had) = last.unwrap_or((from.unwrap_or(Date::ymd(season, 9, 1)).add(-1), 0));
            d.add(7 * (n - had) as i32)
        }
    }
}

/// How a suspension stands, for the screens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// The day of the first game he misses, and the day he is back (none
    /// while nobody can say).
    pub from: Date,
    pub back: Option<Date>,
    /// He is no college head coach: it waits for him through this season.
    pub waits: Option<i32>,
    pub over: bool,
}

/// How a suspension stands; none for another penalty.
pub fn span(w: &World, c: &Case, p: &Penalty) -> Option<Span> {
    let Penalty::Suspension { program, season, games, coach, from, served, .. } = *p else { return None };
    let at = coach.map_or(Some(program), |h| head_at(w, h));
    let p = at.unwrap_or(program);
    let over = served >= games
        || season < w.dates.season
        || w.college.as_ref().is_some_and(|cs| cs.year == season && cs.finished);
    let first = from.or(game_days(w, p, season).first().copied()).unwrap_or(Date::ymd(season, 9, 1));
    let back = (games != UNTIL_HE_ANSWERS).then(|| after_games(w, p, season, from, games));
    let waits = (at.is_none() && !over).then(|| coach.map_or(season, |h| last_season(c, h, season)));
    Some(Span { from: first, back, waits, over })
}

/// Whether a suspension still holds someone, or is still to come.
pub fn holds(w: &World, c: &Case, p: &Penalty) -> bool {
    span(w, c, p).is_some_and(|s| !s.over)
}

// --- Serving it -----------------------------------------------------------------------------

/// The day's part: the conferences act, and the sidelines follow.
pub(crate) fn day(w: &mut World) {
    conference_step(w);
    seat(w);
}

/// Puts each stand-in on the sideline on the days the ban holds, and takes
/// him off it on the others. Read at dawn, before any kickoff, and again
/// with the day's part.
pub(crate) fn seat(w: &mut World) {
    let Some(season) = w.college.as_ref().map(|cs| cs.year) else { return };
    for s in of_season(w, season) {
        if s.interim.is_some() {
            back(w, s.at, s.interim);
        }
    }
    seat_stand_ins(w);
}

/// The stand-in steps off a program's sideline: the head coach is back, and
/// so are your chart and your plan.
fn release(w: &mut World, p: usize) {
    if w.programs[p].sideline.take().is_some() && w.seat_program(p) {
        w.refresh_seat_team();
    }
}

fn seat_stand_ins(w: &mut World) {
    for s in today(w) {
        if s.interim.is_some() && w.programs[s.at].sideline == s.interim {
            continue;
        }
        let i = match w.programs[s.at].sideline {
            // A second suspension of his keeps the first one's stand-in.
            Some(i) if stands_in(w, s.at, i) => Some(i),
            Some(_) => continue,
            None => {
                // The man you named (lane IF6), if he is still on the staff.
                let here = |&c: &usize| {
                    w.coaches.get(c).and_then(|x| x.job).is_some_and(|j| j.employer == Employer::College(s.at))
                };
                s.interim.filter(here).or_else(|| crate::world::staff::interim(w, s.at))
            }
        };
        w.programs[s.at].sideline = i;
        if let Penalty::Suspension { interim, .. } = penalty(w, &s) {
            *interim = i;
        }
    }
}

fn penalty<'a>(w: &'a mut World, s: &Sits) -> &'a mut Penalty {
    &mut w.infractions.cases[s.case].penalties[s.n]
}

/// The programs that just played: each suspension a head coach of theirs is
/// serving counts the game, and he is back once none runs.
pub(crate) fn played(w: &mut World, teams: &[usize]) {
    let sat: Vec<Sits> = today(w).into_iter().filter(|s| teams.contains(&s.at)).collect();
    for s in &sat {
        if let Penalty::Suspension { served, games, .. } = penalty(w, s) {
            *served = (*served + 1).min(*games);
        }
    }
    for s in &sat {
        if s.interim.is_some() {
            back(w, s.at, s.interim);
        }
    }
}

/// The stand-in `i` steps back once no suspension of the head coach's runs.
fn back(w: &mut World, p: usize, i: Option<usize>) {
    if w.programs[p].head_coach.is_some() && w.programs[p].sideline == i && !today(w).iter().any(|s| s.at == p) {
        release(w, p);
    }
}

/// The stand-in who left hands a suspended head coach's games to the next
/// man.
pub(crate) fn pass_games(w: &mut World, p: usize, from: usize, to: Option<usize>) {
    let Some(season) = w.college.as_ref().map(|cs| cs.year) else { return };
    for s in of_season(w, season) {
        if s.at == p
            && s.interim == Some(from)
            && s.served < s.games
            && let Penalty::Suspension { interim, .. } = penalty(w, &s)
        {
            *interim = to;
        }
    }
}

/// The last season a ruling still holds him for when he is out of college
/// head coaching: his show-cause order's, else the case's probation's, else
/// the season it was for.
fn last_season(c: &Case, coach: usize, season: i32) -> i32 {
    let order = c.penalties.iter().find_map(|p| match *p {
        Penalty::ShowCause { coach: k, until, .. } if k == coach => Some(until),
        _ => None,
    });
    let probation = c.penalties.iter().find_map(|p| match *p {
        Penalty::Probation { until } => Some(until.year()),
        _ => None,
    });
    order.or(probation).unwrap_or(season).max(season)
}

/// The season is over: what is left of a suspension waits for the next one.
/// A ruling's follows a man who wasn't a college head coach, who left
/// before he had sat it or whose ruling came late; a school's own only
/// while he is there; a conference's ends with the season it was for.
pub(crate) fn season_over(w: &mut World, season: i32) {
    for k in 0..w.infractions.cases.len() {
        for n in 0..w.infractions.cases[k].penalties.len() {
            let c = &w.infractions.cases[k];
            let Penalty::Suspension { program, season: s, games, coach: Some(h), from, served, by, .. } =
                c.penalties[n]
            else {
                continue;
            };
            if s != season || served >= games || games == UNTIL_HE_ANSWERS {
                continue;
            }
            let at = head_at(w, h);
            let waits = match by {
                By::Conference => false,
                By::School => at == Some(program) && from.is_some(),
                By::Ruling => served < WHOLE_SEASON && (at.is_some() || season < last_season(c, h, season)),
            };
            if waits && let Penalty::Suspension { season, interim, from, .. } = &mut w.infractions.cases[k].penalties[n]
            {
                *season += 1;
                *interim = None;
                *from = None;
            }
        }
    }
}

/// A ruling's suspension of head coach `h` of program `j`: the first games
/// of the first season his team has yet to start.
pub(crate) fn ruled(w: &World, j: usize, h: usize, games: u8) -> Penalty {
    let season = next_season(w, head_at(w, h).unwrap_or(j));
    let (coach, by) = (Some(h), By::Ruling);
    Penalty::Suspension { program: j, season, interim: None, games, coach, from: None, served: 0, by }
}

/// A file from before games were counted: what a suspension under way has
/// sat, from his team's games since September 1, or all of it once the day
/// it ended on has passed. One from an earlier season is over, one to come
/// hasn't begun.
pub(crate) fn after_load(w: &mut World) {
    let season = w.dates.season;
    let started = w.college.as_ref().is_some_and(|cs| cs.started && !cs.finished && cs.year == season);
    let since = Date::ymd(season, 9, 1);
    let mut back_now = Vec::new();
    for k in 0..w.infractions.cases.len() {
        for n in 0..w.infractions.cases[k].penalties.len() {
            let Penalty::Suspension { program, season: s, interim, games, coach, served, .. } =
                w.infractions.cases[k].penalties[n]
            else {
                continue;
            };
            if served != not_counted() {
                continue;
            }
            let at = coach.map_or(Some(program), |c| head_at(w, c)).unwrap_or(program);
            let done = s < season || s == season && w.today >= since.add(7 * games as i32 - 1);
            let sat = if done {
                games
            } else if s == season && started {
                let cs = w.college.as_ref().unwrap();
                let his = cs.games.iter().filter(|g| g.involves(at) && g.date >= since);
                (his.filter(|g| g.played.is_some_and(|x| !x.cancelled)).count() as u8).min(games)
            } else {
                0
            };
            if let Penalty::Suspension { served, .. } = &mut w.infractions.cases[k].penalties[n] {
                *served = sat;
            }
            if s == season && sat >= games && interim.is_some() {
                back_now.push((at, interim));
            }
        }
    }
    for (p, i) in back_now {
        back(w, p, i);
    }
}

/// A suspension in a few words, for a ruling's list.
pub(crate) fn words(games: u8, by: By) -> String {
    let g = counted(games as u32, "game");
    match by {
        _ if games == UNTIL_HE_ANSWERS => "the head coach out until he answers".to_string(),
        By::Ruling => format!("the head coach out {g}"),
        By::School => format!("the head coach out {g} by his school"),
        By::Conference => format!("the head coach out {g} by his conference"),
    }
}

// --- What the school, the conference and the Commission's agreement do -----------------------

/// A suspension of the head coach by his school or his conference goes on
/// its case, and the news.
fn sits_him(w: &mut World, c: u32, coach: usize, games: u8, by: By) {
    let Some(j) = head_at(w, coach) else { return };
    let season = next_season(w, j);
    let under_way = season > w.dates.season && w.college.as_ref().is_some_and(|cs| cs.started && !cs.finished);
    let (season, from) = if under_way { (w.dates.season, Some(w.today)) } else { (season, None) };
    let p = Penalty::Suspension { program: j, season, interim: None, games, coach: Some(coach), from, served: 0, by };
    w.infractions.cases[c as usize].penalties.push(p);
    seat_stand_ins(w);
    news(w, j, coach, games, by, from.is_some());
    super::heard::sat_down(w, c, coach, games, by, from.is_some());
}

fn news(w: &mut World, j: usize, coach: usize, games: u8, by: By, now: bool) {
    if !matches!(w.programs[j].division, Division::FBS | Division::FCS) {
        return;
    }
    let (school, man) = (w.program_name(j).to_string(), w.coaches[coach].name.clone());
    let when = if now { "its next" } else { "its first" };
    let g = counted(games as u32, "game");
    let text = match by {
        By::Conference => {
            format!(
                "The {} suspends {school} head coach {man} for {g} over in-person scouting.",
                w.programs[j].conference
            )
        }
        _ if games == UNTIL_HE_ANSWERS => {
            format!("{school} suspends head coach {man} until he answers the College Sports Commission's questions.")
        }
        _ if games == 1 => format!("{school} suspends head coach {man} for {when} game, ahead of the NCAA's ruling."),
        _ => format!("{school} suspends head coach {man} for {when} {g}, ahead of the NCAA's ruling."),
    };
    w.calendar.post(Event::new(w.today, Level::College, Kind::News, Loudness::Medium, text).program(j));
}

/// The notice of allegations charges the head coach with `expects` games to
/// come: now and then his school sits him itself.
pub(crate) fn charged(w: &mut World, c: u32, coach: usize, expects: f64) {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return };
    if head_at(w, coach) != Some(j) || key_uniform(seed(w, 0x1), c as u64) >= SCHOOL_SITS {
        return;
    }
    let games = (SCHOOL_SHARE * expects).round() as u8;
    if games > 0 {
        sits_him(w, c, coach, games, By::School);
    }
}

/// An open case over in-person scouting this season: the conference, told
/// by the NCAA, sits the head coach for up to three of the regular season's
/// games left.
fn conference_step(w: &mut World) {
    let (y, m, d) = CONFERENCE_FROM;
    if w.infractions.open.is_empty() || w.today < Date::ymd(y, m, d) {
        return;
    }
    let Some(season) = w.college.as_ref().filter(|cs| cs.started && !cs.finished).map(|cs| cs.year) else { return };
    let asked = w.today.add(-CONFERENCE_DAYS);
    for c in w.infractions.open.clone() {
        let x = &w.infractions.cases[c as usize];
        let Org::Program(j) = x.at else { continue };
        let prog = &w.programs[j];
        if x.forum != Forum::Rules(Body::Ncaa)
            || x.opened != Some(asked)
            || prog.division != Division::FBS
            || prog.conference.contains("Independent")
        {
            continue;
        }
        let this_season = |a: &Act| {
            a.rule == R::OffCampusScouting
                && a.willful
                && (a.goes_on || a.through.or(a.date).is_some_and(|d| d >= Date::ymd(season, 8, 1)))
        };
        let caught =
            x.acts.iter().any(|&k| this_season(&w.infractions.acts[k as usize]) && case::sure(w, k) >= CONFERENCE_SURE);
        let (Some(h), true) = (prog.head_coach, caught) else { continue };
        let end = w.dates.fbs_regular_end;
        let left = game_days(w, j, season).iter().filter(|&&d| d >= w.today && d <= end).count();
        if left > 0 {
            sits_him(w, c, h, left.min(CONFERENCE_GAMES) as u8, By::Conference);
        }
    }
}

/// Whether the Commission's agreement binds a school to sit a man who won't
/// answer it.
pub(crate) fn must_answer(w: &World, c: u32) -> bool {
    super::commission_seat::its(w, c) && super::passed(w, Pending::CommissionAgreement, w.today)
}

/// The head coach refused the Commission's questions: his school sits him
/// until he answers.
pub(crate) fn until_he_answers(w: &mut World, c: u32, coach: usize) {
    let open = w.infractions.cases[c as usize]
        .penalties
        .iter()
        .any(|p| matches!(p, Penalty::Suspension { games: UNTIL_HE_ANSWERS, .. }));
    if must_answer(w, c) && !open {
        sits_him(w, c, coach, UNTIL_HE_ANSWERS, By::School);
    }
}

/// At an AI school, a head coach in it who won't answer the Commission: his
/// refusal, its own act, joins the case, his school sits him, and the
/// finding waits until he does. True when it waits.
pub(crate) fn holds_out(w: &mut World, c: u32, acts: &[u32]) -> bool {
    let Org::Program(j) = w.infractions.cases[c as usize].at else { return false };
    let Some(h) = w.programs[j].head_coach else { return false };
    if !must_answer(w, c) {
        return false;
    }
    let part = acts.iter().find_map(|&k| {
        let a = &w.infractions.acts[k as usize];
        let him = |p: Party| coach_of(w, p) == Some(h);
        if him(a.by) { Some(Part::Did) } else { a.knew.iter().any(|x| him(x.who)).then_some(Part::Knew) }
    });
    if !part.is_some_and(|p| super::yours::refuses(w, Party::Coach(h), p, seed(w, 0x2) ^ c as u64)) {
        return false;
    }
    let mut a = Act::new(w, R::FailureToCooperate, Org::Program(j), Party::Coach(h));
    a.head = Some(h);
    a.what.push("refused to answer the College Sports Commission".into());
    a.case = Some(c);
    a.out = Some(Channel::Enforcement);
    let k = super::act(w, a);
    w.infractions.cases[c as usize].acts.push(k);
    until_he_answers(w, c, h);
    let (lo, hi) = HOLDS_OUT;
    let days = lo + (key_uniform(seed(w, 0x3), c as u64) * (hi - lo) as f64).round() as i32;
    let next = w.today.add(days);
    let s = case::steps_mut(w, c);
    s.stage = case::Stage::Allegations;
    s.next = next;
    true
}

/// He answered, or there is nothing left to answer: the open suspension is
/// over at the games he sat.
pub(crate) fn answered(w: &mut World, c: u32) {
    let open = |p: &Penalty| matches!(p, Penalty::Suspension { games: UNTIL_HE_ANSWERS, .. });
    let Some(n) = w.infractions.cases[c as usize].penalties.iter().position(open) else { return };
    let Penalty::Suspension { program, interim, served, games, .. } = &mut w.infractions.cases[c as usize].penalties[n]
    else {
        return;
    };
    *games = *served;
    let (p, i, none) = (*program, *interim, *served == 0);
    if none {
        w.infractions.cases[c as usize].penalties.remove(n);
    }
    if i.is_some() {
        back(w, p, i);
    }
}

/// The case closed with nothing proven: what he hasn't sat of his school's
/// own is off.
pub(crate) fn dropped(w: &mut World, c: u32) {
    answered(w, c);
    let mut ended = Vec::new();
    for p in &mut w.infractions.cases[c as usize].penalties {
        if let Penalty::Suspension { program, interim, games, served, by: By::School, .. } = p
            && served < games
        {
            *games = *served;
            ended.push((*program, *interim));
        }
    }
    w.infractions.cases[c as usize]
        .penalties
        .retain(|p| !matches!(p, Penalty::Suspension { games: 0, by: By::School, .. }));
    for (p, i) in ended.into_iter().filter(|x| x.1.is_some()) {
        back(w, p, i);
    }
}

/// A ruling's penalties beside what his school and conference did before
/// it. The NCAA takes the games his school sat him off its own; a school's
/// suspension that hasn't begun gives way to the ruling's.
pub(crate) fn joined(w: &mut World, c: u32, mut ruled: Vec<Penalty>) -> Vec<Penalty> {
    answered(w, c);
    let mut kept: Vec<Penalty> = std::mem::take(&mut w.infractions.cases[c as usize].penalties);
    kept.retain(|o| {
        let Penalty::Suspension { games: own, coach: man, served, from, by: By::School, .. } = *o else {
            return matches!(o, Penalty::Suspension { by: By::Conference, .. });
        };
        let his = |p: &Penalty| matches!(p, Penalty::Suspension { coach, .. } if *coach == man);
        if served == 0 && from.is_none() {
            return false;
        }
        let Some(n) = ruled.iter().position(his) else { return true };
        if let Penalty::Suspension { games, .. } = &mut ruled[n] {
            *games = games.saturating_sub(own);
            if *games == 0 {
                ruled.remove(n);
            }
        }
        true
    });
    kept.extend(ruled);
    kept
}
