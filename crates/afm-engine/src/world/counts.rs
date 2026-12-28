//! Counts (sanity check O4, 2026-12-01): one function for each kind of
//! count the game shows of a team's roster or a recruiting class, and the
//! words that say what each one counts.
//!
//! Before, every screen walked a roster, or everyone in the world, with
//! its own filter, and its label never said which: the portal desk read
//! "Your roster 109" beside "Roster cuts 99 of 105", and the class of 2027
//! read 47 on Home, 47 on the board and 36 on the portal desk
//! (`docs/trials/sanity-check-seed402-O4-trace.md`). Now each kind of
//! count has one function here, the screens and the game logic that count
//! the same thing read it, and each count carries its own words, so two
//! numbers side by side say why they differ.
//!
//! - `roster`: who is on a team's books today. `roster_count` adds the
//!   parts that tell it apart from the other roster numbers: the men whose
//!   college football is over, the men in the portal, an NFL club's
//!   practice squad and reserve lists. `playing_on` is the team room.
//! - `places_used`: the places a roster takes under its limit in a named
//!   season (`takes_a_place`), and the men on aid.
//! - `places_next`: the places taken next fall by the men back, the
//!   signees and the unsigned commitments (`commit_place`), the room the
//!   portal reads (`recruiting::counted_rosters`).
//! - `class`: one recruiting class at a program, committed, signed and
//!   enrolled early, walk-ons apart, and its offers still out.
//! - `places_left`: the class's places still open, your staff's estimate
//!   (`recruiting::class_outlook`), in all and at each position.
//!
//! How it works: `docs/reference/how-it-works/counts.md`.

use crate::same::Same;
use rayon::prelude::*;
use std::collections::HashSet;

use super::folk::Team;
use super::folk::persona::talk::standing::{Road, road};
use super::front_office::college::ClassOutlook;
use super::front_office::planned;
use super::scan::Row;
use super::{Person, Stage, World, ncaa};
use crate::calendar::anchors::conference_championships;
use crate::positions::{POSITION_COUNT, Position};

// --- Rosters ------------------------------------------------------------------------------

/// Who is on a team's books today, as indices into `people`: every count
/// of a roster starts from this list, and so do the Squad and the team
/// room. A man out of football is on none. A college roster keeps a man
/// until the rosters are rebuilt, so one who declared for the draft stays
/// listed until the withdrawal date (three days); an NFL club's books hold
/// its roster, practice squad and reserve lists.
pub fn roster(w: &World, team: Team) -> Vec<usize> {
    let listed: Vec<usize> = match team {
        Team::College(p) => w.programs.get(p).map_or_else(Vec::new, |x| x.roster.clone()),
        Team::Nfl(t) => w.clubs.get(t).map_or_else(Vec::new, |c| c.roster.clone()),
        Team::High(h) => w.high_schools.get(h).map_or_else(Vec::new, |s| s.roster.clone()),
        Team::Other(f) => {
            w.others.teams.get(f).map_or_else(Vec::new, |t| t.roster.iter().map(|&k| k as usize).collect())
        }
    };
    listed.into_iter().filter(|&k| w.people.get(k).is_some_and(|p| p.stage != Stage::Done)).collect()
}

/// Whether a man's college football is over while he is still on the
/// books: his last season played, or he declared for the draft (the road
/// the talks call draft bound). He is on the roster until he leaves, and
/// not in the team room.
pub fn done(w: &World, i: usize) -> bool {
    road(w, i) == Road::DraftBound
}

/// The team room: the men on the roster still playing for the team, those
/// whose college football is over left out (`done`).
pub fn playing_on(w: &World, team: Team) -> Vec<usize> {
    roster(w, team).into_iter().filter(|&i| !done(w, i)).collect()
}

/// A roster counted, with the parts that tell its number apart from the
/// other roster numbers beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RosterCount {
    /// Everyone on the books today (`roster`).
    pub on: usize,
    /// Of them, the men whose college football is over (`done`).
    pub done: usize,
    /// Of them, the men in the transfer portal.
    pub portal: usize,
    /// An NFL club's books by list: the roster (the offseason roster, then
    /// the 53), the practice squad and the reserve lists.
    pub nfl: Option<[usize; 3]>,
}

impl RosterCount {
    /// The men still playing for the team: the team room.
    pub fn playing_on(&self) -> usize {
        self.on - self.done
    }

    /// What `on` counts.
    pub fn label(&self) -> &'static str {
        if self.nfl.is_some() { "on the books: the roster, the practice squad and reserve" } else { "on the roster" }
    }

    /// The parts, each with its number, in the order a screen shows them.
    pub fn parts(&self) -> Vec<(usize, String)> {
        let mut v = Vec::new();
        if let Some([roster, squad, reserve]) = self.nfl {
            v.push((roster, "on the roster".to_string()));
            if squad > 0 {
                v.push((squad, "on the practice squad".to_string()));
            }
            if reserve > 0 {
                v.push((reserve, "on reserve".to_string()));
            }
            return v;
        }
        if self.done > 0 {
            v.push((self.done, "whose college football is over".to_string()));
        }
        if self.portal > 0 {
            v.push((self.portal, "in the portal".to_string()));
        }
        v
    }

    /// The count in words: "132 on the roster (26 whose college football
    /// is over, 3 in the portal)".
    pub fn words(&self) -> String {
        format!("{} {}", self.on, self.text())
    }

    /// The words without the number: "on the roster (26 whose college
    /// football is over, 3 in the portal)".
    pub fn text(&self) -> String {
        let parts: Vec<String> = self.parts().into_iter().map(|(n, t)| format!("{n} {t}")).collect();
        if parts.is_empty() {
            self.label().to_string()
        } else if self.nfl.is_some() {
            format!("on the books: {}", parts.join(", "))
        } else {
            format!("{} ({})", self.label(), parts.join(", "))
        }
    }
}

/// A team's roster counted (`RosterCount`).
pub fn roster_count(w: &World, team: Team) -> RosterCount {
    let men = roster(w, team);
    let mut c = RosterCount { on: men.len(), ..Default::default() };
    match team {
        Team::College(_) => {
            for &i in &men {
                c.done += usize::from(done(w, i));
                c.portal += usize::from(w.people[i].cal.portal.is_some());
            }
        }
        Team::Nfl(t) if t < w.clubs.len() => {
            // The front office's own counts by list (`pro::count`), the
            // ones the cutdown and the roster limit read.
            use super::pro::{Status, count};
            c.nfl = Some([Status::Roster, Status::PracticeSquad, Status::Reserve].map(|s| count(w, t, s)));
        }
        Team::Nfl(_) => {}
        Team::High(_) | Team::Other(_) => {}
    }
    c
}

// --- Places under the limit ---------------------------------------------------------------

/// Whether a player takes a place under his program's limit (F17). The
/// House era's limit counts the whole roster. Before it (and at the FCS
/// programs that stayed out, D2 and junior colleges) the limit counts
/// players on aid, and walk-ons sit outside it, except the specialists the
/// class plan keeps in its own walk-on room under the limit.
pub(crate) fn takes_a_place(p: &Person, whole_roster: bool, season: i32) -> bool {
    // A 2020 senior back for his COVID year didn't count against the 2021
    // scholarship limits (the NCAA's one-year exemption, A3).
    if super::eligibility::covid_senior(p, season) {
        return false;
    }
    // A player you cut (minor bug 60) is off the roster and leaves at the
    // next window: his place goes to next year's class.
    if p.cut_here().is_some() {
        return false;
    }
    if whole_roster {
        // The House settlement's designated student-athletes (real): a
        // walk-on his school would have had to cut to reach the limit
        // (`designate`) never counts against it, at any school, on
        // scholarship or not (the NCAA's questions and answers, 29 May
        // 2026, C14 and C42).
        !p.designated
    } else {
        !p.walk_on || p.player.position.is_specialist()
    }
}

/// The day a man who takes no place in `season` because he is out for it is
/// due back; None when his injury leaves him his place. Real (the NCAA's
/// House questions and answers, 29 May 2026, C25, C26, C32 and C33; Bylaw
/// 17.2.2.3): under the House limit a man whose season an injury ends
/// before his school hands in its roster, the evening before its first
/// game, doesn't count. One hurt later keeps his place. A scholarship limit
/// has no such rule.
///
/// Until the roster is handed in it is read from who is hurt today: not due
/// back before the regular season is over. After that it is the men the
/// school named (`Program::submitted`).
pub(crate) fn out_for_season(w: &World, p: &Person, j: usize, whole: bool, season: i32) -> bool {
    if !whole {
        return false;
    }
    let id = p.player.id;
    let handed_in = &w.programs[j].submitted;
    if handed_in.season == season {
        return handed_in.exempt.contains(&id);
    }
    // You hold his place, so that he can play in the postseason.
    if super::under_limit::is_kept(w, id) && super::front_office::program(w) == Some(j) {
        return false;
    }
    w.training.back_on(id, w.today).is_some_and(|back| back > conference_championships(season))
}

/// Whether a signee takes a place under the limit of the school he signed
/// with (`takes_a_place` for a man not yet enrolled): under the House limit
/// everyone but its designated men; under a scholarship limit every
/// scholarship signee and, of the walk-ons, only a specialist.
pub(crate) fn signee_takes_a_place(p: &Person, signed_walk_on: bool, whole_roster: bool) -> bool {
    match (whole_roster, signed_walk_on) {
        (true, _) => !p.designated,
        (false, false) => true,
        (false, true) => p.player.position.is_specialist(),
    }
}

/// The House settlement's designated student-athletes (real): the athletes
/// on a 2024-25 roster, or promised a place in the 2025 class, whom a
/// school would have had to cut to reach the 105 limit never count against
/// it, at any school, for the rest of their eligibility. Each program under
/// the limit in 2025 names them on the day it starts planning its first
/// class under it (the day after the 2024 signing day): as many walk-ons as
/// its 2024-25 roster runs over the limit, the best first, among the
/// walk-ons with a 2025 season ahead of them and its walk-on signees. The
/// rest of its walk-ons count, so its class fills what is left, and a
/// roster runs over 105 only by the men it named (audit item 20, the FCS
/// lane: every walk-on exempt put FBS rosters at 133.9 and FCS at 120.9 at
/// the 2025 camp, against ESPN's 115.1 and 106.8).
pub(crate) fn designate(w: &mut World) {
    let first = ncaa::HOUSE_START;
    // Next fall's roster (2024-25) as the day reads it: the men coming
    // back and the signees not yet enrolled.
    let mut signees: Vec<Vec<usize>> = vec![Vec::new(); w.programs.len()];
    for (i, p) in w.people.iter().enumerate() {
        if let Some(s) = p.cal.signed
            && p.college != Some(s.program)
            && s.program < signees.len()
        {
            signees[s.program].push(i);
        }
    }
    let mut named = Vec::new();
    for (j, prog) in w.programs.iter().enumerate() {
        if !ncaa::whole_roster_limit(prog, first) || !prog.plays(first - 1) {
            continue;
        }
        let limit = ncaa::roster_limits(prog, first).0;
        let back: Vec<usize> = prog
            .roster
            .iter()
            .copied()
            .filter(|&i| {
                let p = &w.people[i];
                p.stage == Stage::College
                    && p.college == Some(j)
                    && p.cut_here().is_none()
                    && p.cal.portal.is_none()
                    && p.cal.declare_plan != Some(true)
                    && p.cal.signed.is_none_or(|s| s.program == j)
                    && !super::college::no_season_left(p, prog.division, first - 2)
            })
            .collect();
        let over = (back.len() + signees[j].len()).saturating_sub(limit);
        if over == 0 {
            continue;
        }
        // The walk-ons the cut would reach: those still here in 2025.
        let mut pool: Vec<(f64, u32, usize)> = back
            .iter()
            .copied()
            .filter(|&i| w.people[i].walk_on && season_in(&w.people[i], prog.division, first))
            .chain(signees[j].iter().copied().filter(|&i| w.people[i].cal.signed.is_some_and(|s| s.walk_on)))
            .map(|i| (w.people[i].player.overall(), w.people[i].player.id, i))
            .collect();
        pool.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        named.extend(pool.into_iter().take(over).map(|x| x.2));
    }
    for i in named {
        w.people[i].designated = true;
    }
    w.house_designated = true;
}

/// Whether a college man still has a season to play in `season`, counting
/// the one before it as played.
fn season_in(p: &Person, division: super::Division, season: i32) -> bool {
    let used = p.college_seasons + p.cal.count_pending as u32 + 1;
    used < super::eligibility::seasons_allowed(season, division) && season <= super::eligibility::clock_last(p)
}

/// A world written before the stored flag (`Person::designated`) that has
/// passed the designation day keeps its old rule: every walk-on on a
/// 2024-25 roster or in the 2025 class stays outside the limit, so a save
/// plays on as it was saved. A world from before that day names its own
/// on the day.
pub(crate) fn designations_after_load(w: &mut World) {
    if w.house_designated || super::recruiting::next_class(w) < ncaa::HOUSE_START {
        return;
    }
    for p in w.people.iter_mut() {
        if p.later.stored().is_some_and(|l| l.walk_on) && p.class_of <= ncaa::HOUSE_START {
            p.designated = true;
        }
    }
    w.house_designated = true;
}

/// Whether a man on program `j`'s books takes a place there next fall
/// (`season`), as a staff counts its room for transfers: he takes a place,
/// and he is not in the portal, not declaring, not a junior college player
/// signed with a four-year school and not out of seasons. A senior with no
/// season left, an entrant and a declarer are leaving, so their places are
/// open (minor bug 131).
pub(crate) fn returns_to_a_place(w: &World, p: &Person, j: usize, whole: bool, season: i32) -> bool {
    takes_a_place(p, whole, season)
        && !out_for_season(w, p, j, whole, season)
        && p.cal.portal.is_none()
        && p.cal.declare_plan != Some(true)
        && p.cal.signed.is_none_or(|s| s.program == j)
        && !super::college::no_season_left(p, w.programs[j].division, season - 1)
}

/// The school a signee not yet enrolled takes a place at next fall
/// (`season`), if he takes one: a junior college mover is still on his old
/// roster and counts only at his new school.
pub(crate) fn signee_place(w: &World, p: &Person, season: i32) -> Option<usize> {
    let s = p.cal.signed?;
    if p.college == Some(s.program) {
        return None;
    }
    let prog = w.programs.get(s.program)?;
    let whole = ncaa::whole_roster_limit(prog, season);
    (signee_takes_a_place(p, s.walk_on, whole) && !out_for_season(w, p, s.program, whole, season)).then_some(s.program)
}

/// The school whose place an unsigned commitment holds next fall
/// (`season`), if it holds one: a high school, prep school or junior
/// college recruit committed and not yet signed (`in_class`'s committed
/// man), arriving that fall, who would take a place once he signs
/// (`signee_takes_a_place`). A staff plans its roster with its commitments
/// in it, so a transfer it takes in January comes out of the same places
/// (the January portal, found in lane J15: with only the men back and the
/// signees counted, the window filled the places February's commitments
/// were holding and about three in four of them signed elsewhere).
pub(crate) fn commit_place(w: &World, p: &Person, season: i32) -> Option<usize> {
    if p.cal.signed.is_some() {
        return None;
    }
    let (j, _, walk_on) = p.cal.commit?;
    let recruit = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
        || super::front_office::college::is_juco_recruit(&w.programs, p);
    if !recruit || p.college == Some(j) || arrives(w, p) != season {
        return None;
    }
    let prog = w.programs.get(j)?;
    let whole = ncaa::whole_roster_limit(prog, season);
    (signee_takes_a_place(p, walk_on, whole) && !out_for_season(w, p, j, whole, season)).then_some(j)
}

/// Which places a count reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacesFor {
    /// The roster on the books today, under a named season's limit.
    Season,
    /// Next fall's roster: who returns and the signees (`places_next`).
    NextFall,
}

/// A program's places under its roster limit in one season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Places {
    pub season: i32,
    pub of: PlacesFor,
    /// The men who take a place.
    pub used: usize,
    /// The men on aid (every scholarship player, walk-ons apart). Only on
    /// the roster today (`PlacesFor::Season`).
    pub aid: usize,
    /// Every man on the roster still a college player, walk-ons in: the
    /// squad (a man who declared, listed until the withdrawal date, out).
    /// Only on the roster today.
    pub men: usize,
    /// Of `used`, the recruits committed and not yet signed whose places a
    /// staff holds (`commit_place`). Only next fall (`PlacesFor::NextFall`).
    pub committed: usize,
    /// The men who take a place whose cut you planned
    /// (`front_office::planned`): counted in `used` until it lands on the
    /// roster today, already left out of next fall's.
    pub planned: usize,
    /// The limit: the House era's roster limit, else the scholarship limit.
    pub limit: usize,
    /// The House era's whole-roster limit, where every body counts; else a
    /// scholarship limit, where walk-ons sit outside it.
    pub whole: bool,
}

impl Places {
    /// Places still open under the limit.
    pub fn open(&self) -> usize {
        self.limit.saturating_sub(self.used)
    }

    /// Men over the limit.
    pub fn over(&self) -> usize {
        self.used.saturating_sub(self.limit)
    }

    /// The roster today once your planned cuts land: "96 after 3 planned
    /// cuts, 9 open". None without a plan, and for next fall, whose count
    /// leaves them out already (`words`).
    pub fn after_planned(&self) -> Option<String> {
        if self.planned == 0 || self.of == PlacesFor::NextFall {
            return None;
        }
        let used = self.used - self.planned;
        let open = match self.limit.checked_sub(used) {
            Some(n) => format!("{n} open"),
            None => format!("{} over", used - self.limit),
        };
        Some(format!("{used} after {}, {open}", planned_words(self.planned)))
    }

    /// What `used` counts, the season named.
    pub fn label(&self) -> String {
        let what = if self.whole { "roster places" } else { "places under the scholarship limit" };
        match self.of {
            PlacesFor::Season => format!("{what} used in {}", self.season),
            PlacesFor::NextFall => format!("{what} taken for {}", self.season),
        }
    }

    /// The count in words: "99 of 105 roster places used in 2026", and
    /// next fall's with its unsigned commitments named: "102 of 105 roster
    /// places taken for 2027, 6 by commitments not yet signed".
    pub fn words(&self) -> String {
        let held = match self.committed {
            0 => String::new(),
            1 => ", 1 by a commitment not yet signed".to_string(),
            n => format!(", {n} by commitments not yet signed"),
        };
        let out = match (self.of, self.planned) {
            (PlacesFor::NextFall, n) if n > 0 => format!(", after {}", planned_words(n)),
            _ => String::new(),
        };
        format!("{} of {} {}{held}{out}", self.used, self.limit, self.label())
    }
}

/// "1 planned cut", "3 planned cuts".
pub fn planned_words(n: usize) -> String {
    if n == 1 { "1 planned cut".into() } else { format!("{n} planned cuts") }
}

/// The places program `j`'s roster takes under its limit in `season`: the
/// college players on its books today who count against it
/// (`takes_a_place`, `out_for_season`), and those on aid. The trim to the
/// limit (`under_limit`), the walk-on desk's room and the NIL desk read it too.
pub fn places_used(w: &World, j: usize, season: i32) -> Places {
    let prog = &w.programs[j];
    let whole = ncaa::whole_roster_limit(prog, season);
    let (mut used, mut aid, mut men, mut planned) = (0, 0, 0, 0);
    let cut = |p: &Person| planned::is_on(w, planned::Who::Player(p.player.id));
    for i in roster(w, Team::College(j)) {
        let p = &w.people[i];
        if p.stage != Stage::College || p.college != Some(j) {
            continue;
        }
        men += 1;
        let takes = takes_a_place(p, whole, season) && !out_for_season(w, p, j, whole, season);
        used += usize::from(takes);
        planned += usize::from(takes && cut(p));
        aid += usize::from(!p.walk_on);
    }
    // A career an injury ended once the roster was handed in keeps its place
    // for the season (`career_end`).
    if prog.submitted.season == season {
        used += prog.submitted.held.len();
    }
    Places {
        season,
        of: PlacesFor::Season,
        used,
        aid,
        men,
        committed: 0,
        planned,
        limit: ncaa::roster_limits(prog, season).0,
        whole,
    }
}

/// The places taken at program `j` next fall (`season`, `next_fall`): the
/// men who return to a place (`returns_to_a_place`), the signees not yet
/// enrolled (`signee_place`) and the recruits committed and not yet signed
/// (`commit_place`), whose places a staff holds. The room the portal's
/// market reads (`recruiting::counted_rosters`, the same rules for every
/// program at once) is this number: before 2026-12-07 the screens left the
/// commitments out, so your portal desk and the cap board showed room the
/// portal didn't have.
pub fn places_next(w: &World, j: usize, season: i32) -> Places {
    let prog = &w.programs[j];
    let whole = ncaa::whole_roster_limit(prog, season);
    let cut = planned::leaving_before(w, season);
    let (planned, back): (Vec<usize>, Vec<usize>) = prog
        .roster
        .iter()
        .copied()
        .filter(|&i| returns_to_a_place(w, &w.people[i], j, whole, season))
        .partition(|&i| cut.binary_search(&w.people[i].player.id).is_ok());
    // The men who signed there (`kept_signees`), each asked again, not
    // everyone (speed lane SP4's leftover: 1.8 GB a cap board visit).
    let signed = w.kept_signees(j).into_iter().filter(|&i| signee_place(w, &w.people[i], season) == Some(j)).count();
    // The commitments: one look at each man's commitment first, on all
    // cores, so the walk of everyone stays cheap.
    let takes = |p: &Person| p.cal.commit.is_some_and(|c| c.0 == j) && commit_place(w, p, season) == Some(j);
    let committed = if super::scan::in_use() {
        w.people_where(|r| Row::is(r.commit, j)).filter(|(_, p)| takes(p)).count()
    } else {
        w.people.par_iter().with_min_len(4096).filter(|p| takes(p)).count()
    };
    Places {
        season,
        of: PlacesFor::NextFall,
        used: back.len() + signed + committed,
        committed,
        planned: planned.len(),
        aid: 0,
        men: 0,
        limit: ncaa::roster_limits(prog, season).0,
        whole,
    }
}

/// The season of the next fall camp: next fall, the season the portal's
/// entrants and a class signing now play first.
pub fn next_fall(w: &World) -> i32 {
    if w.today > w.dates.fall_camp { w.year + 1 } else { w.year }
}

// --- Recruiting classes -------------------------------------------------------------------

/// Where a member of a class stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InClass {
    /// A verbal commitment, not signed.
    Committed,
    /// Signed and not yet on campus.
    Signed,
    /// On campus already, before his first season: an early enrollee, or
    /// the whole class once it arrives in the summer.
    Enrolled,
}

impl InClass {
    fn index(self) -> usize {
        match self {
            InClass::Committed => 0,
            InClass::Signed => 1,
            InClass::Enrolled => 2,
        }
    }
}

/// The fall a recruit arrives in at the school he committed or signed to:
/// a high schooler's committed class, and next fall for a signee (every
/// signee is on campus by summer enrollment), a prep school or junior
/// college player.
pub fn arrives(w: &World, p: &Person) -> i32 {
    if p.stage == Stage::HighSchool && p.cal.signed.is_none() { p.class_of } else { next_fall(w) }
}

/// Whether he is on campus at `j` and still to play his first season
/// there: enrolled from high school or prep school (`j` his first school)
/// with no season used, no redshirt year taken and none in play.
fn enrolled_new(p: &Person, j: usize) -> bool {
    p.stage == Stage::College
        && p.college == Some(j)
        && p.cal.signed.is_none()
        && p.path.len() == 1
        && p.college_seasons == 0
        && !p.redshirt_used
        && !p.cal.count_pending
}

/// Where a person stands in program `j`'s class of `year`, if he is in it:
/// committed (a high schooler, a prep school or junior college player),
/// signed and not yet enrolled, or on campus before his first season (only
/// for the class arriving next fall).
pub fn in_class(w: &World, p: &Person, j: usize, year: i32) -> Option<(InClass, bool)> {
    if let Some(s) = p.cal.signed {
        // Signed: his class is next fall's, wherever he signed from.
        return (s.program == j && p.college != Some(j) && year == next_fall(w))
            .then_some((InClass::Signed, s.walk_on));
    }
    if let Some(c) = p.cal.commit.filter(|c| c.0 == j) {
        let recruit = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
            || super::front_office::college::is_juco_recruit(&w.programs, p);
        if recruit && arrives(w, p) == year {
            return Some((InClass::Committed, c.2));
        }
    }
    (year == next_fall(w) && enrolled_new(p, j)).then_some((InClass::Enrolled, p.walk_on))
}

/// Whether he holds program `j`'s scholarship offer and hasn't answered it
/// yet: not committed or signed to `j`, and not signed or enrolled
/// anywhere (a man committed elsewhere can still flip). `board` holds your
/// own offers out: your board is where they stand, since a signing stage
/// rewrites a recruit's list of offers.
fn offer_out(w: &World, p: &Person, j: usize, board: &HashSet<u32>) -> bool {
    let holds =
        p.cal.offers.contains(&j) || p.cal.early_offers.iter().any(|o| o.0 == j) || board.contains(&p.player.id);
    let recruit = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
        || super::front_office::college::is_juco_recruit(&w.programs, p);
    holds && recruit && p.cal.signed.is_none() && p.cal.commit.is_none_or(|c| c.0 != j)
}

/// Your offers out on your board, when `j` is your program.
fn board_offers(w: &World, j: usize) -> HashSet<u32> {
    if super::front_office::program(w) != Some(j) {
        return HashSet::new();
    }
    w.front_office.college.board.iter().filter(|t| t.offered.is_some() && t.pulled.is_none()).map(|t| t.id).collect()
}

/// One recruiting class at a program, counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Class {
    pub program: usize,
    /// The fall the class arrives in.
    pub year: i32,
    /// At each position (index): committed, signed and enrolled, on
    /// scholarship.
    pub aid: [[usize; 3]; POSITION_COUNT],
    /// The same for walk-ons.
    pub walk_on: [[usize; 3]; POSITION_COUNT],
    /// At each position (index): recruits of the class holding the
    /// program's offer and not yet answering it (`offer_out`).
    pub offers: [usize; POSITION_COUNT],
    /// Of the signees, those signed to enroll early, in January.
    pub early: usize,
}

impl Class {
    fn sum(&self, k: usize, walk_ons: bool) -> usize {
        self.aid.iter().map(|x| x[k]).sum::<usize>()
            + if walk_ons { self.walk_on.iter().map(|x| x[k]).sum() } else { 0 }
    }

    /// Committed and not signed, walk-ons in.
    pub fn committed(&self) -> usize {
        self.sum(0, true)
    }

    /// Signed and not yet on campus, walk-ons in.
    pub fn signed(&self) -> usize {
        self.sum(1, true)
    }

    /// On campus already, walk-ons in.
    pub fn enrolled(&self) -> usize {
        self.sum(2, true)
    }

    /// Everyone in the class.
    pub fn total(&self) -> usize {
        self.committed() + self.signed() + self.enrolled()
    }

    /// Offers out to the class, not yet answered.
    pub fn offers_out(&self) -> usize {
        self.offers.iter().sum()
    }

    /// Of everyone, the walk-ons.
    pub fn walk_ons(&self) -> usize {
        self.walk_on.iter().map(|x| x.iter().sum::<usize>()).sum()
    }

    /// Scholarship commitments: the ones that hold a place in the class
    /// plan's count (`places_left`).
    pub fn aid_committed(&self) -> usize {
        self.sum(0, false)
    }

    /// At one position: committed, signed and enrolled, walk-ons in.
    pub fn at(&self, pos: Position) -> [usize; 3] {
        let (a, b) = (self.aid[pos.index()], self.walk_on[pos.index()]);
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }

    /// What `total` counts.
    pub fn label(&self) -> String {
        format!("in the class of {}", self.year)
    }

    /// The parts, each with its number: committed, signed, enrolled early,
    /// and the walk-ons among them.
    pub fn parts(&self) -> Vec<(usize, &'static str)> {
        let mut v: Vec<(usize, &'static str)> = Vec::new();
        for (n, t) in [(self.committed(), "committed"), (self.signed(), "signed"), (self.enrolled(), "on campus")] {
            if n > 0 {
                v.push((n, t));
            }
        }
        if self.walk_ons() > 0 {
            v.push((self.walk_ons(), if self.walk_ons() == 1 { "a walk-on" } else { "walk-ons" }));
        }
        v
    }

    /// The count in words: "47 in the class of 2027: 35 committed, 11
    /// signed, 1 on campus".
    pub fn words(&self) -> String {
        match self.total() {
            0 => format!("Nobody {} yet", self.label()),
            n => format!("{n} {}", self.text()),
        }
    }

    /// The words without the number: "in the class of 2027: 35
    /// committed, 11 signed, 1 on campus".
    pub fn text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for (k, t) in self.parts() {
            if t == "a walk-on" || t == "walk-ons" {
                parts.push(format!("{} of them {t}", if k == 1 { "one".to_string() } else { k.to_string() }));
            } else {
                parts.push(format!("{k} {t}"));
            }
        }
        if parts.is_empty() { self.label() } else { format!("{}: {}", self.label(), parts.join(", ")) }
    }
}

/// Program `j`'s class arriving in the fall of `year`: every recruit
/// committed or signed to it and every new man on campus before his first
/// season (`in_class`), whether he is on your board or not, and the offers
/// still out to the class. Home, the board, the portal desk, the map, the
/// calendar, the team page and the handbook all count the class here.
pub fn class(w: &World, j: usize, year: i32) -> Class {
    let mut c = Class {
        program: j,
        year,
        aid: [[0; 3]; POSITION_COUNT],
        walk_on: [[0; 3]; POSITION_COUNT],
        offers: [0; POSITION_COUNT],
        early: 0,
    };
    let board = board_offers(w, j);
    let next = next_fall(w);
    for (_, p) in w.people_where(|r| in_class_row(r, j) || offer_row(r, j, &board, year, next)) {
        let k = p.player.position.index();
        if let Some((at, walk_on)) = in_class(w, p, j, year) {
            let row = if walk_on { &mut c.walk_on[k] } else { &mut c.aid[k] };
            row[at.index()] += 1;
            c.early += usize::from(at == InClass::Signed && p.cal.signed.is_some_and(|s| s.early_enrollee));
        } else if offer_out(w, p, j, &board) && arrives(w, p) == year {
            c.offers[k] += 1;
        }
    }
    c
}

/// The people in program `j`'s class of `year` (`in_class`), with where
/// each stands and whether he walks on, in people order.
pub fn class_members(w: &World, j: usize, year: i32) -> Vec<(usize, InClass, bool)> {
    w.people_where(|r| in_class_row(r, j)).filter_map(|(i, p)| in_class(w, p, j, year).map(|x| (i, x.0, x.1))).collect()
}

/// What a man's scan row shows if he may be in program `j`'s class
/// (`in_class`): signed, committed or at college there. The scan table
/// reads it before asking the man himself (`World::people_where`).
fn in_class_row(r: &Row, j: usize) -> bool {
    Row::is(r.signed, j) || Row::is(r.commit, j) || Row::is(r.college, j)
}

/// What a man's scan row shows if he may hold an offer out to the class
/// arriving in `year` (`offer_out` and `arrives`; `next` is next fall's).
fn offer_row(r: &Row, j: usize, board: &HashSet<u32>, year: i32, next: i32) -> bool {
    (r.has(Row::HAS_OFFERS) || board.contains(&r.id))
        && (r.recruit_stage() || (r.stage == Stage::College && r.has(Row::JUCO)))
        && r.signed == Row::NONE
        && !Row::is(r.commit, j)
        && r.arrives(next) == year
}

/// The recruits of program `j`'s class of `year` who hold its offer and
/// haven't answered it (`offer_out`, the class's `offers`), in people
/// order: signing day's board lists them as the targets still out (lane T5
/// of the seed 402 sanity check), so its rows and the class's count are
/// the same men.
pub fn offers_out(w: &World, j: usize, year: i32) -> Vec<usize> {
    let board = board_offers(w, j);
    let next = next_fall(w);
    w.people_where(|r| offer_row(r, j, &board, year, next))
        .filter(|(_, p)| offer_out(w, p, j, &board) && arrives(w, p) == year)
        .map(|(i, _)| i)
        .collect()
}

/// The class signing next's places still open, your staff's estimate: the
/// class plan's places for it (`recruiting::class_outlook`, already less
/// its signees and the men on campus) less its scholarship commitments, in
/// all and at each position. A forecast: the plan reads who it expects to
/// leave before next fall, so it moves as they do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacesLeft {
    /// The class (its fall).
    pub year: i32,
    /// Open places in the class.
    pub open: usize,
    /// Open places at each position (index).
    pub at: [usize; POSITION_COUNT],
    /// At each position (index): scholarship commitments past the plan
    /// there. They took places in the class other positions were planned.
    pub past: [usize; POSITION_COUNT],
    /// The men the count leaves out because you planned their cuts.
    pub planned: usize,
}

impl PlacesLeft {
    pub fn label(&self) -> &'static str {
        if self.open == 1 { "place left, your staff's estimate" } else { "places left, your staff's estimate" }
    }

    pub fn words(&self) -> String {
        match self.planned {
            0 => format!("{} {}", self.open, self.label()),
            n => format!("{} {}, after {}", self.open, self.label(), planned_words(n)),
        }
    }
}

/// The class signing next's places still open at program `j`
/// (`PlacesLeft`), from the class plan and `class`.
pub fn places_left(w: &World, j: usize) -> PlacesLeft {
    let o = super::recruiting::class_outlook(w, j);
    left_of(&o, &class(w, j, o.sign_year))
}

/// `places_left`, read from the program's kept signees and commitments
/// (`world/kept.rs`) instead of two walks of everyone. An evening of dates
/// on offers asks it for hundreds of programs, one commitment after
/// another (`deadlines::staffs`). Only scholarship commitments count
/// against the plan, so the rest of the class isn't read.
pub(crate) fn places_left_kept(w: &World, j: usize) -> PlacesLeft {
    let o = super::recruiting::class_outlook_kept(w, j);
    let mut held = [0; POSITION_COUNT];
    for i in w.kept_commits(&[j]) {
        let p = &w.people[i];
        if in_class(w, p, j, o.sign_year) == Some((InClass::Committed, false)) {
            held[p.player.position.index()] += 1;
        }
    }
    left_after(&o, &held)
}

/// `places_left` from a class plan and its class, both already read.
pub fn left_of(o: &ClassOutlook, c: &Class) -> PlacesLeft {
    left_after(o, &c.aid.map(|x| x[InClass::Committed.index()]))
}

/// The plan's places less the scholarship commitments held at each
/// position (index).
fn left_after(o: &ClassOutlook, held: &[usize; POSITION_COUNT]) -> PlacesLeft {
    let (mut at, mut past) = ([0; POSITION_COUNT], [0; POSITION_COUNT]);
    for k in 0..POSITION_COUNT {
        at[k] = o.need[k].saturating_sub(held[k]);
        past[k] = held[k].saturating_sub(o.need[k]);
    }
    let open = o.slots.saturating_sub(held.iter().sum());
    PlacesLeft { year: o.sign_year, open, at, past, planned: o.planned }
}
