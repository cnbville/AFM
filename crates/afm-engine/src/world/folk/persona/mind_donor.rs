//! Donors on the mind (lane MT1 of `docs/design/talk-understanding.md`,
//! sections 6, 7 and 9): the world's side of a typed talk with one of your
//! college's boosters that his own mind plays (the call is `afm-game`'s
//! `live_talk::mind`).
//!
//! What this file owns:
//!
//! - **Who** (`donor_of`): a booster of your college, talking with you as
//!   its head coach, who is a donor in the capital store
//!   (`capital::donors::of_booster`): the man himself, never his seat.
//! - **His means** (`means`): what he has left to give here from his own
//!   book (`capital::book::left`), whether the collective takes money (the
//!   NIL era), the rooms of a drive asking for gifts, the recruits of this
//!   class the program is after (his money can wait on one of them
//!   signing) and the day that is judged by.
//! - **What he can decide** (`moves`): give now, give each year, pledge to
//!   a room, hold off, or say no to what you asked.
//! - **The checks on his money** (`parts`, `said_money`): real terms, part
//!   by part, inside what he has left; a figure he says aloud that his
//!   terms don't hold is a conflict to repair (section 9, point 6).
//! - **Carrying it out** (`carry_out`): each part onto his book once, given
//!   at once or held on its condition (section 9, point 4). A no is kept,
//!   so the screens don't ask him again for the same thing.
//! - **Your word to him** (`word_recruit`, `day`): booked on his quote; your
//!   word that a recruit will sign is judged by its day, kept or broken on
//!   his memory of you (`capital::donors::word`), which his circle hears.
//! - **The talk's end** (`finish`): his trust in you and his warmth toward
//!   you move once, to where he says he stands, and it counts as a meeting.
//!
//! Before this lane a typed yes raised the collective's base by a flat 5%
//! whoever he was (`office::asks::FUND_RAISE`); that stays only for the
//! chips with no key. Sizes are proposed, not confirmed.

use super::Them;
use super::mind::{CoachWord, Conflict, Event, Frame, Means, MoneySaid, Move, Source, Standing, trust_after};
use crate::calendar::Date;
use crate::same::Same;
use crate::world::World;
use crate::world::capital::book::{self, Part, Waits, Way};
use crate::world::capital::donors::ROOMS;
use crate::world::folk::cast::{self, Role};
use crate::world::folk::{self, Team};

/// The recruits his picture names: this class's the program is after,
/// best first. Proposed, not confirmed.
pub const RECRUITS_SHOWN: usize = 12;

/// A booster of your college, talking with you as its head coach, and the
/// donor he is: (donor id, program).
pub fn donor_of(w: &World, him: Them) -> Option<(u32, usize)> {
    let Them::Cast(r, term) = him else { return None };
    let Team::College(p) = r.team else { return None };
    if r.role != Role::Booster || crate::world::front_office::program(w) != Some(p) {
        return None;
    }
    if cast::get(w, r).term != term {
        return None;
    }
    let d = crate::world::capital::donors::of_booster(w, r, term)?;
    w.capital.donor(d).is_some_and(|x| x.alive()).then_some((d, p))
}

/// He still holds the seat he held, at your college.
pub fn still(w: &World, him: Them) -> bool {
    donor_of(w, him).is_some()
}

/// The recruits this class's money can wait on: the program offered him,
/// hosted him or holds his commitment, and he hasn't signed anywhere yet.
pub fn recruits(w: &World, p: usize) -> Vec<(u32, String)> {
    let class = crate::world::front_office::college::next_class(w);
    let mut v: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let x = &w.people[i];
            matches!(x.stage, crate::world::Stage::HighSchool | crate::world::Stage::PrepSchool)
                && x.class_of == class
                && x.cal.signed.is_none()
                && (x.cal.offers.contains(&p)
                    || x.cal.early_offers.iter().any(|o| o.0 == p)
                    || x.cal.commit.is_some_and(|k| k.0 == p))
        })
        .collect();
    v.sort_by_key(|&i| {
        let x = &w.people[i];
        (std::cmp::Reverse(x.stars), std::cmp::Reverse((x.cal.service_read.unwrap_or(0.0) * 100.0) as i64), x.player.id)
    });
    v.into_iter().take(RECRUITS_SHOWN).map(|i| (w.people[i].player.id, w.people[i].name.clone())).collect()
}

/// The rooms of the drive asking for gifts now at program `p`.
pub fn drive_rooms(w: &World, p: usize) -> Vec<(u8, String)> {
    use crate::world::capital::drive::{Stage, open_drive};
    let Some(k) = open_drive(&w.capital, p) else { return Vec::new() };
    let d = &w.capital.drives[k];
    if !matches!(d.stage, Stage::Quiet | Stage::Public) {
        return Vec::new();
    }
    (0..ROOMS.len() as u8).filter(|&r| d.rooms & (1u16 << r) != 0).map(|r| (r, ROOMS[r as usize].to_string())).collect()
}

/// The collective takes money: players may be paid (from July 2021).
pub fn collective_open(w: &World) -> bool {
    w.today >= Date::ymd(crate::world::ncaa::NIL_START, 7, 1)
}

/// His means, for the checks and his picture.
pub fn means(w: &World, donor: u32, p: usize) -> Means {
    let left = book::left(w, donor, p as u32);
    let mut known = vec![left, round_money(left), round_money(a_year(left))];
    known.extend(book::of(w, donor, p as u32).iter().map(|g| g.part.amount));
    known.extend(book::of(w, donor, p as u32).iter().map(|g| g.part.total()));
    known.extend(w.capital.pledges.iter().filter(|x| x.donor == donor && x.program == p as u32).map(|x| x.total));
    if let Some(k) = crate::world::capital::drive::open_drive(&w.capital, p) {
        let d = &w.capital.drives[k];
        known.push(d.goal);
        known.push(crate::world::capital::drive::raised(&w.capital, d));
    }
    Means {
        donor,
        program: p as u32,
        left,
        collective: collective_open(w),
        rooms: drive_rooms(w, p),
        recruits: recruits(w, p),
        by: book::signing_by(w),
        known,
    }
}

/// What he could give in one of the five years his means run over: his
/// answer when you ask how much he has for you this year.
pub fn a_year(left: f64) -> f64 {
    left / 5.0
}

/// A figure as his picture says it: two figures that count, so "about
/// $340,000" or "about $1.2 million".
pub fn round_money(x: f64) -> f64 {
    if x < 1.0 {
        return 0.0;
    }
    let step = 10f64.same_powi(x.same_log10().floor() as i32 - 1);
    (x / step).round() * step
}

/// What he can decide in a talk with you (6.3).
pub fn moves(m: &Means) -> Vec<Move> {
    let mut v = Vec::new();
    if m.collective {
        v.extend([Move::Give, Move::GiveYearly]);
    }
    if !m.rooms.is_empty() {
        v.push(Move::Pledge);
    }
    v.extend([Move::HoldOff, Move::Refuse]);
    v
}

/// The dates he knows: the team's calendar (the portal's days aren't his
/// business), the day his money is paid each year, and the signing day a
/// condition is judged by.
pub fn events(w: &World, him: Them, by: Date) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::new();
    let mut put = |what: &str, day: Date| {
        if day <= w.today {
            return;
        }
        let mut key = super::mind_player::key_of(what);
        if out.iter().any(|e| e.key == key) {
            let (y, _, _) = day.parts();
            key = format!("{key}_{y}");
        }
        if !out.iter().any(|e| e.key == key) {
            out.push(Event { key, what: what.to_string(), day });
        }
    };
    for a in super::talk::year::ahead(w, him) {
        if !a.what.contains("transfer portal") && !a.what.contains("underclassmen") {
            put(&a.what, a.date);
        }
    }
    let july = if w.today < w.dates.money_year {
        w.dates.money_year
    } else {
        crate::calendar::YearDates::new(w.dates.season + 1).money_year
    };
    put("the new money year: pledges and yearly gifts are paid", july);
    put("the February signing day, when a condition on a recruit signing is judged", by);
    out.sort_by_key(|e| e.day);
    out
}

/// The talk's frame for a donor.
pub fn frame(w: &World, him: Them, coach_lines: Vec<String>) -> Option<Frame> {
    let (donor, p) = donor_of(w, him)?;
    let m = means(w, donor, p);
    Some(Frame {
        with: him,
        today: w.today,
        moves: moves(&m),
        events: events(w, him, m.by),
        window: None,
        names: Vec::new(),
        coach_lines,
        means: Some(m),
        pay: None,
        own_work: false,
    })
}

/// Words compared loosely: lower case, letters and digits.
fn plain(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A recruit he named, found among the ones his money can wait on: his
/// whole name, or a last name only one of them has.
pub fn find_recruit(m: &Means, name: &str) -> Option<u32> {
    let n = plain(name);
    if n.is_empty() {
        return None;
    }
    if let Some(r) = m.recruits.iter().find(|r| plain(&r.1) == n) {
        return Some(r.0);
    }
    // Past a "Jr." or a "III", which no last name is.
    let last = |s: &str| {
        plain(crate::world::names::surname_of(s)).split(' ').next_back().map(String::from).unwrap_or_default()
    };
    let hits: Vec<&(u32, String)> = m.recruits.iter().filter(|r| last(&r.1) == last(name)).collect();
    (hits.len() == 1).then(|| hits[0].0)
}

/// The room he named, among the drive's.
fn find_room(m: &Means, name: &str) -> Option<u8> {
    let n = plain(name);
    m.rooms
        .iter()
        .find(|r| {
            let x = plain(&r.1);
            !n.is_empty() && (x == n || x.contains(&n) || n.contains(&x))
        })
        .map(|r| r.0)
}

/// His money's parts, checked (section 9): real terms inside what he has
/// left, each part's way open to him, a room the drive holds and a recruit
/// the program is after.
pub fn parts(frame: &Frame, said: &[MoneySaid]) -> Result<Vec<Part>, Conflict> {
    let m = frame.means.as_ref().ok_or(Conflict::NoMoney)?;
    if said.is_empty() {
        return Err(Conflict::NoMoney);
    }
    let mut out = Vec::new();
    for s in said {
        if !(s.amount.is_finite() && s.amount >= 100.0) {
            return Err(Conflict::NoMoney);
        }
        let way = Way::parse(&s.way).ok_or(Conflict::NoMoney)?;
        let years = match way {
            Way::Now => 1,
            Way::Yearly if (2..=5).contains(&s.years) => s.years,
            Way::Yearly => return Err(Conflict::NoYears),
            Way::Pledge => s.years.min(5),
        };
        if matches!(way, Way::Now | Way::Yearly) && !m.collective {
            return Err(Conflict::NoCollective);
        }
        let room = match way {
            Way::Pledge if m.rooms.is_empty() => return Err(Conflict::NoDrive),
            Way::Pledge => match s.room.as_deref().map(str::trim).filter(|r| !r.is_empty()) {
                Some(r) => Some(find_room(m, r).ok_or_else(|| Conflict::NotThatRoom(r.to_string()))?),
                None => None,
            },
            _ => None,
        };
        let waits = match s.recruit.as_deref().map(str::trim).filter(|r| !r.is_empty()) {
            Some(r) => {
                Some(Waits { recruit: find_recruit(m, r).ok_or_else(|| Conflict::UnknownRecruit(r.into()))?, by: m.by })
            }
            None => None,
        };
        out.push(Part { amount: s.amount.round(), way, years, room, waits });
    }
    let asked: f64 = out.iter().map(Part::total).sum();
    if asked > m.left * 1.005 + 1.0 {
        return Err(Conflict::OverMeans { asked, left: m.left });
    }
    Ok(out)
}

/// A figure he says aloud that his terms, his book and the coach's lines
/// don't hold: he says one figure and books another (section 9, point 6).
pub fn said_money(frame: &Frame, line: &str, parts: &[Part]) -> Option<f64> {
    let mut ok: Vec<f64> = Vec::new();
    for p in parts {
        ok.extend([p.amount, p.total()]);
    }
    ok.push(parts.iter().map(Part::total).sum());
    ok.push(parts.iter().filter(|p| p.waits.is_none()).map(Part::total).sum());
    ok.push(parts.iter().filter(|p| p.waits.is_some()).map(Part::total).sum());
    if let Some(m) = frame.means.as_ref() {
        ok.extend(m.known.iter().copied());
    }
    for l in &frame.coach_lines {
        ok.extend(dollars_in(l));
    }
    dollars_in(line).into_iter().find(|&x| !ok.iter().any(|&y| y > 0.0 && (x - y).abs() <= 0.02 * y.max(x)))
}

/// The dollar figures in a line: "$250,000", "250k", "$1.5 million", "a
/// quarter million", "half a million", "two million". A bare number under
/// a thousand isn't money.
pub fn dollars_in(t: &str) -> Vec<f64> {
    let low = t.to_lowercase().replace(['\u{2019}', '\u{2013}', '\u{2014}'], " ");
    let toks: Vec<String> = low
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ';' | ':' | '!' | '?' | '"'))
        .map(|x| x.trim_end_matches([',', '.']).to_string())
        .filter(|x| !x.is_empty())
        .collect();
    let scale = |w: &str| match w {
        "k" | "thousand" | "grand" => Some(1e3),
        "m" | "mil" | "million" | "millions" => Some(1e6),
        "b" | "billion" => Some(1e9),
        _ => None,
    };
    let word = |w: &str| -> Option<f64> {
        Some(match w {
            "a" | "one" => 1.0,
            "two" => 2.0,
            "three" => 3.0,
            "four" => 4.0,
            "five" => 5.0,
            "six" => 6.0,
            "seven" => 7.0,
            "eight" => 8.0,
            "nine" => 9.0,
            "ten" => 10.0,
            "twenty" => 20.0,
            "fifty" => 50.0,
            "hundred" => 100.0,
            "half" => 0.5,
            "quarter" => 0.25,
            _ => return None,
        })
    };
    let mut out = Vec::new();
    let mut k = 0;
    while k < toks.len() {
        let tok = toks[k].as_str();
        let dollar = tok.starts_with('$');
        let body = tok.trim_start_matches('$');
        // "250k", "1.5m": a figure with its scale stuck on.
        let (num, stuck) = match body.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')) {
            Some(i) if i > 0 => (&body[..i], scale(&body[i..])),
            Some(_) => ("", None),
            None => (body, None),
        };
        let n: Option<f64> = num.replace(',', "").parse().ok();
        if let Some(n) = n {
            let next = toks.get(k + 1).and_then(|x| scale(x));
            let v = match (stuck, next) {
                (Some(s), _) => n * s,
                (None, Some(s)) => {
                    k += 1;
                    n * s
                }
                _ => n,
            };
            if v >= 1_000.0 || (dollar && v >= 100.0) {
                out.push(v);
            }
            k += 1;
            continue;
        }
        // "a quarter million", "half a million", "two million", "a quarter
        // of a million".
        if let Some(mut f) = word(tok) {
            let mut j = k + 1;
            // "two hundred thousand", "a hundred grand": a count of hundreds.
            if f >= 1.0 && tok != "hundred" && toks.get(j).is_some_and(|x| x == "hundred") {
                f *= 100.0;
                j += 1;
            }
            while j < toks.len() && matches!(toks[j].as_str(), "a" | "of" | "an") {
                j += 1;
            }
            if let Some(g) = toks.get(j).and_then(|x| word(x)).filter(|_| f < 1.0 || tok == "a") {
                f *= g;
                j += 1;
                while j < toks.len() && matches!(toks[j].as_str(), "a" | "of") {
                    j += 1;
                }
            }
            if let Some(s) = toks.get(j).and_then(|x| scale(x)).filter(|&s| s >= 1e6 || f >= 1.0) {
                out.push(f * s);
                k = j + 1;
                continue;
            }
        }
        k += 1;
    }
    out
}

/// The recruit a coach's word to him is about, found as his money's are.
pub fn word_recruit(frame: &Frame, w: &CoachWord) -> Option<Waits> {
    let m = frame.means.as_ref()?;
    let r = w.recruit.as_deref()?;
    Some(Waits { recruit: find_recruit(m, r)?, by: m.by })
}

/// Carries out a decision just booked (section 9): each part onto his book
/// once, given at once or held on its condition; a no kept, so the screens
/// don't ask him again for the same thing this year or this stage. A hold
/// off waits for its day.
pub fn carry_out(w: &mut World, decision: u32) {
    let Some(d) = w.folk.live.persona.minds.decisions.get(decision as usize).cloned() else { return };
    let Some((donor, p)) = donor_of(w, d.with) else { return };
    if d.replaced || w.capital.book.iter().any(|g| g.from == book::From::Talk(decision)) {
        return;
    }
    let you = w.career.as_ref().map(|c| c.coach as u32);
    match d.mv {
        Move::Give | Move::GiveYearly | Move::Pledge => {
            for mut part in d.money.iter().copied() {
                if part.way == Way::Pledge && part.room.is_none() {
                    part.room = his_room(w, donor, p);
                }
                book::add(w, donor, p as u32, part, you, book::From::Talk(decision));
            }
        }
        Move::Refuse => {
            book::mark_nil_ask(w, donor);
            use crate::world::capital::drive::{Stage, open_drive};
            if let Some(k) = open_drive(&w.capital, p) {
                let x = &mut w.capital.drives[k];
                let mark = x.stage as u8;
                if matches!(x.stage, Stage::Quiet | Stage::Public) && !x.asked.contains(&(donor, mark)) {
                    x.asked.push((donor, mark));
                }
            }
        }
        _ => {}
    }
}

/// His first room among the drive's, as the screens' ask picks it.
fn his_room(w: &World, donor: u32, p: usize) -> Option<u8> {
    let rooms = drive_rooms(w, p);
    let d = w.capital.donor(donor)?;
    d.rooms.iter().copied().find(|r| rooms.iter().any(|x| x.0 == *r))
}

/// The calendar's step for your words to donors: a word about a recruit
/// signing is kept the day he signs with you, broken the day he signs
/// elsewhere or its day passes, on his memory of you, which his circle
/// hears (`capital::donors::word`).
pub fn day(w: &mut World) {
    let m = &w.folk.live.persona.minds;
    if m.words.is_empty() {
        return;
    }
    let today = w.today;
    let mut out: Vec<(usize, bool)> = Vec::new();
    for (k, wd) in m.words.iter().enumerate() {
        if wd.judged.is_some() || wd.state != super::mind::WordState::Open {
            continue;
        }
        let (Some(wt), Them::Cast(r, _)) = (wd.recruit, wd.with) else { continue };
        let Team::College(p) = r.team else { continue };
        let signed = folk::person(w, wt.recruit).and_then(|i| w.people[i].cal.signed);
        match signed {
            Some(s) if s.program == p && s.date <= wt.by => out.push((k, true)),
            Some(s) if s.program != p => out.push((k, false)),
            _ if today > wt.by => out.push((k, false)),
            _ => {}
        }
    }
    let you = w.career.as_ref().map(|c| c.coach as u32);
    for (k, kept) in out {
        let with = w.folk.live.persona.minds.words[k].with;
        w.folk.live.persona.minds.words[k].judged = Some(kept);
        if let (Them::Cast(r, term), Some(c)) = (with, you)
            && let Some(d) = crate::world::capital::donors::of_booster(w, r, term)
        {
            crate::world::capital::donors::word(w, d, c, kept);
        }
    }
}

/// You went back on your word to a donor (the take-back card after he
/// acted on it): a broken word on his memory of you, once, which his
/// circle hears (`capital::donors::word`).
pub fn went_back(w: &mut World, word: usize) {
    let Some(wd) = w.folk.live.persona.minds.words.get(word) else { return };
    let Them::Cast(r, term) = wd.with else { return };
    if wd.judged.is_some() {
        return;
    }
    let Some(c) = w.career.as_ref().map(|c| c.coach as u32) else { return };
    let Some(d) = crate::world::capital::donors::of_booster(w, r, term) else { return };
    w.folk.live.persona.minds.words[word].judged = Some(false);
    crate::world::capital::donors::word(w, d, c, false);
}

/// A talk with a donor that ran on his mind ends (section 10): his trust
/// in you and his warmth toward you move once, to where he says he stands,
/// and it counts as a meeting with him.
pub fn finish(w: &mut World, scene: u32, him: Them) {
    let st: Standing = super::mind_player::standing_at_end(&w.folk.live.persona.minds, scene).unwrap_or_default();
    let before = super::office::trust(w, him);
    let after = (before + crate::world::ten::trust_won(w, trust_after(before, &st) - before)).clamp(0.0, 1.0);
    super::office::nudge(w, him, after - before);
    let Some((donor, _)) = donor_of(w, him) else { return };
    let Some(you) = w.career.as_ref().map(|c| c.coach as u32) else { return };
    let today = w.today;
    crate::world::capital::donors::met(w, donor, you, today);
    if let Some(d) = w.capital.donor_mut(donor) {
        let b = d.bond_mut(you);
        b.warmth = trust_after(b.warmth, &st);
    }
}

/// A talk that ran on a donor's mind: a turn of it is in the book with a
/// donor.
pub fn ran(w: &World, scene: u32) -> bool {
    w.folk
        .live
        .persona
        .minds
        .turns
        .iter()
        .any(|t| matches!(t.source, Source::Talk { scene: s, .. } if s == scene) && matches!(t.with, Them::Cast(..)))
}
