//! Your draft board (topic 9): your director builds a first board from the
//! club's files, with his reasons; you move players, set tiers, take
//! players off the board and mark priority free agents. Kept by player id
//! for the draft it was set for.

use crate::same::Same;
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
    /// The men you moved (player id, the place you gave him, 0 the top).
    /// Each holds his place until you move someone past him; everyone else
    /// stands in your staff's order around them, so a new report moves him
    /// and never the men you placed ([`place`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<(u32, u32)>,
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

    /// The draft is over: next year's board starts with your tiers and your
    /// do-not-draft reasons on the men who went `back` to school.
    pub(crate) fn turn(&mut self, year: i32, back: impl Fn(u32) -> bool) {
        let old = std::mem::take(self);
        self.year = year;
        self.tiers = old.tiers.into_iter().filter(|x| back(x.0)).collect();
        self.dnd = old.dnd.into_iter().filter(|x| back(x.0)).collect();
    }

    pub fn tier_of(&self, id: u32) -> Option<u8> {
        self.tiers.iter().find(|x| x.0 == id).map(|x| x.1)
    }

    /// The place you gave a man you moved (0 the top).
    pub fn place_of(&self, id: u32) -> Option<usize> {
        self.moved.iter().find(|x| x.0 == id).map(|x| x.1 as usize)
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

/// Your staff's order: every prospect your club has a file on or the public
/// ranks, best grade first (the lower id at the same grade).
pub fn staff_order(grades: &HashMap<u32, f64>) -> Vec<u32> {
    let mut v: Vec<(u32, f64)> = grades.iter().map(|(&k, &g)| (k, g)).collect();
    v.sort_unstable_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().map(|x| x.0).collect()
}

/// Your board in order: the men you moved for this draft at the places you
/// gave them, everyone else in your staff's order around them. On draft
/// night a place counts the men already taken, so the ones left keep their
/// order as the picks go by.
pub fn ordered(w: &World, grades: &HashMap<u32, f64>) -> Vec<u32> {
    let b = &w.scouting.board;
    if b.moved.is_empty() || b.year != super::public::draft_year(w) {
        return staff_order(grades);
    }
    let mut whole = grades.clone();
    if let Some(l) = &w.scouting.live {
        for (id, g) in super::live::taken_grades(w, l) {
            whole.entry(id).or_insert(g);
        }
    }
    let mut v = stacked(&staff_order(&whole), &b.moved);
    v.retain(|id| grades.contains_key(id));
    v
}

/// The staff's order with the moved men lifted out and set at their places.
fn stacked(staff: &[u32], moved: &[(u32, u32)]) -> Vec<u32> {
    let there: std::collections::HashSet<u32> = staff.iter().copied().collect();
    let mut set: Vec<(u32, u32)> = moved.iter().copied().filter(|x| there.contains(&x.0)).collect();
    set.sort_unstable_by_key(|x| (x.1, x.0));
    let lifted: std::collections::HashSet<u32> = set.iter().map(|x| x.0).collect();
    let mut rest = staff.iter().copied().filter(|id| !lifted.contains(id));
    let mut set = set.into_iter().peekable();
    let mut out = Vec::with_capacity(staff.len());
    loop {
        if let Some((id, _)) = set.next_if(|x| x.1 as usize <= out.len()) {
            out.push(id);
        } else if let Some(id) = rest.next() {
            out.push(id);
        } else {
            // Places past the end of the board.
            out.extend(set.map(|x| x.0));
            return out;
        }
    }
}

/// Your board as it stands today, as deep as its page (`DEPTH`); empty
/// when you don't run an NFL club.
pub fn yours(w: &World) -> Vec<u32> {
    let mut v = ordered(w, &seat_grades(w));
    v.truncate(DEPTH);
    v
}

/// You put a man at a place on your board as it stands (0 the top), or give
/// him back to your staff (None). Only he moves: the men you placed before
/// keep their places but for the one he takes or leaves, and the rest stay
/// your staff's, so the next report still moves them.
pub fn place(w: &mut World, id: u32, to: Option<usize>) -> Result<(), String> {
    let grades = seat_grades(w);
    if !grades.contains_key(&id) {
        return Err("He isn't on your board.".into());
    }
    let year = super::public::draft_year(w);
    w.scouting.board.for_year(year);
    let shown = ordered(w, &grades);
    // The places count the men taken on draft night.
    let mut whole = grades;
    if let Some(l) = &w.scouting.live {
        for (taken, g) in super::live::taken_grades(w, l) {
            whole.entry(taken).or_insert(g);
        }
    }
    let staff = staff_order(&whole);
    let b = &mut w.scouting.board;
    let mut v = stacked(&staff, &b.moved);
    v.retain(|&x| x != id);
    b.moved.retain(|x| x.0 != id);
    let at = match to {
        // In front of the man who holds that place among the ones shown.
        Some(to) => shown
            .iter()
            .filter(|&&x| x != id)
            .nth(to)
            .and_then(|next| v.iter().position(|x| x == next))
            .unwrap_or(v.len()),
        // In front of the first man of your staff's it has behind him.
        None => {
            let rank: HashMap<u32, usize> = staff.iter().enumerate().map(|(k, &x)| (x, k)).collect();
            v.iter().position(|x| b.place_of(*x).is_none() && rank[x] > rank[&id]).unwrap_or(v.len())
        }
    };
    v.insert(at, id);
    if to.is_some() {
        b.moved.push((id, 0));
    }
    let places: HashMap<u32, u32> = v.iter().enumerate().map(|(k, &x)| (x, k as u32)).collect();
    // A man who left the class leaves the board.
    b.moved.retain_mut(|x| places.get(&x.0).map(|&k| x.1 = k).is_some());
    Ok(())
}

/// How far your place for each man you moved is over (or under) your
/// staff's grade of him, in points: the grade of the staff's men beside him
/// on your board against his own.
pub fn over(w: &World, grades: &HashMap<u32, f64>) -> HashMap<u32, f64> {
    let b = &w.scouting.board;
    let order = ordered(w, grades);
    let staffs = |x: &&u32| b.place_of(**x).is_none();
    let mut out = HashMap::new();
    for (k, id) in order.iter().enumerate().filter(|x| b.place_of(*x.1).is_some()) {
        let above = order[..k].iter().rev().find(staffs).map(|x| grades[x]);
        let below = order[k + 1..].iter().find(staffs).map(|x| grades[x]);
        let here = match (above, below) {
            (Some(a), Some(b)) => (a + b) / 2.0,
            // First or last: at least as good (or bad) as the man beside him.
            (None, Some(g)) => g.max(grades[id]),
            (Some(g), None) => g.min(grades[id]),
            (None, None) => continue,
        };
        out.insert(*id, here - grades[id]);
    }
    out
}

/// A save from before 2026-12-24 froze the board's top 400 at your last
/// move and never said which man you moved. The most men who still stand in
/// your staff's order among themselves go back to your staff; the rest keep
/// their places as moves of yours, so the board reads the same.
pub(crate) fn thaw(w: &mut World) {
    let frozen = std::mem::take(&mut w.scouting.board.frozen);
    if frozen.is_empty() || w.scouting.board.year != super::public::draft_year(w) {
        return;
    }
    let rank: HashMap<u32, usize> =
        staff_order(&seat_grades(w)).into_iter().enumerate().map(|(k, id)| (id, k)).collect();
    let v: Vec<(u32, usize)> = frozen.iter().filter_map(|id| rank.get(id).map(|&r| (*id, r))).collect();
    // The longest run in order that ends at each man, and the man before.
    let mut run: Vec<(usize, Option<usize>)> = Vec::with_capacity(v.len());
    for k in 0..v.len() {
        let before = (0..k).filter(|&j| v[j].1 < v[k].1).max_by_key(|&j| (run[j].0, j));
        run.push((before.map_or(1, |j| run[j].0 + 1), before));
    }
    let mut keep = vec![false; v.len()];
    let mut at = (0..v.len()).max_by_key(|&k| (run[k].0, k));
    while let Some(k) = at {
        keep[k] = true;
        at = run[k].1;
    }
    w.scouting.board.moved = (0..v.len()).filter(|&k| !keep[k]).map(|k| (v[k].0, k as u32)).collect();
}

/// Your club's grade of every prospect in the coming draft (player id to
/// the aligned grade): the live draft's boards while it runs, otherwise
/// your club's board built now from its files the way draft morning builds
/// it (everyone in the class with a read, `public::prospects`).
pub fn seat_grades(w: &World) -> HashMap<u32, f64> {
    if let Some(l) = &w.scouting.live {
        return super::live::grades(w, l);
    }
    let Some(t) = w.seat.and_then(|s| s.nfl_team) else { return HashMap::new() };
    if t >= w.clubs.len() {
        return HashMap::new();
    }
    let pool = super::public::club_pool(w);
    let read = |i: usize| w.people[i].cal.draft_read.map(|r| (pro_spot(&w.people[i]), r.grade));
    let raw: Vec<(crate::positions::Position, f64)> = pool.iter().filter_map(|&i| read(i)).collect();
    if raw.is_empty() {
        return HashMap::new();
    }
    let scale = DraftScale::of(w, &raw, coming_slots(w).len());
    let mut aligned: Vec<(usize, f64)> =
        pool.iter().filter_map(|&i| read(i).map(|(pos, raw)| (i, scale.of_man(&w.people[i], pos, raw)))).collect();
    aligned.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    let b = crate::world::pro::scouts::board_for(w, t, &aligned, &scale.align);
    aligned.iter().map(|&(i, g)| (w.people[i].player.id, b.grade.get(&i).copied().unwrap_or(g))).collect()
}

/// The public's rank of each prospect (player id to rank from 0): the
/// latest consensus as deep as the analysts' boards go
/// (`public::deep_consensus`), then the public's score.
pub fn public_ranks(w: &World) -> HashMap<u32, usize> {
    if let Some(l) = &w.scouting.live {
        return l.run.public_rank.iter().map(|(&i, &r)| (w.people[i].player.id, r)).collect();
    }
    let top = super::public::deep_consensus(w);
    let on: std::collections::HashSet<u32> = top.iter().copied().collect();
    let pool = super::public::prospects(w);
    let reading = super::public::Reading::standing(w, &pool);
    let mut v: Vec<(f64, u32)> =
        pool.into_iter().filter_map(|i| reading.score(w, i).map(|s| (s, w.people[i].player.id))).collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut order = top;
    order.extend(v.into_iter().map(|x| x.1).filter(|id| !on.contains(id)));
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
