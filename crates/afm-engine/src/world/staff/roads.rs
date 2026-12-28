//! Leaving a job by choice, and what a coach does without one (coaching
//! careers gap 6; people topics 13 and 14). You can resign or retire on any
//! day. A coach out of a job, you or anyone else, has the roads real ones
//! take besides the next search: an analyst post on a college staff, a
//! television or radio job, or a year away from it.
//!
//! What real fired head coaches did next is counted in
//! `data/real-world/coach_after_firing.json`: 279 men fired by FBS programs
//! and NFL clubs, 35% of them out of coaching the next season, about a fifth
//! of those on television or radio.
//!
//! Money is not here: what leaving costs or pays (exit money, an offset on
//! a buyout) is `deals::ended`'s, and what the next job then costs his new
//! team `deals::hired`'s.

use super::*;
use crate::calendar::{Date, date_text};
use crate::same::Same;
use crate::world::coach::{Away, Desk, Junior, Post, Road};
use crate::world::folk::Team;
use crate::world::front_office::planned;

/// Why you left a job you gave up yourself.
pub const RESIGNED: &str = "resigned";
/// Why you left after turning down the head job your interim season earned
/// you (`staff::interim`).
pub const DECLINED: &str = "turned the job down after the interim season";
/// Why you left a job when you retired.
pub const RETIRED: &str = "retired";

// ---------------------------------------------------------------------------
// The roads, for anyone out of a job
// ---------------------------------------------------------------------------

/// The road a coach out of a job is on.
pub fn of(w: &World, c: usize) -> Option<Away> {
    let co = w.coaches.get(c)?;
    if co.retired || co.job.is_some() { None } else { co.away }
}

/// Whether he takes no calls now: retired, or not back yet from the time he
/// said he'd take.
pub fn sitting_out(w: &World, c: usize) -> bool {
    of(w, c).is_some_and(|a| a.road == Road::Retired || cycle_year(w) < a.back)
}

/// Whether he is on television or radio.
pub fn on_air(w: &World, c: usize) -> bool {
    of(w, c).is_some_and(|a| matches!(a.road, Road::Television(_)))
}

/// What a coach with no job does now, in words for every screen that names
/// him ("On national television", "Analyst at Alabama"). None for a man in a
/// job, or one only looking for the next.
pub fn words(w: &World, c: usize) -> Option<String> {
    let co = w.coaches.get(c)?;
    if co.job.is_some() {
        return None;
    }
    if let Some(j) = co.junior_now() {
        let at = market::employer_name(w, j.employer);
        return Some(format!("{} at {at}", crate::text::upper_first(j.post.name())));
    }
    if co.retired {
        return Some(teachers::now(co).unwrap_or("Retired").into());
    }
    match co.away?.road {
        Road::Television(d) => Some(desk_words(d).into()),
        Road::YearOut => sitting_out(w, c).then(|| "Taking a year out".into()),
        Road::Teaching => sitting_out(w, c).then(|| teachers::TEACHING.into()),
        Road::Retired => Some("Retired".into()),
    }
}

pub fn desk_words(d: Desk) -> &'static str {
    match d {
        Desk::National => "On national television",
        Desk::Conference => "On a conference network",
        Desk::Local => "On local radio",
    }
}

/// His name for a national network's desk, and for a conference network's
/// (proposed, not confirmed). A head coach's name settles near three
/// quarters of his standing, so a national desk takes a man at the top of
/// the trade.
const NATIONAL: f64 = 12.0;
const CONFERENCE: f64 = 8.0;

/// The biggest television or radio job his name gets him: a national
/// network, a conference's (a man who has worked in college football), or
/// the local broadcast. None for a man who has never coached above high
/// school.
pub fn desk_for(w: &World, c: usize) -> Option<Desk> {
    let co = w.coaches.get(c)?;
    let worked = |f: &dyn Fn(Employer) -> bool| co.history.iter().any(|s| f(s.employer));
    let college = worked(&|e| matches!(e, Employer::College(_)));
    let pro = worked(&|e| matches!(e, Employer::Nfl(_)));
    let name = co.name_value();
    if !college && !pro {
        None
    } else if name >= NATIONAL {
        Some(Desk::National)
    } else if college && name >= CONFERENCE {
        Some(Desk::Conference)
    } else {
        Some(Desk::Local)
    }
}

/// A name fades for a man out of the game's sight: this share of it a year,
/// nothing on national television, half on a conference network (proposed,
/// not confirmed).
const FADE: f64 = 0.08;

/// The year's fade, once everyone has aged: a coach with no job and no
/// off-field post is a year further from people's minds.
pub(crate) fn fade(w: &mut World, c: usize) {
    let co = &w.coaches[c];
    if co.retired || co.job.is_some() || co.junior_now().is_some() || co.renown <= 0.0 {
        return;
    }
    let seen = match co.away.map(|a| a.road) {
        Some(Road::Television(Desk::National)) => 0.0,
        Some(Road::Television(Desk::Conference)) => 0.5,
        _ => 1.0,
    };
    let co = &mut w.coaches[c];
    co.renown = clamp(co.renown * (1.0 - FADE * seen), 1.0, 20.0);
}

// ---------------------------------------------------------------------------
// The AI's fired head coaches
// ---------------------------------------------------------------------------

/// Whether a fired head coach sits out the next season, as a logistic fit to
/// the 279 real ones (`coach_after_firing.json`): a Group of 5 man of 50,
/// what a power program's or an NFL club's guaranteed money adds, and each
/// ten years of age. Of the real men 22% sat out after a Group of 5 job, 45%
/// after a power one and 37% after an NFL one; 18% under 45, 51% at 60 and
/// over.
const OUT: f64 = -1.43;
const OUT_POWER: f64 = 1.05;
const OUT_NFL: f64 = 0.73;
const OUT_AGE: f64 = 0.066;
/// From this age the world's own retirements (the carousel's) add the rest,
/// so the fit's age stops here.
const OUT_AGE_TOP: f64 = 60.0;
/// The chance a man out for a season stays out for the next too, year by
/// year: of the 80 real ones who came back, 32 sat out two or more, and 15
/// of those three or more.
const LONGER: f64 = 0.4;
/// The most seasons he sits out before he takes calls again.
const LONGEST: i32 = 5;
/// A point of ambition past the middle (proposed, not confirmed): the
/// driven man takes the next job, whatever it is.
const OUT_AMBITION: f64 = -0.1;

/// Of those who sat out, the share on television or radio (of 99 men, 16 by a
/// strict read of their articles, 22 by a loose one), for a man with the typical fired coach's name; each
/// point of name moves it (proposed, not confirmed).
const TV: f64 = 0.2;
const TV_NAME: f64 = 0.06;
const TV_TYPICAL: f64 = 9.0;

/// The chance he sits out next season.
pub(crate) fn out_chance(w: &World, c: usize, e: Employer) -> Option<f64> {
    let at =
        match e {
            Employer::College(p) if w.programs[p].division == Division::FBS => {
                if w.programs[p].power_conference(w.year) { OUT_POWER } else { 0.0 }
            }
            Employer::Nfl(_) => OUT_NFL,
            _ => return None,
        };
    let co = &w.coaches[c];
    let x = OUT
        + at
        + OUT_AGE * ((co.age as f64).min(OUT_AGE_TOP) - 50.0)
        + OUT_AMBITION * (co.personality.ambition - 10.0);
    Some(1.0 / (1.0 + (-x).same_exp()))
}

/// An AI head coach fired by an FBS program or an NFL club decides what he
/// does next, the day he goes: look for work, or take the season off, on
/// television if a network wants him. Keyed, so no shared draw moves.
pub(crate) fn after_firing(w: &mut World, c: usize, e: Employer) {
    if market::is_you(w, c) || w.coaches[c].retired {
        return;
    }
    let Some(chance) = out_chance(w, c, e) else { return };
    let cycle = cycle_year(w);
    let seed = w.options.seed as u64 ^ 0x0F1_6ED0 ^ ((w.year as u64) << 32);
    let u = |k: u64| crate::world::season::key_uniform(seed ^ k, c as u64);
    if u(1) >= chance {
        return;
    }
    let desk = desk_for(w, c).filter(|d| *d != Desk::Local);
    let tv = clamp(TV + TV_NAME * (w.coaches[c].name_value() - TV_TYPICAL), 0.02, 0.8);
    let road = match desk {
        Some(d) if u(2) < tv => Road::Television(d),
        _ => Road::YearOut,
    };
    let back = cycle + seasons_out(|k| u(2 + k));
    w.coaches[c].away = Some(Away { road, since: w.today, back });
}

/// How many seasons a man who sits out misses before he takes calls again
/// (`LONGER`, `LONGEST`), on his own draws from the first on.
pub(super) fn seasons_out(u: impl Fn(u64) -> f64) -> i32 {
    1 + (1..LONGEST).take_while(|&k| u(k as u64) < LONGER).count() as i32
}

// ---------------------------------------------------------------------------
// Leaving by choice
// ---------------------------------------------------------------------------

/// What leaving in the middle of a season costs a head coach's standing, as
/// his own level sees it, and half of that his name; more once the
/// postseason has begun (people topic 14; the sizes proposed, not
/// confirmed). An assistant pays half.
const COST: f64 = 1.0;
const COST_POST: f64 = 1.5;

/// Where his team is in its season.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// No game left, or none yet this year.
    Offseason,
    /// Games left on the schedule.
    Season,
    /// Alive after the last regular-season game: a bowl, a playoff.
    Postseason,
}

pub fn moment(w: &World, team: Team) -> Moment {
    let d = w.today;
    if d < w.dates.fall_camp || planned::season_over(w, team, d) {
        return Moment::Offseason;
    }
    match planned::last_regular(w, team) {
        Some(last) if d > last => Moment::Postseason,
        Some(_) => Moment::Season,
        None => Moment::Offseason,
    }
}

/// What leaving today takes off your standing and your name.
fn cost(w: &World, job: Job) -> f64 {
    let c = match moment(w, Team::from_employer(job.employer)) {
        Moment::Offseason => 0.0,
        Moment::Season => COST,
        Moment::Postseason => COST_POST,
    };
    if job.role == Role::HeadCoach { c } else { 0.5 * c }
}

/// The recruits committed to a program who haven't signed: a head coach's
/// leaving can reopen them (`recruiting::decommit_after_firing`).
pub fn unsigned(w: &World, p: usize) -> usize {
    let high = |x: &crate::world::Person| x.stage == crate::world::Stage::HighSchool && x.cal.signed.is_none();
    w.kept_commits(&[p]).into_iter().filter(|&i| high(&w.people[i])).count()
}

/// Resigns from your job today.
pub fn resign(w: &mut World) -> Result<String, String> {
    let job = market::your_job(w).ok_or("You have no job to resign from.")?;
    ready(w)?;
    let name = market::employer_name(w, job.employer);
    give_up(w, job, RESIGNED);
    // A high school head coach gives up the coaching stipend, not the
    // classroom: he still teaches there until he takes another job.
    if let (Employer::HighSchool(s), Role::HeadCoach) = (job.employer, job.role) {
        market::kept_teaching(w, s);
    }
    Ok(format!("You resigned at {name}."))
}

/// Retires from coaching today, from a job or without one. Only you end
/// your career, and only you can take it back ([`choose`], `Choice::Look`).
pub fn retire(w: &mut World) -> Result<String, String> {
    let me = market::me(w).ok_or("No career.")?;
    if of(w, me).is_some_and(|a| a.road == Road::Retired) {
        return Err("You're retired already.".into());
    }
    ready(w)?;
    match market::your_job(w) {
        Some(job) => give_up(w, job, RETIRED),
        None => {
            leave_post(w, me);
            market::retired_reveal(w, None);
        }
    }
    set(w, me, Road::Retired, i32::MAX);
    market::drop_offers(w);
    market::note(w, "Retired from coaching.".into());
    Ok("You retired from coaching.".into())
}

/// A game under way has to end first: the team is on the field with you.
fn ready(w: &World) -> Result<(), String> {
    if w.live.as_ref().is_some_and(|l| l.date == w.today) {
        return Err("Your game is under way. Finish it first.".into());
    }
    Ok(())
}

fn give_up(w: &mut World, job: Job, why: &'static str) {
    let Some(me) = market::me(w) else { return };
    let cost = cost(w, job);
    if cost > 0.0 {
        nudge_standing(w, me, -cost);
        let co = &mut w.coaches[me];
        co.renown = clamp(co.name_value() - 0.5 * cost, 1.0, 20.0);
    }
    walk_away(w, me, why);
}

/// A coach walks away from his job today: you by your own choice, or on your
/// doctor's word (coach life CL1), an AI coach after his doctor's warning
/// (lane CL7, `folk::coach_life`). The job is filled the way any job is: a
/// college searches, and in the summer names an interim for the season as it
/// does after any summer exit; a club or a high school in season names its
/// interim as it does after a firing; every other job is filled now (a high
/// school's coordinator chair waits for its head coach, `hs_staff_year`).
///
/// Money: nobody owes him the rest of his deal, and going first saves nothing
/// (`deals::ended`); a man who goes to another job owes his exit money.
pub(in crate::world) fn walk_away(w: &mut World, c: usize, why: &'static str) {
    let Some(j) = w.coaches[c].job else { return };
    let head = j.role == Role::HeadCoach;
    let o = Opening { employer: j.employer, role: j.role, prestige: employer_prestige(w, j.employer) };
    // The search for the next man never calls you back about it.
    if market::is_you(w, c) {
        market::passed_on(w, j.employer, j.role);
    }
    // Between spring ball and fall camp the staff's best coordinator has the
    // season, and the search waits for its end (`summer_exits`).
    if let Employer::College(p) = j.employer
        && head
        && interim::summer_takeover(w, j.employer)
        && w.programs[p].sideline.is_none()
    {
        summer_exit(w, p, c, why);
        set_nfl_coaching(w);
        return;
    }
    // The news has it as it has any head coach who goes.
    retirement_news(w, c, j, why);
    match j.employer {
        Employer::Nfl(t)
            if head && w.nfl_season.as_ref().is_some_and(|s| s.started && !s.booked && s.champion.is_none()) =>
        {
            let record = w.nfl_season.as_ref().map_or((0, 0), |s| (s.wins[t], s.losses[t]));
            leave(w, c, why);
            midseason::name_interim(w, t, record);
        }
        Employer::College(p) => {
            let games = head.then(|| settle_games(w, p, c)).flatten();
            leave(w, c, why);
            if head {
                if let Some(t) = games {
                    fired_interim(w, p, &t);
                }
                crate::world::recruiting::decommit_after_firing(w, p);
            }
            schedule_search(w, o);
        }
        // Games played and games left: his interim has the rest.
        Employer::HighSchool(s)
            if head
                && w.hs_season.as_ref().and_then(|hs| hs.results.get(s)).is_some_and(|t| t.games() > 0)
                && !planned::season_over(w, Team::High(s), w.today)
                && midseason::hs_leaves(w, s, c, why).is_some() => {}
        _ => {
            leave(w, c, why);
            fill_now(w, j.employer, j.role, o.prestige);
        }
    }
    set_nfl_coaching(w);
}

// ---------------------------------------------------------------------------
// Your roads
// ---------------------------------------------------------------------------

/// What you do without a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Look for the next job: searches call, as from the day you were out.
    Look,
    Television,
    YearOut,
    /// An analyst's post on this program's staff.
    Analyst(usize),
}

/// Takes a road out of work, or goes back to looking.
pub fn choose(w: &mut World, choice: Choice) -> Result<String, String> {
    let me = market::me(w).ok_or("No career.")?;
    if w.coaches[me].job.is_some() {
        return Err("You have a job. Resign first.".into());
    }
    let cycle = cycle_year(w);
    match choice {
        Choice::Look => {
            let was = words(w, me);
            if w.coaches[me].away.is_none() && w.coaches[me].junior_now().is_none() {
                return Err("You're looking for work already.".into());
            }
            let retired = of(w, me).is_some_and(|a| a.road == Road::Retired);
            leave_post(w, me);
            w.coaches[me].end_road();
            let said = if retired { "Back from retirement" } else { "Looking for a job again" };
            market::note(w, format!("{said}{}.", was.map_or(String::new(), |x| format!(" (was: {x})"))));
            Ok(format!("{said}. Searches can call you from today."))
        }
        Choice::Television => {
            let desk = desk_for(w, me).ok_or("No station calls: you haven't coached above high school yet.")?;
            leave_post(w, me);
            // On the air he still takes calls: his bosses know a coach goes
            // back when the right job comes.
            set(w, me, Road::Television(desk), cycle);
            let said = desk_words(desk);
            market::note(w, format!("{said}."));
            Ok(format!("{said}. You still take calls about jobs."))
        }
        Choice::YearOut => {
            if of(w, me).is_some_and(|a| a.road == Road::YearOut) {
                return Err("You're taking the year out already.".into());
            }
            leave_post(w, me);
            set(w, me, Road::YearOut, cycle + 1);
            market::drop_offers(w);
            let until = date_text(back_on(w));
            market::note(w, format!("Taking a year out, until {until}."));
            Ok(format!("You're taking a year out. No one calls until {until}."))
        }
        Choice::Analyst(p) => {
            let post = analyst_posts(w).into_iter().find(|x| x.program == p);
            let post = post.ok_or("They have no post for you.")?;
            leave_post(w, me);
            w.coaches[me].end_road();
            join(w, me, &post);
            let at = w.program_name(p).to_string();
            market::note(w, format!("Analyst at {at}."));
            Ok(format!("You're an analyst at {at}. You still take calls about jobs."))
        }
    }
}

fn set(w: &mut World, me: usize, road: Road, back: i32) {
    w.coaches[me].away = Some(Away { road, since: w.today, back });
}

/// The day a year out taken today ends: the next fall camp, when the new
/// hiring cycle begins (`cycle_year`).
pub fn back_on(w: &World) -> Date {
    if w.today < w.dates.fall_camp {
        w.dates.fall_camp
    } else {
        crate::calendar::YearDates::new(w.dates.season + 1).fall_camp
    }
}

/// Ends the analyst post you hold.
fn leave_post(w: &mut World, me: usize) {
    if w.coaches[me].junior_now().is_some() {
        end_junior(w, me);
    }
}

/// Your road's day: your post's head coach gets to know you month by month,
/// and your year out ends on its day, when searches can call again and your
/// inbox says so.
pub(crate) fn day(w: &mut World) {
    let Some(me) = market::me(w) else { return };
    known_at_post(w, me);
    if of(w, me).is_some_and(|a| a.road == Road::YearOut) && !sitting_out(w, me) {
        w.coaches[me].end_road();
        market::tell(w, "Your year out is over. Searches can call you again; the Job market lists what's open.");
    }
}

/// A program that would make you an analyst.
#[derive(Clone, Debug)]
pub struct AnalystPost {
    pub program: usize,
    pub group: Group,
    pub pay: f64,
    /// Why they'd have you.
    pub why: String,
    /// How well its head coach knows you, 0-1.
    knows: f64,
}

/// How many programs' posts you hear about.
const POSTS: usize = 8;

/// The analyst posts open to you while you have no job (Steve Sarkisian,
/// Butch Jones and Mike Locksley were Alabama analysts between jobs; 18% of
/// fired FBS head coaches were off the field on a staff the next season): a
/// head coach who knows you has one for you, and so do some programs where a
/// man of your standing would help the staff, a keyed few each cycle
/// (proposed, not confirmed). The rules don't cap analysts, so a post is
/// made for a man they want. The program that let you go this cycle doesn't
/// call.
pub fn analyst_posts(w: &World) -> Vec<AnalystPost> {
    let Some(me) = market::me(w) else { return Vec::new() };
    let co = &w.coaches[me];
    if co.job.is_some() || (crate::world::infractions::yours::barred(w)) {
        return Vec::new();
    }
    let cycle = cycle_year(w);
    let left = co.history.last().filter(|s| s.to >= cycle).map(|s| s.employer);
    let group = match co.history.last().map(|s| s.role) {
        Some(Role::PositionCoach(g)) => g,
        _ => co.came_up,
    };
    let here = co.junior_now().map(|j| j.employer);
    let seed = w.options.seed as u64 ^ 0xA7A_1057 ^ ((cycle as u64) << 32);
    let mut out: Vec<AnalystPost> = Vec::new();
    for (p, prog) in w.programs.iter().enumerate() {
        let e = Employer::College(p);
        if !prog.plays(w.year) || left == Some(e) || here == Some(e) {
            continue;
        }
        let Some(hc) = prog.head_coach else { continue };
        let knows = market::known_by(w, hc).unwrap_or(0.0);
        // Where his standing would lift the staff: how far he stands above
        // the job's own level, against its size.
        let lifts = standing_at(w, me, e) / 20.0 - 0.6 * prog.prestige;
        let chance = clamp(0.25 * lifts, 0.0, 0.12);
        let asked = crate::world::season::key_uniform(seed, p as u64) < chance;
        if knows <= 0.0 && !asked {
            continue;
        }
        let name = &w.coaches[hc].name;
        let why = if knows > 0.0 {
            format!("{name} knows you and wants your eyes on his staff's work.")
        } else {
            format!("{name} has room for an experienced coach on his staff.")
        };
        out.push(AnalystPost { program: p, group, pay: junior_pay(w, e, Post::Analyst), why, knows });
    }
    out.sort_by(|a, b| {
        b.knows
            .same_cmp(&a.knows)
            .then(w.programs[b.program].prestige.same_cmp(&w.programs[a.program].prestige))
            .then(a.program.cmp(&b.program))
    });
    out.truncate(POSTS);
    out
}

/// You start the post.
fn join(w: &mut World, me: usize, post: &AnalystPost) {
    w.coaches[me].junior = Some(Junior {
        employer: Employer::College(post.program),
        post: Post::Analyst,
        group: post.group,
        since: w.year,
        until: None,
    });
}

/// What a month on his staff adds to how well its head coach knows you, and
/// how well he can come to know a man off the field (proposed, not
/// confirmed).
const MONTH_KNOWN: f64 = 0.1;
const POST_KNOWN: f64 = 0.6;

/// The first of each month on your post, its head coach knows you a little
/// better, as he would any man on his staff, so his next opening is one
/// you're called about.
fn known_at_post(w: &mut World, me: usize) {
    let Some(j) = w.coaches[me].junior_now().filter(|_| w.today.day() == 1) else { return };
    let Employer::College(p) = j.employer else { return };
    let Some(hc) = w.programs[p].head_coach else { return };
    let known = market::known_by(w, hc).unwrap_or(0.0);
    let now = (known + MONTH_KNOWN).min(POST_KNOWN);
    market::meet(w, hc, format!("You were an analyst on his staff at {}", w.program_name(p)), now as f32);
}

/// Whether you work for this program as an analyst and would take the job:
/// its search reads you with everyone else, before it promotes another man
/// from the building.
pub(super) fn your_post(w: &World, e: Employer, r: Role) -> bool {
    market::me(w).is_some_and(|m| w.coaches[m].junior_now().is_some_and(|j| j.employer == e))
        && market::candidate(w, e, r)
}
