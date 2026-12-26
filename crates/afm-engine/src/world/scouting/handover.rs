//! What happens to your scouting when you change jobs: the club's (or the
//! school's) things stay there and yours come with you, as the people side
//! already does it (`folk::job`).
//!
//! `World::scouting` holds both. `Scouting::of` says whose department,
//! board and lists it holds now, so a move is seen wherever it comes from:
//! `market::hired` calls [`changed`] before the new job's own file is taken
//! over, `seat::job_changed` when you are out of work, and
//! `World::start_career_as` at a career's start. A promotion at the same
//! team changes nothing.
//!
//! The old job's: the draft board with its moves, tiers, do-not-draft list
//! and undrafted offers; the war room's lists; what its staff saw, worked on
//! and was asked for; the May review; the scouts' look-back records; the
//! scouting service, the minimums and the board meetings; a high school's
//! open talks with other schools' families. Yours: your pools, notes, stars
//! and "my players"; every look, film session, visit and interview of your
//! own; your sources, your word, your eye and your look-backs. Which is
//! whose is Claude's reading of real life (proposed, not confirmed).

use super::readers::{COACH, PERSONNEL, PRO_SCOUT};
use super::{Kind, SeatLook, own, readers};
use crate::calendar::Date;
use crate::world::coach::{Employer, Role};
use crate::world::folk::Team;
use crate::world::pro::scouts::HC;
use crate::world::{World, recruiting};

/// The team changed (or not): called at every move, does its work once.
pub(crate) fn changed(w: &mut World) {
    let now = Team::seat(w);
    if w.scouting.of != now {
        hand_over(w, now, None);
        w.scouting.of = now;
    }
}

/// A file from before this hook: what it still holds of the job you left.
/// What carries a date goes by the first day of the job you have now
/// (`market.job_since`), what only an NFL club keeps goes when you aren't
/// at one, and what neither tells apart stays: a second club's board
/// clears itself after the draft, as every board does (`board::turn`).
pub(crate) fn after_load(w: &mut World) {
    let Some(c) = w.career.as_ref() else { return };
    let now = Team::seat(w);
    if w.scouting.of == now && now.is_some() {
        return;
    }
    // Out of work, what is older than the day you left is a team's.
    if now.is_none() {
        let left = c.market.out_since.unwrap_or(w.today);
        hand_over(w, None, Some(left));
        w.scouting.of = None;
        return;
    }
    let since = c.market.job_since;
    let last = w.coaches.get(c.coach).and_then(|c| c.history.last()).map(|s| Team::from_employer(s.employer));
    // A first job, or a promotion at the same team, has nothing of another's.
    if let Some(d) = since
        && last.is_some_and(|t| Some(t) != now)
    {
        hand_over(w, now, Some(d));
    }
    w.scouting.of = now;
}

/// Leaves the old job's scouting behind. `cut`: None on the day of the
/// move, when all of it goes; in an old file the first day of the job it
/// has now (or out of work), when only what is older goes.
fn hand_over(w: &mut World, now: Option<Team>, cut: Option<Date>) {
    let before = |d: Date| cut.is_none_or(|c| d < c);
    let live = cut.is_none();
    let (nfl, college) = (matches!(now, Some(Team::Nfl(_))), matches!(now, Some(Team::College(_))));
    // What only an NFL club keeps and no date tells apart.
    let club = live || !nfl;
    let me = readers::you(w).map(|c| COACH + c as u32);
    // As its head coach you had the head coach's place in the club's file
    // (your private workouts): those looks are yours.
    let last = readers::you(w).and_then(|c| w.coaches.get(c)?.history.last());
    let headed = last.is_some_and(|s| s.role == Role::HeadCoach && matches!(s.employer, Employer::Nfl(_)));
    if live && let Some(Team::Nfl(t)) = w.scouting.of {
        own::keep_records(w, t);
    }

    let s = &mut w.scouting;
    if club {
        s.board = Default::default();
        s.predraft.lists.clear();
        s.pro.supp_bids.clear();
    }

    // What the staff saw. A reader's code is a place on a staff, so the old
    // staff's looks read as the new one's. A college's file from before your
    // first day is its own (`dept::inherit`), and so is the year of film an
    // NFL club's pro department walks in with (`pro::take_over`).
    let theirs = |l: &SeatLook| {
        before(l.date)
            && (live || !(college || nfl && l.kind == Kind::ProFilm && (PRO_SCOUT..PERSONNEL).contains(&l.who)))
    };
    for v in s.dept.looks.values_mut() {
        for k in 0..v.len() {
            let l = v[k];
            if headed
                && l.who == HC as u32
                && before(l.date)
                && let Some(m) = me
                && !v.iter().any(|x| x.who == m && x.kind == l.kind && x.date == l.date)
            {
                v[k].who = m;
            }
        }
        v.retain(|l| Some(l.who) == me || !theirs(l));
    }
    s.dept.looks.retain(|_, v| !v.is_empty());
    let dept = &mut s.dept;
    dept.assignments.retain(|a| !before(a.since));
    dept.asks.retain(|a| !before(a.2));
    dept.days_log.retain(|x| !before(x.0));
    dept.film_list.retain(|x| !before(x.1));
    dept.reached.retain(|x| !before(x.date));
    dept.sweeps.retain(|x| !before(x.asked));
    dept.swept.retain(|x| !before(x.1));
    if live {
        dept.instructions.clear();
        dept.eval_days = Default::default();
        dept.areas.clear();
        dept.reach_look = Default::default();
        // The next college's file is taken over whole, also at a school you
        // worked at before.
        dept.inherited = None;
    }

    let own = &mut s.own;
    // The May review is the club's: its scouts stay on, and the men you had
    // signed from the 1st of June are free again. An old file's review is
    // the old club's when it opened, after the draft, before your first day.
    let drafted = w.dates.draft[2].date;
    if let Some(r) = own.review.take_if(|r| club || r.year == drafted.year() && before(drafted.add(1))) {
        s.market.extend(r.hires.into_iter().map(|h| h.1));
    }
    own.trips.retain(|t| t.done || !before(t.date) && !live);
    own.meetings.retain(|m| !before(m.date));
    if club {
        own.minimums.clear();
        own.service = Default::default();
        own.service_next = None;
    }
    if live || !college {
        // The program's personnel staff, and how open its practices are.
        own.personnel.clear();
        own.openness = 1;
    }
    s.pro.tryouts.retain(|t| !before(t.1));

    // The staff's cut-ups for you, and a day at the job that was under way.
    s.film.queue.retain(|q| !before(q.sent));
    if live {
        s.film.there.visit = None;
        s.film.there.camp = None;
        s.film.version = s.film.version.wrapping_add(1);
    }

    // The classes you graded stay with you (your eye learns from them); who
    // on the old staff read each man best is that staff's record. A draft
    // class is graded in April, a recruiting class in February.
    let r = &mut s.records;
    for (rows, month) in [(&mut r.drafts, 4), (&mut r.classes, 2)] {
        for g in rows.iter_mut().filter(|g| before(Date::ymd(g.year, month, 28))) {
            g.numbers = None;
            if g.lead != me {
                g.lead = None;
            }
        }
    }

    // A family you talked to about your old school doesn't move to the new one.
    for p in s.pitches.list.iter_mut().filter(|p| before(p.date)) {
        p.done = true;
    }
    // What you sent the old club's people to find out stays with them.
    w.folk.live.persona.draft.questions.retain(|q| q.done || !before(q.asked));
}

/// You left with the club's war room open, between two nights of the draft
/// or on one: the club makes the rest of its picks as the others do.
pub(crate) fn leave_draft(w: &mut World) {
    let yours = readers::seat_front_office(w);
    let Some(l) = w.scouting.live.take_if(|l| Some(l.team) != yours) else { return };
    let mut run = l.run;
    // On the last day no later night opens to catch up: its picks are made
    // now, and the undrafted rush follows.
    if l.rush || l.night >= 2 && !l.waiting {
        while !run.done() {
            recruiting::draft_step(w, &mut run, None, None);
        }
        recruiting::draft_end(w, run, None);
    } else {
        w.draft_run = Some(run);
    }
}
