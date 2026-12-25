//! Grades and practice (talk direction TD13, `world/folk/grades_rule.rs`):
//! academic support's weekly grade check reads how a man's classes really
//! stand, the rule pulls a man behind in class from practice (and games
//! when set so) until a check clears him, you or academic support decide
//! who sits, tutoring brings his grades up, and academic support takes the
//! say you give her in a talk. On the tiny seat worlds, so the quick check
//! runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::folk::cast::{CastRef, Role as CastRole};
use crate::world::folk::grades_rule::{self as gr, TERM_TOP};
use crate::world::folk::persona::terms::Request;
use crate::world::folk::rules::{self, RuleKind};
use crate::world::folk::{self, Team};
use crate::world::grades::{self, TermKind};
use crate::world::{Stage, World};

/// Puts `n` new men on your college roster, second-year men this academic
/// year, each with a GPA of `gpa`.
fn fill(w: &mut World, n: usize, gpa: f64) -> Vec<usize> {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    let season = grades::academic_season(w);
    let before = w.people.len();
    w.add_class_aged(19);
    let new: Vec<usize> = (before..w.people.len()).take(n).collect();
    for &i in &new {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.class_of = season + 2;
        q.bg.gpa = gpa;
        q.cal.academic_sit = false;
        q.cal.fall_ineligible = false;
        q.cal.spring_ineligible = false;
        w.programs[j].roster.push(i);
    }
    new
}

/// A Monday in the middle of the fall term.
fn october(w: &mut World) {
    w.today = Date::nth_weekday(w.year, 10, Weekday::Mon, 2);
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

#[test]
fn the_terms_are_the_calendars() {
    let y = 2027;
    assert_eq!(grades::term_on(Date::nth_weekday(y, 10, Weekday::Mon, 2)), Some((y, TermKind::Fall)));
    assert_eq!(grades::term_on(Date::ymd(y, 3, 2)), Some((y - 1, TermKind::Spring)));
    // Summer, the winter break and fall camp's first weeks: no term.
    assert_eq!(grades::term_on(Date::ymd(y, 6, 20)), None);
    assert_eq!(grades::term_on(Date::ymd(y, 12, 28)), None);
    assert_eq!(grades::term_on(Date::ymd(y, 8, 5)), None);
}

/// The rule is a policy, not a rule a man can break: it never weighs on
/// the book, and it sits nobody while it's off.
#[test]
fn the_rule_is_a_policy_not_a_break() {
    let mut w = seat("college");
    october(&mut w);
    let load = w.folk.rules.load();
    gr::set(&mut w, 2, false);
    assert_eq!(w.folk.rules.load(), load, "the grades rule weighs on the book");
    assert!(!RuleKind::Grades.broken() && RuleKind::Class.broken());
    assert!(RuleKind::Grades.at(crate::calendar::Level::College) && !RuleKind::Grades.at(crate::calendar::Level::Nfl));
    gr::set(&mut w, 0, false);
    let weak = fill(&mut w, 10, 1.3);
    {
        let d = w.today;
        gr::check(&mut w, d, false)
    };
    assert!(w.folk.rules.held.is_empty() && weak.iter().all(|&i| !rules::sitting(&w, id(&w, i), w.today)));
}

/// Academic support decides: the check pulls every man behind in class
/// from practice, and a good student is never touched. With games on he
/// sits them too, through the same read the depth chart takes.
#[test]
fn academic_support_pulls_the_men_behind() {
    let mut w = seat("college");
    october(&mut w);
    let weak = fill(&mut w, 30, 1.2);
    let strong = fill(&mut w, 30, 3.5);
    gr::set(&mut w, 1, false);
    let (pulled, cleared, flagged) = {
        let d = w.today;
        gr::check(&mut w, d, false)
    };
    assert!(cleared.is_empty() && flagged.is_empty());
    // Every weak man reads behind on his own term's draws, and only they.
    for &i in &weak {
        assert_eq!(gr::behind(&w, &w.people[i], false), Some(true));
        assert!(pulled.contains(&id(&w, i)) && gr::sits_practice(&w, id(&w, i)));
        assert!(!rules::sitting(&w, id(&w, i), w.today), "practice only, not games");
    }
    // A good student is pulled only when he has stopped going to class
    // this term, and then he reads behind.
    let pulled_strong: Vec<usize> = strong.iter().copied().filter(|&i| gr::held(&w, id(&w, i))).collect();
    assert!(pulled_strong.len() <= 3, "{} of 30 good students pulled", pulled_strong.len());
    assert!(pulled_strong.iter().all(|&i| gr::behind(&w, &w.people[i], false) == Some(true)));
    gr::set(&mut w, 2, false);
    assert!(weak.iter().all(|&i| rules::sitting(&w, id(&w, i), w.today)), "games too");
    // Off: everyone back.
    gr::set(&mut w, 0, false);
    assert!(weak.iter().all(|&i| !gr::sits_practice(&w, id(&w, i))));
}

/// You decide: the check only flags, and the man sits when you say so; you
/// can put him back.
#[test]
fn you_decide_from_her_flags() {
    let mut w = seat("college");
    october(&mut w);
    let weak = fill(&mut w, 5, 1.2);
    gr::set(&mut w, 1, true);
    let (pulled, _, flagged) = {
        let d = w.today;
        gr::check(&mut w, d, false)
    };
    assert!(pulled.is_empty() && w.folk.rules.held.is_empty());
    // She flags the five, and of the men already on the roster only one who
    // reads behind too.
    assert!(weak.iter().all(|&i| flagged.contains(&id(&w, i))));
    let behind = |x: u32| w.people.iter().find(|p| p.player.id == x).and_then(|p| gr::behind(&w, p, false));
    assert!(flagged.iter().all(|&x| behind(x) == Some(true)));
    let a = id(&w, weak[0]);
    gr::decide(&mut w, a, true).unwrap();
    assert!(gr::sits_practice(&w, a) && !w.folk.rules.flagged.contains(&a));
    gr::decide(&mut w, a, false).unwrap();
    assert!(!gr::held(&w, a) && w.folk.rules.flagged.contains(&a));
    // Only a flagged man can be sat.
    let good = fill(&mut w, 1, 3.6);
    let g = id(&w, good[0]);
    assert!(gr::decide(&mut w, g, true).is_err());
    // Handing it to academic support sits the men she flagged.
    gr::set(&mut w, 1, false);
    assert!(weak.iter().all(|&i| gr::held(&w, id(&w, i))));
}

/// His practice time goes to class and tutoring: each Monday he is held his
/// academic level comes up, never past `TERM_TOP` a term, so a man just
/// under the line is cleared sooner than if he had practised.
#[test]
fn tutoring_brings_him_up_and_a_check_clears_him() {
    let mut w = seat("college");
    october(&mut w);
    let men = fill(&mut w, 40, 1.85);
    gr::set(&mut w, 1, false);
    {
        let d = w.today;
        gr::check(&mut w, d, false)
    };
    let held: Vec<usize> = men.iter().copied().filter(|&i| gr::held(&w, id(&w, i))).collect();
    assert!(!held.is_empty());
    let start: Vec<f64> = held.iter().map(|&i| w.people[i].bg.gpa).collect();
    let mut cleared = 0;
    for _ in 0..6 {
        w.today = w.today.add(7);
        {
            let d = w.today;
            gr::week(&mut w, d)
        };
        cleared = held.iter().filter(|&&i| !gr::held(&w, id(&w, i))).count();
    }
    for (k, &i) in held.iter().enumerate() {
        let up = w.people[i].bg.gpa - start[k];
        assert!(up > 0.0 && up <= TERM_TOP + 1e-9, "tutoring added {up}");
    }
    assert!(cleared > 0, "nobody cleared after six weeks of tutoring");
    // Every man cleared reads caught up.
    for &i in &held {
        if !gr::held(&w, id(&w, i)) {
            assert_eq!(gr::behind(&w, &w.people[i], false), Some(false), "cleared on {:?}", w.today);
        }
    }
}

/// Out of term the term's grades are in: the check ends every hold.
#[test]
fn holds_end_with_the_term() {
    let mut w = seat("college");
    october(&mut w);
    fill(&mut w, 5, 1.2);
    gr::set(&mut w, 1, false);
    {
        let d = w.today;
        gr::check(&mut w, d, false)
    };
    assert!(!w.folk.rules.held.is_empty());
    w.today = Date::ymd(w.year, 12, 28);
    {
        let d = w.today;
        gr::check(&mut w, d, false)
    };
    assert!(w.folk.rules.held.is_empty());
}

/// Her ask in a talk (spec item 26's example): "everyone" gives academic
/// support the say for everyone behind; "my call" keeps it yours; games
/// when you name them.
#[test]
fn academic_support_takes_the_say_you_give_her() {
    assert_eq!(gr::from_words("everyone"), (1, false));
    assert_eq!(gr::from_words("pull them from practice and games, your call"), (2, false));
    assert_eq!(gr::from_words("flag them, but I decide who sits"), (1, true));
    let mut w = seat("college");
    october(&mut w);
    let weak = fill(&mut w, 4, 1.2);
    let team = Team::seat(&w).unwrap();
    if !folk::cast::has(&w, team, CastRole::Academic) {
        return;
    }
    let her = folk::persona::office::cast_them(&w, CastRef::new(team, CastRole::Academic, 0));
    let ask = Request::GradesHold("everyone".into());
    assert_eq!(
        folk::persona::office::asks::willing(&w, her, &ask),
        Some(crate::world::folk::persona::wants::Willing::Yes)
    );
    let ran = folk::persona::office::asks::run(&mut w, her, &ask).expect("she runs it");
    assert!(ran.done.iter().any(|l| l.contains("Grades and practice is a team rule")), "{:?}", ran.done);
    assert_eq!(gr::setting(&w), 1);
    assert!(!w.folk.rules.grades_you);
    assert!(weak.iter().all(|&i| gr::held(&w, id(&w, i))));
}
