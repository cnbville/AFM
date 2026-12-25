//! One pay store for every coach (coaching career gap 2): a head coach's
//! contract and an assistant's deal are the same thing, a [`Contract`] on
//! the coach himself (`Coach::contract`), at a college, in the NFL and in
//! the other leagues. Every reader of what a coach is paid, how long his
//! deal runs and what it costs to end it reads it here, and the money
//! screens, the meetings, the athletic director's review and the books all
//! use the same sum.
//!
//! - **The books.** Each month a college's coaches' line and an NFL club's
//!   post what the men on the staff that day are paid (`payroll`,
//!   `finance::college::month`, `finance::nfl::month`), so a man hired or
//!   let go in the middle of a year moves the line the next month.
//! - **Fired.** A man let go before his deal is up is owed its buyout share
//!   of the rest, paid by the month until the deal would have ended
//!   ([`Severance`]). Where his deal has an offset, the pay of any job he
//!   takes since comes off it, read each month: James Franklin's $49
//!   million at Penn State fell to $9 million once Virginia Tech hired him.
//!   A man fired for cause, or whose deal ran out, or who resigned, retired
//!   or stepped away is owed nothing.
//! - **Leaving early.** A college coach who takes another job owes his
//!   school the exit share of the rest of his deal, and the school or club
//!   that hires him pays it (LSU paid Ole Miss about $3 million for Lane
//!   Kiffin; Georgia paid for assistants it hired, USA Today 2016). It is
//!   waived for an assistant who leaves to be a head coach. An NFL deal has
//!   none: a club can refuse a sideways move instead.
//! - **Leaving first.** Resigning, retiring or stepping away before the new
//!   job doesn't get him out of it ([`Exit`]): it is still owed if he
//!   coaches at another college or in the NFL within a year of the day he
//!   left. Real deals say so: Carlos Locklyn's at Oregon, any college or pro
//!   coaching job "within 12 months" of resigning; a common clause reads a
//!   job begun "within one-year after terminating his employment" as leaving
//!   for it; Deion Sanders's at Colorado lets him retire from coaching and
//!   pay nothing. It is the rest of the deal on the day he takes the job, so
//!   it shrinks as he waits.
//! - **Searches.** A school weighs that cost in what it can pay him
//!   (`pay::offer`, [`moving_cost`]).
//!
//! A deal is in the dollars of the year it was struck, as every coach's pay
//! in the world is (`staff::salary`), and pays the same sum each year it
//! runs. The books, the boss who weighs a buyout, the screens and the news
//! all read that one number.
//!
//! The terms a deal gets are the world's usual ones for the job
//! ([`terms`]). A deal whose terms were agreed at a table (your own staff's,
//! and your own contract: `front_office::your_deal`) is written over them
//! with [`write`].
//!
//! Sizes are proposed, not confirmed, except where a source is named.

use super::{Employer, Role, World};
use crate::calendar::{Date, Loudness};
use crate::world::coach::Contract;
use crate::world::data::Division;
use crate::world::finance::{college, nfl};
use crate::world::news::NewsKind;

/// What a school or club owes a coach it let go, paid by the month until
/// his deal would have ended.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Severance {
    /// None for the staff an older save let go (it kept only the sum).
    pub coach: Option<u32>,
    pub payer: Employer,
    pub role: Role,
    /// Owed a year: his salary at the buyout share.
    pub yearly: f64,
    /// The day he was let go.
    pub from: Date,
    /// The day his deal would have ended.
    pub until: Date,
    /// His pay in a new job comes off it.
    pub offset: bool,
}

impl Severance {
    /// What it pays a year beside a job that pays him `pay`.
    fn beside(&self, pay: f64) -> f64 {
        (self.yearly - if self.offset { pay } else { 0.0 }).max(0.0)
    }
}

/// What a coach who left a college job of his own will owes that school if
/// he coaches again soon: straight away for another job, or after resigning,
/// retiring or stepping away first.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Exit {
    pub coach: u32,
    pub from: Employer,
    pub role: Role,
    /// Owed for each year left on the deal the day he takes the new job:
    /// his salary at the exit share.
    #[serde(default)]
    pub yearly: f64,
    /// The day his deal would have ended.
    #[serde(default = "past")]
    pub until: Date,
    /// The last day a new job costs it: a year after he left, or the deal's
    /// end if that comes first.
    #[serde(default = "past")]
    pub due: Date,
}

/// An entry an older build left in the middle of a move, which kept only
/// the sum: over on the next day, as it was then.
fn past() -> Date {
    Date(0)
}

/// How long after he leaves a new job still costs him the exit money.
const EXIT_DAYS: i32 = 365;

/// The share of head coaches' college deals with an offset. Reported deals
/// go both ways: Brian Kelly's at LSU, James Franklin's at Penn State had
/// one, Jimbo Fisher's at Texas A&M, Billy Napier's at Florida and Lane
/// Kiffin's at LSU had none. No count of them is published.
const HEAD_OFFSET: f64 = 0.7;
/// What a college head coach owes of the rest of his deal if he leaves for
/// another job, by level (the biggest programs, the rest of the FBS, FCS,
/// Division II and NAIA): far less than a firing costs, about a tenth at
/// the top (Kiffin's $3 million on about four years at $9 million).
const HEAD_EXIT: [f64; 4] = [0.12, 0.25, 0.25, 0.1];
/// The same for an assistant on a deal of two years or more: a
/// coordinator's and a position coach's.
const ASSISTANT_EXIT: [f64; 2] = [0.2, 0.1];

/// A coach's deal, if he has one (none for a high school coach, whose pay
/// is a stipend, or a man out of work).
pub fn of(w: &World, c: usize) -> Option<&Contract> {
    w.coaches.get(c)?.deal()
}

/// An assistant's deal to change (a raise, a cut, more years). None for a
/// head coach: his is his own school's or club's to redo.
pub(crate) fn assistant_mut(w: &mut World, c: usize) -> Option<&mut Contract> {
    let co = w.coaches.get_mut(c)?;
    if co.job.is_none_or(|j| j.role == Role::HeadCoach) || co.deal().is_none() {
        return None;
    }
    co.contract.as_mut()
}

/// Writes a deal over the one the world gave him: the one door for terms
/// agreed at a table.
pub(crate) fn write(w: &mut World, c: usize, k: Contract) {
    if w.coaches[c].job.is_some() {
        w.coaches[c].contract = Some(k);
    }
}

/// The day a deal through season `through` ends: 31 January after it, as
/// college coaches' deals usually do.
pub fn ends(through: i32) -> Date {
    Date::ymd(through + 1, 1, 31)
}

/// The years left on a deal on day `d`.
pub fn years_left(k: &Contract, d: Date) -> f64 {
    d.days_to(ends(k.through)).max(0) as f64 / 365.25
}

/// Every buyout on coach `c`'s deal passes through here, what his school
/// owes him and what he owes it. The college sports law caps both at a
/// year's pay on a new deal once it is signed (`sports_act::buyout_cap`);
/// until then nothing limits them.
fn limit(w: &World, c: usize, at: Employer, role: Role, k: &Contract, owed: f64) -> f64 {
    crate::world::sports_act::buyout_cap(w, c, at, role, k).map_or(owed, |cap| owed.min(cap))
}

/// The share of what's left on his deal he'd be owed if he were let go
/// today: his deal's own, or less under the college sports law's cap.
pub fn owed_share(w: &World, c: usize) -> f64 {
    let (Some(k), Some(j)) = (of(w, c), w.coaches[c].job) else { return 0.0 };
    let rest = k.salary * years_left(k, w.today);
    match crate::world::sports_act::buyout_cap(w, c, j.employer, j.role, k) {
        Some(cap) if rest > 0.0 => k.buyout_share.min(cap / rest),
        _ => k.buyout_share,
    }
}

/// What letting coach `c` go on day `d` would cost: the rest of his deal at
/// its buyout share.
pub fn owed_on(w: &World, c: usize, d: Date) -> f64 {
    let (Some(k), Some(j)) = (of(w, c), w.coaches[c].job) else { return 0.0 };
    limit(w, c, j.employer, j.role, k, k.salary * k.buyout_share * years_left(k, d))
}

/// The same today.
pub fn owed(w: &World, c: usize) -> f64 {
    owed_on(w, c, w.today)
}

/// What coach `c` would owe his college if he left today for a job as
/// `role`: waived for an assistant who leaves to be a head coach.
pub fn exit_owed(w: &World, c: usize, role: Role) -> f64 {
    leaving(w, c).filter(|x| !waived(x.role, role)).map_or(0.0, |x| exit_now(w, &x))
}

/// The exit money he takes with him if he leaves his job today, whatever he
/// does next. None where his deal has none.
pub fn leaving(w: &World, c: usize) -> Option<Exit> {
    let (k, j) = (of(w, c)?, w.coaches[c].job?);
    exit_of(w, k, c, j.employer, j.role)
}

/// The exit money on a college job he has left already, while a new job
/// would still cost it.
pub fn standing_exit(w: &World, c: usize) -> Option<&Exit> {
    w.finance.exits.iter().rev().find(|x| x.coach == c as u32 && x.due > w.today)
}

/// What an exit comes to if he takes a new job today.
pub fn exit_now(w: &World, x: &Exit) -> f64 {
    x.yearly * years_until(x.until, w.today)
}

/// What an exit means for you, in a sentence for every screen that says it.
pub fn exit_words(w: &World, x: &Exit) -> String {
    format!(
        "Take another college or NFL job before {} and your new team pays {} to buy out the deal you left: {} today, less as time passes.{}",
        crate::calendar::date_text(x.due),
        super::employer_title(w, x.from),
        crate::numbers::money_said(exit_now(w, x)),
        head_free(x)
    )
}

/// What the deal you still work under would cost the team that takes you.
pub fn leaving_words(w: &World, x: &Exit) -> String {
    format!(
        "Take another college or NFL job today and your new team pays {} {} to buy you out. It gets less as time passes.{}",
        super::employer_title(w, x.from),
        crate::numbers::money_said(exit_now(w, x)),
        head_free(x)
    )
}

fn head_free(x: &Exit) -> &'static str {
    if x.role == Role::HeadCoach { "" } else { " A head coaching job costs them nothing." }
}

/// What taking you costs a team that made you an offer, in a sentence.
pub fn taking_words(w: &World, c: usize, e: Employer, role: Role) -> Option<String> {
    let out = exit_for(w, c, e, role);
    let from = w.coaches[c].job.map(|j| j.employer).or_else(|| standing_exit(w, c).map(|x| x.from))?;
    (out >= 1_000.0).then(|| {
        format!(
            "They pay {} {} to get you out of your deal there, and it comes off what they can offer you.",
            super::employer_title(w, from),
            crate::numbers::money_said(out)
        )
    })
}

/// What it costs employer `e` to get coach `c` out of the deals he has left
/// or would leave for a job as `role`. A team never pays itself.
pub fn exit_for(w: &World, c: usize, e: Employer, role: Role) -> f64 {
    if !pays_exits(e) {
        return 0.0;
    }
    let owed = |x: &Exit| if x.from == e || waived(x.role, role) { 0.0 } else { exit_now(w, x) };
    match w.coaches[c].job.map(|j| j.employer) {
        // What he owed from before was settled when he took this job.
        Some(at) if pays_exits(at) => leaving(w, c).map_or(0.0, |x| owed(&x)),
        _ => standing_exit(w, c).map_or(0.0, owed),
    }
}

fn exit_of(w: &World, k: &Contract, c: usize, at: Employer, role: Role) -> Option<Exit> {
    let (d, left) = (w.today, years_left(k, w.today));
    let (full, until) = (k.salary * k.exit_share, ends(k.through));
    // Kept as a sum a year, so a cap on the whole comes off each of them.
    let owed = limit(w, c, at, role, k, full * left);
    let yearly = if owed < full * left { owed / left } else { full };
    (matches!(at, Employer::College(_)) && yearly > 0.0 && until > d).then(|| Exit {
        coach: c as u32,
        from: at,
        role,
        yearly,
        until,
        due: d.add(EXIT_DAYS).min(until),
    })
}

fn waived(from: Role, to: Role) -> bool {
    to == Role::HeadCoach && from != Role::HeadCoach
}

/// Who pays another school to get its man: colleges and NFL clubs.
fn pays_exits(e: Employer) -> bool {
    matches!(e, Employer::College(_) | Employer::Nfl(_))
}

/// What hiring coach `c` away for `role` at `e` costs a year on top of his
/// pay: his exit money over the length of the deal he'd sign.
pub(crate) fn moving_cost(w: &World, c: usize, e: Employer, role: Role) -> f64 {
    let exit = exit_for(w, c, e, role);
    if exit > 0.0 { exit / length(w, c, e, role) as f64 } else { 0.0 }
}

/// How long a deal for a job usually runs, in seasons: a head coach's by
/// his program (`contract_years`; five in the NFL), a power conference
/// coordinator three and position coach two, other colleges a year at a
/// time, the NFL and the other leagues two or three.
pub(crate) fn length(w: &World, c: usize, e: Employer, role: Role) -> i32 {
    match (e, role) {
        (Employer::College(p), Role::HeadCoach) => super::contract_years(w, p),
        (Employer::Nfl(_), Role::HeadCoach) => 5,
        (Employer::College(p), _) if power(w, p) => {
            if matches!(role, Role::PositionCoach(_)) {
                2
            } else {
                3
            }
        }
        (Employer::College(_) | Employer::HighSchool(_), _) => 1,
        _ => 2 + (crate::world::folk::roll(w, 0xDEA1, c as u64) < 0.4) as i32,
    }
}

fn power(w: &World, p: usize) -> bool {
    w.programs[p].division == Division::FBS && w.programs[p].power_conference(w.year)
}

/// The terms a deal of `years` seasons for a job carries: the share of the
/// rest owed if he's fired, the share he owes if he leaves early, and
/// whether a new job's pay comes off the first.
///
/// - A college head coach's by his program (`buyout_share`, `HEAD_EXIT`).
/// - A college assistant on two years or more: half at a power conference
///   coordinator's desk, 30% for its position coaches, 40% elsewhere. A
///   deal a year at a time is paid to its end, which is not much.
/// - An NFL deal is guaranteed in full with an offset (SI, Fox Business on
///   Matt Rhule's).
/// - Another league's assistant: a quarter.
pub(crate) fn terms(w: &World, c: usize, e: Employer, role: Role, years: i32) -> (f64, f64, bool) {
    // Buyouts of both kinds grew with the pay from 1990 to 2015.
    let era = super::buyout_era(w.year);
    match (e, role) {
        (Employer::College(p), Role::HeadCoach) => {
            let exit = match w.programs[p].division {
                Division::FBS if power(w, p) => HEAD_EXIT[0],
                Division::FBS => HEAD_EXIT[1],
                Division::FCS => HEAD_EXIT[2],
                Division::D2 | Division::NAIA => HEAD_EXIT[3],
                Division::D3 | Division::JUCO => 0.0,
            };
            let offset = crate::world::folk::roll(w, 0xF_F5E7, (c as u64) << 16 ^ w.year as u64) < HEAD_OFFSET;
            (super::buyout_share(w, p), exit * era, offset)
        }
        (Employer::College(_), _) if years < 2 => (1.0, 0.0, true),
        (Employer::College(p), Role::PositionCoach(_)) => {
            (if power(w, p) { 0.3 } else { 0.4 }, ASSISTANT_EXIT[1], true)
        }
        (Employer::College(p), _) => (if power(w, p) { 0.5 } else { 0.4 }, ASSISTANT_EXIT[0], true),
        (Employer::Nfl(_), _) => (1.0, 0.0, true),
        (Employer::Other(_), Role::HeadCoach) | (Employer::HighSchool(_), _) => (0.0, 0.0, true),
        (Employer::Other(_), _) => (0.25, 0.0, true),
    }
}

/// The raise a deal at a power conference school carries each year. Those
/// deals are written with a step up every season (Mike Locksley's at
/// Maryland climbed $300,000 a year from $5.5M), a little smaller than the
/// market's growth, so a man deep in a long deal falls a little behind it.
/// Group of 5 deals stay flat: their staffs already cost what their schools'
/// pay line says. Proposed, not confirmed: sized so power staffs cost it
/// too (they ran 10 to 13% under it once PR 1513 took away a raise that
/// followed the whole market).
const YEARLY_STEP: f64 = 1.035;

/// The raise a deal here carries each 1 July past its first season
/// ([`step_up`]), for a page that shows the deal: none outside the power
/// conferences.
pub fn yearly_step(w: &World, e: Employer) -> Option<f64> {
    matches!(e, Employer::College(p) if power(w, p)).then_some(YEARLY_STEP - 1.0)
}

/// Each 1 July, before the books open: every coach at a power conference
/// school past his first season there gets his deal's yearly step.
pub(crate) fn step_up(w: &mut World) {
    let year = w.year;
    for c in 0..w.coaches.len() {
        let Some(Employer::College(p)) = w.coaches[c].job.filter(|j| j.first_season() < year).map(|j| j.employer)
        else {
            continue;
        };
        if !power(w, p) {
            continue;
        }
        let co = &mut w.coaches[c];
        if let Some(k) = co.contract.as_mut().filter(|k| k.through >= year) {
            k.salary = (k.salary * YEARLY_STEP).round();
        }
    }
}

/// A deal for a job at `salary` through season `through`, `years` long, on
/// the job's usual terms.
pub(crate) fn deal(w: &World, c: usize, e: Employer, role: Role, salary: f64, through: i32, years: i32) -> Contract {
    let (buyout_share, exit_share, offset) = terms(w, c, e, role, years);
    Contract { through, salary, buyout_share, exit_share, offset }
}

/// Whether a man whose job ended this way is owed the rest of his deal: a
/// firing, a new staff letting him go, the interim not kept on, the school
/// dropping football. Never one for cause.
fn owes(why: &str) -> bool {
    (why.starts_with("fired") && why != "fired for cause")
        || why.starts_with("let go by")
        || why == "let go to make room"
        || why == super::interim::NOT_KEPT
        || why == "his school dropped football"
}

/// Whether he left of his own will, for another job or before one (his exit
/// money): a promotion keeps him in the building.
fn walks(why: &str) -> bool {
    why != "promoted" && super::on_his_own(why)
}

/// His job at `at` ended today with deal `k` on it (`staff::leave`): the
/// buyout he is owed starts, or what he owes is kept for his next job.
pub(crate) fn ended(w: &mut World, c: usize, at: Employer, role: Role, k: &Contract, why: &str) {
    let today = w.today;
    w.finance.exits.retain(|x| x.due > today);
    if owes(why) && pays_exits(at) {
        let left = years_left(k, today);
        let owed = limit(w, c, at, role, k, k.salary * k.buyout_share * left);
        if owed > 0.0 {
            w.finance.severance.push(Severance {
                coach: Some(c as u32),
                payer: at,
                role,
                yearly: owed / left,
                from: today,
                until: ends(k.through),
                offset: k.offset,
            });
        }
    } else if walks(why) {
        let exit = exit_of(w, k, c, at, role);
        w.finance.exits.extend(exit);
    }
}

/// He was hired today (`staff::hire`): the school or club that hires him
/// pays his old school what he owes it, on both books. A job at a high
/// school or in another league costs nothing and leaves it standing.
pub(crate) fn hired(w: &mut World, c: usize, e: Employer, role: Role) {
    if !pays_exits(e) {
        return;
    }
    let owed = standing_exit(w, c).copied().filter(|x| x.from != e && !waived(x.role, role));
    w.finance.exits.retain(|x| x.coach != c as u32);
    let Some(x) = owed.filter(|_| w.finance.ready) else { return };
    let owed = exit_now(w, &x);
    post(w, e, owed);
    post(w, x.from, -owed);
    let money = crate::numbers::money_said(owed);
    let (new, old) = (super::employer_title(w, e), super::employer_title(w, x.from));
    let pays = if matches!(e, Employer::Nfl(_)) { "pay" } else { "pays" };
    if super::market::is_you(w, c) {
        let text = format!("{new} {pays} {old} {money} for you: the buyout for leaving your deal early.");
        super::market::note(w, crate::text::upper_first(&text));
    }
    let yours = crate::world::folk::Team::seat(w).map(|t| t.employer());
    let mine = yours == Some(e) || yours == Some(x.from);
    if !mine && (!w.recording || owed < 1.0e6) {
        return;
    }
    let text = format!("{new} {pays} {old} {money} for {}: the buyout for leaving his deal early.", w.coaches[c].name);
    let text = crate::text::upper_first(&text);
    if mine {
        crate::world::folk::post_mine(w, w.today, Loudness::Small, false, "people: staff", &text);
    } else {
        tell(w, e, c, NewsKind::CoachHired, text);
    }
}

fn tell(w: &mut World, at: Employer, c: usize, kind: NewsKind, text: String) {
    if !w.recording {
        return;
    }
    let (p, t) = match at {
        Employer::College(p) => (Some(p), None),
        Employer::Nfl(t) => (None, Some(t)),
        _ => (None, None),
    };
    let item = super::story(w, kind, p, t, &[c], text);
    w.news.push(item);
}

/// A fired head coach's new deal is signed: what it takes off his old
/// school's or club's buyout, when that is a story.
pub(crate) fn offset_told(w: &mut World, c: usize) {
    let Some(s) = w
        .finance
        .severance
        .iter()
        .copied()
        .find(|s| s.coach == Some(c as u32) && s.offset && s.role == Role::HeadCoach && s.until > w.today)
    else {
        return;
    };
    let Some(j) = w.coaches[c].job else { return };
    let full = s.yearly * years_until(s.until, w.today);
    let now = left(w, &s);
    if j.employer == s.payer || full - now < 1.0e6 {
        return;
    }
    let money = crate::numbers::money_said;
    let text = format!(
        "{}'s new job cuts what {} still {} him from {} to {}.",
        w.coaches[c].name,
        super::employer_title(w, s.payer),
        if matches!(s.payer, Employer::Nfl(_)) { "owe" } else { "owes" },
        money(full),
        if now > 0.0 { money(now) } else { "nothing".into() },
    );
    tell(w, s.payer, c, NewsKind::CoachHired, text);
}

fn years_until(until: Date, d: Date) -> f64 {
    d.days_to(until).max(0) as f64 / 365.25
}

/// What a severance costs a year as things stand today: less
/// what his new job pays, where the deal had an offset.
pub fn yearly_now(w: &World, s: &Severance) -> f64 {
    s.beside(s.coach.map_or(0.0, |c| crate::world::folk::hiring::pay_now(w, c as usize)))
}

/// What the deals coach `c` was let go from still owe him.
pub fn still_owed(w: &World, c: usize) -> impl Iterator<Item = &Severance> {
    w.finance.severance.iter().filter(move |s| s.coach == Some(c as u32) && s.until > w.today)
}

/// "owe" or "owes" and "pay" or "pays", by the team's name.
fn verbs(e: Employer) -> (&'static str, &'static str) {
    if matches!(e, Employer::Nfl(_)) { ("owe", "pay") } else { ("owes", "pays") }
}

/// What a deal you were let go from still pays you, in a sentence.
pub fn owed_words(w: &World, s: &Severance) -> String {
    let (team, until) = (super::employer_title(w, s.payer), crate::calendar::date_text(s.until));
    let (owe, pay) = verbs(s.payer);
    let money = crate::numbers::money_deal;
    let works = s.coach.is_some_and(|c| w.coaches[c as usize].job.is_some());
    let now = yearly_now(w, s);
    crate::text::upper_first(&if works && s.offset && now <= 0.0 {
        format!("Your job pays as much as {team} {owe} you, so they pay nothing while you have it.")
    } else if works {
        format!("{team} still {pay} you {} a year until {until}, on top of what your job pays.", money(now))
    } else {
        format!(
            "{team} {owe} you {} a year until {until}, {}.",
            money(now),
            if s.offset { "less what your next job pays you" } else { "whatever your next job pays you" }
        )
    })
}

/// What a deal you were let go from would pay you beside a new job at
/// `salary`, in a sentence.
pub fn beside_words(w: &World, s: &Severance, salary: f64) -> String {
    let (team, until) = (super::employer_title(w, s.payer), crate::calendar::date_text(s.until));
    let (owe, pay) = verbs(s.payer);
    let left = s.beside(salary);
    let money = crate::numbers::money_deal;
    crate::text::upper_first(&if !s.offset {
        format!("{team} {pay} you {} a year until {until}, whatever this job pays.", money(left))
    } else if left > 0.0 {
        format!(
            "What this job pays comes off what {team} {owe} you: they'd still pay you {} a year until {until}.",
            money(left)
        )
    } else {
        format!("This job pays as much as {team} {owe} you, so they'd pay nothing while you have it.")
    })
}

/// What is still to pay on it as things stand today.
pub fn left(w: &World, s: &Severance) -> f64 {
    yearly_now(w, s) * years_until(s.until, w.today)
}

/// What an employer still owes the assistants it let go.
pub fn owed_to_staff(w: &World, e: Employer) -> f64 {
    let sum: f64 =
        w.finance.severance.iter().filter(|s| s.payer == e && s.role != Role::HeadCoach).map(|s| left(w, s)).sum();
    sum.max(0.0)
}

/// What the coaches on a staff are paid a year today: a college's head coach and ten assistants, an NFL club's head coach and
/// two coordinators (the rest of its staff is the pool,
/// `finance::nfl::pool`).
pub fn payroll(w: &World, e: Employer) -> f64 {
    let pay = |c: usize| of(w, c).map_or(0.0, |k| k.salary);
    match e {
        Employer::College(p) => {
            let x = &w.programs[p];
            [x.head_coach, x.oc, x.dc].into_iter().chain(x.position_coaches.iter().copied()).flatten().map(pay).sum()
        }
        Employer::Nfl(t) => {
            let x = &w.nfl[t];
            [x.head_coach, x.oc, x.dc].into_iter().flatten().map(pay).sum()
        }
        _ => 0.0,
    }
}

/// What the buyouts an employer already owes will cost in the year from
/// `d`: its budget for them.
pub(crate) fn scheduled(w: &World, e: Employer, d: Date) -> f64 {
    let sum: f64 = w
        .finance
        .severance
        .iter()
        .filter(|s| s.payer == e)
        .map(|s| yearly_now(w, s) * years_until(s.until, d).min(1.0))
        .sum();
    sum.max(0.0)
}

/// Money out (or back in, below zero) on an employer's books today, this
/// year's dollars: a college's buyouts line, an NFL club's coaches' line.
fn post(w: &mut World, e: Employer, amount: f64) {
    let m = w.today.month();
    match e {
        Employer::College(p) => {
            if let Some(d) = w.finance.college.get_mut(p) {
                d.now.l[college::BUYOUTS] += amount as f32;
                d.cash_month(m, -(amount as f32));
            }
        }
        Employer::Nfl(t) => {
            if let Some(c) = w.finance.nfl.get_mut(t) {
                c.now.l[nfl::COACHES] += amount as f32;
                c.cash_month(m, -(amount as f32));
            }
        }
        _ => {}
    }
}

/// A bonus your own deal pays today, on the coaches' line of the books.
pub(crate) fn bonus_paid(w: &mut World, e: Employer, amount: f64) {
    let m = w.today.month();
    match e {
        Employer::College(p) => {
            if let Some(d) = w.finance.college.get_mut(p) {
                d.now.l[college::COACHES] += amount as f32;
                d.cash_month(m, -(amount as f32));
            }
        }
        _ => post(w, e, amount),
    }
}

/// The first of the month: every buyout pays its twelfth, and the ones
/// whose deals would have ended by now are done.
pub(crate) fn month(w: &mut World) {
    let today = w.today;
    let list = std::mem::take(&mut w.finance.severance);
    for s in &list {
        let paid = yearly_now(w, s) / 12.0;
        if paid > 0.0 {
            post(w, s.payer, paid);
        }
    }
    w.finance.severance = list.into_iter().filter(|s| s.until > today).collect();
}

/// The morning: exit money no new job can cost any more is gone, and so is
/// that of a coach who is done (you are never done for good).
pub(crate) fn day(w: &mut World) {
    let today = w.today;
    let coaches = &w.coaches;
    w.finance.exits.retain(|x| x.due > today && coaches.get(x.coach as usize).is_some_and(|c| !c.retired));
}

/// A file whose coaches' pay is in 2024 dollars (`Finance::year_money`): the
/// deals, what is owed on them, your juniors' raises, the market's reads and
/// the college and NFL jobs offered to you move into this year's dollars,
/// at which the books already paid them. Runs once, as the file loads.
pub(crate) fn into_year_money(w: &mut World) {
    if w.finance.year_money {
        return;
    }
    w.finance.year_money = true;
    let x = super::pay::year_index(w.year);
    for co in &mut w.coaches {
        if co.deal().is_some()
            && let Some(k) = co.contract.as_mut()
        {
            k.salary *= x;
        }
    }
    for s in &mut w.finance.severance {
        s.yearly *= x;
    }
    for e in &mut w.finance.exits {
        e.yearly *= x;
    }
    let staff = &mut w.folk.staff;
    for d in &mut staff.old_deals {
        d.salary *= x;
    }
    for o in &mut staff.old_owed {
        o.1 *= x;
    }
    for j in &mut staff.junior_pay {
        j.2 *= x;
    }
    for m in &mut staff.market {
        m.1 *= x as f32;
    }
    for t in &mut w.folk.hiring.talks {
        t.ask *= x;
        t.named = t.named.map(|n| n * x);
        t.need = t.need.map(|n| n * x);
        t.counter = t.counter.map(|(pay, rung)| (pay * x, rung));
        t.haggle = t.haggle.map(|(now, walk)| (now * x, walk * x));
        for terms in t.last.iter_mut().chain(t.thinking.as_mut().map(|(_, terms)| terms)) {
            terms.salary *= x;
        }
    }
    if let Some(k) = w.career.as_mut() {
        // A high school's offer was in its own year's dollars already.
        for o in k.market.offers.iter_mut().filter(|o| !matches!(o.employer, Employer::HighSchool(_))) {
            o.pay *= x;
        }
    }
}

/// A world or save from before the one store: the assistants' deals move
/// onto the coaches, the deals of every college coach get their exit terms,
/// and what you owed the staff you let go this year is paid over the next
/// twelve months. Runs once.
pub(crate) fn carry_over(w: &mut World) {
    if w.finance.one_store {
        return;
    }
    w.finance.one_store = true;
    for d in std::mem::take(&mut w.folk.staff.old_deals) {
        let Some(co) = w.coaches.get(d.coach) else { continue };
        let Some(j) = co.job.filter(|j| j.role != Role::HeadCoach) else { continue };
        if matches!(j.employer, Employer::HighSchool(_)) {
            continue;
        }
        // The share it was signed at stays; none written meant the job's
        // usual terms.
        let years = if d.buyout > 0.0 { 2 } else { 1 };
        let mut k = deal(w, d.coach, j.employer, j.role, d.salary, d.through, years);
        if d.buyout > 0.0 {
            k.buyout_share = d.buyout as f64;
        }
        w.coaches[d.coach].contract = Some(k);
    }
    for c in 0..w.coaches.len() {
        let co = &w.coaches[c];
        let (Some(k), Some(j)) = (co.deal().copied(), co.job) else { continue };
        if j.role == Role::HeadCoach && matches!(j.employer, Employer::College(_)) {
            let (_, exit_share, offset) = terms(w, c, j.employer, j.role, 2);
            w.coaches[c].contract = Some(Contract { exit_share, offset, ..k });
        }
    }
    let year = w.year;
    let owed: f64 = w.folk.staff.old_owed.iter().filter(|x| x.0 >= year).map(|x| x.1).sum();
    w.folk.staff.old_owed.clear();
    if let Some(t) = crate::world::folk::Team::seat(w)
        && owed > 0.0
        && pays_exits(t.employer())
    {
        w.finance.severance.push(Severance {
            coach: None,
            payer: t.employer(),
            role: Role::OffensiveCoordinator,
            yearly: owed,
            from: w.today,
            until: w.today.add(365),
            offset: false,
        });
    }
    // This year's budgets were set without the assistants.
    if w.finance.ready {
        college::budget_pay(w);
        nfl::budget_pay(w);
    }
}
