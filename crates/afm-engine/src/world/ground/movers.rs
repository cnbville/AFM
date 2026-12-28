//! Junior college and prep school coaches (national recruiting lane NR4,
//! `docs/design/national-recruiting.md`): the Kansas, Mississippi and
//! California junior colleges and the postgraduate prep schools hold kids
//! from every state, the late bloomers, the academic cases and the kid who
//! grew a year late. Their coaches need homes for their kids moving up
//! (`people::Agenda::MovingUp`), so they call.
//!
//! - **His movers** (`mover`): the kids the world's recruiting weighs this
//!   cycle, the same rule as its pool (`recruiting.rs`): a prep school
//!   year's kid not signed, or a junior college player not signed, not in
//!   the portal, with a season on his clock. Each is read against the
//!   senior class he signs beside (`rank_class`), as the world's recruiting
//!   puts him in that class's pool.
//! - **Who knows him** (`pipeline_points`): a junior college coach's day
//!   one with a program is his kids on its roster now, more for the ones
//!   who play there (a staff that took his kids and plays them). A prep
//!   school's coach starts from your staff's own contacts: the world keeps
//!   no record of which prep school a player went through.
//! - **His calls** (`day`, `call`): from 1 September to 30 April, on his
//!   own weekday and at most once a month (`leads::LIST_EVERY`, the list
//!   your man got on a visit counts), a coach Known or better with your
//!   staff who holds no grudge calls with the movers worth your level you
//!   don't have, read two ways as every teller (lane DL1). Wherever he is:
//!   no distance, area or footprint. A staff he trusts with his kids
//!   (Trusted or better, or one that plays a kid of his now) hears first,
//!   from the first of September, and hears about his raw kids too; a Known
//!   staff hears `FIRST_DAYS` later and only about the kids whose film
//!   already sells them (`shares_raw`). Trusted, he tells the truth and
//!   sends the tape before you ask (GR19).
//! - **His list on your visit** (`leads::on_look`): your man watching or
//!   calling about a mover gets his coach's list, as a high school coach's
//!   (`leads::coach_list`).
//! - The men of your tree who coach at a junior college call too, about
//!   their program's movers (lane NR3 left them here).
//!
//! Your seat's calls; the AI's staffs hear of a mover from the junior
//! college coaches whose players they have (`ground::channels`, NR15), and
//! weigh his coach through his visibility (`recruiting::recruit_visibility`).
//! The sizes are the build's picks (proposed, not confirmed).

use super::leads::{self, How, Lead, Said};
use super::people::{self, Holder, Who};
use super::projection;
use super::standing::{self, Level};
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::folk::voice::{Facts, Pen};
use crate::world::scouting::{Kind, SeatLook, readers};
use crate::world::{Person, Stage, World};

/// The kids one call names at most (proposed, not confirmed): his best for
/// your level, not his whole list.
pub const NAMES: usize = 3;
/// How much later a Known staff hears than the staffs he trusts with his
/// kids (proposed, not confirmed).
pub const FIRST_DAYS: i32 = 21;
/// A junior college coach's day one with a program, per kid of his on its
/// roster now, and per kid of his who plays there (as chances, like a high
/// school's pipeline parts; proposed, not confirmed).
pub const ON_ROSTER: f64 = 0.25;
pub const PLAYS: f64 = 0.45;
/// Day one stops short of Home: Home takes years and a kid who did well
/// with you (GR28).
pub const DAY_ONE_TOP: f32 = 74.0;

/// Every part of the bank his call reads (`ground.txt`).
pub const PARTS: &[&str] = &["ground.moving.juco", "ground.moving.prep", "ground.moving.first"];

/// A kid moving up this cycle: what the world's recruiting weighs in its
/// pool (`recruiting.rs`, the junior college and prep candidates).
pub(crate) fn mover(w: &World, p: &Person) -> bool {
    if p.cal.signed.is_some() {
        return false;
    }
    match p.stage {
        Stage::PrepSchool => true,
        Stage::College => {
            p.cal.portal.is_none()
                && crate::world::eligibility::juco_player(p, &w.programs)
                && p.college_seasons + p.cal.count_pending as u32 >= 1
        }
        _ => false,
    }
}

/// The class a kid is read against: his own in high school; a mover the
/// senior class he signs beside (the world's recruiting pool puts him
/// there).
pub(crate) fn rank_class(w: &World, p: &Person) -> i32 {
    match p.stage {
        Stage::HighSchool => p.class_of,
        _ => w.dates.season + 1,
    }
}

/// A mover's year in words: "post-grad" at a prep school, "freshman" or
/// "sophomore" at a junior college; None for anyone else.
pub(crate) fn year_words(w: &World, p: &Person) -> Option<&'static str> {
    match p.stage {
        Stage::PrepSchool => Some("post-grad"),
        Stage::College if p.college.and_then(|c| w.programs.get(c)).is_some_and(|c| c.division == Division::JUCO) => {
            Some(if super::super::eligibility::years_done(w, p) + p.cal.count_pending as u32 >= 2 {
                "sophomore"
            } else {
                "freshman"
            })
        }
        _ => None,
    }
}

/// The coach a mover answers to now: his prep school's, or his junior
/// college's head coach.
pub(crate) fn coach_of(w: &World, i: usize) -> Option<Who> {
    let p = w.people.get(i)?;
    match p.stage {
        Stage::PrepSchool => people::prep_of(w, i),
        Stage::College => {
            let c = p.college?;
            let prog = w.programs.get(c).filter(|x| x.division == Division::JUCO)?;
            prog.head_coach.map(|h| Who::Coach(h as u32))
        }
        _ => None,
    }
}

/// A coach's movers now (people indexes): his junior college's, or his
/// prep school's.
pub(crate) fn kids_of(w: &World, who: Who) -> Vec<usize> {
    match who {
        Who::Coach(c) => {
            let Some((j, _)) = people::juco_of(w, c as usize) else { return Vec::new() };
            w.programs[j]
                .roster
                .iter()
                .copied()
                .filter(|&i| w.people.get(i).is_some_and(|q| q.college == Some(j) && mover(w, q)))
                .collect()
        }
        Who::Prep(_) => (0..w.people.len())
            .filter(|&i| w.people[i].stage == Stage::PrepSchool && w.people[i].cal.signed.is_none())
            .filter(|&i| people::prep_of(w, i) == Some(who))
            .collect(),
        _ => Vec::new(),
    }
}

/// A junior college's kids on a program's roster now, and of them the ones
/// who play there (a starter or in the rotation in his latest season with
/// it).
pub fn pipeline(w: &World, prog: usize, j: usize) -> (u32, u32) {
    let (mut on, mut plays) = (0, 0);
    let Some(pr) = w.programs.get(prog) else { return (0, 0) };
    for &i in &pr.roster {
        let Some(q) = w.people.get(i) else { continue };
        if q.stage != Stage::College || q.college != Some(prog) || !q.path.contains(&j) {
            continue;
        }
        on += 1;
        let here = q.college_staff.last().is_some_and(|s| s.1 == prog);
        if here && matches!(q.last_role, Some(PlayingTime::Starter | PlayingTime::Rotation)) {
            plays += 1;
        }
    }
    (on, plays)
}

/// A junior college coach's day one with a program, 0-100: its staff took
/// his kids, and plays them (`pipeline`).
pub(crate) fn pipeline_points(w: &World, prog: usize, j: usize) -> f32 {
    let (on, plays) = pipeline(w, prog, j);
    if on == 0 {
        return 0.0;
    }
    let miss = (1.0 - PLAYS).same_powi(plays as i32) * (1.0 - ON_ROSTER).same_powi((on - plays) as i32);
    ((100.0 * (1.0 - miss)) as f32).min(DAY_ONE_TOP)
}

/// Whether he trusts your staff with his raw kids, and calls you first:
/// Trusted or better, or a kid of his plays for you now.
pub(crate) fn shares_raw(w: &World, prog: usize, who: Who, lv: Level) -> bool {
    if lv >= Level::Trusted {
        return true;
    }
    match who {
        Who::Coach(c) => people::juco_of(w, c as usize).is_some_and(|(j, _)| pipeline(w, prog, j).1 > 0),
        _ => false,
    }
}

/// The first of September his calls open on, for a day in his window; None
/// outside it (May to August: his movers have signed or gone home).
fn opened(d: Date) -> Option<Date> {
    let (y, m, _) = d.parts();
    if m >= 9 {
        Some(Date::ymd(y, 9, 1))
    } else if m <= 4 {
        Some(Date::ymd(y - 1, 9, 1))
    } else {
        None
    }
}

/// The men who call about movers: every junior college's head coach, every
/// prep school's, and the men of your tree on a junior college staff.
fn tellers(w: &World, you: usize) -> Vec<Who> {
    let mut v: Vec<Who> = w
        .programs
        .iter()
        .filter(|p| p.division == Division::JUCO)
        .filter_map(|p| p.head_coach.map(|c| Who::Coach(c as u32)))
        .collect();
    v.extend((0..people::PREPS.len()).map(|k| Who::Prep(k as u16)));
    let yh = Holder::Coach(you as u32);
    for m in &w.ground.memories {
        if m.holder == yh
            && (m.roots.tree || m.roots.old_player)
            && let Who::Coach(c) = m.who
            && people::juco_of(w, c as usize).is_some()
        {
            v.push(m.who);
        }
    }
    v.sort();
    v.dedup();
    v
}

/// Each day for your seat, in the window: every junior college and prep
/// coach whose day it is calls if he has someone for you.
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(prog) = leads::seat(w) else { return };
    let Some(you) = w.career.as_ref().map(|c| c.coach) else { return };
    let today = d.weekday() as usize;
    if today >= 5 || opened(d).is_none() {
        return;
    }
    for who in tellers(w, you) {
        if super::tree::his_day(w, who) == today {
            call(w, prog, you, who, d);
        }
    }
}

/// A junior college or prep coach's call, when he has movers worth your
/// level you don't have: the leads, his tape for a Trusted staff, and one
/// call to your desk naming them. False when he doesn't call.
pub(crate) fn call(w: &mut World, prog: usize, you: usize, who: Who, d: Date) -> bool {
    let Some(open) = opened(d) else { return false };
    if w.ground
        .lists
        .binary_search_by(|x| x.0.cmp(&who))
        .is_ok_and(|k| w.ground.lists[k].1.days_to(d) < leads::LIST_EVERY)
    {
        return false;
    }
    let lv = standing::level(w, prog, who);
    if lv < Level::Known || w.ground.about(who).iter().any(|m| m.holding(d).is_some()) {
        return false;
    }
    let first = shares_raw(w, prog, who, lv);
    if !first && open.days_to(d) < FIRST_DAYS {
        return false;
    }
    let kids = fresh(w, prog, who, d);
    if kids.is_empty() {
        return false;
    }
    let salt = super::key(&[0x30E4, projection::teller_key(Some(who), 0), w.dates.season as u64]);
    let picked = pick(w, prog, who, &kids, first, salt);
    if picked.is_empty() {
        return false;
    }
    match w.ground.lists.binary_search_by(|x| x.0.cmp(&who)) {
        Ok(k) => w.ground.lists[k].1 = d,
        Err(k) => w.ground.lists.insert(k, (who, d)),
    }
    let trusted = lv >= Level::Trusted;
    // While Ground is locked your coordinator takes the call (lane SS3).
    let (man, locked) = standing::taker(w, prog, you, d);
    let mut opening = if locked { None } else { Some(opener(w, who, first, d)) };
    let mut named: Vec<(u32, String)> = Vec::new();
    for (i, s) in picked {
        let id = w.people[i].player.id;
        let nums = leads::numbers(w, prog, who, i, salt);
        let said = leads::list_words(w, i, &s, nums, trusted, who, salt);
        told(w, lead(id, d, How::Moving, who, man, lv, said.clone(), nums, &s));
        if trusted || locked {
            tape(w, id, trusted.then_some(readers::COACH + man as u32), i, d);
        }
        // His first words go with the first kid's row.
        let words = match opening.take() {
            Some(o) if !o.is_empty() => format!("{o} {said}"),
            _ => said,
        };
        named.push((id, words));
    }
    let why = to_you(w, prog, who, first);
    if locked {
        let ids: Vec<u32> = named.iter().map(|k| k.0).collect();
        let what = standing::called_words(w, who);
        standing::took(w, prog, d, what, why.last().map(String::as_str), &ids, " and I've asked for the tape");
        return true;
    }
    standing::post_calls(w, who, d, &named, &why);
    true
}

/// His movers you have no open lead on and no end has closed.
fn fresh(w: &World, prog: usize, who: Who, d: Date) -> Vec<usize> {
    kids_of(w, who)
        .into_iter()
        .filter(|&i| {
            let q = &w.people[i];
            leads::lead(w, q.player.id).is_none_or(|l| !l.live()) && leads::end_of(w, prog, q, d).is_none()
        })
        .collect()
}

/// His claims on his movers, the best first and a projection first among
/// equals, at most `NAMES`; a raw kid only for a staff he trusts with one.
fn pick(w: &mut World, prog: usize, who: Who, kids: &[usize], raw_ok: bool, salt: u64) -> Vec<(usize, Said)> {
    let mut picked: Vec<(usize, Said)> = Vec::new();
    for &i in kids {
        if let Some(s) = leads::claim(w, prog, who, i, salt)
            && (raw_ok || !s.raw)
        {
            picked.push((i, s));
        }
    }
    picked.sort_by_key(|x| (std::cmp::Reverse(x.1.claim), !x.1.projected));
    picked.truncate(NAMES);
    picked
}

#[allow(clippy::too_many_arguments)]
fn lead(
    id: u32,
    d: Date,
    how: How,
    who: Who,
    man: usize,
    lv: Level,
    said: String,
    nums: (f32, f32, leads::Clock),
    s: &Said,
) -> Lead {
    Lead {
        kid: id,
        since: d,
        how,
        from: Some(who),
        tipper: None,
        man: Some(man as u32),
        level: lv as u8,
        said,
        height: Some(nums.0),
        forty: Some(nums.1),
        clock: Some(nums.2),
        claim: Some(s.claim),
        projected: s.projected,
        news: Vec::new(),
        word: None,
        dropped: false,
        closed: None,
        again: None,
    }
}

/// Keeps his word as the kid's lead: a lead that ended (he went the long
/// way after you had him in high school, or you dropped him) gives way to
/// this one, so the man who told you now is the one who told you.
pub(crate) fn told(w: &mut World, l: Lead) {
    if let Ok(k) = w.ground.leads.binary_search_by_key(&l.kid, |x| x.kid)
        && !w.ground.leads[k].live()
    {
        w.ground.leads.remove(k);
    }
    leads::add(w, l);
}

/// A Trusted man's tape before you ask: his college film for a junior
/// college kid, his school's for a prep kid (GR19), and the truth as a read
/// of his character by the man who heard it (`reader`); none for a man who
/// doesn't trust you yet, whose tape your coordinator asked for.
pub(crate) fn tape(w: &mut World, id: u32, reader: Option<u32>, i: usize, d: Date) {
    let film = if w.people[i].stage == Stage::College { Kind::CollegeFilm } else { Kind::HsFilm };
    if let Some(who) = reader {
        let v = w.scouting.dept.looks.entry(id).or_default();
        if !v.iter().any(|l| l.kind == Kind::Call && l.date == d) {
            v.push(SeatLook { who, kind: Kind::Call, date: d });
        }
    }
    if !w.scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == film) {
        w.scouting.dept.asks.push((id, film, d));
    }
}

/// His first words, in his own voice: a staff he trusts with his kids
/// hears it's the first call he made.
fn opener(w: &mut World, who: Who, first: bool, d: Date) -> String {
    let key = if first {
        "ground.moving.first"
    } else if matches!(who, Who::Prep(_)) {
        "ground.moving.prep"
    } else {
        "ground.moving.juco"
    };
    let f = Facts::new().with("you", crate::world::folk::scene::your_last(w));
    let spk = projection::speaker(w, Some(who), 0x30E5);
    let mut pen = Pen::take(w, super::key(&[0x30E6, projection::teller_key(Some(who), 0), d.0 as u64]));
    let line = pen.part(key, &spk, &f).unwrap_or_else(|| "Coach, I've got kids who need homes.".to_string());
    pen.put(w);
    format!("\"{line}\"")
}

/// Who he is and what he is to your staff: the call's why.
fn to_you(w: &World, prog: usize, who: Who, first: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(crate::text::upper_first(&people::role(w, who)));
    let place = match who {
        Who::Coach(c) => people::juco_of(w, c as usize).and_then(|(j, _)| {
            let p = w.programs.get(j)?;
            Some(format!("{}, {}", p.city, w.states.get(p.state).map_or("", |s| s.code.as_str())))
        }),
        Who::Prep(k) => people::PREPS.get(k as usize).map(|p| format!("{}, {}", p.1, p.2)),
        _ => None,
    };
    if let Some(p) = place {
        v.push(format!("His kids come from all over; he's in {p}"));
    }
    if let Who::Coach(c) = who
        && let Some((j, _)) = people::juco_of(w, c as usize)
    {
        let (on, plays) = pipeline(w, prog, j);
        if on > 0 {
            let kids = if on == 1 { "One of his kids is".to_string() } else { format!("{on} of his kids are") };
            let play = match plays {
                0 => String::new(),
                1 if on == 1 => ", and he plays".into(),
                1 => ", and one plays".into(),
                n => format!(", and {n} play"),
            };
            v.push(format!("{kids} on your roster{play}"));
        }
    }
    v.push(
        if first {
            "He calls the staffs he trusts with his kids first"
        } else {
            "You hear after the staffs he trusts with his kids"
        }
        .to_string(),
    );
    v
}

/// His list when your man watches or calls about one of his movers (GR19,
/// as a high school coach's): `leads::list_of` on his movers, his raw kids
/// only for a staff he trusts with them.
pub(crate) fn list(w: &mut World, prog: usize, man: Option<u32>, coach: Who, d: Date) {
    let kids = kids_of(w, coach);
    let lv = standing::level(w, prog, coach);
    let raw_ok = shares_raw(w, prog, coach, lv);
    let salt = super::key(&[0x30E7, d.0 as u64, projection::teller_key(Some(coach), 0)]);
    leads::list_of(w, prog, man, coach, kids, raw_ok, How::List, salt, d);
}
