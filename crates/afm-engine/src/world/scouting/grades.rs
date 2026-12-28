//! Draft grades and looking back (developer's loop lane DL10,
//! `docs/design/developer-loop.md`): the public side of a scout's credit.
//!
//! - **The day after the draft** each draft analyst desk grades every
//!   club's class against its own board: its rank of each man among the
//!   men drafted, on the classic pick chart, against the pick spent on
//!   him, with the talent the class adds counted beside the value. A
//!   letter from A+ to D, curved across the league like the real desks'.
//! - **Three years on** the class is graded again, on what the men
//!   became: NFL starts, games, Pro Bowls and All-Pros in their first
//!   three seasons, ranked across the draft (a redraft), against the same
//!   picks. One verdict for the league, A+ to F, with the steals and each
//!   desk's weekend grade beside it; each desk's record keeps how often
//!   its weekend letter held.
//! - **College**: four years on the services re-rank each FBS recruiting
//!   class by what it became (college snaps, All-Conference and
//!   All-America seasons, awards, the round he went in), scored the way
//!   they scored it on signing day.
//!
//! Everything read is public: picks, the desks' own reads, games, honors.
//! Men who leave football are dropped from the people list each February,
//! so each class keeps its men's worth so far and refreshes it just before
//! (`refresh`). Sizes are proposed, not confirmed.

use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::same::Same;
use crate::world::World;
use crate::world::season::key_normal;

use super::public::DeskKind;

/// The letters, best first (A+ is 0, F is 12).
pub const LETTERS: [&str; 13] = ["A+", "A", "A-", "B+", "B", "B-", "C+", "C", "C-", "D+", "D", "D-", "F"];

/// The weekend's curve: the league's middle class gets a B, a step (a
/// third of a letter) for each 0.55 of a spread, no lower than a D (the
/// real desks' weekend grades sit around a B and rarely go below a C-).
/// Proposed, not confirmed.
const WEEKEND_MID: f64 = 4.0;
const WEEKEND_STEP: f64 = 0.55;
const WEEKEND_FLOOR: u8 = 10;
/// Three years on the verdicts spread wider (real re-grades run from A+
/// to F around a B-): a step for each 0.4 of a spread. Proposed, not
/// confirmed.
pub(crate) const LATER_MID: f64 = 5.0;
const LATER_STEP: f64 = 0.4;
/// A desk's lasting generosity, in steps. Proposed, not confirmed.
const DESK_TILT: f64 = 0.4;
/// The talent a class adds, beside its value over the picks spent.
const TALENT: f64 = 0.5;
/// A weekend grade held when it is within a letter (three steps) of the
/// re-grade.
const HELD: u8 = 3;
/// How long the grades are kept for the pages.
const KEEP: i32 = 12;

/// One drafted man.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Man {
    pub id: u32,
    pub pick: u16,
    pub club: u16,
    /// What he has done in the NFL so far, on the look-back's points.
    #[serde(default)]
    pub worth: f32,
    /// His place in the redraft three years on (1 the best).
    #[serde(default)]
    pub redraft: Option<u16>,
}

/// One club's class.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ClubGrade {
    pub club: u16,
    /// Each desk's weekend letter: (desk, letter).
    #[serde(default)]
    pub desks: Vec<(u8, u8)>,
    /// The desks' letters averaged, and the class's place by them.
    #[serde(default)]
    pub weekend: Option<u8>,
    #[serde(default)]
    pub weekend_rank: Option<u16>,
    /// Three years on: the letter and the place.
    #[serde(default)]
    pub later: Option<u8>,
    #[serde(default)]
    pub later_rank: Option<u16>,
}

/// One draft's classes.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DraftGrades {
    pub year: i32,
    pub men: Vec<Man>,
    pub clubs: Vec<ClubGrade>,
    #[serde(default)]
    pub regraded: bool,
}

/// One FBS signee.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Signee {
    pub id: u32,
    pub stars: u8,
    #[serde(default)]
    pub worth: f32,
}

/// One program's recruiting class.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ProgramClass {
    pub program: u16,
    /// Its place among FBS classes on signing day.
    pub rank: u16,
    pub men: Vec<Signee>,
    /// Its place four years on.
    #[serde(default)]
    pub later: Option<u16>,
}

/// One FBS recruiting class.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SignedClass {
    pub year: i32,
    pub programs: Vec<ProgramClass>,
    #[serde(default)]
    pub reranked: bool,
}

/// What the grades keep (stored on `Scouting::grades`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Grades {
    #[serde(default)]
    pub drafts: Vec<DraftGrades>,
    #[serde(default)]
    pub classes: Vec<SignedClass>,
}

/// A letter's words.
pub fn letter(k: u8) -> &'static str {
    LETTERS[(k as usize).min(LETTERS.len() - 1)]
}

/// The classic pick chart's points at a place.
fn chart(place: f64) -> f64 {
    crate::world::pro::trades::chart(true, place)
}

/// Places for scores, best first; ties share the middle of their places.
fn places_of(scores: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|&a, &b| scores[b].same_cmp(&scores[a]).then(a.cmp(&b)));
    let mut out = vec![0.0; scores.len()];
    let mut k = 0;
    while k < order.len() {
        let mut j = k;
        while j + 1 < order.len() && scores[order[j + 1]] == scores[order[k]] {
            j += 1;
        }
        let mid = (k + j) as f64 / 2.0 + 1.0;
        for &o in &order[k..=j] {
            out[o] = mid;
        }
        k = j + 1;
    }
    out
}

/// Each club's class score: what its men are worth at the places given
/// against the picks it spent, with the talent it added beside it.
pub(crate) fn class_scores(men: &[Man], places: &[f64]) -> Vec<(u16, f64)> {
    let mut clubs: Vec<u16> = men.iter().map(|m| m.club).collect();
    clubs.sort_unstable();
    clubs.dedup();
    let got: Vec<f64> = clubs
        .iter()
        .map(|&c| men.iter().zip(places).filter(|(m, _)| m.club == c).map(|(_, &p)| chart(p)).sum())
        .collect();
    let mean = got.iter().sum::<f64>() / got.len().max(1) as f64;
    clubs
        .iter()
        .zip(&got)
        .map(|(&c, &g)| {
            let spent: f64 = men.iter().filter(|m| m.club == c).map(|m| chart(m.pick as f64)).sum();
            (c, g - spent + TALENT * (g - mean))
        })
        .collect()
}

/// Letters from scores on a curve: the middle at `mid`, a step for each
/// `step` of a spread, no worse than `floor`.
pub(crate) fn letters(scores: &[f64], mid: f64, step: f64, tilt: f64, floor: u8) -> Vec<u8> {
    let n = scores.len().max(1) as f64;
    let mean = scores.iter().sum::<f64>() / n;
    let sd = (scores.iter().map(|s| (s - mean).same_powi(2)).sum::<f64>() / n).sqrt();
    scores
        .iter()
        .map(|s| {
            let z = if sd > 1e-9 { (s - mean) / sd } else { 0.0 };
            (mid - z / step + tilt).round().clamp(0.0, floor as f64) as u8
        })
        .collect()
}

/// Ranks (1 the best) for scores.
fn ranks(scores: &[f64]) -> Vec<u16> {
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|&a, &b| scores[b].same_cmp(&scores[a]).then(a.cmp(&b)));
    let mut out = vec![0u16; scores.len()];
    for (r, &k) in order.iter().enumerate() {
        out[k] = r as u16 + 1;
    }
    out
}

/// What an NFL man did from his draft to the season before `before`, on the look-back's
/// points: a start 1, a game off the bench a quarter, a Pro Bowl 6, a
/// second-team All-Pro 6 more and a first-team 12 (an approximate value,
/// shaped after Pro Football Reference's; proposed, not confirmed).
fn pro_worth(w: &World, i: usize, from: i32, before: i32) -> f64 {
    let Some(c) = w.people[i].pro.as_ref() else { return 0.0 };
    c.seasons
        .iter()
        .filter(|s| s.year >= from && s.year < before && s.team.is_some())
        .map(|s| {
            let bench = s.games.saturating_sub(s.starts) as f64;
            s.starts as f64
                + 0.25 * bench
                + if s.pro_bowl { 6.0 } else { 0.0 }
                + match s.all_pro {
                    1 => 12.0,
                    2 => 6.0,
                    _ => 0.0,
                }
        })
        .sum()
}

/// The points a round is worth to a recruiting class.
const ROUND_POINTS: [f64; 7] = [30.0, 22.0, 16.0, 12.0, 9.0, 7.0, 5.0];

/// What a signee became in college, on the re-rank's points: a point for
/// every 100 snaps, 4 an All-Conference season (3 on the second team, 2 on
/// the third), 12 a first-team All-America season, 8 an award, and his
/// round if he was drafted (proposed, not confirmed).
fn college_worth(w: &World, i: usize, before: i32) -> f64 {
    let p = &w.people[i];
    let mut v = p.college_snaps as f64 / 100.0;
    if let Some(h) = w.stats.honors.get(&p.player.id) {
        v += 4.0 * h.conference_worth();
        v += 12.0 * h.all_america.iter().filter(|x| x.0 < before).count() as f64;
        v += h
            .awards
            .iter()
            .filter(|x| x.0 < before)
            .map(|x| 8.0 * crate::world::prizes::trophy_share(x.1))
            .sum::<f64>();
    }
    if let Some((y, round, _, _)) = p.pro.as_ref().and_then(|c| c.draft)
        && y <= before
    {
        v += ROUND_POINTS.get((round as usize).saturating_sub(1)).copied().unwrap_or(3.0);
    }
    v
}

/// Each class's men's worth so far, from those still in the people list
/// (called on each February's year-end book before leavers are dropped,
/// and on the day of a look-back).
pub(crate) fn refresh(w: &mut World) {
    let mut drafts: Vec<(usize, usize, f32)> = Vec::new();
    for (k, d) in w.scouting.grades.drafts.iter().enumerate().filter(|(_, d)| !d.regraded) {
        for (j, m) in d.men.iter().enumerate() {
            if let Some(i) = super::place(w, m.id) {
                drafts.push((k, j, pro_worth(w, i, d.year, d.year + 3) as f32));
            }
        }
    }
    let mut classes: Vec<(usize, usize, usize, f32)> = Vec::new();
    for (k, c) in w.scouting.grades.classes.iter().enumerate().filter(|(_, c)| !c.reranked) {
        for (j, pc) in c.programs.iter().enumerate() {
            for (n, s) in pc.men.iter().enumerate() {
                if let Some(i) = super::place(w, s.id) {
                    classes.push((k, j, n, college_worth(w, i, c.year + 4) as f32));
                }
            }
        }
    }
    let g = &mut w.scouting.grades;
    for (k, j, v) in drafts {
        g.drafts[k].men[j].worth = v;
    }
    for (k, j, n, v) in classes {
        g.classes[k].programs[j].men[n].worth = v;
    }
}

/// The day after the last pick's day.
fn day_after(w: &World) -> Date {
    w.dates.draft[2].date.add(1).max(w.today)
}

fn ord(n: u32) -> String {
    let s = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{s}")
}

/// "Bears'", "Chicago's".
fn possessive(name: &str) -> String {
    if name.ends_with('s') { format!("{name}'") } else { format!("{name}'s") }
}

fn club_name(w: &World, t: u16) -> &str {
    w.nfl.get(t as usize).map_or("", |c| c.name)
}

/// After the draft: this year's classes graded, and the class from three
/// drafts ago graded again.
pub(crate) fn after_draft(w: &mut World) {
    let year = w.year;
    if w.scouting.grades.drafts.iter().any(|d| d.year == year) {
        return;
    }
    weekend(w, year);
    regrade(w, year - 3);
    rerank(w, year - 4);
    w.scouting.grades.drafts.retain(|d| d.year + KEEP > year);
    w.scouting.grades.classes.retain(|c| c.year + KEEP > year);
}

/// The day after the draft: each desk grades every club's class.
fn weekend(w: &mut World, year: i32) {
    let mut drafted: Vec<(usize, u16, u16)> = w
        .people
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let (y, _, pick, team) = p.pro.as_ref()?.draft?;
            (y == year).then_some((i, pick as u16, team as u16))
        })
        .collect();
    if drafted.is_empty() {
        return;
    }
    drafted.sort_by_key(|x| x.1);
    let men: Vec<Man> = drafted
        .iter()
        .map(|&(i, pick, club)| Man { id: w.people[i].player.id, pick, club, worth: 0.0, redraft: None })
        .collect();
    let desks: Vec<(u8, super::public::Desk)> = w
        .scouting
        .desks
        .iter()
        .enumerate()
        .filter(|(_, d)| d.kind == DeskKind::Analyst && d.active(year))
        .map(|(k, d)| (k as u8, d.clone()))
        .collect();
    let mut clubs: Vec<ClubGrade> = class_scores(&men, &vec![1.0; men.len()])
        .into_iter()
        .map(|(club, _)| ClubGrade {
            club,
            desks: Vec::new(),
            weekend: None,
            weekend_rank: None,
            later: None,
            later_rank: None,
        })
        .collect();
    if !desks.is_empty() {
        let pool: Vec<usize> = drafted.iter().map(|x| x.0).collect();
        let tapes = super::public::tapes(w, &pool);
        // The desks' reading before the draft.
        let reading = w.scouting.public.reading.clone().unwrap_or_else(|| super::public::Reading::of(w, &pool));
        let week = w.dates.draft[0].date.0 / 7;
        let mut sum = vec![0.0f64; clubs.len()];
        for (k, desk) in &desks {
            // The desk's grade of each man; one it never graded sits at
            // his own pick.
            let grade: std::collections::HashMap<usize, f64> =
                tapes.iter().filter_map(|(i, f)| reading.by_desk(w, desk, *i, week, f).map(|g| (*i, g.0))).collect();
            let graded: Vec<usize> = drafted.iter().map(|x| x.0).filter(|i| grade.contains_key(i)).collect();
            let at = places_of(&graded.iter().map(|i| grade[i]).collect::<Vec<_>>());
            let slots: Vec<f64> = {
                let mut s: Vec<f64> = drafted.iter().filter(|x| grade.contains_key(&x.0)).map(|x| x.1 as f64).collect();
                s.sort_by(f64::same_cmp);
                s
            };
            // A graded man's place on the desk's board is the pick slot
            // of that rank among the graded men.
            let place: Vec<f64> = drafted
                .iter()
                .map(|x| match graded.iter().position(|i| *i == x.0) {
                    Some(g) => {
                        let r = at[g];
                        let lo = slots[(r.floor() as usize).saturating_sub(1).min(slots.len() - 1)];
                        let hi = slots[(r.ceil() as usize).saturating_sub(1).min(slots.len() - 1)];
                        (lo + hi) / 2.0
                    }
                    None => x.1 as f64,
                })
                .collect();
            let scores = class_scores(&men, &place);
            let tilt = DESK_TILT * key_normal(desk.key ^ 0x6ADE, 0);
            let lets = letters(
                &scores.iter().map(|s| s.1).collect::<Vec<_>>(),
                WEEKEND_MID,
                WEEKEND_STEP,
                tilt,
                WEEKEND_FLOOR,
            );
            for (n, c) in clubs.iter_mut().enumerate() {
                c.desks.push((*k, lets[n]));
                sum[n] += scores[n].1;
            }
        }
        let r = ranks(&sum);
        for (n, c) in clubs.iter_mut().enumerate() {
            let mean = c.desks.iter().map(|x| x.1 as f64).sum::<f64>() / c.desks.len() as f64;
            c.weekend = Some(mean.round() as u8);
            c.weekend_rank = Some(r[n]);
        }
        weekend_news(w, year, &clubs, &desks);
    }
    w.scouting.grades.drafts.push(DraftGrades { year, men, clubs, regraded: false });
}

fn weekend_news(w: &mut World, year: i32, clubs: &[ClubGrade], desks: &[(u8, super::public::Desk)]) {
    let mut by: Vec<&ClubGrade> = clubs.iter().filter(|c| c.weekend.is_some()).collect();
    if by.len() < 4 {
        return;
    }
    by.sort_by_key(|c| c.weekend_rank);
    let d = day_after(w);
    let named = |c: &ClubGrade| format!("the {} ({})", club_name(w, c.club), letter(c.weekend.unwrap_or(4)));
    let top: Vec<String> = by.iter().take(3).map(|c| named(c)).collect();
    let low = by.last().map(|c| named(c)).unwrap_or_default();
    let text = format!(
        "{year} draft grades: the desks like {}, {} and {} best; the lowest grade goes to {low}.",
        top[0], top[1], top[2]
    );
    let mut e = Event::new(d, Level::Nfl, Kind::News, Loudness::Medium, text);
    for c in by.iter().take(3).chain(by.last()) {
        e = e.club_link(c.club as usize, club_name(w, c.club));
    }
    w.calendar.post(e);
    // A line for your club.
    if let Some(t) = w.seat.and_then(|s| s.nfl_team)
        && let Some(c) = clubs.iter().find(|c| c.club as usize == t)
    {
        let each: Vec<String> = c
            .desks
            .iter()
            .filter_map(|&(k, l)| desks.iter().find(|x| x.0 == k).map(|x| format!("{} {}", x.1.outlet, letter(l))))
            .collect();
        let text = format!(
            "The desks grade your {year} draft class: {}. {} of {} in the league by their grades.",
            each.join(", "),
            ord(c.weekend_rank.unwrap_or(0) as u32),
            clubs.len()
        );
        w.calendar.post(Event::new(d, Level::Nfl, Kind::News, Loudness::Small, text).team(t));
    }
}

/// Three years on: the class graded again on what its men became.
fn regrade(w: &mut World, year: i32) {
    let Some(k) = w.scouting.grades.drafts.iter().position(|d| d.year == year && !d.regraded) else { return };
    refresh(w);
    let g = &mut w.scouting.grades.drafts[k];
    let worth: Vec<f64> = g.men.iter().map(|m| m.worth as f64).collect();
    let at = places_of(&worth);
    for (m, &p) in g.men.iter_mut().zip(&at) {
        m.redraft = Some(p.round() as u16);
    }
    // The redraft's places on the pick chart: the man the league's best
    // is worth the first pick.
    let slots: Vec<f64> = {
        let mut s: Vec<f64> = g.men.iter().map(|m| m.pick as f64).collect();
        s.sort_by(f64::same_cmp);
        s
    };
    let place: Vec<f64> = at
        .iter()
        .map(|&r| {
            let lo = slots[(r.floor() as usize).saturating_sub(1).min(slots.len() - 1)];
            let hi = slots[(r.ceil() as usize).saturating_sub(1).min(slots.len() - 1)];
            (lo + hi) / 2.0
        })
        .collect();
    let scores = class_scores(&g.men, &place);
    let vals: Vec<f64> = scores.iter().map(|s| s.1).collect();
    let lets = letters(&vals, LATER_MID, LATER_STEP, 0.0, (LETTERS.len() - 1) as u8);
    let r = ranks(&vals);
    for (n, (club, _)) in scores.iter().enumerate() {
        if let Some(c) = g.clubs.iter_mut().find(|c| c.club == *club) {
            c.later = Some(lets[n]);
            c.later_rank = Some(r[n]);
        }
    }
    g.regraded = true;
    // Each desk's weekend letters against the verdict.
    let mut held: std::collections::HashMap<u8, (u16, u16)> = std::collections::HashMap::new();
    for c in &g.clubs {
        let Some(later) = c.later else { continue };
        for &(dk, l) in &c.desks {
            let e = held.entry(dk).or_default();
            e.0 += 1;
            e.1 += (l.abs_diff(later) <= HELD) as u16;
        }
    }
    for (dk, (n, h)) in held {
        if let Some(desk) = w.scouting.desks.get_mut(dk as usize) {
            desk.grade_record.0 += n;
            desk.grade_record.1 += h;
        }
    }
    regrade_news(w, k);
}

fn regrade_news(w: &mut World, k: usize) {
    let g = &w.scouting.grades.drafts[k];
    let year = g.year;
    let Some(best) = g.clubs.iter().find(|c| c.later_rank == Some(1)) else { return };
    let d = day_after(w);
    let then = best.weekend.map_or(String::new(), |l| format!(", graded {} on draft weekend,", letter(l)));
    let mut text = format!(
        "Three years on, the {year} draft re-graded: the {} class{then} is the league's best ({}).",
        possessive(club_name(w, best.club)),
        letter(best.later.unwrap_or(0))
    );
    let mut links: Vec<(u32, String)> = Vec::new();
    // The steals: the men the redraft moves furthest up the chart.
    let mut steals: Vec<(f64, &Man)> = g
        .men
        .iter()
        .filter(|m| m.worth > 0.0)
        .filter_map(|m| m.redraft.map(|r| (chart(r as f64) - chart(m.pick as f64), m)))
        .filter(|x| x.0 > 0.0)
        .collect();
    steals.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.pick.cmp(&b.1.pick)));
    let lines: Vec<String> = steals
        .iter()
        .take(3)
        .filter_map(|(_, m)| {
            let i = super::place(w, m.id)?;
            let name = w.people[i].name.clone();
            let place = match m.redraft? {
                1 => "the class's best".to_string(),
                r => format!("the class's {} best", ord(r as u32)),
            };
            let s = format!("{name} (pick {}, {}) has been {place}", m.pick, club_name(w, m.club));
            links.push((m.id, name));
            Some(s)
        })
        .collect();
    if !lines.is_empty() {
        text.push_str(&format!(" The steals: {}.", lines.join("; ")));
    }
    let mut e = Event::new(d, Level::Nfl, Kind::News, Loudness::Medium, text)
        .club_link(best.club as usize, club_name(w, best.club));
    for (id, name) in &links {
        e = e.person(*id, name);
    }
    let seat = w.seat.and_then(|s| s.nfl_team);
    let mine = seat.and_then(|t| g.clubs.iter().find(|c| c.club as usize == t).cloned());
    let n = g.clubs.len();
    w.calendar.post(e);
    if let (Some(t), Some(c)) = (seat, mine)
        && let Some(l) = c.later
    {
        let then = c.weekend.map_or(String::new(), |x| format!(", a {} on draft weekend,", letter(x)));
        let text = format!(
            "Your {year} draft class{then} re-grades {} three years on: {} of {n} in the league.",
            letter(l),
            ord(c.later_rank.unwrap_or(0) as u32)
        );
        w.calendar.post(Event::new(d, Level::Nfl, Kind::News, Loudness::Small, text).team(t));
    }
}

/// Signing day: the FBS classes as the services ranked them, each with its
/// signees (best first by class score; `recruiting::class_rankings_news`).
/// The December list is replaced by February's.
pub(crate) fn signing(w: &mut World, year: i32, classes: &[(usize, Vec<(u32, u8)>)]) {
    let g = &mut w.scouting.grades;
    g.classes.retain(|c| c.year != year);
    let programs: Vec<ProgramClass> = classes
        .iter()
        .enumerate()
        .map(|(r, (j, men))| ProgramClass {
            program: *j as u16,
            rank: r as u16 + 1,
            men: men.iter().map(|&(id, stars)| Signee { id, stars, worth: 0.0 }).collect(),
            later: None,
        })
        .collect();
    if !programs.is_empty() {
        g.classes.push(SignedClass { year, programs, reranked: false });
    }
}

/// A class's score the way the services score one: its best men count
/// most, each further one less (`class_rank::weighed`).
fn class_score(men: &[Signee]) -> f64 {
    crate::world::class_rank::weighed(men.iter().map(|s| s.worth as f64).collect())
}

/// Four years on: the services re-rank a recruiting class by what it became.
fn rerank(w: &mut World, year: i32) {
    let Some(k) = w.scouting.grades.classes.iter().position(|c| c.year == year && !c.reranked) else { return };
    refresh(w);
    let c = &mut w.scouting.grades.classes[k];
    let scores: Vec<f64> = c.programs.iter().map(|p| class_score(&p.men)).collect();
    let r = ranks(&scores);
    for (p, &x) in c.programs.iter_mut().zip(&r) {
        p.later = Some(x);
    }
    c.reranked = true;
    rerank_news(w, k);
}

fn rerank_news(w: &mut World, k: usize) {
    let c = &w.scouting.grades.classes[k];
    let year = c.year;
    if c.programs.len() < 4 {
        return;
    }
    let d = day_after(w);
    let mut by: Vec<&ProgramClass> = c.programs.iter().collect();
    by.sort_by_key(|p| p.later);
    let name = |j: u16| w.program_name(j as usize).to_string();
    let top: Vec<String> =
        by.iter().take(3).map(|p| format!("{} ({} on signing day)", name(p.program), ord(p.rank as u32))).collect();
    let mut text = format!(
        "Four years on, the services re-rank the {year} recruiting class: 1. {}, 2. {}, 3. {}.",
        top[0], top[1], top[2]
    );
    if let Some(first) = c.programs.iter().find(|p| p.rank == 1)
        && first.later != Some(1)
    {
        text.push_str(&format!(
            " Signing day's No. 1 class, {}, is now {}.",
            possessive(&name(first.program)),
            ord(first.later.unwrap_or(0) as u32)
        ));
    }
    // The find of the class: the most a low-starred man became.
    let mut finds: Vec<(f64, u16, u32, u8)> = c
        .programs
        .iter()
        .flat_map(|p| p.men.iter().filter(|s| s.stars <= 3).map(move |s| (s.worth as f64, p.program, s.id, s.stars)))
        .collect();
    finds.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.2.cmp(&b.2)));
    let mut person: Option<(u32, String)> = None;
    if let Some(&(v, j, id, stars)) = finds.first()
        && v > 0.0
        && let Some(i) = super::place(w, id)
    {
        let p = &w.people[i];
        let star = match stars {
            3 => "a three-star",
            2 => "a two-star",
            _ => "an unrated kid",
        };
        let went = p
            .pro
            .as_ref()
            .and_then(|c| c.draft)
            .filter(|x| x.0 <= w.year)
            .map_or(String::new(), |x| format!(", went in round {}", x.1));
        text.push_str(&format!(" The find of the class: {}, {star} who signed with {}{went}.", p.name, name(j)));
        person = Some((id, p.name.clone()));
    }
    let mut e = Event::new(d, Level::Recruiting, Kind::News, Loudness::Medium, text);
    for p in by.iter().take(3) {
        e = e.school_link(p.program as usize, &name(p.program));
    }
    if let Some((id, n)) = &person {
        e = e.person(*id, n);
    }
    let n = c.programs.len();
    let mine = w
        .seat
        .filter(|s| s.level == Level::College)
        .and_then(|s| s.program)
        .and_then(|j| c.programs.iter().find(|p| p.program as usize == j).map(|p| (j, p.rank, p.later)));
    w.calendar.post(e);
    if let Some((j, then, Some(now))) = mine {
        let text = format!(
            "Four years on, the services re-rank your {year} class {} of {n}; it was {} on signing day.",
            ord(now as u32),
            ord(then as u32)
        );
        w.calendar.post(Event::new(d, Level::Recruiting, Kind::News, Loudness::Small, text).program(j));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn man(id: u32, pick: u16, club: u16) -> Man {
        Man { id, pick, club, worth: 0.0, redraft: None }
    }

    #[test]
    fn a_class_taken_where_the_board_had_it_scores_even() {
        // Two clubs, two picks each, every man where the board had him.
        let men = vec![man(1, 1, 0), man(2, 2, 1), man(3, 3, 0), man(4, 4, 1)];
        let at = vec![1.0, 2.0, 3.0, 4.0];
        let s = class_scores(&men, &at);
        // Value over the picks is nothing; only the talent added differs.
        let got0 = chart(1.0) + chart(3.0);
        let got1 = chart(2.0) + chart(4.0);
        let mean = (got0 + got1) / 2.0;
        assert!((s[0].1 - TALENT * (got0 - mean)).abs() < 1e-9);
        assert!((s[1].1 - TALENT * (got1 - mean)).abs() < 1e-9);
    }

    #[test]
    fn the_late_find_lifts_his_class() {
        // Club 1's pick 4 is the board's best man: its class scores higher.
        let men = vec![man(1, 1, 0), man(2, 2, 1), man(3, 3, 0), man(4, 4, 1)];
        let s = class_scores(&men, &[2.0, 3.0, 4.0, 1.0]);
        assert!(s[1].1 > s[0].1);
    }

    #[test]
    fn letters_curve_around_the_middle() {
        let scores: Vec<f64> = (0..32).map(|k| k as f64).collect();
        let l = letters(&scores, WEEKEND_MID, WEEKEND_STEP, 0.0, WEEKEND_FLOOR);
        // The best class gets an A grade, the worst no lower than the floor.
        assert!(l[31] <= 2);
        assert!(l[0] <= WEEKEND_FLOOR && l[0] >= 7);
        // The middle sits at a B.
        assert!((l[15] as i32 - 4).abs() <= 1);
        // Even scores are all the middle letter.
        assert!(letters(&[3.0; 5], LATER_MID, LATER_STEP, 0.0, 12).iter().all(|&x| x == 5));
    }

    #[test]
    fn ties_share_their_places() {
        assert_eq!(places_of(&[5.0, 9.0, 5.0, 1.0]), vec![2.5, 1.0, 2.5, 4.0]);
        assert_eq!(ranks(&[5.0, 9.0, 1.0]), vec![2, 1, 3]);
    }

    #[test]
    fn a_class_score_counts_its_best_most() {
        let s = |v: &[f32]| class_score(&v.iter().map(|&w| Signee { id: 0, stars: 3, worth: w }).collect::<Vec<_>>());
        assert!(s(&[30.0, 0.0]) > s(&[15.0, 15.0]) - 1e-9);
        assert_eq!(s(&[]), 0.0);
    }

    #[test]
    fn ordinals_read_right() {
        assert_eq!(ord(1), "1st");
        assert_eq!(ord(12), "12th");
        assert_eq!(ord(22), "22nd");
        assert_eq!(ord(113), "113th");
    }
}
