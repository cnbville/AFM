//! AI staffs' own dates (`docs/design/exploding-offers.md`): when a staff
//! puts a day on an offer, whether it gives more time and whether it does
//! what the day said.
//!
//! A date is a tool for the end of a board, not the top of it. A staff
//! waits as long as it takes for a man far above the next one or above the
//! recruits it usually gets; it wants an answer when the spot has one place
//! left, the man behind him is about as good and could be gone next week.
//! It asks the man it thinks would come: a day pushes nobody past the
//! school he puts first. Its best number for a day is the tool for the top:
//! money that talks before a rival's visit. More of it comes from a hard or
//! ambitious head coach and one who needs a class, less from a loyal one;
//! more right after the official visit, when real staffs ask; and more when
//! another school has put a day on him already.
//!
//! Every size here is Claude's: proposed, not confirmed.

use super::*;
use crate::calendar::Weekday;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::recruiting::OVER_PLAN;
use crate::world::season::key_normal;
use crate::world::{CommitTiming, counts};

/// The chance a week that a staff puts a day on a place, with everything
/// about it at its most pressing (`press`). Sized so an FBS staff does it
/// three to five times a class.
const PLACE_WEEK: f64 = 0.074;
/// How often a staff asks a man it doesn't expect, against one who would
/// come today: it misreads him, or wants his no before it moves on.
const UNSURE: f64 = 0.1;
/// How fast a staff turns patient with a man above its usual recruits: at
/// this many stars past the half star any class reaches for, it presses a
/// third as often.
const ABOVE: f64 = 1.25;
/// The same for its best number until a day, for a man near the top of its
/// board it could pay clearly more.
const RAISE_WEEK: f64 = 0.03;
/// The least a year it has to put on top for that to be worth a day.
pub(crate) const RAISE_LEAST: f64 = 2_500.0;
/// The most dates one staff has running at once.
const MOST_OPEN: usize = 2;
/// Days before his own decision day a staff would still name one: closer
/// than that it waits for him.
const OWN_DAY: i32 = 14;
/// The spread of a class's grades a next man still counts as "about as
/// good": at this gap a staff presses a third as often.
const CLOSE: f64 = 0.35;

/// An offer a staff could put a day on this week, as the signing stage left
/// it (`recruiting::run_signing_stage`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Row {
    pub prog: usize,
    pub person: usize,
    /// Places at his spot no commitment holds.
    pub left: usize,
    /// The next open man on its board at his spot, and how far under him he
    /// is, in spreads of the class's grades.
    pub next: Option<(usize, f64)>,
    /// He would go there today.
    pub holds: bool,
    /// He is near the top of its board and its best number is well above
    /// the one it is offering.
    pub raise: bool,
}

fn unit(x: f64) -> f64 {
    ((x - 10.0) / 10.0).clamp(-1.0, 1.0)
}

/// How hard a program's head coach presses recruits, -1 to 1: temper,
/// ambition and a seat he has to save press, loyalty waits.
fn presses(w: &World, j: usize) -> f64 {
    let Some(c) = w.programs[j].head_coach else { return 0.0 };
    let t = &w.coaches[c].personality;
    let hot = crate::world::staff::hot_seat::unsure(w, c);
    (0.35 * unit(t.temper) + 0.3 * unit(t.ambition) - 0.35 * unit(t.loyalty) + if hot { 0.25 } else { 0.0 })
        .clamp(-1.0, 1.0)
}

/// How often a level's staffs work with dates at all: where most kids hold
/// one offer or two and places aren't scarce, there is nothing to press.
fn level(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => 0.6,
        Division::D2 | Division::NAIA => 0.3,
        _ => 0.0,
    }
}

/// The week's new dates (each summer signing stage, once its commitments are
/// known).
pub(crate) fn week(w: &mut World, rows: Vec<Row>) {
    let often = often();
    if rows.is_empty() || often <= 0.0 {
        return;
    }
    let d = w.today;
    let wr: &World = w;
    let made_up: std::collections::HashSet<u32> = wr.announcements.iter().map(|a| a.2).collect();
    // How hard each head coach presses, and the recruits the program is
    // used to.
    let staff: Vec<(f64, f64)> =
        (0..wr.programs.len()).into_par_iter().map(|j| (presses(wr, j), usual_stars(wr, j))).collect();
    let mut set: Vec<(usize, f64, Deadline)> =
        rows.par_iter()
            .filter_map(|r| {
                let p = &wr.people[r.person];
                let id = p.player.id;
                if p.cal.commit.is_some() || p.cal.signed.is_some() || made_up.contains(&id) {
                    return None;
                }
                let coach = coach_of(wr, r.prog)?;
                let to = wr.programs[r.prog].division;
                let level = level(to);
                if level <= 0.0 || open_on(wr, id, r.prog).is_some() || barred(wr, id, r.prog, d) {
                    return None;
                }
                let (lean, usual) = staff[r.prog];
                let other = wr.deadlines.of(id).iter().any(|x| x.open() && x.prog != r.prog);
                let hosted = p.cal.visits.iter().any(|v| {
                    v.0 == r.prog && v.2 == crate::world::Visit::Official && (0..=21).contains(&v.1.days_to(d))
                });
                let base = often
                    * level
                    * (0.7 * lean).same_exp()
                    * if hosted { 1.8 } else { 1.0 }
                    * if other { 2.0 } else { 1.0 };
                let close = r.next.map_or(0.0, |n| (-n.1.max(0.0) / CLOSE).same_exp());
                let above = (rec::recruiting_stars(p) as f64 - usual - 0.5).max(0.0);
                let place = PLACE_WEEK
                    * base
                    * close
                    * (-above / ABOVE).same_exp()
                    * match r.left {
                        0 => 0.0,
                        1 => 1.0,
                        2 => 0.5,
                        _ => 0.15,
                    }
                    * if r.holds { 1.0 } else { UNSURE };
                let raise = if r.raise { RAISE_WEEK * base * if r.holds { 0.5 } else { 1.0 } } else { 0.0 };
                let seed = wr.options.seed as u64 ^ (r.prog as u64) << 40 ^ (d.0 as u64) << 16;
                let u = key_uniform(seed ^ 0x0DA7, id as u64);
                let ends = if u < raise {
                    Ends::Extra(Extra::default())
                } else if u < raise + place {
                    Ends::Place
                } else {
                    return None;
                };
                // The last day a date can run to: he signs after it.
                let sign = yours::next_signing(wr, to, d);
                let own = crate::world::scouting::services::decision_day(wr, r.person).unwrap_or(sign);
                if d.days_to(own) < OWN_DAY {
                    return None;
                }
                // About a week, most often to the end of a weekend; a hard coach
                // gives less.
                let n = 7.0 * (0.5 * key_normal(seed ^ 0x0DA8, id as u64) - 0.2 * lean).same_exp();
                let mut by = d.add(n.round().clamp(3.0, 21.0) as i32);
                if d.days_to(by) >= 5 {
                    by = by.on_or_after(Weekday::Sun);
                }
                by = by.min(own.add(-3)).min(sign.add(-2));
                if d.days_to(by) < 3 {
                    return None;
                }
                let x = Deadline {
                    id,
                    prog: r.prog,
                    coach,
                    set: d,
                    by,
                    ends,
                    state: State::Open,
                    answers: answer_day(seed, id, d, by),
                    more: 0,
                    asked: None,
                    stands: false,
                    left: r.left.min(9) as u8,
                    soft: 0.0,
                    known: false,
                    next: r.next.map(|n| wr.people[n.0].player.id),
                };
                Some((r.person, u / (raise + place), x))
            })
            .collect();
    // The most pressing first: a staff keeps a couple running, one at a spot.
    set.sort_by(|a, b| a.2.prog.cmp(&b.2.prog).then(a.1.same_cmp(&b.1)).then(a.2.id.cmp(&b.2.id)));
    let mut running: std::collections::HashMap<usize, Vec<Option<crate::positions::Position>>> = Default::default();
    for x in w.deadlines.dates.iter().filter(|x| x.open()) {
        let pos = w.person_at(x.id).map(|i| w.people[i].player.position);
        running.entry(x.prog).or_default().push(pos);
    }
    for (i, _, mut x) in set {
        let pos = w.people[i].player.position;
        let on = running.entry(x.prog).or_default();
        if on.len() >= MOST_OPEN || on.contains(&Some(pos)) {
            continue;
        }
        on.push(Some(pos));
        x.known = yours::hears(w, i, &x);
        count(w, x.prog, Counted::Set);
        news_of(w, i, &x);
        w.deadlines.put(x);
    }
}

/// A date on a four- or five-star is news.
fn news_of(w: &mut World, i: usize, x: &Deadline) {
    let p = &w.people[i];
    let stars = rec::recruiting_stars(p);
    if stars < 4 || x.is_extra() {
        return;
    }
    let (id, name, pos) = (p.player.id, p.name.clone(), p.player.position);
    let school = w.program_name(x.prog).to_string();
    let by = date_words(x.by);
    let text = match pick(seed_of(w, x) ^ 0x22, id, 3) {
        0 => format!("{school} wants an answer from {stars}-star {pos} {name} by {by}."),
        1 => format!("{stars}-star {pos} {name} has until {by} to take his place at {school}."),
        _ => format!("{school} won't hold its place for {stars}-star {pos} {name} past {by}."),
    };
    w.calendar.post(
        Event::new(x.set, Level::Recruiting, Kind::Offer, Loudness::Small, text)
            .program(x.prog)
            .person(id, &name)
            .school_link(x.prog, &school),
    );
}

/// Places left at his spot and whether the next man on that board is still
/// there to take it.
fn behind_him(w: &World, i: usize, x: &Deadline) -> (counts::PlacesLeft, usize, bool) {
    let left = counts::places_left_kept(w, x.prog);
    let at = left.at[w.people[i].player.position.index()];
    let ready = x.next.and_then(|id| w.person_at(id)).is_some_and(|k| {
        let q = &w.people[k];
        q.cal.commit.is_none() && q.cal.signed.is_none() && q.stage == Stage::HighSchool
    });
    (left, at, ready)
}

/// Whether the staff gives him the week he asked for: a patient coach for a
/// man above his usual recruits, not with the next one waiting for the last
/// place.
pub(super) fn gives_time(w: &World, i: usize, x: &Deadline) -> bool {
    let Some(c) = w.programs[x.prog].head_coach else { return false };
    let t = &w.coaches[c].personality;
    let (_, at, ready) = behind_him(w, i, x);
    let gap = rec::recruiting_stars(&w.people[i]) as f64 - usual_stars(w, x.prog);
    let chance = 0.45 + 0.2 * unit(t.loyalty) - 0.2 * unit(t.temper) + 0.12 * gap.max(0.0)
        - if ready && at <= 1 { 0.2 } else { 0.0 }
        - 0.25 * x.more as f64;
    // A week more must still end before he could sign.
    let sign = yours::next_signing(w, w.programs[x.prog].division, w.today);
    x.by.add(7) < sign && key_uniform(seed_of(w, x) ^ 0x61FE, x.id as u64) < chance
}

/// Whether the staff does what the day said: a place that is gone or wanted
/// is gone, one with nobody behind him tends to stay, and nobody walks away
/// from a kid far above his usual class.
pub(super) fn keeps(w: &World, i: usize, x: &Deadline) -> bool {
    let Some(c) = w.programs[x.prog].head_coach else { return false };
    let gap = rec::recruiting_stars(&w.people[i]) as f64 - usual_stars(w, x.prog);
    let hot = crate::world::staff::hot_seat::unsure(w, c);
    let chance = if x.is_extra() {
        0.8
    } else {
        let (_, at, ready) = behind_him(w, i, x);
        0.55 + match at {
            0 => 0.4,
            1 => 0.15,
            2 => 0.05,
            _ => -0.1,
        } + if ready { 0.12 } else { -0.1 }
            - 0.15 * gap.max(0.0)
    } + 0.1 * unit(w.coaches[c].personality.temper)
        - if hot { 0.12 } else { 0.0 };
    key_uniform(seed_of(w, x) ^ 0x5EE9, x.id as u64) < chance.clamp(0.05, 0.97)
}

/// The day passed and the offer stays out: the staff blinked, and people
/// notice.
pub(super) fn slides(w: &mut World, i: usize, x: &Deadline, d: Date, why: &str) {
    let Some(k) = w.deadlines.at(x.id, x.prog, Deadline::open) else { return };
    w.deadlines.dates[k].state = State::Slid(d);
    w.deadlines.book(x.coach, 0.0, 1.0);
    count(w, x.prog, Counted::Slid);
    let school = w.program_name(x.prog).to_string();
    let by = date_words(x.by);
    let seed = seed_of(w, x);
    let p = &mut w.people[i];
    if rec::recruiting_stars(p) < 3 {
        return;
    }
    let age = p.row_age();
    p.note(match pick(seed ^ 0x33, x.id, 2) {
        0 => format!(
            "At {age} {school}'s date of {by} came and went ({why}), and the offer was still there the next day."
        ),
        _ => format!("At {age} he let {school}'s date of {by} pass: {why}. The staff kept him on its board anyway."),
    });
}

/// He says yes on a date: he commits that evening, if the class still has
/// the place. One filled meanwhile, or a staff past its plan at his spot,
/// has none for him any more.
pub(super) fn says_yes(w: &mut World, i: usize, x: &Deadline, d: Date) {
    let left = counts::places_left_kept(w, x.prog);
    let k = w.people[i].player.position.index();
    if left.open == 0 || (left.at[k] == 0 && left.past[k] >= OVER_PLAN) {
        gone(w, i, x, d, None);
        return;
    }
    rec::commit_now(w, i, x.prog, d, false);
    let p = &mut w.people[i];
    if p.cal.commit_timing.is_none_or(|t| t > CommitTiming::Early) {
        p.cal.commit_timing = Some(CommitTiming::Early);
    }
    w.log.bar_commits += 1;
    let x = last_on(w, x.id, x.prog).copied().unwrap_or(*x);
    let words = pressed_words(w, &x, d);
    w.people[i].note(words);
}

/// How his yes came, for his story: on his own or with the clock running.
pub(crate) fn pressed_words(w: &World, x: &Deadline, d: Date) -> String {
    let school = w.program_name(x.prog);
    let by = date_words(x.by);
    let last = d >= x.by;
    let when = if last { "on the last day".to_string() } else { format!("with {} to go", days(d.days_to(x.by))) };
    let what = if x.is_extra() { "had put its best number up until" } else { "had given him until" };
    if x.was_pressed() {
        match pick(seed_of(w, x) ^ 0x44, x.id, 2) {
            0 => format!("{school} {what} {by}. He said yes {when}, sooner than he had meant to."),
            _ => format!("{school} {what} {by}, and he didn't want to lose it: he said yes {when}."),
        }
    } else {
        format!("{school} {what} {by}; he said yes {when}.")
    }
}

fn days(n: i32) -> String {
    if n == 1 { "a day".into() } else { format!("{n} days") }
}
