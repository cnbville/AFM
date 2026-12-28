//! The test league: 32 teams the engine is measured on, built the way a
//! career's teams are (`docs/match-engine.md`, "The test league is built
//! like a world").
//!
//! A world makes athletes first and lets coaches place them, then grows
//! them year by year. The engine's own synthetic teams
//! (`game::synthetic`) scale one elite shape per position down to a
//! rating, so their men had the right overall on the wrong body and
//! skills. Here every man comes out of the class sim (`career`), the same
//! model a world runs on: a national class made, placed, coached, recruited
//! and drafted, each man seen as he goes into a season at the level. A team
//! is filled to a world's depth chart: what its first, second and third man
//! at each position are rated (`Room`), with the men of the class nearest
//! that rating.
//!
//! The engine's own reference men (`synthetic::typical` and the rest) stay
//! where they were: they are part of how a career's games play.

use afm_engine::same::Same;
use std::sync::{Arc, LazyLock};

use afm_engine::Rng;
use afm_engine::attributes::Attr;
use afm_engine::career::{CohortOptions, watch_cohort};
use afm_engine::game::playbook::Family;
use afm_engine::game::roster_fit::LeagueMen;
use afm_engine::game::synthetic::{finish_team, synthetic_league_people, synthetic_team};
use afm_engine::game::{GameTeam, OffScheme, Shell};
use afm_engine::player::{Level, Player, PlayingTime};
use afm_engine::positions::{POSITION_COUNT, Position};

/// A man of the pool: himself going into a season, his overall and his
/// seasons at the level.
struct Man {
    player: Player,
    overall: f64,
    seasons: u32,
}

/// Every man of the class sim at a level, by position, worst first.
type Pool = [Vec<Man>; POSITION_COUNT];

fn slot(level: Level) -> usize {
    match level {
        Level::HS => 0,
        Level::FBS => 1,
        Level::FCS => 2,
        Level::SmallCollege => 3,
        Level::NFL => 4,
    }
}

static POOLS: [LazyLock<Pool>; 5] = [
    LazyLock::new(|| pool(Level::HS)),
    LazyLock::new(|| pool(Level::FBS)),
    LazyLock::new(|| pool(Level::FCS)),
    LazyLock::new(|| pool(Level::SmallCollege)),
    LazyLock::new(|| pool(Level::NFL)),
];

/// Classes the pool draws on, and their size. A full national class sends
/// thousands of man-seasons through each college level but only about 2,400
/// to the NFL, so the NFL takes two; a high school season needs a small one.
fn classes(level: Level) -> (usize, usize) {
    match level {
        Level::NFL => (2, 250_000),
        Level::HS => (1, 50_000),
        _ => (1, 250_000),
    }
}

fn pool(level: Level) -> Pool {
    let mut out: Pool = std::array::from_fn(|_| Vec::new());
    let (n, size) = classes(level);
    for c in 0..n {
        let class = CohortOptions::new(size, format!("test-league-{c}").as_str());
        let class = if env_on("AFM_OPEN_LEAGUE") { class.open() } else { class };
        watch_cohort(class, &mut |l| {
            // High school varsities dress few freshmen; nobody else sits a
            // whole season out and dresses.
            let plays = match level {
                Level::HS => l.player.id % 4 == l.seasons % 4,
                _ => !matches!(l.role, PlayingTime::Unsigned | PlayingTime::PracticeSquad),
            };
            if l.level == level && plays {
                let overall = l.player.overall();
                out[l.player.position.index()].push(Man { player: l.player.clone(), overall, seasons: l.seasons });
            }
        });
    }
    // Where the class sim made nobody (no long snappers past high school,
    // some years no kicker in the pros) the engine's own stand in.
    let empty: Vec<Position> = Position::ALL.into_iter().filter(|p| out[p.index()].is_empty()).collect();
    if !empty.is_empty() {
        for (_, people) in synthetic_league_people(level, 64, 0x15) {
            for p in people.into_iter().filter(|p| empty.contains(&p.position)) {
                let (at, overall) = (p.position.index(), p.overall());
                out[at].push(Man { player: p, overall, seasons: 2 });
            }
        }
    }
    for men in &mut out {
        men.sort_by(|a, b| a.overall.same_cmp(&b.overall).then(a.player.id.cmp(&b.player.id)));
    }
    out
}

/// What the first man, the second and so on at a position are rated on a
/// world's depth charts, and how teams differ there: `room` moves the whole
/// position on a team, `man` one man, in rating points (standard
/// deviations).
struct Room {
    pos: Position,
    places: &'static [f64],
    room: f64,
    man: f64,
    /// How well a man there knows the men he plays with (mean and spread).
    chem: (f64, f64),
}

/// A level's depth chart, and how far a team's quality moves every man on
/// it. Measured on worlds 659 and 661 with `league_check table`.
struct Chart {
    team: f64,
    rooms: &'static [Room],
    /// The staff's numbers, as `STAFF` lists them: mean and spread.
    staff: &'static [(f64, f64)],
    /// How often each system and shell is run.
    schemes: &'static [(OffScheme, f64)],
    shells: &'static [(Shell, f64)],
}

const fn r(pos: Position, places: &'static [f64], room: f64, man: f64, chem: (f64, f64)) -> Room {
    Room { pos, places, room, man, chem }
}

include!("league_chart.rs");

/// The staff numbers a chart carries, each with whether it is a play
/// caller's skill (a caller good at one is good at the others) or free.
pub const STAFF: [(&str, Kind); 26] = [
    ("offense skill", Kind::Offense),
    ("offense reading", Kind::Offense),
    ("offense situational", Kind::Offense),
    ("offense adaptation", Kind::Offense),
    ("offense creativity", Kind::Offense),
    ("offense aggressiveness", Kind::Own),
    ("offense nerve", Kind::Own),
    ("defense skill", Kind::Defense),
    ("defense reading", Kind::Defense),
    ("defense situational", Kind::Defense),
    ("defense adaptation", Kind::Defense),
    ("defense creativity", Kind::Defense),
    ("defense aggressiveness", Kind::Own),
    ("defense nerve", Kind::Own),
    ("game management", Kind::Own),
    ("strictness", Kind::Own),
    ("film study", Kind::Own),
    ("line chemistry", Kind::Own),
    ("style: risk", Kind::Own),
    ("style: freedom", Kind::Own),
    ("style: physical", Kind::Own),
    ("style: ball hunting", Kind::Own),
    ("style: mould", Kind::Own),
    ("sportsmanship", Kind::Own),
    ("motivation", Kind::Own),
    ("temper", Kind::Own),
];

/// Whose a staff number is.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Offense,
    Defense,
    Own,
}

/// How much of a caller's rating is the caller and not that one rating.
const CALLER_SHARED: f64 = 0.65;

/// A team's staff numbers in `STAFF`'s order.
pub fn staff_rows(t: &mut GameTeam) -> [&mut f64; 26] {
    let s = &mut t.staff;
    let (o, d, y) = (&mut s.offense, &mut s.defense, &mut s.style);
    [
        &mut o.skill,
        &mut o.reading,
        &mut o.situational,
        &mut o.adaptation,
        &mut o.creativity,
        &mut o.aggressiveness,
        &mut o.nerve,
        &mut d.skill,
        &mut d.reading,
        &mut d.situational,
        &mut d.adaptation,
        &mut d.creativity,
        &mut d.aggressiveness,
        &mut d.nerve,
        &mut s.game_management,
        &mut s.strictness,
        &mut s.film_study,
        &mut t.line_chem,
        &mut y.risk,
        &mut y.freedom,
        &mut y.physical,
        &mut y.ball_hunting,
        &mut y.mould,
        &mut s.sportsmanship,
        &mut s.motivation,
        &mut s.temper,
    ]
}

fn chart(level: Level) -> &'static Chart {
    &CHARTS[slot(level)]
}

/// One of the pool's men about as good as `target` who isn't on the team
/// yet: one of the nearest dozen, so a league doesn't dress the same man
/// at every place he fits.
fn pick<'a>(men: &'a [Man], target: f64, taken: &mut Vec<u32>, rng: &mut Rng) -> &'a Man {
    let at = men.partition_point(|m| m.overall < target);
    let (mut lo, mut hi) = (at, at);
    let mut near: Vec<&Man> = Vec::new();
    while near.len() < 12 && (lo > 0 || hi < men.len()) {
        let below = lo > 0 && (hi >= men.len() || target - men[lo - 1].overall <= men[hi].overall - target);
        let m = if below {
            lo -= 1;
            &men[lo]
        } else {
            hi += 1;
            &men[hi - 1]
        };
        // The same man a year apart is still one man.
        if !taken.contains(&m.player.id) {
            near.push(m);
        }
    }
    let m = *rng.pick(&near);
    taken.push(m.player.id);
    m
}

/// A team of the test league with its players as people (`people[i]` is
/// `team.players[i]`). `quality` moves every man's rating.
fn team(name: &str, level: Level, quality: f64, scheme: OffScheme, seed: u32) -> (GameTeam, Vec<Player>) {
    let pool = &*POOLS[slot(level)];
    let mut rng = Rng::new(seed);
    let mut raw = Vec::new();
    let mut taken = Vec::new();
    for room in chart(level).rooms {
        let men = &pool[room.pos.index()];
        let shift = quality + rng.normal(0.0, room.room);
        for &place in room.places {
            let m = pick(men, place + shift + rng.normal(0.0, room.man), &mut taken, &mut rng);
            let (know, exp) = know_how(level, m.seasons, &mut rng);
            raw.push((m.player.clone(), know, exp));
        }
    }
    // His number on this team, so two teams never share a man.
    let first = seed.wrapping_mul(1000) & 0x7FFF_FFFF;
    for (k, (p, _, _)) in raw.iter_mut().enumerate() {
        p.id = first + k as u32 + 1;
    }
    let (mut t, people) = finish_team(name, level, raw, &mut rng, seed, scheme);
    settle(&mut t, level, &mut rng);
    (t, people)
}

/// How well a man knows his playbook and the seasons of games behind him,
/// from his seasons at the level.
fn know_how(level: Level, seasons: u32, rng: &mut Rng) -> (f64, f64) {
    let y = seasons as f64;
    let (know, exp) = match level {
        Level::HS => (0.72 + 0.04 * y, 0.7 * y),
        Level::NFL => (0.82 + 0.05 * (1.0 + (y * rng.next()).floor()), 1.5 + y),
        _ => (0.78 + 0.05 * (1.0 + y), 0.5 * y),
    };
    (know.min(0.97), exp)
}

/// What a world's team has beside its men: a staff like the level's, the
/// orders it gives, how well each man knows each family of plays and the
/// men beside him.
fn settle(t: &mut GameTeam, level: Level, rng: &mut Rng) {
    let c = chart(level);
    let who = [rng.normal(0.0, 1.0), rng.normal(0.0, 1.0)];
    for ((x, &(m, sd)), (name, kind)) in staff_rows(t).into_iter().zip(c.staff).zip(STAFF) {
        let own = rng.normal(0.0, 1.0);
        let z = match kind {
            Kind::Own => own,
            _ => CALLER_SHARED.sqrt() * who[(kind == Kind::Defense) as usize] + (1.0 - CALLER_SHARED).sqrt() * own,
        };
        let (lo, hi) = match name {
            "line chemistry" => (0.25, 1.0),
            "offense nerve" | "defense nerve" => (-1.0, 1.0),
            _ => (1.0, 20.0),
        };
        *x = (m + sd * z).clamp(lo, hi);
    }
    t.staff.shell = rng.weighted(c.shells);
    for g in &mut t.players {
        let iq = 0.5 * (g.attrs.get(Attr::FootballIq) + g.attrs.get(Attr::PlayRecognition));
        let mind = (0.92 + 0.08 * (iq - 60.0) / 25.0).clamp(0.82, 1.04);
        for f in Family::ALL {
            g.know[f as usize] = (g.knowledge * 0.92 * mind).clamp(0.0, 1.0) as f32;
        }
        if let Some(room) = c.rooms.iter().find(|r| r.pos == g.position) {
            g.chem = rng.normal(room.chem.0, room.chem.1).clamp(0.0, 1.0) as f32;
        }
    }
    t.give_orders(level);
}

/// The test league at a level: `n` teams at the level's spread of quality
/// and schemes, each reading its men about this league's typical ones, as a
/// world's teams do.
///
/// `AFM_OLD_LEAGUE=1` gives the league scaled off the elite shapes instead,
/// for numbers measured on it before 2026-12-23.
/// `AFM_OPEN_LEAGUE=1` takes the men from a class grown under Open
/// development, rated the same at every place on the depth chart.
pub fn test_league_people(level: Level, n: usize, seed: u32) -> Vec<(GameTeam, Vec<Player>)> {
    if old() {
        return synthetic_league_people(level, n, seed);
    }
    let mut rng = Rng::new(seed ^ 0xA5A5);
    let schemes = chart(level).schemes;
    let mut league: Vec<_> = (0..n)
        .map(|k| {
            let q = rng.normal(0.0, chart(level).team);
            let s = rng.weighted(schemes);
            team(&format!("Team {}", k + 1), level, q, s, seed.wrapping_add(k as u32 * 7919))
        })
        .collect();
    let mut teams: Vec<GameTeam> = league.iter().map(|t| t.0.clone()).collect();
    crate::ab::own_league(&mut teams, level);
    for (l, t) in league.iter_mut().zip(teams) {
        l.0.league = t.league;
    }
    league
}

/// `test_league_people`'s teams alone.
pub fn test_league(level: Level, n: usize, seed: u32) -> Vec<GameTeam> {
    test_league_people(level, n, seed).into_iter().map(|t| t.0).collect()
}

/// One team with its men `quality` rating points over the level's typical
/// team, for a check that plays two teams it sets up itself. Its calls lean
/// about the test league's typical men.
pub fn test_team(name: &str, level: Level, quality: f64, scheme: OffScheme, seed: u32) -> GameTeam {
    if old() {
        return synthetic_team(name, level, quality, scheme, seed);
    }
    let mut t = team(name, level, quality, scheme, seed).0;
    t.league = MEN[slot(level)].clone();
    t
}

/// The test league's typical men at each level, for `test_team`.
static MEN: [LazyLock<Option<Arc<LeagueMen>>>; 5] = [
    LazyLock::new(|| test_league(Level::HS, 32, 1)[0].league.clone()),
    LazyLock::new(|| test_league(Level::FBS, 32, 1)[0].league.clone()),
    LazyLock::new(|| test_league(Level::FCS, 32, 1)[0].league.clone()),
    LazyLock::new(|| test_league(Level::SmallCollege, 32, 1)[0].league.clone()),
    LazyLock::new(|| test_league(Level::NFL, 32, 1)[0].league.clone()),
];

fn old() -> bool {
    env_on("AFM_OLD_LEAGUE")
}

fn env_on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v == "1")
}
