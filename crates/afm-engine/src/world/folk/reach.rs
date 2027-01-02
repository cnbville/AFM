//! The recruit's other talks (talk facts lane L6; `afm/talk-facts/proposal.md`
//! section 6): your calls and messages to a high school recruit on each
//! era's contact rules (item 9), his family's call when something changes
//! that touches what they weigh (item 28), and your case at the end of his
//! official visit (item 29). Each is the recruit conversation of lane L5
//! (`pitch`) in its own setting, and adds to the one case per school
//! (`case`): more scenes never raise the ceiling.
//!
//! - **A call** is said to him, three exchanges at half a sit-down; **a
//!   message** is one exchange at a quarter: you name one thing (his game,
//!   your win, one point of yours) and he answers. The NCAA's rules of the
//!   day decide whether you may (`calendar::contact`); the game's own pace
//!   is one call and one message to a recruit a day. Each counts as a
//!   contact for your staff's read of his interest (`Desk.reach`).
//! - **His family calls you** (whoever decides for him) when an event on
//!   his fact sheet touches a group they weigh at `FAMILY_CARE` or more:
//!   his position coach or your head coach gone (only when he is tied to
//!   the man, `tied_to_left`), a commitment, signee or
//!   transfer at his spot, your job in the news, another offer from a school
//!   ahead of you. One or two exchanges, their question first. No change,
//!   no call. They call once his recruiting is open, from June 15 after his
//!   sophomore year (`calls_open`), and only about what happened since you
//!   took the job (`talked_through`). A call is urgent when his decision is
//!   near and the race between you and another school is close (`urgent`):
//!   that one stops Continue, the rest wait in your inbox as a memo to call
//!   back within the week (Cain, 2026-12-05).
//! - **At the end of his official visit** you sit down with him and whoever
//!   decides, in your office: a sit-down like the living room.
//!
//! AI staffs run the same code (rule 8): each week a staff's position coach
//! calls the recruits it offered when the rules allow it, and every head
//! coach sits down with a recruit at the end of his official visit, each a
//! case in one step (`case::one_step`). Every size is Claude's (proposed,
//! not confirmed).

use crate::same::Same;
use rayon::prelude::*;

use super::case::{self, CALL_EXCHANGES, Case, PHONE, SIT_DOWN_EXCHANGES};
use super::claims::{self, Ear, Family, Group, Kind as Point};
use super::scene::{self, Kind, Scene, Who};
use crate::calendar::contact::{self, CallLimit, Medium};
use crate::calendar::{Date, Weekday};
use crate::world::front_office::college as fc;
use crate::world::scouting::services;
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

/// His family calls about a change only in a group they weigh this much
/// (1.0 is a want of average weight). Proposed, not confirmed.
pub const FAMILY_CARE: f32 = 1.0;
/// At most one call from his family in this many days. Proposed, not
/// confirmed.
pub const FAMILY_GAP: i32 = 21;
/// A family's call is urgent when his decision is this many days away or
/// less, and the race is close (`urgent`). Proposed, not confirmed.
pub const URGENT_DAYS: i32 = 21;
/// How often in a week an AI staff's position coach has a real talk with a
/// recruit it offered, when the rules allow a call. Proposed, not
/// confirmed: staffs call their targets every week, and only the best
/// point in each group counts, so this sets how soon the case fills, not
/// how big it gets.
pub const AI_CALL_WEEK: f64 = 0.5;
/// The weekday AI staffs' calls are counted on.
pub const AI_CALL_DAY: Weekday = Weekday::Wed;

/// What you did: a call, a message, or his family's call to you.
pub const CALL: u8 = 0;
pub const MESSAGE: u8 = 1;
pub const FAMILY: u8 = 2;

/// One of your calls or messages to a recruit, or his family's to you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Reach {
    pub id: u32,
    pub on: Date,
    pub kind: u8,
}

/// Your calls and messages kept: a year and a half covers every rule's
/// window.
const KEEP_DAYS: i32 = 550;

fn you(w: &World) -> Result<usize, String> {
    crate::world::front_office::program(w).ok_or_else(|| "You have no college job.".to_string())
}

fn yours(w: &World, id: u32, kind: u8) -> Vec<Date> {
    w.front_office.college.reach.iter().filter(|r| r.id == id && r.kind == kind).map(|r| r.on).collect()
}

/// Your calls and messages to him so far (what your staff's read of his
/// interest counts as contact).
pub fn contacts(w: &World, id: u32) -> usize {
    w.front_office.college.reach.iter().filter(|r| r.id == id && r.kind != FAMILY).count()
}

/// Whether a recruit can be reached at all: a recruit of yours to win, not
/// signed.
fn reachable(w: &World, i: usize) -> Result<(), String> {
    let p = &w.people[i];
    fc::recruitable(w, i)?;
    if p.cal.signed.is_some() {
        return Err("He has signed: there is nothing left to talk about.".into());
    }
    if p.cal.portal.is_some() {
        return Err("He's in the portal: call him from his portal file.".into());
    }
    Ok(())
}

fn in_high_school(w: &World, i: usize) -> bool {
    w.people[i].stage == Stage::HighSchool
}

/// Whether you may call him today: Ok with how often the rule of the day
/// lets you, Err with why not.
pub fn call_rule(w: &World, id: u32) -> Result<CallLimit, String> {
    let j = you(w)?;
    let i = super::person(w, id).ok_or("No such player.")?;
    reachable(w, i)?;
    // An NCAA case's weeks without recruiting calls (infractions lane IF5),
    // yours as every program's (lane IF6).
    if crate::world::infractions::case::no_calls(w, w.today).get(j).copied().unwrap_or(false) {
        return Err("Your NCAA case bans recruiting calls for now. Write to him instead.".into());
    }
    let calls = yours(w, id, CALL);
    if calls.contains(&w.today) {
        return Err("You've called him today. Give him a day.".into());
    }
    let p = &w.people[i];
    contact::call_rule(w.programs[j].division, &w.dates, w.today, p.class_of, in_high_school(w, i), &calls)
}

/// Whether you may message him today: Ok with what a message is in the era.
pub fn message_rule(w: &World, id: u32) -> Result<Medium, String> {
    let j = you(w)?;
    let i = super::person(w, id).ok_or("No such player.")?;
    reachable(w, i)?;
    if yours(w, id, MESSAGE).contains(&w.today) {
        return Err("You've written to him today.".into());
    }
    let p = &w.people[i];
    contact::message_rule(w.programs[j].division, w.today, p.class_of, in_high_school(w, i))
}

fn log(w: &mut World, id: u32, kind: u8) {
    let today = w.today;
    let r = &mut w.front_office.college.reach;
    r.retain(|x| x.on.days_to(today) <= KEEP_DAYS);
    r.push(Reach { id, on: today, kind });
}

/// A coach you sent calls him (`front_office::errands`): one of your
/// program's calls, by the same rules.
pub(crate) fn log_call(w: &mut World, id: u32) {
    log(w, id, CALL);
}

fn first_of(n: &str) -> &str {
    n.split_whitespace().next().unwrap_or(n)
}

/// You call a recruit: the call is a scene, opened on its page.
pub fn call(w: &mut World, id: u32) -> Result<u32, String> {
    call_rule(w, id)?;
    let j = you(w)?;
    let i = super::person(w, id).ok_or("No such player.")?;
    log(w, id, CALL);
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::RecruitCall, w.today, format!("A call to {name}"));
    s.place = format!("On the phone with {}", first_of(&name));
    s.a = id as u64;
    s.b = j as u64;
    s.who = vec![Who::Player(id)];
    Ok(scene::add(w, s))
}

/// You message a recruit: one exchange, a scene opened on its page.
pub fn message(w: &mut World, id: u32) -> Result<u32, String> {
    let medium = message_rule(w, id)?;
    let j = you(w)?;
    let i = super::person(w, id).ok_or("No such player.")?;
    log(w, id, MESSAGE);
    let name = w.people[i].name.clone();
    let noun = medium.noun();
    let mut s = Scene::new(Kind::RecruitMessage, w.today, format!("A {noun} to {name}"));
    s.place = format!("A {noun} to {}", first_of(&name));
    s.a = id as u64;
    s.b = j as u64;
    s.who = vec![Who::Player(id)];
    Ok(scene::add(w, s))
}

/// Your sit-down at the end of his official visit to you: a scene that
/// waits for you that day.
pub(crate) fn official_talk(w: &mut World, id: u32, j: usize, d: Date) {
    let Some(i) = super::person(w, id) else { return };
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::OfficialTalk, d, format!("Official visit: {name}"));
    s.place = format!("Your office, the end of {}'s official visit", first_of(&name));
    s.a = id as u64;
    s.b = j as u64;
    s.stops = true;
    s.who = vec![Who::Player(id), Who::Group(super::dialogue::decider_words(w, i).to_string())];
    scene::add(w, s);
}

/// The group an event on his sheet touches for his family, if it is one
/// they call about: the man who'd coach him or the head coach gone, a
/// player at his spot, your job in the news, another offer.
fn touches(k: Point, care: &[f32; 7]) -> Option<Group> {
    match k {
        Point::CoachLeft | Point::YourJob => Some(Group::People),
        Point::CommitAtSpot | Point::SigneeAtSpot | Point::TransferIn => Some(Group::PlayingTime),
        // Another offer: they ask about what they weigh most.
        Point::NewOffer => Group::ALL.into_iter().max_by(|a, b| care[*a as usize].same_cmp(&care[*b as usize])),
        _ => None,
    }
}

/// Whether his family calls you about his recruiting on day `d`: from
/// June 15 after his sophomore year, the day the NCAA's 2023 model opens
/// calls both ways (`contact::after_sophomore_year`). Until then only
/// juniors' and seniors' families call (Cain, 2026-12-05). A prep school
/// player is long past it.
pub fn calls_open(class_of: i32, d: Date) -> bool {
    d >= contact::after_sophomore_year(class_of)
}

/// Whether an event on his sheet is talked through for his family's
/// calls: you or your staff took their call about it (`Talked`), or it
/// happened before you took this job (`job::this_job`). On a new save the
/// winter's news, the December signees, your own hiring and the offers,
/// is what you were briefed on when you arrived, not a reason for every
/// family to call on your first morning (Cain, 2026-12-05). A point with
/// no day (your job on the hot seat) is today's.
pub(crate) fn talked_through(w: &World, who: u32, pt: &claims::Point) -> bool {
    w.folk.talked.remembers(w.today, who, pt) || pt.day.is_some_and(|d| !super::job::this_job(w, d))
}

/// The day his decision comes, as his family knows it: his own day while
/// he is open (`services::decision_day`; once it has passed he decides any
/// day now, so today), and once he has given his word, the signing day
/// ahead (the early period's, else February's). None while he has no plan
/// or every signing day of his class is behind him.
fn decision_ahead(w: &World, i: usize) -> Option<Date> {
    let p = &w.people[i];
    let today = w.today;
    if p.cal.commit.is_some() {
        let season = services::signing_season(w, p);
        let february = Date::nth_weekday(season + 1, 2, Weekday::Wed, 1);
        return crate::calendar::anchors::early_signing(season).into_iter().chain([february]).find(|&d| d >= today);
    }
    services::decision_day(w, i).map(|d| d.max(today))
}

/// Whether a call about him is urgent (Cain, 2026-12-05): his decision is
/// `URGENT_DAYS` away or less, and the race between you and the best other
/// school after him (the one ahead of you, or the next one behind when you
/// lead) is inside his own bar (`fc::hs_bar`: how far a school must lead
/// before he commits to it on the spot), so either of you could have him
/// the day he decides. Far from his day, ahead or behind by more than his
/// bar, or with nobody else after him, it can wait. It reads his plan as
/// his family knows it; your screens never show the day. Sizes proposed,
/// not confirmed.
pub fn urgent(w: &World, i: usize, j: usize) -> bool {
    if !near(w, i) {
        return false;
    }
    let race = fc::race_at(w, i);
    let Some(mine) = race.iter().find(|r| r.0 == j).map(|r| r.1) else { return false };
    let Some(best) = race.iter().find(|r| r.0 != j).map(|r| r.1) else { return false };
    (mine - best).abs() <= fc::hs_bar(w, i)
}

/// The coach a "coach left" point is about, with the day he left (today
/// when the point has none).
fn left_coach(pt: &claims::Point, today: Date) -> Option<(usize, Date)> {
    pt.get("coach")?;
    let k = pt.refs.iter().find_map(|r| match r {
        claims::Ref::Coach(k) => Some(*k),
        _ => None,
    })?;
    Some((k, pt.day.unwrap_or(today)))
}

/// Whether a recruit is tied to coach `k`, who left program `j` on `day`,
/// so his family calls you about it (Cain's gap, 2026-12-20): only the
/// kids a coaching change touches call, as in real life, not every family
/// holding your offer. He is tied when the man coached the room he'd join
/// (his position coach, or the coordinator of his side: `room_read`'s
/// room), when he gave his word to the old staff before the man left (a
/// head coach closes on every commit: `follow_recruiter`), when the man
/// was the head coach who hosted his official visit or sat in his living
/// room before he left, or when the family trusts the man himself (his
/// Ground standing with them at Trusted or better, the tie a recruiter
/// builds). Every other family has nothing to call about: the new staff's
/// own kids never knew him. The portal reads a player's tie the same way
/// (`takeover::tie_to_old`).
pub(crate) fn tied_to_left(w: &World, i: usize, j: usize, k: usize, day: Date) -> bool {
    use crate::world::coach::{Employer, Group as Room, Role};
    use crate::world::ground::people::{Holder, family_of};
    use crate::world::ground::standing::{self, Level};
    let (Some(p), Some(c)) = (w.people.get(i), w.coaches.get(k)) else { return false };
    let here = Employer::College(j);
    let role = c
        .job
        .filter(|x| x.employer == here)
        .map(|x| x.role)
        .or_else(|| c.history.iter().rev().find(|s| s.employer == here).map(|s| s.role));
    let room = Room::of(p.player.position);
    let coached_room = match role {
        Some(Role::PositionCoach(g)) => g == room,
        Some(Role::OffensiveCoordinator) => room != Room::Specialists && room.offense(),
        Some(Role::DefensiveCoordinator) => room != Room::Specialists && !room.offense(),
        _ => false,
    };
    let his_word = p.cal.commit.is_some_and(|x| x.0 == j && x.1 <= day);
    let hosted = role == Some(Role::HeadCoach)
        && p.cal.visits.iter().any(|v| {
            v.0 == j && v.1 <= day && matches!(v.2, crate::world::Visit::Official | crate::world::Visit::Home)
        });
    coached_room
        || his_word
        || hosted
        || standing::points(w, family_of(w, i), Holder::Coach(k as u32)) >= Level::Trusted.floor()
}

/// Whether money stays off a family's call card (Cain, 2026-12-22: families
/// called about a coach leaving and the voice led with money from their
/// stock wants): the call is about an event that doesn't touch money, and
/// you've named no money to him. Money comes up when the call is about an
/// offer, or your offer carries money. The family's wants stay as they are
/// for every other talk and for "What he's after".
pub fn money_off_the_call(w: &World, s: &Scene) -> bool {
    let Some((ev, g)) = family_about(s) else { return false };
    if g == Group::Money || ev == Point::NewOffer {
        return false;
    }
    let Some(i) = super::person(w, s.a as u32) else { return false };
    !crate::world::front_office::college::money_from(w, s.b as usize, i).is_some_and(|m| m > 0.0)
}

/// The event his family would call about today, with the group it
/// touches: the freshest on his sheet they haven't talked through with you.
pub(crate) fn family_reason(w: &World, i: usize, j: usize) -> Option<(Point, Group)> {
    let p = &w.people[i];
    let care = claims::group_cares(p, Ear::Decider);
    let sheet = claims::recruit(w, i, j, Ear::Decider);
    let race = fc::race_at(w, i);
    let mine = race.iter().position(|r| r.0 == j);
    sheet
        .points
        .iter()
        .filter(|pt| pt.known && pt.kind.family() == Family::Event)
        .filter(|pt| !talked_through(w, p.player.id, pt))
        .filter(|pt| {
            pt.kind != Point::CoachLeft || left_coach(pt, w.today).is_some_and(|(k, d)| tied_to_left(w, i, j, k, d))
        })
        .filter(|pt| {
            // Another offer matters from a school ahead of you on his list.
            pt.kind != Point::NewOffer
                || pt.get("school").is_some_and(|name| {
                    race.iter().position(|r| w.program_name(r.0) == name).is_some_and(|k| mine.is_none_or(|m| k < m))
                })
        })
        .filter_map(|pt| touches(pt.kind, &care).filter(|g| care[*g as usize] >= FAMILY_CARE).map(|g| (pt, g)))
        .max_by(|a, b| a.0.mind.same_cmp(&b.0.mind).then(b.0.kind.cmp(&a.0.kind)))
        .map(|(pt, g)| (pt.kind, g))
}

/// Each day at your desk: the promises of recruits who signed with you
/// (`pledge::log_signed`), and the families who call (a seventh of your
/// board each day, so each recruit is looked at once a week). An urgent
/// call stops Continue; any other is a memo that waits a week for you to
/// call back, then goes to your staff (`scene::day`).
pub(crate) fn day(w: &mut World, j: usize, d: Date) {
    super::pledge::log_signed(w, j);
    let ids: Vec<u32> = w
        .front_office
        .college
        .board
        .iter()
        .filter(|t| t.offered.is_some() && t.pulled.is_none())
        .map(|t| t.id)
        .filter(|id| (*id as i32 + d.0).rem_euclid(7) == 0)
        .collect();
    for id in ids {
        let Some(i) = super::person(w, id) else { continue };
        let p = &w.people[i];
        if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
            || p.cal.signed.is_some()
            || !calls_open(p.class_of, d)
        {
            continue;
        }
        let gap =
            w.front_office.college.reach.iter().any(|r| r.id == id && r.kind == FAMILY && r.on.days_to(d) < FAMILY_GAP);
        if gap || w.folk.scenes.iter().any(|s| s.a == id as u64 && s.kind.is_pitch() && !s.done) {
            continue;
        }
        let (Some((ev, g)), pressing) = ({
            // His race is read for both (`PaidScope`).
            let _paid = crate::world::recruiting::PaidScope::open(w);
            let reason = family_reason(w, i, j);
            (reason, reason.is_some() && urgent(w, i, j))
        }) else {
            continue;
        };
        log(w, id, FAMILY);
        let name = w.people[i].name.clone();
        let who = super::dialogue::decider_words(w, i).to_string();
        let first = first_of(&name).to_string();
        let caller =
            if who == "He decides himself" { name.clone() } else { who.replacen("His ", &format!("{first}'s "), 1) };
        let title = if pressing { format!("{caller} calls") } else { format!("{caller} called") };
        let mut s = Scene::new(Kind::FamilyCall, d, title);
        s.stops = pressing;
        s.place = format!("A call from {caller}");
        s.a = id as u64;
        s.b = j as u64;
        s.f[2] = Point::ALL.iter().position(|&k| k == ev).unwrap_or(0) as f32;
        s.f[3] = g as u8 as f32;
        s.who = vec![Who::Player(id), Who::Group(who)];
        match recruiter_takes(w, i, j) {
            // His recruiter takes it as your staff would have (`pitch::hand`),
            // and tells you in his Monday memo.
            Some(c) => {
                let sid = scene::add_taken(w, s);
                let _ = scene::hand(w, sid);
                took_call(w, j, d, i, &caller, c, sid);
            }
            None => {
                scene::add(w, s);
            }
        }
    }
}

/// The stars from which a family calls the head coach himself, whoever
/// recruits him, when every call comes to you (`calm::Pace::Full`;
/// proposed, not confirmed).
pub const CALLS_HEAD_STARS: u8 = 4;

/// Who a recruit's family calls when something changes (screen gaps 12-22,
/// gap 8: in the first six days of a summer start 38 family calls rang for
/// the head coach, 14 on one day, most about kids he had never met). A
/// family calls the man they know: the coach who recruits him (his
/// position coach, `dialogue::caller`). The coach who takes it, or None
/// when the call is yours (or nobody else recruits him).
///
/// The call reaches you (delegation step 3, Cain 2027-01-01) when his
/// decision is about three weeks away or less, or when he gave you his word
/// and wavers. His stars, his word alone and how well they know you are no
/// reason: of 43 calls that still waited on the head coach in two July
/// weeks at Arkansas, 26 came for four and five stars and 17 from families
/// of his own commits, most about his job being in the news. With the
/// switch on Full those three call you as before.
pub(crate) fn recruiter_takes(w: &World, i: usize, j: usize) -> Option<usize> {
    let you = w.career.as_ref().map(|c| c.coach)?;
    let c = super::dialogue::caller(w, i, j).filter(|&c| c != you)?;
    if super::calm::on(w) {
        return (!near(w, i) && !wavers(w, i, j)).then_some(c);
    }
    if urgent(w, i, j) {
        return None;
    }
    use crate::world::ground::people::{Holder, family_of};
    use crate::world::ground::standing::{self, Level};
    let p = &w.people[i];
    let yours = p.stars >= CALLS_HEAD_STARS
        || p.cal.commit.is_some_and(|x| x.0 == j)
        || standing::points(w, family_of(w, i), Holder::Coach(you as u32)) >= Level::Known.floor();
    (!yours).then_some(c)
}

/// Whether his decision is [`URGENT_DAYS`] away or less.
pub(crate) fn near(w: &World, i: usize) -> bool {
    decision_ahead(w, i).is_some_and(|day| w.today.days_to(day) <= URGENT_DAYS)
}

/// Whether a commit of program `j` wavers: another school has caught you
/// with him, or your staff saw one working him in the last weeks and nobody
/// has fought for him yet (`ground::race`).
pub(crate) fn wavers(w: &World, i: usize, j: usize) -> bool {
    let p = &w.people[i];
    if p.cal.commit.is_none_or(|c| c.0 != j) {
        return false;
    }
    if crate::world::ground::race::wavering(w, p.player.id) {
        return true;
    }
    let race = fc::race_at(w, i);
    race.first().is_some_and(|best| best.0 != j)
}

/// A recruit's public stars in words: "five-star". None unrated.
pub fn star_words(stars: u8) -> Option<&'static str> {
    Some(match stars {
        5 => "five-star",
        4 => "four-star",
        3 => "three-star",
        2 => "two-star",
        1 => "one-star",
        _ => return None,
    })
}

/// The family call his recruiter took, as a line of that week's memo:
/// "Javontay Reed's guardian (three-star edge, Lincoln High) called Coach
/// Swarthout about the talk about your job. He took it."
fn took_call(w: &mut World, j: usize, d: Date, i: usize, caller: &str, coach: usize, sid: u32) {
    let p = &w.people[i];
    let id = p.player.id;
    let stars = star_words(p.stars).map(|x| format!("{x} ")).unwrap_or_default();
    let spot = claims::words::spot(p.player.position);
    let school = w.school_name(p.hs).to_string();
    let link = super::player_link(w, i);
    let who = caller.replacen(first_of(&w.people[i].name), &link, 1);
    let about = w
        .folk
        .scenes
        .iter()
        .find(|s| s.id == sid)
        .and_then(|s| super::pitch::family_about_words(w, s))
        .map(|x| format!(" about {x}"))
        .unwrap_or_default();
    let man = super::coach_link(w, coach);
    let role = super::facts::coach_role(w, coach);
    let line = format!("{who} ({stars}{spot}, {school}) called {man} ({role}){about}. He took the call.");
    let day = crate::world::desk::digest_day(d);
    let mut m = crate::world::ground::standing::digest(
        w,
        crate::world::ground::key(&[0xFA11, j as u64, day.0 as u64]),
        day,
        "Coach, the recruits' families who called your position coaches last week:",
    );
    m.org_line = "Recruiting".to_string();
    m.loud = 0;
    let Some(c) = w.career.as_mut() else { return };
    c.desk.fold(m, vec![line], &[id], |n| {
        if n == 1 { "A family called your staff".to_string() } else { format!("{n} families called your staff") }
    });
}

/// The event and group a family call is about (`day`).
pub(crate) fn family_about(s: &Scene) -> Option<(Point, Group)> {
    if s.kind != Kind::FamilyCall {
        return None;
    }
    let k = Point::ALL.get(s.f[2] as usize).copied()?;
    let g = Group::ALL.get(s.f[3] as usize).copied()?;
    Some((k, g))
}

// ---------------------------------------------------------------------------
// AI staffs: the same talks in one step.

/// Where an AI head coach sits down with a recruit and whoever decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SitDown {
    /// The family's living room, in the contact periods.
    Home,
    /// His own office, at the end of an official visit.
    Official,
}

/// The day's sit-downs, (recruit, program, where), in order: each head
/// coach's case in one step, a sit-down's points read by his own recruiting,
/// folded into the school's case (each group at its best, under the one
/// cap), then his word, when his room allows it (promises lane P2).
///
/// What a school can back up reads its money against every rival's, so a
/// Friday's visits read nearly every college roster. Every case and room is
/// read before any is booked, on all cores and one read of the schools
/// (`recruiting::PaidScope`): a booking writes the recruit's own cases and
/// the promise book, which none of those reads looks at.
pub(crate) fn sit_downs(w: &mut World, talks: &[(usize, usize, SitDown)], d: Date) {
    if talks.is_empty() {
        return;
    }
    let read = |w: &World, &(i, j, at): &(usize, usize, SitDown)| {
        let salt = if at == SitDown::Official { 0x0FF1 } else { 0 };
        let id = w.people[i].player.id as u64;
        let seed = w.options.seed as u64 ^ (d.0 as u64) << 20 ^ (j as u64) << 40 ^ id ^ salt;
        let back = case::backing(w, i, j);
        let hc = w.programs[j].head_coach;
        let c = case::one_step(w, i, j, hc, Ear::Decider, back, SIT_DOWN_EXCHANGES, 1.0, seed);
        let room = super::ai_promise::may(w, i, j).then(|| crate::world::spot_room::room(w, i, j));
        (i, j, seed, c, room)
    };
    let world: &World = w;
    let paid = crate::world::recruiting::PaidScope::open(world);
    let made: Vec<_> = talks.par_iter().map(|t| read(world, t)).collect();
    drop(paid);
    for (i, j, seed, c, room) in made {
        case::case_mut(w, i, j).merge(&c);
        if let Some(room) = room {
            super::ai_promise::recruit_in(w, i, j, Ear::Decider, seed, room);
        }
    }
}

/// Each week, every staff's calls to the recruits it offered in the
/// classes it may call (the era's rules; yours are your own): a call's
/// points in one step by his position coach, said to him.
pub(crate) fn ai_calls(w: &mut World, d: Date) {
    if d.weekday() != AI_CALL_DAY {
        return;
    }
    // On Calm your position coaches call the kids you offered, as any
    // staff's do; the one who is close to deciding in a tight race is yours
    // (delegation step 3, `yours_to_call`).
    let yours = fc::visits_program(w);
    let calm = super::calm::on(w);
    let mine = yours.filter(|_| !calm);
    let sign_year = crate::world::recruiting::next_class(w);
    // An NCAA case's weeks without recruiting calls (infractions lane IF5).
    let banned = crate::world::infractions::case::no_calls(w, d);
    let world: &World = w;
    // Every school's paid line read once for the pass (`recruiting::PaidScope`).
    let paid = crate::world::recruiting::PaidScope::open(world);
    let made: Vec<(usize, Case)> = (0..w.people.len())
        .into_par_iter()
        .with_min_len(4096)
        .flat_map_iter(|i| {
            let p = &world.people[i];
            let out: Vec<(usize, Case)> = if p.stage != Stage::HighSchool
                || p.cal.signed.is_some()
                || p.class_of > sign_year + 1
                || p.class_of < sign_year
            {
                Vec::new()
            } else {
                let id = p.player.id as u64;
                let mut schools: Vec<usize> = p.cal.offers.clone();
                schools.extend(p.cal.early_offers.iter().map(|o| o.0));
                schools.sort_unstable();
                schools.dedup();
                schools
                    .into_iter()
                    .filter(|&j| Some(j) != mine && j < world.programs.len() && !banned[j])
                    .filter(|&j| Some(j) != yours || !urgent(world, i, j))
                    .filter(|&j| {
                        contact::call_rule(world.programs[j].division, &world.dates, d, p.class_of, true, &[]).is_ok()
                    })
                    .filter(|&j| {
                        key_uniform(world.options.seed as u64 ^ (d.0 as u64) << 20 ^ (j as u64) << 40 ^ 0xCA11, id)
                            < AI_CALL_WEEK
                    })
                    .map(|j| {
                        let caller = super::dialogue::caller(world, i, j);
                        let back = case::backing(world, i, j);
                        let seed = world.options.seed as u64 ^ (d.0 as u64) << 18 ^ (j as u64) << 42 ^ id ^ 0xCA12;
                        (i, case::one_step(world, i, j, caller, Ear::Himself, back, CALL_EXCHANGES, PHONE, seed))
                    })
                    .collect()
            };
            out
        })
        .collect();
    let told = yours.filter(|_| calm).map(|j| yours_to_call(world, j));
    drop(paid);
    for (i, c) in made {
        case::case_mut(w, i, c.prog as usize).merge(&c);
    }
    if let Some(list) = told {
        tell_to_call(w, d, list);
    }
}

/// The recruits you offered whose decision is near in a tight race
/// ([`urgent`]), with the day each decides unknown to you: your coaches have
/// called them all year and this call is yours. A commit who wavers has his
/// own warning (`ground::race`).
fn yours_to_call(w: &World, j: usize) -> Vec<(u32, String)> {
    let gone = |id: u32| w.folk.calm.told.iter().any(|x| x.0 == id && x.1.days_to(w.today) < FAMILY_GAP);
    w.front_office
        .college
        .board
        .iter()
        .filter(|t| t.offered.is_some() && t.pulled.is_none() && !gone(t.id))
        .filter_map(|t| Some((t.id, super::person(w, t.id)?)))
        .filter(|&(_, i)| {
            let p = &w.people[i];
            matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
                && p.cal.signed.is_none()
                && p.cal.commit.is_none()
                && calls_open(p.class_of, w.today)
                && urgent(w, i, j)
        })
        .map(|(id, i)| {
            let rival = fc::race_at(w, i).iter().find(|r| r.0 != j).map(|r| w.program_name(r.0).to_string());
            let against = rival.map(|n| format!(" It's between you and {n}.")).unwrap_or_default();
            (id, format!("{} is close to a decision.{against}", super::player_link(w, i)))
        })
        .collect()
}

fn tell_to_call(w: &mut World, d: Date, list: Vec<(u32, String)>) {
    if list.is_empty() {
        return;
    }
    w.folk.calm.told.retain(|x| x.1.days_to(d) < FAMILY_GAP);
    w.folk.calm.told.extend(list.iter().map(|x| (x.0, d)));
    let n = list.len();
    let subject = if n == 1 {
        "A recruit should hear from you".to_string()
    } else {
        format!("{n} recruits should hear from you")
    };
    let ids = list.iter().map(|x| x.0).collect();
    let mut body = vec!["Coach, your position coaches have made the weekly calls. These can't be theirs:".to_string()];
    body.extend(list.into_iter().map(|x| x.1));
    super::letters::memo(w, 0xC105D, &subject, body, Vec::new(), ids, 3);
}
