//! Your high school staff as its head coach (coaching careers gap 4): who
//! is on it, hiring, letting a man go and men leaving.
//!
//! A real high school head coach recommends and the principal hires, most
//! often into a teaching job; the coaching is a stipend on top. A good man
//! is lost when the school has no opening in his subject, and every spring
//! some of the staff retire, step away or take a bigger job elsewhere.
//!
//! One store for each man. Your coordinators are the school's own coaches
//! of the world (`HighSchool::oc`, `dc`), the same people every AI school
//! keeps, so the coaching market sees them, other schools hire them away
//! and they retire as anyone does; your staff list carries them linked
//! (`HsAssistant::coach`) and follows the world's hire and leave
//! (`on_hired`, `on_left`). Your position coaches are teachers drawn for
//! you and kept on your career (`Career::hs_staff`), as an AI school's are
//! drawn and never kept (`folk::staffing::drawn_staff`): every school's
//! assistants as people would add tens of thousands to the world. A
//! position coach of yours becomes a coach of the world the day he moves
//! up to a coordinator's job, here or at another school (`to_world`).
//! A coach of the world you hire into a room is on your list linked, as a
//! coordinator is.
//!
//! Who applies is not who you may hire. Applicants come to you: your own
//! men, teachers, and coaches out of work nearby. Any other coach you call
//! yourself, from his page or in an interview, and one rule judges both
//! (`barred`, `answer`): what the school can do (his classroom, his own
//! team's season), then what he makes of the job at the pay the district
//! sets. An applicant is a man out of work nearby who would say yes.
//!
//! A school's team is coached by its teachers; most states also let it have
//! walk-ons, men who don't teach (`walk_ons`, `hs_states.csv`).
//!
//! Every size here is proposed, not confirmed.

use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role, Stint};
use crate::world::data::{HsWalkOns, hs_walk_ons};
use crate::world::season::{key_normal, key_uniform};
use crate::world::seat::HsAssistant;
use crate::world::staff::moves;

/// The rate a year a high school coordinator steps away (the AI schools'
/// rule, `staff::hs_staff_year`), for everyone on your staff too.
pub const STEP_AWAY: f64 = 1.0 / 12.0;
/// How often an outside teacher who applies for a coaching job has no
/// classroom to go with it is the school's openings (`subject_openings`).
pub const OPENINGS_BASE: f64 = 1.0;
/// The chance a school in your state that needs a coordinator hires your
/// best man on that side who would be a step up for it.
pub const HIRED_AWAY: f64 = 0.25;
/// The same for your own coordinator, when the school is a bigger job.
pub const HIRED_AWAY_COORD: f64 = 0.15;

/// The share of outsiders on a high school staff, or up for a job on it,
/// who don't teach, where the state lets them coach.
pub(crate) const WALK_ONS: f64 = 0.15;

/// How often a coach out of work who would have to move his house applies
/// for a high school assistant's job, against one who can drive to it.
const APPLIES_FAR: f64 = 0.15;

/// A coach takes your job when it weighs more than this for him: the middle
/// of `hiring::weigh`'s daily bar.
const SAYS_YES: f64 = 0.1;

/// An empty slot (a man from an older save until `after_load`).
pub(crate) fn no_slot() -> u32 {
    u32::MAX
}

/// The coordinator's group on your list: the room he came up in when it is
/// on his side of the ball, else the side's first room.
fn side_group(w: &World, c: usize, offense: bool) -> u8 {
    let g = w.coaches[c].came_up;
    if g.offense() == offense && g != Group::Specialists {
        g as u8
    } else if offense {
        Group::QB as u8
    } else {
        Group::DB as u8
    }
}

/// The group he coaches in job `r`: the room, or a coordinator's side.
fn group_for(w: &World, c: usize, r: Role) -> u8 {
    match r {
        Role::PositionCoach(g) => g as u8,
        _ => side_group(w, c, r == Role::OffensiveCoordinator),
    }
}

fn next_slot(list: &[HsAssistant]) -> u32 {
    list.iter().map(|a| a.slot.wrapping_add(1)).filter(|&s| s != 0).max().unwrap_or(0)
}

/// A stipend a season: the school's money and a coordinator's extra
/// (`seat::hire_hs_staff`'s rule).
fn stipend(w: &World, h: usize, coordinator: bool, key: u64) -> u32 {
    let rich = w.high_schools[h].resources;
    let lead = if coordinator { 1500.0 } else { 0.0 };
    let noise = 800.0 * key_normal(w.options.seed as u64 ^ 0x0571_7E9D, key);
    (2500.0 + 5500.0 * rich + lead + noise).max(1000.0) as u32
}

/// A coach of the world on your list, as your coordinator or a room's
/// coach.
pub(crate) fn linked(w: &World, h: usize, c: usize, r: Role, since: i32, slot: u32) -> HsAssistant {
    let co = &w.coaches[c];
    let group = group_for(w, c, r);
    HsAssistant {
        name: co.name.clone(),
        age: co.age_on(w.today),
        born: co.born,
        coordinator: is_coordinator(r).then_some(r == Role::OffensiveCoordinator),
        group,
        subject: teaches(w, h, c),
        stipend: stipend(w, h, is_coordinator(r), c as u64),
        teaching: co.teaching(Group::ALL[group as usize]),
        since,
        ethnicity: Some(co.ethnicity),
        coach: Some(c),
        slot,
        hired: false,
        led: (0, 0),
    }
}

/// What coach `c` of the world would teach at your school. A public
/// school's coaches teach there (minor bug 242), which takes a certificate:
/// he has coached at a high school before. A private school needs none, and
/// one in five of its coaches holds some other job there. None: no class.
fn teaches(w: &World, h: usize, c: usize) -> Option<String> {
    let co = &w.coaches[c];
    let hs = |e: Employer| matches!(e, Employer::HighSchool(_));
    let can = if w.high_schools[h].private {
        key_uniform(c as u64, 0x5B1) < 0.8
    } else {
        co.job.is_some_and(|j| hs(j.employer)) || co.history.iter().any(|x| hs(x.employer))
    };
    can.then(|| subject_of(w, c as u64 ^ 0xC0AC))
}

/// Whether school `h` may have coaches who don't teach: its state's rule
/// for public schools. A private school hires whom it likes.
pub(crate) fn walk_ons(w: &World, h: usize) -> HsWalkOns {
    let s = &w.high_schools[h];
    if s.private {
        return HsWalkOns::Allowed;
    }
    w.states.get(s.state).map_or(HsWalkOns::Allowed, |x| hs_walk_ons(&x.code))
}

/// Why the state won't let your school have a walk-on in any of `jobs`,
/// when it won't.
fn walk_on_barred(w: &World, h: usize, jobs: &[Role]) -> Option<String> {
    let state = || super::folk::facts::state_name(&w.states[w.high_schools[h].state].code);
    match walk_ons(w, h) {
        HsWalkOns::Allowed => None,
        HsWalkOns::No => {
            Some(format!("{} lets a public school's team have only full-time school employees as coaches.", state()))
        }
        HsWalkOns::LastResort => {
            let open = subject_openings(w, h);
            // A certified teacher who applied and the principal can hire.
            let teacher = |r: Role| {
                (0..DRAWN)
                    .map(|k| drawn(w, h, r, k))
                    .any(|(a, inside)| a.subject.is_some() && principal(&open, a.subject.as_deref(), inside).is_none())
            };
            (!jobs.is_empty() && jobs.iter().all(|&r| teacher(r))).then(|| {
                format!(
                    "{} lets a school hire a coach without a teaching certificate only when no teacher can take the job, and one who applied can.",
                    state()
                )
            })
        }
    }
}

/// Whether coach `c` could only be a walk-on at your school: it is public
/// and he has no certificate, so the stipend is all it can pay him.
fn walk_on(w: &World, h: usize, c: usize) -> bool {
    !w.high_schools[h].private && teaches(w, h, c).is_none()
}

fn is_coordinator(r: Role) -> bool {
    matches!(r, Role::OffensiveCoordinator | Role::DefensiveCoordinator)
}

/// What the job pays coach `c` a year, dollars: the district's teaching
/// salary and stipend for it (`school::coach_pay`), or the stipend alone
/// for a walk-on. Nobody bargains over it.
pub(crate) fn set_pay(w: &World, h: usize, c: usize, r: Role) -> f64 {
    if walk_on(w, h, c) {
        stipend(w, h, is_coordinator(r), c as u64) as f64
    } else {
        super::staff::salary(w, Employer::HighSchool(h), r)
    }
}

/// Why coach `c` can't be hired onto your staff today whatever he thinks of
/// the job, in words you'd know before you call him. None when he can.
pub fn barred(w: &World, h: usize, c: usize) -> Option<String> {
    use super::storylines::detect::in_season;
    let Some(co) = w.coaches.get(c) else { return Some("No such coach.".into()) };
    let name = &co.name;
    if super::front_office::market::is_you(w, c) {
        return Some("That's you.".into());
    }
    if co.job.is_some_and(|j| j.employer == Employer::HighSchool(h)) {
        return Some(format!("{name} is on your staff already."));
    }
    if co.retired {
        return Some(match super::staff::teachers::now(co) {
            Some(now) => format!("{name} is done coaching. {now}."),
            None => format!("{name} has retired from coaching."),
        });
    }
    if super::staff::teachers::teaching(w, c) {
        return Some(format!("{name} gave up coaching to teach and isn't ready to come back."));
    }
    if co.age_on(w.today) > 70 {
        return Some(format!("{name} is past 70 and isn't looking for a new job."));
    }
    let at = co.job.map(|j| j.employer).or(co.junior_now().map(|j| j.employer));
    if walk_on(w, h, c) {
        if let Some(no) = walk_on_barred(w, h, &openings(w, h)) {
            return Some(format!("{name} has never worked at a high school, so he has no teaching certificate. {no}"));
        }
        // A stipend moves nobody: it is for a man who lives here.
        let near = !moves::moves_house(w, c, Employer::HighSchool(h));
        if at.is_some() || !near {
            return Some(format!(
                "{name} has never worked at a high school, so he has no teaching certificate. A public school could pay him only the coaching stipend, and he won't {} for that.",
                if at.is_some() { "leave his job" } else { "move here" }
            ));
        }
    }
    if let Some(e) = at {
        let level = super::folk::Team::from_employer(e).level();
        if in_season(w, level) {
            return Some(format!(
                "{name} won't leave {} in the middle of a season. Call him when it's over.",
                super::front_office::market::employer_name(w, e)
            ));
        }
    }
    principal(&subject_openings(w, h), teaches(w, h, c).as_deref(), false)
}

/// What coach `c` says to the job at the pay the district sets, weighed as
/// any offer of yours is (`hiring::weigh`: the step, the pay against his
/// own, who calls the plays, your tie, uprooting, his family). His bar is
/// the middle of the hiring talks' one, so asking again tomorrow gets the
/// same answer. Err: his no, with what weighs most against it.
pub(crate) fn answer(w: &World, h: usize, c: usize, r: Role) -> Result<(), String> {
    use super::folk::hiring;
    let t = hiring::Terms { salary: set_pay(w, h, c, r), years: 1, ..Default::default() };
    let k = hiring::weigh(w, c, r, &t, hiring::pay_now(w, c));
    if k.score > SAYS_YES { Ok(()) } else { Err(format!("{} said no: {}.", w.coaches[c].name, k.against())) }
}

/// Whether coach `c` can and would take job `r` on your high school staff:
/// the school first, then the man. The one rule for every way you hire him.
pub(crate) fn judge(w: &World, c: usize, r: Role) -> Result<(), String> {
    let h = w.seat_school().ok_or("Only a high school head coach hires this staff.")?;
    if !openings(w, h).contains(&r) {
        return Err("That job isn't open on your staff: let someone go first.".into());
    }
    match barred(w, h, c).or_else(|| not_this_job(w, h, c, r)) {
        Some(no) => Err(no),
        None => answer(w, h, c, r),
    }
}

/// Why the state won't let him walk on for job `r` when it would for
/// another one that is open.
fn not_this_job(w: &World, h: usize, c: usize, r: Role) -> Option<String> {
    walk_on(w, h, c).then(|| walk_on_barred(w, h, &[r])).flatten()
}

fn subject_of(w: &World, key: u64) -> String {
    let u = key_uniform(w.options.seed as u64 ^ 0x5B1EC7, key);
    super::seat::SUBJECTS[(u * super::seat::SUBJECTS.len() as f64) as usize % super::seat::SUBJECTS.len()].to_string()
}

/// The school's coordinators you inherit on your first day: its own
/// coaches of the world, held over.
pub(crate) fn held_over(w: &World, h: usize) -> Vec<HsAssistant> {
    let s = &w.high_schools[h];
    let mut v = Vec::new();
    for (c, r) in [(s.oc, Role::OffensiveCoordinator), (s.dc, Role::DefensiveCoordinator)] {
        if let Some(c) = c {
            let since = w.coaches[c].job.map_or(w.year, |j| j.first_season());
            let slot = v.len() as u32;
            v.push(linked(w, h, c, r, since, slot));
        }
    }
    v
}

/// The world hired coach `c` (`staff::hire`): an assistant at your school
/// joins your list, a man of yours hired elsewhere has already left it.
pub(crate) fn on_hired(w: &mut World, c: usize, e: Employer, r: Role) {
    let Employer::HighSchool(h) = e else { return };
    if r == Role::HeadCoach || w.seat_school() != Some(h) || super::front_office::market::is_you(w, c) {
        return;
    }
    let Some(k) = w.career.as_ref() else { return };
    if k.hs_staff.iter().any(|a| a.coach == Some(c)) {
        return;
    }
    let slot = next_slot(&k.hs_staff);
    let a = HsAssistant { hired: true, ..linked(w, h, c, r, w.year, slot) };
    if let Some(k) = w.career.as_mut() {
        k.hs_staff.push(a);
    }
}

/// You leave the school (`market::hired`, `left`), your list with you. Its
/// coordinators keep the school's seats; a room's coach the world keeps has
/// no seat there without you (an AI school's position coaches are drawn), so
/// his job ends and he is on the market.
pub(crate) fn you_left(w: &mut World) {
    let rooms: Vec<(usize, u8, f64)> = w
        .career
        .iter()
        .flat_map(|k| &k.hs_staff)
        .filter(|a| a.coordinator.is_none())
        .filter_map(|a| a.coach.map(|c| (c, a.group, a.teaching)))
        .collect();
    for (c, g, teaching) in rooms {
        w.coaches[c].set_teaching(Group::ALL[g as usize % Group::ALL.len()], teaching);
        super::staff::leave(w, c, "let go by the new head coach");
    }
}

/// Coach `c` left his job at `e` (`staff::leave`): when he was on your
/// staff, he leaves your list today and your desk hears why.
pub(crate) fn on_left(w: &mut World, c: usize, e: Employer, why: &str) {
    let Employer::HighSchool(h) = e else { return };
    if w.seat_school() != Some(h) {
        return;
    }
    let Some(i) = w.career.as_ref().and_then(|k| k.hs_staff.iter().position(|a| a.coach == Some(c))) else { return };
    let Some(a) = unlink(w, i) else { return };
    // Letting him go yourself says its own words.
    if why.starts_with("let go") || why.starts_with("fired") {
        return;
    }
    let what = match why {
        "retired" | "retired for his health" | "walked away on top" => "is retiring from coaching".to_string(),
        "left for another job" => "is leaving your staff for another coaching job".to_string(),
        "stepped away" => "is stepping away from coaching".to_string(),
        w => format!("is leaving your staff ({w})"),
    };
    left_memo(w, &[(a, what)]);
}

/// Your coach of the world `i` off your list: his teaching for you is his, and
/// what he did on your staff goes with him.
fn unlink(w: &mut World, i: usize) -> Option<HsAssistant> {
    let a = w.career.as_mut()?.hs_staff.remove(i);
    let c = a.coach?;
    let g = a.group as usize % Group::ALL.len();
    w.coaches[c].set_teaching(Group::ALL[g], a.teaching);
    super::infractions::now_coach(w, a.key(), c);
    Some(a)
}

/// Your coach of the world `i` leaves his job here for one you or the move's own
/// letter tells of: off your list first, so his leaving posts nothing.
pub(crate) fn release(w: &mut World, i: usize, why: &'static str) -> Option<usize> {
    let c = w.career.as_ref()?.hs_staff.get(i)?.coach?;
    unlink(w, i)?;
    super::staff::leave(w, c, why);
    Some(c)
}

fn job_words(a: &HsAssistant) -> String {
    match a.coordinator {
        Some(true) => "offensive coordinator".into(),
        Some(false) => "defensive coordinator".into(),
        None => Group::ALL[a.group as usize % Group::ALL.len()].coach_title().to_lowercase(),
    }
}

fn left_memo(w: &mut World, gone: &[(HsAssistant, String)]) {
    if gone.is_empty() {
        return;
    }
    let mut body: Vec<String> =
        gone.iter().map(|(a, what)| format!("{}, your {}, {what}.", a.name, job_words(a))).collect();
    body.push(
        "Each one's stipend is open again. Recommend a man to the principal from Your staff, Hiring; an outside teacher needs an opening in his subject."
            .into(),
    );
    let subject = if gone.len() == 1 {
        format!("{} is leaving the staff", gone[0].0.name)
    } else {
        format!("{} coaches are leaving the staff", gone.len())
    };
    super::legacy::memo(w, "hs-staff", subject, body);
}

/// The spring's moves on your staff (`staff::hs_staff_year`, after the high
/// school carousel): position coaches past 60 retire as any coach does
/// (`staff::carousel`), and anyone may step away at the AI schools' rate
/// (family, his classroom, a move). Keyed draws, so the world's stream
/// doesn't move.
pub(crate) fn year(w: &mut World) {
    if w.seat_school().is_none() {
        return;
    }
    let Some(k) = w.career.as_ref() else { return };
    let (seed, year, today) = (w.options.seed as u64, w.year, w.today);
    let mut leaving: Vec<(u64, Option<usize>, &'static str)> = Vec::new();
    for a in &k.hs_staff {
        let key = a.key() ^ (year as u64) << 48;
        let age = a.age_on(today) as f64;
        let u = key_uniform(seed ^ 0x045A_57E9, key);
        let step = key_uniform(seed ^ 0x0045_C00D, key ^ 0x51E9);
        match a.coach {
            // The world retires a coordinator; stepping away is the AI
            // schools' roll, which skips your school.
            Some(c) => {
                if step < STEP_AWAY {
                    leaving.push((a.key(), Some(c), "stepped away"));
                }
            }
            None => {
                if age >= 60.0 && u < (0.04 + 0.03 * (age - 60.0)).min(1.0) {
                    leaving.push((a.key(), None, "is retiring from coaching"));
                } else if step < STEP_AWAY {
                    leaving.push((a.key(), None, "is stepping away to his classroom and his family"));
                }
            }
        }
    }
    let mut gone = Vec::new();
    for (key, c, why) in leaving {
        match c {
            Some(c) => {
                super::staff::leave(w, c, "stepped away");
                super::staff::teachers::after(w, c, "stepped away");
            }
            None => {
                if let Some(k) = w.career.as_mut()
                    && let Some(i) = k.hs_staff.iter().position(|a| a.key() == key)
                {
                    gone.push((k.hs_staff.remove(i), why.to_string()));
                }
            }
        }
    }
    left_memo(w, &gone);
}

/// When school `s` needs a coordinator (`staff::hs_staff_year`): one of
/// your men it hires, by index on your list. A school in your state calls,
/// less the farther it is, down to none past a drive (`moves::uprooted`: a
/// teacher doesn't move his house for a stipend),
/// your best man on that side whose teaching beats what it would find
/// (`4 + 12 x resources`, the AI schools' staff), after two years with you;
/// your coordinator only when it is the bigger job.
pub(crate) fn wanted(w: &World, s: usize, offense: bool) -> Option<usize> {
    let h = w.seat_school()?;
    let k = w.career.as_ref()?;
    let (them, mine) = (&w.high_schools[s], &w.high_schools[h]);
    if s == h || them.state != mine.state {
        return None;
    }
    let bar = 4.0 + 12.0 * them.resources;
    let ruled = |a: &HsAssistant| w.infractions.held.staff.iter().any(|x| x.who == a.key());
    let side = |a: &HsAssistant| {
        let g = Group::ALL[a.group as usize % Group::ALL.len()];
        g != Group::Specialists && g.offense() == offense
    };
    let (i, a) = k
        .hs_staff
        .iter()
        .enumerate()
        .filter(|(_, a)| a.coordinator.is_none_or(|o| o == offense) && side(a))
        .filter(|(_, a)| w.year - a.since >= 2 && a.age_on(w.today) <= 58 && a.teaching > bar && !ruled(a))
        .max_by(|x, y| x.1.teaching.same_cmp(&y.1.teaching).then(y.0.cmp(&x.0)))?;
    let chance = if a.coordinator.is_some() {
        if them.prestige < mine.prestige + 0.1 {
            return None;
        }
        HIRED_AWAY_COORD
    } else {
        HIRED_AWAY
    };
    let chance = chance * (1.0 - moves::uprooted(moves::school_miles(w, h, s)));
    let u = key_uniform(w.options.seed as u64 ^ 0x41_7EA7, a.key() ^ (s as u64) << 32 ^ (w.year as u64) << 52);
    (u < chance).then_some(i)
}

/// Your man `i` taken by school `s` as its coordinator: a coach of the
/// world from today, with you as his mentor.
pub(crate) fn hired_away(w: &mut World, i: usize, s: usize, offense: bool) {
    let Some(a) = w.career.as_ref().and_then(|k| k.hs_staff.get(i)).cloned() else { return };
    let c = match a.coach {
        Some(_) => release(w, i, "left for another job"),
        None => to_world(w, i),
    };
    let Some(c) = c else { return };
    let role = if offense { Role::OffensiveCoordinator } else { Role::DefensiveCoordinator };
    super::staff::hire(w, c, Employer::HighSchool(s), role);
    let school = w.school_name(s).to_string();
    let side = if offense { "offensive" } else { "defensive" };
    left_memo(w, &[(a, format!("is leaving to be {school}'s {side} coordinator"))]);
}

/// Your drawn man `i` becomes a coach of the world: his name, birthday,
/// roots and teaching for you, the room he coaches as where he came up,
/// you as his mentor. He leaves your list; what he did on your staff goes
/// with him.
pub(crate) fn to_world(w: &mut World, i: usize) -> Option<usize> {
    let a = w.career.as_ref()?.hs_staff.get(i).cloned()?;
    if a.coach.is_some() {
        return a.coach;
    }
    let me = w.career.as_ref().map(|k| k.coach);
    let (school, year) = (w.seat_school(), w.year);
    let state = school.map_or(0, |h| w.high_schools[h].state);
    let c = super::staff::new_hs_coach(w, state, a.age_on(w.today));
    w.names_changed += 1;
    let co = &mut w.coaches[c];
    co.name = a.name.clone();
    co.born = a.born;
    if let Some(e) = a.ethnicity {
        co.ethnicity = e;
    }
    co.mentor = me;
    let g = a.group as usize % Group::ALL.len();
    co.came_up = Group::ALL[g];
    co.set_teaching(Group::ALL[g], a.teaching);
    // The games he led for you are on his record.
    if a.led != (0, 0)
        && let Some(h) = school
    {
        co.history.push(Stint {
            employer: Employer::HighSchool(h),
            role: Role::PositionCoach(Group::ALL[g]),
            from: a.since,
            to: year,
            wins: a.led.0,
            losses: a.led.1,
            titles: 0,
            ended: "left for another job",
        });
    }
    if let Some(k) = w.career.as_mut() {
        k.hs_staff.remove(i);
    }
    super::infractions::now_coach(w, a.key(), c);
    super::folk::persona::assistant::now_coach(w, super::folk::persona::assistant::them(&a), c);
    Some(c)
}

/// You sat out a game with no coordinator on your staff: the teacher who
/// has coached there longest led it, and it goes on his record.
pub(crate) fn led(w: &mut World, wins: u32, losses: u32) {
    let Some(who) = longest(w).map(|a| a.key()) else { return };
    let staff = w.career.iter_mut().flat_map(|k| &mut k.hs_staff);
    if let Some(a) = staff.filter(|a| a.coach.is_none()).find(|a| a.key() == who) {
        a.led.0 += wins;
        a.led.1 += losses;
    }
}

/// The teacher who has coached at your school longest: he has your games
/// when no coordinator is there to take them.
pub(crate) fn longest(w: &World) -> Option<&HsAssistant> {
    let staff = &w.career.as_ref()?.hs_staff;
    staff.iter().filter(|a| a.coach.is_none()).min_by_key(|a| (a.since, a.slot))
}

/// The stipends your school pays: its staff's size (`hs_staff::staff_size`),
/// and one more where your principal found the money for it, in your deal or
/// since (`folk::boss::more_staff_money`).
pub fn stipends(w: &World, h: usize) -> usize {
    let mine = super::folk::Team::run(w) == Some(super::folk::Team::High(h));
    let more = mine && w.folk.staff.pool_bonus > 0.0;
    super::hs_staff::staff_size(&w.high_schools[h]) + usize::from(more)
}

/// The open jobs on your high school staff: a coordinator's seat the
/// school has empty, then the rooms a staff of its size fills in order
/// (`hs_staff::ROOMS`) that nobody on your list coaches, while a stipend
/// is free.
pub fn openings(w: &World, h: usize) -> Vec<Role> {
    let Some(k) = w.career.as_ref() else { return Vec::new() };
    let s = &w.high_schools[h];
    let mut v = Vec::new();
    if s.oc.is_none() {
        v.push(Role::OffensiveCoordinator);
    }
    if s.dc.is_none() {
        v.push(Role::DefensiveCoordinator);
    }
    let n = stipends(w, h);
    let free = n.saturating_sub(k.hs_staff.len());
    let mut have: Vec<u8> = k.hs_staff.iter().filter(|a| a.coordinator.is_none()).map(|a| a.group).collect();
    let mut rooms = Vec::new();
    for &g in &super::hs_staff::ROOMS[..n.saturating_sub(2).min(super::hs_staff::ROOMS.len())] {
        match have.iter().position(|&x| x == g) {
            Some(i) => {
                have.swap_remove(i);
            }
            None => {
                let r = Role::PositionCoach(Group::ALL[g as usize]);
                if !rooms.contains(&r) {
                    rooms.push(r);
                }
            }
        }
    }
    // A coordinator's seat takes a stipend too.
    let room = free.saturating_sub(v.len());
    v.extend(rooms.into_iter().take(room));
    if free == 0 {
        v.clear();
    }
    v
}

/// Who could take a job on your staff.
#[derive(Clone, Debug, PartialEq)]
pub enum Who {
    /// One of your position coaches, moving up to coordinator (his slot).
    Own(u32),
    /// A coach of the world out of work.
    Coach(usize),
    /// A teacher or walk-on who applied: the k-th drawn this year for the job.
    Drawn(u32),
}

/// A man who could take the job, and whether the principal can hire him.
#[derive(Clone, Debug)]
pub struct Applicant {
    pub who: Who,
    pub name: String,
    pub age: u32,
    /// Where he is now, in words.
    pub now: String,
    /// What he teaches, or None for a walk-on coach.
    pub subject: Option<String>,
    /// Hidden teaching, 1-20; the screen shows only your read.
    pub teaching: f64,
    /// None when the principal can hire him; else why not.
    pub blocked: Option<String>,
    pub stipend: u32,
}

fn role_key(r: Role) -> u64 {
    match r {
        Role::OffensiveCoordinator => 1,
        Role::DefensiveCoordinator => 2,
        Role::PositionCoach(g) => 3 + g as u64,
        Role::HeadCoach => 0,
    }
}

/// The subjects the school is hiring teachers in this year, before what
/// your hires used: one or two at a small school, up to five at a big one
/// (proposed, not confirmed: a 2,000-student school replaces about a
/// tenth of its 120 teachers a year, and few of those openings are ones a
/// coach teaches).
pub fn subject_openings(w: &World, h: usize) -> Vec<String> {
    let s = &w.high_schools[h];
    let seed = w.options.seed as u64 ^ 0x0E9E_4145;
    let key = (h as u64) << 20 ^ w.year as u64;
    let n = (OPENINGS_BASE + s.enrollment as f64 / 700.0 + key_uniform(seed, key)).floor().clamp(1.0, 5.0) as usize;
    let mut v: Vec<String> = Vec::new();
    for i in 0..n * 2 {
        if v.len() >= n {
            break;
        }
        let sub = subject_of(w, key ^ 0x0E9E ^ (i as u64) << 8);
        if !v.contains(&sub) {
            v.push(sub);
        }
    }
    let used = w.career.as_ref().map_or(&[][..], |k| &k.hs_subjects_filled[..]);
    for (y, sub) in used {
        if *y == w.year
            && let Some(i) = v.iter().position(|x| x == sub)
        {
            v.remove(i);
        }
    }
    v
}

/// Whether the principal can hire a man who teaches `subject`, coming from
/// outside the school, or `inside` it already.
fn principal(open: &[String], subject: Option<&str>, inside: bool) -> Option<String> {
    match subject {
        None => None,
        Some(_) if inside => None,
        Some(sub) if open.iter().any(|x| x == sub) => None,
        Some(sub) => Some(format!("No teaching opening in {sub} this year: the principal can't bring him in.")),
    }
}

const DRAWN: u32 = 4;

/// The k-th teacher or walk-on drawn for a job this year (keyed: the same
/// men all year). One in four already teaches in the building.
fn drawn(w: &World, h: usize, r: Role, k: u32) -> (HsAssistant, bool) {
    let s = &w.high_schools[h];
    let seed = w.options.seed as u64 ^ 0xA991_1CA7;
    let key = (h as u64) << 24 ^ role_key(r) << 16 ^ (k as u64) << 4 ^ (w.year as u64) << 40;
    let mut rng = crate::rng::Rng::new((seed ^ key) as u32 ^ (key >> 32) as u32);
    let age = 23 + (rng.next() * 36.0) as u32;
    let pool = super::ethnicity::CoachPool::HighSchool(s.state);
    let eth = super::ethnicity::coach_ethnicity(pool, w.year, age, &mut rng);
    let name = super::names::person_name(eth, w.year - age as i32, &mut rng);
    let inside = rng.next() < 0.25;
    // A walk-on applies where the state could ever let the school have him.
    let teaches = inside || rng.next() > WALK_ONS || walk_ons(w, h) == HsWalkOns::No;
    let subject = teaches.then(|| subject_of(w, key ^ 0x5B));
    let coord = matches!(r, Role::OffensiveCoordinator | Role::DefensiveCoordinator);
    // Around what the school's money buys (the AI schools' staff), a
    // coordinator's applicant a point better; experience adds a little.
    let mean = 4.0 + 12.0 * s.resources + if coord { 1.0 } else { 0.0 } + 0.04 * (age as f64 - 35.0);
    let group = match r {
        Role::PositionCoach(g) => g as u8,
        Role::OffensiveCoordinator => [0u8, 1, 2, 3][(rng.next() * 4.0) as usize % 4],
        _ => [4u8, 5, 6][(rng.next() * 3.0) as usize % 3],
    };
    let a = HsAssistant {
        born: crate::calendar::born::birth_date(super::seat::assistant_born_key(&name, w.year), age, w.year),
        name,
        age,
        coordinator: None,
        group,
        subject,
        stipend: stipend(w, h, coord, key),
        teaching: crate::rng::clamp(mean + rng.normal(0.0, 2.5), 1.0, 20.0),
        since: w.year,
        ethnicity: Some(eth),
        coach: None,
        slot: no_slot(),
        hired: true,
        led: (0, 0),
    };
    (a, inside)
}

/// Coaches of the world out of work who apply for your coordinator's job
/// and would take it (`answer`) (the AI schools' pool,
/// `staff::hs_staff_year`): last at a high school or a small college in
/// your state; a public school's man holds a teaching certificate, so he
/// has coached at a high school before. The ones who live a drive away
/// apply, and the ones on your tree wherever they live; a man who would
/// have to move his house seldom does (`APPLIES_FAR`).
fn free_coaches(w: &World, h: usize, offense: bool) -> Vec<usize> {
    use crate::world::data::Division;
    let s = &w.high_schools[h];
    let me = w.career.as_ref().map(|k| k.coach);
    let mut v: Vec<usize> = super::staff::live(w)
        .filter(|c| c.job.is_none() && c.junior_now().is_none() && !c.retired && c.age < 62 && Some(c.id) != me)
        .filter(|c| !super::staff::roads::sitting_out(w, c.id))
        .filter(|c| c.came_up.offense() == offense)
        .filter(|c| {
            c.history.last().is_some_and(|l| {
                let here = match l.employer {
                    Employer::HighSchool(x) => w.high_schools[x].state == s.state,
                    Employer::College(p) => {
                        !matches!(w.programs[p].division, Division::FBS | Division::FCS)
                            && w.programs[p].state == s.state
                    }
                    _ => false,
                };
                here && (s.private || c.history.iter().any(|x| matches!(x.employer, Employer::HighSchool(_))))
            })
        })
        .map(|c| c.id)
        .collect();
    let r = if offense { Role::OffensiveCoordinator } else { Role::DefensiveCoordinator };
    let salt = w.options.seed as u64 ^ 0xFA4_A991;
    let applies = |c: usize| {
        let yours = w.coaches[c].mentor.is_some() && w.coaches[c].mentor == me;
        yours
            || !moves::moves_house(w, c, Employer::HighSchool(h))
            || key_uniform(salt, (c as u64) << 24 ^ (h as u64) << 4 ^ (w.year as u64) << 48) < APPLIES_FAR
    };
    v.retain(|&c| applies(c) && answer(w, h, c, r).is_ok());
    v.sort_by(|&a, &b| super::staff::hs_standing(w, b).same_cmp(&super::staff::hs_standing(w, a)).then(a.cmp(&b)));
    v.truncate(6);
    v
}

/// Who could take job `r` on your staff, best first by what's on paper:
/// your own men moving up to a coordinator's seat, coaches out of work for
/// it, and the teachers and walk-ons who applied.
pub fn applicants(w: &World, r: Role) -> Vec<Applicant> {
    let Some(h) = w.seat_school() else { return Vec::new() };
    let Some(k) = w.career.as_ref() else { return Vec::new() };
    let open = subject_openings(w, h);
    let mut v = Vec::new();
    let side = match r {
        Role::OffensiveCoordinator => Some(true),
        Role::DefensiveCoordinator => Some(false),
        _ => None,
    };
    if let Some(off) = side {
        for a in k.hs_staff.iter().filter(|a| a.coordinator.is_none()) {
            let g = Group::ALL[a.group as usize % Group::ALL.len()];
            if g == Group::Specialists || g.offense() != off {
                continue;
            }
            v.push(Applicant {
                who: Who::Own(a.slot),
                name: a.name.clone(),
                age: a.age_on(w.today),
                now: format!("Your {}", job_words(a)),
                subject: a.subject.clone(),
                teaching: a.teaching,
                blocked: None,
                stipend: stipend(w, h, true, a.key()),
            });
        }
        v.extend(free_coaches(w, h, off).into_iter().map(|c| coach_up(w, h, c, r)));
    }
    for i in 0..DRAWN {
        let (a, inside) = drawn(w, h, r, i);
        let now = match (&a.subject, inside) {
            (Some(s), true) => format!("Teaches {s} here"),
            (Some(s), false) => format!("A {s} teacher from another school"),
            (None, _) => "A walk-on coach: he doesn't teach".to_string(),
        };
        v.push(Applicant {
            who: Who::Drawn(i),
            name: a.name.clone(),
            age: a.age,
            now,
            blocked: match a.subject {
                None => walk_on_barred(w, h, &[r]),
                Some(_) => principal(&open, a.subject.as_deref(), inside),
            },
            subject: a.subject.clone(),
            teaching: a.teaching,
            stipend: a.stipend,
        });
    }
    v
}

/// Coach `c` of the world up for job `r` on your staff, whether he applied
/// or you called him.
fn coach_up(w: &World, h: usize, c: usize, r: Role) -> Applicant {
    let co = &w.coaches[c];
    let now = match (co.job, co.history.last()) {
        (None, Some(l)) if co.junior_now().is_none() => {
            format!("Out of work, last at {}", super::front_office::market::employer_name(w, l.employer))
        }
        _ => super::folk::staffing::now_words(w, c),
    };
    Applicant {
        who: Who::Coach(c),
        name: co.name.clone(),
        age: co.age_on(w.today),
        now,
        blocked: barred(w, h, c).or_else(|| not_this_job(w, h, c, r)),
        subject: teaches(w, h, c),
        teaching: co.teaching(Group::ALL[group_for(w, c, r) as usize]),
        stipend: stipend(w, h, is_coordinator(r), c as u64),
    }
}

/// One man up for job `r`: any coach of the world, or an applicant.
pub fn up_for(w: &World, r: Role, who: &Who) -> Option<Applicant> {
    match who {
        Who::Coach(c) if *c < w.coaches.len() => Some(coach_up(w, w.seat_school()?, *c, r)),
        _ => applicants(w, r).into_iter().find(|a| a.who == *who),
    }
}

/// You recommend a man for job `r` and the principal hires him: a
/// coordinator is a coach of the world from today (`to_world`), a teacher
/// who takes a room goes on your list. An outside teacher takes the
/// school's opening in his subject. A coach of the world answers for
/// himself (`answer`), whoever called whom.
pub fn hire(w: &mut World, r: Role, who: Who) -> Result<String, String> {
    let h = w.seat_school().ok_or("Only a high school head coach hires this staff.")?;
    if w.career.as_ref().is_none_or(|k| k.role.is_some()) {
        return Err("Only the head coach recommends his staff.".into());
    }
    if !openings(w, h).contains(&r) {
        return Err("That job isn't open on your staff: let someone go first.".into());
    }
    let pick = up_for(w, r, &who).ok_or("He isn't up for this job.")?;
    if let Some(no) = &pick.blocked {
        return Err(no.clone());
    }
    if let Who::Coach(c) = who {
        answer(w, h, c, r)?;
    }
    let side = match r {
        Role::OffensiveCoordinator => Some(true),
        Role::DefensiveCoordinator => Some(false),
        _ => None,
    };
    let school = w.school_name(h).to_string();
    let text = match (who, side) {
        (Who::Own(slot), Some(_)) => {
            let i = w
                .career
                .as_ref()
                .and_then(|k| k.hs_staff.iter().position(|a| a.slot == slot))
                .ok_or("He isn't on your staff.")?;
            let a = w.career.as_ref().unwrap().hs_staff[i].clone();
            let c = match a.coach {
                Some(_) => release(w, i, "promoted"),
                None => to_world(w, i),
            }
            .ok_or("He isn't on your staff.")?;
            push_linked(w, h, c, r, a.since, a.slot, a.subject.clone(), a.stipend.max(pick.stipend));
            super::staff::hire(w, c, Employer::HighSchool(h), r);
            format!("{} moves up to {}. His room is open on your staff.", a.name, r.name())
        }
        (Who::Coach(c), _) => {
            use super::folk::{coach_key, network};
            if w.coaches[c].job.is_some() {
                super::staff::leave(w, c, "left for another job");
            }
            let slot = w.career.as_ref().map_or(0, |k| next_slot(&k.hs_staff));
            push_linked(w, h, c, r, w.year, slot, pick.subject.clone(), pick.stipend);
            super::staff::hire(w, c, Employer::HighSchool(h), r);
            // He came because you asked, as a hire at any level does
            // (`hiring::hire_now`).
            let warm = network::warmth(w, c);
            w.folk.mine.set_trust(coach_key(c), 0.6 + 0.2 * warm);
            network::touch(w, c, 0.15);
            match &pick.subject {
                Some(sub) => {
                    fill_subject(w, sub);
                    format!("The principal hires {} to teach {sub} and coach as your {}.", pick.name, r.name())
                }
                None if w.high_schools[h].private => {
                    format!("The school hires {} as your {}.", pick.name, r.name())
                }
                None => format!("{} joins as a walk-on coach as your {}.", pick.name, r.name()),
            }
        }
        (Who::Drawn(k), _) => {
            let (mut a, inside) = drawn(w, h, r, k);
            if !inside && let Some(sub) = a.subject.clone() {
                fill_subject(w, &sub);
            }
            let slot = w.career.as_ref().map_or(0, |k| next_slot(&k.hs_staff));
            a.slot = slot;
            let words = match (&a.subject, inside) {
                (Some(s), true) => format!("{} keeps teaching {s} here and coaches", a.name),
                (Some(s), false) => format!("The principal hires {} to teach {s} at {school} and coach", a.name),
                (None, _) => format!("{} joins as a walk-on coach", a.name),
            };
            match side {
                Some(_) => {
                    let (since, sub, pay) = (a.since, a.subject.clone(), a.stipend);
                    a.coordinator = None;
                    if let Some(kk) = w.career.as_mut() {
                        kk.hs_staff.push(a);
                    }
                    let i = w.career.as_ref().map_or(0, |kk| kk.hs_staff.len() - 1);
                    let c = to_world(w, i).ok_or("He couldn't be hired.")?;
                    push_linked(w, h, c, r, since, slot, sub, pay);
                    super::staff::hire(w, c, Employer::HighSchool(h), r);
                }
                None => {
                    if let Some(kk) = w.career.as_mut() {
                        kk.hs_staff.push(a);
                    }
                }
            }
            format!("{words} as your {}.", r.name())
        }
        _ => return Err("He isn't up for this job.".into()),
    };
    super::folk::post_mine(w, w.today, crate::calendar::Loudness::Small, false, "people: staff", &text);
    Ok(text)
}

#[allow(clippy::too_many_arguments)]
fn push_linked(
    w: &mut World,
    h: usize,
    c: usize,
    r: Role,
    since: i32,
    slot: u32,
    subject: Option<String>,
    stipend: u32,
) {
    let mut a = linked(w, h, c, r, since, slot);
    a.subject = subject;
    a.stipend = stipend;
    a.hired = true;
    if let Some(k) = w.career.as_mut() {
        k.hs_staff.push(a);
    }
}

fn fill_subject(w: &mut World, sub: &str) {
    let year = w.year;
    if let Some(k) = w.career.as_mut() {
        k.hs_subjects_filled.retain(|x| x.0 >= year);
        k.hs_subjects_filled.push((year, sub.to_string()));
    }
}

/// You let your man in `slot` go: his stipend ends, his classroom doesn't.
/// A coordinator is a coach of the world out of work from today.
pub fn let_go(w: &mut World, slot: u32) -> Result<String, String> {
    if w.seat_school().is_none() || w.career.as_ref().is_none_or(|k| k.role.is_some()) {
        return Err("Only the head coach lets his staff go.".into());
    }
    let k = w.career.as_ref().ok_or("You have no career.")?;
    let i = k.hs_staff.iter().position(|a| a.slot == slot).ok_or("He isn't on your staff.")?;
    let a = k.hs_staff[i].clone();
    match a.coach {
        Some(_) => {
            release(w, i, "let go by the head coach");
        }
        None => {
            if let Some(k) = w.career.as_mut() {
                k.hs_staff.remove(i);
            }
        }
    }
    let text = match &a.subject {
        Some(s) => format!("{} is off your staff. He keeps teaching {s}; his stipend is open.", a.name),
        None => format!("{} is off your staff; his stipend is open.", a.name),
    };
    super::folk::post_mine(w, w.today, crate::calendar::Loudness::Small, false, "people: staff", &text);
    Ok(text)
}

/// After a file loads: every man gets his slot, and a save from before this
/// lane, whose coordinators were drawn names beside the school's own
/// coaches of the world, keeps the men it shows you: each becomes a coach
/// of the world in his seat, and the man the world held there is out of
/// work.
pub(crate) fn after_load(w: &mut World) {
    let Some(k) = w.career.as_mut() else { return };
    let first = k.hs_staff.iter().map(|a| a.slot).filter(|&s| s != u32::MAX).map(|s| s + 1).max().unwrap_or(0);
    for (next, a) in (first..).zip(k.hs_staff.iter_mut().filter(|a| a.slot == u32::MAX)) {
        a.slot = next;
    }
    let Some(h) = w.seat_school() else { return };
    if w.career.as_ref().is_some_and(|k| k.role.is_some()) {
        return;
    }
    while let Some((i, a)) = w
        .career
        .as_ref()
        .and_then(|k| k.hs_staff.iter().enumerate().find(|(_, a)| a.coordinator.is_some() && a.coach.is_none()))
        .map(|(i, a)| (i, a.clone()))
    {
        let off = a.coordinator == Some(true);
        let role = if off { Role::OffensiveCoordinator } else { Role::DefensiveCoordinator };
        let held = if off { w.high_schools[h].oc } else { w.high_schools[h].dc };
        if let Some(old) = held {
            super::staff::leave(w, old, "let go by the new head coach");
        }
        let Some(c) = to_world(w, i) else { break };
        let mut b = linked(w, h, c, role, a.since, a.slot);
        b.subject = a.subject;
        b.stipend = a.stipend;
        b.teaching = a.teaching;
        b.group = a.group;
        b.hired = a.hired;
        if let Some(k) = w.career.as_mut() {
            k.hs_staff.insert(i.min(k.hs_staff.len()), b);
        }
        super::staff::hire(w, c, Employer::HighSchool(h), role);
    }
}

/// Your staff list's men a talk or screen can name: index by slot.
pub fn by_slot(w: &World, slot: u32) -> Option<&HsAssistant> {
    w.career.as_ref()?.hs_staff.iter().find(|a| a.slot == slot)
}

/// The high school you coach, if you do.
pub fn your_school(w: &World) -> Option<usize> {
    w.seat_school()
}
