//! Your own suspension, whoever ruled it, as the Compliance screen shows it:
//! the NCAA's, your school's or your conference's (`suspension`, kept on the
//! case as a penalty), and a state association's or the league office's
//! (`association::Held`). A reader only: who sits is decided in those two.

use super::association::Out;
use super::suspension::{self, By};
use super::{Org, Penalty, your_org};
use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::folk::persona::makeup;

/// Where a suspension of yours stands today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    Now,
    Ahead,
    /// It covers a head coach at another level: it waits until you are one
    /// again.
    Waits,
    Served,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sitting {
    /// The case it came from; none for a file from before the associations
    /// kept cases.
    pub case: Option<u32>,
    pub stands: Stands,
    pub from: Date,
    /// The day you are back (none until you answer the Commission).
    pub back: Option<Date>,
    /// The last season an NCAA ruling waits for you.
    pub waits: Option<i32>,
    /// The games it was ruled at; none when it runs by days alone.
    pub games: Option<u8>,
    pub by: By,
    /// The man who has your games, or who will.
    pub interim: Option<usize>,
}

/// How long a suspension you served stays on the page.
const SERVED_DAYS: i32 = 365;

/// Your suspensions: running, ahead, waiting for you, and any you served in
/// the last year; the ones that hold you today first.
pub fn yours(w: &World) -> Vec<Sitting> {
    let Some(you) = makeup::your_coach(w) else { return Vec::new() };
    let today = w.today;
    let mut v: Vec<Sitting> = Vec::new();
    for (k, c) in w.infractions.cases.iter().enumerate() {
        for p in &c.penalties {
            let Penalty::Suspension { program, coach, games, interim, by, .. } = *p else { continue };
            if coach.map_or(w.programs[program].head_coach != Some(you), |c| c != you) {
                continue;
            }
            let Some(s) = suspension::span(w, c, p) else { continue };
            let stands = match () {
                _ if s.over => Stands::Served,
                _ if s.waits.is_some() => Stands::Waits,
                _ if s.from > today => Stands::Ahead,
                _ => Stands::Now,
            };
            v.push(Sitting {
                case: Some(k as u32),
                stands,
                from: s.from,
                back: s.back,
                waits: s.waits,
                games: (games != suspension::UNTIL_HE_ANSWERS).then_some(games),
                by,
                // The man you named, else the one the staff would put
                // there: he takes the sideline the first day you're barred.
                interim: interim.or_else(|| {
                    let at = suspension::head_at(w, you).unwrap_or(program);
                    (!s.over).then(|| crate::world::staff::interim(w, at)).flatten()
                }),
            });
        }
    }
    // An association's or the league's reaches no college sideline.
    if !matches!(your_org(w), Some(Org::Program(_))) {
        let held = w.infractions.held.coaches.iter().filter(|x| x.coach == you);
        v.extend(held.map(|&Out { from, until, games, case, .. }| Sitting {
            case: ((case as usize) < w.infractions.cases.len()).then_some(case),
            stands: if today < until { Stands::Now } else { Stands::Served },
            from,
            back: Some(until),
            waits: None,
            games: Some(games),
            by: By::Ruling,
            interim: None,
        }));
        // A pitch that came out in a file from before the associations' cases.
        if let (Some(Org::School(_)), Some(d)) = (your_org(w), w.scouting.pitches.suspended)
            && today < d
        {
            v.push(Sitting {
                case: None,
                stands: Stands::Now,
                from: today,
                back: Some(d),
                waits: None,
                games: None,
                by: By::Ruling,
                interim: None,
            });
        }
    }
    v.retain(|s| s.stands != Stands::Served || s.back.is_some_and(|d| d.add(SERVED_DAYS) > today && d <= today));
    v.sort_by_key(|s| (s.stands as u8, std::cmp::Reverse(s.back)));
    v
}

/// The man who has your team's games while you sit today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leads {
    Coach(usize),
    /// One of your high school's teachers, by his key.
    Teacher(u64),
}

/// Who leads your team's games today in your place, by the same rule that
/// credits them (`led`); none when you have them yourself, or nobody is
/// left to name.
pub fn leads(w: &World) -> Option<Leads> {
    let e = match your_org(w)? {
        Org::Program(p) => Employer::College(p),
        Org::Club(t) => Employer::Nfl(t),
        Org::School(h) => Employer::HighSchool(h),
    };
    let (head, man) = crate::world::led::stand_in(w, e)?;
    if makeup::your_coach(w) != Some(head) {
        return None;
    }
    match (man, e) {
        (Some(c), _) => Some(Leads::Coach(c)),
        (None, Employer::HighSchool(_)) => crate::world::hs_assistants::longest(w).map(|a| Leads::Teacher(a.key())),
        _ => None,
    }
}

/// Whether your own suspension bars you from the job's duties on day `d`,
/// and not only from the games:
/// - **College**: the NCAA's and a school's own take every coaching duty
///   from the first game missed to the last: the facility, practice, film,
///   recruiting, meetings and any contact with staff or players. A
///   conference's takes the games' days (`suspension::bars`).
/// - **The NFL**: no contact with the club the whole time (Payton, Loomis
///   and Vitt in 2012).
/// - **High school**: a few games take the games, practice allowed (Lehi,
///   2025); a year takes everything (D.H. Conley; Millard South, 2025).
pub fn barred(w: &World, d: Date) -> bool {
    let Some(you) = makeup::your_coach(w) else { return false };
    match your_org(w) {
        Some(Org::Program(p)) => {
            w.programs[p].head_coach == Some(you)
                && suspension::of_season(w, w.dates.season).iter().any(|s| s.at == p && suspension::bars(w, s, d))
        }
        Some(Org::Club(_)) => w.infractions.held.coach_out(you, d),
        Some(Org::School(h)) => {
            if w.high_schools[h].coach != Some(you) {
                return false;
            }
            let held = &w.infractions.held.coaches;
            let mine = |x: &&Out| x.coach == you && x.from <= d && d < x.until;
            let game = || w.hs_fixtures(h).iter().any(|f| f.date == d);
            held.iter().filter(mine).any(|x| x.barred() || game())
                || w.scouting.pitches.suspended.is_some_and(|until| d < until) && game()
        }
        None => false,
    }
}

/// Whether your suspension takes a stretch of days today and not only your
/// games (`barred` on a neighbouring day too): your front office or acting
/// head coach has your roster until you're back. A game-day ban leaves the
/// week yours, so nothing has to be handed over.
pub fn stretch(w: &World) -> bool {
    let d = w.today;
    barred(w, d) && (barred(w, d.add(-1)) || barred(w, d.add(1)))
}

/// The first day after today that your suspension doesn't bar you, within a
/// year and more.
pub fn back_from(w: &World) -> Option<Date> {
    (1..=400).map(|k| w.today.add(k)).find(|&d| !barred(w, d))
}

/// Whether your team's games go on without you today: your college
/// suspension bars the day, or a ruling of the league's or your state's
/// association holds you.
pub fn off_the_sideline(w: &World) -> bool {
    match your_org(w) {
        Some(Org::Program(_)) => barred(w, w.today),
        Some(Org::Club(_)) => makeup::your_coach(w).is_some_and(|c| w.infractions.held.coach_out(c, w.today)),
        Some(Org::School(h)) => w.high_schools[h].coach == makeup::your_coach(w) && super::association::head_out(w, h),
        _ => false,
    }
}
