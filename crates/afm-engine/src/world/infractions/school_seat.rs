//! Your part at a high school (infractions lane IF7): what you do when your
//! principal brings you a rule broken at your school, when the state
//! association asks about it, and after its ruling. The same scene kind as
//! the college's (`Kind::Compliance`, `yours`), with your principal across.
//!
//! - **A break at your school** (`BRING`): the athletic office found it. You
//!   report it, report it and hold the boy out, handle it inside or sit on
//!   it; hidden, it is its own violation (`R::HsFalseReport`) if it comes
//!   out. Not answered, the athletic director reports it.
//! - **The association asks** (`ANSWER`): it opened a case and wants the
//!   school's written answer, yours. You tell it what happened, tell it and
//!   sit the boy until it rules (the days count), or deny it. What you
//!   admit is proven; a denial it proves false is its own violation.
//! - **The ruling** (`RULING`): you accept it or appeal to the board. Your
//!   principal's trust falls by your part in it.
//!
//! A slip's letter only tells you. Every size is proposed, not confirmed.

use super::association;
use super::case::{self, Stage};
use super::yours::{self, Said};
use super::{Act, Channel, Org, Party, Penalty, Verdict, coach_of};
use crate::calendar::Date;
use crate::calendar::infractions::{self as book, RuleId as R};
use crate::world::folk::Team;
use crate::world::folk::cast::{self, CastRef};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::office as office_talk;
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::{Stage as Life, World};

/// The moments (`Scene.b`), after the college's (`yours`).
/// Your principal brings you a break (`Scene.a`: the lead).
pub const BRING: u64 = 11;
/// The association asks for your written answer (`Scene.a`: the case).
pub const ANSWER: u64 = 12;
/// The ruling: accept it or appeal (`Scene.a`: the case).
pub const RULING: u64 = 13;

/// Whether a moment is one of a high school's.
pub(super) fn mine(b: u64) -> bool {
    matches!(b, BRING | ANSWER | RULING)
}

// --- Sizes (proposed, not confirmed) ------------------------------------------------

/// Your principal's trust after a ruling, at your whole part in it, and
/// what your own report wins back.
const TRUST: f32 = 0.16;
const TRUST_REPORTED: f32 = 0.04;
/// Games you hold the boy out when you handle it inside.
const INSIDE_GAMES: u8 = 2;

// --- People ------------------------------------------------------------------------------

/// Your principal, across from you in every one of these.
pub(super) fn principal(w: &World, team: Team) -> Them {
    office_talk::cast_them(w, CastRef::new(team, cast::boss_role(team), 0))
}

fn principal_name(w: &World, team: Team) -> String {
    crate::world::folk::persona::talk::channels::name(w, principal(w, team))
}

fn scene_for(w: &World, h: usize, b: u64, a: u64, title: &str) -> Scene {
    let team = Team::High(h);
    let mut s = Scene::new(Kind::Compliance, w.today, title);
    s.b = b;
    s.a = a;
    s.stops = false;
    s.team = Some(team);
    s.place = "The principal's office".into();
    s.who.push(Who::Cast(CastRef::new(team, cast::boss_role(team), 0).token()));
    s
}

/// The boy a break is about, while he is at your school.
fn boy(w: &World, a: &Act, h: usize) -> Option<(u32, String)> {
    let Some(Party::Player(id)) = a.other else { return None };
    let p = &w.people[w.person_at(id)?];
    (p.stage == Life::HighSchool && p.hs == h).then(|| (id, p.name.clone()))
}

/// The first boy in a case who is still at your school.
fn case_boys(w: &World, c: u32, h: usize) -> Vec<(u32, String)> {
    let mut v: Vec<(u32, String)> = Vec::new();
    for &k in &w.infractions.cases[c as usize].acts {
        if let Some(x) = boy(w, &w.infractions.acts[k as usize], h)
            && !v.iter().any(|y| y.0 == x.0)
        {
            v.push(x);
        }
    }
    v
}

fn names(v: &[(u32, String)]) -> String {
    crate::world::folk::claims::words::list(&v.iter().map(|x| x.1.clone()).collect::<Vec<_>>())
}

/// Holds a boy out of your games until a day.
fn hold(w: &mut World, id: u32, h: usize, until: Date) {
    let why = "held out by the school while his eligibility is looked into".to_string();
    crate::world::folk::rules::sit(w, id, until, why, Some(Team::High(h)));
}

/// An undue influence act's own words with the boy's name in them.
fn own_words(x: &str, boy: &str) -> String {
    x.replace("his family", &format!("{boy}'s family")).replace("talked him into", &format!("talked {boy} into"))
}

/// A high school act as your principal says it, without the full stop.
pub(crate) fn act_words(w: &World, a: &Act) -> Option<String> {
    let who = yours::party_words(w, a.by);
    let boy = match (a.other, a.by) {
        (Some(p @ Party::Player(_)), _) => yours::party_words(w, p),
        (_, Party::Family(id)) => yours::party_words(w, Party::Player(id)),
        _ => "a boy".into(),
    };
    let own = a.what.first().map(|x| x.trim_end_matches('.'));
    Some(match (a.rule, own) {
        (R::UndueInfluence, Some(x)) => format!("{who} {}", own_words(x, &boy)),
        (R::UndueInfluence, None) => format!("{who} talked {boy} into transferring to play here"),
        (R::ResidencyFraud, _) => format!("{boy}'s family gave an address in the district they don't live at"),
        (R::HsIneligiblePlayer, Some(x)) => format!("{boy} played when he wasn't eligible: {x}"),
        (R::HsIneligiblePlayer, None) => format!("{boy} played when he wasn't eligible"),
        (R::HsPracticeDates, Some(x)) => format!("{who} ran {x}"),
        (R::HsPracticeDates, None) => format!("{who} ran practice past the state's rules"),
        (R::HsFalseReport, Some(x)) => format!("{who} {x}"),
        (R::HsFalseReport, None) => format!("{who} kept a violation from the state association"),
        _ => return None,
    })
}

// --- A break at your school ------------------------------------------------------------------

/// Your principal brings you the `n`th lead (`Verdict::Yours`): it waits a
/// week for your answer.
pub(super) fn bring(w: &mut World, n: usize) {
    let l = w.infractions.leads[n];
    let a = &w.infractions.acts[l.act as usize];
    let Org::School(h) = a.at else { return };
    let mut s = scene_for(w, h, BRING, n as u64, "Your principal brings you a violation");
    if let Some((id, _)) = boy(w, a, h) {
        s.who.push(Who::Player(id));
    }
    scene::add(w, s);
}

/// The lead a meeting is about, while it still waits for you.
fn waiting(w: &World, s: &Scene) -> Option<(usize, u32, usize)> {
    let n = s.a as usize;
    let l = w.infractions.leads.get(n).filter(|l| l.office == Some(Verdict::Yours))?;
    match w.infractions.acts[l.act as usize].at {
        Org::School(h) => Some((n, l.act, h)),
        _ => None,
    }
}

fn open_bring(w: &mut World, s: &mut Scene) {
    let Some((_, k, h)) = waiting(w, s) else {
        s.narrate("It has been dealt with.");
        return s.end();
    };
    let a = w.infractions.acts[k as usize].clone();
    let name = principal_name(w, Team::High(h));
    let r = book::rule(a.rule);
    s.them(&name, format!("Coach, our athletic director brought me something. {}.", yours::act_words(w, &a)), None);
    s.them(
        &name,
        format!("That's {}, and the state association rules on it. What do we do?", crate::text::lower(r.name)),
        None,
    );
    s.narrate(format!("Who knows of it: {}, and now the two of you.", yours::knowers_words(w, &a)));
    s.pick(
        701,
        if a.by == Party::You { "\"Report it. I'll own it.\"" } else { "\"Report it to the association.\"" },
        "Self-report",
        "calm",
        "The association takes it up and rules in weeks. Your own report counts in the school's favor.",
    );
    if let Some((_, boy)) = boy(w, &a, h) {
        s.pick(
            702,
            format!("\"Report it, and {boy} sits until they rule.\""),
            "Report and sit him",
            "firm",
            "Your own report, no more games to forfeit, and the days he sits count toward the ruling.",
        );
        s.pick(
            703,
            format!("\"We handle it here. {boy} sits two games.\""),
            "Handle it inside",
            "firm",
            "Not reported. If it comes out, hiding it is its own violation, and the games he plays can still be forfeited.",
        );
    }
    s.pick(
        704,
        "\"Leave it with me.\"",
        "Sit on it",
        "sly",
        "Hidden again, but your principal knows, and so does everyone who already did. If it comes out, hiding it is its own violation.",
    );
}

fn answer_bring(w: &mut World, s: &mut Scene, code: u32) {
    let Some((n, k, h)) = waiting(w, s) else { return s.end() };
    let him = boy(w, &w.infractions.acts[k as usize], h);
    match (code, him) {
        (702, Some((id, name))) => {
            yours::report(w, n);
            // Until the case it opened is due.
            let today = w.today;
            if let Some(c) = w.infractions.acts[k as usize].case {
                yours::yours_mut(w, c).sat = Some(today);
                let due = w.infractions.cases[c as usize].steps.as_ref().map_or(today, |x| x.next);
                hold(w, id, h, due);
            }
            s.outcome.push(format!("{name} sits, and your athletic director files the report today."));
        }
        (703, Some((id, name))) => {
            let until = crate::world::folk::rules::after_games(w, Team::High(h), INSIDE_GAMES);
            hold(w, id, h, until);
            yours::cover(w, n);
            s.outcome.push(format!("{name} sits two games. Nothing goes to the association."));
        }
        (701, _) => {
            yours::report(w, n);
            s.outcome.push("Your athletic director files your report with the association today.".into());
        }
        _ => {
            yours::cover(w, n);
            s.outcome.push("Nothing goes to the association. Your principal knows it, and so do you.".into());
        }
    }
    s.end();
}

// --- The association asks ----------------------------------------------------------------------

/// The association opened a case at your school: it wants your answer.
pub(super) fn opened(w: &mut World, c: u32) {
    if !yours::plays(w, c) {
        return;
    }
    let Org::School(h) = w.infractions.cases[c as usize].at else { return };
    let mut s = scene_for(w, h, ANSWER, c as u64, "The state association asks about your program");
    for (id, _) in case_boys(w, c, h) {
        s.who.push(Who::Player(id));
    }
    scene::add(w, s);
}

/// Your school's case while it still waits for your answer.
fn asked(w: &World, s: &Scene) -> Option<(u32, usize)> {
    let c = s.a as u32;
    let Org::School(h) = w.infractions.cases.get(c as usize)?.at else { return None };
    let open = w.infractions.cases[c as usize].steps.as_ref().is_some_and(|x| x.stage == Stage::Investigation);
    (open && yours::plays(w, c) && yours::yours(w, c).is_none_or(|y| y.said.is_none())).then_some((c, h))
}

fn open_answer(w: &mut World, s: &mut Scene) {
    let Some((c, h)) = asked(w, s) else {
        s.narrate("The association has moved on.");
        return s.end();
    };
    let name = principal_name(w, Team::High(h));
    let how = w.infractions.cases[c as usize].how.clone();
    s.them(
        &name,
        format!(
            "Coach, the state association wrote to us. It's looking into {}, after {}. It wants the school's answer in writing, and that means yours.",
            yours::case_words(w, c),
            crate::text::lower(&how)
        ),
        None,
    );
    for &k in w.infractions.cases[c as usize].acts.clone().iter().take(4) {
        let line = yours::act_words(w, &w.infractions.acts[k as usize]);
        s.narrate(format!("{line}."));
    }
    let knew = w.infractions.cases[c as usize].acts.iter().any(|&k| yours::you_knew(&w.infractions.acts[k as usize]));
    let boys = case_boys(w, c, h);
    s.pick(
        711,
        if knew { "\"I'll write down what happened.\"" } else { "\"I'll write what I know: I had no part in it.\"" },
        "Tell the truth",
        "calm",
        if knew {
            "What you did or knew is proven by your own word."
        } else {
            "The association weighs what the others tell it."
        },
    );
    if !boys.is_empty() {
        s.pick(
            712,
            format!("\"I'll answer it, and {} until they rule.\"", sits_words(&boys)),
            "Answer and sit him",
            "firm",
            "No more games to forfeit, and the days already sat count toward the ruling. He misses them either way.",
        );
    }
    if knew {
        s.pick(
            713,
            "\"We did nothing wrong. Write that.\"",
            "Deny it",
            "sly",
            "If the association proves it anyway, the false answer is its own violation and puts you at the top of its range.",
        );
    }
}

fn sits_words(boys: &[(u32, String)]) -> String {
    format!("{} {}", names(boys), if boys.len() == 1 { "sits" } else { "sit" })
}

fn answer_answer(w: &mut World, s: &mut Scene, code: u32) {
    let Some((c, h)) = asked(w, s) else { return s.end() };
    let today = w.today;
    let y = yours::yours_mut(w, c);
    y.said = Some(if code == 713 { Said::Denied } else { Said::Truth });
    match code {
        712 => {
            y.sat = Some(today);
            let due = w.infractions.cases[c as usize].steps.as_ref().map_or(today, |x| x.next);
            let boys = case_boys(w, c, h);
            for (id, _) in &boys {
                hold(w, *id, h, due);
            }
            s.outcome.push(format!("Your answer goes in, and {} until the ruling.", sits_words(&boys)));
        }
        713 => s.outcome.push("The school's answer says nothing was done wrong.".into()),
        _ => s.outcome.push("Your answer goes in, with what you know.".into()),
    }
    s.end();
}

/// The day you held the boys in a case out yourself, before the ruling.
pub(crate) fn sat_since(w: &World, c: u32) -> Option<Date> {
    yours::yours(w, c).and_then(|y| y.sat)
}

// --- After it ------------------------------------------------------------------------------------

/// Nothing could be proven at your school.
pub(super) fn cleared(w: &mut World, c: u32) {
    if !w.infractions.cases[c as usize].yours {
        return;
    }
    let today = w.today;
    crate::world::front_office::tell(
        w,
        today,
        "The state association closed its look at your program: nothing could be proven.".into(),
        false,
    );
}

/// A slip's letter at your school, or a ruling that isn't yours to appeal:
/// told, no more.
pub(super) fn told(w: &mut World, c: u32) {
    let x = &w.infractions.cases[c as usize];
    if !x.yours {
        return;
    }
    let text = format!(
        "A letter from the state association about {}, after {}. The ruling: {}",
        yours::case_words(w, c),
        crate::text::lower(&x.how),
        x.ruling
    );
    let today = w.today;
    crate::world::front_office::tell(w, today, text, false);
}

/// How much of a ruling is yours, 0-1: a lie or a cover-up all of it, your
/// own act most, one you knew of half, your staff's a fifth.
fn part(w: &World, c: u32) -> f32 {
    let mut p: f32 = 0.0;
    for &k in &w.infractions.cases[c as usize].acts {
        let a = &w.infractions.acts[k as usize];
        let hid = matches!(a.rule, R::HsFalseReport | R::UnethicalConduct);
        p = p.max(match a.by {
            Party::You if hid => 1.0,
            Party::You if a.willful => 0.8,
            _ if case::head_part(w, a) => 0.5,
            Party::Coach(_) | Party::Aide(..) | Party::Assistant(_) if a.willful => 0.2,
            _ => 0.05,
        });
    }
    p
}

/// The ruling at your school: your principal's trust, and your meeting on
/// whether to appeal.
pub(super) fn decided(w: &mut World, c: u32) {
    let Org::School(h) = w.infractions.cases[c as usize].at else { return };
    let mut d = -TRUST * part(w, c);
    if w.infractions.cases[c as usize].channel == Channel::Office {
        d += TRUST_REPORTED;
    }
    let boss = crate::world::folk::boss::boss(w, Team::High(h)).key();
    w.folk.mine.nudge(boss, d);
    let mut s = scene_for(w, h, RULING, c as u64, "The state association rules on your program");
    s.stops = association::severity(w, c) > 0;
    scene::add(w, s);
}

/// Your school's ruling while the days to appeal run.
fn ruled(w: &World, s: &Scene) -> Option<(u32, usize)> {
    let c = s.a as u32;
    let x = w.infractions.cases.get(c as usize)?;
    let Org::School(h) = x.at else { return None };
    let open = x.steps.as_ref().is_some_and(|t| t.stage == Stage::Decided && t.appeal.is_none());
    (open && w.infractions.open.contains(&c)).then_some((c, h))
}

/// What losing each suspended assistant means for your week and your games.
fn staff_out_lines(w: &World, c: u32) -> Vec<String> {
    let mut v = Vec::new();
    for x in w.infractions.held.staff.iter().filter(|x| x.case == c && x.until > w.today) {
        let Some(a) = w.hs_assistant(x.who) else { continue };
        let day = crate::calendar::text::date_words_year(x.until);
        let room = crate::world::coach::Group::ALL[a.group as usize % crate::world::coach::GROUP_COUNT].name();
        v.push(if x.barred() {
            format!(
                "{} can't coach for you at all until {day}, practice included. Someone else on your staff covers his room ({}).",
                a.name,
                crate::text::lower(room)
            )
        } else {
            format!("{} still coaches in practice, but he misses your games until {day}.", a.name)
        });
    }
    v
}

fn open_ruling(w: &mut World, s: &mut Scene) {
    let c = s.a as u32;
    let Some(x) = w.infractions.cases.get(c as usize) else { return s.end() };
    let Org::School(h) = x.at else { return s.end() };
    let me = crate::world::folk::persona::makeup::your_coach(w);
    // It is read to you, so your own name in it is "you".
    let ruling = match me {
        Some(m) => x.ruling.replace(&format!("{} suspended", w.coaches[m].name), "you suspended"),
        None => x.ruling.clone(),
    };
    let out = x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { coach, .. } if coach_of(w, *coach) == me));
    let name = principal_name(w, Team::High(h));
    s.them(&name, format!("Coach, the association's ruling is in. {ruling}"), None);
    if out {
        s.narrate("While you are suspended, your staff coaches the games. The week is still yours.");
    }
    for l in staff_out_lines(w, c) {
        s.narrate(l);
    }
    if ruled(w, s).is_none() {
        s.narrate("The days to appeal have passed.");
        return s.end();
    }
    if association::severity(w, c) == 0 {
        s.them(&name, "Let's make sure it doesn't happen again.", None);
        return s.end();
    }
    s.them(&name, "We have ten days to appeal to the board. Do we?", None);
    s.pick(721, "\"We accept it.\"", "Accept it", "calm", "It stands as it is.");
    s.pick(
        722,
        "\"We appeal.\"",
        "Appeal",
        "firm",
        "The board hears it in one to three weeks and can cut what is still ahead: your games, the boy's time, the playoffs. Forfeited games and a fine stand. The thinner the proof, the better the chance.",
    );
}

fn answer_ruling(w: &mut World, s: &mut Scene, code: u32) {
    let Some((c, _)) = ruled(w, s) else { return s.end() };
    if code == 722 {
        association::appealed(w, c);
        let day = w.infractions.cases[c as usize].steps.as_ref().and_then(|x| x.appeal).map(|x| x.hearing);
        let when = day.map_or(String::new(), |d| format!(" on {}", crate::calendar::text::date_words(d)));
        s.outcome.push(format!("The school appeals. The association's board hears it{when}."));
    } else {
        case::close_out(w, c);
        s.outcome.push("The school accepts the ruling.".into());
    }
    s.end();
}

/// The board's answer on your appeal.
pub(super) fn heard(w: &mut World, c: u32, words: &str) {
    if !w.infractions.cases[c as usize].yours {
        return;
    }
    let today = w.today;
    crate::world::front_office::tell(w, today, words.to_string(), true);
}

// --- The scenes ---------------------------------------------------------------------------------------

pub(super) fn open(w: &mut World, s: &mut Scene) {
    match s.b {
        BRING => open_bring(w, s),
        ANSWER => open_answer(w, s),
        _ => open_ruling(w, s),
    }
}

pub(super) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    match s.b {
        BRING => answer_bring(w, s, code),
        ANSWER => answer_answer(w, s, code),
        _ => answer_ruling(w, s, code),
    }
}

/// Not answered in time: the athletic director reports a break and answers
/// the association with what the school knows; a ruling stands.
pub(super) fn hand(w: &mut World, s: &mut Scene) {
    match s.b {
        BRING => {
            if let Some((n, ..)) = waiting(w, s) {
                yours::report(w, n);
                s.outcome.push("Your athletic director reported it to the state association.".into());
            }
        }
        ANSWER => {
            if let Some((c, _)) = asked(w, s) {
                yours::yours_mut(w, c).said = Some(Said::Truth);
                s.outcome.push("Your athletic director answered the association with what the school knows.".into());
            }
        }
        _ => {
            if let Some((c, _)) = ruled(w, s) {
                case::close_out(w, c);
                s.outcome.push("The school accepts the ruling.".into());
            }
        }
    }
}

/// The words a handoff shows (`yours::hand_words`).
pub(super) fn hand_words(b: u64) -> [&'static str; 5] {
    match b {
        BRING => [
            "Let the athletic director report it",
            "Your athletic director reports it to the state association.",
            "The call on what happens to it, and to the boy.",
            "Your call",
            "Report it, handle it inside or sit on it: as head coach, it's yours.",
        ],
        ANSWER => [
            "Let the athletic director answer",
            "Your athletic director answers the association with what the school knows.",
            "The school's answer in your own words.",
            "Your answer",
            "What the association hears from you before it rules.",
        ],
        _ => [
            "Accept the ruling",
            "The school accepts the ruling. No appeal.",
            "Whether the school appeals to the association's board.",
            "Your appeal",
            "Accept it, or take it to the board.",
        ],
    }
}
