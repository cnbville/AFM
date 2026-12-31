//! The signee's last term (2026-12-24, thread "Fix small-college grades and
//! eligibility"): a signature isn't an enrollment. A senior signs in
//! December or February with 13 of his 16 core courses behind him, and the
//! NCAA's Eligibility Center certifies him on the final transcript in June.
//! Before, his standing was read once, the day he signed, so no signee ever
//! failed to qualify.
//!
//! Now each signee's last three core courses get their grades, drawn as a
//! college term's are (`grades::draw`) around his academic level, a little
//! under it (the senior slump) and less for the class he skipped that
//! spring (`classes::school`), and he is certified on all 16:
//!
//! - **A core course he failed** the staffs that wanted him
//!   (`recruiting::pursued`) have him make up before he graduates, a night
//!   or an online class passed for a D. One still missing he can make up in
//!   the summer; a second leaves him short of 16, a non-qualifier in
//!   Division I. Division II counts every core course finished before he
//!   enrolls.
//! - **The summer course** (Bylaw 14.3.1.3: one core course within a year of
//!   an on-time graduation) counts toward the 16 or toward the average: a
//!   man with all 16 who is a course under a line takes one more, and it
//!   stands in for his lowest mark. He really takes it (`hold`,
//!   `classes::summers`): he stays home for the three weeks of his state's
//!   summer school, goes or doesn't, and enrolls the Monday after. Before,
//!   it was always taken, on paper, the day he arrived.
//! - **Credit he lost for missing class** (`classes::school::credit`) leaves
//!   him a core course short for every two semesters he hasn't won back, and
//!   without his diploma. The staffs that want him have him win it back as
//!   they do a class he fails; one course he can still take in the summer. With
//!   more he can't enroll anywhere but at a junior college.
//! - **His core GPA** may now sit across a line: an academic redshirt who
//!   finishes strong plays as a freshman, a qualifier who slips sits his
//!   first year, and one under the floor can't enroll.
//! - **A non-qualifier** goes to a junior college, to prep school if his
//!   family can pay, or gives up football, and his place on the roster
//!   stays open.
//!
//! The NAIA certifies him on his high school GPA alone. Division III and
//! the junior colleges have nobody to certify him. Early enrollees finished
//! their courses in December. Sizes proposed, not confirmed.

use super::classes::school::credit;
use super::classes::{self, summers};
use super::data::Division;
use super::grades::{self, HOURS};
use super::recruiting::{self, Eligibility, eligibility_gpa, ncaa_tier};
use super::season::key_uniform;
use super::{Person, Stage, World};
use crate::calendar::{Event, Kind, Level, Loudness, date_text};
use crate::rng::Rng;

/// The core courses the NCAA certifies, and those still to finish when he
/// signs: the last term of his senior year.
const CORE: f64 = 16.0;
const LEFT: u8 = 3;
/// How far a senior's last term falls under his level.
const SLUMP: f64 = 0.15;
/// What a class made up before he graduates is worth: a D.
const MADE_UP: f64 = 1.0;
/// The most one more course lifts a core GPA: a D he takes again for a B.
const ONE_MORE: f64 = 0.15;
/// A non-qualifier goes on playing somewhere with half a chance and the
/// rest by his love of the game (over 20).
const PLAYS_ON: f64 = 0.5;
/// The chance a non-qualifier who plays on takes a prep school year, from
/// no family money to the most.
const PREP: (f64, f64) = (0.05, 0.25);

/// What the Eligibility Center found on his final transcript.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Final {
    pub tier: Eligibility,
    /// His core GPA over the courses he passed.
    pub core: f64,
    /// Core courses he never made up.
    pub missing: u8,
    /// Those of them he lost credit for by missing class.
    pub owed: u8,
}

/// His transcript the day he graduates, before any summer course.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Before {
    core: f64,
    /// His lowest mark of the last term's.
    low: f64,
    missing: u8,
    /// Those of them he lost credit for by missing class.
    owed: u8,
}

/// His final transcript at a division, `class` his class's year and `owed`
/// the courses he lost credit for and hasn't won back, with the summer
/// course he needs taken and never missed. The draws are keyed on him, so
/// his own stream does not move.
#[cfg(test)]
pub(crate) fn certify(p: &Person, d: Division, pursued: f64, owed: u8, class: i32, seed: u64) -> Final {
    let b = before(p, d, pursued, owed, class, seed);
    let course = |k: u8| {
        let went = super::classes::Class::NONE;
        let seed = seed ^ 0x5E4A ^ u64::from(k) << 40;
        let g = grades::draw(p, 0.3 + 0.7 * pursued, 1, grades::SUMMER_LIFT, seed, true, went);
        (g.passed > 0).then_some(g.gpa)
    };
    let marks: Vec<f64> = (0..needs(p, d, class, &b)).filter_map(course).collect();
    after(p, d, class, &b, &marks)
}

/// What he graduated with.
fn before(p: &Person, d: Division, pursued: f64, owed: u8, class: i32, seed: u64) -> Before {
    let level = p.bg.gpa;
    // The staffs behind him and his counselor walk him to class: the
    // held-out man's half chance of quitting on it (`grades::HELD_LOST`).
    let support = 0.3 + 0.7 * pursued;
    let work = recruiting::PURSUED_WORK * pursued;
    let mut rng = Rng::new((seed ^ p.player.id as u64 ^ 0x7E12) as u32);
    let last = grades::draw(p, support, LEFT, -SLUMP, seed, true, classes::last_semester(p));
    let failed = LEFT - last.passed / HOURS;
    // The classes the staffs have him make up before he graduates.
    let made_up = (0..failed).filter(|_| rng.chance(work)).count() as u8;
    // Credit he lost for missing class they have him win back the same way.
    let owed = (0..owed.min(CORE as u8 - LEFT)).filter(|_| !rng.chance(work)).count() as u8;
    let missing = failed - made_up + owed;
    let low = if made_up > 0 { MADE_UP } else { last.low };
    let points = level * (CORE - f64::from(LEFT + owed)) + last.gpa * LEFT as f64 + made_up as f64 * MADE_UP;
    let mut core = points / (CORE - missing as f64);
    // Close to a line, the staffs that want him get him over it with his
    // spring's work.
    if tier(p, d, class, core) != Eligibility::Qualifier {
        let line = recruiting::line_to_sign(p.cal.test_score, class);
        if let Some(up) = recruiting::term_of_work(core, line, work, &mut rng) {
            core = up;
        }
    }
    Before { core, low, missing, owed }
}

/// How a core GPA reads at a division.
fn tier(p: &Person, d: Division, class: i32, core: f64) -> Eligibility {
    ncaa_tier(d, eligibility_gpa(core, p.cal.test_score, class))
}

/// Whether a course he is short of keeps him out: the NAIA and Division III
/// count none, but a man needs his diploma.
fn counted(d: Division, b: &Before) -> bool {
    b.owed > 0 || !matches!(d, Division::NAIA | Division::D3)
}

/// The core courses worth taking after he graduates: the ones he is short
/// of, as many as his division counts, or one more where it can still lift
/// him over a line.
fn needs(p: &Person, d: Division, class: i32, b: &Before) -> u8 {
    let read = |g: f64| tier(p, d, class, g);
    let short = if counted(d, b) { b.missing } else { 0 };
    let may = if d == Division::D2 { 2 } else { 1 };
    match short {
        0 if read(b.core) == Eligibility::Qualifier || read(b.core + ONE_MORE) == read(b.core) => 0,
        0 => 1,
        n if n > may || read(b.core + ONE_MORE) == Eligibility::NonQualifier => 0,
        n => n,
    }
}

/// His certification with the marks of the courses he passed since: each
/// one fills the 16, or stands in for his lowest mark.
fn after(p: &Person, d: Division, class: i32, b: &Before, marks: &[f64]) -> Final {
    let (mut core, mut missing) = (b.core, b.missing);
    for &m in marks {
        if missing > 0 {
            let have = CORE - f64::from(missing);
            core = (core * have + m) / (have + 1.0);
            missing -= 1;
        } else {
            core += (m - b.low).max(0.0) / CORE;
        }
    }
    let short = missing > 0 && counted(d, b);
    let tier = if short { Eligibility::NonQualifier } else { tier(p, d, class, core) };
    Final { tier, core, missing, owed: b.owed }
}

/// The seed of a class's final transcripts.
fn seed_of(w: &World, p: &Person) -> u64 {
    w.options.seed as u64 ^ ((p.class_of as u64) << 32) ^ (0x4F1A << 20)
}

/// Reads a signee's transcript at his school: None for one nobody certifies.
/// His last semester is closed first (`credit::graduation`).
fn read(w: &mut World, i: usize) -> Option<(Division, Before)> {
    let p = &w.people[i];
    let s = p.cal.signed.filter(|_| p.stage == Stage::HighSchool)?;
    let d = w.programs[s.program].division;
    if s.early_enrollee || d == Division::JUCO {
        return None;
    }
    let owed = credit::graduation(w, i);
    if d == Division::D3 && owed == 0 {
        return None;
    }
    let p = &w.people[i];
    Some((d, before(p, d, recruiting::pursued(&w.programs, p), owed, p.class_of, seed_of(w, p))))
}

/// The signees who have just finished school and still need a core course to
/// enroll: each stays home for his state's summer school
/// (`classes::summers`) and is certified when it is over.
pub(crate) fn hold(w: &mut World, men: &[usize]) {
    let mut events = Vec::new();
    for &i in men {
        let p = &w.people[i];
        if summers::held(w, p).is_some() || !summers::in_time(w, p) {
            continue;
        }
        let Some((d, b)) = read(w, i) else { continue };
        let p = &w.people[i];
        let n = needs(p, d, p.class_of, &b);
        if n == 0 {
            continue;
        }
        summers::hold(w, i, b, n);
        let p = &w.people[i];
        let j = p.cal.signed.map_or(0, |s| s.program);
        if p.stars < 4 && !w.seat_program(j) {
            continue;
        }
        let short = match b.missing {
            _ if b.owed > 0 => "a course short of his diploma after the credit he lost for missing class".into(),
            0 => format!("with a {:.2} core GPA, short of the NCAA's line", b.core),
            1 => "a core course short of the NCAA's 16".into(),
            n => format!("{n} core courses short of the NCAA's 16"),
        };
        let (name, school) = (p.name.clone(), w.program_name(j).to_string());
        let day = summers::home_until(w, p).map_or(String::new(), |d| format!(" on {}", date_text(d)));
        let text = format!(
            "{name} ({}) finished high school {short}. He takes summer school at home first and joins {school}{day} if he passes.",
            p.player.position
        );
        let link = w.programs[j].real_name.clone();
        events.push(
            Event::new(w.today, Level::Recruiting, Kind::Academic, Loudness::Medium, text)
                .program(j)
                .person(p.player.id, &name)
                .school_link(j, &link),
        );
    }
    for e in events {
        w.calendar.post(e);
    }
}

/// The final transcripts are in, the day the signees report for summer
/// school: each one certified at his school (the men listed), before he
/// enrolls, with the course he took in summer school if he needed one. One
/// who can't enroll goes elsewhere here and holds no letter any more.
pub(crate) fn final_transcripts(w: &mut World, men: &[usize]) {
    let mut room = grades::juco_room(w, w.year);
    let mut events = Vec::new();
    let today = w.today;
    for &i in men {
        let p = &w.people[i];
        let Some(s) = p.cal.signed.filter(|_| p.stage == Stage::HighSchool) else { continue };
        let (d, seed) = (w.programs[s.program].division, seed_of(w, p));
        let (b, marks) = match summers::held(w, p) {
            Some(h) => (h.before, summers::marks(w, p)),
            None => match read(w, i) {
                Some((_, b)) => (b, Vec::new()),
                None => continue,
            },
        };
        let end = after(&w.people[i], d, w.people[i].class_of, &b, &marks);
        // His high school class is no college term's.
        w.people[i].cal.going = None;
        let p = &w.people[i];
        let was = if p.academic_redshirt { Eligibility::AcademicRedshirt } else { Eligibility::Qualifier };
        if end.tier == was {
            continue;
        }
        let school = w.program_name(s.program).to_string();
        let (id, name, pos, stars) = (p.player.id, p.name.clone(), p.player.position, p.stars);
        let age = p.row_age();
        let core = end.core;
        let told = stars >= 4 || w.seat_program(s.program);
        let link = w.programs[s.program].real_name.clone();
        let mut post = |text: String, loud: bool| {
            if told {
                let l = if loud { Loudness::Medium } else { Loudness::Small };
                events.push(
                    Event::new(today, Level::Recruiting, Kind::Academic, l, text)
                        .program(s.program)
                        .person(id, &name)
                        .school_link(s.program, &link),
                );
            }
        };
        match end.tier {
            Eligibility::Qualifier => {
                w.log.signees_qualified_late += 1;
                post(
                    format!("{name} ({pos}) finished with a {core:.2} core GPA: he can play for {school} this fall."),
                    false,
                );
                let p = &mut w.people[i];
                p.academic_redshirt = false;
                p.note(format!(
                    "Finished high school at {age} with a {core:.2} core GPA: a qualifier after all, free to play as a freshman."
                ));
            }
            Eligibility::AcademicRedshirt => {
                w.log.signees_academic_redshirt += 1;
                post(
                    format!(
                        "{name} ({pos}) finished with a {core:.2} core GPA: he can practice at {school} but not play this fall."
                    ),
                    true,
                );
                let p = &mut w.people[i];
                p.academic_redshirt = true;
                p.note(format!(
                    "Finished high school at {age} with a {core:.2} core GPA, under the line to play as a freshman: he enrolls at {school} as an academic redshirt."
                ));
            }
            Eligibility::NonQualifier => {
                w.log.signees_not_qualified += 1;
                let why = match end.missing {
                    n if n > 0 && end.owed > 0 => format!(
                        "no diploma, {} short after the credit he lost for missing class",
                        if n == 1 { "a course".to_string() } else { format!("{n} courses") }
                    ),
                    0 => format!("a {core:.2} core GPA, under the NCAA's line"),
                    1 => "a core course short of the NCAA's 16".to_string(),
                    n => format!("{n} core courses short of the NCAA's 16"),
                };
                let to = place(w, i, &room, seed);
                super::front_office::college::drop_deals(w, id);
                let to_name = to.college.map(|j| w.program_name(j).to_string());
                let next = match (&to_name, to.prep) {
                    (Some(n), _) => format!("enrolled at {n} (JUCO)"),
                    (None, true) => "went to prep school for a year".to_string(),
                    _ => "stopped playing".to_string(),
                };
                post(format!("{name} ({pos}) didn't qualify for {school}: {why}. He {next}."), true);
                let p = &mut w.people[i];
                p.cal.signed = None;
                p.cal.nil_deal = None;
                p.cal.nil_keep = None;
                p.cal.cases = Vec::new();
                p.cal.home_talks = Vec::new();
                p.academic_redshirt = false;
                p.walk_on = false;
                p.note(format!("Didn't qualify at {age} for {school}, where he had signed: {why}. He {next}."));
                if let Some(j) = to.college {
                    room[j] -= 1;
                    p.stage = Stage::College;
                    p.college = Some(j);
                    p.juco = true;
                    p.college_seasons = 0;
                    p.redshirt_used = false;
                    p.path.push(j);
                    p.on_notice = false;
                    w.kept.note_college(i, j);
                } else if to.prep {
                    p.stage = Stage::PrepSchool;
                    recruiting::prep_year(p, p.class_of);
                } else {
                    p.stage = Stage::Done;
                }
            }
        }
    }
    for e in events {
        w.calendar.post(e);
    }
}

/// Where a non-qualifier goes.
struct Next {
    college: Option<usize>,
    prep: bool,
}

/// A non-qualifier's next stop: a prep school year his family can pay for,
/// or the junior college nearest home with room, if he plays on at all.
fn place(w: &World, i: usize, room: &[isize], seed: u64) -> Next {
    let p = &w.people[i];
    let id = p.player.id as u64;
    let love = (p.player.personality.love_of_game / 20.0).clamp(0.0, 1.0);
    if key_uniform(seed ^ 0x91A5, id) >= PLAYS_ON + (1.0 - PLAYS_ON) * love {
        return Next { college: None, prep: false };
    }
    let prep = key_uniform(seed ^ 0x93E9, id) < PREP.0 + (PREP.1 - PREP.0) * p.bg.money.clamp(0.0, 1.0);
    let college = if prep { None } else { grades::nearest_juco(w, room, p.home_state) };
    Next { college, prep }
}
