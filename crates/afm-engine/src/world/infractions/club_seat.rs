//! Your part at an NFL club (infractions lane IF8): what you do when the
//! league office looks into your club, and after its ruling. The same scene
//! kind as the college's (`Kind::Compliance`, `yours`), with your owner
//! across.
//!
//! - **The league asks** (`ANSWER`): it opened an investigation and sits
//!   down with you. You tell it what you know, or deny it. What you admit is
//!   proven; a denial it proves false is its own violation
//!   (`R::NflFalseAnswer`) and can cost you games. The men it asks after you
//!   answer as they would.
//! - **The ruling** (`RULING`): the club accepts it or appeals to the
//!   commissioner, who made it. Your owner's trust falls by your part in it.
//!
//! A club's own office reports what it finds by itself, so nothing is
//! brought to you first. A fine with no pick only tells you. Every size is
//! proposed, not confirmed.

use super::case::{self, Stage};
use super::yours::{self, Said};
use super::{Act, Org, Party, Penalty, coach_of, league};
use crate::calendar::infractions::RuleId as R;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::cast::{self, CastRef};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::office as office_talk;
use crate::world::folk::scene::{self, Kind, Scene, Who};

/// The moments (`Scene.b`), after the high school's (`school_seat`).
/// The league wants your answer (`Scene.a`: the case).
pub const ANSWER: u64 = 21;
/// The ruling: accept it or appeal (`Scene.a`: the case).
pub const RULING: u64 = 22;

/// Whether a moment is one of a club's.
pub(super) fn mine(b: u64) -> bool {
    matches!(b, ANSWER | RULING)
}

/// Your owner's trust after a ruling, at your whole part in it (proposed,
/// not confirmed).
const TRUST: f32 = 0.16;

/// Your owner, across from you in every one of these.
pub(super) fn owner(w: &World, team: Team) -> Them {
    office_talk::cast_them(w, CastRef::new(team, cast::boss_role(team), 0))
}

fn owner_name(w: &World, team: Team) -> String {
    crate::world::folk::persona::talk::channels::name(w, owner(w, team))
}

fn scene_for(w: &World, t: usize, b: u64, c: u32, title: &str) -> Scene {
    let team = Team::Nfl(t);
    let mut s = Scene::new(Kind::Compliance, w.today, title);
    s.b = b;
    s.a = c as u64;
    s.stops = false;
    s.team = Some(team);
    s.place = "The owner's office".into();
    s.who.push(Who::Cast(CastRef::new(team, cast::boss_role(team), 0).token()));
    s
}

/// A club's act as your owner says it, without the full stop.
pub(super) fn act_words(w: &World, a: &Act) -> Option<String> {
    let who = yours::party_words(w, a.by);
    let own = a.what.first().map(|x| x.trim_end_matches('.'));
    let man = a.other.map(|p| yours::party_words(w, p));
    Some(match (a.rule, own, man) {
        (R::NflTampering, Some(x), Some(man)) if x == league::UNDER_CONTRACT => {
            format!("{who} talked to {man} while he was under contract with another club")
        }
        (R::NflTampering, _, Some(man)) if matches!(a.other, Some(Party::Coach(_))) => {
            format!("{who} talked to {man} before his old club's season allowed it")
        }
        (R::NflTampering, _, Some(man)) => format!("{who} talked terms with {man} before the window opened"),
        (R::NflTampering, _, None) => format!("{who} talked terms before the window opened"),
        (R::CapAndContracts, _, _) if a.willful => format!("{who} kept pay off the cap by a side deal"),
        (R::CapAndContracts, _, _) => format!("{who} made an error in the payroll books"),
        (R::NflPracticeLimits, Some(x), _) => {
            format!("{who} broke the practice rules: {}", crate::text::lower_first(x))
        }
        (R::NflPracticeLimits, None, _) => format!("{who} ran practice past the league's limits"),
        (R::InjuryReport, _, _) => format!("{who} left a hurt starter off the injury report"),
        (R::NflGambling, Some(x), _) => format!("{who} placed {x}"),
        (R::GameIntegrity | R::NflFalseAnswer, Some(x), _) => format!("{who} {x}"),
        (R::NflFalseAnswer, None, _) => format!("{who} kept a violation from the league"),
        _ => return None,
    })
}

// --- The league asks -------------------------------------------------------------------------

/// The league opened an investigation at your club: it wants your answer.
pub(super) fn opened(w: &mut World, c: u32) {
    if !yours::plays(w, c) {
        return;
    }
    let Org::Club(t) = w.infractions.cases[c as usize].at else { return };
    let s = scene_for(w, t, ANSWER, c, "The league office asks about your club");
    scene::add(w, s);
}

/// Your club's case while it still waits for your answer.
fn asked(w: &World, s: &Scene) -> Option<(u32, usize)> {
    let c = s.a as u32;
    let x = w.infractions.cases.get(c as usize)?;
    let Org::Club(t) = x.at else { return None };
    let open = x.steps.as_ref().is_some_and(|y| y.stage == Stage::Investigation);
    (open && yours::plays(w, c) && yours::yours(w, c).is_none_or(|y| y.said.is_none())).then_some((c, t))
}

fn open_answer(w: &mut World, s: &mut Scene) {
    let Some((c, t)) = asked(w, s) else {
        s.narrate("The league has moved on.");
        return s.end();
    };
    let name = owner_name(w, Team::Nfl(t));
    let x = &w.infractions.cases[c as usize];
    let (how, acts) = (x.how.clone(), x.acts.clone());
    s.them(
        &name,
        format!(
            "Coach, the league office called me. It's looking into {} at our club, after {}. Its investigators want to sit down with you.",
            yours::case_words(w, c),
            crate::text::lower_first(&how)
        ),
        None,
    );
    for &k in acts.iter().take(4) {
        let line = yours::act_words(w, &w.infractions.acts[k as usize]);
        s.narrate(format!("{line}."));
    }
    let knew = acts.iter().any(|&k| yours::you_knew(&w.infractions.acts[k as usize]));
    s.them(&name, "What are you going to tell them?", None);
    s.pick(
        811,
        if knew { "\"What happened. All of it.\"" } else { "\"What I know: I had no part in it.\"" },
        "Tell the truth",
        "calm",
        if knew {
            "What you did or knew is proven by your own word."
        } else {
            "The league weighs what the others tell it."
        },
    );
    if knew {
        s.pick(
            812,
            "\"That there's nothing to it.\"",
            "Deny it",
            "sly",
            "If the league proves it anyway, the false answer is its own violation: a heavier ruling, and games for you.",
        );
    }
}

fn answer_answer(w: &mut World, s: &mut Scene, code: u32) {
    let Some((c, _)) = asked(w, s) else { return s.end() };
    yours::yours_mut(w, c).said = Some(if code == 812 { Said::Denied } else { Said::Truth });
    s.outcome.push(
        if code == 812 {
            "You tell the investigators there is nothing to it."
        } else {
            "You sit down with the investigators and tell them what you know."
        }
        .into(),
    );
    s.end();
}

// --- After it ------------------------------------------------------------------------------------

fn tell(w: &mut World, text: String, loud: bool) {
    let today = w.today;
    crate::world::front_office::tell(w, today, text, loud);
}

/// Nothing could be proven at your club.
pub(super) fn cleared(w: &mut World, c: u32) {
    if w.infractions.cases[c as usize].yours {
        let text = format!(
            "The league office closed its look at your club over {}: nothing could be proven.",
            yours::case_words(w, c)
        );
        tell(w, text, false);
    }
}

/// A ruling that isn't yours to appeal: told, with your owner's trust.
pub(super) fn told(w: &mut World, c: u32) {
    let x = &w.infractions.cases[c as usize];
    if !x.yours {
        return;
    }
    let text = format!(
        "The league office ruled on your club over {}, after {}. {}",
        yours::case_words(w, c),
        crate::text::lower_first(&x.how),
        x.ruling
    );
    trust(w, c);
    tell(w, text, false);
}

/// How much of a ruling is yours, 0-1: a lie all of it, your own act most,
/// one you knew of half, one of your staff's a fifth, the front office's
/// none.
fn part(w: &World, c: u32) -> f32 {
    let mut p: f32 = 0.0;
    for &k in &w.infractions.cases[c as usize].acts {
        let a = &w.infractions.acts[k as usize];
        p = p.max(match a.by {
            Party::You if a.rule == R::NflFalseAnswer => 1.0,
            // A week past the practice rules or a name left off the report
            // costs a fine; the owner shrugs at most of it.
            Party::You if matches!(a.rule, R::NflPracticeLimits | R::InjuryReport) => 0.25,
            Party::You => 0.8,
            _ if case::head_part(w, a) => 0.5,
            Party::Coach(_) | Party::Aide(_, super::Aide::Analyst | super::Aide::Equipment) => 0.2,
            _ => 0.0,
        });
    }
    p
}

fn trust(w: &mut World, c: u32) {
    let Org::Club(t) = w.infractions.cases[c as usize].at else { return };
    let d = -TRUST * part(w, c);
    // The boss's trust is your own; an assistant's boss is the head coach.
    if d < 0.0 && yours::plays(w, c) {
        let boss = crate::world::folk::boss::boss(w, Team::Nfl(t)).key();
        w.folk.mine.nudge(boss, d);
    }
}

/// The ruling at your club: your owner's trust, and your meeting on whether
/// to appeal.
pub(super) fn decided(w: &mut World, c: u32) {
    let Org::Club(t) = w.infractions.cases[c as usize].at else { return };
    trust(w, c);
    let mut s = scene_for(w, t, RULING, c, "The league office rules on your club");
    s.stops = true;
    scene::add(w, s);
}

/// Your club's ruling while the days to appeal run.
fn ruled(w: &World, s: &Scene) -> Option<u32> {
    let c = s.a as u32;
    let x = w.infractions.cases.get(c as usize)?;
    let open = x.steps.as_ref().is_some_and(|t| t.stage == Stage::Decided && t.appeal.is_none());
    (open && w.infractions.open.contains(&c)).then_some(c)
}

fn open_ruling(w: &mut World, s: &mut Scene) {
    let c = s.a as u32;
    let Some(x) = w.infractions.cases.get(c as usize) else { return s.end() };
    let Org::Club(t) = x.at else { return s.end() };
    let me = crate::world::folk::persona::makeup::your_coach(w);
    // It is read to you, so your own name in it is "you".
    let mut ruling = x.ruling.clone();
    if let Some(m) = me {
        for verb in ["suspended", "fined"] {
            ruling = ruling.replace(&format!("{} {verb}", w.coaches[m].name), &format!("you {verb}"));
        }
    }
    let out = x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { coach, .. } if coach_of(w, *coach) == me));
    let name = owner_name(w, Team::Nfl(t));
    s.them(&name, format!("The league's ruling is in. {ruling}"), None);
    if out {
        s.narrate("While you are suspended, your best coordinator runs the games. The week is still yours.");
    }
    if ruled(w, s).is_none() {
        s.narrate("The days to appeal have passed.");
        return s.end();
    }
    s.them(&name, "We can appeal, but the man who hears it is the commissioner, and it's his ruling. Do we?", None);
    s.pick(821, "\"We take it and move on.\"", "Accept it", "calm", "It stands as it is.");
    s.pick(
        822,
        "\"We appeal.\"",
        "Appeal",
        "firm",
        "He hears it within three weeks and upholds most of his own rulings. When he moves, a pick becomes one a round later, games are cut in half and the fine comes down. The thinner the proof, the better the chance.",
    );
}

fn answer_ruling(w: &mut World, s: &mut Scene, code: u32) {
    let Some(c) = ruled(w, s) else { return s.end() };
    if code == 822 {
        league::appealed(w, c);
        let day = w.infractions.cases[c as usize].steps.as_ref().and_then(|x| x.appeal).map(|x| x.hearing);
        let when = day.map_or(String::new(), |d| format!(" on {}", crate::calendar::text::date_words(d)));
        s.outcome.push(format!("The club appeals. The commissioner hears it{when}."));
    } else {
        case::close_out(w, c);
        s.outcome.push("The club accepts the ruling.".into());
    }
    s.end();
}

/// The commissioner's answer on your club's appeal.
pub(super) fn heard(w: &mut World, c: u32, words: &str) {
    if w.infractions.cases[c as usize].yours {
        tell(w, words.to_string(), true);
    }
}

// --- The scenes ---------------------------------------------------------------------------------------

pub(super) fn open(w: &mut World, s: &mut Scene) {
    match s.b {
        ANSWER => open_answer(w, s),
        _ => open_ruling(w, s),
    }
}

pub(super) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    match s.b {
        ANSWER => answer_answer(w, s, code),
        _ => answer_ruling(w, s, code),
    }
}

/// Not answered in time: you sit down with the club's lawyers and answer
/// what is asked; a ruling stands.
pub(super) fn hand(w: &mut World, s: &mut Scene) {
    match s.b {
        ANSWER => {
            if let Some((c, _)) = asked(w, s) {
                yours::yours_mut(w, c).said = Some(Said::Truth);
                s.outcome.push("You sat down with the club's lawyers beside you and answered what was asked.".into());
            }
        }
        _ => {
            if let Some(c) = ruled(w, s) {
                case::close_out(w, c);
                s.outcome.push("The club accepts the ruling.".into());
            }
        }
    }
}

/// The words a handoff shows (`yours::hand_words`).
pub(super) fn hand_words(b: u64) -> [&'static str; 5] {
    match b {
        ANSWER => [
            "Sit with the club's lawyers",
            "You answer the league's questions with the club's lawyers beside you.",
            "Your own answer to the league.",
            "Your answer",
            "What the league hears from you before it rules.",
        ],
        _ => [
            "Accept the ruling",
            "The club accepts the ruling. No appeal.",
            "Whether the club appeals to the commissioner.",
            "Your appeal",
            "Accept it, or take it to the commissioner.",
        ],
    }
}
