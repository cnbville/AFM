//! Section 7, the NFL's world side (`docs/design/scouting.md`, topics 1-3
//! and 9-12; the plan in `docs/design/build9-plan.md`), built 2026-10-19:
//! every club's personnel department as people, the file of looks each
//! club keeps on the draft class, each club's own board read from its
//! files, trades between clubs on draft day and the undrafted rush.
//!
//! A club's file holds only the looks (who, what kind, when). Its read of
//! a prospect is rebuilt from them when a decision needs it: each person's
//! lasting lean on the player plus the noise of each look, by category of
//! attributes, blended by each person's skill. The real rules and rhythms
//! (the scouting year, interview counts, the bonus pool) are researched;
//! the sizes and weights are Claude's, proposed, not confirmed.

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use rayon::prelude::*;

use super::super::data::Division;
use super::super::season::{key_normal, key_uniform};
use super::money;
use crate::attributes::{Attr, Category};
use crate::calendar::Date;
use crate::league::depth_slots;
use crate::player::Trait;
use crate::positions::{POSITION_COUNT, Position, overall_for, weight};
use crate::rng::{Rng, clamp};
use crate::world::coach::{GROUP_COUNT, Group};
use crate::world::grade::board::{self, Class};
use crate::world::production::{DRAFT_POINTS, Production};
use crate::world::red_flags;
use crate::world::scouting::footage::{self, Footage};
use crate::world::{Stage, World};

// --- The department ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Role {
    /// The director of college scouting: reads the top of the board.
    Director,
    /// National scouts (cross-checkers): a second look at the top names
    /// across regions.
    National,
    /// Area scouts: each owns a region's schools.
    Area,
}

/// A scout's hidden lean (topic 2): it moves his reads by up to about a
/// third of a typical misread, never decides them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Bias {
    /// Loves size for the position.
    Size,
    /// Distrusts players below the FBS.
    SmallSchools,
    /// Lets testing colour the tape.
    Testing,
    /// Trusts the tape and marks down workout warriors.
    Tape,
    /// Distrusts one conference's players.
    Conference,
    /// A soft spot for players from his own region.
    Region,
    /// "Speed kills."
    Speed,
}

const BIASES: [Bias; 7] =
    [Bias::Size, Bias::SmallSchools, Bias::Testing, Bias::Tape, Bias::Conference, Bias::Region, Bias::Speed];

/// A member of a club's personnel department (topic 2), rated 1-20 like
/// every staff member (hidden).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Scout {
    pub name: String,
    pub role: Role,
    /// An area scout's place among the club's area scouts: he covers the
    /// regions `covers(region, areas)`.
    pub region: u8,
    /// The region he comes from (his soft spot, if he has that bias).
    pub home: u8,
    pub judge: u8,
    pub potential: u8,
    /// Position knowledge by coaching group.
    pub know: [u8; GROUP_COUNT],
    pub athletic: u8,
    pub character: u8,
    pub network: u8,
    pub work: u8,
    pub conviction: u8,
    pub bias: Bias,
    /// His own key: his lasting lean on each player comes from it.
    pub key: u64,
    pub since: i32,
    pub born: i32,
    /// His sources in his area (SK9, 0-1): trainers, strength coaches and
    /// high school coaches, grown each year he keeps it.
    #[serde(default)]
    pub contacts: f32,
    /// The clubs he worked for before (SK7), oldest first.
    #[serde(default)]
    pub clubs: Vec<u8>,
    /// His look-backs (SK7, SK8): reads that held up and reads that missed.
    #[serde(default)]
    pub held: u16,
    #[serde(default)]
    pub missed: u16,
    /// His pay a year, in thousands of dollars (SK11).
    #[serde(default)]
    pub pay: u32,
    #[serde(default)]
    pub ethnicity: Option<super::super::ethnicity::Ethnicity>,
}

impl Scout {
    pub fn age(&self, year: i32) -> i32 {
        year - self.born
    }

    /// How a club rates him as a hire from what his work shows: his
    /// look-backs over his years, his ratings as his reports show them.
    pub fn standing(&self) -> f64 {
        let n = (self.held + self.missed) as f64;
        let record = if n > 0.0 { (self.held as f64 - 0.5 * n) / (n + 4.0) } else { 0.0 };
        2.0 * self.judge as f64 + self.potential as f64 + 0.6 * self.work as f64 + 8.0 * record
    }

    /// A fair year's pay by role and what his work shows: his look-backs
    /// and his years in the job (real: area scouts about $60-100k, national
    /// scouts $100-170k, directors $200-450k in the 2020s, less in earlier
    /// eras; proposed, not confirmed). Never his hidden ratings.
    pub fn market_pay(&self, year: i32) -> u32 {
        let era = clamp(0.45 + 0.55 * (year - 1995) as f64 / 30.0, 0.45, 1.1);
        let base = match self.role {
            Role::Director => 260.0,
            Role::National => 125.0,
            Role::Area => 72.0,
        };
        let n = (self.held + self.missed) as f64;
        let record = if n > 0.0 { self.held as f64 / n } else { 0.5 };
        let years = clamp((year - self.born - 24) as f64, 0.0, 30.0);
        let rep = clamp(6.0 + 10.0 * record + 0.15 * years, 4.0, 20.0);
        (base * era * (0.75 + 0.03 * rep)).round() as u32
    }

    /// The job words.
    pub fn job(&self) -> &'static str {
        match self.role {
            Role::Director => "Director of college scouting",
            Role::National => "National scout",
            Role::Area => "Area scout",
        }
    }
}

/// Who staffs scouting departments (bug 19): mostly white men, a quarter
/// or so Black, a growing Hispanic, Asian and Pacific Islander share by
/// era (proposed, not confirmed: the leagues publish no scout census; the
/// shares follow the front-office counts in the TIDES report cards).
pub(crate) fn staff_ethnicity(rng: &mut Rng, year: i32) -> super::super::ethnicity::Ethnicity {
    staff_ethnicity_at(rng.next(), year)
}

/// The same shares read off one uniform draw (keyed draws, bug 19's
/// staffs drawn for the screens).
pub(crate) fn staff_ethnicity_at(x: f64, year: i32) -> super::super::ethnicity::Ethnicity {
    use super::super::ethnicity::Ethnicity as E;
    let era = clamp((year - 1990) as f64 / 35.0, 0.0, 1.0);
    let shares = [
        (E::Black, 0.20 + 0.06 * era),
        (E::Hispanic, 0.025 + 0.045 * era),
        (E::EastAsian, 0.006 + 0.012 * era),
        (E::SoutheastAsian, 0.004 + 0.008 * era),
        (E::SouthAsian, 0.002 + 0.008 * era),
        (E::Polynesian, 0.004 + 0.006 * era),
    ];
    let mut x = x;
    for (e, sh) in shares {
        if x < sh {
            return e;
        }
        x -= sh;
    }
    E::White
}

/// What kind of look a file entry is (topic 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum LookKind {
    /// An area scout's fall school call: film, practice and the people
    /// around him.
    School,
    /// Film study from the office (underclassmen, once declared).
    Film,
    CrossCheck,
    Director,
    Gm,
    /// The head coach or a coordinator: spring film and pro day drills.
    Coach,
    AllStar,
    /// Measured at the combine (the same numbers for every club).
    Combine,
    Interview,
    /// Tested at his pro day (hand-timed).
    ProDay,
    /// A top-30 visit: interviews, a physical, no drills.
    Visit,
}

/// One look in a file: by whom (a scout's place in the department, or one
/// of the codes below), what kind and when.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Look {
    pub who: u8,
    pub kind: LookKind,
    pub date: Date,
}

/// The men who scouted for the club and have left: their looks at a college
/// player who is still there stay in his file (`Club::former`).
pub const FORMER: u8 = 150;
pub const GM: u8 = 250;
pub const HC: u8 = 251;
pub const OC: u8 = 252;
pub const DC: u8 = 253;
/// A measurement everyone shares (the combine, a pro day).
pub const EVENT: u8 = 255;

pub(super) const REGIONS: u8 = 8;
/// A department with more area scouts than regions splits the richest
/// ones: a ninth man shares the Deep South, a tenth Texas and Louisiana
/// (proposed, not confirmed).
const SPLIT: [u8; 2] = [2, 5];

/// The regions an area scout covers: with eight men or fewer, regions `r`
/// with `r % areas == region`; past eight, each his own, the extra men a
/// share of a split region.
pub fn covers(region: u8, areas: usize) -> Vec<u8> {
    if areas <= REGIONS as usize {
        (0..REGIONS).filter(|r| (*r as usize) % areas.max(1) == region as usize).collect()
    } else if region < REGIONS {
        vec![region]
    } else {
        vec![first_region(region)]
    }
}

/// The region an area scout's sources are in: the first his place covers.
/// It is the same in every department that has his place (`covers`), so it
/// is read from the place alone. A man who has left keeps his place while
/// his old club's department grows or shrinks after him, and today's count
/// of area scouts can have no such place.
pub(crate) fn first_region(region: u8) -> u8 {
    if region < REGIONS { region } else { SPLIT[(region - REGIONS) as usize % SPLIT.len()] }
}

/// The eight scouting regions a club splits the country into.
pub(crate) fn region_of(state: usize) -> u8 {
    let code = crate::world::geo::STATE_CENTERS.get(state).map_or("", |s| s.0);
    match code {
        "ME" | "NH" | "VT" | "MA" | "RI" | "CT" | "NY" | "NJ" | "PA" => 0,
        "DE" | "MD" | "DC" | "VA" | "WV" | "NC" | "SC" | "KY" | "TN" => 1,
        "GA" | "FL" | "AL" | "MS" => 2,
        "OH" | "MI" | "IN" | "IL" | "WI" | "MN" | "IA" => 3,
        "ND" | "SD" | "NE" | "KS" | "MO" | "OK" => 4,
        "TX" | "LA" | "AR" => 5,
        "MT" | "WY" | "CO" | "UT" | "NM" | "AZ" | "ID" | "NV" => 6,
        _ => 7,
    }
}

/// A department's size by era (real: about a dozen people in the 1990s,
/// about two dozen in the 2020s; area scouts 6-9 and two or three national
/// scouts), set by the owner's budget: (area scouts, national scouts).
fn sizes(year: i32, owner: f64) -> (usize, usize) {
    let areas: i32 = match year {
        ..=1994 => 6,
        1995..=2004 => 7,
        2005..=2014 => 8,
        _ => 9,
    };
    let nationals = match year {
        ..=1994 => 1,
        1995..=2009 => 2,
        _ => 3,
    };
    let adj = if owner >= 15.0 {
        1
    } else if owner <= 5.0 {
        -1
    } else {
        0
    };
    ((areas + adj).clamp(5, 10) as usize, nationals)
}

pub(crate) fn hire(rng: &mut Rng, year: i32, role: Role, budget: f64) -> Scout {
    let mean = match role {
        Role::Director => 12.0,
        Role::National => 11.0,
        Role::Area => 9.0,
    } + 3.0 * (budget - 0.6);
    let mut r = |m: f64| clamp(rng.normal(m, 2.8), 1.0, 20.0).round() as u8;
    let judge = r(mean);
    let potential = r(mean);
    let athletic = r(mean);
    let character = r(mean);
    let network = r(mean);
    let work = r(mean);
    let conviction = r(10.0);
    let mut know = [0u8; GROUP_COUNT];
    for k in know.iter_mut() {
        *k = r(mean);
    }
    let born = year
        - match role {
            Role::Director => rng.int(38, 60),
            Role::National => rng.int(32, 58),
            Role::Area => rng.int(24, 55),
        };
    let eth = staff_ethnicity(rng, year);
    let name = super::super::names::person_name(eth, born, rng);
    let bias = BIASES[rng.int(0, BIASES.len() as i32 - 1) as usize];
    let home = rng.int(0, REGIONS as i32 - 1) as u8;
    let key = ((rng.next_u32() as u64) << 32) | rng.next_u32() as u64;
    let mut s = Scout {
        name,
        role,
        region: 0,
        home,
        judge,
        potential,
        know,
        athletic,
        character,
        network,
        work,
        conviction,
        bias,
        key,
        since: year,
        born,
        contacts: 0.0,
        clubs: Vec::new(),
        held: 0,
        missed: 0,
        pay: 0,
        ethnicity: Some(eth),
    };
    s.pay = s.market_pay(year);
    s
}

/// Staffs each club's department. With `turnover` (after the draft, when
/// scouts' contracts end), about one in ten leaves, a good scout at a
/// thrifty club more often (hired away), the old retire, and the ladder
/// moves up: a national scout to director, an area scout to national.
/// Without it, only empty departments are filled (a new club, the first
/// year). The files follow each man to his new place (`settle`). The clubs staffed are those that pick in
/// `draft_year`: an expansion club hires its department the spring
/// before its first draft, as the Panthers and the Jaguars did in 1994
/// (real), and a club that has gone dark keeps none.
pub(crate) fn staff(w: &mut World, turnover: bool, draft_year: i32) {
    use super::super::franchise::{BROWNS, RAVENS, active_in};
    let year = w.year;
    let mut rng = Rng::new(w.options.seed ^ 0x5C07_0000 ^ (year as u32).wrapping_mul(104_729));
    // 1996 (real): the Browns' front office went to Baltimore with the
    // team, so their scouts work the 1996 class for the Ravens.
    if draft_year == 1996 && w.clubs.len() > BROWNS.max(RAVENS) && w.clubs[RAVENS].scouts.is_empty() {
        w.clubs[RAVENS].scouts = std::mem::take(&mut w.clubs[BROWNS].scouts);
        w.clubs[RAVENS].former = std::mem::take(&mut w.clubs[BROWNS].former);
        w.clubs[RAVENS].files = std::mem::take(&mut w.clubs[BROWNS].files);
    }
    // The departments as the files name them.
    let before: Vec<Vec<Scout>> = w.clubs.iter().map(|c| c.scouts.clone()).collect();
    // The department you run is yours to settle in the May review (SK11).
    let mine = crate::world::scouting::readers::seat_front_office(w);
    if turnover {
        newcomers(w, &mut rng, year);
    }
    // Richer clubs move first in the market (SK7).
    let mut order: Vec<usize> = (0..w.clubs.len()).filter(|&t| active_in(w, t, draft_year)).collect();
    let budgets: Vec<f64> = (0..w.clubs.len()).map(|t| crate::world::finance::nfl::spend_level(w, t)).collect();
    order.sort_by(|&a, &b| budgets[b].same_cmp(&budgets[a]).then(a.cmp(&b)));
    for &t in &order {
        if !turnover && !w.clubs[t].scouts.is_empty() {
            continue;
        }
        if turnover && Some(t) == mine && !w.clubs[t].scouts.is_empty() {
            crate::world::scouting::own::open_review(w);
            continue;
        }
        let owner = w.nfl[t].owner;
        let budget = budgets[t];
        let (areas, nationals) = sizes(year, owner);
        let mut kept: Vec<Scout> = Vec::new();
        for mut s in std::mem::take(&mut w.clubs[t].scouts) {
            let age = s.age(year);
            if turnover {
                // A good scout at a thrifty club is more often hired away
                // or leaves for a better deal; the old retire.
                let leave =
                    0.1 + if s.judge >= 15 { 0.12 * (1.0 - budget) } else { 0.0 } + if age >= 64 { 0.5 } else { 0.0 };
                if rng.chance(leave) {
                    if age < 64 {
                        s.clubs.push(t as u8);
                        w.scouting.market.push(s);
                    }
                    continue;
                }
                ai_lookbacks(&mut s, &mut rng);
                grow(&mut s, year, &mut rng);
            }
            kept.push(s);
        }
        let mut director = kept.iter().position(|s| s.role == Role::Director).map(|k| kept.remove(k));
        let mut nats: Vec<Scout> = kept.iter().filter(|s| s.role == Role::National).cloned().collect();
        let mut area: Vec<Scout> = kept.into_iter().filter(|s| s.role == Role::Area).collect();
        let best = |v: &Vec<Scout>| (0..v.len()).max_by(|&a, &b| v[a].standing().same_cmp(&v[b].standing()));
        if director.is_none() {
            director = Some(match best(&nats) {
                Some(k) if rng.chance(0.6) => {
                    let mut s = nats.remove(k);
                    s.role = Role::Director;
                    s
                }
                _ => sign(w, &mut rng, t, Role::Director, budget, turnover),
            });
        }
        nats.truncate(nationals);
        while nats.len() < nationals {
            let s = match best(&area) {
                Some(k) if rng.chance(0.6) => {
                    let mut s = area.remove(k);
                    s.role = Role::National;
                    s
                }
                _ => sign(w, &mut rng, t, Role::National, budget, turnover),
            };
            nats.push(s);
        }
        area.truncate(areas);
        while area.len() < areas {
            let s = sign(w, &mut rng, t, Role::Area, budget, turnover);
            area.push(s);
        }
        place_areas(&mut area, areas);
        let mut all = vec![director.unwrap()];
        all.extend(nats);
        all.extend(area);
        for s in all.iter_mut() {
            if s.pay == 0 {
                s.pay = s.market_pay(year);
            }
        }
        w.clubs[t].scouts = all;
    }
    for (t, old) in before.iter().enumerate() {
        settle(w, t, old);
    }
    if turnover {
        // The unsigned wait a year; the old and the long-unwanted leave.
        w.scouting.market.retain(|s| year - s.born < 66 && rng.chance(0.8));
        w.scouting.market.sort_by(|a, b| b.standing().same_cmp(&a.standing()));
        w.scouting.market.truncate(240);
    }
}

/// Keeps each area scout on his own region where he can (his sources are
/// there, SK9); a scout moved to a new region starts his sources over.
pub(crate) fn place_areas(area: &mut [Scout], areas: usize) {
    let mut taken = vec![false; areas];
    let mut free: Vec<usize> = Vec::new();
    for (k, s) in area.iter().enumerate() {
        let r = s.region as usize;
        if r < areas && !taken[r] && s.contacts > 0.0 {
            taken[r] = true;
        } else {
            free.push(k);
        }
    }
    let mut open = (0..areas).filter(|&r| !taken[r]);
    for k in free {
        let r = open.next().unwrap_or(k % areas.max(1));
        if area[k].region as usize != r || area[k].contacts == 0.0 {
            area[k].region = r as u8;
            area[k].contacts = 0.05;
        }
    }
}

/// This spring's newcomers to the scouting market (SK7): young men off
/// college staffs and playing careers, a few experienced hands from other
/// leagues and the services, about one and a half a club.
fn newcomers(w: &mut World, rng: &mut Rng, year: i32) {
    let n = (1.5 * w.clubs.len() as f64).round() as usize;
    for k in 0..n {
        let role = if k % 12 == 0 {
            Role::National
        } else if k % 31 == 0 {
            Role::Director
        } else {
            Role::Area
        };
        let budget = rng.range(0.4, 0.8);
        let mut s = hire(rng, year, role, budget);
        s.since = year;
        w.scouting.market.push(s);
    }
}

/// A club fills a post from the market (SK7): the best man for the role it
/// can afford, a step up for him if need be; or other clubs' men a step
/// below (hired away, SK10); else a new hire.
pub(crate) fn sign(w: &mut World, rng: &mut Rng, t: usize, role: Role, budget: f64, market: bool) -> Scout {
    let year = w.year;
    if !market {
        return hire(rng, year, role, budget);
    }
    let fits = |s: &Scout| match role {
        Role::Director => s.role == Role::Director || (s.role == Role::National && s.judge >= 12),
        Role::National => s.role != Role::Area || s.judge >= 11,
        Role::Area => true,
    };
    // A thrifty club reaches less far down the list.
    let reach = (3.0 + 6.0 * budget) as usize;
    let cands: Vec<usize> = (0..w.scouting.market.len()).filter(|&k| fits(&w.scouting.market[k])).take(reach).collect();
    let pick = if cands.is_empty() { None } else { Some(cands[rng.int(0, (cands.len() as i32 - 1).min(2)) as usize]) };
    if let Some(k) = pick {
        let mut s = w.scouting.market.remove(k);
        // A man who takes a step down is paid for the job he takes.
        let same = s.role == role;
        s.role = role;
        s.since = year;
        s.contacts = 0.0;
        s.pay = if same { s.market_pay(year).max(s.pay) } else { s.market_pay(year) };
        return s;
    }
    // Hired away: another club's man a step below, for the promotion.
    if role != Role::Area {
        let below = if role == Role::Director { Role::National } else { Role::Area };
        let mine = w.seat.and_then(|s| s.nfl_team);
        let mut best: Option<(usize, usize, f64)> = None;
        for (u, c) in w.clubs.iter().enumerate() {
            if u == t || Some(u) == mine {
                continue;
            }
            for (k, s) in c.scouts.iter().enumerate() {
                if s.role == below && s.judge >= 13 && best.is_none_or(|b| s.standing() > b.2) {
                    best = Some((u, k, s.standing()));
                }
            }
        }
        if let Some((u, k, _)) = best
            && rng.chance(0.5)
        {
            let mut s = w.clubs[u].scouts[k].clone();
            // His old post is filled in place (`staff` settles the files).
            w.clubs[u].scouts[k] = hire(rng, year, below, budget);
            w.clubs[u].scouts[k].region = s.region;
            s.clubs.push(u as u8);
            s.role = role;
            s.since = year;
            s.contacts = 0.0;
            s.pay = s.market_pay(year);
            return s;
        }
    }
    hire(rng, year, role, budget)
}

/// The chance one of his settled reads held up, by his eye (minor bug
/// 332). Measured on the real drafts of 2000-2015 under the look-back's own
/// rule (`lookback.rs`, `verdict`; outcome by weighted career AV, nflverse
/// `draft_picks`): the draft order itself, all 32 war rooms together, holds
/// 47%, a board ranked at random 30%, and boards noisier than the draft
/// order 39-45%. Real clubs' drafting barely differs (Massey and Thaler
/// 2013: the first man taken at a position outplays the next one only about
/// 53% of the time). So a typical eye holds about 44%, the
/// poorest about 37%, still above chance, the best about 52%, just past the
/// consensus.
pub fn held_chance(judge: u8) -> f64 {
    clamp(0.44 + 0.008 * (judge as f64 - 10.0), 0.32, 0.52)
}

/// An AI club's scouts' look-backs (SK8): each year about six of his
/// reads settle, held up more often the sharper his eye.
fn ai_lookbacks(s: &mut Scout, rng: &mut Rng) {
    let p = held_chance(s.judge);
    for _ in 0..6 {
        if rng.chance(p) {
            s.held = s.held.saturating_add(1);
        } else {
            s.missed = s.missed.saturating_add(1);
        }
    }
}

/// A year on (SK8, SK9): his eye grows with years and with honest
/// look-backs, slower with age; past his mid-fifties the road wears on
/// him. An area scout's sources grow each year he keeps his area.
pub(crate) fn grow(s: &mut Scout, year: i32, rng: &mut Rng) {
    let age = s.age(year);
    let youth = match age {
        ..38 => 1.0,
        38..48 => 0.6,
        48..58 => 0.3,
        _ => 0.1,
    };
    let n = (s.held + s.missed) as f64;
    let honest = if n > 0.0 { s.held as f64 / n } else { 0.5 };
    let p = 0.32 * youth * (0.5 + honest);
    if rng.chance(p) && s.judge < 20 {
        s.judge += 1;
    }
    if rng.chance(0.8 * p) && s.potential < 20 {
        s.potential += 1;
    }
    let g = rng.int(0, GROUP_COUNT as i32 - 1) as usize;
    if rng.chance(p) && s.know[g] < 20 {
        s.know[g] += 1;
    }
    if age >= 56 && rng.chance(0.35) && s.work > 1 {
        s.work -= 1;
    }
    if s.role == Role::Area {
        s.contacts += (1.0 - s.contacts) * (0.22 * (0.6 + 0.04 * s.network as f64)) as f32;
    } else {
        s.contacts *= 0.85;
    }
}

/// SK10: a club's GM job goes to another club's director of college
/// scouting about a third of the time (real: Brad Holmes, the Rams'
/// director, to the Lions in 2021). Returns the director's name, his read
/// as the new GM's skill, his ethnicity, and his old club.
pub(crate) fn climb_to_gm(
    w: &mut World,
    t: usize,
    rng: &mut Rng,
) -> Option<(String, f64, super::super::ethnicity::Ethnicity)> {
    let year = w.year;
    if year < 1990 || !rng.chance(0.35) {
        return None;
    }
    let mut best: Option<(usize, usize, f64)> = None;
    for (u, c) in w.clubs.iter().enumerate() {
        if u == t {
            continue;
        }
        for (k, s) in c.scouts.iter().enumerate() {
            let age = s.age(year);
            if s.role == Role::Director && (36..=60).contains(&age) && best.is_none_or(|b| s.standing() > b.2) {
                best = Some((u, k, s.standing()));
            }
        }
    }
    let (u, k, _) = best?;
    let s = w.clubs[u].scouts[k].clone();
    let budget = crate::world::finance::nfl::spend_level(w, u);
    let before = w.clubs[u].scouts.clone();
    w.clubs[u].scouts[k] = hire(rng, year, Role::Director, budget);
    settle(w, u, &before);
    // Your own director can go the same way: his look-backs leave with him.
    if w.seat.and_then(|x| x.nfl_team) == Some(u) {
        for g in w.scouting.records.drafts.iter_mut().chain(w.scouting.records.classes.iter_mut()) {
            if g.lead == Some(k as u32) {
                g.lead = None;
            }
        }
    }
    let eth = s.ethnicity.unwrap_or(super::super::ethnicity::Ethnicity::White);
    // The 2020 resolution: a club that loses a minority employee to
    // another club's GM job gets a third-round pick in each of the next
    // two drafts.
    if eth != super::super::ethnicity::Ethnicity::White {
        super::trades::note_diversity_hire(w, u, (year - s.since).max(3) as u32);
    }
    let team = w.nfl[u].name;
    let text = format!("{}, the {team}' director of college scouting, leaves to be a general manager.", s.name);
    w.calendar.post(
        crate::calendar::Event::new(
            w.today,
            crate::calendar::Level::Nfl,
            crate::calendar::Kind::Coaching,
            crate::calendar::Loudness::Small,
            text,
        )
        .team(u),
    );
    Some((s.name, clamp(0.5 * s.judge as f64 + 0.5 * s.potential as f64 + 1.0, 1.0, 20.0), eth))
}

/// The area scout who covers a region at a club.
pub(crate) fn area_scout(scouts: &[Scout], region: u8) -> Option<u8> {
    let areas = scouts.iter().filter(|s| s.role == Role::Area).count().max(1) as u8;
    scouts.iter().position(|s| s.role == Role::Area && s.region == region % areas).map(|k| k as u8)
}

pub(crate) fn director(scouts: &[Scout]) -> u8 {
    scouts.iter().position(|s| s.role == Role::Director).unwrap_or(0) as u8
}

pub(super) fn nationals(scouts: &[Scout]) -> Vec<u8> {
    scouts.iter().enumerate().filter(|(_, s)| s.role == Role::National).map(|(k, _)| k as u8).collect()
}

// --- Reading a file -----------------------------------------------------------------------

const CATS: usize = 8;
const PHYSICAL: usize = 0;
const MENTAL: usize = 7;
/// One film look's misread of a category, in rating points, for an
/// average eye at FBS level (proposed, not confirmed).
const FILM_SD: f64 = 7.0;
/// What one misread is made of: his lasting lean and the noise of the
/// look (topic 1, proposed: about 60% lean, 40% noise).
const LEAN: f64 = 0.6;
const NOISE: f64 = 0.4;
const MIX_SD: f64 = 0.7211; // sqrt(0.6^2 + 0.4^2)

fn cat(a: Attr) -> usize {
    match a.category() {
        Category::Physical => 0,
        Category::Passing => 1,
        Category::Running => 2,
        Category::Receiving => 3,
        Category::LinePlay => 4,
        Category::Defense => 5,
        Category::KickingAndSnapping => 6,
        Category::Mental => 7,
    }
}

/// Each position's weight on each category (the position overall is a
/// weighted mean of attributes).
static WEIGHTS: std::sync::LazyLock<[[f64; CATS]; POSITION_COUNT]> = std::sync::LazyLock::new(|| {
    let mut w = [[0.0; CATS]; POSITION_COUNT];
    for pos in Position::ALL {
        for a in Attr::ALL {
            w[pos.index()][cat(a)] += weight(pos, a);
        }
    }
    w
});

impl LookKind {
    /// The base misread of a category on this kind of look, or None if it
    /// can't see it.
    fn sees(self, c: usize) -> Option<f64> {
        use LookKind::*;
        match self {
            School | AllStar => Some(if c == PHYSICAL { 6.0 } else { FILM_SD }),
            Film | CrossCheck | Director | Gm | Coach => Some(if c == PHYSICAL { 8.0 } else { FILM_SD }),
            Interview | Visit => (c == MENTAL).then_some(8.0),
            Combine | ProDay => None,
        }
    }

    /// A measurement's error on the athletic category.
    fn measured(self) -> Option<f64> {
        match self {
            LookKind::Combine => Some(2.0),
            LookKind::ProDay => Some(3.0),
            _ => None,
        }
    }

    /// A character read's base error (in the risk's standard deviations).
    fn character(self) -> Option<f64> {
        match self {
            LookKind::School => Some(1.3),
            LookKind::Interview => Some(0.9),
            LookKind::Visit => Some(0.8),
            LookKind::Director | LookKind::Gm => Some(1.2),
            _ => None,
        }
    }
}

/// How a person looks at players: his ratings for this player's group,
/// his say in the room, and his lean.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Eye {
    key: u64,
    judge: f64,
    potential: f64,
    athletic: f64,
    character: f64,
    say: f64,
    bias: Option<Bias>,
    home: u8,
    /// An area scout's contacts in his region (SK9).
    #[serde(default)]
    contacts: Option<(u8, f64)>,
}

fn eye(w: &World, t: usize, who: u8, group: usize) -> Eye {
    let club = &w.clubs[t];
    match who {
        GM => {
            let g = &club.office.gm;
            Eye {
                key: (t as u64) << 40 ^ (g.since as u64) << 8 ^ 0x6D,
                judge: g.skill,
                potential: g.skill,
                athletic: 10.0,
                character: 10.0,
                // The final say (topic 8): the GM's word carries most,
                // unless the coach or the owner holds it.
                say: if club.office.power == super::office::Power::Gm { 1.4 } else { 1.1 },
                bias: None,
                home: REGIONS,
                contacts: None,
            }
        }
        HC | OC | DC => {
            let tm = &w.nfl[t];
            let c = match who {
                HC => tm.head_coach,
                OC => tm.oc.or(tm.head_coach),
                _ => tm.dc.or(tm.head_coach),
            };
            let (key, teach, rel) = c.map_or(((t as u64) << 20 ^ who as u64, 10.0, 10.0), |c| {
                let a = w.coaches[c].measured();
                (w.coaches[c].id as u64 ^ 0xC0AC_0000, a.teaching[group], a.relationships)
            });
            Eye {
                key,
                judge: teach,
                potential: teach,
                athletic: 10.0,
                character: rel,
                say: if who == HC && club.office.power == super::office::Power::Coach { 1.5 } else { 1.0 },
                bias: None,
                home: REGIONS,
                contacts: None,
            }
        }
        k => {
            let s = club.scout(k).expect("a look names a scout of the club's, there or gone");
            let know = s.know[group] as f64;
            Eye {
                key: s.key,
                judge: 0.6 * s.judge as f64 + 0.4 * know,
                potential: 0.7 * s.potential as f64 + 0.3 * know,
                athletic: s.athletic as f64,
                character: s.character as f64,
                say: (0.8 + 0.02 * s.conviction as f64) * if s.role == Role::Director { 1.2 } else { 1.0 },
                bias: Some(s.bias),
                home: s.home,
                contacts: (s.role == Role::Area && s.contacts > 0.0)
                    .then(|| (first_region(s.region), s.contacts as f64)),
            }
        }
    }
}

/// How sharp a rating makes a read (10 is 1.0, 20 is 0.6, 1 is 1.36).
fn sharp(r: f64) -> f64 {
    1.4 - 0.04 * r
}

/// What the scouts' biases react to, standardised against the class at
/// each position.
pub(crate) struct Ctx {
    size: Vec<(f64, f64, f64, f64)>,
    speed: Vec<(f64, f64)>,
    /// Each prospect's tape (SK1-SK6), read once for every club.
    foot: HashMap<usize, Footage>,
    /// What everybody did on the field, read once for every club.
    production: Production,
    /// How far the league's GMs trust film over the numbers on average.
    film_lean: f64,
    /// The class as its records show it, while the combined grade reads the
    /// draft (`grade::board`): every read comes from it and nothing above is
    /// worked out.
    shown: Option<Class>,
}

impl Ctx {
    pub(crate) fn new(w: &World, people: &[usize]) -> Ctx {
        if !crate::world::grade::on(w) {
            return Ctx::rated(w, people);
        }
        Ctx {
            size: Vec::new(),
            speed: Vec::new(),
            foot: HashMap::new(),
            production: Production::default(),
            film_lean: film_lean(w),
            shown: Some(Class::of(w, people, coming_draft(w))),
        }
    }

    /// The class as the game's ratings have it.
    pub(crate) fn rated(w: &World, people: &[usize]) -> Ctx {
        let mut h = vec![Vec::new(); POSITION_COUNT];
        for &i in people {
            let p = &w.people[i].player;
            h[p.position.index()].push((p.body.height, p.body.weight, p.attributes.get(Attr::Speed)));
        }
        let ms = |v: &[f64]| {
            let n = v.len().max(1) as f64;
            let m = v.iter().sum::<f64>() / n;
            let sd = (v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / n).sqrt().max(0.5);
            (m, sd)
        };
        let mut size = Vec::new();
        let mut speed = Vec::new();
        for v in &h {
            let (hm, hs) = ms(&v.iter().map(|x| x.0).collect::<Vec<_>>());
            let (wm, ws) = ms(&v.iter().map(|x| x.1).collect::<Vec<_>>());
            size.push((hm, hs, wm, ws));
            speed.push(ms(&v.iter().map(|x| x.2).collect::<Vec<_>>()));
        }
        let foot = people.par_iter().map(|&i| (i, footage::footage(w, i))).collect();
        Ctx { size, speed, foot, production: Production::new(w), film_lean: film_lean(w), shown: None }
    }
}

fn film_lean(w: &World) -> f64 {
    w.clubs.iter().map(|c| c.office.gm.film_lean).sum::<f64>() / w.clubs.len().max(1) as f64
}

/// A club's read of one prospect: its grade on the December scale (before
/// the position alignment), how sure it is (the grade's variance) and its
/// character read (in standard deviations of risk; above zero is worse).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Read {
    pub grade: f64,
    pub var: f64,
    pub risk: f64,
    /// A top-30 visit (or a recheck) put him in front of the club's doctors.
    #[serde(default)]
    pub visited: bool,
}

/// A prospect's real risk of trouble from his personality, in standard
/// deviations: low professionalism and a short temper (section 6).
fn true_risk(p: &crate::world::Person) -> f64 {
    let t = &p.player.personality.traits;
    clamp((0.6 * -t.z(Trait::Professionalism) + 0.5 * t.z(Trait::Temper)) / 0.28, -3.0, 4.0)
}

/// How far apart two typical GMs stand on trouble (the bold one, `Gm::risk`,
/// lives with it), and how far one club's word on one man stands from
/// another's: both on a log scale, both proposed, not confirmed. In the drafts
/// Weir and Wu read (2005 to 2009) more than a quarter of the Bengals' picks
/// came with a worry about character and none of the Seahawks'.
const BOLD: f64 = 1.2;
const HEARD: f64 = 0.4;

/// How a club takes a man's record beside a typical club, as a factor on what
/// it costs him (`red_flags::cost`).
fn minds(w: &World, src: Src, p: &crate::world::Person) -> f64 {
    let Src::Nfl(t) = src else { return 1.0 };
    (BOLD * (0.5 - w.clubs[t].office.gm.risk) - HEARD * heard(t, p)).same_exp()
}

/// What this club has made of him by asking around, in spreads: up is good.
fn heard(t: usize, p: &crate::world::Person) -> f64 {
    -key_normal((t as u64) << 48 ^ 0xC4A4, p.player.id as u64)
}

/// Grade points a full measured link adds to a club's read (D3, Claude's
/// pick: real clubs draft the freak a round or so early).
const DRAFT_GIFT: f64 = 2.0;

fn competition_discount(d: Division) -> f64 {
    match d {
        Division::FBS => 0.0,
        Division::FCS => 1.0,
        Division::D2 | Division::JUCO => 5.0,
        Division::NAIA => 6.0,
        Division::D3 => 7.0,
    }
}

/// Rebuilds a club's read of a prospect from its file (topic 1). Each
/// person who looked keeps his lean on the player, and more looks by him
/// shrink only his noise; different people's leans average out, weighted
/// by their skill and their say in the room. Combine and pro day numbers
/// are shared by every club.
pub(crate) fn read(w: &World, t: usize, i: usize, looks: &[Look], ctx: &Ctx) -> Read {
    read_src(w, Src::Nfl(t), i, looks, ctx)
}

/// Whose file a read is built from: an NFL club, or a club in another
/// league (SK77: a CFL club's department reads the same way, with its own
/// people, no analytics staff and no say from a GM the world doesn't keep).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Nfl(usize),
    Other(usize),
}

impl Src {
    /// The key a club's priors are drawn on: an NFL club's place, another
    /// league's club's franchise past the NFL's.
    fn key(self) -> usize {
        match self {
            Src::Nfl(t) => t,
            Src::Other(fr) => 1000 + fr,
        }
    }
}

/// A CFL club's people as readers (SK77): its scouts by their place, its
/// head coach (the final say: the world keeps no GM there) and its
/// coordinators.
fn other_eye(w: &World, fr: usize, who: u8, group: usize) -> Eye {
    let tm = &w.others.teams[fr];
    match who {
        HC | OC | DC | GM => {
            let c = match who {
                OC => tm.oc.or(tm.head_coach),
                DC => tm.dc.or(tm.head_coach),
                _ => tm.head_coach,
            };
            let (key, teach, rel) = c.map_or(((fr as u64) << 24 ^ 0x07E0 ^ who as u64, 10.0, 10.0), |c| {
                let a = w.coaches[c].measured();
                (w.coaches[c].id as u64 ^ 0xC0AC_0000, a.teaching[group], a.relationships)
            });
            Eye {
                key,
                judge: teach,
                potential: teach,
                athletic: 10.0,
                character: rel,
                say: if who == OC || who == DC { 1.0 } else { 1.4 },
                bias: None,
                home: REGIONS,
                contacts: None,
            }
        }
        k => match tm.scouts.get(k as usize) {
            Some(s) => {
                let know = s.know[group] as f64;
                Eye {
                    key: s.key,
                    judge: 0.6 * s.judge as f64 + 0.4 * know,
                    potential: 0.7 * s.potential as f64 + 0.3 * know,
                    athletic: s.athletic as f64,
                    character: s.character as f64,
                    say: (0.8 + 0.02 * s.conviction as f64) * if s.role == Role::Director { 1.2 } else { 1.0 },
                    bias: Some(s.bias),
                    home: s.home,
                    contacts: None,
                }
            }
            None => Eye {
                key: (fr as u64) << 24 ^ 0x5C0 ^ k as u64,
                judge: 8.0,
                potential: 8.0,
                athletic: 8.0,
                character: 8.0,
                say: 0.6,
                bias: None,
                home: REGIONS,
                contacts: None,
            },
        },
    }
}

fn eye_of(w: &World, src: Src, who: u8, group: usize) -> Eye {
    match src {
        Src::Nfl(t) => eye(w, t, who, group),
        Src::Other(fr) => other_eye(w, fr, who, group),
    }
}

/// `read` for any club's file (SK77): the NFL's, or a CFL club's.
pub(crate) fn read_src(w: &World, src: Src, i: usize, looks: &[Look], ctx: &Ctx) -> Read {
    if let Some(class) = &ctx.shown {
        return read_shown(w, src, i, looks, ctx, class);
    }
    let t = src.key();
    let p = &w.people[i];
    let pos = p.cal.pro_position.unwrap_or(p.player.position);
    let id = p.player.id as u64;
    let group = Group::of(pos) as usize;
    // A U Sports player reads like a player below the FCS: fewer good
    // opponents on his tape (SK77; proposed, not confirmed).
    let division = if p.stage == crate::world::Stage::CflPool {
        Division::D2
    } else {
        p.college.map_or(Division::FBS, |c| w.programs[c].division)
    };
    let vis = match division {
        Division::FBS => 1.0,
        Division::FCS => 1.2,
        _ => 1.5,
    };
    let prog = p.college.map(|c| &w.programs[c]);
    let region = prog.map_or(REGIONS, |g| region_of(g.state));
    let home = region_of(p.home_state);
    let conf_key =
        prog.map_or(0u64, |g| g.conference.bytes().fold(7u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)));
    let k = pos.index();
    let (hm, hs, wm, ws) = ctx.size[k];
    let z_size = clamp(0.5 * (p.player.body.height - hm) / hs + 0.5 * (p.player.body.weight - wm) / ws, -1.5, 1.5);
    let (sm, ss) = ctx.speed[k];
    let z_speed = clamp((p.player.attributes.get(Attr::Speed) - sm) / ss, -1.5, 1.5);
    let z_ath = z_speed;
    // What his tape holds (SK1-SK6).
    let foot = ctx.foot.get(&i).copied().unwrap_or_else(|| footage::footage(w, i));
    let film_f = footage::film_factor(&foot);
    let seen_vs_good = looks.iter().any(|l| matches!(l.kind, LookKind::AllStar | LookKind::Combine));
    let untested = untested_shares(&foot, pos);
    // SK19: how open your practices are when he plays for you.
    let open_f = crate::world::scouting::own::openness_factor(w, p.college);
    // The noise of a scouting year's looks is one draw, the same from the
    // spring meetings to the draft it leads to.
    let of_year = match src {
        Src::Nfl(_) => coming_draft(w),
        Src::Other(_) => w.year,
    } as u64;

    // The people who looked, with their looks counted by category.
    let mut whos: Vec<(u8, [u8; CATS], f64, u8, f64, u8)> = Vec::new(); // who, n per cat, best sd per cat (shared), n pot, best char sd, n char
    let mut best_sd: Vec<[f64; CATS]> = Vec::new();
    let mut meas: Option<f64> = None;
    for l in looks {
        if super::scout_year::folded(l, looks) {
            continue;
        }
        if l.who == EVENT {
            if let Some(sd) = l.kind.measured() {
                meas = Some(meas.map_or(sd, |m: f64| m.min(sd)));
            }
            continue;
        }
        let at = match whos.iter().position(|x| x.0 == l.who) {
            Some(a) => a,
            None => {
                whos.push((l.who, [0; CATS], 0.0, 0, f64::MAX, 0));
                best_sd.push([f64::MAX; CATS]);
                whos.len() - 1
            }
        };
        let tape = !matches!(l.kind, LookKind::Interview | LookKind::Visit | LookKind::AllStar);
        let look_f = if !tape {
            1.0
        } else if l.kind == LookKind::School {
            film_f * open_f
        } else {
            film_f
        };
        for (c, sd) in best_sd[at].iter_mut().enumerate() {
            if let Some(s) = l.kind.sees(c) {
                whos[at].1[c] += 1;
                *sd = sd.min(s * look_f);
            }
        }
        if l.kind.measured().is_none() {
            whos[at].3 += 1;
            let f = if matches!(l.kind, LookKind::Interview | LookKind::Visit) { 1.6 } else { 1.0 };
            whos[at].2 = if whos[at].2 == 0.0 { f } else { whos[at].2.min(f) };
        }
        if let Some(s) = l.kind.character() {
            whos[at].4 = whos[at].4.min(s);
            whos[at].5 += 1;
        }
    }

    // Each category: the blend of everyone who saw it.
    let mut err = [0.0f64; CATS];
    let mut prec = [0.0f64; CATS];
    let mut pot_err = 0.0;
    let mut pot_prec = 0.0;
    let mut risk_err = 0.0;
    let mut risk_prec = 0.0;
    let plast = crate::development::potential_plasticity(p.player.age);
    for (a, x) in whos.iter().enumerate() {
        let e = eye_of(w, src, x.0, group);
        for c in 0..CATS {
            let n = x.1[c];
            if n == 0 {
                continue;
            }
            let f = if c == PHYSICAL { sharp(e.athletic) } else { sharp(e.judge) };
            let sd = f * best_sd[a][c] * vis;
            let lean = key_normal(e.key ^ 0x1EA4 ^ (c as u64) << 56, id);
            let noise = key_normal(e.key ^ 0x0153 ^ (c as u64) << 56 ^ of_year << 40, id);
            let mut v = sd * (LEAN * lean + NOISE * noise / (n as f64).sqrt()) / MIX_SD;
            // The shared leans of the tape (SK2, SK4).
            v += footage::scout_tilt(&foot, e.judge, seen_vs_good, false) * if c == PHYSICAL { 0.5 } else { 1.0 };
            // His bias (topic 2): up to about a third of a misread.
            let tilt = 0.33 * sd;
            v += match e.bias {
                Some(Bias::Size) => tilt * z_size,
                Some(Bias::SmallSchools) if division != Division::FBS => -tilt,
                Some(Bias::Testing) if c != PHYSICAL => tilt * z_ath,
                Some(Bias::Tape) if c == PHYSICAL => -tilt * z_ath,
                Some(Bias::Conference) if conf_key % 12 == e.key % 12 => -tilt,
                Some(Bias::Region) if region == e.home || home == e.home => tilt,
                Some(Bias::Speed) => tilt * z_speed,
                _ => 0.0,
            };
            let mut var = sd * sd * (LEAN * LEAN + NOISE * NOISE / n as f64) / (MIX_SD * MIX_SD);
            // A skill his role never tested is unseen on his tape (SK3):
            // that share of the category reads from the prior.
            let u = untested[c];
            if u > 0.0 {
                let prior = 9.0 * vis;
                v = (1.0 - u) * v + u * prior * key_normal((t as u64) << 48 ^ 0x9A10 ^ (c as u64) << 40, id);
                var = (1.0 - u) * var + u * prior * prior;
            }
            let wgt = e.say / var;
            err[c] += wgt * v;
            prec[c] += wgt;
        }
        if x.3 > 0 {
            let sd = (3.0 + 7.0 * plast) * sharp(e.potential) * vis * x.2;
            let lean = key_normal(e.key ^ 0x9071, id);
            let noise = key_normal(e.key ^ 0x9072 ^ of_year << 40, id);
            let n = x.3 as f64;
            let v = sd * (LEAN * lean + NOISE * noise / n.sqrt()) / MIX_SD;
            let var = sd * sd * (LEAN * LEAN + NOISE * NOISE / n) / (MIX_SD * MIX_SD);
            pot_err += e.say * v / var;
            pot_prec += e.say / var;
        }
        if x.5 > 0 {
            // SK9: in his own region an area scout's people talk to him.
            let known = match e.contacts {
                Some((r, c)) if p.college.is_some_and(|g| region_of(w.programs[g].state) == r) => c,
                _ => 0.0,
            };
            let sd = x.4 * sharp(e.character) * (1.0 - 0.35 * known);
            let n = x.5 as f64;
            let lean = key_normal(e.key ^ 0xC4A2, id);
            let noise = key_normal(e.key ^ 0xC4A3 ^ of_year << 40, id);
            let v = sd * (LEAN * lean + NOISE * noise / n.sqrt()) / MIX_SD;
            let var = sd * sd * (LEAN * LEAN + NOISE * NOISE / n) / (MIX_SD * MIX_SD);
            risk_err += v / var;
            risk_prec += 1.0 / var;
        }
    }
    // The analytics staff's read of his numbers (SK6), on everyone the
    // club files, weighted by how far the GM trusts numbers over film.
    if let Src::Nfl(t) = src
        && w.year >= 2003
        && !looks.is_empty()
        && foot.level == 2
        && foot.snaps >= 100.0
    {
        let club = &w.clubs[t];
        let r = club.support.analytics.rating;
        let skill = if r == 0 { 10.0 } else { r as f64 };
        let say = 0.3 + 0.7 * (1.0 - club.office.gm.film_lean);
        let key = t as u64 ^ 0xA7A;
        let seasons = w.stats.by_player.get(&p.player.id).map_or(1, |v| v.len()).max(1) as f64;
        for c in 1..CATS {
            if c == 6 && !pos.kicks() {
                continue;
            }
            let u = untested[c];
            if u > 0.5 {
                continue;
            }
            let sd = footage::analytics_sd(&foot) * sharp(skill) * if c == MENTAL { 1.3 } else { 1.0 };
            let lean = key_normal(key ^ 0x1EA4 ^ (c as u64) << 56, id);
            let noise = key_normal(key ^ 0x0153 ^ (c as u64) << 56 ^ of_year << 40, id);
            let v = sd * (LEAN * lean + NOISE * noise / seasons.sqrt()) / MIX_SD + footage::analytics_tilt(&foot);
            let var = sd * sd * (LEAN * LEAN + NOISE * NOISE / seasons) / (MIX_SD * MIX_SD);
            err[c] += say * v / var;
            prec[c] += say / var;
        }
    }
    // Shared measurements of the athletic side.
    if let Some(sd) = meas {
        let v = sd * key_normal(0x3EA5 ^ of_year << 40, id);
        err[PHYSICAL] += v / (sd * sd);
        prec[PHYSICAL] += 1.0 / (sd * sd);
    }
    // A category nobody saw: the services' word only (topic 9: a club
    // leans on the consensus for what it barely saw).
    let prior = 9.0 * vis;
    let wt = &WEIGHTS[k];
    let mut now_err = 0.0;
    let mut now_var = 0.0;
    for c in 0..CATS {
        if prec[c] == 0.0 {
            let v = prior * key_normal((t as u64) << 48 ^ 0x9A10 ^ (c as u64) << 40, id);
            err[c] = v / (prior * prior);
            prec[c] = 1.0 / (prior * prior);
        }
        now_err += wt[c] * err[c] / prec[c];
        now_var += wt[c] * wt[c] / prec[c];
    }
    if pot_prec == 0.0 {
        let sd = (3.0 + 7.0 * plast) * 1.6 * vis;
        pot_err = sd * key_normal((t as u64) << 48 ^ 0x9A11, id) / (sd * sd);
        pot_prec = 1.0 / (sd * sd);
    }
    let pot_err = pot_err / pot_prec;
    let now = overall_for(pos, &p.player.attributes) + now_err;
    let pot = now.max(p.player.outlook_at(pos) + pot_err);
    let youth = clamp((23.0 - p.player.age as f64) / 3.0, 0.0, 1.0);
    let q = 0.25 + 0.2 * youth;
    // Traits that can't be coached (D3): clubs pay for measured size,
    // length, speed and burst (the links), about two grade points for one
    // full link once he has tested, less on a film guess. A workout warrior
    // without the skills still grades on his skills first.
    let gift = crate::links::gift(&crate::links::links_at(&p.player, pos));
    let gift_pts = if meas.is_some() { DRAFT_GIFT } else { 0.5 * DRAFT_GIFT } * gift;
    // SK19: your word to this club about one of your players.
    let word = match src {
        Src::Nfl(t) if !w.scouting.own.words.is_empty() => crate::world::scouting::own::word_lift(w, t, p.player.id),
        _ => 0.0,
    };
    // His production, which no club misreads. A GM who trusts the numbers
    // over the film counts it for more, one who doesn't for less.
    let numbers = match src {
        Src::Nfl(t) => 1.0 + 0.6 * (ctx.film_lean - w.clubs[t].office.gm.film_lean),
        Src::Other(_) => 1.0,
    };
    let made = DRAFT_POINTS * numbers * ctx.production.made(p.player.id);
    let tests = crate::outlook::tests(&p.player, pos, err[PHYSICAL] / prec[PHYSICAL]);
    let grade = now + q * (pot - now) + made + tests + gift_pts - competition_discount(division) + word
        - red_flags::points(p) * minds(w, src, p);
    let var = now_var * (1.0 - q) * (1.0 - q) + q * q / pot_prec;
    // The character read: the services' talk only, if nobody asked.
    let risk = if risk_prec > 0.0 {
        true_risk(p) + risk_err / risk_prec
    } else {
        true_risk(p) * 0.3 + 1.2 * key_normal((t as u64) << 48 ^ 0xC4A4, id)
    };
    let visited = looks.iter().any(|l| l.kind == LookKind::Visit);
    Read { grade, var, risk, visited }
}

/// What one look at a man's film misses by, in grade points, for a typical
/// eye and a man seen most of the way (`grade::board::Shown::unsure`): the
/// handful of people who study a top prospect then miss him by about 1.5
/// together, on top of what everyone gets wrong, which gives the real
/// drafts' hits by round. Proposed, not confirmed.
const LOOK_SD: f64 = 3.6;
/// Board numbers in a grade point where clubs pick, about
/// (`grade::prices`).
const NUMBERS: f64 = 1.5;

/// A club's read of a prospect while the combined grade reads the draft: his
/// record's grade with what everyone gets wrong, moved by what its own
/// people see in him (each with his lasting lean, his bias and his say; more
/// looks shrink only his noise) and by how its GM weighs numbers, as a board
/// number. A sharp eye misses by less. Nobody sees a rating, so nobody gets
/// closer to one: a misread is a draw, never a share of the truth.
fn read_shown(w: &World, src: Src, i: usize, looks: &[Look], ctx: &Ctx, class: &Class) -> Read {
    let t = src.key();
    let p = &w.people[i];
    let pos = p.player.position;
    let id = p.player.id as u64;
    let man = class.get(i);
    let group = Group::of(pos) as usize;
    let prog = p.college.map(|c| &w.programs[c]);
    let region = prog.map_or(REGIONS, |g| region_of(g.state));
    let home = region_of(p.home_state);
    let conf_key =
        prog.map_or(0u64, |g| g.conference.bytes().fold(7u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)));
    let small = prog.is_some_and(|g| g.division != Division::FBS);
    // The people who watched him play or practise, and how often each did.
    // An interview says nothing about his film, and his test day is on
    // everyone's card already.
    let mut whos: Vec<(u8, u8)> = Vec::new();
    for l in looks {
        if l.who == EVENT || matches!(l.kind, LookKind::Interview | LookKind::Visit) {
            continue;
        }
        match whos.iter_mut().find(|x| x.0 == l.who) {
            Some(x) => x.1 = x.1.saturating_add(1),
            None => whos.push((l.who, 1)),
        }
    }
    let look = crate::world::grade::size("LOOK", LOOK_SD);
    // Each read as (his miss, how much it counts).
    let mut reads: Vec<(f64, f64)> = Vec::new();
    let seen_by = |key: u64, sd: f64, n: f64, say: f64, tilt: f64| {
        let lean = key_normal(key ^ 0x1EA4, id);
        let noise = key_normal(key ^ 0x0153 ^ (w.year as u64) << 40, id);
        let miss = sd * (LEAN * lean + NOISE * noise / n.sqrt()) / MIX_SD + tilt * sd;
        (miss, say * MIX_SD * MIX_SD / (sd * sd * (LEAN * LEAN + NOISE * NOISE / n)))
    };
    for &(who, n) in &whos {
        let e = eye_of(w, src, who, group);
        // His bias (topic 2): up to a third of a misread, by what anyone
        // can see of the man.
        let tilt = 0.33
            * match e.bias {
                Some(Bias::Size) => man.size,
                Some(Bias::SmallSchools) if small => -1.0,
                Some(Bias::Testing | Bias::Speed) => man.speed,
                Some(Bias::Tape) => -man.speed,
                Some(Bias::Conference) if conf_key % 12 == e.key % 12 => -1.0,
                Some(Bias::Region) if region == e.home || home == e.home => 1.0,
                _ => 0.0,
            };
        reads.push(seen_by(e.key, look * sharp(e.judge) * man.unsure, f64::from(n), e.say, tilt));
    }
    // The analytics staff's read of his numbers (SK6), by how far the GM
    // trusts numbers over film.
    if let Src::Nfl(t) = src
        && w.year >= 2003
        && !looks.is_empty()
        && man.grade.seen >= 0.2
    {
        let club = &w.clubs[t];
        let r = club.support.analytics.rating;
        let skill = if r == 0 { 10.0 } else { r as f64 };
        let say = 0.3 + 0.7 * (1.0 - club.office.gm.film_lean);
        reads.push(seen_by(t as u64 ^ 0xA7A, look * sharp(skill) * man.unsure, 1.0, say, 0.0));
    }
    // Nobody of its own watched him: the services' word, read loosely.
    if reads.is_empty() {
        reads.push(seen_by((t as u64) << 48 ^ 0x9A10, look * man.unsure, 1.0, 1.0, 0.0));
    }
    let prec: f64 = reads.iter().map(|x| x.1).sum();
    let err: f64 = reads.iter().map(|x| x.0 * x.1).sum::<f64>() / prec;
    // A GM who trusts the numbers over the film counts his season for more,
    // one who doesn't for less.
    let numbers = match src {
        Src::Nfl(t) => 0.6 * (ctx.film_lean - w.clubs[t].office.gm.film_lean),
        Src::Other(_) => 0.0,
    } * (man.grade.parts.stats + man.grade.parts.awards);
    // SK19: your word to this club about one of your players.
    let word = match src {
        Src::Nfl(t) if !w.scouting.own.words.is_empty() => crate::world::scouting::own::word_lift(w, t, p.player.id),
        _ => 0.0,
    };
    let g = man.grade.grade + man.shared + err + numbers;
    Read {
        grade: board::slid(class.prices.number(pos, g), red_flags::cost(p) * minds(w, src, p)) + word,
        var: NUMBERS * NUMBERS / prec,
        risk: risk_shown(t, p),
        visited: looks.iter().any(|l| l.kind == LookKind::Visit),
    }
}

/// A club's read of a man's character from his record alone, in the board's
/// standard deviations: 0 for a man who has given nobody a reason to ask. What
/// is on his record worries every club, more the more it costs him, each by
/// what it hears of him: about one in five takes a man off its board whose
/// college sent him off (proposed, not confirmed).
fn risk_shown(t: usize, p: &crate::world::Person) -> f64 {
    let cost = red_flags::cost(p);
    if cost == 0.0 { 0.0 } else { 0.5 * cost.min(1.0) - 0.8 * heard(t, p) }
}

/// Where a man of this class tested, as the clubs' files have it.
pub(crate) fn tested(w: &World, i: usize) -> Option<crate::world::scouting::Kind> {
    use crate::world::scouting::Kind;
    let id = w.people[i].player.id;
    let mut at = None;
    for l in w.clubs.iter().filter_map(|c| c.files.get(&id)).flatten().filter(|l| l.who == EVENT) {
        match l.kind {
            LookKind::Combine => return Some(Kind::Combine),
            LookKind::ProDay => at = Some(Kind::ProDay),
            _ => {}
        }
    }
    at
}

/// What the public makes of a prospect on the scale the clubs' reads are on.
fn public_grade(w: &World, i: usize) -> f64 {
    let on = crate::world::grade::on(w);
    w.people[i].cal.draft_read.map_or(0.0, |r| if on { r.score } else { r.grade })
}

/// Each category's share (by the position's weights) of skills his role
/// never tested (SK3).
fn untested_shares(f: &Footage, pos: Position) -> [f64; CATS] {
    let mut tot = [0.0f64; CATS];
    let mut un = [0.0f64; CATS];
    for a in Attr::ALL {
        let wt = weight(pos, a);
        tot[cat(a)] += wt;
        if !footage::role_seen(f, a, pos) {
            un[cat(a)] += wt;
        }
    }
    let mut out = [0.0; CATS];
    for c in 0..CATS {
        if tot[c] > 0.0 {
            out[c] = un[c] / tot[c];
        }
    }
    out
}

/// Every club's read of the prospects in its files, on all cores (each
/// read is keyed, so the result is the same on any machine).
pub(crate) fn reads(w: &World, people: &[usize]) -> Vec<HashMap<usize, Read>> {
    reads_in(w, people, &Ctx::new(w, people))
}

fn reads_in(w: &World, people: &[usize], ctx: &Ctx) -> Vec<HashMap<usize, Read>> {
    (0..w.clubs.len())
        .into_par_iter()
        .map(|t| {
            let files = &w.clubs[t].files;
            people
                .iter()
                .filter_map(|&i| files.get(&w.people[i].player.id).map(|f| (i, read(w, t, i, f, ctx))))
                .collect()
        })
        .collect()
}

fn file(w: &mut World, t: usize, i: usize, who: u8, kind: LookKind, date: Date) {
    let id = w.people[i].player.id;
    file_all(w, vec![(t, id, Look { who, kind, date })]);
}

/// Puts looks in the clubs' files: (club, player id, look).
pub(super) fn file_all(w: &mut World, looks: Vec<(usize, u32, Look)>) {
    let mut n = 0;
    for (t, id, l) in looks {
        // A scout's look needs a scout in that place (a club with no
        // department has no one to send).
        if l.who < GM && l.who as usize >= w.clubs[t].scouts.len() {
            debug_assert!(false, "club {t} has no scout {}", l.who);
            continue;
        }
        w.clubs[t].files.entry(id).or_default().push(l);
        n += 1;
    }
    let year = w.year;
    w.market.year_mut(year).scout_looks += n;
}

/// A department has changed: every look in the club's files keeps the man
/// who took it. `before` is the department as the looks name it; a man who
/// has left goes to the club's former scouts while a file still names him.
pub(crate) fn settle(w: &mut World, t: usize, before: &[Scout]) {
    let club = &mut w.clubs[t];
    let was = std::mem::take(&mut club.former);
    if club.files.is_empty() {
        return;
    }
    let mut ids: Vec<u32> = club.files.keys().copied().collect();
    ids.sort_unstable();
    let mut former: Vec<Scout> = Vec::new();
    for id in ids {
        let Some(looks) = club.files.get_mut(&id) else { continue };
        looks.retain_mut(|l| {
            if l.who >= GM {
                return true;
            }
            let man = if l.who < FORMER { before.get(l.who as usize) } else { was.get((l.who - FORMER) as usize) };
            let Some(man) = man else { return false };
            let gone = |v: &[Scout]| v.iter().position(|s| s.key == man.key);
            if let Some(k) = gone(&club.scouts) {
                l.who = k as u8;
                return true;
            }
            let k = gone(&former).unwrap_or_else(|| {
                former.push(man.clone());
                former.len() - 1
            });
            l.who = FORMER.saturating_add(k as u8);
            l.who < GM
        });
    }
    club.files.retain(|_, v| !v.is_empty());
    club.former = former;
}

/// The draft the clubs are working toward: this year's until it has been
/// held, then next year's (the fall, the all-star games in January).
pub(crate) fn coming_draft(w: &World) -> i32 {
    let held = w.today > w.dates.draft[2].date || w.scouting.nfl_year.held == w.year;
    if held { w.year + 1 } else { w.year }
}

/// The clubs that scout now: those that pick in the coming draft (a new
/// club from the spring before its first draft; trial 9 crashed in 1995
/// when the Panthers and the Jaguars had a draft but no scouts).
pub(crate) fn clubs(w: &World) -> Vec<usize> {
    let draft_year = coming_draft(w);
    (0..w.clubs.len()).filter(|&t| super::super::franchise::active_in(w, t, draft_year)).collect()
}

// --- The scouting year (topic 3) ------------------------------------------------------------

/// An area scout's school calls in a fall: about 35-45 (topic 3), fewer
/// with the long flights of the West and the mountains; a club outside the
/// services spends the fee on more travel (proposed, not confirmed).
pub(super) fn fall_calls(s: &Scout, regions: &[u8], member: bool, lent: f64) -> usize {
    let travel = if regions.iter().any(|&r| r >= 6) { 0.85 } else { 1.0 };
    let own_way = if member { 1.0 } else { 1.12 };
    (38.0 * (0.75 + 0.025 * s.work as f64) * travel * lent * own_way).round() as usize
}

/// The calls in order: the schools by their draw, a big program (three or
/// more listed seniors) twice, up to `calls`.
pub(super) fn visit_list(schools: &[usize], count: &[usize], calls: usize) -> Vec<usize> {
    let mut visits: Vec<usize> = Vec::new();
    for &c in schools {
        if visits.len() >= calls {
            break;
        }
        visits.push(c);
        if count[c] >= 3 && visits.len() < calls {
            visits.push(c);
        }
    }
    visits
}

/// The fall's list: the class's seniors by program (four-year programs),
/// the top 5 × draft slots by last December's read, the bars an unlisted
/// senior must clear (the list's median overall, and its median man at 24,
/// lane DL1) and each program's draw (its listed seniors, the best counting
/// most).
pub(super) struct FallList {
    pub seniors: Vec<Vec<usize>>,
    pub on_list: HashSet<usize>,
    pub bar: f64,
    pub bar24: f64,
    pub pull: Vec<f64>,
    pub count: Vec<usize>,
    /// Each senior's record today as a board number, while the combined
    /// grade reads the draft: a scout's eye starts from what the man has
    /// done, never from what he is rated.
    pub shown: Option<HashMap<usize, f64>>,
}

/// The share of a senior's room to his ceiling that closes each year on the
/// way to 24 (the developer's loop, lane DL1): the middle of a technique
/// skill's base growth rate, 0.12 to 0.20 of the gap a year
/// (`docs/reference/how-it-works/development.md`, "Growth toward the
/// ceiling"). Proposed, not confirmed.
pub const AT24_RATE: f64 = 0.15;

/// The man at 24 (lane DL1): his overall now and the share of his room to
/// his ceiling that closes by his 24th birthday. A man 24 or older is what
/// he is.
pub(crate) fn at_24(p: &crate::player::Player) -> f64 {
    let now = p.overall();
    let room = (p.outlook() - now).max(0.0);
    let years = (24.0 - crate::body::age_now(p)).max(0.0);
    now + room * (1.0 - (1.0 - AT24_RATE).same_powf(years))
}

/// How many men the draft takes at this world's size.
pub(super) fn draft_slots(w: &World) -> usize {
    (crate::career::PIPELINE.draft_picks * w.options.scale).round().max(1.0) as usize
}

/// Each of `men`'s record today as a board number: what he has done, with
/// what everyone gets wrong about him (`grade::board`).
pub(super) fn records(w: &World, men: &[usize]) -> HashMap<usize, f64> {
    let class = Class::of(w, men, coming_draft(w));
    men.iter().map(|&i| (i, class.number(w, i))).collect()
}

/// [`list_medians`] from a list's records: the middle one, twice, since
/// nobody projects a man while the combined grade is on.
fn record_bars(mut numbers: Vec<f64>) -> (f64, f64) {
    numbers.sort_by(f64::same_cmp);
    let bar = numbers.get(numbers.len() / 2).copied().unwrap_or(70.0);
    (bar, bar)
}

/// The median man of a list today and at 24.
fn list_medians<'a>(list: impl Iterator<Item = &'a crate::player::Player> + Clone) -> (f64, f64) {
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::same_cmp);
        v.get(v.len() / 2).copied()
    };
    let bar = median(list.clone().map(|p| p.overall()).collect()).unwrap_or(60.0);
    (bar, median(list.map(at_24).collect()).unwrap_or(bar))
}

/// The bars an unlisted senior must clear, from a spring list as its men
/// stand today.
pub(super) fn list_bars(w: &World, list: &[u32]) -> (f64, f64) {
    let men: Vec<usize> = list.iter().filter_map(|&id| w.person_at(id)).collect();
    if crate::world::grade::on(w) {
        return record_bars(list.iter().filter_map(|&id| super::scout_year::record(w, id)).collect());
    }
    list_medians(men.iter().map(|&i| &w.people[i].player))
}

pub(super) fn fall_list(w: &World) -> FallList {
    let window = crate::world::scouting::public::Window::of(w);
    let mut seniors: Vec<Vec<usize>> = vec![Vec::new(); w.programs.len()];
    let mut listed: Vec<(usize, f64)> = Vec::new();
    for (i, p) in w.people.iter().enumerate() {
        if p.stage != Stage::College || !window.listed(w, i) {
            continue;
        }
        let Some(c) = p.college else { continue };
        seniors[c].push(i);
        if let Some(r) = p.cal.draft_read {
            listed.push((i, r.score));
        }
    }
    let slots = draft_slots(w);
    let shown = crate::world::grade::on(w).then(|| {
        let men: Vec<usize> = seniors.iter().flatten().copied().collect();
        records(w, &men)
    });
    // The world's first fall has no reads from last year: the services
    // list by what a senior is now.
    if listed.is_empty() {
        let now = |i: usize| match &shown {
            Some(m) => m.get(&i).copied().unwrap_or(0.0),
            None => w.people[i].player.overall(),
        };
        listed = seniors.iter().flatten().map(|&i| (i, now(i))).collect();
    }
    listed.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    listed.truncate(slots * 5);
    let on_list: HashSet<usize> = listed.iter().map(|x| x.0).collect();
    let (bar, bar24) = match &shown {
        Some(m) => record_bars(listed.iter().filter_map(|x| m.get(&x.0).copied()).collect()),
        None => list_medians(listed.iter().map(|x| &w.people[x.0].player)),
    };
    let top = listed.first().map_or(0.0, |x| x.1);
    let mut pull = vec![0.0f64; w.programs.len()];
    let mut count = vec![0usize; w.programs.len()];
    for &(i, s) in &listed {
        if let Some(c) = w.people[i].college {
            pull[c] += (-(top - s) / 8.0).same_exp() + 0.2;
            count[c] += 1;
        }
    }
    FallList { seniors, on_list, bar, bar24, pull, count, shown }
}

/// A region's programs with seniors, by their draw.
pub(super) fn region_schools(w: &World, fl: &FallList, r: u8) -> Vec<usize> {
    let mut v: Vec<usize> =
        (0..w.programs.len()).filter(|&c| !fl.seniors[c].is_empty() && region_of(w.programs[c].state) == r).collect();
    v.sort_by(|&a, &b| fl.pull[b].same_cmp(&fl.pull[a]).then(a.cmp(&b)));
    v
}

/// A service's spring list: its top 5 × draft slots by its grade.
pub(super) fn service_list(
    w: &World,
    fl: &FallList,
    slots: usize,
    svc: crate::world::scouting::own::Service,
) -> HashSet<usize> {
    use crate::world::scouting::own::{service_grade, service_miss};
    let men = fl.seniors.iter().flatten();
    let mut v: Vec<(usize, f64)> = match &fl.shown {
        Some(m) => men.filter_map(|&i| Some((i, m.get(&i)? + service_miss(w, svc, i)?))).collect(),
        None => men.filter_map(|&i| service_grade(w, svc, i).map(|g| (i, g))).collect(),
    };
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().take(slots * 5).map(|x| x.0).collect()
}

/// Whether an unlisted senior is one of this scout's own names: his eye and
/// his sources (trainers, coaches) put him on the radar, his read of the man
/// today against the list's median, or his read of the man at 24 against
/// the list's median man at 24 (lane DL1), each with his eye's miss. While
/// the combined grade reads the draft, his eye starts from the man's record
/// (`scout_year::record`), and nobody reads the man at 24.
pub(super) fn own_name(w: &World, s: &Scout, i: usize, (bar, bar24): (f64, f64)) -> bool {
    let p = &w.people[i].player;
    let id = p.id as u64;
    let miss = 5.0 * sharp(s.judge as f64);
    let seen = |now: f64| now + miss * key_normal(s.key ^ 0xD15C, id);
    let stands_out = if crate::world::grade::on(w) {
        super::scout_year::record(w, p.id).is_some_and(|now| seen(now) >= bar)
    } else {
        seen(p.overall()) >= bar || at_24(p) + miss * key_normal(s.key ^ 0xD15E, id) >= bar24
    };
    stands_out && key_uniform(s.key ^ 0xD15D, id) < 0.4 + 0.03 * (s.network as f64 - 10.0)
}

/// Who a scout writes up on a school call: the program's listed seniors (by
/// player id in `list`), and his own names.
pub(super) fn called_on(
    w: &World,
    window: &crate::world::scouting::public::Window,
    s: &Scout,
    program: usize,
    list: &[u32],
    bars: (f64, f64),
) -> Vec<usize> {
    let mut men: Vec<usize> = w.programs[program]
        .roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].stage == Stage::College && window.listed(w, i))
        .filter(|&i| list.binary_search(&w.people[i].player.id).is_ok() || own_name(w, s, i, bars))
        .collect();
    men.sort_unstable();
    men
}

/// Your scout sent to a region (topic 3, minor bug 265). In the fall his
/// week's school calls go to its programs, the best first and on from
/// where he left off, at his work rate (two to four a week, one a day from
/// the Wednesday); each is a day he isn't on his own route
/// (`scout_year`). The rest of the year he studies the film of the
/// region's prospects (seniors and declared men), five a week.
pub(crate) fn region_week(w: &mut World, t: usize, k: u8, region: u8, d: Date, since: Date) {
    let Some(s) = w.clubs.get(t).and_then(|c| c.scouts.get(k as usize)).cloned() else { return };
    if region >= REGIONS {
        return;
    }
    // Weeks from his start in this part of the scouting year.
    let (from, to) = super::scout_year::calls(coming_draft(w) - 1);
    let start = if d >= from { since.max(from) } else { since };
    let week = ((d.0 - start.0).max(0) / 7) as usize;
    let window = crate::world::scouting::public::Window::of(w);
    if d >= from && d <= to {
        let fl = fall_list(w);
        let member = matches!(
            crate::world::scouting::own::service_of(w, t),
            crate::world::scouting::own::Service::National | crate::world::scouting::own::Service::Blesto
        );
        let schools = region_schools(w, &fl, region);
        let visits = visit_list(&schools, &fl.count, usize::MAX);
        if visits.is_empty() {
            return;
        }
        let weeks = (to.0 - from.0 + 1) as f64 / 7.0;
        let per = (fall_calls(&s, &[region], member, 1.0) as f64 / weeks).round().max(1.0) as usize;
        let mut looks = Vec::new();
        for j in 0..per {
            let date = d.add(j as i32);
            if date > to {
                break;
            }
            let c = visits[(week * per + j) % visits.len()];
            let list = super::scout_year::list_of(w, t);
            for i in called_on(w, &window, &s, c, list, super::scout_year::bars(w)) {
                looks.push((t, w.people[i].player.id, Look { who: k, kind: LookKind::School, date }));
            }
        }
        file_all(w, looks);
    } else {
        let mut v: Vec<(f64, usize)> = w
            .people
            .iter()
            .enumerate()
            .filter(|&(i, p)| {
                window.listed(w, i)
                    && p.college.is_some_and(|c| {
                        w.programs[c].division != Division::JUCO && region_of(w.programs[c].state) == region
                    })
            })
            .filter_map(|(i, p)| p.cal.draft_read.map(|r| (r.score, i)))
            .collect();
        v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        v.truncate(60);
        if v.is_empty() {
            return;
        }
        for j in 0..5.min(v.len()) {
            let i = v[(week * 5 + j) % v.len()].1;
            file(w, t, i, k, LookKind::Film, d);
        }
    }
}

/// The coming draft's men any club has a file on (place in the world),
/// sorted: the declared, and seniors who can still go (`Window::listed`). A
/// file on an underclassman (a GM's look at the man his club hunts, a high
/// school coach's word) doesn't put him on this draft's lists (minor bug 265).
pub(super) fn filed(w: &World) -> Vec<usize> {
    let ids: HashSet<u32> = w.clubs.iter().flat_map(|c| c.files.keys().copied()).collect();
    let window = crate::world::scouting::public::Window::of(w);
    (0..w.people.len()).filter(|&i| ids.contains(&w.people[i].player.id) && window.listed(w, i)).collect()
}

/// An all-star game (its practice week): every club's area scout for the
/// player's region watches him all week, and at the Senior Bowl a
/// national scout too.
pub(crate) fn all_star(w: &mut World, game: &str, players: &[usize]) {
    let date = w.today;
    for t in clubs(w) {
        let scouts = &w.clubs[t].scouts;
        let nats = nationals(scouts);
        let mut looks = Vec::new();
        for (k, &i) in players.iter().enumerate() {
            let region = w.people[i].college.map_or(0, |c| region_of(w.programs[c].state));
            if let Some(a) = area_scout(scouts, region) {
                looks.push((i, a));
            }
            if game == "Senior Bowl" && !nats.is_empty() {
                looks.push((i, nats[k % nats.len()]));
            }
        }
        for (i, who) in looks {
            file(w, t, i, who, LookKind::AllStar, date);
        }
    }
}

/// The combine (topic 10): its measurements go into every club's file
/// (the same numbers for all; none in a year its workouts were
/// cancelled), and each club's formal interviews, 60 of 15 minutes until
/// 2019 and 45 of 18 from 2020 (real), go to the top of its board.
pub(crate) fn combine(w: &mut World, invited: &[usize]) {
    if w.clubs.is_empty() {
        return;
    }
    let date = w.today;
    let workouts = !crate::calendar::anchors::cancelled("combine workouts", w.dates.season);
    let interviews = if w.year >= 2020 { 45 } else { 60 };
    let r = reads(w, invited);
    for t in clubs(w) {
        if workouts {
            for &i in invited {
                // A prospect whose camp keeps him out of the workouts tests at his pro day.
                if !skips(w, i) {
                    file(w, t, i, EVENT, LookKind::Combine, date);
                }
            }
        }
        let mut list: Vec<(usize, f64)> =
            invited.iter().map(|&i| (i, r[t].get(&i).map_or_else(|| public_grade(w, i), |x| x.grade))).collect();
        list.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        // Your war room's own interview list goes first.
        let mine = super::super::scouting::predraft::seat_list(w, t, super::super::scouting::predraft::LIST_INTERVIEW);
        let mut take = interviews;
        if !mine.is_empty() {
            let pick: Vec<usize> =
                mine.iter().filter_map(|id| invited.iter().copied().find(|&i| w.people[i].player.id == *id)).collect();
            // Sandbox mode's contact rules: every name on your list is
            // interviewed (only your club has a list).
            if w.sandbox(crate::world::sandbox::Switch::ContactRules) {
                take = take.max(pick.len());
            }
            list.retain(|x| !pick.contains(&x.0));
            for (k, i) in pick.into_iter().enumerate() {
                list.insert(k, (i, 0.0));
            }
        }
        let d = director(&w.clubs[t].scouts);
        for &(i, _) in list.iter().take(take) {
            file(w, t, i, d, LookKind::Interview, date);
        }
    }
    if workouts {
        let here: Vec<usize> = invited.iter().copied().filter(|&i| !skips(w, i)).collect();
        crate::world::grade::test_day(w, &here, crate::world::scouting::Kind::Combine);
    }
    super::super::scouting::predraft::combine_moments(w, invited);
}

fn skips(w: &World, i: usize) -> bool {
    w.scouting.predraft.has(w.people[i].player.id, super::super::scouting::predraft::SKIP_COMBINE)
}

/// A program's pro day: the prospects the combine didn't test (or every
/// one, in a year without combine workouts) are measured, and each club
/// with one of them high on its board sends a coach to run the drills.
pub(crate) fn pro_day(w: &mut World, program: usize, date: Date) {
    if w.clubs.is_empty() {
        return;
    }
    let workouts = !crate::calendar::anchors::cancelled("combine workouts", w.dates.season);
    // Found on all cores, in person order (world speed lane).
    let here: Vec<usize> = (0..w.people.len())
        .into_par_iter()
        .with_min_len(4096)
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Declared && p.college.is_some_and(|c| w.programs[c].id == program)
        })
        .collect();
    if here.is_empty() {
        return;
    }
    let r = reads(w, &here);
    // SK20: who came. A club sends a scout when it reads anyone here as
    // draftable, a head man (head coach, coordinator or GM) for a likely
    // first two rounds (proposed, not confirmed).
    let mut came = 0u8;
    let mut head_clubs: Vec<u8> = Vec::new();
    for t in clubs(w) {
        let best = here.iter().filter_map(|i| r[t].get(i).map(|x| x.grade)).fold(f64::MIN, f64::max);
        if best >= 60.0 {
            came = came.saturating_add(1);
        }
        if best >= 74.0 {
            head_clubs.push(t as u8);
        }
    }
    let mine = crate::world::scouting::readers::seat_staff(w).is_some_and(
        |s| matches!(s, crate::world::scouting::readers::Staff::Program(p) if w.programs[p].id == program),
    );
    w.scouting.pro_days.push(crate::world::scouting::own::ProDayCount {
        program: program as u16,
        year: w.year as i16,
        clubs: came,
        heads: head_clubs.len() as u8,
        tested: here.len().min(255) as u8,
        head_clubs: if mine { head_clubs.clone() } else { Vec::new() },
        players: if mine { here.iter().map(|&i| w.people[i].player.id).collect() } else { Vec::new() },
    });
    let keep = w.year as i16 - 3;
    w.scouting.pro_days.retain(|x| x.year >= keep);
    if let Some(k) = w.programs.iter().position(|g| g.id == program) {
        w.programs[k].pro_day = crate::world::scouting::own::pro_day_pull(w, program) as f32;
    }
    let new: Vec<usize> =
        here.iter().copied().filter(|&i| !(workouts && w.people[i].cal.combine_invite && !skips(w, i))).collect();
    crate::world::grade::test_day(w, &new, crate::world::scouting::Kind::ProDay);
    for t in clubs(w) {
        for &i in &here {
            let tested = workouts && w.people[i].cal.combine_invite && !skips(w, i);
            if !tested {
                file(w, t, i, EVENT, LookKind::ProDay, date);
            }
            // A club sends a coach to a prospect it grades as draftable; a
            // quarterback who throws only for some clubs throws for those
            // (F20).
            if r[t].get(&i).is_some_and(|x| x.grade >= 66.0) && crate::world::scouting::predraft::throws_for(w, i, t) {
                let pos = w.people[i].player.position;
                let who = if pos.is_specialist() {
                    HC
                } else if Group::of(pos) as usize <= Group::OL as usize {
                    OC
                } else {
                    DC
                };
                file(w, t, i, who, LookKind::Coach, date);
            }
        }
    }
}

// --- The board (topic 9) --------------------------------------------------------------------

/// A club's board: its grade of each prospect on the aligned scale, and
/// its do-not-draft list.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Board {
    pub grade: HashMap<usize, f64>,
    pub dnd: HashSet<usize>,
    /// How many of the prospects it had a file on.
    pub filed: usize,
    /// Its character read of each filed prospect (standard deviations of
    /// risk; above zero is worse), for the war room's character line.
    #[serde(default)]
    pub risk: HashMap<usize, f32>,
    /// Your director's picks to take off the board that wait for your word
    /// (F21, "Ask me before taking anyone off the board"), with why.
    #[serde(default)]
    pub asked: HashMap<usize, String>,
    /// What his fit to the club's own systems added to its grade (section
    /// 7, topic 9: a 3-4 club and a 4-3 club see the same edge rusher
    /// differently), in grade points, for the prospects whose fit its file
    /// can read.
    #[serde(default)]
    pub fit: HashMap<usize, f32>,
    /// The job it graded each filed prospect for in its scheme (`roles`).
    #[serde(default)]
    pub role: HashMap<usize, super::roles::Job>,
    /// The men its doctors failed on their physical, and the ones it took
    /// off for their character: why they went unpicked (`passed_over`).
    #[serde(default)]
    pub failed: HashSet<usize>,
    /// The men its doctors have a major concern on, failed or not.
    #[serde(default)]
    pub worried: HashSet<usize>,
    #[serde(default)]
    pub character: HashSet<usize>,
}

/// Each club's board from its own files (topic 9): its read of each
/// prospect, aligned across positions like the December read, blended
/// with the public grade by how much it saw (a GM who trusts his own
/// grades leans on the public less), less what its character read costs;
/// a do-not-draft line for the worst reads. Prospects it never looked at
/// get the public grade and a rough read of its own from the services.
pub(crate) fn boards(w: &World, pool: &[(usize, f64)], scale: &crate::world::draft_scale::DraftScale) -> Vec<Board> {
    let people: Vec<usize> = pool.iter().map(|x| x.0).collect();
    let ctx = Ctx::new(w, &people);
    let r = reads_in(w, &people, &ctx);
    (0..w.nfl.len()).into_par_iter().map(|t| board_from(w, t, pool, scale, r.get(t), &ctx)).collect()
}

/// One club's board (your war room's, on its screens), the same way.
pub(crate) fn board_for(
    w: &World,
    t: usize,
    pool: &[(usize, f64)],
    scale: &crate::world::draft_scale::DraftScale,
) -> Board {
    let people: Vec<usize> = pool.iter().map(|x| x.0).collect();
    let ctx = Ctx::new(w, &people);
    let r: HashMap<usize, Read> = match w.clubs.get(t) {
        Some(c) => people
            .iter()
            .filter_map(|&i| c.files.get(&w.people[i].player.id).map(|f| (i, read(w, t, i, f, &ctx))))
            .collect(),
        None => HashMap::new(),
    };
    board_from(w, t, pool, scale, Some(&r), &ctx)
}

/// What a spread of a prospect's work in the week (`WORK_APART` points) is
/// worth on a board, in points of the board's grade: what it adds to a pro over
/// his first five seasons beside a man of the same grade, men who left the
/// league counted (0.2 in his first, 0.5 in his fourth; two national classes).
/// Proposed, not confirmed.
const WORK_BOARD: f64 = 0.5;
/// The usual prospect's work ethic and how far prospects lie apart in it.
const WORK_USUAL: f64 = 12.6;
const WORK_APART: f64 = 3.4;

/// What a file's read of his work in the week moves him on a board: nothing
/// while nobody has told them, and less the less sure they are.
pub(crate) fn week_board(t: crate::world::scouting::file::TraitRead, need: f64) -> f64 {
    if !t.seen {
        return 0.0;
    }
    let trust = WORK_APART * WORK_APART / (WORK_APART * WORK_APART + t.sd * t.sd);
    WORK_BOARD * need * trust * (t.centre - WORK_USUAL) / WORK_APART
}

/// How much a club needs its men to work, about 1: a strong team can carry a
/// man who doesn't, and a bad one, already against the odds, would rather
/// have hard workers (Cain, 26 December 2026). By how its starters stand
/// beside the league's (proposed, not confirmed: 0.6 for the best rosters,
/// 1.4 for the worst).
pub(crate) fn needs_workers(w: &World, t: usize) -> f64 {
    let clubs = crate::world::franchise::active_teams_in(w, w.year);
    let usual = clubs.iter().map(|&t| w.nfl[t].strength()).sum::<f64>() / clubs.len().max(1) as f64;
    2.0 / (1.0 + (0.5 * (w.nfl[t].strength() - usual) / 1.5).same_exp())
}

fn board_from(
    w: &World,
    t: usize,
    pool: &[(usize, f64)],
    scale: &crate::world::draft_scale::DraftScale,
    r: Option<&HashMap<usize, Read>>,
    ctx: &Ctx,
) -> Board {
    let seed = w.options.seed as u64 ^ (w.year as u64) << 24;
    let mut b = Board::default();
    if t >= w.clubs.len() {
        return b;
    }
    let trust_public = 1.5 - w.clubs[t].office.gm.overconfidence;
    // SK17: the GM's own hard minimums take a player off the board (yours
    // at a club you run: the ones you set to drop).
    let gm = &w.clubs[t].office.gm;
    let seat = crate::world::scouting::readers::seat_front_office(w) == Some(t);
    let mins: Vec<crate::world::scouting::own::Minimum> = if seat {
        w.scouting.own.minimums.iter().filter(|m| m.drop).copied().collect()
    } else {
        crate::world::scouting::own::ai_minimums(
            gm.name.bytes().fold(gm.since as u64, |h, b| h.wrapping_mul(131).wrapping_add(b as u64)),
        )
    };
    // F21: your instructions to your department, at your club only.
    use crate::world::scouting::dept::Instruction as In;
    let said = |x: In| seat && w.scouting.dept.instructions.contains(&x);
    let (ask_first, fit_first, numbers_first) = (said(In::AskBeforeDnd), said(In::SchemeFit), said(In::Analytics));
    let need = needs_workers(w, t);
    // The scouts' and the services' word on a man, by how much each knows.
    let blend = |x: &Read, own: f64, public: f64| {
        let v_own = 1.0 / x.var.max(0.25);
        let v_pub = trust_public / 16.0;
        (v_own * own + v_pub * public) / (v_own + v_pub)
    };
    // A club ranks the men at each position itself and lines its own rankings
    // up at the depths the league drafts to. Its scouts' grades run apart
    // from the services' by position (they saw the tests, and they pay for
    // gifts), so put on the services' line one class's tackles stood 8 points
    // too high on every board and took 15 picks of 100 for 7 of the jobs.
    let spot = |i: usize| crate::world::draft_scale::pro_spot(&w.people[i]);
    let services = |i: usize| w.people[i].cal.draft_read.map(|d| d.grade);
    let own_line = ctx.shown.is_none().then(|| {
        let reads: Vec<(crate::positions::Position, f64)> = pool
            .iter()
            .filter_map(|&(i, _)| {
                let g = match (r.and_then(|r| r.get(&i)), services(i)) {
                    (Some(x), Some(raw)) => blend(x, x.grade, raw),
                    (Some(x), None) => x.grade,
                    (None, raw) => raw?,
                };
                Some((spot(i), g))
            })
            .collect();
        scale.lined_up(&reads)
    });
    let align = own_line.as_ref().unwrap_or(&scale.align);
    // Each job grade's lift, centred per position after the loop.
    let mut lifts: Vec<(usize, f64)> = Vec::new();
    for &(i, public) in pool {
        let p = &w.people[i];
        let id = p.player.id as u64;
        // The services' word, on the club's own line.
        let public = match (&own_line, services(i)) {
            (Some(a), Some(raw)) => public + a.align(spot(i), raw) - scale.align.align(spot(i), raw),
            _ => public,
        };
        match r.and_then(|r| r.get(&i)) {
            Some(x) => {
                b.filed += 1;
                // The combined grade's reads are board numbers already.
                let shown = ctx.shown.as_ref().map(|c| c.get(i));
                let own = match shown {
                    Some(_) => x.grade,
                    None => align.align(spot(i), x.grade),
                };
                let mut g = blend(x, own, public);
                // His character as the club reads it (section 6
                // traits): a real worry costs up to a few points. The
                // combined grade's clubs only have his record, and it has
                // cost him already.
                if shown.is_none() {
                    g -= 1.0 * (x.risk - 0.5).max(0.0);
                }
                let mut off: Option<&str> = None;
                if x.risk >= 2.5 || (red_flags::sent_off(p) && x.risk >= 1.0) {
                    off = Some("his character");
                    b.character.insert(i);
                }
                if !mins.is_empty() && crate::world::scouting::own::under(w, i, &mins).is_some() {
                    b.dnd.insert(i);
                }
                // F23: his injury history as the club's doctors read it.
                let (cost, fail) = medical_cost(w, t, i, x.visited);
                g -= cost;
                if cost >= MAJOR_COST {
                    b.worried.insert(i);
                }
                if fail {
                    off = Some("our doctors fail him");
                    b.failed.insert(i);
                }
                if let Some(why) = off {
                    if ask_first {
                        b.asked.insert(i, why.to_string());
                    } else {
                        b.dnd.insert(i);
                    }
                }
                // Scheme fit (topic 9): how he fits what this club runs, as
                // its own file reads him attribute by attribute
                // (`readers::read`), weighed by who has the final say (a
                // coach with it wants players for his system now), at the
                // market's size.
                // The combined grade's boards read both off his film and his
                // size (`grade::board::fit`).
                let pos = p.player.position;
                let file = if shown.is_some() {
                    None
                } else {
                    crate::world::scouting::readers::read(
                        w,
                        crate::world::scouting::readers::Staff::Club(t),
                        p.player.id,
                    )
                    .map(|x| x.2)
                };
                // How he works in the week, if anybody told them. The
                // combined grade goes by the record alone (D15).
                if let Some(f) = &file {
                    g += week_board(f.traits[crate::world::scouting::file::WORK], need);
                }
                let fit = match &shown {
                    Some(man) => crate::world::grade::board::fit(pos, man, &w.clubs[t].installed),
                    None => file.as_ref().and_then(|f| club_fit(w, t, i, f)),
                };
                if let Some(f) = fit {
                    let pts = FIT_BOARD * w.clubs[t].office.power.fit_weight() * f;
                    g += pts;
                    b.fit.insert(i, pts as f32);
                }
                // The job he'd play for us, read from the same file
                // (centred on the position after the loop).
                let role = match &shown {
                    Some(_) => job_by_size(w, t, p),
                    None => file.as_ref().and_then(|f| club_role(w, t, i, f)),
                };
                if let Some((job, lift)) = role {
                    g += lift;
                    b.role.insert(i, job);
                    lifts.push((i, lift));
                }
                if fit_first {
                    g += 3.0 * fit.unwrap_or(0.0);
                }
                if numbers_first {
                    g += match &shown {
                        Some(man) => {
                            let made = clamp((man.grade.parts.stats + man.grade.parts.awards) / 2.0, -1.5, 1.5);
                            let youth = clamp((22.0 - p.player.age as f64) / 1.5, -1.0, 1.0);
                            0.8 * made + 0.6 * youth + 0.5 * man.speed
                        }
                        None => numbers_lean(w, i),
                    };
                }
                b.grade.insert(i, g);
                b.risk.insert(i, x.risk as f32);
            }
            None => {
                let guess = key_normal(seed ^ (t as u64) << 40 ^ 0xB0A2, id);
                // On the combined grade's board the men nobody would draft
                // stand close together, so a guess of the same size there
                // would make a pick of a man this club has never watched: it
                // misses by grade points, like every read of its own.
                let miss = match (&ctx.shown, &p.cal.draft_read) {
                    (Some(class), Some(read)) => {
                        let at = |miss: f64| class.prices.number(p.player.position, read.grade + miss);
                        at(3.0 / NUMBERS * guess) - at(0.0)
                    }
                    _ => 3.0 * guess,
                };
                b.grade.insert(i, public + miss);
            }
        }
    }
    // The job grades centred on the club's filed prospects at each
    // position, so they move men within a position and leave the
    // position's place on the board as it was.
    let pos_of = |i: usize| {
        let p = &w.people[i];
        p.cal.pro_position.unwrap_or(p.player.position).index()
    };
    let mut sum = [(0.0f64, 0usize); crate::positions::POSITION_COUNT];
    for &(i, lift) in &lifts {
        let s = &mut sum[pos_of(i)];
        s.0 += lift;
        s.1 += 1;
    }
    for &(i, _) in &lifts {
        let s = sum[pos_of(i)];
        if let Some(g) = b.grade.get_mut(&i) {
            *g -= s.0 / s.1.max(1) as f64;
        }
    }
    b
}

/// The job a club grades a filed prospect for in its scheme and what it
/// adds to his grade before the board centres it (`roles::role`), read
/// from the club's own file (each attribute's centre) with his listed size.
fn club_role(
    w: &World,
    t: usize,
    i: usize,
    f: &crate::world::scouting::file::FileRead,
) -> Option<(super::roles::Job, f64)> {
    let p = &w.people[i];
    let pos = p.cal.pro_position.unwrap_or(p.player.position);
    let (height, weight) = crate::world::scouting::file::listed(&p.player);
    super::roles::role(pos, &f.centres, weight, height, &w.clubs.get(t)?.installed)
}

/// The job a club has for a prospect by his listed size alone, and what it
/// adds: what the combined grade's boards know of his job before he has
/// played it for them.
fn job_by_size(w: &World, t: usize, p: &crate::world::Person) -> Option<(super::roles::Job, f64)> {
    let (height, weight) = crate::world::scouting::file::listed(&p.player);
    let nobody = crate::attributes::Attributes::filled(50.0);
    super::roles::role(p.player.position, &nobody, weight, height, &w.clubs.get(t)?.installed)
}

/// Grade points a unit of scheme fit adds to every club's board, times the
/// final say's fit weight (`Power::fit_weight`: coach 1.4, GM 1.0, owner
/// 0.9): the size the NFL market prices fit at (`market.rs`, `worth`).
/// Proposed, not confirmed.
pub const FIT_BOARD: f64 = 2.0;

/// His fit to a club's systems as its own scouts' file reads him
/// (`systems::read_fit`), None until the file has seen what the systems
/// ask about. Every board reads it (topic 9); F21's "Players who fit what
/// we run" adds 3 points a unit on your board on top (proposed, not
/// confirmed).
pub fn club_fit(w: &World, t: usize, i: usize, f: &crate::world::scouting::file::FileRead) -> Option<f64> {
    let p = &w.people[i];
    let inst = &w.clubs.get(t)?.installed;
    crate::world::systems::read_fit(
        w,
        p.cal.pro_position.unwrap_or(p.player.position),
        crate::world::scouting::file::listed(&p.player),
        |a| f.attrs[a.index()].seen.then_some(f.attrs[a.index()].centre),
        inst,
    )
}

/// F21 "Lean on the analytics": the numbers' own lean on your board, from
/// what analytics departments weigh (age, production, testing): a young
/// prospect, a productive one and a fast tester move up, each about a
/// point (proposed, not confirmed).
fn numbers_lean(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    let f = crate::world::scouting::footage::footage(w, i);
    let production = f.grade.map_or(0.0, |g| clamp((g - 60.0) / 10.0, -1.5, 1.5));
    let youth = clamp((22.0 - p.player.age as f64) / 1.5, -1.0, 1.0);
    let speed = clamp((p.player.attributes.get(crate::attributes::Attr::Speed) - 75.0) / 8.0, -1.5, 1.5);
    0.8 * production + 0.6 * youth + 0.5 * speed
}

/// The least a major medical concern costs, in grade points.
const MAJOR_COST: f64 = 3.0;

/// F23: what a club's doctors make of a prospect's body and his injury
/// record, in grade points, and whether he fails their physical. Every
/// club's doctors examine the combine's invitees (the combine's medicals)
/// and its own top-30 visitors; anyone else is read from the records, more
/// loosely. The club's medical staff sizes the misread, as on your file
/// (`file::medical_read`). Proposed, not confirmed: a minor concern costs
/// about a point and a half, a major one three to six (a round or two),
/// a failed physical takes him off the board. Only doctors who examined
/// him can fail him: one read from the records costs the six points at
/// most.
fn medical_cost(w: &World, t: usize, i: usize, visited: bool) -> (f64, bool) {
    let p = &w.people[i];
    let examined = examined(w, t, i, visited);
    let rating = w.clubs.get(t).map_or(10, |c| c.support.medical.rating);
    let rating = if rating == 0 { 10.0 } else { rating as f64 };
    let sd = if examined { 0.35 } else { 0.8 } * crate::world::scouting::file::sharp(rating);
    let truth = if crate::world::grade::on(w) {
        // The combined grade's boards know only what has happened to him.
        let record = crate::world::scouting::file::injury_record(p);
        if record <= 0.0 {
            return (0.0, false);
        }
        record
    } else {
        crate::world::scouting::file::medical_truth(p)
    };
    let concern = truth + sd * key_normal(0x3ED2 ^ (t as u64) << 32 ^ w.year as u64, p.player.id as u64);
    if concern >= 2.4 {
        (6.0, examined)
    } else if concern >= 1.4 {
        (MAJOR_COST + 3.0 * (concern - 1.4), false)
    } else if concern >= 0.6 {
        (1.0 + 0.6 * (concern - 0.6), false)
    } else {
        (0.0, false)
    }
}

/// Whether club `t`'s own doctors have examined him: at the combine, on a
/// top-30 visit, or at your club on your recheck.
fn examined(w: &World, t: usize, i: usize, visited: bool) -> bool {
    let p = &w.people[i];
    let recheck = || {
        crate::world::scouting::readers::seat_staff(w) == Some(crate::world::scouting::readers::Staff::Club(t))
            && w.scouting
                .dept
                .looks
                .get(&p.player.id)
                .is_some_and(|v| v.iter().any(|l| l.kind == crate::world::scouting::Kind::Medical))
    };
    p.cal.combine_invite || visited || recheck()
}

/// What club `t`'s doctors would say of a man they examined, for the news
/// (`scouting::med_news`): Some(true) when they failed him, Some(false) a
/// major concern, None when they have neither or never examined him, or the
/// club has no file on him.
pub(crate) fn doctors_word(w: &World, t: usize, i: usize) -> Option<bool> {
    let looks = w.clubs.get(t)?.files.get(&w.people[i].player.id)?;
    let visited = looks.iter().any(|l| l.kind == LookKind::Visit);
    if !examined(w, t, i, visited) {
        return None;
    }
    let (cost, failed) = medical_cost(w, t, i, visited);
    (cost >= MAJOR_COST).then_some(failed)
}

/// Draft-day news on the player's side: a slide far below where the public
/// had him (topic 11) is written on his page, with why when it shows.
pub(crate) fn note_slide(w: &mut World, boards: &[Board], i: usize, public_rank: usize, pick: u32) {
    if public_rank < 32 && pick as usize > public_rank + 40 {
        let mut said = format!(
            "Slid on draft night: the public boards had him {} overall and he went with pick {pick}.",
            public_rank + 1
        );
        // The ranks are said already: only the doctors and his character.
        if let Some(why) = super::passed_over::why(w, boards, i, usize::MAX) {
            said = format!("{said} {why}");
        }
        w.people[i].note(said);
    }
}

// --- The undrafted rush (topic 12) ----------------------------------------------------------

/// An undrafted player's deal from the rush: the club, its signing bonus
/// and the base salary it guarantees (outside the bonus pool).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    pub team: usize,
    pub bonus: f64,
    pub guarantee: f64,
}

/// The bonus pool per club for undrafted rookies: about $75,000 in 2011
/// under the 2011 CBA, rising with the cap (about $92,000 in 2016); under
/// the 2020 CBA $206,144 in 2025 (minor bug B26), the years around it
/// moving with the cap (proposed, not confirmed). Before 2011 there was no
/// pool; clubs spent about the same (proposed, not confirmed).
pub fn udfa_pool(year: i32) -> f64 {
    if year >= 2020 {
        206_144.0 * money::price_cap(year) / money::price_cap(2025)
    } else {
        75_000.0 * money::price_cap(year) / money::price_cap(2011)
    }
}

/// The rush (topic 12): each club calls the best players left on its own
/// board (its priority free agents, a few more than it has room for, never
/// one on its do-not-draft list), splits its bonus pool over them, the top
/// ones getting more and a guaranteed salary too; each player, best first,
/// takes the offer with the clearest path to the 53 by his own view of
/// himself, the money, a coach who knew him from college and home, with
/// his agent shaping the call. A club that loses its calls to other clubs
/// calls again, further down its board, with what is left of its pool,
/// until its room is full or its board runs out (trial 9: one round of
/// calls left most of the room empty, about 180 signings a year against
/// about 500 real). `room[t]` is each club's room left.
/// `seat` holds your club and the offers your war room made: your club
/// calls only those players, once, with those terms.
pub(crate) fn rush(
    w: &World,
    boards: &[Board],
    left: &[usize],
    room: &mut [usize],
    seat: Option<&(usize, Vec<(usize, Offer)>)>,
) -> Vec<(usize, Offer)> {
    let year = w.year;
    let pool = udfa_pool(year);
    let floor = 0.00002 * money::price_cap(year);
    let min_pay = money::minimum(year, 0);
    let money_unit = 0.0004 * money::price_cap(year);
    let seed = w.options.seed as u64 ^ (year as u64) << 20 ^ 0x0DFA;
    let teams = clubs(w);
    // The observed draft (Codex's system): each club calls by the places in
    // its camp (`camp_jobs::CampPlan`), a missing starter first, and a
    // man weighs the bodies ahead of him there, not his own rating.
    let mut plans: Option<Vec<super::camp_jobs::CampPlan>> = super::super::observed::on(w)
        .then(|| (0..w.nfl.len()).map(|t| super::camp_jobs::CampPlan::new(w, t)).collect());
    // Each club's board of the players left, best first.
    let mut lists: Vec<Vec<(usize, f64)>> = vec![Vec::new(); w.nfl.len()];
    for &t in &teams {
        let b = &boards[t];
        let mut list: Vec<(usize, f64)> = left
            .iter()
            .filter(|&&i| !b.dnd.contains(&i))
            .filter_map(|&i| b.grade.get(&i).map(|&g| (i, g)))
            .filter(|&(_, g)| g >= 50.0)
            .collect();
        match &plans {
            Some(plans) => {
                let vacant = |i: usize| {
                    let pos = w.people[i].player.position;
                    plans[t].jobs[pos.index()].players < depth_slots(pos).starters
                };
                list.sort_by(|a, b| vacant(b.0).cmp(&vacant(a.0)).then(b.1.same_cmp(&a.1)).then(a.0.cmp(&b.0)));
            }
            None => list.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0))),
        }
        lists[t] = list;
    }
    let mut cursor = vec![0usize; w.nfl.len()];
    let mut pool_left = vec![pool; w.nfl.len()];
    let mut taken: HashSet<usize> = HashSet::new();
    let mut signed = Vec::new();
    loop {
        let mut offers: HashMap<usize, Vec<Offer>> = HashMap::new();
        let mut best_grade: HashMap<usize, f64> = HashMap::new();
        for &t in &teams {
            if room[t] == 0 {
                continue;
            }
            if let Some((st, mine)) = seat
                && *st == t
            {
                // Your calls go out once, on the first ring.
                if cursor[t] == 0 {
                    cursor[t] = usize::MAX / 2;
                    for &(i, o) in mine {
                        if !taken.contains(&i) && left.contains(&i) {
                            offers.entry(i).or_default().push(o);
                            let g = boards[t].grade.get(&i).copied().unwrap_or(50.0);
                            let e = best_grade.entry(i).or_insert(g);
                            *e = e.max(g);
                        }
                    }
                }
                continue;
            }
            let mut calls: Vec<(usize, usize, f64)> = Vec::new();
            while calls.len() < room[t] + 4 && cursor[t] < lists[t].len() {
                let (i, g) = lists[t][cursor[t]];
                let pos = w.people[i].player.position;
                if !taken.contains(&i) && plans.as_ref().is_none_or(|p| p[t].jobs[pos.index()].wants_rookie(pos)) {
                    calls.push((cursor[t], i, g));
                }
                cursor[t] += 1;
            }
            let n = calls.len();
            let weights: Vec<f64> = (0..n).map(|k| ((n - k) as f64).same_powi(2)).collect();
            let total: f64 = weights.iter().sum::<f64>().max(1.0);
            for (k, &(at, i, g)) in calls.iter().enumerate() {
                let bonus = (pool_left[t] * weights[k] / total).max(floor);
                // The club's very top undrafted targets also get some salary guaranteed.
                let guarantee = match at {
                    0 => 0.5,
                    1 => 0.3,
                    2 => 0.15,
                    _ => 0.0,
                } * min_pay;
                offers.entry(i).or_default().push(Offer { team: t, bonus, guarantee });
                let e = best_grade.entry(i).or_insert(g);
                *e = e.max(g);
            }
        }
        if offers.is_empty() {
            break;
        }
        let mut order: Vec<(usize, f64)> = best_grade.into_iter().collect();
        order.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        let before = signed.len();
        for (i, _) in order {
            let p = &w.people[i];
            let pos = p.player.position;
            let agent =
                p.pro.as_ref().and_then(|c| c.agent).and_then(|a| w.market.agents.get(a)).map_or(10.0, |g| g.skill)
                    / 20.0;
            let mut best: Option<(Offer, f64)> = None;
            for o in offers.get(&i).into_iter().flatten() {
                if room[o.team] == 0 {
                    continue;
                }
                let t = o.team;
                let mut o = *o;
                let ahead = match &plans {
                    Some(plans) => {
                        let manual = seat.is_some_and(|s| s.0 == t) && !w.scouting.board.pfa.is_empty();
                        if !manual && !plans[t].jobs[pos.index()].wants_rookie(pos) {
                            continue;
                        }
                        // A club pays no more than its pool has left.
                        o.bonus = o.bonus.min(pool_left[t]);
                        plans[t].jobs[pos.index()].players as f64
                    }
                    None => {
                        // His view of himself (section 6): ego lifts it.
                        let me = p.player.overall() + 3.0 * p.player.personality.traits.z(Trait::Ego);
                        w.nfl[t].depth[pos.index()].iter().filter(|m| m.rating >= me).count() as f64
                    }
                };
                let o = &o;
                let path = depth_slots(pos).roster as f64 - ahead;
                let cash = (o.bonus + o.guarantee) / money_unit;
                let knew = (super::super::people::ties_q(w, i, t) > 1.0) as u8 as f64;
                let state =
                    super::super::franchise::era_in(w, t, year).and_then(|e| super::super::geo::state_index(e.state));
                let home = state.is_some_and(|s| s == p.home_state) as u8 as f64;
                let luck = (1.6 - agent) * key_normal(seed ^ (t as u64) << 40, p.player.id as u64);
                // Your club's call weighs his word of you (lane N5e).
                let word = crate::world::folk::persona::draft::remember::rush_pull(w, i, t);
                let u = path + 0.6 * cash + 0.8 * knew + 0.3 * home + word + luck;
                if best.is_none_or(|b| u > b.1) {
                    best = Some((*o, u));
                }
            }
            if let Some((o, _)) = best {
                room[o.team] -= 1;
                if let Some(plans) = plans.as_mut() {
                    plans[o.team].add_rookie(pos);
                }
                pool_left[o.team] = (pool_left[o.team] - o.bonus).max(0.0);
                taken.insert(i);
                signed.push((i, o));
            }
        }
        if signed.len() == before {
            break;
        }
    }
    signed
}

/// After the rush: the class's files are done with, and the scouts'
/// contracts end, so the departments turn over. A college player who went
/// back to school keeps his file for his next draft.
pub(crate) fn after_rush(w: &mut World) {
    let mut clubs = std::mem::take(&mut w.clubs);
    for c in clubs.iter_mut() {
        c.files.retain(|&id, _| w.person_at(id).is_some_and(|i| w.people[i].stage == Stage::College));
        c.files.shrink_to_fit();
    }
    w.clubs = clubs;
    w.scouting.nfl_year = super::scout_year::ScoutYear::after(w.year);
    let mut board = std::mem::take(&mut w.scouting.board);
    board.turn(w.year + 1, |id| w.person_at(id).is_some_and(|i| w.people[i].stage == Stage::College));
    w.scouting.board = board;
    crate::world::scouting::pools::turn(w);
    crate::world::scouting::jobs::turn(w);
    crate::world::grade::draft_over(w);
    // The draft is over: the departments get ready for next year's.
    let next = w.year + 1;
    staff(w, true, next);
}

/// A prospect's public rank in the class (0 is first), by the aligned
/// public grade the draft orders the pool by.
pub(crate) fn public_ranks(pool: &[(usize, f64)]) -> HashMap<usize, usize> {
    pool.iter().enumerate().map(|(k, x)| (x.0, k)).collect()
}
