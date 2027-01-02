//! Section 5 topics 2-5 and the NFL year's money dates: agents (topic 3),
//! how each team prices a player (topic 2), the player's hidden ideal
//! package and the perfect offer with the 85% and seven-day rule (topics 4
//! and 5), free agency with its tampering window and boards, re-signing,
//! tags, tenders and offer sheets, fifth-year options, extensions,
//! holdouts and hold-ins, restructures and cap casualties, reserve/future
//! deals, waivers and the cash spending floor. AI teams run every step
//! under the same rules a manager will. Sizes are Claude's, proposed, not
//! confirmed, unless a comment names the real rule.

use super::release::{self, if_cut};
use super::{DeadCharge, DeadWhy, Status, grade, money, office::Mode, payroll, release_with, space};
use crate::calendar::{Date, Event, Kind, Level as CalLevel, Loudness};
use crate::league::depth_slots;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::world::character;
use crate::world::folk::roster_call::LevelMarks;
use crate::world::front_office::{self as fo, Duty};
use crate::world::news::count;
use crate::world::season::{key_normal, key_uniform};
use crate::world::wlog::Why;
use crate::world::{Stage, World};

// --- People around the deal ---------------------------------------------------------------

/// A player's hidden goals (topic 3: set by his personality, read only
/// through what he does): the weights he puts on each part of an offer,
/// and the traits that drive holdouts and disputes. Drawn once from his
/// id and personality, so they never change.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Goals {
    pub money: f64,
    pub security: f64,
    pub winning: f64,
    pub role: f64,
    pub city: f64,
    pub home: f64,
    pub loyalty: f64,
    /// Holdout drive: how much being underpaid eats at him.
    pub greed: f64,
    /// Fights in public, fires his agent.
    pub temper: f64,
    /// Negotiates without an agent (Lamar Jackson; rare).
    pub alone: bool,
}

pub fn goals(w: &World, i: usize) -> Goals {
    let p = &w.people[i];
    let id = p.player.id as u64;
    let k = |salt: u64| clamp(0.5 + 0.2 * key_normal(w.options.seed as u64 ^ 0x60A1 ^ salt, id), 0.05, 1.0);
    let per = &p.player.personality;
    let love = (per.love_of_game - 10.0) / 10.0;
    let comp = (per.competitiveness - 10.0) / 10.0;
    Goals {
        money: clamp(k(1) - 0.15 * love + 0.1 * (0.5 - p.bg.money), 0.05, 1.0),
        security: clamp(k(2) + 0.2 * (0.5 - p.bg.money), 0.05, 1.0),
        winning: clamp(k(3) + 0.2 * comp, 0.05, 1.0),
        role: clamp(k(4) + 0.1 * comp, 0.05, 1.0),
        city: k(5),
        home: clamp(0.3 * k(6) + 0.5 * p.stay_home, 0.0, 1.0),
        // Section 6 topic 1: loyalty, greed and temper are his personality's.
        loyalty: clamp(0.5 + 0.45 * per.traits.z(crate::player::Trait::Loyalty) + 0.05 * k(7), 0.05, 1.0),
        greed: clamp(0.5 + 0.45 * per.traits.z(crate::player::Trait::Greed) + 0.05 * k(8), 0.05, 1.0),
        temper: clamp(0.5 + 0.45 * per.traits.z(crate::player::Trait::Temper) + 0.05 * k(9), 0.05, 1.0),
        alone: key_uniform(w.options.seed as u64 ^ 0xA10E, id) < 0.003,
    }
}

/// An agent (topic 3): NFLPA-certified, fee capped at 3%. Agencies run from
/// one-man shops to giants; size brings leverage and information. His
/// honesty sets how often he claims interest that isn't there; GMs learn
/// it from dealing with him, and that history carries across his clients.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Agent {
    pub name: String,
    pub agency: String,
    /// 1 one-man shop, 2 a mid-size agency, 3 a giant.
    pub size: u8,
    pub skill: f64,
    pub honesty: f64,
    /// Every man he has signed over the years, less the ones who fired him.
    /// Nobody takes a retired man off, so whom he works for today is
    /// `clients`, counted from the men themselves.
    pub clients: u32,
    /// Each team's trust in him, -1 to 1 (bluffs called, promises kept).
    pub rel: Vec<f64>,
    pub fired: u32,
    /// A woman (`agent_women`); a man in a file from before the draw.
    #[serde(default)]
    pub she: bool,
}

/// The share of NFLPA-certified agents who are women: 34 of 800 about 2017
/// (Sports Business Journal) and 88 of 994 in 2024 (the NFLPA's count),
/// fewer before (1995 about 2%; proposed, not confirmed).
pub(crate) fn agent_women(year: i32) -> f64 {
    let x = clamp((year - 1995) as f64 / 29.0, 0.0, 1.0);
    0.02 + 0.07 * x
}

/// Agencies' names (generated: no real agency is named).
const AGENCY_WORDS: [&str; 12] = [
    "Summit",
    "Pinnacle",
    "Lakeshore",
    "Meridian",
    "Keystone",
    "Bluewater",
    "Ironside",
    "Northstar",
    "Granite",
    "Liberty",
    "Sterling",
    "Harbor",
];

pub(crate) fn staff_agents(w: &mut World) {
    let mut rng = Rng::new(w.options.seed ^ 0xA6E7_7500);
    let n = ((180.0 * w.options.scale.max(0.2)).round() as usize).max(40);
    let teams = w.nfl.len();
    let year = w.year;
    for k in 0..n {
        // Six giants with several agents each, about thirty mid-size
        // agencies, the rest one-man shops (proposed sizes).
        let size = if k < 30 {
            3
        } else if k < 80 {
            2
        } else {
            1
        };
        let eth = if rng.chance(0.25) {
            super::super::ethnicity::Ethnicity::Black
        } else {
            super::super::ethnicity::Ethnicity::White
        };
        let born = year - rng.int(30, 60);
        let name = super::super::names::person_name(eth, born, &mut rng);
        // A woman by the era's share, on a key of her place in the list,
        // so the world's own draws stay as they were.
        let seed = w.options.seed as u64 ^ 0xA6E7_5E00;
        let she = key_uniform(seed, k as u64) < agent_women(year);
        let name = if she {
            let mut r = Rng::new((key_uniform(seed ^ 1, k as u64) * u32::MAX as f64) as u32);
            crate::world::folk::cast::as_woman(&name, eth, born, &mut r)
        } else {
            name
        };
        let agency = match size {
            3 => format!("{} Sports Group", AGENCY_WORDS[k % 6]),
            2 => format!("{} Athletes", AGENCY_WORDS[(k * 7) % AGENCY_WORDS.len()]),
            _ => format!("{} Sports Management", crate::world::names::surname_of(&name)),
        };
        let skill = clamp(rng.normal(9.0 + 2.5 * size as f64, 3.0), 1.0, 20.0);
        w.market.agents.push(Agent {
            name,
            agency,
            size,
            skill,
            honesty: clamp(rng.normal(0.7, 0.18), 0.1, 1.0),
            clients: 0,
            rel: vec![0.0; teams],
            fired: 0,
            she,
        });
    }
}

/// The men in pro football each agent works for today, by agent.
pub fn clients(w: &World) -> Vec<u32> {
    let mut n = vec![0; w.market.agents.len()];
    for p in w.people.iter().filter(|p| p.stage == Stage::Pro) {
        if let Some(x) = p.pro.as_ref().and_then(|c| c.agent).and_then(|a| n.get_mut(a)) {
            *x += 1;
        }
    }
    n
}

/// Gives a pro an agent when he has none: the giants sign most of the
/// first round, smaller shops the late picks and the undrafted (real
/// shape, proposed shares).
pub(crate) fn sign_agent(w: &mut World, i: usize) {
    if w.market.agents.is_empty() || goals(w, i).alone {
        return;
    }
    let Some(c) = w.people[i].pro.as_ref() else { return };
    if c.agent.is_some() {
        return;
    }
    let round = c.draft.map_or(9, |d| d.1);
    let big = match round {
        1 => 0.75,
        2 | 3 => 0.5,
        4..=7 => 0.3,
        _ => 0.15,
    };
    let id = w.people[i].player.id as u64;
    let u = key_uniform(w.options.seed as u64 ^ 0xA6E1, id ^ (w.year as u64) << 40);
    let want = if u < big {
        3
    } else if u < big + 0.4 {
        2
    } else {
        1
    };
    let pool: Vec<usize> = (0..w.market.agents.len()).filter(|&a| w.market.agents[a].size == want).collect();
    if pool.is_empty() {
        return;
    }
    let v = key_uniform(w.options.seed as u64 ^ 0xA6E2, id ^ (w.year as u64) << 40);
    let a = pool[(v * pool.len() as f64) as usize % pool.len()];
    w.market.agents[a].clients += 1;
    w.people[i].pro.as_mut().unwrap().agent = Some(a);
    // His agent's money before his last college game (infractions lane IF2).
    crate::world::infractions::acts::agent_signed(w, i, a);
}

/// A player fires his agent (a bluff that cost him, a deal below his
/// worth) and signs with another.
pub(crate) fn fire_agent(w: &mut World, i: usize, why: &str) {
    let Some(a) = w.people[i].pro.as_ref().and_then(|c| c.agent) else { return };
    w.market.agents[a].fired += 1;
    w.market.agents[a].clients = w.market.agents[a].clients.saturating_sub(1);
    w.people[i].pro.as_mut().unwrap().agent = None;
    w.market.year_mut(w.year).agents_fired += 1;
    let old = w.market.agents[a].name.clone();
    sign_agent(w, i);
    let p = &mut w.people[i];
    let age = p.row_age();
    p.note(format!("Fired his agent {old} at {age} ({why})."));
}

// --- Prices -------------------------------------------------------------------------------------

/// What the league's game tape and stat sheets say about his last season,
/// on the rating scale: (efficiency in context, totals). Efficiency is the
/// engine's per-play grade, which already judges each play against what it
/// faced (a stacked box, a weak line), so a Derrick Henry on a bad team
/// reads well and empty volume doesn't (topic 2 question 1). Totals rank
/// his stat line among his position's starters. None for a season on the
/// stand-in or a small sample.
pub(crate) fn production(w: &World, i: usize) -> Option<(f64, f64)> {
    let p = &w.people[i];
    let id = p.player.id;
    let s = p.pro.as_ref()?.seasons.iter().rev().find(|s| s.year < w.year || s.games > 0)?;
    if s.stats.graded < 150 {
        return None;
    }
    let eff = s.stats.grade();
    let tot = w.market.totals.get(&id).copied().unwrap_or(60.0);
    Some((eff, tot))
}

/// Ranks last season's stat lines at each position (totals), once a
/// year at the league year: the stats-reading GM's view.
pub(crate) fn rank_totals(w: &mut World) {
    let year = w.year;
    let mut by_pos: Vec<Vec<(u32, f64)>> = vec![Vec::new(); crate::positions::POSITION_COUNT];
    for p in &w.people {
        if p.stage != Stage::Pro {
            continue;
        }
        let Some(s) = p.pro.as_ref().and_then(|c| c.seasons.iter().find(|s| s.year == year - 1)) else { continue };
        if s.stats.graded < 150 {
            continue;
        }
        by_pos[p.player.position.index()].push((p.player.id, super::honors::stats_value(&s.stats, p.player.position)));
    }
    w.market.totals.clear();
    for list in by_pos.iter_mut() {
        list.sort_by(|a, b| b.1.same_cmp(&a.1));
        let n = list.len().max(1) as f64;
        for (k, &(id, _)) in list.iter().enumerate() {
            // Top of the position 90, the median 66, the bottom about 45.
            let pct = 1.0 - k as f64 / n;
            w.market.totals.insert(id, 45.0 + 45.0 * pct.same_powf(1.4));
        }
    }
}

/// Honors in his last three seasons (Pro Bowls, All-Pro twice).
fn honors(w: &World, i: usize) -> f64 {
    let year = w.year;
    w.people[i].pro.as_ref().map_or(0.0, |c| {
        c.seasons
            .iter()
            .filter(|s| s.year >= year - 3)
            .map(|s| if s.pro_bowl { 1.0 } else { 0.0 } + if s.all_pro > 0 { 2.0 } else { 0.0 })
            .sum()
    })
}

/// The league's consensus read of a player, on the rating scale: his tape
/// and his numbers half and half, his name a little.
pub fn consensus(w: &World, i: usize) -> f64 {
    // A kicker's kicks count with his rating (realism audit item 18).
    let ovr = super::kicks::seen(w, i);
    let prod = production(w, i).map_or(0.0, |(e, t)| clamp(0.5 * e + 0.5 * t - ovr, -6.0, 6.0));
    ovr + 0.3 * prod + 0.5 * honors(w, i).min(4.0)
}

/// Where a read sits in the market, on the price curve's grade scale:
/// real contracts are benchmarked on comparables, so a player is priced by
/// his rank among the league's veterans at his position, not by the raw
/// number. The rank, over the starting places at the position across the
/// league, reads off the real pay ladder (`ladder_share`), and the result
/// is the grade `money::market_share` turns into that share of the top
/// five. Thresholds on this scale (a 90 is top-five money, an 80 the top
/// third of the starters) hold whatever the league's talent drifts to.
pub fn market_grade(w: &World, pos: Position, read: f64) -> f64 {
    let list = &w.market.ladder[pos.index()];
    if list.is_empty() {
        return read;
    }
    // Veterans above him (the list runs best first). Below every veteran
    // there is no comparable, so his place is his rank among everyone at
    // the position, young players included (trial 9 finding 14: a ladder
    // of veterans alone, often shorter than twice the starting places,
    // read a fringe young player as a role player worth about $4M).
    let above = list.partition_point(|&g| g > read);
    let places = (w.market.teams.max(1) * depth_slots(pos).starters.max(1)) as f64;
    let rank = match w.market.depth.get(pos.index()) {
        Some(all) if above == list.len() && !all.is_empty() => all.partition_point(|&g| g > read).max(above),
        _ => above,
    };
    let s = (rank as f64 + 0.5) / places;
    if s > 2.0 {
        // Below every place a team pays for: under the market's floor.
        return (66.0 - 4.0 * (s - 2.0)).max(50.0);
    }
    let ladder = 66.0 + 24.0 * ladder_share(pos, s).same_powf(1.0 / 1.6);
    top_grade(list, read).map_or(ladder, |t| ladder.max(t))
}

/// Grade points a read point above the market's top five is worth at the
/// very top (realism audit items 1 and 4, Cain 2026-11-15: "there is top
/// and there is elite"). Proposed, not confirmed: sized on the seed 1
/// world so the league's best usually reads about where the real ladder's
/// top sits (1.12-1.15 times the top five) and a clear best breaks far
/// past it, as Mahomes did in 2020 (1.34 times) and Donald in 2018.
pub const TOP_PER_POINT: f64 = 0.6;

/// Where pay at the very top comes from: his edge over the market's best.
/// For a read in the top five veterans at the position, those five, with
/// him among them (in for the fifth when he isn't on the list at this
/// read), set the bar; a read on
/// it is top-five money (grade 90) and every point above it pays on up the
/// price curve with no end. Before, rank alone set the top, so the best
/// was paid the same however far ahead he stood.
fn top_grade(list: &[f64], read: f64) -> Option<f64> {
    // Only the top five: below them the ladder's rank sets the price.
    if list.len() < 5 || read < list[4] {
        return None;
    }
    let mut five = [list[0], list[1], list[2], list[3], list[4]];
    if read > five[4] && !five.iter().any(|&g| (g - read).abs() < 1e-9) {
        five[4] = read;
    }
    let bar = five.iter().sum::<f64>() / 5.0;
    Some(90.0 + TOP_PER_POINT * (read - bar))
}

/// The real pay ladder: a contract's average a year as a share of the top
/// five's, by rank over the starting places league-wide (0.5 is the 16th
/// best of 32 starters). Read from OverTheCap's position lists on
/// 2026-10-17: edge rushers 1.0 at the top five, 0.76 at 8th, 0.55 at 16th,
/// 0.32 at 32nd, 0.12 at 64th, 0.06 at 96th (cornerbacks and wide
/// receivers alike); quarterbacks flat near the top (12th still 0.90 of the
/// top five), then a cliff to the bridge starters and backups.
/// Proposed, not confirmed.
fn ladder_points(pos: Position) -> &'static [(f64, f64)] {
    const GENERAL: [(f64, f64); 9] = [
        (0.0, 1.15),
        (0.06, 1.0),
        (0.125, 0.78),
        (0.25, 0.58),
        (0.5, 0.36),
        (0.75, 0.2),
        (1.0, 0.11),
        (1.5, 0.055),
        (2.0, 0.0),
    ];
    const QB: [(f64, f64); 8] =
        [(0.0, 1.12), (0.1, 1.0), (0.375, 0.9), (0.5, 0.6), (0.75, 0.3), (1.0, 0.13), (1.5, 0.05), (2.0, 0.0)];
    if pos == Position::QB { &QB } else { &GENERAL }
}

fn ladder_share(pos: Position, s: f64) -> f64 {
    let pts = ladder_points(pos);
    let s = s.max(0.0);
    for k in 1..pts.len() {
        let (s1, f1) = pts[k];
        if s <= s1 {
            let (s0, f0) = pts[k - 1];
            return f0 + (f1 - f0) * (s - s0) / (s1 - s0);
        }
    }
    0.0
}

/// The year's pay ladders: every veteran's consensus read at each position
/// (four seasons on the books, or a veteran deal), best first.
pub(crate) fn set_ladders(w: &mut World) {
    let year = w.year;
    let mut lists: Vec<Vec<f64>> = vec![Vec::new(); crate::positions::POSITION_COUNT];
    let mut depth: Vec<Vec<f64>> = vec![Vec::new(); crate::positions::POSITION_COUNT];
    let mut work = Vec::new();
    for i in 0..w.people.len() {
        let p = &w.people[i];
        if p.stage != Stage::Pro {
            continue;
        }
        let Some(c) = p.pro.as_ref() else { continue };
        let veteran = c.accrued >= 4
            || c.contract.as_ref().is_some_and(|k| {
                !matches!(
                    k.kind,
                    money::Kind::Rookie | money::Kind::Undrafted | money::Kind::Future | money::Kind::PracticeSquad
                )
            });
        if c.held() || c.status == Status::FreeAgent {
            let read = consensus(w, i);
            depth[p.player.position.index()].push(read);
            work.push(p.player.personality.work_ethic);
            if veteran {
                lists[p.player.position.index()].push(read);
            }
        }
    }
    for l in lists.iter_mut().chain(depth.iter_mut()) {
        l.sort_by(|a, b| b.same_cmp(a));
    }
    w.market.ladder = lists;
    let n = work.len().max(1) as f64;
    let usual = work.iter().sum::<f64>() / n;
    w.market.workers = (usual, (work.iter().map(|x| (x - usual) * (x - usual)).sum::<f64>() / n).sqrt());
    w.market.needs = (0..w.nfl.len()).map(|t| super::scouts::needs_workers(w, t)).collect();
    w.market.lines = crate::league::starter_lines(&w.nfl).to_vec();
    w.market.depth = depth;
    w.market.teams = super::super::franchise::active_teams_in(w, year).len();
}

/// The ranks, over the starting places at a position across the league, that
/// `rank_pay` reads the real pay at.
const RANKS: [f64; 11] = [0.06, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 1.0, 1.25, 1.5, 2.0];

/// What the man at each of `RANKS` earns a year at his own position, as a
/// share of the five best paid there: every veteran deal on the books in
/// 2022 to 2025 (`data/real-world/nfl_pay_ladders.json`).
fn rank_pay(pos: Position) -> Option<[f64; 11]> {
    Some(match pos {
        Position::QB => [1.0, 0.96, 0.87, 0.75, 0.56, 0.23, 0.13, 0.07, 0.04, 0.02, 0.01],
        Position::RB => [1.0, 0.86, 0.67, 0.49, 0.37, 0.27, 0.20, 0.14, 0.10, 0.08, 0.07],
        Position::WR => [1.0, 0.76, 0.53, 0.28, 0.13, 0.07, 0.05, 0.04, 0.03, 0.03, 0.01],
        Position::TE => [1.0, 0.92, 0.81, 0.61, 0.47, 0.37, 0.26, 0.16, 0.09, 0.08, 0.06],
        Position::OT => [1.0, 0.82, 0.72, 0.57, 0.35, 0.20, 0.11, 0.05, 0.04, 0.03, 0.01],
        Position::IOL => [1.0, 0.76, 0.49, 0.30, 0.18, 0.11, 0.07, 0.05, 0.04, 0.01, 0.01],
        Position::EDGE => [1.0, 0.76, 0.57, 0.46, 0.31, 0.20, 0.15, 0.06, 0.03, 0.02, 0.01],
        Position::DT => [1.0, 0.81, 0.63, 0.46, 0.38, 0.27, 0.20, 0.11, 0.07, 0.05, 0.04],
        Position::LB => [1.0, 0.64, 0.46, 0.33, 0.25, 0.17, 0.13, 0.07, 0.06, 0.05, 0.01],
        Position::CB => [1.0, 0.83, 0.61, 0.44, 0.31, 0.20, 0.15, 0.08, 0.06, 0.05, 0.04],
        Position::S => [1.0, 0.79, 0.52, 0.34, 0.20, 0.15, 0.11, 0.06, 0.05, 0.01, 0.01],
        _ => return None,
    })
}

/// The share of the cap a man of this market grade costs a year at his
/// position before his age. The grade is a rank (`market_grade`), and the
/// rank reads what the man there really earns at his own position
/// (`rank_pay`). Before, one ladder read off the edge rushers priced every
/// position, so the 48th receiver of 96 starters cost 36% of the top five's
/// pay (real 13%) and a middling guard or safety about twice his real price:
/// clubs spent their room on the first few and the rest had no club by the
/// draft (`docs/trials/middling-starters.md`). From a grade of 90 his edge
/// over the best sets it (`top_grade`). A Gen 2 career keeps the old curve.
pub fn going_share(w: &World, year: i32, pos: Position, grade: f64) -> f64 {
    let top = top5(w, year, pos);
    let by_grade = money::market_share(top, grade);
    if w.open_development() || grade >= 90.0 {
        return by_grade;
    }
    let Some(pay) = rank_pay(pos) else { return by_grade };
    let pts = ladder_points(pos);
    let f = ((grade - 66.0) / 24.0).max(0.0).same_powf(1.6);
    let k = (1..pts.len()).find(|&k| f >= pts[k].1).unwrap_or(pts.len() - 1);
    let ((s0, f0), (s1, f1)) = (pts[k - 1], pts[k]);
    let s = s0 + (s1 - s0) * ((f0 - f) / (f0 - f1).max(1e-9)).clamp(0.0, 1.0);
    let k = (1..RANKS.len() - 1).find(|&k| s <= RANKS[k]).unwrap_or(RANKS.len() - 1);
    let x = ((s - RANKS[k - 1]) / (RANKS[k] - RANKS[k - 1])).clamp(0.0, 1.0);
    (top * (pay[k - 1] + (pay[k] - pay[k - 1]) * x)).max(0.004)
}

/// What a veteran of this grade costs a year on the open market at his age
/// (no record limit: realism audit item 4).
pub(crate) fn market_price(w: &World, pos: Position, view: f64, credited: u32, age: u32) -> f64 {
    let year = w.year;
    let price = money::price_cap(year) * going_share(w, year, pos, view);
    (price * decline(pos, age)).max(money::minimum(year, credited))
}

/// The position's top-five share of the cap in a league year: the real
/// market's through 2026 (`money::REAL_TOP5`), then the world's own
/// (`set_shares`).
pub fn top5(w: &World, year: i32, pos: Position) -> f64 {
    shares(w, year)[pos.index()]
}

/// Every position's top-five share in a league year (`top5`).
pub fn shares(w: &World, year: i32) -> [f64; POSITION_COUNT] {
    if year <= money::REAL_TO {
        return std::array::from_fn(|k| money::real_top5(year, Position::ALL[k]));
    }
    w.market.shares.iter().rev().find(|x| x.0 <= year).map_or_else(|| shares(w, money::REAL_TO), |x| x.1)
}

/// How far a year's heat moves a market (proposed, not confirmed): half of
/// what clubs paid over the going rate, against the heat of the first year
/// the world measured, and a fifth of the way back toward the last real
/// market each year, so a market moves with its deals and doesn't run off.
const HEAT_MOVE: f64 = 0.5;
const HEAT_PULL: f64 = 0.2;

/// After the real years the markets move with the world's own (realism
/// audit item 3, Cain 2026-11-15): each year a position's top-five share
/// moves by how hot last year's deals were, what its clubs paid over the
/// going rate for the players they signed (`note_heat`), against that
/// position's usual heat (the first year measured, which holds what clubs
/// always add: a contender's premium, need, bidding). The cap is shared, so
/// the markets are then scaled together to keep the league's top pay the
/// same share of it (each position weighed by its starters): one position
/// gains what the others give. Set at the tag window, before the ladders.
pub(crate) fn set_shares(w: &mut World) {
    let year = w.year;
    if year <= money::REAL_TO || w.market.shares.iter().any(|x| x.0 == year) {
        return;
    }
    let prev = shares(w, year - 1);
    let last = shares(w, money::REAL_TO);
    let heat = |y: &MarketYear, k: usize| y.heat.get(k).filter(|h| h[1] > 0.0).map(|h| h[0] / h[1]);
    let mut raw = [0.0; POSITION_COUNT];
    for k in 0..POSITION_COUNT {
        let base = w.market.years.iter().filter(|y| y.year >= money::REAL_TO).find_map(|y| heat(y, k));
        let now = w.market.years.iter().find(|y| y.year == year - 1).and_then(|y| heat(y, k));
        let moved = match (base, now) {
            (Some(b), Some(n)) if b > 0.0 => (n / b).same_powf(HEAT_MOVE),
            _ => 1.0,
        };
        raw[k] = prev[k] * moved * (last[k] / prev[k]).same_powf(HEAT_PULL);
    }
    let weigh = |v: &[f64; POSITION_COUNT]| -> f64 {
        Position::ALL.iter().map(|&p| depth_slots(p).starters.max(1) as f64 * v[p.index()]).sum()
    };
    let scale = weigh(&prev) / weigh(&raw).max(1e-9);
    let next: [f64; POSITION_COUNT] = std::array::from_fn(|k| raw[k] * scale);
    w.market.shares.push((year, next));
}

/// A deal signed at the top of a market (its going rate at least half the
/// top five's): what he got and his going rate at the consensus read, for
/// next year's heat (`set_shares`).
pub(crate) fn note_heat(w: &mut World, i: usize, apy: f64) {
    let year = w.year;
    let p = &w.people[i];
    let pos = p.player.position;
    let credited = p.pro.as_ref().map_or(0, |c| c.credited);
    let going = market_price(w, pos, market_grade(w, pos, consensus(w, i)), credited, p.player.age);
    if going < 0.5 * top5(w, year, pos) * money::price_cap(year) {
        return;
    }
    let y = w.market.year_mut(year);
    if y.heat.len() < POSITION_COUNT {
        y.heat.resize(POSITION_COUNT, [0.0; 2]);
    }
    y.heat[pos.index()][0] += apy;
    y.heat[pos.index()][1] += going;
}

/// Past his position's prime a team pays for the decline it expects over
/// the deal: about 4% less a year for three years past it, then 9% a year
/// as the cliff nears, to 40% (real: Cousins at 35 at about 88% of the top
/// five's pay, Brees at 39 and Rivers at 38 at about 70%; at 40 about half,
/// and a 40-year-old who has lost a step gets a one-year backup's deal, as
/// Flacco did at 39 and Rodgers a short one at 41; Brady at 43 at 70% after
/// a title is the rare exception).
pub fn decline(pos: Position, age: u32) -> f64 {
    let past = age.saturating_sub(prime_end(pos)) as f64;
    (1.0 - 0.04 * past - 0.05 * (past - 3.0).max(0.0)).max(0.4)
}

/// The age a position's prime ends at (the class model's decline).
pub(crate) fn prime_end(pos: Position) -> u32 {
    match pos {
        Position::RB => 28,
        Position::QB | Position::K | Position::P | Position::LS => 33,
        Position::OT | Position::IOL => 30,
        _ => 29,
    }
}

/// How a team values a player (topic 2 and topic 7): its own grade, moved
/// toward his tape or his totals by the GM's lean, with each GM bias at its
/// hidden strength, his fit in the team's own systems (topic 8), the age
/// curve over a deal, and then the team's price a year by its need and its
/// mode. Returns (the team's read, its walk-away price a year).
///
/// A recent off-field case lowers the price and never the read (live talks
/// lane 8, `case_cut`): the read says how he plays, and the depth chart and
/// the squad's cuts and signings run on it.
pub(crate) fn worth(w: &World, t: usize, i: usize) -> (f64, f64) {
    worth_heard(w, t, i, 0.0)
}

/// `worth` as the front office weighs him after hearing its coaches:
/// `word` is what their call puts on its read (`super::coaches_word`, minus
/// `COACHES_RELEASE` for a man they would release, more where the head
/// coach has the final say; 0 for everyone else). The club's spring moves
/// read it (`clear_room`).
pub(crate) fn worth_heard(w: &World, t: usize, i: usize, word: f64) -> (f64, f64) {
    let (view, apy, rel) = worth_clean(w, t, i, word, false);
    (view, less_case(w, t, i, apy, rel))
}

/// A club's price after what a recent off-field case takes off it.
fn less_case(w: &World, t: usize, i: usize, apy: f64, rel: f64) -> f64 {
    let cut = case_cut(w, t, i, rel);
    if cut <= 0.0 {
        return apy;
    }
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    (apy * (1.0 - cut)).max(money::minimum(w.year, credited))
}

/// How long a man looks for the deal he wanted: after these days on the
/// market without one he takes a year (`decay`; proposed, not confirmed).
const ONE_YEAR_AFTER: i32 = 42;

/// What club `t` would bid for free agent `i` on the open market in league
/// year `cap_year`: its read of him, the most it pays a year and the years
/// it offers.
///
/// A club that counts its money puts it into men who will still be good in
/// two years, so it takes something off an older man even for one season
/// (the age curve over a deal, a rebuilding club's cut on men of 28 and
/// older). A club with money left over (`late::flush`) has nothing better
/// to do with it this year: it prices a one-year deal on this season alone
/// and pays over its price. So a rebuilding club with a cheap roster and a
/// cap to spend rents veterans, as real ones do. Six weeks in, when a man
/// only looks for one year (`decay`), every club prices him that way.
pub(crate) fn bid(w: &World, t: usize, i: usize, ideal: &Ideal, cap_year: i32) -> (f64, f64, u32) {
    let p = &w.people[i].player;
    let flush = super::late::flush(w, t, cap_year);
    let (view, walk) = worth(w, t, i);
    let years = money::usual_years(p.position, market_grade(w, p.position, view), p.age);
    let years = if ideal.years == 1 { 1 } else { years };
    let late = w.today > ideal.opened.add(ONE_YEAR_AFTER);
    let (view, walk) = if years == 1 && (late || flush > 1.0) {
        let (view, apy, rel) = worth_clean(w, t, i, 0.0, true);
        (view, less_case(w, t, i, apy, rel))
    } else {
        (view, walk)
    };
    (view, walk * flush, years)
}

/// What a recent off-field case takes off club `t`'s price for him, as a
/// share (`case_cut` on the club's own read): the trades' draft read of a
/// man the league hasn't seen play takes the same off (gap 3).
pub(crate) fn price_cut(w: &World, t: usize, i: usize) -> f64 {
    if w.people[i].pro.as_ref().and_then(|c| c.case).is_none() {
        return 0.0;
    }
    case_cut(w, t, i, worth_clean(w, t, i, 0.0, false).2)
}

/// The most a recent case takes off a club's price (proposed, not
/// confirmed).
pub const CASE_CAP: f64 = 0.15;

/// What a recent off-field case takes off a club's price a year for a
/// player, as a share from 0 to `CASE_CAP` (live talks lane 8; `rel` is the
/// club's read of him on the market's grade scale).
///
/// Real: on average an arrest costs little. Sailofsky (2022, Violence
/// Against Women) followed the 117 players arrested for violence against
/// women in 2000-2019: a negligible effect on their careers, none for an
/// average or better player, a little more in the later years. A Temple
/// working paper (Weiss) found no change in total pay after an arrest. The
/// men it does cost are role players: Michael Floyd's $1.5M year in 2017
/// after a DUI, Junior Galette at the minimum in 2015, Greg Hardy's 2015
/// deal that paid by the game. Stars kept their price (Tyreek Hill's 2019
/// extension, Ezekiel Elliott's in 2019). So the share is small, shrinks
/// with how good the club thinks he is, and fades.
///
/// Every size is proposed, not confirmed:
/// - by kind: 10% for a domestic case of 2015 or later (the league's
///   six-game policy of December 2014), 6% for the other violent ones (assault,
///   weapons, a domestic case before 2015), 4% for the rest (DUI, drugs,
///   PEDs, gambling, theft);
/// - 0.4 of that when the league ended the case without a suspension;
/// - all of it for a year, then less each day to nothing at three years
///   (`PastCase::recent`);
/// - all of it for a player at the last starter's level or below (a market
///   grade of 72), a quarter of it for one in the top quarter of the
///   league's starters and above (84), a straight line between;
/// - half again when another case of his was still recent;
/// - a quarter more at a careful GM, a quarter less at one who takes
///   chances (`Gm::risk`).
pub(crate) fn case_cut(w: &World, t: usize, i: usize, rel: f64) -> f64 {
    use crate::world::people::Trouble;
    let Some(pc) = w.people[i].pro.as_ref().and_then(|c| c.case) else { return 0.0 };
    let recent = pc.recent(w.today);
    if recent <= 0.0 {
        return 0.0;
    }
    let kind = match pc.kind {
        Trouble::Domestic if pc.day.year() >= 2015 => 0.10,
        Trouble::Domestic | Trouble::Assault | Trouble::Weapons => 0.06,
        _ => 0.04,
    };
    let ended = if pc.games == Some(0) { 0.4 } else { 1.0 };
    let leeway = 1.0 - 0.75 * clamp((rel - 72.0) / 12.0, 0.0, 1.0);
    let again = if pc.again { 1.5 } else { 1.0 };
    let club = 1.25 - 0.5 * clamp(w.clubs[t].office.gm.risk, 0.0, 1.0);
    (kind * ended * recent * leeway * again * club).min(CASE_CAP)
}

/// What recent cases cost the men who have one, for the trial tools
/// (`play_on`): how many pros on a club's books have a recent case, and
/// their average price a year at their own club without the case and with
/// it.
pub fn case_prices(w: &World) -> (usize, f64, f64) {
    let (mut n, mut clean, mut priced) = (0usize, 0.0, 0.0);
    for i in 0..w.people.len() {
        let Some(c) = w.people[i].pro.as_ref() else { continue };
        let Some(t) = c.team else { continue };
        if w.people[i].stage != Stage::Pro || !c.held() || c.case.is_none_or(|pc| pc.recent(w.today) <= 0.0) {
            continue;
        }
        n += 1;
        clean += worth_clean(w, t, i, 0.0, false).1;
        priced += worth(w, t, i).1;
    }
    let d = n.max(1) as f64;
    (n, clean / d, priced / d)
}

/// The club's read, its price a year before any off-field case, and his
/// place on the market's grade scale in the club's eyes, with its coaches'
/// word on him (`worth_heard`), for this season alone when `one_year`
/// (`bid`).
fn worth_clean(w: &World, t: usize, i: usize, word: f64, one_year: bool) -> (f64, f64, f64) {
    let year = w.year;
    let p = &w.people[i];
    let pos = p.player.position;
    let c = p.pro.as_ref();
    let o = &w.clubs[t].office;
    let gm = &o.gm;
    let cons = consensus(w, i);
    let view = read_of(w, t, i, word, cons) + fit_of(w, t, i);
    let age = p.player.age;
    let credited = c.map_or(0, |c| c.credited);
    let rel = market_grade(w, pos, view);
    // What it heard of how he works moves the price, never the read: the
    // depth chart and his place here run on how he plays (the cuts count
    // his work beside it, `character::stays`).
    let heard = view + character::pro(w, t, i, one_year);
    let mut apy = market_price(w, pos, market_grade(w, pos, heard), credited, age);
    // Where he would play here.
    let slots = depth_slots(pos);
    let better = ahead(w, t, i, view);
    let need = crate::career::need(&w.nfl[t], pos);
    if better < slots.starters {
        // Its own man is read by what it would be left with without him, and
        // it pays the going rate for the part of a starting job only he
        // fills: anyone as good on the market costs that.
        let hole = hole_without(w, t, i, view);
        apy *= 1.0 + 0.05 * hole.map_or(need, |h| h.0).clamp(0.0, 3.0);
        if let Some((_, share)) = hole {
            let going = market_price(w, pos, market_grade(w, pos, cons), credited, age);
            apy += (going - apy).max(0.0) * share;
        }
    } else if pos == Position::QB && better == 1 {
        // The backup quarterback plays when the starter is hurt: a fifth of
        // starts go to someone other than the week 1 starter (nflverse
        // games 2012-2024, 79.8% by him), so a club pays a good veteran
        // backup for that fifth (minor bug 95: 80-rated quarterbacks went
        // unsigned at 27-33 and retired; the share is real, its use here
        // proposed, not confirmed).
        apy = apy.min((apy * 0.2).max(money::minimum(year, credited) * 2.0));
    } else if better >= slots.starters + slots.rotation {
        apy = apy.min(money::minimum(year, credited) * 2.0);
    }
    apy *= match o.mode {
        Mode::Contend if better < slots.starters => 1.08,
        Mode::Rebuild if age >= 28 && !one_year => 0.8,
        Mode::Rebuild if age <= 25 => 1.05,
        _ => 1.0,
    };
    // Styles: a GM who won't pay running backs; 3.10 a pet position.
    if pos == Position::RB && !gm.pays_backs {
        apy = apy.min(money::price_cap(year) * 0.035);
    }
    if gm.fixation == Some(pos) {
        apy *= 1.1;
    }
    // 3.15 an owner who wants a splash after a bad year.
    if o.fans < -0.3 && rel >= 82.0 {
        apy *= 1.0 + 0.1 * o.owner.pr;
    }
    (view, apy.max(money::minimum(year, credited)), rel)
}

/// How club `t` reads man `i` as a player, his fit in its systems left out:
/// its own grade beside the league's consensus (`cons`), moved by the GM's
/// leans, and `word`, what its coaches' call puts on it (`worth_heard`). Free
/// agency and trades price this one read (`worth_clean`, `price`).
pub(crate) fn read_of(w: &World, t: usize, i: usize, word: f64, cons: f64) -> f64 {
    let year = w.year;
    let p = &w.people[i];
    let c = p.pro.as_ref();
    let gm = &w.clubs[t].office.gm;
    let own = grade(w, t, i);
    // 3.7 overconfidence: his own grade over the consensus.
    let mut view = cons + (own - cons) * (0.4 + 0.6 * gm.overconfidence);
    if let Some((eff, tot)) = production(w, i) {
        // 3.5 recency: last season counts more.
        let k = 0.2 + 0.2 * gm.recency;
        view += k * (gm.film_lean * (eff - view) + (1.0 - gm.film_lean) * (tot - view)).clamp(-8.0, 8.0);
    }
    // 3.9 name value.
    view += gm.name_value * 0.8 * honors(w, i).min(4.0);
    if let Some(c) = c {
        let ours = c.team == Some(t);
        // 3.3 "not my guy": the last regime's picks.
        if c.draft.is_some_and(|d| d.3 == t && !gm.drafted(d.0)) {
            view -= 2.0 * gm.not_my_guy;
        }
        // 3.4 loyalty to his own veterans; 3.1 sunk cost on a player he paid.
        if ours && c.seasons.iter().filter(|s| s.team == Some(t)).count() >= 3 {
            view += 1.5 * gm.loyalty;
        }
        if ours && c.contract.as_ref().is_some_and(|k| k.signed >= gm.since && k.apy() > money::price_cap(year) * 0.05)
        {
            view += 2.0 * gm.sunk_cost;
        }
    }
    // The coaches' word, where the front office has heard it (staff
    // urgency spec 5): one input beside the GM's own leans.
    view += word;
    // 3.8 risk appetite: upside in the young, a floor in the proven.
    if p.player.age <= 25 {
        view += 1.5 * (gm.risk - 0.5);
    }
    view
}

/// Topic 8: what his fit in club `t`'s systems puts on its read of him.
pub(crate) fn fit_of(w: &World, t: usize, i: usize) -> f64 {
    let p = &w.people[i].player;
    let fits = super::super::systems::fits(p, p.position, &w.system_norms);
    2.0 * w.clubs[t].office.power.fit_weight()
        * super::super::systems::fit_to(&fits, p.position, &w.clubs[t].installed)
}

/// What club `t` would be left with at his position without its own man `i`:
/// the need it would read there, and the share of a starting job he fills
/// (0 when the next man is as good, 1 when only he stands between the club
/// and an empty job). None for a man who isn't on its chart.
///
/// The men whose deals run out before he could be replaced don't count
/// (`handshake::stays`).
pub(crate) fn hole_without(w: &World, t: usize, i: usize, view: f64) -> Option<(f64, f64)> {
    use crate::career::{NEED_CAP, NEED_FLOOR, NEED_STEP, STARTER_LINE};
    let pos = w.people[i].player.position;
    let chart = w.nfl[t].depth.get(pos.index())?;
    if !chart.iter().any(|m| m.id == Some(i as u32)) {
        return None;
    }
    let closed = !fo::deals::window_open(w);
    let year = super::handshake::first_year(w);
    let mut held: Vec<f64> = chart
        .iter()
        .filter(|m| m.on_roster() && m.id != Some(i as u32))
        .filter(|m| !closed || m.id.is_none_or(|j| super::handshake::stays(w, j as usize, year)))
        .map(|m| m.rating)
        .collect();
    held.sort_by(|a, b| b.same_cmp(a));
    let starters = depth_slots(pos).starters;
    let line = w.market.lines.get(pos.index()).copied().unwrap_or(STARTER_LINE);
    let need = |last: Option<f64>| last.map_or(NEED_CAP, |r| clamp((line - r) / NEED_STEP, NEED_FLOOR, NEED_CAP));
    let without = need(starters.checked_sub(1).and_then(|k| held.get(k)).copied());
    // One of the jobs is empty even with him: he fills one all the same.
    if held.len() + 1 < starters {
        return Some((without, 1.0));
    }
    // With him: he pushes the last starter out, or takes the last job.
    let above = if starters >= 2 { held.get(starters - 2).copied() } else { Some(view) };
    let with = need(above.map(|a| a.min(view).max(held.get(starters - 1).copied().unwrap_or(0.0))));
    Some((without, clamp((without - with) / (NEED_CAP - NEED_FLOOR), 0.0, 1.0)))
}

// --- The ideal package and offers ------------------------------------------------------------------

/// What a player wants (topic 5 question 3): a hidden package built from his
/// own weights. Read only through tells, his agent and sit-downs.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ideal {
    pub apy: f64,
    /// Practical guarantee as a share of the total.
    pub gtd: f64,
    pub years: u32,
    /// Wants a starting job.
    pub start: bool,
    pub opened: Date,
    /// The best offer the market has put on the table for him since it
    /// opened, a year (`decay`): once he is on the market, what it really
    /// pays him. None before any offer.
    #[serde(default)]
    pub best: Option<f64>,
    /// His market pinned for a talk where your true points moved his ideal
    /// (negotiation item 3a, `front_office::nfl::ideal_of`): the points
    /// lower his ask toward his market, never his market itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market: Option<f64>,
}

/// An offer on the table.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    pub team: usize,
    pub apy: f64,
    pub years: u32,
    pub gtd: f64,
    /// A promised starting job (logged; topic 4 question 2).
    pub start: bool,
    /// The part of his discount your "I'll sign you help" buys as he
    /// believes it (negotiation item 4, `front_office::nfl`): 0 for every
    /// AI offer.
    #[serde(default, skip_serializing_if = "is_zero32")]
    pub help: f32,
    /// Paid up front by a club with room to spare (`up_front`): the bonus is
    /// first-year salary and the pay falls year by year. Settled when the
    /// offer is made, so the deal signed is the deal agreed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub front: bool,
    /// Year one's base at the veteran minimum and the money in the later
    /// years, as your own talks can write it (`front_office::nfl`): a club
    /// short of room this year signs a starter it means to keep that way.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub low: bool,
}

fn is_zero32(x: &f32) -> bool {
    *x == 0.0
}

/// A deal agreed and not yet signed: the seven-day window after an offer
/// at 85% of his ideal (another team can still sway him), or a verbal
/// agreement in the tampering window, which waits for the new league year.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Pending {
    pub person: usize,
    pub offer: Offer,
    pub score: f64,
    pub until: Date,
    pub verbal: bool,
}

/// An RFA offer sheet waiting on the old team (five days to match).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Sheet {
    pub person: usize,
    pub offer: Offer,
    pub old: usize,
    pub tender: money::Tender,
    pub until: Date,
}

/// The ideal at the moment his market opens: the consensus price moved by
/// how much money matters to him and his agent's skill, guarantees by his
/// grade and his need for security, the usual length moved by security.
pub(crate) fn ideal(w: &World, i: usize, d: Date) -> Ideal {
    let year = w.year;
    let p = &w.people[i];
    let g = goals(w, i);
    let c = p.pro.as_ref();
    let view = market_grade(w, p.player.position, consensus(w, i));
    let credited = c.map_or(0, |c| c.credited);
    let agent = c.and_then(|c| c.agent).map_or(8.0, |a| w.market.agents[a].skill);
    // His money goal and his agent move the ask, with no record limit
    // (realism audit item 4): the best ask what their edge is worth.
    let pos = p.player.position;
    let apy = market_price(w, pos, view, credited, p.player.age)
        * (1.0 + 0.2 * (g.money - 0.5))
        * (1.0 + 0.004 * (agent - 10.0));
    let base = if view >= 85.0 {
        0.55
    } else if view >= 78.0 {
        0.4
    } else if view >= 72.0 {
        0.25
    } else {
        0.05
    };
    let years = money::usual_years(p.player.position, view, p.player.age) as f64 + 1.5 * (g.security - 0.5);
    let slots = depth_slots(p.player.position);
    Ideal {
        apy: apy.max(money::minimum(year, credited)),
        gtd: clamp(base + 0.2 * (g.security - 0.5), 0.0, 0.8),
        years: clamp(years.round(), 1.0, 5.0) as u32,
        start: g.role > 0.45 && view >= 70.0 && slots.starters > 0,
        opened: d,
        best: None,
        market: None,
    }
}

/// A city's pull (topic 5 question 2, Cain: New York and Miami have a leg
/// up): warm weather, nightlife, a big market. 0-1.
pub(crate) fn city_pull(w: &World, t: usize, year: i32) -> f64 {
    let Some(e) = super::super::franchise::era_in(w, t, year) else { return 0.5 };
    let warm = matches!(e.state, "FL" | "CA" | "AZ" | "NV" | "TX" | "LA" | "GA" | "HI") as u8 as f64;
    let night = match e.city {
        "New York" | "East Rutherford" | "Miami" | "Miami Gardens" | "Las Vegas" | "Los Angeles" | "Inglewood" => 1.0,
        "Chicago" | "New Orleans" | "Atlanta" | "Dallas" | "Arlington" | "Houston" | "Philadelphia" | "Boston"
        | "Foxborough" | "San Francisco" | "Santa Clara" | "Washington" | "Landover" => 0.6,
        _ => 0.2,
    };
    clamp(0.25 + 0.35 * warm + 0.4 * night, 0.0, 1.0)
}

/// Top state income tax rates where each team plays (2025, rounded):
/// none in Florida, Texas, Tennessee, Nevada and Washington.
pub(crate) fn state_tax(w: &World, t: usize, year: i32) -> f64 {
    let Some(e) = super::super::franchise::era_in(w, t, year) else { return 0.05 };
    match e.state {
        "FL" | "TX" | "TN" | "NV" | "WA" => 0.0,
        "CA" => 0.133,
        "NY" => 0.109,
        "NJ" => 0.1075,
        "MN" => 0.0985,
        "OR" => 0.099,
        "MD" => 0.0575,
        "MA" => 0.09,
        "WI" => 0.0765,
        "OH" => 0.035,
        "PA" => 0.0307,
        "IN" => 0.0305,
        "MI" => 0.0425,
        "IL" => 0.0495,
        "AZ" => 0.025,
        "CO" => 0.044,
        "GA" => 0.0539,
        "NC" => 0.0425,
        "LA" => 0.03,
        "MO" => 0.047,
        _ => 0.05,
    }
}

// --- His lowest number (negotiation overhaul, items 1 and 2) -----------------------------

/// The parts of a player's own discount for a club (`docs/design/
/// negotiation-arguments.md`, item 1): what he would give up below his
/// market to play there. Each part at full is its size; the sum is scaled
/// by how little money matters to him and whether he has made his money,
/// and kept to `FLOOR_MAX`. Proposed, not confirmed.
pub const FLOOR_BOND: f64 = 0.06;
pub const FLOOR_TRUST: f64 = 0.03;
pub const FLOOR_WIN: f64 = 0.04;
pub const FLOOR_HOME: f64 = 0.03;
/// Having made his money (career earnings against a tenth of the year's
/// cap) raises the discount up to this much more.
pub const FLOOR_MADE: f64 = 0.6;
pub const FLOOR_MAX: f64 = 0.25;

/// A player's discount for one club, part by part (engine numbers, never
/// shown).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Discount {
    pub bond: f64,
    pub trust: f64,
    pub win: f64,
    pub home: f64,
    /// 1.6 - 1.2 x his money goal: 0.4 for a man who lives for money.
    pub money: f64,
    /// 0-1: how far he has made his money.
    pub made: f64,
    /// The discount, 0 to `FLOOR_MAX`.
    pub total: f64,
}

/// One trust (item 2): his trust in the club (trade rumors, promises the
/// front office broke), and for your own club his trust in you as your
/// talks and kept promises move it, the two averaged. An AI club's player
/// has only his trust in the club: the world keeps no pro's trust in an AI
/// head coach.
pub fn one_trust(w: &World, i: usize, t: usize) -> f64 {
    let club = w.people[i].pro.as_ref().map_or(1.0, |c| c.trust);
    if crate::world::folk::Team::seat(w) == Some(crate::world::folk::Team::Nfl(t)) && w.career.is_some() {
        let you = crate::world::folk::persona::makeup::trust(
            w,
            crate::world::folk::persona::Them::Player(w.people[i].player.id),
        );
        0.5 * (club + you)
    } else {
        club
    }
}

/// His closeness to the club's head coach (coach and player bonds,
/// `folk::bonds::close`): yours when it is your club, the AI head coach's
/// otherwise. 0 with no head coach or no bond.
fn bond_close(w: &World, i: usize, t: usize) -> f64 {
    let coach = w.nfl.get(t).and_then(|c| c.head_coach);
    crate::world::folk::bonds::close(w, w.people[i].player.id, coach) as f64
}

/// How much the club wins, as a player who wants to win reads it: last
/// season's win share, 0 at .500 or worse, 1 at .800 (the agent's read,
/// `front_office::nfl::want_fit`). 0 before a season is on the books.
fn contending(w: &World, t: usize) -> f64 {
    w.nfl_seasons
        .iter()
        .rev()
        .take(64)
        .find(|s| s.team == t && s.year <= w.year && s.wins + s.losses > 0)
        .map_or(0.0, |s| clamp((s.wins as f64 / (s.wins + s.losses) as f64 - 0.5) / 0.3, 0.0, 1.0))
}

/// His discount for club `t` (item 1). His own club (`own`) gets every
/// part; a new club only its winning and his home state, the ring chaser's
/// and the hometown man's.
pub fn discount(w: &World, i: usize, t: usize, own: bool) -> Discount {
    let g = goals(w, i);
    let p = &w.people[i];
    let year = w.year;
    let bond = if own { FLOOR_BOND * bond_close(w, i, t) } else { 0.0 };
    let trust = if own { FLOOR_TRUST * clamp((one_trust(w, i, t) - 0.5) / 0.5, 0.0, 1.0) } else { 0.0 };
    let win = FLOOR_WIN * contending(w, t) * clamp((g.winning - 0.5) / 0.5, 0.0, 1.0);
    let at_home = super::super::franchise::era_in(w, t, year)
        .and_then(|e| super::super::geo::state_index(e.state))
        .is_some_and(|s| s == p.home_state);
    let home = if at_home { FLOOR_HOME * g.home } else { 0.0 };
    let money = 1.6 - 1.2 * g.money;
    let made = p.pro.as_ref().map_or(0.0, |c| clamp(c.earnings / (money::price_cap(year) * 0.1), 0.0, 1.0));
    let total = ((bond + trust + win + home) * money * (1.0 + FLOOR_MADE * made)).clamp(0.0, FLOOR_MAX);
    Discount { bond, trust, win, home, money, made, total }
}

/// The share of his ideal the contract score already counts as his money
/// in full (`raw_score`'s money part: an offer at 95% of his ideal after
/// tax meets it): his ideal is his ask, with that room in it.
pub const MARKET_SLACK: f64 = 0.95;

/// His market, a year: what the market would really pay him. His ideal
/// less its room (`MARKET_SLACK`) and what his own money goal adds
/// (`ideal`'s money factor); once he is on the market, never above the
/// best offer it has put on the table (`Ideal::best`). Never under the
/// minimum. Before, his ideal without the money goal alone: a man who
/// barely cared about money sat a few percent over the best offer his
/// price came down to (`decay` stops 2% above it) and could never take it.
pub fn market_apy(w: &World, i: usize, ideal: &Ideal) -> f64 {
    let g = goals(w, i);
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    if let Some(m) = ideal.market {
        return m.max(money::minimum(w.year, credited));
    }
    let read = ideal.apy * MARKET_SLACK / (1.0 + 0.2 * (g.money - 0.5));
    read.min(ideal.best.unwrap_or(f64::INFINITY)).max(money::minimum(w.year, credited))
}

/// Before the market, the sure thing (NG4's re-sign fix, a proxy call for
/// Cain on 2026-11-18): at his own club he takes up to this much under
/// what his agent reads the other clubs would pay, for a deal now over
/// the market's risks (an injury, a dry market, a move). Proposed, not
/// confirmed.
pub const SURE_THING: f64 = 0.05;

/// The most any club but `t` would pay him, for talks with `t`.
fn others_pay(w: &World, i: usize, t: usize, ideal: &Ideal, cap_year: i32) -> Option<f64> {
    let others = (0..w.nfl.len()).filter(|&o| o != t && super::super::franchise::active_in(w, o, w.year));
    calls(w, i, ideal, others, cap_year)
}

/// His agent's read of the market before it opens, for talks with club `t`
/// (his own): the best offer any other club would make him today
/// (`make_offer` at a month in, so the climb is done), less the sure thing;
/// the minimum when no other club would bid. Put in `Ideal::best`, so his
/// market at his own club is never above what the others would really
/// pay. Before, his market read his ideal alone, and a club that valued
/// him under it could never re-sign him, however little the rest of the
/// league offered. The other clubs' own prices are read (`calls`): an offer
/// is never more than his ask and a club far under it makes none, so his
/// agent heard nothing from clubs that would gladly pay less.
pub(crate) fn agent_read(w: &World, i: usize, t: usize, ideal: &Ideal, cap_year: i32) -> f64 {
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    others_pay(w, i, t, ideal, cap_year).map_or(money::minimum(w.year, credited), |b| b * (1.0 - SURE_THING))
}

/// His lowest number for club `t`, a year: his market less his discount
/// there (item 1), never under the minimum.
pub fn lowest(w: &World, i: usize, t: usize, ideal: &Ideal, own: bool) -> f64 {
    lowest_with(w, i, t, ideal, own, 0.0)
}

/// [`lowest`], with a part `extra` added to his discount inside its cap
/// (your "I'll sign you help", negotiation item 4).
pub fn lowest_with(w: &World, i: usize, t: usize, ideal: &Ideal, own: bool, extra: f64) -> f64 {
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    let d = (discount(w, i, t, own).total + extra).clamp(0.0, FLOOR_MAX);
    // Your Negotiation: he signs with you for less (`ten::said_pro`).
    (market_apy(w, i, ideal) * (1.0 - d) / super::super::ten::said_pro(w, t)).max(money::minimum(w.year, credited))
}

/// How close an offer comes to his ideal, 0 to about 1.1: each part met
/// against what he wants, weighted by his own goals. "Balanced" (Cain): no
/// single term covers the rest, so an offer short on the money or the
/// guarantees he cares about can't pass 85%, whatever the role or the city.
pub(crate) fn score(w: &World, i: usize, o: &Offer, ideal: &Ideal, own: Option<usize>) -> f64 {
    let (s, gtd_short) = raw_score(w, i, o, ideal, own);
    // His lowest number (item 1): under it, money he cares about at all
    // isn't met, whatever the rest. Before, a flat 0.82 of his ideal after
    // tax for anyone whose money goal passed 0.3, and no floor at all
    // under it (a cliff).
    let short = o.apy < lowest_with(w, i, o.team, ideal, own == Some(o.team), o.help as f64);
    if short || gtd_short { s.min(0.84) } else { s }
}

/// The offer's score before the money and guarantee floors, and whether
/// the guarantee is short of what a man who wants security takes.
pub(crate) fn raw_score(w: &World, i: usize, o: &Offer, ideal: &Ideal, own: Option<usize>) -> (f64, bool) {
    let year = w.year;
    let g = goals(w, i);
    let p = &w.people[i];
    let take = o.apy * super::super::ten::said_pro(w, o.team) * (1.0 - state_tax(w, o.team, year))
        / (ideal.apy * 0.95).max(1.0);
    let money_q = take.min(1.2);
    let gtd_q = if ideal.gtd < 0.05 { 1.0 } else { (o.gtd / ideal.gtd).min(1.2) };
    let years_q = 1.0 - 0.12 * (o.years as f64 - ideal.years as f64).abs();
    let strength = w.nfl[o.team].strength();
    let win_q = clamp(0.75 + (strength - 80.0) / 12.0, 0.4, 1.15);
    let role_q = if !ideal.start || o.start { 1.0 } else { 0.6 };
    let city_q = 0.85 + 0.3 * city_pull(w, o.team, year);
    let home_q = if super::super::franchise::era_in(w, o.team, year)
        .and_then(|e| super::super::geo::state_index(e.state))
        .is_some_and(|s| s == p.home_state)
    {
        1.1
    } else {
        1.0
    };
    let mine = own == Some(o.team);
    let loyal_q = if mine { 0.9 + 0.25 * one_trust(w, i, o.team) } else { 1.0 };
    // Section 6 topic 2: a grudge against the team, or a coach he played for.
    let ties_q = super::super::people::ties_q(w, i, o.team);
    let parts = [
        (g.money * 1.6, money_q),
        (g.security, gtd_q),
        (0.4, years_q),
        (g.winning * 0.7, win_q),
        (g.role * 0.7, role_q),
        (g.city * 0.4, city_q),
        (g.home * 0.4, home_q),
        (g.loyalty * 0.6, loyal_q),
        (0.4, ties_q),
        // The NFLPA report card (P1): players read how a club treats them.
        (0.35, crate::world::finance::nfl::card_pull(w, o.team)),
    ];
    let wsum: f64 = parts.iter().map(|x| x.0).sum();
    let mut s = parts.iter().map(|x| x.0 * x.1).sum::<f64>() / wsum.max(1e-6);
    // An agent's first word (C19): the club he called first starts a step
    // ahead (proposed, not confirmed: 2%); the money and fit still decide.
    if !w.folk.backchannel.first.is_empty() && super::super::folk::backchannel::first_word(w, i, o.team) {
        s *= 1.02;
    }
    // The Headhunter's First Call.
    s *= 1.0 + super::super::ten::headhunter::offer_lean(w, i, o.team);
    (s, gtd_q < 0.75 && g.security > 0.5)
}

/// A club this short at a spot (`career::need`) goes straight to its number
/// for a free agent there (`make_offer`), and a GM reads himself as needing
/// one badly (the leverage read, lane LV6).
pub(crate) const EAGER_NEED: f64 = 2.5;

/// A team's offer to a player: up to its walk-away price, opening below his
/// ideal and climbing as the market runs; a desperate or contending team
/// goes straight to its number. Guarantees as he asks, up to what the
/// owner will put in escrow (3.13). None when the team is too far away or
/// has no room.
pub(crate) fn make_offer(
    w: &World,
    t: usize,
    i: usize,
    ideal: &Ideal,
    days: i32,
    committed: f64,
    cap_year: i32,
) -> Option<Offer> {
    offer_with(w, t, i, ideal, days, committed, cap_year, false)
}

/// [`make_offer`], or the offer the club would make with the room for it
/// (`any_room`).
#[allow(clippy::too_many_arguments)]
fn offer_with(
    w: &World,
    t: usize,
    i: usize,
    ideal: &Ideal,
    days: i32,
    committed: f64,
    cap_year: i32,
    any_room: bool,
) -> Option<Offer> {
    let year = w.year;
    let (view, walk, years) = bid(w, t, i, ideal, cap_year);
    if walk < ideal.apy * 0.72 {
        return None;
    }
    let pos = w.people[i].player.position;
    let o = &w.clubs[t].office;
    let need = crate::career::need(&w.nfl[t], pos);
    let eager = need >= EAGER_NEED || o.mode == Mode::Contend && need >= 1.0;
    let climb = clamp(0.88 + 0.015 * days as f64, 0.88, 1.03);
    let apy = if eager { walk.min(ideal.apy * 1.03) } else { walk.min(ideal.apy * climb) };
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    let apy = apy.max(money::minimum(year, credited));
    let slots = depth_slots(pos);
    let better = ahead(w, t, i, view);
    // A club with its camp's bodies at his spot (the roster's men there and
    // a third more, as on the street) offers only a man who would start.
    let bodies = w.clubs[t].depth.get(pos.index()).map_or(0, |d| d.iter().filter(|&&j| j != i).count())
        + coming(w, t, i).count();
    if bodies >= slots.roster + slots.roster / 3 && better >= slots.starters {
        return None;
    }
    let gtd = ideal.gtd.min(0.25 + 0.5 * o.owner.cash_will);
    // A starting job is promised only where one is free: a club that has
    // promised its starting quarterback's job to one man doesn't promise it
    // to the next one on the market.
    let start = ideal.start && better < slots.starters && promised_starts(w, t, i) < slots.starters;
    // What he has agreed with this club already is his own money, back on the
    // table (`agreed` is in `space`).
    let committed = committed - word_with(w, t, i, cap_year);
    // His own club's extension counts from the day it is signed, so this
    // year's books must carry it beside next year's (`extension_deal`).
    let own =
        cap_year > year && w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).is_some_and(|k| k.team == t);
    let mut offer = Offer { team: t, apy, years, gtd, start, help: 0.0, front: false, low: false };
    if own {
        let o = Offer { front: true, ..offer };
        offer.front =
            year <= EXTENSION_FRONT_TO && up_front(w, t, apy, years, extension_adds(w, i, &o, year) - apy, year);
    } else {
        offer.front = up_front(w, t, apy, years, committed, cap_year);
    }
    // Year one's cap hit, as the deal would be written (`first_hit`), has to
    // fit in the year the new money starts (next year for an extension). The
    // room a club keeps for the season (`space`) gives way to a starting job
    // with nobody in it: a club with no kicker in April signs one inside the
    // cap itself (`cap_room`).
    let habit = o.gm.restructures;
    // Until the draft its class's money stays apart. From the first day of
    // talks a man who would start is worth a restructure and the part of that
    // reserve kept for injuries (`late`).
    let fits = |bill: f64| {
        // His own club weighs next year's books as it will run them.
        let plan = if own { habit * spring_savings(w, t, i, cap_year) } else { 0.0 };
        if bodies < slots.starters {
            super::free_room(w, t, cap_year) + plan >= bill
        } else {
            let room = space(w, t, cap_year) + plan;
            room >= bill && room - super::late::class_money(w, t, cap_year) >= bill
        }
    };
    // Next year is the first of the new money, and its salary is the first a
    // club turns into bonus. A club short of room writes that into the deal
    // as an option bonus (`low`, `money::OPTION_FROM`); the others restructure
    // it the next spring (`nfl_deal_shape.json`: 0.78 of the yearly price as
    // written, 0.66 in the end), and count on it as far as the GM has the
    // habit.
    let counts = |o: &Offer| {
        if !own {
            return first_hit(w, i, o, cap_year);
        }
        extension_deal(w, i, o).map_or(0.0, |k| {
            let hit = k.cap_hit(cap_year);
            hit - planned(k, cap_year, habit)
        })
    };
    // What an extension adds this year: the club has that room, or finds it
    // for a man who starts.
    let carries_now = |o: &Offer| {
        if !own {
            return true;
        }
        let adds = extension_adds(w, i, o, year);
        adds <= 0.0
            || space(w, t, year) - super::late::class_money(w, t, year) >= adds
            || (better < slots.starters
                && super::late::stretches(w, t, year)
                && super::late::reach(w, t, extension_adds(w, i, o, cap_year)) >= adds)
    };
    let pushed = |hit: f64| pushed_off(w, t, i, hit, cap_year);
    let hit = counts(&offer);
    let mut bill = committed + hit - pushed(hit);
    // Most of a long deal lands in its later years, so a club looks at next
    // year's books too before it writes one (`next_year_left`).
    let later = |o: &Offer, habit: f64| {
        let next = next_hit(w, i, o, cap_year);
        // A deal for this season alone takes nothing of next year's.
        (next <= 0.0 && !w.open_development())
            || next <= next_year_left(w, t, i, habit, cap_year) + place_kept(w, t, i, habit, cap_year)
    };
    let mut ahead_fits = later(&offer, habit) && carries_now(&offer);
    if !(fits(bill) && ahead_fits)
        && years >= 2
        && better < slots.starters
        && money::capped(cap_year)
        && hole_without(w, t, i, view).is_some()
    {
        let lean = Offer { low: true, front: false, ..offer };
        let k = extension_deal(w, i, &lean)
            .filter(|_| own)
            .unwrap_or_else(|| money::build(t, money::Kind::Veteran, cap_year, &terms_for(w, i, &lean, cap_year)));
        if k.years.iter().all(|y| k.cap_hit(y.year) <= money::price_cap(y.year) * money::CAP_HIT_MAX) {
            // A man it can't replace is worth filling next year's books for.
            ahead_fits = later(&lean, 1.0) && carries_now(&lean);
            offer = lean;
            let hit = if own { counts(&lean) } else { k.cap_hit(cap_year) };
            bill = committed + hit - pushed(hit);
        }
    }
    let fits = fits(bill);
    if !any_room
        && !(fits && ahead_fits)
        && !(ahead_fits
            && better < slots.starters
            && super::late::stretches(w, t, cap_year)
            && super::late::reach(w, t, next_hit(w, i, &offer, cap_year)) >= bill)
    {
        return None;
    }
    Some(offer)
}

/// What a GM with the habit of restructuring counts on saving in league year
/// `y` when he writes deal `k`: that year's salary above about the minimum as
/// a bonus over the years left, as far as the habit goes.
fn planned(mut k: money::Contract, y: i32, habit: f64) -> f64 {
    if k.option_bonus == Some(y) {
        return 0.0;
    }
    money::restructure(&mut k, y, money::minimum(y, 7), 0) * habit.clamp(0.0, 1.0)
}

/// What club `t` would save in league year `y` by turning the salaries of its
/// long deals into bonuses that spring, man `i` apart: the veterans it has
/// under contract past that year at more than a small price. Every club does
/// it each spring (`clear_room`), so when it weighs an extension it reads next
/// year's books with that done as far as its GM has the habit, not as if every
/// deal stayed as written.
fn spring_savings(w: &World, t: usize, i: usize, y: i32) -> f64 {
    w.clubs[t]
        .roster
        .iter()
        .filter(|&&j| j != i)
        .filter_map(|&j| w.people[j].pro.as_ref()?.contract.as_ref())
        .filter(|k| k.team == t && k.kind != money::Kind::Rookie && k.last_year() > y && k.big())
        .map(|k| planned(k.clone(), y, 1.0))
        .sum::<f64>()
}

/// The last year a club with room to spare paid an extension up front. Real
/// men off their rookie deals counted over 0.8 of their yearly price in the
/// year they signed on 14% to 18% of extensions of 2011 to 2017, on 1 of 57
/// from 2018 to 2020 and on none of 141 since (`nfl_deal_shape.json`).
const EXTENSION_FRONT_TO: i32 = 2017;

/// The most any of `clubs` would pay man `i` a year today: each with a use for
/// him and the room offers him his number (`ideal.apy`), or its own where that
/// is lower. None when nobody would sign him. The clubs he hears from in the
/// tampering window and at the combine: his agent knows what they think of him
/// before he names a number. Before, this asked each club at its ceiling, a
/// price no offer ever reaches (`make_offer` stops at his number), so his side
/// was told of money about 1.8 times what the men who reach the market sign
/// for.
fn calls(w: &World, i: usize, ideal: &Ideal, clubs: impl Iterator<Item = usize>, cap_year: i32) -> Option<f64> {
    let least = money::minimum(w.year, w.people[i].pro.as_ref().map_or(0, |c| c.credited));
    clubs
        .filter_map(|t| {
            let (_, walk, _) = bid(w, t, i, ideal, cap_year);
            let asked = Ideal { apy: walk.min(ideal.apy).max(least), ..*ideal };
            make_offer(w, t, i, &asked, CLIMBED, 0.0, cap_year).map(|o| o.apy)
        })
        .max_by(f64::same_cmp)
}

/// Days in, by which a club's offers have climbed to its number (`make_offer`).
const CLIMBED: i32 = 30;

/// How far over the best price he has heard the greediest man asks: a hope,
/// by his greed. Proposed, not confirmed.
const HOPE: f64 = 0.1;

/// How much a man nobody has made an offer comes down each market day, toward
/// what the clubs would pay (`calls`) and never under it. At 3% a day 65 of
/// 100 starters on the market have a deal by the draft, at 10% 71 (real 78).
/// Proposed, not confirmed.
const COMES_DOWN: f64 = 0.1;

/// What he asks when his agent has heard the clubs: his own price, or the
/// best of theirs and a hope (`HOPE`) where that is less. Before, he asked
/// what a table said of his grade, whoever wanted him, and came down 1% a
/// market day from there: of 100 starters on the market 25 to 30 had a deal
/// by the draft, real 78 (`docs/trials/old-backups.md`).
fn heard(w: &World, i: usize, ideal: &mut Ideal, top: Option<f64>) {
    if let Some(top) = top {
        ideal.apy = ideal.apy.min(top * (1.0 + HOPE * goals(w, i).greed));
    }
}

/// Whether club `t` pays a new deal up front, as a team with room to spare
/// does (real: the Browns, 49ers and Colts of the late 2010s): the bonus
/// becomes a guaranteed first-year salary and the pay falls year by year, so
/// the room is used now and the later years stay clean (proposed, not
/// confirmed: when more than 10% of the cap would still be free after the
/// deal and what it has `committed`).
fn up_front(w: &World, t: usize, apy: f64, years: u32, committed: f64, start: i32) -> bool {
    let big = apy > money::minimum(w.year, 4) * 3.0;
    big && years >= 2 && money::capped(start) && space(w, t, start) - committed - apy > money::price_cap(start) * 0.10
}

/// What the deals club `t` has agreed to and not signed yet (`Pending`) will
/// add to its books in a league year, on the same rule of 51 as the rest
/// (`pro::payroll_after`). A club's word is money spent: `pro::space` takes
/// it off, so a trade, a tag or the next offer can't spend it again. Before,
/// only the market's own day counted it, at a year's average price and not
/// the first-year hit, and everything else a club did in the week between
/// the handshake and the signature didn't see it at all.
pub(crate) fn agreed(w: &World, t: usize, year: i32) -> f64 {
    let mut hits: Vec<f64> =
        w.market.pending.iter().filter(|p| p.offer.team == t).map(|p| agreed_hit(w, p, year)).collect();
    // The trades it has shaken hands on, both ways.
    let (gone, inn, kept) = super::handshake::books(w, t, year).unwrap_or_default();
    if hits.is_empty() && inn.is_empty() && gone.is_empty() {
        return 0.0;
    }
    hits.extend(inn);
    super::payroll_after(w, t, year, &gone, &hits) + kept - payroll(w, t, year)
}

/// An agreed deal's cap hit in a league year, written as the club will
/// write it.
fn agreed_hit(w: &World, p: &Pending, year: i32) -> f64 {
    money::build(p.offer.team, money::Kind::Veteran, w.year, &terms_for(w, p.person, &p.offer, w.year)).cap_hit(year)
}

/// The part of what club `t` has agreed to that is with man `i` himself.
pub(crate) fn word_with(w: &World, t: usize, i: usize, year: i32) -> f64 {
    w.market.pending.iter().find(|p| p.person == i && p.offer.team == t).map_or(0.0, |p| agreed_hit(w, p, year))
}

/// What an offer would count against the cap in its first league year,
/// `start`, written as the club would write it (`terms_for`): all of a
/// one-year deal, less of a long one whose bonus is spread over it.
pub(crate) fn first_hit(w: &World, i: usize, o: &Offer, start: i32) -> f64 {
    money::build(o.team, money::Kind::Veteran, start, &terms_for(w, i, o, start)).cap_hit(start)
}

/// What an offer would count in its second league year, 0 for a one-year
/// deal or an extension, whose first year is already next year's.
fn next_hit(w: &World, i: usize, o: &Offer, start: i32) -> f64 {
    if start != w.year {
        return 0.0;
    }
    money::build(o.team, money::Kind::Veteran, start, &terms_for(w, i, o, start)).cap_hit(start + 1)
}

/// What club `t` can still put on next year's books with a deal signed in
/// league year `start`: up to what its GM lets them hold
/// (`next_books_limit`), less the men under contract then and those it has
/// agreed with, man `i` himself apart. Real clubs plan their cap two or three
/// years out; one that read only this year's would sign twice what it can pay
/// next year and spend the next spring cutting it.
fn next_year_left(w: &World, t: usize, i: usize, habit: f64, start: i32) -> f64 {
    let next = w.year + 1;
    if start != w.year || !money::capped(next) {
        return f64::INFINITY;
    }
    next_books_limit(w, t, habit) - payroll(w, t, next) - agreed(w, t, next) + word_with(w, t, i, next)
}

/// The part of a new deal's first-year hit that costs club `t` nothing: only
/// its 51 biggest hits count until the first game (`pro::payroll_after`), so
/// a man who comes in among them pushes the 51st off the count. Before, each
/// offer was read a minimum deal too dear, a third of a lower starter's
/// price. A man the club has agreed with already is in its books both ways.
pub(crate) fn pushed_off(w: &World, t: usize, i: usize, hit: f64, year: i32) -> f64 {
    if w.open_development() || w.market.pending.iter().any(|p| p.person == i && p.offer.team == t) {
        return 0.0;
    }
    let mut hits: Vec<f64> =
        w.market.pending.iter().filter(|p| p.offer.team == t).map(|p| agreed_hit(w, p, year)).collect();
    let (gone, inn, _) = super::handshake::books(w, t, year).unwrap_or_default();
    hits.extend(inn);
    let before = super::payroll_after(w, t, year, &gone, &hits);
    hits.push(hit);
    hit - (super::payroll_after(w, t, year, &gone, &hits) - before)
}

/// The minimum deals next year's books already hold (`next_books_limit`) for
/// the places man `i` and the men club `t` has agreed with take: a man under
/// contract next year fills one of the open places, so its minimum isn't
/// needed beside his own hit.
fn place_kept(w: &World, t: usize, i: usize, habit: f64, start: i32) -> f64 {
    let next = w.year + 1;
    if w.open_development() || start != w.year || !money::capped(next) {
        return 0.0;
    }
    let coming = w.market.pending.iter().filter(|p| p.offer.team == t && p.person != i && p.offer.years >= 2).count();
    let open = super::open_places(w, t, next).min(coming + 1);
    open as f64 * money::minimum(next, 0) * (1.0 - habit.clamp(0.0, 1.0))
}

/// The places a club keeps open for its draft class and its undrafted
/// signings while it signs veterans before the draft: a pick a round and
/// the undrafted men a club signs on average (`PIPELINE.udfa_ratio` a pick).
/// Real clubs carry about 70 into the draft and fill the 90 with about 8
/// picks and 15 undrafted men (proposed, not confirmed: the world's own
/// averages).
pub(crate) fn draft_room(w: &World, d: Date) -> usize {
    let y = &w.dates;
    if d < y.league_year.date || d > y.draft[2].date {
        return 0;
    }
    let rounds = super::super::franchise::draft_rounds(w.year) as f64;
    (rounds * (1.0 + crate::career::PIPELINE.udfa_ratio)).round() as usize
}

/// The men club `t` has at man `i`'s position that it grades above `view`:
/// those on its depth chart and those who have agreed to come and are
/// weighing it or waiting for the league year (`MarketState::pending`), so
/// a club sees whom it has just won, as a real front office does.
fn ahead(w: &World, t: usize, i: usize, view: f64) -> usize {
    let pos = w.people[i].player.position;
    let leaving = |j: usize| super::handshake::spoken(w, w.people[j].player.id);
    let here = w.clubs[t]
        .depth
        .get(pos.index())
        .map_or(0, |d| d.iter().filter(|&&j| j != i && !leaving(j) && grade(w, t, j) > view).count());
    here + coming(w, t, i).filter(|&j| grade(w, t, j) > view).count()
}

/// The men at man `i`'s position who are on their way to club `t`
/// (`coming_to`), himself left out.
fn coming(w: &World, t: usize, i: usize) -> impl Iterator<Item = usize> + '_ {
    coming_to(w, t, w.people[i].player.position).filter(move |&j| j != i)
}

/// The men at a position who have agreed to come to club `t` and haven't
/// signed yet, and those coming in a trade that waits for the league year.
pub(crate) fn coming_to(w: &World, t: usize, pos: Position) -> impl Iterator<Item = usize> + '_ {
    w.market
        .pending
        .iter()
        .filter(move |p| p.offer.team == t && w.people[p.person].player.position == pos)
        .map(|p| p.person)
        .chain(super::handshake::coming(w, t, pos))
}

/// The starting jobs at man `i`'s position club `t` has promised this league
/// year: men on its books with the promise and men coming on one.
fn promised_starts(w: &World, t: usize, i: usize) -> usize {
    let year = w.year;
    let pos = w.people[i].player.position;
    let held = w.clubs[t]
        .roster
        .iter()
        .filter(|&&j| {
            j != i
                && w.people[j].player.position == pos
                && w.people[j].pro.as_ref().is_some_and(|c| c.promise == Some((t, year)))
        })
        .count();
    held + w
        .market
        .pending
        .iter()
        .filter(|p| p.offer.team == t && p.offer.start && p.person != i && w.people[p.person].player.position == pos)
        .count()
}

/// A deal's terms (topic 4's term board, laid out the way real deals are):
/// most of the guarantee as a signing bonus, the rest as guaranteed base,
/// injury guarantees vesting a year out, roster and workout bonuses (A1,
/// A3), per-game bonuses for older players (A7), incentives on a prove-it
/// deal (A8), void years for a GM who uses them (from 2016), a no-trade
/// clause for an elite quarterback now and then.
pub(crate) fn terms_for(w: &World, i: usize, o: &Offer, start: i32) -> money::Terms {
    lay_out(w, i, o, start, None)
}

/// [`terms_for`], and for an extension the league year it is signed in and
/// what his old deal pays him that year (`Terms::spread_extension`).
fn lay_out(w: &World, i: usize, o: &Offer, start: i32, extends: Option<(i32, f64)>) -> money::Terms {
    // A deal you negotiated keeps the terms you agreed (lane 10).
    if let Some(t) = fo::nfl::seat_terms(w, i, o, start, extends.map(|x| x.0)) {
        return t;
    }
    let year = w.year;
    let p = &w.people[i];
    let gm = &w.clubs[o.team].office.gm;
    let mut t = money::Terms::flat(o.years, o.apy);
    let big = o.apy > money::minimum(year, 4) * 3.0;
    // Year one as real clubs write it: about a year's pay in cash, most of it
    // a signing bonus the cap spreads over the deal, and a salary near the
    // minimum (`Terms::spread_first_year`). Before, a deal was laid out almost
    // flat, so it counted its whole yearly average in year one, twice what a
    // real one does: the clubs' room ran out in the first week of March and
    // good starters waited for the summer.
    // A one-year deal has nothing to spread but the void years a GM adds.
    t.bonus_share = if big && o.years == 1 && !o.front { (o.gtd * 0.55).min(0.35) } else { 0.0 };
    t.base_guarantee = if big { o.gtd - t.bonus_share } else { 0.0 };
    t.injury_guarantee = if big && o.years >= 3 { 0.08 } else { 0.0 };
    t.ramp = if o.years >= 3 { 0.06 } else { 0.0 };
    t.roster_share = if o.years >= 3 && year >= 1994 { 0.05 } else { 0.0 };
    t.workout_share = if year >= 1994 { 0.01 } else { 0.0 };
    t.per_game_share = if p.player.age >= 30 && year >= 2006 { 0.04 } else { 0.0 };
    t.incentives = if o.years == 1 && big { o.apy * 0.1 } else { 0.0 };
    t.void_years = if year >= 2016 && big && gm.early_extensions > 0.6 { 2 } else { 0 };
    t.no_trade =
        p.player.position == Position::QB && consensus(w, i) >= 88.0 && key_uniform(0x0D7A, p.player.id as u64) < 0.3;
    if o.front {
        t.ramp = -0.10;
        t.void_years = 0;
    }
    if let Some((signed, now)) = extends {
        if big {
            t.option_bonus = o.low && o.years >= 2 && signed >= money::OPTION_FROM;
            t.spread_extension(signed, now, o.gtd, o.low);
        }
        if o.front {
            t.ramp = -0.10;
            t.up_front = true;
        }
        if o.low && signed >= 2016 {
            t.void_years = t.void_years.max(4u32.saturating_sub(o.years));
        }
        return t;
    }
    if big && !o.front {
        t.spread_first_year(start, o.gtd, o.low);
    }
    if o.low && year >= 2016 {
        t.void_years = t.void_years.max(5u32.saturating_sub(o.years));
    }
    // No deal pays more in its first year than real top deals have
    // (`money::FIRST_YEAR_MAX`); the rest of the bonus becomes guaranteed
    // base in the later years (trial 9 bug 11).
    t.limit_first_year(money::price_cap(start) * money::FIRST_YEAR_MAX);
    t
}

/// Signs a negotiated deal.
pub(crate) fn sign_offer(w: &mut World, i: usize, o: &Offer, d: Date, kind: money::Kind, why: &str) {
    let year = w.year;
    super::super::ten::headhunter::signed(w, i, o.team);
    let terms = terms_for(w, i, o, year);
    let mut deal = money::build(o.team, kind, year, &terms);
    super::pay::in_season(w, &mut deal, d);
    let t = o.team;
    let name = w.nfl[t].name;
    let apy = deal.apy();
    let gtd = deal.guaranteed();
    if kind == money::Kind::Veteran {
        note_heat(w, i, apy);
    }
    let (former, accrued) = w.people[i].pro.as_ref().map_or((None, 0), |c| (c.former.filter(|_| c.expired), c.accrued));
    super::settle_ended(w, i);
    super::pay::replaced(w, i, d);
    let p = &mut w.people[i];
    let c = p.pro.as_mut().unwrap();
    let new = c.teams.last() != Some(&t);
    let was = c.team;
    c.team = Some(t);
    c.status = Status::Roster;
    c.contract = Some(deal);
    c.new_team |= new;
    c.paid = money::big_deal(apy, year);
    c.weeks_unsigned = 0;
    c.ideal = None;
    if o.start {
        c.promise = Some((t, year));
    }
    if new {
        c.teams.push(t);
    }
    if !matches!(kind, money::Kind::Franchise | money::Kind::Transition | money::Kind::Tender) {
        crate::world::people::pay_settled(p);
    }
    let age = p.row_age();
    let years = o.years;
    p.note(format!(
        "{} the {name} at {age} ({why}): {years} year{} at {} a year, {} guaranteed{}.",
        if was == Some(t) { "Re-signed with" } else { "Signed with" },
        if years == 1 { "" } else { "s" },
        crate::numbers::money(apy),
        crate::numbers::money(gtd),
        if o.start { ", a starting job promised" } else { "" }
    ));
    if was != Some(t) {
        w.clubs[t].roster.push(i);
        // The stories there about his position hear it (sanity check J3).
        crate::world::storylines::decided::joined(
            w,
            crate::world::folk::Team::Nfl(t),
            i,
            crate::world::storylines::decided::How::Signed,
        );
    }
    super::seat_signing(w, t);
    if let Some(f) = former
        && f != t
        && accrued >= money::ufa_seasons(year)
        && kind == money::Kind::Veteran
    {
        super::trades::note_cfa(w, i, f, t, apy, d);
    }
    // 3.12 a meddling owner adopts the big signing.
    let owner = &w.clubs[t].office.owner;
    if apy > money::price_cap(year) * 0.08 && owner.meddling > 0.6 && owner.pet.is_none() {
        w.clubs[t].office.owner.pet = Some(i);
    }
    if apy > money::price_cap(year) * 0.06 {
        let who = super::describe(w, i);
        let loud = if apy > money::price_cap(year) * 0.1 { Loudness::Big } else { Loudness::Medium };
        let text = format!(
            "{who} agrees to {}, {} ({} guaranteed).",
            count(years, "year"),
            crate::numbers::money(apy * years as f64),
            crate::numbers::money(gtd)
        );
        post(w, d, Some(t), Some(i), loud, Kind::Signing, text);
    }
    // Your staff's signing, for the morning report: not the deal you made
    // yourself in a talk (sanity check J10).
    if kind == money::Kind::Veteran && why != "talks with your front office" {
        let (duty, what) = if was == Some(t) {
            (Duty::Contracts, format!("Re-signed {}", w.people[i].name))
        } else {
            (Duty::FreeAgency, format!("Signed {}", w.people[i].name))
        };
        let what = format!(
            "{what}, {} {} year{}",
            w.people[i].player.position.name(),
            years,
            if years == 1 { "" } else { "s" }
        );
        let pos = w.people[i].player.position.name();
        let why = format!("{}, a {pos} your roster uses; {why}", fo::report::read_words(w, i));
        let door = if duty == Duty::Contracts {
            fo::report::Door::to("fo_expiring", "Take contracts back, or release him from Roster moves")
        } else {
            fo::report::Door::to("fo_market", "Take free agency back, or release him from Roster moves")
        };
        fo::report::club(w, t, duty, Some(i), what, why, door);
    }
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(w, i, "signed", why));
    }
}

// --- Free agency -------------------------------------------------------------------------------------------

/// Players on the open market priced above the street (the street pool's
/// minimum deals stay with `street_signings`). In the tampering window the
/// market is the unrestricted free agents whose deals run out at the new
/// league year.
pub(crate) fn on_market(w: &World, i: usize, tampering: bool) -> bool {
    let p = &w.people[i];
    if p.stage != Stage::Pro || consensus(w, i) < 66.0 {
        return false;
    }
    let Some(c) = p.pro.as_ref() else { return false };
    if tampering {
        c.status == Status::Roster
            && c.accrued >= money::ufa_seasons(w.year)
            && c.contract.as_ref().is_some_and(|k| k.last_year() < w.year)
    } else {
        c.status == Status::FreeAgent && !c.on_waivers
    }
}

/// One day of the market (topic 5): every team bids on the players on its
/// board it can afford; the player weighs each offer against his ideal. An
/// offer that meets it is signed on the dot; one at 85% or more is agreed
/// with a seven-day window in which a better offer can sway him; below
/// that he waits and reads the market, his ideal coming down toward what
/// is on the table. In the tampering window agreements wait for the new
/// league year (real verbal deals).
pub(crate) fn market_day(w: &mut World, d: Date) {
    let year = w.year;
    let y = w.dates.clone();
    let tampering = d < y.league_year.date;
    let opened = y.tampering_open.map_or(y.league_year.date, |m| m.date);
    let days = opened.days_to(d).max(0);
    // Agreements whose window has run out are signed (verbal ones wait for
    // the league year).
    super::late::settle_due(w, d);
    let mut pool: Vec<(usize, f64)> =
        (0..w.people.len()).filter(|&i| on_market(w, i, tampering)).map(|i| (i, consensus(w, i))).collect();
    pool.sort_by(|a, b| b.1.same_cmp(&a.1));
    let teams: Vec<usize> = (0..w.clubs.len()).filter(|&t| super::super::franchise::active_in(w, t, year)).collect();
    // Until its draft a club keeps places for its picks and its undrafted
    // class (`DRAFT_ROOM`): real clubs go into the draft with about 70 men.
    let limit = super::roster_limit(w, d).saturating_sub(draft_room(w, d));
    // In the summer a full club lets its last man at a spot go for a clearly
    // better one (`late::gives_way`).
    let cuts = super::late::full_clubs(w, limit);
    // The men each club has agreed with who haven't signed: each takes a
    // place on its roster as surely as his money takes room (`agreed`): a
    // club with room for 20 doesn't agree with 90.
    let mut coming_in = vec![0usize; w.clubs.len()];
    for p in &w.market.pending {
        coming_in[p.offer.team] += 1;
    }
    let least = |w: &World, i: usize| money::minimum(year, w.people[i].pro.as_ref().map_or(0, |c| c.credited));
    let places = |w: &World, i: usize, coming_in: &[usize]| -> std::vec::IntoIter<usize> {
        // Your own club speaks for itself when free agency is yours.
        let free = |&t: &usize| {
            !fo::yours(w, t, Duty::FreeAgency) && super::late::place_for(w, t, i, coming_in[t], limit, &cuts[t])
        };
        teams.iter().copied().filter(free).collect::<Vec<_>>().into_iter()
    };
    for (i, _) in pool {
        if w.people[i].pro.as_ref().unwrap().ideal.is_none() {
            let mut id = ideal(w, i, d);
            // His agent hears what the clubs would pay (`calls`).
            if id.apy > least(w, i) {
                let top = calls(w, i, &id, places(w, i, &coming_in), year);
                heard(w, i, &mut id, top);
            }
            w.people[i].pro.as_mut().unwrap().ideal = Some(id);
        }
        let ideal = w.people[i].pro.as_ref().unwrap().ideal.unwrap();
        let former = w.people[i].pro.as_ref().unwrap().teams.last().copied();
        let mut offers: Vec<(Offer, f64)> = Vec::new();
        for &t in &teams {
            if fo::yours(w, t, Duty::FreeAgency)
                || fo::nfl::talking(w, t, i)
                || super::camp_jobs::spring_full(w, t, w.people[i].player.position)
            {
                continue;
            }
            if let Some(o) = make_offer(w, t, i, &ideal, days, 0.0, year)
                && super::late::place_for(w, t, i, coming_in[t], limit, &cuts[t])
            {
                let s = score(w, i, &o, &ideal, former);
                offers.push((o, s + super::super::ten::headhunter::sways(w, i, t, s)));
            }
        }
        // Your offer, when free agency is yours (lane 10).
        if let Some((o, s)) = fo::nfl::seat_offer(w, i, &ideal, former) {
            offers.push((o, s + super::super::ten::headhunter::sways(w, i, o.team, s)));
        }
        let held = w.market.pending.iter().position(|p| p.person == i);
        let Some(&(best, s)) = offers.iter().max_by(|a, b| a.1.same_cmp(&b.1)) else {
            if held.is_none() {
                let top =
                    if ideal.apy > least(w, i) { calls(w, i, &ideal, places(w, i, &coming_in), year) } else { None };
                decay(w, i, d, None);
                if let Some(top) = top.filter(|&x| x < ideal.apy)
                    && let Some(x) = w.people[i].pro.as_mut().and_then(|c| c.ideal.as_mut())
                {
                    x.apy = x.apy.min((ideal.apy * (1.0 - COMES_DOWN)).max(top));
                }
            }
            continue;
        };
        if let Some(k) = held {
            // Inside his window: a clearly better offer sways him, and the
            // agent takes the one on the table to the other clubs, which
            // may top it by a clear step (realism audit item 4).
            let cur = w.market.pending[k];
            let (top, ts, topped) = bid_up(w, i, &ideal, former, &offers, (cur.offer, cur.score), SWAY_STEP);
            let (best, s) = if topped > 0 { (top, ts) } else { (best, s) };
            let wins = topped > 0 || best.team != cur.offer.team && s > cur.score + SWAY_STEP;
            w.market.year_mut(year).bids += topped;
            if w.logging() {
                let outcome = if wins && best.team != cur.offer.team {
                    "swayed"
                } else if wins {
                    "raised"
                } else {
                    "held"
                };
                let id = w.people[i].player.id;
                let why = Why::Market { id, ideal, offers: offers.clone(), best: best.team, score: s, outcome };
                w.log_why(why);
            }
            if wins {
                coming_in[cur.offer.team] -= 1;
                coming_in[best.team] += 1;
                w.market.pending[k].offer = best;
                w.market.pending[k].score = s;
                if best.team != cur.offer.team {
                    super::super::ten::headhunter::turned(w, i, best.team);
                    w.market.year_mut(year).swayed += 1;
                    let (from, to) = (w.nfl[cur.offer.team].name, w.nfl[best.team].name);
                    let p = &mut w.people[i];
                    p.note(format!("Swayed from the {from} to the {to} inside his week to decide."));
                }
            }
            continue;
        }
        // More than one club in: the agent runs the bidding (realism audit
        // item 4), each club topping the best offer until none will go on.
        let (best, s) = if offers.len() > 1 {
            let (top, ts, topped) = bid_up(w, i, &ideal, former, &offers, (best, s), BID_STEP);
            w.market.year_mut(year).bids += topped;
            (top, ts)
        } else {
            (best, s)
        };
        // The agent's move: with no real competition, a less honest agent
        // claims other interest (topic 3 question 1).
        // Your own offer gets your answer from the agent instead (lane 10).
        // Your own offer gets the agent's answer in your talk, never a bluff
        // (lane 10), whoever runs the rest of free agency (SC6).
        let (best, s) = if s < 0.85
            && offers.len() == 1
            && !fo::yours(w, best.team, Duty::FreeAgency)
            && !fo::nfl::talking(w, best.team, i)
        {
            bluff(w, i, best, &ideal, former, d)
        } else {
            (best, s)
        };
        if w.logging() {
            let outcome = match () {
                _ if s >= 1.0 && tampering => "agrees, to sign at the league year",
                _ if s >= 1.0 => "signs",
                _ if s >= 0.85 => "takes a week to weigh it",
                _ => "waits; his ask comes down",
            };
            let id = w.people[i].player.id;
            let why = Why::Market { id, ideal, offers: offers.clone(), best: best.team, score: s, outcome };
            w.log_why(why);
        }
        // Terms agreed the first day talks were allowed were talked before
        // them (infractions lane IF2); your own free agency is yours.
        if s >= 0.85 && days == 0 && !fo::yours(w, best.team, Duty::FreeAgency) {
            crate::world::infractions::acts::fa_agreed(w, i, best.team, best.apy, former);
        }
        if s >= 1.0 {
            w.market.year_mut(year).perfect += 1;
            if tampering {
                w.market.pending.push(Pending {
                    person: i,
                    offer: best,
                    score: s,
                    until: y.league_year.date,
                    verbal: true,
                });
                coming_in[best.team] += 1;
            } else {
                super::late::close(w, i, &best, d, "the offer met everything he wanted");
            }
        } else if s >= 0.85 {
            // The market's last day is the eve of the first game.
            let until = if tampering { y.league_year.date } else { d.add(7).min(y.nfl_kickoff.add(-1).max(d)) };
            w.market.pending.push(Pending { person: i, offer: best, score: s, until, verbal: tampering });
            coming_in[best.team] += 1;
        } else {
            decay(w, i, d, Some(best.apy));
        }
    }
}

/// How much better an offer must score to top the best one on the table
/// in the same day's bidding, and to top a deal inside his week to weigh it
/// (the old "clearly better" bar). A step of 0.01 is about 4-5% more money
/// for a player who weighs money as most do (proposed, not confirmed).
const BID_STEP: f64 = 0.01;
const SWAY_STEP: f64 = 0.03;

/// The bidding for a free agent (realism audit item 4, Cain 2026-11-15: a
/// new record deal is set by the clubs bidding and their cap room). The
/// agent takes the best offer to the other clubs; a club that values him
/// more tops it by the least money that beats it by `step`, as long as its
/// own price (`worth`) and its cap room (the deal's first-year hit, as for
/// any offer) allow, and the clubs topped can come back.
/// It ends when no club will go higher, so the winner pays about what the
/// runner-up would. Your club's offers are yours and are never raised for
/// you. Returns the best offer, its score and how many times it was topped.
#[allow(clippy::too_many_arguments)]
fn bid_up(
    w: &World,
    i: usize,
    ideal: &Ideal,
    former: Option<usize>,
    offers: &[(Offer, f64)],
    lead: (Offer, f64),
    step: f64,
) -> (Offer, f64, u32) {
    let year = w.year;
    // Each club's most: its price and its room (a club holding him now has
    // its own money on the table back).
    let tops: Vec<(Offer, f64)> = offers
        .iter()
        .filter(|(o, _)| !fo::yours(w, o.team, Duty::FreeAgency) && !fo::nfl::talking(w, o.team, i))
        .map(|(o, _)| {
            let back = word_with(w, o.team, i, year);
            let mut free = space(w, o.team, year) - super::late::class_money(w, o.team, year);
            // A man who would start is worth a restructure here too.
            let starts =
                || ahead(w, o.team, i, worth(w, o.team, i).0) < depth_slots(w.people[i].player.position).starters;
            if super::late::stretches(w, o.team, year) && starts() {
                free = free.max(super::late::reach(w, o.team, next_hit(w, i, o, year)));
            }
            // His first year's share of the price stays about the same as
            // the price climbs.
            let hit = first_hit(w, i, o, year);
            let share = hit / o.apy;
            let free = free + pushed_off(w, o.team, i, hit, year);
            let room = (free + back) / share;
            let next = next_hit(w, i, o, year) / o.apy;
            let habit = w.clubs[o.team].office.gm.restructures;
            let kept = place_kept(w, o.team, i, habit, year);
            let later =
                if next > 0.0 { (next_year_left(w, o.team, i, habit, year) + kept) / next } else { f64::INFINITY };
            let room = room.min(later);
            (*o, bid(w, o.team, i, ideal, year).1.min(room))
        })
        .collect();
    let mut lead = lead;
    let mut topped = 0;
    for _ in 0..24 {
        let mut next = None;
        for &(o, most) in &tops {
            if o.team == lead.0.team || most <= o.apy {
                continue;
            }
            let at = |apy: f64| score(w, i, &Offer { apy, ..o }, ideal, former);
            let bar = lead.1 + step;
            if at(most) <= bar {
                continue;
            }
            let (mut lo, mut hi) = (o.apy, most);
            if at(lo) > bar {
                hi = lo;
            } else {
                for _ in 0..12 {
                    let mid = 0.5 * (lo + hi);
                    if at(mid) > bar { hi = mid } else { lo = mid }
                }
            }
            let up = Offer { apy: hi, ..o };
            next = Some((up, at(hi)));
            break;
        }
        let Some(n) = next else { break };
        lead = n;
        topped += 1;
    }
    (lead.0, lead.1, topped)
}

/// Unsigned, he reads the market: his ideal comes down toward the best
/// offer on the table, or about 4% a week with none (proposed, not confirmed).
fn decay(w: &mut World, i: usize, d: Date, best: Option<f64>) {
    let year = w.year;
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    let min = money::minimum(year, credited);
    let c = w.people[i].pro.as_mut().unwrap();
    let Some(id) = c.ideal.as_mut() else { return };
    let late = d > id.opened.add(ONE_YEAR_AFTER);
    // Six weeks in, with no calls, his price falls toward a backup's
    // (minor bug 95: an 85-rated quarterback stayed priced as a starter
    // all spring, no club with a starter ever bid, and he retired unsigned
    // in September; 5% a market day after six weeks is proposed, not
    // confirmed).
    if let Some(b) = best {
        id.best = Some(id.best.map_or(b, |x| x.max(b)));
    }
    id.apy = match best {
        Some(b) => (id.apy * 0.97).max(b * 1.02).min(id.apy),
        // In the last week the market runs every day: the same fall a week.
        None if late => id.apy * if d > w.dates.cutdown.date { 0.95f64.same_powf(2.0 / 7.0) } else { 0.95 },
        None => id.apy * 0.99,
    }
    .max(min);
    id.gtd *= 0.98;
    if late {
        id.start = false;
        // He won't tie himself to a price this far under the spring's: a
        // one-year deal, and the market again in March (real: 61% of
        // veterans' deals at 1% to 2% of the cap run one year, 2015-2026).
        id.years = 1;
    }
}

/// An agent's bluff (topic 3 question 1): he claims another team is close.
/// The GM reads it by his judgment and his history with the agent. Believed,
/// the team moves up to its number; called, the offer is cut or pulled,
/// the team trusts the agent less, and the player may fire him.
fn bluff(w: &mut World, i: usize, o: Offer, ideal: &Ideal, former: Option<usize>, d: Date) -> (Offer, f64) {
    let year = w.year;
    let Some(a) = w.people[i].pro.as_ref().and_then(|c| c.agent) else {
        return (o, score(w, i, &o, ideal, former));
    };
    let honesty = w.market.agents[a].honesty;
    let id = w.people[i].player.id as u64;
    if key_uniform(w.options.seed as u64 ^ 0xB1FF ^ d.0 as u64, id) > (1.0 - honesty) * 0.6 {
        return (o, score(w, i, &o, ideal, former));
    }
    w.market.year_mut(year).bluffs += 1;
    // At your club you are the GM (people topic 15): your Negotiation
    // reads the bluff in his place.
    let yours = w.seat.filter(|s| s.nfl_team == Some(o.team)).and(w.career.as_ref());
    let gm = yours.map_or(w.clubs[o.team].office.gm.skill, |_| fo::nfl::negotiating(w));
    let rel = w.market.agents[a].rel[o.team];
    let read = clamp(0.3 + 0.03 * (gm - 10.0) - 0.4 * rel.min(0.0) - 0.1 * rel.max(0.0), 0.05, 0.9);
    let called = key_uniform(w.options.seed as u64 ^ 0xB1F0 ^ d.0 as u64, id) < read;
    if !called {
        let (_, walk) = worth(w, o.team, i);
        let up = Offer { apy: walk.min(o.apy * 1.08), ..o };
        return (up, score(w, i, &up, ideal, former));
    }
    w.market.year_mut(year).bluffs_called += 1;
    w.market.agents[a].rel[o.team] = clamp(rel - 0.2, -1.0, 1.0);
    let pulled = key_uniform(w.options.seed as u64 ^ 0xB1F1 ^ d.0 as u64, id) < 0.25;
    let team = w.nfl[o.team].name;
    let agent = w.market.agents[a].name.clone();
    {
        let p = &mut w.people[i];
        let age = p.row_age();
        p.note(format!(
            "At {age} his agent {agent} claimed other teams were close; the {team} called the bluff and {}.",
            if pulled { "pulled their offer" } else { "cut their offer" }
        ));
    }
    let temper = goals(w, i).temper;
    if key_uniform(w.options.seed as u64 ^ 0xB1F2 ^ d.0 as u64, id) < 0.15 + 0.3 * temper {
        fire_agent(w, i, "a bluff that cost him an offer");
    }
    if pulled {
        return (o, 0.0);
    }
    let cut = Offer { apy: o.apy * 0.94, ..o };
    (cut, score(w, i, &cut, ideal, former))
}

// --- Before free agency: re-signing, tags and tenders -------------------------------------------------------

/// Contracts ending this league year (the season just played was their
/// last): (team, person).
fn expiring(w: &World) -> Vec<(usize, usize)> {
    let year = w.year;
    let mut v = Vec::new();
    for t in 0..w.clubs.len() {
        for &i in &w.clubs[t].roster {
            if let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref())
                && k.last_year() < year
            {
                v.push((t, i));
            }
        }
    }
    v
}

/// The part of a starting job a man must fill for his club to clear cap
/// room for his new deal, as it does for a tag. Proposed, not confirmed.
const KEEP_HOLE: f64 = 0.25;

/// The team talks with its own expiring players before the market (topic
/// 4): its offer against his ideal, with his loyalty and trust in the
/// team. At 85% he re-signs; otherwise he waits for the tag decision or
/// the market. Talks near the deadline close a little lower (most deals
/// come in the last 48 hours). Players before 1993 had no real market:
/// a team that wants him keeps him.
pub(crate) fn resign_talks(w: &mut World, d: Date, deadline: bool) {
    let year = w.year;
    let mut marks: Option<LevelMarks> = None;
    for (t, i) in expiring(w) {
        // Your own players are yours to re-sign (lane 10), and one you're
        // talking to while your staff runs contracts (SC6).
        if fo::yours(w, t, Duty::Contracts)
            || fo::nfl::talking(w, t, i)
            || super::camp_jobs::spring_full(w, t, w.people[i].player.position)
        {
            continue;
        }
        let c = w.people[i].pro.as_ref().unwrap();
        // A man who wants out for anything but money waits for the market.
        if c.open_ask().is_some_and(|a| a.why != super::asks::Reason::Pay) {
            continue;
        }
        if c.tags > 0 && c.contract.as_ref().is_some_and(|k| k.kind == money::Kind::Franchise) && !deadline {
            continue;
        }
        // The season just played accrued at the Super Bowl.
        let accrued = c.accrued;
        // Restricted and exclusive-rights players get tenders, not talks.
        if year >= 1993 && accrued < money::ufa_seasons(year) {
            continue;
        }
        // Teams talk early only with the players they build around; the rest
        // test the market, and some come back from it (proposed, not
        // confirmed: a relative grade of 68).
        let mut id = ideal(w, i, d);
        let view = bid(w, t, i, &id, year).0;
        if market_grade(w, w.people[i].player.position, view) < 68.0 {
            continue;
        }
        // What his agent hears the other clubs would pay is what he asks.
        let top = others_pay(w, i, t, &id, year);
        heard(w, i, &mut id, top);
        // A money-minded player with no tie to the team wants to see what
        // the market pays (proposed, not confirmed size).
        let g = goals(w, i);
        let test = 0.12 * g.money * (1.0 - g.loyalty);
        let bar = if deadline { 0.82 } else { 0.85 } + test;
        let mut offer = make_offer(w, t, i, &id, 30, 0.0, year);
        if offer.is_none()
            && year >= 1993
            && hole_without(w, t, i, view).is_some_and(|h| h.1 >= KEEP_HOLE)
            && let Some(o) = offer_with(w, t, i, &id, 30, 0.0, year, true)
        {
            // Only the room is short: a club makes it for its own starter if
            // he would take the offer.
            let heard = Ideal { best: Some(agent_read(w, i, t, &id, year)), ..id };
            if score(w, i, &o, &heard, Some(t)) >= bar {
                let bill = first_hit(w, i, &o, year);
                let m = marks.get_or_insert_with(|| LevelMarks::nfl(w));
                make_room(w, t, d, true, bill, true, true, Some(m));
                offer = make_offer(w, t, i, &id, 30, 0.0, year);
            }
        }
        let Some(o) = offer else { continue };
        id.best = Some(agent_read(w, i, t, &id, year));
        let s = score(w, i, &o, &id, Some(t));
        if s >= bar || year < 1993 {
            sign_offer(w, i, &o, d, money::Kind::Veteran, "before free agency");
            w.market.year_mut(year).resigned += 1;
        }
    }
}

/// The tag deadline (from 1993): a team tags the expiring star it can't
/// sign and won't lose: a franchise tag (non-exclusive) when he is worth
/// it, a transition tag now and then for the tier below. Restricted
/// players get tenders: a first- or second-round tender for the good
/// ones, the original round (right of first refusal for the undrafted)
/// otherwise; exclusive-rights players a minimum tender.
/// A club tags a core man whose worth to it covers the tag
/// (`tags_and_tenders`): a market grade of `TAG_GRADE` or more on its own
/// read, with the franchise tag within `TAG_REACH` times its long-term
/// number a year (a one-year tag carries no long-term risk). Proposed, not
/// confirmed.
pub(crate) const TAG_GRADE: f64 = 80.0;
pub(crate) const TAG_REACH: f64 = 1.5;

/// Whether club `t` would put the franchise tag on player `i` at `price`,
/// by the AI's own rule (`tags_and_tenders`). The agent's leverage read
/// (lane LV6) reads it, so the tag counts in his hand only where a club
/// would use it.
pub(crate) fn tag_worthy(w: &World, t: usize, i: usize, price: f64) -> bool {
    let (view, walk) = worth(w, t, i);
    market_grade(w, w.people[i].player.position, view) >= TAG_GRADE && walk * TAG_REACH >= price
}

pub(crate) fn tags_and_tenders(w: &mut World, d: Date) {
    let year = w.year;
    if year < 1993 {
        return;
    }
    let shares = tag_shares_now(w);
    w.market.tag_shares.push((year, shares));
    w.market.tag_shares.retain(|(y, _)| *y > year - 5);
    let bases = tag_bases(&w.market.tag_shares, year, &self::shares(w, year));
    let base = |pos: Position, franchise: bool| bases[pos.index()][usize::from(!franchise)];
    let qb_price = base(Position::QB, true);
    // The best expiring players first; one tag a team a year from 2011, a
    // franchise and a transition tag before (from memory, to check).
    let mut list = expiring(w);
    list.sort_by_cached_key(|&(_, i)| std::cmp::Reverse((consensus(w, i) * 100.0) as i64));
    let mut used: std::collections::HashMap<usize, [bool; 2]> = std::collections::HashMap::new();
    // The league's marks for the coaches' calls, read once the first time
    // a club must clear room for a tag (`LevelMarks::nfl`).
    let mut marks: Option<LevelMarks> = None;
    // A tag you gave yourself while your staff runs the tags uses your
    // club's tag (SC6).
    if let Some(me) = fo::club(w) {
        let mut u = [false; 2];
        for &i in &w.clubs[me].roster {
            if let Some(k) =
                w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).filter(|k| k.signed == year && k.team == me)
            {
                u[0] |= k.kind == money::Kind::Franchise;
                u[1] |= k.kind == money::Kind::Transition;
            }
        }
        used.insert(me, u);
    }
    for (t, i) in list {
        // Your tags and tenders are yours (lane 10), and a talk of yours or
        // a tag you withdrew stands with the staff on the rest (SC6).
        let id = w.people[i].player.id;
        if fo::yours(w, t, Duty::Tags)
            || fo::nfl::talking(w, t, i)
            || super::camp_jobs::spring_full(w, t, w.people[i].player.position)
            || (fo::seat_head_club(w, t) && w.front_office.nfl.withdrawn.iter().any(|x| x.0 == id && x.1 == year))
        {
            continue;
        }
        let p = &w.people[i];
        let c = p.pro.as_ref().unwrap();
        let accrued = c.accrued;
        let credited = c.credited;
        let pos = p.player.position;
        let (view, walk) = worth(w, t, i);
        let view = market_grade(w, pos, view);
        let own = c.contract.as_ref().map_or(0.0, |k| k.cap_hit(year - 1));
        if accrued >= money::ufa_seasons(year) {
            let times = c.tags;
            let franchise = money::tag_repeat(base(pos, true), own, times, if times >= 2 { qb_price } else { 0.0 });
            let transition = money::tag_repeat(base(pos, false), own, times, 0.0);
            // A one-year tag carries no long-term risk and keeps a core
            // player from walking, so a team pays up to half again its
            // long-term number for it (proposed, not confirmed).
            let u = used.get(&t).copied().unwrap_or_default();
            let (f_open, t_open) = if year >= 2011 { (!u[0] && !u[1], !u[0] && !u[1]) } else { (!u[0], !u[1]) };
            let want_f = f_open && view >= TAG_GRADE && walk * TAG_REACH >= franchise;
            let want_t = t_open
                && view >= 78.0
                && walk * 1.2 >= transition
                && key_uniform(0x7A65, (year as u64) << 20 ^ i as u64) < 0.15;
            if !want_f && !want_t {
                continue;
            }
            // A team makes room for the tag it wants with the restructures
            // and cap casualties of its winter, as real teams do (trial 7
            // finding 6: teams near the cap at the deadline almost never
            // tagged).
            let first = if want_f { franchise } else { transition };
            if space(w, t, year) <= first {
                let m = marks.get_or_insert_with(|| LevelMarks::nfl(w));
                let view = worth(w, t, i).0;
                let must = hole_without(w, t, i, view).is_some_and(|h| h.1 >= KEEP_HOLE);
                make_room(w, t, d, true, first, true, must, Some(m));
            }
            let room = space(w, t, year);
            let (kind, price) = if want_f && room > franchise {
                (money::Kind::Franchise, franchise)
            } else if want_t && room > transition {
                (money::Kind::Transition, transition)
            } else {
                continue;
            };
            used.entry(t).or_default()[(kind != money::Kind::Franchise) as usize] = true;
            let deal = money::build(t, kind, year, &{
                let mut x = money::Terms::flat(1, price);
                x.base_guarantee = 1.0;
                x
            });
            let name = w.nfl[t].name;
            super::settle_ended(w, i);
            let p = &mut w.people[i];
            let c = p.pro.as_mut().unwrap();
            c.contract = Some(deal);
            c.tags += 1;
            let age = p.row_age();
            let what = if kind == money::Kind::Franchise { "franchise" } else { "transition" };
            p.note(format!(
                "Given the {what} tag by the {name} at {age}: {} for one year.",
                crate::numbers::money(price)
            ));
            let my = w.market.year_mut(year);
            if kind == money::Kind::Franchise {
                my.tags += 1
            } else {
                my.transition += 1
            }
            let who = super::describe(w, i);
            post(
                w,
                d,
                Some(t),
                Some(i),
                Loudness::Medium,
                Kind::Signing,
                format!("{who} gets the {what} tag ({}).", crate::numbers::money(price)),
            );
            let (nm, pos) = (w.people[i].name.clone(), w.people[i].player.position.name());
            let why = format!("{}, a {pos} it would lose to free agency otherwise", fo::report::read_words(w, i));
            fo::report::club(
                w,
                t,
                Duty::Tags,
                Some(i),
                format!("Put the {what} tag on {nm}"),
                why,
                fo::report::Door::to("fo_expiring", "Take tags back, or withdraw it before the league year"),
            );
        } else if accrued >= 3 && view >= 66.0 {
            let tender = if view >= 80.0 && walk >= money::tender_price(year, money::Tender::First) {
                money::Tender::First
            } else if view >= 74.0 && walk >= money::tender_price(year, money::Tender::Second) {
                money::Tender::Second
            } else if c.draft.is_some() {
                money::Tender::Original
            } else {
                money::Tender::RightOfFirstRefusal
            };
            let price = money::tender_price(year, tender).max(own * 1.1);
            if walk < price * 0.8 {
                continue;
            }
            let deal = money::build(t, money::Kind::Tender, year, &money::Terms::flat(1, price));
            super::settle_ended(w, i);
            let p = &mut w.people[i];
            let c = p.pro.as_mut().unwrap();
            c.contract = Some(deal);
            c.rfa = Some(tender);
            let age = p.row_age();
            let name = w.nfl[t].name;
            p.note(format!(
                "Tendered as a restricted free agent by the {name} at {age} ({tender:?}, {}).",
                crate::numbers::money(price)
            ));
            w.market.year_mut(year).tenders += 1;
            let (nm, pos) = (w.people[i].name.clone(), w.people[i].player.position.name());
            let why = format!("{}, a restricted {pos} worth keeping the right to match", fo::report::read_words(w, i));
            fo::report::club(
                w,
                t,
                Duty::Tags,
                Some(i),
                format!("Tendered {nm}"),
                why,
                fo::report::Door::to("fo_expiring", "Take tags back, or withdraw the tender"),
            );
        } else if accrued < 3 && view >= 62.0 {
            let price = money::minimum(year, credited);
            let deal = money::build(t, money::Kind::Tender, year, &money::Terms::flat(1, price));
            super::settle_ended(w, i);
            w.people[i].pro.as_mut().unwrap().contract = Some(deal);
        }
    }
}

/// This year's franchise and transition tag numbers by position as shares
/// of the cap. The 2011 CBA's tag formula reads five years of top cap
/// numbers as a share of each year's cap (fix list S6.3: the tags ran far
/// over real).
pub(crate) fn tag_shares_now(w: &World) -> Vec<[f64; 2]> {
    let cap = money::price_cap(w.year);
    top_cap_hits(w)
        .iter()
        .map(|l| {
            let f = money::tag_price(l, true, 0.0, 0, 0.0) / cap;
            let t = money::tag_price(l, false, 0.0, 0, 0.0) / cap;
            [f, t]
        })
        .collect()
}

/// The tag prices by position (franchise, transition) from the shares'
/// history: the five-year average from 2011, the year's own before.
pub(crate) fn tag_bases(hist: &[(i32, Vec<[f64; 2]>)], year: i32, top: &[f64; POSITION_COUNT]) -> Vec<[f64; 2]> {
    let cap = money::price_cap(year);
    Position::ALL
        .iter()
        .map(|&pos| {
            let one = |k: usize| {
                let hist: Vec<f64> = hist.iter().map(|(_, v)| v[pos.index()][k]).collect();
                let share = if year >= 2011 {
                    hist.iter().sum::<f64>() / hist.len().max(1) as f64
                } else {
                    *hist.last().unwrap_or(&0.0)
                };
                // A position with too few paid veterans in the world still
                // has a real market (the floor sits well under the top five).
                (share * cap).max(cap * top[pos.index()] * 0.45)
            };
            [one(0), one(1)]
        })
        .collect()
}

/// Every contract's cap number this year by position, best first (the
/// tag prices).
pub(crate) fn top_cap_hits(w: &World) -> Vec<Vec<f64>> {
    let year = w.year;
    let mut v: Vec<Vec<f64>> = vec![Vec::new(); crate::positions::POSITION_COUNT];
    for p in &w.people {
        if p.stage != Stage::Pro {
            continue;
        }
        if let Some(k) = p.pro.as_ref().and_then(|c| c.contract.as_ref()) {
            v[p.player.position.index()].push(k.cap_hit(year).max(k.cap_hit(year - 1)));
        }
    }
    for l in v.iter_mut() {
        l.sort_by(|a, b| b.same_cmp(a));
        l.truncate(10);
    }
    v
}

/// The league year opens (March): contracts that ran out end. A void year
/// voids and its bonus lands on this year's cap. Unsigned players hit the
/// market; before 1993 a team kept any veteran it wanted (the right of
/// first refusal and compensation), and in the Plan B years (1989-92) only
/// players left off a team's 37 protected went free.
pub(crate) fn open_league_year(w: &mut World, d: Date) {
    let year = w.year;
    // Option bonuses written into deals are paid now.
    for c in w.people.iter_mut().filter_map(|p| p.pro.as_mut()) {
        if let Some(k) = c.contract.as_mut() {
            k.exercise(year);
        }
    }
    for (t, i) in expiring(w) {
        // The bonus still spread over void years (or unspread) accelerates.
        let dead: f64 = w.people[i]
            .pro
            .as_ref()
            .and_then(|c| c.contract.as_ref())
            .map_or(0.0, |k| k.years.iter().filter(|x| x.year >= year).map(|x| x.proration).sum());
        w.clubs[t].add_dead(year, dead, w.people[i].player.id, DeadWhy::Voided);
        let (view, _) = worth(w, t, i);
        let rel = market_grade(w, w.people[i].player.position, view);
        let keep = if year < 1989 {
            rel >= 62.0
        } else if year < 1993 {
            let protected = w.clubs[t].roster.iter().filter(|&&j| grade(w, t, j) > view).count() < 37;
            protected && rel >= 62.0
        } else {
            false
        };
        if keep {
            let id = ideal(w, i, d);
            let o = make_offer(w, t, i, &id, 30, 0.0, year).unwrap_or(Offer {
                team: t,
                apy: id.apy * 0.9,
                years: id.years,
                gtd: 0.0,
                start: false,
                help: 0.0,
                front: false,
                low: false,
            });
            sign_offer(w, i, &o, d, money::Kind::Veteran, "his team held his rights");
            w.market.year_mut(year).resigned += 1;
            continue;
        }
        let ufa = w.people[i].pro.as_ref().unwrap().accrued >= money::ufa_seasons(year);
        if let Some(k) = w.people[i].pro.as_mut().unwrap().contract.as_mut() {
            // Nothing left to charge: the dead money is booked above.
            for y in k.years.iter_mut() {
                y.proration = 0.0;
                y.guaranteed = 0.0;
                y.injury = 0.0;
            }
        }
        release_with(w, i, d, "his contract ran out", false, false, DeadWhy::Released);
        let c = w.people[i].pro.as_mut().unwrap();
        c.former = Some(t);
        c.expired = true;
        if ufa {
            w.market.year_mut(year).ufa += 1;
        }
    }
    // A man nobody signed all last year is priced afresh: his ask doesn't
    // come down from last spring's for a second year.
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::Pro) {
        if let Some(c) = p.pro.as_mut().filter(|c| c.status == Status::FreeAgent) {
            c.ideal = None;
        }
    }
    rank_totals(w);
}

/// Whether the market runs on day `d` (at the market hour, `pro::step`):
/// every day from the tampering window to two weeks into the league year,
/// then Tuesdays and Fridays through camp, and every day from the final
/// cutdown to the first game. Offer sheets are settled then too. Before, it
/// closed the day veterans reported, so a good man without a club that
/// morning had no offers left, and one still weighing an offer was held by
/// it, unsigned, until the next March.
pub(crate) fn opens_on(y: &crate::calendar::YearDates, d: Date) -> bool {
    let opened = y.tampering_open.map_or(y.league_year.date, |m| m.date);
    d >= opened
        && d < y.nfl_kickoff
        && (y.league_year.date.days_to(d) <= 14
            || d > y.cutdown.date
            || matches!(d.weekday(), crate::calendar::Weekday::Tue | crate::calendar::Weekday::Fri))
}

/// RFA offer sheets (from 1993, until the April deadline): a team that
/// values a tendered player well above his tender and will give up the
/// tender's pick signs him to a sheet; his team has five days to match
/// (real: offer sheets are rare, about one a year).
pub(crate) fn offer_sheets(w: &mut World, d: Date) {
    let year = w.year;
    let y = w.dates.clone();
    // Sheets whose five days ran out.
    let due: Vec<Sheet> = w.market.sheets.iter().copied().filter(|s| s.until <= d).collect();
    w.market.sheets.retain(|s| s.until > d);
    for s in due {
        let (_, walk) = worth(w, s.old, s.person);
        // Your call on a sheet for your own player (lane 10).
        let matched = fo::nfl::sheet_match(w, &s)
            .unwrap_or_else(|| walk >= s.offer.apy * 0.95 && space(w, s.old, year) > s.offer.apy);
        if matched {
            let o = Offer { team: s.old, ..s.offer };
            sign_offer(w, s.person, &o, d, money::Kind::Veteran, "his team matched an offer sheet");
            w.market.year_mut(year).sheets_matched += 1;
        } else {
            let round = match s.tender {
                money::Tender::First => Some(1),
                money::Tender::Second => Some(2),
                money::Tender::Original => w.people[s.person].pro.as_ref().and_then(|c| c.draft).map(|x| x.1),
                money::Tender::RightOfFirstRefusal => None,
            };
            if let Some(r) = round {
                super::trades::give_pick(w, s.offer.team, s.old, year, r);
            }
            w.people[s.person].pro.as_mut().unwrap().rfa = None;
            super::release_with(w, s.person, d, "left on an offer sheet", false, false, DeadWhy::Released);
            sign_offer(w, s.person, &s.offer, d, money::Kind::Veteran, "an offer sheet his team didn't match");
        }
    }
    if d > y.rfa_deadline || d < y.league_year.date {
        return;
    }
    let rfas: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.rfa.is_some() && c.team.is_some()))
        .collect();
    for i in rfas {
        if w.market.sheets.iter().any(|s| s.person == i) {
            continue;
        }
        let c = w.people[i].pro.as_ref().unwrap();
        let old = c.team.unwrap();
        let tender = c.rfa.unwrap();
        let price = c.contract.as_ref().map_or(0.0, |k| k.apy());
        let id = ideal(w, i, d);
        let pick_cost = match tender {
            money::Tender::First => 1.6,
            money::Tender::Second => 1.35,
            _ => 1.15,
        };
        // Teams rarely try: the picks, and a match is likely (real: about
        // one sheet a year). One chance a day for each tendered player.
        if key_uniform(0x5EE7 ^ d.0 as u64, i as u64) > 0.004 {
            continue;
        }
        for t in 0..w.clubs.len() {
            if t == old || !super::super::franchise::active_in(w, t, year) || fo::yours(w, t, Duty::Tags) {
                continue;
            }
            let (_, walk) = worth(w, t, i);
            if walk < price * pick_cost * 1.4 {
                continue;
            }
            let Some(mut o) = make_offer(w, t, i, &id, 20, 0.0, year) else { continue };
            // Terms his team can't easily match (the poison pill).
            o.gtd = (o.gtd + 0.15).min(0.9);
            w.market.sheets.push(Sheet { person: i, offer: o, old, tender, until: d.add(5) });
            w.market.year_mut(year).sheets += 1;
            let who = super::describe(w, i);
            let to = w.nfl[t].name;
            post(
                w,
                d,
                Some(old),
                Some(i),
                Loudness::Medium,
                Kind::Signing,
                format!("{who} signs an offer sheet with the {to}."),
            );
            break;
        }
    }
    if d == y.rfa_deadline {
        for i in 0..w.people.len() {
            if let Some(c) = w.people[i].pro.as_mut()
                && c.rfa.is_some()
                && !w.market.sheets.iter().any(|s| s.person == i)
            {
                c.rfa = None;
            }
        }
    }
}

// --- Under contract: options, extensions, holdouts ------------------------------------------------------------

/// The fifth-year option (2011 CBA on; decided by early May of a round-one
/// pick's fourth season). Its price: before the 2020 CBA the top-ten tier
/// for a top-ten pick and the 3rd-25th average for the rest; from 2021
/// decisions the tiers by Pro Bowls (two: the franchise tag; one: the
/// transition tag) and playing time (prices read as shares of the top five).
pub(crate) fn fifth_year_options(w: &mut World, d: Date) {
    let year = w.year;
    if year < 2014 {
        return;
    }
    let list: Vec<(usize, usize)> = (0..w.people.len())
        .filter_map(|i| {
            let c = w.people[i].pro.as_ref()?;
            let k = c.contract.as_ref()?;
            (k.kind == money::Kind::Rookie
                && k.option.is_none()
                && c.draft.is_some_and(|x| x.1 == 1)
                && c.deal_from() == Some(year - 3))
            .then_some((c.team?, i))
        })
        .collect();
    for (t, i) in list {
        let price = option_price(w, i);
        let (_, walk) = worth(w, t, i);
        // At your club the choice is yours (lane 10): one you left
        // undecided at the deadline is declined, as the rule has it.
        let take = super::super::front_office::nfl::option_choice(w, t, i).unwrap_or(walk >= price * 0.95);
        set_option(w, t, i, take, price);
    }
    let _ = d;
}

/// Picks up or declines a fifth-year option: picked up, the option year
/// joins the deal.
pub(crate) fn set_option(w: &mut World, t: usize, i: usize, take: bool, price: f64) {
    let year = w.year;
    let c = w.people[i].pro.as_mut().unwrap();
    let k = c.contract.as_mut().unwrap();
    k.option = Some(take);
    if take {
        let last = k.last_year();
        k.years.push(money::Year {
            year: last + 1,
            base: price,
            // Guaranteed for injury until the 2020 CBA, fully after.
            guaranteed: if year >= 2021 { price } else { 0.0 },
            injury: if year >= 2021 { 0.0 } else { price },
            vests: Some(money::vest_day(last + 1)),
            ..Default::default()
        });
        k.years.sort_by_key(|y| y.year);
    }
    let name = w.nfl[t].name;
    let p = &mut w.people[i];
    let age = p.row_age();
    p.note(format!(
        "The {name} {} his fifth-year option at {age} ({}).",
        if take { "picked up" } else { "declined" },
        crate::numbers::money(price)
    ));
    let my = w.market.year_mut(year);
    if take { my.options_taken += 1 } else { my.options_declined += 1 }
}

/// A round-one pick's fifth-year option price (see `fifth_year_options`).
pub(crate) fn option_price(w: &World, i: usize) -> f64 {
    let year = w.year;
    let p = &w.people[i];
    let pos = p.player.position;
    let pick = p.pro.as_ref().and_then(|c| c.draft).map_or(32, |d| d.2);
    let bowls = p.pro.as_ref().map_or(0, |c| c.seasons.iter().filter(|s| s.pro_bowl).count());
    let top5 = money::price_cap(year + 1) * top5(w, year + 1, pos);
    if year >= 2021 {
        // The 2020 CBA's four levels (minor bug B27): two Pro Bowls pay
        // the franchise tag, one the transition tag; the playing-time
        // level (75% of the snaps in two of his first three seasons, 75%
        // over the three, or 50% in each) the average of the 3rd to 20th
        // salaries; otherwise the 3rd to 25th. Every Pro Bowl counts here
        // (the CBA counts original-ballot ones).
        let played = p.pro.as_ref().is_some_and(|c| {
            let from = c.deal_from().unwrap_or(year - 2);
            let per = 64.0 * w.rules.nfl_games as f64;
            let shares: Vec<f64> = c
                .seasons
                .iter()
                .filter(|s| s.year >= from)
                .take(3)
                .map(|s| s.snaps[0].max(s.snaps[1]) as f64 / per)
                .collect();
            shares.iter().filter(|&&x| x >= 0.75).count() >= 2
                || (shares.len() == 3 && (shares.iter().sum::<f64>() / 3.0 >= 0.75 || shares.iter().all(|&x| x >= 0.5)))
        });
        match bowls {
            0 if played => top5 * 0.54,
            0 => top5 * 0.5,
            1 => top5 * 0.72,
            _ => top5 * 0.85,
        }
    } else if pick <= 10 {
        top5 * 0.72
    } else {
        top5 * 0.5
    }
}

/// Extension talks (topic 4, the NFL year): a team extends a good player
/// in his last year, a GM with the Eagles' habit two years out, a rookie
/// star after his third season (not before: 2011 CBA). The player's ideal
/// is his market price, a little less for the security of an early deal.
/// Near a deadline (camp, week 1) both sides bend a little.
pub(crate) fn extension_talks(w: &mut World, d: Date, deadline: bool) {
    let list: Vec<(usize, usize)> = (0..w.people.len())
        .filter(|&i| extendable(w, i, d, false))
        .filter_map(|i| w.people[i].pro.as_ref().and_then(|c| c.team).map(|t| (t, i)))
        .collect();
    for (t, i) in list {
        // Your own extensions are yours (lane 10), and a talk of yours (SC6).
        if fo::yours(w, t, Duty::Contracts) || fo::nfl::talking(w, t, i) {
            continue;
        }
        extend_talk(w, d, deadline, t, i);
    }
}

/// Whether his club can extend player `i` now. `asked`: he asked out over
/// his deal (`asks`), so it looks a year further ahead than it would on
/// its own.
pub(crate) fn extendable(w: &World, i: usize, d: Date, asked: bool) -> bool {
    let year = w.year;
    let Some(c) = w.people[i].pro.as_ref() else { return false };
    let (Some(t), Some(k)) = (c.team, c.contract.as_ref()) else { return false };
    if !c.held()
        || k.team != t
        || super::handshake::spoken(w, w.people[i].player.id)
        || matches!(k.kind, money::Kind::Minimum | money::Kind::Future | money::Kind::PracticeSquad)
    {
        return false;
    }
    // A deal signed this league year is settled (trial 7 finding
    // 11: the summer's later talks extended a one-year extension
    // again; trial 9: 538 players signed or re-signed in the spring
    // and extended by the same team that summer). Only a tag is
    // there to be replaced.
    let tagged = matches!(k.kind, money::Kind::Franchise | money::Kind::Transition);
    if k.signed >= year && !tagged {
        return false;
    }
    let left = k.last_year() - year;
    if tagged && d > w.dates.tag_long_term_deadline.date {
        return false;
    }
    if super::reopen::barred(w, k).is_some() {
        return false;
    }
    let rookie = k.kind == money::Kind::Rookie;
    let seasons = c.seasons.iter().filter(|s| s.games > 0).count();
    let early = w.clubs[t].office.gm.early_extensions;
    left == 0 || (left == 1 && (asked || early > 0.55 || rookie && seasons >= 3))
}

/// One man's extension talk with his club: whether they agree.
pub(crate) fn extend_talk(w: &mut World, d: Date, deadline: bool, t: usize, i: usize) -> bool {
    let year = w.year;
    let (view, walk) = worth(w, t, i);
    if market_grade(w, w.people[i].player.position, view) < 76.0 {
        return false;
    }
    let mut id = ideal(w, i, d);
    let k = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap();
    let left = k.last_year() - year;
    // The new deal replaces what his old one would count from its first year
    // on, and the team keeps next year's room for its draft class and its own
    // free agents (proposed, not confirmed: 8% of next year's cap).
    let start = extension_start(w, i);
    let freed = k.cap_hit(start);
    let keep = if start > year { money::price_cap(start) * 0.08 } else { 0.0 };
    id.apy *= 1.0 - 0.04 * left as f64;
    let Some(mut o) = make_offer(w, t, i, &id, 40, keep - freed, start) else { return false };
    // An extension adds at least two years, except for a player past
    // 32 (trial 9 finding 7: 995 of 4,384 extensions added one year;
    // real one-year extensions are rare and for older veterans).
    if w.people[i].player.age <= 32 {
        o.years = o.years.max(2);
    }
    // A tag is replaced only by a long-term deal (trial 9: 31 tags were
    // "replaced" by a one-year deal); a one-year deal is the tag itself.
    if o.years < 2
        && w.people[i]
            .pro
            .as_ref()
            .and_then(|c| c.contract.as_ref())
            .is_some_and(|k| matches!(k.kind, money::Kind::Franchise | money::Kind::Transition))
    {
        return false;
    }
    o.apy = o.apy.min(walk);
    id.best = Some(agent_read(w, i, t, &id, start));
    let s = score(w, i, &o, &id, Some(t));
    let bar = if deadline { 0.82 } else { 0.87 };
    if s < bar {
        return false;
    }
    if super::late::stretches(w, t, year) {
        let adds = if start == year { first_hit(w, i, &o, start) - freed } else { extension_adds(w, i, &o, year) };
        if adds > 0.0 {
            super::late::make_room(w, t, d, adds);
        }
    }
    extend(w, i, &o, d);
    let (nm, pos) = (w.people[i].name.clone(), w.people[i].player.position.name());
    let why = format!("{}, a {pos} the club builds around", fo::report::read_words(w, i));
    fo::report::club(
        w,
        t,
        Duty::Contracts,
        Some(i),
        format!("Extended {nm}, {}", count(o.years, "more year")),
        why,
        fo::report::Door::to("fo_expiring", "Take contracts back for the next one"),
    );
    let rookie = w.people[i].pro.as_ref().unwrap().deal_from().is_some_and(|y| y >= year - 4);
    let my = w.market.year_mut(year);
    if rookie {
        my.rookie_extensions += 1
    } else {
        my.extensions += 1
    }
    true
}

/// The league year an extension's new money starts: next year's, except for
/// a man on a one-year tag, whose long-term deal replaces it and starts this
/// season. Both the club's room and the deal are read in that year. Before,
/// the room was always read in the next one, so a club put a tagged man's
/// long-term deal on this year's books without the room for it.
pub fn extension_start(w: &World, i: usize) -> i32 {
    let year = w.year;
    let tagged =
        w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).is_some_and(|k| {
            matches!(k.kind, money::Kind::Franchise | money::Kind::Transition) && k.last_year() == year
        });
    if tagged { year } else { year + 1 }
}

/// The whole deal man `i` would be on once he signs extension `o` today, this
/// year's row and his old bonus with it (`money::extend`); None without a
/// deal to extend. A club that doesn't hold him yet (a trade with an
/// extension) takes his pay and leaves the old bonus behind.
pub fn extension_deal(w: &World, i: usize, o: &Offer) -> Option<money::Contract> {
    extension_from(w, i, o, w.year)
}

/// [`extension_deal`], signed in league year `year` (a trade agreed for the
/// next one).
fn extension_from(w: &World, i: usize, o: &Offer, year: i32) -> Option<money::Contract> {
    let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
    if extension_start(w, i) == w.year && year == w.year {
        return Some(money::extend(k, o.team, year, year, &terms_for(w, i, o, year)));
    }
    let now = k.year(year).map_or(0.0, money::Year::pay);
    let terms = lay_out(w, i, o, year + 1, Some((year, now)));
    let left = (k.team != o.team).then(|| {
        let mut k = k.clone();
        k.years.iter_mut().for_each(|y| y.proration = 0.0);
        k
    });
    Some(money::extend(left.as_ref().unwrap_or(k), o.team, year, year + 1, &terms))
}

/// What extension `o` adds to the club's books in league year `y`: under
/// nothing when this year's old salary turned into bonus is more than the new
/// bonus counts.
pub(crate) fn extension_adds(w: &World, i: usize, o: &Offer, y: i32) -> f64 {
    let old = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(0.0, |k| k.cap_hit(y));
    extension_deal(w, i, o).map_or(0.0, |k| k.cap_hit(y)) - old
}

/// What a trade's extension adds to the buyer's books in the league year it is
/// signed (`year`), beside the pay it takes on.
pub(crate) fn trade_extension_adds(w: &World, i: usize, o: &Offer, year: i32) -> f64 {
    let pay = w.people[i]
        .pro
        .as_ref()
        .and_then(|c| c.contract.as_ref())
        .and_then(|k| k.year(year))
        .map_or(0.0, |y| y.cap_hit() - y.proration);
    extension_from(w, i, o, year).map_or(0.0, |k| k.cap_hit(year)) - pay
}

/// An extension: the new deal's years follow this one, its bonus is paid and
/// starts to count now (`money::extend`). A tagged
/// player's long-term deal replaces the tag instead and starts this
/// season (real: the tender is withdrawn; the bug check of build 9
/// found the tag's salary paid on top of the new deal's bonus, 51% of
/// the cap in one season).
pub(crate) fn extend(w: &mut World, i: usize, o: &Offer, d: Date) {
    let year = w.year;
    note_heat(w, i, o.apy);
    let start = extension_start(w, i);
    let tagged = start == year;
    if tagged {
        super::pay::replaced(w, i, d);
    }
    let Some(new) = extension_deal(w, i, o) else { return };
    let name = w.nfl[o.team].name;
    let p = &mut w.people[i];
    let c = p.pro.as_mut().unwrap();
    let apy = o.apy;
    c.contract = Some(new);
    c.paid = true;
    // Paid: nothing left to hold out or ask out for.
    c.hold = Hold::None;
    c.clear_ask();
    crate::world::people::pay_settled(p);
    let age = p.row_age();
    p.note(if tagged {
        format!(
            "Signed a long-term deal with the {name} at {age}, replacing the tag: {} at {} a year.",
            count(o.years, "year"),
            crate::numbers::money(apy)
        )
    } else {
        format!(
            "Extended by the {name} at {age}: {} at {} a year.",
            count(o.years, "more year"),
            crate::numbers::money(apy)
        )
    });
    if apy > money::price_cap(year) * 0.06 {
        let who = super::describe(w, i);
        post(
            w,
            d,
            Some(o.team),
            Some(i),
            Loudness::Medium,
            Kind::Signing,
            format!(
                "{who} signs an extension: {}, {}.",
                count(o.years, "year"),
                crate::numbers::money(apy * o.years as f64)
            ),
        );
    }
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(w, i, "extended", ""));
    }
}

/// Holding out or holding in (topic 3 question 4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Hold {
    #[default]
    None,
    /// At camp but not practising (Brandon Aiyuk 2024).
    In,
    /// Away from the team (CeeDee Lamb 2024).
    Out,
}

/// Camp report day (A4) and each check after: a star paid well under his
/// market weighs how underpaid he is, years left, his leverage (age, the
/// team's need), the fines and his personality. Since the 2020 CBA a
/// player on his rookie deal can't have camp fines forgiven, so most hold
/// in. Each later check a holdout either gets his deal (extension talks),
/// gives in (likelier every week, and in season he misses games), or asks
/// for a trade.
pub(crate) fn holdouts(w: &mut World, d: Date, report_day: bool) {
    let year = w.year;
    let pros: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.held() && c.status == Status::Roster))
        .collect();
    for i in pros {
        let c = w.people[i].pro.as_ref().unwrap();
        let t = c.team.unwrap();
        let hold = c.hold;
        if report_day && hold == Hold::None {
            let Some(k) = c.contract.as_ref() else { continue };
            let seasons = c.seasons.iter().filter(|s| s.games > 0).count();
            let view = market_grade(w, w.people[i].player.position, consensus(w, i));
            let market = market_price(w, w.people[i].player.position, view, c.credited, w.people[i].player.age);
            let under = market / k.apy().max(1.0);
            // Stars only, far under their market (real: a handful a year,
            // Aiyuk and Lamb in 2024).
            if view < 85.0 || under < 2.0 || seasons < 3 || crate::world::people::just_signed(w, i) {
                continue;
            }
            let g = goals(w, i);
            let age = w.people[i].player.age;
            let leverage = if age <= 29 { 1.0 } else { 0.6 };
            let mood = w.people[i].mood as f64;
            let push = g.greed * (under / 3.0).min(1.0) * leverage - 0.3 * g.loyalty * c.trust + 0.1 * g.temper
                    - 0.15 * mood
                    // His word to you that he'd be there.
                    - crate::training::word::field::ready_to_report(w, i, d);
            if push < 0.3 {
                continue;
            }
            let rookie = k.kind == money::Kind::Rookie;
            let paid = k.apy();
            // From the 2011 CBA a club can't waive a rookie-deal holdout's fines, so a star
            // on his rookie deal shows up and holds in far more often (minor bug 160).
            let out = if year >= 2011 && rookie { push > 0.55 } else { push > 0.4 };
            let name = w.nfl[t].name;
            let p = &mut w.people[i];
            let c = p.pro.as_mut().unwrap();
            c.hold = if out { Hold::Out } else { Hold::In };
            let row = p.row_age();
            p.note(format!(
                "{} the {} camp at {row}, wanting a new deal (paid {} against a market near {}).",
                if out { "Held out of" } else { "Held in at" },
                super::possessive(name),
                crate::numbers::money(paid),
                crate::numbers::money(market)
            ));
            let my = w.market.year_mut(year);
            if out {
                my.holdouts += 1
            } else {
                my.holdins += 1
            }
            let who = super::describe(w, i);
            post(
                w,
                d,
                Some(t),
                Some(i),
                Loudness::Medium,
                Kind::News,
                format!("{who} {} for a new contract.", if out { "holds out" } else { "holds in" }),
            );
            continue;
        }
        if hold == Hold::None || report_day {
            continue;
        }
        // A week later: he gives in, more likely the longer it runs and
        // once games are missed (fines, a lost accrued season).
        let since = d.days_to(w.dates.veterans_report).abs() as f64 / 7.0;
        let in_season = d >= w.dates.nfl_kickoff;
        let give = clamp(0.08 + 0.05 * since + if in_season { 0.15 } else { 0.0 }, 0.0, 0.9);
        let id = w.people[i].player.id as u64;
        if key_uniform(0x601D ^ d.0 as u64, id) < give {
            let p = &mut w.people[i];
            p.pro.as_mut().unwrap().hold = Hold::None;
            let age = p.row_age();
            p.note(format!(
                "Ended his {} at {age} without a new deal.",
                if hold == Hold::Out { "holdout" } else { "hold-in" }
            ));
        } else if hold == Hold::Out {
            let c = w.people[i].pro.as_mut().unwrap();
            c.sharpness = clamp(c.sharpness - 0.04, 0.5, 1.0);
            // A rebuilding team or a broken relationship: he asks out.
            if (w.clubs[t].office.mode == Mode::Rebuild || c.trust < 0.5) && !c.wants_out {
                super::asks::open(w, i, d, super::asks::Reason::Pay, true);
            }
        }
    }
}

/// A promise of a starting job (topic 4 question 2), checked in week 1: a
/// broken one costs his trust in the team and his agent's goodwill toward it.
pub(crate) fn check_promises(w: &mut World) {
    let year = w.year;
    for i in 0..w.people.len() {
        let Some((t, y)) = w.people[i].pro.as_ref().and_then(|c| c.promise) else { continue };
        if y != year {
            continue;
        }
        // Judged on his starts in the club's first 4 games, 3 of every 4
        // he was healthy for (the promises design, question 3; lane P1),
        // not the week 1 chart he never sees.
        let starts = crate::world::folk::promise::nfl_start_kept(w, i, t).unwrap_or(true);
        let here = w.people[i].pro.as_ref().unwrap().team == Some(t);
        let agent = w.people[i].pro.as_ref().unwrap().agent;
        let c = w.people[i].pro.as_mut().unwrap();
        c.promise = None;
        if starts || !here {
            continue;
        }
        c.trust = clamp(c.trust - 0.3, 0.0, 1.0);
        if let Some(a) = agent {
            w.market.agents[a].rel[t] = clamp(w.market.agents[a].rel[t] - 0.1, -1.0, 1.0);
        }
        w.market.year_mut(year).promises_broken += 1;
        let name = w.nfl[t].name;
        let p = &mut w.people[i];
        let age = p.row_age();
        p.note(format!("The {name} broke their promise of a starting job at {age}."));
    }
}

// --- The cap -----------------------------------------------------------------------------------------------

/// Getting under the cap before the league year (topic 7 styles): first the
/// men the club's coaches would release (`plan_cuts`), then the
/// restructures (a GM with the Saints' habit does them every year, with
/// void years from 2016), then the cap casualties: players whose cap saving
/// is worth more than what they bring, cut before their roster bonus is
/// due (A1). From 2006 up to two releases a year can be designated post-June
/// 1, splitting the dead money (A2; proposed, not confirmed start year).
/// Each team keeps room for its rookies and, if contending, for the market.
/// On opening day (`before_league_year` false) every contract counts, not
/// just the top 51, and a team only has to get under (real rule).
pub(crate) fn cap_moves(w: &mut World, d: Date, before_league_year: bool) {
    let year = w.year;
    if !money::cap_books(year) {
        return;
    }
    // Every club plans its spring against the league as it stood that
    // morning (`LevelMarks::nfl`): read club by club, the marks would sink
    // with each club's releases.
    let marks = LevelMarks::nfl(w);
    for t in 0..w.clubs.len() {
        // Your cap is yours until the league year opens, when the league makes
        // every club get under (`under_the_cap`: your cap manager then does
        // what it takes). Sandbox mode's cap switch keeps your club over it
        // all year.
        if !super::super::franchise::active_in(w, t, year) || fo::cap_lifted(w, t) {
            continue;
        }
        if before_league_year && fo::yours(w, t, Duty::Cap) {
            let over = -super::cap_room(w, t, year);
            if over > 0.0 && money::capped(year) {
                let text = format!(
                    "You are {} over the cap. Every club must be under it when the league year opens on {}. Whatever is still missing that night your cap manager finds for you: restructures first, then cuts.",
                    fo::dollars(over),
                    crate::calendar::date_words(w.dates.league_year.date),
                );
                fo::tell_about(w, d, text, false, &[]);
            }
            continue;
        }
        clear_room(w, t, d, before_league_year, 0.0, true, Some(&marks));
    }
}

/// The league holds every club to the cap from the first day of the league
/// year (real: no club may be over it for a day). What a club decides it has
/// checked against its room; what it can't choose the day of, a man who
/// retires on it or its draft class signing, can still put it over, and then
/// it finds the room the same night, as on opening day: any deal turned into a
/// bonus, then cuts. Your club too, by your cap manager, since the league
/// won't wait; only sandbox mode's switch lifts it. From the first game
/// `cap_moves` and the season's own moves keep it.
pub(crate) fn under_the_cap(w: &mut World, d: Date) -> bool {
    let year = w.year;
    if !money::capped(year) || d < w.dates.league_year.date || d >= w.dates.nfl_kickoff {
        return false;
    }
    let mut moved = false;
    for t in 0..w.clubs.len() {
        let room = super::cap_room(w, t, year);
        if room >= 0.0 || !super::super::franchise::active_in(w, t, year) || fo::cap_lifted(w, t) {
            continue;
        }
        // Under the league's line, not the club's own reserve.
        let extra = space(w, t, year) - room;
        clear_room(w, t, d, false, extra, true, None);
        moved = true;
    }
    moved
}

/// What a deal puts on a later league year's books: its hit while it
/// runs, and the year after its last, the void-year bonus that lands then
/// (as `payroll` counts it).
fn next_year_charge(k: &money::Contract, y: i32) -> f64 {
    let last = k.last_year();
    if last >= y {
        k.cap_hit(y)
    } else if last + 1 == y {
        k.years.iter().filter(|x| x.year >= y).map(|x| x.proration).sum()
    } else {
        0.0
    }
}

/// The room a club wants free before a league year opens, as a share of
/// that year's cap: for its draft class (about 4.5%) and the market, a
/// contender more (proposed, not confirmed: 3% and 6% on top).
fn spring_room(mode: Mode) -> f64 {
    0.075 + if mode == Mode::Contend { 0.03 } else { 0.0 }
}

/// The most next year's books may hold once a spring restructure has
/// pushed money into them. A club knows what next spring will ask of it:
/// the same room before the league year (`spring_room`), the season's
/// reserve and at least a minimum deal for every place among its 51 not
/// yet under contract. A GM who never borrows leaves all of it free; the
/// more he has the Saints' habit (`Gm::restructures`), the less he leaves,
/// down to none, when he fills next year's cap to the brim (sizes
/// proposed, not confirmed). Before, every GM filled it, so each spring
/// opened short, the same men were restructured again, and a club ended
/// with half its cap or more in dead money: one in a test world had to
/// get under on opening day 2021 and couldn't.
pub(crate) fn next_books_limit(w: &World, t: usize, habit: f64) -> f64 {
    books_limit(w, t, w.year + 1, habit)
}

/// [`next_books_limit`] for the books of league year `next`.
fn books_limit(w: &World, t: usize, next: i32, habit: f64) -> f64 {
    let cap = money::price_cap(next);
    let o = &w.clubs[t].office;
    let open = super::open_places(w, t, next) as f64 * money::minimum(next, 0);
    let needs = cap * spring_room(o.mode) + super::season_reserve(w, next) + open;
    cap - needs * (1.0 - habit.clamp(0.0, 1.0))
}

/// The men whose salary a club would turn into a bonus, the biggest base
/// first: in the spring its core's, on opening day any deal's. `word` is
/// what the coaches said (`super::coaches_word`): nobody they would release.
/// `year` is the league year whose salaries turn.
fn restructurable(
    w: &World,
    t: usize,
    year: i32,
    spring: bool,
    word: &std::collections::HashMap<usize, f64>,
    voids: u32,
) -> Vec<(usize, f64)> {
    let mut core: Vec<(usize, f64)> = w.clubs[t]
        .roster
        .iter()
        .filter_map(|&i| {
            let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
            let y = k.year(year)?;
            // On opening day any deal will do.
            let core =
                spring && y.base > money::minimum(year, 4) * 3.0 && grade(w, t, i) >= 74.0 && !word.contains_key(&i);
            let any = !spring && y.base > money::minimum(year, 4) * 2.0;
            let spreads = k.last_year() > year || voids > 0;
            let leaving = super::handshake::spoken(w, w.people[i].player.id);
            // A rookie deal the rules hold shut can't be reworked either.
            let shut = super::reopen::barred(w, k).is_some();
            (k.team == t && !leaving && spreads && !shut && (core || any)).then_some((i, y.base))
        })
        .collect();
    core.sort_by(|a, b| b.1.same_cmp(&a.1));
    core
}

/// What a spring restructure of man `i`'s deal saves in league year `year`
/// and what it pushes into the next one's books, when his later years can
/// carry it and that year has `left` free for it (`clear_room` says why);
/// None when not.
#[allow(clippy::too_many_arguments)]
fn carries(
    w: &World,
    t: usize,
    i: usize,
    year: i32,
    keep: f64,
    voids: u32,
    habit: f64,
    left: f64,
) -> Option<(f64, f64)> {
    let next = year + 1;
    let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
    let mut trial = k.clone();
    let saved = money::restructure(&mut trial, year, keep, voids);
    if trial
        .years
        .iter()
        .any(|y| y.year > year && trial.cap_hit(y.year) > money::price_cap(y.year) * money::CAP_HIT_MAX)
    {
        return None;
    }
    // A man under contract next year must still be worth the hit it leaves
    // him then, a year older: a club doesn't borrow against a deal it will
    // want out of (the more habit, the less it asks).
    if k.last_year() >= next {
        let (_, walk) = worth_heard(w, t, i, 0.0);
        let p = &w.people[i].player;
        let ahead = (next - w.year) as u32;
        let later = walk * decline(p.position, p.age + ahead) / decline(p.position, p.age) * money::price_cap(next)
            / money::price_cap(w.year);
        if trial.cap_hit(next) * (1.0 - habit) > later {
            return None;
        }
    }
    let pushed = next_year_charge(&trial, next) - next_year_charge(k, next);
    (pushed <= 0.0 || pushed <= left).then_some((saved, pushed))
}

/// The room club `t` could make in league year `year` by restructuring as it
/// does in the spring (`clear_room`), without filling the next year's books
/// (`next_books_limit`), a deal that takes `taken` of them signed beside it
/// and the men `gone` left alone: what a signing can count on (`late::reach`)
/// and a trade (`trades::finds_room`), which after the deadline counts from
/// next year.
pub(crate) fn borrowable(w: &World, t: usize, year: i32, taken: f64, gone: &[usize]) -> f64 {
    if !money::cap_books(year) {
        return 0.0;
    }
    let habit = w.clubs[t].office.gm.restructures;
    let voids = spring_voids(year, habit);
    let mut left = books_limit(w, t, year + 1, habit) - payroll(w, t, year + 1) - agreed(w, t, year + 1) - taken;
    let mut room = 0.0;
    for (i, _) in restructurable(w, t, year, true, &Default::default(), voids) {
        if gone.contains(&i) {
            continue;
        }
        if let Some((saved, pushed)) = carries(w, t, i, year, money::minimum(year, 4), voids, habit, left) {
            room += saved;
            left -= pushed;
        }
    }
    room
}

/// The void years a GM adds to a spring restructure (from 2016, with the
/// habit).
fn spring_voids(year: i32, habit: f64) -> u32 {
    if year >= 2016 && habit > 0.5 { 2 } else { 0 }
}

/// Restructures `short` of room at club `t` for a signing, as
/// it does in the spring (`clear_room`), cutting nobody.
pub(crate) fn restructure_for(w: &mut World, t: usize, d: Date, short: f64) {
    let target = money::price_cap(w.year) * spring_room(w.clubs[t].office.mode);
    let extra = short + space(w, t, w.year) - target;
    clear_room(w, t, d, true, extra, false, None);
}

/// One team's cap moves (see `cap_moves`), clearing `extra` on top of its
/// usual target: the price of a tag it means to place (trial 7 finding 6)
/// or of a player it must sign. Without `cuts` it only restructures, and
/// only what is missing.
/// Returns the room still missing. `marks` are the league's marks as a
/// pass over every club read them when it began (None reads them now).
///
/// The front office hears its coaches' calls first (logic lane L4, staff
/// urgency spec 5), as real ones start the spring from their end-of-season
/// evaluations: before the league year an AI club lets go of the men its
/// coaches would release when the release pays (`plan_cuts`), room or no
/// room; it pushes none of their money into later years; and whenever it
/// cuts for room, it weighs each man as it hears them (`worth_heard`).
/// At your club the calls are yours (the roster meeting before free
/// agency): your cap manager only hears them when he must find room.
pub(crate) fn clear_room(
    w: &mut World,
    t: usize,
    d: Date,
    before_league_year: bool,
    extra: f64,
    cuts: bool,
    marks: Option<&LevelMarks>,
) -> f64 {
    make_room(w, t, d, before_league_year, extra, cuts, false, marks)
}

/// [`clear_room`], for a man the club can't replace when `must`: it then
/// borrows from later years whatever is still missing, past its GM's habit.
#[allow(clippy::too_many_arguments)]
fn make_room(
    w: &mut World,
    t: usize,
    d: Date,
    before_league_year: bool,
    extra: f64,
    cuts: bool,
    must: bool,
    marks: Option<&LevelMarks>,
) -> f64 {
    let year = w.year;
    let cap = money::price_cap(year);
    let o = &w.clubs[t].office;
    let target = if before_league_year { cap * spring_room(o.mode) } else { 0.0 };
    let habit = if before_league_year { o.gm.restructures } else { 0.0 };
    let mut short = target + extra - space(w, t, year);
    // Void years (from 2016) let even a deal in its last year spread a
    // bonus: a GM with the habit uses them, and any GM who must get
    // under on opening day.
    let voids = if before_league_year { spring_voids(year, habit) } else { u32::from(year >= 2016) * 2 };
    // Your club's moves, told to you (lane 10): what was done for you.
    let mine = fo::club(w) == Some(t);
    let mut told: Vec<(usize, String)> = Vec::new();
    // The coaches' calls, heard when the club plans its spring or must
    // find room (a man they would release reads `COACHES_RELEASE` lower,
    // more where the head coach has the final say).
    let word =
        if before_league_year || (cuts && short > 0.0) { super::coaches_word(w, t, marks) } else { Default::default() };
    // From June 1 a release splits its dead money by itself (real).
    let split = super::after_june1(w, d);
    let mut june1 = 0;
    // The men not in the plans go first, room or no room: an AI club
    // doesn't carry a man its coaches would release on money it can spend
    // in free agency.
    if before_league_year && cuts && !mine {
        for (i, save) in plan_cuts(w, t, d, &word, split) {
            short -= let_go(w, t, i, d, save, split, &mut june1, Cut::Plans, mine, &mut told);
        }
    }
    // Then the money he no longer earns: before the league year a GM cuts
    // the men worth little more than their hit for his share of what is
    // missing, and borrows only the rest from later years. A GM who never
    // restructures finds all of it that way first, one with the Saints'
    // habit none (proposed, not confirmed). Before, every GM borrowed all
    // he could and cut last, so the same men were restructured spring after
    // spring until their dead money was a third of the cap or more.
    if before_league_year && cuts && short > 0.0 {
        let borrows = short * habit;
        for (i, save, thin) in casualties(w, t, d, true, &word, split, &[]) {
            if short <= borrows {
                break;
            }
            if thin {
                short -= let_go(w, t, i, d, save, split, &mut june1, Cut::Cap, mine, &mut told);
            }
        }
    }
    // Restructures, biggest base salaries of the core first. Before the
    // league year nobody the coaches would release: a club doesn't push
    // money into later years for a man it means to let go.
    let mut done = 0;
    let mut kept = Vec::new();
    // Next year's books: its contracts, the void years that land then and
    // its dead money.
    let next = year + 1;
    let mut books_next = if before_league_year { payroll(w, t, next) } else { 0.0 };
    // First as far as its GM's habit goes. A club still over the cap, or
    // short of the room for a man it can't replace, then borrows all its
    // later books can carry before it lets go of anyone worth his deal.
    for pressed in [false, true] {
        let over = short > target + extra;
        if pressed && !(before_league_year && cuts && (must && short > 0.0 || over)) {
            break;
        }
        let habit = if pressed { 1.0 } else { habit };
        let voids = if pressed { spring_voids(year, habit) } else { voids };
        let enough = if pressed && !must { target + extra } else { 0.0 };
        let most_next = if before_league_year { next_books_limit(w, t, habit) } else { 0.0 };
        let core = restructurable(w, t, year, before_league_year, &word, voids);
        for (i, _) in core {
            if short <= enough && !(!pressed && cuts && habit > 0.7 && done < 2) {
                break;
            }
            let keep = money::minimum(year, 4);
            // Before the league year a club converts only what its later books
            // can carry: no later year's hit past `money::CAP_HIT_MAX` of that
            // year's cap (trial 9 finding 6: restructures stacked hits to 37%),
            // and no more pushed into next year than its books can take beside
            // what that spring will need (`next_books_limit`). A club already
            // past that cuts instead (real:
            // a team in cap trouble eats dead money now rather than push more
            // forward). Without it a club restructured into void years every
            // February until they landed at once: $206M of dead money, 74% of
            // the cap, in a test world. On opening day it must get under
            // whatever it costs.
            if before_league_year {
                let left = most_next - books_next;
                let Some((_, pushed)) = carries(w, t, i, year, keep, voids, habit, left) else { continue };
                books_next += pushed;
            }
            let saved = {
                let k = w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap();
                money::restructure(k, year, keep, voids)
            };
            if saved > 0.0 {
                short -= saved;
                done += 1;
                kept.push(i);
                w.market.year_mut(year).restructures += 1;
                let p = &mut w.people[i];
                let age = p.row_age();
                p.note(format!(
                    "Restructured at {age}: {} of salary turned into bonus to clear cap room.",
                    crate::numbers::money(saved)
                ));
                if mine {
                    told.push((i, format!("restructured {} ({} of room)", p.name, crate::numbers::money(saved))));
                }
                let nm = p.name.clone();
                fo::report::club(
                    w,
                    t,
                    Duty::Cap,
                    Some(i),
                    format!("Restructured {nm}'s deal"),
                    "to keep room for the draft class and the market".to_string(),
                    fo::report::Door::to("fo_cap", "Take cap moves back"),
                );
            }
        }
    }
    if short <= 0.0 || !cuts {
        tell_cap_moves(w, d, before_league_year, cuts, &told);
        return short;
    }
    // Cap casualties for whatever is still missing. A player just
    // restructured stays: the team kept him on purpose.
    for (i, save, thin) in casualties(w, t, d, before_league_year, &word, split, &kept) {
        if short <= 0.0 {
            break;
        }
        // A player worth his deal goes only while the team is over the cap.
        if before_league_year && !thin && short <= target {
            continue;
        }
        short -= let_go(w, t, i, d, save, split, &mut june1, Cut::Cap, mine, &mut told);
    }
    tell_cap_moves(w, d, before_league_year, cuts, &told);
    short
}

/// The men a club could cut for room, the most cap saved for the least
/// lost first, each weighed as the club hears its coaches: who he is, what
/// his release saves and whether he is worth little more than his hit
/// (`thin`). A team over the cap itself must get under by the new league
/// year (real), so then any player can go. `kept` are the men it won't cut.
fn casualties(
    w: &World,
    t: usize,
    d: Date,
    before_league_year: bool,
    word: &std::collections::HashMap<usize, f64>,
    split: bool,
    kept: &[usize],
) -> Vec<(usize, f64, bool)> {
    let year = w.year;
    let over = space(w, t, year) < 0.0;
    let next = super::next_in(w, t, year);
    let mut cuts: Vec<(usize, f64, f64, f64, bool)> = w.clubs[t]
        .roster
        .iter()
        .filter_map(|&i| {
            let c = w.people[i].pro.as_ref()?;
            let k = c.contract.as_ref()?;
            if k.team != t || w.clubs[t].office.owner.pet == Some(i) || kept.contains(&i) {
                return None;
            }
            // He is on his way to another club.
            if super::handshake::spoken(w, w.people[i].player.id) {
                return None;
            }
            // A deal signed this league year stays before it opens: a team
            // doesn't guarantee a player money in February to cut him in
            // March (real; it restructures or cuts someone else).
            if before_league_year && k.signed >= year {
                return None;
            }
            let save = if_cut(w, i, d, split)?.saves;
            // In the offseason only the 51 biggest hits count, so a release
            // makes the room it saves less the hit that comes in for him
            // (`room_made`); on opening day every contract counts.
            let room = room_made(save, k.cap_hit(year), next);
            let (_, walk) = worth_heard(w, t, i, word.get(&i).copied().unwrap_or(0.0));
            // What he costs is what his release would save: his dead money
            // is spent either way.
            let surplus = walk - save;
            // Before the league year only players worth little more than
            // their hit go (real: about 100-150 cap casualties a year);
            // on opening day a team must get under whatever it costs.
            let thin = thin(surplus, save);
            // On opening day any saving counts: the hard cap is absolute.
            let worth_it =
                if before_league_year { room > money::minimum(year, 4) && (thin || over) } else { room > 0.0 };
            worth_it.then_some((i, save, room, surplus, thin))
        })
        .collect();
    cuts.sort_by(|a, b| (a.3 - a.2).same_cmp(&(b.3 - b.2)));
    cuts.into_iter().map(|c| (c.0, c.1, c.4)).collect()
}

/// A man worth little more to the club than his release would save (his
/// walk-away price under 1.2 times it): before the league year only such a man is cut for
/// room unless the club is over the cap, or let go for the plans.
fn thin(surplus: f64, save: f64) -> bool {
    surplus < 0.2 * save
}

/// Why the club's cap moves let a man go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cut {
    /// To clear room: a cap casualty.
    Cap,
    /// Not in his coaches' plans (`plan_cuts`).
    Plans,
    /// He asked out and no club would trade for his deal (`no_taker`).
    Asked,
}

/// The men an AI club lets go before the league year because they aren't
/// in its coaches' plans (logic lane L4, staff urgency spec 5), with what
/// each release saves, the most saved for the least lost first. Real
/// front offices decide their spring releases from the end-of-season
/// evaluations: a veteran the coaches won't keep goes before his roster
/// bonus and next year's guarantees come due and before free agency, when
/// the release saves money, whether or not the club needs the room, while
/// a cheap one stays to compete in camp. So a man goes when his coaches
/// would release him (he won't reach the NFL mark for his job before his
/// deal is up, `roster_call`), the front office that hears them still
/// finds him worth little more than his hit (`thin` on `worth_heard`: the
/// GM's own leans, his sunk cost and loyalty, can keep him), and the
/// release makes more than a veteran's minimum of room on the club's
/// offseason books (`room_made`: only the 51 biggest hits count then, so a
/// cheap depth man frees nothing and stays for camp, where the cutdown
/// hears the same calls).
/// The owner's pet and a deal signed this league year stay, as they do
/// for room.
pub(crate) fn plan_cuts(
    w: &World,
    t: usize,
    d: Date,
    word: &std::collections::HashMap<usize, f64>,
    split: bool,
) -> Vec<(usize, f64)> {
    let year = w.year;
    let next = super::next_in(w, t, year);
    let mut out: Vec<(usize, f64, f64, f64)> = word
        .iter()
        .filter_map(|(&i, &said)| {
            let c = w.people[i].pro.as_ref()?;
            let k = c.contract.as_ref()?;
            let leaving = super::handshake::spoken(w, w.people[i].player.id);
            let pet = w.clubs[t].office.owner.pet == Some(i);
            if k.team != t || c.team != Some(t) || pet || leaving || k.signed >= year {
                return None;
            }
            let save = if_cut(w, i, d, split)?.saves;
            let hit = k.cap_hit(year);
            let room = room_made(save, hit, next);
            let (_, walk) = worth_heard(w, t, i, said);
            let surplus = walk - save;
            (room > money::minimum(year, 4) && thin(surplus, save)).then_some((i, save, room, surplus))
        })
        .collect();
    // The calls come as a map: the order is the cap casualties' own, with
    // the man's place in the world breaking ties, so a seed plays the same.
    out.sort_by(|a, b| (a.3 - a.2).same_cmp(&(b.3 - b.2)).then(a.0.cmp(&b.0)));
    out.into_iter().map(|x| (x.0, x.1)).collect()
}

/// The room a release makes on the club's books today: what it saves on
/// his deal (`save`, his hit less his dead money) less the hit that takes
/// his place, which in the offseason is the 52nd biggest for a man among
/// the 51 that count and all of his own for a man outside them
/// (`pro::next_in`). A cheap man near the bottom of a 90-man roster frees
/// nothing in March, so a club keeps him for camp, as real ones do.
pub(crate) fn room_made(save: f64, hit: f64, next: f64) -> f64 {
    save - hit.min(next)
}

/// One release in the club's cap moves: the June 1 designation when it
/// splits a big charge (A2, up to two a pass), the line to you when it is
/// your club, the act in your staff's report, the release and the
/// market's count. Returns the room it made on the club's books (the
/// offseason's 51 that count, its dead money and the split read as they
/// stand after it).
#[allow(clippy::too_many_arguments)]
fn let_go(
    w: &mut World,
    t: usize,
    i: usize,
    d: Date,
    save: f64,
    split: bool,
    june1: &mut u32,
    why: Cut,
    mine: bool,
    told: &mut Vec<(usize, String)>,
) -> f64 {
    let year = w.year;
    let before = space(w, t, year);
    let now = if_cut(w, i, d, false).unwrap_or_default().now;
    let designate = !split && year >= 2006 && *june1 < 2 && now > save * 0.5;
    let saved = if designate { if_cut(w, i, d, true).unwrap_or_default().saves } else { save };
    let (kind, report) = match why {
        Cut::Cap => ("a cap casualty", "a cap casualty: {read}, and the room is worth more"),
        Cut::Plans => ("not in his coaches' plans", "not in the coaches' plans: {read}, and his release saves room"),
        Cut::Asked => (
            "after a trade request no club would meet",
            "he asked out and no club would trade for his deal: {read}, and his release saves room",
        ),
    };
    if mine {
        let cut = if_cut(w, i, d, designate).unwrap_or_default();
        let (dead, next) = (cut.now, cut.later);
        let name = &w.people[i].name;
        let mut line = format!("released {name}, {kind} ({} saved", crate::numbers::money(saved));
        if dead >= 0.05e6 {
            line += &format!(", {} dead", crate::numbers::money(dead));
        }
        if next >= 0.05e6 {
            line += &format!(" and {} next year after 1 June", crate::numbers::money(next));
        }
        line.push(')');
        told.push((i, line));
    }
    {
        let nm = w.people[i].name.clone();
        let why = report.replace("{read}", &fo::report::read_words(w, i));
        fo::report::club(
            w,
            t,
            Duty::Cap,
            Some(i),
            format!("Released {nm}"),
            why,
            fo::report::Door::to("fo_cap", "Take cap moves back"),
        );
    }
    super::club_lets_go(w, i);
    let reason = if designate { format!("{kind}, designated post-June 1") } else { kind.to_string() };
    let cause = if why == Cut::Cap { DeadWhy::CapCut } else { DeadWhy::Released };
    release_with(w, i, d, &reason, designate, true, cause);
    if designate {
        *june1 += 1;
        w.market.year_mut(year).june1 += 1;
    }
    match why {
        Cut::Cap => w.market.year_mut(year).cap_cuts += 1,
        Cut::Plans => w.market.year_mut(year).plan_cuts += 1,
        Cut::Asked => w.market.year_mut(year).asks_released += 1,
    }
    space(w, t, year) - before
}

/// A man with permission to find a trade whose deal no club wants: his club
/// releases him when he isn't worth his hit to it (`thin`) and the release
/// makes real room, the test its spring releases use. Whether it did.
pub(crate) fn no_taker(w: &mut World, t: usize, i: usize, d: Date) -> bool {
    let year = w.year;
    let split = super::after_june1(w, d);
    let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).filter(|k| k.team == t) else {
        return false;
    };
    let hit = k.cap_hit(year);
    let save = if_cut(w, i, d, split).map_or(0.0, |x| x.saves);
    let room = room_made(save, hit, super::next_in(w, t, year));
    if room <= money::minimum(year, 4) || !thin(worth(w, t, i).1 - save, save) {
        return false;
    }
    let_go(w, t, i, d, save, split, &mut 0, Cut::Asked, false, &mut Vec::new());
    true
}

/// One line to your inbox for the moves your cap manager made on your club
/// (lane 10), every player named a link.
fn tell_cap_moves(w: &mut World, d: Date, before_league_year: bool, cuts: bool, told: &[(usize, String)]) {
    if told.is_empty() {
        return;
    }
    let mut list: Vec<&str> = told.iter().map(|(_, s)| s.as_str()).collect();
    let last = if list.len() > 1 { list.pop() } else { None };
    let mut moves = list.join(", ");
    if let Some(l) = last {
        moves = format!("{moves} and {l}");
    }
    let who: Vec<usize> = told.iter().map(|(i, _)| *i).collect();
    let text = if before_league_year {
        format!(
            "Your cap manager {moves}, to keep room for the draft class and the market. Cap moves are with your staff; take them back on your front office page."
        )
    } else if d == w.dates.nfl_kickoff {
        format!(
            "From the first game every contract counts against the cap, not only the top 51: your cap manager {moves} to get under it."
        )
    } else if cuts {
        format!(
            "You were over the cap, and the league allows no club over it from the first day of the league year: your cap manager {moves} to get under it."
        )
    } else {
        format!("Your cap manager {moves}, to make room to sign a player the roster needs.")
    };
    fo::tell_about(w, d, text, false, &who);
}

// --- After the season: reserve/future deals --------------------------------------------------------------------

/// Reserve/future deals (January, from the day after a team's last game):
/// practice squad players the team still wants and a few young players off
/// the street sign one-year minimum deals for next season; the rest of the
/// squad is let go (real: practice squad deals end with the season).
pub(crate) fn futures(w: &mut World, d: Date, teams: &[usize]) {
    let year = w.year;
    for &t in teams {
        let squad: Vec<usize> = w.clubs[t]
            .roster
            .iter()
            .copied()
            .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::PracticeSquad))
            .collect();
        let mut signed = 0;
        for i in squad {
            let keep = super::camp_jobs::future_room(w, t, i, year + 1)
                && grade(w, t, i) + character::stays(w, t, i) >= 58.0
                && w.people[i].player.age <= 28;
            if keep {
                future_deal(w, i, t, year, d);
                signed += 1;
            } else {
                release_with(w, i, d, "his practice squad deal ended", false, false, DeadWhy::Released);
            }
        }
        // Young players off the street to the 90 (proposed: up to about a dozen a team).
        let mut street: Vec<(usize, f64)> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.stage == Stage::Pro
                    && p.player.age <= 27
                    && p.pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent && !c.on_waivers)
            })
            .map(|i| (i, grade(w, t, i) + character::stays(w, t, i)))
            .filter(|x| x.1 >= 60.0)
            .collect();
        street.sort_by(|a, b| b.1.same_cmp(&a.1));
        for (i, _) in street.into_iter().take(12usize.saturating_sub(signed).min(4)) {
            if super::camp_jobs::future_room(w, t, i, year + 1)
                && w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent)
            {
                let c = w.people[i].pro.as_mut().unwrap();
                c.team = None;
                future_deal(w, i, t, year, d);
            }
        }
    }
}

fn future_deal(w: &mut World, i: usize, t: usize, year: i32, d: Date) {
    // His squad season is paid: it stays on this year's books.
    super::pay::replaced(w, i, d);
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    let deal =
        money::build(t, money::Kind::Future, year + 1, &money::Terms::flat(1, money::minimum(year + 1, credited)));
    let name = w.nfl[t].name;
    let p = &mut w.people[i];
    let c = p.pro.as_mut().unwrap();
    let new = c.team != Some(t);
    c.team = Some(t);
    c.status = Status::Roster;
    c.contract = Some(deal);
    if new {
        c.teams.push(t);
        c.new_team = true;
        w.clubs[t].roster.push(i);
    }
    let age = p.row_age();
    p.note(format!("Signed a reserve/future deal with the {name} at {age}."));
    w.market.year_mut(year).futures += 1;
}

// --- Waivers -------------------------------------------------------------------------------------------------------

/// Credited seasons that make a veteran vested: he skips waivers (the
/// Calendar's note on the waiver run says the same number).
pub const VESTED_SEASONS: u32 = 4;

/// Whether a released player goes on waivers (real, NFL Football
/// Operations' waiver overview): a vested veteran has four or more
/// seasons of pension credit (credited seasons) and skips waivers until
/// the trade deadline; from then to the end of the regular season every
/// player goes through them. Under four credited seasons always. A
/// practice squad player never does: let go, he is a free agent at once.
pub fn waivable(w: &World, i: usize, d: Date) -> bool {
    if w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::PracticeSquad) {
        return false;
    }
    let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
    credited < VESTED_SEASONS || (d > w.dates.trade_deadline.date && d < w.dates.black_monday)
}

/// The waiver claims (each day at 4pm, real): teams in waiver order (last
/// season's draft order until week 3, then this season's standings) claim
/// a player they see as an upgrade at his position and take over his
/// contract; a claiming team at its limit lets its worst player there go.
pub(crate) fn claims(w: &mut World, d: Date) {
    if !std::mem::take(&mut w.market.waivers) {
        return;
    }
    let year = w.year;
    let mut list: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.on_waivers)).collect();
    // In a career a player waived today waits a day on the wire, as the
    // real claim period does, so you can see him and claim (lane 10).
    let held = fo::roster::held_on_wire(w, d);
    if !held.is_empty() {
        list.retain(|&i| !held.contains(&w.people[i].player.id));
        w.market.waivers = true;
    }
    if list.is_empty() {
        return;
    }
    let order = waiver_order(w, d);
    let limit = super::roster_limit(w, d);
    let mut list: Vec<(usize, f64)> = list.into_iter().map(|i| (i, consensus(w, i))).collect();
    list.sort_by(|a, b| b.1.same_cmp(&a.1));
    for (i, _) in list {
        w.people[i].pro.as_mut().unwrap().on_waivers = false;
        let from = w.people[i].pro.as_ref().unwrap().former;
        let mut claimed = None;
        // The claim you put in yourself is not your staff's act.
        let mut by_you = false;
        // Your staff asked you about him: he waits a day on the wire.
        let mut held = false;
        for &t in &order {
            if Some(t) == from {
                continue;
            }
            // Your claims are yours (lane 10), and stand while your staff
            // works the rest of the wire (SC6).
            if fo::seat_head_club(w, t) {
                if let Some(drop) = fo::roster::seat_claim(w, t, i, limit) {
                    claimed = Some((t, drop));
                    by_you = true;
                    break;
                }
                if fo::yours(w, t, Duty::Waivers) {
                    continue;
                }
            }
            let Some(drop) = club_claim(w, t, i, limit, d) else { continue };
            // Your staff doesn't let a starter or a captain of yours go on
            // its own: it asks you, and holds its claim a day for your word.
            if fo::seat_head_club(w, t)
                && !crate::world::infractions::sitting::stretch(w)
                && let Some(j) = drop
                && (starter(w, t, j) || w.clubs[t].captains.contains(&j))
            {
                if !w.front_office.roster.asked.contains(&w.people[i].player.id) {
                    ask_claim(w, t, i, j, d);
                    held = true;
                    break;
                }
                // You let it lapse: the staff passes on him.
                continue;
            }
            claimed = Some((t, drop));
            break;
        }
        if held {
            continue;
        }
        let Some((t, drop)) = claimed else {
            // He clears waivers: his old team owes what was guaranteed.
            let (term, week) = (release::termination(w, i, d), super::weekly(w, i));
            let c = w.people[i].pro.as_mut().unwrap();
            if let (Some(k), Some(f)) = (c.contract.take(), from) {
                let owed = k.guaranteed_left(year, d);
                w.clubs[f].add_dead(year, owed, w.people[i].player.id, DeadWhy::Waived);
                super::pay::owe(w, i, f, &k, d);
                release::owe(w, i, f, term, week, d);
            }
            // Cut for the club's practice squad: he signs with it.
            if let Some(f) = w.people[i].pro.as_mut().unwrap().squad_for.take() {
                super::squad::sign_cleared(w, f, i, d);
            }
            continue;
        };
        w.people[i].pro.as_mut().unwrap().squad_for = None;
        if let Some(j) = drop {
            super::club_lets_go(w, j);
            release_with(w, j, d, "let go after a waiver claim", false, false, DeadWhy::Released);
            w.people[j].pro.as_mut().unwrap().on_waivers = false;
            crate::world::storylines::decided::gone(
                w,
                crate::world::folk::Team::Nfl(t),
                j,
                crate::world::folk::leaving::Exit::Released,
            );
        }
        let name = w.nfl[t].name;
        let p = &mut w.people[i];
        let c = p.pro.as_mut().unwrap();
        c.team = Some(t);
        c.status = Status::Roster;
        c.teams.push(t);
        c.new_team = true;
        c.weeks_unsigned = 0;
        if let Some(k) = c.contract.as_mut() {
            k.team = t;
        }
        let age = p.row_age();
        p.note(format!("Claimed off waivers by the {name} at {age}."));
        w.clubs[t].roster.push(i);
        if !by_you {
            let (nm, pos) = (w.people[i].name.clone(), w.people[i].player.position.name());
            let mut why = format!("{}, a {pos}", fo::report::read_words(w, i));
            let what = match drop {
                Some(j) => {
                    let (gone, gpos) = (w.people[j].name.clone(), w.people[j].player.position.name());
                    why += &if gpos == pos {
                        format!(", over {gone}: {}", fo::report::read_words(w, j))
                    } else {
                        format!(
                            " for a thin spot; {gone}, a {gpos} with depth behind him: {}",
                            fo::report::read_words(w, j)
                        )
                    };
                    format!("Claimed {nm} off waivers and let {gone} go")
                }
                None => {
                    why += ", into an open place on the 53";
                    format!("Claimed {nm} off waivers")
                }
            };
            fo::report::club_swap(
                w,
                t,
                Duty::Waivers,
                Some(i),
                drop,
                what,
                why,
                fo::report::Door::to("fo_moves", "Take waivers back, or release him"),
            );
        }
        w.market.year_mut(year).waiver_claims += 1;
        // The stories there about his position hear it (sanity check J3).
        crate::world::storylines::decided::joined(
            w,
            crate::world::folk::Team::Nfl(t),
            i,
            crate::world::storylines::decided::How::Claimed,
        );
    }
}

/// How sure a club must be of a man it only saw on tape and in preseason
/// before it claims him: his read less this many of its own read's doubt
/// (`read_doubt`, one standard deviation). Every one of 31 clubs reads a
/// cut man its own way, so the one that reads him highest has usually
/// read him high (the winner's curse); real clubs know the club that cut
/// him saw him every day of camp.
pub const CLAIM_DOUBT: f64 = 1.0;

/// What a man already on the club is worth over an equal one off the
/// wire: he knows the playbook, the calls and the special teams jobs
/// (the practice squad's call-ups give their own man a point, `squad`).
pub const CLAIM_PLAYBOOK: f64 = 2.0;

/// The least a club takes off the wire for a spot short of healthy men
/// (the rule's old floor).
pub const CLAIM_FLOOR: f64 = 60.0;

/// Whether player `j` starts for club `t` at his spot on its depth chart.
fn starter(w: &World, t: usize, j: usize) -> bool {
    let pos = w.people[j].player.position;
    w.clubs[t].depth.get(pos.index()).is_some_and(|l| l.iter().take(depth_slots(pos).starters).any(|&x| x == j))
}

/// A club staff's claim on player `i` on the wire (every AI club's, and
/// yours when your staff holds waivers): Some(the man it lets go, if it
/// must) when it puts one in.
///
/// The claim must beat the man it costs, by what the club can be sure of:
/// its read of the new man less its doubt about him (`CLAIM_DOUBT`)
/// against the man he would push off the 53, who knows the playbook
/// (`CLAIM_PLAYBOOK`), and against the best healthy man on its own squad
/// at the spot, whom it could sign up instead. A spot with too few healthy
/// men on the 53 takes a man worth `CLAIM_FLOOR`, and the man let go comes
/// from a spot with men to spare, so the spot is filled once; a club with
/// no such man doesn't claim. A full 53 counts only the men on it (the
/// practice squad and injured reserve sit outside it), and the man let go
/// must free cap room: a claim never costs a club dead money beyond the
/// release's savings (a 2023 test world's Dolphins let a receiver go five
/// months into a $158M extension for a claim, $109M of dead money).
///
/// Before (the screen gaps read and the front office read, 2026-12-22): a
/// short spot let its own worst man go whatever he was, so the spot stayed
/// short and the next claim let the next man go (47 claims and 15 of the
/// 53 gone at one club on the day after the final cuts, two captains among
/// them); the practice squad made every club full; and any man 2 points
/// over a club's worst at the spot was claimed, 443 to 727 on that day
/// across the league, real 33.
fn club_claim(w: &World, t: usize, i: usize, limit: usize, d: Date) -> Option<Option<usize>> {
    let cost = w.people[i].pro.as_ref().unwrap().contract.as_ref().map_or(0.0, |k| k.cap_hit(w.year));
    club_takes(w, t, i, limit, d, cost)
}

/// The club that would have player `i` on its 53 today at the minimum, the
/// best by its read of him, `but` one: a man one of them wants doesn't sign
/// to a practice squad.
pub(crate) fn wanted(w: &World, i: usize, but: usize) -> Option<usize> {
    let (year, d) = (w.year, w.today);
    let limit = super::roster_limit(w, d);
    let pay = money::minimum(year, w.people[i].pro.as_ref()?.credited) * super::pay::share_left(w, d);
    (0..w.clubs.len())
        .filter(|&t| t != but && crate::world::franchise::active_in(w, t, year))
        .filter(|&t| club_takes(w, t, i, limit, d, pay).is_some())
        .max_by(|&a, &b| grade(w, a, i).same_cmp(&grade(w, b, i)).then(b.cmp(&a)))
}

/// Whether club `t` would put player `i` on its 53 at `cost` on this year's
/// cap, and the man it would let go for him (`club_claim`'s rule).
fn club_takes(w: &World, t: usize, i: usize, limit: usize, d: Date, cost: f64) -> Option<Option<usize>> {
    let year = w.year;
    let pos = w.people[i].player.position;
    if super::camp_jobs::spring_full(w, t, pos) {
        return None;
    }
    let playbook = CLAIM_PLAYBOOK;
    let sure = grade(w, t, i) - CLAIM_DOUBT * super::read_doubt(w, t, i);
    let healthy = |j: usize, s: Status| w.people[j].pro.as_ref().is_some_and(|c| c.status == s && c.out_weeks == 0);
    let at = |p: Position, s: Status| -> Vec<usize> {
        w.clubs[t].roster.iter().copied().filter(|&j| w.people[j].player.position == p && healthy(j, s)).collect()
    };
    let active = at(pos, Status::Roster);
    let short = active.len() < depth_slots(pos).roster;
    let on_53 = super::count(w, t, Status::Roster)
        + if d >= w.dates.league_year.date && d < w.dates.cutdown.date {
            super::count(w, t, Status::Reserve)
        } else {
            0
        };
    let full = on_53 >= limit;
    let saves = |j: usize| {
        w.people[j]
            .pro
            .as_ref()
            .and_then(|c| c.contract.as_ref())
            .filter(|k| k.team == t)
            .and_then(|_| if_cut(w, j, d, super::after_june1(w, d)))
            .map_or(0.0, |x| x.saves)
    };
    // A man let go is owed his guarantee and a veteran his termination pay
    // for nothing: the club weighs it with how he plays and how he works.
    let keeps = |j: usize| grade(w, t, j) + character::stays(w, t, j) + release::costs(w, j, d);
    let worst = |v: &[usize]| v.iter().copied().min_by(|&a, &b| keeps(a).same_cmp(&keeps(b)).then(a.cmp(&b)));
    let drop = {
        // His own squad's best at the spot, whom the club could sign up.
        let squad = at(pos, Status::PracticeSquad).iter().map(|&j| grade(w, t, j) + playbook).fold(f64::MIN, f64::max);
        if sure < squad {
            return None;
        }
        if short {
            if sure < CLAIM_FLOOR {
                return None;
            }
            if full {
                // The man let go comes from a spot with men to spare.
                let spare: Vec<usize> = w.clubs[t]
                    .roster
                    .iter()
                    .copied()
                    .filter(|&j| {
                        let p = w.people[j].player.position;
                        p != pos
                            && healthy(j, Status::Roster)
                            && saves(j) >= -1.0
                            && at(p, Status::Roster).len() > depth_slots(p).roster
                            && sure >= keeps(j) + playbook
                    })
                    .collect();
                Some(worst(&spare)?)
            } else {
                None
            }
        } else {
            let beats = |j: &usize| sure >= grade(w, t, *j) + playbook;
            if !active.iter().any(beats) {
                return None;
            }
            if full {
                // The man he beats goes, if his release frees cap room;
                // else the next worst he beats.
                let v: Vec<usize> =
                    active.iter().copied().filter(|&j| saves(j) >= -1.0 && sure >= keeps(j) + playbook).collect();
                Some(worst(&v)?)
            } else {
                None
            }
        }
    };
    let freed = drop.map_or(0.0, saves);
    (space(w, t, year) + freed > cost).then_some(drop)
}

/// Your staff would claim player `i` off the wire, but the man it would
/// let go is a starter or a captain of yours (`j`): it asks you first. He
/// waits a day on the wire for your word, and the ask is on what needs you
/// until his claim is due; leave it and the staff passes on him.
fn ask_claim(w: &mut World, t: usize, i: usize, j: usize, d: Date) {
    let id = w.people[i].player.id;
    w.front_office.roster.asked.push(id);
    w.people[i].pro.as_mut().unwrap().on_waivers = true;
    w.market.waivers = true;
    fo::roster::waived(&mut w.front_office, id, d);
    let (nm, pos) = (w.people[i].name.clone(), w.people[i].player.position.name());
    let (gone, gpos) = (w.people[j].name.clone(), w.people[j].player.position.name());
    let role = match (starter(w, t, j), w.clubs[t].captains.contains(&j)) {
        (true, true) => "a starter and a captain",
        (true, false) => "a starter",
        _ => "a captain",
    };
    let text = format!(
        "Your staff wants to claim {pos} {nm} off waivers ({}). Your 53 is full, and the man it would let go is {gpos} {gone}, {role} ({}). It won't let him go without your word: put the claim in yourself on the waiver wire, letting {gone} go, or leave it and the staff passes on {nm}.",
        fo::report::read_words(w, i),
        fo::report::read_words(w, j),
    );
    let by = fo::roster::claim_due(w, id);
    fo::tell_due(w, d, text, &[i, j], by, format!("Your staff passes on {nm} and keeps {gone}."));
}

/// The waiver order: worst record first (last season's draft order until
/// week 3).
pub(crate) fn waiver_order(w: &World, d: Date) -> Vec<usize> {
    let year = w.year;
    let early = w.dates.nfl_weeks.get(3).is_none_or(|&wk| d < wk);
    let base: Vec<usize> = super::super::nfl_year::draft_order(w).unwrap_or_else(|| (0..w.nfl.len()).collect());
    let mut v: Vec<usize> = base.into_iter().filter(|&t| super::super::franchise::active_in(w, t, year)).collect();
    if !early && let Some(s) = w.nfl_season.as_ref() {
        v.sort_by(|&a, &b| {
            let pa = s.wins[a] as f64 + 0.5 * s.ties[a] as f64;
            let pb = s.wins[b] as f64 + 0.5 * s.ties[b] as f64;
            pa.same_cmp(&pb)
        });
    }
    v
}

// --- Money books --------------------------------------------------------------------------------------------------

/// Incentives and per-game bonuses settle after the regular season (A7,
/// A8): unearned likely incentives and missed per-game bonuses come back as
/// next year's cap credit; earned unlikely incentives are charged to it.
pub(crate) fn settle_incentives(w: &mut World) {
    let year = w.year;
    for i in 0..w.people.len() {
        let Some(c) = w.people[i].pro.as_ref() else { continue };
        let Some(t) = c.team else { continue };
        let Some(k) = c.contract.as_ref() else { continue };
        let Some(y) = k.year(year).copied() else { continue };
        let s = c.seasons.iter().find(|s| s.year == year);
        let starts = s.map_or(0, |s| s.starts);
        let bowl = s.is_some_and(|s| s.pro_bowl);
        let mut charge = 0.0;
        // Every incentive he earned is paid to him, not only charged.
        let mut paid = 0.0;
        if y.per_game > 0.0 {
            charge -= (y.per_game - k.paid_in(year).per_game).max(0.0);
        }
        if y.nltbe > 0.0 && (starts >= 12 || bowl) {
            charge += y.nltbe;
            paid += y.nltbe;
        }
        // Incentives with terms (lane N2): judged on their own term. An
        // earned unlikely one is paid and charged to next year's cap; an
        // unearned likely one comes back as a credit.
        let mut earned: Vec<(usize, bool)> = Vec::new();
        let id = w.people[i].player.id;
        for (j, inc) in k.clauses.iter().enumerate().filter(|(_, x)| x.year == year && x.earned.is_none()) {
            use crate::world::folk::terms;
            let met = terms::met(w, terms::Who::Player(id), &inc.term, year) == Some(true);
            earned.push((j, met));
            if met {
                paid += inc.pays;
                if !inc.likely {
                    charge += inc.pays;
                }
            } else if inc.likely {
                charge -= inc.pays;
            }
        }
        if !earned.is_empty()
            && let Some(k) = w.people[i].pro.as_mut().and_then(|c| c.contract.as_mut())
        {
            for (j, met) in earned {
                k.clauses[j].earned = Some(met);
            }
        }
        super::pay::book(w, i, t, paid);
        if charge != 0.0 {
            let player = w.people[i].player.id;
            w.clubs[t].dead.push(DeadCharge { year: year + 1, amount: charge, player, why: DeadWhy::Incentives });
        }
    }
}

/// The spending floor's period league year `year` belongs to: its first and
/// last year and the share of its caps a club must pay in cash. Real: 89%
/// over 2013-16 and 2017-20 (the 2011 CBA), then 90% over 2021-23, 2024-26
/// and 2027-30 (the 2020 CBA). Past 2030 the same ten years repeat
/// (proposed, not confirmed). None before 2013.
pub fn floor_period(year: i32) -> Option<(i32, i32, f64)> {
    match year {
        ..=2012 => None,
        2013..=2020 => {
            let from = year - (year - 2013) % 4;
            Some((from, from + 3, 0.89))
        }
        _ => {
            let ten = year - (year - 2021) % 10;
            Some(match year - ten {
                0..=2 => (ten, ten + 2, 0.90),
                3..=5 => (ten + 3, ten + 5, 0.90),
                _ => (ten + 6, ten + 9, 0.90),
            })
        }
    }
}

/// The cash spending floor (`floor_period`): a team short when a period
/// ends pays the difference to its players.
pub(crate) fn cash_floor(w: &mut World, d: Date) {
    let year = w.year;
    let Some((from, _, share)) = floor_period(year).filter(|p| p.1 == year) else { return };
    let cap: f64 = (from..=year).map(money::price_cap).sum();
    for t in 0..w.clubs.len() {
        if !super::super::franchise::active_in(w, t, year) {
            continue;
        }
        let spent: f64 = w.clubs[t].cash.iter().filter(|x| x.0 >= from && x.0 <= year).map(|x| x.1).sum();
        let short = share * cap - spent;
        if short <= 0.0 {
            continue;
        }
        w.market.year_mut(year).floor_paid += short;
        super::pay::share_out(w, t, short);
        let name = w.nfl[t].name;
        post(
            w,
            d,
            Some(t),
            None,
            Loudness::Small,
            Kind::News,
            format!(
                "The {name} fell short of the cash spending floor for {from}-{year} and pay {} to their players.",
                crate::numbers::money(short)
            ),
        );
    }
}

// --- Books for trials ------------------------------------------------------------------------------------------------

/// The market's year in numbers (trial tooling and the Debug Lab).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MarketYear {
    pub year: i32,
    pub ufa: u32,
    pub resigned: u32,
    pub signed_new: u32,
    pub perfect: u32,
    pub swayed: u32,
    pub tags: u32,
    pub transition: u32,
    pub tenders: u32,
    pub sheets: u32,
    pub sheets_matched: u32,
    pub options_taken: u32,
    pub options_declined: u32,
    pub extensions: u32,
    pub rookie_extensions: u32,
    pub restructures: u32,
    pub cap_cuts: u32,
    pub june1: u32,
    pub futures: u32,
    pub waiver_claims: u32,
    /// Practice squad players signed to another team's 53, and injury
    /// settlements at cutdown (section 5 leftovers).
    pub poached: u32,
    /// Practice squad players their own team signed up to its 53 in season.
    pub signed_up: u32,
    pub settlements: u32,
    /// Off-field cases opened and league suspensions handed out (section 6).
    pub trouble: u32,
    pub suspensions: u32,
    /// Section 7: trades between clubs on draft day, undrafted signings in
    /// the rush and the looks the clubs' scouts filed on the class.
    pub draft_trades: u32,
    pub udfa_signed: u32,
    pub scout_looks: u32,
    pub holdouts: u32,
    pub holdins: u32,
    pub bluffs: u32,
    pub bluffs_called: u32,
    pub agents_fired: u32,
    pub promises_broken: u32,
    /// Trade requests (`asks`) by reason (his role, the losing, his coach
    /// or club, his deal, home), those that came out, those whose club let
    /// his agent look, ended in a new deal, in a trade, and were taken back.
    #[serde(default)]
    pub trade_asks: [u32; 5],
    #[serde(default)]
    pub asks_public: u32,
    #[serde(default)]
    pub asks_allowed: u32,
    #[serde(default)]
    pub asks_paid: u32,
    #[serde(default)]
    pub asks_traded: u32,
    #[serde(default)]
    pub asks_dropped: u32,
    /// Released when no club would trade for their deals.
    #[serde(default)]
    pub asks_released: u32,
    pub trades: u32,
    pub deadline_trades: u32,
    /// Trades from the season's first week through the deadline.
    pub season_trades: u32,
    /// Where trade calls end (trial 9 finding 10): buyers who called, a
    /// player at the hole the buyer grades above its starter, one a seller
    /// would part with, one the buyer values at the seller's ask (and the
    /// cap allows), talks that failed, no package of picks.
    pub trade_funnel: [u32; 6],
    pub picks_traded: u32,
    pub comp_picks: u32,
    /// Free agents who left their team and signed elsewhere in the
    /// window this year at a qualifying wage (trial 8 finding 8).
    pub cfa_noted: u32,
    /// Of last year's, those still with the new team at the season's end
    /// and valued in a round (counted at this year's award).
    pub cfa_valued: u32,
    /// This year's comp picks from the formula and the supplemental ones.
    pub comp_formula: u32,
    pub comp_supplemental: u32,
    pub other_league: u32,
    pub ipp: u32,
    pub floor_paid: f64,
    /// Payroll over the cap (with carryover) on opening day: lowest,
    /// median and highest team.
    pub cap_use: [f64; 3],
    /// Dead money and carryover on opening day as shares of the cap:
    /// lowest, median and highest team.
    pub dead: [f64; 3],
    pub carryover: [f64; 3],
    /// Deals signed at the top of each market (`note_heat`): what they
    /// paid and their going rate, by position.
    #[serde(default)]
    pub heat: Vec<[f64; 2]>,
    /// Offers topped by another club in a bidding war (`bid_up`).
    #[serde(default)]
    pub bids: u32,
    /// Men AI clubs let go before the league year because their coaches
    /// would release them (`plan_cuts`; logic lane L4), beside the cap
    /// casualties cut for room.
    #[serde(default)]
    pub plan_cuts: u32,
}

/// The league's market state.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Market {
    pub agents: Vec<Agent>,
    pub pending: Vec<Pending>,
    pub sheets: Vec<Sheet>,
    pub picks: super::trades::PickBook,
    /// Trades agreed after the deadline that wait for the new league year.
    #[serde(default)]
    pub handshakes: Vec<super::handshake::Handshake>,
    /// Last season's totals read by position (player id → rating scale).
    pub totals: std::collections::HashMap<u32, f64>,
    pub years: Vec<MarketYear>,
    /// Trade value one GM took from another (row from column), in picks
    /// (classic-chart points) over the league's own prices (topic 6
    /// question 3: a GM who fleeced another gets fewer calls back).
    pub fleece: Vec<Vec<f64>>,
    /// This year's veterans' consensus reads by position, best first
    /// (`set_ladders`): the comparables every price is read against.
    pub ladder: Vec<Vec<f64>>,
    /// The league's middle weakest starter by position (`league::starter_lines`),
    /// set with the ladders: the line a club reads the hole its own man would
    /// leave against (`hole_without`).
    #[serde(default)]
    pub lines: Vec<f64>,
    /// The usual pro's work ethic and how far pros lie apart in it, and how
    /// much each club needs its men to work, set with the ladders
    /// (`character::pro`).
    #[serde(default)]
    pub workers: (f64, f64),
    #[serde(default)]
    pub needs: Vec<f64>,
    /// Everyone's reads by position, young players included, best first:
    /// how deep a player below every veteran sits (trial 9 finding 14).
    pub depth: Vec<Vec<f64>>,
    /// Active teams this year (the ladder's starting places).
    pub teams: usize,
    /// Someone went on waivers since the last claims pass, so `claims`
    /// skips its daily scan of everyone when nobody did.
    pub waivers: bool,
    /// Each year's franchise and transition tag shares of the cap by
    /// position (the 2011 formula's five-year history).
    pub tag_shares: Vec<(i32, Vec<[f64; 2]>)>,
    /// Off-field cases waiting on the league's ruling (section 6 topic 7).
    pub cases: Vec<super::super::people::Case>,
    /// Each league year's top-five shares after the real years
    /// (`set_shares`).
    #[serde(default)]
    pub shares: Vec<(i32, [f64; POSITION_COUNT])>,
    /// The league's make rates by distance in its last seasons, which a
    /// kicker's kicks are read against (`kicks::set_rates`).
    #[serde(default)]
    pub kick_rates: Vec<super::kicks::KickRates>,
}

impl Market {
    pub fn year_mut(&mut self, year: i32) -> &mut MarketYear {
        if self.years.last().is_none_or(|y| y.year != year) {
            self.years.push(MarketYear { year, ..Default::default() });
        }
        self.years.last_mut().unwrap()
    }
}

/// Posts an NFL market line about the person `who` (an index in the people
/// list), if any: his name and every club the line names are linked (L2).
pub(crate) fn post(
    w: &mut World,
    d: Date,
    team: Option<usize>,
    who: Option<usize>,
    loud: Loudness,
    kind: Kind,
    text: String,
) {
    let mut e = Event::new(d, CalLevel::Nfl, kind, loud, text);
    if let Some(t) = team {
        e = e.team(t);
    }
    if let Some(k) = who {
        let p = &w.people[k];
        e = e.person(p.player.id, &p.name);
    }
    for (t, club) in w.nfl.iter().enumerate() {
        e = e.club_link(t, club.name);
    }
    w.calendar.post(e);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Realism audit items 1 and 4: at the very top, pay keeps rising with
    /// a player's edge over the market's best, with no end.
    #[test]
    fn pay_at_the_top_rises_with_the_edge() {
        let list = [88.0, 87.0, 86.0, 85.0, 84.0, 80.0];
        // A read on the top five's bar is top-five money.
        assert!((top_grade(&list, 86.0).unwrap() - 90.0).abs() < 1e-9);
        // Below the top five the ladder prices him.
        assert!(top_grade(&list, 83.0).is_none());
        // He steps in for the fifth when he isn't on the list.
        let elite = top_grade(&list, 96.0).unwrap();
        let top = top_grade(&list, 92.0).unwrap();
        assert!(elite > top && top > 90.0, "{elite} {top}");
        let share = |g: f64| money::market_share(0.07, g);
        assert!(share(elite) > share(top) * 1.1);
        // Too short a list has no bar.
        assert!(top_grade(&list[..4], 99.0).is_none());
    }
}
