//! A teammate's pay (people gap 11, 2026-12-23): a man can mind what the
//! man beside him makes.
//!
//! Until this lane nothing compared a player with a teammate. College camp's
//! mood read passed his money as zero, and a pro's read only his own deal
//! against the market, so a starter was as settled beside a backup on twice
//! his money as beside nobody.
//!
//! - **What he knows.** A college deal is private: he knows what a teammate
//!   told him or what got around, near enough and never the books (`hears`).
//!   In a January 2023 survey of over 1,000 athletes (415 of them Division I
//!   football players) 76% said they share their NIL earnings with teammates.
//!   An NFL contract is public, to the dollar.
//! - **Whom he measures himself against.** The men at his own position, and
//!   in college anyone who plays less than he does ("Scout team players were
//!   getting more than me", a BYU starter, February 2025). He takes it that
//!   the quarterback who starts makes more. A pro also looks at whoever the
//!   club paid this year or last (Trey Hendrickson the summer Cincinnati
//!   paid Ja'Marr Chase and Tee Higgins, 2025).
//! - **What he can live with.** A better man earns more. It starts to bother
//!   him at twice what the difference between them is worth as he sees
//!   himself (`people::self_view`), a pro, who can look it up, at half as
//!   much again.
//! - **How he takes it.** Greed and ego sharpen it, loyalty and leadership
//!   take it away, and a man who doesn't play feels less is owed him. Most
//!   men shrug: in the survey 8% had seen NIL become a locker room problem.
//!
//! It is read from the deals and the roles of the day, so nothing is stored:
//! a raise, a deal for next year or the other man leaving ends it. Camp's
//! mood read takes it as his money part, a pro's on top of his own deal
//! against the market (`people::college_camp_mood`, `pro_mood`), and on your
//! team his fact sheet names the man (`claims::player`, `pay`). All sizes
//! proposed, not confirmed.

use crate::same::Same;
use std::collections::HashMap;

use super::{Team, ties};
use crate::player::{PlayingTime, Trait};
use crate::world::people::{role_value, self_view};
use crate::world::pro::{market, money};
use crate::world::{Person, Stage, World, recruiting, season};

/// A teammate's money worth talking about in college, a year (the fact
/// sheet's own floor for a going rate).
const FLOOR: f64 = super::claims::player::NIL_FLOOR;
/// What he counts himself as making at least: pocket money is no pay to
/// multiply.
const POCKET: f64 = 10_000.0;
/// It starts at this many times what the difference between them is worth
/// (in college, where he has only heard it; in the NFL, where it is there to
/// read), and is as bad as it gets at `WORST`.
const STARTS: (f64, f64) = (2.0, 1.5);
const WORST: f64 = 8.0;
/// Less than this, weighed by his makeup, and he shrugs it off.
const SHRUG: f64 = 0.25;
/// A point of quality in what a man is worth, a year: the college market's
/// own step (`nil_bid::BID_PLAY`).
const POINT: f64 = 0.03;
/// The share of men who tell teammates what they make (the 2023 survey).
const TELLS: f64 = 0.76;
/// Who hears it from him: a close friend, a man at his position, anyone
/// else on the team.
const TOLD: (f64, f64, f64) = (0.95, 0.7, 0.3);
/// A deal this big gets around without him, to this share of the team.
const NEWS: f64 = 500_000.0;
const NEWS_HEARD: f64 = 0.5;
/// A number passed on is off by up to this much either way.
const ROUGH: f64 = 0.25;
/// How much of it a man who rotates, or hardly plays, feels.
const ROTATES: f64 = 0.7;
const SITS: f64 = 0.35;

/// What he has heard, or read, of the teammate whose pay bothers him most.
#[derive(Clone, Copy, Debug)]
pub struct Heard {
    /// The teammate (his place in `World::people`).
    pub mate: usize,
    /// What he believes the man makes a year: a word passed on in college,
    /// the contract itself in the NFL.
    pub makes: f64,
    /// How much it bothers him, `SHRUG` to 1, his makeup in it.
    pub bothers: f64,
}

/// A mood read's money part for what he heard, 0 when nothing bothers him.
pub(crate) fn part(h: Option<&Heard>) -> f64 {
    h.filter(|_| on()).map_or(0.0, |h| -h.bothers)
}

/// The measure's switch: `AFM_MATE_PAY=off` leaves every mood as it was
/// before this lane (`mood_check`).
fn on() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("AFM_MATE_PAY").map_or(true, |v| v != "off"));
    *ON
}

/// How much of it a man like him feels at all, 0 to 1. The ordinary man
/// (0.2) shrugs: it takes greed or ego to mind.
fn care(p: &Person) -> f64 {
    let t = &p.player.personality.traits;
    (0.2 + 0.6 * t.z(Trait::Greed) + 0.5 * t.z(Trait::Ego) - 0.4 * t.z(Trait::Loyalty) - 0.3 * t.z(Trait::Leadership))
        .clamp(0.0, 1.0)
}

/// How far a number is out of line: 0 under where it `starts`, 1 from `WORST`.
fn out_of_line(times: f64, starts: f64) -> f64 {
    if times < starts { 0.0 } else { (times.same_log2() / WORST.same_log2()).min(1.0) }
}

fn plays(role: PlayingTime) -> f64 {
    match role {
        PlayingTime::Starter => 1.0,
        PlayingTime::Rotation => ROTATES,
        _ => SITS,
    }
}

/// The worse of two things he heard, the first kept on a tie (a roster's
/// own order).
fn worse(best: &mut Option<Heard>, h: Heard) {
    if h.bothers >= SHRUG && best.is_none_or(|b| h.bothers > b.bothers) {
        *best = Some(h);
    }
}

/// What a college teammate's year is as `i` heard it, if he heard: from the
/// man himself, or because money that big gets around. The same all year
/// (keyed by the money year, which starts on July 1).
fn hears(w: &World, i: usize, j: usize, pay: f64) -> Option<f64> {
    let (a, b) = (&w.people[i], &w.people[j]);
    let d = w.today;
    let year = if d.month() < 7 { d.year() - 1 } else { d.year() } as u64;
    let base = w.options.seed as u64 ^ 0x3A7E_9A11_0000_0000 ^ year;
    let pair = (a.player.id as u64) << 32 | b.player.id as u64;
    let told = || {
        season::key_uniform(base ^ 1 << 16, b.player.id as u64) < TELLS && {
            let near = if ties::friends(w, a.player.id).contains(&b.player.id) {
                TOLD.0
            } else if a.player.position == b.player.position {
                TOLD.1
            } else {
                TOLD.2
            };
            season::key_uniform(base ^ 2 << 16, pair) < near
        }
    };
    let news = pay >= NEWS && season::key_uniform(base ^ 3 << 16, pair) < NEWS_HEARD;
    (news || told()).then(|| pay * (1.0 + ROUGH * (2.0 * season::key_uniform(base ^ 4 << 16, pair) - 1.0)))
}

/// Whether his last payday was at this school: a man who came in the winter
/// or the spring is first paid here on July 1.
fn paid_here(w: &World, p: &Person) -> bool {
    p.stage == Stage::College && (w.today.month() >= 7 || p.cal.nil_role.is_none() && p.college_seasons > 0)
}

/// Every man on a college roster who minds a teammate's pay, by his place
/// in `World::people`; `role` gives a man's role this season.
pub(crate) fn college(
    w: &World,
    roster: &[usize],
    role: impl Fn(usize) -> Option<PlayingTime>,
) -> HashMap<usize, Heard> {
    let mut out = HashMap::new();
    let paid: Vec<(usize, f64)> = roster
        .iter()
        .map(|&j| (j, &w.people[j]))
        .filter(|(_, p)| paid_here(w, p))
        .map(|(j, p)| (j, p.nil_paid()))
        .filter(|x| x.1 >= FLOOR)
        .collect();
    if paid.is_empty() {
        return out;
    }
    let part = |j: usize| role_value(role(j).unwrap_or(PlayingTime::Backup));
    for &i in roster {
        let p = &w.people[i];
        let Some(r) = role(i).filter(|_| paid_here(w, p) && !crate::world::people::just_signed(w, i)) else {
            continue;
        };
        let feels = care(p) * plays(r);
        if feels < SHRUG {
            continue;
        }
        let mine = p.nil_paid().max(p.cal.nil_deal.map_or(0.0, |d| d.amount)).max(POCKET);
        let (at, view) = (role_value(r), self_view(p));
        let mut best = None;
        for &(j, pay) in paid.iter().filter(|x| x.0 != i) {
            let q = &w.people[j];
            // His own position, or a man who plays less than he does.
            if q.player.position != p.player.position && part(j) >= at {
                continue;
            }
            let worth = part(j) / at
                * (POINT * (q.player.overall() - view)).same_exp()
                * recruiting::share_at(q.player.position)
                / recruiting::share_at(p.player.position);
            let times = |pay: f64| pay / (mine * worth.max(1.0));
            // Not even a wild rumor would do it.
            if times(pay * (1.0 + ROUGH)) < STARTS.0 {
                continue;
            }
            let Some(makes) = hears(w, i, j, pay) else { continue };
            worse(&mut best, Heard { mate: j, makes, bothers: feels * out_of_line(times(makes), STARTS.0) });
        }
        if let Some(h) = best {
            out.insert(i, h);
        }
    }
    out
}

/// Every man at an NFL club who minds a teammate's contract. A deal the
/// rules price (the rookie scale, a tender) is nobody's fault: a man on one
/// waits his turn, and nobody holds the scale of 2011 against a rookie.
pub(crate) fn club(w: &World, roster: &[usize], role: impl Fn(usize) -> Option<PlayingTime>) -> HashMap<usize, Heard> {
    struct Deal {
        i: usize,
        apy: f64,
        worth: f64,
        /// The scale priced it: he has no say in it yet.
        scale: bool,
        /// The club paid him this league year or last: an August deal
        /// comes after camp's read, so the next camp still feels it.
        new: bool,
    }
    let year = w.year;
    let deals: Vec<Deal> = roster
        .iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            let c = p.pro.as_ref()?;
            let k = c.contract.as_ref()?;
            let view = market::market_grade(w, p.player.position, market::consensus(w, i));
            Some(Deal {
                i,
                apy: k.apy(),
                worth: market::market_price(w, p.player.position, view, c.credited, p.player.age),
                scale: crate::world::people::rule_priced(w, c),
                new: k.signed + 1 >= year && k.kind != money::Kind::Rookie,
            })
        })
        .collect();
    let mut out = HashMap::new();
    for d in &deals {
        let p = &w.people[d.i];
        let Some(r) = role(d.i).filter(|_| !d.scale && d.apy > 0.0) else { continue };
        // A man who just signed minds nobody's money (`people::just_signed`).
        if crate::world::people::just_signed(w, d.i) {
            continue;
        }
        let feels = care(p) * plays(r);
        if feels < SHRUG {
            continue;
        }
        // What he is worth in his own eyes.
        let worth = d.worth * (POINT * (self_view(p) - p.player.overall())).same_exp();
        let mut best = None;
        for m in deals.iter().filter(|m| m.i != d.i) {
            let q = &w.people[m.i];
            let k = q.pro.as_ref().and_then(|c| c.contract.as_ref());
            if k.is_some_and(|k| k.kind == money::Kind::Rookie && k.signed >= 2011)
                || q.player.position != p.player.position && !m.new
            {
                continue;
            }
            let times = m.apy / (d.apy * (m.worth / worth).max(1.0));
            worse(&mut best, Heard { mate: m.i, makes: m.apy, bothers: feels * out_of_line(times, STARTS.1) });
        }
        if let Some(h) = best {
            out.insert(d.i, h);
        }
    }
    out
}

/// Everyone on a team who minds a teammate's pay today, by the roles they
/// had last (`Person::last_role`; an NFL club's depth chart). Nobody in
/// high school or the other pro leagues.
pub fn room(w: &World, team: Team) -> HashMap<usize, Heard> {
    let roster = team.roster(w);
    match team {
        Team::College(_) => college(w, &roster, |i| w.people[i].last_role),
        Team::Nfl(t) => club(w, &roster, |i| Some(crate::world::people::club_role(w, t, i))),
        _ => HashMap::new(),
    }
}
