//! People ask for your word (custom promises lane PW4,
//! `docs/design/custom-promises.md` section 8): a man whose top want a fact
//! in the catalogue can meet, and who doubts it, asks you in his one-on-one
//! ("Is Coach Smith staying?"), as he asks whether you're staying when your
//! name is in a job story (`talk_points::job_question`). Your promise is a
//! promise in your own words on that fact (`parts::make`), judged as any
//! other; straight, softened or dodged, it lands as any answer to his
//! question does. He asks once a year.
//!
//! Two asks, at a college seat:
//!
//! - **His position coach stays.** His development weighs with him at
//!   least as much as his snaps, or he's close to the man; and as he reads
//!   the world's odds of that man staying a year (`catalogue::stay`, by his
//!   savvy), he doubts it (`DOUBT`).
//! - **Nobody else at his spot this class.** A starter who wants his snaps
//!   most, with a man at his spot committed to you: he asks you not to
//!   bring in another (`Fact::Signings`, at most the men committed now).
//!
//! Every size here is Claude's, proposed, not confirmed.

use super::catalogue::{self, Fact};
use super::{Ctx, Draft, Mark};
use crate::player::PlayingTime;
use crate::world::World;
use crate::world::coach::Group;
use crate::world::folk::Team;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::wants::WantKind;
use crate::world::folk::talk_points::{Answer, Question};
use crate::world::folk::talks::PromiseTo;

/// He asks when the odds as he reads them are under this.
pub const DOUBT: f64 = 0.8;
/// Or when he's this close to the man (`bonds::close`), whatever his wants.
pub const CLOSE: f32 = 0.4;
/// He asks once in this many days.
pub const ONCE: i32 = 365;

/// What he asks your word on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// That his position coach (a coach index) stays through next season.
    CoachStays(usize),
    /// That you bring in nobody else at his spot this class: at most this
    /// many signings there, the men committed now.
    NoSigning(u8),
}

impl Ask {
    /// Its code in the scene and in `Mine::asked_word`.
    pub fn code(self) -> u8 {
        match self {
            Ask::CoachStays(_) => 1,
            Ask::NoSigning(_) => 2,
        }
    }

    /// Its key in a line bank part (`talk.point.ask.{key}`).
    pub fn key(self) -> &'static str {
        match self {
            Ask::CoachStays(_) => "coach_stays",
            Ask::NoSigning(_) => "no_signing",
        }
    }
}

/// His share of a want against his top want, 0-1.
fn want_share(w: &World, id: u32, k: WantKind) -> f32 {
    let wants = crate::world::folk::persona::wanting::raw(w, Them::Player(id));
    let top = wants.iter().map(|x| x.1).fold(0.0f32, f32::max).max(1e-3);
    wants.iter().filter(|x| x.0 == k).map(|x| x.1).sum::<f32>() / top
}

/// He asked this in the last year.
fn asked(w: &World, id: u32, code: u8) -> bool {
    w.folk.mine.asked_word.iter().any(|x| x.0 == id && x.1 == code && x.2.days_to(w.today) < ONCE)
}

/// He holds an open promise of yours on this fact (about this coach).
fn holds_word(w: &World, id: u32, f: Fact, about: Option<usize>) -> bool {
    w.folk.promises.iter().filter(|p| p.kept.is_none() && p.to == PromiseTo::Player(id)).any(|p| {
        p.shape.as_deref().is_some_and(|s| {
            s.parts.iter().any(|x| {
                // Told a coach would be gone, he holds no word that he stays.
                x.fact == f
                    && x.mark != Mark::Isnt
                    && about.is_none_or(|c| x.about == super::About::Coach(c as u32))
                    && x.done.is_none()
            })
        })
    })
}

/// What player `i` on your team would ask your word on today, if anything.
pub fn of(w: &World, i: usize) -> Option<Ask> {
    let Some(team @ Team::College(j)) = Team::seat(w) else { return None };
    let p = &w.people[i];
    if !team.roster(w).contains(&i) {
        return None;
    }
    let id = p.player.id;
    let me = w.career.as_ref().map(|k| k.coach);
    // His position coach.
    let g = Group::of(p.player.position);
    if let Some(k) = w.programs.get(j).and_then(|x| x.position_coaches[g as usize]).filter(|&k| Some(k) != me)
        && w.coaches.get(k).is_some_and(|c| c.job.is_some())
        && !asked(w, id, 1)
        && !holds_word(w, id, Fact::CoachJob, Some(k))
    {
        let cares = want_share(w, id, WantKind::Development) >= want_share(w, id, WantKind::Role)
            || crate::world::folk::bonds::close(w, id, Some(k)) >= CLOSE;
        if cares && super::read_likely(w, i, catalogue::stay(w, k)) < DOUBT {
            return Some(Ask::CoachStays(k));
        }
    }
    // Nobody else at his spot.
    let pos = p.player.position as u16;
    let committed = catalogue::commits(w, team, pos);
    if committed > 0
        && p.last_role == Some(PlayingTime::Starter)
        && want_share(w, id, WantKind::Role) >= 0.999
        && !asked(w, id, 2)
        && !holds_word(w, id, Fact::Signings, None)
    {
        return Some(Ask::NoSigning(committed.min(255) as u8));
    }
    None
}

/// The same ask read back from its code (the scene keeps the code; the
/// world hasn't moved between his question and your answer).
pub fn again(w: &World, i: usize, code: u8) -> Option<Ask> {
    let Some(team @ Team::College(j)) = Team::seat(w) else { return None };
    let pos = w.people[i].player.position;
    match code {
        1 => w.programs.get(j)?.position_coaches[Group::of(pos) as usize].map(Ask::CoachStays),
        2 => Some(Ask::NoSigning(catalogue::commits(w, team, pos as u16).min(255) as u8)),
        _ => None,
    }
}

/// He asked: kept a year.
pub fn mark(w: &mut World, id: u32, a: Ask) {
    let today = w.today;
    let m = &mut w.folk.mine.asked_word;
    m.retain(|x| x.2.days_to(today) < ONCE && !(x.0 == id && x.1 == a.code()));
    m.push((id, a.code(), today));
}

/// A coach's last name.
fn last(w: &World, k: usize) -> String {
    w.coaches.get(k).map_or_else(String::new, |c| crate::world::names::surname_of(&c.name).to_string())
}

/// His question and your four answers.
pub fn question(w: &World, i: usize, a: Ask) -> Question {
    const STRAIGHT: &str = "Honesty costs mood now and builds trust.";
    match a {
        Ask::CoachStays(k) => {
            let n = last(w, k);
            Question {
                key: a.key(),
                fallback: format!(
                    "Coach, can I ask you something? People are saying Coach {n} could be gone after this year. Is he going to be here next season?"
                ),
                answers: vec![
                    (
                        Answer::Straight,
                        "Honestly? Good coaches get calls. I can't tell you he'll be here.".into(),
                        STRAIGHT,
                    ),
                    (
                        Answer::Soften,
                        format!("Coach {n} loves it here. I wouldn't worry about it."),
                        "Easier to hear; he may hear more than you meant.",
                    ),
                    (
                        Answer::Promise,
                        format!("Coach {n} is your coach through next season. You have my word."),
                        "Logged: your word that he stays through next season. He sees it the day he leaves.",
                    ),
                    (Answer::Dodge, "That's between me and him.".into(), "He notices a dodge."),
                ],
            }
        }
        Ask::NoSigning(_) => {
            let spot = w.people[i].player.position.name();
            Question {
                key: a.key(),
                fallback: format!(
                    "I saw we got a commitment at {spot}. Are you bringing anybody else in at my spot, Coach?"
                ),
                answers: vec![
                    (
                        Answer::Straight,
                        "We're always going to recruit your spot. That's how it works.".into(),
                        STRAIGHT,
                    ),
                    (
                        Answer::Soften,
                        "The job's yours to lose. Nobody's taking it from you.".into(),
                        "Easier to hear; he may hear more than you meant.",
                    ),
                    (
                        Answer::Promise,
                        "Nobody else at your spot this class. You have my word.".into(),
                        "Logged: no more signings at his spot through next season, high school or portal.",
                    ),
                    (Answer::Dodge, "Let me worry about recruiting.".into(), "He notices a dodge."),
                ],
            }
        }
    }
}

/// Your promise on what he asked, as the builder makes it.
pub fn draft(w: &World, i: usize, a: Ask, words: &str) -> Draft {
    let (fact, about, arg, mark, n) = match a {
        Ask::CoachStays(k) => (Fact::CoachJob, k as u32, 0, Mark::Is, 0.0),
        Ask::NoSigning(n) => (Fact::Signings, 0, w.people[i].player.position as u16, Mark::AtMost, n as f32),
    };
    Draft {
        fact: fact.code(),
        about,
        arg,
        mark: Mark::ALL.iter().position(|m| *m == mark).unwrap_or(0) as u8,
        n,
        span: 1,
        words: words.to_string(),
        ..Draft::default()
    }
}

/// You give him your word on what he asked: a promise in your own words
/// on that fact. Returns the promise and its plain words.
pub fn promise(w: &mut World, i: usize, a: Ask, words: &str) -> Result<(usize, String), String> {
    let id = w.people[i].player.id;
    let c = Ctx { to: PromiseTo::Player(id), family: false };
    let d = draft(w, i, a, words);
    let k = super::make(w, &c, &d)?;
    Ok((k, w.folk.promises[k].shape.as_deref().map_or_else(String::new, |s| s.plain.clone())))
}

/// The facts his ask's line names (lane PW5's `promise.asks` parts): his
/// position coach as he says it ("Coach Reyes"), or his spot.
pub fn facts(w: &World, i: usize, a: Ask, f: &mut crate::world::folk::voice::Facts) {
    match a {
        Ask::CoachStays(k) => {
            f.set("pc", format!("Coach {}", last(w, k)));
        }
        Ask::NoSigning(_) => {
            f.set("spot", crate::world::folk::claims::words::spot(w.people[i].player.position));
        }
    }
}
