//! The public evaluators (topics 2, 4, 10, 18): recruiting services and
//! draft analysts, each a desk with its own reads, lean and track record,
//! under made-up names (the real services are trademarks; Cain, 2026-10-21).
//! The services rank recruits from their era's start (the composite from
//! 2012); the analysts publish big boards from the fall and mock drafts
//! from the bowls to the draft, weekly from January, and the media scores
//! the mocks the morning after.
//!
//! A desk's read of a player is the public grade plus the desk's lasting
//! lean on him (keyed by desk and player, so it never moves without a new
//! look) and its passing doubt (`drift`), tilted by its bias, moved by the
//! spring's news: his published workout (`workouts`) and his medicals
//! (`med_news`). Only the latest board and mock of each desk and the weekly
//! consensus top 50 are kept.

use crate::same::Same;
use std::collections::HashMap;

use crate::calendar::{Date, Weekday};
use crate::positions::Position;
use crate::rng::{Rng, clamp};
use crate::world::draft_scale::{DraftScale, pro_spot};
use crate::world::season::key_normal;
use crate::world::{Person, Stage, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DeskKind {
    /// A recruiting service: stars and ranks for high school players.
    Service,
    /// A draft analyst: big boards and mocks.
    Analyst,
}

/// What a desk leans toward (its bias, by a little).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Lean {
    /// Big programs' camps and players (services) or Power conference
    /// players (analysts).
    BigPrograms,
    /// Players who go viral, testing freaks.
    Viral,
    /// Production and the stat sheet.
    Production,
    /// Film and technique.
    Tape,
    /// Size and length.
    Size,
}

impl Lean {
    pub fn words(self) -> &'static str {
        match self {
            Lean::BigPrograms => "leans toward the big programs",
            Lean::Viral => "loves the testing freaks and the viral clips",
            Lean::Production => "trusts production",
            Lean::Tape => "a tape grinder",
            Lean::Size => "loves size and length",
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Desk {
    pub name: String,
    /// The analyst's or the desk's outlet.
    pub outlet: String,
    pub kind: DeskKind,
    pub from: i32,
    pub to: Option<i32>,
    pub lean: Lean,
    /// Hidden skill, 1-20: how small its misread.
    pub skill: u8,
    pub key: u64,
    /// Its mock drafts' record: (drafts scored, exact hits, within three).
    #[serde(default)]
    pub record: (u16, u16, u16),
    /// Its big boards' record, the last ten drafts: (draft, how many of its
    /// final top 100 went in the first 100 picks).
    #[serde(default)]
    pub board_hits: Vec<(i32, u8)>,
    /// Its draft-weekend grades checked three years on (lane DL10):
    /// (classes re-graded, graded within a letter of the re-grade).
    #[serde(default)]
    pub grade_record: (u16, u16),
}

impl Desk {
    pub fn active(&self, year: i32) -> bool {
        year >= self.from && self.to.is_none_or(|t| year <= t)
    }
}

/// This draft season's public word.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Season {
    /// The draft these boards are for.
    pub year: i32,
    /// Each desk's latest big board: desk, date, player ids best first (100).
    pub boards: Vec<(u8, Date, Vec<u32>)>,
    /// Each desk's latest mock: desk, date, player ids by pick (round 1;
    /// two rounds in the last week).
    pub mocks: Vec<(u8, Date, Vec<u32>)>,
    /// The weekly consensus top 50: date, ids.
    pub weekly: Vec<(Date, Vec<u32>)>,
    /// The reading of the latest boards ([`Reading::standing`]). Kept past
    /// the draft for the desks' grades of the clubs' classes (`grades`): by
    /// then the clubs have filled the places it priced. None before the
    /// season's first board, once the class is read again, and in a save made
    /// before 2026-12-25.
    #[serde(default)]
    pub reading: Option<Reading>,
    /// Last draft's mocks scored: desk, exact hits, within three, of how many.
    pub scored: Vec<(u8, u16, u16, u16)>,
}

/// The desks by era (made-up names; real counterparts: Rivals 1998,
/// Scout.com 1998-2017, ESPN 2006, 247Sports 2010 with its composite from
/// 2012, On3 2021; Mel Kiper since 1978, Mike Mayock 2000s-2017, Dane
/// Brugler from about 2010, a film analyst of the 2010s).
pub(crate) fn staff_desks(w: &mut World) {
    let seed = w.options.seed;
    let mut rng = Rng::new(seed ^ 0xDE5C);
    let services: [(&str, &str, i32, Option<i32>, Lean); 5] = [
        ("The Prep Report", "Prep Report Network", 1998, None, Lean::BigPrograms),
        ("ScoutLine", "ScoutLine", 1998, Some(2017), Lean::Production),
        ("Sports Network 300", "Sports Network", 2006, None, Lean::Size),
        ("Gridiron 360", "Gridiron 360", 2010, None, Lean::Viral),
        ("On Field", "On Field", 2021, None, Lean::Tape),
    ];
    let mut desks = Vec::new();
    for (name, outlet, from, to, lean) in services {
        desks.push(Desk {
            name: name.into(),
            outlet: outlet.into(),
            kind: DeskKind::Service,
            from,
            to,
            lean,
            skill: clamp(rng.normal(12.0, 2.0), 7.0, 17.0).round() as u8,
            key: rng.next_u32() as u64 | 0x5E00_0000_0000,
            record: (0, 0, 0),
            board_hits: Vec::new(),
            grade_record: (0, 0),
        });
    }
    let analysts: [(&str, i32, Option<i32>, Lean, i32); 4] = [
        ("Sports Network", 1978, None, Lean::Size, 1950),
        ("League Network", 2004, Some(2017), Lean::Tape, 1962),
        ("The Athletic Desk", 2010, None, Lean::Tape, 1978),
        ("Film Room Daily", 2014, None, Lean::Production, 1986),
    ];
    for (outlet, from, to, lean, born) in analysts {
        let eth = crate::world::ethnicity::Ethnicity::White;
        let name = crate::world::names::person_name(eth, born, &mut rng);
        desks.push(Desk {
            name,
            outlet: outlet.into(),
            kind: DeskKind::Analyst,
            from,
            to,
            lean,
            skill: clamp(rng.normal(12.0, 2.0), 8.0, 17.0).round() as u8,
            key: rng.next_u32() as u64 | 0xA1_0000_0000,
            record: (0, 0, 0),
            board_hits: Vec::new(),
            grade_record: (0, 0),
        });
    }
    w.scouting.desks = desks;
}

/// The draft the public is working toward: this year's through its last
/// day (the six-part day: the draft runs three days).
pub fn draft_year(w: &World) -> i32 {
    if w.today <= w.dates.draft[2].date { w.year } else { w.year + 1 }
}

/// What the spring's news has done to a man with the public, in grade
/// points: his published workout (`workouts::lift`), less what's out on his
/// medicals (`med_news::price`). Every public board, mock and rank adds it
/// to December's read. The combined draft grade reads his test day itself
/// (`grade::test_day`), so only the doctors' word is news to it.
pub fn spring_news(w: &World, id: u32) -> f64 {
    let lift = if crate::world::grade::on(w) { 0.0 } else { super::workouts::lift(w, id) };
    lift - super::med_news::price(w, id)
}

/// The public's read of the class on one day: December's raw grades on the
/// draft's scale as the class and the league's open places stand that day
/// (`draft_scale`), moved by the spring's news ([`spring_news`]). Every
/// desk's board and mock and the public's ranks read a man through the same
/// one, so where he is ranked and where he is mocked never price his
/// position on two different days. The clubs' boards read December's raw
/// grades, their own files of the workouts and their own doctors.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Reading {
    scale: DraftScale,
}

impl Reading {
    /// Today's, on the men of `pool` with a read.
    pub fn of(w: &World, pool: &[usize]) -> Reading {
        let class: Vec<(Position, f64)> = pool
            .iter()
            .filter_map(|&i| w.people[i].cal.draft_read.map(|r| (pro_spot(&w.people[i]), r.grade)))
            .collect();
        Reading { scale: DraftScale::of(w, &class, super::board::coming_slots(w).len()) }
    }

    /// The one the desks' latest boards were drawn on, which stands until
    /// their next: a mock and the ranks between two boards price a position
    /// as the boards do. Read anew each time, the week contracts run out put
    /// 13 quarterbacks in Thursday's first rounds, men Tuesday's boards had
    /// past 100th. Today's where no board has been drawn since the class was
    /// last read.
    pub fn standing(w: &World, pool: &[usize]) -> Reading {
        let s = &w.scouting.public;
        match &s.reading {
            Some(r) if s.year == draft_year(w) => r.clone(),
            _ => Reading::of(w, pool),
        }
    }

    /// His grade on the scale with the news on him.
    fn grade(&self, w: &World, i: usize) -> Option<f64> {
        let p = &w.people[i];
        p.cal.draft_read.map(|r| self.scale.of_man(p, pro_spot(p), r.grade) + spring_news(w, p.player.id))
    }

    /// Where the public's read puts him: his grade and what his position is
    /// worth there.
    pub fn score(&self, w: &World, i: usize) -> Option<f64> {
        self.grade(w, i).map(|g| self.scale.score(pro_spot(&w.people[i]), g))
    }

    /// A desk's own read of him ([`desk_eye`]): his place on its board and
    /// his grade. The tape is read on the calling thread: its units' cache
    /// is the thread's own (world speed lane).
    pub(super) fn by_desk(
        &self,
        w: &World,
        desk: &Desk,
        i: usize,
        week: i32,
        f: &super::footage::Footage,
    ) -> Option<(f64, f64)> {
        let g = self.grade(w, i)? + desk_eye(w, desk, i, week, f);
        Some((self.scale.score(pro_spot(&w.people[i]), g), g))
    }
}

/// How many weeks a desk takes to come round to a new second thought on a
/// man. Proposed, not confirmed.
const DRIFT_WEEKS: i32 = 8;

/// A desk's passing doubt on a man this week, a standard normal that moves
/// slowly from one draw to the next. Drawn new each week, it moved a man in
/// the top 40 a third of his place with no news at all; an analyst's board
/// changes little until something happens.
fn drift(key: u64, id: u64, week: i32) -> f64 {
    let (k, f) = (week.div_euclid(DRIFT_WEEKS), week.rem_euclid(DRIFT_WEEKS) as f64 / DRIFT_WEEKS as f64);
    let at = |k: i32| key_normal(key ^ (k as u64) << 30, id);
    (at(k) * (1.0 - f) + at(k + 1) * f) / (1.0 - f).same_hypot(f)
}

/// How far a desk's read of a prospect is from the public's, in grade
/// points: its lasting lean on him and its passing doubt, tilted by its bias
/// by a little.
fn desk_eye(w: &World, desk: &Desk, i: usize, week: i32, f: &super::footage::Footage) -> f64 {
    let p = &w.people[i];
    let id = p.player.id as u64;
    let sd = 1.4 - 0.04 * desk.skill as f64;
    let lean = key_normal(desk.key ^ 0x1EA4, id);
    let noise = drift(desk.key ^ 0x0153, id, week);
    let mut g = 3.5 * sd * (0.8 * lean + 0.35 * noise);
    // Prestige is kept on 0-1 (F3: it was read against 60, so the lean
    // never fired).
    let big = p
        .college
        .is_some_and(|c| w.programs[c].division == crate::world::data::Division::FBS && w.programs[c].prestige >= 0.6);
    let size = crate::body::combine_size(p.player.position);
    // The combined draft grade's boards know a man by what anyone can see:
    // his listed weight, his test marks, what his season is worth in his
    // read (`grade::board`). His tape's leans read ratings, so they stay out.
    if crate::world::grade::on(w) {
        let read = p.cal.draft_parts.unwrap_or_default();
        return g + match desk.lean {
            Lean::BigPrograms if big => 1.0,
            Lean::Size => 0.8 * clamp((super::file::listed(&p.player).1 - 6.0 - size.2) / size.3.max(1.0), -1.5, 1.5),
            Lean::Viral => 0.6 * clamp(f64::from(read.tests) / 2.0, -1.5, 1.5),
            Lean::Production => 0.6 * clamp(f64::from(read.made) / 2.0, -1.5, 1.5),
            _ => 0.0,
        };
    }
    let z_size = clamp((p.player.body.weight - size.2) / size.3.max(1.0), -1.5, 1.5);
    g += match desk.lean {
        Lean::BigPrograms if big => 1.0,
        Lean::Size => 0.8 * z_size,
        // The clip everyone shares is a published workout.
        Lean::Viral => 0.6 * clamp(3.0 * super::workouts::of(w, p.player.id).map_or(0.0, |x| x.stock), -1.5, 1.5),
        // Minor bug 28: his production read, not a clamped rating: his
        // production grade over his last two seasons against an average
        // starter's 60, a point of lean for each 10 (none without a grade).
        Lean::Production => 0.6 * f.grade.map_or(0.0, |g| clamp((g - 60.0) / 10.0, -1.5, 1.5)),
        _ => 0.0,
    };
    // The tape's shared leans (SK2, SK4): the desks watch the same games
    // and read the same numbers; by the spring's all-star games and the
    // combine the best have been seen against good players.
    let spring = matches!(w.today.parts().1, 2..=4);
    g += super::footage::scout_tilt(f, desk.skill as f64, spring, false)
        - super::footage::scout_tilt(f, 12.0, false, false);
    g
}

/// The coming draft's class (the Data section's Draft data): everyone a
/// club could take in it today, by the game's own rules for who declares
/// (`recruiting::declarations`). During your live draft, the men still on
/// its board. Otherwise every declared player, and every college player at
/// a four-year school three years out of high school and out of the portal
/// while his window to declare is open: the regular deadline (its 3 PM
/// Eastern step), and after it, until four days past the title game, a
/// player whose team still had a game to play and who didn't opt out
/// (`Window::holds`). In person order. The public's ranked list
/// (`prospects`) and the clubs' lists (`Window::listed`) are cut from it.
pub fn class(w: &World) -> Vec<usize> {
    use rayon::prelude::*;
    if let Some(live) = &w.scouting.live {
        let mut v: Vec<usize> = live.run.pool.iter().map(|&(i, _)| i).collect();
        v.sort_unstable();
        return v;
    }
    let window = Window::of(w);
    (0..w.people.len()).into_par_iter().with_min_len(4096).filter(|&i| window.holds(w, i)).collect()
}

/// What a class member's season line reads, as one stamp: the year, the
/// open season, the stat book's closed seasons, the games booked in the
/// college season under way and how many of its games are charted (a day's
/// games are charted from the next day). Draft data keeps each man's line
/// until it changes, so a new day without games costs nothing.
pub fn lines_stamp(w: &World) -> (i32, i32, usize, u64) {
    let games = w.college.as_ref().map_or(0, |c| {
        let booked: u64 = c.book.values().map(|b| b.games as u64).sum();
        booked * 100_000 + c.games.iter().filter(|g| g.date < w.today).count() as u64
    });
    (w.year, w.tally_open_season(), w.stats.seasons.len(), games)
}

/// Years out of high school before the NFL can take a man (its own rule).
pub const YEARS_OUT: i32 = 3;

/// The first draft the NFL can take him in, by his high school class.
pub fn first_draft(p: &Person) -> i32 {
    p.class_of + YEARS_OUT
}

/// Whether he is far enough out of high school for this draft. Being in its
/// class takes more: a school that plays in it and his time to declare still
/// running (`Window::holds`).
pub fn old_enough(p: &Person, draft: i32) -> bool {
    first_draft(p) <= draft
}

/// Whether he is a senior for this draft: a year past the first one the NFL
/// could take him in.
pub fn senior(p: &Person, draft: i32) -> bool {
    first_draft(p) < draft
}

/// Who can still be in the coming draft today: the one answer every list,
/// board and screen of the class reads.
pub struct Window {
    /// The coming draft's year.
    pub year: i32,
    deadline: Date,
    /// The day a team still playing past the deadline has instead.
    late_deadline: Date,
    /// The teams with a game on or after the deadline.
    late: std::collections::HashSet<usize>,
    today: Date,
    /// Today's 3 PM step, when the declarations land, is still to come.
    before_step: bool,
}

impl Window {
    pub fn of(w: &World) -> Window {
        let year = draft_year(w);
        // The coming draft's windows are the season before it's: after the
        // new football year opens they are last season's.
        let (deadline, title) = if w.year == year - 1 {
            (w.dates.declare_deadline, w.dates.title_game)
        } else {
            let d = crate::calendar::YearDates::new(year - 1);
            (d.declare_deadline, d.title_game)
        };
        let late_deadline = title.add(4).max(deadline);
        // Who plays past the deadline is known once the semifinals are over.
        let late = if w.year == year - 1 && w.today.add(14) >= deadline && w.today <= late_deadline {
            w.college.as_ref().map_or_else(Default::default, |c| {
                c.games.iter().filter(|g| g.date >= deadline).flat_map(|g| [g.home, g.away]).collect()
            })
        } else {
            Default::default()
        };
        let before_step = w.played <= crate::world::clock::hour::LATER;
        Window { year, deadline, late_deadline, late, today: w.today, before_step }
    }

    /// The day his time to declare runs out: the deadline, or the playoff
    /// teams' own day for a man whose team plays past it (one who opted out
    /// is done with his season already).
    pub fn decides_by(&self, w: &World, i: usize) -> Date {
        let p = &w.people[i];
        if p.college.is_some_and(|c| self.late.contains(&c)) && !p.cal.opted_out {
            self.late_deadline
        } else {
            self.deadline
        }
    }

    /// Whether his time to declare is still running.
    pub fn undecided(&self, w: &World, i: usize) -> bool {
        let day = self.decides_by(w, i);
        self.today < day || (self.today == day && self.before_step)
    }

    /// Whether he is in the coming draft's class today: declared, or a
    /// college player at a four-year school, old enough and out of the
    /// portal, who can still declare.
    pub fn holds(&self, w: &World, i: usize) -> bool {
        let p = &w.people[i];
        match p.stage {
            Stage::Declared => true,
            Stage::College => {
                old_enough(p, self.year)
                    && p.cal.portal.is_none()
                    && p.college.is_some_and(|c| w.programs[c].division != crate::world::data::Division::JUCO)
                    && self.undecided(w, i)
            }
            _ => false,
        }
    }

    /// Whether he is on the clubs' lists for the coming draft: of its
    /// class, the declared and the seniors ([`senior`]).
    /// The clubs write up an underclassman once he declares.
    pub fn listed(&self, w: &World, i: usize) -> bool {
        let p = &w.people[i];
        (p.stage == Stage::Declared || senior(p, self.year)) && self.holds(w, i)
    }

    /// Whether the public ranks him for the coming draft: a man of its class
    /// the analysts have a read on. Their boards open in August; until then
    /// only a declared man is on them.
    pub fn ranks(&self, w: &World, i: usize) -> bool {
        let p = &w.people[i];
        p.cal.draft_read.is_some()
            && (p.stage == Stage::Declared || self.today >= Date::ymd(self.year - 1, 8, 1))
            && self.holds(w, i)
    }

    /// The first draft he can still be in: the coming one while he is in its
    /// class, a later one if he is too young for it or his time has run out.
    pub fn next_draft(&self, w: &World, i: usize) -> i32 {
        if self.holds(w, i) { self.year } else { first_draft(&w.people[i]).max(self.year + 1) }
    }
}

/// The underclassmen an FBS school may name for the clubs' scouts, from the
/// 2018 draft's class on (real: since February 2017 up to five a school).
pub const NAMED: usize = 5;

/// Whether NFL scouts may speak to him or his people: a declared man, a
/// senior, or one of the underclassmen his school has named (its five best
/// by the last read). Any other underclassman is film only.
pub fn may_speak(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    let draft = draft_year(w);
    if p.stage != Stage::College || senior(p, draft) {
        return true;
    }
    let Some(c) = p.college.filter(|&c| w.programs[c].division == crate::world::data::Division::FBS) else {
        return false;
    };
    if draft < 2018 || !old_enough(p, draft) {
        return false;
    }
    let Some(score) = p.cal.draft_read.map(|r| r.score) else { return false };
    let better = w.programs[c]
        .roster
        .iter()
        .filter(|&&j| {
            let q = &w.people[j];
            j != i
                && q.stage == Stage::College
                && old_enough(q, draft)
                && !senior(q, draft)
                && q.cal.draft_read.is_some_and(|r| (r.score, i) > (score, j))
        })
        .count();
    better < NAMED
}

/// The men on a club's own board: the public's class, and from the spring
/// meetings on the rising seniors its scouts already work, whom the public
/// boards rank only in August.
pub fn club_pool(w: &World) -> Vec<usize> {
    use rayon::prelude::*;
    let window = Window::of(w);
    let open = crate::world::pro::scout_year::open(w);
    (0..w.people.len()).into_par_iter().with_min_len(4096).filter(|&i| on_club_board(w, &window, open, i)).collect()
}

fn on_club_board(w: &World, window: &Window, open: bool, i: usize) -> bool {
    window.ranks(w, i) || (open && w.people[i].cal.draft_read.is_some() && window.listed(w, i))
}

/// Whether he can go on a club's board and its pre-draft lists.
pub fn on_board(w: &World, i: usize) -> bool {
    on_club_board(w, &Window::of(w), crate::world::pro::scout_year::open(w), i)
}

/// The prospects of the coming draft the public ranks: everyone in its
/// class with a read, the undeclared too until their time runs out.
pub fn prospects(w: &World) -> Vec<usize> {
    // Found on all cores, in person order (world speed lane).
    use rayon::prelude::*;
    let window = Window::of(w);
    (0..w.people.len()).into_par_iter().with_min_len(4096).filter(|&i| window.ranks(w, i)).collect()
}

/// Whether the public ranks him for the coming draft (`prospects`).
pub fn is_prospect(w: &World, i: usize) -> bool {
    Window::of(w).ranks(w, i)
}

/// The latest consensus top 50 for the coming draft, without the men who
/// have gone back to school since it came out.
pub fn consensus(w: &World) -> Option<Vec<u32>> {
    let s = &w.scouting.public;
    if s.year != draft_year(w) {
        return None;
    }
    s.weekly.last().map(|x| still_in(w, &x.1))
}

/// The desks' boards put together: a point for each place a man is ahead of
/// a board's 101st, the most first.
fn combined(boards: &[(u8, Date, Vec<u32>)]) -> Vec<u32> {
    let mut tally: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
    for (_, _, b) in boards {
        for (r, id) in b.iter().enumerate() {
            *tally.entry(*id).or_default() += 100 - r;
        }
    }
    let mut v: Vec<(usize, u32)> = tally.into_iter().map(|(id, n)| (n, id)).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().map(|x| x.1).collect()
}

/// The consensus as deep as the desks' boards go: the published top 50,
/// then everyone else on a board, by the same count. A man who slips off
/// the 50 is 55th by the desks that rank him, not wherever the public's
/// score alone has him.
pub fn deep_consensus(w: &World) -> Vec<u32> {
    let Some(mut top) = consensus(w) else { return Vec::new() };
    let named: std::collections::HashSet<u32> = top.iter().copied().collect();
    let rest: Vec<u32> = combined(&w.scouting.public.boards).into_iter().filter(|id| !named.contains(id)).collect();
    top.extend(still_in(w, &rest));
    top
}

/// A published list without the men who have gone back to school since.
fn still_in(w: &World, list: &[u32]) -> Vec<u32> {
    let window = Window::of(w);
    let back =
        |id: u32| super::place(w, id).is_some_and(|i| w.people[i].stage == Stage::College && !window.holds(w, i));
    list.iter().copied().filter(|&id| !back(id)).collect()
}

/// The board before the one out on `date`, to read who climbed and who fell
/// against: only the men still in the class, since nobody rose past a man
/// who went back to school. None when the analysts read the class between
/// the two (`recruiting::draft_reads`, the Sunday after the regular season):
/// that read brings the underclassmen on, and a man who is new to the boards
/// climbed nothing.
pub(crate) fn board_before(w: &World, before: &(Date, Vec<u32>), date: Date) -> Option<Vec<u32>> {
    let season = draft_year(w) - 1;
    let end = if w.year == season {
        w.dates.fbs_regular_end
    } else {
        crate::calendar::YearDates::new(season).fbs_regular_end
    };
    let read = end.add(1);
    if before.0 < read && date >= read { None } else { Some(still_in(w, &before.1)) }
}

/// A desk's big board: the top 100 by its read.
pub fn big_board(w: &World, desk: &Desk, pool: &[usize], week: i32) -> Vec<u32> {
    big_board_with(w, desk, &Reading::of(w, pool), &tapes(w, pool), week)
}

/// A prospect's tape as the desks read it; nothing while the combined draft
/// grade reads his film itself (`grade`).
fn tape(w: &World, i: usize) -> super::footage::Footage {
    if crate::world::grade::on(w) { Default::default() } else { super::footage::footage(w, i) }
}

/// The pool's tapes, read on the calling thread, for the boards and mocks:
/// only a prospect with a read is graded, so only his tape is read.
pub(super) fn tapes(w: &World, pool: &[usize]) -> Vec<(usize, super::footage::Footage)> {
    pool.iter().filter(|&&i| w.people[i].cal.draft_read.is_some()).map(|&i| (i, tape(w, i))).collect()
}

/// `big_board` from the tapes: every grade on all cores, kept in pool
/// order (world speed lane).
fn big_board_with(
    w: &World,
    desk: &Desk,
    reading: &Reading,
    tapes: &[(usize, super::footage::Footage)],
    week: i32,
) -> Vec<u32> {
    use rayon::prelude::*;
    let mut v: Vec<(f64, u32)> = tapes
        .par_iter()
        .filter_map(|(i, f)| reading.by_desk(w, desk, *i, week, f).map(|x| (x.0, w.people[*i].player.id)))
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    v.truncate(100);
    v.into_iter().map(|x| x.1).collect()
}

/// A desk's mock: each pick in order goes to the man worth most to the club
/// that holds it (`draft_scale::worth`), as anyone could work it out: the
/// desk's own grade, what his position is worth at the pick, the club's need
/// off its depth chart and the class's one franchise quarterback. It never
/// reads a club's board, its coaches' calls or whom it hunts.
pub fn mock(w: &World, desk: &Desk, pool: &[usize], week: i32, picks: usize) -> Vec<u32> {
    // While the season runs, the standings so far: never last April's order.
    if super::super::nfl_year::mock_order(w).unwrap_or_default().is_empty() {
        return Vec::new();
    }
    mock_with(w, desk, &Reading::of(w, pool), &tapes(w, pool), week, picks)
}

/// `mock` from the tapes, its grades on all cores (world speed lane).
fn mock_with(
    w: &World,
    desk: &Desk,
    reading: &Reading,
    tapes: &[(usize, super::footage::Footage)],
    week: i32,
    picks: usize,
) -> Vec<u32> {
    use rayon::prelude::*;
    let order = super::super::nfl_year::mock_order(w).unwrap_or_default();
    if order.is_empty() {
        return Vec::new();
    }
    let slots = super::board::slots_from(w, order);
    // His place on the desk's board, his grade on the scale, his position.
    let mut cands: Vec<(f64, f64, Position, usize)> = tapes
        .par_iter()
        .filter_map(|(i, f)| {
            let (place, g) = reading.by_desk(w, desk, *i, week, f)?;
            Some((place, g, pro_spot(&w.people[*i]), *i))
        })
        .collect();
    cands.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.3.cmp(&b.3)));
    cands.truncate(picks * 3);
    let lines = crate::league::starter_lines(&w.nfl);
    let franchise: Vec<bool> = (0..w.nfl.len()).map(|t| crate::world::recruiting::franchise_qb(w, t)).collect();
    let passers = crate::world::pro::passers::needs(w);
    let mut first_qb = true;
    let mut out = Vec::new();
    // The men each club is mocked at each position so far: as on the night,
    // each is its plan for a starting job there (`career::need_planned`).
    let mut mocked: std::collections::HashMap<(usize, Position), usize> = std::collections::HashMap::new();
    for (k, &(t, round)) in slots.iter().take(picks).enumerate() {
        let need = |pos: Position| {
            let planned = mocked.get(&(t, pos)).copied().unwrap_or(0);
            if pos == Position::QB && franchise.get(t).copied().unwrap_or(false) {
                return crate::career::FRANCHISE_NEED;
            }
            if pos == Position::QB
                && planned == 0
                && let Some(&Some(n)) = passers.get(t)
            {
                return n;
            }
            w.nfl.get(t).map_or(0.0, |c| crate::career::need_planned(c, pos, lines[pos.index()], planned))
        };
        // The two best quarterbacks left, until the first is mocked.
        let mut qbs: Vec<f64> =
            if first_qb { cands.iter().filter(|c| c.2 == Position::QB).map(|c| c.1).collect() } else { Vec::new() };
        qbs.sort_by(|a, b| b.same_cmp(a));
        let value = |&(_, g, pos, _): &(f64, f64, Position, usize)| {
            let n = need(pos);
            let chance = match qbs[..] {
                [best, next, ..] if pos == Position::QB && g == best => {
                    reading.scale.franchise_chance(best, next, round, n)
                }
                _ => 0.0,
            };
            reading.scale.worth(pos, g, round, k as u32 + 1, n, 1.0).total + chance
        };
        let Some((idx, _)) =
            cands.iter().enumerate().map(|(j, c)| (j, value(c))).max_by(|a, b| a.1.same_cmp(&b.1).then(b.0.cmp(&a.0)))
        else {
            break;
        };
        let (_, _, pos, i) = cands.remove(idx);
        *mocked.entry((t, pos)).or_default() += 1;
        first_qb &= pos != Position::QB;
        out.push(w.people[i].player.id);
    }
    out
}

/// Where the desks' mocks have a man today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MockSpot {
    /// His earliest and his latest pick among the desks that mock him.
    pub first: u16,
    pub last: u16,
    /// How many desks mock him, of how many with a mock out.
    pub desks: u8,
    pub of: u8,
}

impl MockSpot {
    /// "12" or "12-19".
    pub fn text(self) -> String {
        if self.first == self.last { self.first.to_string() } else { format!("{}-{}", self.first, self.last) }
    }
}

/// Each man's spot in the desks' latest mocks for the coming draft (player
/// id). Only the mocks that stand today: a man a desk had in round one in
/// December and has dropped since is no longer mocked there.
pub fn mock_spots(w: &World) -> HashMap<u32, MockSpot> {
    let s = &w.scouting.public;
    let mut out: HashMap<u32, MockSpot> = HashMap::new();
    if s.year != draft_year(w) {
        return out;
    }
    let of = s.mocks.iter().filter(|m| !m.2.is_empty()).count() as u8;
    for (_, _, ids) in &s.mocks {
        for (k, &id) in ids.iter().enumerate() {
            let pick = k as u16 + 1;
            let e = out.entry(id).or_insert(MockSpot { first: pick, last: pick, desks: 0, of });
            (e.first, e.last, e.desks) = (e.first.min(pick), e.last.max(pick), e.desks + 1);
        }
    }
    out
}

/// The day's public work: big boards on the first of the month from
/// September and weekly from January, mocks weekly from mid-December, the
/// consensus kept weekly with its risers and fallers in the news.
pub(crate) fn day(w: &mut World, d: Date) {
    let dy = draft_year(w);
    if w.scouting.public.year != dy {
        let scored = std::mem::take(&mut w.scouting.public.scored);
        w.scouting.public = Season { year: dy, scored, ..Default::default() };
    }
    let (y, m, day) = d.parts();
    // From September to the spring's draft. The football year's own dates
    // hold the draft before its fall, so the draft these boards are for is
    // `dy`: in the spring only until that draft is held.
    let in_season = match m {
        9..=12 => true,
        1..=4 => dy == y,
        _ => false,
    };
    // While the draft runs the boards and mocks stand as they were, to be
    // scored when it ends.
    if !in_season || (dy == w.year && d >= w.dates.draft[0].date) {
        return;
    }
    let weekly = matches!(m, 1..=4) || (m == 12 && day >= 15);
    let board_day = (day == 1 && matches!(m, 9..=12)) || (weekly && d.weekday() == Weekday::Tue);
    let mock_day = weekly && d.weekday() == Weekday::Thu;
    if !board_day && !mock_day {
        return;
    }
    let pool = prospects(w);
    if pool.is_empty() {
        return;
    }
    let week = d.0 / 7;
    let desks: Vec<(u8, Desk)> = w
        .scouting
        .desks
        .iter()
        .enumerate()
        .filter(|(_, x)| x.kind == DeskKind::Analyst && x.active(dy))
        .map(|(k, x)| (k as u8, x.clone()))
        .collect();
    // The tapes are read where the desks would read them, and only then: a
    // mock with no order yet reads none.
    let reads =
        !desks.is_empty() && (board_day || !super::super::nfl_year::mock_order(w).unwrap_or_default().is_empty());
    let tapes = if reads { tapes(w, &pool) } else { Vec::new() };
    let reading = if board_day { Reading::of(w, &pool) } else { Reading::standing(w, &pool) };
    w.scouting.public.reading = Some(reading.clone());
    if board_day {
        for (k, desk) in &desks {
            let b = big_board_with(w, desk, &reading, &tapes, week);
            let s = &mut w.scouting.public;
            s.boards.retain(|x| x.0 != *k);
            s.boards.push((*k, d, b));
        }
        let mut top = combined(&w.scouting.public.boards);
        top.truncate(50);
        risers_and_fallers(w, d, &top);
        w.scouting.public.weekly.push((d, top));
        if w.scouting.public.weekly.len() > 30 {
            w.scouting.public.weekly.remove(0);
        }
    }
    if mock_day {
        let draft_day =
            if dy == w.year { w.dates.draft[0].date } else { crate::calendar::YearDates::new(dy).draft[0].date };
        let last_week = d.add(7) > draft_day;
        let teams = crate::world::franchise::active_teams_in(w, dy).len().max(1);
        for (k, desk) in &desks {
            let n = if last_week { 2 * teams } else { teams };
            let mk = mock_with(w, desk, &reading, &tapes, week, n);
            let s = &mut w.scouting.public;
            s.mocks.retain(|x| x.0 != *k);
            s.mocks.push((*k, d, mk));
        }
    }
}

/// The weekly consensus against last week's: a big riser or faller in the
/// top 50 makes the news (the media season, topic 10).
fn risers_and_fallers(w: &mut World, d: Date, top: &[u32]) {
    let Some(last) = w.scouting.public.weekly.last().and_then(|x| board_before(w, x, d)) else { return };
    let mut moves: Vec<(i32, u32)> = Vec::new();
    for (r, id) in top.iter().enumerate() {
        let before = last.iter().position(|x| x == id).map_or(60, |k| k as i32);
        moves.push((before - r as i32, *id));
    }
    moves.sort_by_key(|m| -m.0);
    if let Some(&(up, id)) = moves.first()
        && up >= 10
        && let Some(i) = super::place(w, id)
    {
        let p = &w.people[i];
        let school = p.college.map_or(String::new(), |c| w.program_name(c).to_string());
        let rank = top.iter().position(|x| *x == id).unwrap_or(0) + 1;
        let text = format!(
            "Draft stock: {} ({}, {school}) climbs {up} places on the public boards to No. {rank}.",
            p.name, p.player.position
        );
        let mut e = crate::calendar::Event::new(
            d,
            crate::calendar::Level::Nfl,
            crate::calendar::Kind::News,
            crate::calendar::Loudness::Small,
            text,
        );
        if let Some(c) = p.college {
            e = e.program(c);
        }
        w.calendar.post(e);
    }
}

/// The morning after: each desk's last mock scored against the picks
/// (exact player at the pick, and within three picks), its record kept.
pub(crate) fn score_mocks(w: &mut World, board: &[(usize, u32)]) {
    let _ = board;
    let picks: HashMap<u32, u32> = w
        .people
        .iter()
        .filter_map(|p| {
            let c = p.pro.as_ref()?;
            let (y, _, pick, _) = c.draft?;
            (y == w.year).then_some((p.player.id, pick))
        })
        .collect();
    let mut scored = Vec::new();
    for (k, _, mk) in w.scouting.public.mocks.clone() {
        let n = mk.len() as u16;
        let mut exact = 0u16;
        let mut near = 0u16;
        for (j, id) in mk.iter().enumerate() {
            if let Some(&pk) = picks.get(id) {
                let d = (pk as i64 - (j as i64 + 1)).abs();
                if d == 0 {
                    exact += 1;
                }
                if d <= 3 {
                    near += 1;
                }
            }
        }
        if let Some(desk) = w.scouting.desks.get_mut(k as usize) {
            desk.record.0 += 1;
            desk.record.1 += exact;
            desk.record.2 += near;
        }
        scored.push((k, exact, near, n));
    }
    w.scouting.public.scored = scored;
    // Each big board's final top 100 against the first 100 picks.
    let year = w.year;
    for (k, _, ids) in w.scouting.public.boards.clone() {
        let Some(hits) = board_hit_rate(&ids, &picks) else { continue };
        if let Some(desk) = w.scouting.desks.get_mut(k as usize) {
            desk.board_hits.retain(|x| x.0 != year);
            desk.board_hits.push((year, hits));
            if desk.board_hits.len() > 10 {
                desk.board_hits.remove(0);
            }
        }
    }
}

/// How many of a board's top 100 went in the first 100 picks, per 100. A
/// small world's draft has fewer picks (`franchise::draft_board`), so its
/// top N is scored against the first N picks, N the last pick up to 100;
/// None when no pick was made.
pub(crate) fn board_hit_rate(ids: &[u32], picks: &HashMap<u32, u32>) -> Option<u8> {
    let n = picks.values().copied().filter(|pk| (1..=100).contains(pk)).max()? as usize;
    let hits = ids.iter().take(n).filter(|id| picks.get(id).is_some_and(|&pk| pk as usize <= n)).count();
    Some((100.0 * hits as f64 / n as f64).round().min(100.0) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_is_scored_against_the_picks_the_draft_had() {
        // A full draft: 100 of the first 100 picks, 70 of them from the board.
        let mut picks: HashMap<u32, u32> = (0..224u32).map(|k| (1000 + k, k + 1)).collect();
        let board: Vec<u32> = (0..70u32).map(|k| 1000 + k).chain((0..30u32).map(|k| 5000 + k)).collect();
        assert_eq!(board_hit_rate(&board, &picks), Some(70));
        // A small world's 13 picks: its top 13 against them, as a share.
        picks.retain(|_, pk| *pk <= 13);
        let small: Vec<u32> = (0..10u32).map(|k| 1000 + k).chain((0..90u32).map(|k| 5000 + k)).collect();
        assert_eq!(board_hit_rate(&small, &picks), Some(77));
        // Only the top 13 are read: a pick lower on the board doesn't count.
        let late: Vec<u32> = (0..13u32).map(|k| 5000 + k).chain((0..13u32).map(|k| 1000 + k)).collect();
        assert_eq!(board_hit_rate(&late, &picks), Some(0));
        assert_eq!(board_hit_rate(&board, &HashMap::new()), None);
    }
}
