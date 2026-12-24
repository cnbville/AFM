//! Whose coaching tree a coach is on: the head coach he learned under
//! (`Coach::mentor`). An assistant joins it the day he is hired, at every
//! level. A high school's coordinators are its assistants the world keeps;
//! its position coaches are drawn teachers and never stored
//! (`hs_assistants`), so one is on a tree from the day he moves up and
//! becomes a coach of the world.

use super::market;
use crate::world::World;
use crate::world::coach::{Coach, Employer, Role};

/// The head coach at a job today.
fn head_at(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::College(p) => w.programs[p].head_coach,
        Employer::Nfl(t) => w.nfl[t].head_coach,
        Employer::Other(f) => crate::world::pro::other::head_coach(w, f),
        Employer::HighSchool(s) => w.high_schools[s].coach,
    }
}

/// Whether he has been an assistant at high schools and nowhere else, so
/// the head coach he learned under is a high school's.
fn high_school_only(c: &Coach) -> bool {
    let mut stints = c.history.iter().filter(|s| s.role != Role::HeadCoach).peekable();
    c.junior.is_none() && stints.peek().is_some() && stints.all(|s| matches!(s.employer, Employer::HighSchool(_)))
}

/// Coach `c` hired as an assistant joins his head coach's tree, unless he
/// is on one already. A man who only ever assisted at high schools joins
/// the tree of the first college or pro head coach he works for: that is
/// where the trade says he learned the job. One who learned under you
/// stays on your tree wherever he goes.
pub(super) fn joins(w: &mut World, c: usize, e: Employer, role: Role) {
    if role == Role::HeadCoach {
        return;
    }
    let Some(head) = head_at(w, e).filter(|&h| h != c) else { return };
    let climbs = !matches!(e, Employer::HighSchool(_)) && high_school_only(&w.coaches[c]);
    let stays = w.coaches[c].mentor.is_some_and(|m| !climbs || market::is_you(w, m));
    if !stays {
        w.coaches[c].mentor = Some(head);
    }
}

/// A file from before high school assistants joined a tree: each man who
/// assisted at a high school and is on nobody's joins the tree of the head
/// coach who had the school in his first season there, from its season
/// rows, or today's when he hasn't coached a season yet.
pub(crate) fn after_load(w: &mut World) {
    let mut found: Vec<(usize, usize)> = Vec::new();
    for (c, co) in w.coaches.iter().enumerate() {
        if co.mentor.is_some() || market::is_you(w, c) {
            continue;
        }
        let now = co.job.filter(|j| j.role != Role::HeadCoach);
        let first = match co.history.iter().find(|s| s.role != Role::HeadCoach) {
            Some(s) => Some((s.employer, s.from, Some(s.to))),
            None => now.map(|j| (j.employer, j.since, None)),
        };
        let Some((Employer::HighSchool(s), from, to)) = first else { continue };
        let school = &w.high_schools[s];
        let row = school.seasons.iter().find(|r| r.year >= from && to.is_none_or(|t| r.year <= t));
        let head = match row {
            Some(r) => r.coach,
            None if to.is_none() => school.coach,
            None => None,
        };
        if let Some(h) = head.filter(|&h| h != c) {
            found.push((c, h));
        }
    }
    for (c, h) in found {
        w.coaches[c].mentor = Some(h);
    }
}
