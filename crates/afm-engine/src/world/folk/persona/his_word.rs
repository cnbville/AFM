//! His word to you (talk direction items 18 and 20, lane TD8).
//!
//! - **A deal can ask something back** (item 18): "the OC job is yours if
//!   the kid comes with you" is one deal. The turn weighs it as one
//!   (`talk::mod`, the offer's `back`): the job's worth to him counts for
//!   the ask, and a man who'll take the job but not the condition says so.
//!   It stays an unwritten condition, never a clause in his contract: what
//!   he agreed to is kept here as his word, checked on its fact (the kid
//!   commits or signs with you), and whether he delivered is on his card in
//!   your next talk with him (`words`, read by `talk::between`).
//! - **Ask him to bring them** (item 20): a coach you're hiring from
//!   another college, asked to bring the kids he recruited there (all of
//!   them, or one by name), answers by item 16's weighing. His yes is kept
//!   until he's hired; once he's on your staff, his push adds to each kid's
//!   pull toward following him (`push`, read by `follow_recruiter::hired`),
//!   by his recruiting and their bond, up to `PUSH`. A man low on loyalty
//!   and high on ambition may start working them before he leaves, and his
//!   school can find out and let him go (`give`).
//!
//! Only a word on a fact the world keeps is kept: a kid by name, or his
//! commits as a group. Every size here is Claude's, proposed, not
//! confirmed.

use super::Them;
use super::makeup::{self, Makeup};
use super::terms::Request;
use crate::calendar::Date;
use crate::world::folk::person;
use crate::world::{Stage, World};

/// His push on a kid's pull toward following him, at its most (item 20's
/// size, proposed, not confirmed).
pub const PUSH: f64 = 0.1;
/// A word waits this long for his hire; after it, the deal was never made.
pub const PENDING_DAYS: i32 = 30;
/// A word is judged by this many days after his hire at the latest: past
/// it, a kid who hasn't come hasn't come.
pub const KEEP_DAYS: i32 = 400;
/// The odds a driven, disloyal man starts working his kids before he
/// leaves, at the ends of ambition and loyalty.
pub const EARLY: f64 = 0.5;
/// The odds his school finds out when he does, for a man of middling
/// care; a careful, professional one hides it better.
pub const FOUND: f64 = 0.35;

/// His word kept.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Word {
    /// The coach (a coach index).
    pub coach: u32,
    /// The day he gave it.
    pub day: Date,
    /// What he said he'd do.
    pub what: Request,
    /// A condition of a deal you made with him, not a favour on its own.
    #[serde(default)]
    pub deal: bool,
    /// He started working them before he left.
    #[serde(default)]
    pub early: bool,
    /// The kids it is judged on (set at his hire for his commits as a
    /// group).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kids: Vec<u32>,
    /// The day he was hired onto your staff; none while it waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hired: Option<Date>,
    /// Judged: kept or not, with the kids who came.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub landed: Vec<u32>,
}

/// The kid an ask is judged on, when it is one the world can check: a kid
/// by name, or (`Some(None)`) a coach's commits as a group.
pub fn kid_of(r: &Request) -> Option<Option<u32>> {
    match *r {
        Request::Bring(k) => Some(k),
        Request::Recruit(k) | Request::Host(k) | Request::Steer(k) | Request::Target(k) => Some(Some(k)),
        _ => None,
    }
}

/// A coach at another college, the job's his to leave.
fn at_a_college(w: &World, c: usize) -> Option<usize> {
    match w.coaches.get(c)?.job?.employer {
        crate::world::coach::Employer::College(p) => Some(p),
        _ => None,
    }
}

/// He gave you his word (a yes to an ask, or a deal's condition you made
/// real): kept to be judged once he's hired. Asked to bring his kids
/// before the deal is made, a driven, disloyal man may start now, and his
/// school can find out and let him go. Returns what happened, for the
/// scene.
pub fn give(w: &mut World, coach: usize, r: &Request, deal: bool) -> Vec<String> {
    let mut out = Vec::new();
    let Some(kid) = kid_of(r) else { return out };
    let today = w.today;
    let him = Them::Coach(coach);
    w.folk.live.persona.words.retain(|x| !(x.coach == coach as u32 && x.what == *r && x.hired.is_none()));
    let mut word = Word {
        coach: coach as u32,
        day: today,
        what: r.clone(),
        deal,
        early: false,
        kids: Vec::new(),
        hired: None,
        kept: None,
        landed: Vec::new(),
    };
    if let Some(k) = kid {
        word.kids.push(k);
    }
    let bring = matches!(r, Request::Bring(_));
    if bring
        && !deal
        && let Some(from) = at_a_college(w, coach)
    {
        let m = makeup::makeup(w, him);
        let lean = (Makeup::z(m.ambition) - Makeup::z(m.loyalty)).max(0.0);
        let early = EARLY * lean.min(1.0);
        let salt = 0x7D8_0001 ^ today.0 as u64;
        if crate::world::front_office::key(w, salt, coach as u64) < early {
            word.early = true;
            let name = w.coaches[coach].name.clone();
            let school = w.programs[from].real_name.clone();
            let found =
                (FOUND - 0.1 * Makeup::z(m.professionalism) - 0.1 * Makeup::z(m.honesty).min(0.0)).clamp(0.1, 0.6);
            if crate::world::front_office::key(w, salt ^ 0x2, coach as u64) < found {
                // His school found out: it lets him go today, and the kids
                // he recruited weigh him as they would a man who left.
                crate::world::follow_recruiter::leaving(w, coach);
                crate::world::staff::leave(w, coach, "fired for cause");
                out.push(format!(
                    "{school} found out {name} was working its commits for you before he left. They let him go today."
                ));
            } else {
                out.push(format!("{name} starts working his {school} commits for you before he leaves."));
            }
        }
    }
    w.folk.live.persona.words.push(word);
    out
}

/// His push on one kid's pull toward following him to your school (item
/// 20): only for a kid his word to you covers, while it waits on his hire.
/// By his recruiting and their bond (how long the kid has been his
/// commit), up to `PUSH`; a man who started early has worked him already.
pub(crate) fn push(w: &World, coach: usize, kid: u32, i: usize) -> f64 {
    let today = w.today;
    let Some(x) = w.folk.live.persona.words.iter().find(|x| {
        x.coach == coach as u32
            && x.hired.is_none()
            && x.day.days_to(today) <= PENDING_DAYS
            && match x.what {
                Request::Bring(None) => true,
                Request::Bring(Some(k)) => k == kid,
                _ => false,
            }
    }) else {
        return 0.0;
    };
    let skill = ((w.coaches[coach].measured().recruiting() - 1.0) / 19.0).clamp(0.0, 1.0);
    let bond = if x.early {
        1.0
    } else {
        w.people[i].cal.commit.map_or(0.5, |c| (c.1.days_to(today) as f64 / 365.0).clamp(0.0, 1.0))
    };
    PUSH * (0.5 * skill + 0.5 * bond)
}

/// He's hired (`follow_recruiter::hired`): his words to you start to be
/// judged, on the kids who weighed him today and those who came. A word to
/// your school that he took a job elsewhere in place of is dropped.
pub(crate) fn hired(w: &mut World, coach: usize, yours: bool, weighed: &[u32], came: &[u32]) {
    if w.folk.live.persona.words.is_empty() {
        return;
    }
    let today = w.today;
    let words = &mut w.folk.live.persona.words;
    words.retain(|x| !(x.coach == coach as u32 && x.hired.is_none() && !yours));
    for x in words.iter_mut().filter(|x| x.coach == coach as u32 && x.hired.is_none()) {
        x.hired = Some(today);
        if matches!(x.what, Request::Bring(None)) {
            x.kids = weighed.to_vec();
        }
        x.landed = x.kids.iter().copied().filter(|k| came.contains(k)).collect();
        if !x.landed.is_empty() {
            x.kept = Some(true);
        }
    }
    // Commits he had none of: nothing to judge.
    words.retain(|x| !(x.coach == coach as u32 && x.hired == Some(today) && x.kids.is_empty()));
}

/// Where a kid stands for your school: 1 with you (committed, signed or on
/// your roster), -1 gone elsewhere (signed or playing at another college,
/// or out of football's pool), 0 still deciding.
fn stands(w: &World, kid: u32, prog: usize) -> i8 {
    let Some(i) = person(w, kid) else { return -1 };
    let p = &w.people[i];
    if p.cal.signed.as_ref().is_some_and(|s| s.program == prog)
        || p.cal.commit.is_some_and(|c| c.0 == prog)
        || p.college == Some(prog)
    {
        return 1;
    }
    let gone =
        p.cal.signed.is_some() || p.college.is_some() || !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool);
    if gone { -1 } else { 0 }
}

/// Each day: a word waiting on a hire that never came lapses; a word kept
/// open is judged on its kids: kept the day one comes, broken once every
/// one has gone elsewhere or its time has run out.
pub(crate) fn day(w: &mut World) {
    if w.folk.live.persona.words.is_empty() {
        return;
    }
    let today = w.today;
    w.folk.live.persona.words.retain(|x| x.hired.is_some() || x.day.days_to(today) <= PENDING_DAYS);
    let Some(prog) = crate::world::ground::staff::seat_program(w) else { return };
    let open: Vec<usize> = (0..w.folk.live.persona.words.len())
        .filter(|&k| {
            let x = &w.folk.live.persona.words[k];
            x.hired.is_some() && x.kept.is_none()
        })
        .collect();
    for k in open {
        let x = w.folk.live.persona.words[k].clone();
        let reads: Vec<(u32, i8)> = x.kids.iter().map(|&kid| (kid, stands(w, kid, prog))).collect();
        let came: Vec<u32> = reads.iter().filter(|r| r.1 == 1).map(|r| r.0).collect();
        let x = &mut w.folk.live.persona.words[k];
        if !came.is_empty() {
            x.landed = came;
            x.kept = Some(true);
        } else if reads.iter().all(|r| r.1 == -1) || x.hired.is_some_and(|h| h.days_to(today) > KEEP_DAYS) {
            x.kept = Some(false);
        }
    }
}

/// What he gave you his word on, in your words to him (second person, for
/// his card's history with you).
fn about(w: &World, x: &Word) -> String {
    let named = |k: u32| person(w, k).map_or_else(|| "the kid".into(), |i| w.people[i].name.clone());
    match x.what {
        Request::Bring(None) => "you'd bring your commits with you".into(),
        Request::Bring(Some(k)) => format!("you'd bring {} with you", named(k)),
        Request::Recruit(k) | Request::Host(k) | Request::Steer(k) | Request::Target(k) => {
            format!("you'd get {} to come", named(k))
        }
        _ => "you'd do what he asked".into(),
    }
}

/// His word to you for your screens (`holds::between`): the day he gave
/// it, what he said he'd do and whether he did.
pub fn to_you(w: &World, coach: usize) -> Vec<(Date, String, Option<bool>)> {
    let his = |x: &&Word| x.coach == coach as u32;
    let said = |x: &Word| format!("He gave you his word that {}", crate::world::pronoun::turn(&about(w, x)));
    w.folk.live.persona.words.iter().filter(his).map(|x| (x.day, said(x), x.kept)).collect()
}

/// His history of words with you, for his card (item 18: whether he
/// delivered colours your next talk with him).
pub fn words(w: &World, coach: usize) -> Vec<String> {
    w.folk
        .live
        .persona
        .words
        .iter()
        .filter(|x| x.coach == coach as u32)
        .map(|x| {
            let what = about(w, x);
            let deal = if x.deal { " as part of the deal for your job" } else { "" };
            match x.kept {
                Some(true) => format!("You gave the coach your word{deal} that {what}, and you delivered"),
                Some(false) => format!("You gave the coach your word{deal} that {what}, and you didn't deliver"),
                None if x.hired.is_some() => {
                    format!("You gave the coach your word{deal} that {what}; it isn't settled yet")
                }
                None => format!("You gave the coach your word{deal} that {what}"),
            }
        })
        .collect()
}
