//! Your draft board (topic 9): your director builds a first board from the
//! club's files, with his reasons; you move players, set tiers, take
//! players off the board and mark priority free agents. Kept by player id
//! for the draft it was set for.

use std::collections::HashMap;

use crate::world::World;
use crate::world::draft_scale::{DraftScale, pro_spot};

/// The tiers as the war room names them (screens topic 8, confirmed by
/// Cain on 2026-10-21): tier, name, what it means.
pub const TIERS: [(&str, &str); 8] = [
    ("Tier 1", "Top-ten grades"),
    ("Tier 2", "Round 1 grades"),
    ("Tier 3", "Late round 1 to round 2"),
    ("Tier 4", "Round 2 grades"),
    ("Tier 5", "Round 2 to round 3"),
    ("Tier 6", "Round 3 grades"),
    ("Tier 7", "Day 3 · rounds 4-5"),
    ("Tier 8", "Day 3 · rounds 6-7"),
];

/// Your board as you set it.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SeatBoard {
    /// The draft this board is for.
    #[serde(default)]
    pub year: i32,
    /// The men you moved (player id, your grade of him on the draft's
    /// scale: the one his place on your board went with the day you moved
    /// him). Everyone else stands at your staff's grade, so a new report
    /// moves him and never the men you placed ([`place`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<(u32, f64)>,
    /// A save from before 2026-12-24 kept the board's top 400 as they stood
    /// at your last move; read once as the file loads ([`thaw`]).
    #[serde(default, rename = "order", skip_serializing_if = "Vec::is_empty")]
    pub(crate) frozen: Vec<u32>,
    /// Tiers you set by hand (player id, tier 1-8).
    #[serde(default)]
    pub tiers: Vec<(u32, u8)>,
    /// Your do-not-draft list with the reason in your own words.
    #[serde(default)]
    pub dnd: Vec<(u32, String)>,
    /// Priority free agents: player id, bonus and guaranteed salary
    /// offered (dollars).
    #[serde(default)]
    pub pfa: Vec<(u32, u32, u32)>,
    /// Players you put back on the board after your director took them off.
    #[serde(default)]
    pub restored: Vec<u32>,
}

impl SeatBoard {
    /// A board left over from last year's draft starts fresh.
    pub fn for_year(&mut self, year: i32) {
        if self.year != year {
            *self = SeatBoard { year, ..Default::default() };
        }
    }

    pub fn tier_of(&self, id: u32) -> Option<u8> {
        self.tiers.iter().find(|x| x.0 == id).map(|x| x.1)
    }

    /// Your own grade of a man you moved.
    pub fn grade_of(&self, id: u32) -> Option<f64> {
        self.moved.iter().find(|x| x.0 == id).map(|x| x.1)
    }

    /// Sets your grade of a man, or gives him back to your staff's.
    pub fn set_grade(&mut self, id: u32, grade: Option<f64>) {
        self.moved.retain(|x| x.0 != id);
        self.moved.extend(grade.map(|g| (id, g)));
    }

    pub fn is_dnd(&self, id: u32) -> bool {
        self.dnd.iter().any(|x| x.0 == id)
    }
}

/// The tier a grade lands in, on the aligned draft scale, by where the
/// grade would go in a normal year (the class's own grades decide the
/// lines: the top ten, the first round, and so on).
pub fn tier_of_rank(rank: usize, teams: usize) -> u8 {
    let r = rank as f64 / teams.max(1) as f64;
    if r < 10.0 / 32.0 {
        1
    } else if r < 0.75 {
        2
    } else if r < 1.4 {
        3
    } else if r < 2.0 {
        4
    } else if r < 2.6 {
        5
    } else if r < 3.1 {
        6
    } else if r < 5.0 {
        7
    } else {
        8
    }
}

/// Words for a round grade from a tier.
pub fn round_words(tier: u8) -> &'static str {
    match tier {
        1 => "Top-ten grade",
        2 => "Round 1 grade",
        3 => "Late 1st-2nd grade",
        4 => "Round 2 grade",
        5 => "Round 2-3 grade",
        6 => "Round 3 grade",
        7 => "Round 4-5 grade",
        _ => "Round 6-7 grade",
    }
}

/// The out-on-a-limb rule (confirmed by Cain on 2026-10-21): we have a
/// player far from the public rank, at least 12 places or a third of our
/// rank, whichever is more. 1 higher than the public, -1 lower, 0 not.
pub fn limb(ours: usize, public: Option<usize>) -> i8 {
    let Some(p) = public else { return 0 };
    let r = ours + 1;
    let d = p as i64 + 1 - r as i64;
    if d.unsigned_abs() as f64 >= (12.0f64).max((r as f64 * 0.35).round()) { if d > 0 { 1 } else { -1 } } else { 0 }
}

/// How deep your board's page goes.
pub const DEPTH: usize = 400;

/// How far past the men beside him a man placed first or last is graded.
const CLEAR: f64 = 1.0;

/// Best grade first, the lower id at the same grade.
fn by_grade(a: &(u32, f64), b: &(u32, f64)) -> std::cmp::Ordering {
    b.1.total_cmp(&a.1).then(a.0.cmp(&b.0))
}

/// Your board before a move of yours: every prospect your club has a file
/// on or the public ranks, in your staff's order.
pub fn staff_order(grades: &HashMap<u32, f64>) -> Vec<u32> {
    let mut v: Vec<(u32, f64)> = grades.iter().map(|(&k, &g)| (k, g)).collect();
    v.sort_unstable_by(by_grade);
    v.into_iter().map(|x| x.0).collect()
}

/// Your board with the grade each man stands at: yours for a man you moved
/// for this draft, your staff's for everyone else.
fn stacked(w: &World, grades: &HashMap<u32, f64>) -> Vec<(u32, f64)> {
    let b = &w.scouting.board;
    let mut all = grades.clone();
    if b.year == super::public::draft_year(w) {
        for &(id, g) in &b.moved {
            all.entry(id).and_modify(|x| *x = g);
        }
    }
    let mut v: Vec<(u32, f64)> = all.into_iter().collect();
    v.sort_unstable_by(by_grade);
    v
}

/// Your board in order: your staff's grades (`seat_grades`), and the men
/// you moved at the grade you put them at.
pub fn ordered(w: &World, grades: &HashMap<u32, f64>) -> Vec<u32> {
    stacked(w, grades).into_iter().map(|x| x.0).collect()
}

/// Your board as it stands today, as deep as its page (`DEPTH`); empty
/// when you don't run an NFL club.
pub fn yours(w: &World) -> Vec<u32> {
    let mut v = ordered(w, &seat_grades(w));
    v.truncate(DEPTH);
    v
}

/// You put a man at a place on your board (0 the top). Only he gets a
/// grade of yours, halfway between the men he now stands between; the rest
/// stay at your staff's, so the next report still moves them.
pub fn place(w: &mut World, id: u32, to: usize) -> Result<(), String> {
    let grades = seat_grades(w);
    if !grades.contains_key(&id) {
        return Err("He isn't on your board.".into());
    }
    let mut v = stacked(w, &grades);
    let from = v.iter().position(|x| x.0 == id).unwrap_or(0);
    v.remove(from);
    let to = to.min(v.len());
    // Two men at one grade have no room between them: he goes past both,
    // the way he was moving.
    let (mut above, mut below) = (to.checked_sub(1), Some(to).filter(|&k| k < v.len()));
    while let (Some(a), Some(b)) = (above, below)
        && v[a].1 <= v[b].1
    {
        if to <= from {
            above = a.checked_sub(1);
        } else {
            below = Some(b + 1).filter(|&k| k < v.len());
        }
    }
    let grade = match (above.map(|k| v[k].1), below.map(|k| v[k].1)) {
        (Some(a), Some(b)) => (a + b) / 2.0,
        (None, Some(b)) => b + CLEAR,
        (Some(a), None) => a - CLEAR,
        (None, None) => grades[&id],
    };
    let year = super::public::draft_year(w);
    w.scouting.board.for_year(year);
    w.scouting.board.set_grade(id, Some(grade));
    Ok(())
}

/// A save from before 2026-12-24 froze the board's top 400 at your last
/// move and never said which man you moved. The most men who still stand in
/// your staff's order among themselves go back to your staff's grades; the
/// rest keep their place as moves of yours, so the board reads the same.
pub(crate) fn thaw(w: &mut World) {
    let frozen = std::mem::take(&mut w.scouting.board.frozen);
    if frozen.is_empty() || w.scouting.board.year != super::public::draft_year(w) {
        return;
    }
    let grades = seat_grades(w);
    let v: Vec<(u32, f64)> = frozen.iter().filter_map(|id| grades.get(id).map(|&g| (*id, g))).collect();
    w.scouting.board.moved.extend(out_of_line(&v));
}

/// The men out of line in a list that should run best grade first, each
/// with a grade that keeps his place: all but the longest run in order.
fn out_of_line(v: &[(u32, f64)]) -> Vec<(u32, f64)> {
    // The longest run in order that ends at each man, and the man before.
    let mut run: Vec<(usize, Option<usize>)> = Vec::with_capacity(v.len());
    for k in 0..v.len() {
        let before = (0..k).filter(|&j| by_grade(&v[j], &v[k]).is_lt()).max_by_key(|&j| (run[j].0, j));
        run.push((before.map_or(1, |j| run[j].0 + 1), before));
    }
    let mut keep = vec![false; v.len()];
    let mut at = (0..v.len()).max_by_key(|&k| (run[k].0, k));
    while let Some(k) = at {
        keep[k] = true;
        at = run[k].1;
    }
    let mut out = Vec::new();
    let mut k = 0;
    while k < v.len() {
        if keep[k] {
            k += 1;
            continue;
        }
        let end = (k..v.len()).find(|&j| keep[j]).unwrap_or(v.len());
        let n = (end - k) as f64;
        let low = v.get(end).map(|x| x.1);
        let high = k.checked_sub(1).map(|j| v[j].1).or(low.map(|g| g + CLEAR * (n + 1.0)));
        // A run in order always keeps a man, so one side is there.
        let high = high.unwrap_or(v[k].1);
        let low = low.unwrap_or(high - CLEAR * (n + 1.0));
        for (step, x) in v[k..end].iter().enumerate() {
            out.push((x.0, high - (high - low) * (step + 1) as f64 / (n + 1.0)));
        }
        k = end;
    }
    out
}

/// Your club's grade of every prospect in the coming draft (player id to
/// the aligned grade): the live draft's boards while it runs, otherwise
/// your club's board built now from its files the way draft morning builds
/// it (the declared class, plus the seniors in the fall).
pub fn seat_grades(w: &World) -> HashMap<u32, f64> {
    if let Some(l) = &w.scouting.live {
        return super::live::grades(w, l);
    }
    let Some(t) = w.seat.and_then(|s| s.nfl_team) else { return HashMap::new() };
    if t >= w.clubs.len() {
        return HashMap::new();
    }
    let pool = super::public::prospects(w);
    let read = |i: usize| w.people[i].cal.draft_read.map(|r| (pro_spot(&w.people[i]), r.grade));
    let raw: Vec<(crate::positions::Position, f64)> = pool.iter().filter_map(|&i| read(i)).collect();
    if raw.is_empty() {
        return HashMap::new();
    }
    let scale = DraftScale::of(w, &raw, coming_slots(w).len());
    let mut aligned: Vec<(usize, f64)> =
        pool.iter().filter_map(|&i| read(i).map(|(pos, raw)| (i, scale.grade(pos, raw)))).collect();
    aligned.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let b = crate::world::pro::scouts::board_for(w, t, &aligned, &scale.align);
    aligned.iter().map(|&(i, g)| (w.people[i].player.id, b.grade.get(&i).copied().unwrap_or(g))).collect()
}

/// The public's rank of each prospect (player id to rank from 0): the
/// latest consensus board, else the services' grade order.
pub fn public_ranks(w: &World) -> HashMap<u32, usize> {
    if let Some(l) = &w.scouting.live {
        return l.run.public_rank.iter().map(|(&i, &r)| (w.people[i].player.id, r)).collect();
    }
    let top = super::public::consensus(w).unwrap_or_default();
    let mut v: Vec<(f64, u32)> = super::public::prospects(w)
        .into_iter()
        .filter_map(|i| w.people[i].cal.draft_read.map(|r| (r.score, w.people[i].player.id)))
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut order = top.clone();
    order.extend(v.into_iter().map(|x| x.1).filter(|id| !top.contains(id)));
    order.into_iter().enumerate().map(|(k, id)| (id, k)).collect()
}

/// How deep the public's board goes: the analysts' published big boards
/// reach about 300 names (the Prospects page shows as many). Past it a man
/// has no public rank on a screen.
pub const PUBLISHED: usize = 300;

/// The public's rank of each prospect (`public_ranks`) as far as the
/// public's board is published (`PUBLISHED`).
pub fn published_ranks(w: &World) -> HashMap<u32, usize> {
    let mut r = public_ranks(w);
    r.retain(|_, k| *k < PUBLISHED);
    r
}

/// The coming draft's slots as they stand today: (club, round) by pick,
/// the way draft morning sets them (last season's order, traded picks to
/// their owners, comp picks), sized to the world. Before the season ends
/// the order is the clubs' current one.
pub fn coming_slots(w: &World) -> Vec<(usize, u32)> {
    if let Some(l) = &w.scouting.live {
        return l.run.board.clone();
    }
    let year = super::public::draft_year(w);
    let order = if year == w.year { crate::world::nfl_year_order(w) } else { None };
    slots_from(w, order.unwrap_or_else(|| crate::world::franchise::active_teams_in(w, year)))
}

/// The coming draft's slots with the clubs in this order: this year's
/// clubs, traded picks to their owners, comp picks.
pub(crate) fn slots_from(w: &World, order: Vec<usize>) -> Vec<(usize, u32)> {
    let year = super::public::draft_year(w);
    let seed = w.options.seed as u64;
    let base: Vec<usize> = order.into_iter().filter(|&t| crate::world::franchise::active_in(w, t, year)).collect();
    let mut board = crate::world::franchise::draft_board(
        year,
        &base,
        w.options.scale,
        seed,
        &crate::world::franchise::first_draft_in(w, year),
    );
    crate::world::pro::trades::board_owners(w, year, &mut board, &base);
    board
}
