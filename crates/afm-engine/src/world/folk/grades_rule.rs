//! Grades and practice (talk direction TD13, spec item 26,
//! `docs/design/talk-direction.md`): a team rule beside going to class and
//! study hall. A player behind in class sits practice, and games if you set
//! it so, until academic support clears him at the next weekly grade check.
//! You set who decides: academic support pulls everyone she flags, or she
//! flags them and you pull whom you choose. The time he would have spent at
//! practice goes to class and tutoring, so his grades come up sooner.
//!
//! The grade check reads how his classes really stand: in college the term
//! in progress as it would land today (`grades::pace`), at a high school
//! his grades this grading period around his academic level, less what the
//! class he skipped costs him (`classes::school`). Behind is
//! under a C average or failing a class. Sizes are Claude's, proposed, not
//! confirmed. How it works: `docs/reference/how-it-works/people.md`,
//! "Grades and practice".

use super::Team;
use super::rules::RuleKind;
use super::talks::{self, Reason};
use crate::calendar::{Date, Weekday, anchors};
use crate::world::classes;
use crate::world::grades::{self, TermKind};
use crate::world::season::key_normal;
use crate::world::{Person, Stage, World};

/// Behind in class: a grade-point average under a C this term (or a class
/// he is failing).
pub const BEHIND: f64 = 2.0;
/// A week of practice time spent in class and tutoring: what it adds to a
/// typical man's academic level (from half to one and a half times this by
/// his work ethic and coachability).
pub const TUTOR_WEEK: f64 = 0.03;
/// The most tutoring adds in one term.
pub const TERM_TOP: f64 = 0.2;
/// A high schooler's grading period swings around his level by this much
/// (one standard deviation), period to period.
pub const HS_SWING: f64 = 0.25;
/// A high school grading period, in weeks (six weeks, as Texas's
/// no-pass-no-play counts it).
pub const HS_PERIOD_WEEKS: i32 = 6;
/// What being pulled from practice does to his mood, once.
pub const PULLED_MOOD: f32 = -0.03;

/// The rule as set: 0 off, 1 practice, 2 practice and games.
pub fn setting(w: &World) -> u8 {
    w.folk.rules.strict(RuleKind::Grades).min(2)
}

/// Whether he is held under the rule.
pub fn held(w: &World, id: u32) -> bool {
    w.folk.rules.held.iter().any(|x| x.0 == id)
}

/// Held out of practice today.
pub fn sits_practice(w: &World, id: u32) -> bool {
    setting(w) >= 1 && held(w, id)
}

/// Held out of games too (the rule set to cover them).
pub fn sits_games(w: &World, id: u32) -> bool {
    setting(w) >= 2 && held(w, id)
}

/// The grading term in school on `d` at a team: the college term in class
/// (`grades::term_on`), or a high school's grading period in its own state's
/// school year (`anchors::hs_semester`, in six-week periods). None between
/// terms.
pub fn school_on(w: &World, team: Team, d: Date) -> Option<(i32, u8)> {
    match team {
        Team::High(h) => {
            let code = classes::school::code(w, h);
            let (y, spring) = anchors::hs_semester(code, d)?;
            let from = if spring { Date::ymd(y + 1, 1, 6) } else { anchors::hs_year_start(code, y) };
            let period = (from.days_to(d) / (7 * HS_PERIOD_WEEKS)) as u8;
            Some((y, if spring { 10 + period } else { period }))
        }
        Team::College(_) => grades::term_on(d).map(|(s, k)| (s, if k == TermKind::Fall { 0 } else { 1 })),
        _ => None,
    }
}

/// How his classes stand at this week's grade check: the term's GPA so far
/// and the classes he is failing. None when he isn't in school this week.
pub fn standing(w: &World, p: &Person, held: bool) -> Option<(f64, u8)> {
    match p.stage {
        Stage::College => grades::pace(w, p, held),
        Stage::HighSchool => {
            let (y, k) = school_on(w, Team::High(p.hs), w.today)?;
            let seed = w.options.seed as u64 ^ ((y as u64) << 32) ^ ((k as u64) << 24) ^ 0x6A_DE5;
            // The days of class he skipped come off it.
            let (cost, swing) = classes::school::period(p, HS_SWING);
            let g = (p.bg.gpa - cost + swing * key_normal(seed, p.player.id as u64)).clamp(0.0, 4.0);
            // A grading period well under a C fails a class.
            Some((g, u8::from(g < BEHIND - 0.5)))
        }
        _ => None,
    }
}

/// Behind in class this week, as academic support reads it.
pub fn behind(w: &World, p: &Person, held: bool) -> Option<bool> {
    standing(w, p, held).map(|(g, failing)| g < BEHIND || failing > 0)
}

/// A week in class and tutoring for a held man: his academic level comes
/// up by `TUTOR_WEEK` times 0.5 to 1.5 by his work ethic and coachability,
/// at most `TERM_TOP` a term. Returns what it added.
fn tutor(w: &mut World, i: usize, term: (i32, u8)) -> f64 {
    let p = &w.people[i];
    let id = p.player.id;
    let z = |x: f64| ((x - 10.0) / 3.5).clamp(-3.0, 3.0);
    let pers = &p.player.personality;
    let takes = (0.5 + 0.25 * z(pers.work_ethic) + 0.25 * z(pers.coachability)).clamp(0.0, 1.0);
    let book = &mut w.folk.rules;
    let so_far = book.tutored.iter().find(|x| x.0 == id && x.1 == term).map_or(0.0, |x| x.2);
    let lift = (TUTOR_WEEK * (0.5 + takes)).min(TERM_TOP - so_far).max(0.0);
    if lift <= 0.0 {
        return 0.0;
    }
    book.tutored.retain(|x| x.0 != id || x.1 == term);
    match book.tutored.iter_mut().find(|x| x.0 == id) {
        Some(x) => x.2 += lift,
        None => book.tutored.push((id, term, lift)),
    }
    let p = &mut w.people[i];
    p.bg.gpa = (p.bg.gpa + lift).clamp(0.0, 4.0);
    lift
}

/// Pulls him from practice under the rule.
fn pull(w: &mut World, i: usize, d: Date) {
    let id = w.people[i].player.id;
    if held(w, id) {
        return;
    }
    w.folk.rules.flagged.retain(|&x| x != id);
    w.folk.rules.held.push((id, d));
    let games = setting(w) >= 2;
    let age = w.people[i].row_age();
    w.people[i].note(format!(
        "Pulled from practice{} for grades at {age}: behind in class at the grade check.",
        if games { " and games" } else { "" }
    ));
    talks::mood_event(w, id, Reason::Discipline, PULLED_MOOD);
}

/// The weekly grade check, each Monday at your seat (`rules::day`): a week
/// in class and tutoring for each man held, then academic support reads
/// every man's classes (`check`).
pub(crate) fn week(w: &mut World, d: Date) {
    if d.weekday() != Weekday::Mon || setting(w) == 0 {
        return;
    }
    let Some(team) = Team::run(w) else { return };
    if let Some(term) = school_on(w, team, d) {
        let ids: Vec<u32> = w.folk.rules.held.iter().map(|x| x.0).collect();
        for id in ids {
            if let Some(i) = super::person(w, id) {
                tutor(w, i, term);
            }
        }
    }
    check(w, d, true);
}

/// Academic support's read of the roster (the weekly check, or the day you
/// set the rule): a held man no longer behind is cleared; a man newly
/// behind is pulled at once when academic support decides, flagged for you
/// when you do. Between terms the term's grades are in and the eligibility
/// rules take over: every hold ends. Returns (pulled, cleared, flagged).
pub fn check(w: &mut World, d: Date, letter: bool) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut out = (Vec::new(), Vec::new(), Vec::new());
    let Some(team) = Team::run(w) else { return out };
    let roster = team.roster(w);
    let ids: Vec<u32> = roster.iter().map(|&i| w.people[i].player.id).collect();
    // Gone from the roster: off the lists (sanity check J4's rule).
    w.folk.rules.held.retain(|x| ids.contains(&x.0));
    w.folk.rules.flagged.retain(|x| ids.contains(x));
    if setting(w) == 0 || school_on(w, team, d).is_none() {
        // The term is over: its grades are in and the eligibility rules
        // take over. No letter: nobody was cleared by a check.
        w.folk.rules.held.clear();
        w.folk.rules.flagged.clear();
        return out;
    }
    let you = w.folk.rules.grades_you;
    for i in roster {
        let id = w.people[i].player.id;
        let was = held(w, id);
        let Some(now) = behind(w, &w.people[i], was) else { continue };
        if was {
            if !now {
                w.folk.rules.held.retain(|x| x.0 != id);
                out.1.push(id);
            }
        } else if now {
            if you {
                if !w.folk.rules.flagged.contains(&id) {
                    w.folk.rules.flagged.push(id);
                    out.2.push(id);
                }
            } else {
                pull(w, i, d);
                out.0.push(id);
            }
        } else {
            w.folk.rules.flagged.retain(|&x| x != id);
        }
    }
    if letter {
        memo(w, team, &out);
    }
    out
}

/// You decide (the rule's setting): pull a man academic support flagged,
/// or put a held man back at practice.
pub fn decide(w: &mut World, id: u32, sit: bool) -> Result<(), String> {
    if setting(w) == 0 {
        return Err("The grades rule is off.".into());
    }
    let i = super::person(w, id).ok_or("No such player.")?;
    if sit {
        if !w.folk.rules.flagged.contains(&id) {
            return Err("Academic support hasn't flagged him.".into());
        }
        pull(w, i, w.today);
    } else {
        if !held(w, id) {
            return Err("He isn't held for grades.".into());
        }
        w.folk.rules.held.retain(|x| x.0 != id);
        w.folk.rules.flagged.push(id);
    }
    Ok(())
}

/// Sets the rule: `games` 0 off, 1 practice, 2 practice and games, and who
/// decides. Turning it off sends every held man back to practice.
pub fn set(w: &mut World, games: u8, you: bool) {
    w.folk.rules.set_rule(RuleKind::Grades, games.min(2));
    let before = w.folk.rules.grades_you;
    w.folk.rules.grades_you = you;
    if games == 0 {
        w.folk.rules.held.clear();
        w.folk.rules.flagged.clear();
    } else if before && !you {
        // Academic support decides now: the men she flagged sit.
        let flagged = std::mem::take(&mut w.folk.rules.flagged);
        for id in flagged {
            if let Some(i) = super::person(w, id) {
                pull(w, i, w.today);
            }
        }
    }
}

/// The rule as your words set it (TD13's ask in a talk with academic
/// support): practice, games too when the words name games, and you decide
/// when they keep the call ("I decide", "run it by me"); otherwise her
/// flags decide ("everyone", "your call").
pub fn from_words(words: &str) -> (u8, bool) {
    let s = words.to_lowercase();
    let games = s.contains("game");
    let you = [
        "i decide",
        "i'll decide",
        "my call",
        "i make the call",
        "i'll make the call",
        "run it by me",
        "come to me",
        "check with me",
        "ask me",
        "i'll pick",
        "i pick",
        "i choose",
        "i'll choose",
    ]
    .iter()
    .any(|k| s.contains(k));
    (1 + u8::from(games), you)
}

/// The grade check's letter from academic support: whom she pulled and
/// cleared, or whom she flagged for your call.
fn memo(w: &mut World, team: Team, out: &(Vec<u32>, Vec<u32>, Vec<u32>)) {
    if out.0.is_empty() && out.1.is_empty() && out.2.is_empty() {
        return;
    }
    let names = |w: &World, v: &[u32]| -> Vec<String> {
        v.iter().filter_map(|&id| super::person(w, id).map(|i| w.people[i].name.clone())).collect()
    };
    let what = if setting(w) >= 2 { "practice and games" } else { "practice" };
    let mut body = Vec::new();
    if !out.0.is_empty() {
        body.push(format!(
            "Behind in class at this week's grade check, so out of {what} until they're caught up: {}.",
            crate::world::legacy::and_list(&names(w, &out.0))
        ));
    }
    if !out.2.is_empty() {
        body.push(format!(
            "Behind in class at this week's grade check: {}. It's your call who sits {what}: People, the Rules tab.",
            crate::world::legacy::and_list(&names(w, &out.2))
        ));
    }
    if !out.1.is_empty() {
        body.push(format!(
            "Caught up and cleared to come back: {}.",
            crate::world::legacy::and_list(&names(w, &out.1))
        ));
    }
    let held = w.folk.rules.held.len();
    if held > 0 {
        body.push(format!("{held} {} held for grades now.", if held == 1 { "man is" } else { "men are" }));
    }
    use super::cast::{self, CastRef, Role};
    use crate::world::desk::Head;
    use crate::world::storylines::credit;
    if !cast::has(w, team, Role::Academic) {
        crate::world::legacy::memo(w, "grade-check", "This week's grade check".into(), body);
        return;
    }
    let c = cast::get(w, CastRef::new(team, Role::Academic, 0));
    let mut m =
        credit::mail(w, "grade-check", Head::Memo, c.name.clone(), c.title.clone(), "This week's grade check".into());
    m.body = body;
    m.sign = c.name.clone();
    credit::send(w, m);
}
