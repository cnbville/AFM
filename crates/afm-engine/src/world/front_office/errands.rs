//! Sending a coach to talk for you (delegation step 5,
//! `docs/design/delegation.md`, "Sending a coach with orders"). You pick who
//! goes, what for, how far he may go on money and what he may promise; he
//! sits down with the man and comes back with a text message. Nothing is
//! agreed without your Yes.
//!
//! - **Who**: a recruit, a transfer or your own player, with whoever decides
//!   for him ([`sheet`] lines up who fits, with why).
//! - **The order** ([`Order`]): a commitment, an official visit or your own
//!   player's word that he stays; a limit on the money; the promises he may
//!   make (nothing ticked, nothing promised); text you the counter or walk
//!   away when the limit isn't enough.
//! - **The talk** (`arrive`): he makes your case as any coach does
//!   (`case::one_step`), then bargains: your Negotiation times his
//!   (`dealing::share`) in place of the 2% a point your own offers get. The
//!   man's price is what would bring him to say yes by the same reads your
//!   own offers meet (`offer_read`, `deals::lean_after`).
//! - **The text** ([`Text`]): what he has, every condition in it, Yes or No.
//!   The clock waits for your answer. Past your limit your Yes raises it for
//!   this man alone; after a No he goes back in once or comes home.
//! - **How it goes wrong**: a poor bargainer shows how far you'd go, a poor
//!   reader of people brings back a number higher than it had to be, one who
//!   oversells has the man ask you whether it's true, and one who pushes too
//!   hard stops the man picking up for your staff a while.
//!
//! What was struck keeps the pair's price ([`struck`]) as long as the money
//! stands, so the man reads it the same on signing day as on the phone.
//!
//! Draws are keyed by the errand, so no other draw in the world moves. Every
//! size here is Claude's, proposed, not confirmed.

use super::college::{self, VisitKind};
use super::{asking, dollars, index_of, key, key_n, note, portal, program, tell};
use crate::calendar::{Date, Period, Weekday, zone};
use crate::player::PlayingTime;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::clock::hour;
use crate::world::coach::Group;
use crate::world::dealing::{self, Man};
use crate::world::folk::claims::Ear;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::deals::{self, STAY_LEAN};
use crate::world::folk::persona::talk::{DEALS, recruit};
use crate::world::folk::persona::terms::{Give, Offer};
use crate::world::folk::persona::wanting;
use crate::world::folk::persona::wants::WantKind;
use crate::world::folk::{self, Team, bonds, case, coach_look, dialogue, facts, reach, talk_worth, talks};
use crate::world::front_office::offer_read;
use crate::world::{Stage, World, names, ncaa, recruiting as rec};

/// A call is back at the first stop at least this long after you send him.
pub const CALL_MINUTES: u16 = 60;
/// Past this many miles a home visit keeps him out overnight.
pub const OVERNIGHT_MILES: f64 = 400.0;
/// A home visit is set within this many days, or not at all.
pub const VISIT_AHEAD: i32 = 21;
/// A text you leave this many days brings him home with nothing.
pub const TEXT_DAYS: i32 = 3;
/// How much of the way from the man's number to your limit (or what he asks,
/// if that is lower) the coach gives away: this at Negotiation 0, less a
/// point, more or less by the day, never past [`LEAK_MOST`].
pub const LEAK: f64 = 0.55;
pub const LEAK_POINT: f64 = 0.03;
pub const LEAK_DAY: f64 = 0.15;
pub const LEAK_MOST: f64 = 0.6;
/// How often he misreads the man: this at Relationships 0, less a point and
/// less for a man close to him, a face to face talk [`FACE`] of it. The
/// number he brings back is then a tenth to a quarter too high.
pub const MISREAD: f64 = 0.34;
pub const MISREAD_POINT: f64 = 0.018;
pub const MISREAD_BOND: f64 = 0.15;
pub const FACE: f64 = 0.6;
/// A promise you left off comes with his number past your limit when it
/// brings that number under this share of the one without it.
const WORTH_A_PROMISE: f64 = 0.9;
/// How often he tells a man who wants to play more than you said: less by
/// Relationships, more for an ambitious coach.
pub const OVERSELL: f64 = 0.24;
pub const OVERSELL_POINT: f64 = 0.012;
pub const OVERSELL_AMBITION: f64 = 0.006;
/// How often he pushes too hard when he comes up short: less by
/// Relationships, more by his temper, [`AGAIN`] times as often the second
/// time he goes in.
pub const PUSH: f64 = 0.30;
pub const PUSH_POINT: f64 = 0.015;
pub const PUSH_TEMPER: f64 = 0.01;
pub const AGAIN: f64 = 1.6;
/// How long the man doesn't pick up for your staff then, in days.
pub const COLD: (i32, i32) = (7, 14);
/// What a pushed player of yours thinks less of that coach (closeness).
pub const PUSHED_BOND: f32 = -0.04;
/// What a second sitting wins of what the first left on the table, at
/// Negotiation 20.
pub const SECOND: f64 = 0.35;
/// Errands kept once they're over.
const KEEP: usize = 60;

/// How he talks to the man.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum How {
    /// On the phone, back the same day.
    #[default]
    Call,
    /// In his home, on a day the calendar allows: a day or two.
    Home,
    /// In the building, with a player of yours: back the same day.
    Here,
    /// On the phone with the people around him (`asking`), never with him.
    Around,
}

/// What for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Goal {
    /// His commitment.
    #[default]
    Commit,
    /// An official visit.
    Visit,
    /// Your own player's word that he stays, and his deal for it.
    Keep,
    /// What other schools offered him (`asking`, delegation step 6).
    Offers,
}

/// Something the coach may promise him when you tick it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Word {
    Visit,
    /// An offer for a brother or cousin of his.
    Family(u32),
    /// A real role, never a starting job.
    Role,
    Tutor,
    Council,
}

/// Your order.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Order {
    pub coach: usize,
    pub goal: Goal,
    pub how: How,
    /// The most a year he may say yes to for you. None: no new money.
    pub limit: Option<f64>,
    pub may: Vec<Word>,
    /// Walk away when it isn't enough, instead of texting you the counter.
    pub walk: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    /// On his way, or with the man.
    #[default]
    Out,
    /// His text waits for your answer.
    Waiting,
    Done,
}

/// What a text is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// He has a deal inside your order, or one promise past it.
    Deal,
    /// The man wants more than your limit.
    Over,
    /// The man himself: "Coach Davis told me ...". Back it or correct it.
    Told,
    /// What other schools offered him, as the coach heard it: nothing to
    /// say yes to.
    Heard,
}

/// The message on your screen.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Text {
    pub kind: Kind,
    /// His yearly money in all once you say yes; None: money isn't in it.
    pub money: Option<f64>,
    /// Your yes means new money for him.
    pub raise: bool,
    pub terms: Vec<Word>,
    /// The ones of them you hadn't ticked.
    pub extra: Vec<Word>,
    /// The day of his visit.
    pub visit: Option<Date>,
    /// What the coach told him that you never said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told: Option<Word>,
    pub body: String,
    pub since: Date,
}

/// How an errand came out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tone {
    Good,
    #[default]
    Plain,
    Bad,
}

/// A coach you sent.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Errand {
    pub id: u32,
    pub player: u32,
    pub program: usize,
    pub order: Order,
    pub sent: Date,
    /// The day and minute he texts you.
    pub back: (Date, u16),
    /// 1, or 2 once you sent him back in.
    pub trip: u8,
    pub state: State,
    pub text: Option<Text>,
    /// Your No is in: he goes back in once, or comes home.
    pub declined: bool,
    /// He pushed too hard: this talk is his last, and without your Yes the
    /// man stops picking up for your staff.
    pub hard: bool,
    /// The price he brought back against the man's own number, and your
    /// limit when he went, for the word that gets back afterwards.
    pub slip: Option<Slip>,
    pub ended: Option<Date>,
    pub outcome: String,
    pub tone: Tone,
}

/// Why he brought back more than it had to cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Slip {
    /// He let them see your limit.
    Shown,
    /// He read the man wrong.
    Misread,
}

/// Money a coach struck for you with a man.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Struck {
    pub player: u32,
    pub program: usize,
    /// His yearly money in all when it was struck.
    pub amount: f64,
    /// What a dollar of it is to him (`dealing::said`).
    pub said: f64,
}

impl Errand {
    /// His text in one line, with whose it is.
    pub fn headline(&self, w: &World) -> String {
        let body = self.text.as_ref().map_or("", |t| t.body.as_str());
        let from = match self.text.as_ref().map(|t| t.kind) {
            Some(Kind::Told) => index_of(w, self.player).map_or("He".into(), |i| w.people[i].name.clone()),
            _ => coach_name(w, self.order.coach),
        };
        format!("{from}: {body}")
    }
}

/// Every coach you sent, and what they struck.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Errands {
    pub list: Vec<Errand>,
    pub struck: Vec<Struck>,
    /// The men who don't pick up for your staff, and until when.
    pub cold: Vec<(u32, Date)>,
    /// What your coaches found out about other schools' offers, the last of
    /// each man (`asking`).
    pub found: Vec<asking::Found>,
    /// (player, school): the schools that know you are after him.
    pub tipped: Vec<(u32, usize)>,
    pub next: u32,
}

/// Your answer to a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    /// After your No: back in once.
    Back,
    /// After your No: come home.
    Home,
    /// What the coach told him stands: it's your promise now.
    Stand,
    /// It doesn't: you tell him so.
    Correct,
    /// You read what he found out.
    Read,
}

impl Answer {
    pub fn from_key(k: &str) -> Option<Answer> {
        Some(match k {
            "yes" => Answer::Yes,
            "no" => Answer::No,
            "back" => Answer::Back,
            "home" => Answer::Home,
            "stand" => Answer::Stand,
            "correct" => Answer::Correct,
            "read" => Answer::Read,
            _ => return None,
        })
    }
}

// --- Names and words ----------------------------------------------------------------------

fn first(w: &World, i: usize) -> String {
    w.people[i].name.split_whitespace().next().unwrap_or("He").to_string()
}

/// "Coach Davis".
pub fn coach_name(w: &World, c: usize) -> String {
    w.coaches.get(c).map_or_else(|| "Your coach".into(), |x| format!("Coach {}", names::surname_of(&x.name)))
}

/// A promise in words, with the day of a visit when it's set.
pub fn word_text(w: &World, x: Word, visit: Option<Date>) -> String {
    match x {
        Word::Visit => visit.map_or_else(
            || "an official visit".into(),
            |d| format!("an official visit on {}", crate::calendar::text::date_words(d)),
        ),
        Word::Family(b) => {
            format!("an offer for {}", index_of(w, b).map_or("his brother", |k| w.people[k].name.as_str()))
        }
        Word::Role => "a real role".into(),
        Word::Tutor => "a tutor".into(),
        Word::Council => "a seat on the leadership council".into(),
    }
}

fn give(x: Word) -> Option<Give> {
    match x {
        Word::Visit => None,
        Word::Family(b) => Some(Give::Scholarship(Some(b))),
        Word::Role => Some(Give::Role(1)),
        Word::Tutor => Some(Give::Tutor),
        Word::Council => Some(Give::Council),
    }
}

/// "a, b and c".
pub(super) fn listed(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [x] => x.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A coach's numbers said out loud: to $1,000 under $50,000, to $5,000 past
/// it.
fn step(x: f64) -> f64 {
    if x < 50_000.0 { 1_000.0 } else { 5_000.0 }
}

// --- Who he is to you ---------------------------------------------------------------------

/// Who the man is to you.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Recruit,
    Transfer,
    Own,
}

/// His place in the world, your program and who he is to you, or why you
/// can't send anyone.
pub fn who(w: &World, id: u32) -> Result<(usize, usize, Who), String> {
    let j = program(w).ok_or("You send coaches as a college head coach.")?;
    let i = index_of(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.stage == Stage::College && p.college == Some(j) {
        if p.cal.portal.is_some() {
            return Err("He's in the portal: only your own word can bring him back.".into());
        }
        return Ok((i, j, Who::Own));
    }
    if offer_read::is_transfer(w, i) {
        return Ok((i, j, Who::Transfer));
    }
    college::recruitable(w, i)?;
    Ok((i, j, Who::Recruit))
}

/// Why nobody of yours can talk to him now, whatever for.
fn open(w: &World, id: u32) -> Result<(usize, usize, Who), String> {
    let (i, j, who) = who(w, id)?;
    let e = &w.front_office.errands;
    if let Some(x) = e.list.iter().find(|x| x.player == id && x.state != State::Done && !asking::is(x)) {
        return Err(match x.state {
            State::Waiting => "A text about him waits for your answer.".into(),
            _ => format!("{} is talking to him for you already.", coach_name(w, x.order.coach)),
        });
    }
    if let Some((_, until)) = e.cold.iter().find(|x| x.0 == id && x.1 > w.today) {
        return Err(format!(
            "He isn't picking up for your staff until {}. You can still call him yourself.",
            crate::calendar::date_text(*until)
        ));
    }
    if w.people[i].cal.signed.is_some() {
        return Err("He has signed.".into());
    }
    Ok((i, j, who))
}

fn committed_here(w: &World, i: usize, j: usize, who: Who) -> bool {
    match who {
        Who::Recruit => w.people[i].cal.commit.is_some_and(|c| c.0 == j),
        Who::Transfer => portal::committed_to(w, w.people[i].player.id),
        Who::Own => false,
    }
}

/// Whether you can send a coach for this, or why not.
pub fn goal_rule(w: &World, id: u32, goal: Goal) -> Result<(), String> {
    let (i, j, who) = open(w, id)?;
    let p = &w.people[i];
    match (who, goal) {
        (Who::Own, Goal::Keep) => {
            if !college::on_payroll(w, p, j) {
                return Err("This is his last season here: there is nothing to keep him for.".into());
            }
            if super::quiet_cut::of(w, id).is_some() {
                return Err("His deal is on a quiet plan: take it off first.".into());
            }
            Ok(())
        }
        (_, Goal::Offers) => asking::rule(w, id).map(|_| ()),
        (Who::Own, _) => Err("He plays for you.".into()),
        (_, Goal::Keep) => Err("He doesn't play for you.".into()),
        (_, _) if committed_here(w, i, j, who) => Err("He has told you yes already.".into()),
        (Who::Recruit, Goal::Commit) => {
            if p.stage == Stage::PrepSchool || p.stage == Stage::College || p.class_of != rec::next_class(w) {
                return Err("Only the class signing next says yes now. Send him for a visit, or wait.".into());
            }
            if !college::offered_here(w, id) {
                offerable(w, j, id)?;
            }
            if let Some(why) = college::class_full(w, j, id) {
                return Err(format!("Your class has no place for him: {}.", why.words(p.player.position)));
            }
            Ok(())
        }
        (Who::Transfer, Goal::Commit) => {
            college::portal_offer_rule(w, id)?;
            if portal::your_room(w).is_some_and(|(n, limit)| n >= limit) {
                return Err("Your roster is full: there is no place to offer him.".into());
            }
            Ok(())
        }
        (Who::Transfer, Goal::Visit) if !portal::offered_to(w, id) => {
            Err("A transfer visits the schools that offered him: offer him a place first.".into())
        }
        (_, Goal::Visit) => {
            if visits(w, id, who).is_empty() {
                return Err("No day is open for an official visit.".into());
            }
            Ok(())
        }
    }
}

/// Whether you could offer him a scholarship today, whoever holds the board.
fn offerable(w: &World, j: usize, id: u32) -> Result<(), String> {
    college::offer_open(w, j, id).map(|_| ())
}

fn visits(w: &World, id: u32, who: Who) -> Vec<Date> {
    let v = if who == Who::Transfer {
        portal::visit_dates(w, id, VisitKind::Official)
    } else {
        college::visit_dates(w, id, VisitKind::Official)
    };
    v.into_iter().map(|x| x.0).collect()
}

/// The first of his open visit days he says yes to, trying `n` of them.
fn yes_day(w: &World, id: u32, who: Who, n: usize) -> Result<Date, String> {
    let mut no = "No day is open for an official visit.".to_string();
    for d in visits(w, id, who).into_iter().take(n.max(1)) {
        let r = if who == Who::Transfer {
            portal::visit_reply(w, id, VisitKind::Official, d)
        } else {
            college::visit_reply(w, id, VisitKind::Official, d)
        };
        match r {
            Ok(_) => return Ok(d),
            Err(e) => no = e,
        }
    }
    Err(no)
}

// --- When he's back -------------------------------------------------------------------------

/// Your next stop at least `ahead` minutes from now, the evening's for a boy
/// who is in school by day.
fn next_stop(w: &World, ahead: u16, evening: bool) -> (Date, u16) {
    let z = w.seat_zone();
    let fits = |k: usize| if evening { k == 4 } else { k >= 1 };
    for n in 0..3 {
        let d = w.today.add(n);
        let from = if n == 0 { w.played.saturating_add(ahead) } else { 0 };
        if let Some((_, m)) = z.stops(d).into_iter().enumerate().find(|&(k, m)| fits(k) && m >= from) {
            return (d, m);
        }
    }
    let d = w.today.add(1);
    (d, z.stops(d)[4])
}

/// The next day an assistant may sit down in his home: a contact period's
/// day, never a Sunday, for a senior (`college::visit_rule`'s rules less the
/// head coach's one visit, which stays yours).
fn home_day(w: &World, i: usize, j: usize, who: Who) -> Result<Date, String> {
    if who == Who::Transfer {
        return (1..=VISIT_AHEAD)
            .map(|n| w.today.add(n))
            .find(|&d| portal::visit_rule(w, i, VisitKind::Home, d).is_none())
            .ok_or_else(|| "No home visit fits before he decides.".into());
    }
    let free = w.sandbox(crate::world::sandbox::Switch::ContactRules);
    if !free && w.people[i].class_of > rec::next_class(w) {
        return Err("Coaches visit seniors at home.".into());
    }
    (1..=VISIT_AHEAD)
        .map(|n| w.today.add(n))
        .find(|&d| d.weekday() != Weekday::Sun && (free || w.period(j, d) == Period::Contact))
        .ok_or_else(|| "No contact period in the next three weeks: your coaches can only call him.".into())
}

/// When a coach you send today texts you, or why he can't go that way.
pub fn back_at(w: &World, id: u32, how: How) -> Back {
    let (i, j, who) = who(w, id)?;
    let school = w.people[i].stage == Stage::HighSchool;
    match (who, how) {
        (Who::Own, How::Here) => Ok(next_stop(w, CALL_MINUTES, false)),
        (Who::Own, _) => Err("He's in your building: your coach sits down with him.".into()),
        (_, How::Here | How::Around) => Err("He isn't in your building.".into()),
        (Who::Recruit, How::Call) => {
            reach::call_rule(w, id)?;
            Ok(next_stop(w, CALL_MINUTES, school))
        }
        (Who::Transfer, How::Call) => {
            portal::call_rule(w, id)?;
            Ok(next_stop(w, CALL_MINUTES, false))
        }
        (_, How::Home) => {
            let d = home_day(w, i, j, who)?;
            let far = rec::home_miles(&w.high_schools, &w.people[i], &w.programs[j]) > OVERNIGHT_MILES;
            let z = w.seat_zone();
            Ok(if far { (d.add(1), z.stops(d.add(1))[1]) } else { (d, z.stops(d)[4]) })
        }
    }
}

// --- The order sheet ------------------------------------------------------------------------

/// A coach who could go.
#[derive(Clone, Debug)]
pub struct Fit {
    pub coach: usize,
    pub role: String,
    /// Your staff's reads of him.
    pub people: (u8, u8),
    pub money: (u8, u8),
    /// Why he fits this man, or nothing special.
    pub why: String,
}

/// The money on the sheet.
#[derive(Clone, Copy, Debug)]
pub struct Purse {
    /// What he has from you, or holds as your offer, a year.
    pub now: f64,
    /// The usual limit, filled in.
    pub usual: f64,
    /// The most your budget has for him; None when nothing limits it.
    pub room: Option<f64>,
}

/// The day and minute he texts you going one way, or why he can't go.
pub type Back = Result<(Date, u16), String>;

/// Everything you pick from, the usual choices first.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub who: Who,
    /// Best fit first.
    pub coaches: Vec<Fit>,
    /// Each goal, and why not when it's closed today.
    pub goals: Vec<(Goal, Option<String>)>,
    /// Each way to talk to him, and when he's back or why not.
    pub hows: Vec<(How, Back)>,
    /// None outside the NIL era and at a service academy.
    pub money: Option<Purse>,
    /// Each promise and whether it's ticked as you open the sheet.
    pub words: Vec<(Word, bool)>,
}

/// Every on-field assistant of yours and how well he fits this man.
fn lineup(w: &World, i: usize, j: usize, who: Who) -> Vec<Fit> {
    let p = &w.people[i];
    let id = p.player.id;
    let spot = w.programs[j].position_coaches[Group::of(p.player.position) as usize];
    let area = (who == Who::Recruit).then(|| crate::world::scouting::dept::recruiter_for(w, j, i)).flatten();
    let side = match Group::of(p.player.position) {
        Group::Specialists => None,
        g if g.offense() => w.programs[j].oc,
        _ => w.programs[j].dc,
    };
    let rel = coach_look::facet_index("relationships").unwrap_or(0);
    let mid = |r: (u8, u8)| (r.0 as f64 + r.1 as f64) / 2.0;
    let mut men: Vec<usize> = facts::assistants(w, Team::College(j)).into_iter().map(|x| x.0).collect();
    men.sort_unstable();
    men.dedup();
    let you = w.career.as_ref().map(|c| c.coach);
    let mut v: Vec<(f64, Fit)> = men
        .into_iter()
        .filter(|&c| Some(c) != you)
        .map(|c| {
            let (people, money) = (coach_look::read(w, c, rel), coach_look::read(w, c, coach_look::NEGOTIATION));
            let close = bonds::close(w, id, Some(c)) as f64;
            let mut why = Vec::new();
            if close >= talk_worth::CLOSE_GOOD {
                why.push("he trusts him".to_string());
            } else if close > talk_worth::CLOSE_BARELY && who == Who::Own {
                why.push("they know each other".to_string());
            }
            if Some(c) == area {
                why.push("recruits his area".into());
            }
            if Some(c) == spot {
                why.push(if who == Who::Own { "his position coach" } else { "would coach him" }.into());
            } else if Some(c) == side {
                why.push("runs his side of the ball".into());
            }
            let ties = 6.0 * close
                + if Some(c) == area { 2.0 } else { 0.0 }
                + if Some(c) == spot { 2.5 } else { 0.0 }
                + if Some(c) == side { 1.0 } else { 0.0 };
            let score = 0.5 * mid(people) + 0.5 * mid(money) + ties;
            (score, Fit { coach: c, role: facts::coach_role(w, c), people, money, why: why.join(", ") })
        })
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.coach.cmp(&b.1.coach)));
    v.into_iter().map(|x| x.1).collect()
}

/// Whether money can be in it today.
fn paying(w: &World, j: usize) -> bool {
    ncaa::nil_open(&w.programs[j], w.today.year())
        && (ncaa::nil_era(w.today.year()) || w.today >= Date::ymd(ncaa::NIL_START, 7, 1))
}

/// His yearly money from you today, in all: (the part you set, the
/// collective's).
fn holds(w: &World, i: usize, who: Who) -> (f64, f64) {
    let id = w.people[i].player.id;
    match who {
        Who::Own => college::deal_now(w, id).unwrap_or((0.0, 0.0)),
        Who::Recruit => {
            let (a, b) = college::numbers(w, id);
            (a.unwrap_or(0.0), b.unwrap_or(0.0))
        }
        Who::Transfer => portal::numbers(w, id),
    }
}

/// What you'd say for him without a coach's help: a recruit's usual offer, a
/// transfer's usual price, your own player's market or what you paid him
/// last July, the higher (as he counts it himself, `deals::numbers_by`).
fn usual(w: &World, i: usize, j: usize, who: Who) -> f64 {
    match who {
        Who::Recruit => rec::usual_nil_offer(w, j, i),
        Who::Transfer => {
            let (a, b) = rec::portal_usual(w, j, i);
            a + b
        }
        Who::Own => college::market_price(w, i).unwrap_or(0.0).max(w.people[i].nil_paid()),
    }
}

/// What it takes against the other schools: the highest number your coaches
/// heard of (`asking`), or, before anybody asked around, what the market
/// pays for a transfer who played like him. Your own usual price reads your
/// budget and the place he had last year, so for the best men in the portal
/// it sat far under what they go for, and a coach sent on it came home with
/// nothing.
fn others(w: &World, i: usize, j: usize, who: Who) -> f64 {
    match (who, asking::top_heard(w, w.people[i].player.id)) {
        (Who::Own, _) => 0.0,
        (_, Some(x)) => x,
        (Who::Transfer, None) => crate::world::nil_bid::Market::new(w).portal_price(w, i, j).unwrap_or(0.0),
        (Who::Recruit, None) => 0.0,
    }
}

/// The most your budget has for his yearly money in all.
fn room(w: &World, i: usize, j: usize, who: Who) -> Option<f64> {
    let (s, c) = holds(w, i, who);
    if who == Who::Own {
        let b = college::budget(w, j);
        let left = if college::newcomer(w, &w.people[i]) { b.for_new } else { b.left };
        return (!b.unlimited).then(|| left.max(0.0) + s + c);
    }
    college::money_room(w, w.people[i].player.id).map(|x| x.max(s) + c)
}

fn purse(w: &World, i: usize, j: usize, who: Who) -> Option<Purse> {
    if !paying(w, j) {
        return None;
    }
    let (s, c) = holds(w, i, who);
    let now = s + c;
    let room = room(w, i, j, who);
    let u = usual(w, i, j, who).max(others(w, i, j, who)).max(now).min(room.unwrap_or(f64::INFINITY));
    Some(Purse { now, usual: ((u / step(u)).ceil() * step(u)).min(room.unwrap_or(f64::INFINITY)).max(now), room })
}

/// The promises he could make for you here.
fn words(w: &World, i: usize, j: usize, who: Who) -> Vec<(Word, bool)> {
    let id = w.people[i].player.id;
    let mut v = Vec::new();
    if who != Who::Own {
        if !visits(w, id, who).is_empty() {
            v.push((Word::Visit, true));
        }
        if let Some(b) = deals::family_to_offer(w, i, j).filter(|_| who == Who::Recruit) {
            v.push((Word::Family(b), false));
        }
    }
    if !role_promised(w, i, j, who) {
        v.push((Word::Role, false));
    }
    if who == Who::Own {
        v.push((Word::Tutor, false));
        if !w.folk.rules.council.contains(&id) {
            v.push((Word::Council, false));
        }
    }
    v
}

/// Whether a promise about his role is on his file already.
fn role_promised(w: &World, i: usize, j: usize, who: Who) -> bool {
    let id = w.people[i].player.id;
    match who {
        Who::Recruit => case::of(&w.people[i], j).is_some_and(|c| c.promise != 0),
        Who::Transfer => portal::promised(w, id).is_some(),
        Who::Own => false,
    }
}

/// What a coach can be sent for, and how, before who goes.
struct Ways {
    i: usize,
    j: usize,
    who: Who,
    goals: Vec<(Goal, Option<String>)>,
    hows: Vec<(How, Back)>,
}

fn ways(w: &World, id: u32) -> Result<Ways, String> {
    let (i, j, who) = open(w, id)?;
    let goals: &[Goal] = if who == Who::Own { &[Goal::Keep] } else { &[Goal::Commit, Goal::Visit] };
    let goals: Vec<(Goal, Option<String>)> = goals.iter().map(|&g| (g, goal_rule(w, id, g).err())).collect();
    if let Some(why) = goals.iter().all(|g| g.1.is_some()).then(|| goals[0].1.clone()).flatten() {
        return Err(why);
    }
    let hows: &[How] = if who == Who::Own { &[How::Here] } else { &[How::Call, How::Home] };
    let hows: Vec<_> = hows.iter().map(|&h| (h, back_at(w, id, h))).collect();
    if let Some((_, Err(why))) = hows.iter().all(|h| h.1.is_err()).then(|| &hows[0]) {
        return Err(why.clone());
    }
    if facts::assistants(w, Team::College(j)).is_empty() {
        return Err("You have no assistant to send.".into());
    }
    Ok(Ways { i, j, who, goals, hows })
}

/// The order sheet for a man, or why you can't send anyone.
pub fn sheet(w: &World, id: u32) -> Result<Sheet, String> {
    let Ways { i, j, who, goals, hows } = ways(w, id)?;
    let coaches = lineup(w, i, j, who);
    Ok(Sheet { who, coaches, goals, hows, money: purse(w, i, j, who), words: words(w, i, j, who) })
}

/// Why nobody can go to him today; None when the sheet opens.
pub fn blocked(w: &World, id: u32) -> Option<String> {
    ways(w, id).err()
}

// --- Sending him ----------------------------------------------------------------------------

/// Sends the coach.
pub fn send(w: &mut World, id: u32, order: Order) -> Result<String, String> {
    if order.goal == Goal::Offers {
        return asking::send(w, id, order.coach);
    }
    college::ready(w);
    let (i, j, who) = open(w, id)?;
    goal_rule(w, id, order.goal)?;
    let c = order.coach;
    if !facts::assistants(w, Team::College(j)).iter().any(|x| x.0 == c) {
        return Err("He isn't on your staff.".into());
    }
    let allowed = words(w, i, j, who);
    if let Some(x) = order.may.iter().find(|x| !allowed.iter().any(|a| a.0 == **x)) {
        return Err(format!("He can't promise {} here.", word_text(w, *x, None)));
    }
    let mut order = order;
    let (s, k) = holds(w, i, who);
    match (order.limit, purse(w, i, j, who)) {
        (Some(x), _) if !x.is_finite() || x < 0.0 => return Err("A limit can't be below nothing.".into()),
        (Some(x), Some(p)) if p.room.is_some_and(|r| x > r + 0.5) => {
            return Err(format!("That's more than the {} your budget has for him.", dollars(p.room.unwrap_or(0.0))));
        }
        (Some(x), Some(_)) => order.limit = Some(x.max(s + k)),
        (_, None) => order.limit = None,
        _ => {}
    }
    let back = back_at(w, id, order.how)?;
    match (who, order.how) {
        (Who::Recruit, How::Call) => reach::log_call(w, id),
        (Who::Transfer, How::Call) => {
            let today = w.today;
            college::portal_target(w, id)?.called = Some(today);
        }
        (Who::Transfer, _) => {
            college::portal_target(w, id)?;
        }
        _ => {}
    }
    let what = match order.goal {
        Goal::Commit => "for his commitment",
        Goal::Visit => "for an official visit",
        Goal::Keep => "about staying",
        Goal::Offers => "about his offers",
    };
    put_out(w, id, j, order, back);
    let text = format!(
        "{} talks to {} {what}. He texts you by {}.",
        coach_name(w, c),
        w.people[i].name,
        w.when_text(zone::moment(back.0, back.1))
    );
    note(w, text.clone(), Some(id));
    Ok(text)
}

/// He is on his way.
pub(super) fn put_out(w: &mut World, id: u32, j: usize, order: Order, back: (Date, u16)) {
    let sent = w.today;
    let e = &mut w.front_office.errands;
    e.next += 1;
    e.list.push(Errand { id: e.next, player: id, program: j, order, sent, back, trip: 1, ..Errand::default() });
}

// --- At the table ---------------------------------------------------------------------------

/// The man across from him, with what would bring him to yes.
struct Table {
    i: usize,
    j: usize,
    id: u32,
    who: Who,
    /// What he has from you now, and the collective's part of it.
    now: f64,
    coll: f64,
    /// The most any deal for him could be.
    cap: f64,
    /// What the pair pays over his market price.
    factor: f64,
    /// What he'd ask before anybody bargained, over what the pair pays.
    asks: f64,
    /// Your own player staying: his price from you. None for one who leans
    /// to leave.
    price: Option<f64>,
    visit: f64,
}

impl Table {
    fn him(&self) -> Them {
        Them::Player(self.id)
    }

    fn gives(&self, words: &[Word]) -> Vec<Give> {
        words.iter().filter_map(|&x| give(x)).collect()
    }

    /// Your own player's lean to leave on this deal.
    fn lean(&self, w: &World, n: f64, gives: Vec<Give>) -> f64 {
        let mut gives = gives;
        if n > self.now + 0.5 {
            gives.push(Give::Money(n / self.factor));
        }
        deals::lean_after(w, &DEALS, self.him(), &Offer { gives, ..Offer::default() }).unwrap_or(1.0)
    }

    /// Where the offer stands with a recruit or a transfer.
    fn read(&self, w: &World, n: f64, gives: &[Give], visit: bool) -> Option<offer_read::OfferRead> {
        let lift = deals::gives_lift(w, self.him(), gives) + if visit { self.visit } else { 0.0 };
        let school = (n - self.coll).max(0.0);
        let money = match self.who {
            Who::Transfer => college::portal_money_at(w, self.i, school, self.coll),
            _ => college::money_at(w, self.i, (Some(school), Some(self.coll))),
        };
        offer_read::read(w, self.i, self.j, Some(money), lift)
    }

    fn says_yes_to(&self, w: &World, n: f64, gives: Vec<Give>, visit: bool) -> bool {
        match (self.who, self.price) {
            (Who::Own, Some(p)) => n + 0.5 >= p,
            (Who::Own, None) => self.lean(w, n, gives) <= STAY_LEAN,
            _ => self.read(w, n, &gives, visit).is_some_and(|r| r.commits()),
        }
    }

    /// Whether he says yes at `n` a year and these promises.
    fn yes(&self, w: &World, n: f64, words: &[Word]) -> bool {
        self.says_yes_to(w, n, self.gives(words), words.contains(&Word::Visit))
    }

    /// The least a year he says yes at with these promises.
    fn number(&self, w: &World, words: &[Word]) -> Option<f64> {
        if self.yes(w, self.now, words) {
            return Some(self.now);
        }
        if self.cap <= self.now || !self.yes(w, self.cap, words) {
            return None;
        }
        let (mut lo, mut hi) = (self.now, self.cap);
        for _ in 0..18 {
            let mid = 0.5 * (lo + hi);
            if self.yes(w, mid, words) { hi = mid } else { lo = mid }
        }
        Some(hi)
    }
}

/// The money a coach carries into the room: how well the two of you bargain
/// against whoever speaks for the man.
fn won(w: &World, e: &Errand, man: &Man) -> f64 {
    let sent = dealing::of_coach(w, Some(e.order.coach));
    let s = dealing::share(dealing::of_coach(w, w.programs[e.program].head_coach), sent, man.agent());
    if e.trip > 1 { s + SECOND * (1.0 - s) * sent / 20.0 } else { s }
}

fn table(w: &World, e: &Errand, i: usize, j: usize, who: Who) -> Table {
    let p = &w.people[i];
    let id = p.player.id;
    let man = Man::of(p);
    let s = won(w, e, &man);
    let c = Some(e.order.coach);
    let (close, loyal) = if who == Who::Own {
        (bonds::close(w, id, c) as f64, p.player.personality.traits.z(crate::player::Trait::Loyalty))
    } else {
        (0.0, 0.0)
    };
    let factor = man.at_share(&w.programs[j], s, close, loyal);
    let (a, coll) = holds(w, i, who);
    let now = a + coll;
    let u = usual(w, i, j, who);
    let cap = if !paying(w, j) {
        now
    } else if who == Who::Own {
        (2.5 * u).max(2.0 * now)
    } else {
        asking::most_named(w, i, j).max(1.5 * u).max(now)
    };
    let price = (who == Who::Own && p.cal.lean <= STAY_LEAN && !talks::asked_to_leave(w, id)).then(|| {
        // His market less what you, the school and this coach mean to him;
        // the pair's price on that, as any other program pays (`dealing`).
        // The bond is in the first part already.
        let n = deals::numbers_by(w, Them::Player(id), i, 0.0, c);
        let pair = man.argued(n.pull).at_share(&w.programs[j], s, 0.0, loyal);
        if paying(w, j) { (n.lowest * pair).min(cap) } else { 0.0 }
    });
    let visit = match who {
        Who::Own => 0.0,
        Who::Transfer => rec::OFFICIAL_PULL,
        Who::Recruit => rec::official_lift(w, i, j),
    };
    Table { i, j, id, who, now, coll, cap, factor, asks: man.asks() / factor, price, visit }
}

/// What he comes back with.
enum Found {
    Text(Text, Option<Slip>),
    /// Nothing for you to say yes to, with why; `good` when it's good news.
    Home(String, bool),
}

/// Who wants the money, with the verb: "Tyrell wants", "Tyrell's mother
/// wants", "Tyrell's parents want". Whoever decides for a recruit speaks for
/// him.
fn wants(w: &World, i: usize, who: Who) -> String {
    let f = first(w, i);
    let d = dialogue::decider_words(w, i);
    match d.strip_prefix("His ").filter(|_| who == Who::Recruit) {
        Some("parents") => format!("{f}'s parents want"),
        Some(x) => format!("{f}'s {x} wants"),
        None => format!("{f} wants"),
    }
}

fn chance(w: &World, e: &Errand, salt: u64, p: f64) -> bool {
    key(w, salt, (e.id as u64) << 8 | e.trip as u64) < p
}

fn ratings(w: &World, c: usize) -> (f64, f64) {
    (w.coaches[c].measured().relationships, w.coaches[c].negotiation())
}

/// The talk itself, and what he brings back.
fn talk(w: &mut World, e: &Errand, i: usize, j: usize, who: Who) -> Found {
    let id = e.player;
    make_case(w, e, i, j, who);
    let lent = lend(w, id, who);
    let found = if e.order.goal == Goal::Visit { ask_visit(w, e, i, who) } else { bargain(w, e, i, j, who) };
    take_back(w, id, lent);
    found
}

/// A transfer without your offer hears it as part of the talk: it is on his
/// file for the sums, and off it again after them (`take_back`). True when
/// it was lent.
fn lend(w: &mut World, id: u32, who: Who) -> bool {
    let today = w.today;
    let lent = who == Who::Transfer && !portal::offered_to(w, id);
    if lent && let Ok(t) = college::portal_target(w, id) {
        t.offered = Some(today);
    }
    lent
}

fn take_back(w: &mut World, id: u32, lent: bool) {
    if lent && let Ok(t) = college::portal_target(w, id) {
        t.offered = None;
    }
}

/// He makes your case, or asks your own player to stay, before any number.
fn make_case(w: &mut World, e: &Errand, i: usize, j: usize, who: Who) {
    let c = Some(e.order.coach);
    if e.trip > 1 {
        return;
    }
    let seed = w.options.seed as u64 ^ (e.id as u64) << 24 ^ (w.today.0 as u64) << 4 ^ 0xE44A;
    let (ear, points, scale) = match e.order.how {
        How::Home => (Ear::Decider, case::SIT_DOWN_EXCHANGES, 1.0),
        _ => (Ear::Himself, case::CALL_EXCHANGES, case::PHONE),
    };
    match who {
        Who::Recruit => {
            let back = case::backing(w, i, j);
            let x = case::one_step(w, i, j, c, ear, back, points, scale, seed);
            case::case_mut(w, i, j).merge(&x);
        }
        Who::Transfer => {
            let (role, nil) = portal::place(w, i, j);
            let back = case::transfer_backing(w, i, j, role, nil);
            let x = case::one_step(w, i, j, c, Ear::Himself, back, points, scale, seed);
            if let Some(m) = portal::case_mut(w, e.player) {
                m.merge(&x);
            }
        }
        Who::Own => {
            let x = talk_worth::share(w, i, c);
            if w.people[i].cal.lean > 0.0 {
                folk::takeover::coach_asks_to_stay(w, i, c, x);
            }
            bonds::staff_talk(w, e.player, c, false);
        }
    }
}

fn ask_visit(w: &World, e: &Errand, i: usize, who: Who) -> Found {
    let (rel, _) = ratings(w, e.order.coach);
    // A man people like gets them to look at more of their weekends.
    let tries = 1 + (rel / 5.0) as usize;
    match yes_day(w, e.player, who, tries) {
        Ok(d) => {
            let body = format!(
                "{} says yes to an official visit on {}. OK?",
                first(w, i),
                crate::calendar::text::date_words(d)
            );
            let t = Text {
                kind: Kind::Deal,
                money: None,
                raise: false,
                terms: vec![Word::Visit],
                extra: Vec::new(),
                visit: Some(d),
                told: None,
                body,
                since: w.today,
            };
            Found::Text(t, None)
        }
        Err(no) => Found::Home(no, false),
    }
}

/// The bargaining over his yes.
fn bargain(w: &mut World, e: &Errand, i: usize, j: usize, who: Who) -> Found {
    // What he holds from you already is enough: nothing new to pay.
    let plain = table(w, e, i, j, who);
    if who != Who::Own && plain.yes(w, plain.now, &[]) {
        return deal(w, e, &plain, plain.now, Vec::new(), None, None, None);
    }
    // From here the two of you are the price he hears.
    w.front_office.errands.struck.push(Struck {
        player: e.player,
        program: j,
        amount: f64::NEG_INFINITY,
        said: 1.0 / plain.factor,
    });
    let f = bargain_at(w, e, i, j, who);
    w.front_office.errands.struck.retain(|x| x.amount.is_finite());
    f
}

fn bargain_at(w: &World, e: &Errand, i: usize, j: usize, who: Who) -> Found {
    let t = table(w, e, i, j, who);
    let c = e.order.coach;
    let (rel, neg) = ratings(w, c);
    if who == Who::Own && t.yes(w, t.now, &[]) {
        return Found::Home(
            format!("{} says he's staying, on what he has. There was nothing to add.", first(w, i)),
            true,
        );
    }
    // A visit he'd really come on.
    let day = if who == Who::Own { None } else { yes_day(w, e.player, who, 6).ok() };
    let usable = |x: &Word| *x != Word::Visit || day.is_some();
    let ticked: Vec<Word> = e.order.may.iter().copied().filter(usable).collect();
    let rest: Vec<Word> = words(w, i, j, who)
        .into_iter()
        .map(|x| x.0)
        .filter(|x| !ticked.contains(x) && usable(x))
        // What he'd never ask for himself stays yours to give.
        .filter(|x| matches!(x, Word::Visit | Word::Family(_) | Word::Role))
        .collect();
    let limit = e.order.limit.unwrap_or(t.now).max(t.now);

    // He tells a man who wants to play more than you said he could.
    let ambition = w.coaches[c].personality.ambition;
    let oversell = clamp(OVERSELL - OVERSELL_POINT * rel + OVERSELL_AMBITION * (ambition - 10.0), 0.03, 0.2);
    let may_tell = rest.contains(&Word::Role) && e.trip == 1 && chance(w, e, 0xE441, oversell);

    let (mut terms, mut number) = cheapest(w, &t, &ticked);
    let mut told = None;
    if may_tell {
        let mut with = ticked.clone();
        with.push(Word::Role);
        let (x, n) = cheapest(w, &t, &with);
        let helps = match (n, number) {
            (Some(a), Some(b)) => a < 0.97 * b,
            (Some(_), None) => true,
            _ => false,
        };
        if helps && x.contains(&Word::Role) {
            terms = x.into_iter().filter(|x| *x != Word::Role).collect();
            number = n;
            told = Some(Word::Role);
        } else if number.is_some() && plays_first(w, e.player) {
            // It moves no money: he only said what the man wanted to hear.
            told = Some(Word::Role);
        }
    }
    if let Some(n) = number.filter(|&n| n <= limit + 0.5) {
        return deal(w, e, &t, n, terms, day, told, Some((rel, neg, limit)));
    }
    // One thing more than you ticked would do it inside your limit.
    let mut more = ticked.clone();
    for x in &rest {
        more.push(*x);
        let (terms, n) = cheapest(w, &t, &more);
        if let Some(n) = n.filter(|&n| n <= limit + 0.5) {
            return deal(w, e, &t, n, terms, day, None, Some((rel, neg, limit)));
        }
    }
    // His number, past your limit: with a promise you left off when that
    // saves a good part of the money, or nothing else gets him there. Taken
    // only when he named no number without it, a better bargainer came home
    // with the dearer deal (money alone) where a poor one got the cheaper.
    let (terms, n) = match (number, cheapest(w, &t, &more)) {
        (Some(n), (_, x)) if x.is_none_or(|x| x > WORTH_A_PROMISE * n) => (terms, Some(n)),
        (_, other) => other,
    };
    let Some(n) = n else { return Found::Home(no_words(w, &t, i), false) };
    let n = said_number(w, e, n, rel);
    let him = wants(w, i, who);
    if room(w, i, j, who).is_some_and(|r| n > r + 0.5) {
        return Found::Home(
            format!("{him} {} a year. Your budget doesn't have it, so I left it there.", dollars(n)),
            false,
        );
    }
    if e.order.walk {
        return Found::Home(
            format!("{him} {} a year. That's past your limit, so I walked away as you said.", dollars(n)),
            false,
        );
    }
    let extra: Vec<Word> = terms.iter().copied().filter(|x| !e.order.may.contains(x)).collect();
    let also: Vec<String> = terms.iter().map(|x| word_text(w, *x, day)).collect();
    let also = if also.is_empty() { String::new() } else { format!(" and {}", listed(&also)) };
    let yours = match e.order.limit {
        Some(x) => format!("You said {} at most.", dollars(x)),
        None => "You said no new money.".into(),
    };
    let body = format!("{him} {} a year{also}. {yours} OK?", dollars(n));
    let t = Text {
        kind: Kind::Over,
        money: Some(n),
        raise: true,
        visit: terms.contains(&Word::Visit).then_some(day).flatten(),
        terms,
        extra,
        told: None,
        body,
        since: w.today,
    };
    Found::Text(t, None)
}

/// Whether playing is one of the two things he wants most.
fn plays_first(w: &World, id: u32) -> bool {
    wanting::wants(w, Them::Player(id)).iter().take(2).any(|x| x.kind == WantKind::Role)
}

/// The promises he needs of these, and his number with them: added one at a
/// time until no new money is missing, then each one that isn't needed at
/// that number left out.
fn cheapest(w: &World, t: &Table, may: &[Word]) -> (Vec<Word>, Option<f64>) {
    let mut terms: Vec<Word> = Vec::new();
    let mut n = t.number(w, &terms);
    for &x in may {
        if n.is_some_and(|n| n <= t.now + 0.5) {
            break;
        }
        terms.push(x);
        n = t.number(w, &terms);
    }
    if let Some(n) = n {
        for k in (0..terms.len()).rev() {
            let mut less = terms.clone();
            less.remove(k);
            if t.yes(w, n, &less) {
                terms = less;
            }
        }
    }
    (terms, n)
}

/// The man's number as the coach heard it: a misread is a tenth to a quarter
/// too high.
fn misread(w: &World, e: &Errand, rel: f64) -> Option<f64> {
    let close = bonds::close(w, e.player, Some(e.order.coach)) as f64;
    let face = if e.order.how == How::Call { 1.0 } else { FACE };
    let p = clamp(MISREAD - MISREAD_POINT * rel - MISREAD_BOND * close, 0.03, 0.3) * face;
    let id = (e.id as u64) << 8 | e.trip as u64;
    (e.trip == 1 && key(w, 0xE442, id) < p).then(|| 1.1 + 0.15 * key(w, 0xE443, id))
}

/// A number said out loud, misread and all.
fn said_number(w: &World, e: &Errand, n: f64, rel: f64) -> f64 {
    let n = n * misread(w, e, rel).unwrap_or(1.0);
    (n / step(n)).ceil() * step(n)
}

/// The text for a yes at `n` with these promises. `at`: the coach's two
/// ratings and your limit, when there is new money to lose on the way.
#[allow(clippy::too_many_arguments)]
fn deal(
    w: &World,
    e: &Errand,
    t: &Table,
    n: f64,
    terms: Vec<Word>,
    day: Option<Date>,
    told: Option<Word>,
    at: Option<(f64, f64, f64)>,
) -> Found {
    let raise = n > t.now + 0.5;
    let (mut pay, mut slip) = (n, None);
    if let Some((rel, neg, limit)) = at.filter(|_| raise) {
        // He lets them see how far you'd go.
        let id = (e.id as u64) << 8 | e.trip as u64;
        let top = limit.min(n * t.asks).max(n);
        let leak = clamp(LEAK - LEAK_POINT * neg + LEAK_DAY * key_n(w, 0xE444, id), 0.0, LEAK_MOST);
        let shown = if e.trip == 1 { n + leak * (top - n) } else { n };
        let heard = misread(w, e, rel).map_or(n, |x| (n * x).min(limit));
        pay = shown.max(heard);
        slip = if heard > 1.05 * n && heard >= shown {
            Some(Slip::Misread)
        } else if pay > 1.05 * n {
            Some(Slip::Shown)
        } else {
            None
        };
        pay = ((pay / step(pay)).ceil() * step(pay)).min(limit).max(n);
    }
    let f = first(w, t.i);
    let visit = terms.contains(&Word::Visit).then_some(day).flatten();
    let mut parts: Vec<String> = Vec::new();
    if raise {
        parts.push(format!("{} a year", dollars(pay)));
    }
    parts.extend(terms.iter().map(|x| word_text(w, *x, visit)));
    let extra: Vec<Word> = terms.iter().copied().filter(|x| !e.order.may.contains(x)).collect();
    let on = match (parts.is_empty(), t.who) {
        (true, _) if t.now > 0.0 => format!("On the {} a year he holds.", dollars(t.now)),
        (true, _) => "On the scholarship, nothing more.".into(),
        (false, Who::Own) if raise => format!("{}, from 1 July.", crate::text::upper_first(&listed(&parts))),
        _ => format!("{}.", crate::text::upper_first(&listed(&parts))),
    };
    let asks = if extra.is_empty() {
        String::new()
    } else {
        let v: Vec<String> = extra.iter().map(|x| word_text(w, *x, None)).collect();
        format!(" I told them {} is yours to promise.", listed(&v))
    };
    let yes = match t.who {
        Who::Own => format!("{f} stays."),
        // A transfer signs the night he says yes, so his trip comes first.
        Who::Transfer if visit.is_some() => format!("{f} likes it, and decides once he has seen us."),
        _ => format!("{f} says yes."),
    };
    let body = format!("{yes} {on}{asks} OK?");
    let text =
        Text { kind: Kind::Deal, money: raise.then_some(pay), raise, terms, extra, visit, told, body, since: w.today };
    Found::Text(text, slip)
}

/// Nothing he could say would do it: why, honestly.
fn no_words(w: &World, t: &Table, i: usize) -> String {
    let f = first(w, i);
    let mut start = vec![Give::Role(0)];
    start.extend([Word::Visit].iter().filter_map(|&x| give(x)));
    if t.says_yes_to(w, t.now, start, t.who != Who::Own) {
        return format!("{f} wants to hear he starts. That's yours to promise, so I didn't.");
    }
    if t.who == Who::Own {
        return if talks::asked_to_leave(w, t.id) {
            format!("{f} means to go. He'll hear you out, and nobody else.")
        } else if matches!(w.people[i].last_role, Some(PlayingTime::Backup | PlayingTime::Redshirt)) {
            format!("{f} wants to play more. Nothing I could offer makes up for that.")
        } else {
            format!("{f} wouldn't give me his word. Nothing I could offer settles it.")
        };
    }
    let next = t.read(w, t.now, &[], false).and_then(|r| r.next.map(|k| (r.lead, w.program_name(k).to_string())));
    match next {
        Some((lead, n)) if lead < 0.0 => {
            format!("{f} has {n} ahead of us, and nothing I could offer changes that now.")
        }
        Some((_, n)) => format!("{f} likes us, but he wants to hear {n} out before he says yes to anyone."),
        None => format!("{f} isn't ready to decide yet, whatever we put in front of him."),
    }
}

// --- The clock ------------------------------------------------------------------------------

/// The minutes of day `d` a coach you sent texts you (`clock::timed_steps`).
pub(crate) fn steps(w: &World, d: Date) -> Vec<u16> {
    w.front_office.errands.list.iter().filter(|e| e.state == State::Out && e.back.0 == d).map(|e| e.back.1).collect()
}

/// Each step of the clock: the texts that come in now, and the ones you left
/// too long.
pub fn step_at(w: &mut World, d: Date, t: u16) {
    if w.front_office.errands.list.iter().all(|e| e.state == State::Done) {
        return;
    }
    let seat = program(w);
    let live: Vec<u32> = w.front_office.errands.list.iter().filter(|e| e.state != State::Done).map(|e| e.id).collect();
    for id in live {
        let Some(e) = get(w, id).cloned() else { continue };
        if seat != Some(e.program) {
            // You left the job: what you sent him for went with it.
            w.front_office.errands.list.retain(|x| x.id != id);
        } else if e.state == State::Out && e.back <= (d, t) {
            arrive(w, e);
        } else if e.state == State::Waiting
            && t == hour::OFFICE
            && e.text.as_ref().is_some_and(|x| x.since.days_to(d) >= TEXT_DAYS)
        {
            if asking::is(&e) {
                asking::read(w, &e);
                continue;
            }
            home(w, id, "You never answered, so he came home with nothing.".into(), Tone::Bad);
        }
    }
}

pub fn get(w: &World, id: u32) -> Option<&Errand> {
    w.front_office.errands.list.iter().find(|e| e.id == id)
}

pub(super) fn get_mut(w: &mut World, id: u32) -> Option<&mut Errand> {
    w.front_office.errands.list.iter_mut().find(|e| e.id == id)
}

/// The errands whose text waits for your answer, oldest first.
pub fn waiting(w: &World) -> Vec<&Errand> {
    w.front_office.errands.list.iter().filter(|e| e.state == State::Waiting).collect()
}

/// He's done talking.
fn arrive(w: &mut World, e: Errand) {
    let c = e.order.coach;
    if !facts::assistants(w, Team::College(e.program)).iter().any(|x| x.0 == c) {
        let words = format!("{} left your staff before he got to him.", coach_name(w, c));
        return home(w, e.id, words, Tone::Bad);
    }
    if asking::is(&e) {
        return asking::arrive(w, &e);
    }
    let Ok((i, j, who)) = who(w, e.player) else {
        return home(w, e.id, "He had made his choice before your coach got to him.".into(), Tone::Bad);
    };
    if w.people[i].cal.signed.is_some() || committed_here(w, i, j, who) {
        let yes = committed_here(w, i, j, who) || w.people[i].cal.signed.is_some_and(|s| s.program == j);
        let words = if yes { "He told you yes before your coach got to him." } else { "He had signed elsewhere." };
        return home(w, e.id, words.into(), if yes { Tone::Good } else { Tone::Bad });
    }
    let found = talk(w, &e, i, j, who);
    match found {
        Found::Text(mut t, slip) => {
            let hard = t.kind == Kind::Over && pushes(w, &e);
            if hard {
                t.body = format!("{} He has had enough of hearing from me: this was my last try.", t.body);
            }
            if let Some(x) = get_mut(w, e.id) {
                x.state = State::Waiting;
                x.declined = false;
                x.hard = hard;
                x.slip = slip;
                x.text = Some(t);
            }
        }
        Found::Home(words, good) => {
            let hard = !good && pushes(w, &e);
            if let Some(x) = get_mut(w, e.id) {
                x.hard = hard;
            }
            home(w, e.id, words, if good { Tone::Good } else { Tone::Bad });
        }
    }
}

/// Whether he pushes too hard when he comes up short.
fn pushes(w: &World, e: &Errand) -> bool {
    let (rel, _) = ratings(w, e.order.coach);
    let temper = w.coaches[e.order.coach].personality.temper;
    let p = clamp(PUSH - PUSH_POINT * rel + PUSH_TEMPER * (temper - 10.0), 0.02, 0.4);
    chance(w, e, 0xE445, if e.trip > 1 { AGAIN * p } else { p })
}

/// The man stops picking up for your staff, and a player of yours thinks
/// less of that coach.
fn chill(w: &mut World, e: &Errand) -> String {
    let (c, id) = (e.order.coach, e.player);
    let n = COLD.0 + (key(w, 0xE446, e.id as u64) * (COLD.1 - COLD.0 + 1) as f64) as i32;
    let (today, until) = (w.today, w.today.add(n.min(COLD.1)));
    let cold = &mut w.front_office.errands.cold;
    cold.retain(|x| x.0 != id && x.1 > today);
    cold.push((id, until));
    bonds::cooler(w, id, c, PUSHED_BOND);
    format!("He pushed too hard: nobody on your staff gets through until {}.", crate::calendar::text::date_words(until))
}

/// Whether a No leaves him one more try.
pub fn can_go_back(e: &Errand) -> bool {
    e.trip == 1 && !e.hard && e.order.goal != Goal::Visit
}

/// The errand is over.
pub(super) fn home(w: &mut World, id: u32, words: String, tone: Tone) {
    let today = w.today;
    let hard = get(w, id).filter(|e| e.hard && tone != Tone::Good).cloned();
    let words = match hard {
        Some(e) => format!("{words} {}", chill(w, &e)),
        None => words,
    };
    let Some(e) = get_mut(w, id) else { return };
    e.state = State::Done;
    e.ended = Some(today);
    e.outcome = words.clone();
    e.tone = tone;
    e.text = None;
    let (c, player) = (e.order.coach, e.player);
    let man = index_of(w, player);
    let name = man.map_or_else(|| "him".to_string(), |i| w.people[i].name.clone());
    let line = format!("{} on {name}: {words}", coach_name(w, c));
    note(w, line.clone(), Some(player));
    tell(w, today, line, false);
    let list = &mut w.front_office.errands.list;
    let done = list.iter().filter(|e| e.state == State::Done).count();
    let mut drop = done.saturating_sub(KEEP);
    list.retain(|e| {
        let gone = drop > 0 && e.state == State::Done;
        drop -= usize::from(gone);
        !gone
    });
}

/// A text you wave away: a No, and he comes home.
pub fn bring_home(w: &mut World, id: u32) -> Result<String, String> {
    if let Some(e) = get(w, id).filter(|e| e.state == State::Waiting && asking::is(e)).cloned() {
        return Ok(asking::read(w, &e));
    }
    let c = get(w, id)
        .filter(|e| e.state == State::Waiting)
        .map(|e| coach_name(w, e.order.coach))
        .ok_or("That text no longer waits on you.")?;
    let words = format!("You said no. {c} came home.");
    home(w, id, words.clone(), Tone::Plain);
    Ok(words)
}

/// Every text that waits is a No, and its coach comes home: what a tool that
/// plays on without you does.
pub fn all_home(w: &mut World) {
    asking::read_all(w);
    let ids: Vec<u32> = waiting(w).iter().map(|e| e.id).collect();
    for id in ids {
        home(w, id, "You left his text, so he came home with nothing.".into(), Tone::Plain);
    }
}

// --- Your answer ----------------------------------------------------------------------------

/// Answers a text. Returns what happened, in words.
pub fn answer(w: &mut World, id: u32, a: Answer) -> Result<String, String> {
    // Called back before he got to the man.
    if a == Answer::Home
        && let Some(e) = get(w, id).filter(|e| e.state == State::Out)
    {
        let words = format!("You called {} back before he was done.", coach_name(w, e.order.coach));
        home(w, id, words.clone(), Tone::Plain);
        return Ok(words);
    }
    let e = get(w, id).filter(|e| e.state == State::Waiting).cloned().ok_or("That text no longer waits on you.")?;
    let t = e.text.clone().ok_or("That text no longer waits on you.")?;
    let c = coach_name(w, e.order.coach);
    match (t.kind, a) {
        (Kind::Heard, _) => Ok(asking::read(w, &e)),
        (Kind::Told, Answer::Stand | Answer::Yes) => {
            let mut t = t;
            if let Some(x) = t.told.take().filter(|x| !t.terms.contains(x)) {
                t.terms.push(x);
            }
            settle(w, &e, &t)
        }
        (Kind::Told, Answer::Correct | Answer::No) => correct(w, &e, &t),
        (_, Answer::Yes) if t.told.is_some() => {
            // Before he gives you his hand he asks about what he was told.
            let i = index_of(w, e.player).ok_or("No such player.")?;
            let what = word_text(w, t.told.unwrap_or(Word::Role), None);
            let body = format!("Coach, {c} told me I'd have {what} here. Is that right?");
            if let Some(x) = get_mut(w, id) {
                x.text = Some(Text { kind: Kind::Told, body, ..t });
            }
            Ok(format!("{} has a question before he says yes.", w.people[i].name))
        }
        (_, Answer::Yes) => settle(w, &e, &t),
        (_, Answer::No) => {
            if !can_go_back(&e) {
                let words = format!("You said no. {c} came home.");
                home(w, id, words.clone(), Tone::Plain);
                return Ok(words);
            }
            if let Some(x) = get_mut(w, id) {
                x.declined = true;
            }
            Ok(format!("You said no. {c} can go back in once, or come home."))
        }
        (_, Answer::Back) if e.declined => {
            if !can_go_back(&e) {
                return Err("He has had his last try.".into());
            }
            let back = next_stop(w, CALL_MINUTES, false);
            let when = w.when_text(zone::moment(back.0, back.1));
            if let Some(x) = get_mut(w, id) {
                x.trip = 2;
                x.state = State::Out;
                x.text = None;
                x.back = back;
            }
            Ok(format!("{c} goes back in. He texts you by {when}."))
        }
        (_, Answer::Home) if e.declined => {
            let words = format!("{c} came home with nothing signed.");
            home(w, id, words.clone(), Tone::Plain);
            Ok(words)
        }
        _ => Err("That isn't an answer to this text.".into()),
    }
}

/// You tell him what the coach said isn't so: his honest number comes back.
fn correct(w: &mut World, e: &Errand, t: &Text) -> Result<String, String> {
    let (i, j, who) = who(w, e.player)?;
    let c = coach_name(w, e.order.coach);
    let f = first(w, i);
    let lent = lend(w, e.player, who);
    let plain = table(w, e, i, j, who);
    w.front_office.errands.struck.push(Struck {
        player: e.player,
        program: j,
        amount: f64::NEG_INFINITY,
        said: 1.0 / plain.factor,
    });
    let n = table(w, e, i, j, who).number(w, &t.terms);
    w.front_office.errands.struck.retain(|x| x.amount.is_finite());
    take_back(w, e.player, lent);
    if who == Who::Own {
        bonds::cooler(w, e.player, e.order.coach, PUSHED_BOND);
    }
    let held = t.money.unwrap_or(plain.now);
    let Some(n) = n.filter(|n| room(w, i, j, who).is_none_or(|r| *n <= r + 0.5)) else {
        let words = format!("You told {f} it isn't so. He thanked you for being straight, and he isn't ready now.");
        home(w, e.id, words.clone(), Tone::Bad);
        return Ok(words);
    };
    if n <= held + 0.5 {
        let mut t = t.clone();
        t.told = None;
        return settle(w, e, &t).map(|x| format!("He's glad you told him straight. {x}"));
    }
    let n = (n / step(n)).ceil() * step(n);
    let body = format!("That's not what {c} told me. Without it I need {} a year. OK?", dollars(n));
    if let Some(x) = get_mut(w, e.id) {
        x.trip = 2;
        x.text = Some(Text { kind: Kind::Over, money: Some(n), raise: true, told: None, body, ..t.clone() });
    }
    Ok(format!("{f} has a new number for you."))
}

/// The collective's part of his money, kept as it is when there is one.
fn kept(coll: f64) -> Option<f64> {
    (coll > 0.0).then_some(coll)
}

/// Your Yes: everything in the text happens.
fn settle(w: &mut World, e: &Errand, t: &Text) -> Result<String, String> {
    let gone = index_of(w, e.player).is_none_or(|i| w.people[i].cal.signed.is_some());
    let (i, j, who) = match who(w, e.player) {
        Ok(x) if !gone => x,
        _ => {
            let words = "He made his choice while you thought about it.".to_string();
            home(w, e.id, words.clone(), Tone::Bad);
            return Ok(words);
        }
    };
    let id = e.player;
    if e.order.goal != Goal::Visit {
        standing(w, e, i, j, who)?;
    }
    let factor = table(w, e, i, j, who).factor;
    let name = w.people[i].name.clone();
    let before = holds(w, i, who);
    let mut out: Vec<String> = Vec::new();
    // The money first: what the budget can't carry stops everything.
    if let Some(n) = t.money {
        let school = (n - before.1).max(0.0);
        match who {
            Who::Own => {
                college::put_deal(w, id, Some(school), None)?;
            }
            Who::Recruit => {
                college::promise_rule(w, j, id, Some(school), kept(before.1))?;
            }
            Who::Transfer => college::portal_money_rule(w, j, id, Some(school), kept(before.1))?,
        }
    }
    // What the two of you made of it stands with the money.
    let amount = t.money.unwrap_or(before.0 + before.1);
    if amount > 0.0 {
        let said = if t.raise { 1.0 / factor } else { (1.0 / factor).max(crate::world::ten::said(w, j)) };
        let s = &mut w.front_office.errands.struck;
        s.retain(|x| x.player != id);
        s.push(Struck { player: id, program: j, amount, said });
    }
    match who {
        Who::Own => {
            let mut gives: Vec<Give> = t.terms.iter().filter_map(|&x| give(x)).collect();
            gives.extend(t.money.map(Give::Money));
            let offer = Offer { words: t.body.clone(), gives, ..Offer::default() };
            let a = deals::agree(w, &DEALS, Them::Player(id), &offer);
            if let Some(n) = t.money {
                out.push(format!("{name} gets {} a year from 1 July.", dollars(n)));
            }
            out.extend(a.done);
        }
        Who::Recruit => {
            if !college::offered_here(w, id) && e.order.goal == Goal::Commit {
                out.push(college::offer_by_chain(w, j, id, coach_name(w, e.order.coach))?);
            }
            if let Some(n) = t.money {
                let school = (n - before.1).max(0.0);
                college::put_promise(w, id, Some(school), kept(before.1))?;
            }
            extras(w, i, who, t, &mut out);
            if e.order.goal == Goal::Commit {
                out.extend(college::date_yes(w, j, id));
            }
        }
        Who::Transfer => {
            if e.order.goal == Goal::Commit {
                // No new money: what he holds stands.
                let school = t.money.map_or((before.0 > 0.0).then_some(before.0), |n| Some((n - before.1).max(0.0)));
                college::put_portal_offer(w, id, school, kept(before.1))?;
            }
            extras(w, i, who, t, &mut out);
            if e.order.goal == Goal::Commit && t.visit.is_none() {
                out.push(portal::spot_yes(w, id)?);
            }
        }
    }
    let slip = match e.slip {
        Some(Slip::Shown) => {
            format!(" Word got back: they saw how far you'd go, and {} paid for it.", coach_name(w, e.order.coach))
        }
        Some(Slip::Misread) => " Word got back: he would have said yes for less. Your coach read him wrong.".into(),
        None => String::new(),
    };
    let words = format!("{}{slip}", out.join(" ").trim());
    home(w, e.id, words.clone(), Tone::Good);
    Ok(words)
}

/// What could have changed since he texted you.
fn standing(w: &World, e: &Errand, i: usize, j: usize, who: Who) -> Result<(), String> {
    match who {
        Who::Own => Ok(()),
        Who::Recruit => match college::class_full(w, j, e.player) {
            Some(why) => Err(format!("Your class filled up: {}.", why.words(w.people[i].player.position))),
            None => Ok(()),
        },
        Who::Transfer => {
            college::portal_offer_rule(w, e.player)?;
            if portal::your_room(w).is_some_and(|(n, limit)| n >= limit) {
                return Err("Your roster filled up: there is no place to offer him.".into());
            }
            Ok(())
        }
    }
}

/// The promises in the text, each made real where its own screen makes it.
fn extras(w: &mut World, i: usize, who: Who, t: &Text, out: &mut Vec<String>) {
    let id = w.people[i].player.id;
    for &x in &t.terms {
        let said = match x {
            Word::Visit => t.visit.map(|d| {
                let r = if who == Who::Transfer {
                    portal::take_visit(w, id, VisitKind::Official, d)
                } else {
                    college::take_visit(w, id, VisitKind::Official, d)
                };
                r.unwrap_or_else(|e| e)
            }),
            Word::Family(b) => {
                let j = program(w);
                j.map(|j| college::offer_by_chain(w, j, b, "family of his".into()).unwrap_or_else(|e| e))
            }
            Word::Role => recruit::role_pledge(w, i, who == Who::Transfer, &Give::Role(1)),
            Word::Tutor | Word::Council => None,
        };
        out.extend(said);
    }
}

// --- What was struck ------------------------------------------------------------------------

/// What a dollar of yours is to player `i` while he holds money a coach you
/// sent struck with him; None when it's your own number.
pub(crate) fn struck(w: &World, j: usize, i: usize) -> Option<f64> {
    let all = &w.front_office.errands.struck;
    if all.is_empty() {
        return None;
    }
    let id = w.people[i].player.id;
    // The newest: a talk under way reads its own pair first.
    let x = all.iter().rev().find(|x| x.player == id && x.program == j)?;
    if x.amount == f64::NEG_INFINITY {
        return Some(x.said);
    }
    let who = match &w.people[i] {
        p if p.college == Some(j) && p.stage == Stage::College => Who::Own,
        _ if offer_read::is_transfer(w, i) => Who::Transfer,
        _ => Who::Recruit,
    };
    let (a, b) = holds(w, i, who);
    let now = a + b;
    if (now - x.amount).abs() < 1.0 {
        Some(x.said)
    } else if now > x.amount {
        // You went higher yourself: never worth less to him than before.
        Some(x.said.max(crate::world::ten::said(w, j)))
    } else {
        None
    }
}

/// Each July: the money struck for men who are gone and what was heard about
/// them; each day the men who pick up again.
pub(crate) fn day(w: &mut World, d: Date) {
    let e = &w.front_office.errands;
    if e.cold.iter().any(|x| x.1 <= d) {
        w.front_office.errands.cold.retain(|x| x.1 > d);
    }
    if d.parts().1 == 7 && d.parts().2 == 2 {
        asking::july(w);
    }
    if d.parts().1 == 7 && d.parts().2 == 2 && !w.front_office.errands.struck.is_empty() {
        let seat = program(w);
        let keep: Vec<bool> = w
            .front_office
            .errands
            .struck
            .iter()
            .map(|x| {
                seat == Some(x.program)
                    && index_of(w, x.player).is_some_and(|i| {
                        let p = &w.people[i];
                        p.college == Some(x.program) || p.stage == Stage::HighSchool
                    })
            })
            .collect();
        let mut k = keep.into_iter();
        w.front_office.errands.struck.retain(|_| k.next().unwrap_or(false));
    }
}
