//! College careers an injury ends (recruiting gap 13, 2026-12-24).
//!
//! Before this a college player could lose a season to an injury, or three,
//! but never the rest of them: every injury ran its weeks and he was back.
//! In real life some never play again. The doctors won't clear a man after
//! his third concussion or a bad neck, and others get through the surgery
//! and decide they have had enough, far more often the men who weren't
//! playing: of the Division I players who had an ACL rebuilt in 2004-10, 95%
//! of starters, 88% of men in the rotation and 73% of men who rarely played
//! came back to a practice or a game (Daruwalla et al. 2014).
//!
//! Every Monday evening ([`monday`]) each game or practice injury of the
//! last week is weighed once: what it is, how long it keeps him out, the
//! concussions and big injuries behind him, whether the same part went
//! again, whether he plays and how much he loves the game ([`chance`]). A
//! man who draws the end isn't told that day. A head, neck or back is
//! settled in two to eight weeks, and he stays out until then; anything else
//! during his rehab, which is why most of these come in the winter and
//! spring. On the day ([`retire`]) he leaves football, and his place, his
//! NIL deals and the plans about him go with him.
//!
//! His place opens the next season, not this one, when the season has begun:
//! real under the House limit (a career-ending injury exempts a man "from the
//! roster year following the injury", the NCAA's House questions and
//! answers) and under the scholarship limits before it (Bylaw 15.5.1).
//!
//! The rolls are keyed by the man and the injury, so no other draw in the
//! world moves. Every size is proposed, not confirmed.

use crate::same::Same;
use std::collections::{BTreeMap, HashSet};

use super::data::Division;
use super::season::key_uniform;
use super::{Person, Stage, World, ncaa};
use crate::calendar::{Date, Event, Kind, Level, Loudness, Weekday};
use crate::game::sim::InjuryKind;
use crate::player::{DevelopmentEvent as Ev, PlayingTime};
use crate::rng::clamp;
use crate::training::seat::Healing;

/// Days a verdict waits for a man on the move (in the portal, signed
/// elsewhere, cut or declaring) before it lapses.
const WAITS: i32 = 200;
/// Seasons an ended career is kept for the words about him.
const KEEP: i32 = 2;

/// A man whose injury will end his career, and the day it does.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pending {
    pub id: u32,
    pub kind: InjuryKind,
    pub day: Date,
    /// The doctors won't clear him; else he decides to stop.
    pub doctors: bool,
    /// Concussions counting this one (0 for another injury).
    pub heads: u8,
    /// The same part went again.
    pub again: bool,
}

/// A college career an injury ended.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ended {
    pub id: u32,
    pub program: u16,
    pub date: Date,
    pub kind: InjuryKind,
    pub doctors: bool,
    pub heads: u8,
    pub again: bool,
}

/// The store (`SeatTraining::ends`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CareerEnds {
    /// Concussions each high school and college player has had.
    pub heads: BTreeMap<u32, u8>,
    pub pending: Vec<Pending>,
    /// Oldest first.
    pub ended: Vec<Ended>,
}

/// What the end of a career is weighed on.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub kind: InjuryKind,
    /// How long it keeps him out.
    pub weeks: f64,
    /// Concussions before this one.
    pub heads: u8,
    pub again: bool,
    /// Major injuries before this one.
    pub majors: u32,
    pub role: Option<PlayingTime>,
    /// His love of the game, 1-20.
    pub love: f64,
}

/// Whether the call is mostly the doctors': a head, a neck or a back.
fn medical(kind: InjuryKind) -> bool {
    matches!(kind, InjuryKind::Concussion | InjuryKind::Neck | InjuryKind::Back)
}

/// The chance this injury ends his career. The levels: a torn ACL 4% for a
/// starter and about 18% for a man who doesn't play (the study's 5% and 27%,
/// which count the seniors with no season left, whose careers don't end
/// here); an operation on a shoulder a little under it (85% of Division I
/// players came back from one, 91% of starters and 76% of men who rarely
/// played, Robins et al. 2017), and on a knee, foot, hip or broken bone much
/// the same; a concussion about 2.5% over everyone's history once men carry
/// one (2.9% of 1,832 concussed college athletes were medically
/// disqualified, CARE 2020, rising steeply with the ones before).
pub fn chance(c: &Case) -> f64 {
    use InjuryKind as K;
    let graft = clamp((c.weeks / 44.0).same_powf(1.5), 0.6, 4.0);
    // An injury that heals on its own, by how far into the bad end of its
    // range it is; or one the surgeon saw (`sim::school_severe`), by how
    // long it keeps him out against the typical one (a complication more).
    let or_surgery = |mild: f64, lo: f64, hi: f64, surgery: f64| {
        let heals = mild * clamp((c.weeks - lo) / (hi - lo), 0.0, 1.0);
        let cut = clamp((c.weeks - 9.0) / 6.0, 0.0, 1.0) * clamp((c.weeks / 22.0).same_powf(1.5), 0.6, 4.0);
        heals.max(surgery * cut)
    };
    let base = match c.kind {
        K::Concussion => [0.012, 0.03, 0.08, 0.2][c.heads.min(3) as usize] * clamp(c.weeks / 1.3, 0.5, 3.0),
        K::Acl => 0.09 * graft,
        K::Achilles => 0.12 * graft,
        K::Neck => or_surgery(0.14, 3.0, 10.0, 0.45),
        K::Back => or_surgery(0.09, 1.5, 4.0, 0.30),
        K::Hip => or_surgery(0.05, 2.0, 7.0, 0.08),
        K::Fracture => or_surgery(0.03, 4.0, 12.0, 0.07),
        K::Foot => or_surgery(0.045, 3.0, 9.5, 0.07),
        K::Shoulder => or_surgery(0.045, 3.0, 8.0, 0.075),
        K::Knee => or_surgery(0.03, 3.0, 6.0, 0.07),
        K::HighAnkleSprain | K::AnkleSprain => or_surgery(0.015, 4.0, 7.0, 0.05),
        K::Hamstring | K::Groin | K::Calf | K::Quad => or_surgery(0.0, 0.0, 1.0, 0.04),
        K::Hand => or_surgery(0.0, 0.0, 1.0, 0.03),
        K::Bruise | K::Ribs => 0.0,
    };
    let again = if c.again && c.kind != K::Concussion { 1.8 } else { 1.0 };
    let before = 1.5f64.same_powi(c.majors.min(3) as i32);
    let plays = match c.role {
        Some(PlayingTime::Starter) => 0.43,
        Some(PlayingTime::Rotation) => 0.85,
        Some(PlayingTime::Backup) => 1.4,
        _ => 2.2,
    };
    // What he wants weighs less where the doctors decide.
    let his = plays * (-0.06 * (c.love - 10.0)).same_exp();
    let his = if medical(c.kind) { his.same_powf(0.3) } else { his };
    clamp(base * again * before * his, 0.0, 0.9)
}

/// What he is on his team: a starter by this season's games so far, else what
/// he was in his last one. A man in his first year hasn't been anything yet.
fn role(w: &World, p: &Person) -> Option<PlayingTime> {
    let id = p.player.id;
    let now = w.college.as_ref().filter(|c| c.started && c.year == w.year).is_some_and(|c| {
        let games = c.snaps.get(&id).map_or(0, |s| s.1);
        c.starts.get(&id).is_some_and(|&n| n >= 2 && n * 2 >= games)
    });
    if now {
        Some(PlayingTime::Starter)
    } else if p.player.history.iter().any(|h| h.level.is_college()) {
        p.last_role
    } else {
        Some(PlayingTime::Backup)
    }
}

/// A man's injury as it is weighed.
pub fn case(w: &World, i: usize, h: &Healing) -> Case {
    let p = &w.people[i];
    Case {
        kind: h.kind,
        weeks: h.from.days_to(h.back).max(1) as f64 / 7.0,
        heads: w.training.ends.heads.get(&p.player.id).copied().unwrap_or(0),
        again: h.again,
        majors: p.player.history.iter().filter(|r| r.events.has(Ev::MajorInjury)).count() as u32,
        role: role(w, p),
        love: p.player.personality.love_of_game,
    }
}

/// What ended it: "a third concussion", "another torn ACL", "a neck injury".
fn what(kind: InjuryKind, heads: u8, again: bool) -> String {
    match (kind, heads) {
        (InjuryKind::Concussion, 2) => "a second concussion".into(),
        (InjuryKind::Concussion, 3) => "a third concussion".into(),
        (InjuryKind::Concussion, 4) => "a fourth concussion".into(),
        (InjuryKind::Concussion, 5..) => "one concussion too many".into(),
        _ if again => format!("another {}", kind.name()),
        _ => format!("{} {}", super::folk::a_an(kind.name()), kind.name()),
    }
}

impl Ended {
    /// Why he stopped, after his name: "the doctors won't clear him to play
    /// again after a neck injury".
    pub fn why(&self) -> String {
        let what = what(self.kind, self.heads, self.again);
        if self.doctors {
            format!("the doctors won't clear him to play again after {what}")
        } else {
            format!("he decided to stop playing after {what}")
        }
    }
}

/// The injury that ended his college career, if one did.
pub fn ended(w: &World, id: u32) -> Option<&Ended> {
    w.training.ends.ended.iter().rev().find(|e| e.id == id)
}

/// Monday evening: the last week's injuries are weighed, and the careers
/// whose day has come end.
pub(crate) fn monday(w: &mut World, d: Date) {
    if d.weekday() != Weekday::Mon {
        return;
    }
    // Once a year the concussions of men who have left the amateur game go.
    if d.month() == 7 && d.parts().2 <= 7 {
        let here: HashSet<u32> = w
            .people
            .iter()
            .filter(|p| !matches!(p.stage, Stage::Pro | Stage::CflPool | Stage::Done))
            .map(|p| p.player.id)
            .collect();
        w.training.ends.heads.retain(|id, _| here.contains(id));
        w.training.ends.ended.retain(|e| e.date.year() + KEEP >= d.year());
    }
    let new: Vec<(u32, Healing)> =
        w.training.healing.iter().filter(|(_, h)| h.from >= d.add(-7) && h.from < d).map(|(&id, &h)| (id, h)).collect();
    let seed = w.options.seed as u64 ^ 0x0E4D_CA4E;
    for (id, h) in new {
        let Some(i) = w.person_at(id) else { continue };
        let p = &w.people[i];
        if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::College) {
            continue;
        }
        let case = case(w, i, &h);
        let head = h.kind == InjuryKind::Concussion;
        let heads = w.training.ends.heads.get(&id).copied().unwrap_or(0);
        if head {
            w.training.ends.heads.insert(id, heads.saturating_add(1));
        }
        if p.stage != Stage::College || w.training.ends.pending.iter().any(|x| x.id == id) {
            continue;
        }
        let days = h.from.days_to(h.back).max(1);
        let key = seed ^ (h.from.0 as u64) << 20;
        if key_uniform(key, id as u64) >= chance(&case) {
            continue;
        }
        let (when, who) = (key_uniform(key ^ 0xDA, id as u64), key_uniform(key ^ 0xD0C, id as u64));
        let wait = if medical(h.kind) { 14.0 + 42.0 * when } else { (days as f64 * (0.4 + 0.5 * when)).max(21.0) };
        let day = h.from.add(wait as i32).max(d.add(1));
        let doctors = who < if medical(h.kind) { 0.85 } else { 0.35 };
        w.training.ends.pending.push(Pending {
            id,
            kind: h.kind,
            day,
            doctors,
            heads: if head { heads.saturating_add(1) } else { 0 },
            again: h.again,
        });
        stays_out(w, i, h.kind, day.add(14), d);
    }
    let due: Vec<Pending> = w.training.ends.pending.iter().filter(|x| x.day <= d).copied().collect();
    for x in due {
        if settle(w, &x, d) {
            w.training.ends.pending.retain(|y| y.id != x.id);
        }
    }
}

/// He doesn't play again before the verdict: his return moves past it. Your
/// trainers say so.
fn stays_out(w: &mut World, i: usize, kind: InjuryKind, until: Date, d: Date) {
    let id = w.people[i].player.id;
    if w.training.back_on(id, d).is_some_and(|b| b >= until) {
        return;
    }
    if let Some(h) = w.training.healing.get_mut(&id) {
        h.back = h.back.max(until);
    }
    if !w.people[i].college.is_some_and(|c| w.seat_program(c)) {
        w.training.note_other_hurt(id, until, kind);
        return;
    }
    match w.training.hurt.iter_mut().filter(|h| h.id == id).max_by_key(|h| h.until) {
        Some(h) => h.until = h.until.max(until),
        None => w.training.hurt.push(crate::training::seat::Hurt {
            id,
            kind: Some(kind),
            from: d,
            until,
            how: "not healing".into(),
        }),
    }
    let text = format!(
        "[[p:{id}|{}]]'s {} isn't clearing up. He stays out while the specialists look at it.",
        w.people[i].name,
        kind.name()
    );
    w.training.note(d, id, "trainers", text);
}

/// A verdict whose day has come. False while it waits for a man on the move.
fn settle(w: &mut World, x: &Pending, d: Date) -> bool {
    let Some(i) = w.person_at(x.id) else { return true };
    let p = &w.people[i];
    // Declared, a pro by now, or out of football already.
    let (Stage::College, Some(j)) = (p.stage, p.college) else { return true };
    if p.cal.portal.is_some() || p.cal.signed.is_some() || p.cut_here().is_some() || p.cal.declare_plan == Some(true) {
        return x.day.add(WAITS) < d;
    }
    // His last season is over: he was done anyway.
    if super::eligibility::out_of_eligibility(w, p) {
        return true;
    }
    retire(w, i, j, x, d);
    true
}

/// His scholarship, in a sentence, or nothing when he had none.
fn aid(w: &World, i: usize, j: usize) -> &'static str {
    let (p, prog, season) = (&w.people[i], &w.programs[j], w.dates.season);
    match ncaa::aid(prog, season) {
        ncaa::Aid::Academy => " He stays at the academy.",
        _ if p.walk_on || ncaa::no_aid_words(prog, season).is_some() => "",
        // A man out for good is no counter, so Division I schools keep
        // paying for his degree (the "medical scholarship").
        // The college sports law makes every school do it.
        _ if matches!(prog.division, Division::FBS | Division::FCS) || super::sports_act::in_force(w) => {
            " He keeps his scholarship and stays in school."
        }
        _ => " His scholarship runs through this school year.",
    }
}

/// His career ends today.
fn retire(w: &mut World, i: usize, j: usize, x: &Pending, d: Date) {
    let id = x.id;
    let e = Ended { id, program: j as u16, date: d, kind: x.kind, doctors: x.doctors, heads: x.heads, again: x.again };
    let aid = aid(w, i, j);
    let season = w.dates.season;
    // A season under way is on his record as far as he played it: the
    // season's own close (`college::finish`) no longer finds him.
    let playing = w.college.as_ref().is_some_and(|c| c.started && !c.finished && c.year == w.year);
    if playing {
        let snaps = w.college.as_ref().and_then(|c| c.snaps.get(&id)).map_or(0, |s| s.0);
        let on_engine = w.college.as_ref().is_some_and(|c| c.on_engine);
        let p = &mut w.people[i];
        if on_engine {
            p.last_snaps = snaps;
            p.college_snaps += snaps;
            if let Some(h) = p.player.history.last_mut().filter(|h| h.level.is_college()) {
                super::season::mark_real_injury(h, w.training.year_hurt.get_mut(&id));
            }
        }
        if let Some(c) = w.college.as_mut() {
            c.out.insert(id, "his career ended by injury");
        }
    }
    // His place opens next season once the roster is handed in.
    let sent = &w.programs[j].submitted;
    let whole = ncaa::whole_roster_limit(&w.programs[j], season);
    let held = sent.season == season
        && !sent.exempt.contains(&id)
        && super::counts::takes_a_place(&w.people[i], whole, season);
    if held {
        w.programs[j].submitted.held.push(id);
    }
    super::front_office::college::drop_deals(w, id);
    super::front_office::planned::forget(w, super::front_office::planned::Who::Player(id));
    w.programs[j].roster.retain(|&k| k != i);
    w.training.ends.ended.push(e);
    let why = e.why();
    let p = &mut w.people[i];
    p.cal.nil_deal = None;
    p.cal.nil_keep = None;
    p.nil_income = p.brand as f64;
    p.stage = Stage::Done;
    let age = p.row_age();
    p.note(format!("An injury ended his career at {age}: {why}.{aid}"));
    let (name, pos) = (p.name.clone(), p.player.position);
    let star = p.stars >= 4 || p.last_role == Some(PlayingTime::Starter);
    let school = w.programs[j].real_name.clone();
    if w.seat_program(j) {
        use super::yours::{Desk, From, Group, Letter, News, Weight};
        let letter = Letter {
            from: From::Office(Desk::Trainer),
            subject: format!("{name}'s career is over"),
            body: vec![
                format!("[[p:{id}|{name}]] is done with football: {why}.{aid}"),
                if held {
                    "His place on your roster opens next season.".to_string()
                } else {
                    "His place on your roster is open.".to_string()
                },
            ],
        };
        let n = News::new(w, format!("out:{id}"), Group::Lost, format!("[[p:{id}|{name}]]'s career is over"))
            .note(format!("{}.", crate::text::upper_first(&why)))
            .short(format!("[[p:{id}|{name}]] ({})", pos.name()))
            .rank(if star { 0 } else { 1 })
            .about(0, id)
            .weight(Weight::Letter)
            .letter(letter);
        super::yours::tell(w, n);
    } else if star {
        let text = format!("{name} ({pos}, {school}) is done with football: {why}.");
        let ev = Event::new(d, Level::College, Kind::News, Loudness::Small, text)
            .program(j)
            .person(id, &name)
            .school_link(j, &school);
        w.calendar.post(ev);
    }
}
