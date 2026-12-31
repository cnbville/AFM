//! Your roster against its limit: the one count every page of yours leads
//! with, and everything behind it (gap 9 of the 22 December screen read,
//! 2026-12-23).
//!
//! Before, each page picked one of three true numbers (everyone on the
//! books, the places used this season, the places taken next fall) and none
//! said why they differ, an NCAA penalty that made a limit 98 was named
//! nowhere, no page said when the limit binds, and your staff's list of
//! cuts showed only inside one meeting. Now:
//!
//! - `headline`: the count itself, and which season it is about today: next
//!   fall's until fall camp, this season's from camp until the regular
//!   season is over, then next fall's again.
//! - `read`: the count with its parts. Everyone on the books, less the men
//!   who take no place (each with why), plus the men still to come, is the
//!   number used. With it the limit and why it is what it is, the day it
//!   binds and your staff's list of cuts.
//! - `list`: who your staff would cut, in order. The men whose cuts you
//!   planned go first, then the men its coaches would move on from, the
//!   furthest under their bar first (`roster_call`), then the rest. A man
//!   you told it to keep goes last (`keep`).
//! - `deadline_day`: the evening before your first game, the day the real
//!   limit binds (the NCAA's House settlement questions and answers,
//!   29 May 2026, C1 and C51: at or under it by the end of the day before
//!   the first game). A roster still over it is cut by the list. AI
//!   programs keep the same day and the same order.
//! - `name_out`: that evening the men an injury has already ended the
//!   season of are named, and take no place (C25; `counts::out_for_season`).
//!
//! How it works: `docs/reference/how-it-works/counts.md`.

use super::counts::{self, Places, PlacesFor};
use super::data::Division;
use super::folk::roster_call::{self, Call};
use super::folk::{Team, facts};
use super::front_office::{self as fo, college as fc, planned};
use super::infractions::{Org, Penalty};
use super::{Stage, World, ncaa};
use crate::calendar::anchors::YearDates;
use crate::calendar::{Date, Moment, date_text, zone};
use crate::same::Same;
use crate::text::upper_first;

/// Men named after the ones who have to go: the next in line.
pub const NEXT_IN_LINE: usize = 5;

/// How long before fall camp a roster over its limit goes on what needs
/// you: the week your staff meets on the roster (`roster_call`).
pub const AHEAD: i32 = 7;

/// The hour your staff makes the cuts on the last day: with the day's other
/// moves (`clock::market`, 5 PM).
const HOUR: u16 = super::clock::hour::MARKET;

/// Why a man named as out for the season can't play even once he is healed
/// (`CollegeSeason::out`).
pub(crate) const OUT: &str = "named as out for the season, off the roster count";

// --- The count ----------------------------------------------------------------------------

/// The season your roster's limit is about today, and which roster is read
/// under it.
pub fn focus(w: &World) -> (i32, PlacesFor) {
    if w.today > w.dates.fall_camp && w.today < w.dates.conference_championships {
        (w.year, PlacesFor::Season)
    } else {
        (counts::next_fall(w), PlacesFor::NextFall)
    }
}

/// Program `j`'s places under its limit in the season that matters today:
/// the number every page leads with.
pub fn headline(w: &World, j: usize) -> Places {
    match focus(w) {
        (season, PlacesFor::Season) => counts::places_used(w, j, season),
        (season, PlacesFor::NextFall) => counts::places_next(w, j, season),
    }
}

// --- The limit ----------------------------------------------------------------------------

/// What kind of limit binds a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The House settlement's roster limit: every man counts.
    House,
    /// A limit on players on scholarship: walk-ons sit outside it.
    Aid,
    /// No rule: the squad a staff plans for.
    Squad,
}

/// Places the NCAA took away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub places: usize,
    /// The last season it holds.
    pub until: i32,
    /// The ruling's day, when the case kept one.
    pub ruled: Option<Date>,
    /// A case against your team in your seat; else it was ruled before you.
    pub yours: bool,
}

/// A program's limit in a season and where it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    pub rule: Rule,
    pub season: i32,
    /// The limit the rules set, and the one the program has.
    pub full: usize,
    pub limit: usize,
    pub taken: Option<Taken>,
    /// The limit and its reason in plain words.
    pub why: String,
}

/// Whether a limit binds: a squad size a staff plans for never does.
pub fn binds(prog: &super::Program, season: i32) -> Rule {
    if ncaa::whole_roster_limit(prog, season) {
        Rule::House
    } else if ncaa::no_aid_words(prog, season).is_some()
        || matches!(prog.division, Division::D2 | Division::NAIA | Division::D3)
    {
        Rule::Squad
    } else {
        Rule::Aid
    }
}

/// The places the NCAA took from program `j` in `season`, with the ruling
/// they come from: the latest case whose cut still runs.
fn taken(w: &World, j: usize, season: i32) -> Option<Taken> {
    let era = &w.programs[j].era;
    let places = era.cut_in(season) as usize;
    if places == 0 {
        return None;
    }
    let case = w
        .infractions
        .cases
        .iter()
        .filter(|c| c.at == Org::Program(j))
        .filter(|c| {
            c.penalties.iter().any(
                |p| matches!(p, Penalty::Scholarships { until, a_season, .. } if *until >= season && *a_season > 0),
            )
        })
        .max_by_key(|c| (c.decided, c.year));
    Some(Taken {
        places,
        until: era.cut_until,
        ruled: case.and_then(|c| c.decided),
        yours: case.is_some_and(|c| c.yours),
    })
}

/// Program `j`'s limit in `season` and why it is what it is.
pub fn limit(w: &World, j: usize, season: i32) -> Limit {
    let prog = &w.programs[j];
    let rule = binds(prog, season);
    let limit = ncaa::roster_limits(prog, season).0;
    let taken = taken(w, j, season);
    let full = limit + taken.as_ref().map_or(0, |t| t.places);
    let mut why = match rule {
        Rule::House => format!("The House settlement caps the whole roster at {full} men, walk-ons included."),
        Rule::Squad => match ncaa::no_aid_words(prog, season) {
            Some(none) => format!("{none}, so no limit binds you. {full} is the squad your staff plans for."),
            None => format!(
                "{} caps no roster, so no limit binds you. {full} is the squad your staff plans for.",
                if prog.division == Division::NAIA { "The NAIA" } else { "Division II" }
            ),
        },
        Rule::Aid => match prog.division {
            Division::JUCO => format!("The NJCAA lets {full} players be on scholarship. Walk-ons sit outside it."),
            Division::FCS => format!(
                "Your school stayed out of the House settlement, so the old FCS rule holds: at most {full} players on scholarship. Walk-ons sit outside it."
            ),
            _ => format!("The NCAA lets {full} players be on scholarship. Walk-ons sit outside it."),
        },
    };
    if rule == Rule::Aid {
        why.push_str(" Your staff holds a place for each kicker, punter and long snapper.");
    }
    if let Some(t) = &taken {
        let ruled = t.ruled.map(|d| format!(", ruled {}", date_text(d))).unwrap_or_default();
        let whose = if t.yours { "" } else { ", before you took the job" };
        why.push_str(&format!(
            " The NCAA took {} of those places a season away through {} as a penalty{ruled}{whose}, so you have {limit}.",
            t.places, t.until
        ));
    }
    Limit { rule, season, full, limit, taken, why }
}

// --- The day it binds ---------------------------------------------------------------------

/// The day program `j`'s roster must be at its limit: the day before its
/// first game of `season`. None where no limit binds, and before that
/// season's schedule is out.
pub fn deadline(w: &World, j: usize, season: i32) -> Option<Date> {
    if binds(&w.programs[j], season) == Rule::Squad {
        return None;
    }
    let from = Date::ymd(season, 8, 1);
    let first = facts::team_games(w, Team::College(j)).into_iter().map(|g| g.0).filter(|&d| d >= from).min()?;
    // A schedule of another season isn't this one's.
    (first < Date::ymd(season + 1, 2, 1)).then(|| first.add(-1))
}

/// The day it binds in words.
fn deadline_words(w: &World, rule: Rule, season: i32, day: Option<Date>) -> String {
    match (rule, day) {
        (Rule::Squad, _) => "No day binds it: nobody has to go.".to_string(),
        (_, Some(d)) if d < w.today => {
            format!("It has held since {}, the day before your first game, and holds through the season.", date_text(d))
        }
        (_, Some(d)) => format!(
            "You must be at the limit by {}, the day before your first game. You can run over it until then.",
            date_text(d)
        ),
        (_, None) => format!(
            "You must be at the limit the day before your first game of {season}. You can run over it until then."
        ),
    }
}

// --- The parts ----------------------------------------------------------------------------

/// Why a man on the books takes no place, or who else holds one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// His college football is over.
    Over,
    /// He plays his last season now.
    LastSeason,
    /// Your staff expects him to turn pro: a number, never his name.
    Draft,
    Portal,
    /// A junior college player signed with another school.
    Elsewhere,
    /// His cut is planned.
    Planned,
    /// Hurt before the first game and out for the regular season.
    Hurt,
    /// Exempt under the House settlement.
    Exempt,
    /// A senior back for his COVID year.
    Covid,
    /// A walk-on outside a scholarship limit.
    WalkOn,
    /// Off the books, his place still taken: an injury ended his career after
    /// the roster was handed in (`career_end`).
    Held,
    /// To come: signed, not on campus yet.
    Signed,
    /// To come: committed, not signed yet.
    Committed,
}

impl Part {
    /// Whether these men are added to the books, not taken from them.
    pub fn comes(self) -> bool {
        matches!(self, Part::Held | Part::Signed | Part::Committed)
    }

    /// The line's label.
    pub fn label(self) -> &'static str {
        match self {
            Part::Over => "College football is over",
            Part::LastSeason => "In their last season",
            Part::Draft => "Expected to turn pro",
            Part::Portal => "In the transfer portal",
            Part::Elsewhere => "Signed with another school",
            Part::Planned => "Cuts you planned",
            Part::Hurt => "Out for the season",
            Part::Exempt => "Exempt under the House settlement",
            Part::Covid => "Back for a COVID year",
            Part::WalkOn => "Walk-ons",
            Part::Held => "Careers ended by injury",
            Part::Signed => "Signed, not on campus yet",
            Part::Committed => "Committed, not signed yet",
        }
    }

    /// Why they count or don't.
    pub fn why(self) -> &'static str {
        match self {
            Part::Over => "They leave your books by the summer.",
            Part::LastSeason => "They have no season left after this one.",
            Part::Draft => "Your staff's estimate. Who goes is known when they declare.",
            Part::Portal => "They are leaving. One who comes back counts again.",
            Part::Elsewhere => "They play out their time with you and leave.",
            Part::Planned => "They still count today and are gone before that season's camp.",
            Part::Hurt => {
                "Hurt before the first game and not due back this regular season, so the House rule leaves them out of the limit. A man your staff names the evening before that game can't play again until next season, the postseason included."
            }
            Part::Exempt => {
                "Named when the limit began, so nobody had to be cut for it. They never count, at any school, on scholarship or not."
            }
            Part::Covid => "The NCAA left the extra year out of the limit.",
            Part::WalkOn => "Your limit counts scholarships only.",
            Part::Held => "It came after your roster was handed in. Their places open next season.",
            Part::Signed => "Each one takes a place when he arrives.",
            Part::Committed => "Your staff holds a place for each.",
        }
    }
}

/// One line of the count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub part: Part,
    pub n: usize,
    /// The men, as indices into `people`; empty when only the number is
    /// known (`Part::Draft`).
    pub men: Vec<usize>,
}

/// Why man `i` on program `j`'s books takes no place, or None when he
/// takes one: the counts' own rules asked first (`counts`), so the lines
/// always add up to the number used.
fn out(w: &World, i: usize, j: usize, places: &Places, leaving: &[u32]) -> Option<Part> {
    let p = &w.people[i];
    let d = w.programs[j].division;
    let next = places.of == PlacesFor::NextFall;
    let planned = next && leaving.binary_search(&p.player.id).is_ok();
    let counts = if next {
        counts::returns_to_a_place(w, p, j, places.whole, places.season) && !planned
    } else {
        p.stage == Stage::College
            && p.college == Some(j)
            && counts::takes_a_place(p, places.whole, places.season)
            && !counts::out_for_season(w, p, j, places.whole, places.season)
    };
    if counts {
        return None;
    }
    Some(if p.stage != Stage::College || counts::done(w, i) {
        Part::Over
    } else if p.cal.signed.is_some_and(|s| s.program != j) {
        Part::Elsewhere
    } else if next && p.cal.portal.is_some() {
        Part::Portal
    } else if next && super::college::no_season_left(p, d, places.season - 1) {
        Part::LastSeason
    } else if next && p.cal.declare_plan == Some(true) {
        Part::Draft
    } else if counts::takes_a_place(p, places.whole, places.season)
        && counts::out_for_season(w, p, j, places.whole, places.season)
    {
        Part::Hurt
    } else if planned {
        Part::Planned
    } else if places.whole && p.designated {
        Part::Exempt
    } else if !places.whole && p.walk_on {
        Part::WalkOn
    } else {
        Part::Covid
    })
}

// --- Your staff's list --------------------------------------------------------------------

/// One man on your staff's list of cuts.
#[derive(Clone, Debug)]
pub struct Row {
    pub i: usize,
    pub id: u32,
    /// He has to go for the roster to reach its limit.
    pub go: bool,
    /// You planned his cut already.
    pub planned: bool,
    /// You told your staff to keep him: he goes last.
    pub keep: bool,
    /// Your staff's reason.
    pub why: String,
}

/// Whether you told your staff to keep him.
pub fn is_kept(w: &World, id: u32) -> bool {
    w.front_office.college.keep.contains(&id)
}

/// Everyone program `j`'s staff could cut, in the order it would: the cuts
/// you planned, then its own order from its calls (`roster_call::cut_order`),
/// the men you keep at the end. `read` is its read of a man it has no call
/// on, `words` its reason for one it has.
pub(crate) fn order(
    w: &World,
    j: usize,
    places: &Places,
    calls: &[Call],
    read: &dyn Fn(usize) -> f64,
    words: &dyn Fn(&Call) -> String,
) -> Vec<Row> {
    let leaving = planned::leaving_before(w, places.season);
    let frees = |i: usize| out(w, i, j, places, &leaving).is_none();
    let on = |i: usize| planned::is_on(w, planned::Who::Player(w.people[i].player.id));
    let row = |i: usize, why: String| {
        let id = w.people[i].player.id;
        Row { i, id, go: false, planned: false, keep: is_kept(w, id), why }
    };
    let mut v: Vec<Row> = w.programs[j]
        .roster
        .iter()
        .copied()
        .filter(|&i| frees(i) && on(i))
        .map(|i| Row { planned: true, ..row(i, "You planned his cut.".into()) })
        .collect();
    let ranked = roster_call::cut_order(calls);
    let (first, keeps) = ranked.split_at(roster_call::unwanted(&ranked));
    // The men with no call: once camp is open the staff's calls look past
    // this season, so a man in his last one has none, and neither has a man
    // it hasn't read. The ones who aren't in the two-deep go before anyone
    // the staff would keep, walk-ons first; the others last.
    let called: std::collections::HashSet<usize> = calls.iter().map(|c| c.i).collect();
    let mut rest: Vec<usize> = w.programs[j].roster.iter().copied().filter(|i| !called.contains(i)).collect();
    rest.sort_by(|&a, &b| {
        (w.people[b].walk_on.cmp(&w.people[a].walk_on))
            .then(read(a).same_cmp(&read(b)))
            .then(w.people[a].player.id.cmp(&w.people[b].player.id))
    });
    let (needed, spare): (Vec<usize>, Vec<usize>) = rest.into_iter().partition(|&i| fo::walk_ons::in_two_deep(w, i, j));
    let uncalled = |i: usize| {
        let p = &w.people[i];
        let last = super::college::no_season_left(p, w.programs[j].division, w.year);
        let role = if fo::walk_ons::in_two_deep(w, i, j) { "He plays for you" } else { "He isn't in the two-deep" };
        row(i, format!("{role}{}.", if last { ", and this is his last season" } else { "" }))
    };
    let call = |c: &&Call| row(c.i, words(c));
    let staff: Vec<Row> = (first.iter().map(call))
        .chain(spare.into_iter().map(uncalled))
        .chain(keeps.iter().map(call))
        .chain(needed.into_iter().map(uncalled))
        .filter(|r| frees(r.i) && !on(r.i))
        .collect();
    let (kept, rest): (Vec<Row>, Vec<Row>) = staff.into_iter().partition(|r| r.keep);
    v.extend(rest);
    v.extend(kept);
    v
}

/// Your staff's list for your roster: the men who have to go, then the
/// next in line. Empty where no limit binds.
pub fn list(w: &World, j: usize) -> Vec<Row> {
    let places = headline(w, j);
    if fo::program(w) != Some(j) || binds(&w.programs[j], places.season) == Rule::Squad {
        return Vec::new();
    }
    let over = places.over();
    let read = |i: usize| {
        roster_call::your_read(w, i, None).map_or_else(|| roster_call::ai_read(w, i), |r| r.0)
            + super::character::stays_at_college(w, j, &w.people[i], 1)
    };
    let mut v = order(w, j, &places, &roster_call::seat_calls(w), &read, &|c| roster_call::cut_words(w, c));
    for r in v.iter_mut().take(over) {
        r.go = true;
    }
    // The men who go, the next in line, and any man you keep, so you can
    // take your word back.
    let mut k = 0;
    v.retain(|r| {
        k += 1;
        k <= over + NEXT_IN_LINE || r.keep
    });
    v
}

/// Tells your staff to keep a man (he goes last), or takes it back.
pub fn keep(w: &mut World, id: u32, on: bool) -> Result<String, String> {
    let j = fo::program(w).ok_or("You have no college head job.")?;
    let i = fo::index_of(w, id).filter(|&i| w.people[i].college == Some(j)).ok_or("He isn't on your roster.")?;
    if on && planned::is_on(w, planned::Who::Player(id)) {
        return Err("You planned his cut. Take that off first.".into());
    }
    let hurt = out_until(w, j, i);
    if hurt.is_some() && handed_in(w, j, focus(w).0) {
        return Err("Your roster is handed in with him named as out for the season.".into());
    }
    let roster: std::collections::HashSet<u32> = w.programs[j].roster.iter().map(|&k| w.people[k].player.id).collect();
    let list = &mut w.front_office.college.keep;
    list.retain(|x| *x != id && roster.contains(x));
    if on {
        list.push(id);
    }
    let name = &w.people[i].name;
    Ok(if on && hurt.is_some() {
        format!("Your staff holds {name}'s place, so he can play in the postseason if he is back for it.")
    } else if on {
        format!("Your staff keeps {name}. He goes only if nobody else is left to cut.")
    } else if out_until(w, j, i).is_some() {
        format!("{name} is out for the season and takes no place again.")
    } else {
        format!("{name} is back in your staff's order.")
    })
}

/// Cuts your roster to its limit by the list. Returns the men cut.
pub(crate) fn trim(w: &mut World) -> Vec<usize> {
    let Some(j) = fo::program(w) else { return Vec::new() };
    let mut gone = Vec::new();
    for r in list(w, j).into_iter().filter(|r| r.go) {
        if fc::cut(w, r.id).is_ok() {
            gone.push(r.i);
        }
    }
    gone
}

// --- The whole read -----------------------------------------------------------------------

/// Your roster against its limit, in full.
#[derive(Clone, Debug)]
pub struct Read {
    pub places: Places,
    pub limit: Limit,
    /// Everyone on the books: the Squad's number (`counts::roster`).
    pub on: usize,
    /// Of them, the men who take a place.
    pub counting: Vec<usize>,
    /// What stands between the two numbers.
    pub lines: Vec<Line>,
    /// The day the limit binds, and that in words.
    pub deadline: Option<Date>,
    pub by: String,
    /// The count and what it means today, in one sentence.
    pub words: String,
}

/// Program `j`'s roster against its limit today.
pub fn read(w: &World, j: usize) -> Read {
    let places = headline(w, j);
    let limit = limit(w, j, places.season);
    let leaving = planned::leaving_before(w, places.season);
    let books = counts::roster(w, Team::College(j));
    let on = books.len();
    let mut counting = Vec::new();
    let mut parts: std::collections::BTreeMap<Part, Vec<usize>> = Default::default();
    for i in books {
        match out(w, i, j, &places, &leaving) {
            None => counting.push(i),
            Some(part) => parts.entry(part).or_default().push(i),
        }
    }
    let sent = &w.programs[j].submitted;
    if places.of == PlacesFor::Season && sent.season == places.season && !sent.held.is_empty() {
        parts.insert(Part::Held, sent.held.iter().filter_map(|&id| w.person_at(id)).collect());
    }
    if places.of == PlacesFor::NextFall {
        for i in w.kept_signees(j) {
            if counts::signee_place(w, &w.people[i], places.season) == Some(j) {
                parts.entry(Part::Signed).or_default().push(i);
            }
        }
        for (i, p) in w.people_where(|r| super::scan::Row::is(r.commit, j)) {
            if counts::commit_place(w, p, places.season) == Some(j) {
                parts.entry(Part::Committed).or_default().push(i);
            }
        }
    }
    let lines = parts
        .into_iter()
        .map(|(part, men)| Line { part, n: men.len(), men: if part == Part::Draft { Vec::new() } else { men } })
        .collect();
    let deadline = deadline(w, j, places.season);
    let by = deadline_words(w, limit.rule, places.season, deadline);
    Read { words: standing(&places, limit.rule), places, limit, on, counting, lines, deadline, by }
}

/// Where a count stands against its limit: "103 of 98 for 2026: 5 have to
/// go". Every page shows this line.
pub fn standing(p: &Places, rule: Rule) -> String {
    let (n, season) = (p.used, p.season);
    let room = match (rule, p.over(), p.open()) {
        (Rule::Squad, 0, k) => format!("{k} short of the squad your staff plans for"),
        (Rule::Squad, k, _) => format!("{k} more than your staff plans for"),
        (_, 0, 0) => "full".to_string(),
        (_, 0, 1) => "1 place open".to_string(),
        (_, 0, k) => format!("{k} places open"),
        (_, 1, _) => "1 has to go".to_string(),
        (_, k, _) => format!("{k} have to go"),
    };
    format!("{n} of {} count for {season}: {room}", p.limit)
}

// --- The last day -------------------------------------------------------------------------

/// Your roster over a limit that binds, from a week before fall camp until
/// the evening it must be met: how many have to go, since when, and by when.
/// It is on what needs you (`decisions`).
pub fn over(w: &World) -> Option<(usize, Date, Moment)> {
    let from = w.dates.fall_camp.add(-AHEAD);
    if w.today < from || w.today >= w.dates.conference_championships {
        return None;
    }
    let j = fo::program(w)?;
    let by = zone::moment(deadline(w, j, w.year)?, HOUR);
    if w.now() >= by {
        return None;
    }
    let n = headline(w, j).over();
    (n > 0).then_some((n, from, by))
}

/// Whether program `j` has handed in its roster for `season`.
fn handed_in(w: &World, j: usize, season: i32) -> bool {
    w.programs[j].submitted.season == season
}

/// The day a man on program `j`'s books who takes no place because he is
/// out for the season is due back.
fn out_until(w: &World, j: usize, i: usize) -> Option<Date> {
    let (season, _) = focus(w);
    let whole = ncaa::whole_roster_limit(&w.programs[j], season);
    let p = &w.people[i];
    if !counts::out_for_season(w, p, j, whole, season) {
        return None;
    }
    w.training.back_on(p.player.id, w.today)
}

/// Whether you may hold a hurt man's place: your roster isn't handed in and
/// his doctors have him back before the season's last game, so a place on it
/// would let him play in the postseason.
pub fn can_hold(w: &World, j: usize, i: usize) -> bool {
    let (season, _) = focus(w);
    !handed_in(w, j, season) && out_until(w, j, i).is_some_and(|back| back <= last_game(w, season))
}

/// The last day a team can play in `season`: the national title game.
fn last_game(w: &World, season: i32) -> Date {
    if season == w.year { w.dates.title_game } else { YearDates::new(season).title_game }
}

/// Program `j` hands in its roster: under the House limit the men an injury
/// has ended the season of are named, take no place and can't play again
/// until the next one (the NCAA's House questions and answers, C25 and
/// C60). A man who could be back for the postseason is named only when his
/// place is needed, the latest back first; else he stays on the roster.
/// Returns the men named.
fn name_out(w: &mut World, j: usize) -> Vec<usize> {
    let season = w.year;
    let places = counts::places_used(w, j, season);
    let last = last_game(w, season);
    let mut hurt: Vec<(Date, u32, usize)> = w.programs[j]
        .roster
        .iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            let his = p.stage == Stage::College
                && counts::takes_a_place(p, places.whole, season)
                && counts::out_for_season(w, p, j, places.whole, season);
            Some((w.training.back_on(p.player.id, w.today).filter(|_| his)?, p.player.id, i))
        })
        .collect();
    hurt.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut used = places.used + hurt.len();
    hurt.retain(|&(back, ..)| {
        let named = back > last || used > places.limit;
        used -= usize::from(named);
        named
    });
    if let Some(cs) = w.college.as_mut() {
        for &(_, id, _) in &hurt {
            cs.out.insert(id, OUT);
        }
    }
    w.programs[j].submitted =
        super::program::Submitted { season, exempt: hurt.iter().map(|h| h.1).collect(), ..Default::default() };
    hurt.into_iter().map(|h| h.2).collect()
}

/// Each program's first game of the season, as `deadline` reads yours.
fn first_games(w: &World) -> Vec<Option<Date>> {
    let mut first: Vec<Option<Date>> = vec![None; w.programs.len()];
    let from = Date::ymd(w.year, 8, 1);
    let games = w.college.iter().filter(|c| c.year == w.year).flat_map(|c| &c.games);
    for g in games.filter(|g| g.date >= from && !g.played.is_some_and(|p| p.cancelled)) {
        for j in [g.home, g.away] {
            first[j] = Some(first[j].map_or(g.date, |d| d.min(g.date)));
        }
    }
    first
}

/// 5 PM: every program under a limit whose first game is tomorrow hands in
/// its roster. The men out for the season are named (`name_out`), and one
/// still over its limit is cut to it by its staff's list, since nobody over
/// it may play.
pub(crate) fn deadline_day(w: &mut World, d: Date) {
    // The schedule is read only in the weeks a season opens.
    if d < w.dates.fall_camp || d >= w.dates.conference_championships {
        return;
    }
    let season = w.year;
    let open: Vec<usize> = (0..w.programs.len())
        .filter(|&j| {
            let prog = &w.programs[j];
            !handed_in(w, j, season) && prog.plays(season) && binds(prog, season) != Rule::Squad
        })
        .collect();
    if open.is_empty() {
        return;
    }
    let first = first_games(w);
    let mut due = Vec::new();
    for j in open {
        match first[j] {
            Some(g) if g == d.add(1) => due.push(j),
            // A save from before rosters were handed in, its season under
            // way: nobody was named, and nobody hurt since frees a place.
            Some(g) if g <= d => w.programs[j].submitted = super::program::Submitted { season, ..Default::default() },
            _ => {}
        }
    }
    let mine = fo::program(w).filter(|j| due.contains(j));
    let mut named = Vec::new();
    for &j in &due {
        let out = name_out(w, j);
        if Some(j) == mine {
            named = out;
        }
    }
    due.retain(|&j| Some(j) != mine);
    roster_call::ai_trim(w, &due, "to reach the roster limit before the first game");
    let Some(j) = mine else { return };
    let gone = trim(w);
    let limit = ncaa::roster_limits(&w.programs[j], season).0;
    if !named.is_empty() {
        let (are, take, they) = if named.len() == 1 { ("is", "takes", "He") } else { ("are", "take", "They") };
        let text = upper_first(&format!(
            "{} {are} out for the season and {take} no place under your {limit}-man limit. {they} can't play again until next season, the postseason included.",
            name_list(w, &named)
        ));
        fo::tell_about(w, d, text, false, &named);
    }
    if !gone.is_empty() {
        let text = upper_first(&format!(
            "your staff cut {} to reach the {limit}-man limit before your first game. They were the first on its list.",
            name_list(w, &gone)
        ));
        fo::tell_about(w, d, text, false, &gone);
    }
}

/// "Al Roe (QB), Bo Day (CB) and Cy Lee (S)".
fn name_list(w: &World, men: &[usize]) -> String {
    let names: Vec<String> =
        men.iter().map(|&i| format!("{} ({})", w.people[i].name, w.people[i].player.position.name())).collect();
    match names.as_slice() {
        [] => String::new(),
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
