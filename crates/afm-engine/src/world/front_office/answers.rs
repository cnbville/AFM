//! The answer to every job your name was in for. A search that hires someone
//! else tells you so: who they took, what he did before and why he had the
//! edge, from the parts its score read the two of you on
//! (`staff::fill_opening`). A seat filled while you waited in the room
//! answers there (`market::apply`, `folk::dialogue`).

use super::market::{self, employer_name, me};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, Role, hiring_needs};
use crate::world::data::Division;
use crate::world::folk::scene::Kind;
use crate::world::folk::{Team, coach_link, dialogue, facts};
use crate::world::staff;
use crate::world::yours::{self, From, Group, Letter, News, Weight};

/// Days an application still gets its answer: a save from before the
/// answers holds old ones nobody waits on any more.
const FRESH: i32 = 60;
/// The least edge, in the search's points, a reason needs to be the reason
/// (proposed, not confirmed).
const EDGE: f64 = 1.0;
/// An interview below this went badly enough to name.
const BAD_TALK: f64 = -0.2;

/// Each morning: every job you put your name in for that somebody else holds
/// now has its answer in your mail.
pub(super) fn morning(w: &mut World) {
    let Some(you) = me(w) else { return };
    let today = w.today;
    let filled: Vec<(Employer, Role, crate::calendar::Date, usize)> = w.career.as_ref().map_or(Vec::new(), |c| {
        c.market
            .applied
            .iter()
            .filter_map(|&(e, r, d)| Some((e, r, d, staff::holder(w, e, r).filter(|&h| h != you)?)))
            .collect()
    });
    for (e, r, since, him) in filled {
        answered(w, e, r);
        let unheld = r == Role::HeadCoach && call_off(w, Some(e), "They hired someone before you sat down.");
        if since.days_to(today) <= FRESH {
            tell(w, you, e, r, him, unheld);
        }
    }
}

/// Your name is out of the search at a job: it has its answer.
pub(crate) fn answered(w: &mut World, e: Employer, r: Role) {
    if let Some(c) = w.career.as_mut() {
        c.market.applied.retain(|x| !(x.0 == e && x.1 == r));
    }
}

/// Your name is out of every search: you took a job, or stopped looking. The
/// interviews you hadn't held are off.
pub(super) fn withdraw(w: &mut World, why: &str) {
    if let Some(c) = w.career.as_mut() {
        c.market.applied.clear();
    }
    call_off(w, None, why);
}

/// Calls off your open interviews at an employer (every one, with none).
/// Whether there was one.
fn call_off(w: &mut World, at: Option<Employer>, why: &str) -> bool {
    let mut any = false;
    for s in w.folk.scenes.iter_mut().filter(|s| {
        s.kind == Kind::JobInterview && !s.done && at.is_none_or(|e| s.team == Some(Team::from_employer(e)))
    }) {
        s.done = true;
        s.picks.clear();
        s.handed = Some("nobody: the interview was called off".into());
        s.outcome.push(why.into());
        any = true;
    }
    any
}

/// The letter: from the people who hire a head coach, or from the head coach
/// who picked his own assistant.
fn tell(w: &mut World, you: usize, e: Employer, r: Role, him: usize, unheld: bool) {
    let today = w.today;
    let at = the(w, e);
    let pro = crate::world::pronoun::coach(w, him);
    let was = before(w, him, e);
    let why = pro.say(&why(w, you, e, r, him));
    let link = coach_link(w, him);
    let role = r.name();
    let met = !unheld && w.folk.dialogue.interviews.iter().any(|x| x.0 == e && x.1 == r && x.3.days_to(today) <= 120);
    let mut body = vec![format!("We have hired {link} as our {role}. {was}")];
    body.push(why.clone());
    body.push(
        if unheld {
            "That calls off the interview we had set with you. We're sorry we didn't get to it."
        } else if met {
            "Thank you for sitting down with us."
        } else {
            "Thank you for putting your name in."
        }
        .into(),
    );
    let hc = r != Role::HeadCoach && Team::from_employer(e).head_coach(w).is_some();
    let key = format!("job:answer:{:?}:{:?}:{}", e, r, today.0);
    let mut n =
        News::new(w, key, Group::Job, format!("{} hired {link} as {role}, not you", crate::text::upper_first(&at)))
            .note(why)
            .weight(Weight::Letter)
            .letter(Letter {
                from: if hc { From::Head } else { From::Boss },
                subject: format!("The {role} job at {at}"),
                body,
            });
    n.team = Some(Team::from_employer(e));
    yours::tell(w, n);
    let name = w.coaches[him].name.clone();
    market::note(w, format!("{} hired {name} for the {role} job you wanted.", crate::text::upper_first(&at)));
}

/// "Georgia State", "the Carolina Panthers".
fn the(w: &World, e: Employer) -> String {
    let name = employer_name(w, e);
    if matches!(e, Employer::Nfl(_) | Employer::Other(_)) { format!("the {name}") } else { name }
}

/// What he did before, in a sentence.
fn before(w: &World, him: usize, e: Employer) -> String {
    let co = &w.coaches[him];
    let last = crate::world::names::surname_of(&co.name);
    match co.history.last() {
        Some(s) if s.employer == e && s.role == Role::HeadCoach => format!("{last} was already running the team."),
        Some(s) if s.employer == e => format!("{last} was our {}.", s.role.name()),
        Some(s) => format!("{last} was the {} at {}.", s.role.name(), the(w, s.employer)),
        None => match co.junior.filter(|j| j.employer == e) {
            Some(j) => format!("{last} was {} {} on our staff.", crate::text::a_or_an(j.post.name()), j.post.name()),
            None => format!("{last} is new to the job."),
        },
    }
}

/// Why he had the edge: the parts the search's score reads, his less yours,
/// the biggest first. Two at most.
fn why(w: &World, you: usize, e: Employer, r: Role, him: usize) -> String {
    let (a, b) = (&w.coaches[him], &w.coaches[you]);
    let head = r == Role::HeadCoach;
    let pro = matches!(e, Employer::Nfl(_) | Employer::Other(_));
    let school = matches!(e, Employer::HighSchool(_));
    let reader = staff::employer_seen(w, e);
    // Where each of them was when it was decided.
    let from = a.history.last().map(|s| s.employer);
    let inside = from == Some(e) || a.junior.is_some_and(|j| j.employer == e);
    let your_side = b.job.is_some_and(|j| j.employer == e);
    let mut edge: Vec<(f64, String)> = Vec::new();
    if inside && !your_side {
        let worth = if head { staff::known_here(w, e) } else { 2.0 };
        edge.push((worth, "We know his work: he has been in this building every day.".into()));
    }
    if head {
        if !school {
            let rung = match e {
                Employer::College(p) => Some(staff::ladder(w.programs[p].division)),
                _ => None,
            };
            let read = |c: usize| staff::head_record_by(w, c, reader, rung, pro);
            let (his, yours) = (read(him), read(you));
            let (won, lost) = a.history.iter().filter(|s| s.role == Role::HeadCoach).fold((0, 0), |t, s| {
                let counts = !pro || matches!(s.employer, Employer::Nfl(_) | Employer::Other(_));
                if counts { (t.0 + s.wins, t.1 + s.losses) } else { t }
            });
            let said = if yours > 0.0 {
                format!("His record as a head coach, {won}-{lost}, weighed more with us than yours.")
            } else {
                format!("He has been a head coach before, {won}-{lost}, and you haven't at a level we go by.")
            };
            if won + lost > 0 {
                edge.push((his - yours, said));
            }
        }
        let talk = dialogue::interview_bonus(w, e, r);
        if talk < BAD_TALK {
            // It has no points of its own size: a talk that goes wrong is
            // always worth naming to the man who sat in it.
            edge.push((EDGE - talk, "Your interview didn't give us what we wanted to hear.".into()));
        }
    } else {
        let hc = Team::from_employer(e).head_coach(w);
        if let Some(h) = hc {
            let old = w.coaches[h].history.last().map(|s| s.employer);
            if from.is_some() && from == old && from != Some(e) {
                edge.push((5.0, format!("He worked for me at {}.", the(w, from.unwrap_or(e)))));
            } else if a.mentor == hc && b.mentor != hc {
                edge.push((1.5, "He came up under me.".into()));
            }
        }
        match r {
            Role::PositionCoach(g) => {
                let up = |c: &crate::world::coach::Coach| if c.came_up == g { 0.6 } else { 0.0 };
                let taught = |c: &crate::world::coach::Coach| {
                    let u = c.units[g as usize];
                    2.0 * u.growth_read() + 0.64 * (1.0 + u.moved_up).same_ln()
                };
                edge.push((
                    up(a) + taught(a) - up(b) - taught(b),
                    format!("His {} have grown under him, and more of them have moved up.", g.name()),
                ));
            }
            _ => {
                let off = r.offense();
                let side = |c: &crate::world::coach::Coach| (off != Some(c.came_up.offense())) as u8 as f64;
                let half = if off == Some(true) { "offense" } else { "defense" };
                edge.push((side(b) - side(a), format!("He came up on {half}, and you didn't.")));
            }
        }
    }
    if pro && staff::has_coached(a, true) && !staff::has_coached(b, true) {
        edge.push((if head { 6.4 } else { 6.0 }, "He has coached in the NFL, and you haven't.".into()));
    }
    let fbs = matches!(e, Employer::College(p) if w.programs[p].division == Division::FBS);
    let knows = |c: &crate::world::coach::Coach| {
        let top = |x: Employer| match x {
            Employer::Nfl(_) => true,
            Employer::College(q) => x != e && w.programs[q].division == Division::FBS,
            _ => false,
        };
        c.history.iter().any(|s| top(s.employer)) || c.job.is_some_and(|j| top(j.employer))
    };
    if fbs && !head && knows(a) && !knows(b) {
        edge.push((2.0, "He has coached at this level, and you haven't.".into()));
    }
    if let Employer::College(p) = e {
        let st = w.programs[p].state;
        let ties = staff::NEAR_EDGE * (staff::knew_state(w, him, from, st) - staff::knows_state(w, you, st));
        edge.push((ties, format!("He knows {} and its high schools better.", facts::state_name(&w.states[st].code))));
    }
    // His standing and form as this search reads them.
    let name = staff::name_weight(w, e, r).max(hiring_needs(0.5, school).name);
    let buzz = staff::buzz_by(w, him, name, reader) - staff::buzz_by(w, you, name, reader);
    edge.push((buzz, "People in the game rate his last few years above yours.".into()));
    edge.retain(|x| x.0 >= EDGE);
    edge.sort_by(|x, y| y.0.same_cmp(&x.0).then_with(|| x.1.cmp(&y.1)));
    if edge.is_empty() {
        return "It was close, and we went with him.".into();
    }
    edge.into_iter().take(2).map(|x| x.1).collect::<Vec<_>>().join(" ")
}
