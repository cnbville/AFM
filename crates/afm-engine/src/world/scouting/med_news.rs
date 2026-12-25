//! What gets out about prospects' medicals. Every club's doctors examine
//! the combine's invitees, the clubs fail some of them, and reporters hear
//! it from the clubs: Jaylon Smith and Myles Jack in 2016, Jermod McCoy in
//! 2026 (four or five clubs' doctors by the reporters' count, a fall from
//! the middle of round one to pick 101). From the week after the combine to
//! the draft, more once the April rechecks are in, a club's word on a man
//! may come out, and the public's boards, mocks and ranks price it. Before,
//! a man every club's doctors had failed kept his public rank until the
//! draft.
//!
//! The public hears a club's verdict and nothing else: only one its doctors
//! reached by examining him, only over an injury on his record, never a
//! doctor's number, his durability or how many clubs kept quiet. The clubs
//! don't read this: each has its own doctors.

use crate::calendar::{Date, Event, Kind as CalKind, Level, Loudness, Weekday};
use crate::player::DevelopmentEvent as E;
use crate::world::pro::{passed_over, scouts};
use crate::world::season::key_uniform;
use crate::world::{Person, World};

/// One club's doctors' word on a prospect that came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MedicalWord {
    pub player: u32,
    pub team: usize,
    pub date: Date,
    /// They failed him on his physical; otherwise a major concern.
    pub failed: bool,
}

/// The chance a club's word gets out in a week, for a man reporters ask
/// about (rounds 1-2): a failed physical, a major concern. Proposed, not
/// confirmed.
const FAILED_OUT: f64 = 0.06;
const MAJOR_OUT: f64 = 0.025;
/// How much more gets out once the April rechecks are in, the last two
/// weeks before the draft. Proposed, not confirmed.
const RECHECKED: f64 = 2.0;
const RECHECK_DAYS: i32 = 14;

/// What a club's word costs him with the public, in grade points: what the
/// same verdict costs him on a club's own board (`scouts::medical_cost`: a
/// failed physical read from the records, the middle of a major concern).
/// Proposed, not confirmed.
const FAILED_COST: f64 = 6.0;
const MAJOR_COST: f64 = 4.5;
/// The public takes a story at the clubs' own price only as more clubs tell
/// it: one club's word counts a fifth, two a third, four a half. At 2 a
/// single club's major concern cost a man 20 places. Proposed, not
/// confirmed.
const DOUBT: f64 = 4.0;

/// How often reporters ask about a man projected here. Proposed, not
/// confirmed.
fn asked_about(round: u32) -> f64 {
    match round {
        0..=2 => 1.0,
        3..=4 => 0.6,
        5..=7 => 0.3,
        _ => 0.0,
    }
}

/// Whether there is an injury on his record to talk about.
fn on_record(p: &Person) -> bool {
    p.player.history.iter().any(|h| h.events.has(E::MajorInjury) || h.events.has(E::ModerateInjury))
}

/// Wednesday nights from the combine's end to the draft: the clubs' words
/// that come out this week. Your own club's doctors keep quiet.
pub(crate) fn day(w: &mut World, d: Date) {
    let draft = w.dates.draft[0].date;
    if d <= w.dates.combine_end || d >= draft || d.weekday() != Weekday::Wed {
        return;
    }
    let mine = w.seat.and_then(|s| s.nfl_team);
    let more = if d.add(RECHECK_DAYS) >= draft { RECHECKED } else { 1.0 };
    let teams: Vec<usize> = scouts::clubs(w).into_iter().filter(|&t| t < w.clubs.len() && Some(t) != mine).collect();
    let mut new: Vec<(usize, Vec<MedicalWord>)> = Vec::new();
    for i in super::public::prospects(w) {
        let p = &w.people[i];
        let asked = p.cal.draft_read.map_or(0.0, |r| asked_about(r.round));
        if asked == 0.0 || !on_record(p) {
            continue;
        }
        let id = p.player.id;
        let words: Vec<MedicalWord> = teams
            .iter()
            .filter(|&&t| !w.scouting.predraft.medicals.iter().any(|m| m.player == id && m.team == t))
            .filter_map(|&t| {
                let failed = scouts::doctors_word(w, t, i)?;
                let chance = asked * more * if failed { FAILED_OUT } else { MAJOR_OUT };
                let u = key_uniform(0x3ED1_CA15 ^ (t as u64) << 40 ^ d.0 as u64, id as u64);
                (u < chance).then_some(MedicalWord { player: id, team: t, date: d, failed })
            })
            .collect();
        if !words.is_empty() {
            new.push((i, words));
        }
    }
    for (i, words) in new {
        let id = w.people[i].player.id;
        let before = heard(w, id);
        w.scouting.predraft.medicals.extend(words);
        let now = heard(w, id);
        // The first word, the first doctors to fail him, and when it turns
        // from a club or two into several.
        if before.0 == 0 || (before.1 == 0 && now.1 > 0) || (before.0 < SEVERAL && now.0 >= SEVERAL) {
            report(w, i, d);
        }
    }
}

/// How many clubs make it several. Proposed, not confirmed.
const SEVERAL: usize = 4;

fn report(w: &mut World, i: usize, d: Date) {
    let p = &w.people[i];
    let Some(said) = words(w, p.player.id) else { return };
    let school = p.college.map_or(String::new(), |c| format!(", {}", w.program_name(c)));
    let text = format!("Per league sources: {} ({}{school}). {said}", p.name, p.player.position);
    let loud = if p.cal.draft_read.is_some_and(|r| r.round == 1) { Loudness::Medium } else { Loudness::Small };
    let mut e = Event::new(d, Level::Nfl, CalKind::News, loud, text);
    if let Some(c) = p.college {
        e = e.program(c);
    }
    w.calendar.post(e);
}

/// The clubs whose doctors' word on him is out, and how many failed him.
pub fn heard(w: &World, id: u32) -> (usize, usize) {
    let of = || w.scouting.predraft.medicals.iter().filter(|m| m.player == id);
    (of().count(), of().filter(|m| m.failed).count())
}

/// What's out on him, in a sentence. None when nothing is.
pub fn words(w: &World, id: u32) -> Option<String> {
    let (all, failed) = heard(w, id);
    if all == 0 {
        return None;
    }
    let over = passed_over::injuries(&w.people[super::place(w, id)?]);
    let clubs = |n: usize| if n == 1 { "one club".to_string() } else { format!("{n} clubs") };
    Some(if failed == 0 {
        format!("Doctors at {} have a major concern over {over}.", clubs(all))
    } else if failed == all {
        format!("Doctors at {} failed him on his physical over {over}.", clubs(all))
    } else {
        let of_them = if failed == 1 { "one".to_string() } else { failed.to_string() };
        format!(
            "Doctors at {} have a major concern over {over}, and {of_them} of them failed him on his physical.",
            clubs(all)
        )
    })
}

/// What the news costs him with the public, in grade points.
pub fn price(w: &World, id: u32) -> f64 {
    let (all, failed) = heard(w, id);
    if all == 0 {
        return 0.0;
    }
    (FAILED_COST * failed as f64 + MAJOR_COST * (all - failed) as f64) / (all as f64 + DOUBT)
}
