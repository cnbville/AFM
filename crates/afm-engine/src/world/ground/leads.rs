//! Leads (GR67, part G; lane G4): every kid you find starts as a lead,
//! and leads come only from work and the crowded public paper:
//!
//! - his coach's list, by your standing (GR19): a Stranger gets the public
//!   answer a day or two later, Known his real list the same day, Trusted
//!   the truth about a kid and his tape before you ask;
//! - his coach (or his trainer) calling with news, in order of standing
//!   (`news`);
//! - a tip with tape from a trainer, a 7v7 man, an alum or a coach
//!   (`folk/tips.rs`);
//! - your players from away, back from a break with names from home: his
//!   old school, his old 7v7 team, his brother (national recruiting lane
//!   NR5, `from_away.rs`);
//! - the camp walk-up, a kid who pops off another kid's tape;
//! - the paper: box scores, track results, all-state lists and other
//!   staffs' offers, which reach everyone at once.
//!
//! A lead has five blanks (measured size, timed speed, tape, a live look,
//! grades and character). They are the built looks in your file
//! (`world/scouting`), so a lead becomes a scouting file, and filling one
//! asks for the look that fills it (`fill`), which always fills it. His
//! word on the kid's size and speed settles when your camp measures him:
//! an oversold kid drops the teller's record with you. The sizes are the
//! build's picks (proposed, not confirmed).
//!
//! A lead ends when what it is about ends (sanity check Y1), the way a real
//! staff's list loses a name by itself: he commits to a school (back if he
//! decommits), signs anywhere, leaves high school, or the services give him
//! a fourth star (he is on every board), and your offer moves him to your
//! recruiting board. A lead nobody worked for 60 days (no look by your
//! staff, no look asked for, no news, nobody telling you again) goes cold
//! with your area man's why, and comes back on new news (Cain 2026-12-01).
//! A closed lead's card stays on his file.

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use super::news::{self, News};
use super::people::{self, Who};
use super::projection::{self, Why};
use super::standing::{self, Level};
use crate::body::{Drills, body_now, height_text};
use crate::calendar::Date;
use crate::world::scouting::{Kind, SeatLook, readers};
use crate::world::{Stage, World};

/// How a lead came to you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum How {
    /// On his coach's list of prospects (GR19).
    List,
    /// His coach or trainer called you with news (rule 2).
    Called,
    /// His junior college or prep school coach called you about him: a kid
    /// moving up (national recruiting lane NR4, `movers.rs`).
    Moving,
    /// He told you when your staff called around.
    Told,
    /// A tip with his tape (a trainer, a 7v7 man, an alum, a coach).
    Tip,
    /// He reached out to you with his film, and your staff flagged it
    /// (national recruiting NR7, `scouting::reach`).
    Reached,
    /// He called you himself before anybody had called him (the Headhunter's
    /// First Call, `ten::headhunter`).
    Rang,
    /// He walked up at your camp.
    Camp,
    /// He walked up at a satellite camp your staff worked at another
    /// school (national recruiting NR10, `scouting::satellite`).
    Satellite,
    /// He popped off another kid's tape.
    Tape,
    /// The paper: everyone read it the same day.
    Paper,
    /// One of your players from away named him: a kid from his old school,
    /// his old 7v7 team or his family (national recruiting lane NR5).
    Player,
    /// You picked him out yourself, in person (a school's weight room, your
    /// camp's stations: lane G5's scenes).
    Seen,
    /// A man from your coaching tree called you about him, wherever he
    /// coaches (lane NR3, `tree.rs`).
    Tree,
    /// On a 7v7 director's or trainer's sheet: he pushed him, or your
    /// staff flagged him off the sheet's tape (national recruiting lane
    /// NR6, `circuit.rs`).
    Sheet,
    /// Off an open combine: your staff found him on the results sheet and
    /// pulled his film, or a man of yours stopped for him there (national
    /// recruiting NR11, `scouting::combines`).
    Combine,
}

impl How {
    /// Someone brought him to you: a call, a sheet or a player's name from
    /// home, which your coordinator takes while Ground is locked.
    pub fn came_in(self) -> bool {
        matches!(self, How::Called | How::Moving | How::Player | How::Tree | How::Sheet)
    }

    pub fn key(self) -> &'static str {
        match self {
            How::List => "list",
            How::Called => "called",
            How::Moving => "moving",
            How::Told => "told",
            How::Tip => "tip",
            How::Reached => "reached",
            How::Rang => "rang",
            How::Camp => "camp",
            How::Satellite => "satellite",
            How::Tape => "tape",
            How::Paper => "paper",
            How::Player => "player",
            How::Seen => "seen",
            How::Tree => "tree",
            How::Sheet => "sheet",
            How::Combine => "combine",
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            How::List => "on his coach's list",
            How::Called => "a call with news",
            How::Moving => "a call from his junior college or prep coach",
            How::Told => "told when your staff called",
            How::Tip => "a tip with his tape",
            How::Reached => "he reached out to you",
            How::Rang => "he called you himself",
            How::Camp => "walked up at your camp",
            How::Satellite => "walked up at a satellite camp your staff worked",
            How::Tape => "popped off another kid's tape",
            How::Paper => "the paper",
            How::Player => "one of your players, from back home",
            How::Seen => "you saw him yourself",
            How::Tree => "a call from your coaching tree",
            How::Sheet => "a 7v7 or trainer's sheet",
            How::Combine => "tested at an open combine",
        }
    }
}

/// How the forty a lead's teller gave you was clocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Clock {
    /// A laser time on record (a camp, a combine): anyone can look it up.
    Laser,
    /// The laser at the teller's own camp, as he tells it.
    Gates,
    /// By hand: the forty his school lists for him.
    School,
    /// By hand: the teller's own watch.
    Watch,
}

impl Clock {
    pub fn by_hand(self) -> bool {
        matches!(self, Clock::School | Clock::Watch)
    }
}

/// A forty with how it was clocked, as a teller says it.
pub(crate) fn runs(f: f32, clock: Clock) -> String {
    if clock.by_hand() { format!("runs a {f:.2} by hand") } else { format!("ran a {f:.2} on the laser") }
}

/// One lead.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Lead {
    /// The kid, by player id.
    pub kid: u32,
    /// The day you heard (a Stranger's public answer comes a day or two on).
    pub since: Date,
    pub how: How,
    /// The person on your ground who told you.
    pub from: Option<Who>,
    /// The tipper's name when he isn't one of your ground's people (an
    /// alum, a youth coach).
    pub tipper: Option<String>,
    /// Your man who heard it (credited with the find).
    pub man: Option<u32>,
    /// Your standing with the teller then (0 Stranger to 3 Home).
    pub level: u8,
    /// What he said, in his own voice.
    pub said: String,
    /// The size and speed he gave (inches, seconds): his word, settled
    /// when your camp measures the kid.
    pub height: Option<f32>,
    pub forty: Option<f32>,
    /// How that forty was clocked (None on a lead from an older save).
    #[serde(default)]
    pub clock: Option<Clock>,
    /// His claim: 0 worth a look, 1 can play for you, 2 a sure thing.
    pub claim: Option<u8>,
    /// His claim is on what the kid will be, not what he is (the
    /// developer's loop, lane DL1, `projection.rs`): his read of the kid's
    /// ceiling claimed more than his film, and his words say why.
    #[serde(default)]
    pub projected: bool,
    /// The news about him that reached you, newest last (`news::News::key`).
    pub news: Vec<u64>,
    /// His word settled: held (the kid was what he said, or bloomed) or not.
    pub word: Option<bool>,
    /// You took him off your leads.
    pub dropped: bool,
    /// Why the lead is over and since when (sanity check Y1), None while
    /// it is open.
    #[serde(default)]
    pub closed: Option<Closed>,
    /// The last day someone told you about him again or you saw him
    /// yourself (the cold rule counts from it).
    #[serde(default)]
    pub again: Option<Date>,
}

impl Lead {
    /// On your leads now: not dropped and not closed.
    pub fn live(&self) -> bool {
        !self.dropped && self.closed.is_none()
    }
}

/// Why a lead is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    /// He committed to a school (yours or another): back if he decommits.
    Committed,
    /// He signed, with anyone.
    Signed,
    /// He left high school: his class is done, or he is in college, out
    /// of football or away.
    Left,
    /// The services gave him a fourth star: he is on every board (back if
    /// he loses it).
    Rated,
    /// You offered him: he is on your recruiting board.
    Offered,
    /// Nobody worked him for 60 days: your area man's why. Back on news.
    Cold,
}

impl End {
    pub fn key(self) -> &'static str {
        match self {
            End::Committed => "committed",
            End::Signed => "signed",
            End::Left => "left",
            End::Rated => "rated",
            End::Offered => "offered",
            End::Cold => "cold",
        }
    }
}

/// A closed lead: why, the day it happened (his commitment's, his
/// signing's), the day the lead closed, the school it names (his
/// commitment, his signing, his college) and, gone cold, the man who let it
/// go and his why.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Closed {
    pub why: End,
    pub on: Date,
    pub at: Date,
    pub to: Option<u32>,
    pub by: Option<u32>,
    pub said: String,
}

/// A teller's record with your staff: how many of his kids held up.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Record {
    pub who: Who,
    pub held: u8,
    pub of: u8,
}

/// Leads your seat keeps: past it the oldest dropped or closed lead goes,
/// never an open one.
pub const KEPT: usize = 3000;
/// Days a lead nobody works stays open (Cain 2026-12-01).
pub const COLD_DAYS: i32 = 60;
/// A coach gives his list once a month (build's pick).
pub const LIST_EVERY: i32 = 30;
/// The names on one list, at most.
pub const LIST_MAX: usize = 6;

/// The five blanks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Blank {
    Size,
    Speed,
    Tape,
    Live,
    Character,
}

impl Blank {
    pub const ALL: [Blank; 5] = [Blank::Size, Blank::Speed, Blank::Tape, Blank::Live, Blank::Character];

    pub fn key(self) -> &'static str {
        match self {
            Blank::Size => "size",
            Blank::Speed => "speed",
            Blank::Tape => "tape",
            Blank::Live => "live",
            Blank::Character => "character",
        }
    }

    pub fn from_key(k: &str) -> Option<Blank> {
        Blank::ALL.into_iter().find(|b| b.key() == k)
    }

    pub fn name(self) -> &'static str {
        match self {
            Blank::Size => "Measured size",
            Blank::Speed => "Timed speed",
            Blank::Tape => "Tape",
            Blank::Live => "A live look",
            Blank::Character => "Grades and character",
        }
    }

    /// The next step for this kid: what fills it, its time and the look you
    /// ask for, read against how long he is still in high school (screen
    /// gaps 12-22, gap 12). A kid who leaves school before your next June
    /// camp is measured at his school (its winter or spring testing) and
    /// can't be timed by your staff at all; a senior whose last season is
    /// over is seen at his school.
    pub fn step(self, w: &World, i: usize) -> Step {
        let college = w.people[i].stage == Stage::College;
        let (what, time) = self.fills();
        let plain = Step { what: what.to_string(), time, kind: Some(self.ask(college)) };
        if college {
            return plain;
        }
        let camp = camp_fits(w, i);
        match self {
            Blank::Size if !camp => Step {
                what: "See him at his school for its testing numbers".into(),
                time: "a school visit",
                kind: Some(Kind::Practice),
            },
            Blank::Speed if !camp => Step {
                what: "No camp of yours before he leaves school: only a showcase or his track times can time him now"
                    .into(),
                time: "",
                kind: None,
            },
            Blank::Live if last_season_over(w, i) => Step {
                what: "See him at his school before he signs".into(),
                time: "a school visit",
                kind: Some(Kind::Practice),
            },
            _ => plain,
        }
    }

    /// What fills it, and its time.
    pub fn fills(self) -> (&'static str, &'static str) {
        match self {
            Blank::Size => ("Measure him at your camp in June", "a camp day"),
            Blank::Speed => ("Laser-time him at your camp in June", "a camp day"),
            Blank::Tape => ("Watch his tape", "about 40 minutes of film"),
            Blank::Live => ("See him live at practice or a game", "one evaluation day"),
            Blank::Character => ("Call his coach, teachers and counselor", "15 minutes"),
        }
    }

    /// Whether a look fills it.
    fn by(self, l: &SeatLook) -> bool {
        let tested = matches!(l.date.parts().1, 1 | 2 | 4 | 5);
        match self {
            // His school measures him in its winter testing after the
            // season and again in the spring, and a coach at his school then
            // gets its numbers; your camp, a showcase and an open combine's
            // sheet measure him too.
            Blank::Size => {
                matches!(l.kind, Kind::Camp | Kind::Showcase | Kind::Sheet) || (tested && l.kind == Kind::Practice)
            }
            Blank::Speed => matches!(l.kind, Kind::Camp | Kind::Showcase | Kind::Sheet),
            Blank::Tape => {
                matches!(l.kind, Kind::HsFilm | Kind::Film | Kind::SideFilm | Kind::CollegeFilm | Kind::PortalFilm)
            }
            Blank::Live => matches!(l.kind, Kind::Practice | Kind::Game | Kind::Camp | Kind::Showcase),
            Blank::Character => matches!(l.kind, Kind::Call | Kind::Transcript | Kind::HomeVisit),
        }
    }

    /// The look you ask for to fill it.
    fn ask(self, college: bool) -> Kind {
        match self {
            Blank::Size | Blank::Speed => Kind::Camp,
            Blank::Tape if college => Kind::CollegeFilm,
            Blank::Tape => Kind::HsFilm,
            Blank::Live => Kind::Practice,
            Blank::Character => Kind::Call,
        }
    }
}

/// A blank's next step (`Blank::step`): what fills it, its time, and the
/// look you ask for (None: nothing your staff can do before he leaves
/// school).
#[derive(Clone, Debug)]
pub struct Step {
    pub what: String,
    pub time: &'static str,
    pub kind: Option<Kind>,
}

/// Your next June camp: the third Saturday of June, this year's until it
/// has passed.
pub fn next_camp(d: Date) -> Date {
    let this = Date::nth_weekday(d.year(), 6, crate::calendar::Weekday::Sat, 3);
    if d < this { this } else { Date::nth_weekday(d.year() + 1, 6, crate::calendar::Weekday::Sat, 3) }
}

/// Whether your next June camp comes before his senior year: a June camp
/// in his class's own year comes after his signing day (February) and,
/// for nearly every state, after his last school day.
pub fn camp_fits(w: &World, i: usize) -> bool {
    next_camp(w.today).year() < w.people[i].class_of
}

/// A senior whose last high school season is played: from 1 January of his
/// senior year until he leaves.
pub fn last_season_over(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) && p.class_of <= w.today.year()
}

/// One blank on a lead: who filled it and when.
#[derive(Clone, Debug)]
pub struct Filled {
    pub blank: Blank,
    pub filled: Option<(Date, u32)>,
    /// You asked for its look and it waits for its day.
    pub asked: bool,
}

/// The five blanks of a kid's file, each with the first look that filled it.
pub fn blanks(w: &World, id: u32) -> [Filled; 5] {
    let looks = w.scouting.dept.looks.get(&id);
    let i = crate::world::scouting::place(w, id);
    Blank::ALL.map(|b| {
        let filled = looks.and_then(|v| v.iter().filter(|l| b.by(l)).min_by_key(|l| l.date).map(|l| (l.date, l.who)));
        let kinds = match i {
            Some(i) => vec![b.step(w, i).kind],
            None => vec![Some(b.ask(false)), Some(b.ask(true))],
        };
        let asked = kinds.into_iter().flatten().any(|k| w.scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == k));
        Filled { blank: b, filled, asked }
    })
}

/// Your seat's program, when it is a college staff with ground.
pub(crate) fn seat(w: &World) -> Option<usize> {
    if w.ground.off || w.career.is_none() {
        return None;
    }
    match readers::seat_staff(w)? {
        readers::Staff::Program(p) => Some(p),
        _ => None,
    }
}

/// The lead on a kid, if you have one.
pub fn lead(w: &World, kid: u32) -> Option<&Lead> {
    let g = &w.ground;
    g.leads.binary_search_by_key(&kid, |l| l.kid).ok().map(|k| &g.leads[k])
}

/// Your leads that have reached you (today or before) and are open, newest
/// first.
pub fn open(w: &World) -> Vec<&Lead> {
    let d = w.today;
    let mut v: Vec<&Lead> = w.ground.leads.iter().filter(|l| l.since <= d && l.live()).collect();
    v.sort_by(|a, b| b.since.cmp(&a.since).then(a.kid.cmp(&b.kid)));
    v
}

/// Keeps a lead: a kid's first lead stays (who told you first counts),
/// later news joins it. False if he was a lead already.
pub(crate) fn add(w: &mut World, l: Lead) -> bool {
    let g = &mut w.ground;
    match g.leads.binary_search_by_key(&l.kid, |x| x.kid) {
        Ok(k) => {
            let x = &mut g.leads[k];
            let fresh = l.news.iter().any(|n| !x.news.contains(n));
            for n in l.news {
                if !x.news.contains(&n) {
                    x.news.push(n);
                }
            }
            if x.news.len() > 8 {
                x.news.remove(0);
            }
            // A dropped lead someone tells you about again is back.
            if x.dropped && l.how != How::Paper {
                x.dropped = false;
            }
            // A cold lead comes back on new news, or when someone tells you
            // about him again.
            if x.closed.as_ref().is_some_and(|c| c.why == End::Cold) && (fresh || l.how != How::Paper) {
                x.closed = None;
            }
            x.again = Some(x.again.map_or(l.since, |a| a.max(l.since)));
            false
        }
        Err(k) => {
            g.leads.insert(k, l);
            if g.leads.len() > KEPT {
                // The oldest dropped or closed lead goes; an open one never.
                let gone = g
                    .leads
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| !x.live())
                    .min_by_key(|(_, x)| x.closed.as_ref().map_or(x.since, |c| c.at))
                    .map(|(k, _)| k);
                if let Some(k) = gone {
                    g.leads.remove(k);
                }
            }
            true
        }
    }
}

/// A teller's record with your staff.
pub fn record(w: &World, who: Who) -> (u8, u8) {
    let g = &w.ground;
    g.records.binary_search_by(|r| r.who.cmp(&who)).ok().map_or((0, 0), |k| (g.records[k].held, g.records[k].of))
}

/// His record in words: "4 of his 6 kids held up".
pub fn record_words(w: &World, who: Who) -> String {
    match record(w, who) {
        (_, 0) => "no record with you yet".into(),
        (h, n) => format!("{h} of his {n} {} held up", if n == 1 { "kid" } else { "kids" }),
    }
}

/// Settles a lead's word once: the teller's record moves.
pub(crate) fn settle(w: &mut World, kid: u32, held: bool) -> Option<Who> {
    let g = &mut w.ground;
    let k = g.leads.binary_search_by_key(&kid, |l| l.kid).ok()?;
    if g.leads[k].word.is_some() {
        return None;
    }
    g.leads[k].word = Some(held);
    let who = g.leads[k].from?;
    match g.records.binary_search_by(|r| r.who.cmp(&who)) {
        Ok(i) => {
            let r = &mut g.records[i];
            r.of = r.of.saturating_add(1);
            r.held = r.held.saturating_add(held as u8);
        }
        Err(i) => g.records.insert(i, Record { who, held: held as u8, of: 1 }),
    }
    Some(who)
}

/// Each sorted class's film values (the coach's read is placed in his
/// kid's class) and ceilings (his read of what the kid will be, lane DL1),
/// worked out once a day.
#[derive(Clone, Debug, Default)]
pub(crate) struct Classes {
    pub(crate) day: Option<Date>,
    pub(crate) by: Vec<(i32, Vec<f64>)>,
    /// Each class's ceilings, sorted (`projection::ceiling`).
    pub(crate) ceil: Vec<(i32, Vec<f64>)>,
    /// Each school's recruits (people indexes), for his coach's list.
    pub(crate) kids: HashMap<usize, Vec<usize>>,
}

pub(crate) fn classes(w: &mut World) -> &Classes {
    let d = w.today;
    if w.ground.classes.day != Some(d) {
        let season = w.dates.season;
        let played = crate::world::recruiting::hs_played(w);
        let mut by: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, Vec::new())).collect();
        let mut ceil = by.clone();
        let mut kids: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, q) in w.people.iter().enumerate() {
            if matches!(q.stage, Stage::HighSchool | Stage::PrepSchool)
                && let Some(k) = by.iter().position(|x| x.0 == q.class_of)
            {
                by[k].1.push(crate::world::recruiting::film_raw(q, &played));
                ceil[k].1.push(super::projection::ceiling(q, &played));
                if news::recruit(q, season) {
                    kids.entry(q.hs).or_default().push(i);
                }
            }
        }
        for x in by.iter_mut().chain(ceil.iter_mut()) {
            x.1.sort_by(|a, b| a.same_cmp(b));
        }
        w.ground.classes = Classes { day: Some(d), by, ceil, kids };
    }
    &w.ground.classes
}

/// Where a read ranks in a class, 0-1: among its film (`by`) or its
/// ceilings (`ceil`).
pub(crate) fn percentile(by: &[(i32, Vec<f64>)], class_of: i32, read: f64) -> f64 {
    by.iter().find(|x| x.0 == class_of).map_or(0.0, |x| super::projection::rank_in(&x.1, read))
}

/// A person's eye (1-20) and straightness (1-20, how little he oversells),
/// from his makeup (lane G7), and how hard his agenda pushes his kids
/// (0-1, build's picks): a trainer pushes his paying clients hardest, a
/// family loves its son, a coach his kids, a 7v7 man his team's name, a
/// junior college or prep coach his movers, a counselor least.
fn teller(w: &World, who: Who) -> (f64, f64, f64) {
    use super::people::Agenda as A;
    let m = super::people::makeup(w, who);
    let push = match m.agenda {
        A::Clients => 0.8,
        A::Family => 0.9,
        A::HisKids => 0.6,
        A::MovingUp => 0.6,
        A::Exposure => 0.5,
        A::Leavers => 0.4,
        A::Graduates => 0.2,
        // Your player pushes his old teammates and his family, short of a
        // family's love for its own son (lane NR5, build's pick).
        A::Teammates => 0.7,
    };
    (m.eye as f64, m.straight as f64, push)
}

/// How far his word leans his way: his agenda, how little he holds back,
/// and how cool he is with you (as tips read it).
fn lean(w: &World, prog: usize, who: Who) -> f64 {
    let (_, straight, agenda) = teller(w, who);
    let warmth = (standing::staff(w, prog, who).0 / 100.0) as f64;
    (agenda * (1.0 - straight / 20.0) * (1.2 - warmth)).clamp(0.0, 1.0)
}

/// What he says a kid measures and runs, and how the forty was clocked:
/// his height the truth, shaded his way and blurred by his eye. The forty
/// is the one that is out on the kid (`Times::forty_out`: his laser time,
/// else the one his school lists by hand); a kid with none gets the
/// teller's own watch, fast as every hand time is, shaded and blurred.
pub(crate) fn numbers(w: &World, prog: usize, who: Who, i: usize, salt: u64) -> (f32, f32, Clock) {
    use crate::world::times::{HAND_FAST, Timed};
    let p = &w.people[i];
    let id = p.player.id as u64;
    let (eye, _, _) = teller(w, who);
    let lean = lean(w, prog, who);
    let blur = (21.0 - eye) / 20.0;
    let h = body_now(&p.player).height + 0.6 * lean + 0.5 * blur * crate::world::season::key_normal(salt ^ 1, id);
    if let Some(t) = w.times.forty_out(p.player.id) {
        let clock = if t.timed == Timed::Hand { Clock::School } else { Clock::Laser };
        return (h as f32, t.secs, clock);
    }
    let f = Drills::of(&p.player).expected().forty - HAND_FAST - 0.08 * lean
        + 0.05 * blur * crate::world::season::key_normal(salt ^ 2, id);
    (h as f32, f as f32, Clock::Watch)
}

/// His word on a kid on his list (lane DL1): what he claims, whether it's
/// a projection, and why.
#[derive(Clone, Debug)]
pub(crate) struct Said {
    pub(crate) claim: u8,
    pub(crate) projected: bool,
    /// His film alone wouldn't have put the kid on the list: raw today.
    pub(crate) raw: bool,
    pub(crate) why: Vec<Why>,
}

impl Said {
    fn plain(claim: u8) -> Said {
        Said { claim, projected: false, raw: false, why: Vec::new() }
    }
}

/// His claim on a kid from his two reads against your level's bar (as
/// tips, lane DL1): his film today and what the kid will be, each with his
/// eye's miss, the better one's claim, a level up when he leans. A
/// projection needs a true reason to give; None below the floor (he
/// doesn't call).
pub(crate) fn claim(w: &mut World, prog: usize, who: Who, i: usize, salt: u64) -> Option<Said> {
    use crate::world::folk::tips;
    let level = tips::rank(w.programs[prog].division);
    let (eye, _, _) = teller(w, who);
    let lean = lean(w, prog, who);
    let played = crate::world::recruiting::hs_played(w);
    let (value, ceiling, class_of, id) = {
        let p = &w.people[i];
        // A mover is read against the senior class he signs beside (lane
        // NR4).
        let class_of = super::movers::rank_class(w, p);
        (crate::world::recruiting::film_raw(p, &played), projection::ceiling(p, &played), class_of, p.player.id)
    };
    let sd = projection::miss(eye);
    let read = value + sd * crate::world::season::key_normal(salt, id as u64);
    let ahead =
        ceiling + sd * crate::world::season::key_normal(salt ^ projection::SALT, id as u64) + projection::PUSH * lean;
    let c = classes(w);
    let (film, will) = (percentile(&c.by, class_of, read), percentile(&c.ceil, class_of, ahead));
    let (mut cl, mut projected) = tips::two_way(film, will, false, level)?;
    let why = if projected { projection::why(w, i, eye, projection::teller_key(Some(who), 0)) } else { Vec::new() };
    if projected && why.is_empty() {
        // Nothing true to say for what he'll be: only his film counts.
        cl = tips::claim_at(film, false, level)?;
        projected = false;
    }
    if crate::world::folk::roll(w, salt ^ 0x0E5E, id as u64) < lean {
        cl = (cl + 1).min(2);
    }
    let raw = projected && tips::claim_at(film, false, level).is_none();
    Some(Said { claim: cl, projected, raw, why })
}

pub(super) fn class_word(w: &World, class_of: i32) -> &'static str {
    match class_of - w.dates.season {
        1 => "senior",
        2 => "junior",
        3 => "sophomore",
        _ => "freshman",
    }
}

/// The truth about a kid (GR19, Trusted): his work, his family, the
/// injury he plays through.
fn truth(w: &World, i: usize) -> Vec<String> {
    use crate::world::background::FamilyStructure as F;
    let p = &w.people[i];
    let mut v = Vec::new();
    let we = p.player.personality.work_ethic;
    v.push(
        if we >= 14.0 {
            "He's the first one in the weight room and the last one out."
        } else if we >= 9.0 {
            "He works when he's pushed."
        } else {
            "Honestly, he coasts. You'll have to stay on him."
        }
        .to_string(),
    );
    v.push(match p.family.structure {
        F::TwoParents => "Both his parents are at every game.".to_string(),
        F::SingleParent => "His mom's raising him on her own, and she'll make the call.".to_string(),
        F::Grandparents => "His grandmother raised him. Win her over.".to_string(),
        F::Foster => "He's been through foster homes. We're his family as much as anyone.".to_string(),
    });
    // Last fall: his high school's, or a mover's junior college or prep
    // season (lane NR4).
    let mover = super::movers::year_words(w, p).is_some();
    let missed = p
        .player
        .history
        .iter()
        .rev()
        .find(|r| mover || r.level == crate::player::Level::HS)
        .map_or(0, |r| r.games_missed);
    v.push(if missed >= 2 {
        format!("He missed {missed} games hurt last fall and played through worse than that.")
    } else {
        "He's never missed a game hurt.".to_string()
    });
    v
}

/// His words about a kid on his list: a projection says why in his own
/// voice before the claim (lane DL1).
pub(crate) fn list_words(
    w: &mut World,
    i: usize,
    said: &Said,
    (h, f, clock): (f32, f32, Clock),
    trusted: bool,
    coach: Who,
    salt: u64,
) -> String {
    let why = if said.projected {
        let who = projection::speaker(w, Some(coach), 0);
        let seed = salt ^ ((w.people[i].player.id as u64) << 24);
        format!("{} ", projection::words(w, i, &said.why, said.raw, &who, true, seed))
    } else {
        String::new()
    };
    let p = &w.people[i];
    let pos = p.player.position.name();
    let weight = body_now(&p.player).weight.round();
    let fast = if p.player.position.is_specialist() { String::new() } else { format!(", {}", runs(f, clock)) };
    let mut s = format!(
        "\"{}, a {} {pos}: {}, {weight}{fast}. {why}{}.",
        p.name,
        super::movers::year_words(w, p).unwrap_or_else(|| class_word(w, p.class_of)),
        height_text((h as f64 * 2.0).round() / 2.0),
        crate::world::folk::tips::CLAIMS[said.claim as usize]
    );
    if trusted {
        for t in truth(w, i) {
            s.push(' ');
            s.push_str(&t);
        }
    }
    s.push('"');
    s
}

/// The man of yours who works a kid: the area man for his state, else his
/// position coach.
pub(crate) fn man_for(w: &World, prog: usize, i: usize) -> Option<u32> {
    crate::world::scouting::dept::recruiter_for(w, prog, i)
        .or_else(|| crate::world::scouting::dept::evaluator_for(w, prog, i))
        .map(|c| c as u32)
}

/// His coach's list (GR19), when your man visits or calls his school:
/// once a month a school. A Stranger gets the public answer (the names
/// everyone has) a day or two later; Known gets his real list the same
/// day; Trusted the truth about each kid and his tape before you ask.
pub(crate) fn coach_list(w: &mut World, prog: usize, man: Option<u32>, hs: usize, d: Date) {
    let Some(coach) = people::head_coach_of(w, hs) else { return };
    let season = w.dates.season;
    let kids: Vec<usize> = classes(w)
        .kids
        .get(&hs)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|&i| w.people.get(i).is_some_and(|q| q.hs == hs && news::recruit(q, season)))
        .collect();
    let salt = super::key(&[0x115A, d.0 as u64, hs as u64]);
    list_of(w, prog, man, coach, kids, true, How::List, salt, d);
}

/// A coach's list of his kids (`kids`, people indexes) when your man visits
/// or calls: once a month a coach (`LIST_EVERY`), as `coach_list` says. A
/// raw kid (his film alone wouldn't list him) only when `raw_ok`: a junior
/// college or prep coach keeps his raw movers for the staffs he trusts
/// with them (lane NR4).
#[allow(clippy::too_many_arguments)]
pub(crate) fn list_of(
    w: &mut World,
    prog: usize,
    man: Option<u32>,
    coach: Who,
    kids: Vec<usize>,
    raw_ok: bool,
    how: How,
    salt: u64,
    d: Date,
) {
    if let Ok(k) = w.ground.lists.binary_search_by(|x| x.0.cmp(&coach)) {
        if w.ground.lists[k].1.days_to(d) < LIST_EVERY {
            return;
        }
        w.ground.lists[k].1 = d;
    } else {
        let k = w.ground.lists.binary_search_by(|x| x.0.cmp(&coach)).unwrap_err();
        w.ground.lists.insert(k, (coach, d));
    }
    let lv = standing::level(w, prog, coach);
    let mut picked: Vec<(usize, Said)> = Vec::new();
    if lv == Level::Stranger {
        // The names everyone has: three stars or an offer.
        for &i in &kids {
            let p = &w.people[i];
            if p.stars >= 3 || !p.cal.offers.is_empty() {
                picked.push((i, Said::plain(0)));
            }
        }
    } else {
        for &i in &kids {
            if let Some(s) = claim(w, prog, coach, i, salt)
                && (raw_ok || !s.raw)
            {
                picked.push((i, s));
            }
        }
    }
    picked.sort_by_key(|x| std::cmp::Reverse(x.1.claim));
    picked.truncate(LIST_MAX);
    let trusted = lv >= Level::Trusted;
    for (i, s) in picked {
        let id = w.people[i].player.id;
        if lead(w, id).is_some_and(|l| l.live()) {
            continue;
        }
        let (since, said, nums, claim, projected) = if lv == Level::Stranger {
            let later = d.add(1 + (super::unit(w.options.seed, &[0x115B, salt, id as u64]) < 0.5) as i32);
            let p = &w.people[i];
            (later, format!("\"{} is the one everybody's asking about.\"", p.name), None, None, false)
        } else {
            let nums = numbers(w, prog, coach, i, salt);
            (d, list_words(w, i, &s, nums, trusted, coach, salt), Some(nums), Some(s.claim), s.projected)
        };
        let man = man.or_else(|| man_for(w, prog, i));
        add(
            w,
            Lead {
                kid: id,
                since,
                how,
                from: Some(coach),
                tipper: None,
                man,
                level: lv as u8,
                said,
                height: nums.map(|x| x.0),
                forty: nums.map(|x| x.1),
                clock: nums.map(|x| x.2),
                claim,
                projected,
                news: Vec::new(),
                word: None,
                dropped: false,
                closed: None,
                again: None,
            },
        );
        if trusted {
            // The truth is a read of his character, and his tape comes
            // before you ask.
            let who = man.map_or(readers::PERSONNEL, |c| readers::COACH + c);
            let v = w.scouting.dept.looks.entry(id).or_default();
            if !v.iter().any(|l| l.kind == Kind::Call && l.date == d) {
                v.push(SeatLook { who, kind: Kind::Call, date: d });
            }
            if !w.scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == Kind::HsFilm) {
                w.scouting.dept.asks.push((id, Kind::HsFilm, d));
            }
        }
    }
}

/// A look by your staff (`scouting::dept::add`): a visit or call at his
/// school brings his coach's list, your camp brings walk-ups and measures
/// the kids his coach talked up, and a kid who pops off another kid's tape
/// is a lead.
pub(crate) fn on_look(w: &mut World, id: u32, code: u32, kind: Kind, d: Date) {
    let Some(prog) = seat(w) else { return };
    let Some(i) = crate::world::scouting::place(w, id) else { return };
    let man = (code >= readers::COACH).then(|| code - readers::COACH).filter(|&c| (c as usize) < w.coaches.len());
    // A kid moving up: the man who takes the visit or the call is his
    // junior college or prep school coach, and his list is his movers
    // (lane NR4).
    if super::movers::mover(w, &w.people[i]) {
        if matches!(kind, Kind::Practice | Kind::Game | Kind::Call)
            && let Some(coach) = super::movers::coach_of(w, i)
        {
            super::movers::list(w, prog, man, coach, d);
        }
        if w.people[i].stage != Stage::PrepSchool {
            return;
        }
    }
    if !matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool) {
        return;
    }
    let hs = w.people[i].hs;
    match kind {
        Kind::Practice | Kind::Game | Kind::Call if w.people[i].stage == Stage::HighSchool => {
            coach_list(w, prog, man, hs, d)
        }
        Kind::Camp | Kind::Showcase | Kind::Sheet => {
            let p = &w.people[i];
            let yours = p.cal.offers.contains(&prog);
            if kind == Kind::Camp && lead(w, id).is_none() && p.stars <= 2 && !yours {
                let b = body_now(&p.player);
                let said = format!(
                    "He walked up at your camp: {}, {} lb, and nobody had him.",
                    height_text(b.height.round()),
                    b.weight.round()
                );
                let man = man.or_else(|| man_for(w, prog, i));
                add(w, walk_up(id, d, How::Camp, man, said));
            }
            measured(w, i, d);
        }
        Kind::SideFilm if lead(w, id).is_none() => {
            let said = "He jumped off the film you were watching of another kid.".to_string();
            let man = man.or_else(|| man_for(w, prog, i));
            add(w, walk_up(id, d, How::Tape, man, said));
        }
        _ => {}
    }
}

/// A kid your own eye picked out in person (lane G5: a school's weight
/// room, your camp's stations): a lead you found yourself, unless he is
/// one already. True when it's new.
pub(crate) fn seen(w: &mut World, man: Option<u32>, id: u32, d: Date, said: String) -> bool {
    if lead(w, id).is_some_and(|l| l.live()) {
        return false;
    }
    add(w, walk_up(id, d, How::Seen, man, said))
}

/// Where a kid ranks in his class (0-1) when it is at or above your
/// level's floor (the tips' floor, `folk/tips.rs`): a kid worth noticing
/// in person. Two ways (lane DL1): his film among his class's film, or
/// what he'll be among his class's ceilings, the better. His real values,
/// not anyone's read: whether you notice him is your eye's roll.
pub(crate) fn worth(w: &mut World, prog: usize, i: usize) -> Option<f64> {
    let level = crate::world::folk::tips::rank(w.programs[prog].division);
    let played = crate::world::recruiting::hs_played(w);
    let (value, ceiling, class_of) = {
        let p = w.people.get(i)?;
        (crate::world::recruiting::film_raw(p, &played), projection::ceiling(p, &played), p.class_of)
    };
    let c = classes(w);
    let pct = percentile(&c.by, class_of, value).max(percentile(&c.ceil, class_of, ceiling));
    (pct >= crate::world::folk::tips::floor(false, level)).then_some(pct)
}

/// "senior", "junior"...
pub(crate) fn class_name(w: &World, class_of: i32) -> &'static str {
    class_word(w, class_of)
}

fn walk_up(kid: u32, d: Date, how: How, man: Option<u32>, said: String) -> Lead {
    Lead {
        kid,
        since: d,
        how,
        from: None,
        tipper: None,
        man,
        level: 0,
        said,
        height: None,
        forty: None,
        clock: None,
        claim: None,
        projected: false,
        news: Vec::new(),
        word: None,
        dropped: false,
        closed: None,
        again: None,
    }
}

/// He was measured and timed (a camp, a combine): the teller's word on
/// his size and speed settles if it was off (an inch, a tenth of a second).
/// A hand time is judged as the laser time it stands for, the school's
/// listing only against its own coach, and a time on record against nobody.
fn measured(w: &mut World, i: usize, d: Date) {
    let id = w.people[i].player.id;
    let Some(l) = lead(w, id) else { return };
    if l.word.is_some() || l.height.is_none() {
        return;
    }
    let said_h = l.height.unwrap_or(0.0) as f64;
    // What his word on the forty stands for on a laser, when it was his.
    use crate::world::times::{At, Timed, head_start};
    let said_f = l.forty.map(f64::from).and_then(|f| match l.clock {
        None | Some(Clock::Gates) => Some((f, f)),
        Some(Clock::Watch) => Some((f, f + head_start(Timed::Hand, At::Meet))),
        Some(Clock::School) if matches!(l.from, Some(Who::Coach(_))) => {
            Some((f, f + head_start(Timed::Hand, At::School)))
        }
        _ => None,
    });
    let p = &w.people[i];
    let b = body_now(&p.player);
    let ran = w
        .times
        .of(id)
        .iter()
        .rev()
        .find(|t| t.event == crate::world::times::Event::Forty && t.timed == crate::world::times::Timed::Laser)
        .map_or_else(|| Drills::of(&p.player).expected().forty, |t| t.secs as f64);
    let short = said_h - b.height > 1.0;
    let slow = said_f.is_some_and(|f| ran - f.1 > 0.10) && !p.player.position.is_specialist();
    if !short && !slow {
        return;
    }
    let name = p.name.clone();
    let Some(who) = settle(w, id, false) else { return };
    let teller = people::name(w, who);
    // Where he was measured: another school's camp your staff worked and a
    // combine's sheet aren't your camp.
    let at = match w.times.of(id).iter().rev().find(|t| t.date == d).map(|t| t.at) {
        Some(At::Regional | At::National) => crate::world::combines::event_name(w, id, d),
        Some(At::Camp(j)) if standing::seat_program(w) != Some(j as usize) => {
            format!("{}'s camp", w.program_name(j as usize))
        }
        _ => "your camp".to_string(),
    };
    let what = if short {
        format!("{} at {at}, not the {} {teller} said", height_text(b.height.round()), height_text(said_h.round()))
    } else {
        let (f, laser) = said_f.unwrap_or_default();
        if laser > f {
            format!(
                "a {ran:.2} on the laser at {at}: the {f:.2} by hand {teller} gave you should be about a {laser:.2}"
            )
        } else {
            format!("a {ran:.2} at {at}, not the {f:.2} {teller} said")
        }
    };
    let body = vec![format!("{name} measured {what}."), format!("{teller}'s word with you: {}.", record_words(w, who))];
    standing::post_memo(w, who, d, format!("{name} was oversold"), body, 1);
}

/// Who a tip's sender is on your ground: a coach at a school, a trainer or
/// a 7v7 man, else a tipper by name. None for a sender Ground keeps no
/// lead from (an agent, an athletic director).
pub(crate) fn tip_teller(
    w: &World,
    sender: (usize, Option<crate::world::folk::network::Other>),
) -> Option<(Option<Who>, Option<String>)> {
    use crate::world::folk::network::Other;
    Some(match sender.1 {
        None if people::coach_school(w, sender.0).is_some() => (Some(Who::Coach(sender.0 as u32)), None),
        None => (None, w.coaches.get(sender.0).map(|c| c.name.clone())),
        Some(Other::Former(f)) => match w.formers.get(f).map(|x| x.life) {
            Some(crate::world::former::Life::Trainer) => (Some(Who::Trainer(f)), None),
            Some(crate::world::former::Life::Camp) => (Some(Who::SevenOnSeven(f)), None),
            _ => (None, w.formers.get(f).map(|x| x.name.clone())),
        },
        Some(_) => return None,
    })
}

/// A tip with tape (`folk/tips.rs`): a lead from the person who sent it.
/// `projected` when his claim is on what the kid will be (lane DL1).
pub(crate) fn from_tip(
    w: &mut World,
    sender: (usize, Option<crate::world::folk::network::Other>),
    id: u32,
    c: u8,
    projected: bool,
    text: &str,
    nums: Option<(f64, f64)>,
) {
    let Some(prog) = seat(w) else { return };
    let Some(i) = crate::world::scouting::place(w, id) else { return };
    if !matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool) {
        return;
    }
    let Some((from, tipper)) = tip_teller(w, sender) else { return };
    let level = from.map_or(0, |who| standing::level(w, prog, who) as u8);
    let man = man_for(w, prog, i);
    add(
        w,
        Lead {
            kid: id,
            since: w.today,
            how: How::Tip,
            from,
            tipper,
            man,
            level,
            said: text.to_string(),
            height: nums.map(|x| x.1 as f32),
            forty: nums.map(|x| x.0 as f32),
            // Only a camp man's tip carries numbers: his own laser.
            clock: nums.map(|_| Clock::Gates),
            claim: Some(c),
            projected,
            news: Vec::new(),
            word: None,
            dropped: false,
            closed: None,
            again: None,
        },
    );
}

/// News that reached you (`news::deliver`): a new lead when the public
/// doesn't rate him yet, else it joins his lead. A Home or Trusted coach
/// with a kid you didn't have calls you himself, at his hour.
pub(crate) fn from_news(w: &mut World, prog: usize, n: &News) {
    let Some(i) = crate::world::scouting::place(w, n.kid) else { return };
    if !matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool) {
        return;
    }
    let (how, from) = match n.source {
        _ if n.you.why == news::Why::There => (How::Camp, None),
        Some(s) if n.place > 0 && n.you.level >= Level::Trusted as u8 => (How::Called, Some(s)),
        Some(s) if n.place > 0 => (How::Told, Some(s)),
        _ => (How::Paper, None),
    };
    let said = match how {
        How::Called if n.you.level >= Level::Home as u8 => format!("\"{} Wanted you to hear it first.\"", n.line),
        How::Called => format!("\"{} Thought you'd want to know.\"", n.line),
        How::Told => format!("\"{}\"", n.line),
        _ => n.line.clone(),
    };
    // Only news that names a prospect makes a new lead, and only while the
    // public doesn't rate him yet: two stars or fewer from the paper, three
    // from a person.
    let had = lead(w, n.kid).is_some();
    let stars = w.people[i].stars;
    // An offer makes a lead only from your own level or above: a kid a
    // lower program wants is no news to your board (build's pick).
    let below = match n.what {
        news::What::Offer(j) => {
            let r = crate::world::folk::tips::rank;
            r(w.programs[j as usize].division) < r(w.programs[prog].division)
        }
        _ => false,
    };
    let names = !below && !matches!(n.what, news::What::NewCoach | news::What::Qualified);
    if !had && (!names || stars > if how == How::Paper { 2 } else { 3 }) {
        return;
    }
    let man = man_for(w, prog, i);
    let new = add(
        w,
        Lead {
            kid: n.kid,
            since: n.you.day,
            how,
            from,
            tipper: None,
            man,
            level: n.you.level,
            said: said.clone(),
            height: None,
            forty: None,
            clock: None,
            claim: None,
            projected: false,
            news: vec![n.key],
            word: None,
            dropped: false,
            closed: None,
            again: None,
        },
    );
    // Only a man who calls you home rings you (build's pick); the rest
    // land on the board quietly.
    if new
        && how == How::Called
        && n.you.level >= Level::Home as u8
        && let Some(who) = from
    {
        // While Ground is locked he gets your coordinator (lane SS3).
        if super::staff_only(w, n.you.day) {
            let what = standing::called_words(w, who);
            standing::took(w, prog, n.you.day, what, Some(&said), &[n.kid], "");
            return;
        }
        let words = format!("{said} {}", news::order_words(w, n));
        standing::post_call_about(w, who, n.you.day, n.kid, words);
    }
}

/// Fills a blank (rule 1: it costs its time and always fills it): asks for
/// the look that fills it, which waits for its day (a camp in June, an
/// evaluation day, your staff's film within the week, a call within three
/// days).
pub fn fill(w: &mut World, id: u32, b: Blank) -> Result<String, String> {
    seat(w).ok_or("Ground works for a college staff.")?;
    let i = crate::world::scouting::place(w, id).ok_or("No such player.")?;
    if blanks(w, id).iter().any(|f| f.blank == b && f.filled.is_some()) {
        return Err(format!("{} is filled already.", b.name()));
    }
    let step = b.step(w, i);
    let Some(kind) = step.kind else { return Err(format!("{}.", step.what)) };
    if w.scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == kind) {
        return Err("You asked for it already: it waits for its day.".into());
    }
    let d = w.today;
    w.scouting.dept.asks.push((id, kind, d));
    // Working a cold lead brings it back.
    if let Ok(k) = w.ground.leads.binary_search_by_key(&id, |l| l.kid)
        && w.ground.leads[k].closed.as_ref().is_some_and(|c| c.why == End::Cold)
    {
        w.ground.leads[k].closed = None;
    }
    let (what, time) = (step.what, step.time);
    let when = match kind {
        Kind::Camp => format!("He's invited to your camp in June {}.", next_camp(d).year()),
        Kind::Practice => "His position coach goes on your next day on the road there.".into(),
        Kind::HsFilm | Kind::CollegeFilm => "Your staff will watch it within the week.".into(),
        _ => "The calls go out within three days.".into(),
    };
    Ok(format!("{what} ({time}). {when}"))
}

/// Takes a kid off your leads (he can come back if someone tells you again).
pub fn drop(w: &mut World, id: u32) -> Result<String, String> {
    let k = w.ground.leads.binary_search_by_key(&id, |l| l.kid).map_err(|_| "He isn't one of your leads.")?;
    w.ground.leads[k].dropped = true;
    Ok("Off your leads.".into())
}

/// Who else knows about him (the lead card): the programs that heard his
/// news before you, and the programs that offered him.
pub fn who_else(w: &World, kid: u32) -> Vec<(usize, String)> {
    let mut v: Vec<(usize, String)> = Vec::new();
    let you = seat(w);
    for n in w.ground.news.iter().filter(|n| n.kid == kid) {
        for h in &n.order {
            let p = h.prog as usize;
            if Some(p) != you && h.day <= n.you.day && !v.iter().any(|x| x.0 == p) {
                v.push((p, format!("heard {} on {}", n.what.words(), h.day.weekday().name())));
            }
        }
    }
    if let Some(i) = crate::world::scouting::place(w, kid) {
        for &j in &w.people[i].cal.offers {
            if Some(j) == you {
                continue;
            }
            match v.iter_mut().find(|x| x.0 == j) {
                Some(x) => x.1.push_str(", offered"),
                None => v.push((j, "offered".into())),
            }
        }
    }
    v
}

/// The news about a kid your seat keeps, oldest first.
pub fn news_of(w: &World, kid: u32) -> Vec<&News> {
    let mut v: Vec<&News> = w.ground.news.iter().filter(|n| n.kid == kid && n.delivered).collect();
    v.sort_by_key(|n| n.date);
    v
}

/// Your board's ground part (`scouting::dept::watch`): your leads, and
/// your staff's level with each recruit's coach in place of footprint.
pub(crate) struct Board {
    leads: HashMap<u32, f64>,
    levels: news::Levels,
}

impl Board {
    /// None when Ground doesn't drive the board (no college seat, or the
    /// test switch is off): the built board stays.
    pub(crate) fn of(w: &World, prog: usize) -> Option<Board> {
        if seat(w) != Some(prog) {
            return None;
        }
        let d = w.today;
        let leads = w
            .ground
            .leads
            .iter()
            .filter(|l| l.live() && l.since <= d)
            .map(|l| {
                let filled = blanks(w, l.kid).iter().filter(|f| f.filled.is_some()).count() as f64;
                (l.kid, 4.0 + 2.0 * l.claim.unwrap_or(0) as f64 + filled)
            })
            .collect();
        Some(Board { leads, levels: news::Levels::new(prog) })
    }

    /// A lead's weight on the board, 0 if he isn't one.
    pub(crate) fn lead(&self, id: u32) -> f64 {
        self.leads.get(&id).copied().unwrap_or(0.0)
    }

    /// How near he is in your ground: your level with his coach, 0-1.
    pub(crate) fn near(&mut self, w: &World, hs: usize) -> f64 {
        [0.0, 0.4, 0.7, 1.0][self.levels.school(w, hs) as usize]
    }
}

/// Each day for your seat: the news reaching you, Monday's look at what
/// happened to the kids you follow, the leads that ended or went cold, the
/// names your players from away bring back (lane NR5), your finds, and the
/// tellers' words that settled (lane DL1).
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(prog) = seat(w) else { return };
    if d.weekday() == crate::calendar::Weekday::Mon {
        news::week(w, prog, d);
    }
    news::deliver(w, prog, d);
    ends(w, prog, d);
    super::from_away::day(w, prog, d);
    super::finds::day(w, prog, d);
    projection::settle(w, prog, d);
    super::window::day(w, prog, d);
}

/// What ended a kid's lead today, if anything did: he signed, left high
/// school, committed, has a fourth star, or you offered him.
pub(crate) fn end_of(w: &World, prog: usize, p: &crate::world::Person, d: Date) -> Option<Closed> {
    let close = |why, on, to: Option<usize>| {
        Some(Closed { why, on, at: d, to: to.map(|t| t as u32), by: None, said: String::new() })
    };
    if let Some(s) = &p.cal.signed {
        return close(End::Signed, s.date, Some(s.program));
    }
    // A kid moving up from a junior college or a prep year is still a
    // recruit (lane NR4).
    let hs = p.stage == Stage::HighSchool && p.class_of > w.dates.season;
    if !hs && !super::movers::mover(w, p) {
        return close(End::Left, d, p.college);
    }
    if let Some((j, on, _)) = p.cal.commit {
        return close(End::Committed, on, Some(j));
    }
    if p.stars >= 4 {
        return close(End::Rated, d, None);
    }
    let early = p.cal.early_offers.iter().find(|o| o.0 == prog).map(|o| o.1);
    if early.is_some() || p.cal.offers.contains(&prog) {
        return close(End::Offered, early.unwrap_or(d), Some(prog));
    }
    None
}

/// The leads that ended, came back or went cold today (sanity check Y1).
/// An end that lifts (a decommitment, a fourth star lost) opens the lead
/// again; a cold lead waits for news or for you to work him.
fn ends(w: &mut World, prog: usize, d: Date) {
    if w.ground.leads.is_empty() {
        return;
    }
    // The day each piece of news reached you, and the kids whose look you
    // asked for and wait on.
    let heard: HashMap<u64, Date> =
        w.ground.news.iter().filter(|n| n.delivered).map(|n| (n.key, n.you.day.min(d))).collect();
    let asked: HashSet<u32> = w.scouting.dept.asks.iter().map(|a| a.0).collect();
    // A call your coordinator took while Ground was locked waits on your map
    // for you, so its clock starts the day Ground opens (lane SS3).
    let opens = super::first_winter(w);
    let mut cold = Vec::new();
    for k in 0..w.ground.leads.len() {
        let l = &w.ground.leads[k];
        if l.dropped || l.since > d {
            continue;
        }
        let Some(i) = crate::world::scouting::place(w, l.kid) else { continue };
        let end = end_of(w, prog, &w.people[i], d);
        let now = l.closed.as_ref().map(|c| c.why);
        match (now, end) {
            (_, Some(e)) if now != Some(e.why) => w.ground.leads[k].closed = Some(e),
            (Some(End::Committed | End::Rated), None) => w.ground.leads[k].closed = None,
            (None, None) => {
                if asked.contains(&l.kid) {
                    continue;
                }
                let looked = w.scouting.dept.looks.get(&l.kid).and_then(|v| v.iter().map(|x| x.date).max());
                let news = l.news.iter().filter_map(|n| heard.get(n).copied()).max();
                let last = [Some(l.since), l.again, looked, news].into_iter().flatten().max().unwrap_or(l.since);
                let last = match opens {
                    Some(o) if l.how.came_in() && l.since < o => last.max(o),
                    _ => last,
                };
                if last.days_to(d) > COLD_DAYS {
                    cold.push(k);
                }
            }
            _ => {}
        }
    }
    for k in cold {
        let (by, said) = cold_words(w, prog, k);
        w.ground.leads[k].closed = Some(Closed { why: End::Cold, on: d, at: d, to: None, by, said });
    }
}

/// Your area man's why when a lead goes cold: what your staff knows of him,
/// in his words. Watched tape is read by his own eye against your level's
/// bar (the tips' bar, `folk/tips.rs`).
fn cold_words(w: &mut World, prog: usize, k: usize) -> (Option<u32>, String) {
    let l = &w.ground.leads[k];
    let (kid, claim, word, heard_by) = (l.kid, l.claim, l.word, l.man);
    let Some(i) = crate::world::scouting::place(w, kid) else { return (heard_by, String::new()) };
    let by = man_for(w, prog, i).or(heard_by);
    let tape = blanks(w, kid).iter().any(|f| f.blank == Blank::Tape && f.filled.is_some());
    let said = if word == Some(false) {
        "He didn't measure up to what we were told, and nothing new has come in on him since."
    } else if tape {
        let level = crate::world::folk::tips::rank(w.programs[prog].division);
        let eye = by.and_then(|c| w.coaches.get(c as usize)).map_or(10.0, |c| c.ability.evaluation);
        let played = crate::world::recruiting::hs_played(w);
        let (value, class_of) = {
            let p = &w.people[i];
            (crate::world::recruiting::film_raw(p, &played), p.class_of)
        };
        let sd = projection::miss(eye);
        let read = value + sd * crate::world::season::key_normal(super::key(&[0xC01D, prog as u64]), kid as u64);
        let young = class_of - w.dates.season >= 2;
        if percentile(&classes(w).by, class_of, read) < crate::world::folk::tips::bar(false, level) {
            if young { "Watched his tape: not our level yet." } else { "Watched his tape: not our level." }
        } else {
            "Good tape, but nobody's taken the next step in two months. He's in his file if you want him."
        }
    } else if claim.is_some_and(|c| c >= 1) {
        "His coach says he can play for us, and nobody's gotten to his tape in two months."
    } else {
        "Nobody's gotten to his tape, and nothing new has come in on him in two months."
    };
    (by, said.to_string())
}
