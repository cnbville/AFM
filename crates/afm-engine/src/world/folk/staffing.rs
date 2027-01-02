//! Staff as people, their contracts and the staff market (people topics 10
//! and 11; final build lane 6): every assistant has a deal (NFL assistants
//! two or three years; college coordinators and top assistants multi-year
//! with buyouts at programs that pay them, the rest year to year; a high
//! school job a yearly stipend on a teaching contract). The jobs the world
//! doesn't keep as coaches (NFL position coaches, quality control,
//! analysts, graduate assistants, every AI high school's staff) are people
//! drawn from the job and its term, never stored.
//!
//! Your side: you hire and fire your staff. Candidates start with who you
//! know (your network), then the free market and other staffs. Interviews
//! are talks; a confident talker interviews better than he coaches. Offers
//! read money, the step up, ties and your name; his team can counter, and
//! the permission rules of the level apply (an NFL club can block a lateral
//! move but not a promotion; a college deal carries a buyout; a high school
//! needs a teaching opening). Your coordinators and department heads bring
//! you proposals. Firing someone costs the rest of his deal, and the room
//! reacts by what it thought of him.
//!
//! Sizes and pay no table covers are Claude's picks (proposed, not
//! confirmed).

use super::claims::rooms;
use super::proposals::{self, Why};
use super::scene::{self, Doc, DocRow, Kind, Pick, Scene, Who};
use super::talks::{self, Reason};
use super::{Team, coach_key, coach_link, facts, player_link};
use crate::calendar::{Date, Level, Loudness, Weekday};
use crate::player::Trait;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Contract, Employer, Group, Job, Role};
use crate::world::data::Division;
use crate::world::front_office::planned;
use crate::world::staff::deals;

/// An assistant's deal as worlds and saves wrote it before the one pay
/// store (`staff::deals`, `carry_over`): read from an old file only.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Deal {
    pub coach: usize,
    /// Dollars a year.
    pub salary: f64,
    /// The last season it covers.
    pub through: i32,
    /// The share of the unpaid rest owed if he's fired (and the buyout his
    /// next school pays to take him early).
    pub buyout: f32,
}

/// Where a hot seat is: the level of the employer `Seat::team` indexes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SeatAt {
    /// An NFL club (every seat before logic lane L3 was one).
    #[default]
    Nfl,
    College,
    HighSchool,
}

/// A head coach's hot seat with his boss (an NFL owner, a college athletic
/// director, a high school's principal): the one store every reader of
/// the seat reads (`staff::hot_seat`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Seat {
    /// The club, program or school, by `at`.
    pub team: u32,
    pub coach: u32,
    /// The day it became public.
    pub since: Date,
    /// Carried in from Black Monday: kept after a year that nearly cost
    /// him the job.
    pub carried: bool,
    #[serde(default)]
    pub at: SeatAt,
}

impl Seat {
    /// The employer the seat is with.
    pub fn employer(&self) -> crate::world::coach::Employer {
        use crate::world::coach::Employer;
        let t = self.team as usize;
        match self.at {
            SeatAt::Nfl => Employer::Nfl(t),
            SeatAt::College => Employer::College(t),
            SeatAt::HighSchool => Employer::HighSchool(t),
        }
    }
}

/// What your owner's yes to practice-squad money pays over the weekly rate,
/// as clubs pay the squad men others would sign (proposed, not confirmed).
pub const SQUAD_RAISE: f32 = 0.5;

/// The share over the weekly rate club `t` pays its squad: your owner's yes.
fn squad_share(w: &World, t: usize) -> f64 {
    let yours = super::Team::seat(w) == Some(super::Team::Nfl(t));
    if yours { w.folk.staff.squad_bonus.max(0.0) as f64 } else { 0.0 }
}

/// A week's practice squad pay at club `t`.
pub(crate) fn squad_week(w: &World, t: usize) -> f64 {
    crate::world::pro::money::practice_squad_week(w.year) * (1.0 + squad_share(w, t))
}

/// Whether a squad man of club `t` stays on a day another club would sign
/// him: paid well over the rate, half of them would rather stay with the
/// staff that knows them (proposed, not confirmed).
pub(crate) fn squad_stays(w: &World, t: usize, i: usize, d: Date) -> bool {
    let share = squad_share(w, t);
    share > 0.0 && crate::world::season::key_uniform(w.options.seed as u64 ^ 0x5AD_57A7 ^ d.0 as u64, i as u64) < share
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Staffs {
    /// An old file's assistants' deals, moved onto the coaches when it
    /// loads (`staff::deals::carry_over`); empty after.
    #[serde(rename = "deals", skip_serializing_if = "Vec::is_empty")]
    pub old_deals: Vec<Deal>,
    /// Raises you gave (coach, day): a promise of a raise is kept by one.
    pub raises: Vec<(usize, Date)>,
    /// Your boss's raises to the staff pool, as a share above the usual: 0.1
    /// a yes. Read by [`staff_bonus`]; a new job starts at none.
    pub pool_bonus: f32,
    /// Your athletic director's raises to the recruiting budget for travel
    /// and visits (people topic 12), as a share above the usual: 0.1 a yes.
    /// Read by [`recruit_bonus`]; a new job starts at none.
    pub recruit_bonus: f32,
    /// Your owner's practice-squad money: the share he lets your club pay its
    /// squad over the league's weekly rate ([`squad_week`]). A new job starts
    /// at none.
    pub squad_bonus: f32,
    /// Drawn jobs whose holder changed (job key, term).
    pub terms: Vec<(u64, u16)>,
    /// Interviews you've held (coach, day, his interview read 1-20).
    pub interviewed: Vec<(usize, Date, f32)>,
    /// An old file's dead money for staff you fired (dollars, by year),
    /// moved to the books' buyouts the same way; empty after.
    #[serde(rename = "owed", skip_serializing_if = "Vec::is_empty")]
    pub old_owed: Vec<(i32, f64)>,
    /// The year contracts were last renewed.
    pub renewed: i32,
    /// Deals carried over from another job were repriced once (older saves
    /// kept a coach's deal when he moved).
    pub repriced: bool,
    /// Every college and NFL coach's market read on his rung (coach,
    /// dollars a year), by coach (realism audit item 6; `staff::pay`).
    pub market: Vec<(u32, f32)>,
    /// This season's NFL interim head coaches: (team, coach, the team's
    /// wins and losses when he took over; realism audit item 7).
    pub interims: Vec<(u32, u32, u32, u32)>,
    /// Head coaches on the hot seat at every level: public the day it
    /// starts, and a boss fires in season only from a seat at least a week
    /// old. Read only through `staff::hot_seat`.
    pub seats: Vec<Seat>,
    /// Raises you gave your graduate assistants, analysts and
    /// quality-control coaches (coach, the season his post began, dollars a
    /// year): a junior post has no deal, its pay is the post's until you
    /// raise it, and a new post starts at the post's pay again.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub junior_pay: Vec<(u32, i32, f64)>,
}

/// The share your athletic director added to program `p`'s recruiting
/// budget for travel and visits (people topic 12; 0 for any other program,
/// so the world runs as before until he says yes). It buys more of the
/// athletic budget's recruiting line (`finance::college`, `open_year`), a
/// second school on a coach's Thursday on the road (`scouting::dept`,
/// `college_day`) and a better-hosted visit (`recruiting::appeal`,
/// `front_office::portal::effort`). Sizes proposed, not confirmed.
pub fn recruit_bonus(w: &World, p: usize) -> f64 {
    match Team::seat(w) {
        Some(Team::College(q)) if q == p => w.folk.staff.recruit_bonus.max(0.0) as f64,
        _ => 0.0,
    }
}

/// The share your boss added to the staff pool of `team` (people topic 12;
/// 0 for any other team, so the world runs as before until he says yes). At
/// a college it is the football support staff line of the athletic budget
/// (`finance::college`, `open_year`), at an NFL club the assistants' pool
/// inside the coaches' line (`finance::nfl`, `open_year`); both raise the
/// spending level that the support heads are hired at (`people::staff_support`).
/// A high school has no such pool, and neither does another league's club
/// (`ask` still takes the yes there). Sizes proposed, not confirmed.
pub fn staff_bonus(w: &World, team: Team) -> f64 {
    match Team::seat(w) {
        Some(t) if t == team && matches!(team, Team::College(_) | Team::Nfl(_)) => {
            w.folk.staff.pool_bonus.max(0.0) as f64
        }
        _ => 0.0,
    }
}

/// What a man in a junior post makes a year (C36): the post's pay, or
/// what you raised him to. None for a man not in a junior post.
pub fn junior_salary(w: &World, c: usize) -> Option<f64> {
    let j = w.coaches.get(c)?.junior_now()?;
    let raised = w.folk.staff.junior_pay.iter().find(|x| x.0 as usize == c && x.1 == j.since).map(|x| x.2);
    let post = crate::world::staff::junior_pay(w, j.employer, j.post);
    Some(raised.map_or(post, |r| r.max(post)))
}

/// Whether a coach holds a junior post on your staff (a graduate
/// assistant, analyst or quality-control coach).
pub fn my_junior(w: &World, c: usize) -> bool {
    let Some(team) = Team::seat(w) else { return false };
    w.career.as_ref().is_none_or(|k| k.coach != c)
        && w.coaches.get(c).and_then(|x| x.junior_now()).is_some_and(|j| j.employer == team.employer())
        && w.coaches[c].job.is_none()
}

/// Your graduate assistants, analysts and quality-control coaches, by post
/// and the season each started.
pub fn my_juniors(w: &World) -> Vec<usize> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    let mut v: Vec<usize> =
        crate::world::staff::juniors_of(w, team.employer()).into_iter().filter(|&c| my_junior(w, c)).collect();
    v.sort_by_key(|&c| w.coaches[c].junior_now().map(|j| (j.post as u8, j.since, c)));
    v
}

impl Staffs {
    pub fn raised_since(&self, c: usize, d: Date) -> bool {
        self.raises.iter().any(|x| x.0 == c && x.1 >= d)
    }
}

/// Every AI high school's staff is drawn (never stored); a school whose
/// staff turned over keeps its new term here.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HsStaffs {
    pub terms: Vec<(u32, u16)>,
}

/// A drawn staff member (a job the world doesn't keep as a coach).
#[derive(Clone, Debug, serde::Serialize)]
pub struct Drawn {
    pub key: u64,
    /// The person in the job: its key with the holder's term (a new hire
    /// is a new person).
    pub who: u64,
    pub name: String,
    /// A woman: only the departments' stored people can be one; the drawn
    /// rows are men, as the names they are drawn with.
    pub she: bool,
    pub title: String,
    pub age: u32,
    pub since: i32,
    /// What he teaches, at a high school.
    pub subject: Option<String>,
    /// Pay a year, dollars.
    pub pay: f64,
    /// A real coach in the job (C36, C37): a graduate assistant, analyst,
    /// quality-control coach or high school coordinator.
    pub coach: Option<usize>,
}

/// What an assistant job pays now (the built pay table; NFL position
/// coaches from the real range).
fn pay(w: &World, e: Employer, r: Role) -> f64 {
    crate::world::staff::salary(w, e, r)
}

/// A newly hired assistant's deal at his job's pay, from today (the world's
/// own moves; a hire you make carries the deal you offered). Its length and
/// terms are the job's usual ones (`staff::deals`).
pub(crate) fn sign(w: &mut World, c: usize) {
    if !unsigned(w, c) {
        return;
    }
    let Some(job) = w.coaches[c].job else { return };
    let years = deals::length(w, c, job.employer, job.role);
    let k = usual(w, c, job, years, w.year + years - 1);
    w.coaches[c].contract = Some(k);
}

/// Whether he holds an assistant's job that carries a deal (not a high
/// school's) and has none.
fn unsigned(w: &World, c: usize) -> bool {
    let co = &w.coaches[c];
    co.job.is_some_and(|j| j.role != Role::HeadCoach && !matches!(j.employer, Employer::HighSchool(_)))
        && co.deal().is_none()
}

/// The deal his job usually gets a man of his standing.
fn usual(w: &World, c: usize, job: Job, years: i32, through: i32) -> Contract {
    let base = pay(w, job.employer, job.role);
    let rep = crate::world::staff::standing_at(w, c, job.employer);
    let salary = (base * (0.8 + 0.4 * rep / 20.0)).round();
    deals::deal(w, c, job.employer, job.role, salary, through, years)
}

/// Where the cycle of a man's deals has him now: a coach who has stayed
/// past his first deal signed again on the same terms each time it ran out,
/// so the current one ends where its cycle does (not this season for
/// everyone).
fn cycle_end(w: &World, job: Job, years: i32) -> i32 {
    let cycles = (w.year - job.since).max(0) / years + 1;
    (job.since + years * cycles - 1).max(w.year)
}

/// Fills a deal for every assistant who lacks one (old worlds, new hires).
pub fn ensure(w: &mut World) {
    deals::carry_over(w);
    if !w.folk.staff.repriced {
        w.folk.staff.repriced = true;
        reprice(w);
    }
    for c in 0..w.coaches.len() {
        if let Some(job) = w.coaches[c].job.filter(|_| unsigned(w, c)) {
            let years = deals::length(w, c, job.employer, job.role);
            let k = usual(w, c, job, years, cycle_end(w, job, years));
            w.coaches[c].contract = Some(k);
        }
    }
}

/// Older saves kept an assistant's deal when he moved, so a coach who went
/// from a small school to a big one kept his old pay. A deal far from what
/// his job pays (under half or over twice) is signed again at his job's pay.
fn reprice(w: &mut World) {
    for c in 0..w.coaches.len() {
        let Some(job) = w.coaches[c].job.filter(|j| j.role != Role::HeadCoach) else { continue };
        let Some(have) = w.coaches[c].deal().map(|k| k.salary) else { continue };
        let base = pay(w, job.employer, job.role);
        if base <= 0.0 || (0.5..=2.0).contains(&(have / base)) {
            continue;
        }
        let years = deals::length(w, c, job.employer, job.role);
        let k = usual(w, c, job, years, cycle_end(w, job, years));
        w.coaches[c].contract = Some(k);
    }
}

/// The term of a drawn job (a change bumps it, drawing a new person).
fn term(w: &World, key: u64) -> u16 {
    w.folk.staff.terms.iter().find(|x| x.0 == key).map_or(0, |x| x.1)
}

pub(crate) const NFL_ROOMS: [(&str, u8); 12] = [
    ("Quarterbacks coach", 0),
    ("Running backs coach", 1),
    ("Wide receivers coach", 2),
    ("Tight ends coach", 2),
    ("Offensive line coach", 3),
    ("Defensive line coach", 4),
    ("Linebackers coach", 5),
    ("Defensive backs coach", 6),
    ("Special teams coordinator", 7),
    ("Assistant head coach", 9),
    ("Offensive quality control", 9),
    ("Defensive quality control", 9),
];

pub(crate) fn draw_person(w: &World, key: u64, title: &str, pay: f64, subject: Option<String>) -> Drawn {
    let t = term(w, key);
    let k = key ^ (t as u64) << 48;
    let u = |n: u64| super::roll(w, k, n);
    // Minor bug 19: staffs of every background, by era, as the scouts.
    let eth = crate::world::pro::scouts::staff_ethnicity_at(u(1), w.year);
    let age = 27 + (u(2) * 33.0) as u32;
    let mut rng = crate::rng::Rng::new((k ^ k >> 32) as u32 ^ 0x57AF);
    let name = crate::world::names::person_name(eth, w.year - age as i32, &mut rng);
    let since = w.year - (u(3) * 6.0) as i32;
    Drawn {
        key,
        who: k,
        name,
        she: false,
        title: title.to_string(),
        age,
        since,
        subject,
        pay: (pay * (0.85 + 0.3 * u(4))).round(),
        coach: None,
    }
}

/// A real coach in a support job (C36, C37), in the drawn rows' shape.
fn real_person(w: &World, c: usize, title: String, pay: f64) -> Drawn {
    let co = &w.coaches[c];
    let since = co.junior_now().map(|j| j.since).or(co.job.map(|j| j.since)).unwrap_or(w.year);
    let key = 0xC0AC_0000_0000 ^ c as u64;
    Drawn {
        key,
        who: key,
        name: co.name.clone(),
        she: false,
        title,
        age: co.age_on(w.today),
        since,
        subject: None,
        pay,
        coach: Some(c),
    }
}

/// The staff jobs the world doesn't keep as coaches, drawn for a team:
/// NFL position coaches and quality control; college analysts and graduate
/// assistants (on-field analysts from June 2024); an AI high school's whole
/// staff.
pub fn drawn_staff(w: &World, team: Team) -> Vec<Drawn> {
    let mut v = Vec::new();
    match team {
        Team::Nfl(t) => {
            let base = pay(w, Employer::Nfl(t), Role::PositionCoach(Group::QB));
            for (k, (title, _)) in NFL_ROOMS.iter().enumerate().take(10) {
                let key = team.key() << 16 ^ 0xA55 ^ k as u64;
                v.push(draw_person(w, key, title, base * if k >= 9 { 0.6 } else { 1.0 }, None));
            }
            // Quality control is real people (C36).
            for c in crate::world::staff::juniors_of(w, Employer::Nfl(t)) {
                let side = if w.coaches[c].junior_now().is_some_and(|j| j.group.offense()) {
                    "Offensive"
                } else {
                    "Defensive"
                };
                let pay = junior_salary(w, c).unwrap_or_else(|| {
                    crate::world::staff::junior_pay(w, Employer::Nfl(t), crate::world::coach::Post::QualityControl)
                });
                v.push(real_person(w, c, format!("{side} quality control"), pay));
            }
        }
        // An other-league club keeps a lean room: the position coaches and a
        // special teams coach, no quality control.
        Team::Other(f) => {
            let base = pay(w, Employer::Other(f), Role::PositionCoach(Group::QB));
            for (k, (title, _)) in NFL_ROOMS.iter().enumerate().take(9) {
                let key = team.key() << 16 ^ 0xA55 ^ k as u64;
                v.push(draw_person(w, key, title, base, None));
            }
        }
        // Analysts and graduate assistants are real people (C36).
        Team::College(p) => {
            use crate::world::coach::Post;
            let e = Employer::College(p);
            let fbs = w.programs[p].division == Division::FBS;
            let on_field = w.today >= crate::calendar::Date::ymd(2024, 6, 1) && fbs;
            let mut list = crate::world::staff::juniors_of(w, e);
            list.sort_by_key(|&c| w.coaches[c].junior_now().map(|j| (j.post as u8, j.since)));
            let mut analysts = 0;
            for c in list {
                let Some(j) = w.coaches[c].junior_now() else { continue };
                let title = match j.post {
                    Post::Analyst => {
                        analysts += 1;
                        if on_field && analysts <= 4 { "On-field analyst" } else { "Analyst" }
                    }
                    Post::GradAssistant => "Graduate assistant",
                    Post::QualityControl => "Quality control",
                };
                v.push(real_person(
                    w,
                    c,
                    format!("{title}, {}", j.group.name()),
                    junior_salary(w, c).unwrap_or_else(|| crate::world::staff::junior_pay(w, e, j.post)),
                ));
            }
        }
        Team::High(h) => {
            if Team::seat(w) == Some(team) {
                return v;
            }
            let s = &w.high_schools[h];
            let n = crate::world::hs_staff::staff_size(s);
            let term = w.folk.hs_staffs.terms.iter().find(|x| x.0 == h as u32).map_or(0, |x| x.1);
            const SUBJ: [&str; 6] = ["physical education", "history", "health", "math", "science", "special education"];
            // The coordinators are real coaches (C37).
            let stipend = 2_500.0 + 3_500.0 * s.resources;
            for (c, title) in [(s.oc, "Offensive coordinator"), (s.dc, "Defensive coordinator")] {
                if let Some(c) = c {
                    v.push(real_person(w, c, title.to_string(), (stipend * 1.3).round()));
                }
            }
            for k in 2..n {
                let key = team.key() << 16 ^ 0x45 ^ (k as u64) ^ (term as u64) << 8;
                // The rooms in the order the staff reads them (lane HS4).
                let room = crate::world::hs_staff::ROOMS[(k - 2) % crate::world::hs_staff::ROOMS.len()];
                let title = Group::ALL[room as usize].coach_title().to_string();
                let subj = SUBJ[(super::roll(w, key, 9) * SUBJ.len() as f64) as usize % SUBJ.len()].to_string();
                v.push(draw_person(w, key, &title, stipend, Some(subj)));
            }
        }
    }
    v
}

/// What letting coach `c` go today owes (takeover item 5): the rest of his
/// deal at its buyout share (`staff::deals`), and nothing for a junior post,
/// which is year to year (`fire_junior`). One sum for the books, the
/// meeting's words and the question before it (sanity check lane A1).
pub fn owed(w: &World, c: usize) -> f64 {
    owed_on(w, c, w.today)
}

/// What letting coach `c` go on day `d` would cost (`owed` today): a
/// planned release that lands later owes less (`front_office::planned`).
pub fn owed_on(w: &World, c: usize, d: Date) -> f64 {
    match w.coaches[c].job {
        Some(j) if j.role != Role::HeadCoach => deals::owed_on(w, c, d),
        _ => 0.0,
    }
}

/// Whether coach `c` works for you: one of your assistants or a junior man
/// on your staff.
pub fn on_your_staff(w: &World, c: usize) -> bool {
    let Some(team) = Team::run(w) else { return false };
    w.coaches
        .get(c)
        .and_then(|x| x.job)
        .is_some_and(|j| Team::from_employer(j.employer) == team && j.role != Role::HeadCoach)
        || my_junior(w, c)
}

/// The line on what letting coach `c` go costs, as his meeting says it.
pub fn owed_words(w: &World, c: usize) -> String {
    let owed = owed(w, c);
    if owed > 0.0 {
        format!("Letting him go costs about {} of his deal.", crate::numbers::money_said(owed))
    } else {
        "His deal is year to year.".into()
    }
}

/// Lets a coach go (takeover item 5, topic 11): his job ends, you owe the
/// rest of his deal, and the room reacts by what it thought of him.
pub fn fire(w: &mut World, c: usize, why: &'static str) -> String {
    // A planned release of him is done with.
    planned::forget(w, planned::Who::Coach(c));
    let Some(job) = w.coaches[c].job else { return fire_junior(w, c) };
    let owed = owed(w, c);
    let name = w.coaches[c].name.clone();
    // The room (topic 11): players in his group; a coach they loved costs
    // trust, one they blamed can lift it.
    let team = Team::from_employer(job.employer);
    let group = match job.role {
        Role::PositionCoach(g) => Some(g),
        _ => None,
    };
    let off = job.role.offense();
    let rel = w.coaches[c].measured().relationships;
    let grew = w.coaches[c].units.iter().map(|u| u.growth_read()).sum::<f64>() / 8.0;
    let liked = (rel - 10.0) / 10.0 + 0.5 * grew;
    let roster = team.roster(w);
    let mut hit = 0;
    for i in roster {
        let p = &w.people[i];
        let mine = match group {
            Some(g) => Group::of(p.player.position) == g,
            None => off.is_some_and(|o| crate::world::systems::offense(p.player.position) == o),
        };
        if !mine {
            continue;
        }
        let d = (-0.05 * liked).clamp(-0.06, 0.03) as f32;
        let id = p.player.id;
        let pp = &mut w.people[i];
        pp.trust = (pp.trust + d).clamp(0.0, 1.0);
        if d < -0.02 {
            hit += 1;
            talks::mood_event(w, id, Reason::CoachLetGo, d);
        }
    }
    super::plans::coach_let_go(w, c);
    // The buyout starts with his leaving (`staff::deals::ended`).
    crate::world::staff::leave(w, c, why);
    w.folk.mine.set_trust(coach_key(c), 0.1);
    let text = format!(
        "{name} is out as {}{}{}.",
        job.role.name(),
        if owed > 0.0 { format!("; you owe {} of his deal", crate::numbers::money_said(owed)) } else { String::new() },
        if hit >= 3 { format!(". {hit} of his players took it hard") } else { String::new() }
    );
    super::post_mine(w, w.today, Loudness::Small, false, "people: staff", &text);
    text
}

/// Lets a graduate assistant, analyst or quality-control coach go (C36):
/// his post is year to year, so nothing is owed; the post opens for you to
/// fill, and the players close to him feel it as they do any coach's
/// leaving (`bonds::coach_left`). He goes on the market like any man out of
/// a junior post.
fn fire_junior(w: &mut World, c: usize) -> String {
    let Some(j) = w.coaches[c].junior_now() else { return String::new() };
    let name = w.coaches[c].name.clone();
    crate::world::staff::end_junior(w, c);
    w.folk.staff.junior_pay.retain(|x| x.0 as usize != c);
    w.folk.mine.set_trust(coach_key(c), 0.1);
    let text = format!(
        "{name} is out as your {} with the {}. The post was year to year, so nothing is owed, and it is open to fill.",
        j.post.name(),
        j.group.name()
    );
    super::post_mine(w, w.today, Loudness::Small, false, "people: staff", &text);
    text
}

/// A candidate for a job on your staff, as you can see him.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Candidate {
    pub coach: usize,
    pub name: String,
    pub age: u32,
    pub now: String,
    /// His level now: "nfl", a division ("fbs"), "hs", "other" or "none".
    pub level: &'static str,
    /// His standing in words inside a line, by his place among the men at
    /// his job as your seat reads him (`staff::place`).
    pub rep: String,
    pub came_up: String,
    /// Known through your network: warm, or a stranger.
    pub known: String,
    /// Your read of the teaching the job needs, 1-20 (C24, C40, C41): the
    /// whole scale for a stranger, sharper with the time you put in.
    pub read: (u8, u8),
    /// For a coordinator job, your reads of his scheme and his play
    /// calling (C26).
    pub scheme: Option<(u8, u8)>,
    pub calling: Option<(u8, u8)>,
    /// Your read of his potential, in words (C35).
    pub potential: String,
    /// Hours you've put into him (film and talk).
    pub hours: f32,
    /// His ask for this job (C31).
    pub asks: f64,
    /// What his school is owed if you hire him away (`staff::deals`).
    pub exit: f64,
    /// Can his team block the move (NFL lateral)?
    pub blocked: bool,
    /// The job is outside the group he came up in (C39).
    pub outside: bool,
}

/// What the Hiring search keeps (C21): every field is optional.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct Filter {
    /// "nfl", "fbs", "fcs", "d2", "d3", "naia", "juco", "hs", "other",
    /// "none" (out of work); empty for all.
    pub level: String,
    /// "hc", "coord", "pc", "junior" (a graduate assistant, analyst or
    /// quality-control coach), "none"; empty for all.
    pub job: String,
    /// The group he came up in, by its index; none for all.
    pub came_up: Option<u8>,
    pub age_min: Option<u32>,
    pub age_max: Option<u32>,
    pub rep_min: Option<f64>,
    /// Only coaches in your network or that you've put time into.
    pub known: bool,
    /// Only coaches out of work.
    pub free: bool,
    /// "rep" (the default), "read", "potential", "age", "asks".
    pub sort: String,
    pub page: usize,
}

/// A page of the Hiring search.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Search {
    pub list: Vec<Candidate>,
    pub total: usize,
    pub page: usize,
    pub pages: usize,
}

pub const PAGE: usize = 50;

fn job_rung(r: Role) -> u8 {
    match r {
        Role::PositionCoach(_) => 0,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
        Role::HeadCoach => 2,
    }
}

/// A coach's level now, from his job or his junior post.
pub fn level_of(w: &World, c: usize) -> &'static str {
    let co = &w.coaches[c];
    let e = co.job.map(|j| j.employer).or(co.junior_now().map(|j| j.employer));
    match e {
        Some(Employer::Nfl(_)) => "nfl",
        Some(Employer::Other(_)) => "other",
        Some(Employer::HighSchool(_)) => "hs",
        Some(Employer::College(p)) => match w.programs[p].division {
            Division::FBS => "fbs",
            Division::FCS => "fcs",
            Division::D2 => "d2",
            Division::D3 => "d3",
            Division::NAIA => "naia",
            Division::JUCO => "juco",
        },
        None => "none",
    }
}

/// What he does now, in words.
pub fn now_words(w: &World, c: usize) -> String {
    let co = &w.coaches[c];
    match (co.job, co.junior_now()) {
        (Some(j), _) => {
            format!("{}, {}", crate::text::upper_first(j.role.name()), Team::from_employer(j.employer).name(w))
        }
        (None, Some(j)) => format!(
            "{} ({}), {}",
            crate::text::upper_first(j.post.name()),
            j.group.name(),
            Team::from_employer(j.employer).name(w)
        ),
        (None, None) => co.history.last().map_or("Out of coaching".into(), |s| {
            format!("Out of work (last: {}, {})", s.role.name(), Team::from_employer(s.employer).name(w))
        }),
    }
}

/// Every coach who could take a job on your staff (C21, C23): no cap, no
/// fit test (a man outside his group decides for himself, C39), filtered
/// and paged. Your reads come from `coach_look` (a stranger's is the whole
/// scale), so a sort by your read or his potential only sorts what you
/// know.
pub fn candidates(w: &World, role: Role, f: &Filter) -> Search {
    let empty = Search { list: Vec::new(), total: 0, page: 0, pages: 0 };
    let Some(team) = Team::run(w) else { return empty };
    let emp = team.employer();
    let you = w.career.as_ref().map(|c| c.coach);
    let x = super::coach_look::Ctx::new(w);
    let coord = matches!(role, Role::OffensiveCoordinator | Role::DefensiveCoordinator);
    let mut keep: Vec<usize> = Vec::new();
    for (c, co) in w.coaches.iter().enumerate() {
        if co.retired || Some(c) == you || co.age > 70 || co.show_cause.is_some_and(|y| y >= w.year) {
            continue;
        }
        if co.job.is_some_and(|j| Team::from_employer(j.employer) == team) {
            continue;
        }
        // Your own graduate assistants and analysts stay in the search: a
        // full-time job is a promotion for them.
        // A man out of work with no coaching behind him isn't on the market.
        if co.job.is_none() && co.junior_now().is_none() && co.history.is_empty() {
            continue;
        }
        if !f.level.is_empty() && f.level != "all" && level_of(w, c) != f.level {
            continue;
        }
        let job = match (co.job.map(|j| j.role), co.junior_now()) {
            (Some(Role::HeadCoach), _) => "hc",
            (Some(Role::OffensiveCoordinator | Role::DefensiveCoordinator), _) => "coord",
            (Some(Role::PositionCoach(_)), _) => "pc",
            (None, Some(_)) => "junior",
            (None, None) => "none",
        };
        if !f.job.is_empty() && f.job != "all" && job != f.job {
            continue;
        }
        if f.free && job != "none" {
            continue;
        }
        if f.came_up.is_some_and(|g| co.came_up as u8 != g) {
            continue;
        }
        if f.age_min.is_some_and(|a| co.age_on(w.today) < a) || f.age_max.is_some_and(|a| co.age_on(w.today) > a) {
            continue;
        }
        if f.rep_min.is_some_and(|r| co.reputation < r) {
            continue;
        }
        if f.known && !x.known(c) {
            continue;
        }
        keep.push(c);
    }
    let total = keep.len();
    // Sort keys read only what you see.
    let mid = |r: (u8, u8)| (r.0 as f64 + r.1 as f64) / 2.0;
    let mut keyed: Vec<(f64, usize)> = keep
        .into_iter()
        .map(|c| {
            let co = &w.coaches[c];
            let k = match f.sort.as_str() {
                "read" => mid(super::coach_look::read_job_in(w, &x, c, role)) + co.reputation / 100.0,
                "potential" => super::coach_look::potential_rank(w, &x, c) + co.reputation / 100.0,
                "age" => -(co.age_on(w.today) as f64),
                "asks" => -super::hiring::ask(w, c, role),
                _ => co.reputation + 2.0 * x.warmth(c) as f64,
            };
            (k, c)
        })
        .collect();
    keyed.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let pages = total.div_ceil(PAGE);
    let page = f.page.min(pages.saturating_sub(1));
    // Each man's standing words by his place, as your seat reads him.
    let mut places = crate::world::staff::place::Places::yours(w);
    let list = keyed
        .into_iter()
        .skip(page * PAGE)
        .take(PAGE)
        .map(|(_, c)| {
            let co = &w.coaches[c];
            let warm = x.warmth(c);
            let free = co.job.is_none();
            let same_level =
                co.job.is_some_and(|j| std::mem::discriminant(&j.employer) == std::mem::discriminant(&emp));
            let lateral = co.job.is_some_and(|j| job_rung(j.role) >= job_rung(role));
            let blocked = matches!(emp, Employer::Nfl(_)) && same_level && lateral && !free;
            let mut known = if warm >= 0.6 {
                "A close contact".to_string()
            } else if warm >= 0.3 {
                "Someone you know".to_string()
            } else if x.known(c) {
                "You've looked at him".to_string()
            } else {
                "A stranger: you know his name and his record".to_string()
            };
            if let Ok(Some(id)) = super::backchannel::hs_hire(w, c)
                && let Some(i) = super::person(w, id)
            {
                known.push_str(&format!("; he coaches {}, a five-star you're recruiting", w.people[i].name));
            }
            let look = super::coach_look::invested(w, c);
            let outside = match role {
                Role::PositionCoach(g) => co.came_up != g,
                Role::OffensiveCoordinator => !co.came_up.offense(),
                Role::DefensiveCoordinator => co.came_up.offense(),
                Role::HeadCoach => false,
            };
            Candidate {
                coach: c,
                name: co.name.clone(),
                age: co.age_on(w.today),
                now: now_words(w, c),
                level: level_of(w, c),
                rep: places.line(c),
                came_up: co.came_up.name().to_string(),
                known,
                read: super::coach_look::read_job_in(w, &x, c, role),
                scheme: coord.then(|| super::coach_look::read_in(w, &x, c, 8)),
                calling: coord.then(|| super::coach_look::read_in(w, &x, c, 10)),
                potential: super::coach_look::potential_in(w, &x, c).0,
                hours: look.map_or(0.0, |l| l.film + l.talk),
                asks: super::hiring::ask(w, c, role),
                exit: deals::exit_for(w, c, emp, role),
                blocked,
                outside,
            }
        })
        .collect();
    Search { list, total, page, pages }
}

/// The open jobs on your staff.
pub fn openings(w: &World) -> Vec<Role> {
    let Some(team) = Team::run(w) else { return Vec::new() };
    match team {
        Team::College(p) => {
            let prog = &w.programs[p];
            let mut v = Vec::new();
            if prog.oc.is_none() {
                v.push(Role::OffensiveCoordinator);
            }
            if prog.dc.is_none() {
                v.push(Role::DefensiveCoordinator);
            }
            for (k, c) in prog.position_coaches.iter().enumerate() {
                if c.is_none() {
                    v.push(Role::PositionCoach(Group::ALL[k]));
                }
            }
            v
        }
        Team::Nfl(t) => {
            let mut v = Vec::new();
            if w.nfl[t].oc.is_none() {
                v.push(Role::OffensiveCoordinator);
            }
            if w.nfl[t].dc.is_none() {
                v.push(Role::DefensiveCoordinator);
            }
            v
        }
        // A high school's: the stipends its principal pays (coaching careers gap 4).
        Team::High(h) => crate::world::hs_assistants::openings(w, h),
        Team::Other(_) => Vec::new(),
    }
}

/// Opens an interview with a candidate (a talk, topic 11).
pub fn start_interview(w: &mut World, c: usize, role: Role) -> Result<u32, String> {
    let team = Team::to_run(w, "Interviewing a coach for the staff")?;
    if w.coaches.get(c).is_none() {
        return Err("No such coach.".into());
    }
    if let Some(s) = w.folk.scenes.iter().find(|s| !s.done && s.kind == Kind::Interview && s.a == c as u64) {
        return Ok(s.id);
    }
    if !talks::spend(w, 2.0) {
        return Err("Your week is full: an interview takes two hours.".into());
    }
    let mut s = Scene::new(Kind::Interview, w.today, format!("Interviewing {} for {}", w.coaches[c].name, role.name()));
    s.a = c as u64;
    s.b = role_code(role);
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office, then dinner".into();
    Ok(scene::add(w, s))
}

pub fn role_code(r: Role) -> u64 {
    match r {
        Role::HeadCoach => 0,
        Role::OffensiveCoordinator => 1,
        Role::DefensiveCoordinator => 2,
        Role::PositionCoach(g) => 10 + g as u64,
    }
}

pub fn role_from(code: u64) -> Role {
    match code {
        1 => Role::OffensiveCoordinator,
        2 => Role::DefensiveCoordinator,
        x if x >= 10 => Role::PositionCoach(Group::ALL[(x - 10) as usize % Group::ALL.len()]),
        _ => Role::HeadCoach,
    }
}

/// How he interviews (topic 11): a confident talker interviews better than
/// he coaches. Returns the read the interview gives (1-20).
fn interview_read(w: &World, c: usize, role: Role) -> f32 {
    let co = &w.coaches[c];
    let a = co.measured();
    let real = match role {
        Role::PositionCoach(g) => a.teaching[g as usize],
        _ => 0.5 * a.scheme + 0.5 * a.teaching.iter().sum::<f64>() / 8.0,
    };
    let talker = 0.3 * (co.personality.ambition - 10.0) + 0.2 * (a.relationships - 10.0);
    (real + talker + super::roll_n(w, 0x1E7 ^ c as u64, 1) * 1.5).clamp(1.0, 20.0) as f32
}

/// What an answer reads for one facet of his page (C25): a smooth talker
/// still reads better than he is, except on what he wants.
fn interview_facet(w: &World, c: usize, f: usize) -> f32 {
    let co = &w.coaches[c];
    let a = co.measured();
    let talker = if f == super::coach_look::AMBITION {
        0.0
    } else {
        0.3 * (co.personality.ambition - 10.0) + 0.2 * (a.relationships - 10.0)
    };
    let real = super::coach_look::truth(w, c, f);
    (real + talker + super::roll_n(w, 0x1E7F ^ c as u64, f as u64) * 1.5).clamp(1.0, 20.0) as f32
}

/// The facets each interview question reads (C25).
fn interview_facets(code: u32, role: Role) -> Vec<usize> {
    match code {
        60 => {
            let mut v = vec![8];
            match role {
                Role::PositionCoach(g) => v.push(g as usize),
                Role::OffensiveCoordinator | Role::DefensiveCoordinator => {
                    let off = role == Role::OffensiveCoordinator;
                    v.extend(
                        Group::ALL
                            .iter()
                            .filter(|g| g.offense() == off && **g != Group::Specialists)
                            .map(|g| *g as usize),
                    );
                }
                Role::HeadCoach => {}
            }
            v
        }
        61 => vec![13, 12],
        62 => vec![14, 15, super::coach_look::NEGOTIATION],
        _ => vec![super::coach_look::AMBITION],
    }
}

/// The interview opens with you (talk direction lane TD1, item 3: "a head
/// coach interviewing a candidate leads"): the scene sets the room, and he
/// says nothing before your first question. Before this he opened with a
/// line from the bank (`staff.interview.open`, "I've studied your film.
/// Here's how I'd run the linebackers.").
fn interview_open(w: &mut World, s: &mut Scene) {
    let c = s.a as usize;
    let role = role_from(s.b);
    s.who.push(Who::Coach(c));
    let co = &w.coaches[c];
    // The job he's up for, beside his own (talk direction item 11): a
    // receivers coach up for coordinator brings the coordinator's binder.
    s.narrate(format!(
        "{} sits across from you with a binder he made for the {} job. {}",
        coach_link(w, c),
        role.name(),
        match (co.job, co.junior_now()) {
            (Some(j), _) => format!("He's {} at {} now.", j.role.name(), Team::from_employer(j.employer).link(w)),
            (None, Some(j)) => {
                let post = j.post.name();
                let a = if post.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
                format!("He's {a} {post} at {} now.", Team::from_employer(j.employer).link(w))
            }
            (None, None) => "He's been out of work since the last carousel.".into(),
        }
    ));
    s.pick(60, "Ask about his scheme and how he'd use your players", "Ask", "calm", "The most telling question.");
    s.pick(61, "Ask how he'd handle your most difficult player", "Ask", "firm", "How he handles people.");
    s.pick(62, "Ask where he recruits and who he'd bring", "Ask", "calm", "His ties and his tree.");
    s.pick(63, "Ask what he wants: money, title, play calling", "Ask", "calm", "What it will take.");
    meet_pick(w, s, c, role);
}

/// While you owe a booster a say in hires, a coordinator candidate can meet
/// him first (talk facts lane L8): hiring one he never met breaks your word.
fn meet_pick(w: &World, s: &mut Scene, c: usize, role: Role) {
    let coordinator = matches!(role, Role::OffensiveCoordinator | Role::DefensiveCoordinator);
    if let Some((code, label)) = super::backers::meet_pick(w, c, coordinator)
        && s.picks.iter().all(|p| p.code != code)
    {
        s.pick(code, label, "Give something", "calm", "Keeps your word to the booster. A proud candidate notices.");
    }
}

fn interview_answer(w: &mut World, s: &mut Scene, code: u32) {
    let c = s.a as usize;
    let role = role_from(s.b);
    let name = w.coaches[c].name.clone();
    let read = interview_read(w, c, role);
    let co = &w.coaches[c];
    let a = co.measured();
    let text = match code {
        60 => {
            let mut t = if read >= 13.0 {
                "He goes to the whiteboard and doesn't stop for twenty minutes. Every answer has a clip behind it."
                    .to_string()
            } else if read >= 9.0 {
                "Solid, if familiar: the things every coach says, said well.".to_string()
            } else {
                "He talks about his old team's players more than yours.".to_string()
            };
            // His real record and the real player he would work with (talk
            // facts item 23).
            if let Some(r) = rooms::candidate(w, c).record {
                let r = crate::text::upper_first(&r);
                t = format!("{t} {r}.");
            }
            let group = match role {
                Role::PositionCoach(g) => g,
                Role::DefensiveCoordinator => Group::LB,
                _ => Group::QB,
            };
            if let Some(i) = rooms::starter_in(w, group) {
                let p = &w.people[i];
                t = format!(
                    "{t} He asks how he'd use {}, your {} starter.",
                    player_link(w, i),
                    super::claims::words::spot(p.player.position)
                );
            }
            t
        }
        61 => {
            if a.relationships >= 13.0 {
                "\"I'd take him to lunch before I took him to the film room.\" He means it.".to_string()
            } else if a.discipline >= 13.0 {
                "\"He'll learn the standard or he'll learn the bench.\"".to_string()
            } else {
                "He hasn't thought about it, and it shows.".to_string()
            }
        }
        62 => {
            let ties = co.ties.len();
            let known = rooms::candidate(w, c).ties;
            if ties >= 5 {
                format!(
                    "He names a dozen high school coaches by their first names. His ties reach {ties} schools{}.",
                    if known.is_empty() {
                        String::new()
                    } else {
                        format!(", {} the strongest", super::claims::words::list(&known))
                    }
                )
            } else {
                "He'd recruit where you tell him to. He doesn't have a territory of his own.".to_string()
            }
        }
        _ => {
            let want = if co.personality.ambition >= 14.0 {
                "play calling, and a path to a head job"
            } else if co.personality.loyalty >= 14.0 {
                "years: he wants to stay somewhere"
            } else {
                "the market rate"
            };
            format!("He wants {want}.")
        }
    };
    s.you(
        &scene::your_name(w),
        match code {
            60 => "How would you use our players?",
            61 => "What would you do with a difficult player?",
            62 => "Where do you recruit?",
            _ => "What will it take?",
        },
    );
    s.them(
        &name,
        text,
        Some(if co.personality.ambition >= 14.0 {
            "Confident. Maybe more confident than his record.".into()
        } else {
            "Measured.".into()
        }),
    );
    let k = Pick::default();
    let _ = k;
    // Each answer reads its own ratings onto his page (C25).
    for f in interview_facets(code, role) {
        let r = interview_facet(w, c, f);
        super::coach_look::heard(w, c, f, r);
    }
    // And sharpens your staff screen's read of him a little.
    match w.folk.staff.interviewed.iter_mut().find(|x| x.0 == c) {
        Some(x) => {
            x.1 = w.today;
            x.2 = 0.5 * (x.2 + read);
        }
        None => w.folk.staff.interviewed.push((c, w.today, read)),
    }
    if w.folk.staff.interviewed.len() > 60 {
        w.folk.staff.interviewed.remove(0);
    }
    interview_goes_on(w, s, code);
    if asked(s) >= QUESTIONS_EACH {
        s.outcome.push(format!("You interviewed {name}. Your read of him is sharper: his page shows it."));
        s.end();
    }
}

/// What you can ask a candidate (`interview_open`), and how many of them an
/// interview has time for.
const QUESTIONS: std::ops::RangeInclusive<u32> = 60..=63;
const QUESTIONS_EACH: usize = 3;

/// How many of the questions you have asked: the ones off the table.
fn asked(s: &Scene) -> usize {
    QUESTIONS.count() - s.picks.iter().filter(|p| QUESTIONS.contains(&p.code)).count()
}

/// The interview after an answer: the questions you haven't asked, the
/// booster's lunch while you owe him one, and the goodbye.
fn interview_goes_on(w: &World, s: &mut Scene, used: u32) {
    s.keep_table(used);
    s.picks.retain(|p| p.code != 69);
    meet_pick(w, s, s.a as usize, role_from(s.b));
    s.pick(69, "Thank him and wrap it up", "End", "calm", "");
}

/// Gives an assistant a raise (keeps a promise of one).
pub fn raise(w: &mut World, c: usize, share: f64) -> Result<String, String> {
    Team::to_run(w, "Staff pay")?;
    if deals::of(w, c).is_none() && my_junior(w, c) {
        return raise_junior(w, c, share);
    }
    let d = deals::assistant_mut(w, c).ok_or("He has no deal with you.")?;
    d.salary = (d.salary * (1.0 + share)).round();
    let s = d.salary;
    w.folk.staff.raises.push((c, w.today));
    w.folk.mine.nudge(coach_key(c), 0.08);
    Ok(format!("{} now makes {} a year.", w.coaches[c].name, crate::numbers::money_said(s)))
}

/// Cuts a man's pay on his deal to `salary`: he took less to keep a job
/// that was on the line (leverage lane LV1, `leverage::Leverage::floor`).
/// Only his pay changes.
pub fn cut(w: &mut World, c: usize, salary: f64) -> Result<String, String> {
    Team::to_run(w, "Staff pay")?;
    let d = deals::assistant_mut(w, c).ok_or("He has no deal with you.")?;
    if salary >= d.salary || salary <= 0.0 {
        return Err("That isn't a pay cut.".into());
    }
    d.salary = salary.round();
    let s = d.salary;
    Ok(format!("{} takes less to stay: he now makes {} a year.", w.coaches[c].name, crate::numbers::money_said(s)))
}

/// Raises a graduate assistant, analyst or quality-control coach above his
/// post's pay (C36): he trusts you more, and a man paid over his post is
/// less likely to move on at the year's turn (`staff::junior_year`).
fn raise_junior(w: &mut World, c: usize, share: f64) -> Result<String, String> {
    let j = w.coaches[c].junior_now().ok_or("He has no post with you.")?;
    let now = junior_salary(w, c).unwrap_or(0.0);
    let s = (now * (1.0 + share.max(0.0))).round();
    let st = &mut w.folk.staff;
    st.junior_pay.retain(|x| x.0 as usize != c);
    st.junior_pay.push((c as u32, j.since, s));
    st.raises.push((c, w.today));
    w.folk.mine.nudge(coach_key(c), 0.08);
    Ok(format!("{} now makes {} a year.", w.coaches[c].name, crate::numbers::money_said(s)))
}

/// Opens the conversation when you let a coach go.
pub fn start_firing(w: &mut World, c: usize) -> Result<u32, String> {
    let team = Team::to_run(w, "Letting a coach go")?;
    if !on_your_staff(w, c) {
        return Err("He isn't on your staff.".into());
    }
    let mut s = Scene::new(Kind::Firing, w.today, format!("Letting {} go", w.coaches[c].name));
    s.a = c as u64;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office, door closed".into();
    Ok(scene::add(w, s))
}

fn firing_open(w: &mut World, s: &mut Scene) {
    let c = s.a as usize;
    s.who.push(Who::Coach(c));
    // His real record with you and his unit's year (talk facts item 23):
    // what you say to him, and whether you may blame his unit, rests on it.
    let unit = rooms::unit(w, c);
    let mut about = String::new();
    if let Some(u) = &unit {
        about = match u.years {
            0 => format!(" He is your {} and hasn't coached a game here yet.", u.role.name()),
            1 => format!(" He has been your {} this season.", u.role.name()),
            n => format!(" He has been your {} for {n} seasons.", u.role.name()),
        };
        if let Some(r) = u.record_words() {
            about += &format!(" The team is {r} since he took the job.");
        }
        if let Some(y) = u.year_words() {
            about += &format!(" {y}");
        }
    }
    // A junior post has no unit of its own: his time with the room.
    let junior = w.coaches[c].job.is_none().then(|| w.coaches[c].junior_now()).flatten();
    if let Some(j) = junior {
        about = match w.year - j.since {
            0 => format!(" He started this season as your {} with the {}.", j.post.name(), j.group.name()),
            1 => format!(" He has been your {} with the {} for a season.", j.post.name(), j.group.name()),
            n => format!(" He has been your {} with the {} for {n} seasons.", j.post.name(), j.group.name()),
        };
    }
    s.narrate(format!("{} knows why you called him in. {}{about}", coach_link(w, c), owed_words(w, c)));
    // "It's the results" is offered when his results don't contradict it,
    // and blaming his unit only when it did badly. A good year changes
    // the words and removes the blame; nothing else about the choices.
    let good = unit.as_ref().is_some_and(|u| u.form == Some(rooms::Form::Good));
    s.pick(
        70,
        if good || junior.is_some() {
            "Tell him straight: it's not the results, it's the direction I'm taking"
        } else {
            "Tell him straight: it's the results"
        },
        "Tell it straight",
        "calm",
        "He doesn't like it, but he respects it.",
    );
    s.pick(
        71,
        "Thank him, and offer to help him land somewhere",
        "Praise",
        "warm",
        "He leaves a friend; your network keeps him.",
    );
    if !good && junior.is_none() {
        s.pick(
            72,
            "Blame his unit in front of the staff",
            "Criticize",
            "fiery",
            "The staff sees you protect yourself; he holds a grudge.",
        );
    }
    s.pick(73, "Change your mind: he stays", "Listen", "calm", "Nothing happens; he knows how close it was.");
}

fn firing_answer(w: &mut World, s: &mut Scene, code: u32) {
    let c = s.a as usize;
    if code == 73 {
        w.folk.mine.nudge(coach_key(c), -0.1);
        planned::forget(w, planned::Who::Coach(c));
        s.outcome.push("You kept him. He knows how close it was.".into());
        s.end();
        return;
    }
    let text = fire(w, c, "fired");
    s.outcome.push(text);
    match code {
        71 => {
            super::network::touch(w, c, 0.1);
            s.outcome.push("He shook your hand on the way out.".into());
        }
        72 => {
            super::network::touch(w, c, -0.4);
            if let Some(t) = s.team {
                for (a, _) in facts::assistants(w, t) {
                    w.folk.mine.nudge(coach_key(a), -0.05);
                }
            }
            s.outcome.push("The rest of your staff watched you put it on him.".into());
        }
        _ => super::network::touch(w, c, -0.1),
    }
    s.end();
}

// ---------------------------------------------------------------------------
// Proposals from your staff (topic 10: they disagree, and bring you ideas).

fn proposals_week(w: &mut World, d: Date) {
    let Some(team) = Team::run(w) else { return };
    if w.folk.scenes.iter().any(|s| s.kind == Kind::Proposal && s.date.days_to(d) < 10) {
        return;
    }
    if super::roll(w, 0x960 ^ d.0 as u64, 1) > 0.45 {
        return;
    }
    let roster = team.roster(w);
    let mut s = Scene::new(Kind::Proposal, d, String::new());
    s.stops = false;
    s.team = Some(team);
    s.place = "The staff room".into();
    // 1. Start the young player: a position coach thinks the backup has
    // passed the starter (what he sees, from the ratings, with his eye).
    // Only with a game ahead to start him in.
    if let Some(game) = proposals::start_game(w) {
        let first = proposals::starters(w);
        let mut best: Option<(usize, usize, usize, f64)> = None;
        for (c, role) in facts::assistants(w, team) {
            let Role::PositionCoach(g) = role else { continue };
            let eye = w.coaches[c].measured().teaching[g as usize];
            let room: Vec<usize> =
                roster.iter().copied().filter(|&i| Group::of(w.people[i].player.position) == g).collect();
            let Some((y, s0)) = proposals::to_start(w, &first, &room) else { continue };
            let gap = w.people[y].player.overall() - w.people[s0].player.overall()
                + super::roll_n(w, 0x961 ^ d.0 as u64, c as u64) * (12.0 - 0.5 * eye).max(1.0);
            if gap > 1.0 && best.is_none_or(|b| gap > b.3) {
                best = Some((c, y, s0, gap));
            }
        }
        if let Some((c, y, s0, _)) = best {
            s.title = format!("{} wants to start {}", w.coaches[c].name, w.people[y].name);
            s.a = c as u64;
            s.b = proposals::pair(w, y, s0);
            s.c = 1;
            proposals::about(&mut s, game);
            scene::add(w, s);
            return;
        }
    }
    // 2. The trainer wants to hold a starter out a week (load and soft
    // tissue, topic 10): only in a game week, with the season left to gain
    // from it (`proposals::rest_game`).
    if let Some((i, game)) = proposals::to_rest(w, &roster) {
        s.title = format!("The trainer wants to rest {}", w.people[i].name);
        s.b = w.people[i].player.id as u64;
        s.c = 2;
        proposals::about(&mut s, game);
        scene::add(w, s);
    }
}

/// The late season's two questions, on the Wednesday of a game week (your
/// NFL club, when you are its head coach): whether to rest your men with
/// nothing left to gain (`Scene::c` 4), and, out of the race, whether the
/// young quarterback gets a look (5). Asked once a season each; until you
/// answer, everyone plays.
pub(crate) fn late_season(w: &mut World, d: Date) {
    use crate::world::rest;
    let Some((Level::Nfl, t)) = w.seat_team() else { return };
    if !w.seat_head() || w.seat_interim().is_some() {
        return;
    }
    let asked =
        |w: &World, c| w.folk.scenes.iter().any(|s| s.kind == Kind::Proposal && s.c == c && s.date.days_to(d) < 200);
    let mut s = Scene::new(Kind::Proposal, d, String::new());
    s.stops = false;
    s.team = Some(Team::Nfl(t));
    s.place = "The staff room".into();
    if let Some(a) = rest::advice(w)
        && !asked(w, 4)
        && let Some(c) = a.by
    {
        s.title = "Who plays in the last game".into();
        s.a = c as u64;
        s.c = 4;
        scene::add(w, s);
        return;
    }
    if rest::race(w, t).is_some_and(|r| r.done())
        && !asked(w, 5)
        && let Some((vet, young)) = rest::young_qb(w, t)
        && let Some(c) = w.nfl[t].oc
    {
        s.title = format!("{} wants a look at {}", w.coaches[c].name, w.people[young].name);
        s.a = c as u64;
        s.b = (w.people[young].player.id as u64) << 32 | w.people[vet].player.id as u64;
        s.c = 5;
        scene::add(w, s);
    }
}

/// "Rest them or play it out": what the last game can still change, who
/// your coordinator would hold back and what he would do himself.
fn rest_open(w: &mut World, s: &mut Scene) {
    let Some(a) = crate::world::rest::advice(w) else {
        s.end();
        return;
    };
    let c = s.a as usize;
    s.who.push(Who::Coach(c));
    let name = |id: u32| super::person(w, id).map(|i| player_link(w, i));
    let sit: Vec<String> = a.men.iter().filter(|m| m.1 == 0).filter_map(|m| name(m.0)).collect();
    let few: Vec<String> = a.men.iter().filter(|m| m.1 > 0).filter_map(|m| name(m.0)).collect();
    let mut list = Vec::new();
    if !sit.is_empty() {
        list.push(format!("Out: {}.", super::claims::words::list(&sit)));
    }
    if !few.is_empty() {
        list.push(format!("A series or two, then out: {}.", super::claims::words::list(&few)));
    }
    s.narrate(format!("{} has the last game's depth chart on the table, with names crossed out.", coach_link(w, c)));
    s.narrate(list.join(" "));
    let race = crate::text::upper_first(&a.race.words());
    let line = if a.rest {
        format!("{race}. I'd hold these men back. Nobody gets hurt in a game that changes nothing.")
    } else {
        format!("{race}. These are the men we could hold back, but I'd play them. I don't want us cold when it counts.")
    };
    s.them(&w.coaches[c].name.clone(), line, None);
    s.pick(
        80,
        "Rest them",
        "Listen",
        "calm",
        "The men on his list sit or play a series or two. The week's plan has each man's snaps.",
    );
    s.pick(
        81,
        "Everyone on the list plays a series or two",
        "Give something",
        "calm",
        "They start, stay warm and come out. A short day can still get a man hurt.",
    );
    s.pick(82, "We play to win", "Tell it straight", "firm", "Everyone plays as usual.");
}

fn proposal_open(w: &mut World, s: &mut Scene) {
    // The world moved on before you got to it: the game was played, the
    // season ended, or the man is hurt or gone.
    if let Some(why) = proposals::over(w, s, true) {
        s.narrate(why);
        s.end();
        return;
    }
    match s.c {
        4 => rest_open(w, s),
        5 => {
            let c = s.a as usize;
            let (y, s0) = ((s.b >> 32) as u32, (s.b & 0xFFFF_FFFF) as u32);
            let (Some(yi), Some(si)) = (super::person(w, y), super::person(w, s0)) else {
                s.end();
                return;
            };
            s.who.push(Who::Coach(c));
            s.who.push(Who::Player(y));
            s.who.push(Who::Player(s0));
            let (young, vet) = (player_link(w, yi), player_link(w, si));
            let starts = w.people[yi].pro.as_ref().map_or(0, |p| p.seasons.iter().map(|r| r.starts).sum::<u32>());
            let from = match w.people[yi].pro.as_ref().and_then(|p| p.draft) {
                Some(d) => format!("our league took him in round {}", d.1),
                None => "nobody drafted him".to_string(),
            };
            let seen = match starts {
                0 => "has never started a game for us or anyone".to_string(),
                1 => "has started one game".to_string(),
                n => format!("has started {n} games"),
            };
            s.narrate(format!("{} brings up the quarterbacks. {young} {seen}; {from}.", coach_link(w, c)));
            let race = crate::text::upper_first(
                &w.seat_team().and_then(|(_, t)| crate::world::rest::race(w, t)).unwrap_or_default().words(),
            );
            let short = |i: usize| w.people[i].name.clone();
            let line = format!(
                "{race}. We know what {} is. I'd give {} the games that are left and find out what we have.",
                short(si),
                short(yi)
            );
            s.them(&w.coaches[c].name.clone(), line, None);
            let _ = vet;
            s.pick(
                75,
                format!("Do it: start {}", short(yi)),
                "Give something",
                "firm",
                "Your depth chart changes. The young player lifts; the veteran stews.",
            );
            s.pick(77, "No. The veteran earned it.", "Tell it straight", "calm", "The veteran keeps the job.");
        }
        1 => {
            let c = s.a as usize;
            let (y, s0) = ((s.b >> 32) as u32, (s.b & 0xFFFF_FFFF) as u32);
            let (Some(yi), Some(si)) = (super::person(w, y), super::person(w, s0)) else {
                s.end();
                return;
            };
            s.who.push(Who::Coach(c));
            s.who.push(Who::Player(y));
            s.who.push(Who::Player(s0));
            // The real players and what practice shows (talk facts item 23):
            // who each is, and how they have gone at each other.
            let (young, vet) = (w.people[yi].name.clone(), w.people[si].name.clone());
            s.narrate(format!(
                "{} has the practice tape cued up. {} is {}; {} is {}.",
                coach_link(w, c),
                young,
                rooms::class_phrase(w, yi),
                vet,
                rooms::class_phrase(w, si)
            ));
            let duel = rooms::duel(w, y, s0);
            let proof = match duel {
                Some(d) if d.young_ahead() => {
                    format!(" He is {} of {} in one-on-ones lately.", d.young.0, d.young.0 + d.young.1)
                }
                _ => String::new(),
            };
            // The game he means: this week's, or the next one after a bye,
            // in fall camp or before a bowl.
            let when = match proposals::start_game(w) {
                Some(n) if w.today.days_to(n.date) > proposals::GAME_WEEK => {
                    format!("against {}", crate::world::plans::team_name(w, n.level, n.opp))
                }
                _ => "this week".to_string(),
            };
            s.them(
                &w.coaches[c].name.clone(),
                format!("{young} has passed {vet}.{proof} I'd start him {when}."),
                Some("He's sure. He's been sure before.".into()),
            );
            if let Some(d) = duel.filter(|d| !d.young_ahead()) {
                s.narrate(format!(
                    "The practice log doesn't back him: {vet} is {} of {} in one-on-ones lately to {young}'s {} of {}.",
                    d.vet.0,
                    d.vet.0 + d.vet.1,
                    d.young.0,
                    d.young.0 + d.young.1
                ));
            }
            s.pick(
                75,
                format!("Do it: start {}", w.people[yi].name),
                "Give something",
                "firm",
                "Your depth chart changes. The young player lifts; the veteran stews.",
            );
            s.pick(
                76,
                "Give him more snaps, but keep the starter",
                "Listen",
                "calm",
                "A rotation: nobody's promised anything.",
            );
            s.pick(
                77,
                "No. The veteran earned it.",
                "Tell it straight",
                "calm",
                "Your coach is overruled; the veteran never knows.",
            );
            let _ = player_link(w, yi);
        }
        2 => {
            let id = s.b as u32;
            let Some(i) = super::person(w, id) else {
                s.end();
                return;
            };
            // The trainer is the one across from you; the player is who it's
            // about. With only the player named the talk seated him, and
            // the ideas asked him about his deal (Cain 2026-12-26).
            let Some(trainer) = proposals::trainer(w, s) else {
                s.end();
                return;
            };
            s.who.push(Who::Cast(trainer.r.token()));
            s.who.push(Who::Player(id));
            s.narrate(format!(
                "{}, your head trainer, stops you in the hall about {}.",
                trainer.link(),
                player_link(w, i)
            ));
            // What the trainer says is true of this man (talk facts item
            // 23): his load when the trainers wrote it up, a part that is
            // still healing, else his age and his place.
            let why = match proposals::why_rest(w, i) {
                Some(Why::Load) => "His workload is up sharply this week.".to_string(),
                Some(Why::Healing(what)) => {
                    format!("He's back from the {what}, but it isn't sound yet and it can go again.")
                }
                _ => format!("He's {} and he's our starter; the wear adds up.", w.people[i].player.age),
            };
            s.them(&trainer.name, format!("{why} A week off now saves us a month later."), None);
            s.pick(78, "Rest him", "Listen", "calm", "He sits a week. Lower risk of a soft-tissue injury.");
            s.pick(79, "He plays", "Tell it straight", "firm", "He plays; the risk is yours.");
        }
        _ => s.end(),
    }
}

fn proposal_answer(w: &mut World, s: &mut Scene, code: u32) {
    match code {
        75 => {
            let (y, s0) = ((s.b >> 32) as u32, (s.b & 0xFFFF_FFFF) as u32);
            if let Some(yi) = super::person(w, y) {
                let pos = w.people[yi].player.position;
                w.seat_start(y, s0, pos);
                // He sees it at his next practice week, not on the chart
                // (the promises design, section 2).
                talks::when_seen(w, y, Reason::Praise, 0.15);
            }
            talks::when_seen(w, s0, Reason::Benched, -0.2);
            w.folk.mine.nudge(coach_key(s.a as usize), 0.06);
            s.outcome.push("Your depth chart changed: the young player starts.".into());
        }
        76 => {
            w.folk.mine.nudge(coach_key(s.a as usize), 0.02);
            s.outcome.push("A rotation, for now.".into());
        }
        77 => {
            w.folk.mine.nudge(coach_key(s.a as usize), -0.04);
            s.outcome.push("You overruled him. The veteran keeps the job.".into());
        }
        80..=82 => {
            let c = s.a as usize;
            let Some(a) = crate::world::rest::advice(w) else {
                s.outcome.push("The game is past: nothing left to decide.".into());
                s.end();
                return;
            };
            let men: Vec<(u32, u16)> = match code {
                80 => a.men,
                81 => a.men.into_iter().map(|m| (m.0, m.1.clamp(crate::world::rest::SERIES, 20))).collect(),
                _ => Vec::new(),
            };
            let n = men.len();
            w.folk.mine.nudge(coach_key(c), if a.rest == (code != 82) { 0.02 } else { 0.0 });
            crate::world::plans::week_mut(w).rest = men;
            crate::world::rest::changed(w);
            s.outcome.push(match code {
                82 => "Everyone plays.".into(),
                80 => format!("{n} men are held back. Change any of them in the week's plan."),
                _ => format!("{n} men play a series or two and come out. Change any of them in the week's plan."),
            });
        }
        78 => {
            let id = s.b as u32;
            let until = s.team.map_or(w.today.add(7), |t| {
                facts::team_games(w, t).iter().map(|g| g.0).find(|&d| d >= w.today).unwrap_or(w.today.add(7))
            });
            super::rules::sit(w, id, until, "rested by the trainer".into(), s.team);
            s.outcome.push("He sits this week.".into());
        }
        _ => {
            s.outcome.push("He plays.".into());
        }
    }
    s.end();
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::Interview => interview_open(w, s),
        Kind::Firing => firing_open(w, s),
        Kind::Proposal => proposal_open(w, s),
        _ => s.end(),
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, _picked: &Pick) {
    match s.kind {
        Kind::Interview if code == 68 => {
            let c = s.a as usize;
            super::backers::meet(w, s, c);
            interview_goes_on(w, s, code);
        }
        Kind::Interview if code == 69 => {
            s.outcome.push(format!("You interviewed {}.", w.coaches[s.a as usize].name));
            s.end();
        }
        Kind::Interview => interview_answer(w, s, code),
        Kind::Firing => firing_answer(w, s, code),
        Kind::Proposal => proposal_answer(w, s, code),
        _ => s.end(),
    }
}

pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::Proposal => {
            s.handed = Some("the staff".into());
            s.outcome.push("You never answered; the staff kept things as they were.".into());
            // The trainer brings his own: it was the first coach in the
            // world who minded.
            let who = match s.c {
                2 => proposals::trainer(w, s).map(|c| c.key()),
                _ => Some(coach_key(s.a as usize)),
            };
            if let Some(k) = who {
                let cost = super::calm::waiting_cost(w, 0.02);
                w.folk.mine.nudge(k, -cost);
            }
        }
        Kind::Firing => {
            s.handed = Some("nobody".into());
            planned::forget(w, planned::Who::Coach(s.a as usize));
            s.outcome.push("You let it drop. He stays.".into());
        }
        _ => {
            s.handed = Some("nobody".into());
        }
    }
}

/// Your men who would only sign for a year (people gap 7), each with why.
fn one_year_words(w: &mut World, d: Date, short: &[usize]) {
    let you = w.career.as_ref().filter(|_| w.seat_head()).map(|k| k.coach);
    for &c in short.iter().filter(|_| you.is_some()) {
        let name = w.coaches[c].name.clone();
        let text = format!(
            "{name}'s deal ran out and he only signed for one more year. He wants to see that he can trust your word before he ties himself to you for longer."
        );
        super::post_mine_about(w, d, Loudness::Medium, false, "people: staff", &text, Some(c), None);
    }
}

/// The staff's year and week: deals renewed each February, new hires get
/// deals, AI high school staffs turn over, proposals reach you.
pub(crate) fn day(w: &mut World, d: Date) {
    proposals::lapse(w);
    if d.weekday() == Weekday::Mon {
        ensure(w);
        if w.seat.is_some() {
            proposals_week(w, d);
        }
    }
    if d == w.dates.signing_day && w.folk.staff.renewed < w.year {
        w.folk.staff.renewed = w.year;
        let year = w.year;
        // The new pay (realism audit item 6): the world's assistants re-sign
        // at their market read when it says more than keeping up with the
        // job's pay (at least a 3% raise), never past what their employer
        // can pay; your own staff's deals are yours to redo and only keep
        // up.
        crate::world::staff::pay::refresh(w);
        let mine = Team::run(w).map(|t| t.employer());
        // A deal that ran out is signed again for its usual length, on the
        // job's usual terms, or for one year by a man who doesn't trust his
        // head coach enough to tie himself to him (people gap 7).
        let mut short: Vec<usize> = Vec::new();
        for c in 0..w.coaches.len() {
            let Some(job) = w.coaches[c].job.filter(|j| j.role != Role::HeadCoach) else { continue };
            // Yours is talked out with your head coach
            // (`front_office::your_deal::home`).
            if crate::world::front_office::market::is_you(w, c) {
                continue;
            }
            let Some(k) = w.coaches[c].deal().copied().filter(|k| k.through < year) else { continue };
            let my = Some(job.employer) == mine;
            let usual = deals::length(w, c, job.employer, job.role);
            // The old deal paid one sum all along: the raise makes up what
            // his job's pay moved meanwhile.
            let raise = crate::world::staff::pay::caught_up(w, usual).max(1.03);
            let salary = if my { k.salary * raise } else { crate::world::staff::pay::renewed(w, c, k.salary, raise) };
            let signs = usual <= 1 || crate::world::staff::trust::signs(w, c, salary / k.salary.max(1.0));
            if !signs && my {
                short.push(c);
            }
            let years = if signs { usual } else { 1 };
            let k = deals::deal(w, c, job.employer, job.role, salary.round(), year + years - 1, years);
            w.coaches[c].contract = Some(k);
        }
        one_year_words(w, d, &short);
        // High school staffs turn over (about one school in seven a year).
        let n = w.high_schools.len();
        for h in 0..n {
            if super::roll(w, 0x45F ^ year as u64, h as u64) < 0.14 {
                match w.folk.hs_staffs.terms.iter_mut().find(|x| x.0 == h as u32) {
                    Some(x) => x.1 = x.1.wrapping_add(1),
                    None => w.folk.hs_staffs.terms.push((h as u32, 1)),
                }
            }
        }
    }
    let _ = (Level::Nfl, Trait::Ego, DocRow::default(), Doc::default());
}
