//! Who a league below the FBS takes, who looks for a better one, and what
//! becomes of a league that is down to a few schools.
//!
//! - A league with a reason shops (`shop`): it is short of the members its
//!   champion needs for a playoff place, one away from it, or it has just
//!   lost one. Its members read each school (`Fit::members`), the school
//!   reads the league against its own (`Fit::school`), and both must want it.
//! - A league short of members for a second summer, or down to a handful,
//!   folds (`fold`): it joins another short league near it as a group, or
//!   its schools look on their own.
//! - An independent asks the best league that would have it (`ask`): a new
//!   program finds its league in its first seasons.
//! - A school far from its league mates looks around (`look`).
//! - Schools with no league, or a poor one, start one together when enough
//!   of them sit close (`found`).
//!
//! From 2005 to 2026 about 18 schools a year changed league inside their
//! level below the FBS, half of them because a league folded, split or
//! began (`data/real-world/small_college_moves.json`).

use super::{
    Fit, LeagueEvent, Read, closed_league, fit, key, least, members, most, moving, next_home, standing, takes,
};
use crate::calendar::{Event, Kind, Level, Loudness};
use crate::numbers::num;
use crate::world::World;
use crate::world::data::Division;
use crate::world::finance::{college::MOVE_RULE, draw};
use crate::world::program::division_era_name;

/// What playing on as an independent is worth to a school, where a league
/// of neighbours like itself is 1: a schedule to fill every year, no title
/// to win and no playoff place by right.
pub const ALONE: f64 = 0.35;
/// What a school must gain to leave its league: the exit fee, the trophies
/// and the friends it leaves. An FCS school can move its football alone (the
/// Missouri Valley's, the CAA's and the Pioneer League play with schools of
/// other leagues); a Division III school moves everything it plays, and
/// though it has the most leagues within a bus ride it changes least (2.7%
/// of them a season, the FCS 3.1%).
pub const COST: f64 = 0.10;
pub const COST_FCS: f64 = 0.07;
pub const COST_D3: f64 = 0.25;
/// The read a league's members need to invite a school: ordinarily, plus
/// `CROWDED` for each member past `FULL`; one member over the least it
/// needs; and at or under it.
pub const BAR: f64 = 0.85;
pub const CROWDED: f64 = 0.05;
pub const BAR_THIN: f64 = 0.7;
pub const BAR_SHORT: f64 = 0.5;
/// How far the bar bends for a school with no league at all that asks, and
/// what a league must be worth to it past playing on alone.
pub const ASKING: f64 = 0.15;
pub const WELCOME: f64 = 0.2;
/// The chance a league shops in a summer: short of the members it needs,
/// at just that many, one over, it lost one this summer, and otherwise.
pub const SHOP_SHORT: f64 = 1.0;
pub const SHOP_EDGE: f64 = 0.8;
pub const SHOP_THIN: f64 = 0.5;
pub const SHOP_LOST: f64 = 0.8;
pub const SHOP_IDLE: f64 = 0.25;
/// The seasons a school stays put after a move, and the chance it hears a
/// league out inside them.
pub const SETTLED: i32 = 4;
pub const RESTLESS: f64 = 0.15;
/// The chance a school with no league asks in a summer.
pub const ASK: f64 = 0.8;
/// Under this its league is a poor one for a school, and the chance it
/// looks around in a summer.
pub const POOR: f64 = 0.6;
pub const LOOK: f64 = 0.15;
/// What a school that looks around must gain: it has nobody asking.
pub const LOOK_COST: f64 = 0.25;
/// The chance a league short of members for a second summer folds.
pub const FOLD: f64 = 0.6;
/// A school whose league is worth less than this to it (one of neighbours
/// like itself is 1) is open to starting a new one, and the chance a group
/// that would all gain does.
pub const OPEN: f64 = 1.0;
pub const FOUND: f64 = 0.8;
/// What a new league must be worth over the old ones: to every founder, and
/// on average (they pay to move together, and each has a say in the rules).
const EACH_GAINS: f64 = 0.02;
const ALL_GAIN: f64 = 0.14;

/// The read a league's members need to take a school in.
pub(crate) fn bar(d: Division, n: usize) -> f64 {
    if n <= least(d) {
        BAR_SHORT
    } else if n == least(d) + 1 {
        BAR_THIN
    } else {
        BAR + CROWDED * n.saturating_sub(super::FULL) as f64
    }
}

/// What a school's league is worth to it next season, and how it fits
/// (None for an independent).
pub(crate) fn worth(w: &World, read: &Read, p: usize, next: i32) -> (f64, Option<Fit>) {
    let (d, conf) = next_home(w, p);
    if conf.contains("Independent") {
        return (ALONE, None);
    }
    let m = members(w, d, conf, next);
    let f = fit(w, read, p, &m, d, conf, next);
    (f.map_or(0.0, |f| f.school()), f)
}

/// One level's summer: the schools without a league pick one, the leagues
/// that shop, the ones that fold, the schools far from theirs, and the new
/// leagues.
pub(crate) fn round(w: &mut World, read: &Read, d: Division, year: i32) {
    let next = year + 1;
    // They ask before anyone shops: the best league that would have them,
    // not the one that needs a member the most.
    for p in 0..w.programs.len() {
        if without_league(w, d, p, next) {
            ask(w, read, d, p, None, year, &[]);
        }
    }
    // A league that loses a school in the first pass looks for one in the next.
    for pass in 0..3 {
        if shop(w, read, d, year, pass, &[]) == 0 {
            break;
        }
    }
    let (gone, mut out) = fold(w, read, d, year);
    out.retain(|(p, from)| !ask(w, read, d, *p, from.as_deref(), year, &gone));
    out.extend((0..w.programs.len()).filter(|&p| without_league(w, d, p, next)).map(|p| (p, None)));
    look(w, read, d, year, &gone);
    found(w, read, d, year, &gone, &mut out);
    for (p, from) in out {
        if let Some(from) = from {
            go(w, p, d, "Independent", format!("The {from} folds, and no other league near it has taken it in."));
        }
    }
    shop(w, read, d, year, 3, &gone);
}

/// Whether a league has lost a member: one that played in it last season
/// and is gone (another league, another level, no more football), or one
/// that has said it will leave with the next football year.
fn lost_one(w: &World, d: Division, name: &str) -> bool {
    w.programs.iter().any(|p| {
        let here = p.division == d && p.conference == name;
        if here && p.plays(w.year) {
            return moving(w, p.id) && next_home(w, p.id) != (d, name);
        }
        p.seasons
            .iter()
            .rev()
            .take(2)
            .any(|s| s.year == w.year - 1 && s.division == Some(d) && s.conference.as_deref() == Some(name))
    })
}

/// Why a league shops this summer, as its chance. Past the first pass only
/// a league in need asks again.
fn shop_chance(w: &World, d: Division, name: &str, n: usize, pass: u64) -> f64 {
    let need = least(d);
    if n < need {
        return SHOP_SHORT;
    }
    if n == need {
        return SHOP_EDGE;
    }
    let lost = lost_one(w, d, name);
    if lost {
        SHOP_LOST
    } else if pass > 0 || n >= most(d) {
        0.0
    } else if n == need + 1 {
        SHOP_THIN
    } else {
        SHOP_IDLE
    }
}

/// The leagues with a reason ask the schools they read best, the one with
/// the fewest members first. How many said yes.
fn shop(w: &mut World, read: &Read, d: Division, year: i32, pass: u64, gone: &[String]) -> usize {
    let next = year + 1;
    let mut leagues: Vec<(usize, String)> = standing(w, d, next).into_iter().map(|(name, m)| (m.len(), name)).collect();
    leagues.sort();
    let mut took = 0;
    for (_, name) in leagues {
        if closed_league(&name) || gone.contains(&name) {
            continue;
        }
        let n = members(w, d, &name, next).len();
        let chance = shop_chance(w, d, &name, n, pass);
        if n == 0 || n >= most(d) || draw(w, 0x2EB0 + pass, key(d, &name), year) >= chance {
            continue;
        }
        let room = if n <= least(d) { (least(d) + 2 - n).min(4) } else { 1 };
        took += invite(w, read, d, &name, year, room);
    }
    took
}

fn cost(d: Division) -> f64 {
    match d {
        Division::FCS => COST_FCS,
        Division::D3 => COST_D3,
        _ => COST,
    }
}

/// Whether a school plays at this level without a league and has none for
/// next season yet.
fn without_league(w: &World, d: Division, p: usize, next: i32) -> bool {
    let prog = &w.programs[p];
    prog.division == d && prog.conference.contains("Independent") && prog.fields_games(next) && !moving(w, p)
}

/// Whether a school at this level could be asked at all this summer.
fn askable(w: &World, d: Division, p: usize, next: i32) -> bool {
    let prog = &w.programs[p];
    prog.division == d && prog.fields_games(next) && !closed_league(&prog.conference) && !moving(w, p)
}

/// Where a school goes once a league has asked it: there, unless a better
/// one would have it too. An invitation makes a school look around.
pub(crate) fn best_of(
    w: &World,
    read: &Read,
    p: usize,
    d: Division,
    asks: &str,
    f: Fit,
    next: i32,
) -> (String, Fit, usize) {
    match place(w, read, p, d, next, 0.0, &[]) {
        Some((other, g, n)) if g.school() > f.school() => (other, g, n),
        _ => (asks.to_string(), f, members(w, d, asks, next).len()),
    }
}

/// A league asks the schools in other leagues of its level that its members
/// read best and that would gain by it, then the ones from the level below
/// that are ready to come up (`levels::call_up`). How many joined it.
fn invite(w: &mut World, read: &Read, d: Division, name: &str, year: i32, room: usize) -> usize {
    let next = year + 1;
    let seat = |w: &World, p: usize| {
        let m = members(w, d, name, next);
        fit(w, read, p, &m, d, name, next).filter(|f| f.members() >= bar(d, m.len()))
    };
    let mut asked: Vec<(f64, usize)> = Vec::new();
    for p in 0..w.programs.len() {
        let conf = &w.programs[p].conference;
        if !askable(w, d, p, next) || conf == name || conf.contains("Independent") || !takes(w, read, name, d, p) {
            continue;
        }
        if let Some(f) = seat(w, p) {
            let gain = f.school() - worth(w, read, p, next).0;
            if gain >= cost(d) {
                asked.push((f.members() + 0.5 * gain, p));
            }
        }
    }
    asked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut took = 0;
    for (_, p) in asked {
        if took >= room {
            return took;
        }
        // Each school that says yes changes the members' read of the next.
        let Some(f) = seat(w, p) else { continue };
        let (now, own) = worth(w, read, p, next);
        let gain = f.school() - now;
        let mut yes = if gain < cost(d) { 0.0 } else { (0.35 + 1.5 * (gain - cost(d))).min(0.85) };
        if read.stay(p, year) <= SETTLED && now >= ALONE {
            yes *= RESTLESS;
        }
        if draw(w, 0x2EB8, p as u64, year) >= yes {
            continue;
        }
        let (to, f, n) = best_of(w, read, p, d, name, f, next);
        let why = reason(w, p, d, &to, n, own.as_ref(), &f);
        go(w, p, d, &to, why);
        took += usize::from(to == name);
    }
    // Nobody at its own level: a league short of members looks below it.
    if took < room && members(w, d, name, next).len() <= least(d) {
        took += super::levels::call_up(w, read, d, name, year, room - took);
    }
    took
}

/// "The SEC's", "Conference Carolinas'".
fn whose(name: &str) -> String {
    if name.ends_with('s') { format!("{name}'") } else { format!("{name}'s") }
}

/// What a part of the read must gain to be the reason given: 30 to 70 miles
/// less on the road, or one more old league mate.
const SAID: f64 = 0.04;

/// Why it moves, in one plain sentence: the league's need, or the part of
/// the read (`Fit::school`) that gains it the most.
fn reason(w: &World, p: usize, d: Division, to: &str, n: usize, own: Option<&Fit>, new: &Fit) -> String {
    let miles = |x: f64| num(((x / 10.0).round() * 10.0).max(10.0) as i64);
    let from = &w.programs[p].conference;
    let need = n < least(d);
    let Some(o) = own else {
        let (free, span) = super::reach(d);
        return match need {
            true => format!("The {to} is down to {n} members and needs schools."),
            false if new.miles <= free + 0.5 * span => {
                format!("Its new league mates are {} miles away on average.", miles(new.miles))
            }
            false => format!(
                "It is the nearest league that takes it in, with its members {} miles away on average.",
                miles(new.miles)
            ),
        };
    };
    let gains = [
        (super::FAR * (o.far - new.far), 0),
        (if new.bid && !o.bid { super::BID } else { 0.0 }, 1),
        (super::RANK * (new.rank - o.rank), 2),
        (super::TIE * (new.ties.min(3) as f64 - o.ties.min(3) as f64), 3),
        (o.size - new.size, 4),
        (super::BARS * (o.bars - new.bars), 5),
        (o.kinds - new.kinds, 6),
        (super::THIN * (o.thin - new.thin), 7),
    ];
    let best = gains.iter().fold((0.0, 9), |b, &x| if x.0 > b.0 { x } else { b });
    // What anyone can look up comes first; what the rest of the school makes
    // of the league (`super::rest`) speaks when nothing of that stands out.
    let best = if best.0 < SAID { (super::REST * (new.rest - o.rest), 8) } else { best };
    match best {
        _ if need => format!("The {to} is down to {n} members and needs schools."),
        (x, _) if x < 0.03 => format!("The {to} had a place to fill and asked it first."),
        (_, 0) => {
            format!("Its league trips fall from {} miles on average to {}.", miles(o.miles), miles(new.miles))
        }
        (_, 1) => format!("The {from} has too few members for a playoff place; the {} champion has one.", whose(to)),
        (_, 2) => format!("The {to} is the stronger league, with bigger crowds and better teams than the {from}."),
        (_, 3) => format!(
            "It knows {} of the {} schools from old rivalries and leagues.",
            count(new.ties as usize),
            whose(to)
        ),
        (_, 4) => format!("The {} schools are closer to its own size.", whose(to)),
        (_, 5) => format!("The {} schools are closer to its own academics.", whose(to)),
        (_, 6) => {
            let kind = if super::stops::public(&w.programs[p]) { "state" } else { "private" };
            format!("More of the {} schools are {kind} colleges like itself.", whose(to))
        }
        (_, 7) => format!("The {from} is short of schools and may not last; the {to} has {n}."),
        // What the game doesn't play (`super::rest`), said one of three ways.
        _ => match (p + to.len()) % 3 {
            0 => format!("Its other teams gain the most: the {to} is the better home for them."),
            1 => "Its basketball teams get the better league out of it, and football goes along.".to_string(),
            _ => format!("Its alumni and its new students come from where the {to} plays."),
        },
    }
}

/// The league at a level that suits a school best, of those that would
/// have it, with the bar bent by `ease`.
pub(crate) fn place(
    w: &World,
    read: &Read,
    p: usize,
    d: Division,
    next: i32,
    ease: f64,
    gone: &[String],
) -> Option<(String, Fit, usize)> {
    let own = next_home(w, p);
    let mut best: Option<(f64, String, Fit, usize)> = None;
    for (name, m) in standing(w, d, next) {
        if (d, name.as_str()) == own || gone.contains(&name) || m.len() >= most(d) || !takes(w, read, &name, d, p) {
            continue;
        }
        let Some(f) = fit(w, read, p, &m, d, &name, next) else { continue };
        if f.members() < bar(d, m.len()).min(BAR + 0.1) - ease {
            continue;
        }
        if best.as_ref().is_none_or(|b| f.school() > b.0) {
            best = Some((f.school(), name, f, m.len()));
        }
    }
    best.map(|(_, name, f, n)| (name, f, n))
}

/// The leagues that end: down to two, or short of the members they need
/// for a second summer. A league near by takes the rest as a group when
/// both sides fit; two short ones that fit go on as one under the bigger's
/// name (the OVC and the Big South, the ASUN and the WAC); else each school
/// looks for itself. The leagues gone, and the schools without one.
fn fold(w: &mut World, read: &Read, d: Division, year: i32) -> (Vec<String>, Vec<(usize, Option<String>)>) {
    let next = year + 1;
    let was = std::mem::take(&mut w.lower.short);
    let (mine, elsewhere): (Vec<_>, Vec<_>) = was.into_iter().partition(|x| x.0 == d);
    w.lower.short = elsewhere;
    let mut ends: Vec<(String, Vec<usize>)> = Vec::new();
    for (name, m) in standing(w, d, next) {
        if closed_league(&name) || m.len() >= least(d) {
            continue;
        }
        let again = mine.iter().any(|x| x.1 == name);
        if m.len() <= 2 || again && draw(w, 0x2EB9, key(d, &name), year) < FOLD {
            ends.push((name, m));
        } else {
            w.lower.short.push((d, name));
        }
    }
    // The smallest first: the bigger of two that go together keeps its name.
    ends.sort_by(|a, b| a.1.len().cmp(&b.1.len()).then_with(|| a.0.cmp(&b.0)));
    let mut gone: Vec<String> = Vec::new();
    let mut out: Vec<(usize, Option<String>)> = Vec::new();
    for (name, _) in ends.clone() {
        let m = members(w, d, &name, next);
        // One that took in another's schools has enough of them now.
        if m.len() >= least(d) {
            continue;
        }
        // The group goes together where it fits.
        let mut home: Option<(f64, String)> = None;
        for (other, their) in standing(w, d, next) {
            let last = ends.iter().any(|e| e.0 == other);
            if other == name
                || gone.contains(&other)
                || their.len() + m.len() > most(d)
                || last && their.len() + m.len() < least(d)
                || !m.iter().all(|&p| takes(w, read, &other, d, p))
            {
                continue;
            }
            // Read against the other league's own schools, not each other.
            let reads: Vec<Fit> = m.iter().filter_map(|&p| fit(w, read, p, &their, d, &other, next)).collect();
            let n = reads.len().max(1) as f64;
            let theirs = reads.iter().map(Fit::members).sum::<f64>() / n;
            let ours = reads.iter().map(Fit::school).sum::<f64>() / n;
            if theirs >= bar(d, their.len()) - ASKING
                && ours >= ALONE + WELCOME
                && home.as_ref().is_none_or(|h| ours > h.0)
            {
                home = Some((ours, other));
            }
        }
        let what = division_era_name(d, year);
        let text = match &home {
            Some((_, other)) => format!(
                "The {name} ends as a football league after this season: its {} schools in {what} join the {other}.",
                m.len()
            ),
            None => format!(
                "The {name} ends as a football league after this season, with {} {} left in {what}.",
                m.len(),
                if m.len() == 1 { "school" } else { "schools" }
            ),
        };
        league_news(w, d, text);
        w.lower.leagues.push(LeagueEvent { division: d, name: name.clone(), season: year, founded: false });
        for p in m {
            match &home {
                Some((_, other)) => {
                    let other = other.clone();
                    go(
                        w,
                        p,
                        d,
                        &other,
                        format!("The {} schools join it together: they were too few to go on.", whose(&name)),
                    );
                }
                None => out.push((p, Some(name.clone()))),
            }
        }
        gone.push(name);
    }
    (gone, out)
}

/// A school with no league asks the best one that would have it. A school
/// whose league folds looks at every one; an independent asks most summers.
fn ask(w: &mut World, read: &Read, d: Division, p: usize, from: Option<&str>, year: i32, gone: &[String]) -> bool {
    if from.is_none() && draw(w, 0x2EBA, p as u64, year) >= ASK {
        return false;
    }
    let Some((name, f, n)) = place(w, read, p, d, year + 1, ASKING, gone) else { return false };
    if f.school() < ALONE + WELCOME {
        return false;
    }
    let why = match from {
        Some(from) => format!("The {from} folds."),
        None => reason(w, p, d, &name, n, None, &f),
    };
    go(w, p, d, &name, why);
    true
}

/// A school whose league is a poor one for it looks for a better: a few do
/// each summer, the worst placed first.
fn look(w: &mut World, read: &Read, d: Division, year: i32, gone: &[String]) {
    let next = year + 1;
    let mut poor: Vec<(f64, usize)> = Vec::new();
    for p in 0..w.programs.len() {
        if !askable(w, d, p, next)
            || w.programs[p].conference.contains("Independent")
            || gone.contains(&w.programs[p].conference)
            || read.stay(p, year) <= SETTLED
            || draw(w, 0x2EBB, p as u64, year) >= LOOK
        {
            continue;
        }
        let now = worth(w, read, p, next).0;
        if now < POOR {
            poor.push((now, p));
        }
    }
    poor.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, p) in poor {
        let (now, own) = worth(w, read, p, next);
        let Some((name, f, n)) = place(w, read, p, d, next, 0.0, gone) else { continue };
        if f.school() - now < LOOK_COST {
            continue;
        }
        let why = reason(w, p, d, &name, n, own.as_ref(), &f);
        go(w, p, d, &name, why);
    }
}

/// Names for leagues founded after 2026, with the states each belongs to.
const NEW_NAMES: [(&str, &[&str]); 24] = [
    ("Blue Ridge", &["VA", "NC", "WV", "TN"]),
    ("Catskill", &["NY", "NJ", "PA"]),
    ("Central Prairie", &["KS", "NE", "MO", "IA"]),
    ("Continental Divide", &["CO", "WY", "MT", "UT", "ID"]),
    ("Cross Timbers", &["TX", "OK"]),
    ("Cumberland Valley", &["KY", "TN", "PA", "MD"]),
    ("Delta States", &["MS", "AR", "LA"]),
    ("Erie Shore", &["OH", "PA", "NY", "MI"]),
    ("Granite Coast", &["NH", "ME", "MA", "VT", "RI", "CT"]),
    ("High Desert", &["AZ", "NM", "NV", "UT"]),
    ("High Plains", &["KS", "NE", "SD", "ND", "CO", "OK"]),
    ("Magnolia", &["MS", "AL", "LA", "GA"]),
    ("Northwoods", &["MN", "WI", "MI"]),
    ("Ozark Highlands", &["AR", "MO", "OK"]),
    ("Pacific Slope", &["CA", "OR", "WA"]),
    ("Piedmont", &["NC", "SC", "VA", "GA"]),
    ("Prairie Rivers", &["IA", "IL", "MO", "MN"]),
    ("Shenandoah", &["VA", "WV", "MD"]),
    ("Sierra Coast", &["CA", "NV"]),
    ("Susquehanna Valley", &["PA", "NY", "MD"]),
    ("Tidewater", &["VA", "NC", "MD", "DE", "SC"]),
    ("Two Rivers", &["IL", "MO", "IN", "KY", "IA"]),
    ("Upper Lakes", &["MI", "WI", "IL", "IN", "OH"]),
    ("Wabash Valley", &["IN", "IL", "OH"]),
];

/// The names of the leagues this world can found, for `names::CONFERENCES`.
#[cfg(test)]
pub(crate) fn new_names() -> impl Iterator<Item = &'static str> {
    NEW_NAMES.iter().map(|x| x.0)
}

/// A name for a league of these schools: the free one whose states hold
/// the most of them.
fn new_name(w: &World, group: &[usize]) -> Option<&'static str> {
    let taken = |n: &str| {
        w.programs.iter().any(|p| p.conference == n)
            || w.realign.iter().any(|r| r.1 == n)
            || w.lower.leagues.iter().any(|l| l.name == n)
    };
    NEW_NAMES
        .iter()
        .filter(|(n, _)| !taken(n))
        .map(|(n, states)| {
            let here =
                group.iter().filter(|&&p| states.iter().any(|s| *s == w.states[w.programs[p].state].code)).count();
            (here, *n)
        })
        .fold(None::<(usize, &'static str)>, |b, x| if b.is_none_or(|b| x.0 > b.0) { Some(x) } else { b })
        .filter(|x| x.0 > 0)
        .map(|x| x.1)
}

/// Schools without a league, or in a poor or crowded one, that sit close
/// enough together start a league of their own when every one of them gains
/// and none of their old leagues falls short for it.
fn found(w: &mut World, read: &Read, d: Division, year: i32, gone: &[String], out: &mut Vec<(usize, Option<String>)>) {
    // The junior colleges' leagues are their regions'.
    if d == Division::JUCO || draw(w, 0x2EBC, d as u64, year) >= FOUND {
        return;
    }
    let next = year + 1;
    let sizes: std::collections::BTreeMap<String, usize> =
        standing(w, d, next).into_iter().map(|(n, m)| (n, m.len())).collect();
    let alone: std::collections::BTreeSet<usize> = out.iter().map(|x| x.0).collect();
    let mut pool: Vec<(f64, usize)> = Vec::new();
    for p in 0..w.programs.len() {
        if alone.contains(&p) {
            pool.push((ALONE, p));
            continue;
        }
        let conf = &w.programs[p].conference;
        if !askable(w, d, p, next) || gone.contains(conf) || read.stay(p, year) <= SETTLED {
            continue;
        }
        let v = worth(w, read, p, next).0;
        if v < OPEN {
            pool.push((v, p));
        }
    }
    pool.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let (free, span) = super::reach(d);
    let mut best: Option<(f64, Vec<usize>)> = None;
    for &(_, seed) in pool.iter().take(20) {
        let mut near: Vec<(f64, f64, usize)> = pool
            .iter()
            .filter(|x| read.black[x.1] == read.black[seed])
            .map(|&(v, q)| (if q == seed { 0.0 } else { read.miles(seed, q) }, v, q))
            .filter(|x| x.0 <= free + 0.5 * span)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
        let mut group: Vec<(f64, usize)> = Vec::new();
        let mut leaves: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for &(_, v, q) in &near {
            let conf = w.programs[q].conference.as_str();
            if !alone.contains(&q) {
                let n = sizes.get(conf).copied().unwrap_or(0);
                let k = leaves.entry(conf).or_insert(0);
                if n < least(d) + 1 + *k {
                    continue;
                }
                *k += 1;
            }
            group.push((v, q));
            if group.len() < least(d) {
                continue;
            }
            let ids: Vec<usize> = group.iter().map(|x| x.1).collect();
            let gains: Vec<f64> = group
                .iter()
                .map(|&(v, p)| fit(w, read, p, &ids, d, "", next).map_or(-1.0, |f| f.school() + bid_of(d, &f) - v))
                .collect();
            let mean = gains.iter().sum::<f64>() / gains.len() as f64;
            let worst = gains.iter().copied().fold(f64::INFINITY, f64::min);
            let score = mean * (gains.len() as f64).sqrt();
            if worst >= EACH_GAINS && mean >= ALL_GAIN && best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, ids));
            }
            if group.len() >= least(d) + 3 {
                break;
            }
        }
    }
    let Some((_, group)) = best else { return };
    let Some(name) = new_name(w, &group) else { return };
    let what = division_era_name(d, year);
    let list: Vec<String> = group.iter().map(|&p| w.programs[p].real_name.clone()).collect();
    let text = format!(
        "{} schools start a new football league in {what}, the {name}, from next season: {}.",
        capital(count(group.len())),
        and_list(&list)
    );
    league_news(w, d, text);
    w.lower.leagues.push(LeagueEvent { division: d, name: name.to_string(), season: next, founded: true });
    for &p in &group {
        let others: Vec<usize> = group.iter().copied().filter(|&q| q != p).collect();
        let miles = others.iter().map(|&q| read.miles(p, q)).sum::<f64>() / others.len().max(1) as f64;
        let why = format!(
            "Its {} partners are {} miles away on average.",
            count(others.len()),
            num(((miles / 10.0).round() * 10.0).max(10.0) as i64)
        );
        go(w, p, d, name, why);
    }
    out.retain(|x| !group.contains(&x.0));
}

/// A new league big enough gets its playoff place; `fit` reads a league by
/// its name, and this one has none yet.
fn bid_of(d: Division, f: &Fit) -> f64 {
    if f.bid || d == Division::JUCO { 0.0 } else { super::BID }
}

pub(crate) fn count(n: usize) -> &'static str {
    ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"]
        .get(n)
        .copied()
        .unwrap_or("many")
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// "A, B and C".
pub(crate) fn and_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A level as its playoffs are named.
fn the_level(d: Division) -> &'static str {
    match d {
        Division::FBS => "the FBS",
        Division::FCS => "the FCS",
        Division::D2 => "the Division II",
        Division::NAIA => "the NAIA",
        Division::D3 => "the Division III",
        Division::JUCO => "the junior college",
    }
}

fn loudness(d: Division) -> Loudness {
    if d <= Division::FCS { Loudness::Medium } else { Loudness::Small }
}

/// A league's own news: it ends, or it begins.
fn league_news(w: &mut World, d: Division, text: String) {
    let e = Event::new(w.today, Level::College, Kind::RuleChange, loudness(d), text).rule(MOVE_RULE);
    w.calendar.post(e);
}

/// Announces a school's next home: its league, and its level when that
/// changes. The move takes effect with the next football year
/// (`finance::college::switch`).
pub(crate) fn go(w: &mut World, p: usize, d: Division, conf: &str, why: String) {
    let year = w.year;
    let next = year + 1;
    let prog = &w.programs[p];
    let (name, from, old) = (prog.real_name.clone(), prog.conference.clone(), prog.division);
    let alone = conf.contains("Independent");
    let was_alone = from.contains("Independent");
    let mut text = if d != old {
        let way = crate::world::program::level_word(old, d);
        let to = if alone { "plays as an independent".to_string() } else { format!("joins the {conf}") };
        format!(
            "{name} {way} from {} to {} and {to}, from next season.",
            division_era_name(old, year),
            division_era_name(d, next)
        )
    } else if alone {
        format!("{name} leaves the {from} to play as an independent, from next season.")
    } else if was_alone && !prog.fields_games(year) {
        format!("{name} joins the {conf} for its first season of games.")
    } else {
        // Its new league starts with it, or its old one has just ended: then
        // nobody asked it.
        let event = |founded: bool, league: &str, season: i32| {
            let same = |l: &LeagueEvent| l.founded == founded && l.division == d && l.name == league;
            w.lower.leagues.iter().any(|l| same(l) && l.season == season)
        };
        match (was_alone, event(true, conf, next)) {
            (true, true) => format!("{name} ends its years as an independent to start the {conf}, from next season."),
            (true, false) => {
                format!("{name} ends its years as an independent and joins the {conf}, from next season.")
            }
            (false, true) => format!("{name} leaves the {from} to start the {conf}, from next season."),
            _ if event(false, &from, year) => {
                format!("{name} moves from the {from} to the {conf}, from next season.")
            }
            _ => format!("{name} accepts an invitation to leave the {from} for the {conf}, from next season."),
        }
    };
    let mut wait = None;
    if d != old {
        wait = super::levels::wait(old, d, next);
        w.programs[p].waiting = wait;
        w.lower.level.push((p, d));
    }
    if let Some((_, last)) = wait {
        text += &format!(" It can play in {} playoffs from {}.", the_level(d), last + 1);
    }
    if !why.is_empty() {
        text += " ";
        text += &why;
    }
    w.realign.push((p, conf.to_string()));
    // An FBS host plays Division I teams: a school that leaves it plays none
    // of the games it had sold them.
    if old == Division::FCS && d != Division::FCS {
        crate::world::deals::call_off(w, p, year);
    }
    w.programs[p].story.push((year, text.clone()));
    let loud = loudness(d.min(old));
    let e = Event::new(w.today, Level::College, Kind::RuleChange, loud, text.clone()).program(p).rule(MOVE_RULE);
    w.calendar.post(e);
    super::tell_you(w, p, &text, wait);
}
