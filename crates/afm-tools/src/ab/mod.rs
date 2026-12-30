//! A/B tests: does a body or a rating change the stats, the way it does in
//! real football? (`afm/ab-tests/plan.md`, agreed by Cain 2026-11-06.)
//!
//! Each test changes one thing for every player at a position (or for one
//! team's players, the "my team" view) and plays the same games, on the
//! same seeds, in every arm. Each arm is low, typical or high. A body
//! number moves about 1.5 spreads around the position's real combine mean;
//! a rating moves 15 points; a tendency goes to 4 and 16; a Dynamic Link
//! is off or full. "As recruited" arms swap in players drawn by the game's
//! own generator at that position, split by the body and matched on
//! overall. Bands come from the games themselves: a block jackknife over
//! 50 blocks of games, paired across arms (the same games in each).
//!
//! Same engine and code paths as the game; the game itself changes nothing.

use afm_engine::same::Same;
use std::collections::{BTreeMap, HashMap, HashSet};

use afm_engine::Rng;
use afm_engine::attributes::{Attr, Attributes, MAX_RATING, MIN_RATING};
use afm_engine::body::{Body, Drills, body_now, forty_weight};
use afm_engine::game::playbook::ORole;
use afm_engine::game::scrimmage::DSlot;
use afm_engine::game::sim::{FoulKind, Move};
use afm_engine::game::stats::{BlockRep, PlayRecord, PlayType};
use afm_engine::game::{Conditions, GamePlayer, GameResult, GameTeam, Venue, quick_game_in};
use afm_engine::links::Link;
use afm_engine::player::{Level, Player, ProspectOptions, generate_prospect};
use afm_engine::positions::{Position, overall_for};
use afm_engine::spots::{Spot, spot_rating};
use afm_engine::tendencies::Tend;
use rayon::prelude::*;

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.max(lo).min(hi)
}

// ------------------------------------------------------------------ rosters

/// A team and its players as people (`people[i]` is `team.players[i]`).
#[derive(Clone)]
pub struct Squad {
    pub team: GameTeam,
    pub people: Vec<Player>,
}

/// The test league every check uses: 32 teams at the level's spread.
pub fn synthetic(level: Level, seed: u32) -> Vec<Squad> {
    crate::league::test_league_people(level, 32, seed)
        .into_iter()
        .map(|(team, people)| Squad { team, people })
        .collect()
}

/// A world's 32 NFL clubs as they would dress today (a world file).
pub fn world_nfl(path: &str) -> Vec<Squad> {
    nfl_squads(&afm_engine::save::read_world(std::path::Path::new(path)).expect("read the world file"))
}

/// The same from a world already read.
pub fn nfl_squads(w: &afm_engine::world::World) -> Vec<Squad> {
    let mut v: Vec<Squad> =
        (0..w.nfl.len()).filter_map(|t| w.debug_nfl_team(t)).map(|(team, people)| Squad { team, people }).collect();
    let mut teams: Vec<GameTeam> = v.iter().map(|s| s.team.clone()).collect();
    own_league(&mut teams, afm_engine::player::Level::NFL);
    for (s, t) in v.iter_mut().zip(teams) {
        s.team.league = t.league;
        sub_safeties(std::slice::from_mut(&mut s.team));
    }
    v
}

/// A world's 32 NFL clubs in the shape of `world_college` (no conferences and
/// no games: the clubs play the tools' own schedule), so a check can keep them.
pub fn world_nfl_teams(path: &str) -> CollegeTeams {
    let teams: Vec<GameTeam> = world_nfl(path).into_iter().map(|s| s.team).collect();
    let conf = vec![String::new(); teams.len()];
    (teams, conf, Vec::new())
}

/// A world's teams with their next safeties taught the nickel (realism
/// audit item 3, who makes the tackle): each staff lists its third and
/// fourth safeties there every spring and camp (`spots::sub_safeties`), so
/// a world file from before that has none and no safety plays its fifth or
/// sixth back. Its teams get them here as its next listing would give
/// them. AFM_SUBS=off leaves them out.
pub fn sub_safeties(teams: &mut [GameTeam]) {
    if std::env::var("AFM_SUBS").is_ok_and(|v| v == "off") {
        return;
    }
    for t in teams {
        let mut s: Vec<usize> = (0..t.players.len()).filter(|&i| t.players[i].position == Position::S).collect();
        s.sort_by(|&a, &b| t.players[b].overall_at(Position::S).same_cmp(&t.players[a].overall_at(Position::S)));
        for &i in s.iter().skip(2).take(2) {
            t.players[i].spots_played |= afm_engine::spots::Spot::NB.bit();
        }
    }
}

/// A world's teams with their coordinators' own dime habits (realism audit
/// item 3, who makes the tackle; `Staff::dime`): a college season keeps its
/// teams as it built them, so a world file from before the habit has every
/// staff at the typical one, and their sixth back would differ far less
/// than real staffs' does. Each gets one here, drawn as the next season's
/// build draws it for its coordinator (a standard normal), by the team's
/// name. Teams that carry any are left alone. The offensive coordinators'
/// tight end habits (`Staff::tight`) and tempo (`Staff::tempo`) come the
/// same way.
pub fn dime_habits(teams: &mut [GameTeam]) {
    let (dime, tight) = (teams.iter().any(|t| t.staff.dime != 0.0), teams.iter().any(|t| t.staff.tight != 0.0));
    let tempo = teams.iter().any(|t| t.staff.tempo != 0.0);
    for t in teams {
        let key = t.name.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
        if !dime {
            t.staff.dime = Rng::new(key ^ 0x6C8E_9CF5).normal(0.0, 1.0);
        }
        if !tight {
            t.staff.tight = Rng::new(key ^ 0x3A97_E1C5).normal(0.0, 1.0);
        }
        if !tempo {
            t.staff.tempo = Rng::new(key ^ 0x52B7_0D93).normal(0.0, 1.0);
        }
    }
}

/// A world's teams read as their own league (realism audit, the run lean):
/// teams that came without their league's typical men (a world file from
/// before them, or a world read before its season's first game) get the
/// typical men of the teams read here, as the world works them out
/// (`game::league_men`). AFM_LEAGUE=off reads every team about the level's
/// synthetic typical men instead, as before.
pub fn own_league(teams: &mut [GameTeam], level: afm_engine::player::Level) {
    if std::env::var("AFM_LEAGUE").is_ok_and(|v| v == "off") {
        teams.iter_mut().for_each(|t| t.league = None);
        return;
    }
    if teams.is_empty() || teams.iter().all(|t| t.league.is_some()) {
        return;
    }
    let men = std::sync::Arc::new(afm_engine::game::league_men(&teams.iter().collect::<Vec<_>>(), level));
    teams.iter_mut().for_each(|t| t.league = Some(men.clone()));
}

/// A world's college programs in one division (`FBS`, `FCS`, ...) as its
/// season's games played them, each with its conference, and the season's
/// regular-season games between two of them, (home, away) as indexes into
/// the teams (a world file).
pub type CollegeTeams = (Vec<GameTeam>, Vec<String>, Vec<(usize, usize)>);

pub fn world_college(path: &str, division: &str) -> CollegeTeams {
    let w = afm_engine::save::read_world(std::path::Path::new(path)).expect("read the world file");
    let mut at = HashMap::new();
    let (mut teams, mut conf) = (Vec::new(), Vec::new());
    for p in (0..w.programs.len()).filter(|&p| w.programs[p].division.name() == division) {
        if let Some(t) = w.debug_season_team(p) {
            at.insert(p, teams.len());
            teams.push(t);
            conf.push(w.programs[p].conference.clone());
        }
    }
    let games = w
        .debug_college_games()
        .into_iter()
        .filter(|g| g.3)
        .filter_map(|(h, a, _, _)| Some((*at.get(&h)?, *at.get(&a)?)))
        .collect();
    let level = w
        .programs
        .iter()
        .find(|p| p.division.name() == division)
        .map(|p| afm_engine::world::division_level(p.division));
    own_league(&mut teams, level.unwrap_or(afm_engine::player::Level::FBS));
    sub_safeties(&mut teams);
    dime_habits(&mut teams);
    (teams, conf, games)
}

/// A world's high schools as the match engine sees them today, each with
/// its state's name, and a ten-game season for each (realism audit item
/// 7): the schools of a state in order of classification and then area,
/// each playing the five on either side of it, so a school meets its own
/// class and its neighbours as a real district schedule has it, home and
/// away alternating. Only schools that can dress a team (a world file).
/// AFM_HS_SCHED=world plays the world's own regular season instead.
pub fn world_hs(path: &str) -> CollegeTeams {
    let w = afm_engine::save::read_world(std::path::Path::new(path)).expect("read the world file");
    let (mut teams, mut state, mut key) = (Vec::new(), Vec::new(), Vec::new());
    for (h, s) in w.high_schools.iter().enumerate() {
        if let Some(t) = w.debug_hs_team(h) {
            teams.push(t);
            state.push(w.states[s.state].code.clone());
            key.push((s.state, s.classification, s.area, h));
        }
    }
    // AFM_HS_SCHED=world (lane HS5): the world's own regular season as its
    // states drew it (districts by classification and the open dates),
    // each game once, in place of the ten neighbours.
    let own: Vec<(usize, usize)> = if std::env::var("AFM_HS_SCHED").is_ok_and(|v| v == "world") {
        let at: HashMap<usize, usize> = key.iter().enumerate().map(|(k, x)| (x.3, k)).collect();
        key.iter()
            .flat_map(|x| w.hs_fixtures(x.3).into_iter().filter(|f| f.home == x.3 && !f.playoff))
            .filter_map(|f| Some((*at.get(&f.home)?, *at.get(&f.away)?)))
            .collect()
    } else {
        Vec::new()
    };
    let mut order: Vec<usize> = (0..teams.len()).collect();
    order.sort_by_key(|&i| key[i]);
    let mut games = own;
    if !games.is_empty() {
        eprintln!("the world's own regular season: {} games", games.len());
        order.clear();
    }
    let mut start = 0;
    while start < order.len() {
        let st = key[order[start]].0;
        let end = start + order[start..].iter().take_while(|&&i| key[i].0 == st).count();
        let n = end - start;
        for i in 0..n {
            for d in 1..=5usize.min(n.saturating_sub(1) / 2) {
                let (a, b) = (order[start + i], order[start + (i + d) % n]);
                games.push(if (i + d) % 2 == 0 { (a, b) } else { (b, a) });
            }
        }
        start = end;
    }
    // In a shuffled order, so the first games of a check are the nation's
    // and not the first states'.
    let mut r = Rng::new(0x5C40_0107u32);
    for i in (1..games.len()).rev() {
        let j = ((r.next() * (i + 1) as f64) as usize).min(i);
        games.swap(i, j);
    }
    own_league(&mut teams, Level::HS);
    (teams, state, games)
}

// ------------------------------------------------------------------ changes

/// A body number or a drill a test moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Height,
    Weight,
    Arm,
    /// The forty, by his Speed (his acceleration and weight kept).
    Forty,
    /// The ten-yard split, by his Acceleration alone (his first step).
    Split,
    /// The three-cone, by his Agility and Flexibility together (the drill
    /// reads both: feet and bend).
    Cone,
    /// The short shuttle, by his Agility.
    Shuttle,
    /// The bench press, by his Strength (at his weight and arms).
    Bench,
}

/// The bench press before the day's noise and rounding (`body::Drills`).
pub fn bench_of(strength: f64, weight: f64, arm: f64) -> f64 {
    8.05 + 0.137 * strength + 0.073 * (weight - 220.0) - 0.8 * (arm - 32.5)
}

impl Part {
    pub fn unit(self) -> (&'static str, f64) {
        match self {
            Part::Height | Part::Arm => ("inch", 1.0),
            Part::Weight => ("10 lb", 10.0),
            Part::Bench => ("5 reps", 5.0),
            _ => ("0.1 s", 0.1),
        }
    }

    pub fn show(self, v: f64) -> String {
        match self {
            Part::Height => afm_engine::body::height_text(v).replace('"', ""),
            Part::Arm => format!("{v:.2} in"),
            Part::Weight => format!("{v:.0} lb"),
            Part::Bench => format!("{v:.1} reps"),
            _ => format!("{v:.2} s"),
        }
    }

    /// His number today.
    pub fn of(self, gp: &GamePlayer, p: &Player) -> f64 {
        let mut q = p.clone();
        q.attributes = gp.attrs;
        match self {
            Part::Height => gp.height,
            Part::Weight => gp.weight,
            Part::Arm => gp.arm,
            Part::Forty => gp.forty(),
            Part::Split => afm_engine::links::ten_split(&gp.attrs, gp.weight),
            Part::Cone | Part::Shuttle => {
                let mut d = Drills::of(&q);
                d.weight = gp.weight;
                let e = d.expected();
                if self == Part::Cone { e.cone } else { e.shuttle }
            }
            Part::Bench => bench_of(gp.attrs.get(Attr::Strength), gp.weight, gp.arm),
        }
    }
}

/// One change to a player.
#[derive(Clone, Debug)]
pub enum Knob {
    /// Set a body number or drill.
    Set(Part, f64),
    /// Set a body number or drill given in the NFL's numbers, read at his own level:
    /// at the NFL this number; at any other level his level's typical man
    /// at his position and overall plus as many of that level's spreads as
    /// the number sits from the NFL's typical (`typ`) in the NFL's spread
    /// (`spread`). So a 285 lb edge (1.5 spreads over 264) is an FBS edge
    /// 1.5 spreads over the FBS edges like him, not a 285 lb boy. The
    /// level's men are the as-recruited pool (`tail_pool`).
    AtLevel(Part, f64, f64, f64),
    /// Add points to his own rating.
    Rating(Attr, f64),
    /// Set his rating to this number (the two-man comparison, `duo`).
    Rated(Attr, f64),
    /// Set a tendency.
    Tend(Tend, f64),
    /// Set a Dynamic Link's strength (0 none, 1 full) after his body is read.
    Link(Link, f64),
    /// Set a flaw or tool (individual practice): 0 without it, 1 full.
    Craft(afm_engine::craft::Craft, f64),
    /// Set his hidden consistency (1-20).
    Consistency(f64),
    /// Swap him for a player the generator draws at his position, with this
    /// body number inside the range, at his overall.
    Recruit(Part, f64, f64),
    /// Swap him for a player the generator draws at his position, level and
    /// overall from the low (`false`) or high (`true`) sixth of this body
    /// number among such men: the as-recruited groups, read against his own
    /// level rather than the NFL's pounds and inches. Panics when the pool
    /// can't be filled, so a group never keeps the league's own man.
    RecruitTail(Part, bool),
    /// List him at this job on his team's board (the depth order names the
    /// jobs, linebacker L1); the best such man at his own spot takes it.
    Board(Spot),
    /// He has played this job before, so it is not new to him.
    Knows(Spot),
}

/// Who a change reaches: positions, and optionally only one spot (the
/// fullback, the center) or only each team's first man (one star).
#[derive(Clone, Debug)]
pub struct Who {
    pub pos: Vec<Position>,
    pub spot: Option<Spot>,
    /// Only the first man his team's staff lists at the position (the
    /// star rusher's pull, `edge_star`): one man a team.
    pub first: bool,
}

impl Who {
    pub fn at(pos: &[Position]) -> Who {
        Who { pos: pos.to_vec(), spot: None, first: false }
    }

    pub fn has(&self, gp: &GamePlayer) -> bool {
        self.pos.contains(&gp.position) && self.spot.is_none_or(|s| gp.spot == s)
    }

    /// The men it reaches on a team, as indices into its players: with
    /// `first`, only the first of them the staff's depth chart lists.
    pub fn on(&self, t: &GameTeam) -> Vec<usize> {
        let all: Vec<usize> = (0..t.players.len()).filter(|&k| self.has(&t.players[k])).collect();
        if !self.first {
            return all;
        }
        let d = afm_engine::game::roster::depth_chart(t, 99.0);
        self.pos.iter().flat_map(|&p| d.list(p).iter().copied()).find(|k| all.contains(k)).into_iter().collect()
    }
}

/// One arm: changes for groups of players, on every team or only on
/// team 0 (the "my team" view, which plays every game).
#[derive(Clone, Debug)]
pub struct Arm {
    pub label: String,
    pub groups: Vec<(Who, Vec<Knob>)>,
    pub mine: bool,
}

/// Rating that holds a forty for his acceleration and weight.
fn speed_for(forty: f64, at: &Attributes, weight: f64) -> f64 {
    ((5.56 + forty_weight(weight) - forty) / 0.0124 - 0.25 * at.get(Attr::Acceleration)) / 0.75
}

/// A rating (between 1 and 99) that brings `f` to the target, by halving.
fn solve(at: &mut Attributes, a: Attr, target: f64, f: &dyn Fn(&Attributes) -> f64) {
    let (mut lo, mut hi) = (MIN_RATING, MAX_RATING);
    let rising = {
        let mut x = *at;
        x.set(a, hi);
        let up = f(&x);
        x.set(a, lo);
        up > f(&x)
    };
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        at.set(a, mid);
        let v = f(at);
        if (v < target) == rising {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at.set(a, 0.5 * (lo + hi));
}

/// Ratings moved together by one shift (each kept between 1 and 99) that
/// brings `f` to the target, by halving.
fn solve_shift(at: &mut Attributes, attrs: &[Attr], target: f64, f: &dyn Fn(&Attributes) -> f64) {
    let base = *at;
    let put = |x: &mut Attributes, d: f64| {
        for &a in attrs {
            x.set(a, clamp(base.get(a) + d, MIN_RATING, MAX_RATING));
        }
    };
    let (mut lo, mut hi) = (-(MAX_RATING - MIN_RATING), MAX_RATING - MIN_RATING);
    let rising = {
        let mut x = base;
        put(&mut x, hi);
        let up = f(&x);
        put(&mut x, lo);
        up > f(&x)
    };
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        put(at, mid);
        if (f(at) < target) == rising {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    put(at, 0.5 * (lo + hi));
}

/// A drawn player at a position with a body number in range, at an overall:
/// the generator's athlete-first path (`athlete.rs`), the way the world
/// makes its players, keeping only men whose natural position is his, so
/// each comes with whatever his body brings.
fn recruit(gp: &GamePlayer, part: Part, lo: f64, hi: f64, level: Level) -> Option<Player> {
    let seed = ((lo.max(-1e6) * 64.0) as i64 as u32).wrapping_mul(2_654_435_761);
    let mut best: Option<(f64, Player)> = None;
    draw_men(gp, part, level, seed, &mut |v, miss, p| {
        if !(lo..=hi).contains(&v) {
            return false;
        }
        if best.as_ref().is_none_or(|b| miss < b.0) {
            best = Some((miss, p.clone()));
        }
        miss <= 1.0
    });
    best.map(|(_, p)| finish(p, gp, level))
}

/// Men in an as-recruited pool: the tail is its sixth, about one spread out
/// as the old fixed ranges were (`recruit_ranges`).
const TAIL_POOL: usize = 42;
const TAIL_MEN: usize = TAIL_POOL / 6;
/// How far from his overall a man in the pool may sit.
const TAIL_MISS: f64 = 1.5;

/// A drawn player at his position, level and overall from the low or high
/// sixth of a body number among the generator's men there: 42 men within
/// 1.5 points of his overall, ranked by the number, and the closest to his
/// overall of the seven at that end. Until 2026-12-20 the groups were fixed
/// NFL ranges (an edge over 278 lb), which college and high school men
/// rarely reach, so 91% of FBS heavy edges and every high school group
/// silently kept the league's own man.
fn recruit_tail(gp: &GamePlayer, part: Part, high: bool, level: Level) -> Player {
    let mut pool = tail_pool(gp, part, high, level);
    pool.sort_by(|a, b| a.0.same_cmp(&b.0));
    if lens(level) == Lens::Drafted {
        // Each league man takes one of the tail's men by his own id, so a
        // group is many drafted men rather than a few, then his skills are
        // moved together to the league man's overall.
        let n = pool.len() / 6;
        let tail = if high { &pool[pool.len() - n..] } else { &pool[..n] };
        let mut p = tail[(gp.id as usize).wrapping_mul(2_654_435_761) % n].2.clone();
        to_overall(&mut p, overall_for(gp.position, &gp.attrs));
        return finish(p, gp, level);
    }
    let tail = if high { &pool[TAIL_POOL - TAIL_MEN..] } else { &pool[..TAIL_MEN] };
    let (_, _, p) = tail.iter().min_by(|a, b| a.1.same_cmp(&b.1)).expect("a tail");
    finish(p.clone(), gp, level)
}

/// The drafted lens's pool at most, and never more than half the drafted
/// men at the position; its tails are a sixth each. Larger than the boys'
/// 42: a group's men are drawn once, so with seven a group's skills at one
/// overall swung by 5 points or more from who the seven were, and with 20
/// a safety's run tackles a snap still changed sign between two drafts.
const DRAFT_POOL: usize = 240;

/// The pool's size for a position: up to `DRAFT_POOL`, half its drafted
/// men at most, a multiple of six.
fn draft_pool_size(pos: Position) -> usize {
    (DRAFT_POOL.min(drafted(pos).len() / 2) / 6) * 6
}

/// Where the as-recruited groups' men come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lens {
    /// Drafted men as they were on draft day (the career sim's classes):
    /// the lens the real combine and the real charting slopes are read at
    /// (`data/real-world/forty_weight.json`, `bench_weight.json`,
    /// `ab_real.json`'s "held"). The NFL's default.
    Drafted,
    /// The generator's boys at 14, read at their ceilings: what the draw
    /// gives before the years to the level move it. College and high
    /// school, and the NFL with `AFM_AB_LENS=boys`. Never size a body lean
    /// on it (`docs/reference/how-it-works/ab-tests.md`, "The lens").
    Boys,
}

/// The as-recruited lens at a level.
pub fn lens(level: Level) -> Lens {
    if level != Level::NFL || std::env::var("AFM_AB_LENS").is_ok_and(|v| v == "boys") {
        Lens::Boys
    } else {
        Lens::Drafted
    }
}

/// Classes of 250,000 the drafted lens grows (`AFM_AB_CLASSES`): 32 give
/// about 8,200 drafted men, 610 linebackers and 310 tight ends, in about 12
/// minutes on 4 cores. `AFM_AB_DRAFTED=<file>` keeps them: read when the
/// file is there and was grown with the same classes and draft, written
/// when it isn't (a file from another build of the generator is the old
/// draw: delete it after any change to the player draw).
/// `AFM_AB_DRAFT_SEED` grows other classes: a group is a few dozen men
/// drawn once, so a row's move between two drafts is the lens's own noise,
/// which the games' bands don't hold.
const DRAFT_CLASSES: u32 = 32;
const DRAFT_CLASS_SIZE: usize = 250_000;

/// The drafted men of the lens's classes as they were on draft day, by
/// position (`career::simulate_cohort`, as `bench_check` grows them).
fn drafted(pos: Position) -> &'static [Player] {
    static MEN: std::sync::OnceLock<HashMap<Position, Vec<Player>>> = std::sync::OnceLock::new();
    let men = MEN.get_or_init(|| {
        let classes: u32 = std::env::var("AFM_AB_CLASSES").ok().and_then(|s| s.parse().ok()).unwrap_or(DRAFT_CLASSES);
        let draft_seed: u32 = std::env::var("AFM_AB_DRAFT_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        let file = std::env::var("AFM_AB_DRAFTED").ok();
        let t0 = std::time::Instant::now();
        let kept: Option<Vec<Player>> = file.as_ref().and_then(|f| {
            let bytes = std::fs::read(f).ok()?;
            let (c, d, men): (u32, u32, Vec<Player>) = rmp_serde::from_slice(&bytes).ok()?;
            (c == classes && d == draft_seed).then_some(men)
        });
        let read = kept.is_some();
        let all = kept.unwrap_or_else(|| {
            (0..classes)
                .flat_map(|c| {
                    let class = afm_engine::career::simulate_cohort(afm_engine::career::CohortOptions::new(
                        DRAFT_CLASS_SIZE,
                        format!("ab-drafted-{draft_seed}-{c}").as_str(),
                    ));
                    class
                        .records
                        .into_iter()
                        .filter(|r| r.draft_pick.is_some())
                        .map(|r| r.at_draft.map_or(r.player, |b| *b))
                        .collect::<Vec<_>>()
                })
                .collect()
        });
        if let (Some(f), false) = (&file, read) {
            let bytes = rmp_serde::to_vec(&(classes, draft_seed, &all)).expect("pack the drafted men");
            std::fs::write(f, bytes).expect("write AFM_AB_DRAFTED");
        }
        eprintln!(
            "ab_check: drafted lens, {classes} classes of {DRAFT_CLASS_SIZE}, draft {draft_seed}: {} drafted men, {} [{:.0} s]",
            all.len(),
            if read { "read from AFM_AB_DRAFTED" } else { "grown" },
            t0.elapsed().as_secs_f64()
        );
        let mut by: HashMap<Position, Vec<Player>> = HashMap::new();
        for p in all {
            by.entry(p.position).or_default().push(p);
        }
        by
    });
    men.get(&pos).map_or(&[], Vec::as_slice)
}

/// The drafted lens's pool: the drafted men at his position nearest his
/// overall (`draft_pool_size`, up to 240), each with his body number on draft day and his miss on the
/// overall. Near the top of the league, where few men are drafted at his
/// overall, the nearest are the best drafted men there: still men of one
/// draft slot, and `to_overall` closes the rest.
fn drafted_pool(gp: &GamePlayer, part: Part) -> Vec<(f64, f64, Player)> {
    let target = overall_for(gp.position, &gp.attrs);
    let mut near: Vec<(f64, &Player)> =
        drafted(gp.position).iter().map(|p| ((overall_for(gp.position, &p.attributes) - target).abs(), p)).collect();
    near.sort_by(|a, b| a.0.same_cmp(&b.0));
    near.into_iter()
        .take(draft_pool_size(gp.position))
        .map(|(miss, p)| (body_number(p, p.id, part), miss, p.clone()))
        .collect()
}

/// His skills moved together (speed and burst kept, as the generator holds
/// a body lean, `athlete::hold_overall`) to an overall at his position.
fn to_overall(p: &mut Player, target: f64) {
    let pos = p.position;
    let skills: Vec<Attr> = Attr::ALL
        .into_iter()
        .filter(|&a| afm_engine::positions::weight(pos, a) > 0.0 && !matches!(a, Attr::Speed | Attr::Acceleration))
        .collect();
    solve_shift(&mut p.attributes, &skills, target, &|x| overall_for(pos, x));
}

/// The as-recruited pool: 42 of the generator's natural men at his
/// position and level within 1.5 points of his overall, each with his body
/// number and his miss on the overall. One pool for both groups and for
/// `Knob::AtLevel`, so the pure arms and the drawn groups read against the
/// same men. Panics when it can't be filled.
fn tail_pool(gp: &GamePlayer, part: Part, high: bool, level: Level) -> Vec<(f64, f64, Player)> {
    let target = overall_for(gp.position, &gp.attrs);
    if lens(level) == Lens::Drafted {
        let pool = drafted_pool(gp, part);
        assert!(
            pool.len() >= TAIL_POOL,
            "ab_check: the drafted lens's pool has {} {:?}s, under {TAIL_POOL}: raise AFM_AB_CLASSES",
            pool.len(),
            gp.position
        );
        return pool;
    }
    let mut pool: Vec<(f64, f64, Player)> = Vec::new();
    let seed = 0x0000_7A11;
    draw_men(gp, part, level, seed, &mut |v, miss, p| {
        if miss <= TAIL_MISS {
            pool.push((v, miss, p.clone()));
        }
        pool.len() >= TAIL_POOL
    });
    assert!(
        pool.len() >= TAIL_POOL,
        "ab_check: the as-recruited {} group for a {:?} at {level:?} (overall {target:.1}) can't be filled: \
         {} of {TAIL_POOL} natural {:?}s within {TAIL_MISS} points of his overall in {DRAW_TRIES} draws",
        if high { "high" } else { "low" },
        gp.position,
        pool.len(),
        gp.position,
    );
    pool
}

/// His level's typical man for a body number and its spread (the mean and
/// standard deviation over his as-recruited pool), kept for each man so an
/// arm's three values and a grid's nine cells draw his pool once.
fn level_body(gp: &GamePlayer, part: Part, level: Level) -> (f64, f64) {
    type Key = (u32, Level, u8, u64);
    static SEEN: std::sync::OnceLock<std::sync::Mutex<HashMap<Key, (f64, f64)>>> = std::sync::OnceLock::new();
    let key = (gp.id, level, part as u8, overall_for(gp.position, &gp.attrs).same_bits());
    let seen = SEEN.get_or_init(Default::default);
    if let Some(&m) = seen.lock().expect("level body").get(&key) {
        return m;
    }
    let pool = tail_pool(gp, part, false, level);
    let n = pool.len() as f64;
    let mean = pool.iter().map(|x| x.0).sum::<f64>() / n;
    let sd = (pool.iter().map(|x| (x.0 - mean).same_powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    seen.lock().expect("level body").insert(key, (mean, sd));
    (mean, sd)
}

/// A number in the NFL's terms read at his level (`Knob::AtLevel`).
fn at_level(gp: &GamePlayer, part: Part, v: f64, typ: f64, spread: f64, level: Level) -> f64 {
    if level == Level::NFL {
        return v;
    }
    let (mean, sd) = level_body(gp, part, level);
    mean + (v - typ) / spread * sd
}

const DRAW_TRIES: u32 = 40_000;

/// The generator's men at his position and level, aimed at his overall,
/// each handed to `take` with his body number and his miss on the overall
/// until it says stop.
fn draw_men(gp: &GamePlayer, part: Part, level: Level, seed: u32, take: &mut dyn FnMut(f64, f64, &Player) -> bool) {
    let target = overall_for(gp.position, &gp.attrs);
    let share = match level {
        Level::HS => 0.86,
        Level::NFL => 1.0,
        _ => 0.95,
    };
    let mut rng = Rng::new(gp.id ^ 0xAB0C_0000 ^ seed);
    let mut aim = target;
    for k in 0..DRAW_TRIES {
        // His own id draws his body, so each try is a new man; the game
        // knows him by the old one's id.
        let cand = (gp.id.wrapping_mul(7919) ^ k.wrapping_mul(2_654_435_761) ^ 0x5EED_0000) & 0x7FFF_FFFF;
        let mut p = generate_prospect(
            &mut rng,
            ProspectOptions {
                id: Some(cand),
                position: None,
                age: Some(14),
                talent_z: Some(afm_engine::game::synthetic::z_for(aim)),
            },
        );
        if p.position != gp.position {
            continue;
        }
        p.age = gp.age;
        for a in Attr::ALL {
            p.attributes.set(a, clamp(afm_engine::debug::ceilings(&p).get(a) * share, MIN_RATING, MAX_RATING));
        }
        // His position's weight program, as the world places a class
        // (`athlete::place_class`; bug 360). Without it a drawn edge played
        // at his frame weight (sd 30 lb), and the as-recruited arm rows read
        // the heavy men's weight as arm: +2.0 to +2.2 pts of sacks a
        // pressure an inch (seeds 86 and 82), real +0.66.
        let mut q = p.clone();
        q.position_history.clear();
        afm_engine::athlete::set_position(&mut q, gp.position);
        p.body.weight = q.body.weight;
        let ov = overall_for(gp.position, &p.attributes);
        aim = clamp(aim + 0.5 * (target - ov), 20.0, 99.0);
        // Measured as he will play: the game knows him by the old man's id,
        // and his fill offset is drawn from it (`body::fill_offset`). Read on
        // his own id, a college man could play pounds outside his band (an
        // FBS defensive tackle drawn at 270-274 lb played at 292). A grown
        // man's offset has faded, so the NFL's draws are the same either way.
        let v = body_number(&p, gp.id, part);
        if take(v, (ov - target).abs(), &p) {
            return;
        }
    }
}

/// A man's body number or drill as he will play under the id `id`.
fn body_number(p: &Player, id: u32, part: Part) -> f64 {
    let mut seen = p.clone();
    seen.id = id;
    let b = body_now(&seen);
    match part {
        Part::Height => b.height,
        Part::Weight => b.weight,
        Part::Arm => b.arm,
        Part::Forty => afm_engine::links::forty(&p.attributes, b.weight),
        Part::Split => afm_engine::links::ten_split(&p.attributes, b.weight),
        Part::Cone => Drills::of(&seen).expected().cone,
        Part::Shuttle => Drills::of(&seen).expected().shuttle,
        Part::Bench => bench_of(p.attributes.get(Attr::Strength), b.weight, b.arm),
    }
}

/// A drawn man made ready to play in the old man's place: his level's
/// tendencies, the old man's spot and id.
fn finish(mut p: Player, gp: &GamePlayer, level: Level) -> Player {
    p.tend = afm_engine::tendencies::Tendencies::at_level(
        p.id,
        level,
        &afm_engine::debug::ceilings(&p).clone(),
        p.body.weight,
        p.body.height,
        &p.personality,
    );
    afm_engine::spots::set_spot(&mut p, gp.spot);
    p.id = gp.id;
    p
}

/// One player changed by knobs, as an arm changes him (the freak check).
pub fn change_one(gp: &mut GamePlayer, person: &Player, knobs: &[Knob], level: Level) {
    change(gp, person, knobs, level);
}

fn change(gp: &mut GamePlayer, person: &Player, knobs: &[Knob], level: Level) {
    let mut b: Body = body_now(person);
    b.height = gp.height;
    b.weight = gp.weight;
    b.arm = gp.arm;
    let mut at = gp.attrs;
    let mut again = false;
    let mut q = person.clone();
    for k in knobs {
        let k = &match *k {
            Knob::AtLevel(part, v, typ, spread) => Knob::Set(part, at_level(gp, part, v, typ, spread, level)),
            ref k => k.clone(),
        };
        match *k {
            Knob::AtLevel(..) => unreachable!("read as a Set above"),
            Knob::Set(part, v) => {
                again = true;
                match part {
                    Part::Height => b.height = v,
                    Part::Weight => b.weight = v,
                    Part::Arm => {
                        b.wingspan += 2.0 * (v - b.arm);
                        b.arm = v;
                    }
                    Part::Forty => at.set(Attr::Speed, clamp(speed_for(v, &at, b.weight), MIN_RATING, MAX_RATING)),
                    Part::Split => {
                        let w = b.weight;
                        solve(&mut at, Attr::Acceleration, v, &|x| afm_engine::links::ten_split(x, w));
                    }
                    Part::Cone | Part::Shuttle => {
                        // At the weight this arm gave him, not his own
                        // (the combination grids move both).
                        let w = b.weight;
                        let f = |x: &Attributes| {
                            let mut p = q.clone();
                            p.attributes = *x;
                            let mut d = Drills::of(&p);
                            d.weight = w;
                            let e = d.expected();
                            if part == Part::Cone { e.cone } else { e.shuttle }
                        };
                        // The 3-cone reads his feet and his bend: both move
                        // together, point for point (E1); the shuttle is his
                        // feet alone.
                        if part == Part::Cone {
                            solve_shift(&mut at, &[Attr::Agility, Attr::Flexibility], v, &f);
                        } else {
                            solve(&mut at, Attr::Agility, v, &f);
                        }
                    }
                    Part::Bench => {
                        let (w, arm) = (b.weight, b.arm);
                        solve(&mut at, Attr::Strength, v, &|x| bench_of(x.get(Attr::Strength), w, arm));
                    }
                }
            }
            Knob::Rating(a, d) => {
                again = true;
                at.set(a, clamp(at.get(a) + d, MIN_RATING, MAX_RATING));
            }
            Knob::Rated(a, v) => {
                again = true;
                at.set(a, clamp(v, MIN_RATING, MAX_RATING));
            }
            Knob::Tend(t, v) => gp.tend.set(t, v),
            Knob::Consistency(v) => gp.traits.consistency = v,
            Knob::Link(..) | Knob::Craft(..) | Knob::Board(_) => {}
            Knob::Knows(s) => gp.spots_played |= s.bit(),
            Knob::Recruit(..) | Knob::RecruitTail(..) => {
                let drawn = match *k {
                    Knob::Recruit(part, lo, hi) => recruit(gp, part, lo, hi, level),
                    Knob::RecruitTail(part, high) => Some(recruit_tail(gp, part, high, level)),
                    _ => None,
                };
                if let Some(p) = drawn {
                    let fresh = GamePlayer::from_player(&p, gp.knowledge, gp.experience);
                    gp.attrs = fresh.attrs;
                    gp.height = fresh.height;
                    gp.weight = fresh.weight;
                    gp.arm = fresh.arm;
                    gp.left_handed = fresh.left_handed;
                    gp.left_footed = fresh.left_footed;
                    gp.traits = fresh.traits;
                    gp.personality = fresh.personality;
                    gp.injury_proneness = fresh.injury_proneness;
                    gp.spot_r = fresh.spot_r;
                    gp.tend = fresh.tend;
                    gp.links = fresh.links;
                    b = body_now(&p);
                    at = gp.attrs;
                    q = p;
                }
            }
        }
        q.attributes = at;
    }
    if again {
        gp.attrs = at;
        gp.height = b.height;
        gp.weight = b.weight;
        gp.arm = b.arm;
        gp.spot_r = Spot::ALL.map(|s| spot_rating(s, &at, b.weight, b.height));
        gp.links = afm_engine::links::measure(gp.position, &b, &at, person.game.recovery);
    }
    for k in knobs {
        if let Knob::Link(l, v) = *k {
            gp.links.set(l, v);
        }
        if let Knob::Craft(c, v) = *k {
            gp.craft.set(c, v);
        }
    }
}

/// The teams for an arm.
pub fn teams_for(base: &[Squad], arm: &Arm, level: Level) -> Vec<GameTeam> {
    base.par_iter()
        .enumerate()
        .map(|(ti, sq)| {
            let mut t = sq.team.clone();
            if arm.mine && ti != 0 {
                return t;
            }
            let reach: Vec<Vec<usize>> = arm.groups.iter().map(|(who, _)| who.on(&t)).collect();
            let mut boarded = Vec::new();
            for (k, gp) in t.players.iter_mut().enumerate() {
                for (gi, (_, knobs)) in arm.groups.iter().enumerate() {
                    if reach[gi].contains(&k) {
                        change(gp, &sq.people[k], knobs, level);
                        boarded.extend(
                            knobs.iter().filter_map(|n| if let Knob::Board(s) = n { Some((k, *s)) } else { None }),
                        );
                    }
                }
            }
            set_board(&mut t, &boarded);
            t
        })
        .collect()
}

/// The board for men listed at a job (`Knob::Board`): each job in the
/// board's order goes to the best man listed there, else the best man
/// whose own spot it is, then the rest of the position by rating.
fn set_board(t: &mut GameTeam, boarded: &[(usize, Spot)]) {
    let Some(&(k0, _)) = boarded.first() else { return };
    let pos = t.players[k0].position;
    let own = |i: usize| t.players[i].spot_r[t.players[i].spot.index()];
    let mut used: Vec<usize> = Vec::new();
    let mut seen: Vec<Spot> = Vec::new();
    for &job in afm_engine::spots::board_jobs(pos) {
        let best = |pick: &dyn Fn(usize) -> bool, used: &[usize]| {
            (0..t.players.len())
                .filter(|&i| t.players[i].position == pos && !used.contains(&i) && pick(i))
                .max_by(|&a, &b| own(a).same_cmp(&own(b)))
        };
        // A job the board holds twice (the two guards) takes one listed
        // man: its second slot goes to the best man left whose own spot it
        // is, so a swap moves two starters and no backup.
        let listed = if seen.contains(&job) {
            best(&|i| t.players[i].spot == job, &used)
        } else {
            best(&|i| boarded.iter().any(|&(k, s)| k == i && s == job), &used)
        };
        seen.push(job);
        let i = listed
            .or_else(|| best(&|i| t.players[i].spot == job && !boarded.iter().any(|&(k, _)| k == i), &used))
            .or_else(|| best(&|i| !boarded.iter().any(|&(k, _)| k == i), &used));
        used.extend(i);
    }
    let mut rest: Vec<usize> =
        (0..t.players.len()).filter(|&i| t.players[i].position == pos && !used.contains(&i)).collect();
    rest.sort_by(|&a, &b| own(b).same_cmp(&own(a)));
    used.extend(rest);
    let ids: Vec<u32> = used.iter().map(|&i| t.players[i].id).collect();
    t.order.retain(|(p, _)| *p != pos);
    t.order.push((pos, ids));
}

/// The ids a test watches: its changed group on every team (or team 0).
pub fn focus_of(base: &[Squad], who: &Who, mine: bool) -> HashSet<u32> {
    base.iter()
        .enumerate()
        .filter(|(ti, _)| !mine || *ti == 0)
        .flat_map(|(_, sq)| who.on(&sq.team).into_iter().map(|k| sq.team.players[k].id))
        .collect()
}

// ------------------------------------------------------------------ games

/// The league view's pairings (as `tendency_check`): every team meets
/// every other (`crate::schedule`).
fn pair(g: usize, n: usize) -> (usize, usize) {
    crate::schedule::league_pair(g, n)
}

/// The "my team" view: team 0 plays every game, home and away in turn.
fn pair_mine(g: usize, n: usize) -> (usize, usize) {
    let opp = 1 + (g / 2) % (n - 1);
    if g.is_multiple_of(2) { (0, opp) } else { (opp, 0) }
}

/// One game on its own seed, the same in every arm. `chart` keeps each
/// snap's line chart for the stats that read it (`CHART`): it only
/// watches, so the game plays the same, and the replay setup kept with it
/// is dropped.
fn one_game(
    teams: &[GameTeam],
    level: Level,
    g: usize,
    seed: u32,
    mine: bool,
    chart: bool,
) -> (GameResult, usize, usize) {
    let (h, a) = if mine { pair_mine(g, teams.len()) } else { pair(g, teams.len()) };
    let venue = Venue {
        cond: Conditions { crowd: 0.65, ..Conditions::default() },
        wear: [0.0, 0.012],
        keep: chart,
        ..Venue::default()
    };
    let mut r =
        quick_game_in(&teams[h], &teams[a], level, seed as u64 * 1_000_003 + g as u64, Default::default(), venue);
    r.replay = None;
    (r, h, a)
}

/// The stats that read the line chart (double teams, the protection's star,
/// chips), so their games keep it.
pub const CHART: [&str; 5] = ["dl_dbl", "dl_star", "dl_chip", "pt_dbl", "pt_dt_dbl"];

// ------------------------------------------------------------------ stats

/// What a stat counts in one play or game.
pub struct Cx<'a> {
    pub focus: &'a HashSet<u32>,
    pub pos: &'a HashMap<u32, Position>,
    /// My team's side in this game (0 home, 1 away), in the my team view.
    pub mine: Option<usize>,
    /// Each player's weight and forty in this arm (the linebacker job rows).
    pub body: &'a HashMap<u32, [f64; 2]>,
}

impl Cx<'_> {
    #[inline]
    fn f(&self, id: u32) -> bool {
        self.focus.contains(&id)
    }
    #[inline]
    fn fo(&self, id: Option<u32>) -> bool {
        id.is_some_and(|i| self.focus.contains(&i))
    }
    #[inline]
    fn is(&self, id: Option<u32>, p: Position) -> bool {
        id.and_then(|i| self.pos.get(&i)) == Some(&p)
    }
    /// Focus players on the field (both sides).
    fn on(&self, r: &PlayRecord) -> f64 {
        r.on_field.iter().flatten().filter(|i| self.focus.contains(i)).count() as f64
    }
    /// Teams whose numbers count in a game (two in the league view).
    fn teams(&self) -> f64 {
        if self.mine.is_some() { 1.0 } else { 2.0 }
    }
    /// The offense counts (its side is mine, or the league view).
    fn my_off(&self, r: &PlayRecord) -> bool {
        self.mine.is_none_or(|m| r.offense == m)
    }
    fn my_def(&self, r: &PlayRecord) -> bool {
        self.mine.is_none_or(|m| r.offense != m)
    }
}

pub type C = [f64; 5];
type PlayFn = fn(&PlayRecord, &Cx) -> C;
type GameFn = fn(&GameResult, &Cx) -> C;

#[derive(Clone, Copy, PartialEq)]
pub enum Unit {
    /// A share, shown as a percent.
    Pct,
    /// A mean in its own units.
    Num,
}

pub struct Stat {
    pub key: &'static str,
    pub label: &'static str,
    pub unit: Unit,
    pub play: Option<PlayFn>,
    pub game: Option<GameFn>,
    pub value: fn(&C) -> f64,
}

fn ratio(c: &C) -> f64 {
    if c[1] > 0.0 { c[0] / c[1] } else { f64::NAN }
}

fn sd(c: &C) -> f64 {
    if c[0] < 2.0 {
        return f64::NAN;
    }
    let m = c[1] / c[0];
    (c[2] / c[0] - m * m).max(0.0).sqrt()
}

/// A least-squares slope from [n, sum x, sum y, sum xy, sum x squared];
/// none when x hardly varies: a pure arm gives every man the same body, and
/// the small spread left in a pure arm (an sd under 0.3 of x's unit)
/// gave a slope of noise (-4.6 and -5.8 for linebackers' run tackles).
fn slope(c: &C) -> f64 {
    let v = c[4] - c[1] * c[1] / c[0];
    if c[0] < 2.0 || v <= 0.09 * c[0] { f64::NAN } else { (c[3] - c[1] * c[2] / c[0]) / v }
}

/// A spread with the sample noise taken out: slot 3 holds each game's noise
/// variance (minor bug 287: real game logs are measured the same way).
fn true_sd(c: &C) -> f64 {
    if c[0] < 2.0 {
        return f64::NAN;
    }
    let m = c[1] / c[0];
    (c[2] / c[0] - m * m - c[3] / c[0]).max(0.0).sqrt()
}

/// The NFL passer rating from attempts, completions, yards, touchdowns and
/// interceptions.
fn rating(c: &C) -> f64 {
    let att = c[0];
    if att <= 0.0 {
        return f64::NAN;
    }
    let g = |x: f64| clamp(x, 0.0, 2.375);
    let a = g((c[1] / att - 0.3) * 5.0);
    let b = g((c[2] / att - 3.0) * 0.25);
    let t = g(c[3] / att * 20.0);
    let i = g(2.375 - c[4] / att * 25.0);
    (a + b + t + i) / 6.0 * 100.0
}

#[inline]
fn bf(x: bool) -> f64 {
    x as u8 as f64
}
#[inline]
fn rc(n: f64, d: f64) -> C {
    [n, d, 0.0, 0.0, 0.0]
}
const Z: C = [0.0; 5];

fn live(r: &PlayRecord) -> bool {
    !r.nullified
}
fn dropback(r: &PlayRecord) -> bool {
    live(r) && matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
}
fn attempt(r: &PlayRecord) -> bool {
    live(r) && r.kind == PlayType::Pass
}
fn thrown(r: &PlayRecord) -> bool {
    attempt(r) && !r.throw_away && r.target.is_some()
}
fn run(r: &PlayRecord) -> bool {
    live(r) && r.kind == PlayType::Run
}
fn scrimmage(r: &PlayRecord) -> bool {
    live(r) && matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble)
}
fn qb_of(r: &PlayRecord) -> Option<u32> {
    r.passer.or(r.carrier)
}
fn middle(r: &PlayRecord) -> bool {
    r.throw_y.is_some_and(|(s, a)| (a - s).abs() < 6.0)
}
/// The 4th quarter or overtime with the score within 8.
fn late_close(r: &PlayRecord) -> bool {
    r.quarter >= 4 && (r.score[r.offense] - r.score[1 - r.offense]).abs() <= 8
}
/// Focus players' sacks on a play: a shared sack is half to each of the
/// two, as PFR and the stat line keep it.
fn sacks_by(r: &PlayRecord, c: &Cx) -> f64 {
    let share = if r.sackers.len() > 1 { 0.5 } else { 1.0 };
    share * r.sackers.iter().filter(|i| c.f(**i)).count() as f64
}
/// Focus pass rushers' (or his man's) pressure on a play: in pressures,
/// sackers or hits.
fn pressured_by(r: &PlayRecord, id: u32) -> bool {
    r.pressures.contains(&id) || r.sackers.contains(&id) || r.hits.contains(&id)
}
fn win_move(r: &PlayRecord, id: u32) -> Option<Move> {
    r.rush_wins.iter().find(|w| w.0 == id).map(|w| w.1)
}
/// The men who rushed the passer on a dropback (the defense's men whose
/// bit is set in `rushed`).
fn rushers(r: &PlayRecord) -> impl Iterator<Item = u32> + '_ {
    r.on_field[1].iter().enumerate().filter(move |(k, _)| r.rushed >> k & 1 != 0).map(|(_, id)| *id)
}
/// Two blockers on him for 0.4 s or more in one of his pass blocks on this
/// snap's line chart: a double team as ESPN counts one.
fn doubled(r: &PlayRecord, id: u32) -> bool {
    r.line.as_ref().is_some_and(|l| l.reps.iter().any(|x| x.defender == id && x.pass() && x.double_team()))
}
/// His line chart flags on this snap (`chart::Rusher`).
fn rush_flags(r: &PlayRecord, id: u32) -> u8 {
    r.line.as_ref().and_then(|l| l.rush.iter().find(|x| x.id == id)).map_or(0, |x| x.flags)
}
/// The focus men's rushes on a dropback, counted by `f`.
fn focus_rush(r: &PlayRecord, c: &Cx, f: impl Fn(u32) -> bool) -> C {
    if !dropback(r) || !c.my_def(r) {
        return Z;
    }
    let mut o = Z;
    for id in rushers(r).filter(|i| c.f(*i)) {
        o[0] += bf(f(id));
        o[1] += 1.0;
    }
    o
}
/// The focus men's line mates on a dropback a focus man rushed on: the
/// other edges and inside linemen who rushed (`at` picks which), counted by
/// `f` (the star rusher's pull on his partners).
fn mates(r: &PlayRecord, c: &Cx, at: &[Position], f: impl Fn(u32) -> f64) -> C {
    if !dropback(r) || !c.my_def(r) || !rushers(r).any(|i| c.f(i)) {
        return Z;
    }
    let mut o = Z;
    for id in rushers(r).filter(|i| !c.f(*i) && c.pos.get(i).is_some_and(|p| at.contains(p))) {
        o[0] += f(id);
        o[1] += 1.0;
    }
    o
}
fn fouls(r: &PlayRecord, c: &Cx, k: &[FoulKind]) -> f64 {
    r.penalties.iter().filter(|p| p.4 && c.f(p.2) && k.contains(&p.0)).count() as f64
}
/// Every play a focus player was on the field for, penalties included.
fn snaps(r: &PlayRecord, c: &Cx) -> f64 {
    if matches!(r.kind, PlayType::Kneel | PlayType::Spike) { 0.0 } else { c.on(r) }
}

macro_rules! play {
    ($k:expr, $l:expr, $u:expr, $f:expr) => {
        Stat { key: $k, label: $l, unit: $u, play: Some($f), game: None, value: ratio }
    };
}
macro_rules! game {
    ($k:expr, $l:expr, $u:expr, $f:expr) => {
        Stat { key: $k, label: $l, unit: $u, play: None, game: Some($f), value: ratio }
    };
}

/// Every stat the tests read.
pub fn stats() -> Vec<Stat> {
    use PlayType as T;
    use Position as P;
    use Unit::*;
    let mut v = vec![
        // --- the quarterback (focus: the quarterbacks)
        play!("qb_scr", "scrambles a dropback", Pct, |r, c| if dropback(r) && c.fo(qb_of(r)) {
            rc(bf(r.kind == T::Scramble), 1.0)
        } else {
            Z
        }),
        play!(
            "qb_scr_yds",
            "yards a scramble",
            Num,
            |r, c| if dropback(r) && r.kind == T::Scramble && c.fo(qb_of(r)) { rc(r.yards, 1.0) } else { Z }
        ),
        game!("qb_runs", "designed QB runs a team game", Num, |g, c| {
            let n = g.stats.plays.iter().filter(|r| run(r) && c.fo(r.carrier) && c.is(r.carrier, P::QB)).count();
            rc(n as f64, c.teams())
        }),
        play!("qb_spy", "dropbacks against a spy", Pct, |r, c| if dropback(r) && c.fo(qb_of(r)) {
            rc(bf(r.defense_call.contains("QB spy")), 1.0)
        } else {
            Z
        }),
        play!("qb_sack", "sacks a dropback", Pct, |r, c| if dropback(r) && c.fo(qb_of(r)) {
            rc(bf(r.kind == T::Sack), 1.0)
        } else {
            Z
        }),
        play!("qb_sack_press", "sacks a pressured dropback", Pct, |r, c| if dropback(r)
            && c.fo(qb_of(r))
            && (r.pressured || r.kind == T::Sack)
        {
            rc(bf(r.kind == T::Sack), 1.0)
        } else {
            Z
        }),
        play!("qb_press", "pressured dropbacks", Pct, |r, c| if dropback(r) && c.fo(qb_of(r)) {
            rc(bf(r.pressured || r.kind == T::Sack), 1.0)
        } else {
            Z
        }),
        play!("qb_epa", "EPA a dropback", Num, |r, c| if dropback(r) && c.fo(qb_of(r)) { rc(r.epa, 1.0) } else { Z }),
        play!("qb_press_epa", "EPA a pressured dropback", Num, |r, c| if dropback(r)
            && c.fo(qb_of(r))
            && (r.pressured || r.kind == T::Sack)
        {
            rc(r.epa, 1.0)
        } else {
            Z
        }),
        play!("qb_clean_epa", "EPA a clean dropback", Num, |r, c| if dropback(r)
            && c.fo(qb_of(r))
            && !(r.pressured || r.kind == T::Sack)
        {
            rc(r.epa, 1.0)
        } else {
            Z
        }),
        play!("qb_cmp", "completion rate", Pct, |r, c| if attempt(r) && c.fo(r.passer) {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("qb_ypa", "yards an attempt", Num, |r, c| if attempt(r) && c.fo(r.passer) {
            rc(r.yards, 1.0)
        } else {
            Z
        }),
        play!("qb_int", "interceptions an attempt", Pct, |r, c| if attempt(r) && c.fo(r.passer) {
            rc(bf(r.interception), 1.0)
        } else {
            Z
        }),
        play!("qb_deep_int", "interceptions a deep throw (20+ air)", Pct, |r, c| if thrown(r)
            && c.fo(r.passer)
            && r.air_yards >= 20.0
        {
            rc(bf(r.interception), 1.0)
        } else {
            Z
        }),
        play!("qb_air", "intended air yards", Num, |r, c| if thrown(r) && c.fo(r.passer) {
            rc(r.air_yards, 1.0)
        } else {
            Z
        }),
        play!("qb_deep", "throws 20+ air yards", Pct, |r, c| if thrown(r) && c.fo(r.passer) {
            rc(bf(r.air_yards >= 20.0), 1.0)
        } else {
            Z
        }),
        play!("qb_cmp20", "completions of 20+ an attempt", Pct, |r, c| if attempt(r) && c.fo(r.passer) {
            rc(bf(r.complete && r.yards >= 20.0), 1.0)
        } else {
            Z
        }),
        play!("qb_short_cmp", "completion, under 10 air yards", Pct, |r, c| if thrown(r)
            && c.fo(r.passer)
            && r.air_yards < 10.0
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("qb_mid_cmp", "completion, 10-19 air yards", Pct, |r, c| if thrown(r)
            && c.fo(r.passer)
            && (10.0..20.0).contains(&r.air_yards)
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("qb_deep_cmp", "completion, 20+ air yards", Pct, |r, c| if thrown(r)
            && c.fo(r.passer)
            && r.air_yards >= 20.0
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("qb_ttt", "time to throw, s", Num, |r, c| if thrown(r) && c.fo(r.passer) {
            rc(r.time_to_throw, 1.0)
        } else {
            Z
        }),
        play!("qb_away", "throwaways a dropback", Pct, |r, c| if dropback(r) && c.fo(qb_of(r)) {
            rc(bf(r.kind == T::Pass && r.throw_away), 1.0)
        } else {
            Z
        }),
        play!("qb_check", "throws to a back", Pct, |r, c| if thrown(r) && c.fo(r.passer) {
            rc(bf(c.is(r.target, P::RB)), 1.0)
        } else {
            Z
        }),
        play!("qb_batted", "batted at the line an attempt", Pct, |r, c| if attempt(r) && c.fo(r.passer) {
            rc(bf(r.tend.hands_up.is_some()), 1.0)
        } else {
            Z
        }),
        play!("qb_mid_field", "completion, throws over the middle", Pct, |r, c| if thrown(r)
            && c.fo(r.passer)
            && middle(r)
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("qb_press_cmp", "completion under pressure", Pct, |r, c| if thrown(r) && c.fo(r.passer) && r.pressured {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("qb_clean_cmp", "completion from a clean pocket", Pct, |r, c| if thrown(r)
            && c.fo(r.passer)
            && !r.pressured
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!(
            "qb_press_int",
            "interceptions under pressure",
            Pct,
            |r, c| if attempt(r) && c.fo(r.passer) && r.pressured { rc(bf(r.interception), 1.0) } else { Z }
        ),
        play!("qb_late_cmp", "completion, 4th quarter close", Pct, |r, c| if thrown(r)
            && c.fo(r.passer)
            && late_close(r)
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("qb_move_cmp", "completion on the move", Pct, |r, c| if thrown(r) && c.fo(r.passer) && r.moving {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!(
            "qb_pa_ypa",
            "play-action yards an attempt",
            Num,
            |r, c| if attempt(r) && c.fo(r.passer) && r.play_action { rc(r.yards, 1.0) } else { Z }
        ),
        play!("qb_fum", "fumbles a dropback", Pct, |r, c| if dropback(r) && c.fo(qb_of(r)) {
            rc(bf(r.fumbled == qb_of(r)), 1.0)
        } else {
            Z
        }),
        play!("qb_inj", "QB injuries per 1,000 dropbacks", Num, |r, c| if dropback(r) && c.fo(qb_of(r)) {
            rc(1000.0 * bf(r.injuries.iter().any(|i| Some(i.id) == qb_of(r))), 1.0)
        } else {
            Z
        }),
        Stat {
            key: "qb_ypa_sd",
            label: "game-to-game spread of a QB's yards an attempt",
            unit: Num,
            play: None,
            game: Some(|g, c| {
                let mut m: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
                for r in g.stats.plays.iter().filter(|r| attempt(r) && c.fo(r.passer)) {
                    let e = m.entry(r.passer.unwrap()).or_default();
                    e.0 += 1.0;
                    e.1 += r.yards;
                }
                let mut out = Z;
                for (n, y) in m.values().filter(|v| v.0 >= 15.0) {
                    let x = y / n;
                    out[0] += 1.0;
                    out[1] += x;
                    out[2] += x * x;
                }
                out
            }),
            value: sd,
        },
        Stat {
            key: "qb_epa_form",
            label: "game-to-game form of a QB's EPA a dropback (noise taken out)",
            unit: Num,
            play: None,
            game: Some(|g, c| {
                let mut m: BTreeMap<u32, (f64, f64, f64)> = BTreeMap::new();
                for r in g.stats.plays.iter().filter(|r| dropback(r) && c.fo(qb_of(r))) {
                    let e = m.entry(qb_of(r).unwrap()).or_default();
                    e.0 += 1.0;
                    e.1 += r.epa;
                    e.2 += r.epa * r.epa;
                }
                let mut out = Z;
                for (n, y, yy) in m.values().filter(|v| v.0 >= 20.0) {
                    let x = y / n;
                    // The sample noise in this game's mean: the plays' spread over n.
                    let noise = (yy / n - x * x) * n / (n - 1.0) / n;
                    out[0] += 1.0;
                    out[1] += x;
                    out[2] += x * x;
                    out[3] += noise;
                }
                out
            }),
            value: true_sd,
        },
        Stat {
            key: "qb_cmp_form",
            label: "game-to-game form of a QB's completion rate (noise taken out)",
            unit: Pct,
            play: None,
            game: Some(|g, c| {
                let mut m: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
                for r in g.stats.plays.iter().filter(|r| attempt(r) && c.fo(r.passer)) {
                    let e = m.entry(r.passer.unwrap()).or_default();
                    e.0 += 1.0;
                    e.1 += bf(r.complete);
                }
                let mut out = Z;
                for (n, k) in m.values().filter(|v| v.0 >= 15.0) {
                    let x = k / n;
                    out[0] += 1.0;
                    out[1] += x;
                    out[2] += x * x;
                    out[3] += x * (1.0 - x) / (n - 1.0);
                }
                out
            }),
            value: true_sd,
        },
        // --- the run game (focus: the ball carriers)
        play!("rb_ypc", "yards a carry", Num, |r, c| if run(r) && c.fo(r.carrier) { rc(r.yards, 1.0) } else { Z }),
        play!("rb_ybc", "yards before contact a carry", Num, |r, c| if run(r) && c.fo(r.carrier) {
            rc(r.before_contact, 1.0)
        } else {
            Z
        }),
        play!("rb_yaco", "yards after contact a carry", Num, |r, c| if run(r) && c.fo(r.carrier) {
            rc((r.yards - r.before_contact).max(0.0), 1.0)
        } else {
            Z
        }),
        play!("rb_mtf", "missed tackles forced a carry", Num, |r, c| if run(r) && c.fo(r.carrier) {
            rc(r.missed_tackles.len() as f64, 1.0)
        } else {
            Z
        }),
        play!("rb_20", "runs of 20+", Pct, |r, c| if run(r) && c.fo(r.carrier) {
            rc(bf(r.yards >= 20.0), 1.0)
        } else {
            Z
        }),
        play!("rb_stuff", "stuffed (no gain or loss)", Pct, |r, c| if run(r) && c.fo(r.carrier) {
            rc(bf(r.yards <= 0.0), 1.0)
        } else {
            Z
        }),
        play!("rb_short", "3rd and 4th and 1 converted", Pct, |r, c| if run(r)
            && c.fo(r.carrier)
            && r.down >= 3
            && r.togo <= 1.5
        {
            rc(bf(r.first_down || r.touchdown), 1.0)
        } else {
            Z
        }),
        play!("rb_fum", "fumbles a touch", Pct, |r, c| {
            let who = if run(r) {
                r.carrier
            } else if attempt(r) && r.complete {
                r.target
            } else {
                None
            };
            if c.fo(who) { rc(bf(r.fumbled == who), 1.0) } else { Z }
        }),
        play!("rb_out", "carries outside the tackles", Pct, |r, c| match (run(r) && c.fo(r.carrier), r.tend.cross) {
            (true, Some((dy, _))) => rc(bf(dy.abs() > 4.0), 1.0),
            _ => Z,
        }),
        play!("rb_inj", "carrier injuries per 1,000 carries", Num, |r, c| if run(r) && c.fo(r.carrier) {
            rc(1000.0 * bf(r.injuries.iter().any(|i| Some(i.id) == r.carrier)), 1.0)
        } else {
            Z
        }),
        play!("rb_epa", "EPA a carry", Num, |r, c| if run(r) && c.fo(r.carrier) { rc(r.epa, 1.0) } else { Z }),
        play!("rb_pp_lost", "pass blocks lost (backs)", Pct, |r, c| blocked(r, c, true, |x| !x.held)),
        play!("blk_press", "his man pressures the QB, a pass block", Pct, |r, c| blocked(r, c, true, |x| x.pressure)),
        play!("fb_ypc", "yards a carry with him leading", Num, |r, c| if run(r)
            && c.my_off(r)
            && !c.fo(r.carrier)
            && r.on_field[0].iter().chain(&r.on_field[1]).any(|i| c.f(*i))
        {
            rc(r.yards, 1.0)
        } else {
            Z
        }),
        Stat {
            key: "rb_ypc_sd",
            label: "game-to-game spread of a back's yards a carry",
            unit: Num,
            play: None,
            game: Some(|g, c| {
                let mut m: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
                for r in g.stats.plays.iter().filter(|r| run(r) && c.fo(r.carrier) && c.is(r.carrier, P::RB)) {
                    let e = m.entry(r.carrier.unwrap()).or_default();
                    e.0 += 1.0;
                    e.1 += r.yards;
                }
                let mut out = Z;
                for (n, y) in m.values().filter(|v| v.0 >= 10.0) {
                    let x = y / n;
                    out[0] += 1.0;
                    out[1] += x;
                    out[2] += x * x;
                }
                out
            }),
            value: sd,
        },
        // --- receivers (focus: the targets)
        play!("rc_share", "share of targets", Pct, |r, c| if thrown(r) && c.my_off(r) {
            rc(bf(c.fo(r.target)), 1.0)
        } else {
            Z
        }),
        play!("rc_catch", "catch rate a target", Pct, |r, c| if thrown(r) && c.fo(r.target) {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("rc_ypt", "yards a target", Num, |r, c| if thrown(r) && c.fo(r.target) { rc(r.yards, 1.0) } else { Z }),
        play!("rc_sep", "separation at the catch point, yd", Num, |r, c| if thrown(r) && c.fo(r.target) {
            rc(r.separation, 1.0)
        } else {
            Z
        }),
        play!("rc_tight", "targets into a tight window (under 1 yd)", Pct, |r, c| if thrown(r) && c.fo(r.target) {
            rc(bf(r.separation < 1.0), 1.0)
        } else {
            Z
        }),
        play!("rc_cont", "contested catch rate (under 1 yd)", Pct, |r, c| if thrown(r)
            && c.fo(r.target)
            && r.separation < 1.0
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!(
            "rc_deep",
            "catch rate, 20+ air yards",
            Pct,
            |r, c| if thrown(r) && c.fo(r.target) && r.air_yards >= 20.0 { rc(bf(r.complete), 1.0) } else { Z }
        ),
        play!("rc_deep_share", "targets 20+ air yards", Pct, |r, c| if thrown(r) && c.fo(r.target) {
            rc(bf(r.air_yards >= 20.0), 1.0)
        } else {
            Z
        }),
        play!("rc_adot", "depth of target, air yards", Num, |r, c| if thrown(r) && c.fo(r.target) {
            rc(r.air_yards, 1.0)
        } else {
            Z
        }),
        play!("rc_rz", "TDs a red zone target", Pct, |r, c| if thrown(r) && c.fo(r.target) && r.yardline_100 <= 20.0 {
            rc(bf(r.touchdown), 1.0)
        } else {
            Z
        }),
        play!("rc_rz_share", "share of red zone targets", Pct, |r, c| if thrown(r)
            && c.my_off(r)
            && r.yardline_100 <= 20.0
        {
            rc(bf(c.fo(r.target)), 1.0)
        } else {
            Z
        }),
        play!("rc_yac", "yards after the catch", Num, |r, c| if thrown(r) && r.complete && c.fo(r.target) {
            rc(r.yac, 1.0)
        } else {
            Z
        }),
        play!("rc_mtf", "missed tackles forced a catch", Num, |r, c| if thrown(r) && r.complete && c.fo(r.target) {
            rc(r.missed_tackles.len() as f64, 1.0)
        } else {
            Z
        }),
        play!("rc_drop", "drops a target", Pct, |r, c| if thrown(r) && c.fo(r.target) {
            rc(bf(r.drop), 1.0)
        } else {
            Z
        }),
        play!("rc_int", "picks a target", Pct, |r, c| if thrown(r) && c.fo(r.target) {
            rc(bf(r.interception), 1.0)
        } else {
            Z
        }),
        play!("rc_pbu", "broken up a target", Pct, |r, c| if thrown(r) && c.fo(r.target) {
            rc(bf(r.pbu.is_some()), 1.0)
        } else {
            Z
        }),
        play!("rc_middle", "catch rate over the middle, a man within 2 yd", Pct, |r, c| if thrown(r)
            && c.fo(r.target)
            && middle(r)
            && r.separation < 2.0
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("blk_run_won", "run blocks won", Pct, |r, c| blocked(r, c, false, |x| x.win)),
        play!("blk_pass_lost", "pass blocks lost", Pct, |r, c| blocked(r, c, true, |x| !x.held)),
        // --- blockers (focus: the linemen)
        play!("blk_sack", "his man sacks the QB, a pass block", Pct, |r, c| blocked(r, c, true, |x| x.sack)),
        play!("blk_held", "pass block held, s", Num, |r, c| {
            let mut o = Z;
            for b in r.blocks.iter().filter(|b| b.2 && c.f(b.0)) {
                o[0] += b.4;
                o[1] += 1.0;
            }
            o
        }),
        play!("blk_lost_power", "lost to a power rush, a pass block", Pct, |r, c| {
            let mut o = Z;
            for b in r.blocks.iter().filter(|b| b.2 && c.f(b.0)) {
                o[0] += bf(!b.3 && win_move(r, b.1) == Some(Move::Power));
                o[1] += 1.0;
            }
            o
        }),
        play!("blk_lost_speed", "lost to a speed rush, a pass block", Pct, |r, c| {
            let mut o = Z;
            for b in r.blocks.iter().filter(|b| b.2 && c.f(b.0)) {
                o[0] += bf(!b.3 && win_move(r, b.1) == Some(Move::Speed));
                o[1] += 1.0;
            }
            o
        }),
        play!("ol_hold", "holding a snap (accepted)", Pct, |r, c| rc(
            fouls(r, c, &[FoulKind::OffensiveHolding]),
            snaps(r, c)
        )),
        play!("ol_fs", "false starts a snap", Pct, |r, c| rc(fouls(r, c, &[FoulKind::FalseStart]), snaps(r, c))),
        play!("ol_fs_road", "false starts a snap on the road", Pct, |r, c| if r.offense == 1 {
            rc(fouls(r, c, &[FoulKind::FalseStart]), snaps(r, c))
        } else {
            Z
        }),
        play!("ol_fs_home", "false starts a snap at home", Pct, |r, c| if r.offense == 0 {
            rc(fouls(r, c, &[FoulKind::FalseStart]), snaps(r, c))
        } else {
            Z
        }),
        play!("off_sack", "team sacks a dropback", Pct, |r, c| if dropback(r) && c.my_off(r) {
            rc(bf(r.kind == T::Sack), 1.0)
        } else {
            Z
        }),
        play!("off_press", "team pressured dropbacks", Pct, |r, c| if dropback(r) && c.my_off(r) {
            rc(bf(r.pressured || r.kind == T::Sack), 1.0)
        } else {
            Z
        }),
        play!("off_ypc", "team yards a carry", Num, |r, c| if run(r) && c.my_off(r) { rc(r.yards, 1.0) } else { Z }),
        play!("off_in_ypc", "team yards a carry inside the tackles", Num, |r, c| match (
            run(r) && c.my_off(r),
            r.tend.cross
        ) {
            (true, Some((dy, _))) if dy.abs() <= 4.0 => rc(r.yards, 1.0),
            _ => Z,
        }),
        play!("off_bust", "busts a snap", Pct, |r, c| if scrimmage(r) {
            rc(r.busts.iter().filter(|b| c.f(**b)).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("bad_snap", "bad snaps a snap", Pct, |r, c| if (scrimmage(r)
            || r.kind == T::Punt
            || r.kind == T::FieldGoal)
            && c.on(r) > 0.0
        {
            rc(bf(r.bad_snap), 1.0)
        } else {
            Z
        }),
        // --- pass rushers and run stoppers (focus: the defenders)
        play!("dl_contact", "first contact with a blocker, s", Num, |r, c| {
            let mut o = Z;
            for &(id, t) in r.contact.iter().filter(|x| c.f(x.0)) {
                let _ = id;
                o[0] += t as f64;
                o[1] += 1.0;
            }
            o
        }),
        play!("dl_shed", "pass blocks beaten (shed)", Pct, |r, c| taken_on(r, c, true)),
        play!("dl_win", "rush wins a rush snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            rc(r.rush_wins.iter().filter(|w| c.f(w.0)).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_win_t", "time of a rush win, s", Num, |r, c| {
            let mut o = Z;
            for w in r.rush_wins.iter().filter(|w| c.f(w.0)) {
                o[0] += w.2;
                o[1] += 1.0;
            }
            o
        }),
        play!("dl_speed_win", "speed-rush wins a rush snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            rc(r.rush_wins.iter().filter(|w| c.f(w.0) && w.1 == Move::Speed).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_power_win", "power-rush wins a rush snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            rc(r.rush_wins.iter().filter(|w| c.f(w.0) && w.1 == Move::Power).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_finesse_win", "finesse-rush wins a rush snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            rc(r.rush_wins.iter().filter(|w| c.f(w.0) && w.1 == Move::Finesse).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_press", "pressures a rush snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            let n = r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count();
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_hit", "QB hits a rush snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            rc(r.hits.iter().filter(|i| c.f(**i)).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_sack", "sacks a rush snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            rc(sacks_by(r, c), c.on(r))
        } else {
            Z
        }),
        // A star rusher's pull (the double-team tally lane): double teams
        // as ESPN counts them, the protection's star and chips, read off
        // the line chart (`CHART`), and his line mates' rushes.
        play!("dl_dbl", "doubled a rush (two blockers 0.4 s+)", Pct, |r, c| focus_rush(r, c, |id| doubled(r, id))),
        play!("dl_star", "the protection slid to him, a rush", Pct, |r, c| focus_rush(r, c, |id| rush_flags(r, id)
            & afm_engine::game::chart::Rusher::STAR
            != 0)),
        play!("dl_chip", "chipped a rush", Pct, |r, c| focus_rush(r, c, |id| rush_flags(r, id)
            & afm_engine::game::chart::Rusher::CHIPPED
            != 0)),
        play!("pt_dbl", "line mates doubled a rush", Pct, |r, c| mates(r, c, &[P::EDGE, P::DT], |id| bf(doubled(
            r, id
        )))),
        play!("pt_dt_dbl", "inside line mates doubled a rush", Pct, |r, c| mates(r, c, &[P::DT], |id| bf(doubled(
            r, id
        )))),
        play!("pt_edge_press", "the other edge's pressures a rush", Pct, |r, c| mates(r, c, &[P::EDGE], |id| bf(
            pressured_by(r, id)
        ))),
        play!("pt_dt_press", "inside line mates' pressures a rush", Pct, |r, c| mates(r, c, &[P::DT], |id| bf(
            pressured_by(r, id)
        ))),
        play!("pt_sack", "line mates' sacks a rush", Pct, |r, c| {
            let share = if r.sackers.len() > 1 { 0.5 } else { 1.0 };
            mates(r, c, &[P::EDGE, P::DT], |id| if r.sackers.contains(&id) { share } else { 0.0 })
        }),
        // Per defense snap, runs included, as the real numbers count them
        // (PFR pressures and sacks over all defense snaps).
        play!("dl_press_snap", "pressures a defense snap", Pct, |r, c| if scrimmage(r) && c.my_def(r) {
            let n = if dropback(r) {
                r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count()
            } else {
                0
            };
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_sack_snap", "sacks a defense snap", Pct, |r, c| if scrimmage(r) && c.my_def(r) {
            rc(sacks_by(r, c), c.on(r))
        } else {
            Z
        }),
        play!("dl_off", "offside a snap", Pct, |r, c| rc(fouls(r, c, &[FoulKind::Offside]), snaps(r, c))),
        play!("dl_bat", "batted passes a rush snap", Pct, |r, c| if attempt(r) && c.my_def(r) {
            rc(bf(r.tend.hands_up.is_some_and(|i| c.f(i))), c.on(r))
        } else {
            Z
        }),
        play!("dl_tfl", "tackles for loss a run snap", Pct, |r, c| if run(r) && c.my_def(r) {
            rc(if r.yards < 0.0 { r.tacklers.iter().filter(|i| c.f(**i)).count() as f64 } else { 0.0 }, c.on(r))
        } else {
            Z
        }),
        play!("dl_run_shed", "run blocks beaten (shed)", Pct, |r, c| taken_on(r, c, false)),
        // The edge research's rows (afm/ab-tests/research-edge.md): how a
        // pressure ends, pressure by how fast the ball comes out, run
        // support per run, flags.
        play!(
            "dl_hurry_snap",
            "hurries (no hit, no sack) a defense snap",
            Pct,
            |r, c| if scrimmage(r) && c.my_def(r) {
                let n =
                    r.pressures.iter().filter(|i| c.f(**i) && !r.sackers.contains(*i) && !r.hits.contains(*i)).count();
                rc(if dropback(r) { n as f64 } else { 0.0 }, c.on(r))
            } else {
                Z
            }
        ),
        play!("dl_sack_prs", "sacks a pressure", Pct, |r, c| if dropback(r) && c.my_def(r) {
            let p = r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count();
            rc(sacks_by(r, c), p as f64)
        } else {
            Z
        }),
        play!("dl_press_quick", "pressures a rush snap, ball out under 2.5 s", Pct, |r, c| if attempt(r)
            && c.my_def(r)
            && r.time_to_throw < 2.5
        {
            let n = r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count();
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_press_long", "pressures a rush snap, ball out at 2.5 s or later", Pct, |r, c| if attempt(r)
            && c.my_def(r)
            && r.time_to_throw >= 2.5
        {
            let n = r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count();
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        play!("dl_tkl_run", "run tackles a run snap", Pct, |r, c| if run(r) && c.my_def(r) {
            rc(r.tacklers.iter().filter(|i| c.f(**i)).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!(
            "dl_stop_run",
            "run stops (his tackle, the run fails) a run snap",
            Pct,
            |r, c| if run(r) && c.my_def(r) {
                let n = if r.epa <= 0.0 { r.tacklers.iter().filter(|i| c.f(**i)).count() } else { 0 };
                rc(n as f64, c.on(r))
            } else {
                Z
            }
        ),
        play!("dl_rtp", "roughing the passer a snap", Pct, |r, c| rc(
            fouls(r, c, &[FoulKind::RoughingPasser]),
            snaps(r, c)
        )),
        play!("def_press", "team pressure a dropback (defense)", Pct, |r, c| if dropback(r)
            && c.my_def(r)
            && c.on(r) > 0.0
        {
            rc(bf(r.pressured || r.kind == T::Sack), 1.0)
        } else {
            Z
        }),
        play!("def_ypc", "yards a carry allowed", Num, |r, c| if run(r) && c.my_def(r) && c.on(r) > 0.0 {
            rc(r.yards, 1.0)
        } else {
            Z
        }),
        // The defense with the focus men on the field, as play-by-play
        // counts it (the linebacker research's team rows).
        play!("def_out_ypc", "yards a carry allowed outside the tackles", Num, |r, c| match (
            run(r) && c.my_def(r) && c.on(r) > 0.0,
            r.tend.cross
        ) {
            (true, Some((dy, _))) if dy.abs() > 4.0 => rc(r.yards, 1.0),
            _ => Z,
        }),
        play!(
            "def_run_succ",
            "run success allowed (EPA above 0)",
            Pct,
            |r, c| if run(r) && c.my_def(r) && c.on(r) > 0.0 { rc(bf(r.epa > 0.0), 1.0) } else { Z }
        ),
        play!("def_box", "men in the box on runs", Num, |r, c| if run(r) && c.my_def(r) && c.on(r) > 0.0 {
            rc(r.box_count as f64, 1.0)
        } else {
            Z
        }),
        play!("def_cmp", "completion allowed an attempt", Pct, |r, c| if attempt(r) && c.my_def(r) && c.on(r) > 0.0 {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("def_epa_db", "EPA a dropback allowed", Num, |r, c| if dropback(r) && c.my_def(r) && c.on(r) > 0.0 {
            rc(r.epa, 1.0)
        } else {
            Z
        }),
        play!("def_yds_db", "yards a dropback allowed", Num, |r, c| if dropback(r) && c.my_def(r) && c.on(r) > 0.0 {
            rc(r.yards, 1.0)
        } else {
            Z
        }),
        play!("def_blitz", "blitz rate a dropback", Pct, |r, c| if dropback(r) && c.my_def(r) && c.on(r) > 0.0 {
            rc(bf(r.blitz), 1.0)
        } else {
            Z
        }),
        play!(
            "def_sack",
            "team sacks a dropback (defense)",
            Pct,
            |r, c| if dropback(r) && c.my_def(r) && c.on(r) > 0.0 { rc(bf(r.kind == T::Sack), 1.0) } else { Z }
        ),
        play!("def_scr_yds", "scramble yards allowed a dropback", Num, |r, c| if dropback(r)
            && c.my_def(r)
            && c.on(r) > 0.0
        {
            rc(if r.kind == T::Scramble { r.yards } else { 0.0 }, 1.0)
        } else {
            Z
        }),
        play!("def_pa_ypa", "play-action yards an attempt allowed", Num, |r, c| if attempt(r)
            && r.play_action
            && c.my_def(r)
            && c.on(r) > 0.0
        {
            rc(r.yards, 1.0)
        } else {
            Z
        }),
        play!("def_bust", "busts a snap (defense)", Pct, |r, c| if scrimmage(r) && c.my_def(r) {
            rc(r.busts.iter().filter(|b| c.f(**b)).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("def_20", "plays of 20+ allowed a snap", Pct, |r, c| if scrimmage(r) && c.my_def(r) && c.on(r) > 0.0 {
            rc(bf(r.yards >= 20.0), 1.0)
        } else {
            Z
        }),
        // --- tackling (focus: the tacklers)
        play!("tk_rate", "tackles a snap", Pct, |r, c| if scrimmage(r) && c.my_def(r) {
            rc(r.tacklers.iter().filter(|i| c.f(**i)).count() as f64, c.on(r))
        } else {
            Z
        }),
        play!("tk_miss", "missed tackle rate", Pct, |r, c| if scrimmage(r) {
            let m = r.missed_tackles.iter().filter(|x| c.f(x.0)).count() as f64;
            let t = r.tacklers.iter().filter(|i| c.f(**i)).count() as f64;
            rc(m, m + t)
        } else {
            Z
        }),
        play!("tk_yaco", "yards after contact when he makes the first hit", Num, |r, c| if scrimmage(r)
            && r.tacklers.first().is_some_and(|i| c.f(*i))
        {
            rc((r.yards - r.before_contact).max(0.0), 1.0)
        } else {
            Z
        }),
        play!("tk_ff", "forced fumbles a tackle", Pct, |r, c| if scrimmage(r) {
            let t = r.tacklers.iter().filter(|i| c.f(**i)).count() as f64;
            rc(bf(c.fo(r.forced_fumble)), t)
        } else {
            Z
        }),
        play!("tk_far", "his tackles 5+ yards downfield", Pct, |r, c| if scrimmage(r) {
            let t = r.tacklers.iter().filter(|i| c.f(**i)).count() as f64;
            rc(if r.yards >= 5.0 { t } else { 0.0 }, t)
        } else {
            Z
        }),
        // Run support as PFR and play-by-play count it: runs and scrambles,
        // per defense snap he played.
        play!("tk_run_snap", "run tackles a defense snap", Pct, |r, c| if scrimmage(r) && c.my_def(r) {
            let n =
                if matches!(r.kind, T::Run | T::Scramble) { r.tacklers.iter().filter(|i| c.f(**i)).count() } else { 0 };
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        play!(
            "tk_run_stop",
            "run tackles at 3 yards or less a defense snap",
            Pct,
            |r, c| if scrimmage(r) && c.my_def(r) {
                let n = if matches!(r.kind, T::Run | T::Scramble) && r.yards <= 3.0 {
                    r.tacklers.iter().filter(|i| c.f(**i)).count()
                } else {
                    0
                };
                rc(n as f64, c.on(r))
            } else {
                Z
            }
        ),
        play!("tk_run_long", "his run tackles after 10+ yards", Pct, |r, c| if scrimmage(r)
            && matches!(r.kind, T::Run | T::Scramble)
        {
            let t = r.tacklers.iter().filter(|i| c.f(**i)).count() as f64;
            rc(if r.yards >= 10.0 { t } else { 0.0 }, t)
        } else {
            Z
        }),
        play!("lb_blitz_press", "pressures a blitz snap", Pct, |r, c| if dropback(r) && r.blitz && c.my_def(r) {
            let n = r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count();
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        // --- coverage (focus: the nearest defender at the catch point)
        play!("cv_tgt", "targets a coverage snap", Pct, |r, c| if dropback(r) && c.my_def(r) {
            rc(bf(thrown(r) && c.fo(r.defender)), c.on(r))
        } else {
            Z
        }),
        play!("cv_tgt_snap", "targets a defense snap", Pct, |r, c| if scrimmage(r) && c.my_def(r) {
            rc(bf(thrown(r) && c.fo(r.defender)), c.on(r))
        } else {
            Z
        }),
        play!("cv_cmp", "catch rate allowed", Pct, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("cv_cont", "contested catch rate allowed (under 1 yd)", Pct, |r, c| if thrown(r)
            && c.fo(r.defender)
            && r.separation < 1.0
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("cv_tight", "targets on him into a tight window", Pct, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(bf(r.separation < 1.0), 1.0)
        } else {
            Z
        }),
        play!("cv_ypt", "yards a target allowed", Num, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(r.yards, 1.0)
        } else {
            Z
        }),
        play!("cv_ypc", "yards a catch allowed", Num, |r, c| if thrown(r) && r.complete && c.fo(r.defender) {
            rc(r.yards, 1.0)
        } else {
            Z
        }),
        play!("cv_adot", "depth of targets on him", Num, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(r.air_yards, 1.0)
        } else {
            Z
        }),
        // Minor bug 281: real target depth by a corner's speed is a
        // cross-section (each 0.1 s slower, 0.33 yd shallower, held equal),
        // which moving every corner at once can't show. Here each target on
        // a corner is set against the other corners on the field: the
        // slope of air yards on his forty less theirs, per 0.1 s slower.
        Stat {
            key: "cv_adot_within",
            label: "depth of targets on him per 0.1 s slower than the corners beside him",
            unit: Num,
            play: Some(|r, c| {
                if !(thrown(r) && c.fo(r.defender) && c.is(r.defender, P::CB)) {
                    return Z;
                }
                let forty = |i: &u32| c.body.get(i).map(|b| b[1]);
                let cbs: Vec<f64> =
                    r.on_field[1].iter().filter(|i| c.pos.get(*i) == Some(&P::CB)).filter_map(forty).collect();
                let Some(me) = r.defender.and_then(|d| forty(&d)) else { return Z };
                if cbs.len() < 2 {
                    return Z;
                }
                let x = (me - cbs.iter().sum::<f64>() / cbs.len() as f64) / 0.1;
                [1.0, x, r.air_yards, x * r.air_yards, x * x]
            }),
            game: None,
            value: slope,
        },
        // Minor bug 306: real run tackles by a linebacker's speed are a
        // cross-section too (each 0.1 s slower, +0.37 pts of run tackles a
        // defense snap at the same draft slot): each snap sets every
        // linebacker on the field against the others beside him, in pts of
        // run tackles a snap per 0.1 s slower.
        Stat {
            key: "lb_tk_within",
            label: "run tackles a snap per 0.1 s slower than the linebackers beside him, pts",
            unit: Num,
            play: Some(|r, c| {
                if !scrimmage(r) {
                    return Z;
                }
                let forty = |i: &u32| c.body.get(i).map(|b| b[1]);
                let lbs: Vec<(u32, f64)> = r.on_field[1]
                    .iter()
                    .filter(|i| c.pos.get(*i) == Some(&P::LB))
                    .filter_map(|i| forty(i).map(|f| (*i, f)))
                    .collect();
                if lbs.len() < 2 {
                    return Z;
                }
                let mean = lbs.iter().map(|l| l.1).sum::<f64>() / lbs.len() as f64;
                let run = matches!(r.kind, T::Run | T::Scramble);
                let mut out = Z;
                for (i, f) in lbs {
                    let x = (f - mean) / 0.1;
                    let y = if run && r.tacklers.contains(&i) { 100.0 } else { 0.0 };
                    for (k, v) in [1.0, x, y, x * y, x * x].into_iter().enumerate() {
                        out[k] += v;
                    }
                }
                out
            }),
            game: None,
            value: slope,
        },
        play!("cv_int", "picks a target on him", Pct, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(bf(r.interception), 1.0)
        } else {
            Z
        }),
        play!("cv_his_int", "picks by him a target on him", Pct, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(bf(r.interception && r.interceptor == r.defender), 1.0)
        } else {
            Z
        }),
        play!("cv_pbu", "breakups by him a target on him", Pct, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(bf(r.pbu.is_some() && r.pbu == r.defender), 1.0)
        } else {
            Z
        }),
        play!("cv_deep", "catches of 20+ allowed a target", Pct, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(bf(r.complete && r.yards >= 20.0), 1.0)
        } else {
            Z
        }),
        play!("cv_yac", "yards after the catch allowed", Num, |r, c| if thrown(r) && r.complete && c.fo(r.defender) {
            rc(r.yac, 1.0)
        } else {
            Z
        }),
        play!("cv_sep", "separation allowed, yd", Num, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(r.separation, 1.0)
        } else {
            Z
        }),
        play!("cv_td", "touchdowns a target allowed", Pct, |r, c| if thrown(r) && c.fo(r.defender) {
            rc(bf(r.touchdown), 1.0)
        } else {
            Z
        }),
        Stat {
            key: "cv_rate",
            label: "passer rating allowed",
            unit: Num,
            play: Some(|r, c| {
                if thrown(r) && c.fo(r.defender) {
                    [1.0, bf(r.complete), r.yards, bf(r.touchdown), bf(r.interception)]
                } else {
                    Z
                }
            }),
            game: None,
            value: rating,
        },
        play!("cv_te_cmp", "tight ends' catch rate on him", Pct, |r, c| if thrown(r)
            && c.fo(r.defender)
            && c.is(r.target, P::TE)
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("cv_back_cmp", "backs' and tight ends' catch rate on him", Pct, |r, c| if thrown(r)
            && c.fo(r.defender)
            && (c.is(r.target, P::TE) || c.is(r.target, P::RB))
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("cv_middle", "catch rate allowed over the middle", Pct, |r, c| if thrown(r)
            && c.fo(r.defender)
            && middle(r)
        {
            rc(bf(r.complete), 1.0)
        } else {
            Z
        }),
        play!("cv_pi", "pass interference a coverage snap", Pct, |r, c| if c.my_def(r) {
            rc(fouls(r, c, &[FoulKind::PassInterference]), snaps(r, c))
        } else {
            Z
        }),
        play!("cv_dh", "defensive holding a coverage snap", Pct, |r, c| if c.my_def(r) {
            rc(fouls(r, c, &[FoulKind::DefensiveHolding]), snaps(r, c))
        } else {
            Z
        }),
        // --- kicking (focus: the kicker, punter, snapper or returners)
        play!("k_fg_u40", "field goals under 40 yd", Pct, |r, c| if live(r)
            && r.kind == T::FieldGoal
            && c.fo(r.kicker)
            && r.kick_distance < 40.0
        {
            rc(bf(r.kick_good), 1.0)
        } else {
            Z
        }),
        play!("k_fg40", "field goals 40-49 yd", Pct, |r, c| if live(r)
            && r.kind == T::FieldGoal
            && c.fo(r.kicker)
            && (40.0..50.0).contains(&r.kick_distance)
        {
            rc(bf(r.kick_good), 1.0)
        } else {
            Z
        }),
        play!("k_fg50", "field goals 50+ yd", Pct, |r, c| if live(r)
            && r.kind == T::FieldGoal
            && c.fo(r.kicker)
            && r.kick_distance >= 50.0
        {
            rc(bf(r.kick_good), 1.0)
        } else {
            Z
        }),
        play!("k_50_share", "field goal tries from 50+", Pct, |r, c| if live(r)
            && r.kind == T::FieldGoal
            && c.fo(r.kicker)
        {
            rc(bf(r.kick_distance >= 50.0), 1.0)
        } else {
            Z
        }),
        play!("k_fg_late", "field goals, 4th quarter close", Pct, |r, c| if live(r)
            && r.kind == T::FieldGoal
            && c.fo(r.kicker)
            && late_close(r)
        {
            rc(bf(r.kick_good), 1.0)
        } else {
            Z
        }),
        play!("k_fg_rest", "field goals, the rest", Pct, |r, c| if live(r)
            && r.kind == T::FieldGoal
            && c.fo(r.kicker)
            && !late_close(r)
        {
            rc(bf(r.kick_good), 1.0)
        } else {
            Z
        }),
        play!(
            "k_fg_dist",
            "field goal try distance",
            Num,
            |r, c| if live(r) && r.kind == T::FieldGoal && c.fo(r.kicker) { rc(r.kick_distance, 1.0) } else { Z }
        ),
        play!("k_xp", "extra points made", Pct, |r, c| if live(r) && r.kind == T::ExtraPoint && c.fo(r.kicker) {
            rc(bf(r.kick_good), 1.0)
        } else {
            Z
        }),
        play!("k_blk", "kicks blocked", Pct, |r, c| if live(r)
            && matches!(r.kind, T::FieldGoal | T::ExtraPoint)
            && c.fo(r.kicker)
        {
            rc(bf(r.blocked), 1.0)
        } else {
            Z
        }),
        play!("k_ko_tb", "kickoff touchbacks", Pct, |r, c| if live(r) && r.kind == T::Kickoff && c.fo(r.kicker) {
            rc(bf(r.touchback), 1.0)
        } else {
            Z
        }),
        play!("k_ko_dist", "kickoff distance", Num, |r, c| if live(r) && r.kind == T::Kickoff && c.fo(r.kicker) {
            rc(r.kick_distance, 1.0)
        } else {
            Z
        }),
        play!(
            "p_gross",
            "punt gross yards",
            Num,
            |r, c| if live(r) && r.kind == T::Punt && c.fo(r.kicker) && !r.blocked {
                rc(r.kick_distance, 1.0)
            } else {
                Z
            }
        ),
        play!("p_net", "punt net yards", Num, |r, c| if live(r) && r.kind == T::Punt && c.fo(r.kicker) {
            rc(r.kick_distance - r.return_yards - if r.touchback { 20.0 } else { 0.0 }, 1.0)
        } else {
            Z
        }),
        play!("p_in20", "punts inside the 20", Pct, |r, c| if live(r) && r.kind == T::Punt && c.fo(r.kicker) {
            rc(bf(r.inside20), 1.0)
        } else {
            Z
        }),
        play!("p_tb", "punt touchbacks", Pct, |r, c| if live(r) && r.kind == T::Punt && c.fo(r.kicker) {
            rc(bf(r.touchback), 1.0)
        } else {
            Z
        }),
        play!("p_blk", "punts blocked", Pct, |r, c| if live(r) && r.kind == T::Punt && c.fo(r.kicker) {
            rc(bf(r.blocked), 1.0)
        } else {
            Z
        }),
        play!("st_blk", "punts and kicks blocked (his unit)", Pct, |r, c| if live(r)
            && matches!(r.kind, T::Punt | T::FieldGoal | T::ExtraPoint)
            && c.on(r) > 0.0
        {
            rc(bf(r.blocked), 1.0)
        } else {
            Z
        }),
        play!("rt_kr", "kick return yards", Num, |r, c| if live(r)
            && r.kind == T::Kickoff
            && c.fo(r.returner)
            && !r.touchback
            && !r.fair_catch
        {
            rc(r.return_yards, 1.0)
        } else {
            Z
        }),
        play!("rt_pr", "punt return yards", Num, |r, c| if live(r)
            && r.kind == T::Punt
            && c.fo(r.returner)
            && !r.fair_catch
            && !r.touchback
            && !r.tend.muffed
        {
            rc(r.return_yards, 1.0)
        } else {
            Z
        }),
        play!("rt_20", "returns of 20+", Pct, |r, c| if live(r)
            && matches!(r.kind, T::Kickoff | T::Punt)
            && c.fo(r.returner)
            && !r.fair_catch
            && !r.touchback
        {
            rc(bf(r.return_yards >= 20.0), 1.0)
        } else {
            Z
        }),
        play!("rt_muff", "punts muffed", Pct, |r, c| if live(r) && r.kind == T::Punt && c.fo(r.returner) {
            rc(bf(r.tend.muffed), 1.0)
        } else {
            Z
        }),
        play!("rt_fair", "punts fair caught", Pct, |r, c| if live(r) && r.kind == T::Punt && c.fo(r.returner) {
            rc(bf(r.fair_catch), 1.0)
        } else {
            Z
        }),
        play!("rt_out", "end-zone kicks brought out", Pct, |r, c| match (
            live(r) && r.kind == T::Kickoff && c.fo(r.returner),
            r.tend.deep_kick
        ) {
            (true, Some(out)) => rc(bf(out), 1.0),
            _ => Z,
        }),
        // --- everyone (focus: the group)
        play!("pen", "accepted penalties a snap", Pct, |r, c| {
            rc(r.penalties.iter().filter(|p| p.4 && c.f(p.2)).count() as f64, snaps(r, c))
        }),
        play!("inj", "injuries per 1,000 snaps", Num, |r, c| {
            rc(1000.0 * r.injuries.iter().filter(|i| c.f(i.id)).count() as f64, snaps(r, c))
        }),
        game!("st_snaps", "snaps a player who played", Num, |g, c| {
            let mut played: HashSet<u32> = HashSet::new();
            let mut n = 0.0;
            for r in g.stats.plays.iter().filter(|r| scrimmage(r)) {
                for i in r.on_field.iter().flatten().filter(|i| c.f(**i)) {
                    played.insert(*i);
                    n += 1.0;
                }
            }
            rc(n, played.len() as f64)
        }),
        play!("st_q4_press", "pressures a rush snap, 4th quarter", Pct, |r, c| if dropback(r)
            && c.my_def(r)
            && r.quarter >= 4
        {
            let n = r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count();
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        play!("st_q1_press", "pressures a rush snap, 1st quarter", Pct, |r, c| if dropback(r)
            && c.my_def(r)
            && r.quarter == 1
        {
            let n = r.on_field.iter().flatten().filter(|i| c.f(**i) && pressured_by(r, **i)).count();
            rc(n as f64, c.on(r))
        } else {
            Z
        }),
        // --- my team (the my team view: team 0)
        game!("mt_pts_for", "points scored a game", Num, |g, c| match c.mine {
            Some(m) => rc(g.stats.score[m] as f64, 1.0),
            None => rc((g.stats.score[0] + g.stats.score[1]) as f64, 2.0),
        }),
        game!("mt_pts_against", "points allowed a game", Num, |g, c| match c.mine {
            Some(m) => rc(g.stats.score[1 - m] as f64, 1.0),
            None => rc((g.stats.score[0] + g.stats.score[1]) as f64, 2.0),
        }),
        game!("mt_win", "wins (ties half)", Pct, |g, c| match c.mine {
            Some(m) => {
                let (a, b) = (g.stats.score[m], g.stats.score[1 - m]);
                rc(
                    if a > b {
                        1.0
                    } else if a == b {
                        0.5
                    } else {
                        0.0
                    },
                    1.0,
                )
            }
            None => rc(1.0, 2.0),
        }),
        play!("mt_epa_off", "EPA a play, offense", Num, |r, c| if scrimmage(r) && c.my_off(r) && c.mine.is_some() {
            rc(r.epa, 1.0)
        } else {
            Z
        }),
        play!("mt_epa_def", "EPA a play allowed, defense", Num, |r, c| if scrimmage(r)
            && c.my_def(r)
            && c.mine.is_some()
        {
            rc(r.epa, 1.0)
        } else {
            Z
        }),
        play!("mt_expl_for", "explosive plays a snap (runs 10+, passes 20+)", Pct, |r, c| if scrimmage(r)
            && c.my_off(r)
            && c.mine.is_some()
        {
            rc(bf(r.yards >= if r.kind == T::Run { 10.0 } else { 20.0 }), 1.0)
        } else {
            Z
        }),
        play!("mt_expl_against", "explosive plays allowed a snap", Pct, |r, c| if scrimmage(r)
            && c.my_def(r)
            && c.mine.is_some()
        {
            rc(bf(r.yards >= if r.kind == T::Run { 10.0 } else { 20.0 }), 1.0)
        } else {
            Z
        }),
    ];
    v.extend(lb_jobs());
    v.extend(line_jobs());
    v
}

// ------------------------------------------------------- linebacker jobs

/// Focus men lined up at defensive slot `S` on this snap (`PlayRecord::roles`).
fn at_slot<'a, const S: u8>(r: &'a PlayRecord, c: &'a Cx) -> impl Iterator<Item = u32> + 'a {
    r.on_field[1].iter().zip(&r.roles[1]).filter(move |(i, s)| **s == S && c.f(**i)).map(|(i, _)| *i)
}
fn n_at<const S: u8>(r: &PlayRecord, c: &Cx) -> f64 {
    at_slot::<S>(r, c).count() as f64
}
fn is_at<const S: u8>(r: &PlayRecord, c: &Cx, id: Option<u32>) -> bool {
    id.is_some_and(|x| at_slot::<S>(r, c).any(|i| i == x))
}
fn j_share<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_def(r)) {
        return Z;
    }
    rc(n_at::<S>(r, c), r.on_field[1].iter().filter(|i| c.f(**i)).count() as f64)
}
fn j_rtk<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_def(r)) {
        return Z;
    }
    let ok = matches!(r.kind, PlayType::Run | PlayType::Scramble);
    rc(if ok { r.tacklers.iter().filter(|i| is_at::<S>(r, c, Some(**i))).count() as f64 } else { 0.0 }, n_at::<S>(r, c))
}
fn j_stop<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_def(r)) {
        return Z;
    }
    let ok = matches!(r.kind, PlayType::Run | PlayType::Scramble) && r.yards <= 3.0;
    rc(if ok { r.tacklers.iter().filter(|i| is_at::<S>(r, c, Some(**i))).count() as f64 } else { 0.0 }, n_at::<S>(r, c))
}
fn j_miss<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !scrimmage(r) {
        return Z;
    }
    let m = r.missed_tackles.iter().filter(|x| is_at::<S>(r, c, Some(x.0))).count() as f64;
    let t = r.tacklers.iter().filter(|i| is_at::<S>(r, c, Some(**i))).count() as f64;
    rc(m, m + t)
}
fn j_tgt<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_def(r)) {
        return Z;
    }
    rc(bf(thrown(r) && is_at::<S>(r, c, r.defender)), n_at::<S>(r, c))
}
fn j_cmp<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if thrown(r) && is_at::<S>(r, c, r.defender) { rc(bf(r.complete), 1.0) } else { Z }
}
fn j_adot<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if thrown(r) && is_at::<S>(r, c, r.defender) { rc(r.air_yards, 1.0) } else { Z }
}
fn j_prs<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_def(r)) {
        return Z;
    }
    let n = if dropback(r) { at_slot::<S>(r, c).filter(|i| pressured_by(r, *i)).count() as f64 } else { 0.0 };
    rc(n, n_at::<S>(r, c))
}
fn j_wt<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_def(r)) {
        return Z;
    }
    let w: f64 = at_slot::<S>(r, c).map(|i| c.body.get(&i).map_or(0.0, |b| b[0])).sum();
    rc(w, n_at::<S>(r, c))
}
fn j_forty<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_def(r)) {
        return Z;
    }
    let w: f64 = at_slot::<S>(r, c).map(|i| c.body.get(&i).map_or(0.0, |b| b[1])).sum();
    rc(w, n_at::<S>(r, c))
}

/// The same rows for each linebacker job (Mike, Sam, Will): how the man who
/// lines up there plays it, against the real jobs on NFL depth charts
/// (`afm/ab-tests/research-linebackers.md`).
fn lb_jobs() -> Vec<Stat> {
    use Unit::*;
    macro_rules! job {
        ($n:literal, $s:expr) => {
            [
                Stat {
                    key: concat!("lj_", $n, "_share"),
                    label: concat!("share of his snaps at ", $n),
                    unit: Pct,
                    play: Some(j_share::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_rtk"),
                    label: concat!("run tackles a snap at ", $n),
                    unit: Pct,
                    play: Some(j_rtk::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_stop"),
                    label: concat!("run stops (3 yards or less) a snap at ", $n),
                    unit: Pct,
                    play: Some(j_stop::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_miss"),
                    label: concat!("missed tackle rate at ", $n),
                    unit: Pct,
                    play: Some(j_miss::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_tgt"),
                    label: concat!("targets a snap at ", $n),
                    unit: Pct,
                    play: Some(j_tgt::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_cmp"),
                    label: concat!("catch rate allowed at ", $n),
                    unit: Pct,
                    play: Some(j_cmp::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_adot"),
                    label: concat!("depth of targets on him at ", $n),
                    unit: Num,
                    play: Some(j_adot::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_prs"),
                    label: concat!("pressures a snap at ", $n),
                    unit: Pct,
                    play: Some(j_prs::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_wt"),
                    label: concat!("weight of the man at ", $n),
                    unit: Num,
                    play: Some(j_wt::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("lj_", $n, "_forty"),
                    label: concat!("forty of the man at ", $n),
                    unit: Num,
                    play: Some(j_forty::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
            ]
        };
    }
    let mut v = Vec::new();
    v.extend(job!("mike", DSlot::Mike));
    v.extend(job!("sam", DSlot::Sam));
    v.extend(job!("will", DSlot::Will));
    v
}

// ------------------------------------------------------------ line spots

/// Focus men lined up at line spot `S` on this snap (`PlayRecord::roles`).
fn at_line<'a, const S: u8>(r: &'a PlayRecord, c: &'a Cx) -> impl Iterator<Item = u32> + 'a {
    r.on_field[0].iter().zip(&r.roles[0]).filter(move |(i, s)| **s == S && c.f(**i)).map(|(i, _)| *i)
}
fn o_wt<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    if !(scrimmage(r) && c.my_off(r)) {
        return Z;
    }
    let mut o = Z;
    for i in at_line::<S>(r, c) {
        o[0] += c.body.get(&i).map_or(0.0, |b| b[0]);
        o[1] += 1.0;
    }
    o
}
/// The blocking snaps, on the pass or the run, of the men `of` names (each
/// once a snap, `PlayRecord::block_rep`): (those `count` names, all).
fn block_reps(r: &PlayRecord, pass: bool, of: impl Fn(u32) -> bool, count: impl Fn(&BlockRep) -> bool) -> C {
    let mut o = Z;
    for x in r.blockers().into_iter().filter(|&b| of(b)).filter_map(|b| r.block_rep(b, pass)) {
        o[0] += bf(count(&x));
        o[1] += 1.0;
    }
    o
}
/// The focus men's blocking snaps.
fn blocked(r: &PlayRecord, c: &Cx, pass: bool, count: impl Fn(&BlockRep) -> bool) -> C {
    block_reps(r, pass, |b| c.f(b), count)
}
/// The snaps a block was thrown on the focus men: (beaten, all).
fn taken_on(r: &PlayRecord, c: &Cx, pass: bool) -> C {
    let mut o = Z;
    for beat in r.blocked_men().into_iter().filter(|&d| c.f(d)).filter_map(|d| r.beat_block(d, pass)) {
        o[0] += bf(beat);
        o[1] += 1.0;
    }
    o
}
/// His blocking snaps at the spot: (lost, all) on the pass, or (won, all)
/// on the run.
fn o_blocks<const S: u8>(r: &PlayRecord, c: &Cx, pass: bool, count: impl Fn(&BlockRep) -> bool) -> C {
    if !scrimmage(r) {
        return Z;
    }
    block_reps(r, pass, |b| at_line::<S>(r, c).any(|i| i == b), count)
}
fn o_lost<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    o_blocks::<S>(r, c, true, |x| !x.held)
}
fn o_press<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    o_blocks::<S>(r, c, true, |x| x.pressure)
}
fn o_run<const S: u8>(r: &PlayRecord, c: &Cx) -> C {
    o_blocks::<S>(r, c, false, |x| x.win)
}

/// The same rows for each spot on the line (LT, LG, C, RG, RT): who lines
/// up there (his weight) and how the man there blocks. The swap tests read
/// them: the man your order names plays the spot (playtest bug 12).
fn line_jobs() -> Vec<Stat> {
    use Unit::*;
    macro_rules! job {
        ($n:literal, $s:expr) => {
            [
                Stat {
                    key: concat!("oj_", $n, "_wt"),
                    label: concat!("weight of the man at ", $n),
                    unit: Num,
                    play: Some(o_wt::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("oj_", $n, "_lost"),
                    label: concat!("pass blocks lost at ", $n),
                    unit: Pct,
                    play: Some(o_lost::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("oj_", $n, "_press"),
                    label: concat!("his man pressures the QB, a pass block at ", $n),
                    unit: Pct,
                    play: Some(o_press::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
                Stat {
                    key: concat!("oj_", $n, "_run"),
                    label: concat!("run blocks won at ", $n),
                    unit: Pct,
                    play: Some(o_run::<{ $s as u8 }>),
                    game: None,
                    value: ratio,
                },
            ]
        };
    }
    let mut v = Vec::new();
    v.extend(job!("lt", ORole::LT));
    v.extend(job!("lg", ORole::LG));
    v.extend(job!("c", ORole::C));
    v.extend(job!("rg", ORole::RG));
    v.extend(job!("rt", ORole::RT));
    v
}

pub mod duo;
pub mod run;
pub mod table;
