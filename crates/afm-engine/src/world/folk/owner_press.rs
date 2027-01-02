//! Your NFL owner presses you to change a coordinator (2027-01-02). Since
//! the owner no longer fires your coordinators himself, what he wants done
//! with one reaches you as a talk, and the decision is yours: you make the
//! change, you ask for time, or you tell him no. Nothing happens to the
//! coordinator before you say so.
//!
//! Real owners who pressed: the Titans asked Mike Munchak for staff firings
//! in January 2014 with a new deal behind it, he refused and was fired; Mike
//! Mularkey wouldn't change his staff in January 2018, days after a playoff
//! win, and was out; Jeffrey Lurie told Doug Pederson in January 2020 that
//! his offensive coordinator had to go, Pederson let him go and stayed, and
//! was fired a year later over his next staff plan. In season it is rarer
//! (Washington's defensive coordinator in November 2023, with the owner in
//! the talks). Refusals that held rarely reach the press, so the real odds
//! of surviving one are better than that list.
//!
//! When: on Black Monday for a head coach he keeps (`black_monday`), read
//! the way a kept head coach reads his own coordinators
//! (`side_read::let_go`), more from an owner who means to run things; and on
//! a Monday of a losing season (`monday`), on the same odds other clubs'
//! coordinators go in season. At most one man and once a season. A club
//! still in the playoffs hears nothing until it is out, and a deep run ends
//! the matter.
//!
//! What a no costs: some of his trust; the side is then yours, so it weighs
//! on your next review if it is still short (`settled`), and helps when it
//! turned; and after a season that nearly cost you your own job, he may let
//! you go over it on the spot (`risk`). A patient owner, or one who trusts
//! you, gives a man one more season.
//!
//! It is a live talk with a key and plays by its picks without one; the
//! three answers are the meeting's own (`persona::talk::your_call`).
//!
//! Every size is proposed, not confirmed.

use super::boss;
use super::cast::Cast;
use super::scene::{Doc, DocRow, Kind, Scene};
use super::{Team, coach_key, roll, roll_n, scene, staffing};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::pronoun;
use crate::world::staff::{self, calls, side_read};
use crate::world::yours::{self, Group, News, Weight};

/// The scene code of the talk (a boss meeting, beside `boss_moments`' and
/// `farewell`'s). `Scene.b` is the coordinator.
pub const CODE: i64 = 9;

/// You let him go.
pub const CHANGE: u32 = 120;
/// You ask for one more season (in season, the rest of this one).
pub const TIME: u32 = 121;
/// You keep him.
pub const KEEP: u32 = 122;
/// You ask him what he sees.
const WHY: u32 = 123;

/// The side's read from which an owner has something to press on, in
/// spreads under what its men should do.
const SHORT: f64 = -0.25;
/// How far off his read of a side can be: he isn't a football man, so more
/// than any head coach (`side_read::eye_spread`).
const EYE: f64 = 0.7;
/// How much of a kept head coach's own odds of a change an owner's press
/// has: a hands-off owner's, and what meddling (0-1) adds.
const PRESS: f64 = 0.25;
const MEDDLE: f64 = 1.0;
/// How much likelier he is to ask when you had your year and the side is
/// still short.
const AGAIN: f64 = 3.0;
/// The most often he presses, whatever he reads.
const MOST: f64 = 0.75;
/// A no after the review that kept you: the firing chance you survived
/// times this, more from a meddling owner and less from one who trusts you.
const NO_BY: f64 = 1.2;
const NO_MOST: f64 = 0.75;
/// A second no, after you had your year.
const NO_AGAIN: f64 = 1.5;
/// The patience (1-20), with what his trust adds and your own close call
/// takes, from which he waits.
const WAITS: f64 = 9.0;
/// His trust in you: you made the change, you got your year, you said no (a
/// meddling owner takes it harder), and next year's answer.
const DID: f32 = 0.05;
const YEAR: f32 = -0.02;
const NO: f32 = -0.06;
const NO_MEDDLE: f32 = -0.06;
const TURNED: f32 = 0.06;
const STILL: f32 = -0.05;
/// What the coordinator makes of you when you stood by him.
const STOOD: f32 = 0.08;
/// The side you kept a man on, in your next review (season shares, a new
/// owner's own push is 0.15): still short after a no or after your year, or
/// turned.
const YOURS_NO: f64 = 0.08;
const YOURS_YEAR: f64 = 0.05;
const YOURS_TURNED: f64 = -0.04;

/// Your answer to him, kept until the side's next full season is read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Said {
    /// He hasn't asked you yet, or you haven't answered.
    #[default]
    Open,
    /// You got one more season for him.
    Time,
    /// You told him no.
    No,
    /// You had your year and the side is still short.
    Failed,
    /// It is settled: you made the change, or he moved on.
    Done,
}

/// What he wants changed, and what you said.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Press {
    /// The season he judges.
    pub season: i32,
    pub coach: u32,
    /// He asked during the season.
    pub during: bool,
    /// The firing chance your own review just survived (0 in season).
    pub close: f32,
    /// He asked for it before, and you had your time.
    pub again: bool,
    /// The meeting is on the calendar.
    pub filed: bool,
    pub said: Said,
}

pub fn ours(s: &Scene) -> bool {
    s.kind == Kind::BossMeeting && s.c == CODE
}

/// The picks that are an answer, for a typed line (`your_call::here`).
pub(crate) fn answers(code: u32) -> bool {
    matches!(code, CHANGE | TIME | KEEP)
}

/// `Scene.a`: you ended the talk once without an answer.
const WAITED: u64 = 1;

pub(crate) fn can_wait(s: &Scene) -> bool {
    s.a & WAITED == 0
}

fn club(team: Team) -> Option<usize> {
    match team {
        Team::Nfl(t) => Some(t),
        _ => None,
    }
}

/// What he is pressing you on now, with the man still in the job.
fn live(w: &World) -> Option<(usize, Press, Role)> {
    let t = club(Team::run(w)?)?;
    let p = w.folk.mine.press.filter(|p| p.said == Said::Open)?;
    let role = job_of(w, t, p.coach as usize)?;
    Some((t, p, role))
}

/// The coordinator's job `c` holds at club `t`.
fn job_of(w: &World, t: usize, c: usize) -> Option<Role> {
    let j = w.coaches.get(c)?.job.filter(|j| j.employer == Employer::Nfl(t))?;
    side_read::side_of(j.role).map(|_| j.role)
}

fn side_word(role: Role) -> &'static str {
    if role == Role::OffensiveCoordinator { "offense" } else { "defense" }
}

fn meddling(w: &World, t: usize) -> f64 {
    w.clubs.get(t).map_or(0.3, |c| c.office.owner.meddling)
}

/// The side's read in one season of the club's (`side_read`), from the
/// games the engine played.
fn read_in(w: &World, t: usize, role: Role, season: i32) -> Option<f64> {
    let side = side_read::side_of(role)?;
    let s = w.nfl_seasons.iter().rev().find(|x| x.team == t && x.year == season)?;
    s.sides.map(|v| f64::from(v[side]))
}

// ---------------------------------------------------------------------------
// When he presses

/// How likely an owner is to press you on a coordinator whose side he reads
/// at `seen`: the odds a kept head coach on that seat would make the change
/// himself, as far as this owner means to run things.
pub fn chance(seen: f64, heat: f64, hot: bool, meddling: f64, again: bool) -> f64 {
    if seen > SHORT {
        return 0.0;
    }
    let ties = side_read::Ties { holdover: false, his_tree: false, loyalty: 10.0 };
    let p = side_read::let_go(Some(seen), heat, hot, ties) * (PRESS + MEDDLE * meddling);
    (p * if again { AGAIN } else { 1.0 }).clamp(0.0, MOST)
}

/// Black Monday, and he keeps you: `heat` his read of you on the bar,
/// `close` the firing chance you just survived.
pub(crate) fn black_monday(w: &mut World, t: usize, heat: f64, close: f64) {
    let Some(me) = w.career.as_ref().map(|c| c.coach) else { return };
    let season = w.year;
    if w.folk.mine.press.is_some_and(|p| p.season == season && p.said != Said::Failed) {
        return;
    }
    let hot = staff::hot_seat::on(w, me);
    let meddling = meddling(w, t);
    let mut worst: Option<(f64, usize, bool)> = None;
    for a in [w.nfl[t].oc, w.nfl[t].dc].into_iter().flatten() {
        let Some(j) = w.coaches[a].job.filter(|j| season - j.since >= 1) else { continue };
        let Some(side) = side_read::side_of(j.role) else { continue };
        let reads: Vec<f64> = w
            .nfl_seasons
            .iter()
            .filter(|x| x.team == t && x.year >= j.first_season())
            .filter_map(|x| x.sides.map(|v| f64::from(v[side])))
            .collect();
        let Some(read) = side_read::two_seasons(&reads) else { continue };
        let key = (t as u64) << 24 | (season as u64 & 0xFFFF) << 1 | side as u64;
        let seen = read + EYE * roll_n(w, 0x0E5E, key);
        let again = w.folk.mine.press.is_some_and(|p| p.said == Said::Failed && p.coach == a as u32);
        let p = chance(seen, heat, hot, meddling, again);
        if roll(w, 0x0E55, key) < p && worst.is_none_or(|x| seen < x.0) {
            worst = Some((seen, a, again));
        }
    }
    w.folk.mine.press =
        worst.map(|(_, a, again)| Press { season, coach: a as u32, close: close as f32, again, ..Press::default() });
}

/// A Monday of a losing season: whether he presses you on the coordinator
/// in `role` at `odds`, the chance another club's would go that day.
pub(crate) fn monday(w: &mut World, t: usize, role: Role, c: usize, odds: f64, draw: f64) {
    let season = w.nfl_season.as_ref().map_or(w.year, |s| s.year);
    let was = w.folk.mine.press;
    if was.is_some_and(|p| p.season == season || matches!(p.said, Said::Time | Said::No)) {
        return;
    }
    if job_of(w, t, c) != Some(role) || draw >= odds * (PRESS + MEDDLE * meddling(w, t)) {
        return;
    }
    w.folk.mine.press = Some(Press {
        season,
        coach: c as u32,
        during: true,
        again: was.is_some_and(|p| p.said == Said::Failed && p.coach == c as u32),
        ..Press::default()
    });
}

/// Still in the playoffs, or won it all. `Some(true)`: the matter is over.
fn run(w: &World, t: usize) -> Option<bool> {
    let s = w.nfl_season.as_ref()?;
    if s.out_round.get(t).is_some_and(|&r| r >= 3) {
        return Some(true);
    }
    (s.booked && s.champion.is_none() && s.alive.iter().any(|a| a.contains(&t))).then_some(false)
}

/// Each day (`boss::day`): the talk goes on tomorrow's calendar once your
/// season is over.
pub(crate) fn day(w: &mut World) {
    let Some(p) = w.folk.mine.press.filter(|p| p.said == Said::Open && !p.filed) else { return };
    let gone = live(w).is_none();
    let Some(t) = Team::run(w).and_then(club).filter(|_| !gone) else {
        w.folk.mine.press = None;
        return;
    };
    if !p.during {
        match run(w, t) {
            // A deep run answers him.
            Some(true) => {
                w.folk.mine.press = None;
                return;
            }
            Some(false) => return,
            None => {}
        }
    }
    file(w, 0);
}

fn file(w: &mut World, a: u64) {
    let Some((t, _, role)) = live(w) else { return };
    let Some(p) = w.folk.mine.press.as_mut() else { return };
    p.filed = true;
    let c = p.coach as usize;
    let mut s = Scene::new(Kind::BossMeeting, w.today.add(1), format!("The owner on your {}", side_word(role)));
    (s.a, s.b, s.c, s.team, s.stops) = (a, c as u64, CODE, Some(Team::Nfl(t)), true);
    s.place = "The owner's suite".into();
    scene::add(w, s);
    let b = boss::boss(w, Team::Nfl(t));
    let n = News::new(
        w,
        format!("job:press:{}:{c}", w.today.0),
        Group::Job,
        format!("{} wants to talk about {}", b.link(), w.coaches[c].name),
    )
    .note(format!("Tomorrow in the owner's suite, about your {}. What happens to him is your decision.", role.name()))
    .weight(Weight::Stop);
    let pro = pronoun::coach(w, c);
    let n = News { note: pro.say(&n.note), ..n };
    yours::tell(w, n);
}

/// The body of his letter about the meeting (`letters::for_scene`).
pub(crate) fn letter(w: &World, s: &Scene, when: &str) -> Vec<String> {
    let c = s.b as usize;
    let Some(x) = w.coaches.get(c) else { return Vec::new() };
    let side = x.job.map_or("staff", |j| side_word(j.role));
    vec![
        format!("Coach, come up and see me{when}. I want to talk about the {side}, and about {}.", x.name),
        "It's your staff. I won't do anything over your head. But I want to hear what you're going to do.".into(),
    ]
}

// ---------------------------------------------------------------------------
// The talk

/// The chance he lets you go over a no: only after the season's review, on
/// how close that was.
fn risk(w: &World, t: usize, p: &Press) -> f64 {
    let trust = f64::from(boss::trust(w, Team::Nfl(t)));
    risk_at(f64::from(p.close), meddling(w, t), trust, p.again)
}

/// Whether a no today costs you the job: the same answer on any day.
pub(crate) fn fires(w: &World, t: usize, p: &Press) -> bool {
    !p.during && roll(w, 0x0E5F, (t as u64) << 24 | (p.season as u64 & 0xFFFF)) < risk(w, t, p)
}

/// The same from its parts: the firing chance you survived, his meddling
/// (0-1), his trust in you, and whether you had your time already.
pub fn risk_at(close: f64, meddling: f64, trust: f64, again: bool) -> f64 {
    let again = if again { NO_AGAIN } else { 1.0 };
    (NO_BY * close * (0.7 + 0.6 * meddling) * (1.5 - trust) * again).clamp(0.0, NO_MOST)
}

/// Whether he gives the man more time: his patience, his trust in you, and
/// how close your own review was. Never twice.
fn waits(w: &World, b: &Cast, t: usize, p: &Press) -> bool {
    let trust = f64::from(boss::trust(w, Team::Nfl(t)));
    !p.again && b.patience + 20.0 * (trust - 0.5) - 12.0 * f64::from(p.close) >= WAITS
}

fn until(p: &Press) -> &'static str {
    if p.during { "the rest of this season" } else { "one more season" }
}

/// What a no costs you, as he'd tell you.
fn no_words(risk: f64, during: bool) -> &'static str {
    match risk {
        _ if during => "It costs you some of his trust, and the season's review comes back to it.",
        r if r >= 0.25 => "It was close for you too. He may well let you go over this, today.",
        r if r >= 0.08 => "He could let you go over this. If he doesn't, it costs you some of his trust.",
        _ => "Your job is safe today, but it costs you some of his trust.",
    }
}

fn change_hint(w: &World, c: usize) -> String {
    let owed = staffing::owed(w, c);
    let pays = match owed > 0.0 {
        true => format!(", and the club pays out about {} of the deal", crate::numbers::money_said(owed)),
        false => String::new(),
    };
    format!(
        "{} is out today{pays}. He likes that you acted, and who you hire is up to you. It can't be undone.",
        w.coaches[c].name
    )
}

fn picks(w: &World, s: &mut Scene, b: &Cast, t: usize, p: &Press, why: bool) {
    let c = p.coach as usize;
    let name = w.coaches[c].name.clone();
    let last = super::dialogue::last_name(&name);
    let side = job_of(w, t, c).map_or("side", side_word);
    s.pick(CHANGE, format!("\"All right. I'll let {name} go.\""), "Make the change", "calm", &change_hint(w, c));
    if waits(w, b, t, p) {
        time_pick(s, last, side, p);
    }
    let cost = format!(
        "{last} stays and knows you stood by your staff. {} If the {side} is still short at your next review, it counts against you.",
        no_words(risk(w, t, p), p.during)
    );
    s.pick(KEEP, format!("\"No. {last} stays. That's my decision.\""), &format!("Keep {last}"), "firm", &cost);
    if why {
        s.pick(
            WHY,
            "\"What is it you're seeing?\"",
            "Ask",
            "calm",
            "The owner says what the problem is. Costs nothing.",
        );
    }
}

fn time_pick(s: &mut Scene, last: &str, side: &str, p: &Press) {
    s.pick(
        TIME,
        format!("\"Give {last} {}. If the {side} isn't better, we talk again.\"", until(p)),
        "Ask for time",
        "calm",
        &format!(
            "He'll wait. {last} stays, and if the {side} is still short then, it counts against you and he asks again."
        ),
    );
}

/// A talk that won him over: he'll wait now, so the answer is on the table
/// (after each typed line, `talk::land`).
pub(crate) fn warmed(w: &mut World, id: u32) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == id && ours(s) && !s.done) else { return };
    if w.folk.scenes[k].picks.iter().any(|p| p.code == TIME) {
        return;
    }
    let Some((t, p, role)) = live(w) else { return };
    let b = boss::boss(w, Team::Nfl(t));
    if !waits(w, &b, t, &p) {
        return;
    }
    let name = w.coaches[p.coach as usize].name.clone();
    let mut s = w.folk.scenes[k].clone();
    time_pick(&mut s, super::dialogue::last_name(&name), side_word(role), &p);
    s.in_words_of(pronoun::cast(w, b.r), s.lines.len());
    w.folk.scenes[k] = s;
}

/// What he says he sees on the side.
fn sees(role: Role, p: &Press) -> &'static str {
    match (role == Role::OffensiveCoordinator, p.again) {
        (true, false) => "I see good players on that offense and not enough points. That isn't the players.",
        (false, false) => {
            "I see good players on that defense, and teams still move the ball on us. That isn't the players."
        }
        (true, true) => {
            "The same thing I saw when you asked me to wait. An offense that should score more than it does."
        }
        (false, true) => {
            "The same thing I saw when you asked me to wait. A defense that should stop more than it does."
        }
    }
}

pub(crate) fn open(w: &mut World, s: &mut Scene, b: &Cast) {
    let Some((t, p, role)) = live(w).filter(|x| x.1.coach == s.b as u32) else {
        s.narrate("There is nothing left to settle: the job has changed hands since the owner asked for this.");
        s.end();
        return;
    };
    let c = p.coach as usize;
    let (name, side) = (w.coaches[c].name.clone(), side_word(role));
    s.narrate(format!("{} has the season's numbers on the table and asks you to sit down.", b.link()));
    let at = usize::from(role == Role::DefensiveCoordinator);
    let word = ["The offense", "The defense"][at];
    if let Some((season, _, l)) = super::persona::review::sides(w, Team::Nfl(t)).into_iter().find(|x| x.1 == word) {
        s.docs.push(Doc {
            title: format!("{word} in {season}"),
            note: format!("{name}, {}", role.name()),
            cols: vec!["How it played".into()],
            rows: l.into_iter().map(|x| DocRow { pid: None, cells: vec![x] }).collect(),
        });
    }
    let more = match (waits(w, b, t, &p), p.again) {
        (_, true) => "You asked me for time and I gave it to you. I want someone else running it.",
        (true, _) => "I think you need someone else running it. Tell me why I'm wrong.",
        (false, _) => "I want someone else running it, and I don't want to wait.",
    };
    s.them(
        &b.name,
        format!("It's about the {side}, Coach. It's about {name}. {more} It's your staff, so it's your decision. What are you going to do?"),
        None,
    );
    picks(w, s, b, t, &p, true);
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, b: &Cast, code: u32) {
    let Some((t, p, role)) = live(w).filter(|x| x.1.coach == s.b as u32) else {
        s.end();
        return;
    };
    let (team, c) = (Team::Nfl(t), p.coach as usize);
    let (name, side) = (w.coaches[c].name.clone(), side_word(role));
    let last = super::dialogue::last_name(&name).to_string();
    match code {
        WHY => {
            s.them(&b.name, sees(role, &p), None);
            picks(w, s, b, t, &p, false);
            return;
        }
        CHANGE => {
            said(w, Said::Done);
            boss::nudge(w, team, DID);
            s.them(
                &b.name,
                "Thank you. I know that isn't easy. Hire who you want, and tell me what you need to get it done.",
                None,
            );
            let out = staffing::fire(w, c, "let go by the head coach");
            s.outcome.push(out);
        }
        TIME => {
            said(w, Said::Time);
            boss::nudge(w, team, YEAR);
            s.them(
                &b.name,
                format!(
                    "All right. {}. But I'm going to hold you to it, not {last}.",
                    if p.during { "The rest of the season" } else { "One more season" }
                ),
                None,
            );
            s.outcome.push(format!(
                "{name} stays. The {side} has {} to get better, and it's on you if it doesn't.",
                until(&p)
            ));
        }
        _ => no(w, s, Some(b), t, &p),
    }
    s.end();
}

fn said(w: &mut World, x: Said) {
    if let Some(p) = w.folk.mine.press.as_mut() {
        p.said = x;
    }
}

/// You keep him against the owner's wish.
fn no(w: &mut World, s: &mut Scene, b: Option<&Cast>, t: usize, p: &Press) {
    let c = p.coach as usize;
    let (name, side) = (w.coaches[c].name.clone(), job_of(w, t, c).map_or("side", side_word));
    let fires = fires(w, t, p);
    said(w, Said::No);
    let by = NO + NO_MEDDLE * meddling(w, t) as f32;
    w.folk.mine.nudge(coach_key(c), STOOD);
    boss::nudge(w, Team::Nfl(t), by);
    if fires && staff::nfl_fire_over_staff(w, t, c) {
        if let Some(b) = b {
            s.them(
                &b.name,
                "Then I have to make a change, and it isn't the one I came in here for. I'm letting you go, Coach.",
                None,
            );
        }
        s.outcome.push(format!("You stood by {name}, and the owner let you go over it."));
        return;
    }
    if let Some(b) = b {
        s.them(
            &b.name,
            format!(
                "I don't agree, and I won't pretend I do. But I said it was your decision. The {side} is on you now."
            ),
            None,
        );
    }
    s.outcome
        .push(format!("{name} stays. The owner trusts you less for it, and the {side} is on you at your next review."));
}

/// You didn't come, or you left it open twice: he takes that as a no.
pub(crate) fn hand(w: &mut World, s: &mut Scene, b: &Cast) {
    let Some((t, p, _)) = live(w).filter(|x| x.1.coach == s.b as u32) else { return };
    s.handed = Some("nobody: you sent word you couldn't make it".into());
    s.outcome.push(format!("You never gave {} an answer, and that was taken as a no.", b.name));
    no(w, s, None, t, &p);
}

/// You ended the talk without an answer: the same meeting tomorrow, once.
pub(crate) fn put_off(w: &mut World, s: &Scene) -> bool {
    if !can_wait(s) || live(w).is_none() {
        return false;
    }
    file(w, WAITED);
    true
}

// ---------------------------------------------------------------------------
// What comes of it

/// Black Monday, before his review of you: a man you kept against his wish,
/// or got time for, had his season. What it adds to the review, in season
/// shares.
pub(crate) fn settled(w: &mut World, t: usize) -> f64 {
    let season = w.year;
    let Some(p) = w.folk.mine.press.filter(|p| matches!(p.said, Said::Time | Said::No)) else { return 0.0 };
    // One he asked about after a season is read on the next.
    if p.season >= season && !p.during {
        return 0.0;
    }
    let c = p.coach as usize;
    let read = job_of(w, t, c).and_then(|r| read_in(w, t, r, season).map(|x| (r, x)));
    let Some((role, read)) = read else {
        w.folk.mine.press = None;
        return 0.0;
    };
    let (name, side) = (w.coaches[c].name.clone(), side_word(role));
    let team = Team::Nfl(t);
    w.folk.mine.press = None;
    if read >= 0.0 {
        boss::nudge(w, team, TURNED);
        tell(
            w,
            format!("You were right about {name}"),
            format!("The {side} turned around under the man you stood by, and the owner says so."),
        );
        return YOURS_TURNED;
    }
    if read > SHORT {
        return 0.0;
    }
    boss::nudge(w, team, STILL);
    tell(
        w,
        format!("The {side} you stood by is still short"),
        format!("You kept {name} when the owner wanted a change. It counts against you in this review."),
    );
    w.folk.mine.press = Some(Press { season, said: Said::Failed, during: false, ..p });
    if p.said == Said::No { YOURS_NO } else { YOURS_YEAR }
}

fn tell(w: &mut World, title: String, note: String) {
    let n = News::new(w, format!("job:pressed:{}", w.today.0), Group::Job, title).note(note).weight(Weight::Letter);
    yours::tell(w, n);
}

/// The reason he gives when a no cost you the job (`parting::read`).
pub(crate) fn parting(w: &World) -> Option<String> {
    let p = w.folk.mine.press.filter(|p| p.said == Said::No)?;
    let x = w.coaches.get(p.coach as usize)?;
    Some(format!("I asked you to move on from {}, and you said no.", x.name))
}

/// What the meeting is to him, for the voice (`stakes::boss_talk`): what he
/// wants, whose decision it is, what he'd take and what a no costs, so he
/// answers straight when you ask.
pub(crate) fn stakes(w: &World, s: &Scene, you: &str) -> Vec<String> {
    let Some((t, p, role)) = live(w).filter(|x| x.1.coach == s.b as u32) else { return Vec::new() };
    let b = boss::boss(w, Team::Nfl(t));
    let (name, side) = (&w.coaches[p.coach as usize].name, side_word(role));
    let mut v = vec![format!(
        "You called {you} in about {name}, the {}. You want someone else running the {side}, because it played worse than its players should{}. It is {you}'s decision: you never fire one of his coaches yourself, and you say so if he asks. You want an answer today: he lets {name} go, he asks for time, or he tells you no",
        role.name(),
        if p.again { ", and when he asked you for time before, it didn't get better" } else { "" },
    )];
    v.push(if waits(w, &b, t, &p) || s.picks.iter().any(|x| x.code == TIME) {
        format!("If he asks for {} for {name}, you'd take it and hold him to it", until(&p))
    } else if p.again {
        "He had his time. You won't give it a second time".into()
    } else {
        format!(
            "You don't want to wait {}: as things stand you say no to that. A real reason you can check might move you",
            until(&p)
        )
    });
    v.push(match risk(w, t, &p) {
        _ if p.during => "If he says no, he keeps his job today. You trust him less, and the season's review comes back to it. When he asks, tell him so".into(),
        r if r >= 0.25 => "If he says no, his own job is in real danger today: you nearly let him go this week. When he asks what happens, tell him that straight".to_string(),
        r if r >= 0.08 => "If he says no, you might let him go over it, and you haven't decided. When he asks what happens, tell him that straight".into(),
        _ => "If he says no, he keeps his job. You trust him less, and the side is on him next year. When he asks, tell him so".into(),
    });
    let yours = w.career.as_ref().and_then(|c| calls::calling(w, c.coach));
    if yours.is_some_and(|x| x[usize::from(role == Role::DefensiveCoordinator)]) {
        v.push(format!("He calls the {side}'s plays himself, and you know it: part of this is about him"));
    }
    v.push(match someone(w, t, role) {
        Some(c) => format!(
            "Who {you} hires after that is {you}'s choice. Only when asked whom you'd want instead, you name {} ({}, who isn't in this room): the name you keep hearing. You don't insist on it",
            w.coaches[c].name,
            staffing::now_words(w, c)
        ),
        None => format!("Who {you} hires after that is {you}'s choice, and you have no name in mind"),
    });
    v
}

/// The name an owner would throw in when asked who should have the job: the
/// hottest man an NFL search would call who runs that side at an FBS school,
/// or who ran it (or a team) in the NFL and is out of work.
fn someone(w: &World, t: usize, role: Role) -> Option<usize> {
    let offense = role == Role::OffensiveCoordinator;
    let reader = staff::employer_seen(w, Employer::Nfl(t));
    let fits = |c: &crate::world::coach::Coach| {
        let ran = |r: Role| r == role || r == Role::HeadCoach && c.came_up.offense() == offense;
        !c.retired
            && match c.job {
                Some(j) => {
                    j.role == role
                        && matches!(j.employer, Employer::College(p) if w.programs[p].division == Division::FBS)
                }
                None => {
                    c.history.last().is_some_and(|x| ran(x.role) && matches!(x.employer, Employer::Nfl(k) if k != t))
                }
            }
    };
    let you = w.career.as_ref().map(|c| c.coach);
    (0..w.coaches.len())
        .filter(|&c| Some(c) != you && fits(&w.coaches[c]))
        .map(|c| (staff::hotness(w, c, reader), c))
        .max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1)))
        .map(|x| x.1)
}
