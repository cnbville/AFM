//! The database sweep (Find recruits, `docs/reference/how-it-works/recruiting.md`,
//! "The database sweep"): the way a real staff finds a kid nobody ranked.
//! Find recruits shows only the kids your staff knows (`known`: ranked,
//! filed, offered, all-state, on your board or at a pipeline school). A
//! sweep widens that for one question you ask: a position, a state, a size
//! band, a class. Your personnel staffer searches a profile database (Hudl,
//! MaxPreps and the like, from 2008) on the Monday after you ask, and it
//! costs that staffer his whole film Monday (his share of the board's tapes
//! stays undone, `dept::college_day`).
//!
//! What a sweep returns is a list of names the database holds that your
//! staff doesn't know, each with what a profile shows (position, school,
//! listed height and weight, class) and nothing else: no read of his play.
//! He joins Find recruits as a kid with "no file", and a film look (your
//! film list, or your own hours) is what reads him. The database lists most
//! varsity players but not all (`listed`), and a staffer gets through only
//! so many profiles (`names`): a sharper eye gets further, and a state you
//! gave an area recruiter (`dept.areas`) gets further again. A broad
//! question matches far more kids than a staffer can get through, so the
//! ones that come back are the database's order (keyed), not the best:
//! narrow the question to see them all.
//!
//! Every size is the build's pick, proposed, not confirmed.

use crate::same::Same;
use std::collections::HashSet;

use super::dept::Dept;
use super::file;
use super::readers::{self, PERSONNEL, Personnel, Staff};
use crate::calendar::Date;
use crate::world::season::key_uniform;
use crate::world::{Person, Stage, World};

/// Keeps the sweep's draws apart from every other keyed draw.
const SALT: u64 = 0x5EE9_DA7A;
/// The first year a profile database lists varsity players online (the
/// film rules' year, `dept::college_day`).
pub const FIRST_YEAR: i32 = 2008;
/// Names a staffer gets through in a sweep at a judge of 0, and one more
/// for each point of his eye (1-20).
pub const BASE_NAMES: f64 = 16.0;
/// More names where you gave the state an area recruiter: he knows its
/// schools, so the staffer knows which profiles to open.
pub const AREA_NAMES: f64 = 8.0;
/// A varsity player's chance of a profile at the smallest school, and the
/// extra that a school of `BIG_SCHOOL` students or more has on top.
pub const LISTED_FLOOR: f64 = 0.55;
pub const LISTED_RANGE: f64 = 0.35;
pub const BIG_SCHOOL: f64 = 1500.0;
/// Sweeps waiting for a Monday, at most.
pub const QUEUE_MAX: usize = 3;
/// Finished sweeps the page keeps, and the kids found that it keeps.
pub const KEPT: usize = 8;
pub const SWEPT_MAX: usize = 600;

/// What a sweep asks the database. A sweep must name a position or a state.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Criteria {
    /// The recruiting class (the year he signs).
    pub class: i32,
    /// Position indexes (`Position::index`); empty is any position.
    pub pos: Vec<u8>,
    /// What the position menu said ("OT", "OL"), for the words.
    pub label: String,
    /// His home state's index.
    pub state: Option<u8>,
    /// Listed height (inches) and weight (pounds) at least and at most.
    pub ht: (Option<f32>, Option<f32>),
    pub wt: (Option<f32>, Option<f32>),
}

fn in_band(x: f64, band: (Option<f32>, Option<f32>)) -> bool {
    band.0.is_none_or(|lo| x >= f64::from(lo) - 1e-6) && band.1.is_none_or(|hi| x <= f64::from(hi) + 1e-6)
}

impl Criteria {
    /// Whether a kid is what the sweep asks for: his profile's position,
    /// state, class and listing (what his school lists him at).
    pub fn matches(&self, p: &Person) -> bool {
        if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) || p.class_of != self.class {
            return false;
        }
        if !self.pos.is_empty() && !self.pos.contains(&(p.player.position.index() as u8)) {
            return false;
        }
        if self.state.is_some_and(|s| p.home_state != s as usize) {
            return false;
        }
        let (h, wt) = file::listed(&p.player);
        in_band(h, self.ht) && in_band(wt, self.wt)
    }

    /// The question in words: "OT, TX, 6'5\" or taller".
    pub fn words(&self, w: &World) -> String {
        let mut v: Vec<String> = Vec::new();
        v.push(if self.label.is_empty() { "Any position".to_string() } else { self.label.clone() });
        if let Some(s) = self.state.and_then(|s| w.states.get(s as usize)) {
            v.push(s.code.clone());
        }
        let h = |x: f32| crate::body::height_text(f64::from(x).round());
        match self.ht {
            (Some(a), Some(b)) if (a - b).abs() < 0.5 => v.push(h(a)),
            (Some(a), Some(b)) => v.push(format!("{} to {}", h(a), h(b))),
            (Some(a), None) => v.push(format!("{} or taller", h(a))),
            (None, Some(b)) => v.push(format!("{} or shorter", h(b))),
            (None, None) => {}
        }
        match self.wt {
            (Some(a), Some(b)) if (a - b).abs() < 0.5 => v.push(format!("{} lb", a.round())),
            (Some(a), Some(b)) => v.push(format!("{} to {} lb", a.round(), b.round())),
            (Some(a), None) => v.push(format!("{} lb or more", a.round())),
            (None, Some(b)) => v.push(format!("{} lb or less", b.round())),
            (None, None) => {}
        }
        v.join(", ")
    }
}

/// How one sweep went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Done {
    pub date: Date,
    /// The staffer's reader code (`PERSONNEL` + his place).
    pub who: u32,
    /// Kids the database lists that fit the question.
    pub listed: u32,
    /// Of them, kids your staff knew already.
    pub had: u32,
    /// Of them, kids your staff didn't know.
    pub new: u32,
    /// The names he got through, at most `names` of the new.
    pub found: u32,
}

/// One sweep, waiting for a Monday or done.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sweep {
    pub asked: Date,
    pub what: Criteria,
    pub words: String,
    pub done: Option<Done>,
}

/// Whether your staff knows a high school kid without a sweep: a service or
/// the kicking camps rank him, your staff has a file on him, he has an
/// offer or an all-state place, he is on your board or he is at a pipeline
/// school (`lane_find`'s "who your staff knows", F2). A kid a sweep found
/// is known to the search, not to this.
pub fn known(w: &World, prog: usize, p: &Person, board: &HashSet<u32>) -> bool {
    p.stars > 0
        || p.camp_stars > 0
        || w.scouting.dept.looks.get(&p.player.id).is_some_and(|v| !v.is_empty())
        || !p.cal.offers.is_empty()
        || !p.cal.early_offers.is_empty()
        || p.cal.commit.is_some()
        || p.cal.all_state > 0
        || board.contains(&p.player.id)
        || w.programs[prog].hs_pipeline.contains_key(&p.hs)
}

/// The kids the sweeps found, for the search's pool.
pub fn swept(w: &World) -> HashSet<u32> {
    w.scouting.dept.swept.iter().map(|x| x.0).collect()
}

/// The names a staffer gets through in one sweep on this question.
pub fn names(w: &World, c: &Criteria, s: &Personnel) -> usize {
    let area = c.state.is_some_and(|st| w.scouting.dept.areas.iter().any(|a| a.1.contains(&st)));
    (BASE_NAMES + s.judge + if area { AREA_NAMES } else { 0.0 }).round().max(1.0) as usize
}

/// A varsity player's chance of a profile in the database, by his school.
fn listed(w: &World, p: &Person) -> f64 {
    let size = w.high_schools.get(p.hs).map_or(0.0, |h| f64::from(h.enrollment));
    LISTED_FLOOR + LISTED_RANGE * (size / BIG_SCHOOL).min(1.0)
}

/// The Monday a sweep asked for today runs: the first one after today.
pub fn next_monday(today: Date) -> Date {
    (1..=7).map(|k| today.add(k)).find(|d| d.weekday() == crate::calendar::Weekday::Mon).unwrap_or(today)
}

/// The tapes a sweep costs: the board's share of one staffer's Monday
/// (`dept::film_share`).
pub fn costs(w: &World, prog: usize) -> usize {
    let n = readers::personnel(w, prog).len();
    super::dept::film_share(super::dept::watch(w, prog).len(), n)
}

/// Asks your personnel staff for a sweep, on the Monday after today.
pub fn ask(w: &mut World, c: Criteria) -> Result<String, String> {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else {
        return Err("Only a college staff searches the profile databases.".into());
    };
    if w.year < FIRST_YEAR {
        return Err("There was no online database to search before 2008: the services' lists are all you have.".into());
    }
    let staff = readers::personnel(w, prog);
    if staff.is_empty() {
        return Err("You have no personnel staff to search a database.".into());
    }
    if c.pos.is_empty() && c.state.is_none() {
        return Err("Name a position or a state first: a database sweep needs a question to ask.".into());
    }
    let next = crate::world::front_office::college::next_class(w);
    if !(next..=next + 2).contains(&c.class) {
        return Err("A sweep looks at the next three classes.".into());
    }
    let waiting = w.scouting.dept.sweeps.iter().filter(|s| s.done.is_none()).count();
    if waiting >= QUEUE_MAX {
        return Err(format!("{QUEUE_MAX} sweeps are waiting already: your staff do them a Monday at a time."));
    }
    if w.scouting.dept.sweeps.iter().any(|s| s.done.is_none() && s.what == c) {
        return Err("That question is waiting for a Monday already.".into());
    }
    let words = c.words(w);
    let monday = next_monday(w.today);
    let tapes = costs(w, prog);
    let free = waiting < staff.len();
    w.scouting.dept.sweeps.push(Sweep { asked: w.today, what: c, words: words.clone(), done: None });
    Ok(format!(
        "Your staff will sweep the database for {words} on {}. It takes one of them his whole film Monday (about {tapes} {} he won't watch).{}",
        crate::calendar::short_text(monday),
        if tapes == 1 { "tape" } else { "tapes" },
        if free { "" } else { " With every one of them on a sweep that week, it waits for the Monday after." },
    ))
}

/// Monday: each waiting sweep goes to the free staffer with the sharpest
/// eye, one sweep a staffer. Returns the staffers' reader codes, who spend
/// the Monday on it (their film share stays undone, and they skim no
/// letters).
pub(crate) fn monday(w: &mut World, prog: usize, d: Date, staff: &[Personnel], away: &[u32]) -> Vec<u32> {
    let mut used: Vec<u32> = Vec::new();
    let waiting: Vec<usize> = w
        .scouting
        .dept
        .sweeps
        .iter()
        .enumerate()
        .filter(|(_, s)| s.done.is_none() && s.asked < d)
        .map(|(k, _)| k)
        .collect();
    if !waiting.is_empty() {
        let mut free: Vec<usize> = (0..staff.len()).filter(|&k| !away.contains(&(PERSONNEL + k as u32))).collect();
        free.sort_by(|&a, &b| staff[b].judge.same_cmp(&staff[a].judge).then(a.cmp(&b)));
        for (&k, &s) in waiting.iter().zip(free.iter()) {
            run(w, prog, d, k, s, &staff[s]);
            used.push(PERSONNEL + s as u32);
        }
    }
    prune(w);
    used
}

/// Staffers on a sweep today (`Done::date` is today).
pub(crate) fn busy(dept: &Dept, d: Date) -> Vec<u32> {
    dept.sweeps.iter().filter_map(|s| s.done.as_ref()).filter(|x| x.date == d).map(|x| x.who).collect()
}

fn run(w: &mut World, prog: usize, d: Date, k: usize, who: usize, s: &Personnel) {
    let c = w.scouting.dept.sweeps[k].what.clone();
    let board: HashSet<u32> = w.front_office.college.board.iter().map(|t| t.id).collect();
    let found_before = swept(w);
    let staff = Staff::Program(prog);
    let (mut listed_n, mut had, mut fresh) = (0u32, 0u32, Vec::<(f64, usize)>::new());
    for (i, p) in w.people.iter().enumerate() {
        if !c.matches(p) || p.cal.signed.is_some_and(|x| x.program != prog) {
            continue;
        }
        let id = p.player.id;
        // A profile exists or it doesn't, whoever asks.
        if !readers::chance(staff, SALT, id, listed(w, p)) {
            continue;
        }
        listed_n += 1;
        if known(w, prog, p, &board) || found_before.contains(&id) {
            had += 1;
        } else {
            // The database's order: keyed by the day, never by his play.
            fresh.push((key_uniform(SALT ^ d.0 as u64, id as u64), i));
        }
    }
    let new = fresh.len() as u32;
    fresh.sort_by(|a, b| a.0.same_cmp(&b.0).then(a.1.cmp(&b.1)));
    fresh.truncate(names(w, &c, s));
    let ids: Vec<usize> = fresh.iter().map(|x| x.1).collect();
    for &i in &ids {
        w.scouting.dept.swept.push((w.people[i].player.id, d));
    }
    w.scouting.dept.sweeps[k].done =
        Some(Done { date: d, who: PERSONNEL + who as u32, listed: listed_n, had, new, found: ids.len() as u32 });
    letter(w, d, s, k, &ids);
}

/// The staffer's note: who he found, as a profile shows them.
fn letter(w: &mut World, d: Date, s: &Personnel, k: usize, ids: &[usize]) {
    use crate::world::desk::Head;
    let sweep = w.scouting.dept.sweeps[k].clone();
    let Some(done) = sweep.done.clone() else { return };
    let first = s.name.split_whitespace().next().unwrap_or("").to_string();
    let mut body = Vec::new();
    body.push(if ids.is_empty() {
        format!(
            "I swept the database for {}. It lists {} of them and we already had {}: nobody new this time.",
            sweep.words, done.listed, done.had
        )
    } else {
        format!(
            "I swept the database for {}. It lists {} of them, we already had {}, and I got through {} we didn't.",
            sweep.words,
            done.listed,
            done.had,
            ids.len()
        )
    });
    if done.new as usize > ids.len() {
        body.push(format!(
            "{} more fit that I didn't get to. Narrow it (a state, a size band) and I'll go back.",
            done.new as usize - ids.len()
        ));
    }
    for &i in ids {
        let p = &w.people[i];
        let (h, lb) = file::listed(&p.player);
        let school = w.school_name(p.hs).to_string();
        let state = w.high_schools.get(p.hs).and_then(|x| w.states.get(x.state)).map_or("", |x| x.code.as_str());
        body.push(format!(
            "{} ({}, {}, {} lb, {school}{}, {}): a profile and a name, nothing on his play.",
            crate::world::folk::player_link(w, i),
            p.player.position,
            crate::body::height_text(h.round()),
            lb.round(),
            if state.is_empty() { String::new() } else { format!(", {state}") },
            crate::world::ground::leads::class_name(w, p.class_of),
        ));
    }
    if !ids.is_empty() {
        body.push("They're in Find recruits now, with no file. Send the ones you want to film study.".into());
    }
    body.push(first);
    let subject = if ids.is_empty() {
        "From the inbox: the database sweep".to_string()
    } else {
        format!("From the inbox: {} new names from the database", ids.len())
    };
    let mut m = crate::world::storylines::credit::mail(
        w,
        &format!("sweep{}x{}", d.0, k),
        Head::Email,
        s.name.clone(),
        crate::text::upper_first(s.job),
        subject,
    );
    m.body = body;
    m.sign = s.name.clone();
    m.keys = 1 << 2;
    if let Some(&i) = ids.first() {
        m.about = Some((0, w.people[i].player.id));
    }
    m.count = ids.len() as u32;
    m.ids = ids.iter().map(|&i| w.people[i].player.id).collect();
    m.minute = 10 * 60 + (who_slot(done.who)) * 10;
    crate::world::storylines::credit::send(w, m);
}

fn who_slot(who: u32) -> u16 {
    ((who - PERSONNEL) % 4) as u16
}

/// Forgets what nobody will read again: kids who left high school or the
/// world, the oldest names past `SWEPT_MAX`, finished sweeps past `KEPT`.
fn prune(w: &mut World) {
    let gone: HashSet<u32> = w
        .scouting
        .dept
        .swept
        .iter()
        .map(|x| x.0)
        .filter(|&id| {
            super::place(w, id).is_none_or(|i| !matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool))
        })
        .collect();
    let dept = &mut w.scouting.dept;
    dept.swept.retain(|x| !gone.contains(&x.0));
    if dept.swept.len() > SWEPT_MAX {
        let extra = dept.swept.len() - SWEPT_MAX;
        dept.swept.drain(..extra);
    }
    let done = dept.sweeps.iter().filter(|s| s.done.is_some()).count();
    if done > KEPT {
        let mut drop = done - KEPT;
        dept.sweeps.retain(|s| {
            if s.done.is_some() && drop > 0 {
                drop -= 1;
                false
            } else {
                true
            }
        });
    }
}
