//! Who plays whom in a college league each season, and where (long-run gap
//! 8). Real leagues don't draw their schedules: each has games it plays
//! every year (a division's, a list of yearly opponents) and rotates the
//! rest, so no school waits years longer than another, and the next meeting
//! is at the other school.
//!
//! - What a league plays every year comes from the real leagues' own
//!   formats, season by season (`league_schedules.csv`).
//! - The rest go to the pairs that have waited longest. Most leagues play
//!   an opponent two years running, home and away, then rotate; some change
//!   every rotating game each year (`Form::single`).
//! - The world remembers every pair's last league game (`Meetings`, kept on
//!   the season), so a league that gains or loses a school goes on from
//!   where it was: the newcomer has never played anyone, and comes first.

use crate::same::Same;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::World;
use super::college::CollegeSeason;
use super::data::{LeagueKind, LeagueRow, league_rows, rivalry_even_host};
use super::season::key_uniform;
use crate::calendar::data::{RIVALRIES, RivalrySlot};

/// Two schools, the lower id first.
pub(crate) type Pair = (usize, usize);

pub(crate) fn pair(a: usize, b: usize) -> Pair {
    (a.min(b), a.max(b))
}

/// Two schools' last league game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Met {
    pub last: i32,
    /// The last season each of the two hosted it, the lower id's first (0:
    /// never).
    pub at: [i32; 2],
    /// Seasons in a row they had played by then.
    pub run: u8,
}

/// Every league pair's last meeting.
pub(crate) type Meetings = BTreeMap<Pair, Met>;

/// Seasons a pair that has stopped meeting is remembered.
const REMEMBERED: i32 = 30;

/// Every league pair's last meeting before a season: what the season before
/// it remembered, with that season's own league games.
pub(crate) fn meetings(w: &World, season: i32) -> Meetings {
    let before = [w.college.as_ref(), w.college_prev.as_ref()].into_iter().flatten().filter(|c| c.year < season);
    before.max_by_key(|c| c.year).map_or_else(Meetings::new, after)
}

/// The memory once a season's league games are played.
fn after(cs: &CollegeSeason) -> Meetings {
    let mut met = cs.met.clone();
    met.retain(|_, m| cs.year - m.last < REMEMBERED);
    for g in cs.games.iter().filter(|g| g.conference && g.played.is_none_or(|p| !p.cancelled)) {
        remember(&mut met, cs.year, (g.home, g.away), g.site.is_some());
    }
    met
}

pub(crate) fn remember(met: &mut Meetings, season: i32, (home, away): (usize, usize), neutral: bool) {
    let p = pair(home, away);
    let old = met.get(&p);
    let run = old.filter(|m| m.last == season - 1).map_or(1, |m| m.run.saturating_add(1));
    let mut at = old.map_or([0; 2], |m| m.at);
    if !neutral {
        at[(home != p.0) as usize] = season;
    }
    met.insert(p, Met { last: season, at, run });
}

/// How a league sets its schedule in a season.
#[derive(Debug, Default)]
pub(crate) struct Form {
    /// The games it plays every year.
    pub yearly: BTreeSet<Pair>,
    /// Its rotating games change every year, instead of a home game and a
    /// return the year after.
    pub single: bool,
    /// The season's opponents the league has already announced, with who
    /// hosts (`data::published`): they stand before everything else.
    pub published: BTreeMap<Pair, Fixed>,
    /// Its divisions, by name; none without them. Every member of one plays
    /// the others every year.
    pub divisions: Vec<(String, Vec<usize>)>,
}

/// The league's format: the real one's divisions and yearly opponents
/// (`league_schedules.csv`; after 2026 the last known format goes on), and
/// each listed rivalry. A league that publishes its yearly games leaves the
/// other rivalries inside it to the rotation, as the SEC does with Alabama
/// and LSU from 2026; a rival who joined it since keeps his. Divisions go
/// once a member has no game left for the others (the ACC with Notre Dame
/// in 2020). `games` is each member's count (`league_rules::games`).
pub(crate) fn form(w: &World, league: &str, members: &[usize], games: &[u32], season: i32) -> Form {
    let rows: Vec<&LeagueRow> = league_rows(league, season).collect();
    let id: HashMap<&str, usize> = members.iter().map(|&p| (w.programs[p].real_name.as_str(), p)).collect();
    let here = |r: &LeagueRow| -> Vec<usize> { r.schools.iter().filter_map(|s| id.get(s.as_str()).copied()).collect() };
    let mut yearly = BTreeSet::new();
    for r in rows.iter().filter(|r| r.kind == LeagueKind::Annual) {
        if let [a, b] = here(r)[..] {
            yearly.insert(pair(a, b));
        }
    }
    let listed = |name: &str| {
        rows.iter()
            .any(|r| matches!(r.kind, LeagueKind::Division | LeagueKind::League) && r.schools.iter().any(|s| s == name))
    };
    for r in RIVALRIES.iter().filter(|r| r.slot != RivalrySlot::ArmyNavy) {
        let (Some(&a), Some(&b)) = (id.get(r.a), id.get(r.b)) else { continue };
        let played = super::data::rivalry_past(r.a, r.b).is_none_or(|h| h.played(season));
        if played && !(listed(r.a) && listed(r.b)) {
            yearly.insert(pair(a, b));
        }
    }
    let of = |r: &&&LeagueRow| r.kind == LeagueKind::Division;
    let mut divisions = split(rows.iter().filter(of).map(|r| (r.name.clone(), here(r))).collect(), members);
    let mut inside = yearly.clone();
    for (_, d) in &divisions {
        for (k, &a) in d.iter().enumerate() {
            inside.extend(d[k + 1..].iter().map(|&b| pair(a, b)));
        }
    }
    // Divisions that leave a member no game for the rest of the league go.
    let stuck = |(&p, &g): (&usize, &u32)| {
        let n = inside.iter().filter(|q| q.0 == p || q.1 == p).count();
        n >= g as usize && n + 1 < members.len()
    };
    if members.iter().zip(games).any(stuck) {
        divisions.clear();
    } else {
        yearly = inside;
    }
    let published = super::data::published(season)
        .iter()
        .filter(|g| g.league)
        .filter_map(|g| {
            let (&host, &guest) = (id.get(g.home)?, id.get(g.away)?);
            // Two schools who moved to a new league together leave the old
            // one's schedule behind.
            let ours = |p: usize| w.programs[p].base.as_ref().is_some_and(|b| b.1 == league);
            (ours(host) && ours(guest))
                .then(|| (pair(host, guest), Fixed { host, neutral: super::deals::site_of(g).is_some() }))
        })
        .collect();
    Form { yearly, single: rows.iter().any(|r| r.kind == LeagueKind::Single), published, divisions }
}

/// The league's divisions with the members it has now: a school that joined
/// since goes to the smallest. A league whose divisions are three schools
/// apart drops them, as the MAC and the Mountain West did.
fn split(mut divisions: Vec<(String, Vec<usize>)>, members: &[usize]) -> Vec<(String, Vec<usize>)> {
    if divisions.len() < 2 {
        return Vec::new();
    }
    let placed: BTreeSet<usize> = divisions.iter().flat_map(|d| &d.1).copied().collect();
    for &p in members.iter().filter(|p| !placed.contains(p)) {
        if let Some(d) = divisions.iter_mut().min_by_key(|d| d.1.len()) {
            d.1.push(p);
        }
    }
    let size = |d: &(String, Vec<usize>)| d.1.len();
    let (most, least) = (divisions.iter().map(size).max().unwrap_or(0), divisions.iter().map(size).min().unwrap_or(0));
    if most > least + 2 {
        return Vec::new();
    }
    divisions
}

/// Whether two league members' game is Army and Navy's, which is never a
/// league game.
pub(crate) fn army_navy(w: &World, a: usize, b: usize) -> bool {
    let name = |p: usize| w.programs[p].real_name.as_str();
    matches!((name(a), name(b)), ("Army", "Navy") | ("Navy", "Army"))
}

/// A league's games in a season, (home, away).
pub(crate) fn schedule(
    w: &World,
    league: &str,
    members: &[usize],
    season: i32,
    met: &Meetings,
    seed: u64,
) -> Vec<(usize, usize)> {
    let games = super::league_rules::games(w, league, members, season);
    let form = form(w, league, members, &games, season);
    season_games(w, members, &games, &form, season, met, seed)
}

/// `schedule` in a given format.
pub(crate) fn season_games(
    w: &World,
    members: &[usize],
    games: &[u32],
    form: &Form,
    season: i32,
    met: &Meetings,
    seed: u64,
) -> Vec<(usize, usize)> {
    let edges = opponents(members, games, season, form, met, seed, |a, b| army_navy(w, a, b));
    // The games whose site isn't the league's to rotate: a neutral site,
    // and a yearly rivalry on its real alternation.
    let name = |p: usize| w.programs[p].real_name.as_str();
    let mut fixed: HashMap<Pair, Fixed> = HashMap::new();
    for r in RIVALRIES {
        let on = |&&(a, b): &&Pair| (name(a) == r.a && name(b) == r.b) || (name(a) == r.b && name(b) == r.a);
        let Some(&e) = edges.iter().find(on) else { continue };
        if r.neutral.is_some() || form.yearly.contains(&e) {
            let host = if name(e.0) == rivalry_host(r.a, r.b, season) { e.0 } else { e.1 };
            fixed.insert(e, Fixed { host, neutral: r.neutral.is_some() });
        }
    }
    fixed.extend(form.published.iter().map(|(&p, &f)| (p, f)));
    hosts(members, &edges, form, &fixed, season, met, seed)
}

/// A game whose site isn't the league's to rotate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fixed {
    /// Its host, in name only at a neutral site.
    pub host: usize,
    pub neutral: bool,
}

/// Who hosts a listed rivalry in a season: the real alternation, going on.
pub(crate) fn rivalry_host(a: &'static str, b: &'static str, season: i32) -> &'static str {
    if (season % 2 == 0) == rivalry_even_host(a, b, season) { a } else { b }
}

/// What playing a pair this season is worth: a game the league has already
/// announced above all, then a yearly one, then
/// the return of a first game last season, then the longest wait. A pair
/// that has never met comes before any wait.
fn worth(p: Pair, season: i32, form: &Form, met: &Meetings) -> i64 {
    const ANNOUNCED: u32 = 22;
    const YEARLY: u32 = 21;
    const RETURN: u32 = 20;
    const NEVER: u32 = 19;
    const LONGEST: i32 = 18;
    if form.published.contains_key(&p) {
        return 4i64.pow(ANNOUNCED);
    }
    if form.yearly.contains(&p) {
        return 4i64.pow(YEARLY);
    }
    let Some(m) = met.get(&p) else { return 4i64.pow(NEVER) };
    let wait = (season - m.last).max(1);
    if !form.single && wait == 1 && m.run % 2 == 1 {
        return 4i64.pow(RETURN);
    }
    // Among last season's opponents, the ones met longest without a break go.
    if wait == 1 { 4 - (m.run as i64 / 2).min(3) } else { 4i64.pow(wait.min(LONGEST) as u32) }
}

/// The league's opponents in a season: every member plays its own count in
/// `games`, and the games played are worth the most they can be together
/// (`worth`).
pub(crate) fn opponents(
    members: &[usize],
    games: &[u32],
    season: i32,
    form: &Form,
    met: &Meetings,
    seed: u64,
    never: impl Fn(usize, usize) -> bool,
) -> Vec<Pair> {
    const ANY: i64 = 1 << 50;
    let n = members.len();
    // Worth by place in `members`; None for a pair that can't be a league game.
    let mut value = vec![vec![None; n]; n];
    for i in 0..n {
        for j in i + 1..n {
            let (a, b) = (members[i], members[j]);
            if !never(a, b) {
                let v = ANY + worth(pair(a, b), season, form, met);
                value[i][j] = Some(v);
                value[j][i] = Some(v);
            }
        }
    }
    let mut best: Option<(i64, Vec<Vec<bool>>)> = None;
    // A few starts, each with its own order among equals; the best stands.
    for start in 0..STARTS {
        let on = draw(&value, games, seed ^ (start.wrapping_mul(0x9E37_79B9)));
        let total = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|&(i, j)| on[i][j]);
        let total = total.map(|(i, j)| value[i][j].unwrap_or(0)).sum::<i64>();
        if best.as_ref().is_none_or(|b| total > b.0) {
            best = Some((total, on));
        }
    }
    let on = best.map(|b| b.1).unwrap_or_default();
    let mut out: Vec<Pair> = Vec::new();
    for i in 0..n {
        out.extend((i + 1..n).filter(|&j| on[i][j]).map(|j| pair(members[i], members[j])));
    }
    out.sort_unstable();
    out
}

/// Starts of a league's draw.
const STARTS: u64 = 12;

/// One draw: the most valuable games first, then changes of two games (or
/// one, for a member still short) while they make the whole worth more.
fn draw(value: &[Vec<Option<i64>>], games: &[u32], seed: u64) -> Vec<Vec<bool>> {
    let n = value.len();
    let mut on = vec![vec![false; n]; n];
    let mut count = vec![0u32; n];
    let mut order: Vec<(i64, f64, usize, usize)> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            if let Some(v) = value[i][j] {
                order.push((v, key_uniform(seed, (i * 4099 + j) as u64), i, j));
            }
        }
    }
    order.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.same_cmp(&y.1)).then((x.2, x.3).cmp(&(y.2, y.3))));
    for &(_, _, i, j) in &order {
        if count[i] < games[i] && count[j] < games[j] {
            (on[i][j], on[j][i]) = (true, true);
            count[i] += 1;
            count[j] += 1;
        }
    }
    let set = |on: &mut Vec<Vec<bool>>, i: usize, j: usize, to: bool| {
        (on[i][j], on[j][i]) = (to, to);
    };
    // Every chain of at most two games out and three in, or two in: a walk
    // that swaps games in and out by turns from one member back to itself,
    // or between two members with a game to spare.
    while let Some(chain) = better(value, &on, &count, games) {
        for (k, w) in chain.windows(2).enumerate() {
            set(&mut on, w[0], w[1], k % 2 == 0);
        }
        if chain.first() != chain.last() || chain.len() % 2 == 0 {
            count[chain[0]] += 1;
            count[chain[chain.len() - 1]] += 1;
        }
    }
    on
}

/// A chain of members that makes the league's games worth more: the games
/// between them go in and out by turns, the first one in. It ends where it
/// started (nobody's count changes), or runs from one member short of games
/// to another and ends with a game in. Up to six games long.
///
/// A round chain worth making can start where every stretch of it already
/// gains, so one that doesn't yet is dropped at once.
fn better(value: &[Vec<Option<i64>>], on: &[Vec<bool>], count: &[u32], games: &[u32]) -> Option<Vec<usize>> {
    let n = value.len();
    let out: Vec<Vec<usize>> = (0..n).map(|i| (0..n).filter(|&j| on[i][j]).collect()).collect();
    let short = |p: usize| count[p] < games[p];
    for a in 0..n {
        for b in 0..n {
            let Some(ab) = value[a][b].filter(|_| !on[a][b]) else { continue };
            if short(a) && short(b) {
                return Some(vec![a, b]);
            }
            for &c in out[b].iter().filter(|&&c| c != a) {
                let one = ab - value[b][c].unwrap_or(0);
                if one <= 0 && !short(a) {
                    continue;
                }
                for d in 0..n {
                    if d == b || d == c || on[c][d] {
                        continue;
                    }
                    let Some(cd) = value[c][d] else { continue };
                    if d != a && on[d][a] && one + cd > value[d][a].unwrap_or(0) {
                        return Some(vec![a, b, c, d, a]);
                    }
                    // Between two short members (or one short by two).
                    if short(a) && short(d) && (a != d || count[a] + 2 <= games[a]) {
                        return Some(vec![a, b, c, d]);
                    }
                    if d == a || one <= 0 {
                        continue;
                    }
                    for &e in out[d].iter().filter(|&&e| e != a && e != b && e != c) {
                        let two = one + cd - value[d][e].unwrap_or(0);
                        if two <= 0 {
                            continue;
                        }
                        for &f in out[a].iter().filter(|&&f| ![b, c, d, e].contains(&f) && !on[e][f]) {
                            let Some(ef) = value[e][f] else { continue };
                            if two + ef > value[f][a].unwrap_or(0) {
                                return Some(vec![a, b, c, d, e, f, a]);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Who hosts each game: the school that travelled last time, bent only as
/// far as it takes to give every member as many home games as road games
/// (one more or fewer in an odd count). `fixed` holds the games with a set
/// host; a neutral site counts for neither.
pub(crate) fn hosts(
    members: &[usize],
    edges: &[Pair],
    form: &Form,
    fixed: &HashMap<Pair, Fixed>,
    season: i32,
    met: &Meetings,
    seed: u64,
) -> Vec<(usize, usize)> {
    let place: HashMap<usize, usize> = members.iter().enumerate().map(|(k, &p)| (p, k)).collect();
    let n = members.len();
    let (mut home, mut total) = (vec![0i32; n], vec![0i32; n]);
    let mut legs: Vec<Leg> = Vec::new();
    for &(a, b) in edges {
        let (i, j) = (place[&a], place[&b]);
        let at = met.get(&(a, b)).map_or([0; 2], |m| m.at);
        let (first, free) = match fixed.get(&(a, b)) {
            Some(f) => (f.host == a, false),
            None if at[0] != at[1] => (at[0] < at[1], true),
            None => {
                let coin = key_uniform(seed ^ season as u64, (a * 4099 + b) as u64) < 0.5;
                let level = home[i] * 2 - total[i] - (home[j] * 2 - total[j]);
                (if level == 0 { coin } else { level < 0 }, true)
            }
        };
        // Sending a school to the same place again costs more the longer
        // the other has waited to host.
        let cost = if at[0] == at[1] { 0 } else { 10 + 5 * (season - at[0].min(at[1])).min(12) };
        let sides = if first { (i, j) } else { (j, i) };
        let neutral = fixed.get(&(a, b)).is_some_and(|f| f.neutral);
        if !neutral {
            home[sides.0] += 1;
            total[i] += 1;
            total[j] += 1;
        }
        legs.push(Leg { sides, neutral, free, due: true, cost, yearly: form.yearly.contains(&(a, b)) });
    }
    // The yearly games come out even first, then the rotating ones, then
    // all together: a league whose two kinds are each even stays even when
    // every site turns.
    even(n, &mut legs, |l| l.yearly, None);
    even(n, &mut legs, |l| !l.yearly, None);
    // Last season's extra home games: with an odd count, a school that had
    // five at home then has four now.
    let extra: Vec<i32> = members
        .iter()
        .map(|&p| {
            let last = met.iter().filter(|(q, m)| m.last == season - 1 && (q.0 == p || q.1 == p));
            last.map(|(q, m)| if m.at[(q.0 != p) as usize] == season - 1 { 1 } else { -1 }).sum()
        })
        .collect();
    even(n, &mut legs, |_| true, Some(&extra));
    legs.iter().map(|l| (members[l.sides.0], members[l.sides.1])).collect()
}

/// A league game on its way to a site: its two sides (the host first).
struct Leg {
    sides: (usize, usize),
    neutral: bool,
    /// Whether it can still change sides.
    free: bool,
    /// Whether it is at the school whose turn it is.
    due: bool,
    /// What it costs to have it at the other one (0: nobody's turn).
    cost: i32,
    yearly: bool,
}

/// The home games of some of a league's games, evened out.
struct Sites<'a> {
    legs: &'a mut [Leg],
    mine: Vec<usize>,
    home: Vec<i32>,
    total: Vec<i32>,
}

impl Sites<'_> {
    /// The cheapest chain of games that moves one home game from a member
    /// to one that has room, leaving out one game: its cost, where it ends
    /// and the games that change sides.
    fn chain(&self, from: usize, without: usize, room: impl Fn(usize) -> bool) -> Option<(i32, usize, Vec<usize>)> {
        let n = self.home.len();
        let (mut cost, mut via) = (vec![i32::MAX; n], vec![usize::MAX; n]);
        cost[from] = 0;
        for _ in 0..n {
            let mut moved = false;
            for &k in self.mine.iter().filter(|&&k| self.legs[k].free && k != without) {
                let l = &self.legs[k];
                let (x, y) = l.sides;
                let step = 1 + if l.due { l.cost } else { 0 };
                if cost[x] != i32::MAX && cost[x] + step < cost[y] {
                    (cost[y], via[y]) = (cost[x] + step, k);
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        let to = (0..n).filter(|&p| p != from && cost[p] != i32::MAX && room(p)).min_by_key(|&p| (cost[p], p))?;
        let (mut at, mut games) = (to, Vec::new());
        while at != from {
            games.push(via[at]);
            at = self.legs[via[at]].sides.0;
        }
        Some((cost[to], to, games))
    }
    /// Turns a game round.
    fn turn(&mut self, k: usize) {
        let l = &mut self.legs[k];
        let (h, a) = l.sides;
        l.sides = (a, h);
        l.due = l.cost == 0 || !l.due;
        self.home[h] -= 1;
        self.home[a] += 1;
    }
}

/// Evens out the members' home and road games among some of the games (one
/// more or fewer in an odd count), along the chain of games that sends the
/// fewest schools to the same place twice running. With last season's
/// `extra` home games, a school that had one more then has one fewer now
/// where that sends at most two schools back to the same place.
fn even(n: usize, legs: &mut [Leg], among: impl Fn(&Leg) -> bool, extra: Option<&[i32]>) {
    const NOBODY: usize = usize::MAX;
    let mine: Vec<usize> = (0..legs.len()).filter(|&k| !legs[k].neutral && among(&legs[k])).collect();
    let (mut home, mut total) = (vec![0i32; n], vec![0i32; n]);
    for &k in &mine {
        let (h, a) = legs[k].sides;
        home[h] += 1;
        total[h] += 1;
        total[a] += 1;
    }
    let high: Vec<i32> = total.iter().map(|t| (t + 1) / 2).collect();
    let low: Vec<i32> = total.iter().map(|t| t / 2).collect();
    let mut s = Sites { legs, mine, home, total };
    for p in 0..n {
        while s.home[p] > high[p] {
            let Some((_, _, games)) = s.chain(p, NOBODY, |q| s.home[q] < high[q]) else { break };
            games.into_iter().for_each(|k| s.turn(k));
        }
    }
    // A member still short takes one from any that can spare it.
    for p in 0..n {
        while s.home[p] < low[p] {
            let spare = (0..n).filter(|&q| s.home[q] > low[q]);
            let best = spare.filter_map(|q| s.chain(q, NOBODY, |x| x == p)).min_by_key(|c| c.0);
            let Some((_, _, games)) = best else { break };
            games.into_iter().for_each(|k| s.turn(k));
        }
    }
    if let Some(extra) = extra {
        for p in 0..n {
            if extra[p] > 0 && s.total[p] % 2 == 1 && s.home[p] == high[p] {
                let room = |q: usize| extra[q] < 0 && s.total[q] % 2 == 1 && s.home[q] == low[q];
                if let Some((_, _, games)) = s.chain(p, NOBODY, room).filter(|c| c.0 <= 60) {
                    games.into_iter().for_each(|k| s.turn(k));
                }
            }
        }
    }
    // A game that ended up in the wrong place goes back where a cheaper
    // chain of others can make up for it.
    for _ in 0..3 {
        let mut turned = false;
        for k in s.mine.clone() {
            let (h, a) = s.legs[k].sides;
            if s.legs[k].due || !s.legs[k].free {
                continue;
            }
            if let Some((_, _, games)) = s.chain(a, k, |q| q == h).filter(|c| c.0 < s.legs[k].cost) {
                s.turn(k);
                games.into_iter().for_each(|g| s.turn(g));
                turned = true;
            }
        }
        if !turned {
            break;
        }
    }
}
