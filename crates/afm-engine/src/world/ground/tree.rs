//! Your coaching tree, nationally (national recruiting lane NR3,
//! `docs/design/national-recruiting.md`): your old players and the men who
//! learned the job under you coach high school all over the country, and
//! they call their old coach first.
//!
//! - A tree man is a man your own memory marks as your tree or your old
//!   player (`Roots::tree`, `Roots::old_player`): stored when a job starts
//!   (lane G7, `standing::tree`), when a man leaves your staff on good terms
//!   (lane G10, `staff::carousel`), and on the first of each month for every
//!   player you coached who became a coach, a trainer or a 7v7 man since
//!   (`standing::tree`, fresh). A long career builds a national web.
//! - Your tree holds at Known: time alone doesn't take a tie of his below
//!   it (`standing::tree_floor`); a grudge he holds or your broken word
//!   still does.
//! - Each week, on his own weekday, a tree man who coaches high school (any
//!   role) and stands Known or better with your staff, holding no grudge,
//!   calls you with the kids at his school who are worth your level and
//!   aren't on your leads: his real list read two ways (lane DL1), so a raw
//!   kid comes with his projection and its true reasons. Trusted, he tells
//!   you the truth about each kid and sends his tape before you ask (GR19).
//!   One call a month at most: his list your man got on a visit counts
//!   (`Ground.lists`). Wherever he coaches: no distance, area or footprint.
//! - His word settles on the kid's road like any teller's (lane DL1,
//!   `projection::settle`).
//!
//! Junior college coaches in your tree are lane NR4's, and trainers and 7v7
//! men lane NR6's: they don't call here. The sizes are the build's picks
//! (proposed, not confirmed).

use super::leads::{self, How, Lead, Said};
use super::people::{self, Holder, Who};
use super::projection;
use super::standing::{self, Level};
use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::folk::claims::words::spot;
use crate::world::folk::voice::{Facts, Pen, Speaker};
use crate::world::former::Former;
use crate::world::scouting::{Kind, SeatLook, readers};

/// The kids one call names at most (proposed, not confirmed): a man calls
/// his old coach about the few he believes in, not his whole list.
pub const NAMES: usize = 3;

/// Each day for your seat: every tree man whose day it is calls if he has
/// someone for you.
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(prog) = leads::seat(w) else { return };
    let Some(you) = w.career.as_ref().map(|c| c.coach) else { return };
    let today = d.weekday() as usize;
    if today >= 5 {
        return;
    }
    for (who, h) in men(w, you) {
        if his_day(w, who) == today {
            call(w, prog, you, who, h, d);
        }
    }
}

/// The tree men who coach high school now, with their schools: your own
/// memories marked as your tree or your old players.
pub(crate) fn men(w: &World, you: usize) -> Vec<(Who, usize)> {
    let yh = Holder::Coach(you as u32);
    w.ground
        .memories
        .iter()
        .filter(|m| m.holder == yh && (m.roots.tree || m.roots.old_player))
        .filter_map(|m| match m.who {
            Who::Coach(c) => people::coach_school(w, c as usize).map(|(h, _)| (m.who, h)),
            _ => None,
        })
        .collect()
}

/// His day to call, Monday (0) to Friday (4): his own, the same every week.
pub(crate) fn his_day(w: &World, who: Who) -> usize {
    ((people::u(w, who, 0x7EE1) * 5.0) as usize).min(4)
}

/// A tree man's call at school `h`, when he has kids worth your level you
/// don't have: the leads, his tape for a Trusted man, and one call to your
/// desk naming them. False when he doesn't call.
pub(crate) fn call(w: &mut World, prog: usize, you: usize, who: Who, h: usize, d: Date) -> bool {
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
    let season = w.dates.season;
    let kids: Vec<usize> = leads::classes(w).kids.get(&h).cloned().unwrap_or_default();
    let wr: &World = w;
    let kids: Vec<usize> = kids
        .into_iter()
        .filter(|&i| {
            wr.people.get(i).is_some_and(|q| {
                q.hs == h
                    && super::news::recruit(q, season)
                    && leads::lead(wr, q.player.id).is_none()
                    && leads::end_of(wr, prog, q, d).is_none()
            })
        })
        .collect();
    if kids.is_empty() {
        return false;
    }
    // His reads of a kid hold through a season: a man who checks his
    // kids each week doesn't roll them again each week.
    let salt = super::key(&[0x7EE2, projection::teller_key(Some(who), 0), season as u64]);
    let mut picked: Vec<(usize, Said)> = Vec::new();
    for i in kids {
        if let Some(s) = leads::claim(w, prog, who, i, salt) {
            picked.push((i, s));
        }
    }
    if picked.is_empty() {
        return false;
    }
    picked.sort_by_key(|x| (std::cmp::Reverse(x.1.claim), !x.1.projected));
    picked.truncate(NAMES);
    match w.ground.lists.binary_search_by(|x| x.0.cmp(&who)) {
        Ok(k) => w.ground.lists[k].1 = d,
        Err(k) => w.ground.lists.insert(k, (who, d)),
    }
    let trusted = lv >= Level::Trusted;
    // While Ground is locked your coordinator takes the call (lane SS3).
    let (man, locked) = standing::taker(w, prog, you, d);
    let mut opening = if locked { None } else { Some(opener(w, you, who, d)) };
    let mut named: Vec<(u32, String)> = Vec::new();
    for (i, s) in picked {
        let id = w.people[i].player.id;
        let nums = leads::numbers(w, prog, who, i, salt);
        let said = leads::list_words(w, i, &s, nums, trusted, who, salt);
        leads::add(
            w,
            Lead {
                kid: id,
                since: d,
                how: How::Tree,
                from: Some(who),
                tipper: None,
                man: Some(man as u32),
                level: lv as u8,
                said: said.clone(),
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
            },
        );
        if trusted {
            // The truth is a read of his character, and his tape comes
            // before you ask (as his own coach's list, GR19).
            let v = w.scouting.dept.looks.entry(id).or_default();
            if !v.iter().any(|l| l.kind == Kind::Call && l.date == d) {
                v.push(SeatLook { who: readers::COACH + man as u32, kind: Kind::Call, date: d });
            }
        }
        // A Trusted man sends the tape himself; your coordinator asks for it.
        if (trusted || locked) && !w.scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == Kind::HsFilm) {
            w.scouting.dept.asks.push((id, Kind::HsFilm, d));
        }
        // His first words go with the first kid's row.
        let words = match opening.take() {
            Some(o) if !o.is_empty() => format!("{o} {said}"),
            _ => said,
        };
        named.push((id, words));
    }
    let why = to_you(w, you, who, h);
    if locked {
        let ids: Vec<u32> = named.iter().map(|k| k.0).collect();
        let what = standing::called_words(w, who);
        standing::took(w, prog, d, what, why.first().map(String::as_str), &ids, " and I've asked for the tape");
        return true;
    }
    standing::post_calls(w, who, d, &named, &why);
    true
}

/// His first words, in his own voice: an old player's, or a man who
/// learned the job under you (or taught it to you).
fn opener(w: &mut World, you: usize, who: Who, d: Date) -> String {
    let Who::Coach(c) = who else { return String::new() };
    let player = w.ground.get(who, Holder::Coach(you as u32)).is_some_and(|m| m.roots.old_player);
    let key = if player { "ground.tree.player" } else { "ground.tree.coach" };
    let f = Facts::new().with("you", crate::world::folk::scene::your_last(w));
    let spk = Speaker::coach(w, c as usize);
    let mut pen = Pen::take(w, super::key(&[0x7EE3, c as u64, d.0 as u64]));
    let line = pen.part(key, &spk, &f).unwrap_or_else(|| "Coach, you're my first call.".to_string());
    pen.put(w);
    format!("\"{line}\"")
}

/// Who he is to you and where he coaches now: the call's why.
fn to_you(w: &World, you: usize, who: Who, h: usize) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let Who::Coach(c) = who else { return v };
    let c = c as usize;
    let m = w.ground.get(who, Holder::Coach(you as u32));
    if m.is_some_and(|m| m.roots.old_player) {
        let f = w.formers.list.iter().find(|f| f.coach == Some(c as u32) && f.coached_by.contains(&(you as u32)));
        v.push(f.map_or_else(|| "He played for you".to_string(), |f| format!("He played {}", played(w, you, f))));
    }
    if w.coaches.get(c).is_some_and(|x| x.mentor == Some(you)) {
        v.push("He learned the job under you".into());
    } else if w.coaches.get(you).is_some_and(|x| x.mentor == Some(c)) {
        v.push("You learned the job under him".into());
    } else if v.is_empty() {
        v.push("He coached on your staff".into());
    }
    if let Some(s) = w.high_schools.get(h) {
        let st = w.states.get(s.state).map_or("", |x| x.code.as_str());
        let role = crate::text::upper_first(&people::role(w, who));
        v.push(format!("{role} now, in {}, {st}", s.town));
    }
    v
}

/// "linebacker for you at Ohio State, 2026-2029": the spot a former player
/// of yours played and the seasons he played where you coached him (his
/// last college when your stints don't say).
pub(crate) fn played(w: &World, you: usize, f: &Former) -> String {
    let pos = spot(f.played.pos);
    let mut stints: Vec<(usize, i32, i32)> = Vec::new();
    if let Some(co) = w.coaches.get(you) {
        for s in &co.history {
            if let Employer::College(p) = s.employer {
                stints.push((p, s.from, s.to));
            }
        }
        if let Some(j) = co.job
            && let Employer::College(p) = j.employer
        {
            stints.push((p, j.first_season(), w.dates.season));
        }
    }
    for &(p, a, b) in &f.colleges {
        for &(q, x, y) in &stints {
            let (from, to) = ((a as i32).max(x), (b as i32).min(y));
            if q == p as usize && from <= to {
                let years = if from == to { from.to_string() } else { format!("{from}-{to}") };
                return format!("{pos} for you at {}, {years}", w.program_name(p as usize));
            }
        }
    }
    match f.played.college {
        Some(p) if p < w.programs.len() => format!("{pos} for you at {}", w.program_name(p)),
        _ => format!("{pos} for you"),
    }
}
