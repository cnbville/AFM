//! 7v7 directors and trainers on the national circuit (national recruiting
//! lane NR6, `docs/design/national-recruiting.md`): the men who run a 7v7
//! team or train kids for a living send their kids' names and tape to the
//! staffs they know, wherever those staffs are.
//!
//! - Real: NCAA rules keep college coaches away from non-scholastic 7v7
//!   events (the Division I board's vote of January 2012), so a director
//!   sends his roster with tape and calls instead; a trainer sells his
//!   clients the same way. Their agenda is offers for their kids (`people`,
//!   `Agenda::Exposure`, `Agenda::Clients`), so they push their best-now
//!   kids first.
//! - Who: every 7v7 director and trainer in the country (former players,
//!   `Life::Camp`, `Life::Trainer`) who stands Known or better with your
//!   staff (`standing::level`: your program's alumni and the men your staff
//!   coached are Known from day one, the rest by your staff's own work) and
//!   holds no grudge. No distance, area or footprint.
//! - When: a director's spring roster in March, before the circuit's first
//!   weekends, and his summer roster in June, before the national finals; a
//!   trainer's client list in January, when the winter's training starts,
//!   and in May, before the camp season (`months`). Each man on his own day
//!   of the month, the same every year (`his_day`).
//! - What: his sheet, his kids of the three classes Ground tracks
//!   (`people::kids_of`: two stars or more, a 7v7 team's skill players), his
//!   best first, at most `SHEET`, with tape on each. He reads each kid two
//!   ways (lane DL1, `leads::claim`) and pushes the ones he claims on film,
//!   at most `PUSH`; a Trusted man also tells you about the raw one he
//!   believes in (`RAW`), with the truth about each kid (GR19). Each pushed
//!   kid is a lead with his word, and his tape comes to your staff.
//! - Your personnel staff watches the rest of the sheet's tape (the free
//!   staffer whose turn it is, by your department's sort instruction, NR7's
//!   `reach::sort_one`) and flags up to `STAFF_FLAGS` more: a film look in
//!   his file, a lead in the staffer's name and one memo.
//!
//! Your seat's sheets; the AI staffs a man played for or whose coach
//! coached him read theirs when they build a board (`ground::channels`,
//! NR15). Every size here is the build's pick, proposed, not confirmed.

use super::leads::{self, How, Lead, Said};
use super::people::{self, Who};
use super::projection;
use super::standing::{self, Level};
use crate::calendar::Date;
use crate::world::World;
use crate::world::folk::voice::{Facts, Pen, Speaker};
use crate::world::former::Life;
use crate::world::scouting::dept::{self, Look};
use crate::world::scouting::readers::{self, PERSONNEL};
use crate::world::scouting::{Kind, SeatLook, reach};

/// A director's two sheets: March (his spring roster) and June (his
/// summer roster).
pub const SEVEN_MONTHS: [u32; 2] = [3, 6];
/// A trainer's two: January (the winter's training) and May (before the
/// camp season).
pub const TRAINER_MONTHS: [u32; 2] = [1, 5];
/// The names on one sheet, at most: a 7v7 team carries 15 to 20 kids.
pub const SHEET: usize = 20;
/// The kids he pushes on film, at most.
pub const PUSH: usize = 3;
/// The raw kids a Trusted man adds, at most.
pub const RAW: usize = 1;
/// The kids your staff flags off the rest of one sheet, at most.
pub const STAFF_FLAGS: usize = 2;

/// The two months a man sends his sheet.
pub fn months(who: Who) -> &'static [u32] {
    match who {
        Who::SevenOnSeven(_) => &SEVEN_MONTHS,
        Who::Trainer(_) => &TRAINER_MONTHS,
        _ => &[],
    }
}

/// His day of the month to send it (1-20), the same every time.
pub fn his_day(w: &World, who: Who) -> u32 {
    1 + ((people::u(w, who, 0x5EE7_0001) * 20.0) as u32).min(19)
}

/// Each day for your seat: every director and trainer whose day it is and
/// who knows your staff sends his sheet.
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(prog) = leads::seat(w) else { return };
    let (_, m, day) = d.parts();
    if !SEVEN_MONTHS.contains(&m) && !TRAINER_MONTHS.contains(&m) {
        return;
    }
    let men: Vec<Who> = w
        .formers
        .list
        .iter()
        .filter_map(|f| match f.life {
            Life::Camp => Some(Who::SevenOnSeven(f.id)),
            Life::Trainer => Some(Who::Trainer(f.id)),
            _ => None,
        })
        .filter(|&who| months(who).contains(&m) && his_day(w, who) == day)
        .filter(|&who| knows_you(w, prog, who, d))
        .collect();
    if men.is_empty() {
        return;
    }
    let kids = people::kids_of(w, &men);
    for who in men {
        let v = kids.get(&who).cloned().unwrap_or_default();
        sheet(w, prog, who, &v, d);
    }
}

/// He knows your staff: Known or better, and no grudge holds.
pub(crate) fn knows_you(w: &World, prog: usize, who: Who, d: Date) -> bool {
    standing::level(w, prog, who) >= Level::Known && !w.ground.about(who).iter().any(|m| m.holding(d).is_some())
}

/// What came of one sheet: the kids he pushed and the kids your staff
/// flagged, by player id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sent {
    /// The names on his sheet.
    pub names: usize,
    pub pushed: Vec<u32>,
    pub flagged: Vec<u32>,
}

/// His sheet of `kids` (his whole list, as `people::kids_of` gives it) to
/// your staff: his pushes, your staff's flags, his email and the staff's
/// memo. What came of it; nothing when the sheet held nobody for you.
pub(crate) fn sheet(w: &mut World, prog: usize, who: Who, kids: &[usize], d: Date) -> Sent {
    let mut out = Sent::default();
    let Some(you) = w.career.as_ref().map(|c| c.coach) else { return out };
    let season = w.dates.season;
    let wr: &World = w;
    let mut list: Vec<usize> = kids
        .iter()
        .copied()
        .filter(|&i| {
            wr.people.get(i).is_some_and(|q| super::news::recruit(q, season) && leads::end_of(wr, prog, q, d).is_none())
        })
        .collect();
    // His best first: his team's names as the public ranks them.
    list.sort_by_key(|&i| (std::cmp::Reverse(w.people[i].stars), w.people[i].player.id));
    list.truncate(SHEET);
    out.names = list.len();
    if list.is_empty() {
        return out;
    }
    leads::classes(w);
    let lv = standing::level(w, prog, who);
    let trusted = lv >= Level::Trusted;
    // His reads of a kid hold through a season.
    let salt = super::key(&[0x5EE7_0002, projection::teller_key(Some(who), 0), season as u64]);
    let mut film: Vec<(usize, Said)> = Vec::new();
    let mut raw: Vec<(usize, Said)> = Vec::new();
    for &i in &list {
        if leads::lead(w, w.people[i].player.id).is_some() {
            continue;
        }
        if let Some(s) = leads::claim(w, prog, who, i, salt) {
            if s.projected { raw.push((i, s)) } else { film.push((i, s)) }
        }
    }
    // His agenda: his best-now kids first. Only a man who trusts you tells
    // you about the raw one he believes in.
    film.sort_by_key(|x| std::cmp::Reverse(x.1.claim));
    film.truncate(PUSH);
    raw.sort_by_key(|x| std::cmp::Reverse(x.1.claim));
    raw.truncate(if trusted { RAW } else { 0 });
    let pushed: Vec<(usize, Said)> = film.into_iter().chain(raw).collect();
    // While Ground is locked your coordinator reads his sheet (lane SS3).
    let (man, locked) = standing::taker(w, prog, you, d);
    let mut body = if locked { Vec::new() } else { vec![opener(w, you, who, list.len(), salt ^ d.0 as u64)] };
    for (i, s) in &pushed {
        let i = *i;
        let id = w.people[i].player.id;
        let nums = leads::numbers(w, prog, who, i, salt);
        let said = leads::list_words(w, i, s, nums, trusted, who, salt);
        leads::add(
            w,
            Lead {
                kid: id,
                since: d,
                how: How::Sheet,
                from: Some(who),
                tipper: None,
                man: leads::man_for(w, prog, i),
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
        // The sheet carries his tape: your staff watches it.
        if !w.scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == Kind::HsFilm) {
            w.scouting.dept.asks.push((id, Kind::HsFilm, d));
        }
        if trusted {
            // The truth is a read of his character (GR19).
            let v = w.scouting.dept.looks.entry(id).or_default();
            if !v.iter().any(|l| l.kind == Kind::Call && l.date == d) {
                v.push(SeatLook { who: readers::COACH + man as u32, kind: Kind::Call, date: d });
            }
        }
        body.push(said);
        out.pushed.push(id);
    }
    let rest: Vec<usize> = list
        .iter()
        .copied()
        .filter(|&i| {
            let id = w.people[i].player.id;
            !out.pushed.contains(&id) && leads::lead(w, id).is_none() && !reach::filmed(w, id)
        })
        .collect();
    let flags = staff_read(w, prog, who, &rest, d);
    out.flagged = flags.iter().map(|f| f.kid).collect();
    if out.pushed.is_empty() && out.flagged.is_empty() {
        return out;
    }
    if locked {
        if !out.pushed.is_empty() {
            let what = format!("{} ({}) sent his sheet and pushed", people::name(w, who), people::role(w, who));
            standing::took(w, prog, d, what, None, &out.pushed, " and the staff has the tape");
        }
        if !flags.is_empty() {
            memo(w, prog, who, list.len(), &flags, d);
        }
        return out;
    }
    let others = list.len() - out.pushed.len();
    if others > 0 {
        body.push(format!(
            "{} more on the sheet, tape on {}.",
            others,
            if others == 1 { "him" } else { "every one of them" }
        ));
    }
    let named: Vec<(u32, String)> = out
        .pushed
        .iter()
        .filter_map(|&id| crate::world::scouting::place(w, id).map(|i| (id, w.people[i].name.clone())))
        .collect();
    let subject = match who {
        Who::SevenOnSeven(_) => {
            if d.parts().1 <= 4 {
                "His spring 7v7 roster"
            } else {
                "His summer 7v7 roster"
            }
        }
        _ => "His clients this year",
    }
    .to_string();
    let why = to_you(w, prog, you, who);
    standing::post_names(w, who, d, subject, body, why, &named);
    if !flags.is_empty() {
        memo(w, prog, who, list.len(), &flags, d);
    }
    out
}

/// A kid your staff flagged off a sheet.
#[derive(Clone, Debug)]
pub(crate) struct Flag {
    pub kid: u32,
    i: usize,
    /// The staffer (reader code) and his read.
    who: u32,
    read: reach::Read,
}

/// The staffer whose turn it is watches the rest of the sheet's tape, by
/// your department's sort instruction (NR7's), and flags the best up to
/// `STAFF_FLAGS`: a film look in each one's file.
fn staff_read(w: &mut World, prog: usize, who: Who, rest: &[usize], d: Date) -> Vec<Flag> {
    let staff = readers::personnel(w, prog);
    if staff.is_empty() || rest.is_empty() {
        return Vec::new();
    }
    let n = staff.len() as u32;
    let away: Vec<u32> = w
        .scouting
        .dept
        .assignments
        .iter()
        .filter(|a| (PERSONNEL..PERSONNEL + n).contains(&a.who))
        .map(|a| a.who)
        .collect();
    let mut free: Vec<usize> = (0..staff.len()).filter(|&k| !away.contains(&(PERSONNEL + k as u32))).collect();
    if free.is_empty() {
        // Everyone's on the road: the sheet waits for whoever's in first.
        free = (0..staff.len()).collect();
    }
    let k = free[((people::u(w, who, 0x5EE7_0003 ^ d.0 as u64) * free.len() as f64) as usize).min(free.len() - 1)];
    let s = &staff[k];
    let look = w.scouting.dept.reach_look;
    let level = crate::world::folk::tips::rank(w.programs[prog].division);
    let played = crate::world::recruiting::hs_played(w);
    let mut v: Vec<(usize, reach::Read)> =
        rest.iter().filter_map(|&i| reach::sort_one(w, s, i, look, level, &played).map(|r| (i, r))).collect();
    let first = |r: &reach::Read| (look == Look::Projection && r.projected) as u8;
    v.sort_by(|a, b| {
        first(&b.1)
            .cmp(&first(&a.1))
            .then(b.1.claim.cmp(&a.1.claim))
            .then(b.1.at.total_cmp(&a.1.at))
            .then(a.0.cmp(&b.0))
    });
    v.truncate(STAFF_FLAGS);
    let reader = PERSONNEL + k as u32;
    v.into_iter()
        .map(|(i, read)| {
            let kid = w.people[i].player.id;
            // His full tape, watched: a film look in your file.
            dept::add(w, kid, reader, Kind::HsFilm, d);
            Flag { kid, i, who: reader, read }
        })
        .collect()
}

/// The staff's memo on what it flagged off his sheet: each kid with his
/// size, school and why, every one a lead in the staffer's name.
fn memo(w: &mut World, prog: usize, who: Who, names: usize, flags: &[Flag], d: Date) {
    let staff = readers::personnel(w, prog);
    let Some(s) = flags.first().and_then(|f| staff.get((f.who - PERSONNEL) as usize)) else { return };
    let (name, job, key) = (s.name.clone(), s.job, s.key);
    let voice = Speaker { key: key ^ 0x5EE7_0004, tags: vec!["personnel", "college"] };
    let teller = people::name(w, who);
    let n = flags.len();
    let mut body = vec![format!(
        "{name}, {job}: we watched the tape on all {names} kids on {teller}'s sheet. {} worth your time.",
        if n == 1 { "One more is".to_string() } else { format!("{n} more are") }
    )];
    for (k, f) in flags.iter().enumerate() {
        let i = f.i;
        let note = f.read.projected.then(|| {
            projection::words(w, i, &f.read.why, f.read.raw, &voice, false, key ^ ((d.0 as u64) << 20) ^ k as u64)
        });
        let p = &w.people[i];
        let (h, lb) = crate::world::scouting::file::listed(&p.player);
        let state = w.high_schools.get(p.hs).and_then(|x| w.states.get(x.state)).map_or("", |x| x.code.as_str());
        let link = crate::world::folk::player_link(w, i);
        let mut said = format!("On {teller}'s sheet.");
        if let Some((t, true)) = reach::forty(w, f.kid) {
            said.push_str(&format!(" He's run a {t:.2} on the laser."));
        }
        if let Some(t) = note {
            said.push(' ');
            said.push_str(&t);
        }
        said.push_str(&format!(" {}.", crate::world::folk::tips::CLAIMS[f.read.claim.min(2) as usize]));
        body.push(format!(
            "{link} ({}, {}, {} lb, {}{}, {}): {said}",
            p.player.position,
            crate::body::height_text(h.round()),
            lb.round(),
            w.school_name(p.hs),
            if state.is_empty() { String::new() } else { format!(", {state}") },
            leads::class_name(w, p.class_of),
        ));
        let lead = Lead {
            kid: f.kid,
            since: d,
            how: How::Sheet,
            from: None,
            tipper: Some(name.clone()),
            man: leads::man_for(w, prog, i),
            level: 0,
            said,
            height: Some(h as f32),
            forty: reach::forty(w, f.kid).filter(|x| x.1).map(|x| x.0),
            clock: Some(leads::Clock::Laser),
            claim: Some(f.read.claim),
            projected: f.read.projected,
            news: Vec::new(),
            word: None,
            dropped: false,
            closed: None,
            again: None,
        };
        leads::add(w, lead);
    }
    let ids: Vec<u32> = flags.iter().map(|f| f.kid).collect();
    if super::staff_only(w, d) {
        let what = format!("{name}, {job}, watched {teller}'s whole sheet and flagged");
        standing::took(w, prog, d, what, None, &ids, " and the full tape is in the file");
        return;
    }
    body.push("Their full tape is in their files now, and they're on your leads.".into());
    let subject = if n == 1 {
        format!("Off {teller}'s sheet: a kid worth a look")
    } else {
        format!("Off {teller}'s sheet: {n} kids worth a look")
    };
    standing::post_memo_about(w, who, d, subject, body, ids);
}

/// His first words, in his own voice: a 7v7 man's or a trainer's.
fn opener(w: &mut World, you: usize, who: Who, n: usize, seed: u64) -> String {
    let key = match who {
        Who::SevenOnSeven(_) => "ground.sheet.seven",
        _ => "ground.sheet.trainer",
    };
    let f = Facts::new().with("you", crate::world::folk::scene::your_last(w)).with("n", n.to_string());
    let spk = projection::speaker(w, Some(who), projection::teller_key(Some(who), 0));
    let mut pen = Pen::take(w, super::key(&[0x5EE7_0005, seed, you as u64]));
    let line = pen.part(key, &spk, &f).unwrap_or_else(|| match who {
        Who::SevenOnSeven(_) => format!("Coach, here's my roster: {n} kids, tape on all of them."),
        _ => format!("Coach, here's who I'm training: {n} kids, tape on all of them."),
    });
    pen.put(w);
    format!("\"{line}\"")
}

/// Who he is to you: what he does and where, and why he knows your staff.
fn to_you(w: &World, prog: usize, you: usize, who: Who) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let (Who::Trainer(f) | Who::SevenOnSeven(f)) = who else { return v };
    let Some(f) = w.formers.get(f) else { return v };
    v.push(f.now(w));
    if f.coached_by.contains(&(you as u32)) {
        v.push(format!("He played {}", super::tree::played(w, you, f)));
    } else if f.colleges.iter().any(|c| c.0 as usize == prog) {
        v.push(format!("He played at {}", w.program_name(prog)));
    } else {
        let lv = standing::level(w, prog, who);
        let lv = ["A stranger", "Known", "Trusted", "Home"][lv as usize];
        v.push(format!("{lv} with your staff"));
    }
    v
}
