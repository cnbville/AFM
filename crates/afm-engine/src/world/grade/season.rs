//! What a career keeps for its draft boards beside the stat book: the film
//! of the season being played, what the last three finished seasons' film
//! came to, how strong every team was, and each prospect's test day. All of
//! it goes into the save. An older save has none of it and starts empty:
//! its boards read the stat book until a season has been filmed
//! (`Table::book`).

use super::film::Film;
use super::formula::{ARM, FORTY, HEIGHT, M, SEASONS, Tests, WEIGHT};
use crate::game::stats::StatLine;
use crate::positions::{POSITION_COUNT, Position};
use crate::world::college::CollegeSeason;
use crate::world::data::Division;
use crate::world::records::BookLine;
use crate::world::schedule::Game;
use crate::world::{Stage, World};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// What the boards have to look back on.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Store {
    /// The season being played and its film so far.
    #[serde(default)]
    running: Option<(i32, Film)>,
    /// The finished seasons, the last one first.
    #[serde(default)]
    seasons: Vec<Season>,
    /// What each prospect of the coming draft did on his test day, by id.
    #[serde(default)]
    pub(super) marks: BTreeMap<u32, Tests>,
    /// What the last classes and the coming one look like on the boards.
    #[serde(default)]
    pub(crate) market: super::prices::Market,
    /// The season being played as its film has it today. Not in the save.
    #[serde(skip)]
    solved: Solved,
    /// What the class's records say of every skill today, for your own
    /// scouts at an NFL club. Not in the save.
    #[serde(skip)]
    pub(super) skills: super::skills::Today,
}

/// The film of the season being played worked out once a game day, with how
/// many games had been played: a player page asks for one man's grade at a
/// time.
#[derive(Clone, Debug, Default)]
struct Solved(OnceLock<(usize, Season)>);

/// Nothing of its own to compare: the film says the same.
impl PartialEq for Solved {
    fn eq(&self, _: &Solved) -> bool {
        true
    }
}

/// A finished season: what its film and its game lines gave that the stat
/// book doesn't keep.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Season {
    pub year: i32,
    /// What the typical FBS man at a position did (all FBS men there
    /// together): position, measure, rate, by their numbers.
    typical: Vec<(u8, u8, f64)>,
    /// Each program's points a game against the average FBS team, and its
    /// opponents'.
    pub(super) teams: Vec<[f32; 2]>,
    /// Every man's rates, good is up, in the order of the ids.
    men: Vec<Man>,
}

/// One man's season: his rate and chances by measure.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Man {
    id: u32,
    rates: Vec<(u8, f32, f32)>,
}

/// A man's level by his program's division: 0 the FBS, 1 the FCS, 2 below.
pub(super) fn level_of(d: Division) -> u8 {
    match d {
        Division::FBS => 0,
        Division::FCS => 1,
        _ => 2,
    }
}

/// The measures the game lines count and the stat book drops: sum and
/// chances, good is up.
fn from_lines(l: &StatLine) -> [(M, f64, f64); 6] {
    let touches = f64::from(l.rush + l.rec);
    let routes = f64::from(l.routes);
    [
        (M::Fumbles, -f64::from(l.fumbles), touches),
        (M::Contested, f64::from(l.contested_rec), f64::from(l.contested_tgt)),
        (M::EpaRoute, l.rec_epa, routes),
        (M::FirstsRoute, f64::from(l.rec_first), routes),
        (M::Doubled, f64::from(l.doubles), f64::from(l.rush_snaps)),
        (M::Busts, -f64::from(l.busts), f64::from(l.snaps_def)),
    ]
}

/// The least share of a season that has to be on film before the film says
/// more than the stat book (proposed, not confirmed): a career whose film
/// starts in the middle of a season reads that season from the book.
const COVERED: f64 = 0.75;

/// How much of what the season's FBS and FCS passers have dropped back is
/// on film.
fn on_film(w: &World, cs: &CollegeSeason, film: &Film) -> f64 {
    let passed = cs.book.values().filter(|l| level_of(w.programs[l.program].division) < 2);
    let all: u32 = passed.map(|l| l.line.dropbacks).sum();
    film.dropbacks() as f64 / f64::from(all.max(1))
}

/// Whether the film shows most of the season so far.
fn covered(w: &World, cs: &CollegeSeason, film: &Film) -> bool {
    on_film(w, cs, film) >= COVERED
}

/// `on_film` for the season being played, for a check.
#[cfg(feature = "debug")]
pub(crate) fn running_share(w: &World) -> Option<f64> {
    let cs = w.college.as_ref()?;
    Some(on_film(w, cs, w.draft_film.running(cs.year)?))
}

impl Season {
    /// The season so far: its film solved, every man against everyone he
    /// met, with the typical man of each position beside it.
    fn of(w: &World, cs: &CollegeSeason, film: &Film) -> Season {
        let mut lines: Vec<(u32, Position, u8, &BookLine)> = cs
            .book
            .iter()
            .filter(|(_, l)| l.games > 0)
            .filter_map(|(id, l)| Some((id, l.pos?, level_of(w.programs[l.program].division), l)))
            .collect();
        lines.sort_unstable_by_key(|x| x.0);
        let level = |id: u32| lines.binary_search_by_key(&id, |x| x.0).map_or(2, |k| lines[k].2);
        let solved = film.rates(&level);
        let mut sums: BTreeMap<(u8, u8), [f64; 2]> = BTreeMap::new();
        let mut men = Vec::with_capacity(lines.len());
        for &(id, pos, level, l) in &lines {
            let mut rates: Vec<(M, [f64; 2])> = solved.of(id).collect();
            rates.extend(from_lines(&l.line).into_iter().filter(|x| x.2 > 0.0).map(|(m, y, n)| (m, [y / n, n])));
            if level == 0 {
                for &(m, [rate, n]) in &rates {
                    let t = sums.entry((pos.index() as u8, m as u8)).or_default();
                    t[0] += rate * n;
                    t[1] += n;
                }
            }
            // Below the FCS nobody films a season: the second table reads it.
            if level < 2 && !rates.is_empty() {
                let rates = rates.into_iter().map(|(m, [x, n])| (m as u8, x as f32, n as f32)).collect();
                men.push(Man { id, rates });
            }
        }
        let typical = sums.into_iter().map(|((p, m), [y, n])| (p, m, y / n)).collect();
        Season { year: cs.year, typical, teams: strengths(w, &cs.games), men }
    }

    /// His rate at a measure, good is up, and his chances.
    pub(super) fn rate(&self, id: u32, m: M) -> Option<[f64; 2]> {
        let k = self.men.binary_search_by_key(&id, |x| x.id).ok()?;
        let r = self.men[k].rates.iter().find(|r| r.0 == m as u8)?;
        Some([f64::from(r.1), f64::from(r.2)])
    }

    /// Whether any of his snaps were filmed.
    pub(super) fn filmed(&self, id: u32) -> bool {
        self.men.binary_search_by_key(&id, |x| x.id).is_ok()
    }

    /// The typical FBS man's rate at a position.
    pub(super) fn typical(&self, pos: Position, m: M) -> Option<f64> {
        let key = (pos.index() as u8, m as u8);
        self.typical.binary_search_by_key(&key, |t| (t.0, t.1)).ok().map(|k| self.typical[k].2)
    }
}

const _: () = assert!(POSITION_COUNT < 256 && M::ALL.len() < 256);

impl Store {
    /// Whether a season was filmed.
    pub(super) fn has_film(&self) -> bool {
        !self.seasons.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.running.is_none() && self.seasons.is_empty() && self.marks.is_empty() && self.market.is_empty()
    }

    /// What a man's test day measured: his height, weight, arm and forty.
    pub(crate) fn test_day(&self, id: u32) -> Option<[Option<f64>; 4]> {
        self.marks.get(&id).map(|t| [HEIGHT, WEIGHT, ARM, FORTY].map(|k| t[k]))
    }

    /// A game's film joins its season's.
    pub(crate) fn add(&mut self, year: i32, game: Film) {
        self.solved = Solved::default();
        match &mut self.running {
            Some((y, f)) if *y == year => f.add(game),
            r => *r = Some((year, game)),
        }
    }

    /// The film of the season being played.
    fn running(&self, year: i32) -> Option<&Film> {
        self.running.as_ref().filter(|r| r.0 == year && !r.1.is_empty()).map(|r| &r.1)
    }

    pub(super) fn finished(&self, year: i32) -> Option<&Season> {
        self.seasons.iter().find(|s| s.year == year)
    }

    /// The season being played, worked out from its film so far; none while
    /// the film shows too little of it (`covered`).
    pub(super) fn so_far<'a>(&'a self, w: &World, cs: &CollegeSeason) -> Option<Cow<'a, Season>> {
        let film = self.running(cs.year).filter(|f| covered(w, cs, f))?;
        let played = cs.games.iter().filter(|g| g.played.is_some()).count();
        if let Some((_, s)) = self.solved.0.get().filter(|x| x.0 == played) {
            return Some(Cow::Borrowed(s));
        }
        match self.solved.0.set((played, Season::of(w, cs, film))) {
            Ok(()) => self.solved.0.get().map(|x| Cow::Borrowed(&x.1)),
            Err((_, s)) => Some(Cow::Owned(s)),
        }
    }

    /// How far over the typical man at a position these men were at a
    /// measure in a filmed season, on average (`debug::give_receiver`).
    #[cfg(feature = "debug")]
    pub(crate) fn over_typical(&self, ids: &[u32], year: i32, pos: Position, m: M) -> f64 {
        let Some(s) = self.finished(year) else { return 0.0 };
        let typical = s.typical(pos, m).unwrap_or(0.0);
        let over: Vec<f64> = ids.iter().filter_map(|&id| s.rate(id, m)).map(|r| r[0] - typical).collect();
        over.iter().sum::<f64>() / over.len().max(1) as f64
    }

    /// A made-up season for a man in place of his own film, for a check
    /// (`debug::give_receiver`): in `year` these measures over the typical
    /// man at his position, with his chances, and nothing filmed before.
    #[cfg(feature = "debug")]
    pub(crate) fn make_up(&mut self, id: u32, year: i32, pos: Position, over: &[(M, f64, f64)]) {
        for s in &mut self.seasons {
            let Ok(k) = s.men.binary_search_by_key(&id, |x| x.id) else { continue };
            if s.year == year {
                let rate =
                    |&(m, x, n): &(M, f64, f64)| (m as u8, (s.typical(pos, m).unwrap_or(0.0) + x) as f32, n as f32);
                let rates = over.iter().map(rate).collect();
                s.men[k].rates = rates;
            } else {
                s.men.remove(k);
            }
        }
    }
}

/// The season's lines are about to go into the stat book: its film is
/// solved for good, the season four back goes, and so does everyone who has
/// left college since.
pub(crate) fn close(w: &mut World) {
    let Some((year, film)) = w.draft_film.running.take() else { return };
    w.draft_film.solved = Solved::default();
    let whole = |cs: &&CollegeSeason| cs.year == year && !film.is_empty() && covered(w, cs, &film);
    let Some(cs) = w.college.as_ref().filter(whole) else { return };
    let season = Season::of(w, cs, &film);
    let here: std::collections::HashSet<u32> =
        w.people.iter().filter(|p| matches!(p.stage, Stage::College | Stage::Declared)).map(|p| p.player.id).collect();
    let store = &mut w.draft_film;
    store.seasons.insert(0, season);
    store.seasons.truncate(SEASONS);
    for s in &mut store.seasons {
        s.men.retain(|m| here.contains(&m.id));
        s.men.shrink_to_fit();
    }
}

/// A margin past this says no more about a team.
const MOST: f64 = 28.0;
/// The games each team is pulled to the average by, and home field to none.
pub(super) const PULL: f64 = 1.5;
const HOME_PULL: f64 = 0.01;

/// How far the average team of a level stands under the average FCS team, in
/// points a game (`data/draft_grade/levels.json`). No team from below the FCS
/// meets one from above it here, so final scores say who is strong inside his
/// own level and nothing about the level. These are the margins when this
/// game's own FCS teams play this game's own teams of each level on the match
/// engine (`grade_check levels`), so they say what the level is worth here.
/// Until 2026-12-26 they were real teams' power ratings, which put Division
/// II 14 points down and Division III 33: this game's levels stand closer,
/// and the best men from below the FCS were graded 3 to 6 points short.
/// Proposed, not confirmed.
fn under_fcs(d: Division) -> f64 {
    static T: OnceLock<BTreeMap<String, f64>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let file = super::data("levels.json", include_str!("../../../data/draft_grade/levels.json"));
        serde_json::from_str(&file).expect("the levels' distances")
    });
    t.get(d.name()).copied().unwrap_or(0.0)
}

/// How strong each program was, in points a game against the average FBS
/// team, and the mean of the teams it met: least squares on every college
/// game's margin, from final scores alone, and the levels below the FCS at
/// their known distance under it (`under_fcs`).
pub(super) fn strengths(w: &World, games: &[Game]) -> Vec<[f32; 2]> {
    let finals: Vec<(usize, usize, f64, f64)> = games
        .iter()
        .filter_map(|g| {
            let p = g.played.as_ref().filter(|p| !p.cancelled && p.score != [0, 0])?;
            let margin = f64::from(p.score[0]) - f64::from(p.score[1]);
            Some((g.home, g.away, margin.clamp(-MOST, MOST), f64::from(u8::from(g.site.is_none()))))
        })
        .collect();
    let levels: Vec<Division> = w.programs.iter().map(|p| p.division).collect();
    solve_margins(&finals, &levels)
}

/// How strong the teams of each filmed season were, read again from the
/// games the world still holds: for a world filmed before the levels'
/// distances changed (`under_fcs`).
#[cfg(feature = "debug")]
pub(crate) fn relevel(w: &mut World) {
    let held: Vec<(i32, Vec<[f32; 2]>)> = [w.college.as_ref(), w.college_prev.as_ref()]
        .into_iter()
        .flatten()
        .filter(|cs| cs.games.iter().any(|g| g.played.is_some()))
        .map(|cs| (cs.year, strengths(w, &cs.games)))
        .collect();
    for (year, teams) in held {
        if let Some(s) = w.draft_film.seasons.iter_mut().find(|s| s.year == year) {
            s.teams = teams;
        }
    }
}

/// `strengths` on final scores: (home, away, the home side's margin, 1 with
/// home field), and every program's level.
fn solve_margins(finals: &[(usize, usize, f64, f64)], levels: &[Division]) -> Vec<[f32; 2]> {
    let n = levels.len();
    let mut met: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); n];
    for &(h, a, y, f) in finals {
        met[h].push((a, y, f));
        met[a].push((h, -y, -f));
    }
    let mut r = vec![0.0; n];
    let mut home = 0.0;
    let at_home: f64 = finals.iter().map(|x| x.3).sum();
    for _ in 0..4000 {
        let mut moved: f64 = 0.0;
        for t in 0..n {
            if met[t].is_empty() {
                continue;
            }
            let sum: f64 = met[t].iter().map(|&(o, y, f)| y - f * home + r[o]).sum();
            let new = sum / (met[t].len() as f64 + PULL);
            moved = moved.max((new - r[t]).abs());
            r[t] = new;
        }
        let sum: f64 = finals.iter().map(|&(h, a, y, f)| f * (y - r[h] + r[a])).sum();
        let new = sum / (at_home + HOME_PULL);
        moved = moved.max((new - home).abs());
        home = new;
        if moved < 1e-9 {
            break;
        }
    }
    let average = |r: &[f64], d: Division| {
        let teams = (0..n).filter(|&t| levels[t] == d && !met[t].is_empty());
        let (s, k) = teams.fold((0.0, 0.0), |x, t| (x.0 + r[t], x.1 + 1.0));
        (k > 0.0).then(|| s / k)
    };
    if let Some(fcs) = average(&r, Division::FCS) {
        for d in Division::ALL.into_iter().filter(|&d| under_fcs(d) > 0.0) {
            let Some(now) = average(&r, d) else { continue };
            for t in (0..n).filter(|&t| levels[t] == d) {
                r[t] += fcs - under_fcs(d) - now;
            }
        }
    }
    let middle = average(&r, Division::FBS).unwrap_or(0.0);
    (0..n)
        .map(|t| {
            let g = met[t].len() as f64;
            let schedule = met[t].iter().map(|x| r[x.0] - middle).sum::<f64>() / g.max(1.0);
            [(r[t] - middle) as f32, schedule as f32]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two FBS teams and two FCS teams who all meet, two Division II teams
    /// and two Division III teams who only meet each other.
    #[test]
    fn a_level_nobody_above_plays_stands_under_the_fcs() {
        use Division::*;
        let levels = [FBS, FBS, FCS, FCS, D2, D2, D3, D3];
        let mut finals = Vec::new();
        for _ in 0..6 {
            finals.extend([(0, 1, 7.0, 0.0), (0, 2, 24.0, 0.0), (1, 3, 24.0, 0.0), (2, 3, 7.0, 0.0)]);
            finals.extend([(4, 5, 10.0, 0.0), (6, 7, 20.0, 0.0)]);
        }
        let s = solve_margins(&finals, &levels);
        let middle = |a: usize, b: usize| f64::from(s[a][0] + s[b][0]) / 2.0;
        assert!(middle(0, 1).abs() < 1e-5);
        let fcs = middle(2, 3);
        assert!((-24.0..-15.0).contains(&fcs), "the FCS at {fcs}");
        assert!((middle(4, 5) - (fcs - under_fcs(D2))).abs() < 1e-4);
        assert!((middle(6, 7) - (fcs - under_fcs(D3))).abs() < 1e-4);
        // Who is stronger inside a level is what the scores say, and a team's
        // schedule is the teams it met.
        assert!(s[4][0] > s[5][0] + 5.0 && s[6][0] > s[7][0] + 10.0);
        assert!((s[4][1] - s[5][0]).abs() < 1e-5);
    }
}
