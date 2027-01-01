//! Your side of the coaching market (lane 10; first-playable topic 2,
//! people topics 2, 13, 14 and 15): starting without a job, assistant
//! jobs, offers that come to you, the people from the world's history who
//! know you, and your family, who move with you or don't.
//!
//! Teams judge you as they judge every candidate: the built search scores
//! you with the same formula, from your own keyed stream, plus what a
//! committee really weighs about a person (someone on the staff knows
//! you, you're from here). When you'd be the hire the job waits for your
//! answer, as a real offer does, and goes to the next name if you say no.

use crate::calendar::date_text;
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::positions::Position;
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::world::coach::{Employer, Group, Role};
use crate::world::yours::{self, Letter, News, Weight};
use crate::world::{Seat, World};

use super::key;

const SALT: u64 = 0x3A2C_0000;

/// Which jobs you let it be known you want (your agent and your network
/// put your name in), and whether you listen while you have a job.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Interest {
    /// While employed: take calls about other jobs.
    pub listening: bool,
    pub hs_head: bool,
    pub college_head: bool,
    pub coordinator: bool,
    pub position: bool,
    pub nfl: bool,
    /// Head and coordinator jobs in the other pro leagues (the CFL, arena
    /// football, the spring leagues).
    pub other: bool,
    /// Only jobs in these states (empty: anywhere). NFL and other-league
    /// jobs ignore it.
    pub states: Vec<usize>,
    /// The lowest college level you'd coach at: 0 any division, 1 FCS and
    /// up, 2 FBS only (an agent shops a man where his résumé belongs).
    pub college_floor: u8,
}

impl Default for Interest {
    fn default() -> Interest {
        Interest {
            listening: false,
            hs_head: true,
            college_head: true,
            coordinator: true,
            position: true,
            nfl: true,
            other: true,
            states: Vec::new(),
            college_floor: 0,
        }
    }
}

/// A college's rung for the floor: FBS 2, FCS 1, the rest 0.
fn college_rung(w: &World, p: usize) -> u8 {
    match w.programs[p].division {
        crate::world::data::Division::FBS => 2,
        crate::world::data::Division::FCS => 1,
        _ => 0,
    }
}

/// A job offered to you, waiting for your answer.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    pub employer: Employer,
    pub role: Role,
    pub prestige: f64,
    pub made: Date,
    pub until: Date,
    /// Pay a year, in dollars.
    pub pay: f64,
    pub years: u8,
    /// Why they want you, in their words.
    pub why: String,
    /// What it means for your family, in words.
    pub family: String,
    /// The whole deal as it lies on the table, and the talk about it
    /// (`your_deal`; none in a save from before you could talk terms).
    #[serde(default)]
    pub table: Option<super::your_deal::Table>,
}

/// Your market: what you want, your applications, offers, the jobs you
/// turned down or left (not offered again for 60 days), and its story.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Market {
    pub interest: Interest,
    pub applied: Vec<(Employer, Role, Date)>,
    pub offers: Vec<Offer>,
    pub passed: Vec<(Employer, Role, Date)>,
    /// Out of coaching since.
    pub out_since: Option<Date>,
    /// The day you took the job you hold (None: the career's first job,
    /// taken the day it started).
    pub job_since: Option<Date>,
    /// A high school that didn't renew your coaching stipend: you still teach there.
    pub teaching_at: Option<usize>,
    pub log: Vec<(Date, String)>,
    /// A job you signed for while your high school's year (or, by the
    /// college sports law, your team's season) still runs: you finish it
    /// and start then.
    pub signed: Option<Signed>,
    /// The job you lost last and what your boss there says of you, until
    /// the next one (`folk::farewell`).
    pub last_out: Option<crate::world::folk::farewell::Out>,
}

/// A job you said yes to that starts later.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Signed {
    pub offer: Offer,
    pub starts: Date,
}

/// Someone from the world's history who knows you (people topic 2): who,
/// how, when, and how close (0-1).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Known {
    pub coach: usize,
    pub how: String,
    pub from: i32,
    pub to: i32,
    pub strength: f32,
    /// He coached beside you or for you, so he is nobody's mentor to you.
    #[serde(default)]
    pub mate: bool,
}

/// Your family's life (people topic 13): how the household feels about
/// where you are, where you live, since when, how many times you moved
/// them, and what happened.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FamilyLife {
    /// 0-1, hidden: the household's contentment.
    pub mood: f32,
    pub state: Option<usize>,
    pub since: i32,
    pub moves: u32,
    pub log: Vec<(Date, String)>,
    /// Yearly notes already written: (year, kind).
    pub told: Vec<(i32, u8)>,
}

/// A state's name from its postal code.
pub fn state_name(code: &str) -> &'static str {
    const S: [(&str, &str); 51] = [
        ("AL", "Alabama"),
        ("AK", "Alaska"),
        ("AZ", "Arizona"),
        ("AR", "Arkansas"),
        ("CA", "California"),
        ("CO", "Colorado"),
        ("CT", "Connecticut"),
        ("DE", "Delaware"),
        ("DC", "Washington, D.C."),
        ("FL", "Florida"),
        ("GA", "Georgia"),
        ("HI", "Hawaii"),
        ("ID", "Idaho"),
        ("IL", "Illinois"),
        ("IN", "Indiana"),
        ("IA", "Iowa"),
        ("KS", "Kansas"),
        ("KY", "Kentucky"),
        ("LA", "Louisiana"),
        ("ME", "Maine"),
        ("MD", "Maryland"),
        ("MA", "Massachusetts"),
        ("MI", "Michigan"),
        ("MN", "Minnesota"),
        ("MS", "Mississippi"),
        ("MO", "Missouri"),
        ("MT", "Montana"),
        ("NE", "Nebraska"),
        ("NV", "Nevada"),
        ("NH", "New Hampshire"),
        ("NJ", "New Jersey"),
        ("NM", "New Mexico"),
        ("NY", "New York"),
        ("NC", "North Carolina"),
        ("ND", "North Dakota"),
        ("OH", "Ohio"),
        ("OK", "Oklahoma"),
        ("OR", "Oregon"),
        ("PA", "Pennsylvania"),
        ("RI", "Rhode Island"),
        ("SC", "South Carolina"),
        ("SD", "South Dakota"),
        ("TN", "Tennessee"),
        ("TX", "Texas"),
        ("UT", "Utah"),
        ("VT", "Vermont"),
        ("VA", "Virginia"),
        ("WA", "Washington"),
        ("WV", "West Virginia"),
        ("WI", "Wisconsin"),
        ("WY", "Wyoming"),
    ];
    S.iter().find(|x| x.0 == code).map_or("another state", |x| x.1)
}

// ---------------------------------------------------------------------------
// Who you are in the world
// ---------------------------------------------------------------------------

/// Your coach id.
pub fn me(w: &World) -> Option<usize> {
    w.career.as_ref().map(|c| c.coach)
}

pub(crate) fn is_you(w: &World, c: usize) -> bool {
    me(w) == Some(c)
}

/// Your job now, if you have one.
pub fn your_job(w: &World) -> Option<crate::world::coach::Job> {
    me(w).and_then(|c| w.coaches.get(c)).and_then(|c| c.job)
}

pub(crate) fn state_of(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::HighSchool(s) => Some(w.high_schools[s].state),
        Employer::College(p) => Some(w.programs[p].state),
        Employer::Nfl(t) => {
            w.nfl.get(t)?;
            let code = crate::world::franchise::era_in(w, t, w.year)?.state;
            w.states.iter().position(|s| *s.code == *code)
        }
        Employer::Other(_) => None,
    }
}

/// An employer's name.
pub fn employer_name(w: &World, e: Employer) -> String {
    match e {
        Employer::HighSchool(s) => w.school_name(s).to_string(),
        Employer::College(p) => w.program_name(p).to_string(),
        Employer::Nfl(t) => w.nfl_team_name(t),
        Employer::Other(f) => crate::world::pro::other::name(f, w.year).to_string(),
    }
}

/// A role in a title's words ("Offensive coordinator").
pub fn role_title(r: Role) -> String {
    crate::text::upper_first(r.name())
}

/// Coach `c`'s title in the job he holds: "Interim head coach" for you in the
/// season you coach as one (`staff::interim`), else his role.
pub fn title_of(w: &World, c: usize) -> Option<String> {
    let j = w.coaches.get(c)?.job?;
    Some(if crate::world::staff::interim::is_interim(w, c) { "Interim head coach".into() } else { role_title(j.role) })
}

/// Your title in your job: every screen that names your seat reads it.
pub fn your_title(w: &World) -> Option<String> {
    title_of(w, me(w)?)
}

fn post(w: &mut World, d: Date, level: Level, text: String, decision: bool) {
    let mut e = Event::new(
        d,
        level,
        if decision { Kind::Deadline } else { Kind::News },
        if decision { Loudness::Medium } else { Loudness::Small },
        text,
    )
    .rule("Your career");
    if decision {
        e = e.decision();
    }
    w.calendar.post(e);
}

/// Word from your boss about your seat (`staff::hot_seat`): a letter, kept
/// in your career's log. A seat that is `hot` stops your day and a holiday.
pub(crate) fn seat_word(w: &mut World, text: String, hot: bool) {
    let Some(job) = your_job(w) else { return };
    let today = w.today;
    log(w, text.clone());
    post(w, today, level_of(job.employer), text.clone(), false);
    let line = if hot { "Your seat is hot" } else { "The talk about your job is over" };
    let n = News::new(w, format!("job:seat:{}", today.0), yours::Group::Job, line)
        .note(text.clone())
        .weight(if hot { Weight::Stop } else { Weight::Letter })
        .letter(Letter { from: yours::From::Staff, subject: line.into(), body: vec![text] });
    yours::tell(w, n);
}

fn level_of(e: Employer) -> Level {
    match e {
        Employer::HighSchool(_) => Level::HighSchool,
        Employer::College(_) => Level::College,
        Employer::Nfl(_) => Level::Nfl,
        Employer::Other(_) => Level::Other,
    }
}

fn log(w: &mut World, text: String) {
    let d = w.today;
    if let Some(c) = w.career.as_mut() {
        c.market.log.push((d, text));
        if c.market.log.len() > 200 {
            c.market.log.remove(0);
        }
    }
}

// ---------------------------------------------------------------------------
// Your candidacy
// ---------------------------------------------------------------------------

/// Whether a job is the kind you let it be known you want.
pub fn interest_fits(w: &World, i: &Interest, e: Employer, r: Role) -> bool {
    if let Employer::College(p) = e
        && college_rung(w, p) < i.college_floor
    {
        return false;
    }
    let kind = match (e, r) {
        (Employer::Nfl(_), _) => i.nfl,
        (Employer::HighSchool(_), Role::HeadCoach) => i.hs_head,
        (Employer::HighSchool(_), _) => false,
        (Employer::College(_), Role::HeadCoach) => i.college_head,
        (Employer::College(_), Role::OffensiveCoordinator | Role::DefensiveCoordinator) => i.coordinator,
        (Employer::College(_), Role::PositionCoach(_)) => i.position,
        // The other leagues' clubs hire a head coach and two coordinators.
        (Employer::Other(_), Role::PositionCoach(_)) => false,
        (Employer::Other(_), _) => i.other,
    };
    let place = matches!(e, Employer::Nfl(_) | Employer::Other(_))
        || i.states.is_empty()
        || state_of(w, e).is_some_and(|s| i.states.contains(&s));
    kind && place
}

/// Whether a search should consider you: you applied, or the job is the
/// kind you let it be known you want (out of work, or listening).
pub(crate) fn candidate(w: &World, e: Employer, r: Role) -> bool {
    let Some(c) = w.career.as_ref() else { return false };
    let today = w.today;
    // Retired, or taking a year out (`staff::roads`): no committee calls.
    if w.coaches[c.coach].retired || crate::world::staff::roads::sitting_out(w, c.coach) {
        return false;
    }
    let job = your_job(w);
    if job.is_some_and(|j| j.employer == e && j.role == r) {
        return false;
    }
    // The place that let you go, or that you walked out on, doesn't call.
    if super::super::staff::parted(w, c.coach, e) {
        return false;
    }
    let m = &c.market;
    // Signed for the next job already.
    if m.signed.is_some() {
        return false;
    }
    if m.passed.iter().any(|x| x.0 == e && x.1 == r && x.2.days_to(today) < 60) {
        return false;
    }
    // Three offers on the table: a coach weighing them is off the market
    // until he answers (Claude's pick: no committee calls a man who is
    // deciding between three jobs).
    if m.offers.len() >= 3 || m.offers.iter().any(|o| o.employer == e && o.role == r) {
        return false;
    }
    if m.applied.iter().any(|x| x.0 == e && x.1 == r) {
        return true;
    }
    (job.is_none() || m.interest.listening) && interest_fits(w, &m.interest, e, r)
}

/// What a job pays a year, in words ("about $1.2M a year"): what its
/// search offers a new man.
pub fn pay_words(w: &World, e: Employer, r: Role) -> String {
    format!("about {} a year", super::dollars(super::super::staff::pay_for(w, e, r)))
}

/// Whether a job would still reach you (a promotion from your own staff
/// comes whatever you said you want): not one you just turned down, and
/// not one already waiting for your answer.
pub(crate) fn would_hear(w: &World, e: Employer, r: Role) -> bool {
    let Some(c) = w.career.as_ref() else { return false };
    let today = w.today;
    c.market.signed.is_none()
        && !c.market.passed.iter().any(|x| x.0 == e && x.1 == r && x.2.days_to(today) < 60)
        && !c.market.offers.iter().any(|o| o.employer == e && o.role == r)
}

/// Whether a job is waiting for your answer, or for you to start.
pub(crate) fn offered(w: &World, e: Employer, r: Role) -> bool {
    held(w, e, r) || w.career.as_ref().is_some_and(|c| c.market.offers.iter().any(|o| o.employer == e && o.role == r))
}

/// Whether a job is held for you until your school year ends.
pub(crate) fn held(w: &World, e: Employer, r: Role) -> bool {
    w.career.as_ref().and_then(|c| c.market.signed.as_ref()).is_some_and(|s| s.offer.employer == e && s.offer.role == r)
}

/// The day you'd start a job you take today, when it isn't today. A high
/// school coach teaches there: he leaves at the end of the school year
/// (people topic 14), the day after his state's last day of school. A head
/// job above high school can't wait for June: the school lets him go, as
/// Moeller let Gerry Faust go to Notre Dame and Southlake Carroll let Todd
/// Dodge go to North Texas (proposed, not confirmed).
///
/// The college sports law holds an FBS head coach or coordinator to his team's season
/// before a head job at another school (`sports_act::coach_held_until`).
pub fn starts_on(w: &World, e: Employer, r: Role) -> Option<Date> {
    if let Some(d) = law_holds(w, e, r) {
        return Some(d);
    }
    let Employer::HighSchool(s) = your_job(w)?.employer else { return None };
    if r == Role::HeadCoach && !matches!(e, Employer::HighSchool(_)) {
        return None;
    }
    let state = w.high_schools[s].state;
    if crate::world::hs_year::summer(w, Some(state)) {
        return None;
    }
    let (y, m, _) = w.today.parts();
    let code = w.states.get(state).map(|x| x.code.as_str());
    let end = crate::calendar::anchors::hs_year_end(code, if m >= 7 { y + 1 } else { y });
    Some(end.add(1))
}

/// The first day the college sports law lets you start as head coach at
/// `e`, while it makes you wait.
fn law_holds(w: &World, e: Employer, r: Role) -> Option<Date> {
    crate::world::sports_act::coach_held_until(w, me(w)?, e, r)
}

/// Why and until when you'd wait to start a job, in a sentence.
pub fn start_words(w: &World, e: Employer, r: Role) -> Option<String> {
    let d = date_text(starts_on(w, e, r)?);
    Some(if law_holds(w, e, r).is_none() {
        format!("You finish the school year first and start on {d}.")
    } else {
        format!(
            "By law you wait until your team's season is over: you start the day after its last game, by {d} at the latest."
        )
    })
}

/// Each morning before you're up: offers that ran out leave your table, and
/// a job you signed for starts the day your school year is over (or at once
/// when the high school job ended first). Filled some other way since, it's
/// gone and you hear it. A job you put your name in for that went to someone
/// else answers you (`answers`).
pub(crate) fn morning(w: &mut World, d: Date) {
    lapse(w, d);
    super::answers::morning(w);
    let Some(s) = w.career.as_ref().and_then(|c| c.market.signed.clone()) else { return };
    let (e, r) = (s.offer.employer, s.offer.role);
    let name = employer_name(w, e);
    let teaching = your_job(w).is_some_and(|j| matches!(j.employer, Employer::HighSchool(_)));
    if !super::super::staff::open_slot(w, e, r) {
        if let Some(c) = w.career.as_mut() {
            c.market.signed = None;
        }
        log(w, format!("The {} job at {name} fell through.", r.name()));
        let n =
            News::new(w, format!("job:signed:{}", d.0), yours::Group::Job, format!("Your job at {name} fell through"))
                .note("Somebody else has the seat now. You stay on the market.")
                .weight(Weight::Stop);
        yours::tell(w, n);
        return;
    }
    if (teaching && d < s.starts) || law_holds(w, e, r).is_some() {
        return;
    }
    if let Some(c) = w.career.as_mut() {
        c.market.signed = None;
    }
    super::super::staff::take_job(w, e, r);
    super::your_deal::signed_new(w, &s.offer);
    log(w, format!("Started as {} at {name}.", r.name()));
    let n = News::new(
        w,
        format!("job:signed:{}", d.0),
        yours::Group::Job,
        format!("You start as {} at {name} today", r.name()),
    )
    .note(if teaching { "The school year is over, and so is your job there." } else { "You're free to start now." })
    .weight(Weight::Stop);
    yours::tell(w, n);
}

/// Offers whose last day has passed are turned down.
fn lapse(w: &mut World, d: Date) {
    let gone: Vec<Offer> =
        w.career.as_ref().map_or(Vec::new(), |c| c.market.offers.iter().filter(|o| o.until < d).cloned().collect());
    if let Some(c) = w.career.as_mut() {
        c.market.offers.retain(|o| o.until >= d);
    }
    for o in gone {
        let name = employer_name(w, o.employer);
        log(w, format!("Let the {} offer at {name} run out.", o.role.name()));
        pass(w, &o);
    }
}

/// A job you left or turned down: it isn't offered to you again for 60 days.
pub(crate) fn passed_on(w: &mut World, e: Employer, r: Role) {
    let today = w.today;
    if let Some(c) = w.career.as_mut() {
        c.market.passed.push((e, r, today));
        c.market.passed.retain(|x| x.2.days_to(today) < 400);
    }
}

/// How well a coach knows you (0-1), if he does.
pub(crate) fn known_by(w: &World, coach: usize) -> Option<f64> {
    w.career.as_ref()?.known.iter().find(|k| k.coach == coach).map(|k| k.strength as f64)
}

/// What a committee weighs about you as a person besides the built score:
/// someone on the hiring staff who knows you (as a head coach hires from
/// his tree), a man from the state or the school itself, and how you come
/// across in an interview (Aura) for a head job. Proposed, not confirmed:
/// the sizes.
pub(crate) fn bonus(w: &World, e: Employer, r: Role) -> f64 {
    let Some(c) = w.career.as_ref() else { return 0.0 };
    let hc = match e {
        Employer::College(p) => w.programs[p].head_coach,
        Employer::Nfl(t) => w.nfl[t].head_coach,
        Employer::Other(f) => crate::world::pro::other::head_coach(w, f),
        Employer::HighSchool(_) => None,
    };
    let mut b = 0.0;
    if r != Role::HeadCoach
        && let Some(h) = hc
        && let Some(k) = c.known.iter().find(|k| k.coach == h)
    {
        b += 1.0 + 1.5 * k.strength as f64;
    }
    if state_of(w, e) == Some(c.you.home_state) {
        b += 0.5;
    }
    let local = match e {
        Employer::HighSchool(s) => c.you.profile.high_school.trim().eq_ignore_ascii_case(w.school_name(s)),
        Employer::College(p) => c.you.profile.alma_mater.trim().eq_ignore_ascii_case(w.program_name(p)),
        Employer::Nfl(_) | Employer::Other(_) => false,
    };
    if local {
        b += 0.6;
    }
    if r == Role::HeadCoach {
        b += 0.08 * (c.you.aura() - 10.0);
    }
    // What the man who let you go says when they call him.
    b += crate::world::folk::farewell::word(w);
    // How your interview went (lane 14, D11).
    b + crate::world::folk::dialogue::interview_bonus(w, e, r)
}

/// Your own stream for a search's reads of you.
pub(crate) fn rng(w: &World, e: Employer, r: Role) -> Rng {
    let k = match e {
        Employer::HighSchool(s) => s as u64,
        Employer::College(p) => 1 << 40 | p as u64,
        Employer::Nfl(t) => 2 << 40 | t as u64,
        Employer::Other(f) => 3 << 40 | f as u64,
    };
    let role = match r {
        Role::HeadCoach => 0,
        Role::OffensiveCoordinator => 1,
        Role::DefensiveCoordinator => 2,
        Role::PositionCoach(g) => 3 + g as u64,
    };
    Rng::new((key(w, SALT ^ 1 ^ (w.today.days_to(Date::ymd(2000, 1, 1)) as u64) << 8, k << 4 | role) * 4.0e9) as u32)
}

/// What a family thinks of a job, in words (people topic 13): a child's
/// last years of high school make a move hardest, a settled household
/// wants to stay, and going home pulls.
pub fn family_words(w: &World, e: Employer) -> String {
    use crate::world::folk::your_people::{self as yp, Lives, Other};
    let Some(c) = w.career.as_ref() else { return String::new() };
    let to = state_of(w, e);
    let here = c.family.state;
    if to.is_some() && to == here {
        return "No move: the family stays where it is.".into();
    }
    // Most coaches in the other leagues keep the family home and go for
    // the season (a CFL camp to the Grey Cup is about six months).
    if let Employer::Other(f) = e {
        return format!(
            "The family can stay home: you'd be in {} for the season and back between seasons.",
            crate::world::pro::other::city(f, w.year)
        );
    }
    let year = w.year;
    let mut parts: Vec<String> = Vec::new();
    // Your children (your people, lane CL2): the ones who live with you
    // move with you; one who lives with the other parent stays, farther
    // from you.
    let people = yp::people(w);
    for k in yp::children(w) {
        let age = k.age_in(year);
        let name = &k.first;
        if k.lives == Lives::Away {
            if age <= 17 {
                let other = match k.other {
                    Other::Former(i) => people.and_then(|p| p.formers.get(i as usize)),
                    Other::Partner => None,
                };
                let parent = other.map_or("other parent", |f| if f.she { "mother" } else { "father" });
                parts.push(format!(
                    "{name} lives with {} {parent}: a move puts you farther from {}",
                    yp::her_his(k.she),
                    yp::her_him(k.she)
                ));
            }
        } else if (15..=17).contains(&age) {
            let grade = ["sophomore", "junior", "senior"][(age - 15) as usize];
            parts.push(format!("{name} is a {grade} in high school: moving now is the hardest move there is"));
        } else if age == 14 {
            parts.push(format!("{name} starts high school in the fall"));
        }
    }
    if let Some(s) = yp::spouse(w) {
        let settled = year - c.family.since;
        if settled >= 4 {
            parts.push(format!("{} has built a life here in {settled} years", s.first));
        } else if c.family.mood < 0.4 {
            parts.push(format!("{} hasn't settled since the last move", s.first));
        }
        // Work that doesn't move: a practice, a license, a business, a
        // department's seniority (`Work::travels`).
        if let Some(j) = s.work.filter(|j| !j.travels()) {
            parts.push(format!("{} would be starting over: {} {} here", s.first, yp::she_he(s.she), j.words()));
        }
    }
    if to == Some(c.you.home_state) {
        parts.push(format!(
            "It's home: {} is where your roots are",
            w.states.get(c.you.home_state).map_or("your home state", |s| state_name(&s.code))
        ));
    }
    if parts.is_empty() {
        "A move, but an easy one for the family.".into()
    } else {
        let mut s = parts.join("; ");
        s.push('.');
        crate::text::upper_first(&s)
    }
}

/// The least of a job's pay line a search still offers you once your exit
/// money is on its books. Proposed, not confirmed.
const WORTH_OFFERING: f64 = 0.6;

/// Whether getting you out of your deal costs a college or a club so much
/// that there is no pay left worth offering (`staff::deals::moving_cost`):
/// it calls the next name, and you hear why.
pub(crate) fn too_dear(w: &mut World, e: Employer, r: Role, rank: usize) -> bool {
    let Some(c) = me(w) else { return false };
    let out = super::super::staff::deals::exit_for(w, c, e, r);
    if out <= 0.0
        || super::super::staff::pay::offer(w, c, e, r, rank) >= WORTH_OFFERING * super::super::staff::pay_for(w, e, r)
    {
        return false;
    }
    let name = employer_name(w, e);
    log(
        w,
        format!(
            "{name} wanted you as {}, but getting you out of your deal costs {}: they called the next name.",
            crate::text::with_article(&crate::text::lower(&role_title(r))),
            crate::numbers::money_said(out)
        ),
    );
    true
}

/// You are the search's pick, at this place on its list (0 its first name):
/// the job waits for your answer (three days, five for a high school, whose
/// board meets weekly), and its whole deal lies on a table you can talk
/// about (`your_deal`). A college or a club prices you as it prices any
/// coach it wants (`pay::offer`).
pub(crate) fn offer(w: &mut World, e: Employer, r: Role, prestige: f64, rank: usize) {
    let today = w.today;
    let until = today.add(if matches!(e, Employer::HighSchool(_)) { 5 } else { 3 });
    let line = super::super::staff::pay_for(w, e, r);
    let pay = match (e, me(w)) {
        (Employer::College(_) | Employer::Nfl(_), Some(c)) => super::super::staff::pay::offer(w, c, e, r, rank),
        _ => line,
    };
    // A head job that is volatile now pays for it (update 2, S10): a
    // guaranteed year more and a bigger buyout are in the opening deal.
    let hazard = if r == Role::HeadCoach { crate::world::storylines::credit::hazard(w, e) } else { None };
    let first = super::your_deal::price::opening(w, e, r, pay, None);
    let (pay, years) = (first.salary, first.years);
    let table = super::your_deal::table_for(w, e, r, first, rank, today, until);
    let Some(c) = w.career.as_ref() else { return };
    let hc = match e {
        Employer::College(p) => w.programs[p].head_coach,
        Employer::Nfl(t) => w.nfl[t].head_coach,
        Employer::Other(f) => crate::world::pro::other::head_coach(w, f),
        Employer::HighSchool(_) => None,
    };
    let mut why: Vec<String> = Vec::new();
    if let Some(h) = hc
        && r != Role::HeadCoach
        && let Some(k) = c.known.iter().find(|k| k.coach == h)
    {
        why.push(format!("{} knows you: {}", w.coaches[h].name, crate::text::lower_first(&k.how)));
    }
    if state_of(w, e) == Some(c.you.home_state) {
        why.push("they like that you're from the state".into());
    }
    // What the staff says it wants from you, from the job and your ratings
    // as people around football see them (your strongest side for the job).
    let Some(y) = w.your_ability() else { return };
    let need = || format!("they need {} and your name came up", crate::text::with_article(r.name()));
    why.push(match r {
        Role::HeadCoach => "they want your plan for the program".into(),
        Role::PositionCoach(g) if y.development >= 13.0 => {
            let name = g.name();
            format!("they like how you teach {}{name}", if name.ends_with(" line") { "the " } else { "" })
        }
        Role::PositionCoach(_) if y.recruiting() >= 13.0 => "they want a position coach who recruits".into(),
        Role::PositionCoach(_) => need(),
        _ if y.scheme >= 13.0 => "they want your scheme".into(),
        _ if y.recruiting() >= 13.0 => "they want a coordinator who recruits".into(),
        _ => need(),
    });
    if let Some((_, share)) = hazard {
        why.push(format!(
            "the job is volatile right now, so they add a guaranteed year and a buyout {:.0}% bigger",
            share * 100.0
        ));
    }
    let family = family_words(w, e);
    let name = employer_name(w, e);
    let title = role_title(r);
    if let Some(k) = w.career.as_mut() {
        k.market.offers.push(Offer {
            employer: e,
            role: r,
            prestige,
            made: today,
            until,
            pay,
            years,
            why: { crate::text::upper_first(&why.join("; ")) + "." },
            family,
            table: Some(table),
        });
        k.market.applied.retain(|x| !(x.0 == e && x.1 == r));
    }
    log(w, format!("Offered: {title}, {name}."));
    post(
        w,
        today,
        level_of(e),
        format!(
            "{name} offers you the {} job: {} a year for {years} year{}. Answer by {}.",
            r.name(),
            super::dollars(pay),
            if years == 1 { "" } else { "s" },
            date_text(until)
        ),
        false,
    );
    tell_offer(w, e, r);
}

/// What an offer weighs against the others on your table: the program's
/// standing, then the job.
fn weighs(o: &Offer) -> f64 {
    let rung = match o.role {
        Role::HeadCoach => 0.1,
        Role::PositionCoach(_) => 0.0,
        _ => 0.05,
    };
    o.prestige + rung
}

/// Whether this team's offer is the best one on your table (the first of
/// two that weigh the same). The clock stops for it on the day it comes and
/// on its last day; one you'd pass over for another is a letter and a line
/// on your list.
pub(crate) fn leads(w: &World, e: Employer) -> bool {
    let Some(c) = w.career.as_ref() else { return false };
    let best = c.market.offers.iter().fold(None::<&Offer>, |b, o| match b {
        Some(x) if weighs(x) >= weighs(o) => Some(x),
        _ => Some(o),
    });
    best.is_some_and(|o| o.employer == e)
}

/// The offer as a letter from the man who makes it: the head coach to his
/// next assistant, the people who run the place to their next head coach.
fn tell_offer(w: &mut World, e: Employer, r: Role) {
    use super::super::yours::{self, From, Group, Letter, News, Weight};
    let Some(o) = w.career.as_ref().and_then(|c| c.market.offers.iter().find(|o| o.employer == e && o.role == r))
    else {
        return;
    };
    let o = o.clone();
    let (name, role) = (employer_name(w, e), crate::text::lower(&role_title(r)));
    let team = super::super::folk::Team::from_employer(e);
    let hc = super::super::folk::farewell::over(
        w,
        crate::world::coach::Job { employer: e, role: r, since: w.year, first: 0 },
    );
    let the = if matches!(e, Employer::Nfl(_) | Employer::Other(_)) { "with" } else { "at" };
    let deal = o.table.as_ref().map_or_else(
        || format!("{} years at {} a year", o.years, super::dollars(o.pay)),
        |t| super::your_deal::words::line(&t.now, e),
    );
    // Why and what, in his words to you.
    let own = |t: &str| t.replace("they ", "we ").replace("They ", "We ");
    let (deal, mut why) = (own(&deal), own(&o.why));
    if let Some(h) = hc {
        why = why.replace(&format!("{} knows you:", w.coaches[h].name), "I know you:");
    }
    let letter = Letter {
        from: if hc.is_some() { From::Head } else { From::Boss },
        subject: format!("The {role} job is yours if you want it"),
        body: vec![
            format!("I'm offering you the {role} job {the} {name}."),
            why,
            format!("The deal: {deal}. If something in it doesn't work for you, tell me before you say no."),
            format!("I need your answer by {}. After that I call the next name on my list.", date_text(o.until)),
            "[[s:market|The offer on your Job market page]]".into(),
        ],
    };
    let mut n = News::new(
        w,
        format!("job:offer:{}:{}", team.key(), o.made.0),
        Group::Job,
        format!("{name} offers you the {role} job, and wants your answer by {}", date_text(o.until)),
    )
    .weight(if leads(w, e) { Weight::Stop } else { Weight::Letter })
    .letter(letter);
    n.team = Some(team);
    yours::tell(w, n);
}

/// Takes an offer: you leave your job (if any) and start the new one.
pub fn accept(w: &mut World, k: usize) -> Result<String, String> {
    let c = w.career.as_ref().ok_or("No career.")?;
    let o = c.market.offers.get(k).cloned().ok_or("That offer is gone.")?;
    if !super::super::staff::open_slot(w, o.employer, o.role) {
        if let Some(c) = w.career.as_mut() {
            c.market.offers.remove(k);
        }
        settled(w, &o);
        return Err("They filled the job before you answered.".into());
    }
    let rest: Vec<Offer> = w.career.as_mut().map(|c| std::mem::take(&mut c.market.offers)).unwrap_or_default();
    settled(w, &o);
    let starts = starts_on(w, o.employer, o.role);
    if let Some(c) = w.career.as_mut() {
        c.market.signed = starts.map(|starts| Signed { offer: o.clone(), starts });
    }
    match starts {
        None => {
            super::super::staff::take_job(w, o.employer, o.role);
            // What you agreed on is what you sign.
            super::your_deal::signed_new(w, &o);
        }
        Some(_) => super::answers::withdraw(w, "You signed for another job."),
    }
    // Every other offer is turned down, and its job goes to the next name.
    for x in rest.into_iter().filter(|x| !(x.employer == o.employer && x.role == o.role)) {
        pass(w, &x);
    }
    let name = employer_name(w, o.employer);
    if let Some(d) = starts {
        log(w, format!("Signed as {} at {name}, starting {}.", o.role.name(), date_text(d)));
        return Ok(format!(
            "You signed as the new {} at {name}. {}",
            o.role.name(),
            start_words(w, o.employer, o.role).unwrap_or_default()
        ));
    }
    log(w, format!("Took the {} job at {name}.", o.role.name()));
    Ok(format!("You're the new {} at {name}.", o.role.name()))
}

fn pass(w: &mut World, o: &Offer) {
    settled(w, o);
    passed_on(w, o.employer, o.role);
    super::super::staff::fill_now(w, o.employer, o.role, o.prestige);
}

/// An answered or lapsed offer no longer waits on you: its line on the
/// calendar says it was made, and asks for nothing.
fn settled(w: &mut World, o: &Offer) {
    let name = employer_name(w, o.employer);
    let head = format!("{name} offers you the {} job", o.role.name());
    if let Some(evs) = w.calendar.events.get_mut(&o.made) {
        for e in evs.iter_mut().filter(|e| e.rule == "Your career" && e.text.starts_with(&head)) {
            e.needs_decision = false;
            e.text = format!("{name} offered you the {} job.", o.role.name());
        }
    }
}

/// Turns an offer down: the job goes to the next name on the list.
pub fn decline(w: &mut World, k: usize) -> Result<String, String> {
    let c = w.career.as_mut().ok_or("No career.")?;
    if k >= c.market.offers.len() {
        return Err("That offer is gone.".into());
    }
    let o = c.market.offers.remove(k);
    let name = employer_name(w, o.employer);
    log(w, format!("Turned down the {} job at {name}.", o.role.name()));
    pass(w, &o);
    let who = super::super::staff::holder(w, o.employer, o.role).map(|h| w.coaches[h].name.clone());
    Ok(match who {
        Some(n) => format!("You turned it down. {name} hired {n} instead."),
        None => format!("You turned it down. {name} keeps looking."),
    })
}

/// They took the offer back: you pushed past their last number, and the job
/// goes to the next name on the list.
pub(crate) fn withdrawn(w: &mut World, k: usize) {
    let Some(c) = w.career.as_mut().filter(|c| k < c.market.offers.len()) else { return };
    let o = c.market.offers.remove(k);
    let name = employer_name(w, o.employer);
    log(w, format!("{name} took back the {} offer and called the next name.", o.role.name()));
    pass(w, &o);
}

/// A job open now: a college search under way, or a seat nobody holds.
#[derive(Clone, Debug)]
pub struct OpenJob {
    pub employer: Employer,
    pub role: Role,
    /// The day a college search decides.
    pub decides: Option<Date>,
    pub applied: bool,
    /// An assistant's seat with no head coach over it: it opens when the
    /// new man is in (`staff::waits_for_head`).
    pub waits: bool,
}

/// Every job open to you today (people topic 14: openings come from the
/// built carousel): college searches under way and seats nobody holds, but
/// none at a place you just parted with (`staff::parted`).
pub fn openings(w: &World) -> Vec<OpenJob> {
    let applied =
        |e: Employer, r: Role| w.career.as_ref().is_some_and(|c| c.market.applied.iter().any(|x| x.0 == e && x.1 == r));
    let mut out: Vec<OpenJob> = super::super::staff::searches(w)
        .into_iter()
        .map(|(e, r, d)| OpenJob { employer: e, role: r, decides: Some(d), applied: applied(e, r), waits: false })
        .collect();
    for (e, r) in super::super::staff::empty_seats(w) {
        if !out.iter().any(|x| x.employer == e && x.role == r) {
            let waits = super::super::staff::waits_for_head(w, e, r);
            out.push(OpenJob { employer: e, role: r, decides: None, applied: applied(e, r), waits });
        }
    }
    if let Some(c) = me(w) {
        out.retain(|x| !super::super::staff::parted(w, c, x.employer));
    }
    out
}

/// The dated days of your job hunt from today on, soonest first: a job you
/// signed for starts, an offer's last day, an interview, and the day a
/// search you put your name in for decides.
pub fn hunt_days(w: &World) -> Vec<(Date, String)> {
    let Some(c) = w.career.as_ref() else { return Vec::new() };
    let m = &c.market;
    let mut v: Vec<(Date, String)> = Vec::new();
    if let Some(s) = &m.signed {
        v.push((s.starts, format!("You start at {}", employer_name(w, s.offer.employer))));
    }
    v.extend(m.offers.iter().map(|o| (o.until, format!("{} wants your answer", employer_name(w, o.employer)))));
    let talks = w.folk.scenes.iter().filter(|s| s.kind == crate::world::folk::scene::Kind::JobInterview && !s.done);
    v.extend(talks.map(|s| (s.date, s.title.clone())));
    for (e, r, d) in super::super::staff::searches(w) {
        if m.applied.iter().any(|x| x.0 == e && x.1 == r) {
            v.push((d, format!("{} picks its {}", employer_name(w, e), r.name())));
        }
    }
    v.retain(|x| x.0 >= w.today);
    v.sort();
    v
}

/// Puts your name in for an open job. A college search decides on its own
/// day; a seat nobody holds is filled now, by you or the best name.
pub fn apply(w: &mut World, e: Employer, r: Role) -> Result<String, String> {
    let today = w.today;
    let c = w.career.as_ref().ok_or("No career.")?;
    if your_job(w).is_some_and(|j| j.employer == e && j.role == r) {
        return Err("That's your job.".into());
    }
    if crate::world::staff::roads::sitting_out(w, c.coach) {
        return Err("You aren't taking a job now. Start looking again first.".into());
    }
    if super::super::staff::parted(w, c.coach, e) {
        return Err(format!("You and {} just parted ways. They won't bring you back this soon.", employer_name(w, e)));
    }
    if c.market.passed.iter().any(|x| x.0 == e && x.1 == r && x.2.days_to(today) < 60) {
        return Err("You turned that job down. They won't call again this year.".into());
    }
    if matches!(e, Employer::College(_)) && crate::world::infractions::yours::barred(w) {
        return Err("You're under an NCAA show-cause order: no college will hire you while it runs.".into());
    }
    let open = openings(w).into_iter().find(|x| x.employer == e && x.role == r).ok_or("That job isn't open.")?;
    if let Some(k) = w.career.as_mut() {
        k.market.applied.retain(|x| !(x.0 == e && x.1 == r));
        k.market.applied.push((e, r, today));
    }
    let name = employer_name(w, e);
    log(w, format!("Applied: {}, {name}.", role_title(r)));
    // A head job sits you down with the people who hire (lane 14, D11).
    let sit = crate::world::folk::dialogue::interview_set(w, e, r, open.decides);
    if let Some(d) = open.decides {
        let talk = sit.map_or(String::new(), |t| format!(" They want to sit down with you on {}.", date_text(t)));
        return Ok(format!("Your name is in at {name}. The search decides around {}.{talk}", date_text(d)));
    }
    if sit.is_some() {
        return Ok(format!(
            "{name} wants to sit down with you first. The interview is on your agenda today; they decide after it."
        ));
    }
    // No head coach there yet: nobody hires his staff for him, so your name
    // waits for the new man's search (Cain 2026-12-09).
    if super::super::staff::waits_for_head(w, e, r) {
        return Ok(format!(
            "Your name is in at {name}. The {} job waits for their new head coach: he picks his own staff.",
            r.name()
        ));
    }
    let prestige = super::super::staff::prestige_of(w, e);
    super::super::staff::fill_now(w, e, r, prestige);
    let offered = w.career.as_ref().is_some_and(|c| c.market.offers.iter().any(|o| o.employer == e && o.role == r));
    if offered {
        return Ok(format!("{name} wants you. Their offer is on your job market page."));
    }
    let who = super::super::staff::holder(w, e, r).map(|h| w.coaches[h].name.clone());
    if who.is_some() {
        super::answers::answered(w, e, r);
    }
    Ok(match who {
        Some(n) => format!("{name} went with {n}."),
        None => format!("{name} didn't find its man yet."),
    })
}

// ---------------------------------------------------------------------------
// Hooks from the shared staff code
// ---------------------------------------------------------------------------

/// You took a job (an offer you said yes to, or a promotion): your seat
/// moves there, the desks start over, a high school's staff is drawn and
/// the family moves if the job is somewhere else.
pub(crate) fn hired(w: &mut World, e: Employer, r: Role) {
    // The season you coached at the old job stays on your record.
    crate::world::season_page::keep_seat_season(w);
    w.seat = Some(match e {
        Employer::HighSchool(s) => Seat { level: Level::HighSchool, nfl_team: None, program: Some(s), other: None },
        Employer::College(p) => Seat { level: Level::College, nfl_team: None, program: Some(p), other: None },
        Employer::Nfl(t) => Seat { level: Level::Nfl, nfl_team: Some(t), program: None, other: None },
        Employer::Other(f) => Seat { level: Level::Other, nfl_team: None, program: None, other: Some(f) },
    });
    // The promises you made at the old job can't be kept here.
    crate::world::folk::talks::job_taken(w);
    let log_kept = std::mem::take(&mut w.front_office.log);
    w.front_office = Default::default();
    w.front_office.log = log_kept;
    w.seat_depth.clear();
    w.seat_focus.clear();
    w.seat_seen.clear();
    w.seat_book.clear();
    w.seat_minutes.clear();
    // The game plan starts over at the new team (update 2): its own
    // guidelines (a head coach sets his; an assistant's team plays to its
    // head coach's), its words, depth and keys; the old team's games stay
    // out of the self-scout.
    w.plans = Default::default();
    let today = w.today;
    crate::world::hs_assistants::you_left(w);
    let staff = match (e, r) {
        (Employer::HighSchool(s), Role::HeadCoach) => w.hire_hs_staff(s),
        _ => Vec::new(),
    };
    // The stories you walk into, and the premium's bigger buyout (update 2).
    crate::world::storylines::credit::hired(w, e);
    if let Some(c) = w.career.as_mut() {
        c.role = (r != Role::HeadCoach).then_some(r);
        c.hs_staff = staff;
        c.market.out_since = None;
        c.market.job_since = Some(today);
        c.market.teaching_at = None;
        c.market.last_out = None;
    }
    super::answers::withdraw(w, "You took another job.");
    if let (Employer::HighSchool(s), Role::HeadCoach) = (e, r) {
        super::school::open(w, s);
    }
    super::super::finance::hs::open_seat(w);
    w.prune_tapes();
    move_family(w, e);
    // The old club's draft board, lists and staff work stay there, before
    // the new job's own file comes in.
    crate::world::scouting::handover::changed(w);
    // A college job comes with the program's recruiting file (minor bug 248),
    // and with the portal open, its staff's portal board (lane J11).
    crate::world::scouting::dept::inherit(w);
    // An NFL job comes with the club's pro department and its film, and
    // the coaches' read of the men who played for it (screen gap 10).
    crate::world::scouting::pro::take_over(w);
    crate::world::scouting::portal_tape::after_load(w);
    let name = employer_name(w, e);
    post(w, today, level_of(e), format!("You start as {} at {name}.", r.name()), false);
    // The old job's desk closes, unless it is the same team (sanity check Y1).
    crate::world::seat::job_changed(w);
}

/// The first line in the inbox of a career that starts on a staff or out
/// of work (a head job opens with its own: the first meeting, the staff).
pub fn welcome(w: &mut World) {
    let today = w.today;
    match your_job(w) {
        Some(j) if j.role != Role::HeadCoach => {
            let boss = w.your_boss().map(|b| w.coaches[b].name.clone());
            let staff = boss.as_ref().map_or("the staff".to_string(), |b| format!("{b}'s staff"));
            let text = format!(
                "You join {staff} at {} as {}. You set the depth chart and the players' plans for {}; {} has the last word.",
                employer_name(w, j.employer),
                j.role.name(),
                w.your_controls(),
                boss.unwrap_or_else(|| "the head coach".into())
            );
            post(w, today, level_of(j.employer), text, false);
        }
        None => {
            let level = w.seat.map_or(Level::College, |s| s.level);
            let what = match level {
                Level::Nfl => "an NFL staff",
                Level::HighSchool => "a high school head job",
                _ => "a college staff",
            };
            let text = format!(
                "You are out of coaching and looking for {what}. The Job market shows every opening; put your name in, or wait for a search to call."
            );
            post(w, today, level, text, false);
        }
        _ => {}
    }
}

/// You lost your job (fired, let go by a new head coach, not renewed) or
/// left it: until the next one you have no team. `job` is the job that
/// ended.
pub(crate) fn left(w: &mut World, why: &str, job: Option<crate::world::coach::Job>) {
    let Some(seat) = w.seat else { return };
    // Your boss's reasons, while the seat and its season are still yours.
    let parting = super::parting::read(w, job);
    // The people you worked with there know you from now on.
    if let Some(j) = job {
        worked_with(w, j);
    }
    let mut talk = None;
    // The promises you made there (code oddity 29).
    crate::world::folk::talks::job_left(w, why);
    // The season you coached so far stays on your record.
    crate::world::season_page::keep_seat_season(w);
    let today = w.today;
    let name = match seat.level {
        Level::Nfl => seat.nfl_team.map(|t| w.nfl_team_name(t)),
        Level::HighSchool => seat.program.map(|s| w.school_name(s).to_string()),
        Level::Other => seat.other.map(|f| crate::world::pro::other::name(f, w.year).to_string()),
        _ => seat.program.map(|p| w.program_name(p).to_string()),
    }
    .unwrap_or_default();
    w.seat = Some(Seat { level: seat.level, nfl_team: None, program: None, other: None });
    w.prune_tapes();
    w.seat_depth.clear();
    w.seat_focus.clear();
    w.seat_seen.clear();
    w.seat_book.clear();
    w.seat_minutes.clear();
    w.plans = Default::default();
    crate::world::hs_assistants::you_left(w);
    if let Some(c) = w.career.as_mut() {
        c.role = None;
        c.hs_staff.clear();
        c.market.out_since = Some(today);
    }
    if why != "left for another job" {
        use crate::world::staff::roads;
        match why {
            "promoted" | "reassigned" => {}
            roads::RETIRED => retired_reveal(w, Some(&name)),
            _ if super::parting::own_choice(why) => fired_reveal(w, &name, why, job, Vec::new()),
            _ => {
                let me = me(w).unwrap_or_default();
                talk = super::parting::out(w, why, &parting);
                let reasons = super::parting::tell(w, me, &name, why, parting);
                fired_reveal(w, &name, why, job, reasons);
            }
        }
        log(w, format!("{name}: {why}."));
        let text = match why {
            roads::RESIGNED => format!(
                "You resigned at {name}. Your job market page lists what's open and what else you can do until the next job."
            ),
            roads::RETIRED => format!("You retired from coaching at {name}. Your job market page has the way back."),
            _ => format!(
                "You are out at {name} ({}). Your job market page lists what's open and what else you can do until the next job.",
                crate::world::pronoun::to_you(why)
            ),
        };
        // The calendar's line. What stops the clock and what waits on your
        // desk is the news itself (`parting::tell`).
        post(w, today, seat.level, text, false);
    }
    // The job's desk closes with it (sanity check Y1). A move straight to
    // another job, or a promotion, is followed by its hire, which closes it
    // there if the team changed.
    if !matches!(why, "left for another job" | "promoted") {
        // The stories of the job end on how you went before your desk lets
        // go of what is left.
        if let Some(j) = job {
            crate::world::storylines::decided::staff(w, j.employer);
        }
        crate::world::seat::job_changed(w);
    }
    // He tells you himself, today. Filed once the old job's meetings have
    // closed with it.
    if let Some(o) = talk {
        crate::world::folk::farewell::file(w, o);
    }
}

/// The quiet reveal for losing a job (screens topic 9): the years there,
/// the record and the reason in the world's own words. Nothing is made up:
/// the stint is the one the world just closed.
fn fired_reveal(w: &mut World, name: &str, why: &str, job: Option<crate::world::coach::Job>, reasons: Vec<String>) {
    let Some(me) = me(w) else { return };
    let yours = super::parting::own_choice(why);
    let stint = w.coaches[me].history.last().cloned();
    let today = w.today;
    let mut r = crate::world::desk::Reveal {
        date: today,
        kind: "fired".into(),
        kicker: if yours { "Your choice".into() } else { "It's over".into() },
        name: match why {
            crate::world::staff::roads::RESIGNED => format!("You resigned at {name}"),
            crate::world::staff::roads::DECLINED => format!("You turned down the job at {name}"),
            _ if yours => format!("You stepped away at {name}"),
            _ => format!("You're out at {name}"),
        },
        colors: ["#3a4252".into(), "#3a4252".into()],
        quiet: true,
        at: Some(w.now()),
        ..Default::default()
    };
    if let Some(s) = stint {
        // The seasons you coached there: a stint's label starts with the
        // season before an offseason hire (`Job::first_season`).
        let first = job.map_or(s.from, |j| j.first_season());
        let seasons = s.to - first + 1;
        // Gone before a game was played there: no season to count.
        if seasons <= 0 || (s.role == Role::HeadCoach && seasons == 1 && s.wins + s.losses == 0) {
            r.sub = format!("before your first game at {name}");
        } else {
            r.number = seasons.to_string();
            r.sub = match seasons {
                1 => format!("season at {name} · {}", s.to),
                _ => format!("seasons at {name} · {first} to {}", s.to),
            };
        }
        if s.wins + s.losses > 0 {
            r.facts.push(("Record".into(), format!("{}\u{2013}{}", s.wins, s.losses)));
        }
        if s.titles > 0 {
            r.facts.push(("Titles".into(), s.titles.to_string()));
        }
        r.facts.push(("Job".into(), s.role.name().to_string()));
    }
    if !yours {
        r.cards.push(("The reason".into(), reasons));
        r.news = super::parting::key(w);
    }
    if let Some(c) = w.career.as_mut() {
        c.desk.reveals.push(r);
    }
}

/// The quiet reveal for the day you retire: your seasons, your record as a
/// head coach and your titles, from your own stints.
pub(crate) fn retired_reveal(w: &mut World, name: Option<&str>) {
    let Some(me) = me(w) else { return };
    let co = &w.coaches[me];
    let heads: Vec<_> = co.history.iter().filter(|s| s.role == Role::HeadCoach).collect();
    let (won, lost) = heads.iter().fold((0, 0), |a, s| (a.0 + s.wins, a.1 + s.losses));
    let titles = co.career_titles;
    let mut r = crate::world::desk::Reveal {
        date: w.today,
        kind: "retired".into(),
        kicker: "Your career".into(),
        name: "You retired from coaching".into(),
        colors: ["#3a4252".into(), "#3a4252".into()],
        quiet: true,
        at: Some(w.now()),
        ..Default::default()
    };
    if let (Some(a), Some(b)) = (co.history.first(), co.history.last()) {
        // Counted as every page counts a stint: its label starts with the
        // season before the first one coached.
        let seasons = (b.to - a.from).max(1);
        r.number = seasons.to_string();
        let word = if seasons == 1 { "season" } else { "seasons" };
        r.sub = format!(
            "{word} · {} to {}{}",
            b.to - seasons + 1,
            b.to,
            name.map_or(String::new(), |n| format!(" · last at {n}"))
        );
    }
    if won + lost > 0 {
        r.facts.push(("Record as a head coach".into(), format!("{won}\u{2013}{lost}")));
    }
    if titles > 0 {
        r.facts.push(("Titles".into(), titles.to_string()));
    }
    let jobs = co.history.len();
    if jobs > 0 {
        r.facts.push(("Jobs".into(), jobs.to_string()));
    }
    r.cards.push(("If you miss it".into(), vec!["You can come back any day from the Job market.".into()]));
    if let Some(c) = w.career.as_mut() {
        c.desk.reveals.push(r);
    }
}

/// A line in your market's log.
pub(crate) fn note(w: &mut World, text: String) {
    log(w, text);
}

/// Word for you while you have no team: your inbox, and it waits for you.
pub(crate) fn tell(w: &mut World, text: &str) {
    let (today, level) = (w.today, w.seat.map_or(Level::College, |s| s.level));
    log(w, text.to_string());
    post(w, today, level, text.to_string(), true);
}

/// Someone you worked under knows you from now on.
pub(crate) fn meet(w: &mut World, coach: usize, how: String, strength: f32) {
    let year = w.year;
    know(w, Known { coach, how, from: year, to: year, strength, mate: false });
}

/// Puts someone on the list of people who know you. One who is on it
/// already keeps the closer tie's words, and the years run on.
fn know(w: &mut World, k: Known) {
    let Some(c) = w.career.as_mut() else { return };
    match c.known.iter_mut().find(|x| x.coach == k.coach) {
        Some(x) => {
            if k.strength > x.strength {
                x.how = k.how;
                x.strength = k.strength;
            }
            x.from = x.from.min(k.from);
            x.to = x.to.max(k.to);
        }
        None => c.known.push(k),
    }
}

/// Everyone who coached beside you in job `j` knows you: the staff there
/// today and the men who left while you were there (sizes as at a career's
/// start, `people_you_know`).
fn worked_with(w: &mut World, j: crate::world::coach::Job) {
    // The seasons your record there covers: let go before the first, nobody
    // had one with you.
    let Some(to) = me(w).and_then(|c| w.coaches[c].history.last()).map(|s| s.to) else { return };
    for k in beside(w, j.employer, j.role, j.first_season(), to) {
        know(w, k);
    }
}

/// A coach leaves the staff you're on: he knows you wherever he goes.
pub(crate) fn mate_left(w: &mut World, c: usize, j: crate::world::coach::Job) {
    let Some(you) = your_job(w).filter(|y| y.employer == j.employer) else { return };
    // Let go before a season together (the staff you replaced): no tie.
    let to = w.coaches[c].history.last().map_or(w.year, |s| s.to);
    let from = you.first_season().max(j.first_season());
    if from > to {
        return;
    }
    let head = j.role == Role::HeadCoach;
    let (how, strength) = tie(w, j.employer, head);
    know(w, Known { coach: c, how, from, to, strength, mate: !head });
}

/// A save from before your own staffs were kept: everyone you coached
/// beside in this career's jobs that ended.
pub(crate) fn known_after_load(w: &mut World) {
    let Some(c) = w.career.as_ref() else { return };
    let start = c.started.parts().0;
    let stints: Vec<crate::world::coach::Stint> =
        w.coaches[c.coach].history.iter().filter(|s| s.to >= start).cloned().collect();
    for s in stints {
        // A stint's label starts the season before an offseason hire.
        let from = (s.from + 1).max(start).min(s.to);
        for k in beside(w, s.employer, s.role, from, s.to) {
            know(w, k);
        }
    }
}

/// The coaches whose stints at `e` overlap the seasons `a` to `b` you
/// coached there in `role`.
fn beside(w: &World, e: Employer, role: Role, a: i32, b: i32) -> Vec<Known> {
    let me = me(w);
    let mut out = Vec::new();
    for co in w.coaches.iter().filter(|c| Some(c.id) != me && (!c.retired || c.job.is_some())) {
        // One head coach at a time: the man before or after you isn't one
        // you worked with.
        let with = |r: Role| !(role == Role::HeadCoach && r == Role::HeadCoach);
        let then = co.history.iter().filter(|s| s.employer == e && with(s.role)).map(|s| (s.role, s.from + 1, s.to));
        let now = co
            .job
            .filter(|j| j.employer == e && with(j.role))
            .map(|j| (j.role, j.first_season(), w.year.max(j.first_season())));
        for (r, from, to) in then.chain(now) {
            let (from, to) = (from.min(to).max(a), to.min(b));
            if from <= to {
                let head = r == Role::HeadCoach;
                let (how, strength) = tie(w, e, head);
                out.push(Known { coach: co.id, how, from, to, strength, mate: !head });
            }
        }
    }
    out
}

/// How a man you worked with at `e` knows you, and how well.
fn tie(w: &World, e: Employer, head: bool) -> (String, f32) {
    let name = employer_name(w, e);
    // "on the Kansas City Chiefs", "at Alabama".
    let pro = matches!(e, Employer::Nfl(_));
    match (head, pro) {
        (true, true) => (format!("Your head coach on the {name}"), 0.8),
        (true, false) => (format!("Your head coach at {name}"), 0.8),
        (false, true) => (format!("On the {name} staff with you"), 0.65),
        (false, false) => (format!("On the staff at {name} with you"), 0.65),
    }
}

/// Every offer and application of yours ends: you're taking no job now.
pub(crate) fn drop_offers(w: &mut World) {
    super::answers::withdraw(w, "You stopped looking for a job.");
    let Some(c) = w.career.as_mut() else { return };
    // The seat you signed for goes back on the market.
    if let Some(s) = c.market.signed.take() {
        c.market.offers.push(s.offer);
    }
    let Some(c) = w.career.as_mut() else { return };
    for o in std::mem::take(&mut c.market.offers) {
        pass(w, &o);
    }
}

/// The no-fire override (Settings): when the world is about to end your
/// job (`why`, the reason it would give) and the override is on, the job
/// stays, the day and reason are kept on your career and your inbox says
/// what would have happened. True when the caller must skip the move.
pub(crate) fn spared(w: &mut World, c: usize, why: &str) -> bool {
    if !is_you(w, c) || !w.career.as_ref().is_some_and(|k| k.no_fire) {
        return false;
    }
    let Some(job) = w.coaches[c].job else { return false };
    let today = w.today;
    let name = employer_name(w, job.employer);
    if let Some(k) = w.career.as_mut() {
        k.spared.push((today, name.clone(), why.to_string()));
    }
    log(w, format!("{name}: {why} (kept by the no-fire override)."));
    post(
        w,
        today,
        level_of(job.employer),
        format!(
            "No-fire override: without it you would be out at {name} today ({}). You keep the job; turn the override off in Settings.",
            crate::world::pronoun::to_you(why)
        ),
        false,
    );
    let n = News::new(
        w,
        format!("job:spared:{}", today.0),
        yours::Group::Job,
        format!("You would have been out at {name} today"),
    )
    .note(format!("{}. The no-fire override kept you.", crate::text::upper_first(&crate::world::pronoun::to_you(why))))
    .weight(Weight::Stop);
    yours::tell(w, n);
    true
}

impl World {
    /// Turns the no-fire override on or off (Settings). It is one of
    /// sandbox mode's switches: turning it on turns sandbox mode on. The
    /// first time it goes on, the career is marked for good.
    pub fn set_no_fire(&mut self, on: bool) {
        self.set_sandbox_switch(crate::world::sandbox::Switch::NoFire, on);
    }
}

/// A high school didn't renew your coaching stipend: you keep teaching there.
pub(crate) fn kept_teaching(w: &mut World, s: usize) {
    if let Some(c) = w.career.as_mut() {
        c.market.teaching_at = Some(s);
    }
}

/// Anyone else hired: someone who knows you landing a head job is news
/// to you (he'll be hiring a staff).
pub(crate) fn someone_hired(w: &mut World, c: usize, e: Employer, r: Role) {
    if r != Role::HeadCoach || w.career.is_none() || is_you(w, c) {
        return;
    }
    let Some(k) = w.career.as_ref().and_then(|x| x.known.iter().find(|k| k.coach == c)).cloned() else { return };
    let today = w.today;
    let name = w.coaches[c].name.clone();
    let at = employer_name(w, e);
    post(
        w,
        today,
        level_of(e),
        format!(
            "{name} ({}) is the new head coach at {at}. He'll be hiring a staff.",
            crate::text::lower_first(&k.how)
        ),
        false,
    );
}

/// A move for the family (people topic 13): a household that moves loses
/// some of its peace, more with a teenager in high school, less going
/// home; it comes back with years in one place.
fn move_family(w: &mut World, e: Employer) {
    let to = state_of(w, e);
    let year = w.year;
    let today = w.today;
    let Some(c) = w.career.as_mut() else { return };
    if to.is_none() || to == c.family.state {
        return;
    }
    // A teenager who lives with you (your people, lane CL2).
    let teen = c
        .people
        .children
        .iter()
        .any(|k| k.lives != crate::world::folk::your_people::Lives::Away && (14..=17).contains(&k.age_in(year)));
    let home = to == Some(c.you.home_state);
    let first = c.family.state.is_none();
    let f = &mut c.family;
    if !first {
        f.mood = (f.mood - 0.2 - if teen { 0.15 } else { 0.0 } + if home { 0.15 } else { 0.0 }).clamp(0.05, 1.0);
        f.moves += 1;
    }
    f.state = to;
    f.since = year;
    let place = to.and_then(|s| w.states.get(s)).map_or("", |s| state_name(&s.code)).to_string();
    if !first && let Some(c) = w.career.as_mut() {
        c.family.log.push((today, format!("The family moved to {place}.")));
    }
    if !first && let Some(s) = to {
        crate::world::folk::your_people::remember(w, today, crate::world::folk::your_people::Saw::Moved(s));
    }
    // Someone you're seeing (lane CL3): early on it ends; together, she
    // decides whether to come.
    if !first {
        crate::world::folk::dating::moved(w, today, to);
        // Someone you're engaged to decides too (lane CL4); a spouse comes
        // with the household.
        crate::world::folk::life_events::moved(w, today, to);
        // A new spouses' circle, and your son changes schools (lane CL6).
        crate::world::folk::program_family::moved(w, today, e);
    }
}

// ---------------------------------------------------------------------------
// Your family's year and your offers' clock
// ---------------------------------------------------------------------------

fn told(w: &mut World, k: u8) -> bool {
    let y = w.year;
    let Some(c) = w.career.as_mut() else { return true };
    if c.family.told.contains(&(y, k)) {
        return true;
    }
    c.family.told.push((y, k));
    false
}

/// The market's day: offers run out; the family's year (a child starts
/// high school, a senior graduates, a settled household).
pub(crate) fn day(w: &mut World, d: Date) {
    crate::world::staff::roads::day(w);
    if w.career.is_none() {
        return;
    }
    let (_, m, day) = d.parts();
    let year = w.year;
    // The family's year, in August (school starts) and June (graduation).
    if (m, day) == (8, 10) && !told(w, 1) {
        // Your children (your people, lane CL2): one who lives with the
        // other parent goes to school there.
        let kids: Vec<(String, i32, bool)> = crate::world::folk::your_people::children(w)
            .iter()
            .map(|k| (k.first.clone(), k.born.year(), k.lives != crate::world::folk::your_people::Lives::Away))
            .collect();
        let school = w.seat_school().map(|s| w.school_name(s).to_string());
        let mut lines = Vec::new();
        for (name, born, with_you) in kids {
            match year - born {
                14 => lines.push(match &school {
                    Some(s) if with_you => format!("{name} starts high school at {s}, your school."),
                    _ => format!("{name} starts high school."),
                }),
                5 => lines.push(format!("{name} starts kindergarten.")),
                _ => {}
            }
        }
        for l in lines {
            if let Some(c) = w.career.as_mut() {
                c.family.log.push((d, l.clone()));
            }
            post(w, d, w.seat.map_or(Level::College, |s| s.level), l, false);
        }
        // Years in one place settle a household.
        if let Some(c) = w.career.as_mut() {
            let f = &mut c.family;
            f.mood = (f.mood + 0.06).min(0.95);
        }
    }
    if (m, day) == (6, 1) && !told(w, 2) {
        let kids: Vec<(String, i32)> =
            crate::world::folk::your_people::children(w).iter().map(|k| (k.first.clone(), k.born.year())).collect();
        for (name, born) in kids {
            if year - born == 18 {
                let l = format!("{name} graduates from high school and leaves home for college in the fall.");
                if let Some(c) = w.career.as_mut() {
                    c.family.log.push((d, l.clone()));
                }
                post(w, d, w.seat.map_or(Level::College, |s| s.level), l, false);
            }
        }
    }
    // A household that hasn't settled says so, once a year.
    if (m, day) == (11, 20) && !told(w, 3) {
        let spouse = crate::world::folk::your_people::spouse(w).map(|s| s.first.clone());
        let unhappy = w.career.as_ref().is_some_and(|c| c.family.mood < 0.3) && spouse.is_some();
        if unhappy {
            let spouse = spouse.unwrap_or_default();
            let l = format!("{spouse} wants to talk about how long you'll stay: the family hasn't settled here.");
            if let Some(c) = w.career.as_mut() {
                c.family.log.push((d, l.clone()));
            }
            post(w, d, w.seat.map_or(Level::College, |s| s.level), l, false);
        }
    }
}

/// The household's mood in words.
pub fn family_mood_words(m: f32) -> &'static str {
    match m {
        m if m >= 0.75 => "Happy here",
        m if m >= 0.55 => "Settled",
        m if m >= 0.4 => "Getting used to it",
        m if m >= 0.25 => "Unsettled",
        _ => "Unhappy with the moves",
    }
}

// ---------------------------------------------------------------------------
// People you know
// ---------------------------------------------------------------------------

/// Where you were in the world's history, from your profile and your road.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Placement {
    /// Your college and the years you were there.
    pub college: Option<(usize, i32, i32)>,
    /// Whether you played there (a playing road).
    pub played: bool,
    /// Your high school and your years there.
    pub high_school: Option<(usize, i32, i32)>,
    /// Your last stops (a staff, or an NFL club you played for) and years.
    pub stops: Vec<(Employer, i32, i32, bool)>,
}

/// The people from the world's history who know you (people topic 2):
/// the coaches who coached you in high school and college, the coaches
/// you worked with at your last stops, and the ones who coached you in
/// the NFL. Only coaches the world kept a record of, and only stints that
/// overlap your years there (records begin with the world's history).
pub fn people_you_know(w: &World, p: &Placement) -> Vec<Known> {
    use crate::world::coach::Stint;
    let mut out: Vec<Known> = Vec::new();
    let stints = |c: &crate::world::coach::Coach| -> Vec<Stint> {
        let mut v = c.history.clone();
        if let Some(j) = c.job {
            v.push(Stint {
                employer: j.employer,
                role: j.role,
                from: j.since,
                to: w.year,
                wins: 0,
                losses: 0,
                titles: 0,
                ended: "",
            });
        }
        v
    };
    let mut add = |c: usize, how: String, from: i32, to: i32, strength: f32| {
        if let Some(k) = out.iter_mut().find(|k| k.coach == c) {
            if strength > k.strength {
                k.how = how;
                k.strength = strength;
                k.from = from;
                k.to = to;
            }
        } else {
            out.push(Known { coach: c, how, from, to, strength, mate: false });
        }
    };
    for co in w.coaches.iter().filter(|c| !c.retired || c.job.is_some()) {
        if w.career.as_ref().is_some_and(|k| k.coach == co.id) {
            continue;
        }
        for s in stints(co) {
            let over = |a: i32, b: i32| s.from <= b && s.to >= a;
            if let Some((h, a, b)) = p.high_school
                && s.employer == Employer::HighSchool(h)
                && over(a, b)
            {
                let how = if s.role == Role::HeadCoach {
                    "Your high school head coach"
                } else {
                    "Coached you in high school"
                };
                add(co.id, format!("{how} at {}", w.school_name(h)), s.from.max(a), s.to.min(b), 0.7);
            }
            if let Some((c, a, b)) = p.college
                && s.employer == Employer::College(c)
                && over(a, b)
            {
                let name = w.program_name(c);
                let (how, k) = match (p.played, s.role) {
                    (true, Role::HeadCoach) => (format!("Your head coach at {name}"), 0.75),
                    (true, Role::PositionCoach(_)) => (format!("Your position coach at {name}"), 0.85),
                    (true, _) => (format!("Coached you at {name}"), 0.7),
                    (false, Role::HeadCoach) => (format!("Head coach at {name} when you were a student"), 0.25),
                    (false, _) => continue,
                };
                add(co.id, how, s.from.max(a), s.to.min(b), k);
            }
            for &(e, a, b, playing) in &p.stops {
                if s.employer == e && over(a, b) {
                    let name = employer_name(w, e);
                    // "on the Kansas City Chiefs", "at Alabama".
                    let pro = matches!(e, Employer::Nfl(_));
                    let (how, k) = match (playing, pro) {
                        (true, true) => (format!("Coached you on the {name}"), 0.6),
                        (true, false) => (format!("Coached you at {name}"), 0.6),
                        (false, _) => tie(w, e, s.role == Role::HeadCoach),
                    };
                    add(co.id, how, s.from.max(a), s.to.min(b), k);
                }
            }
        }
    }
    out.sort_by(|a, b| b.strength.same_cmp(&a.strength).then(b.to.cmp(&a.to)));
    out.truncate(40);
    out
}

// ---------------------------------------------------------------------------
// An assistant's seat (first-playable topic 2: you control what the job controls)
// ---------------------------------------------------------------------------

impl World {
    /// Your role in your job (None: head coach, or out of work).
    pub fn your_role(&self) -> Option<Role> {
        your_job(self).map(|j| j.role).filter(|r| *r != Role::HeadCoach)
    }

    /// Whether you hold your team's head job.
    pub fn seat_head(&self) -> bool {
        your_job(self).is_some_and(|j| j.role == Role::HeadCoach)
    }

    /// Whether your job controls this position: the head coach controls
    /// all; a coordinator his side; a position coach his group.
    pub fn controls(&self, pos: Position) -> bool {
        match self.your_role() {
            None => self.seat_head(),
            Some(_) => self.runs_room(Group::of(pos)),
        }
    }

    /// Whether a position room is yours to meet and plan for: every room for
    /// a head coach, a coordinator's side, a position coach's own.
    pub fn runs_room(&self, g: Group) -> bool {
        match self.your_role() {
            None | Some(Role::HeadCoach) => true,
            Some(Role::OffensiveCoordinator) => g.offense() && g != Group::Specialists,
            Some(Role::DefensiveCoordinator) => !g.offense() && g != Group::Specialists,
            Some(Role::PositionCoach(x)) => g == x,
        }
    }

    /// The sides whose plan is yours to make (offense, defense): the call
    /// sheet, the week's plan against the opponent, the packages, the
    /// rotation and the self-scout (the coordinator's desk, lane DK1). Both
    /// for a head coach, a coordinator's own, and neither for a position
    /// coach, who coaches his room to it. Kicks, the game rules, the
    /// identity, the call words and who rests stay the head coach's
    /// (`seat_head`).
    pub fn plan_sides(&self) -> [bool; 2] {
        match self.your_role() {
            None | Some(Role::HeadCoach) => [self.seat_head(); 2],
            Some(Role::OffensiveCoordinator) => [true, false],
            Some(Role::DefensiveCoordinator) => [false, true],
            Some(Role::PositionCoach(_)) => [false; 2],
        }
    }

    /// The order the engine plays for your team: yours where your job
    /// controls it.
    pub(crate) fn seat_order(&self) -> Vec<(Position, Vec<u32>)> {
        // The interim's games use the last staff's chart (the Jan 1 start),
        // your acting head coach's his staff's.
        if self.seat_acting().is_some() {
            return Vec::new();
        }
        if self.seat_head() {
            return self.seat_depth.clone();
        }
        self.seat_depth.iter().filter(|(p, _)| self.controls(*p)).cloned().collect()
    }

    /// Your depth chart order at a position, as a proposal when you are an
    /// assistant: the head coach reads it against his own and can overrule
    /// you when your starters grade clearly worse to him. Returns his
    /// answer in words (None: no answer needed).
    pub fn propose_depth(&mut self, pos: Position, ids: Vec<u32>) -> Result<Option<String>, String> {
        if self.career.is_none() || self.seat.is_none() {
            return Err("You have no team.".into());
        }
        if self.seat_head() || ids.is_empty() {
            self.set_seat_depth(pos, ids);
            return Ok(None);
        }
        if !self.controls(pos) {
            let hc = self.head_coach_name().unwrap_or_else(|| "the head coach".into());
            return Err(format!("{} is {hc}'s call. Your job controls {}.", pos.name(), self.your_controls()));
        }
        // His order, then yours: how much worse your starters grade to him.
        // He goes by his own eye, not the truth (minor bug B49): each
        // player's level with his error at this group, the same all season
        // (proposed, not confirmed: 1 point for the best teacher, 2.5 for
        // an average one, 3.85 for the worst).
        let n = crate::world::folk::parts::catalogue::your_places(self, pos).starters.max(1);
        let hc = self.your_boss();
        let eye = hc.map_or(10.0, |h| self.coaches[h].measured().teaching[Group::of(pos) as usize]);
        let sd = 1.0 + 0.15 * (20.0 - eye).max(0.0);
        let salt = SALT ^ 0xD1 ^ ((self.year as u64) << 20) ^ ((hc.unwrap_or(0) as u64) << 40);
        let read = |id: u32| {
            super::index_of(self, id)
                .map_or(0.0, |i| self.people[i].player.overall() + sd * super::key_n(self, salt, id as u64))
        };
        let mut his: Vec<u32> = ids.clone();
        his.sort_by(|a, b| read(*b).same_cmp(&read(*a)));
        let mine: f64 = ids.iter().take(n).map(|&i| read(i)).sum::<f64>() / n as f64;
        let best: f64 = his.iter().take(n).map(|&i| read(i)).sum::<f64>() / n as f64;
        let gap = best - mine;
        let temper = hc.map_or(10.0, |h| self.coaches[h].personality.temper);
        // Proposed, not confirmed: he lets 3 points go, and a hot-tempered
        // head coach overrules more readily.
        let p = clamp((gap - 3.0) / 6.0, 0.0, 0.9) * clamp(0.7 + 0.04 * (temper - 10.0), 0.4, 1.1);
        let u = key(self, SALT ^ 0xD0 ^ (self.today.days_to(Date::ymd(2000, 1, 1)) as u64) << 12, pos as u64);
        let name = self.head_coach_name().unwrap_or_else(|| "The head coach".into());
        if u < p {
            let keep = his.first().and_then(|&id| super::index_of(self, id)).map(|i| self.people[i].name.clone());
            let text = format!(
                "{name} overruled you at {}: he starts {} (\"I see it differently on tape\").",
                pos.name(),
                keep.unwrap_or_default()
            );
            super::note(self, text.clone(), None);
            return Ok(Some(text));
        }
        self.set_seat_depth(pos, ids);
        Ok(Some(if gap > 1.5 {
            format!("{name} went along with your order at {}, with doubts.", pos.name())
        } else {
            format!("{name} signed off on your order at {}.", pos.name())
        }))
    }

    /// Your résumé from the setup: the staffs you worked on before this
    /// career, kept as stints on your coach so searches read them as they
    /// read anyone's (an NFL owner's doubts about a man who never coached
    /// there, a head job's experience).
    /// The college you played for (C11): set on your coach's playing past.
    pub fn set_your_college(&mut self, college: Option<usize>) {
        let Some(c) = self.career.as_ref().map(|c| c.coach) else { return };
        if let Some(p) = self.coaches[c].played.as_mut() {
            p.college = college;
            if let Some(q) = college.and_then(|q| self.programs.get(q)) {
                p.div = q.division as u8;
            }
        }
    }

    pub fn add_resume(&mut self, stops: &[(Employer, Role, i32, i32)]) {
        let Some(me) = me(self) else { return };
        let c = &mut self.coaches[me];
        for &(employer, role, from, to) in stops {
            c.history.push(crate::world::coach::Stint {
                employer,
                role,
                from,
                to,
                wins: 0,
                losses: 0,
                titles: 0,
                ended: "left for another job",
            });
        }
        c.history.sort_by_key(|s| (s.from, s.to));
    }

    /// The head coach you work for, as an assistant.
    pub fn your_boss(&self) -> Option<usize> {
        let j = your_job(self)?;
        if j.role == Role::HeadCoach {
            return None;
        }
        match j.employer {
            Employer::College(p) => self.programs[p].head_coach,
            Employer::Nfl(t) => self.nfl[t].head_coach,
            Employer::HighSchool(s) => self.high_schools[s].coach,
            Employer::Other(f) => crate::world::pro::other::head_coach(self, f),
        }
    }

    fn head_coach_name(&self) -> Option<String> {
        self.your_boss().map(|h| self.coaches[h].name.clone())
    }

    /// What your job controls, in words.
    pub fn your_controls(&self) -> String {
        match self.your_role() {
            None => "everything".into(),
            Some(Role::OffensiveCoordinator) => "the offense".into(),
            Some(Role::DefensiveCoordinator) => "the defense".into(),
            Some(Role::PositionCoach(g)) => format!("the {}", g.name()),
            Some(Role::HeadCoach) => "everything".into(),
        }
    }

    /// Whether you may set this player's plan: your job's players only.
    pub fn may_plan(&self, player: u32) -> bool {
        self.seat_head() || super::index_of(self, player).is_some_and(|i| self.controls(self.people[i].player.position))
    }
}

/// Your Aura (final build F15, for you): a hidden 1-20 presence, from your
/// road (an NFL star walks into a room differently), how you deal with
/// people, and a little of your own (proposed, not confirmed: the sizes).
pub fn your_aura(road: &str, relationships: f64, motivation: f64, seed: u32) -> f64 {
    let base = match road {
        "Former NFL star" => 15.0,
        "Former NFL Pro Bowler" => 13.0,
        "Former NFL starter" => 11.5,
        "Former NFL journeyman" => 10.5,
        "Former college player" => 10.0,
        "Analytics" => 8.5,
        "Scout or personnel man" => 9.0,
        _ => 9.5,
    };
    let mut r = Rng::new(seed ^ 0xA0_7A);
    clamp(base + 0.25 * (relationships - 10.0) + 0.15 * (motivation - 10.0) + r.normal(0.0, 1.2), 1.0, 20.0)
}

/// The keyed draw a test can check: the same question gets the same answer.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aura_follows_the_road() {
        let star = your_aura("Former NFL star", 10.0, 10.0, 7);
        let analyst = your_aura("Analytics", 10.0, 10.0, 7);
        assert!(star > analyst);
        assert!((1.0..=20.0).contains(&star));
    }

    #[test]
    fn family_moods_read_in_words() {
        assert_eq!(family_mood_words(0.8), "Happy here");
        assert_eq!(family_mood_words(0.1), "Unhappy with the moves");
    }

    #[test]
    fn an_offer_nobody_wanted_is_no_interest() {
        let i = Interest { hs_head: false, ..Default::default() };
        assert!(!i.hs_head && i.college_head);
    }
}
