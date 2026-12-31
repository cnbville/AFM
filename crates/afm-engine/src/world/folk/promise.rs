//! Promises he judges for himself (the promises design,
//! `afm/promises/proposal.md`, sections 3 to 9 and 11; agreed by Cain
//! 2026-11-13, "agree to all"; built in lane P1). Every size here is
//! Claude's working value (section 14: proposed, not confirmed).
//!
//! - **Terms** (section 3): what he gets, by when, on what condition (a
//!   stat line, practice, conduct, grades, his body, his health) and
//!   against whom. A stat bar is judged as you said it, and read per snap
//!   against your level's starters at his spot: a bar he can't reach on
//!   the snaps he'll get is heard as a setup.
//! - **Belief** (section 4): its own read for each promise, never a meter
//!   on screen, from six parts counted once: his trust in you, your record
//!   as it reaches him, how likely it looks from what he sees, what he's
//!   been through, who is in his ear, and the promise's shape. It moves a
//!   quarter of the way each week toward what the week showed him, and his
//!   trust moves a fifth as much.
//! - **The talk** (section 5): he answers by belief and, when he isn't sure
//!   or doubts, asks one follow-up; your answer reshapes the promise.
//! - **In season** (section 6): on track, behind, owed, missed, kept or
//!   broken; behind two straight weeks or owed a week, he comes to you.
//! - **Kept and broken** (section 7): judged over the games from its date
//!   to its term's end, 3 in every 4 healthy games; keeping pays more the
//!   more he doubted, breaking costs by what he counted on and the share
//!   missed.
//! - **"Stay out of the portal"** (section 8): in the meeting before he
//!   enters, a promise moves his lean by what it adds for him times his
//!   belief, at most halving it.
//! - **Recruits and transfers** (section 9): the same parts, with the
//!   trail's name and his family in place of trust.

use super::claims::{Ear, Group};
use super::seen;
use super::talks::{Promise, PromiseKind, PromiseTo};
use super::{Name, Team};
use crate::calendar::{Date, Level};
use crate::game::stats::StatLine;
use crate::player::{PlayingTime, Trait};
use crate::positions::Position;
use crate::same::Same;
use crate::world::{Person, Stage, World};

// ---------------------------------------------------------------------------
// Terms (section 3).

/// By when he gets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum By {
    /// From his next game (the opener out of season).
    #[default]
    Now,
    Week4,
    Midseason,
    NextSeason,
}

impl By {
    pub fn words(self) -> &'static str {
        match self {
            By::Now => "now",
            By::Week4 => "by week 4",
            By::Midseason => "by midseason",
            By::NextSeason => "next season",
        }
    }
}

/// The condition he has to meet, only things you both can see.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cond {
    #[default]
    None,
    /// A stat line in games (`Terms::stat`, `Terms::bar` a game).
    Stat,
    /// Winning it in practice: your staff judges it.
    Practice,
    /// No team rule broken, no arrest.
    Conduct,
    /// He stays eligible.
    Grades,
    /// A weight by the start of camp (`Terms::bar` pounds).
    Weight,
    /// Once he is cleared.
    Health,
    /// His word to you on his own work, kept (`training::word`).
    Work,
}

/// The stat line a condition reads, the one that fits his spot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stat {
    #[default]
    Tackles,
    Sacks,
    Catches,
    YardsCarry,
    CmpShare,
    Picks,
    Pbus,
    SacksAllowed,
    Penalties,
}

impl Stat {
    /// The line that fits his spot.
    pub fn of(pos: Position) -> Option<Stat> {
        Some(match pos {
            Position::QB => Stat::CmpShare,
            Position::RB => Stat::YardsCarry,
            Position::WR | Position::TE => Stat::Catches,
            Position::OT | Position::IOL => Stat::SacksAllowed,
            Position::EDGE => Stat::Sacks,
            Position::DT | Position::LB | Position::S => Stat::Tackles,
            Position::CB => Stat::Pbus,
            _ => return None,
        })
    }
    /// A rate over his touches (yards a carry, completion share) rather
    /// than a count a game.
    pub fn rate(self) -> bool {
        matches!(self, Stat::YardsCarry | Stat::CmpShare)
    }
    /// Lower is better (a lineman's sacks allowed and penalties).
    pub fn lower(self) -> bool {
        matches!(self, Stat::SacksAllowed | Stat::Penalties)
    }
    /// (what counts, what it is over) in one game line: a count over one
    /// game, a rate over its attempts.
    pub fn of_line(self, l: &StatLine) -> (f64, f64) {
        match self {
            Stat::Tackles => ((l.tackles + l.assists) as f64, 1.0),
            Stat::Sacks => (l.sacks, 1.0),
            Stat::Catches => (l.rec as f64, 1.0),
            Stat::YardsCarry => (l.rush_yds, l.rush as f64),
            Stat::CmpShare => (l.cmp as f64, l.att as f64),
            Stat::Picks => (l.ints as f64, 1.0),
            Stat::Pbus => (l.pbus as f64, 1.0),
            Stat::SacksAllowed => (l.sacks_allowed, 1.0),
            Stat::Penalties => (l.penalties as f64, 1.0),
        }
    }
    /// The bar in your words ("3 tackles a game"): your own words, so the
    /// number is printed.
    pub fn words(self, bar: f32) -> String {
        let n = |x: f32| if (x - x.round()).abs() < 0.05 { format!("{}", x.round() as i32) } else { format!("{x:.1}") };
        match self {
            Stat::Tackles => format!("{} tackles a game", n(bar)),
            Stat::Sacks => format!("{} sacks a game", n(bar)),
            Stat::Catches => format!("{} catches a game", n(bar)),
            Stat::YardsCarry => format!("{} yards a carry", n(bar)),
            Stat::CmpShare => format!("{}% of your throws", (bar * 100.0).round() as i32),
            Stat::Picks => format!("{} picks a game", n(bar)),
            Stat::Pbus => format!("{} passes broken up a game", n(bar)),
            Stat::SacksAllowed => format!("no more than {} sacks allowed a game", n(bar)),
            Stat::Penalties => format!("no more than {} flags a game", n(bar)),
        }
    }
    /// A starter's line at the level when the world's games don't say
    /// (real 2021-25 starters, proposed, not confirmed): a count per snap,
    /// or the rate.
    fn fallback(self, level: Level) -> f64 {
        let hs = level == Level::HighSchool;
        match self {
            Stat::Tackles => 0.09,
            Stat::Sacks => 0.009,
            Stat::Catches => 0.07,
            Stat::YardsCarry => {
                if hs {
                    5.6
                } else if level == Level::Nfl {
                    4.3
                } else {
                    5.0
                }
            }
            Stat::CmpShare => {
                if hs {
                    0.56
                } else if level == Level::Nfl {
                    0.645
                } else {
                    0.62
                }
            }
            Stat::Picks => 0.003,
            Stat::Pbus => 0.012,
            Stat::SacksAllowed => 0.003,
            Stat::Penalties => 0.006,
        }
    }
}

/// A promise's terms (section 3). The default is a bare promise: from his
/// next game, no condition, nobody named.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Terms {
    pub by: By,
    /// A date was said (a bare "now" isn't one).
    pub dated: bool,
    pub cond: Cond,
    pub stat: Stat,
    /// The stat bar a game (a rate for a rate), or the weight in pounds.
    pub bar: f32,
    /// The teammate he plays ahead of.
    pub ahead: Option<u32>,
    /// How he heard the condition: 1 fair, -1 a setup, 0 none.
    pub fair: i8,
    /// In writing: an NFL playing time incentive clause.
    pub written: bool,
    /// What he had before you said it: his snap share, or touches a game.
    pub base: f32,
    /// How you'll use him (`PromiseKind::Usage`, a recruit's usage
    /// promise): the term judged on the play log.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<super::usage::Usage>,
    /// You turned off the plan setting that keeps it (lane N2): your staff
    /// stops keeping it, and warns you before each game.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// What he weighed when you set a weight as the condition: the way he
    /// had to go to reach `bar` (0 in a promise from before it was kept).
    #[serde(skip_serializing_if = "no_lbs")]
    pub lbs: f32,
}

fn no_lbs(x: &f32) -> bool {
    *x == 0.0
}

/// The weight your words ask for, from what he weighs now: a weight as said
/// ("get to 240"), or the pounds to gain or lose ("ten pounds" is a gain
/// unless you say lose, drop or cut). 0 when the words name no number.
pub(crate) fn weight_said(words: &str, now: f32) -> f32 {
    let low = words.to_lowercase();
    let said = low.split(|c: char| !c.is_ascii_alphanumeric()).find_map(|x| {
        let digits = x.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        digits.parse::<f32>().ok().or_else(|| small_number(x))
    });
    match said {
        Some(n) if n >= 120.0 => n,
        Some(n) if ["lose", "losing", "drop", "cut", "shed", "slim"].iter().any(|x| low.contains(x)) => now - n,
        Some(n) => now + n,
        None => 0.0,
    }
}

/// The numbers a coach says in words about pounds.
fn small_number(x: &str) -> Option<f32> {
    Some(match x {
        "five" => 5.0,
        "eight" => 8.0,
        "ten" => 10.0,
        "twelve" => 12.0,
        "fifteen" => 15.0,
        "twenty" => 20.0,
        "thirty" => 30.0,
        _ => return None,
    })
}

impl Terms {
    /// The terms said, in words, after the promise's kind (the bug of
    /// 2026-12-12: "starter next year if you progress" was logged as a bare
    /// starting job): its season by year when a time was said, and its
    /// condition. `due` is the promise's day, the end of the term it is
    /// judged over. Empty for a bare promise.
    pub fn words(&self, due: Date) -> String {
        let mut out = String::new();
        if self.dated {
            // The football year the day closes: a college season ends in
            // December, the NFL's on Black Monday in January.
            let season = if due.month() <= 2 { due.year() - 1 } else { due.year() };
            out.push_str(&match self.by {
                By::Now => format!(" in the {season} season"),
                By::Week4 => format!(" by week 4 of the {season} season"),
                By::Midseason => format!(" by midseason {season}"),
                By::NextSeason => format!(" in the {season} season"),
            });
        }
        out.push_str(&self.hangs());
        out
    }

    /// What it hangs on, after a comma; empty for nothing.
    pub fn hangs(&self) -> String {
        let cond = match self.cond {
            Cond::None => return String::new(),
            Cond::Stat => format!("as long as he gives you {}", self.stat.words(self.bar)),
            Cond::Practice => "if he earns it in practice".into(),
            Cond::Conduct => "if he stays out of trouble".into(),
            Cond::Grades => "if he stays eligible".into(),
            Cond::Weight => "if he makes weight by camp".into(),
            Cond::Health => "once he's healthy".into(),
            Cond::Work => "if he keeps his word on his own work".into(),
        };
        format!(", {cond}")
    }
}

/// Your league's seasons at another league's seat that end after `d`,
/// soonest first: (first game, midpoint, the week after its title game).
/// None at any other seat.
fn league_seasons(w: &World, d: Date) -> Option<Vec<(Date, Date, Date)>> {
    let Some(Team::Other(f)) = Team::seat(w) else { return None };
    let k = crate::world::pro::other::league_of(f);
    let years = d.year() - 1..=d.year() + 2;
    Some(years.filter_map(|y| crate::world::pro::other::season_span(k, y)).filter(|s| s.2 > d).collect())
}

/// The end of your league's next season to end after `after` at another
/// league's seat (the week after its title game): a promise there runs
/// on its own calendar, not the NFL's. None at any other seat.
pub(crate) fn league_end(w: &World, after: Date) -> Option<Date> {
    league_seasons(w, after)?.first().map(|s| s.2)
}

/// The day a promise's window opens: from its date, never before you said
/// it. Another league's seat reads its own season's weeks.
pub fn opens(w: &World, made: Date, by: By) -> Date {
    if let Some(ss) = league_seasons(w, made).filter(|ss| !ss.is_empty()) {
        let d = match by {
            By::Now => Some(made),
            By::Week4 => ss.iter().map(|s| s.0.add(21)).find(|x| x.add(3) >= made),
            By::Midseason => ss.iter().map(|s| s.1).find(|x| x.add(3) >= made),
            By::NextSeason => ss.get(1).map(|s| s.0.max(made.add(150))),
        };
        if let Some(d) = d {
            return d.max(made);
        }
    }
    let weeks = match Team::seat(w).map(|t| t.level()) {
        Some(Level::Nfl) => &w.dates.nfl_weeks,
        _ => &w.dates.cfb_weeks,
    };
    let first = weeks.first().copied().unwrap_or(w.dates.fall_camp.add(30));
    let roll = |d: Date| if d.add(3) < made { d.add(364) } else { d };
    let d = match by {
        By::Now => made,
        By::Week4 => roll(weeks.get(3).copied().unwrap_or(first.add(21))),
        By::Midseason => roll(weeks.get(weeks.len() / 2).copied().unwrap_or(first.add(42))),
        // The season after the one ahead of your team (the bug of
        // 2026-12-12: on 1 January the football year under way is the one
        // whose games are played, so "next season" fell on the coming
        // season, the same one as "this season"). The season ahead ends on
        // the day a promise for now is judged (`season_ahead_end`); next
        // season opens on the first opener after it.
        By::NextSeason => {
            let end = season_ahead_end(w, made);
            let mut f = first;
            while f <= end {
                f = f.add(364);
            }
            f.max(made.add(150))
        }
    };
    d.max(made)
}

/// The day the season ahead of your team ends, as a promise for now is
/// judged to it: your league's season end (the college regular season's,
/// the NFL's Black Monday, another league's title week), or next year's
/// when this one ends within two weeks of `made`. One rule for every
/// promise's day (`talks::promise_due`, `parts::season_end`).
pub fn season_ahead_end(w: &World, made: Date) -> Date {
    let e = match Team::seat(w) {
        Some(Team::Other(_)) => league_end(w, made.add(14)).unwrap_or(w.dates.black_monday),
        Some(t) if t.level() == Level::Nfl => w.dates.black_monday,
        _ => w.dates.fbs_regular_end.add(3),
    };
    if e > made.add(14) { e } else { e.add(365) }
}

/// The opener of the season ahead of your team after `made`, or that
/// season's end once it has been played.
pub(crate) fn opener_ahead(w: &World, made: Date) -> Date {
    let end = season_ahead_end(w, made);
    let first = match league_seasons(w, made).filter(|ss| !ss.is_empty()) {
        Some(ss) => ss.iter().map(|s| s.0).find(|d| *d > made),
        None => {
            let weeks = match Team::seat(w).map(|t| t.level()) {
                Some(Level::Nfl) => &w.dates.nfl_weeks,
                _ => &w.dates.cfb_weeks,
            };
            let mut d = weeks.first().copied().unwrap_or(w.dates.fall_camp.add(30));
            while d <= made {
                d = d.add(364);
            }
            Some(d)
        }
    };
    first.map_or(end, |d| d.min(end))
}

/// The seasons a coach's words name today, as the ear reads "this season"
/// and "next season": the season ahead of your team (the one under way,
/// or between seasons the one to come) and the one after it.
pub fn seasons_named(w: &World) -> (i32, i32) {
    let s = w.season_of(season_ahead_end(w, w.today));
    (s, s + 1)
}

// ---------------------------------------------------------------------------
// States (section 6).

/// What he sees of an open promise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    /// Its date hasn't come, or no game has been played since.
    #[default]
    Waiting = 0,
    OnTrack = 1,
    Behind = 2,
    /// He met his condition and doesn't have it yet.
    Owed = 3,
    /// He missed his condition.
    Missed = 4,
    /// His own injury: it waits until he's cleared.
    Paused = 5,
}

impl State {
    pub fn of(k: u8) -> State {
        match k {
            1 => State::OnTrack,
            2 => State::Behind,
            3 => State::Owed,
            4 => State::Missed,
            5 => State::Paused,
            _ => State::Waiting,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            State::Waiting => "waiting",
            State::OnTrack => "on_track",
            State::Behind => "behind",
            State::Owed => "owed",
            State::Missed => "missed",
            State::Paused => "paused",
        }
    }
    /// The state on a screen (your ledger, sanity check J5).
    pub fn name(self) -> &'static str {
        match self {
            State::Waiting => "Waiting",
            State::OnTrack => "On track",
            State::Behind => "Behind",
            State::Owed => "Owed",
            State::Missed => "Missed",
            State::Paused => "Paused",
        }
    }
    /// Behind or owed: it needs you (your ledger lists these first).
    pub fn slipping(self) -> bool {
        matches!(self, State::Behind | State::Owed)
    }
    /// Where a week of it moves his belief (section 4): on track 0.9, owed
    /// 0.4, behind 0.25; the rest hold.
    fn pull(self) -> Option<f64> {
        match self {
            State::OnTrack => Some(0.9),
            State::Owed => Some(0.4),
            State::Behind => Some(0.25),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Sizes (section 14, proposed, not confirmed).

/// Belief bands for your own player: believes from 0.65, isn't sure from
/// 0.4, doubts under.
pub const BELIEVES: f64 = 0.65;
pub const UNSURE: f64 = 0.4;
/// A transfer or a recruit believes from 0.6 (as built).
pub const BELIEVES_OUT: f64 = 0.6;
/// The weekly step toward what the week showed him, and his trust's share
/// of his belief's move.
pub const WEEK_STEP: f64 = 0.25;
pub const TRUST_SHARE: f64 = 0.2;
/// Kept in 3 of every 4 healthy games.
pub const KEPT_SHARE: f64 = 0.75;
/// A new date takes a third off his belief.
pub const NEW_DATE: f64 = 2.0 / 3.0;
/// Moving the goalposts once he met them: trust.
pub const GOALPOSTS: f32 = 0.08;
/// The named teammate who hears of it: trust.
pub const OVER_TRUST: f32 = 0.04;
/// What the named teammate's portal lean does when he hears (proposed).
pub const OVER_LEAN: f64 = 1.15;
/// A snap share that is a real role.
pub const ROLE_SHARE: f64 = 0.25;
/// His own deadline passed and he doesn't have it: his lean (proposed).
pub const DEADLINE_LEAN: f64 = 1.5;
/// The portal meeting's pull at most (section 8).
pub const PULL_CAP: f64 = 0.5;
/// Weeks behind, or owed, before he comes to you.
pub const BEHIND_WEEKS: u8 = 2;
pub const OWED_WEEKS: u8 = 1;

// ---------------------------------------------------------------------------
// Belief (section 4).

/// The six parts, each counted once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parts {
    /// His trust in you (a recruit's: the trail, his family and his high
    /// school coach), 0-1.
    pub trust: f64,
    /// Your record as it reaches him, 0-1 (0.5 neutral).
    pub record: f64,
    /// How likely it looks from what he sees, 0.3-1.
    pub likely: f64,
    /// What he's been through, 0.75-1.
    pub past: f64,
    /// Who is in his ear and how long he's been around, 0.8-1.05.
    pub ear: f64,
    /// The promise's shape, 0.5-1.2.
    pub shape: f64,
}

/// Good faith: a coach he has no read on, with no record either way, is
/// taken at his word (Cain 2026-12-12, "a player doubts only when the head
/// coach has a bad reputation"). Before it a coach with no record started
/// at 0.625, under the 0.65 his word is taken at, and every other part
/// only cut it, so nearly every promise was taken warily. Proposed, not
/// confirmed.
pub const GOOD_FAITH: f64 = 0.75;
/// How far his trust and your record move him off good faith, each from
/// its neutral 0.5: either at the bottom takes 0.4 off, so a man who has
/// no trust in you left doubts you out loud. Proposed, not confirmed.
pub const TRUST_WEIGHT: f64 = 0.8;
pub const RECORD_WEIGHT: f64 = 0.8;
/// How likely a promise must look from what he sees before it costs
/// belief: only a far-fetched one is doubted for it, in proportion below
/// this. Proposed, not confirmed.
pub const FAR_FETCHED: f64 = 0.7;

impl Parts {
    /// Good faith moved by his trust and your record, then cut by a promise
    /// that looks far-fetched, what he's been through, who is in his ear
    /// and the promise's shape (Cain 2026-12-12, items 1 to 3).
    pub fn belief(&self) -> f64 {
        let word = GOOD_FAITH + TRUST_WEIGHT * (self.trust - 0.5) + RECORD_WEIGHT * (self.record - 0.5);
        (word * self.far() * self.past * self.ear * self.shape).clamp(0.05, 0.97)
    }
    /// What how likely it looks costs: nothing from `FAR_FETCHED` up.
    pub fn far(&self) -> f64 {
        (self.likely / FAR_FETCHED).min(1.0)
    }
}

/// His belief in a promise of yours with no odds he can read from the
/// field (a stay or a raise to a coach on your staff, a stay to your
/// boss): good faith moved by his trust and your name in your building.
pub fn belief_word(w: &World, trust: f64) -> f64 {
    parts_word(w, trust).belief()
}

/// The parts of `belief_word`, for the reason he doubts it (`doubt`).
pub fn parts_word(w: &World, trust: f64) -> Parts {
    let record = (0.5 + 0.25 * w.folk.mine.name(Name::Room) as f64).clamp(0.0, 1.0);
    Parts { trust, record, likely: 1.0, past: 1.0, ear: 1.0, shape: 1.0 }
}

/// His belief in a promise to your player whose kind the game can't read
/// (so no odds from the field): his trust, your record as it reaches him,
/// his past and his ear.
pub fn belief_plain(w: &World, i: usize) -> f64 {
    parts_plain(w, i).belief()
}

/// The parts of `belief_plain`, for the reason he doubts it (`doubt`).
pub fn parts_plain(w: &World, i: usize) -> Parts {
    Parts {
        trust: trust_part(w, i, Hearer::Own),
        record: record(w, i, Hearer::Own),
        likely: 1.0,
        past: past(w, i),
        ear: ear(w, i),
        shape: 1.0,
    }
}

/// Who hears it: decides the trust part and the name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hearer {
    /// Your own player.
    Own,
    /// A recruit's camp (him or whoever decides), or a transfer, with your
    /// program; the case's straight answers count.
    Out(usize, Ear),
}

fn you(w: &World) -> Option<usize> {
    w.career.as_ref().map(|c| c.coach)
}

/// His trust part: your own player's trust in you; out of your building,
/// the trail's name, the answers you gave him straight and his family.
pub fn trust_part(w: &World, i: usize, h: Hearer) -> f64 {
    let p = &w.people[i];
    match h {
        Hearer::Own => {
            if you(w).is_some_and(|c| c as u32 == p.trust_in) {
                p.trust as f64
            } else {
                0.5
            }
        }
        Hearer::Out(j, ear) => {
            let straight = super::case::of(p, j)
                .map(|c| c.belief())
                .or_else(|| crate::world::front_office::portal::case_of(w, p.player.id).map(|c| c.belief()))
                .unwrap_or(0.0);
            // A family that runs it reads you warier than the boy does.
            let family = if ear == Ear::Decider { -0.03 } else { 0.0 };
            let rel = you(w).map_or(10.0, |c| w.coaches[c].measured().relationships);
            // The trail's name is what a stranger reads; a family that
            // knows you reads you from its own memory (Ground, GR62).
            let name = crate::world::ground::stores::family_name(w, i).unwrap_or_else(|| w.folk.mine.name(Name::Trail));
            (0.5 + 0.25 * name as f64 + 0.01 * (rel - 10.0) + 2.0 * straight + family).clamp(0.1, 0.9)
        }
    }
}

/// The name his audience holds: the room for your players (agents too in
/// the NFL), the trail out of your building.
pub fn heard_name(w: &World, i: usize, h: Hearer) -> f64 {
    let m = &w.folk.mine;
    match h {
        Hearer::Own if w.people[i].stage == Stage::Pro => 0.5 * (m.name(Name::Room) + m.name(Name::Agents)) as f64,
        Hearer::Own => m.name(Name::Room) as f64,
        Hearer::Out(..) => m.name(Name::Trail) as f64,
    }
}

/// Your record as it reaches him: your name with his audience, then what
/// his close friends got from you in the last two years and what everyone
/// knows (promises said in public).
pub fn record(w: &World, i: usize, h: Hearer) -> f64 {
    let id = w.people[i].player.id;
    let friends = super::ties::friends(w, id);
    let mut r = 0.5 + 0.25 * heard_name(w, i, h);
    for p in w.folk.promises.iter().filter(|p| p.due.days_to(w.today) <= 730) {
        let PromiseTo::Player(to) = p.to else { continue };
        if to == id {
            continue;
        }
        if !(friends.contains(&to) || p.public) {
            continue;
        }
        match p.kept {
            Some(true) if p.missed == 0.0 && !p.released => r += 0.03,
            Some(false) => r -= 0.06,
            _ => {}
        }
    }
    r.clamp(0.0, 1.0)
}

/// What he's been through: a coach who left him, a transfer over snaps
/// or a coach, or a staff that broke its word to him (burned).
pub fn past(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    let mut k: f64 = 1.0;
    // A head coach who left him: two head coaches at one program.
    let s = &p.college_staff;
    if s.windows(2).any(|x| x[0].1 == x[1].1 && x[0].2.is_some() && x[1].2.is_some() && x[0].2 != x[1].2) {
        k *= 0.9;
    }
    let why = p.cal.portal.as_ref().map(|e| e.why.to_string()).unwrap_or_default();
    match why.as_str() {
        "playing time" | "spring depth chart" | "coaching change" => k *= 0.85,
        _ if p.transfers > 0 => k *= 0.92,
        _ => {}
    }
    // Burned: a staff broke a promise to him (promises lane P2).
    if super::ai_promise::burned(w, p.player.id) {
        k *= super::ai_promise::BURNED;
    }
    k.clamp(0.75, 1.0)
}

/// Who is in his ear and how long he's been around: a trainer, an agent or
/// a loud parent pulls him toward their doubt; a fifth-year has heard it
/// all before; a young man with little ego takes a coach at his word.
pub fn ear(w: &World, i: usize) -> f64 {
    use crate::world::background::{Decider, ParentStyle};
    let p = &w.people[i];
    let t = &p.player.personality.traits;
    let mut k: f64 = 1.0;
    if matches!(p.family.parent_style, ParentStyle::LoudAtGames | ParentStyle::SocialMedia) {
        k *= 0.94;
    }
    if p.family.decider == Decider::Handler {
        k *= 0.92;
    }
    if p.pro.as_ref().is_some_and(|c| c.agent.is_some()) {
        k *= 0.95;
    }
    let old = p.college_seasons >= 4 || p.pro.as_ref().is_some_and(|_| p.row_age() >= 29);
    if old {
        k *= 0.94;
    } else if p.college_seasons <= 1 && p.stage != Stage::Pro && t.z(Trait::Ego) < 0.0 {
        k *= 1.05;
    }
    k.clamp(0.8, 1.05)
}

/// A start or playing ahead of a man: the promises that need someone
/// passed.
pub(super) fn needs_passing(kind: PromiseKind) -> bool {
    matches!(kind, PromiseKind::Start | PromiseKind::Join(0) | PromiseKind::Place(0))
        || matches!(kind, PromiseKind::Recruit(0, _))
}

/// Whether an open promise of yours has him starting: your staff doesn't
/// sit him behind your back.
pub(crate) fn starts(w: &World, id: u32) -> bool {
    use super::usage::What;
    let mine = |p: &&super::talks::Promise| p.kept.is_none() && !p.terms.off && p.to == PromiseTo::Player(id);
    w.folk.promises.iter().filter(mine).any(|p| needs_passing(p.kind))
        || super::usage::open(w).iter().any(|(who, u)| {
            *who == id && !u.most && !u.never() && matches!(u.what, What::Starts | What::Snaps | What::Throws)
        })
}

/// How good another man looks to him: his play from practice every day,
/// his starts, his class.
fn looks(w: &World, j: usize) -> f64 {
    let q = &w.people[j];
    let starts = seen::games(w, q.player.id, w.today.add(-seen::SEASON_DAYS), w.today, None)
        .iter()
        .filter(|g| g.started())
        .count()
        .min(4) as f64;
    q.player.overall() + 0.75 * starts + if q.college_seasons >= 3 || q.stage == Stage::Pro { 1.0 } else { 0.0 }
}

/// How likely it looks to your own player from what he sees: the man he
/// has to pass against his own view of himself (ego and ambition inflate
/// it), and for a stat bar how far it sits above his line now.
pub fn likely_own(w: &World, i: usize, kind: PromiseKind, t: &Terms) -> f64 {
    let p = &w.people[i];
    let me = crate::world::people::self_view(p);
    let ahead: Vec<u32> = match rival(w, i, t) {
        Some(a) => vec![a],
        None => seen::ahead(w, i),
    };
    let best = ahead.iter().filter_map(|&a| super::person(w, a)).map(|j| looks(w, j)).fold(f64::MIN, f64::max);
    let gap = if best == f64::MIN { 6.0 } else { me - best };
    let mut k = match kind {
        // A pick by a round: how it sits against where the scouts project
        // him (December's read), as he and his agent hear it.
        PromiseKind::Draft(r) => {
            let pr = p.cal.draft_read.map_or(8, |d| d.round) as f64;
            if f64::from(r) >= pr { 0.9 } else { 0.9 - 0.15 * (pr - f64::from(r)) }
        }
        // A captaincy: the vote as he reads it (`captain::likely`).
        PromiseKind::Captain => super::captain::likely(w, i),
        k if needs_passing(k) => 0.65 + 0.06 * gap,
        PromiseKind::Snaps | PromiseKind::Touches | PromiseKind::Join(_) | PromiseKind::Recruit(1, _) => {
            0.8 + 0.05 * gap
        }
        _ => 0.9,
    };
    if t.cond == Cond::Stat {
        k *= bar_likely(w, i, kind, t);
    }
    // How you'll use him: what your football has given his spot (agreed
    // item 8), not a man to pass.
    if let Some(u) = t.usage.filter(|_| usage_kind(kind)) {
        k = super::usage::likely(w, i, &u);
    }
    k.clamp(0.3, 1.0)
}

/// The teammate you said he'd play ahead of, while the two play the same
/// position: once either has moved there is no spot between them to win.
fn rival(w: &World, i: usize, t: &Terms) -> Option<u32> {
    let his = w.people[i].player.position;
    t.ahead.filter(|&a| super::person(w, a).is_none_or(|j| w.people[j].player.position == his))
}

/// The man he has to pass, as `likely_own` reads him: the teammate named,
/// or the best of the men ahead of him as he sees them (for the reason he
/// doubts it, `doubt::likely_own_words`).
pub(super) fn best_ahead(w: &World, i: usize, t: &Terms) -> Option<usize> {
    let ahead: Vec<u32> = match rival(w, i, t) {
        Some(a) => vec![a],
        None => seen::ahead(w, i),
    };
    ahead.iter().filter_map(|&a| super::person(w, a)).max_by(|&a, &b| looks(w, a).same_cmp(&looks(w, b)))
}

/// How reachable a stat bar looks: his line now against the bar.
pub(super) fn bar_likely(w: &World, i: usize, kind: PromiseKind, t: &Terms) -> f64 {
    let can = reach(w, i, kind, t);
    if can <= 0.0 {
        return 1.0;
    }
    let ratio = if t.stat.lower() { can / (t.bar as f64).max(0.05) } else { t.bar as f64 / can };
    (1.3 - 0.6 * ratio).clamp(0.3, 1.0)
}

/// The promise's shape: a named teammate, a date and a fair condition make
/// it real; a long one weighs your job security; the same spot promised to
/// a man he knows halves it; and what you backed it with (a real strength
/// of his, or one that isn't, playtest bug 15's 2c).
pub fn shape(w: &World, i: usize, kind: PromiseKind, t: &Terms, backed: i8) -> f64 {
    let mut k: f64 = 1.0;
    if t.ahead.is_some() {
        k += 0.08;
    }
    if t.dated {
        k += 0.05;
    }
    k += match t.fair {
        1 => 0.07,
        -1 => -0.15,
        _ => 0.0,
    };
    k += match backed {
        1 => 0.15,
        -1 => -0.2,
        _ => 0.0,
    };
    if t.written {
        k += 0.15;
    }
    // A new coach's bare "you'll start" is no longer cut for being new
    // (Cain 2026-12-12, item 4): a start he can't see coming is doubted for
    // that, through `likely`.
    // A long promise weighs your job: a coach on the hot seat is believed
    // less.
    let long = t.by == By::NextSeason || kind == PromiseKind::Stay;
    if long && you(w).is_some_and(|c| crate::world::staff::hot_seat::unsure(w, c)) {
        k *= 0.8;
    }
    if promised_twice_known(w, i, kind) {
        k *= 0.5;
    }
    k.clamp(0.5, 1.2)
}

/// The same spot promised to a man he knows: another open start promise
/// at his position, to a friend of his.
pub(super) fn promised_twice_known(w: &World, i: usize, kind: PromiseKind) -> bool {
    if !needs_passing(kind) {
        return false;
    }
    let p = &w.people[i];
    let (id, pos) = (p.player.id, p.player.position);
    let friends = super::ties::friends(w, id);
    w.folk.promises.iter().any(|x| {
        let PromiseTo::Player(o) = x.to else { return false };
        o != id
            && x.kept.is_none()
            && needs_passing(x.kind)
            && friends.contains(&o)
            && super::person(w, o).is_some_and(|j| w.people[j].player.position == pos)
    })
}

/// The six parts for your own player.
pub fn parts_own(w: &World, i: usize, kind: PromiseKind, t: &Terms, backed: i8) -> Parts {
    Parts {
        trust: trust_part(w, i, Hearer::Own),
        record: record(w, i, Hearer::Own),
        likely: likely_own(w, i, kind, t),
        past: past(w, i),
        ear: ear(w, i),
        shape: shape(w, i, kind, t, backed),
    }
}

/// His belief in a promise of yours as he hears it now.
pub fn belief_own(w: &World, i: usize, kind: PromiseKind, t: &Terms, backed: i8) -> f64 {
    parts_own(w, i, kind, t, backed).belief()
}

/// A recruit's or a transfer's belief: the same parts, with the trail in
/// place of trust and your room, and `likely` from the public roster (a
/// recruit) or his play against the man he'd beat (a transfer).
pub fn belief_out(w: &World, i: usize, j: usize, ear_of: Ear, likely: f64) -> f64 {
    parts_out(w, i, j, ear_of, likely).belief()
}

/// The parts of `belief_out`, for the reason he believes it or not (talk
/// arguments item 5).
pub fn parts_out(w: &World, i: usize, j: usize, ear_of: Ear, likely: f64) -> Parts {
    let h = Hearer::Out(j, ear_of);
    Parts {
        trust: trust_part(w, i, h),
        record: record(w, i, h),
        likely: likely.clamp(0.3, 1.0),
        past: past(w, i),
        ear: ear(w, i),
        shape: 1.0,
    }
}

/// He'd have it anyway, from what he sees: a start for a starter, a role
/// for a man who already plays one.
pub fn knows(w: &World, i: usize, kind: PromiseKind) -> bool {
    let first = seen::first_now(w, i).unwrap_or(w.people[i].last_role == Some(PlayingTime::Starter));
    match kind {
        PromiseKind::Start | PromiseKind::Join(0) | PromiseKind::Place(0) => first,
        PromiseKind::Snaps | PromiseKind::Join(_) => first || share_now(w, i) >= ROLE_SHARE,
        _ => false,
    }
}

/// His snap share over his last two healthy games this season.
pub fn share_now(w: &World, i: usize) -> f64 {
    let id = w.people[i].player.id;
    let gs: Vec<seen::Game> =
        seen::games(w, id, w.today.add(-seen::SEASON_DAYS), w.today, None).into_iter().filter(|g| !g.hurt).collect();
    let last: Vec<&seen::Game> = gs.iter().rev().take(seen::WINDOW).collect();
    if last.is_empty() {
        return match w.people[i].last_role {
            Some(PlayingTime::Starter) => 0.8,
            Some(PlayingTime::Rotation) => 0.35,
            _ => 0.05,
        };
    }
    last.iter().map(|g| g.share()).sum::<f64>() / last.len() as f64
}

/// The rank a promise of his place takes (`PromiseKind::Place`): his place
/// as he sees it, the way `talks::kept` and `judge` read it. 0 he starts, 1
/// a real role (a quarter of the snaps, `ROLE_SHARE`), else his place on
/// the team (a redshirt keeps his). Never last season's role alone: a man
/// who lost the job, or a pro who started in college and sits now, is not
/// promised that he'd keep a starting job he doesn't have (code oddity 29).
pub fn place_rank(w: &World, i: usize) -> u8 {
    if seen::starter(w, i) {
        0
    } else if share_now(w, i) >= ROLE_SHARE {
        1
    } else {
        w.people[i].last_role.map_or(PlayingTime::Backup as u8, |r| (r as u8).max(PlayingTime::Backup as u8))
    }
}

/// Touches a game over his last four games.
fn touches_now(w: &World, i: usize) -> f64 {
    let id = w.people[i].player.id;
    let gs: Vec<seen::Game> = seen::games(w, id, w.today.add(-seen::SEASON_DAYS), w.today, None);
    let last: Vec<&seen::Game> = gs.iter().rev().filter(|g| !g.hurt).take(4).collect();
    if last.is_empty() {
        return 0.0;
    }
    last.iter().map(|g| g.touches() as f64).sum::<f64>() / last.len() as f64
}

/// His band as your player hears it: believes, isn't sure, doubts.
pub fn band(b: f64) -> &'static str {
    if b >= BELIEVES {
        "good"
    } else if b >= UNSURE {
        "flat"
    } else {
        "bad"
    }
}

// ---------------------------------------------------------------------------
// A stat bar against what he can reach.

/// A starter's line per snap at his spot and your level (a rate for a rate
/// stat), from your level's games kept whole; the real starter's line when
/// they are too few.
pub fn starter_rate(w: &World, pos: Position, stat: Stat) -> f64 {
    let level = Team::seat(w).map_or(Level::College, |t| t.games_level());
    let off = seen::offense(pos);
    let mut v: Vec<f64> = Vec::new();
    for g in w.seat_games.iter().filter(|g| g.level == level).rev().take(40) {
        for side in 0..2 {
            let most = g.stats.players[side].values().map(|l| seen::snaps(l, off)).max().unwrap_or(0);
            for (&id, l) in &g.stats.players[side] {
                let s = seen::snaps(l, off);
                if most == 0 || (s as f64) < seen::START_SHARE * most as f64 {
                    continue;
                }
                let at = super::person(w, id).is_some_and(|j| w.people[j].player.position == pos);
                if !at {
                    continue;
                }
                let (n, d) = stat.of_line(l);
                if stat.rate() {
                    if d >= 5.0 {
                        v.push(n / d);
                    }
                } else if s > 0 {
                    v.push(n / s as f64);
                }
            }
        }
    }
    if v.len() < 8 {
        // The real starter's line at his level: another league's men are
        // pros.
        return stat.fallback(Team::seat(w).map_or(Level::College, |t| t.level()));
    }
    v.sort_by(|a, b| a.same_cmp(b));
    v[v.len() / 2]
}

/// The most snaps a game on his side in your recent games (a starter's
/// load), else a typical one.
fn full_load(w: &World, i: usize) -> f64 {
    let id = w.people[i].player.id;
    let gs = seen::games(w, id, w.today.add(-seen::SEASON_DAYS), w.today, None);
    let v: Vec<u32> = gs.iter().rev().take(4).map(|g| g.most).filter(|&m| m > 0).collect();
    if v.is_empty() { 62.0 } else { v.iter().sum::<u32>() as f64 / v.len() as f64 }
}

/// The snaps a game he'll play while the bar runs: a promise he gets now
/// runs on its own snaps; one he has to earn first runs on the snaps he
/// gets now.
pub fn snaps_under(w: &World, i: usize, kind: PromiseKind, t: &Terms) -> f64 {
    let load = full_load(w, i);
    let now = share_now(w, i) * load;
    if t.by != By::Now {
        return now;
    }
    match kind {
        k if needs_passing(k) => load * 0.95,
        PromiseKind::Snaps | PromiseKind::Join(_) | PromiseKind::Recruit(1, _) => (load * 0.4).max(now),
        _ => now,
    }
}

/// What a starter's line would give him on those snaps (a rate for a rate
/// stat): what he can reach at best.
pub fn reach(w: &World, i: usize, kind: PromiseKind, t: &Terms) -> f64 {
    let pos = w.people[i].player.position;
    let r = starter_rate(w, pos, t.stat);
    if t.stat.rate() { r } else { r * snaps_under(w, i, kind, t) }
}

/// A fair bar (section 3): within what a starter's line gives on the snaps
/// he'll play; above it, or for a lower-is-better stat below it, a setup.
pub fn fair(w: &World, i: usize, kind: PromiseKind, t: &Terms) -> bool {
    let can = reach(w, i, kind, t);
    if t.stat.lower() { t.bar as f64 >= 0.85 * can } else { t.bar as f64 <= 1.1 * can }
}

/// Two bars to offer: one a starter makes on the snaps he'll play, and one
/// well above it.
pub fn bars(w: &World, i: usize, kind: PromiseKind, stat: Stat, by: By) -> (f32, f32) {
    let t = Terms { stat, by, ..Terms::default() };
    let can = reach(w, i, kind, &t);
    let round = |x: f64| {
        if stat.rate() && stat == Stat::CmpShare {
            (x * 100.0).round() / 100.0
        } else if x >= 2.0 {
            x.round()
        } else {
            (x * 2.0).round() / 2.0
        }
    };
    if stat.lower() {
        (round(can * 1.4).max(0.5) as f32, round(can * 0.4) as f32)
    } else {
        (round(can * 0.85).max(0.5) as f32, round(can * 1.7).max(1.0) as f32)
    }
}

// ---------------------------------------------------------------------------
// Making it.

/// A new promise to your player, with its belief as he hears it. Sets the
/// promise's belief, what he had before, and how he heard its condition;
/// an unfair bar costs trust as a move against the facts does (-0.03 to
/// -0.06, more with ego). Returns his belief.
pub fn hear(w: &mut World, k: usize) -> f64 {
    if w.folk.promises[k].kind == PromiseKind::Parts {
        return super::parts::hear(w, k);
    }
    let p = w.folk.promises[k].clone();
    let PromiseTo::Player(id) = p.to else { return 0.0 };
    let Some(i) = super::person(w, id) else { return 0.0 };
    let mut t = p.terms;
    t.base = base_now(w, i, p.kind);
    if t.cond == Cond::Stat {
        let ok = fair(w, i, p.kind, &t);
        t.fair = if ok { 1 } else { -1 };
        if !ok {
            let ego = w.people[i].player.personality.traits.z(Trait::Ego).clamp(0.0, 1.0) as f32;
            let q = &mut w.people[i];
            q.trust = (q.trust - 0.03 - 0.03 * ego).max(0.0);
        }
    } else if t.cond != Cond::None {
        t.fair = 1;
    }
    let b = belief_own(w, i, p.kind, &t, p.backed);
    let x = &mut w.folk.promises[k];
    x.terms = t;
    x.belief = b as f32;
    x.said = b as f32;
    b
}

/// What he had when he heard it (`Terms::base`): his touches for a word on
/// touches, else his share of the snaps.
pub fn base_now(w: &World, i: usize, kind: PromiseKind) -> f32 {
    match kind {
        PromiseKind::Touches => touches_now(w, i) as f32,
        _ => share_now(w, i) as f32,
    }
}

/// The open promise to a player made today, newest first.
pub fn fresh(w: &World, id: u32) -> Option<usize> {
    (0..w.folk.promises.len())
        .rev()
        .find(|&k| w.folk.promises[k].to == PromiseTo::Player(id) && w.folk.promises[k].kept.is_none())
}

/// The named teammate can find out (section 7): the promised player tells
/// his close friends (more with a big ego, less with professionalism), a
/// loud parent talks, or it was said in public. He loses trust, leans out
/// a little and it is on his mind. Two men promised the same spot who
/// find out both lose half their belief, and your room name drops as for a
/// broken promise. Returns what happened, in words.
pub fn spread(w: &mut World, k: usize) -> Vec<String> {
    let mut out = Vec::new();
    let p = w.folk.promises[k].clone();
    let PromiseTo::Player(id) = p.to else { return out };
    let Some(i) = super::person(w, id) else { return out };
    let t = &w.people[i].player.personality.traits;
    let loud = matches!(
        w.people[i].family.parent_style,
        crate::world::background::ParentStyle::LoudAtGames | crate::world::background::ParentStyle::SocialMedia
    );
    let tells = (0.25 + 0.15 * t.z(Trait::Ego) - 0.1 * t.z(Trait::Professionalism)
        + if loud { 0.15 } else { 0.0 }
        + if p.public { 1.0 } else { 0.0 })
    .clamp(0.05, 0.95);
    let name = w.people[i].name.clone();
    // A captaincy promised before the vote: the room hears it.
    if p.kind == PromiseKind::Captain
        && super::roll(w, 0xCA97_0BE4 ^ (k as u64) << 8 ^ p.made.0 as u64, id as u64) < tells
    {
        out.push(super::captain::heard(w, &name));
    }
    if let Some(o) = p.terms.ahead
        && let Some(j) = super::person(w, o)
        && super::roll(w, 0x0BE4 ^ (k as u64) << 8 ^ p.made.0 as u64, id as u64) < tells
    {
        let q = &mut w.people[j];
        q.trust = (q.trust - OVER_TRUST).max(0.0);
        if q.stage == Stage::College && q.cal.lean > 0.0 {
            q.cal.lean *= OVER_LEAN;
            let today = w.today;
            w.people[j].cal.lean_events.push((today, "heard his head coach promised his spot", OVER_LEAN));
        }
        super::talks::mood_event(w, o, super::talks::Reason::Benched, -0.04);
        out.push(format!("{} heard you promised {name} the snaps ahead of him.", w.people[j].name));
    }
    // Two men promised one spot.
    if needs_passing(p.kind) {
        let pos = w.people[i].player.position;
        let others: Vec<usize> = (0..w.folk.promises.len())
            .filter(|&x| x != k)
            .filter(|&x| {
                let q = &w.folk.promises[x];
                q.kept.is_none()
                    && needs_passing(q.kind)
                    && matches!(q.to, PromiseTo::Player(o) if o != id
                        && super::person(w, o).is_some_and(|j| w.people[j].player.position == pos))
            })
            .collect();
        for x in others {
            let PromiseTo::Player(o) = w.folk.promises[x].to else { continue };
            let tie = super::ties::friends(w, id).contains(&o)
                || super::ties::friends(w, id).iter().any(|f| super::ties::friends(w, o).contains(f));
            let leak = if tie { 0.6 } else { 0.15 } + if p.public { 0.4 } else { 0.0 };
            if super::roll(w, 0x7A1C ^ (x as u64) << 8 ^ k as u64, id as u64) >= leak {
                continue;
            }
            for y in [k, x] {
                let b = &mut w.folk.promises[y].belief;
                *b *= 0.5;
            }
            w.folk.mine.word(Name::Room, -0.08);
            let other = super::person(w, o).map(|j| w.people[j].name.clone()).unwrap_or_default();
            out.push(format!("{name} and {other} found out you promised them both the same spot."));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// What a game showed him.

/// The share of the snaps a promise of more of them asks for: a real role,
/// and a tenth more than he had.
pub(super) fn snaps_bar(t: &Terms) -> f64 {
    ROLE_SHARE.max(t.base as f64 + 0.1).min(0.6)
}

/// The touches a game a promise of more of them asks for: a quarter more
/// than he had, and four at least.
pub fn touches_bar(base: f32) -> u32 {
    (1.25 * f64::from(base)).max(4.0).ceil() as u32
}

/// He got what you promised in a game: 1, half (the man ahead was hurt),
/// or nothing.
fn got(kind: PromiseKind, t: &Terms, g: &seen::Game) -> f64 {
    let share = g.share();
    let ok = match kind {
        PromiseKind::Start | PromiseKind::Join(0) | PromiseKind::Place(0) | PromiseKind::Recruit(0, _) => {
            g.started() && g.mate.is_none_or(|m| g.snaps() >= m.0)
        }
        PromiseKind::Snaps => share >= snaps_bar(t),
        PromiseKind::Join(_) | PromiseKind::Recruit(1, _) | PromiseKind::Place(1) => share >= ROLE_SHARE,
        PromiseKind::Touches => g.touches() >= touches_bar(t.base),
        _ => share > 0.0,
    };
    if !ok {
        return 0.0;
    }
    // He knows it was the injury: playing then counts as half kept.
    if g.mate.is_some_and(|m| m.1) { 0.5 } else { 1.0 }
}

/// Promises judged over the games (section 7): playing time in its kinds.
pub fn over_games(kind: PromiseKind) -> bool {
    matches!(
        kind,
        PromiseKind::Start
            | PromiseKind::Snaps
            | PromiseKind::Touches
            | PromiseKind::Join(_)
            | PromiseKind::Place(0)
            | PromiseKind::Place(1)
            | PromiseKind::Recruit(0, _)
            | PromiseKind::Recruit(1, _)
    ) || usage_kind(kind)
}

/// A promise on how you'll use him (`usage`): your player's or a signed
/// recruit's.
pub fn usage_kind(kind: PromiseKind) -> bool {
    matches!(kind, PromiseKind::Usage | PromiseKind::Recruit(super::pledge::USAGE, _))
}

/// The style of football a promise is about ("we'll blitz more"), when it
/// is about one.
fn style_of(p: &Promise) -> Option<super::usage::Usage> {
    p.terms.usage.filter(|u| usage_kind(p.kind) && u.what == super::usage::What::Style)
}

/// A usage promise's game: 1 kept, 0 not, None when the game says nothing
/// (a share with no chances in it).
pub(crate) fn got_usage(w: &World, t: &Terms, g: &seen::Game, id: u32) -> Option<f64> {
    let u = t.usage?;
    let sg = w.seat_games.get(g.at)?;
    let played = g.line.is_some() && g.snaps() + g.line.as_ref().map_or(0, |l| l.snaps_st) > 0;
    // A game kept as a box score only (high school): its per-game counts
    // (lane N2), nothing for a term with a situation.
    if sg.stats.plays.is_empty() {
        let mates = &sg.stats.players[g.side];
        let c = u.box_count(mates, id)?;
        if !played && !u.team() {
            return Some(if u.most { 1.0 } else { 0.0 });
        }
        return u.judge(c).map(|k| if k { 1.0 } else { 0.0 });
    }
    u.game(&sg.stats.plays, g.side, id, played).map(|k| if k { 1.0 } else { 0.0 })
}

/// A "never" term broken in one of these games (the kicker's field goal
/// line: one punt from inside it breaks it).
fn never_broken(w: &World, t: &Terms, gs: &[seen::Game], id: u32) -> bool {
    t.usage.is_some_and(|u| u.never()) && gs.iter().any(|g| got_usage(w, t, g, id) == Some(0.0))
}

/// Whether he met his condition today, on the games from the promise's
/// window to now.
pub fn cond_now(w: &World, i: usize, p: &Promise) -> Option<bool> {
    cond_met(w, i, p, &window(w, p, w.today))
}

/// Whether he met his condition, from what you both can see (None while it
/// can't be told yet: fewer than two games for a stat line).
pub fn cond_met(w: &World, i: usize, p: &Promise, games: &[seen::Game]) -> Option<bool> {
    let t = &p.terms;
    let q = &w.people[i];
    match t.cond {
        Cond::None => Some(true),
        Cond::Stat => {
            let played: Vec<&StatLine> = games.iter().filter(|g| !g.hurt).filter_map(|g| g.line.as_ref()).collect();
            if played.len() < 2 {
                return None;
            }
            let (n, d) = played.iter().map(|l| t.stat.of_line(l)).fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
            if d <= 0.0 {
                return Some(false);
            }
            let v = n / d;
            Some(if t.stat.lower() { v <= t.bar as f64 } else { v >= t.bar as f64 })
        }
        // His word, as your staff's sheet has it. Without one (he never
        // said yes to it), what he shows in practice.
        Cond::Work if crate::training::word::held(w, q.player.id, p.made).is_some() => {
            crate::training::word::held(w, q.player.id, p.made).flatten()
        }
        Cond::Practice | Cond::Work => {
            // He has to have had the work to earn it (lane MT2, section 2.6
            // of the talk design: the old read passed him with nobody ahead
            // and fell back on the two men's overall): his healthy weeks in
            // a practice group since you said it. None of them yet, and
            // nothing can be told.
            let id = q.player.id;
            let worked: Vec<u8> = seen::weeks(w, id)
                .into_iter()
                .filter(|x| x.0 >= p.made && !seen::hurt_on(w, id, x.0))
                .map(|x| x.1)
                .collect();
            if worked.is_empty() {
                return None;
            }
            // Your staff's call: his work in practice against the man he
            // has to pass (the block's grades), else where your staff put
            // him in practice: with the ones half his weeks or more.
            let grade = |id: u32| {
                w.training.grades.iter().find(|x| x.0 == id).filter(|x| x.2 > 0).map(|x| (x.1 / x.2 as f32) as f64)
            };
            let other = rival(w, i, t).or_else(|| seen::ahead(w, i).first().copied());
            let Some(o) = other.and_then(|o| super::person(w, o)) else { return Some(true) };
            let ones = worked.iter().filter(|g| **g == crate::training::seat::GROUP_ONES).count();
            Some(match (grade(id), grade(w.people[o].player.id)) {
                (Some(a), Some(b)) => a >= b,
                _ => ones * 2 >= worked.len(),
            })
        }
        Cond::Conduct => Some(
            !super::offfield::since(w, q.player.id, p.made)
                && !w.folk.rules.rulings.iter().any(|r| r.id == q.player.id && r.date >= p.made),
        ),
        Cond::Grades => Some(!q.cal.spring_ineligible && !q.cal.fall_ineligible),
        Cond::Weight => {
            if w.today < w.dates.fall_camp && p.made < w.dates.fall_camp {
                return None;
            }
            // No number said: nothing to weigh him against.
            if t.lbs > 0.0 && t.bar <= 0.0 {
                return None;
            }
            let lbs = q.player.body.weight as f32;
            Some((lbs - t.bar).abs() <= 3.0 || weight_toward(q, t))
        }
        Cond::Health => Some(!seen::hurt_on(w, q.player.id, w.today)),
    }
}

/// A weight condition is met past the mark in the direction asked (down
/// for a man asked to lose it, up for one asked to gain): from what he
/// weighed when you said it, else (a promise from before that was kept) by
/// his spot.
fn weight_toward(q: &Person, t: &Terms) -> bool {
    let (lbs, bar) = (q.player.body.weight as f32, t.bar);
    if t.lbs > 0.0 {
        return if bar >= t.lbs { lbs >= bar } else { lbs <= bar };
    }
    let ideal_heavy = matches!(q.player.position, Position::OT | Position::IOL | Position::DT);
    if ideal_heavy { lbs >= bar } else { lbs <= bar }
}

/// The games in a promise's window so far: from its date to today (or its
/// due day), with the named teammate's snaps.
fn window(w: &World, p: &Promise, to: Date) -> Vec<seen::Game> {
    let PromiseTo::Player(id) = p.to else { return Vec::new() };
    let from = opens(w, p.made, p.terms.by);
    let ahead = super::person(w, id).and_then(|i| rival(w, i, &p.terms));
    seen::games(w, id, from, to, ahead)
}

/// What he sees of an open promise today.
pub fn state(w: &World, p: &Promise) -> State {
    if p.kind == PromiseKind::Parts {
        return super::parts::judge::state(w, p);
    }
    let PromiseTo::Player(id) = p.to else { return State::Waiting };
    let Some(i) = super::person(w, id) else { return State::Waiting };
    if !over_games(p.kind) {
        return State::Waiting;
    }
    let team_term = p.terms.usage.is_some_and(|u| u.team());
    if !team_term && (p.terms.cond == Cond::Health || p.kind != PromiseKind::Touches) && seen::hurt_on(w, id, w.today) {
        return State::Paused;
    }
    if let Some(u) = style_of(p) {
        return match super::usage::style_kept(w, &u, opens(w, p.made, p.terms.by), w.today) {
            None => State::Waiting,
            Some((true, _)) => State::OnTrack,
            Some(_) => State::Behind,
        };
    }
    let gs = window(w, p, w.today);
    if usage_kind(p.kind) {
        if never_broken(w, &p.terms, &gs, id) {
            return State::Behind;
        }
        let Some(k) = gs.iter().rev().filter(|g| !g.hurt).find_map(|g| got_usage(w, &p.terms, g, id)) else {
            return State::Waiting;
        };
        return if k > 0.0 { State::OnTrack } else { State::Behind };
    }
    let Some(last) = gs.iter().rev().find(|g| !g.hurt) else { return State::Waiting };
    let met = cond_met(w, i, p, &gs);
    if got(p.kind, &p.terms, last) > 0.0 {
        return if met == Some(false) && p.terms.cond == Cond::Stat { State::Missed } else { State::OnTrack };
    }
    match met {
        Some(false) => State::Missed,
        Some(true) if p.terms.cond != Cond::None => State::Owed,
        _ => State::Behind,
    }
}

// ---------------------------------------------------------------------------
// The week (section 4, "How it moves"; section 6).

/// Each Monday: every open promise to your players moves a quarter of the
/// way toward what the week showed him, his trust a fifth as much; behind
/// two straight weeks or owed a week, he comes to you; his own deadline
/// passed with nothing, his lean jumps.
pub fn week(w: &mut World, d: Date) {
    if w.seat.is_none() {
        return;
    }
    let open: Vec<usize> = (0..w.folk.promises.len())
        .filter(|&k| w.folk.promises[k].kept.is_none() && matches!(w.folk.promises[k].to, PromiseTo::Player(_)))
        .collect();
    for k in open {
        let p = w.folk.promises[k].clone();
        let PromiseTo::Player(id) = p.to else { continue };
        let Some(i) = super::person(w, id) else { continue };
        // A promise from before lane P1: he hears it now.
        if p.belief == 0.0 && p.kind != PromiseKind::Parts {
            let b = belief_own(w, i, p.kind, &p.terms, p.backed) as f32;
            w.folk.promises[k].belief = b;
            w.folk.promises[k].said = b;
        }
        let st = state(w, &w.folk.promises[k]);
        // A "never" term broken this week is judged today.
        if usage_kind(p.kind) && never_broken(w, &p.terms, &window(w, &p, w.today), id) && p.due > d {
            w.folk.promises[k].due = d;
        }
        let x = &mut w.folk.promises[k];
        x.state = st as u8;
        match st {
            State::Behind => {
                x.behind = x.behind.saturating_add(1);
                x.owed = 0;
            }
            State::Owed => {
                x.owed = x.owed.saturating_add(1);
                x.behind = 0;
            }
            _ => {
                x.behind = 0;
                x.owed = 0;
            }
        }
        if let Some(target) = st.pull() {
            let b = x.belief as f64;
            let nb = b + WEEK_STEP * (target - b);
            x.belief = nb as f32;
            let q = &mut w.people[i];
            q.trust = (q.trust + (TRUST_SHARE * (nb - b)) as f32).clamp(0.0, 1.0);
        }
        // His own deadline.
        if let Some(by) = w.folk.promises[k].his_by
            && by <= d
        {
            w.folk.promises[k].his_by = None;
            if st != State::OnTrack && w.people[i].stage == Stage::College {
                let q = &mut w.people[i];
                q.cal.lean = (q.cal.lean.max(0.05) * DEADLINE_LEAN).min(1.0);
                q.cal.lean_events.push((d, "his own deadline on your promise passed", DEADLINE_LEAN));
                let text = format!("{} told you he'd look elsewhere if he didn't have it by now.", q.name);
                super::note(w, "talk", "Your promises".into(), text, None);
            }
        }
        // He comes to you.
        let x = &w.folk.promises[k];
        let comes = x.behind >= BEHIND_WEEKS || x.owed >= OWED_WEEKS;
        if comes && x.came.is_none_or(|c| c.days_to(d) >= 21) && !super::talks::has_open_talk(w, id) {
            w.folk.promises[k].came = Some(d);
            super::talks::promise_asks(w, i, d);
        }
    }
    w.folk.mine.fade_week();
}

// ---------------------------------------------------------------------------
// Judging (section 7).

/// What a promise came to on its day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    Kept,
    /// Broken, by the share missed (0-1].
    Broken(f64),
    /// He missed his condition: you are released, as far as he sees it.
    /// The share of the cost that still holds (a practice call he thinks
    /// unfair).
    Released(f64),
    /// Nothing to judge: hurt all its term, or he left on his own.
    Lapsed,
}

/// Judges a promise over its games, when it is one of those kinds.
pub fn judge(w: &World, p: &Promise) -> Option<Verdict> {
    // A captaincy is judged on the captains your room named.
    if p.kind == PromiseKind::Captain {
        let PromiseTo::Player(id) = p.to else { return None };
        let i = super::person(w, id)?;
        return Some(super::captain::verdict(w, p, i));
    }
    if !over_games(p.kind) {
        return None;
    }
    let PromiseTo::Player(id) = p.to else { return None };
    let i = super::person(w, id)?;
    // The team's football is judged over all its games together.
    if let Some(u) = style_of(p) {
        return Some(match super::usage::style_kept(w, &u, opens(w, p.made, p.terms.by), p.due.min(w.today)) {
            None => Verdict::Lapsed,
            Some((true, _)) => Verdict::Kept,
            Some((false, short)) => Verdict::Broken(short),
        });
    }
    let gs = window(w, p, p.due.min(w.today));
    if usage_kind(p.kind) {
        // A "never" term breaks on its first broken game; the rest are
        // kept in 3 of every 4 healthy games that say anything (a team
        // term reads every game: his health doesn't change your punts).
        if never_broken(w, &p.terms, &gs, id) {
            return Some(Verdict::Broken(1.0));
        }
        let team_term = p.terms.usage.is_some_and(|u| u.team());
        let said: Vec<f64> =
            gs.iter().filter(|g| team_term || !g.hurt).filter_map(|g| got_usage(w, &p.terms, g, id)).collect();
        if said.is_empty() {
            return Some(Verdict::Lapsed);
        }
        let r = said.iter().sum::<f64>() / said.len() as f64;
        return Some(if r >= KEPT_SHARE { Verdict::Kept } else { Verdict::Broken((1.0 - r).clamp(0.0, 1.0)) });
    }
    let healthy: Vec<&seen::Game> = gs.iter().filter(|g| !g.hurt).collect();
    if healthy.is_empty() {
        return Some(Verdict::Lapsed);
    }
    let r = healthy.iter().map(|g| got(p.kind, &p.terms, g)).sum::<f64>() / healthy.len() as f64;
    // He got it: kept, whatever his condition came to.
    if r >= KEPT_SHARE {
        return Some(Verdict::Kept);
    }
    let met = cond_met(w, i, p, &gs);
    let share = (1.0 - r).clamp(0.0, 1.0);
    if met == Some(false) {
        // A stat, his conduct, his grades, his weight: plain, released in
        // full. A practice call rests on his belief that you judged fairly.
        let holds = if p.terms.cond == Cond::Practice { share * (1.0 - p.belief as f64) } else { 0.0 };
        return Some(Verdict::Released(holds));
    }
    Some(Verdict::Broken(share))
}

/// What keeping a promise pays: trust +0.10 x (2 - his belief when you said
/// it), up to +0.2 from a doubter.
pub fn kept_trust(said: f32) -> f32 {
    let said = if said <= 0.0 { 1.0 } else { said };
    0.10 * (2.0 - said.clamp(0.0, 1.0))
}

/// What breaking it costs, as a share of the old cost: 0.4 + 0.6 x his
/// belief, times the share missed.
pub fn broken_scale(belief: f32, share: f64) -> f32 {
    let b = if belief <= 0.0 { 1.0 } else { belief.clamp(0.0, 1.0) };
    (0.4 + 0.6 * b) * share as f32
}

/// The names a promise to this person reaches: your room for your players
/// (and the agents in the NFL); the trail for recruits and transfers.
pub fn audiences(w: &World, p: &Promise) -> Vec<Name> {
    let pro = match p.to {
        PromiseTo::Player(id) => super::person(w, id).is_some_and(|i| w.people[i].stage == Stage::Pro),
        _ => false,
    };
    let mut v = vec![Name::Room];
    if pro {
        v.push(Name::Agents);
    }
    if matches!(p.kind, PromiseKind::Recruit(..) | PromiseKind::Join(_)) {
        v.push(Name::Trail);
    }
    v
}

// ---------------------------------------------------------------------------
// The portal meeting (section 8).

/// Playing time's weight among his wants: 1 first, 0.6 second, 0.35 third,
/// 0.15 otherwise.
pub fn time_weight(p: &Person) -> f64 {
    let wn = &p.family.own_wants;
    let me = wn.playing_time;
    let above =
        [wn.money, wn.close_to_home, wn.academics, wn.development, wn.prestige].iter().filter(|&&x| x > me).count();
    match above {
        0 => 1.0,
        1 => 0.6,
        2 => 0.35,
        _ => 0.15,
    }
}

/// What a promise adds over the role he sees now: a start to a backup 1.0,
/// to a rotation player 0.6, to a starter 0.15; a role to a backup 0.6, to
/// a rotation player 0.2, to a starter 0.
pub fn adds(w: &World, i: usize, kind: PromiseKind) -> f64 {
    let first = seen::starter(w, i);
    let share = share_now(w, i);
    let role = if first {
        PlayingTime::Starter
    } else if share >= ROLE_SHARE {
        PlayingTime::Rotation
    } else {
        PlayingTime::Backup
    };
    let start = needs_passing(kind);
    match (start, role) {
        (true, PlayingTime::Starter) => 0.15,
        (true, PlayingTime::Rotation) => 0.6,
        (true, _) => 1.0,
        (false, PlayingTime::Starter) => 0.0,
        (false, PlayingTime::Rotation) => 0.2,
        _ => 0.6,
    }
}

/// The portal meeting's pull, 0 to 0.5: 0.5 x weight x adds x belief. A
/// fair condition lowers it a little (a sure thing is worth more than a
/// chance).
pub fn portal_pull(w: &World, i: usize, p: &Promise) -> f64 {
    if p.kind == PromiseKind::Parts {
        return super::parts::pull(w, p);
    }
    let cond = if p.terms.cond != Cond::None { 0.85 } else { 1.0 };
    pull_of(w, i, p.kind, p.belief as f64, cond)
}

/// The portal meeting's pull of a plain promise not made yet, at this
/// belief (sanity check J1: your staff's forecast, read only).
pub fn pull_if(w: &World, i: usize, kind: PromiseKind, belief: f64) -> f64 {
    pull_of(w, i, kind, belief, 1.0)
}

fn pull_of(w: &World, i: usize, kind: PromiseKind, belief: f64, cond: f64) -> f64 {
    (PULL_CAP * time_weight(&w.people[i]) * adds(w, i, kind) * belief * cond).clamp(0.0, PULL_CAP)
}

/// His belief in a plain promise of this kind were you to make it now, as
/// [`hear`] sets it (sanity check J1: your staff's forecast, read only).
pub fn belief_if(w: &World, i: usize, kind: PromiseKind) -> f64 {
    let t = Terms {
        base: match kind {
            PromiseKind::Touches => touches_now(w, i) as f32,
            _ => share_now(w, i) as f32,
        },
        ..Terms::default()
    };
    belief_own(w, i, kind, &t, 0)
}

/// A playing-time promise: the kinds the portal meeting reads by what they
/// add.
pub fn playing_time(kind: PromiseKind) -> bool {
    matches!(
        kind,
        PromiseKind::Start | PromiseKind::Snaps | PromiseKind::Touches | PromiseKind::Place(0) | PromiseKind::Place(1)
    )
}

/// Weight of playing time for a recruit's camp (section 9).
pub fn time_care(p: &Person, ear: Ear) -> f64 {
    super::claims::group_cares(p, ear)[Group::PlayingTime as usize] as f64
}

// ---------------------------------------------------------------------------
// The NFL (question 3): a club's free agency start promise is judged on his
// starts in its first 4 games.

/// He started 3 of every 4 of his club's games he dressed for, from his
/// own season row (`ProSeason`: games and the starts he saw, on for half
/// the most snaps on his side, which every NFL game on the engine writes
/// whether or not the world counts the Data section's tallies, so a
/// tallying world judges exactly as one that doesn't). Never the club's
/// listed starters, the chart he never sees; a row from
/// before keeps only those. None while he hasn't dressed for the club this
/// season. A season on the stand-in has no games, only its year-end rule
/// that the chart's heads started (`season_end`), so that rule judges it.
pub fn nfl_start_kept(w: &World, i: usize, club: usize) -> Option<bool> {
    let year = w.year;
    if !w.options.nfl_on_engine(year) {
        let pos = w.people[i].player.position;
        return Some(
            w.clubs[club]
                .depth
                .get(pos.index())
                .is_some_and(|d| d.iter().take(crate::league::depth_slots(pos).starters).any(|&j| j == i)),
        );
    }
    let s = w.people[i].pro.as_ref()?.seasons.iter().rev().find(|s| s.year == year)?;
    if s.team != Some(club) || s.games == 0 {
        return None;
    }
    let starts = s.field_starts.unwrap_or(s.starts);
    Some(starts as f64 >= KEPT_SHARE * s.games.min(4) as f64)
}

// ---------------------------------------------------------------------------
// Where a promise stands (sanity check seed 402, hands-on J5): your ledger
// and his page show each open promise's state, why, the test it is judged
// by and the days it is read and judged.

/// Where an open promise stands today.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub state: State,
    /// What anyone could see that puts it there, with its days: facts, not
    /// a verdict. Empty when there is nothing to tell yet.
    pub why: String,
    /// The test it is judged by (`test_words`).
    pub test: String,
    /// The Monday read it stands on, for one read over his games (`week`).
    pub read: Option<Date>,
    /// The next Monday read, when one comes before its day.
    pub next: Option<Date>,
}

/// Where an open promise stands. One judged over his games shows the state
/// its Monday read keeps (`week`, `Promise::state`), the state his talk,
/// his sheet and your staff's warnings read, with why from the games that
/// read saw. One judged only on its day shows its own test read today
/// (`day_read`).
pub fn standing(w: &World, p: &Promise) -> Standing {
    if p.kind == PromiseKind::Parts {
        return super::parts::judge::standing(w, p);
    }
    let test = test_words(w, p);
    if read_weekly(p) {
        let (read, next) = reads(w, p);
        let state = State::of(p.state);
        Standing { state, why: weekly_why(w, p, state, read), test, read, next }
    } else {
        let (state, why) = day_read(w, p);
        Standing { state, why, test, read: None, next: None }
    }
}

/// Read each Monday (`week`): a promise to a player, judged over his games.
fn read_weekly(p: &Promise) -> bool {
    matches!(p.to, PromiseTo::Player(_)) && over_games(p.kind)
}

/// The Monday read a promise stands on, and the next one before its day.
/// The read runs at practice (`talks::day`), so until Monday's practice a
/// promise stands on the Monday before. No read for one made since.
fn reads(w: &World, p: &Promise) -> (Option<Date>, Option<Date>) {
    use crate::calendar::Weekday;
    let read_today = w.today.weekday() == Weekday::Mon && w.played > crate::world::clock::hour::PRACTICE;
    let mut last = if read_today { w.today } else { w.today.add(-1) };
    while last.weekday() != Weekday::Mon {
        last = last.add(-1);
    }
    let mut next = if read_today { w.today.add(1) } else { w.today };
    while next.weekday() != Weekday::Mon {
        next = next.add(1);
    }
    ((last >= p.made).then_some(last), (next < p.due).then_some(next))
}

/// His name, plain.
fn name_of(w: &World, id: u32) -> Option<String> {
    super::person(w, id).map(|i| w.people[i].name.clone())
}

/// "3 of every 4": the share a promise over games keeps (`KEPT_SHARE`).
fn kept_share_words() -> String {
    format!("{} of every 4", (KEPT_SHARE * 4.0).round() as i32)
}

/// A promise of his place to a man who isn't on your team: a recruit who
/// signed and hasn't come yet, or a man who left (his promise closes on
/// its day, `talks::lapsed`).
fn not_here(w: &World, p: &Promise) -> Option<String> {
    let id = super::talks::of_his_place(p)?;
    let team = Team::seat(w)?;
    let Some(i) = super::person(w, id) else { return Some("He's no longer on your team.".into()) };
    if team.roster(w).contains(&i) {
        return None;
    }
    let q = &w.people[i];
    let coming = matches!(p.kind, PromiseKind::Recruit(..)) && q.college.is_none() && q.stage == Stage::HighSchool;
    Some(if coming { "He hasn't arrived yet." } else { "He's no longer on your team." }.into())
}

/// A game in a row: "against Ohio State on 4 Oct".
fn against(w: &World, g: &seen::Game) -> String {
    let opp = w.seat_games.get(g.at).map_or("", |s| s.names[1 - g.side].as_str());
    format!("against {opp} on {}", crate::calendar::short_text_from(g.date, w.today))
}

/// What he got in one game, as the box shows it: his snaps of the most on
/// his side (and the named man's), his touches, or whether he kicked.
fn game_line(w: &World, p: &Promise, g: &seen::Game) -> String {
    let at = against(w, g);
    if p.kind == PromiseKind::Touches {
        return format!("{} touches {at}", g.touches());
    }
    if g.kicks {
        return if g.snaps() > 0 { format!("He kicked {at}") } else { format!("He didn't kick {at}") };
    }
    let mut s = format!("{} of {} snaps {at}", g.snaps(), g.most);
    if let (Some((m, hurt)), Some(name)) = (g.mate, p.terms.ahead.and_then(|x| name_of(w, x))) {
        s.push_str(&if hurt { format!(", {name} out hurt") } else { format!(", {name} {m}") });
    }
    s
}

/// His count so far, in the promise's own words.
fn tally_words(kind: PromiseKind, n: usize, of: usize) -> String {
    let did = match kind {
        PromiseKind::Start | PromiseKind::Join(0) | PromiseKind::Place(0) | PromiseKind::Recruit(0, _) => "Started",
        PromiseKind::Snaps => "Had his share of the snaps",
        PromiseKind::Touches => "Had his touches",
        _ => "Had a real role",
    };
    format!("{did} in {n} of his {of} games so far.")
}

/// Why a promise read over his games stands where it does: from the
/// games before its read's day (a Monday night game comes after the read),
/// the last healthy one and his count so far, then his condition.
fn weekly_why(w: &World, p: &Promise, st: State, read: Option<Date>) -> String {
    let PromiseTo::Player(id) = p.to else { return String::new() };
    let mut out: Vec<String> = not_here(w, p).into_iter().collect();
    let Some(r) = read else { return out.join(" ") };
    if st == State::Paused {
        out.push(format!(
            "He was hurt on {}: it waits until he's cleared.",
            crate::calendar::short_text_from(r, w.today)
        ));
    }
    let from = opens(w, p.made, p.terms.by);
    if from >= r {
        out.push(format!("His games count from {}.", crate::calendar::short_text_from(from, w.today)));
        return out.join(" ");
    }
    if let Some(u) = style_of(p) {
        let (c, games) = super::usage::style_played(w, &u, from, r.add(-1));
        out.push(if c.of > 0.0 {
            let s = if games == 1 { "" } else { "s" };
            format!("{}% so far, over {games} game{s}.", (100.0 * c.n / c.of).round() as i32)
        } else {
            "No game has tested it yet.".into()
        });
        return out.join(" ");
    }
    let gs = seen::games(w, id, from, r.add(-1), p.terms.ahead);
    if usage_kind(p.kind) {
        let team_term = p.terms.usage.is_some_and(|u| u.team());
        let said: Vec<(&seen::Game, bool)> = gs
            .iter()
            .filter(|g| team_term || !g.hurt)
            .filter_map(|g| got_usage(w, &p.terms, g, id).map(|k| (g, k > 0.0)))
            .collect();
        match said.last() {
            None => out.push("No game has tested it yet.".into()),
            Some(_) if p.terms.usage.is_some_and(|u| u.never()) => match said.iter().find(|x| !x.1) {
                Some((g, _)) => out.push(format!("Broken {}.", against(w, g))),
                None => out.push(format!("Kept in all {} games that tested it so far.", said.len())),
            },
            Some(&(g, k)) => {
                out.push(format!("{} {}.", if k { "Kept" } else { "Not kept" }, against(w, g)));
                let n = said.iter().filter(|x| x.1).count();
                out.push(format!("Kept in {n} of the {} games that tested it so far.", said.len()));
            }
        }
        return out.join(" ");
    }
    let healthy: Vec<&seen::Game> = gs.iter().filter(|g| !g.hurt).collect();
    let Some(last) = healthy.last() else {
        out.push("No game for him yet.".into());
        return out.join(" ");
    };
    out.push(format!("{}.", game_line(w, p, last)));
    let n = healthy.iter().filter(|g| got(p.kind, &p.terms, g) > 0.0).count();
    out.push(tally_words(p.kind, n, healthy.len()));
    let halves = healthy
        .iter()
        .filter(|g| {
            let x = got(p.kind, &p.terms, g);
            x > 0.0 && x < 1.0
        })
        .count();
    if halves > 0
        && let Some(m) = p.terms.ahead.and_then(|x| name_of(w, x))
    {
        out.push(format!("{halves} of them with {m} out hurt, which count half."));
    }
    if let Some(i) = super::person(w, id)
        && let Some(c) = cond_why(w, p, i, &gs)
    {
        out.push(c);
    }
    out.join(" ")
}

/// His condition in words.
fn cond_words(w: &World, t: &Terms) -> String {
    match t.cond {
        Cond::None => String::new(),
        Cond::Stat => t.stat.words(t.bar),
        Cond::Practice => match t.ahead.and_then(|m| name_of(w, m)) {
            Some(m) => format!("winning it in practice over {m}"),
            None => "winning it in practice".into(),
        },
        Cond::Conduct => "no team rule broken and no arrest".into(),
        Cond::Grades => "staying eligible".into(),
        Cond::Weight => format!("{} lb by camp", t.bar.round() as i32),
        Cond::Health => "being cleared to play".into(),
        Cond::Work => "keeping his word on his own work".into(),
    }
}

/// Where his condition stands, from the same games (`cond_met`), with his
/// own number for a stat line.
fn cond_why(w: &World, p: &Promise, i: usize, gs: &[seen::Game]) -> Option<String> {
    let t = &p.terms;
    if t.cond == Cond::None {
        return None;
    }
    let so_far = match cond_met(w, i, p, gs) {
        Some(true) => "met so far",
        Some(false) => "missed so far",
        None => "too early to tell",
    };
    let number = (t.cond == Cond::Stat)
        .then(|| {
            let lines: Vec<&StatLine> = gs.iter().filter(|g| !g.hurt).filter_map(|g| g.line.as_ref()).collect();
            let (n, d) = lines.iter().map(|l| t.stat.of_line(l)).fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
            (lines.len() >= 2 && d > 0.0).then(|| {
                let v = n / d;
                if t.stat == Stat::CmpShare { format!("{}%", (v * 100.0).round() as i32) } else { format!("{v:.1}") }
            })
        })
        .flatten();
    Some(match number {
        Some(v) => format!("His condition, {}: {v} so far, {so_far}.", cond_words(w, t)),
        None => format!("His condition, {}: {so_far}.", cond_words(w, t)),
    })
}

/// How a promise judged only on its day is tested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DayTest {
    /// Kept by holding things as they are: you stay, his position and his
    /// place, a clean program, a booster's pass, his say in hires, his
    /// name on a building.
    Hold,
    /// Kept by doing something by its day: a contract, a raise, his work,
    /// a recruit's first game and his games past a redshirt, a booster's
    /// kid's look and his old school's prospects.
    Do,
    /// Settled by an event on its day: the draft, help that starts the
    /// opener, the captains' vote, the rival game, a winning season, the
    /// collective's money.
    Event,
}

fn day_test(kind: PromiseKind) -> DayTest {
    use super::cast::Want;
    use super::pledge::Kind as R;
    match kind {
        PromiseKind::Stay
        | PromiseKind::Position(_)
        | PromiseKind::Place(_)
        | PromiseKind::Booster(Want::Clean | Want::Access | Want::SayInHires | Want::Building) => DayTest::Hold,
        PromiseKind::Recruit(k, _) => match R::of(k) {
            Some(R::Position) => DayTest::Hold,
            Some(R::Early | R::NoRedshirt) => DayTest::Do,
            _ => DayTest::Event,
        },
        PromiseKind::Contract
        | PromiseKind::Raise
        | PromiseKind::Work(_)
        | PromiseKind::Move(_)
        | PromiseKind::Booster(Want::SayOnPlayer | Want::OldSchool) => DayTest::Do,
        _ => DayTest::Event,
    }
}

/// A promise judged only on its day, read today by the test its day runs
/// (`talks::kept`): one kept by holding things as they are is on track
/// while it holds and behind once it doesn't; one kept by doing something
/// is on track once done and waits until then; one an event settles waits
/// for its day. A promise of his place to a man not on your team waits.
fn day_read(w: &World, p: &Promise) -> (State, String) {
    if let Some(gone) = not_here(w, p) {
        return (State::Waiting, gone);
    }
    let test = day_test(p.kind);
    if test == DayTest::Event {
        return (State::Waiting, String::new());
    }
    let now = super::talks::kept(w, p);
    match (test, now) {
        (_, true) => (State::OnTrack, done_words(p)),
        // Under way, he sees it coming.
        _ if let (PromiseTo::Player(id), Some(pos)) = (p.to, p.kind.spot())
            && super::talks::learning(w, id, pos) =>
        {
            (State::OnTrack, "He's learning it: the move is on his practice plan.".into())
        }
        (DayTest::Hold, false) => (State::Behind, broken_words(w, p)),
        _ => (State::Waiting, String::new()),
    }
}

/// What a promise judged on its day already has, in a line.
fn done_words(p: &Promise) -> String {
    use super::cast::Want;
    use super::pledge::Kind as R;
    match p.kind {
        PromiseKind::Contract if p.shape.is_some() => "The school pays him what you said.".into(),
        PromiseKind::Contract => "A new contract is signed.".into(),
        PromiseKind::Raise => "He has his raise.".into(),
        PromiseKind::Work(k) => {
            let mut s = super::talks::work_words(k);
            if let Some(c) = s.get_mut(0..1) {
                c.make_ascii_uppercase();
            }
            format!("{s} is on his plan.")
        }
        PromiseKind::Move(pos) => format!("He plays {} now.", spot_name(pos)),
        PromiseKind::Recruit(k, _) if R::of(k) == Some(R::Early) => "He has played for you.".into(),
        PromiseKind::Recruit(k, _) if R::of(k) == Some(R::NoRedshirt) => "He has played past a redshirt.".into(),
        PromiseKind::Booster(Want::SayOnPlayer) => "The kid he named has had his look.".into(),
        PromiseKind::Booster(Want::OldSchool) => "His old school's best prospects have heard from you.".into(),
        _ => String::new(),
    }
}

/// A position by its index, as people say it.
fn spot_name(pos: u8) -> &'static str {
    super::claims::words::spot(Position::ALL[pos as usize % crate::positions::POSITION_COUNT])
}

/// What breaks a promise kept by holding things as they are, as it stands.
fn broken_words(w: &World, p: &Promise) -> String {
    use super::cast::Want;
    let spot_now = |id: u32| {
        super::person(w, id)
            .map(|i| format!("He plays {} now.", super::claims::words::spot(w.people[i].player.position)))
    };
    match (p.to, p.kind) {
        (_, PromiseKind::Booster(Want::Clean)) => Team::seat(w)
            .and_then(|t| super::backers::first_case(w, t, p.made))
            .map(|(id, d, what)| {
                format!(
                    "{}: {what}, {}.",
                    name_of(w, id).unwrap_or_else(|| "One of your players".into()),
                    crate::calendar::short_text_from(d, w.today)
                )
            })
            .unwrap_or_default(),
        (PromiseTo::Player(id), PromiseKind::Position(_) | PromiseKind::Recruit(..)) => {
            spot_now(id).unwrap_or_default()
        }
        (_, PromiseKind::Stay) => "You've left this job.".into(),
        _ => String::new(),
    }
}

/// The games a first-year redshirt of yours may play this season and keep
/// his year (`eligibility::free_games`).
fn seat_free_games(w: &World) -> u32 {
    let division = crate::world::front_office::program(w).map(|j| w.programs[j].division);
    division.map_or(0, |d| crate::world::eligibility::free_games(w.dates.season, d, true))
}

/// The test a promise is judged by, in words: what its day reads (`judge`,
/// `talks::kept`). The day itself is on the row beside it.
pub fn test_words(w: &World, p: &Promise) -> String {
    use super::cast::Want;
    use super::pledge::Kind as R;
    if read_weekly(p) {
        return games_test(w, p);
    }
    let spot = |pos: u8| super::claims::words::spot(Position::ALL[pos as usize % crate::positions::POSITION_COUNT]);
    match p.kind {
        // A college man's money (custom promises lane PW3): its part's test.
        PromiseKind::Contract if p.shape.is_some() => p
            .shape
            .as_deref()
            .and_then(|s| s.parts.first())
            .map_or_else(String::new, |x| {
                format!("{}.", crate::text::upper_first(&super::parts::catalogue::part_words(w, p.to, x)))
            }),
        PromiseKind::Contract => "A new contract signed by its day.".into(),
        PromiseKind::Stay => "You're still in this job on its day. Taking another job breaks it that day.".into(),
        PromiseKind::Raise => "A raise or a new title for him by its day.".into(),
        PromiseKind::Place(_) => "He's still on your team on its day.".into(),
        PromiseKind::Position(pos) => format!("He's still at {} on its day.", spot(pos)),
        PromiseKind::Move(pos) => format!(
            "He plays {} by its day. A move he's still learning then has until he finishes it.",
            spot(pos)
        ),
        PromiseKind::Recruit(k, pos) => match R::of(k) {
            Some(R::Position) => format!("He plays {} at the end of his first season.", spot(pos)),
            Some(R::Early) => "He plays in a game for you by his fourth.".into(),
            Some(R::NoRedshirt) => match seat_free_games(w) {
                0 => "He plays in a game for you in his first season.".into(),
                n => format!("He plays in more than {n} games for you in his first season."),
            },
            _ => String::new(),
        },
        PromiseKind::Booster(want) => match want {
            Want::Clean => {
                "No case or arrest against your players from the day you said it. An arrest you rule on counts even after he leaves."
            }
            Want::Access => {
                "His pass holds. The first time he crosses the line in a season, pull it and you break it that day."
            }
            Want::SayInHires => "Every coordinator you hire meets him first. Hire one he never met and you break it that day.",
            Want::SayOnPlayer => {
                "The local kid he named gets a real look this season: 4 games or a start, or a starter's or rotation role."
            }
            Want::OldSchool => {
                "His old high school's best prospect in each class hears from you: an offer, a visit, or he signs with you."
            }
            Want::Building => "When your boss grants a facility, you back his name on it.",
            Want::BeatRival => "You beat your rival the last time you play them before its day.",
            Want::WinNow => "A winning season: more wins than losses.",
            Want::NilDeals => "Your collective has booster money for NIL deals on its day.",
        }
        .into(),
        PromiseKind::Draft(r) => format!(
            "Your club takes him {} in the draft. Broken if he's still there at one of your picks by then; nothing to judge if he's gone before your first chance.",
            match r {
                1 => "in the first round".to_string(),
                r if r >= 7 => "at all".to_string(),
                r => format!("by round {r}"),
            }
        ),
        PromiseKind::Help(pos) => format!(
            "A man new to your club{}, signed, traded for or taken in the first two rounds, starts next season's opener.",
            Position::ALL.get(pos as usize).map_or_else(String::new, |p| format!(" at {}", p.name()))
        ),
        PromiseKind::Captain => {
            "Your room names him a captain, or you name him beside its vote while your setting is on.".into()
        }
        PromiseKind::Work(k) => format!("You put him on {} by its day.", super::talks::work_words(k)),
        _ => String::new(),
    }
}

/// The test of a promise judged over his games (`judge`): what he has to
/// get in a game, in what share of his healthy games, from when; the named
/// man and his condition.
fn games_test(w: &World, p: &Promise) -> String {
    let from = opens(w, p.made, p.terms.by);
    let over = if from > p.made {
        format!("Over your games from {} to its day", crate::calendar::short_text_from(from, w.today))
    } else {
        "Over your games to its day".into()
    };
    if style_of(p).is_some() {
        return format!("{over}, on the play log: the team's share over all of them together.");
    }
    if usage_kind(p.kind) {
        return if p.terms.usage.is_some_and(|u| u.never()) {
            format!("{over}, on the play log: one game that breaks it breaks the promise, judged the Monday after.")
        } else {
            format!("{over}, on the play log: kept in {} games that test it.", kept_share_words())
        };
    }
    let ahead = p.terms.ahead.and_then(|m| name_of(w, m));
    let pct = |x: f64| (x * 100.0).round() as i32;
    let need = match p.kind {
        PromiseKind::Start | PromiseKind::Join(0) | PromiseKind::Place(0) | PromiseKind::Recruit(0, _) => {
            match &ahead {
                Some(m) => format!("a start (half the most snaps on his side of the ball) with at least {m}'s snaps"),
                None => "a start (half the most snaps on his side of the ball)".into(),
            }
        }
        PromiseKind::Snaps => format!(
            "{}% or more of the most snaps on his side of the ball",
            pct(ROLE_SHARE.max(p.terms.base as f64 + 0.1).min(0.6))
        ),
        PromiseKind::Touches => {
            format!("{} touches or more (carries and targets)", touches_bar(p.terms.base))
        }
        _ => format!("a real role ({}% or more of the most snaps on his side of the ball)", pct(ROLE_SHARE)),
    };
    let mut s = format!("{over}: {need}, in {} games he's healthy for.", kept_share_words());
    if let Some(m) = &ahead {
        s.push_str(&format!(" A game while {m} is hurt counts half."));
    }
    if p.terms.cond != Cond::None {
        let fair = if p.terms.cond == Cond::Practice { " as far as he thinks you judged it fairly" } else { "" };
        s.push_str(&format!(" If he misses his condition ({}), you're released{fair}.", cond_words(w, &p.terms)));
    }
    s
}
