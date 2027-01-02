//! Finding out what other schools offered a man (delegation step 6,
//! `docs/design/delegation.md`): an errand of a few hours for one of your
//! coaches, sent in the morning, back by the afternoon.
//!
//! - **Who he asks**: the people around the man (a recruit's high school
//!   coach, trainer and family, a transfer's agent and the coaches of the
//!   school he leaves) and the coaches he knows at each school after him.
//!   Who he knows decides who picks up ([`Source`]).
//! - **What he brings**: a range for each school and how sure he is
//!   ([`Heard`]), the schools nobody talked about, and the highest number.
//!   It is the money that school would pay him today, the same number his
//!   decision weighs; how far off the coach is reads his Negotiation.
//! - **A made-up offer** (`dealing::claims`): whoever speaks for the man can
//!   name money nobody offered. A coach there who talked, or a good
//!   bargainer's own nose, catches it; a poor one brings it home as real.
//! - **It can leak**: a school that hears you are asking goes toward its
//!   best number for him ([`pushed`]).
//! - **Tampering**: a man at another school is off limits until he is in
//!   the portal.
//!
//! What he found stays on the man's file ([`Found`]) with its day. The same
//! coach hears the same answers all week, so asking twice in a row tells
//! you nothing new. Draws are keyed, so no other draw in the world moves.
//! Every size here is Claude's, proposed, not confirmed.

use super::errands::{self, Errand, Goal, How, Kind, Order, State, Text};
use super::{college, dollars, index_of, key, key_n, note, offer_read, program};
use crate::calendar::{Date, zone};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::folk::{Team, coach_look, dialogue, facts, network, reach};
use crate::world::ground::people::{self, Holder, Who as Near};
use crate::world::ground::standing;
use crate::world::{Stage, World, dealing, ncaa, recruiting as rec};

/// How long he is on the phone.
pub const FEW_HOURS: u16 = 180;
/// The schools he asks about: the ones that mean most to the man.
pub const SCHOOLS: usize = 6;
/// How far past the best other money he is heard when he says what it would
/// take (`most_named`).
const MOST_NAMED: f64 = 2.0;
/// How often a stranger on another staff tells him anything, and how much
/// more a man he knows does (`tie` 1).
pub const COLD_CALL: f64 = 0.12;
pub const KNOWN: f64 = 0.8;
/// How often someone around the man talks to a stranger, and to a coach who
/// is at home with him (`ground::standing`, 100 points).
pub const STRANGER: f64 = 0.2;
pub const AT_HOME: f64 = 0.7;
/// A man his program knows, when he doesn't know him himself.
pub const PROGRAM_TIE: f64 = 0.7;
/// A coach's tie to one he learned under (or taught), and to one he shared a
/// staff with (`scouting::schools`).
pub const TREE: f64 = 0.9;
pub const WORKED: f64 = 0.6;
/// How often each school he asks about hears of it: at Negotiation 0, a
/// point less, and never under this. Over six schools an ordinary coach lets
/// it out one time in six.
pub const LEAK: f64 = 0.06;
pub const LEAK_POINT: f64 = 0.003;
pub const LEAK_LEAST: f64 = 0.01;
/// How far toward its best number a school goes once it knows.
pub const PUSH: f64 = 0.5;
/// His spread either side of what he was told, over the source's own, as he
/// says it out loud.
const SAID: f64 = 1.3;

/// How sure he is of a number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Sure {
    #[default]
    Guess,
    Fair,
    Sure,
}

impl Sure {
    pub fn words(self) -> &'static str {
        match self {
            Sure::Guess => "A guess",
            Sure::Fair => "Fairly sure",
            Sure::Sure => "Sure",
        }
    }
}

/// What he heard about one school's money, a year. Both 0: the scholarship
/// and nothing else.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Heard {
    pub school: usize,
    pub lo: f64,
    pub hi: f64,
    pub sure: Sure,
    /// Who told him ("his high school coach", "a coach there").
    pub from: String,
}

/// What a coach found out about one man.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Found {
    pub player: u32,
    /// Your school, and who asked.
    pub program: usize,
    pub coach: usize,
    pub on: Date,
    /// Highest first.
    pub heard: Vec<Heard>,
    /// The schools nobody told him anything about.
    pub silent: Vec<usize>,
    /// Money he was told of and doesn't believe: the school, a year, and who
    /// said it.
    pub doubted: Option<(usize, f64, String)>,
    /// The schools that know you asked.
    pub knows: Vec<usize>,
}

/// A range out loud: "$600K to $750K", or the scholarship alone.
pub fn range(lo: f64, hi: f64) -> String {
    if hi <= 0.0 {
        "The scholarship, no money".into()
    } else if lo <= 0.0 {
        format!("Up to {}", dollars(hi))
    } else if hi <= lo {
        dollars(hi)
    } else {
        format!("{} to {}", dollars(lo), dollars(hi))
    }
}

// --- Who he can ask about ----------------------------------------------------------------

/// Whether a coach may ask around about this man, or why not.
pub fn rule(w: &World, id: u32) -> Result<(usize, usize), String> {
    let j = program(w).ok_or("You send coaches as a college head coach.")?;
    let i = index_of(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if w.today < Date::ymd(ncaa::NIL_START, 7, 1) {
        return Err("Every school offers the same scholarship and nothing else.".into());
    }
    if p.cal.signed.is_some() {
        return Err("He has signed.".into());
    }
    if offer_read::is_transfer(w, i) {
        // His word that he will go isn't the portal yet.
        if !p.cal.portal.is_some_and(|e| e.open(w.today)) {
            return Err("He isn't in the portal yet. Until he is, asking is tampering.".into());
        }
    } else {
        if p.stage == Stage::College && p.college == Some(j) {
            return Err("He isn't in the portal: no other school may talk money with him.".into());
        }
        if p.stage == Stage::College && college::recruitable(w, i).is_err() {
            return Err("He plays for another school. Until he is in the portal, asking is tampering.".into());
        }
        college::recruitable(w, i)?;
        if others(w, i, j).is_empty() {
            return Err("No other school has offered him.".into());
        }
    }
    if let Some(x) = w
        .front_office
        .errands
        .list
        .iter()
        .find(|x| x.player == id && x.order.goal == Goal::Offers && x.state != State::Done)
    {
        return Err(match x.state {
            State::Waiting => "A text about it waits for you.".into(),
            _ => format!("{} is asking around already.", errands::coach_name(w, x.order.coach)),
        });
    }
    if facts::assistants(w, Team::College(j)).is_empty() {
        return Err("You have no assistant to send.".into());
    }
    Ok((i, j))
}

/// Every other school with an offer out to a recruit.
fn others(w: &World, i: usize, j: usize) -> Vec<usize> {
    let c = &w.people[i].cal;
    let mut v: Vec<usize> = c
        .offers
        .iter()
        .copied()
        .chain(c.early_offers.iter().map(|o| o.0))
        .chain(c.commit.map(|c| c.0))
        .filter(|&k| k != j)
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The other schools after him and what each would pay him a year today, the
/// ones that mean most to him first: the numbers his own decision weighs.
pub fn truth(w: &World, i: usize, j: usize) -> Vec<(usize, f64)> {
    if offer_read::is_transfer(w, i) {
        return rec::portal_race_at(w, i, j, None, false)
            .into_iter()
            .filter(|r| r.0 != j)
            .map(|r| (r.0, r.2 / dealing::said(w, r.0, i)))
            .collect();
    }
    let all = others(w, i, j);
    let a = rec::appeals(w, i, &all, None);
    let mut v: Vec<(usize, f64)> = all.into_iter().zip(a).collect();
    v.sort_by(|x, y| y.1.same_cmp(&x.1).then(x.0.cmp(&y.0)));
    v.into_iter().take(SCHOOLS).map(|(k, _)| (k, rec::offer_money(w, k, i))).collect()
}

/// The most a year a recruit or a transfer is heard up to when he says what
/// it would take (`errands`, `persona::deals::commit_path`): twice the best
/// any other school pays him today, and never under the old reference top
/// at his spot, which caps nobody's price. Counting to that top alone, a man
/// other schools pay far more said no money would do it.
pub fn most_named(w: &World, i: usize, j: usize) -> f64 {
    let best = truth(w, i, j).into_iter().map(|x| x.1).fold(0.0, f64::max);
    (MOST_NAMED * best).max(ncaa::position_nil_max(w.people[i].player.position))
}

// --- Who he knows ------------------------------------------------------------------------

/// Someone he can ask.
#[derive(Clone, Debug)]
struct Source {
    /// "his high school coach".
    who: String,
    /// How often this one talks to him.
    talks: f64,
    /// How often he knows a given school's number, and how far off he is.
    knows: f64,
    off: f64,
    sure: Sure,
    /// He speaks for the man: a made-up offer comes from him.
    speaks: bool,
}

/// How well coach `c` knows someone on school `k`'s staff, 0 to 1, and him.
fn tie(w: &World, c: usize, k: usize) -> (f64, Option<usize>) {
    let you = w.career.as_ref().map(|x| x.coach) == Some(c);
    w.programs[k]
        .head_coach
        .into_iter()
        .chain(facts::assistants(w, Team::College(k)).into_iter().map(|x| x.0))
        .filter(|&x| x != c)
        .map(|x| {
            let t = if w.coaches[x].mentor == Some(c) || w.coaches[c].mentor == Some(x) {
                TREE
            } else if coach_look::worked_with(w, c, x) {
                WORKED
            } else {
                0.0
            };
            (if you { t.max(network::warmth(w, x) as f64) } else { t }, Some(x))
        })
        .fold((0.0, None), |a, b| if b.0 > a.0 { b } else { a })
}

/// How well coach `c` of program `j` knows somebody around the man, 0 to 1.
fn near(w: &World, c: usize, j: usize, who: Near) -> f64 {
    let own = standing::points(w, who, Holder::Coach(c as u32)) as f64;
    let ours = standing::points(w, who, Holder::Program(j as u32)) as f64;
    (own.max(PROGRAM_TIE * ours) / 100.0).clamp(0.0, 1.0)
}

/// The people around the man he can ask, each with how often he talks.
fn around(w: &World, i: usize, j: usize, c: usize) -> Vec<Source> {
    let p = &w.people[i];
    let id = p.player.id;
    let cold = w.front_office.errands.cold.iter().any(|x| x.0 == id && x.1 > w.today);
    let to = |t: f64| STRANGER + AT_HOME * t;
    let mut v = Vec::new();
    if let Some(who) = people::head_coach_of(w, p.hs) {
        // He hears less of a man who left for college years ago.
        let knows = if p.stage == Stage::HighSchool { 0.8 } else { 0.3 };
        let t = near(w, c, j, who);
        v.push(Source {
            who: "his high school coach".into(),
            talks: to(t),
            knows,
            off: 0.16,
            sure: Sure::Fair,
            speaks: false,
        });
    }
    if let Some(who) = people::prep_of(w, i) {
        let t = near(w, c, j, who);
        v.push(Source {
            who: "his prep school coach".into(),
            talks: to(t),
            knows: 0.8,
            off: 0.16,
            sure: Sure::Fair,
            speaks: false,
        });
    }
    if let Some(who) = people::trainer_of(w, i).or_else(|| people::seven_of(w, i)) {
        let t = near(w, c, j, who);
        v.push(Source {
            who: "his trainer".into(),
            talks: to(t),
            knows: 0.6,
            off: 0.24,
            sure: Sure::Guess,
            speaks: false,
        });
    }
    // The coaches of the college he plays (or played) for. A junior college
    // coach wants his man placed, so he talks like a high school coach.
    if let Some(k) = p.college.filter(|&k| k != j) {
        let t = tie(w, c, k).0;
        let juco = w.programs[k].division == Division::JUCO;
        v.push(Source {
            who: if juco { "his junior college coach".into() } else { format!("a coach at {}", w.program_name(k)) },
            talks: if juco { to(t) } else { COLD_CALL + KNOWN * t },
            knows: if juco { 0.8 } else { 0.5 },
            off: if juco { 0.16 } else { 0.26 },
            sure: if juco { Sure::Fair } else { Sure::Guess },
            speaks: false,
        });
    }
    if cold {
        return v;
    }
    if offer_read::is_transfer(w, i) {
        // Selling him is the agent's job.
        v.push(Source { who: "his agent".into(), talks: 0.75, knows: 0.9, off: 0.10, sure: Sure::Fair, speaks: true });
    } else if reach::call_rule(w, id).is_ok_and(|x| x == crate::calendar::contact::CallLimit::Open) {
        let t = near(w, c, j, people::family_of(w, i));
        let who = match dialogue::decider_words(w, i).strip_prefix("His ") {
            Some(x) => format!("his {x}"),
            None => "the man himself".into(),
        };
        v.push(Source { who, talks: 0.3 + 0.5 * t, knows: 0.9, off: 0.10, sure: Sure::Fair, speaks: true });
    }
    v
}

// --- The sheet -----------------------------------------------------------------------------

/// A coach who could ask around.
#[derive(Clone, Debug)]
pub struct Fit {
    pub coach: usize,
    pub role: String,
    /// Your staff's read of his Negotiation.
    pub money: (u8, u8),
    /// Who he knows, or nobody.
    pub why: String,
}

/// What you see before you send him.
#[derive(Clone, Debug)]
pub struct Sheet {
    /// Best first.
    pub coaches: Vec<Fit>,
    pub back: (Date, u16),
    /// The schools he would ask about, and how many more there are.
    pub schools: Vec<usize>,
    pub more: usize,
}

/// When a coach you send now is back: a few hours on the phone in the day's
/// working hours, so the afternoon when you send him in the morning.
fn back(w: &World) -> (Date, u16) {
    let z = w.seat_zone();
    let open = crate::world::clock::hour::OFFICE;
    (0..3)
        .find_map(|n| {
            let d = w.today.add(n);
            let from = if n == 0 { w.played.max(open) } else { open } + FEW_HOURS;
            z.stops(d).into_iter().find(|&m| m >= from).map(|m| (d, m))
        })
        .unwrap_or((w.today.add(1), z.stops(w.today.add(1))[3]))
}

/// Who could go, what for and when he is back.
pub fn sheet(w: &World, id: u32) -> Result<Sheet, String> {
    let (i, j) = rule(w, id)?;
    let all = truth(w, i, j);
    if all.is_empty() {
        return Err("No other school is after him right now.".into());
    }
    let more = if offer_read::is_transfer(w, i) { all.len() } else { others(w, i, j).len() }.saturating_sub(SCHOOLS);
    let schools: Vec<usize> = all.iter().take(SCHOOLS).map(|x| x.0).collect();
    Ok(Sheet { coaches: lineup(w, i, j, &schools), back: back(w), schools, more })
}

/// Your assistants, the one who would find out most first.
fn lineup(w: &World, i: usize, j: usize, schools: &[usize]) -> Vec<Fit> {
    let you = w.career.as_ref().map(|c| c.coach);
    let mut men: Vec<usize> = facts::assistants(w, Team::College(j)).into_iter().map(|x| x.0).collect();
    men.sort_unstable();
    men.dedup();
    let mut v: Vec<(f64, Fit)> = men
        .into_iter()
        .filter(|&c| Some(c) != you)
        .map(|c| {
            let money = coach_look::read(w, c, coach_look::NEGOTIATION);
            let inside: Vec<(f64, usize)> =
                schools.iter().map(|&k| (tie(w, c, k).0, k)).filter(|x| x.0 > 0.0).collect();
            let near: Vec<Source> = around(w, i, j, c).into_iter().filter(|s| !s.speaks).collect();
            let best = near.iter().max_by(|a, b| a.talks.same_cmp(&b.talks));
            let mut why: Vec<String> = Vec::new();
            if let Some(s) = best.filter(|s| s.talks >= STRANGER + 0.25 * AT_HOME) {
                why.push(format!("knows {}", s.who));
            }
            if !inside.is_empty() {
                let names: Vec<String> = inside.iter().take(3).map(|x| w.program_name(x.1).to_string()).collect();
                why.push(format!("knows coaches at {}", errands::listed(&names)));
            }
            let score = 0.5 * (money.0 as f64 + money.1 as f64) / 2.0
                + 8.0 * inside.iter().map(|x| x.0).sum::<f64>() / schools.len().max(1) as f64
                + 5.0 * best.map_or(0.0, |s| s.talks);
            (score, Fit { coach: c, role: facts::coach_role(w, c), money, why: why.join(", ") })
        })
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.coach.cmp(&b.1.coach)));
    v.into_iter().map(|x| x.1).collect()
}

/// Sends him.
pub fn send(w: &mut World, id: u32, coach: usize) -> Result<String, String> {
    college::ready(w);
    let (i, j) = rule(w, id)?;
    if !facts::assistants(w, Team::College(j)).iter().any(|x| x.0 == coach) {
        return Err("He isn't on your staff.".into());
    }
    if truth(w, i, j).is_empty() {
        return Err("No other school is after him right now.".into());
    }
    let back = back(w);
    let order = Order { coach, goal: Goal::Offers, how: How::Around, ..Order::default() };
    errands::put_out(w, id, j, order, back);
    let text = format!(
        "{} asks around about {}. He texts you what he hears by {}.",
        errands::coach_name(w, coach),
        w.people[i].name,
        w.when_text(zone::moment(back.0, back.1))
    );
    note(w, text.clone(), Some(id));
    Ok(text)
}

// --- What he hears --------------------------------------------------------------------------

/// His draws: the same coach asking about the same man hears the same all
/// week. `k`: the school or the source it is about.
fn at(w: &World, e: &Errand, k: usize) -> u64 {
    let week = (w.today.0 / 7) as u64;
    (e.player as u64) ^ (e.order.coach as u64) << 24 ^ week << 44 ^ (k as u64) << 54
}

/// A number the way people say it: a range's low end down, its high end up.
fn said(x: f64, up: bool) -> f64 {
    let step = match x {
        x if x < 20_000.0 => 1_000.0,
        x if x < 100_000.0 => 5_000.0,
        x if x < 500_000.0 => 10_000.0,
        x if x < 2_000_000.0 => 50_000.0,
        _ => 100_000.0,
    };
    (if up { (x / step).ceil() } else { (x / step).floor() }) * step
}

/// What a source who is `off` by this much makes of a number, as a coach who
/// bargains like `neg` passes it on. A poor one is further off than he
/// thinks.
fn hear(w: &World, e: &Errand, k: usize, true_: f64, src: &Source, neg: f64) -> Heard {
    let h = |lo: f64, hi: f64| Heard { school: k, lo, hi, sure: src.sure, from: src.who.clone() };
    if true_ < 1_000.0 {
        return h(0.0, 0.0);
    }
    let sloppy = clamp(1.5 - 0.05 * neg, 0.5, 1.4);
    let z = key_n(w, 0xE451, at(w, e, k)).clamp(-2.0, 2.0);
    let mid = true_ * (src.off * sloppy * z).same_exp();
    h(said(mid * (1.0 - SAID * src.off), false), said(mid * (1.0 + SAID * src.off), true))
}

/// Everything he found out today.
pub fn find_out(w: &World, e: &Errand, i: usize, j: usize) -> Found {
    let c = e.order.coach;
    let neg = w.coaches[c].negotiation();
    let all: Vec<(usize, f64)> = truth(w, i, j).into_iter().take(SCHOOLS).collect();
    let near: Vec<(usize, Source)> = around(w, i, j, c)
        .into_iter()
        .enumerate()
        .filter(|(n, s)| key(w, 0xE452, at(w, e, 900 + n)) < s.talks)
        .collect();
    let mut f = Found { player: e.player, program: j, coach: c, on: w.today, ..Found::default() };
    let mut inside: Vec<usize> = Vec::new();
    for &(k, money) in &all {
        // A coach there first: nobody knows better.
        let (t, _) = tie(w, c, k);
        let man = Source {
            who: "a coach there".into(),
            talks: COLD_CALL + KNOWN * t,
            knows: 1.0,
            off: 0.06,
            sure: Sure::Sure,
            speaks: false,
        };
        let told = key(w, 0xE453, at(w, e, k)) < man.talks;
        if told {
            inside.push(k);
        }
        let best = told
            .then_some(&man)
            .into_iter()
            .chain(near.iter().filter(|(n, s)| key(w, 0xE454 + 16 * *n as u64, at(w, e, k)) < s.knows).map(|x| &x.1));
        match best.min_by(|a, b| a.off.same_cmp(&b.off)) {
            Some(s) => f.heard.push(hear(w, e, k, money, s, neg)),
            None => f.silent.push(k),
        }
        let leaks = (LEAK - LEAK_POINT * neg).max(LEAK_LEAST);
        if key(w, 0xE455, at(w, e, k)) < leaks {
            f.knows.push(k);
        }
    }
    made_up(w, e, i, &all, &near, &inside, neg, &mut f);
    f.heard.sort_by(|a, b| b.hi.same_cmp(&a.hi).then(b.lo.same_cmp(&a.lo)).then(a.school.cmp(&b.school)));
    f
}

/// The offer that isn't there: whoever speaks for the man names more than
/// the school that pays most. A coach of that school who talked gives it
/// away; otherwise it is his own nose for it.
#[allow(clippy::too_many_arguments)]
fn made_up(
    w: &World,
    e: &Errand,
    i: usize,
    all: &[(usize, f64)],
    near: &[(usize, Source)],
    inside: &[usize],
    neg: f64,
    f: &mut Found,
) {
    let Some(over) = dealing::claims(&w.people[i]) else { return };
    let Some(src) = near.iter().map(|x| &x.1).find(|s| s.speaks) else { return };
    let Some(&(k, real)) = all.iter().max_by(|a, b| a.1.same_cmp(&b.1).then(b.0.cmp(&a.0))) else { return };
    // With no money out there at all, he still has a number in mind.
    let number = said(over * real.max(25_000.0), true);
    if inside.contains(&k) || !dealing::fooled(f.program, w.people[i].player.id as u64, neg) {
        f.doubted = Some((k, number, src.who.clone()));
        // He believes nothing else that source said about the school either.
        let other = near
            .iter()
            .filter(|(n, s)| !s.speaks && key(w, 0xE454 + 16 * *n as u64, at(w, e, k)) < s.knows)
            .map(|x| &x.1)
            .min_by(|a, b| a.off.same_cmp(&b.off));
        if !inside.contains(&k) {
            f.heard.retain(|h| h.school != k);
            f.silent.retain(|&x| x != k);
            match other {
                Some(s) => f.heard.push(hear(w, e, k, all.iter().find(|x| x.0 == k).map_or(0.0, |x| x.1), s, neg)),
                None => f.silent.push(k),
            }
        }
        return;
    }
    f.heard.retain(|h| h.school != k);
    f.silent.retain(|&x| x != k);
    f.heard.push(Heard {
        school: k,
        lo: said(number * (1.0 - SAID * src.off), false),
        hi: said(number * (1.0 + SAID * src.off), true),
        sure: Sure::Fair,
        from: src.who.clone(),
    });
}

/// "says", or "say" for his parents.
pub fn say(who: &str) -> &'static str {
    if who.ends_with("parents") { "say" } else { "says" }
}

/// His message.
fn words(w: &World, i: usize, f: &Found) -> String {
    let first = w.people[i].name.split_whitespace().next().unwrap_or("him").to_string();
    let name = |k: usize| w.program_name(k).to_string();
    let mut v: Vec<String> = Vec::new();
    let paid = f.heard.iter().filter(|h| h.hi > 0.0).count();
    match f.heard.first() {
        None => v.push(format!("Nobody would tell me what {first} has been offered.")),
        Some(h) if h.hi <= 0.0 => {
            v.push(format!("From what I hear, {first} has the scholarship and no money so far."));
        }
        Some(h) => {
            let most = if paid > 1 { "has the most out for" } else { "has money out for" };
            let sure = match h.sure {
                Sure::Sure => "I'm sure of it",
                Sure::Fair => "I'm fairly sure",
                Sure::Guess => "It's a guess",
            };
            let (r, from) = (range(h.lo, h.hi), &h.from);
            let r = r.strip_prefix("Up to ").map_or(r.clone(), |x| format!("up to {x}"));
            v.push(format!("{} {most} {first}: {r} a year. {sure}, I have it from {from}.", name(h.school)));
        }
    }
    if let Some((k, x, who)) = &f.doubted {
        v.push(format!(
            "{} {} {} offered {}. I don't believe it.",
            crate::text::upper_first(who),
            say(who),
            name(*k),
            dollars(*x)
        ));
    }
    if !f.silent.is_empty() && !f.heard.is_empty() {
        let n: Vec<String> = f.silent.iter().map(|&k| name(k)).collect();
        v.push(format!("Nobody would tell me about {}.", errands::listed(&n)));
    }
    if !f.knows.is_empty() {
        let n: Vec<String> = f.knows.iter().map(|&k| name(k)).collect();
        let know = if n.len() == 1 { "knows" } else { "know" };
        v.push(format!("{} {know} we're asking now.", errands::listed(&n)));
    }
    v.join(" ")
}

/// He's done: what he found goes on the man's file, and to you as a text.
pub(super) fn arrive(w: &mut World, e: &Errand) {
    let gone = |w: &World| -> Option<String> {
        let Some(i) = index_of(w, e.player) else { return Some("He is gone.".into()) };
        let p = &w.people[i];
        if p.cal.signed.is_some() {
            return Some("He signed before your coach was done asking.".into());
        }
        let open = offer_read::is_transfer(w, i) || college::recruitable(w, i).is_ok();
        (!open || truth(w, i, e.program).is_empty())
            .then(|| "He had made his choice before your coach was done asking.".into())
    };
    if let Some(why) = gone(w) {
        return errands::home(w, e.id, why, errands::Tone::Plain);
    }
    let Some(i) = index_of(w, e.player) else { return };
    let f = find_out(w, e, i, e.program);
    let body = words(w, i, &f);
    let today = w.today;
    let x = &mut w.front_office.errands;
    for &k in &f.knows {
        if !x.tipped.iter().any(|t| t.0 == e.player && t.1 == k) {
            x.tipped.push((e.player, k));
        }
    }
    x.found.retain(|o| o.player != e.player);
    x.found.push(f);
    if let Some(x) = errands::get_mut(w, e.id) {
        x.state = State::Waiting;
        x.text = Some(Text {
            kind: Kind::Heard,
            money: None,
            raise: false,
            terms: Vec::new(),
            extra: Vec::new(),
            visit: None,
            told: None,
            body,
            since: today,
        });
    }
}

/// You read his text: it is on the man's file from here.
pub(super) fn read(w: &mut World, e: &Errand) -> String {
    let words = e.text.as_ref().map_or_else(String::new, |t| t.body.clone());
    errands::home(w, e.id, words, errands::Tone::Plain);
    "It's on his file.".into()
}

/// Every one of these texts read, for a day nobody looks at the phone (a
/// holiday): each is in your inbox and on the man's file.
pub(crate) fn read_all(w: &mut World) {
    let v: Vec<Errand> = errands::waiting(w).into_iter().filter(|e| is(e)).cloned().collect();
    for e in v {
        read(w, &e);
    }
}

/// Whether an errand is one of these.
pub fn is(e: &Errand) -> bool {
    e.order.goal == Goal::Offers
}

/// What your coaches last found out about a man, at the school you coach.
pub fn found(w: &World, id: u32) -> Option<&Found> {
    let j = program(w)?;
    w.front_office.errands.found.iter().find(|f| f.player == id && f.program == j)
}

/// The most any other school pays him as your coaches heard it.
pub(super) fn top_heard(w: &World, id: u32) -> Option<f64> {
    found(w, id)?.heard.first().map(|h| h.hi)
}

/// Program `j`'s price for man `id` when it knows you are after him: part of
/// the way from `g` to its best number `top`.
pub(crate) fn pushed(w: &World, id: u32, j: usize, g: f64, top: f64) -> f64 {
    let t = &w.front_office.errands.tipped;
    if t.is_empty() || !t.contains(&(id, j)) { g } else { g + PUSH * (top - g).max(0.0) }
}

/// Each 2 July: the men who are settled.
pub(super) fn july(w: &mut World) {
    let seat = program(w);
    let open = |w: &World, id: u32| {
        index_of(w, id).is_some_and(|i| {
            let p = &w.people[i];
            p.cal.signed.is_none() && matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
        })
    };
    let mut e = std::mem::take(&mut w.front_office.errands);
    e.found.retain(|f| seat == Some(f.program) && open(w, f.player));
    e.tipped.retain(|t| seat.is_some() && open(w, t.0));
    w.front_office.errands = e;
}
