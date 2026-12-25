//! Facts to a recruit or a transfer in a typed line (live talks lane 10,
//! LT2 and LT3; the talk facts design, sections 6 and 14; the promise
//! design, sections 9 and 11). Each is looked up where he would look: the
//! public record (your titles, your last season, your draft picks), the
//! public roster at his spot (who comes back, who leaves) and, on its day,
//! the money (your offer, at signing or on his decision day).
//!
//! - **True**: it counts what the option it landed on counts, and nothing
//!   more.
//! - **False, and he can check it as you say it** (your picks, your titles,
//!   your record, the room at his spot): never saved. He knows, so the
//!   point you made adds nothing to your case, the oversell costs its 0.006
//!   (`case::OVERSELL`) and your name on the trail drops a little
//!   (`CAUGHT_TRAIL`): `landed`.
//! - **False, and he can only check it on a day** (a NIL number at
//!   signing): a lie, saved with that day. Found out, it costs what a
//!   broken promise costs, scaled by his belief, once he is yours: his
//!   trust and his mood, which raise his portal lean (`due`, then
//!   `truth::judge`). If he goes elsewhere he never sees it.
//! - **Where he will stand** ("you'll start day one"): a promise about
//!   what he'll see, never a fact. It marks "later" and lands on the
//!   promise it means (`pitch::typed_promise`).
//! - Anything the game can't place reads `Unknown` and counts for nothing.
//!
//! A typed fact only ever takes away: the conversation's math (what a
//! point adds, the case's cap, the AI staffs' one step) is never touched.
//! A claim in your favour that understates the truth ("we've had a few
//! guys drafted" with twelve) is true.

use super::roster;
use crate::calendar::Date;
use crate::world::folk::case::{self, Case};
use crate::world::folk::claims::truth::{STANDING, Stated, Truth};
use crate::world::folk::claims::{self, Ear, Kind};
use crate::world::folk::scene::{Kind as Scenes, Scene};
use crate::world::folk::{Name, Team, facts, person};
use crate::world::front_office::portal;
use crate::world::{Stage, World};

/// Your name on the trail drops this much when a recruit catches a false
/// thing as you say it (word gets around). A broken promise costs 0.08 of
/// a name; this is a quarter of that. Proposed, not confirmed.
pub const CAUGHT_TRAIL: f32 = 0.02;

/// A money figure counts as true up to this much over your real offer
/// (people round). Proposed, not confirmed.
pub const MONEY_SLACK: f64 = 0.10;

/// A saved lie to a recruit who has signed with you but not arrived is
/// looked at again this many days on. Proposed, not confirmed.
pub const ARRIVAL_CHECK_DAYS: i32 = 7;

/// What checking a fact finds, and the day he can see it when that is
/// not today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub truth: Truth,
    pub sees: Option<Date>,
}

impl Found {
    fn now(truth: Truth) -> Found {
        Found { truth, sees: None }
    }
    const UNKNOWN: Found = Found { truth: Truth::Unknown, sees: None };
}

/// The recruit or transfer a talk is with, and your program: (his place
/// in the people, his id, the program, a transfer).
pub fn who(w: &World, s: &Scene) -> Option<(usize, u32, usize, bool)> {
    let transfer = match s.kind {
        Scenes::PortalCall | Scenes::PortalVisit => true,
        Scenes::HomeVisit
        | Scenes::RecruitCall
        | Scenes::RecruitMessage
        | Scenes::FamilyCall
        | Scenes::OfficialTalk => false,
        _ => return None,
    };
    let id = s.a as u32;
    let i = person(w, id)?;
    let j = s.b as usize;
    (j < w.programs.len()).then_some((i, id, j, transfer))
}

pub fn check(w: &World, s: &Scene, stated: &Stated) -> Truth {
    read(w, s, stated).truth
}

/// Checks one typed fact in a talk with a recruit or a transfer.
pub fn read(w: &World, s: &Scene, f: &Stated) -> Found {
    let Some((i, id, j, transfer)) = who(w, s) else { return Found::UNKNOWN };
    let v = f.value.to_lowercase();
    if STANDING.contains(&f.kind.as_str()) && (f.about.is_none() || f.about == Some(id)) {
        // Who comes back at his spot: the public roster, whether the ear
        // tags it as about the room or about him (what it means for him).
        // It was read as where he'd stand, a promise of a role (lane WA3).
        if let Some(t) = room(w, i, j, &v) {
            return Found::now(t);
        }
        // Words that shut him out of the place ("you won't start as a
        // freshman", "behind two juniors") are a hard truth about his role,
        // checked on the room at his spot as he can see it: never a promise
        // of a start (talk arguments item 8). With men about his level
        // ahead of him it is your judgement, which he can't check.
        if shut_out(&v) {
            return crate::world::folk::pitch::place(w, s).map_or(Found::UNKNOWN, |x| Found::now(truth(x)));
        }
        // Where he will stand is a promise about what he'll see.
        return Found::now(Truth::Later);
    }
    let his = f.about.is_none() || f.about == Some(id);
    match f.kind.as_str() {
        "record" => record(w, i, j, &v).map_or(Found::UNKNOWN, Found::now),
        "nil_amount" | "money" if his => money(w, i, j, transfer, &v),
        "status" => f.about.and_then(|a| status(w, i, j, a, &v)).map_or(Found::UNKNOWN, Found::now),
        // His own standing, which he knows as well as anyone (talk
        // arguments item 2): his offers, his ranking, his own season. Who
        // is after him is the same record (the schools that offered him
        // and the ones in touch), whichever of the two words the ear put
        // on it.
        "offers" if his && !transfer => offers(w, i, id, j, &v).map_or(Found::UNKNOWN, Found::now),
        "interest" if his && !transfer => after_him(w, i, id, j, &v).map_or(Found::UNKNOWN, Found::now),
        "ranking" if his => ranking(w, i, &v).map_or(Found::UNKNOWN, Found::now),
        "stat" if his && !transfer => season(w, i, &v).map_or(Found::UNKNOWN, Found::now),
        // Your program's record with young men at his spot: the public box
        // scores.
        "young_players" => young(w, i, j, &v).map_or(Found::UNKNOWN, Found::now),
        _ => Found::UNKNOWN,
    }
}

/// A recruit you talk about with someone else (talk arguments lane WA5):
/// his ranking, his offers, his own season, as he would check them.
pub(super) fn about(w: &World, i: usize, j: usize, kind: &str, v: &str) -> Option<Truth> {
    match kind {
        "ranking" => ranking(w, i, v),
        "offers" => offers(w, i, w.people[i].player.id, j, v),
        "stat" => season(w, i, v),
        _ => None,
    }
}

/// Words that shut a recruit out of the place a standing claim names: a
/// "not" ("won't start"), a man ahead of him, a redshirt, a backup's job,
/// or a drop down the room (`truth::DEMOTION`). Proposed, not confirmed.
pub fn shut_out(v: &str) -> bool {
    let t = tokens(&v.to_lowercase());
    let no = t.iter().any(|x| {
        matches!(x.as_str(), "not" | "never" | "cannot" | "behind" | "redshirt" | "backup") || x.ends_with("n't")
    });
    no || crate::world::folk::claims::truth::demotion(v)
}

/// The words of a fact, lower case, letters and digits only.
pub(super) fn tokens(v: &str) -> Vec<String> {
    v.split(|c: char| !(c.is_ascii_alphanumeric() || c == '\'' || c == ','))
        .map(|x| x.trim_matches([',', '\'']).to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// A count said in digits or words ("three", "12"), never "a" or "no".
pub(super) fn count_in(t: &[String]) -> Option<f64> {
    t.iter().find_map(|x| {
        if let Some(k) = WORDS.iter().position(|n| n == x) {
            return (k > 0).then_some(k as f64);
        }
        match x.as_str() {
            "couple" => Some(2.0),
            "dozen" => Some(12.0),
            // "40th", "1st"
            _ => x.trim_end_matches(['s', 't', 'n', 'd', 'r', 'h']).replace(',', "").parse::<f64>().ok(),
        }
    })
}

pub(super) fn truth(b: bool) -> Truth {
    if b { Truth::True } else { Truth::False }
}

/// A level of college football a fact names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    PowerFour,
    Fbs,
    Fcs,
    /// Division II, the NAIA, Division III and junior college.
    Below,
}

impl Level {
    fn holds(self, w: &World, k: usize) -> bool {
        use crate::world::data::Division;
        let p = &w.programs[k];
        match self {
            Level::PowerFour => p.division == Division::FBS && p.power_four(),
            Level::Fbs => p.division == Division::FBS,
            Level::Fcs => p.division == Division::FCS,
            Level::Below => !matches!(p.division, Division::FBS | Division::FCS),
        }
    }
}

/// The levels a fact names, highest first.
fn levels(t: &[String]) -> Vec<Level> {
    let has = |x: &str| t.iter().any(|y| y == x);
    let pair = |a: &str, b: &[&str]| t.windows(2).any(|p| p[0] == a && b.contains(&p[1].as_str()));
    let mut out = Vec::new();
    if has("p4")
        || has("p5")
        || has("sec")
        || has("acc")
        || pair("power", &["four", "4", "five", "5", "conference"])
        || pair("big", &["ten", "12", "twelve"])
    {
        out.push(Level::PowerFour);
    }
    if has("fbs") || has("d1") || pair("i", &["a"]) || pair("division", &["i", "1", "one"]) {
        out.push(Level::Fbs);
    }
    if has("fcs") || pair("i", &["aa"]) || pair("1", &["aa"]) {
        out.push(Level::Fcs);
    }
    if has("d2")
        || has("d3")
        || has("naia")
        || has("juco")
        || pair("division", &["ii", "iii", "2", "3", "two", "three"])
        || pair("junior", &["college"])
    {
        out.push(Level::Below);
    }
    out
}

/// Every school that has offered him: the last stage's offers and the
/// early ones.
fn his_offers(w: &World, i: usize) -> Vec<usize> {
    let p = &w.people[i];
    let mut out = p.cal.offers.clone();
    for &(k, _) in &p.cal.early_offers {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// Words that name a school's offer however a coach says it: a
/// scholarship, a spot or a place on its team, promised to him.
const OFFER_WORDS: [&str; 6] = ["offer", "scholarship", "spot", "place", "promis", "committable"];

/// His offers, which he knows (talk arguments item 2): yours the only one
/// at a level ("the only FBS school"), yours at a level above every other
/// ("an FBS offer, the rest FCS"), the rest all at a level, none at a
/// level, or a count. A count is his offers that many, yours included
/// unless the words say "other".
fn offers(w: &World, i: usize, id: u32, j: usize, v: &str) -> Option<Truth> {
    let all = his_offers(w, i);
    let yours = all.contains(&j) || crate::world::front_office::college::offered_here(w, id);
    schools_said(w, j, all, yours, v)
}

/// Who is after him, which he knows as well as his offers (the real-model
/// replays, 2026-12-11: "the only FBS school that's promising him a spot"
/// read as interest in him). Words that name an offer (a scholarship, a
/// spot or a place promised him) are a claim on his offers; any other way
/// of saying a school wants him is a claim on every school that offered
/// him or has been in touch (a visit, a coach at his school, a home
/// visit), yours among them since you're talking to him. Said the same
/// ways as his offers.
fn after_him(w: &World, i: usize, id: u32, j: usize, v: &str) -> Option<Truth> {
    if OFFER_WORDS.iter().any(|x| v.contains(x)) {
        return offers(w, i, id, j, v);
    }
    let mut all = his_offers(w, i);
    for &(k, ..) in &w.people[i].cal.visits {
        if !all.contains(&k) {
            all.push(k);
        }
    }
    schools_said(w, j, all, true, v)
}

/// A fact about the schools after him (`all`, yours `j` among them when
/// `yours`), as `offers` reads it.
fn schools_said(w: &World, j: usize, all: Vec<usize>, yours: bool, v: &str) -> Option<Truth> {
    let t = tokens(v);
    let has = |x: &str| t.iter().any(|y| y == x);
    let lv = levels(&t);
    // "Nobody else at this level": your own.
    let same = lv.is_empty() && ["this level", "our level", "his level"].iter().any(|x| v.contains(x));
    let at = |k: usize| match lv.first() {
        Some(l) => l.holds(w, k),
        None => !same || w.programs[k].division == w.programs[j].division,
    };
    let others: Vec<usize> = all.into_iter().filter(|&k| k != j).collect();
    let other = has("other") || has("others") || has("else") || has("rest");
    // Two levels: yours at the higher, every other below it.
    if lv.len() >= 2 {
        return Some(truth(lv[0].holds(w, j) && !others.iter().any(|&k| lv[0].holds(w, k))));
    }
    if has("only") || has("lone") || has("sole") || v.contains("nobody else") || v.contains("no one else") {
        return Some(truth(!others.iter().any(|&k| at(k))));
    }
    let n_others = others.iter().filter(|&&k| at(k)).count();
    let n_all = n_others + usize::from(yours && at(j));
    if has("no") || has("none") || has("zero") || v.contains("not a single") {
        return Some(truth(if other { n_others == 0 } else { n_all == 0 }));
    }
    // A count, never a level's own number ("Big 12", "Division 1").
    let counted: Vec<String> = t
        .iter()
        .enumerate()
        .filter(|(k, _)| k.checked_sub(1).is_none_or(|k| !["big", "power", "pac", "division"].contains(&t[k].as_str())))
        .map(|(_, x)| x.clone())
        .collect();
    if let Some(n) = count_in(&counted) {
        return Some(truth(n as usize == if other { n_others } else { n_all }));
    }
    // "His other offers are (all) FCS".
    if (has("all") || has("every") || other) && !lv.is_empty() && !others.is_empty() {
        return Some(truth(others.iter().all(|&k| at(k))));
    }
    None
}

/// His ranking with the services, which he knows (talk arguments item 2):
/// unranked, his stars, or his place in his class nationally (or at his
/// position, when the words name it): "top 100" is true at 100 or better,
/// a place within a tenth of it (two places at least).
fn ranking(w: &World, i: usize, v: &str) -> Option<Truth> {
    let p = &w.people[i];
    let t = tokens(v);
    let unranked =
        ["unranked", "not ranked", "no stars", "no star", "isn't ranked", "not rated", "unrated", "zero stars"];
    if unranked.iter().any(|x| v.contains(x)) {
        return Some(truth(p.stars == 0));
    }
    if let Some(k) = t.iter().position(|x| x == "star" || x == "stars")
        && let Some(n) = k.checked_sub(1).and_then(|k| count_in(&t[k..k + 1]))
    {
        return Some(truth(f64::from(p.stars) == n));
    }
    let n = count_in(&t)?;
    let ranks = crate::world::scouting::services::class_ranks(w, p.class_of)?;
    let pos = p.player.position;
    let at_spot = v.contains("position") || spot_named(v, pos);
    let mut place = 0usize;
    let mut rank = None;
    for &x in &ranks.ids {
        let Some(k) = person(w, x) else { continue };
        if at_spot && w.people[k].player.position != pos {
            continue;
        }
        place += 1;
        if x == p.player.id {
            rank = Some(place as f64);
            break;
        }
    }
    let Some(r) = rank else { return Some(Truth::False) };
    if t.iter().any(|x| x == "top") {
        return Some(truth(r <= n));
    }
    Some(truth((r - n).abs() <= (n / 10.0).max(2.0)))
}

/// Whether the words name his position ("corners", "a quarterback").
pub(super) fn spot_named(v: &str, pos: crate::positions::Position) -> bool {
    use crate::positions::Position as P;
    let words: &[&str] = match pos {
        P::QB => &["quarterback", "qb"],
        P::RB => &["running back", "tailback", "rb"],
        P::WR => &["receiver", "wideout", "wr"],
        P::TE => &["tight end", "te"],
        P::OT => &["tackle", "offensive line", "lineman", "linemen", "ot"],
        P::IOL => &["guard", "center", "offensive line", "lineman", "linemen", "iol"],
        P::EDGE => &["edge", "defensive end", "pass rusher", "de"],
        P::DT => &["defensive tackle", "nose", "dt", "defensive line"],
        P::LB => &["linebacker", "lb"],
        P::CB => &["corner", "cornerback", "defensive back", "cb", "db"],
        P::S => &["safety", "safeties", "defensive back", "db"],
        P::K => &["kicker"],
        P::P => &["punter"],
        P::LS => &["snapper"],
    };
    let t = tokens(v);
    words.iter().any(|x| {
        if x.contains(' ') { v.contains(x) } else { t.iter().any(|y| y == x || y.trim_end_matches('s') == *x) }
    })
}

/// His own last high school season, which he knows (talk arguments item
/// 2): the number said against his line. Under it is modesty; over it by
/// more than a tenth (and one) is false.
fn season(w: &World, i: usize, v: &str) -> Option<Truth> {
    use crate::positions::Position as P;
    use crate::world::hs_year::HsStat as S;
    let p = &w.people[i];
    let line = p.hs_lines.iter().max_by_key(|l| l.year)?;
    let t = tokens(v);
    let has = |x: &str| t.iter().any(|y| y.starts_with(x));
    let run = has("rush") || has("run") || has("ground");
    let pass = has("pass") || has("throw") || has("threw");
    let rec = has("receiv") || has("catch");
    let pos = p.player.position;
    let by_pos = |qb: S, rb: S, wr: S| match pos {
        P::QB => Some(qb),
        P::RB => Some(rb),
        P::WR | P::TE => Some(wr),
        _ => None,
    };
    let stat = if has("sack") {
        Some(S::Sacks)
    } else if has("tfl") || v.contains("for loss") {
        Some(S::Tfl)
    } else if has("tackle") {
        Some(S::Tackles)
    } else if has("interception") || has("pick") {
        Some(if pos == P::QB { S::Int } else { S::Ints })
    } else if has("yard") {
        if run {
            Some(S::RushYds)
        } else if pass {
            Some(S::PassYds)
        } else if rec {
            Some(S::RecYds)
        } else {
            by_pos(S::PassYds, S::RushYds, S::RecYds)
        }
    } else if has("touchdown") || has("td") {
        if run {
            Some(S::RushTd)
        } else if pass {
            Some(S::PassTd)
        } else if rec {
            Some(S::RecTd)
        } else {
            by_pos(S::PassTd, S::RushTd, S::RecTd)
        }
    } else if has("reception") || has("catches") {
        Some(S::Rec)
    } else if has("carries") {
        Some(S::Rush)
    } else {
        None
    }?;
    let n = count_in(&t)?;
    let real = line.get(stat);
    Some(truth(n <= real * 1.1 + 1.0))
}

/// Your program's record with young men at his spot, as the box scores show
/// it (talk arguments item 2): first- and second-year men at his position
/// on your roster who started or played in your last season. "We play young
/// guys" is true when one did, false when young men were there and none
/// played; a count is true up to the number who did (who started, when the
/// words say start); "young guys wait their turn here" is true when none
/// did. Nothing to judge by (no season on the record, no young men at his
/// spot) can't be checked.
fn young(w: &World, i: usize, j: usize, v: &str) -> Option<Truth> {
    young_at(w, j, w.people[i].player.position, Some(i), v)
}

/// The same read at a position, leaving out the man it is said to (your
/// player's own talks, talk arguments lane WA4, read the same record).
pub(super) fn young_at(
    w: &World,
    j: usize,
    pos: crate::positions::Position,
    except: Option<usize>,
    v: &str,
) -> Option<Truth> {
    let last = w.programs[j].seasons.last()?.year;
    // Who plays young men is the head coach's call. Last season's box
    // scores say how the staff before him did it, not how he will: a new
    // coach's "true freshmen play here" is his plan, which no record can
    // check yet (Cain's South Carolina call, 2026-12-13). Words that name a
    // past season ("last year") are about that record, whoever ran it.
    if !his_record(w, j, last) && !past_named(v) {
        return None;
    }
    let (_, young, started, played) = young_record(w, j, pos, except)?;
    let t = tokens(v);
    let waits = [
        "wait their turn",
        "wait your turn",
        "don't play",
        "doesn't play",
        "won't play",
        "never play",
        "rarely play",
        "sit and learn",
    ];
    if waits.iter().any(|x| v.contains(x)) {
        return Some(truth(played == 0));
    }
    if let Some(n) = count_in(&t) {
        let real = if t.iter().any(|x| x.starts_with("start")) { started } else { played };
        return Some(truth(n as usize <= real));
    }
    if young == 0 {
        return None;
    }
    Some(truth(played > 0))
}

/// The program's last season with young men at a spot: the season, its
/// freshmen and sophomores there (leaving out `except`), how many of them
/// started and how many played.
pub(super) fn young_record(
    w: &World,
    j: usize,
    pos: crate::positions::Position,
    except: Option<usize>,
) -> Option<(i32, usize, usize, usize)> {
    use crate::player::PlayingTime as T;
    let last = w.programs[j].seasons.last()?.year;
    let young: Vec<usize> = w.programs[j]
        .roster
        .iter()
        .copied()
        .filter(|&k| {
            let q = &w.people[k];
            Some(k) != except
                && q.player.position == pos
                && matches!(crate::world::eligibility::school_year(q, last), 1 | 2)
        })
        .collect();
    let role = |k: &usize| w.people[*k].last_role;
    let started = young.iter().filter(|k| role(k) == Some(T::Starter)).count();
    let played = young.iter().filter(|k| matches!(role(k), Some(T::Starter | T::Rotation))).count();
    Some((last, young.len(), started, played))
}

/// Whether the program's head coach ran its season `last`: hired before
/// it or during it. A program with no head coach on file keeps its own
/// record.
fn his_record(w: &World, j: usize, last: i32) -> bool {
    let Some(c) = w.programs[j].head_coach.filter(|&c| c < w.coaches.len()) else { return true };
    w.coaches[c].job.is_none_or(|job| job.first_season() <= last)
}

/// Words that name a season gone by: "last year", "last season", "in
/// 2036", "the past few years".
fn past_named(v: &str) -> bool {
    let t = tokens(v);
    let pair = |a: &str, b: &[&str]| t.windows(2).any(|p| p[0] == a && b.contains(&p[1].as_str()));
    pair("last", &["year", "season", "fall", "years", "seasons"])
        || pair("past", &["year", "season", "years", "seasons", "few"])
        || t.iter().any(|x| x.len() == 4 && x.parse::<i32>().is_ok_and(|y| (1950..2200).contains(&y)))
        || t.iter().any(|x| matches!(x.as_str(), "started" | "played" | "was" | "were" | "had"))
}

/// The public record: national and conference titles, a season's record
/// (last season's, or the one the words name), draft picks (every pick on
/// the program's record, the most a coach could mean), first-rounders.
/// Each fact in the words is checked on its own (`roster::each_part`).
fn record(w: &World, i: usize, j: usize, v: &str) -> Option<Truth> {
    // The team's own line, games, polls and class: the public record he
    // reads too.
    if let Some(t) = super::team::line(w, Team::College(j), None, v) {
        return Some(t);
    }
    let rows = facts::seasons(w, Team::College(j), usize::MAX);
    let now = facts::record_now(w, Team::College(j));
    let said = roster::Said::of(w, v);
    roster::each_part(v, |part| {
        if let Some((won, lost)) = win_loss(part) {
            // Overall: a split (in the conference, at home) is no row's.
            if roster::split_record(part) {
                return None;
            }
            let (wins, losses, ..) = said.row(w, &rows)?;
            // A better record than the real one is false; a worse one is
            // modesty.
            return Some(if won > wins || (won == wins && lost < losses) { Truth::False } else { Truth::True });
        }
        if let Some(t) = roster::wins(w, &rows, now, said, part, true) {
            return Some(t);
        }
        if let Some(t) = roster::title_won(w, j, &rows, said, part) {
            return Some(t);
        }
        // Picks at his spot (talk arguments item 2): the fact sheet's ten
        // years of them.
        titles_and_picks(w, j, &said.counts(part), || {
            spot_named(part, w.people[i].player.position).then(|| {
                let sheet = claims::recruit(w, i, j, Ear::Himself);
                sheet
                    .get(Kind::PicksAtPosition)
                    .and_then(|pt| pt.get("picks"))
                    .and_then(|x| x.parse().ok())
                    .unwrap_or(0.0)
            })
        })
    })
}

/// The public record past a season's wins: national and conference
/// titles, draft picks (every pick on the program's record, the most a
/// coach could mean), first-rounders, and picks at a spot when the words
/// name it (`at_spot`: the caller's count there, or none when the words
/// name no spot). A count over the real one is false; under it is modesty.
pub(super) fn titles_and_picks(w: &World, j: usize, v: &str, at_spot: impl FnOnce() -> Option<f64>) -> Option<Truth> {
    let p = &w.programs[j];
    let n = number(v)?;
    let has = |x: &[&str]| x.iter().any(|k| v.contains(k));
    let truth = if has(&["first round", "first-round", "1st round", "first rounder", "first-rounder"]) {
        p.draft_picks.iter().filter(|x| x.1 == 1).count() as f64
    } else if has(&["draft", "pick", "nfl", "pros", "the league"]) {
        at_spot().unwrap_or(p.draft_picks.len() as f64)
    } else if has(&["conference"]) {
        p.conference_titles as f64
    } else if has(&["national", "title", "championship", "natty", "ring"]) {
        p.titles as f64
    } else {
        return None;
    };
    Some(if n > truth { Truth::False } else { Truth::True })
}

/// A money figure: your offer to him, checked on the day the money is
/// real (signing; a transfer's decision day). Under it is true; over it
/// by more than `MONEY_SLACK` is a lie he sees that day.
fn money(w: &World, i: usize, j: usize, transfer: bool, v: &str) -> Found {
    let Some(n) = dollars(v) else { return Found::UNKNOWN };
    let offer = if transfer { portal::place(w, i, j).1 } else { crate::world::recruiting::offer_money(w, j, i) };
    if n <= offer * (1.0 + MONEY_SLACK) + 1000.0 {
        // True, but he only sees it on its day: until then it rests on his
        // trust in you (talk arguments item 2).
        Found { truth: Truth::True, sees: Some(money_day(w, i, transfer)) }
    } else {
        Found { truth: Truth::False, sees: Some(money_day(w, i, transfer)) }
    }
}

/// The day the money is real for him: a transfer's decision day, else the
/// next signing date (the early period, then signing day).
pub fn money_day(w: &World, i: usize, transfer: bool) -> Date {
    if transfer && let Some(e) = w.people[i].cal.portal.filter(|e| !e.on_hold() && e.decide_by >= w.today) {
        return e.decide_by;
    }
    let y = &w.dates;
    [y.early_signing, Some(y.signing_day)]
        .into_iter()
        .flatten()
        .find(|&d| d >= w.today)
        .unwrap_or(y.signing_day.add(364))
}

/// Someone on your roster leaving (graduating, gone to the draft) or
/// staying, said of him by name: the public roster.
fn status(w: &World, i: usize, j: usize, about: u32, v: &str) -> Option<Truth> {
    let k = person(w, about)?;
    let p = &w.people[k];
    if p.stage != Stage::College || p.college != Some(j) || k == i {
        return None;
    }
    let going = ["leav", "graduat", "gone", "declar", "moving on", "last year", "his last", "out of eligibility"];
    let staying = ["coming back", "returning", "staying", "back next"];
    let says_going = going.iter().any(|x| v.contains(x));
    let says_staying = staying.iter().any(|x| v.contains(x));
    if says_going == says_staying {
        return None;
    }
    Some(if says_going == facts::leaving(w, k) { Truth::True } else { Truth::False })
}

/// How many come back at his spot, said as a number ("only one guy coming
/// back at corner"): the fact sheet's room. Fewer than really stay is
/// false; that many or more is true.
fn room(w: &World, i: usize, j: usize, v: &str) -> Option<Truth> {
    let t = tokens(v);
    let back = ["back", "return", "returns", "returning", "returner", "returners", "staying", "stay", "stays"];
    if !t.iter().any(|x| back.contains(&x.as_str())) {
        return None;
    }
    let sheet = claims::recruit(w, i, j, Ear::Himself);
    let p = sheet.get(Kind::Room)?;
    let staying: f64 = p.get("staying")?.parse().ok()?;
    // "Both", or the starters with no number ("our starting corners come
    // back"): a fact about the room all the same (lane WA3's replays read
    // "both of our starting corners come back" as a promise of a start).
    let n = match number(v).or_else(|| t.iter().any(|x| x == "both").then_some(2.0)) {
        Some(n) => n,
        None if v.contains("start") => p.get("starters")?.parse().ok()?,
        None => return None,
    };
    Some(if n < staying { Truth::False } else { Truth::True })
}

/// A record said as wins and losses ("11-2", "eleven and two").
pub(super) fn win_loss(v: &str) -> Option<(u32, u32)> {
    let t: Vec<&str> = v.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).filter(|x| !x.is_empty()).collect();
    for x in &t {
        if let Some((a, b)) = x.split_once('-')
            && let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>())
            && a + b <= 20
        {
            return Some((a, b));
        }
    }
    for k in 0..t.len().saturating_sub(2) {
        if t[k + 1] == "and"
            && let (Some(a), Some(b)) = (word_number(t[k]), word_number(t[k + 2]))
            && a + b <= 20.0
        {
            return Some((a as u32, b as u32));
        }
    }
    None
}

const WORDS: [&str; 21] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];

pub(super) fn word_number(x: &str) -> Option<f64> {
    if let Some(k) = WORDS.iter().position(|&n| n == x) {
        return Some(k as f64);
    }
    match x {
        "no" | "none" | "nobody" | "nothing" => Some(0.0),
        "a" | "an" | "single" | "lone" => Some(1.0),
        "couple" | "pair" => Some(2.0),
        "dozen" => Some(12.0),
        "thirty" => Some(30.0),
        "forty" => Some(40.0),
        "fifty" => Some(50.0),
        _ => x.trim_end_matches(['.', ',']).replace(',', "").parse::<f64>().ok(),
    }
}

/// The first count in the words: digits or a number word.
pub fn number(v: &str) -> Option<f64> {
    v.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == ','))
        .filter(|x| !x.is_empty())
        .find_map(|x| word_number(x.trim_end_matches(['.', ','])))
}

/// A money figure in the words: "$250,000", "250k", "a quarter million",
/// "1.2 million", "half a million".
pub fn dollars(v: &str) -> Option<f64> {
    let v = v.to_lowercase().replace(',', "");
    let t: Vec<&str> = v.split(|c: char| c.is_whitespace() || c == '$').filter(|x| !x.is_empty()).collect();
    let scale = |s: &str| match s.trim_end_matches(['.', ',']) {
        "k" | "thousand" | "grand" => Some(1e3),
        "m" | "mil" | "million" | "millions" => Some(1e6),
        _ => None,
    };
    for (k, x) in t.iter().enumerate() {
        let x = x.trim_end_matches(['.', ',']);
        let (digits, tail) = x.split_at(x.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(x.len()));
        let base = match digits.parse::<f64>() {
            Ok(n) => n,
            Err(_) => match x {
                "half" => 0.5,
                "quarter" => 0.25,
                _ => match word_number(x) {
                    Some(n) if n > 1.0 => n,
                    _ => continue,
                },
            },
        };
        let mult = scale(tail).or_else(|| {
            t.get(k + 1).and_then(|n| scale(n)).or_else(|| match t.get(k + 1) {
                Some(&"a") => t.get(k + 2).and_then(|n| scale(n)),
                _ => None,
            })
        });
        match mult {
            Some(m) => return Some(base * m),
            None if !digits.is_empty() && tail.is_empty() && base >= 1000.0 => return Some(base),
            None => {}
        }
    }
    None
}

// ---------------------------------------------------------------------------
// After a typed line lands.

/// What a talk's case held before a typed line landed, so a point he
/// caught as false can add nothing.
#[derive(Clone, Copy, Debug)]
pub struct Before {
    case: Option<Case>,
}

pub(crate) fn before(w: &World, s: &Scene) -> Option<Before> {
    let (i, id, j, transfer) = who(w, s)?;
    let case = if transfer { portal::case_of(w, id).copied() } else { case::of(&w.people[i], j).copied() };
    Some(Before { case })
}

/// A typed line has landed in a talk with a recruit or a transfer: a false
/// thing he can check now costs what it costs, at most once a line; one he
/// can only check on a day is saved as a lie with that day.
pub(crate) fn landed(w: &mut World, id: u32, facts: &[Stated], before: Before) {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id).cloned() else { return };
    let Some((i, him, j, transfer)) = who(w, &s) else { return };
    let mut caught = false;
    for f in facts {
        let found = read(w, &s, f);
        if found.truth != Truth::False {
            continue;
        }
        match found.sees {
            None => caught = true,
            Some(day) => {
                let lie = claims::Lie {
                    to: crate::world::folk::talks::PromiseTo::Player(him),
                    fact: f.clone(),
                    said: w.today,
                    sees: day,
                    seen: false,
                    who: w.people[i].name.clone(),
                    recruit: true,
                };
                claims::truth::file_lie(w, lie);
            }
        }
    }
    if !caught {
        return;
    }
    // The point adds nothing, and the oversell costs.
    let today = w.today;
    let c = if transfer { portal::case_mut(w, him) } else { Some(case::case_mut(w, i, j)) };
    let mut moved = 0.0;
    if let Some(c) = c {
        let was = c.total();
        let old = before.case.unwrap_or(Case::new(j));
        c.groups = old.groups;
        c.made = old.made;
        c.again = old.again - case::OVERSELL;
        c.on = c.on.max(today);
        moved = c.total() - was;
    }
    w.folk.mine.word(Name::Trail, -CAUGHT_TRAIL);
    if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
        if !sc.done {
            sc.f[0] += moved;
        }
        sc.outcome.push("He knew that wasn't so. It did you no good with him, and word gets around.".into());
    }
}

/// What happens to a saved lie to a recruit on its day.
pub(crate) enum Due {
    /// He sees it: it costs, as he is yours.
    Judge,
    /// Not yet: look again on this day (he signed with you and hasn't
    /// arrived, or he hasn't decided).
    Later(Date),
    /// He never sees it: he went elsewhere.
    Lapse,
}

/// Whether a lie told to a recruit is seen on its day: only once he is
/// yours. A signee who hasn't arrived is looked at again a week on; a
/// recruit who hasn't signed anywhere, at the next signing date; one who
/// went elsewhere never sees it.
pub(crate) fn due(w: &World, to: u32, today: Date) -> Due {
    let Some(i) = person(w, to) else { return Due::Lapse };
    let Some(j) = w.seat_college() else { return Due::Lapse };
    let p = &w.people[i];
    match p.stage {
        Stage::College if p.college == Some(j) => Due::Judge,
        Stage::College if p.cal.portal.is_some_and(|e| !e.on_hold() && e.decide_by >= today) => {
            Due::Later(money_day(w, i, true).max(today.add(1)))
        }
        Stage::HighSchool => match p.cal.signed {
            Some(s) if s.program == j => Due::Later(today.add(ARRIVAL_CHECK_DAYS)),
            Some(_) => Due::Lapse,
            None => Due::Later(money_day(w, i, false).max(today.add(1))),
        },
        _ => Due::Lapse,
    }
}
