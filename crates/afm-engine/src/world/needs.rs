//! The needs map (screens V2, the stadium): every starting spot now, next
//! fall and two falls out, by who stays (eligibility, graduation,
//! contracts), who likely leaves early (the draft) and who arrives (your
//! commits), each man's read carried forward by how players his age grow
//! in this world. Each spot gets a verdict against the level's starters.
//! The staff's guess from its reads, never a ceiling.
//!
//! A college player in the transfer portal counts as gone (Cain
//! 2026-11-12): he is off every fall the map plans, and the screens say the
//! place he would have had if he had stayed, from the same reads and the
//! same picking.
//!
//! One map for the screens and the world (lane J11): the Needs screen and
//! the portal memo draw it with the screens' kept tables and reads, your
//! staff's portal board (`scouting::portal_tape`) with fresh ones; both
//! read your staff's file, so the spots it calls thin or a hole are the
//! same everywhere. The words and the screen's own lines stay in the game
//! (`lane_squadboards::needs`).

use crate::same::Same;
use std::collections::HashMap;

use crate::attributes::{Attr, Attributes};
use crate::calendar::Date;
use crate::player::Player;
use crate::positions::Position;
use crate::world::folk::Team;
use crate::world::growth::{self, Table};
use crate::world::norms::{self, Marks, Pool, Rated};
use crate::world::scouting::readers::{self, Staff};
use crate::world::scouting::yours;
use crate::world::{Person, Stage, World};

/// The starting spots: key, position, words, and where each stands
/// (yards: depth from the line, across from the middle).
///
/// The third-down back and the nickel corner are starters in their own
/// role (Cain 2026-11-14): the back on passing downs, the nickel in the
/// sub packages most snaps now see.
pub const SPOTS: [(&str, Position, &str, f64, f64); 26] = {
    use Position::*;
    [
        ("QB", QB, "Quarterback", -5.0, 0.0),
        ("RB", RB, "Every-down back", -7.5, 0.0),
        ("RB3", RB, "Third-down back", -6.5, -4.0),
        ("X", WR, "Wide receiver (X)", 0.0, -21.0),
        ("Z", WR, "Wide receiver (Z)", -1.0, 21.0),
        ("SLOT", WR, "Slot receiver", -1.8, 13.0),
        ("TE", TE, "Tight end", 0.0, 8.0),
        ("LT", OT, "Left tackle", 0.0, -4.4),
        ("LG", IOL, "Left guard", 0.0, -2.2),
        ("C", IOL, "Center", 0.0, 0.0),
        ("RG", IOL, "Right guard", 0.0, 2.2),
        ("RT", OT, "Right tackle", 0.0, 4.4),
        ("LE", EDGE, "Left end", 1.0, -5.5),
        ("DT1", DT, "Defensive tackle", 1.0, -1.5),
        ("DT2", DT, "Defensive tackle", 1.0, 1.5),
        ("RE", EDGE, "Right end", 1.0, 5.5),
        ("WILL", LB, "Weakside linebacker", 4.5, -5.0),
        ("MIKE", LB, "Middle linebacker", 5.0, 0.0),
        ("SAM", LB, "Strongside linebacker", 4.5, 5.0),
        ("CB1", CB, "Cornerback", 6.0, -19.0),
        ("CB2", CB, "Cornerback", 6.0, 19.0),
        ("NICKEL", CB, "Nickel corner", 5.5, 12.0),
        ("FS", S, "Free safety", 13.0, -6.0),
        ("SS", S, "Strong safety", 10.0, 6.0),
        ("K", K, "Kicker", -10.0, -12.0),
        ("P", P, "Punter", -10.0, 12.0),
    ]
};

/// How many spots the map has.
pub const SPOT_COUNT: usize = SPOTS.len();

/// A spot's verdict at a fall: a hole, thin, average, solid or a strength
/// against the level's marks (`verdict`).
pub const HOLE: &str = "Hole";
pub const THIN: &str = "Thin";

/// The role section a spot belongs to in a position's card (Cain's
/// approved design, 2026-11-14) and the short word the class plan names
/// an open place by: "open 2 (guard 1, center 1)".
pub fn role_of(key: &str) -> (&'static str, &'static str) {
    match key {
        "RB" => ("Every-down back", "every-down"),
        "RB3" => ("Third-down back", "third-down"),
        "X" | "Z" => ("X and Z", "X/Z"),
        "SLOT" => ("Slot", "slot"),
        "LT" => ("Left tackle", "left tackle"),
        "RT" => ("Right tackle", "right tackle"),
        "LG" | "RG" => ("Guards", "guard"),
        "C" => ("Center", "center"),
        "LE" => ("Left end", "left end"),
        "RE" => ("Right end", "right end"),
        "DT1" | "DT2" => ("Defensive tackles", "tackle"),
        "MIKE" => ("Mike", "Mike"),
        "WILL" => ("Will", "Will"),
        "SAM" => ("Sam", "Sam"),
        "CB1" | "CB2" => ("Outside", "outside"),
        "NICKEL" => ("Nickel", "nickel"),
        "FS" => ("Free safety", "free safety"),
        "SS" => ("Strong safety", "strong safety"),
        "QB" => ("Quarterback", "quarterback"),
        "TE" => ("Tight end", "tight end"),
        "K" => ("Kicker", "kicker"),
        "P" => ("Punter", "punter"),
        _ => ("", ""),
    }
}

/// What the map's own roles ask where the engine has no job for them yet
/// (receivers and backs have one job each in the engine): the X's release
/// against press and the contested ball, the Z's speed and routes, the
/// slot's quickness and catches in traffic, the every-down back's vision
/// and power, the third-down back's protection and hands. A staff read
/// only: it picks who the map puts where and never touches a game.
/// Proposed, not confirmed (Cain 2026-11-14).
fn map_lean(key: &str) -> &'static [(Attr, f64)] {
    use Attr::*;
    match key {
        "X" => &[(Release, 0.3), (ContestedCatch, 0.25), (Strength, 0.15), (BallTracking, 0.15), (Jumping, 0.15)],
        "Z" => &[(Speed, 0.35), (RouteRunning, 0.3), (Acceleration, 0.15), (Elusiveness, 0.1), (BallTracking, 0.1)],
        "SLOT" => &[(Agility, 0.3), (Acceleration, 0.25), (RouteRunning, 0.2), (Catching, 0.15), (Toughness, 0.1)],
        "RB" => &[(BallCarrierVision, 0.3), (LegDrive, 0.2), (Balance, 0.2), (BallSecurity, 0.15), (Stamina, 0.15)],
        "RB3" => {
            &[(PassBlocking, 0.35), (Catching, 0.25), (RouteRunning, 0.2), (PlayRecognition, 0.1), (Elusiveness, 0.1)]
        }
        _ => &[],
    }
}

/// How much a map role's lean moves his read, as the engine's spots do
/// (`spots::LEAN`, half the gap to the position's other roles).
const MAP_LEAN: f64 = 0.35;

/// The engine's depth-chart job behind each spot of the map, where the
/// position has more than one (`spots::spot_rating`): a center is picked as
/// a center and a guard as a guard, not the best interior lineman anywhere
/// (Cain 2026-11-14).
fn spot_job(key: &str) -> Option<crate::spots::Spot> {
    use crate::spots::Spot;
    Some(match key {
        "LT" => Spot::LT,
        "RT" => Spot::RT,
        "LG" | "RG" => Spot::G,
        "C" => Spot::C,
        "WILL" => Spot::OLB,
        "MIKE" => Spot::MLB,
        "SAM" => Spot::SAM,
        "FS" => Spot::FS,
        "SS" => Spot::SS,
        "CB1" | "CB2" => Spot::CB,
        "NICKEL" => Spot::NB,
        _ => return None,
    })
}

/// A man's fit at each spot of the map from your staff's read of his
/// attributes (the middle of each, `attrs`) and his listed body: his rating
/// at the spot's job less his position's overall, both on the read. Zero
/// where the spot has no job of its own or the staff hasn't read every
/// attribute.
pub fn spot_fit(attrs: Option<&Attributes>, player: &Player, pos: Position) -> [f64; SPOT_COUNT] {
    let mut out = [0.0; SPOT_COUNT];
    let Some(a) = attrs else { return out };
    let body = crate::body::body_now(player);
    let base = crate::positions::overall_for(pos, a);
    let lean = |key: &str| -> f64 {
        let v: f64 = map_lean(key).iter().map(|&(x, wt)| wt * a.get(x)).sum();
        // The X is the big receiver outside: height counts as at the corner.
        if key == "X" { 0.9 * v + 0.1 * (50.0 + 6.0 * (body.height - 73.0)).clamp(1.0, 99.0) } else { v }
    };
    for (k, s) in SPOTS.iter().enumerate() {
        if s.1 != pos {
            continue;
        }
        if let Some(job) = spot_job(s.0) {
            out[k] = crate::spots::spot_rating(job, a, body.weight, body.height) - base;
        } else if !map_lean(s.0).is_empty() {
            // Each other role of his position once (X and Z are two).
            let mut others: Vec<&str> = SPOTS.iter().filter(|o| o.1 == pos && o.0 != s.0).map(|o| o.0).collect();
            others.dedup_by_key(|o| role_of(o).0);
            let other = others.iter().map(|o| lean(o)).sum::<f64>() / others.len().max(1) as f64;
            out[k] = MAP_LEAN * (lean(s.0) - other) / 2.0;
        }
    }
    out
}

/// A man as your staff reads him: his overall now (low, high, as the
/// screens show it) and the middle of each attribute's read, once it has
/// read every one.
#[derive(Clone, Debug, Default)]
pub struct Read {
    pub overall: Option<(u8, u8)>,
    pub attrs: Option<Attributes>,
}

impl Read {
    /// The middle of his overall read.
    pub fn mid(&self) -> Option<f64> {
        self.overall.map(|(lo, hi)| (lo as f64 + hi as f64) / 2.0)
    }
}

/// Your staff's read of a man from its file (`readers::read`), as every
/// screen shows it (`yours::range`).
pub fn staff_read(w: &World, staff: Staff, i: usize) -> Read {
    let Some(p) = w.people.get(i) else { return Read::default() };
    let Some((_, _, f)) = readers::read(w, staff, p.player.id) else { return Read::default() };
    let mut a = Attributes::default();
    let mut all = true;
    for attr in Attr::ALL {
        match f.attrs.get(attr.index()).and_then(|r| r.range()) {
            Some((lo, hi)) => a.set(attr, (lo as f64 + hi as f64) / 2.0),
            None => all = false,
        }
    }
    Read { overall: Some(yours::range(f.now)), attrs: all.then_some(a) }
}

/// A man the map counts: his read carried to each of the three falls
/// (None: gone by then), and why he goes.
#[derive(Clone)]
pub struct Man {
    /// His place in the people list.
    pub i: usize,
    pub id: u32,
    pub pos: Position,
    pub vals: [Option<f64>; 3],
    /// Your staff's read of his overall now.
    pub read: (u8, u8),
    pub commit: bool,
    pub gone: Option<(usize, String)>,
    pub draft_risk: bool,
    /// In the transfer portal: the map counts him as gone.
    pub portal: Option<InPortal>,
    /// How much better or worse your staff reads him at each spot than at
    /// his position as a whole (`spot_fit`): the center's calls and snap,
    /// the guard's anchor, the left tackle's feet, the free safety's range.
    pub fit: [f64; SPOT_COUNT],
}

/// A man in the transfer portal: the reads he would have carried had he
/// stayed, why he would have gone anyway, the reason he gave, and whether
/// he plays his team's playoff run out before he goes.
#[derive(Clone)]
pub struct InPortal {
    pub stay: [Option<f64>; 3],
    pub stay_gone: Option<(usize, String)>,
    pub why: &'static str,
    pub on_hold: bool,
}

/// A college player's portal entry and whether it is on hold: a playoff
/// team's entrant has no day yet and plays the run out (`release_held`).
/// Everyone else in the portal sits out the games left and is gone.
/// `season_on`: this fall's season has started and the year hasn't turned.
pub fn portal_entry(w: &World, p: &Person, season_on: bool) -> Option<(&'static str, bool)> {
    let e = p.cal.portal.filter(|_| p.stage == Stage::College)?;
    Some((e.why, on_hold(e.held, e.entered.0, w.today.0, season_on)))
}

/// On hold for a playoff run: held, with no day yet (the engine's day for
/// a hold is far off, as the portal screen reads it). A hold never
/// outlives its season: once the year has turned he is in the portal like
/// anyone else, whatever his entry still says.
pub fn on_hold(held: bool, entered: i32, today: i32, season_on: bool) -> bool {
    season_on && held && entered > today + 3650
}

/// Counts a man in the portal as gone: from now, or from next fall when he
/// is on hold for the playoff run. Keeps what he would have been had he
/// stayed. Once he is in the portal he is no draft risk to plan around.
pub fn leave_through_portal(
    vals: &mut [Option<f64>; 3],
    gone: &mut Option<(usize, String)>,
    draft_risk: &mut bool,
    why: &'static str,
    on_hold: bool,
) -> InPortal {
    let kept = InPortal { stay: *vals, stay_gone: gone.take(), why, on_hold };
    let from = usize::from(on_hold);
    for v in vals.iter_mut().skip(from) {
        *v = None;
    }
    *draft_risk = false;
    *gone = Some((
        from,
        if on_hold { "means to enter the transfer portal after the playoff run" } else { "is in the transfer portal" }
            .to_string(),
    ));
    kept
}

/// Each spot's starter in each of the three falls: now by the depth order
/// (yours, else your staff's), later by the carried reads. `val` is a
/// man's read in a fall (None: he isn't there).
pub fn pick_starters(
    men: &[Man],
    order: &[(Position, Vec<u32>)],
    val: &dyn Fn(usize, usize) -> Option<f64>,
) -> Vec<[Option<usize>; 3]> {
    let mut starters: Vec<[Option<usize>; 3]> = vec![[None; 3]; SPOT_COUNT];
    let mut done: Vec<Position> = Vec::new();
    for &(_, pos, _, _, _) in SPOTS.iter() {
        if done.contains(&pos) {
            continue;
        }
        done.push(pos);
        let ks: Vec<usize> = (0..SPOT_COUNT).filter(|&k| SPOTS[k].1 == pos).collect();
        let at_pos: Vec<usize> = (0..men.len()).filter(|&j| men[j].pos == pos).collect();
        #[allow(clippy::needless_range_loop)] // n is the fall, read from every man too
        for n in 0..3 {
            let here: Vec<(f64, usize)> = at_pos.iter().filter_map(|&j| val(j, n).map(|v| (v, j))).collect();
            // Now, your depth order fills the spots in its own order (left
            // guard, center, right guard), as the engine seats it.
            if n == 0
                && let Some((_, ids)) = order.iter().find(|x| x.0 == pos)
            {
                let mut used: Vec<usize> = Vec::new();
                for &k in &ks {
                    let mut cands: Vec<&(f64, usize)> = here.iter().filter(|c| !used.contains(&c.1)).collect();
                    cands.sort_by(|a, b| (b.0 + men[b.1].fit[k]).same_cmp(&(a.0 + men[a.1].fit[k])));
                    let by_order = ids.iter().find_map(|id| cands.iter().find(|c| men[c.1].id == *id).map(|c| c.1));
                    if let Some(j) = by_order.or(cands.first().map(|c| c.1)) {
                        used.push(j);
                        starters[k][n] = Some(j);
                    }
                }
                continue;
            }
            // Later falls (and a position with no order): the men who read
            // best at the spots' own jobs together, so a center goes to
            // center and a slot to the slot.
            for (k, j) in best_fill(men, &ks, &here) {
                starters[k][n] = Some(j);
            }
        }
    }
    starters
}

/// The men who fill a position's spots best together: the most read at
/// the spots' own jobs in all, a job counted by what it is worth over a
/// game (`spots::job_worth`), from the best eight at the position (every
/// spot gets its own man; ties go to the spots' order). `here`: each man
/// there that fall with his read.
fn best_fill(men: &[Man], ks: &[usize], here: &[(f64, usize)]) -> Vec<(usize, usize)> {
    let at = |j: usize, k: usize| here.iter().find(|c| c.1 == j).map_or(0.0, |c| c.0) + men[j].fit[k];
    let mut pool: Vec<usize> = here.iter().map(|c| c.1).collect();
    pool.sort_by(|&a, &b| {
        let best = |j: usize| ks.iter().map(|&k| at(j, k)).fold(f64::MIN, f64::max);
        best(b).same_cmp(&best(a))
    });
    pool.truncate(8);
    let mut best: (f64, Vec<(usize, usize)>) = (f64::MIN, Vec::new());
    fn walk(
        ks: &[usize],
        pool: &[usize],
        at: &dyn Fn(usize, usize) -> f64,
        taken: &mut Vec<(usize, usize)>,
        sum: f64,
        best: &mut (f64, Vec<(usize, usize)>),
    ) {
        let Some((&k, rest)) = ks.split_first() else {
            if taken.len() > best.1.len() || (taken.len() == best.1.len() && sum > best.0 + 1e-9) {
                *best = (sum, taken.clone());
            }
            return;
        };
        let mut any = false;
        let job = spot_job(SPOTS[k].0).map_or(1.0, crate::spots::job_worth);
        for &j in pool {
            if taken.iter().any(|t| t.1 == j) {
                continue;
            }
            any = true;
            taken.push((k, j));
            walk(rest, pool, at, taken, sum + job * at(j, k), best);
            taken.pop();
        }
        // Fewer men than spots: the spot is left empty.
        if !any {
            walk(rest, pool, at, taken, sum, best);
        }
    }
    walk(ks, &pool, &at, &mut Vec::new(), 0.0, &mut best);
    best.1
}

/// A verdict against the level's marks at a position.
pub fn verdict(v: Option<f64>, m: Option<&Marks>) -> &'static str {
    let (Some(v), Some(m)) = (v, m) else { return if v.is_none() { HOLE } else { "Average" } };
    if v >= (m.starter + m.elite) / 2.0 {
        "Strength"
    } else if v >= m.starter {
        "Solid"
    } else if v >= (m.backup + m.starter) / 2.0 {
        "Average"
    } else if v >= m.backup {
        THIN
    } else {
        HOLE
    }
}

/// How much a job asks for a new man, 0-100, by the verdict on whoever has
/// it: the draft room's own scale.
pub fn need(verdict: &str) -> f64 {
    match verdict {
        HOLE => 100.0,
        THIN => 75.0,
        "Average" => 45.0,
        "Solid" => 20.0,
        _ => 5.0,
    }
}

/// How much of a starting job's need the fall still to come is; the rest is
/// the fall after it (`Map::need`).
pub const COMING: f64 = 0.6;

/// Whether a recruit is in one of program `c`'s classes, committed or
/// signed and not yet on campus (`counts::in_class`, the classes every
/// screen counts).
pub fn is_commit(w: &World, c: usize, i: usize) -> bool {
    use crate::world::counts;
    let p = &w.people[i];
    matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
        && counts::in_class(w, p, c, counts::arrives(w, p)).is_some_and(|x| x.0 != counts::InClass::Enrolled)
}

/// The day the season's work starts at a team's level (camp, report day,
/// the school year).
pub fn in_season_from(w: &World, team: Team) -> Date {
    match team {
        Team::Nfl(_) => w.dates.veterans_report,
        Team::High(_) => w.dates.hs_school_start,
        _ => w.dates.fall_camp,
    }
}

/// The pool a team's men are read against: a high school's state and
/// classification, a college's level, the NFL. None for another league.
pub fn pool(w: &World, team: Team) -> Option<Pool> {
    match team {
        Team::High(h) => {
            let s = w.high_schools.get(h)?;
            Some(Pool::Hs { state: Some(s.state), class: Some(s.classification), grade: 0 })
        }
        Team::College(c) => Some(Pool::College(norms::tier(w.programs.get(c)?.division))),
        Team::Nfl(_) => Some(Pool::Nfl),
        Team::Other(_) => None,
    }
}

/// What the map is drawn from: your staff's read of a man (by his place in
/// the people list), the growth table its reads are carried by, and the
/// level's marks at a position. The screens pass their kept ones
/// (`growth::cached`, the kept marks); the world's own steps fresh ones
/// (`growth::table`, `fresh_marks`), so two worlds in one process never
/// share a table.
pub struct Tools<'a> {
    pub read: &'a dyn Fn(usize) -> Read,
    pub growth: &'a Table,
    pub marks: &'a dyn Fn(Position) -> Option<Marks>,
}

/// One team's needs map.
#[derive(Clone)]
pub struct Map {
    pub team: Team,
    /// Now, next fall and two falls out.
    pub falls: [i32; 3],
    /// This fall's season has started (camp has opened) and the year
    /// hasn't turned: the next fall to start is the one after.
    pub season_on: bool,
    /// The next fall to start (0 this one, 1 the next).
    pub coming: usize,
    pub men: Vec<Man>,
    /// The depth order now: yours where you set one, else your staff's.
    pub order: Vec<(Position, Vec<u32>)>,
    /// Each spot's starter (an index into `men`) in each fall.
    pub starters: Vec<[Option<usize>; 3]>,
    /// The level's marks at every position.
    pub marks: HashMap<Position, Option<Marks>>,
}

impl Map {
    /// The level's marks at a position.
    pub fn marks_at(&self, pos: Position) -> Option<&Marks> {
        self.marks.get(&pos).and_then(|m| m.as_ref())
    }

    /// Spot `k`'s starter's read in fall `n` (None: nobody there).
    pub fn val(&self, k: usize, n: usize) -> Option<f64> {
        self.starters[k][n].and_then(|j| self.men[j].vals[n])
    }

    /// Spot `k`'s verdict in fall `n`.
    pub fn verdict(&self, k: usize, n: usize) -> &'static str {
        verdict(self.val(k, n), self.marks_at(SPOTS[k].1))
    }

    /// How much spot `k` asks for a new man, 0-100: its verdict in the fall
    /// still to come and, for a good part, in the one after it, when the
    /// man there may be out of contract or past his best.
    pub fn need(&self, k: usize) -> f64 {
        COMING * need(self.verdict(k, self.coming)) + (1.0 - COMING) * need(self.verdict(k, self.coming + 1))
    }

    /// The first man behind the starters at a position in fall `n`: the best
    /// read of the ones who start nowhere (the first in the map's order on a
    /// tie; None: nobody is left).
    pub fn next_up(&self, pos: Position, n: usize) -> Option<usize> {
        let starts = |j: usize| self.starters.iter().any(|s| s[n] == Some(j));
        (0..self.men.len())
            .filter(|&j| self.men[j].pos == pos && !starts(j))
            .filter_map(|j| self.men[j].vals[n].map(|v| (j, v)))
            .max_by(|a, b| a.1.same_cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|x| x.0)
    }

    /// The map as it would stand without some of its men (places in the
    /// people list). Everyone keeps his place in `men`.
    pub fn without(&self, out: &[usize]) -> Map {
        let mut m = self.clone();
        for x in m.men.iter_mut().filter(|x| out.contains(&x.i)) {
            x.vals = [None; 3];
        }
        m.starters = pick_starters(&m.men, &m.order, &|j, n| m.men[j].vals[n]);
        m
    }

    /// The positions the map calls weak in the fall still to come (a hole
    /// or thin spot): each with its weakest spot (the first a hole beats,
    /// else the first thin one) and its verdict. The portal memo and your
    /// staff's portal board read it.
    pub fn weak(&self) -> Vec<(Position, usize, &'static str)> {
        let mut out: Vec<(Position, usize, &'static str)> = Vec::new();
        for (k, s) in SPOTS.iter().enumerate() {
            let v = self.verdict(k, self.coming);
            if v != HOLE && v != THIN {
                continue;
            }
            match out.iter_mut().find(|x| x.0 == s.1) {
                Some(x) if v == HOLE && x.2 == THIN => *x = (s.1, k, v),
                Some(_) => {}
                None => out.push((s.1, k, v)),
            }
        }
        out
    }
}

/// The level's marks on a team's pool, read fresh each time (the world's
/// own steps; `map` reads each position once).
pub fn fresh_marks(w: &World, team: Team) -> impl Fn(Position) -> Option<Marks> + '_ {
    let pool = pool(w, team);
    move |pos| pool.and_then(|p| norms::marks(w, p, pos, Rated::Overall))
}

/// A team's needs map: who counts (the roster and, at a college, its
/// commits), each man's read carried through the three falls, who goes and
/// why, and each spot's starter in each fall.
pub fn map(w: &World, team: Team, tools: &Tools) -> Map {
    let f0 = w.season_now();
    let falls = [f0, f0 + 1, f0 + 2];
    // This fall's season has started (camp has opened) and the year hasn't
    // turned: the next fall to start is the one after.
    let season_on = w.today >= in_season_from(w, team);
    let level_tier = match team {
        Team::High(_) => 0,
        Team::Nfl(_) => 2,
        _ => 1,
    };
    // Seasons each player has left at this team's division (minor bug B9).
    let division = match team {
        Team::College(j) => Some(w.programs[j].division),
        _ => None,
    };
    // The level's marks at every position, read once.
    let marks: HashMap<Position, Option<Marks>> = Position::ALL.iter().map(|&pos| (pos, (tools.marks)(pos))).collect();
    // Who counts: your roster and, at a college, your commits.
    let mut people: Vec<(usize, bool)> =
        crate::world::counts::roster(w, team).into_iter().map(|i| (i, false)).collect();
    if let Team::College(c) = team {
        use crate::world::scan::Row;
        let rows = w.people_where(|r| {
            r.recruit_stage() && (Row::is(r.signed, c) || Row::is(r.commit, c)) && r.class_of <= f0 + 2
        });
        for (i, _) in rows.filter(|(_, p)| matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)) {
            if is_commit(w, c, i) && w.people[i].class_of <= f0 + 2 {
                people.push((i, true));
            }
        }
    }
    // Who can still declare for the coming draft.
    let draft = crate::world::scouting::public::Window::of(w);
    let mut men: Vec<Man> = Vec::new();
    for (i, commit) in people {
        let p = &w.people[i];
        let pos = p.player.position;
        let read = (tools.read)(i);
        let (Some(m0), Some(range)) = (read.mid(), read.overall) else { continue };
        let age = p.player.age;
        // Each fall's level for his growth, and whether he plays then.
        let mut tiers = [level_tier; 2];
        let mut here = [true; 3];
        let mut gone: Option<(usize, String)> = None;
        let mut draft_risk = false;
        match p.stage {
            _ if commit => {
                for (n, fall) in falls.iter().enumerate() {
                    here[n] = p.class_of <= *fall;
                }
                for (n, tier) in tiers.iter_mut().enumerate() {
                    *tier = if p.class_of <= falls[n] { 1 } else { 0 };
                }
            }
            Stage::HighSchool | Stage::PrepSchool => {
                for (n, fall) in falls.iter().enumerate() {
                    here[n] = p.class_of > *fall;
                }
                if let Some(n) = here.iter().position(|h| !h) {
                    gone = Some((n, format!("graduates in {}", p.class_of)));
                }
            }
            Stage::College => {
                let div = division.unwrap_or_else(|| crate::world::eligibility::division_of(p, &w.programs));
                // The fall just played stays his from January 2 to the
                // Super Bowl, and the falls to come read the count once.
                for (n, h) in here.iter_mut().enumerate() {
                    *h = crate::world::eligibility::seasons_open(w, p, div, falls[n]) > 0;
                }
                if let Some(n) = here.iter().position(|h| !h) {
                    gone = Some((n, format!("runs out of eligibility after {}", falls[n] - 1)));
                }
            }
            _ => {
                let through = p.pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(f0 - 1, |k| k.last_year());
                for (n, fall) in falls.iter().enumerate() {
                    here[n] = through >= *fall;
                }
                if let Some(n) = here.iter().position(|h| !h) {
                    gone = Some((
                        n,
                        if through < f0 {
                            "has no contract".to_string()
                        } else {
                            format!("is under contract only through {through}")
                        },
                    ));
                }
            }
        }
        let path = growth::carry(tools.growth, m0, age, pos, &tiers, growth::MID);
        let mut vals: [Option<f64>; 3] = [0, 1, 2].map(|n| here[n].then_some(path[n]));
        // A college player among the level's best leaves early for the
        // draft once three years out of high school. A man whose time to
        // declare for this draft has run out is back.
        if p.stage == Stage::College
            && let Some(m) = marks.get(&pos).and_then(|m| m.as_ref())
        {
            for n in 0..2 {
                let season = falls[n];
                if n == 0 && draft.year == season + 1 && !draft.undecided(w, i) {
                    continue;
                }
                if vals[n].is_some_and(|v| v >= m.elite) && vals[n + 1].is_some() && season >= p.class_of + 2 {
                    for v in vals.iter_mut().skip(n + 1) {
                        *v = None;
                    }
                    draft_risk = true;
                    gone = Some((n + 1, format!("is likely to declare for the draft after {season}")));
                    break;
                }
            }
        }
        // A man in the transfer portal is gone, whatever his eligibility
        // says: the map plans without him and keeps what he would have been.
        let portal = portal_entry(w, p, season_on)
            .filter(|_| !commit)
            .map(|(why, on_hold)| leave_through_portal(&mut vals, &mut gone, &mut draft_risk, why, on_hold));
        let fit = spot_fit(read.attrs.as_ref(), &p.player, pos);
        men.push(Man { i, id: p.player.id, pos, vals, read: range, commit, gone, draft_risk, portal, fit });
    }
    // Starters each fall: now by the depth order (yours, else your
    // staff's), later by the carried reads.
    let order: Vec<(Position, Vec<u32>)> = {
        let mut o = w.seat_game_depth().unwrap_or_default();
        for (p, ids) in &w.seat_depth {
            o.retain(|x| x.0 != *p);
            o.push((*p, ids.clone()));
        }
        o
    };
    let starters = pick_starters(&men, &order, &|j, n| men[j].vals[n]);
    Map { team, falls, season_on, coming: usize::from(season_on), men, order, starters, marks }
}

/// Your seat's map as the world's own steps draw it: your staff's file
/// reads, a fresh growth table and fresh marks. None without a seat or a
/// staff of its own (another league's seat).
pub fn seat_map(w: &World) -> Option<Map> {
    let team = Team::seat(w)?;
    let staff = readers::seat_staff(w)?;
    let table = growth::table(w);
    let marks = fresh_marks(w, team);
    let read = |i: usize| staff_read(w, staff, i);
    Some(map(w, team, &Tools { read: &read, growth: &table, marks: &marks }))
}

/// The seasons a transfer could play from next season on: the season in
/// play counts until January 2 settles it, next season's rules apply, and
/// the five-year clock from high school runs out too. The windows from
/// December to January follow the season just played; the spring and
/// graduate windows come after the football year turned. `div`: the
/// division he would play for.
pub fn seasons_ahead(w: &World, p: &Person, div: crate::world::data::Division) -> u32 {
    use crate::world::eligibility;
    let m = w.today.month();
    let next = if m == 12 || m <= 1 { w.year + 1 } else { w.year };
    let allowed = eligibility::seasons_allowed(next, div);
    let used = p.college_seasons + p.cal.count_pending as u32;
    let clock = (eligibility::clock_last(p) - next + 1).max(0) as u32;
    allowed.saturating_sub(used).min(clock)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks_of(backup: f64, starter: f64, elite: f64) -> Marks {
        Marks { pool: Pool::Nfl, pos: Position::QB, backup, starter, elite, starters: vec![], backups: 0, teams: 0 }
    }

    fn man(i: usize, pos: Position, vals: [Option<f64>; 3]) -> Man {
        Man {
            i,
            id: 100 + i as u32,
            pos,
            vals,
            read: (60, 70),
            commit: false,
            gone: None,
            draft_risk: false,
            portal: None,
            fit: [0.0; SPOT_COUNT],
        }
    }

    fn all(v: f64) -> [Option<f64>; 3] {
        [Some(v), Some(v + 1.0), Some(v + 2.0)]
    }

    /// Puts man `j` in the portal, as the map does.
    fn enters(men: &mut [Man], j: usize, on_hold: bool) {
        let m = &mut men[j];
        m.portal = Some(leave_through_portal(&mut m.vals, &mut m.gone, &mut m.draft_risk, "playing time", on_hold));
    }

    fn spot(key: &str) -> usize {
        SPOTS.iter().position(|s| s.0 == key).unwrap()
    }

    #[test]
    fn a_man_in_the_portal_counts_as_gone() {
        use Position::*;
        // Two quarterbacks; the better one, a likely early entrant, enters the portal.
        let mut men = vec![man(0, QB, all(80.0)), man(1, QB, all(70.0)), man(2, RB, all(75.0))];
        men[0].draft_risk = true;
        men[0].vals[2] = None;
        men[0].gone = Some((2, "is likely to declare for the draft after 2027".into()));
        let before = pick_starters(&men, &[], &|j, n| men[j].vals[n]);
        assert_eq!(before[spot("QB")], [Some(0), Some(0), Some(1)]);
        enters(&mut men, 0, false);
        assert_eq!(men[0].vals, [None; 3], "off every fall the map plans");
        assert_eq!(men[0].gone, Some((0, "is in the transfer portal".to_string())));
        assert!(!men[0].draft_risk, "in the portal, not a draft risk to plan around");
        let after = pick_starters(&men, &[], &|j, n| men[j].vals[n]);
        assert_eq!(after[spot("QB")], [Some(1); 3], "the next man starts every fall");
        assert_eq!(after[spot("RB")], [Some(2); 3], "the other spots stand");
        let kept = men[0].portal.as_ref().unwrap();
        assert_eq!(kept.stay_gone.as_ref().map(|g| g.0), Some(2));
        assert_eq!(kept.why, "playing time");
    }

    #[test]
    fn an_entrant_on_hold_plays_the_run_out() {
        use Position::*;
        let mut men = vec![man(0, QB, all(80.0)), man(1, QB, all(70.0))];
        enters(&mut men, 0, true);
        assert_eq!(men[0].vals, [Some(80.0), None, None]);
        assert_eq!(men[0].gone.as_ref().map(|g| g.0), Some(1));
        let st = pick_starters(&men, &[], &|j, n| men[j].vals[n]);
        assert_eq!(st[spot("QB")], [Some(0), Some(1), Some(1)]);
    }

    /// Cain 2026-11-14: the center is picked as a center. Three guards read
    /// a little better overall, but the fourth man reads best at center: he
    /// takes the center spot in the falls the map plans, the guards the
    /// guard spots. Now your depth order still decides.
    #[test]
    fn the_center_is_picked_as_a_center() {
        use Position::*;
        let mut men: Vec<Man> = (0..4).map(|i| man(i, IOL, all(if i == 3 { 68.0 } else { 70.0 - i as f64 }))).collect();
        men[3].fit[spot("C")] = 4.0;
        for m in men.iter_mut().take(3) {
            m.fit[spot("C")] = -2.0;
        }
        let st = pick_starters(&men, &[], &|j, n| men[j].vals[n]);
        let (c, lg, rg) = (&st[spot("C")], &st[spot("LG")], &st[spot("RG")]);
        for n in 1..3 {
            assert_eq!(c[n], Some(3), "the best read at center takes it");
            let guards = [lg[n], rg[n]];
            assert!(guards.iter().all(|g| g.is_some_and(|j| j < 3)), "guards at guard: {guards:?}");
        }
        let order = vec![(IOL, vec![100, 101, 102, 103])];
        let now = pick_starters(&men, &order, &|j, n| men[j].vals[n]);
        assert_eq!([now[spot("LG")][0], now[spot("C")][0], now[spot("RG")][0]], [Some(0), Some(1), Some(2)]);
    }

    #[test]
    fn a_hold_never_outlives_its_season() {
        let (today, far) = (10_000, i32::MAX / 2);
        assert!(on_hold(true, far, today, true), "a playoff team's entrant, the run still on");
        assert!(!on_hold(true, today + 3, today, true), "released: he has his day");
        assert!(!on_hold(false, today + 3, today, true), "an entry dated inside the window");
        assert!(!on_hold(true, far, today, false), "the year has turned: he is in the portal");
    }

    #[test]
    fn the_depth_order_skips_a_man_in_the_portal() {
        use Position::*;
        // Your order starts the lesser back; he enters the portal.
        let mut men = vec![man(0, RB, all(60.0)), man(1, RB, all(72.0)), man(2, RB, all(66.0))];
        let order = vec![(RB, vec![100, 102, 101])];
        let st = pick_starters(&men, &order, &|j, n| men[j].vals[n]);
        assert_eq!(st[spot("RB")], [Some(0), Some(1), Some(1)], "now by your order, later by the reads");
        enters(&mut men, 0, false);
        let st = pick_starters(&men, &order, &|j, n| men[j].vals[n]);
        assert_eq!(st[spot("RB")], [Some(2), Some(1), Some(1)], "the next man in your order starts now");
    }

    #[test]
    fn verdicts_follow_the_marks() {
        let m = marks_of(60.0, 70.0, 80.0);
        assert_eq!(verdict(Some(77.0), Some(&m)), "Strength");
        assert_eq!(verdict(Some(71.0), Some(&m)), "Solid");
        assert_eq!(verdict(Some(66.0), Some(&m)), "Average");
        assert_eq!(verdict(Some(61.0), Some(&m)), THIN);
        assert_eq!(verdict(Some(50.0), Some(&m)), HOLE);
        assert_eq!(verdict(None, Some(&m)), HOLE);
    }
}
