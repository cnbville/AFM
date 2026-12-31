//! The high school associations (infractions lane IF7,
//! `docs/design/infractions.md`, IN10): what a state association does with a
//! report on one of its schools.
//!
//! - **The desk** (`day`, each morning with the college desks): it reads the
//!   new leads on a high school. The school's own report it nearly always
//!   takes up, a record too; a rival coach's complaint or a story more than
//!   half the time (`holds`): an association knows its schools and has no
//!   backlog of years. A slip is a letter in days, anything meant a ruling
//!   in weeks (`step`), and what can't be proven is closed.
//! - **The ruling** (`rule`): by the state's own penalties
//!   (`hs_states.csv`, `data::hs_penalties`): the boy ineligible for its
//!   days or for good at that school, the games he played forfeited (this
//!   season's flip in the standings, `hs_year::forfeit`; last season's are
//!   taken back, `HsSeason::vacated`), the coach off the sideline for a part
//!   of the state's range by how bad it was, a fine, the playoffs taken
//!   away, probation.
//! - **What a ruling holds** (`Held`): the coaches out, the schools barred
//!   and the boys ruled ineligible today, read by the season
//!   (`hs_year`, `hs_playoffs`), the summer's transfers (`hs_transfer`) and
//!   the coach's review (`cause`).
//! - **The appeal** (`appealed`): a hard ruling can go to the association's
//!   board, heard in one to three weeks. The board can cut what is still
//!   ahead (the coach's games, a postseason, a boy's time); forfeited games
//!   and a fine stand.
//! - **An ineligible boy found** (`found_ineligible`): now and then a school
//!   finds that a boy who played shouldn't have (papers never filed, a
//!   grade entered wrong) and reports itself: the games he played are lost.
//!
//! AI schools and yours run on the same desk; your own part (your answer,
//! your appeal, what you do when your principal brings you a break) is
//! `school_seat`. Every draw is keyed. Every size here is proposed, not
//! confirmed; the penalties' ranges are each state's own, with a source.

use super::case::{self, Stage, Steps};
use super::{Act, Aide, Channel, Forum, Lead, Org, Part, Party, Penalty, coach_of};
use crate::calendar::infractions::{self as book, Body, RuleId as R};
use crate::calendar::text::date_words_year;
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::coach::Employer;
use crate::world::data::{HsBan, HsForfeits, HsOut, HsPenalties, hs_penalties};
use crate::world::finance::hs as fin;
use crate::world::folk::Team;
use crate::world::folk::claims::words::{counted, list};
use crate::world::season::key_uniform;
use crate::world::{Stage as Life, World, hs_year};

// --- What rulings hold today ---------------------------------------------------------

/// A coach off the sideline by a ruling.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Out {
    pub coach: usize,
    pub from: Date,
    /// The day he is back.
    pub until: Date,
    pub games: u8,
    pub case: u32,
}

impl Out {
    /// Whether he can't coach at all until he is back, not only on game
    /// days: as for an assistant (`StaffOut::barred`).
    pub fn barred(&self) -> bool {
        self.games >= YEAR_GAMES
    }
}

/// One of your high school assistants off the sideline by a ruling.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StaffOut {
    /// Who he is (`seat::HsAssistant::key`).
    pub who: u64,
    pub from: Date,
    /// The day he is back.
    pub until: Date,
    pub games: u8,
    pub case: u32,
}

impl StaffOut {
    /// Whether he can't coach at all until he is back: a year's suspension
    /// takes the practice field too (D.H. Conley, North Carolina: "coaching, attending
    /// or participating in any way"; Millard South, 2025), a few games only
    /// the games (Lehi, 2025: practice allowed).
    pub fn barred(&self) -> bool {
        self.games >= YEAR_GAMES
    }
}

/// A school out of a season's playoffs.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Banned {
    pub school: usize,
    pub season: i32,
    pub case: u32,
}

/// A boy ruled ineligible at a school.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BoyOut {
    pub player: u32,
    pub at: usize,
    /// The day he can play there again.
    pub until: Date,
    /// The school he came from, when he moved: he can go home and play.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<usize>,
    /// For good at that school.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub good: bool,
    pub case: u32,
}

/// What the associations' rulings hold today.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Held {
    pub coaches: Vec<Out>,
    /// Your own assistants (at a high school seat).
    pub staff: Vec<StaffOut>,
    pub banned: Vec<Banned>,
    pub boys: Vec<BoyOut>,
}

impl Held {
    /// Whether a coach is off the sideline on a day.
    pub fn coach_out(&self, c: usize, d: Date) -> bool {
        self.coaches.iter().any(|x| x.coach == c && x.from <= d && d < x.until)
    }

    /// The ruling one of your assistants sits under on a day.
    pub fn assistant(&self, who: u64, d: Date) -> Option<&StaffOut> {
        self.staff.iter().filter(|x| x.who == who && x.from <= d && d < x.until).max_by_key(|x| (x.barred(), x.until))
    }

    /// Whether a school is out of a season's playoffs.
    pub fn banned(&self, school: usize, season: i32) -> bool {
        self.banned.iter().any(|x| x.school == school && x.season == season)
    }

    /// The ruling a boy sits under at a school on a day.
    pub fn boy(&self, id: u32, at: usize, d: Date) -> Option<&BoyOut> {
        self.boys.iter().find(|x| x.player == id && x.at == at && d < x.until)
    }
}

/// An appeal to the association's board, on a case's steps.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Appeal {
    pub filed: Date,
    pub hearing: Date,
    /// What the board did: none until it sat; true when it cut the penalty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut: Option<bool>,
}

// --- Sizes (proposed, not confirmed) ------------------------------------------------

/// Points a school gives away in a game its head coach is off the sideline
/// for: his staff has the plan and the week, not his calls.
pub(crate) const HEAD_WORTH: f64 = 1.5;
/// Points a school gives away without one of its 22 starters, as a boy out
/// on his grades costs (`hs_year::start_state`: 8 for the whole eleven on
/// each side).
const STARTER_WORTH: f64 = 8.0 / 22.0;
/// Games from which a suspension is a year (ten a year).
const YEAR_GAMES: u8 = 10;
/// How long a break can still be taken up: this season's and last's.
pub(crate) const LIMIT_YEARS: i32 = 2;
/// Days to a slip's letter: 4 to 18.
fn letter_days(u: f64) -> i32 {
    4 + (14.0 * u) as i32
}
/// Days an association looks into a complaint: 14 to 70, four weeks at the
/// middle (Turlock and Millard South, 2025: weeks; W.W. Samuell, 2025: two
/// months).
fn inquiry_days(u: f64) -> i32 {
    14 + (56.0 * u * u) as i32
}
/// Days to file an appeal, and from filing to the board's hearing.
pub(crate) const APPEAL_WINDOW: i32 = 10;
fn hearing_days(u: f64) -> i32 {
    7 + (14.0 * u) as i32
}
/// How often an AI school appeals a hard ruling (a coach out five games or
/// more, the playoffs, a boy out for good), and any other that sits a man.
const APPEALS_HARD: f64 = 0.35;
const APPEALS: f64 = 0.1;
/// The board cuts a penalty this often, more the thinner the proof.
const BOARD_CUTS: f64 = 0.2;
const BOARD_DOUBTS: f64 = 0.4;
/// A school a week finds a boy who played wasn't eligible, 0.15% of the
/// time (the share of games already forfeited so, calendar topic A39).
const FOUND: f64 = 0.0015;
/// A coach's name after a ruling: this much standing lost, up to that.
const STANDING: (f64, f64) = (0.3, 1.0);
/// What a ruling adds to a principal's chance to move on from his coach, by
/// the games he was out.
fn cause_of(games: u32) -> f64 {
    match games {
        0 => 0.0,
        1..=4 => 0.05,
        5..=9 => 0.15,
        _ => 0.3,
    }
}

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F7_0000_0000 ^ salt
}

/// How often an association takes a lead up, by where it came from.
pub fn holds(l: &Lead) -> f64 {
    match (l.channel, l.part) {
        (Channel::Office | Channel::Law, _) => 1.0,
        (Channel::Paper, _) => 0.9,
        (_, Some(Part::Did | Part::Gained)) => 0.9,
        (_, Some(Part::There)) => 0.7,
        _ => 0.6,
    }
}

// --- The desk --------------------------------------------------------------------------

/// Every morning: the associations read the new leads on their schools.
/// Their open cases move on with the college desks' (`case::day`).
pub(super) fn day(w: &mut World) {
    let n = w.infractions.leads.len() as u32;
    let from = w.infractions.heard.unwrap_or(0);
    w.infractions.heard = Some(n);
    for k in from..n {
        intake(w, k as usize);
    }
    if w.today.parts().2 == 1 {
        prune(w);
    }
}

/// Rulings that hold nothing any more. A coach's stays a year past its
/// ruling: his principal still reads it.
fn prune(w: &mut World) {
    let (today, year) = (w.today, w.year);
    let mut held = std::mem::take(&mut w.infractions.held);
    held.coaches.retain(|x| x.until > today || x.from.add(365) > today);
    held.staff.retain(|x| x.until > today || x.from.add(365) > today);
    held.banned.retain(|x| x.season >= year);
    held.boys.retain(|x| {
        x.until > today
            && w.person_at(x.player).is_some_and(|i| w.people[i].stage == Life::HighSchool && w.people[i].hs == x.at)
    });
    w.infractions.held = held;
}

/// The last day an association can take a break up.
pub fn last_day(a: &Act) -> Date {
    super::knowers::when(a).add(365 * LIMIT_YEARS)
}

/// Whether a break is recent enough for an association to take up.
fn in_time(a: &Act, today: Date) -> bool {
    last_day(a) >= today
}

/// The `n`th lead, when it is about a high school: most start a case.
pub(super) fn intake(w: &mut World, n: usize) {
    let l = w.infractions.leads[n];
    let a = &w.infractions.acts[l.act as usize];
    let Org::School(h) = a.at else { return };
    if !l.to_body() || a.case.is_some() || !in_time(a, w.today) || !super::knowers::taken_up(w, n, &l) {
        return;
    }
    let today = w.today;
    let mut acts = vec![l.act];
    let free = |k: u32| w.infractions.acts[k as usize].case.is_none();
    if let Some(x) = a.covers.filter(|&x| free(x)) {
        acts.push(x);
    }
    // The same man's other breaks there come in with it.
    let by = a.by;
    for (k, x) in w.infractions.acts.numbered().rev() {
        if x.year + LIMIT_YEARS < w.year {
            break;
        }
        if x.by == by && x.at == Org::School(h) && x.case.is_none() && !acts.contains(&k) && in_time(x, today) {
            acts.push(k);
        }
    }
    let body = Forum::Rules(Body::Association);
    let open = w.infractions.open.iter().copied().find(|&c| {
        let x = &w.infractions.cases[c as usize];
        x.at == Org::School(h) && x.forum == body && x.steps.as_ref().is_some_and(|s| s.stage == Stage::Investigation)
    });
    if let Some(c) = open {
        for &k in &acts {
            let x = &mut w.infractions.acts[k as usize];
            x.case = Some(c);
            x.out.get_or_insert(l.channel);
            w.infractions.cases[c as usize].acts.push(k);
        }
        return;
    }
    let u = key_uniform(seed(w, 0x1), n as u64);
    let slip = acts.iter().all(|&k| super::office::level_three(&w.infractions.acts[k as usize]));
    let steps = if slip {
        Steps::at(Stage::Letter, today.add(letter_days(u)))
    } else {
        Steps::at(Stage::Investigation, today.add(inquiry_days(u)))
    };
    let mut c = super::Case::new(w, body, Org::School(h), l.channel);
    c.how = super::knowers::told(w, &l);
    c.yours = super::your_org(w) == Some(Org::School(h));
    c.steps = Some(Box::new(steps));
    let id = super::open(w, c, &acts);
    w.infractions.open.push(id);
    if !slip {
        super::school_seat::opened(w, id);
        super::heard::opened(w, id);
    }
}

/// A case's step is due.
pub(super) fn step(w: &mut World, c: u32) {
    let Some(s) = w.infractions.cases[c as usize].steps.as_ref() else { return };
    let (stage, appeal) = (s.stage, s.appeal);
    match stage {
        Stage::Investigation | Stage::Letter => {
            // At your school each man's own answer (`school_seat`).
            let mine = stage == Stage::Investigation && super::yours::interviews(w, c);
            let mut acts = case::keep_proven(w, c);
            if mine {
                acts = super::yours::after_proof(w, c, acts);
            }
            if acts.is_empty() {
                case::closed(w, c);
            } else {
                rule(w, c, &acts);
            }
        }
        // Heard by the board, or the days to appeal ran out.
        Stage::Decided if appeal.is_some_and(|x| x.cut.is_none()) => hear(w, c),
        _ => case::close_out(w, c),
    }
}

// --- The ruling --------------------------------------------------------------------------

/// Someone on a school's staff.
fn on_staff(p: Party) -> bool {
    matches!(p, Party::Coach(_) | Party::You | Party::Aide(..) | Party::Assistant(_))
}

fn hides(r: R) -> bool {
    matches!(r, R::HsFalseReport | R::UnethicalConduct | R::FailureToCooperate)
}

/// How bad a case is and the parts its penalties read.
struct Finding {
    /// Someone on the staff did it, and meant it (practice apart).
    staff: bool,
    /// The worst of it: a repeat on probation, three boys or more, a
    /// cover-up or a lie, or papers falsified by the staff.
    grave: bool,
    /// Where in the state's ranges it falls, 0-1.
    bad: f64,
}

fn finding(w: &World, c: u32, acts: &[u32], h: usize) -> Finding {
    let of = |k: &u32| &w.infractions.acts[*k as usize];
    let staff = acts.iter().map(of).any(|a| a.willful && on_staff(a.by) && !super::practice_rule(a.rule));
    let mut boys: Vec<Party> = acts
        .iter()
        .map(of)
        .filter(|a| matches!(a.rule, R::UndueInfluence | R::ResidencyFraud))
        .filter_map(|a| a.other)
        .collect();
    boys.sort_by_key(|p| super::knowers::key_of(*p));
    boys.dedup();
    let lied = acts.iter().map(of).any(|a| hides(a.rule));
    let papers = acts.iter().map(of).any(|a| a.rule == R::ResidencyFraud && on_staff(a.by));
    let repeat = staff && on_probation(w, h).is_some();
    let case = &w.infractions.cases[c as usize];
    let reported = case.channel == Channel::Office;
    let mut x = 0.2 + 0.2 * boys.len().saturating_sub(1).min(3) as f64;
    x += 0.25 * f64::from(repeat) + 0.3 * f64::from(lied) + 0.2 * f64::from(papers);
    x -= 0.15 * f64::from(reported);
    let u = key_uniform(seed(w, 0x10), c as u64);
    Finding {
        staff,
        grave: repeat || boys.len() >= 3 || lied || papers,
        bad: (0.65 * x + 0.35 * u).clamp(0.02, 1.0).same_powf(1.5),
    }
}

/// A school's probation's last day, if it is on probation.
pub fn on_probation(w: &World, h: usize) -> Option<Date> {
    let today = w.today;
    let at = Org::School(h);
    w.infractions
        .cases
        .iter()
        .filter(|c| c.at == at)
        .filter_map(|c| c.steps.as_ref().and_then(|s| s.probation))
        .filter(|&d| d >= today)
        .max()
}

/// The ruling on what was proven, each penalty landing where it is felt.
fn rule(w: &mut World, c: u32, acts: &[u32]) {
    let Org::School(h) = w.infractions.cases[c as usize].at else { return };
    let today = w.today;
    let code = w.states[w.high_schools[h].state].code.clone();
    let pen = hs_penalties(&code);
    let f = finding(w, c, acts, h);
    let slip = !f.staff && acts.iter().all(|&k| !w.infractions.acts[k as usize].willful);
    let mut v: Vec<Penalty> = vec![Penalty::Sanction];
    boys(w, c, acts, h, &pen, f.grave, &mut v);
    coaches(w, c, acts, h, &pen, &f, &mut v);
    if f.staff {
        let reported = w.infractions.cases[c as usize].channel == Channel::Office;
        let share = f.bad * f.bad * if reported { 0.5 } else { 1.0 };
        let dollars = ((pen.fine.0 + (pen.fine.1 - pen.fine.0) * share) / 50.0).round() * 50.0;
        if dollars > 0.0 {
            v.push(Penalty::Fine { dollars, who: None });
            if let Some(x) = w.finance.hs.get_mut(h) {
                x.now.l[fin::GAME_DAY] += dollars as f32;
            }
        }
        let years = match pen.ban {
            HsBan::None => 0,
            HsBan::Grave if !f.grave => 0,
            _ if f.grave && f.bad > 0.5 => pen.ban_years,
            _ => 1,
        };
        if years > 0 {
            let first = hs_year::season_at(w, h);
            for k in 0..years as i32 {
                w.infractions.held.banned.push(Banned { school: h, season: first + k, case: c });
            }
            v.push(Penalty::Postseason { years, until: first + years as i32 - 1 });
        }
        if pen.probation > 0 {
            let until = today.add(365 * pen.probation as i32);
            v.push(Penalty::Probation { until });
            case::steps_mut(w, c).probation = Some(until);
        }
    }
    practices(w, acts, &mut v);
    {
        let x = &mut w.infractions.cases[c as usize];
        x.decided = Some(today);
        x.ruled = true;
        x.penalties = v;
    }
    let words = ruling(w, c);
    w.infractions.cases[c as usize].ruling = words;
    let s = case::steps_mut(w, c);
    s.stage = Stage::Decided;
    s.next = today;
    news(w, c, h, slip);
    if slip || !super::yours::plays(w, c) {
        let u = key_uniform(seed(w, 0x20), c as u64);
        let p = match severity(w, c) {
            0 => 0.0,
            1 => APPEALS,
            _ => APPEALS_HARD,
        };
        if !w.infractions.cases[c as usize].yours && u < p {
            appealed(w, c);
        } else {
            case::close_out(w, c);
        }
    } else {
        // At your school the appeal is yours to make.
        case::steps_mut(w, c).next = today.add(APPEAL_WINDOW + 1);
        super::school_seat::decided(w, c);
    }
    super::heard::ruled(w, c);
}

/// How hard a ruling is: 0 nothing a board could cut, 1 a man sits, 2 a
/// coach out five games, a postseason or a boy out for good.
pub(crate) fn severity(w: &World, c: u32) -> u8 {
    let good = w.infractions.held.boys.iter().any(|b| b.case == c && b.good);
    let of = |p: &Penalty| match p {
        Penalty::Postseason { .. } => 2,
        Penalty::CoachOut { games, .. } => 1 + u8::from(*games >= 5),
        Penalty::Ineligible { .. } => 1 + u8::from(good),
        _ => 0,
    };
    w.infractions.cases[c as usize].penalties.iter().map(of).max().unwrap_or(0)
}

/// The boys: the games each played taken back, and his time out.
fn boys(w: &mut World, c: u32, acts: &[u32], h: usize, pen: &HsPenalties, grave: bool, v: &mut Vec<Penalty>) {
    let today = w.today;
    let mut seen: Vec<u32> = Vec::new();
    let (mut lost, mut back, mut back_year) = (0, 0, 0);
    for &k in acts {
        let a = w.infractions.acts[k as usize].clone();
        let Some(Party::Player(id)) = a.other else { continue };
        if !matches!(a.rule, R::UndueInfluence | R::ResidencyFraud | R::HsIneligiblePlayer) || seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let Some(i) = w.person_at(id) else { continue };
        if w.people[i].stage != Life::HighSchool || w.people[i].hs != h {
            continue;
        }
        let day = super::knowers::when(&a);
        let plays = matches!(w.people[i].last_role, Some(PlayingTime::Starter | PlayingTime::Rotation));
        // The games he played. A board that waives an honest mistake's
        // forfeits takes back only what was meant.
        if plays && (pen.forfeits != HsForfeits::Waived || a.willful) {
            lost += hs_year::forfeit(w, h, Some(i), day, pen.forfeits == HsForfeits::Last);
            if a.willful && pen.forfeits == HsForfeits::All {
                let (n, y) = take_back(w, h, day, grave);
                back += n;
                back_year = back_year.max(y);
            }
        }
        // His time out: a paperwork slip until it is put right, false
        // papers the state's days for false information, else its rule for
        // a recruited boy.
        let end = Date::ymd(w.people[i].class_of, 6, 1);
        let (until, good) = match a.rule {
            R::HsIneligiblePlayer => (today.add(7 + (21.0 * key_uniform(seed(w, 0x11), k as u64)) as i32), false),
            R::ResidencyFraud => (today.add(pen.false_info), false),
            _ => match pen.boy {
                HsOut::Days(n) => (today.add(n), false),
                HsOut::School => (end, true),
            },
        };
        // Days he already sat for it, held out by the school, count.
        let served = super::school_seat::sat_since(w, c).map_or(0, |d| d.days_to(today).max(0));
        let until = if good { until } else { until.add(-served).min(end) };
        if until <= today {
            continue;
        }
        let games = hs_year::days_left(w, h).iter().filter(|&&d| d < until).count().min(60) as u8;
        sit(w, id, h, until);
        if w.people[i].last_role == Some(PlayingTime::Starter) && !w.people[i].player.position.is_specialist() {
            hs_year::weaker(w, h, today, until, STARTER_WORTH);
        }
        let from = match a.against {
            Some(Org::School(x)) if x != h => Some(x),
            _ => None,
        };
        w.infractions.held.boys.push(BoyOut { player: id, at: h, until, from, good, case: c });
        let (age, school) = (w.people[i].player.age, w.school_name(h).to_string());
        let why = match a.rule {
            R::UndueInfluence => format!("ruled he had been recruited to {school}"),
            R::ResidencyFraud => format!("ruled his address in {school}'s district was false"),
            _ => format!("ruled him ineligible at {school}: {}", a.what.first().map_or("his papers", |x| x.as_str())),
        };
        let length = if good { "for good there".to_string() } else { format!("until {}", date_words_year(until)) };
        w.people[i].note(format!("At {age} the state association {why}; he is out {length}."));
        v.push(Penalty::Ineligible { player: id, games, through: until.add(-1) });
    }
    if lost > 0 {
        v.push(Penalty::Forfeits { season: w.year, wins: lost });
    }
    if back > 0 {
        v.push(Penalty::Vacated { season: back_year, wins: back });
    }
}

/// Last season's wins, taken back after it ended, when the break was before
/// its last games; its state title too in the worst cases. How many, and
/// the season.
fn take_back(w: &mut World, h: usize, day: Date, grave: bool) -> (u32, i32) {
    let now = hs_year::season_at(w, h);
    let Some(s) = w.high_schools[h].seasons.last_mut() else { return (0, 0) };
    if s.year != now - 1 || day >= Date::ymd(s.year, 10, 15) || s.vacated > 0 || s.wins == 0 {
        return (0, 0);
    }
    s.vacated = s.wins;
    s.wins = 0;
    if grave && s.state_title {
        s.state_title = false;
        w.high_schools[h].state_titles = w.high_schools[h].state_titles.saturating_sub(1);
    }
    let s = &w.high_schools[h].seasons[w.high_schools[h].seasons.len() - 1];
    (s.vacated, s.year)
}

/// Sits a boy at a school until a day.
fn sit(w: &mut World, id: u32, h: usize, until: Date) {
    let team = Team::High(h);
    if Team::seat(w) == Some(team) {
        crate::world::folk::rules::sit(w, id, until, "ruled ineligible by the state association".into(), Some(team));
    } else {
        let until = w.folk.ai_out.get(&id).map_or(until, |&x| x.max(until));
        crate::world::folk::rules::ai_sit(w, id, until, team);
    }
}

/// The coaches: the man who did it sits by how bad it was in the state's
/// range, a head coach who knew half as long, a liar at the top of it.
fn coaches(w: &mut World, c: u32, acts: &[u32], h: usize, pen: &HsPenalties, f: &Finding, v: &mut Vec<Penalty>) {
    let mut men: Vec<(usize, Party, f64)> = Vec::new();
    let mut staff: Vec<(u64, f64)> = Vec::new();
    for &k in acts {
        let a = &w.infractions.acts[k as usize];
        if !a.willful || super::practice_rule(a.rule) {
            continue;
        }
        let mut put = |p: Party, x: f64| {
            if let Party::Assistant(who) = p {
                match staff.iter_mut().find(|m| m.0 == who) {
                    Some(m) => m.1 = m.1.max(x),
                    None => staff.push((who, x)),
                }
                return;
            }
            let Some(co) = coach_of(w, p) else { return };
            match men.iter_mut().find(|m| m.0 == co) {
                Some(m) => m.2 = m.2.max(x),
                None => men.push((co, p, x)),
            }
        };
        let x = if hides(a.rule) { f.bad.max(0.8) } else { f.bad };
        put(a.by, x);
        if on_staff(a.by)
            && let Some(head) = a.head
            && case::head_part(w, a)
            && coach_of(w, a.by) != Some(head)
        {
            let you = crate::world::folk::persona::makeup::your_coach(w) == Some(head);
            put(if you { Party::You } else { Party::Coach(head) }, f.bad * 0.5);
        }
    }
    let today = w.today;
    for (co, p, x) in men {
        // Its rules reach only a coach at one of its schools.
        let Some(Employer::HighSchool(at)) = w.coaches[co].job.map(|j| j.employer) else { continue };
        if w.high_schools[at].state != w.high_schools[h].state {
            continue;
        }
        let lost = STANDING.0 + (STANDING.1 - STANDING.0) * x;
        crate::world::staff::nudge_standing(w, co, -lost);
        let games = (pen.coach.0 + (pen.coach.1 - pen.coach.0) * x).round() as u8;
        if games > 0 {
            let until = back_after(w, at, games);
            w.infractions.held.coaches.push(Out { coach: co, from: today, until, games, case: c });
            if w.high_schools[at].coach == Some(co) {
                hs_year::weaker(w, at, today, until, HEAD_WORTH);
            }
            v.push(Penalty::CoachOut { coach: p, games, until });
        }
        v.push(Penalty::Standing { coach: p, points: lost });
    }
    // Your assistants, while they coach for you: what a man's absence costs
    // is read where he works (`World::hs_staff_teaching`, `hs_staff_missed`).
    for (who, x) in staff {
        if w.seat_school() != Some(h) || w.hs_assistant(who).is_none() {
            continue;
        }
        let games = (pen.coach.0 + (pen.coach.1 - pen.coach.0) * x).round() as u8;
        if games > 0 {
            let until = back_after(w, h, games);
            w.infractions.held.staff.push(StaffOut { who, from: today, until, games, case: c });
            v.push(Penalty::CoachOut { coach: Party::Assistant(who), games, until });
        }
    }
}

/// The day a coach out `games` is back: ten games are a year; fewer are the
/// school's next games, this season and then the next.
fn back_after(w: &World, h: usize, games: u8) -> Date {
    if games >= YEAR_GAMES {
        return w.today.add(365 * (games / YEAR_GAMES) as i32);
    }
    let left = hs_year::days_left(w, h);
    let n = games as usize;
    if let Some(&d) = left.get(n - 1) {
        return d.add(1);
    }
    let season = if left.is_empty() { hs_year::season_at(w, h) } else { w.year + 1 };
    hs_year::opener(w, h, season).add(7 * (n - left.len() - 1) as i32 + 1)
}

/// Practice past the state's dates or limits: practices taken from the next
/// block of the kind at your school, a warning elsewhere.
fn practices(w: &mut World, acts: &[u32], v: &mut Vec<Penalty>) {
    let mine: Vec<Date> = acts
        .iter()
        .map(|&k| &w.infractions.acts[k as usize])
        .filter(|a| a.rule == R::HsPracticeDates && a.by == Party::You && super::your_org(w) == Some(a.at))
        .map(super::knowers::when)
        .collect();
    let Some(&d) = mine.iter().max() else { return };
    let Some(st) = w.training_team() else { return };
    let block = st.frame.block(d.max(st.frame.start));
    let before = super::your_practice_cases(w).filter(|c| c.ruled).count();
    let (_, lost) = crate::training::offseason::penalty(st.tier, block, before);
    // The block is over: next year's.
    let season = if st.frame.block(w.today) == block { st.frame.season } else { st.frame.season + 1 };
    w.training.lost.push((block, season, lost));
    v.push(Penalty::Practices { block, season, lost });
}

// --- The appeal ----------------------------------------------------------------------------

/// The school appeals to the association's board.
pub(super) fn appealed(w: &mut World, c: u32) {
    let today = w.today;
    let hearing = today.add(hearing_days(key_uniform(seed(w, 0x21), c as u64)));
    let s = case::steps_mut(w, c);
    s.appeal = Some(Appeal { filed: today, hearing, cut: None });
    s.next = hearing;
}

/// The chance the board cuts a ruling: more the thinner its proof.
pub(crate) fn board(w: &World, c: u32) -> f64 {
    let acts = &w.infractions.cases[c as usize].acts;
    let sure = acts.iter().map(|&k| case::sure(w, k)).sum::<f64>() / acts.len().max(1) as f64;
    BOARD_CUTS + BOARD_DOUBTS * (1.0 - sure.min(1.0))
}

/// The board sits: it upholds the ruling, or cuts what is still ahead.
fn hear(w: &mut World, c: u32) {
    let cut = key_uniform(seed(w, 0x22), c as u64) < board(w, c);
    if let Some(a) = case::steps_mut(w, c).appeal.as_mut() {
        a.cut = Some(cut);
    }
    let what = if cut { ease(w, c) } else { Vec::new() };
    let words = if what.is_empty() {
        "The association's board upheld it on appeal.".to_string()
    } else {
        format!("On appeal the board cut it: {}.", list(&what))
    };
    let x = &mut w.infractions.cases[c as usize];
    x.ruling = format!("{} {words}", x.ruling);
    case::close_out(w, c);
    super::heard::appeal(w, c, &words);
}

/// What the board cuts: half of what a coach and a boy still have to sit
/// (a year in place of for good), and a year of the playoff ban. Each in a
/// few words.
fn ease(w: &mut World, c: u32) -> Vec<String> {
    let today = w.today;
    let mut out: Vec<String> = Vec::new();
    let mut held = std::mem::take(&mut w.infractions.held);
    for x in held.coaches.iter_mut().filter(|x| x.case == c && x.until > today) {
        let was = x.until;
        x.until = today.add((today.days_to(was) + 1) / 2);
        out.push(format!("{} back {}", w.coaches[x.coach].name, date_words_year(x.until)));
        if let Some(Employer::HighSchool(h)) = w.coaches[x.coach].job.map(|j| j.employer)
            && w.high_schools[h].coach == Some(x.coach)
        {
            hs_year::weaker(w, h, x.until, was, -HEAD_WORTH);
        }
        for p in &mut w.infractions.cases[c as usize].penalties {
            if let Penalty::CoachOut { until, .. } = p
                && *until == was
            {
                *until = x.until;
            }
        }
    }
    for x in held.staff.iter_mut().filter(|x| x.case == c && x.until > today) {
        let was = x.until;
        x.until = today.add((today.days_to(was) + 1) / 2);
        let name = super::yours::party_words(w, Party::Assistant(x.who));
        out.push(format!("{name} back {}", date_words_year(x.until)));
        for p in &mut w.infractions.cases[c as usize].penalties {
            if let Penalty::CoachOut { coach, until, .. } = p
                && *coach == Party::Assistant(x.who)
            {
                *until = x.until;
            }
        }
    }
    if let Some(k) = held.banned.iter().rposition(|x| x.case == c) {
        let x = held.banned.remove(k);
        out.push(format!("the {} playoffs given back", x.season));
        for p in &mut w.infractions.cases[c as usize].penalties {
            if let Penalty::Postseason { years, until } = p {
                *years -= 1;
                *until -= 1;
            }
        }
        w.infractions.cases[c as usize].penalties.retain(|p| !matches!(p, Penalty::Postseason { years: 0, .. }));
    }
    for x in held.boys.iter_mut().filter(|x| x.case == c && x.until > today) {
        let was = x.until;
        x.until = if x.good { today.add(365).min(was) } else { today.add((today.days_to(was) + 1) / 2) };
        x.good = false;
        if x.until == was {
            continue;
        }
        resit(w, x.player, was, x.until);
        if let Some(i) = w.person_at(x.player) {
            out.push(format!("{} back {}", w.people[i].name, date_words_year(x.until)));
            if w.people[i].last_role == Some(PlayingTime::Starter) && !w.people[i].player.position.is_specialist() {
                hs_year::weaker(w, x.at, x.until, was, -STARTER_WORTH);
            }
        }
        let games = hs_year::days_left(w, x.at).iter().filter(|&&d| d < x.until).count().min(60) as u8;
        for p in &mut w.infractions.cases[c as usize].penalties {
            if let Penalty::Ineligible { player, games: g, through } = p
                && *player == x.player
            {
                (*g, *through) = (games, x.until.add(-1));
            }
        }
    }
    w.infractions.held = held;
    out
}

/// A boy's sit moved from one day to another, wherever it is kept.
fn resit(w: &mut World, id: u32, was: Date, until: Date) {
    for x in w.folk.out.iter_mut().filter(|x| x.0 == id && x.1 == was) {
        x.1 = until;
    }
    if let Some(x) = w.folk.ai_out.get_mut(&id).filter(|x| **x == was) {
        *x = until;
    }
    for x in w.folk.leaving.sat.iter_mut().filter(|x| x.id == id && x.until == Some(was)) {
        x.until = Some(until);
    }
}

// --- Words and news ------------------------------------------------------------------------

/// The ruling in plain words: each penalty in a few.
fn ruling(w: &World, c: u32) -> String {
    let v = words(w, &w.infractions.cases[c as usize]);
    let v = if v.is_empty() { vec!["a warning".to_string()] } else { v };
    format!("{}.", crate::text::upper_first(&list(&v)))
}

/// A ruling's penalties, each in a few words.
pub fn words(w: &World, x: &super::Case) -> Vec<String> {
    let name = |id: u32| w.person_at(id).map_or("a player".to_string(), |i| w.people[i].name.clone());
    let mut v = Vec::new();
    for p in &x.penalties {
        v.push(match *p {
            Penalty::Forfeits { wins, .. } => format!("{} forfeited", counted(wins, "win")),
            Penalty::Vacated { season, wins } => format!("{} taken back from {season}", counted(wins, "win")),
            Penalty::Ineligible { player, through, .. } => {
                let good = w.infractions.held.boys.iter().any(|b| b.player == player && b.good && b.case_is(x, w));
                if good {
                    format!("{} ineligible there for good", name(player))
                } else {
                    format!("{} ineligible through {}", name(player), date_words_year(through))
                }
            }
            Penalty::CoachOut { coach, games, .. } => {
                let who = match coach_of(w, coach) {
                    Some(k) => w.coaches[k].name.clone(),
                    None => super::yours::party_words(w, coach),
                };
                match games {
                    20.. => format!("{who} suspended for two years"),
                    10.. => format!("{who} suspended for a year"),
                    n => format!("{who} suspended for {}", counted(n as u32, "game")),
                }
            }
            Penalty::Fine { dollars, .. } => format!("a {} fine", crate::world::front_office::dollars(dollars)),
            Penalty::Postseason { years, until } if years > 1 => {
                format!("no playoffs for {} (through {until})", counted(years, "season"))
            }
            Penalty::Postseason { until, .. } => format!("no {until} playoffs"),
            Penalty::Probation { until } => format!("probation until {}", date_words_year(until)),
            Penalty::Practices { lost, .. } => format!("{} taken away", counted(lost as u32, "practice")),
            _ => continue,
        });
    }
    v
}

impl BoyOut {
    /// Whether this is the sit a case gave.
    fn case_is(&self, x: &super::Case, w: &World) -> bool {
        w.infractions.cases.get(self.case as usize).is_some_and(|y| y.at == x.at && y.opened == x.opened)
    }
}

/// A ruling that sits a coach, closes the playoffs or takes back wins is
/// news in its state; a slip's letter isn't.
fn news(w: &mut World, c: u32, h: usize, slip: bool) {
    let x = &w.infractions.cases[c as usize];
    let felt = x.penalties.iter().any(|p| {
        matches!(p, Penalty::CoachOut { .. } | Penalty::Postseason { .. } | Penalty::Vacated { .. })
            || matches!(p, Penalty::Forfeits { wins, .. } if *wins >= 3)
    });
    if !felt || x.acts.is_empty() {
        return;
    }
    let what = match x.rule(w) {
        Some(r) => crate::text::lower(book::rule(r).name),
        None => return,
    };
    let state = w.high_schools[h].state;
    let near = w.seat_school().is_some_and(|s| w.high_schools[s].state == state);
    let text = format!(
        "{}'s association rules on {} for {what}: {} It came out when {}.",
        crate::world::folk::facts::state_name(&w.states[state].code),
        w.school_name(h),
        x.ruling,
        x.how
    );
    let loud = if near && !slip { Loudness::Medium } else { Loudness::Small };
    w.calendar.post(Event::new(w.today, Level::HighSchool, Kind::News, loud, text));
}

/// How long a coach or one of your assistants is off your sideline, for
/// the staff screens: none while he can coach.
pub fn out_words(w: &World, p: Party) -> Option<String> {
    let held = &w.infractions.held;
    let today = w.today;
    let (until, barred) = match p {
        Party::Assistant(who) => held.assistant(who, today).map(|x| (x.until, x.barred()))?,
        _ => {
            let c = coach_of(w, p)?;
            let mine = held.coaches.iter().filter(|x| x.coach == c && x.from <= today && today < x.until);
            (mine.map(|x| x.until).max()?, false)
        }
    };
    let day = date_words_year(until);
    Some(if barred { format!("suspended from coaching until {day}") } else { format!("suspended until {day}") })
}

// --- What the season reads --------------------------------------------------------------------

/// Whether a school's head coach is off its sideline today by a ruling.
pub(crate) fn head_out(w: &World, h: usize) -> bool {
    w.high_schools[h].coach.is_some_and(|c| w.infractions.held.coach_out(c, w.today))
        || crate::world::scouting::pitch::sits(w, h)
}

/// A state's season starts: a boy ruled out into it sits its share of it,
/// as a transfer sits his.
pub(crate) fn season_sits(w: &mut World, s: usize) {
    if w.infractions.held.boys.is_empty() {
        return;
    }
    let Some(weeks) = w.hs_season.as_ref().and_then(|x| x.states.get(s)).map(|x| x.weeks.clone()) else { return };
    let list = w.infractions.held.boys.clone();
    for b in list {
        if w.high_schools[b.at].state != s || weeks.is_empty() {
            continue;
        }
        let Some(i) = w.person_at(b.player) else { continue };
        let share = weeks.iter().filter(|&&d| d < b.until).count() as f64 / weeks.len() as f64;
        let p = &mut w.people[i];
        if p.stage == Life::HighSchool && p.hs == b.at && share > p.sit_out {
            p.sit_out = share;
        }
    }
}

/// What a ruling on him in the last year adds to a coach's review: his
/// principal answers for it too.
pub(crate) fn cause(w: &World, c: usize) -> f64 {
    let year_ago = w.today.add(-365);
    let games = w.infractions.held.coaches.iter().filter(|x| x.coach == c && x.from >= year_ago);
    cause_of(games.map(|x| x.games as u32).sum())
}

/// Why a boy who played wasn't eligible, in the athletic office's words.
const WHY: [&str; 4] = [
    "his enrollment papers were never finished",
    "a failing grade was entered wrong",
    "his physical had run out",
    "his age was wrong on the eligibility list",
];
const WHY_MOVED: &str = "his transfer papers were never filed";

/// After week `k`: now and then a school finds that a boy who played wasn't
/// eligible, and its athletic director reports it. Its letter takes back
/// the games he played.
pub(crate) fn found_ineligible(w: &mut World, teams: &[usize], k: usize) {
    let s = seed(w, 0x30) ^ (w.year as u64) << 24 ^ (k as u64) << 16;
    for &h in teams {
        if key_uniform(s, h as u64) >= FOUND {
            continue;
        }
        let men: Vec<usize> = w.high_schools[h]
            .roster
            .iter()
            .copied()
            .filter(|&i| matches!(w.people[i].last_role, Some(PlayingTime::Starter | PlayingTime::Rotation)))
            .filter(|&i| hs_year::can_play(w, i, k))
            .collect();
        if men.is_empty() {
            continue;
        }
        // A boy new to the school is the likelier one to miss a paper.
        let moved: Vec<usize> = men.iter().copied().filter(|&i| w.people[i].hs_transfers > 0).collect();
        let new = !moved.is_empty() && key_uniform(s ^ 1, h as u64) < 0.5;
        let list = if new { &moved } else { &men };
        let i = list[((key_uniform(s ^ 2, h as u64) * list.len() as f64) as usize).min(list.len() - 1)];
        let why = if new { WHY_MOVED } else { WHY[(key_uniform(s ^ 3, h as u64) * WHY.len() as f64) as usize % 4] };
        let weeks = 1 + (key_uniform(s ^ 4, h as u64) * (k + 1) as f64) as i32;
        let mut a = Act::new(w, R::HsIneligiblePlayer, Org::School(h), Party::Aide(Org::School(h), Aide::Compliance));
        a.date = Some(w.today.add(-7 * weeks + 1));
        a.other = Some(Party::Player(w.people[i].player.id));
        a.head = w.high_schools[h].coach;
        a.willful = false;
        a.what.push(why.into());
        let id = super::act(w, a);
        super::knowers::lead(w, id, Channel::Office, None);
    }
}
