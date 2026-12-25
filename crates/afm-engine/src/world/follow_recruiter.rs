//! Recruits follow their recruiter (talk direction item 19, lane TD9): when
//! any college coach changes schools, the kids he recruited weigh following
//! him, by the rule your own men's commits already use (`carousel`'s
//! `reopen_chance` and `follow_to`). A kid who has signed is held by the
//! world's signing rules and is never read here.
//!
//! - An assistant (or you) who leaves a college for another job: each
//!   unsigned commit whose recruiter he was reopens at `reopen_chance`, his
//!   old staff calling every one of them that day, as staffs do.
//! - A head coach who leaves a college head job: his class reopens by the
//!   firing rule (`recruiting::decommit_after_firing`, unchanged); he
//!   closed on every kid in it, so each one who reopened weighs him too.
//! - Of the kids who reopen, `FOLLOW` follow him when his new college is
//!   near the old one's level and takes a kid of his stars; the rest wait
//!   and choose again.
//!
//! Your own men leaving your staff keep their week of wavering and your
//! call (`carousel::departed`); everyone else's commits settle the day the
//! man is hired. Sizes are the carousel's, proposed, not confirmed.
//!
//! Real: Lane Kiffin's move from Ole Miss to LSU (November 2025) took Ole
//! Miss commits with him; position coaches bring a commit or two when they
//! move in the early signing era.

use std::collections::HashMap;

use crate::calendar::Date;
use crate::world::coach::{Employer, Role};
use crate::world::ground::staff::carousel::{FOLLOW, follow_to, reopen_chance};
use crate::world::{CommitTiming, Stage, World};
use rayon::prelude::*;

/// A kid who weighs following a coach who left his school today.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Weighs {
    pub(crate) day: Date,
    pub(crate) kid: u32,
    pub(crate) coach: u32,
    pub(crate) from: u32,
    /// He already reopened (a head coach's class, by the firing rule).
    pub(crate) reopened: bool,
}

/// The unsigned high school and prep commits to each college today, by
/// person index (built once a day, read again at use).
fn commits_at(w: &mut World, prog: usize) -> Vec<usize> {
    let today = w.today;
    if w.commit_book.as_ref().is_none_or(|b| b.0 != today) {
        let rows: Vec<(usize, usize)> = w
            .people
            .par_iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let c = p.cal.commit?;
                (matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) && p.cal.signed.is_none()).then_some((c.0, i))
            })
            .collect();
        let mut book: HashMap<usize, Vec<usize>> = HashMap::new();
        for (c, i) in rows {
            book.entry(c).or_default().push(i);
        }
        w.commit_book = Some((today, book));
    }
    w.commit_book.as_ref().and_then(|b| b.1.get(&prog)).cloned().unwrap_or_default()
}

/// Whether he is still an unsigned commit to `prog`.
fn still_committed(w: &World, i: usize, id: u32, prog: usize) -> bool {
    w.people.get(i).is_some_and(|p| {
        p.player.id == id
            && matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
            && p.cal.signed.is_none()
            && p.cal.commit.is_some_and(|c| c.0 == prog)
    })
}

/// Who recruited a kid to `prog`: your staff's areas at your seat, else the
/// staff's own split of the states (the other programs' areas, never yours).
fn recruiter(w: &World, prog: usize, i: usize, seat: Option<usize>) -> Option<usize> {
    if seat == Some(prog) {
        crate::world::scouting::dept::recruiter_for(w, prog, i)
    } else {
        crate::world::scouting::dept::default_area_coach(w, prog, w.people[i].home_state as u8)
    }
}

/// A coach is leaving his college job for another (`staff::leave`), still on
/// its staff: the commits he recruited there are noted to weigh him once he
/// is hired. A head coach's class is read by the firing rule instead
/// (`head_left`); your own men are your carousel's.
pub(crate) fn leaving(w: &mut World, coach: usize) {
    let Some(job) = w.coaches.get(coach).and_then(|c| c.job) else { return };
    let Employer::College(from) = job.employer else { return };
    let you = crate::world::front_office::market::is_you(w, coach);
    let seat = crate::world::ground::staff::seat_program(w);
    if job.role == Role::HeadCoach && !you {
        return;
    }
    if seat == Some(from) && !you {
        return;
    }
    let day = w.today;
    let kids: Vec<usize> = commits_at(w, from)
        .into_iter()
        .filter(|&i| {
            let id = w.people.get(i).map_or(0, |p| p.player.id);
            still_committed(w, i, id, from)
                && (job.role == Role::HeadCoach || recruiter(w, from, i, seat) == Some(coach))
        })
        .collect();
    w.recruit_weighs.retain(|x| x.day == day);
    for i in kids {
        let kid = w.people[i].player.id;
        w.recruit_weighs.push(Weighs { day, kid, coach: coach as u32, from: from as u32, reopened: false });
    }
}

/// A head coach left the college head job at `from` for another job and
/// these kids reopened by the firing rule: each weighs following him.
pub(crate) fn head_left(w: &mut World, coach: usize, from: usize, reopened: Vec<u32>) {
    let day = w.today;
    w.recruit_weighs.retain(|x| x.day == day);
    for kid in reopened {
        w.recruit_weighs.push(Weighs { day, kid, coach: coach as u32, from: from as u32, reopened: true });
    }
}

/// He's hired (`staff::hire`): the kids who weigh him decide. One who
/// holds stays committed; one who reopens follows him to a college near his
/// old school's level, or waits and chooses again.
pub(crate) fn hired(w: &mut World, coach: usize, employer: Employer) {
    if w.recruit_weighs.is_empty() {
        let yours = matches!(employer, Employer::College(q) if Some(q) == crate::world::ground::staff::seat_program(w));
        crate::world::folk::persona::his_word::hired(w, coach, yours, &[], &[]);
        return;
    }
    let day = w.today;
    let (mine, rest): (Vec<Weighs>, Vec<Weighs>) =
        w.recruit_weighs.iter().copied().partition(|x| x.coach == coach as u32 && x.day == day);
    w.recruit_weighs = rest.into_iter().filter(|x| x.day == day).collect();
    let to = match employer {
        Employer::College(q) => Some(q),
        _ => None,
    };
    let seat = crate::world::ground::staff::seat_program(w);
    let mut came: Vec<String> = Vec::new();
    // His word to you to bring them (talk direction item 20), judged on
    // these kids: who weighed him and who came.
    let yours = to.is_some() && to == seat;
    let mut weighed: Vec<u32> = Vec::new();
    let mut followed: Vec<u32> = Vec::new();
    for x in mine {
        let from = x.from as usize;
        let Some(i) = crate::world::scouting::place(w, x.kid) else { continue };
        let pair = x.kid as u64 | (x.coach as u64) << 32;
        // His push on the kid, when he gave you his word to bring him and
        // the job is yours (item 20): it adds to the pull to reopen and to
        // follow him.
        let push = if yours { crate::world::folk::persona::his_word::push(w, coach, x.kid, i) } else { 0.0 };
        weighed.push(x.kid);
        if !x.reopened {
            if !still_committed(w, i, x.kid, from) {
                continue;
            }
            let chance = reopen_chance(w, from, i, true) + push;
            if crate::world::front_office::key(w, 0x7D9_0001 ^ day.0 as u64, pair) >= chance {
                continue;
            }
        } else if w.people[i].cal.commit.is_some() || w.people[i].cal.signed.is_some() {
            // He found another school the same day.
            continue;
        }
        let stars = w.people[i].stars;
        // A service academy takes only a boy who has applied (`can_admit`).
        let near = follow_to(w, from, to, stars)
            .filter(|&q| crate::world::recruiting::can_admit(&w.programs[q], &w.people[i]));
        let follows =
            near.is_some() && crate::world::front_office::key(w, 0x7D9_0002 ^ day.0 as u64, pair) < FOLLOW + push;
        let age = w.people[i].row_age();
        let school = w.programs[from].real_name.clone();
        let man = w.coaches[coach].name.clone();
        match near.filter(|_| follows) {
            Some(q) => {
                let p = &mut w.people[i];
                if !p.cal.offers.contains(&q) {
                    p.cal.offers.push(q);
                }
                crate::world::recruiting::commit_now(w, i, q, day, false);
                followed.push(x.kid);
                let to_name = w.programs[q].real_name.clone();
                if seat == Some(from) {
                    let why = format!("He followed {man}, who recruited him to you, to {to_name}.");
                    crate::world::front_office::signing_day::because(w, x.kid, why);
                }
                w.people[i].note(format!("At {age} he followed {man}, who recruited him to {school}, to {to_name}."));
                if seat == Some(q) {
                    came.push(format!(
                        "{} ({}-star {}) was committed to {school} for {man}. He follows him here.",
                        w.people[i].name, stars, w.people[i].player.position
                    ));
                }
            }
            None if !x.reopened => {
                w.kept.note_day(day, i);
                let p = &mut w.people[i];
                p.cal.commit = None;
                p.cal.commit_timing = Some(CommitTiming::Late);
                p.note(format!(
                    "At {age} he reopened his recruitment when {man}, who recruited him to {school}, left."
                ));
                w.log.decommits += 1;
            }
            None => {}
        }
    }
    crate::world::folk::persona::his_word::hired(w, coach, yours, &weighed, &followed);
    // Your new man (or you) brought commits with him: a word in your inbox.
    if let Some(prog) = seat.filter(|_| !came.is_empty())
        && to == Some(prog)
    {
        let you = crate::world::front_office::market::is_you(w, coach);
        let from = if you { crate::world::ground::week::coordinator(w, prog) } else { Some(coach) };
        if let Some(from) = from {
            let subject = if came.len() == 1 { "A commit follows".to_string() } else { "Commits follow".to_string() };
            let mut body = came;
            body.push(if you {
                "They came because of you, Coach. They're in the class now.".to_string()
            } else {
                "They came because of me, Coach. They're in our class now.".to_string()
            });
            crate::world::ground::staff::memo(w, day, 9 * 60, from, subject, body, 2);
        }
    }
}
