//! What a staff does with a recruit's or a transfer's injuries and trouble
//! (recruiting gap 5, 2026-12-22).
//!
//! Before this an AI staff's board, its hold on its own commitments, its
//! early offers and its NIL bids read film, projection, stars, fit and
//! grades only: a boy who tore his knee in October kept every offer and his
//! place, and a transfer with a torn knee kept his price. Now each of them
//! reads one number, the staff's worry about him:
//!
//! * [`record`]: what is on his record, the injuries that really happened
//!   (his season rows and this year's log) and the trouble in his story.
//!   Never a hidden rating: a staff knows his torn knee, not how prone his
//!   body is, and his arrest, not his character.
//! * [`worry`]: how much of it this staff has heard, and how much it minds.
//!   A big injury or an arrest of a rated recruit is news; a fight at
//!   school or a high ankle sprain is heard from people around him, so a
//!   staff with an offer out, or one his high school coach trusts, knows
//!   more. How much it minds differs by staff ([`Stance`]).
//! * What it does with it: the worry comes off his place on the board in
//!   spreads of film; past [`cools`] a commitment loses the staff's hold
//!   and keeps its place only while the class has room; past [`out`] the
//!   offer is pulled, and past [`breaks`] the commitment is ended
//!   ([`monday`]); and every bid is read through [`price`].
//!
//! Nothing here is stored or drawn from the world's random stream: a staff's
//! read of a man is keyed, so it is the same on every board and every
//! Monday, and it eases as he heals and as trouble gets old. Real cases the
//! sizes were set by are in `docs/reference/how-it-works/recruiting.md`,
//! "Injuries and trouble on a staff's board". Every size here is proposed,
//! not confirmed.

use crate::same::Same;
use rayon::prelude::*;

use super::data::Division;
use super::season::{key_normal, key_uniform};
use super::{CommitTiming, Person, Stage, World, front_office as fo, recruiting as rec};
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::game::sim::InjuryKind;
use crate::player::DevelopmentEvent as Ev;
use crate::rng::clamp;

/// The worry at which a typical staff pulls an open offer to a three-star,
/// in spreads of its film reads. A first torn ACL (0.6) gets there with
/// about one staff in eight, a second (1.6) with about half, an arrest
/// (1.15) with about four in ten: Tranquill kept eight of nine offers after
/// his first, Roberson lost an open one after his second.
const PULL_LINE: f64 = 1.45;
/// Its word to a commitment holds this much further: Northwestern would
/// have honored one made before the injury, Florida and South Florida did.
const COMMIT_LINE: f64 = 1.8;
/// How far one staff's read of one man sits from another's (log scale):
/// the head coach's own lean, and the room's read of this man.
const LEAN: f64 = 0.4;
const READ: f64 = 0.6;
/// What a spread of worry takes off a bid (log scale): a typical staff
/// bids about 20% less for a man with a fresh torn knee.
const PRICE: f64 = 0.35;
/// The most of a bid that games he will miss in the money's first season
/// take off it.
const MISSED: f64 = 0.7;
/// How his story words a matter, before his age and what it was
/// (`folk::offfield::happens`).
const TROUBLE: &str = "Off-field trouble at ";
/// Trouble's weight a year later.
const FADE: f64 = 0.55;

/// One thing on a man's record.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    /// What it weighs with a typical staff, in spreads of film.
    weight: f64,
    /// How likely a staff that isn't in touch with his people has heard,
    /// and one that is.
    heard: (f64, f64),
    /// His own key for who heard it.
    key: u64,
}

/// What a man was last hurt by or in trouble for, for the words.
#[derive(Clone, Debug, PartialEq)]
enum Why {
    Hurt(&'static str),
    Trouble(String),
}

/// A man's record as staffs could know it ([`record`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Record {
    hurts: Vec<Mark>,
    /// Two major injuries or more.
    again: bool,
    trouble: Vec<Mark>,
    /// The share of the season he would arrive for that he is still out.
    missed: f64,
    why: Why,
}

/// How a program's staff takes risk ([`stance`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stance {
    /// Times a typical staff's worry, over injuries and over trouble.
    pub(crate) hurt: f64,
    pub(crate) trouble: f64,
    key: u64,
}

/// What a major injury weighs in its first year.
fn major_weight(kind: Option<InjuryKind>) -> f64 {
    match kind {
        Some(InjuryKind::Achilles | InjuryKind::Neck) => 0.9,
        Some(InjuryKind::Acl | InjuryKind::Back) => 0.6,
        _ => 0.4,
    }
}

/// What trouble weighs when it is fresh, and who hears of it outside his
/// circle: an arrest makes the news the more he is followed, a matter
/// inside his school or team doesn't. Failing grades weigh in the board's
/// academic read already.
fn trouble_weight(kind: &str, stars: u8, college: bool) -> (f64, (f64, f64)) {
    let news = if college { 0.95 } else { 0.35 + 0.15 * stars.saturating_sub(1) as f64 };
    let inside = if college { 0.6 } else { 0.15 };
    match kind {
        "an arrest" => (1.15, (news, 0.9)),
        "an arrest after a fight" => (1.3, (news, 0.95)),
        "a theft case" => (1.1, (news, 0.95)),
        "a gambling case" => (1.0, (news, 0.95)),
        "a DUI" => (0.8, (news, 0.95)),
        "a marijuana or drug case" => (0.7, (news, 0.95)),
        "academic misconduct" => (0.6, (inside, 0.9)),
        "a fight at school" => (0.5, (inside, 0.7)),
        "a failed drug test" => (0.5, (inside, 0.9)),
        "an NCAA benefits case" => (0.4, (news, 0.95)),
        "a team rules violation" => (0.3, (inside, 0.7)),
        _ => (0.0, (0.0, 0.0)),
    }
}

/// The first of September of the first season he would play for a school
/// that lands him now.
fn arrives(p: &Person, today: Date) -> Date {
    let next = today.year() + (today.month() >= 9) as i32;
    let year = if p.stage == Stage::College { next } else { p.class_of.max(next) };
    Date::ymd(year, 9, 1)
}

/// A man's injuries and trouble on record; None for a clean one, which is
/// most of a class.
pub(crate) fn record(w: &World, p: &Person) -> Option<Record> {
    let rows = &p.player.history;
    let year = w.training.year_hurt.get(&p.player.id).filter(|y| y.class() >= 2);
    if year.is_none()
        && !rows.iter().any(|h| {
            h.events.has(Ev::MajorInjury)
                || h.events.has(Ev::ModerateInjury)
                || h.events.has(Ev::Suspended)
                || h.events.has(Ev::Dismissed)
        })
        && !p.notes.iter().any(|x| x.starts_with(TROUBLE))
    {
        return None;
    }
    let today = w.today;
    let stars = rec::recruiting_stars(p);
    let college = p.stage == Stage::College;
    // A recruit's big injury is in every write-up of him; one nobody
    // follows, or a smaller injury, is heard from his people.
    let big = if college || stars >= 2 { (0.95, 1.0) } else { (0.4, 1.0) };
    let small = if college { (0.7, 0.95) } else { (0.25, 0.9) };
    let mut out =
        Record { hurts: Vec::new(), again: false, trouble: Vec::new(), missed: 0.0, why: Why::Hurt("injury") };
    let mut majors = 0;
    // The words name what weighs most.
    let mut most = 0.0;
    let mut name = |weight: f64, why: Why, now: &mut Why| {
        if weight > most {
            most = weight;
            *now = why;
        }
    };
    let n = rows.len();
    for (r, h) in rows.iter().enumerate() {
        let ago = (n - 1 - r) as i32;
        let key = (r as u64) << 4;
        // The last row's injury is this year's log's when the log named it.
        let logged = ago == 0 && year.is_some_and(|y| y.named);
        if h.events.has(Ev::MajorInjury) {
            majors += 1;
            if !logged {
                // Healed: a clean year behind him, or most of one.
                let weight = if ago == 0 { 0.4 } else { 0.2 };
                out.hurts.push(Mark { weight, heard: big, key });
                name(weight, Why::Hurt("injury"), &mut out.why);
            }
        } else if h.events.has(Ev::ModerateInjury) && !logged && ago <= 1 {
            out.hurts.push(Mark { weight: 0.05, heard: small, key });
        }
        // Every matter in his story counts, whatever his team gave him for
        // it: an arrest in July may cost no game. Two rows of one age (an
        // early enrollee's) share one story, read on the later.
        let lead = format!("{TROUBLE}{}: ", h.age);
        let told = p.notes.iter().filter_map(|x| x.strip_prefix(lead.as_str()));
        let mut kinds: Vec<&str> = told.map(|k| k.trim_end_matches('.')).collect();
        if rows[r + 1..].iter().any(|x| x.age == h.age) {
            kinds.clear();
        } else if kinds.is_empty() && (h.events.has(Ev::Suspended) || h.events.has(Ev::Dismissed)) {
            kinds.push("a team rules violation");
        }
        for (k, kind) in kinds.into_iter().enumerate() {
            let (weight, heard) = trouble_weight(kind, stars, college);
            if weight > 0.0 {
                let weight = weight * FADE.same_powi(ago);
                out.trouble.push(Mark { weight, heard, key: key | (2 * k as u64 + 1).min(15) });
                name(weight, Why::Trouble(kind.to_string()), &mut out.why);
            }
        }
    }
    if let Some(y) = year {
        let back = y.on.add(y.days as i32);
        let sound = back.add(60) <= today;
        let key = 0xF << 8 | y.on.0 as u64;
        if y.class() >= 3 {
            majors += !y.named as i32;
            let weight = major_weight(y.kind) * if sound { 0.6 } else { 1.0 };
            out.hurts.push(Mark { weight, heard: big, key });
            name(weight, Why::Hurt(y.kind.map_or("injury", |k| k.name())), &mut out.why);
            let from = arrives(p, today);
            out.missed = clamp(from.days_to(back) as f64 / 90.0, 0.0, 1.0);
        } else {
            out.hurts.push(Mark { weight: if sound { 0.05 } else { 0.15 }, heard: small, key });
        }
    }
    out.again = majors >= 2;
    (!out.hurts.is_empty() || !out.trouble.is_empty()).then_some(out)
}

/// How program `j`'s staff takes risk: the head coach's own lean, which
/// goes with him; his discipline, on trouble; the seat he sits in (a coach
/// who must win now takes chances); the level (second chances live at the
/// smaller schools and most of all at the junior colleges); and a school's
/// academic name, on trouble. A strong medical staff knows what heals.
pub(crate) fn stance(w: &World, j: usize) -> Stance {
    let prog = &w.programs[j];
    let seed = w.options.seed as u64 ^ 0x4157;
    let hc = prog.head_coach.map(|c| &w.coaches[c]);
    let who = hc.map_or(j as u64 | 1 << 40, |c| c.id as u64);
    let key = seed ^ who.wrapping_mul(0x1000_0001);
    let desperate = f64::from(super::staff::hot_seat::program_unsure(w, j));
    let level = match prog.division {
        Division::FBS | Division::D3 => 0.0,
        Division::FCS => 0.5,
        Division::JUCO => 2.0,
        _ => 1.0,
    };
    let strict = hc.map_or(0.0, |c| (c.measured().discipline - 10.0) / 10.0);
    let name = super::program::academic_reach(prog);
    let doctors = clamp(super::departments::sideline(w, super::people::Who::Prog(j)) / 4.0, -1.0, 1.0);
    let hurt = LEAN * key_normal(key, 1) - 0.15 * desperate - 0.15 * level - 0.1 * doctors;
    let trouble = LEAN * key_normal(key, 2) + 0.5 * strict - 0.3 * desperate - 0.3 * level + 0.3 * name;
    Stance {
        hurt: hurt.same_exp(),
        trouble: trouble.same_exp(),
        key: seed ^ (j as u64).wrapping_mul(0x2000_0003) ^ who << 20,
    }
}

/// How much what this staff has heard of him worries it, in spreads of its
/// film reads. `touch`: it is in touch with his people (an offer out, his
/// commitment, or his high school coach knows the staff).
pub(crate) fn worry(s: Stance, id: u32, r: &Record, touch: bool) -> f64 {
    let id = id as u64;
    let sum = |marks: &[Mark]| -> f64 {
        marks
            .iter()
            .filter(|m| {
                key_uniform(s.key ^ m.key.wrapping_mul(0x9E37_79B9), id) < if touch { m.heard.1 } else { m.heard.0 }
            })
            .map(|m| m.weight)
            .sum()
    };
    let hurts = sum(&r.hurts) * if r.again { 2.0 } else { 1.0 };
    let trouble = sum(&r.trouble) * if r.trouble.len() >= 2 { 1.25 } else { 1.0 };
    hurts * s.hurt * (READ * key_normal(s.key, id)).same_exp()
        + trouble * s.trouble * (READ * key_normal(s.key ^ 0x7B, id)).same_exp()
}

/// How much more a staff lives with for a better man: by his stars.
fn by_stars(stars: u8) -> f64 {
    match stars {
        5 => 1.9,
        4 => 1.35,
        3 => 1.0,
        _ => 0.85,
    }
}

/// Past the line where a staff pulls an open offer, and offers no new one.
pub(crate) fn out(worry: f64, stars: u8) -> bool {
    worry > PULL_LINE * by_stars(stars)
}

/// The same line on its own commitment: it keeps its word, but it no
/// longer holds his place against better men.
pub(crate) fn cools(worry: f64, stars: u8) -> bool {
    out(worry, stars)
}

/// The line past which a staff ends a commitment.
pub(crate) fn breaks(worry: f64, stars: u8) -> bool {
    worry > PULL_LINE * COMMIT_LINE * by_stars(stars)
}

/// Out on a transfer: the better he is than the level's typical starter at
/// his spot (`edge`, rating points), the more a staff lives with.
pub(crate) fn out_on_transfer(worry: f64, edge: f64) -> bool {
    worry > PULL_LINE * (1.0 + clamp(edge / 8.0, -0.15, 0.9))
}

/// What the worry leaves of a bid, with the games he will miss in the
/// season the money is for.
pub(crate) fn price(worry: f64, r: &Record) -> f64 {
    (-PRICE * worry).same_exp() * (1.0 - MISSED * r.missed)
}

/// What of program `j`'s bid is left for him: 1 for a clean record. A school
/// talking money has asked about him. Your program's figure is the market's,
/// read by a typical staff: what you pay is your own call.
pub(crate) fn bid_share(w: &World, j: usize, p: &Person) -> f64 {
    let Some(r) = record(w, p) else { return 1.0 };
    let v = if fo::yours_program(w, j, fo::Duty::Board) {
        let s = Stance { hurt: 1.0, trouble: 1.0, key: 0 };
        let known = |m: &[Mark]| m.iter().map(|x| x.weight).sum::<f64>();
        s.hurt * known(&r.hurts) * if r.again { 2.0 } else { 1.0 } + s.trouble * known(&r.trouble)
    } else {
        worry(stance(w, j), p.player.id, &r, true)
    };
    price(v, &r)
}

/// Each Monday staffs go over the men they have offered: an injury or
/// trouble since the last look can cost him an open offer, seldom a
/// commitment. Yours are never pulled for you.
pub(crate) fn monday(w: &mut World, d: Date) {
    if d.weekday() != crate::calendar::Weekday::Mon {
        return;
    }
    // Who loses what, read on all cores, then applied in person order.
    let wr: &World = w;
    let cuts: Vec<(usize, Vec<usize>, bool, Record)> = wr
        .people
        .par_iter()
        .enumerate()
        .filter(|(_, p)| {
            matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
                && p.cal.signed.is_none()
                && (p.cal.commit.is_some() || !p.cal.offers.is_empty() || !p.cal.early_offers.is_empty())
        })
        .filter_map(|(i, p)| {
            let r = record(wr, p)?;
            let stars = rec::recruiting_stars(p);
            let own = p.cal.commit.map(|c| c.0);
            let mut from: Vec<usize> =
                p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).chain(own).collect();
            from.sort_unstable();
            from.dedup();
            from.retain(|&j| {
                if fo::yours_program(wr, j, fo::Duty::Board) {
                    return false;
                }
                let v = worry(stance(wr, j), p.player.id, &r, true);
                if own == Some(j) { breaks(v, stars) } else { out(v, stars) }
            });
            let broken = own.is_some_and(|j| from.contains(&j));
            (!from.is_empty()).then_some((i, from, broken, r))
        })
        .collect();
    for (i, from, broken, r) in cuts {
        pull(w, d, i, &from, broken, &r.why);
    }
}

/// The offers of `from` pulled from him, his commitment with them when it
/// is one (`broken`): his story, the count and, for a followed recruit, the
/// news.
fn pull(w: &mut World, d: Date, i: usize, from: &[usize], broken: bool, why: &Why) {
    let after = match why {
        Why::Hurt("injury") => "after his injury".to_string(),
        Why::Hurt(k) => format!("after his {k}"),
        Why::Trouble(k) => format!("over {k}"),
    };
    let own = if broken { w.people[i].cal.commit.map(|c| c.0) } else { None };
    let open: Vec<usize> = from.iter().copied().filter(|&j| Some(j) != own).collect();
    let names: Vec<String> = open.iter().map(|&j| w.program_name(j).to_string()).collect();
    let school = own.map(|j| w.program_name(j).to_string());
    w.kept.note_day(d, i);
    let seed = w.options.seed as u64 ^ 0x4158 ^ (d.0 as u64) << 16;
    let p = &mut w.people[i];
    let stars = rec::recruiting_stars(p);
    let (age, id, name, pos) = (p.row_age(), p.player.id, p.name.clone(), p.player.position);
    if p.cal.offers.iter().any(|j| from.contains(j)) {
        p.cal.offers.retain(|j| !from.contains(j));
    }
    if p.cal.early_offers.iter().any(|o| from.contains(&o.0)) {
        p.cal.early_offers.retain(|o| !from.contains(&o.0));
    }
    if !names.is_empty() {
        let (list, their) = match names.as_slice() {
            [a] => (a.clone(), "its offer"),
            [a @ .., b] => (format!("{} and {b}", a.join(", ")), "their offers"),
            [] => unreachable!(),
        };
        p.note(format!("At {age} {list} pulled {their} {after}."));
    }
    if let Some(s) = &school {
        p.cal.commit = None;
        // He looks around again and decides at a signing date, as when a
        // coach is fired.
        p.cal.commit_timing =
            Some(if key_uniform(seed, id as u64) < 0.7 { CommitTiming::Early } else { CommitTiming::Late });
        p.note(format!("At {age} {s} ended his commitment {after}."));
    }
    w.log.offers_pulled += open.len() as u32;
    super::deadlines::offers_ended(w, id, from, d);
    if let (Some(j), Some(s)) = (own, school) {
        w.log.decommits += 1;
        w.log.commits_dropped += 1;
        w.log.blue_broken += (stars >= 4) as u32;
        if stars >= 3 {
            let text = format!("{s} moves on from {stars}-star {pos} commit {name} {after}.");
            w.calendar.post(
                Event::new(d, Level::Recruiting, Kind::Commitment, Loudness::Small, text).program(j).person(id, &name),
            );
        }
    }
}
