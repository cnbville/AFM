//! Live talks with people who think, the core (lane MT0 of
//! `docs/design/talk-understanding.md`, sections 4, 6, 7 and 8).
//!
//! The man across the table is played by one AI call a line that hears your
//! line, thinks as him, decides and speaks (the game's side of that call is
//! `afm-game`'s `live_talk::mind`). This file is the world's side: what he
//! may decide here (`Move`, `Frame`), what he returns (`Record`), the check
//! before anything shows as done (`check`), and the book that keeps it once
//! (`Minds`, `book`): his line's turn, his private note, his decision with
//! any wait and the day it wakes, the coach's word on his own quoted words,
//! and his word.
//!
//! Nothing here decides for him. The checks are about facts and means: is
//! the move his to make here, are the dates real, does a wait run past the
//! window without his knowing it, are the coach's quoted words really the
//! coach's. A surprising choice that passes stands.
//!
//! No lane reads the book yet: MT2 (your players) and MT1 (donors) wire it
//! to the portal's day, the promise ledger and the capital books. Sizes are
//! proposed, not confirmed.

use super::Them;
use crate::calendar::Date;

/// A move the world can carry out for a man (6.3). A move is added only
/// when the world must do something new, never to recognise a phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Move {
    /// Your player: stays here through this window.
    Stay,
    /// Your player: goes (the portal, by its real process).
    Go,
    /// Your player: waits to see something he names, until a day.
    Wait,
    /// Your player: asks something of you before he decides.
    Ask,
    /// A donor: gives now.
    Give,
    /// A donor: gives each year.
    GiveYearly,
    /// A donor: pledges to a room in the drive.
    Pledge,
    /// A donor: holds off until something he names, until a day.
    HoldOff,
    /// A donor or your boss: says no to what you asked, where the world
    /// must act on the no (a donor's refused ask, a boss's refused ask).
    Refuse,
    /// Your boss: takes your aim as a goal you'll be judged on.
    TakeGoal,
    /// Your boss: sets a goal of his own.
    SetGoal,
    /// Your boss: grants what you asked.
    Grant,
    /// Your player headed for the draft: plays in the bowl.
    PlayBowl,
    /// Your player headed for the draft: sits the bowl out.
    SkipBowl,
}

impl Move {
    pub const ALL: [Move; 14] = [
        Move::Stay,
        Move::Go,
        Move::Wait,
        Move::Ask,
        Move::Give,
        Move::GiveYearly,
        Move::Pledge,
        Move::HoldOff,
        Move::Refuse,
        Move::TakeGoal,
        Move::SetGoal,
        Move::Grant,
        Move::PlayBowl,
        Move::SkipBowl,
    ];

    /// The word the mind returns for it.
    pub fn key(self) -> &'static str {
        match self {
            Move::Stay => "stay",
            Move::Go => "go",
            Move::Wait => "wait",
            Move::Ask => "ask",
            Move::Give => "give",
            Move::GiveYearly => "give_yearly",
            Move::Pledge => "pledge",
            Move::HoldOff => "hold_off",
            Move::Refuse => "refuse",
            Move::TakeGoal => "take_goal",
            Move::SetGoal => "set_goal",
            Move::Grant => "grant",
            Move::PlayBowl => "play_bowl",
            Move::SkipBowl => "skip_bowl",
        }
    }

    pub fn parse(s: &str) -> Option<Move> {
        let s = s.trim().to_lowercase().replace([' ', '-'], "_");
        Move::ALL.into_iter().find(|m| m.key() == s)
    }

    /// What it means, for the "what you can do" part of his picture.
    pub fn words(self) -> &'static str {
        match self {
            Move::Stay => "you decide to stay through this window",
            Move::Go => "you decide to leave (the portal, while its window is open)",
            Move::Wait => "you decide to wait: name what you are waiting to see and the last day you can wait",
            Move::Ask => "you ask something of the coach before you decide",
            Move::Give => "you give money now, into the collective: each part goes in money, its amount in dollars",
            Move::GiveYearly => {
                "you give money into the collective each year: each part goes in money, a year's amount in dollars and its years"
            }
            Move::Pledge => {
                "you pledge money to a room in the drive: it goes in money, the whole amount in dollars and the room"
            }
            Move::HoldOff => "you hold off: name what you are waiting to see and the last day you can wait",
            Move::Refuse => "you say no to what he asked of you",
            Move::TakeGoal => "you take his aim as a goal he will be judged on",
            Move::SetGoal => "you set a goal of your own for him",
            Move::Grant => "you grant what he asked",
            Move::PlayBowl => "you decide to play in the game with your team",
            Move::SkipBowl => "you decide to sit the game out",
        }
    }

    /// A donor's money: the decision carries its parts (lane MT1).
    pub fn gives(self) -> bool {
        matches!(self, Move::Give | Move::GiveYearly | Move::Pledge)
    }

    /// A wait: it names what he waits to see and wakes once.
    pub fn waits(self) -> bool {
        matches!(self, Move::Wait | Move::HoldOff)
    }

    /// A move he acts on, so a word he took it on can't be taken back
    /// without going back on it (section 7, point 3).
    pub fn acts(self) -> bool {
        matches!(self, Move::Stay | Move::PlayBowl | Move::Give | Move::GiveYearly | Move::Pledge | Move::TakeGoal)
    }
}

/// Your player's moves (6.3).
pub const PLAYER_MOVES: [Move; 4] = [Move::Stay, Move::Go, Move::Wait, Move::Ask];
/// The moves of your player who thinks of sitting out the bowl.
pub const BOWL_MOVES: [Move; 3] = [Move::PlayBowl, Move::SkipBowl, Move::Ask];
/// A donor's moves (6.3; MT1 builds what the world does with them).
pub const DONOR_MOVES: [Move; 5] = [Move::Give, Move::GiveYearly, Move::Pledge, Move::HoldOff, Move::Refuse];
/// Your boss's moves (6.3; MT3).
pub const BOSS_MOVES: [Move; 4] = [Move::TakeGoal, Move::SetGoal, Move::Grant, Move::Refuse];

/// A day on his calendar that he knows (section 5): given as a date, never
/// as a duration (the MT0 measure: a man told "in nine days" set his wait
/// past the window).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Event {
    /// The key the mind names it by.
    pub key: String,
    /// What it is, in words.
    pub what: String,
    pub day: Date,
}

/// The window a decision is for: the portal's, a drive's close, a review.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Window {
    pub key: String,
    pub what: String,
    pub opens: Date,
    pub closes: Date,
}

impl Window {
    /// Its days, for the dates he knows.
    pub fn dates(&self) -> String {
        if self.key.starts_with(crate::world::bowl_talk::WINDOW) {
            return format!("{}. You give your answer by {}.", self.what, spoken(self.closes));
        }
        format!("{} opens {} and closes {}.", self.what, spoken(self.opens), spoken(self.closes))
    }
}

/// A donor's means and what his money can go to (lane MT1, section 9):
/// what the checks read his money parts against.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Means {
    /// The donor in the capital store.
    pub donor: u32,
    /// The program his money would go to.
    pub program: u32,
    /// What he has left to give here, in dollars (`book::left`).
    pub left: f64,
    /// The collective takes money (the NIL era).
    pub collective: bool,
    /// The rooms of the drive asking for gifts now, by their CP17 index;
    /// empty when no drive is asking.
    pub rooms: Vec<(u8, String)>,
    /// The recruits his money can wait on: this class's that the program
    /// is after, by player id and name.
    pub recruits: Vec<(u32, String)>,
    /// The day a condition on a recruit signing is judged by.
    pub by: Date,
    /// Dollar figures he knows (his past gifts, what he has left, the
    /// drive's goal): a figure in his line may be one of these.
    pub known: Vec<f64>,
}

/// What the game knows of this talk, to check his record by.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub with: Them,
    pub today: Date,
    /// The moves the world can carry out for him in this talk.
    pub moves: Vec<Move>,
    /// The days he knows.
    pub events: Vec<Event>,
    /// The window his decision is for, when one rides on the talk.
    pub window: Option<Window>,
    /// The names he may speak of: the people in his picture.
    pub names: Vec<String>,
    /// The coach's own lines in this talk, oldest first (a promise is born
    /// only from these words).
    pub coach_lines: Vec<String>,
    /// A donor's means (lane MT1); None for anyone else.
    pub means: Option<Means>,
    /// What he makes a year from the coach's program, where he could play
    /// for less (`negotiate::pay_cut::cuttable`): his own figures on it are
    /// his to name.
    pub pay: Option<f64>,
    /// How much he works on his own is his to change in this talk: your
    /// player in an open career (`training::hours`).
    pub own_work: bool,
}

impl Frame {
    /// Something time-bound rides on the talk: a window, or a day he must
    /// act by (the MT0 measure puts these talks on Sonnet).
    pub fn has_deadline(&self) -> bool {
        self.window.is_some() || !self.events.is_empty()
    }

    fn event(&self, key: &str) -> Option<&Event> {
        let k = key.trim().to_lowercase();
        self.events.iter().find(|e| e.key.to_lowercase() == k)
    }
}

/// A way something moved (6.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Dir {
    Lower,
    #[default]
    Same,
    Higher,
}

/// How far (6.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum By {
    #[default]
    None,
    Little,
    Clearly,
    Lot,
}

/// Where he stands with you now against when the talk began (6.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Standing {
    pub trust: Dir,
    pub trust_by: By,
    pub mood: Dir,
    pub mood_by: By,
}

/// How the coach came across in his latest line (6.8), kept for his
/// reputation. A record, never a score on the man's reaction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CameAcross {
    /// 0 calm, 1 firm, 2 heated.
    pub heat: u8,
    pub rough: bool,
    /// Aimed at him, not at the work.
    pub at_him: bool,
    /// 0 none, 1 some, 2 clear.
    pub care: u8,
    /// 0 told, 1 asked, 2 both.
    pub style: u8,
}

/// A wait as the mind said it (6.3): what he waits to see, the event, the
/// last day, and whether he knows it passes on the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitFor {
    pub to_see: String,
    pub event: Option<String>,
    /// As he wrote it ("2027-02-22").
    pub last_day: Option<String>,
    pub passes_window: bool,
}

/// One part of a donor's money as the mind said it (lane MT1, section 9):
/// how much, how, for how many years, to which room, and the recruit it
/// waits on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoneySaid {
    pub amount: f64,
    /// "now", "yearly" or "pledge".
    pub way: String,
    pub years: u8,
    pub room: Option<String>,
    pub recruit: Option<String>,
}

/// His decision as the mind said it (6.3).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decided {
    /// The move's word as he wrote it.
    pub mv: String,
    pub terms: String,
    pub reason: String,
    pub wait: Option<WaitFor>,
    /// A donor's money, part by part (lane MT1): empty for anyone else.
    pub money: Vec<MoneySaid>,
}

/// The coach's word as he quotes it (6.4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoachWord {
    pub quote: String,
    pub terms: String,
    /// What the coach's own words make it depend on (lane MT2): one of
    /// `CONDITIONS`, read by the mind from the words, in place of the old
    /// keyword list; "unclear" when the words set one that can't be told.
    pub condition: String,
    /// A donor's: the recruit whose signing the coach's word is about
    /// (lane MT1), by name as he heard it.
    pub recruit: Option<String>,
}

/// The conditions a coach's word can rest on (lane MT2): the promise
/// ledger's (`promise::Cond`) by their keys, "none" and "unclear".
pub const CONDITIONS: [&str; 9] =
    ["none", "practice", "work", "grades", "body", "health", "conduct", "stat", "unclear"];

/// A player's yes or no to playing another position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpotAnswer {
    pub to: crate::positions::Position,
    pub yes: bool,
}

/// What his mind returns each turn (section 6). Every part but the line is
/// empty unless it happened.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub line: String,
    pub note: String,
    pub decision: Option<Decided>,
    pub coach_word: Option<CoachWord>,
    /// The coach's own words in his latest line saying he is doing
    /// something about him himself (walk-on gap W1, 2026-12-19): the game
    /// reads them for its own actions (a scholarship, a project, a move)
    /// and holds each for the coach's confirm. Quoted, or none.
    pub coach_does: Option<String>,
    /// The coach's own words in his latest line telling this player what he
    /// means to do with him or for him, as his plan and short of his word,
    /// or that a plan he told him has changed (Cain 2026-12-22): the ear
    /// reads them onto the plans he counts on (`folk::plans`). Quoted, or
    /// none.
    pub coach_plan: Option<String>,
    /// He made up his mind to do more on his own from here (film at night,
    /// work after practice), or less (false). Only your player in an open
    /// career has it on his record (`Frame::own_work`).
    pub own_work: Option<bool>,
    /// His answer to playing another position, when his line gives one: his
    /// yes is his as much as yours, so making the move goes back on nothing
    /// (`talks::agreed_to_move`). None when he hasn't said yes or no.
    pub new_position: Option<SpotAnswer>,
    pub my_word: Option<String>,
    /// What he gave you his word to work on himself, in a few words ("your
    /// upper body"): it starts real sessions (`training::word`). Only your
    /// players have it on their record.
    pub work_word: Option<String>,
    /// The pay a year he agreed to in place of what the program pays him
    /// now: yours to confirm (`negotiate::pay_cut::set_college`).
    pub less_pay: Option<f64>,
    pub claims: Vec<String>,
    pub standing: Standing,
    pub motive: Option<String>,
    pub came_across: CameAcross,
}

/// What a check found (section 4, step 3).
#[derive(Clone, Debug, PartialEq)]
pub enum Conflict {
    /// A move the world can't carry out for him in this talk.
    NotAMove(String),
    /// A wait with nothing to wait for, or no day it ends.
    NoWait,
    /// A day that isn't a date.
    BadDate(String),
    /// A day already gone.
    PastDate(Date),
    /// An event he wasn't given.
    UnknownEvent(String),
    /// His wait runs past the window and he didn't say he is passing on it
    /// (the MT0 measure: Haiku waited for spring ball, after the portal
    /// closed, in 5 of 10 talks).
    PastWindow { closes: Date, until: Date },
    /// He decided to go after the window closed.
    WindowClosed(Date),
    /// A name he wasn't given ("Coach Hollis").
    Name(String),
    /// A donor's money decision with no money in it (lane MT1).
    NoMoney,
    /// More than he has left to give here.
    OverMeans { asked: f64, left: f64 },
    /// Money for the collective before there is one.
    NoCollective,
    /// A pledge with no drive asking for gifts.
    NoDrive,
    /// A room the drive doesn't hold.
    NotThatRoom(String),
    /// A yearly gift with no number of years (or more than five).
    NoYears,
    /// A recruit the program isn't after this class, or one he can't tell.
    UnknownRecruit(String),
    /// His line names money his terms don't: he says one figure and books
    /// another (section 9, point 6).
    MoneyWords(f64),
}

impl Conflict {
    /// The exact conflict, told to him in plain words for his one more try
    /// (section 4, step 4).
    pub fn told(&self, frame: &Frame) -> String {
        let window = frame.window.as_ref().map(|w| w.what.as_str()).unwrap_or("the window");
        match self {
            Conflict::NotAMove(m) => format!(
                "\"{m}\" is not a decision you can make here. You can: {}. Or decide nothing this turn.",
                frame.moves.iter().map(|m| m.key()).collect::<Vec<_>>().join(", ")
            ),
            Conflict::NoWait => {
                "A wait needs what you are waiting to see and the last day you can wait, from the dates you know."
                    .into()
            }
            Conflict::BadDate(d) => format!("\"{d}\" is not a date. Give it as year-month-day."),
            Conflict::PastDate(d) => format!("{} has already gone; today is {}.", spoken(*d), spoken(frame.today)),
            Conflict::UnknownEvent(e) => format!("\"{e}\" is not one of the dates you know."),
            Conflict::PastWindow { closes, until } => format!(
                "{window} closes on {}. Waiting until {} means you pass on this window. \
                 Either wait no later than {}, decide now, or say you are passing on this window.",
                spoken(*closes),
                spoken(*until),
                spoken(*closes)
            ),
            Conflict::WindowClosed(d) => format!("{window} closed on {}. You can't leave through it now.", spoken(*d)),
            Conflict::Name(n) => {
                format!("You don't know anyone called {n}. Speak only of people you know, or say it without a name.")
            }
            Conflict::NoMoney => {
                "Giving or pledging needs the money in your decision: each part's amount in dollars and how it comes.".into()
            }
            Conflict::OverMeans { asked, left } => format!(
                "That is {} in all, and you have {} left to give here. Give no more than that, or decide nothing now.",
                crate::world::finance::dollars(*asked),
                crate::world::finance::dollars(*left)
            ),
            Conflict::NoCollective => {
                "There is no collective to give to in your day: players can't be paid. You can pledge to a room in a drive, if one is asking.".into()
            }
            Conflict::NoDrive => "No drive is asking for gifts now, so there is no room to pledge to.".into(),
            Conflict::NotThatRoom(r) => {
                let rooms: Vec<&str> =
                    frame.means.as_ref().map(|m| m.rooms.iter().map(|r| r.1.as_str()).collect()).unwrap_or_default();
                format!("The drive has no {r}. Its rooms: {}.", rooms.join(", "))
            }
            Conflict::NoYears => "A yearly gift needs how many years, from two to five.".into(),
            Conflict::UnknownRecruit(r) => {
                let names: Vec<&str> =
                    frame.means.as_ref().map(|m| m.recruits.iter().map(|r| r.1.as_str()).collect()).unwrap_or_default();
                format!(
                    "\"{r}\" isn't one of the recruits the program is after this class that you know of: {}. Name one of them, or put no condition on it.",
                    names.join(", ")
                )
            }
            Conflict::MoneyWords(x) => format!(
                "You said {} aloud, and your decision doesn't hold that figure. Say the amounts you are deciding.",
                crate::world::finance::dollars(*x)
            ),
        }
    }
}

/// "Monday 22 February 2027": a day as he is told it.
pub fn spoken(d: Date) -> String {
    let (y, m, day) = d.parts();
    format!("{} {day} {} {y}", d.weekday().name(), crate::calendar::text::month_name(m))
}

/// A record after the checks: what can be booked, what was dropped
/// without a word to him, and what he must be told.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Checked {
    pub rec: Record,
    /// Conflicts he is told, for one more try.
    pub conflicts: Vec<Conflict>,
    /// The coach's quote wasn't in the coach's lines: no promise (section
    /// 7, point 1). Nothing to repair: the record just keeps no word.
    pub no_quote: bool,
    /// A no booked as a decision where the world has nothing to do with it
    /// (the MT0 measure: Sonnet booked "refuse" 21 times in 40 talks). His
    /// line says no; the record keeps no decision.
    pub talk_no: bool,
}

/// The checks before anything shows as done (section 4, step 3). The
/// line's other checks (numbers, the game's insides) are the reply
/// filter's, in `afm-game`.
pub fn check(frame: &Frame, rec: &Record) -> Checked {
    let mut out = Checked { rec: rec.clone(), ..Checked::default() };
    if let Some(d) = rec.decision.as_ref() {
        match Move::parse(&d.mv) {
            Some(m) if frame.moves.contains(&m) => {
                if m.waits()
                    && let Err(c) = resolve_wait(frame, d.wait.as_ref())
                {
                    out.conflicts.push(c);
                }
                if m == Move::Go
                    && let Some(w) = frame.window.as_ref()
                    && frame.today > w.closes
                {
                    out.conflicts.push(Conflict::WindowClosed(w.closes));
                }
                if m.gives() {
                    match super::mind_donor::parts(frame, &d.money) {
                        Ok(parts) => {
                            if let Some(x) = super::mind_donor::said_money(frame, &rec.line, &parts) {
                                out.conflicts.push(Conflict::MoneyWords(x));
                            }
                        }
                        Err(c) => out.conflicts.push(c),
                    }
                }
            }
            Some(Move::Refuse) => {
                out.rec.decision = None;
                out.talk_no = true;
            }
            _ => out.conflicts.push(Conflict::NotAMove(d.mv.clone())),
        }
    }
    if let Some(w) = rec.coach_word.as_ref()
        && !quoted(&w.quote, &frame.coach_lines)
    {
        out.rec.coach_word = None;
        out.no_quote = true;
    }
    // What the coach does is read from his latest line only, so a line
    // already acted on isn't read again.
    if let Some(d) = rec.coach_does.as_ref()
        && !quoted(d, frame.coach_lines.last().map(std::slice::from_ref).unwrap_or_default())
    {
        out.rec.coach_does = None;
    }
    if let Some(p) = rec.coach_plan.as_ref()
        && !quoted(p, frame.coach_lines.last().map(std::slice::from_ref).unwrap_or_default())
    {
        out.rec.coach_plan = None;
    }
    if !frame.own_work {
        out.rec.own_work = None;
    }
    for n in unknown_names(&rec.line, frame) {
        out.conflicts.push(Conflict::Name(n));
    }
    out
}

/// A wait made real: the day it ends, the day it wakes and whether it
/// passes on the window (section 8, point 3).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wait {
    pub to_see: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// The last day he can act.
    pub last: Date,
    /// It wakes once, at the event or on the last day, whichever first.
    pub wake: Date,
    /// He knows he is passing on the window.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub passes: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub woke: bool,
}

fn resolve_wait(frame: &Frame, w: Option<&WaitFor>) -> Result<Wait, Conflict> {
    let w = w.ok_or(Conflict::NoWait)?;
    if w.to_see.trim().is_empty() {
        return Err(Conflict::NoWait);
    }
    let event = match w.event.as_deref().map(str::trim).filter(|e| !e.is_empty()) {
        Some(k) => Some(frame.event(k).ok_or_else(|| Conflict::UnknownEvent(k.to_string()))?),
        None => None,
    };
    let last = match w.last_day.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
        Some(s) => Some(parse_day(s).ok_or_else(|| Conflict::BadDate(s.to_string()))?),
        None => None,
    };
    let last = last.or(frame.window.as_ref().map(|w| w.closes)).or(event.map(|e| e.day)).ok_or(Conflict::NoWait)?;
    if last < frame.today {
        return Err(Conflict::PastDate(last));
    }
    let until = event.map_or(last, |e| e.day.max(last));
    if let Some(win) = frame.window.as_ref()
        && until > win.closes
        && frame.today <= win.closes
        && !w.passes_window
    {
        return Err(Conflict::PastWindow { closes: win.closes, until });
    }
    let wake = event.map_or(last, |e| e.day.min(last)).max(frame.today);
    Ok(Wait {
        to_see: w.to_see.trim().to_string(),
        event: event.map(|e| e.key.clone()),
        last,
        wake,
        passes: w.passes_window,
        woke: false,
    })
}

/// "2027-02-22" read as a day.
pub fn parse_day(s: &str) -> Option<Date> {
    let mut it = s.trim().splitn(3, '-');
    let y: i32 = it.next()?.parse().ok()?;
    let m: u32 = it.next()?.parse().ok()?;
    let d: u32 = it.next()?.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()?;
    if !(1..=12).contains(&m) || d == 0 || d > 31 {
        return None;
    }
    let day = Date::ymd(y, m, d);
    (day.parts() == (y, m, d)).then_some(day)
}

/// Words compared loosely: case, quotes, dashes and spacing don't count.
fn plain(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201c}' | '\u{201d}' => '"',
            '\u{2013}' | '\u{2014}' => '-',
            c => c.to_ascii_lowercase(),
        })
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '\'')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// His quote is the coach's own words in this talk (section 7, point 1).
pub fn quoted(quote: &str, coach_lines: &[String]) -> bool {
    let q = plain(quote);
    !q.is_empty() && q.split(' ').count() >= 2 && coach_lines.iter().any(|l| plain(l).contains(&q))
}

/// Titles a made-up name follows (the MT0 measure: "Coach Hollis").
const TITLES: [&str; 9] = ["coach", "mr", "mrs", "ms", "miss", "dr", "pastor", "reverend", "father"];

/// A name after a title in his line that his picture and the coach's lines
/// never give him.
fn unknown_names(line: &str, frame: &Frame) -> Vec<String> {
    let known: Vec<String> =
        frame.names.iter().chain(frame.coach_lines.iter()).flat_map(|n| n.split_whitespace()).map(plain).collect();
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut out = Vec::new();
    for pair in words.windows(2) {
        // A title ends a sentence or a clause ("Alright, Coach. I'm
        // staying."): what follows isn't a name. Only the short forms take
        // their own full stop ("Mr. Hollis").
        let tail = &pair[0][pair[0].trim_end_matches(|c: char| !c.is_alphanumeric()).len()..];
        let short = matches!(plain(pair[0]).as_str(), "mr" | "mrs" | "ms" | "dr");
        if !tail.is_empty() && !(short && tail == ".") {
            continue;
        }
        let title = plain(pair[0]);
        let name = pair[1].trim_matches(|c: char| !c.is_alphanumeric());
        let capital = name.chars().next().is_some_and(char::is_uppercase);
        if TITLES.contains(&title.as_str())
            && capital
            && name.len() > 1
            && !known.contains(&plain(name))
            && !out.contains(&name.to_string())
        {
            out.push(name.to_string());
        }
    }
    out
}

/// Where a turn came from: a line in a talk, or his thinking again outside
/// one (section 8, point 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Source {
    /// The talk's scene and the line's number in it.
    Talk { scene: u32, line: u16 },
    /// The wait or the change that woke him, on its day.
    Wake { day: Date, decision: u32 },
}

/// His decision, booked (section 8).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Decision {
    pub with: Them,
    pub source: Source,
    /// The ticket of the call it came from: a later ticket's decision is
    /// newer, so a late reply never overwrites it (section 4, step 5).
    pub ticket: u64,
    pub day: Date,
    pub mv: Move,
    pub terms: String,
    pub reason: String,
    /// The window it is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<Wait>,
    /// A donor's money, checked, part by part (lane MT1): the terms the
    /// book carries out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub money: Vec<crate::world::capital::book::Part>,
    /// A newer decision for the same window took its place; kept as
    /// history.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replaced: bool,
}

/// Where a coach's word stands (section 7, point 3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WordState {
    #[default]
    Open,
    /// Taken back before he acted on it: gone, with no harm on the record.
    TakenBack,
    /// Taken back after he acted on it: going back on your word.
    WentBack,
}

/// The coach's word, on his own quoted words (section 7). MT2 judges it on
/// the promise ledger's catalogue.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Word {
    pub with: Them,
    pub source: Source,
    pub ticket: u64,
    pub day: Date,
    pub quote: String,
    pub terms: String,
    #[serde(default)]
    pub state: WordState,
    /// The promise on the ledger it was read onto (lane MT2): the day it
    /// was made and its place then (`mind_player::word_promise`). None for
    /// a word the world can't judge (it went on the missing-facts list).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promise: Option<(Date, u32)>,
    /// Its promise broke and he has been told to think again (MT2): once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub broke_seen: bool,
    /// A donor's: the recruit signing the word is about, judged by its day
    /// (lane MT1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recruit: Option<crate::world::capital::book::Waits>,
    /// A donor's word judged: kept or broken (lane MT1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judged: Option<bool>,
}

/// His word to the coach (6.5).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Given {
    pub with: Them,
    pub source: Source,
    pub day: Date,
    pub terms: String,
}

/// His private note (6.2), with his motive if one formed (6.7). Never
/// shown to you.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    pub with: Them,
    pub source: Source,
    pub ticket: u64,
    pub day: Date,
    pub words: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motive: Option<String>,
}

/// One booked turn: his line and what it booked, under one id (section 4,
/// step 5). A reload of it gives the same result.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Turn {
    pub with: Them,
    pub source: Source,
    pub ticket: u64,
    pub day: Date,
    pub line: String,
    /// The coach's line it answered (lane MT2): the talk so far is sent
    /// again from the book, so a reload reads the same talk. Empty for a
    /// wake.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub coach: String,
    #[serde(default)]
    pub standing: Standing,
    #[serde(default)]
    pub came_across: CameAcross,
    /// What you claimed that he can't check (6.6), in your words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given: Option<u32>,
    /// It came after a newer turn of his was booked: its decision wasn't.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stale: bool,
}

/// The minds' book, kept in `Memory.minds`. Empty until a lane runs a
/// talk on it, and an empty book is never written, so older saves load and
/// write the same.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Minds {
    /// The last ticket given out.
    #[serde(skip_serializing_if = "is_zero")]
    pub next: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub turns: Vec<Turn>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<Decision>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<Word>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub given: Vec<Given>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    /// A man who thinks again outside a talk and waits on his one AI call
    /// (lane MT2, section 8, point 4): his decision and what came, in the
    /// game's words. Only while the game has a key; with none the formulas
    /// answer and this stays empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pending: Vec<(u32, String)>,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// Notes kept for each man: his latest ones carry what he made of you.
/// Proposed, not confirmed.
pub const NOTES_KEPT: usize = 8;

/// How long a turn's line stays in the book; decisions, words and notes
/// stay. Proposed, not confirmed.
pub const TURN_DAYS: i32 = 400;

/// What booking a turn did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Booked {
    /// A new turn, at this place in `turns`.
    New(usize),
    /// This turn was booked already: nothing new (a retry, a second
    /// confirm, a reload).
    Again(usize),
}

impl Booked {
    pub fn turn(self) -> usize {
        match self {
            Booked::New(i) | Booked::Again(i) => i,
        }
    }
}

impl Minds {
    pub fn is_empty(&self) -> bool {
        self.next == 0
            && self.turns.is_empty()
            && self.decisions.is_empty()
            && self.words.is_empty()
            && self.given.is_empty()
            && self.notes.is_empty()
            && self.pending.is_empty()
    }

    /// A ticket for a call about to be sent: later tickets are newer.
    pub fn ticket(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    /// His decision that stands for a window (or his latest with no
    /// window): booked, not replaced.
    pub fn current(&self, with: Them, window: Option<&str>) -> Option<&Decision> {
        self.decisions
            .iter()
            .filter(|d| d.with == with && !d.replaced && d.window.as_deref() == window)
            .max_by_key(|d| d.ticket)
    }

    /// His latest note.
    pub fn last_note(&self, with: Them) -> Option<&Note> {
        self.notes.iter().filter(|n| n.with == with).max_by_key(|n| n.ticket)
    }

    /// The coach's open words to him.
    pub fn open_words(&self, with: Them) -> impl Iterator<Item = &Word> {
        self.words.iter().filter(move |w| w.with == with && w.state == WordState::Open)
    }

    /// Books a checked record once, under its source (section 4, step 5).
    /// Only `check`'s output with no conflicts left should come here; a
    /// decision that still fails its wait is not booked.
    pub fn book(&mut self, frame: &Frame, source: Source, ticket: u64, checked: &Checked) -> Booked {
        let with = frame.with;
        if let Some(i) = self.turns.iter().position(|t| t.with == with && t.source == source) {
            return Booked::Again(i);
        }
        let day = frame.today;
        let rec = &checked.rec;
        let stale = self.decisions.iter().any(|d| d.with == with && d.ticket > ticket)
            || self.turns.iter().any(|t| t.with == with && t.ticket > ticket);
        let mut turn = Turn {
            with,
            source,
            ticket,
            day,
            line: rec.line.clone(),
            coach: frame
                .coach_lines
                .last()
                .filter(|_| matches!(source, Source::Talk { .. }))
                .cloned()
                .unwrap_or_default(),
            standing: rec.standing,
            came_across: rec.came_across,
            claims: rec.claims.iter().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect(),
            decision: None,
            word: None,
            given: None,
            stale,
        };
        if !stale && let Some(d) = rec.decision.as_ref() {
            turn.decision = self.book_decision(frame, source, ticket, d);
        }
        if let Some(w) = rec.coach_word.as_ref() {
            let recruit = super::mind_donor::word_recruit(frame, w);
            turn.word = Some(self.book_word(with, source, ticket, day, w, recruit));
        }
        if let Some(g) = rec.my_word.as_deref().map(str::trim).filter(|g| !g.is_empty()) {
            turn.given = Some(self.book_given(with, source, day, g));
        }
        let words = rec.note.trim();
        if !words.is_empty() {
            self.notes.push(Note {
                with,
                source,
                ticket,
                day,
                words: words.to_string(),
                motive: rec.motive.as_deref().map(str::trim).filter(|m| !m.is_empty()).map(String::from),
            });
            self.prune_notes(with);
        }
        self.turns.retain(|t| t.day.days_to(day) <= TURN_DAYS);
        self.turns.push(turn);
        Booked::New(self.turns.len() - 1)
    }

    fn book_decision(&mut self, frame: &Frame, source: Source, ticket: u64, d: &Decided) -> Option<u32> {
        let mv = Move::parse(&d.mv).filter(|m| frame.moves.contains(m))?;
        let wait = if mv.waits() { Some(resolve_wait(frame, d.wait.as_ref()).ok()?) } else { None };
        let money = if mv.gives() { super::mind_donor::parts(frame, &d.money).ok()? } else { Vec::new() };
        let window = frame.window.as_ref().map(|w| w.key.clone());
        for old in self.decisions.iter_mut().filter(|o| o.with == frame.with && o.window == window && !o.replaced) {
            old.replaced = true;
        }
        self.decisions.push(Decision {
            with: frame.with,
            source,
            ticket,
            day: frame.today,
            mv,
            terms: d.terms.trim().to_string(),
            reason: d.reason.trim().to_string(),
            window,
            wait,
            money,
            replaced: false,
        });
        Some((self.decisions.len() - 1) as u32)
    }

    /// The same words booked again fold into the first (the MT0 measure:
    /// Sonnet put one undertaking in again on later lines).
    fn book_word(
        &mut self,
        with: Them,
        source: Source,
        ticket: u64,
        day: Date,
        w: &CoachWord,
        recruit: Option<crate::world::capital::book::Waits>,
    ) -> u32 {
        let q = plain(&w.quote);
        if let Some(i) =
            self.words.iter().position(|o| o.with == with && o.state == WordState::Open && plain(&o.quote) == q)
        {
            return i as u32;
        }
        self.words.push(Word {
            with,
            source,
            ticket,
            day,
            quote: w.quote.trim().to_string(),
            terms: w.terms.trim().to_string(),
            state: WordState::Open,
            promise: None,
            broke_seen: false,
            recruit,
            judged: None,
        });
        (self.words.len() - 1) as u32
    }

    fn book_given(&mut self, with: Them, source: Source, day: Date, terms: &str) -> u32 {
        let t = plain(terms);
        if let Some(i) = self.given.iter().position(|o| o.with == with && plain(&o.terms) == t) {
            return i as u32;
        }
        self.given.push(Given { with, source, day, terms: terms.to_string() });
        (self.given.len() - 1) as u32
    }

    fn prune_notes(&mut self, with: Them) {
        let mine = self.notes.iter().filter(|n| n.with == with).count();
        if mine > NOTES_KEPT {
            let mut drop = mine - NOTES_KEPT;
            self.notes.retain(|n| {
                if drop > 0 && n.with == with {
                    drop -= 1;
                    false
                } else {
                    true
                }
            });
        }
    }

    /// The coach takes his word back (section 7, point 3). Before the man
    /// acted on it, it's gone; after, it is kept as going back on it.
    pub fn take_back(&mut self, word: usize) -> Option<WordState> {
        let w = self.words.get(word)?;
        if w.state != WordState::Open {
            return Some(w.state);
        }
        let acted = self.decisions.iter().any(|d| d.with == w.with && d.ticket > w.ticket && d.mv.acts());
        let state = if acted { WordState::WentBack } else { WordState::TakenBack };
        self.words[word].state = state;
        Some(state)
    }

    /// The waits due to wake by `today`, each once (section 8, point 3).
    pub fn due(&self, today: Date) -> Vec<Due> {
        self.decisions
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                let w = d.wait.as_ref()?;
                (!d.replaced && !w.woke && w.wake <= today).then(|| Due {
                    with: d.with,
                    decision: i as u32,
                    why: match &w.event {
                        Some(e) if w.wake < w.last => Why::Event(e.clone()),
                        _ => Why::LastDay,
                    },
                })
            })
            .collect()
    }

    /// Marks a wait woken: it never wakes again.
    pub fn woke(&mut self, decision: u32) {
        if let Some(w) = self.decisions.get_mut(decision as usize).and_then(|d| d.wait.as_mut()) {
            w.woke = true;
        }
    }
}

/// A wait to wake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    pub with: Them,
    pub decision: u32,
    pub why: Why,
}

/// What woke it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The event he was waiting to see came.
    Event(String),
    /// The last day he could wait.
    LastDay,
}

/// How far trust rises a talk, by how far he says it rose: slow to build.
/// Proposed, not confirmed.
pub const TRUST_UP: [f32; 4] = [0.0, 0.02, 0.05, 0.08];
/// How far it falls: fast to break. Proposed, not confirmed.
pub const TRUST_DOWN: [f32; 4] = [0.0, 0.03, 0.08, 0.15];

/// His trust (0-1) after a talk, moved once to where he says he stands at
/// its end (section 10), inside real limits: a rise slows as trust nears
/// the top, so one talk takes a stranger from wary to open, never to
/// devoted.
pub fn trust_after(before: f32, s: &Standing) -> f32 {
    let i = match s.trust_by {
        By::None => 0,
        By::Little => 1,
        By::Clearly => 2,
        By::Lot => 3,
    };
    let step = match s.trust {
        Dir::Higher => TRUST_UP[i] * (2.0 * (1.0 - before)).clamp(0.0, 1.0),
        Dir::Lower => -TRUST_DOWN[i],
        Dir::Same => 0.0,
    };
    (before + step).clamp(0.0, 1.0)
}
