//! Development check (section 3, topic 10): play many games between
//! synthetic teams at a level and compare the averages to real football.
//! Usage: match_check [nfl|fbs|fcs|d2|naia|d3|juco|hs] [games] [seed] [pbp]
//! (Division II, NAIA, Division III and junior colleges play at the small
//! college level). With `pbp`, prints the first game's play-by-play with its
//! whys. AFM_AB_WORLD=<world file> plays a world's 32 NFL clubs instead, or
//! at a college division that division's programs on its own season's
//! schedule (AFM_CONF=1: conference games; AFM_TEAMS=<file> keeps the teams,
//! a world file takes a minute to read). At a college level it prints the
//! division's points, margins and shutouts against CFBD's, and how far apart
//! its teams are (realism audit item 6). On any teams: AFM_STARTERS=<points> prints the starters against
//! the level's typical starter, AFM_TYPICAL=<spec> moves groups to him, and
//! AFM_SEASONS=<games> reads the games as seasons (thousand-yard backs and
//! receivers, the leaders, the Heisman voters' read). With a world's
//! schedule, 0 games plays its every game once, a season (lane HS5; at `hs`
//! each team's season margin spread as MaxPreps' read counts it, and
//! AFM_HS_SCHED=world the world's own regular season). AFM_DOUBLES=1 counts
//! double teams on the pass rush as ESPN does, with the plan's star and his
//! line mates. AFM_AWARDS=17 reads NFL games as seasons and prints who the
//! voters choose for MVP and the players of the year (audit item 5).
//! AFM_TRIES=1 counts the tries after touchdowns: how often a side goes for
//! two, how often it is good by spot, and what follows a flag on one.

extern crate afm_tools;
use afm_engine::game::stats::PlayType;
use afm_engine::game::{Conditions, Venue, quick_game_in};
use afm_engine::player::Level;
use afm_engine::same::Same;
use afm_engine::world::award_vote;
use afm_tools::league::test_league;
use rayon::prelude::*;
use serde_json::Value;

/// The engine's routes pooled with the real route types they match: the
/// route lists of 2021-2025 (both charting lists, for the coverage table)
/// and of 2023-2025 alone (one list, NGS, for the route table).
type RouteGroup = (&'static str, &'static [&'static str], &'static [&'static str]);
const ROUTE_GROUPS: [RouteGroup; 12] = [
    ("go / fade / seam", &["GO"], &["GO"]),
    ("post", &["POST"], &["POST"]),
    ("corner", &["CORNER"], &["CORNER"]),
    ("wheel", &["WHEEL"], &["WHEEL"]),
    ("dig / in / cross", &["IN/DIG", "IN", "CROSS"], &["IN/DIG"]),
    ("out (10+ air)", &["DEEP OUT"], &["DEEP OUT"]),
    // NGS charts the flat as a quick out (2.7 air yards).
    ("flat / quick out / swing", &["OUT", "QUICK OUT", "FLAT", "SWING"], &["QUICK OUT", "SWING"]),
    ("slant", &["SLANT"], &["SLANT"]),
    ("hitch / curl / sit", &["HITCH", "HITCH/CURL"], &["HITCH/CURL"]),
    ("drag", &["SHALLOW CROSS/DRAG"], &["SHALLOW CROSS/DRAG"]),
    ("screen", &["SCREEN"], &["SCREEN"]),
    ("angle", &["ANGLE", "TEXAS/ANGLE"], &["TEXAS/ANGLE"]),
];

/// Targets and catches by 10 air yards (0-9, 10-19, 20-29, 30+): where the
/// target stood, then where the ball came down.
const D10: [[[&str; 2]; 4]; 2] = [
    [["d10_0", "d10_0c"], ["d10_1", "d10_1c"], ["d10_2", "d10_2c"], ["d10_3", "d10_3c"]],
    [["d10b_0", "d10b_0c"], ["d10b_1", "d10b_1c"], ["d10b_2", "d10b_2c"], ["d10b_3", "d10b_3c"]],
];

fn route_group(route: &str, air: f64) -> Option<usize> {
    Some(match route {
        "go" | "fade" | "seam" => 0,
        "post" => 1,
        "corner" => 2,
        "wheel" => 3,
        "dig" => 4,
        "out" | "comeback" if air >= 10.0 => 5,
        "out" | "comeback" | "flat" | "swing" | "check-release" => 6,
        "slant" => 7,
        "hitch" | "curl" | "sit" => 8,
        "drag" => 9,
        "screen" | "bubble" => 10,
        "angle" => 11,
        _ => return None,
    })
}

/// The teams of game `g`: each matchup is played twice, once at each end,
/// so team strength cancels out of the home margin, and every team meets
/// every other (`afm_tools::schedule`).
fn pair_of(g: usize) -> (usize, usize) {
    afm_tools::schedule::league_pair(g, 32)
}

/// AFM_ROSTERS=file.json (from `tools/rosters/export_rosters.py`): a world
/// trial's own rosters instead of synthetic teams, playing conference
/// games, home and away. Returns the teams and the schedule.
fn world_rosters(path: &str, level: Level, seed: u32) -> (Vec<afm_engine::game::GameTeam>, Vec<(usize, usize)>) {
    use afm_engine::attributes::{Attr, Attributes};
    use afm_engine::game::OffScheme;
    use afm_engine::game::synthetic::{RatedPlayer, team_from_ratings};
    use afm_engine::positions::Position;
    use afm_engine::tendencies::{TEND_COUNT, Tend};
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("rosters file")).expect("rosters json");
    let schemes =
        [OffScheme::SpreadOption, OffScheme::AirRaid, OffScheme::WestCoast, OffScheme::PowerGap, OffScheme::WideZone];
    let mut teams = Vec::new();
    let mut conf = Vec::new();
    for (k, t) in v["teams"].as_array().unwrap().iter().enumerate() {
        let list: Vec<RatedPlayer> = t["players"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| {
                let pos = Position::ALL.into_iter().find(|x| format!("{x:?}") == p["pos"].as_str().unwrap_or(""))?;
                let mut attrs = Attributes::default();
                for a in Attr::ALL {
                    attrs.set(a, p["attrs"][format!("{a:?}")].as_f64().unwrap_or(40.0));
                }
                let mut tend = [10.5; TEND_COUNT];
                for (i, td) in Tend::ALL.into_iter().enumerate() {
                    tend[i] = p["tend"][td.key()].as_f64().unwrap_or(10.5);
                }
                Some(RatedPlayer { position: pos, attrs, tend })
            })
            .collect();
        let s = seed.wrapping_add(k as u32 * 7919);
        teams.push(team_from_ratings(t["name"].as_str().unwrap_or("?"), level, &list, schemes[k % schemes.len()], s));
        conf.push(t["conf"].as_str().unwrap_or("").to_string());
    }
    let sched = conference_games(&conf, seed);
    (teams, sched)
}

/// Every conference game, home and away, in a shuffled order (so a short
/// run still spreads over every conference).
fn conference_games(conf: &[String], seed: u32) -> Vec<(usize, usize)> {
    let mut sched = Vec::new();
    for h in 0..conf.len() {
        for a in 0..conf.len() {
            if h != a && conf[h] == conf[a] && !conf[h].is_empty() && !conf[h].starts_with("Indep") {
                sched.push((h, a));
            }
        }
    }
    let mut r = afm_engine::rng::Rng::new(seed ^ 0x5EED);
    for i in (1..sched.len()).rev() {
        let j = (r.next() * (i + 1) as f64) as usize;
        sched.swap(i, j.min(i));
    }
    sched
}

/// AFM_TEAMS=<file>: a world's teams read from the file when it exists, else
/// from the world and written to it (a world file takes a minute to read).
fn kept_teams(read: impl FnOnce() -> afm_tools::ab::CollegeTeams) -> afm_tools::ab::CollegeTeams {
    let keep = std::env::var("AFM_TEAMS").ok();
    if let Some(b) = keep.as_ref().and_then(|k| std::fs::read(k).ok()) {
        return serde_json::from_slice(&b).expect("the teams file");
    }
    let t = read();
    if let Some(k) = &keep {
        std::fs::write(k, serde_json::to_vec(&t).unwrap()).expect("write the teams file");
    }
    t
}

/// AFM_AB_WORLD=<world file> at a college level: the world's programs in
/// that division (`FBS`, `FCS`, `D2`, `NAIA`, `D3` or `JUCO`) as its
/// season's games played them, on its own schedule's games between two of
/// them (AFM_CONF=1: conference games, home and away, instead).
/// AFM_TEAMS=<file> keeps them: read from it when it exists, else written
/// to it after the world is read (a world file takes a minute to read).
fn world_division(
    path: &str,
    division: &str,
    level: Level,
    seed: u32,
) -> (Vec<afm_engine::game::GameTeam>, Vec<(usize, usize)>) {
    let (mut teams, conf, games) = kept_teams(|| {
        if level == Level::HS { afm_tools::ab::world_hs(path) } else { afm_tools::ab::world_college(path, division) }
    });
    // Their league's own typical men (the run lean), when the kept file
    // has none.
    afm_tools::ab::own_league(&mut teams, level);
    // And their next safeties taught the nickel, as the next spring's
    // listing gives them (a kept file from before it), and their
    // coordinators' dime habits (the same): college only, as a world's
    // high schools have neither.
    if level != Level::HS {
        afm_tools::ab::sub_safeties(&mut teams);
        afm_tools::ab::dime_habits(&mut teams);
    }
    eprintln!("{} {division} programs from the world, {} games between them", teams.len(), games.len());
    let sched =
        if std::env::var("AFM_CONF").is_ok() || games.is_empty() { conference_games(&conf, seed) } else { games };
    (teams, sched)
}

/// Each team's starters' overall (its depth chart's, every position but the
/// kickers and the snapper), averaged.
fn starters_overall(teams: &[afm_engine::game::GameTeam]) -> Vec<f64> {
    use afm_engine::game::roster::{depth_chart, starters};
    use afm_engine::positions::Position as P;
    teams
        .iter()
        .map(|t| {
            let d = depth_chart(t, 99.0);
            let (mut sum, mut n) = (0.0f64, 0.0f64);
            for pos in P::ALL.into_iter().filter(|p| !matches!(p, P::K | P::P | P::LS)) {
                for &i in d.list(pos).iter().take(starters(pos)) {
                    sum += afm_engine::positions::overall_for(pos, &t.players[i].attrs);
                    n += 1.0;
                }
            }
            sum / n.max(1.0)
        })
        .collect()
}

/// AFM_FLAT (engine gaps item 25): the teams made alike in the named parts.
fn flatten(teams: &mut [afm_engine::game::GameTeam], spec: &str) {
    use afm_engine::attributes::Attr;
    use afm_engine::game::roster::{depth_chart, starters};
    use afm_engine::tendencies::Tend;
    let n_t = teams.len().max(1) as f64;
    for part in spec.split(';').filter(|p| !p.is_empty()) {
        if let Some(k) = part.strip_prefix("STAFF") {
            let k = k.parse::<usize>().unwrap_or(0).min(teams.len() - 1);
            let s = teams[k].staff;
            for t in teams.iter_mut() {
                t.staff = s;
            }
            eprintln!("flat: every team on team {k}'s staff");
            continue;
        }
        if part == "CHEM" {
            let m = teams.iter().map(|t| t.line_chem).sum::<f64>() / n_t;
            let all: Vec<f32> = teams.iter().flat_map(|t| t.players.iter().map(|p| p.chem)).collect();
            let pc = all.iter().sum::<f32>() / all.len().max(1) as f32;
            for t in teams.iter_mut() {
                t.line_chem = m;
                for p in t.players.iter_mut() {
                    p.chem = pc;
                }
            }
            eprintln!("flat: line chemistry {m:.3}, player chemistry {pc:.3} for every team");
            continue;
        }
        let (who, exact) = match part.strip_suffix('!') {
            Some(w) => (w, true),
            None => (part, false),
        };
        let charts: Vec<_> = teams.iter().map(|t| depth_chart(t, 99.0)).collect();
        for pos in afm_engine::positions::Position::ALL
            .into_iter()
            .filter(|p| who == "ALL" || who.split(',').any(|n| format!("{p:?}") == n))
        {
            // Each team's starters' mean there: the ratings, then weight,
            // height and arm, then the habits.
            let width = Attr::ALL.len() + 3 + Tend::ALL.len();
            let means: Vec<Option<Vec<f64>>> = teams
                .iter()
                .zip(&charts)
                .map(|(t, d)| {
                    let men: Vec<_> = d.list(pos).iter().take(starters(pos)).map(|&i| &t.players[i]).collect();
                    if men.is_empty() {
                        return None;
                    }
                    let mut v = vec![0.0f64; width];
                    for p in &men {
                        for (k, a) in Attr::ALL.into_iter().enumerate() {
                            v[k] += p.attrs.get(a);
                        }
                        let b = Attr::ALL.len();
                        v[b] += p.weight;
                        v[b + 1] += p.height;
                        v[b + 2] += p.arm;
                        for (k, td) in Tend::ALL.into_iter().enumerate() {
                            v[b + 3 + k] += p.tend.get(td);
                        }
                    }
                    let n = men.len() as f64;
                    Some(v.into_iter().map(|x| x / n).collect())
                })
                .collect();
            let have: Vec<&Vec<f64>> = means.iter().flatten().collect();
            if have.is_empty() {
                continue;
            }
            let league: Vec<f64> =
                (0..width).map(|k| have.iter().map(|v| v[k]).sum::<f64>() / have.len() as f64).collect();
            for (t, m) in teams.iter_mut().zip(&means) {
                let Some(m) = m else { continue };
                for p in t.players.iter_mut().filter(|p| p.position == pos) {
                    let b = Attr::ALL.len();
                    let to = |cur: f64, k: usize| if exact { league[k] } else { cur + league[k] - m[k] };
                    for (k, a) in Attr::ALL.into_iter().enumerate() {
                        p.attrs.set(a, to(p.attrs.get(a), k).clamp(1.0, 99.0));
                    }
                    p.weight = to(p.weight, b);
                    p.height = to(p.height, b + 1);
                    p.arm = to(p.arm, b + 2);
                    for (k, td) in Tend::ALL.into_iter().enumerate() {
                        p.tend.set(td, to(p.tend.get(td), b + 3 + k));
                    }
                    p.spot_r = afm_engine::spots::spot_ratings(&p.attrs, p.weight, p.height);
                }
            }
            eprintln!("flat: {pos:?}{}", if exact { " (every man the league's starter)" } else { "" });
        }
    }
}

/// Each team's strength in points a game from the games' margins, by least
/// squares with one home edge (the "simple rating" of a schedule): the
/// ratings, the home edge and the sd of a game's margin about what the two
/// ratings give (a game's own luck). The ratings average 0.
fn team_ratings(margins: &[(usize, usize, f64)], n: usize) -> (Vec<f64>, f64, f64) {
    let mut r = vec![0.0f64; n];
    let mut home = margins.iter().map(|m| m.2).sum::<f64>() / margins.len().max(1) as f64;
    for _ in 0..500 {
        let mut sum = vec![0.0f64; n];
        let mut cnt = vec![0.0f64; n];
        for &(h, a, m) in margins {
            sum[h] += m - home + r[a];
            cnt[h] += 1.0;
            sum[a] += -(m - home) + r[h];
            cnt[a] += 1.0;
        }
        for i in 0..n {
            if cnt[i] > 0.0 {
                r[i] = sum[i] / cnt[i];
            }
        }
        let played: Vec<usize> = (0..n).filter(|&i| cnt[i] > 0.0).collect();
        let mean = played.iter().map(|&i| r[i]).sum::<f64>() / played.len().max(1) as f64;
        for &i in &played {
            r[i] -= mean;
        }
        home = margins.iter().map(|&(h, a, m)| m - (r[h] - r[a])).sum::<f64>() / margins.len().max(1) as f64;
    }
    let res = margins.iter().map(|&(h, a, m)| (m - home - (r[h] - r[a])).same_powi(2)).sum::<f64>();
    (r, home, (res / margins.len().max(1) as f64).sqrt())
}

/// Each team's offense and defense in points from games' two scores (logic
/// lane L1): a side's points are the base, its offense, the other side's
/// defense (points it gives up) and the home edge; returns offense,
/// defense, and each game's two leftovers (home, away), the game's own luck.
fn points_ratings(games: &[(usize, usize, f64, f64)], n: usize) -> (Vec<f64>, Vec<f64>, Vec<(f64, f64)>) {
    let (mut o, mut d) = (vec![0.0f64; n], vec![0.0f64; n]);
    let m = games.len().max(1) as f64;
    let mut base = games.iter().map(|g| g.3).sum::<f64>() / m;
    let mut home = games.iter().map(|g| g.2 - g.3).sum::<f64>() / m;
    for _ in 0..500 {
        let (mut so, mut sd, mut c) = (vec![0.0f64; n], vec![0.0f64; n], vec![0.0f64; n]);
        for &(h, a, hp, ap) in games {
            so[h] += hp - base - home - d[a];
            so[a] += ap - base - d[h];
            sd[a] += hp - base - home - o[h];
            sd[h] += ap - base - o[a];
            c[h] += 1.0;
            c[a] += 1.0;
        }
        for i in 0..n {
            if c[i] > 0.0 {
                o[i] = so[i] / c[i];
                d[i] = sd[i] / c[i];
            }
        }
        let played: Vec<usize> = (0..n).filter(|&i| c[i] > 0.0).collect();
        let k = played.len().max(1) as f64;
        let (mo, md) = (played.iter().map(|&i| o[i]).sum::<f64>() / k, played.iter().map(|&i| d[i]).sum::<f64>() / k);
        for &i in &played {
            o[i] -= mo;
            d[i] -= md;
        }
        base = games.iter().map(|&(h, a, _, ap)| ap - o[a] - d[h]).sum::<f64>() / m;
        home = games.iter().map(|&(h, a, hp, _)| hp - base - o[h] - d[a]).sum::<f64>() / m;
    }
    let left = games.iter().map(|&(h, a, hp, ap)| (hp - base - home - o[h] - d[a], ap - base - o[a] - d[h])).collect();
    (o, d, left)
}

/// The NFL's fouls on scrimmage plays, per team game, 2021-25 regular
/// seasons (nflverse play-by-play, every penalty in the play text, 2,718
/// team games; EG5, `docs/design/engine-gaps.md`): (the engine's kind,
/// accepted, flagged with the declined and offsetting ones, yards an
/// accepted call). Kinds the engine folds: unnecessary roughness with
/// horse collars and taunting; illegal formation with shifts, motion,
/// offensive offside and the offense's too many men; neutral zone
/// infraction with encroachment; illegal use of hands both sides (the
/// defense 0.086, the offense 0.024); face masks both sides. Offside is
/// the live-ball foul alone. The two kickoff fouls are the 2025 rule
/// book's, on kicks (the repo's 2025 counts; no landing zone before 2024).
const REAL_FOULS: &[(&str, f64, f64, f64)] = &[
    ("offensive holding", 0.893, 1.114, 9.8),
    ("false start", 1.131, 1.132, 4.9),
    ("pass interference", 0.497, 0.561, 15.8),
    ("defensive holding", 0.322, 0.452, 4.7),
    ("illegal contact", 0.121, 0.175, 4.9),
    ("illegal use of hands", 0.110, 0.154, 6.0),
    ("offside", 0.253, 0.377, 4.8),
    ("neutral zone infraction", 0.226, 0.229, 4.8),
    ("delay of game", 0.295, 0.310, 4.9),
    ("unnecessary roughness", 0.271, 0.308, 13.1),
    ("roughing the passer", 0.181, 0.190, 13.4),
    ("ineligible man downfield", 0.106, 0.175, 4.9),
    ("offensive pass interference", 0.128, 0.159, 9.7),
    ("illegal formation", 0.224, 0.353, 4.9),
    ("face mask", 0.124, 0.134, 13.3),
    ("too many men on the field", 0.068, 0.083, 4.5),
    ("intentional grounding", 0.077, 0.082, 11.7),
    ("illegal block in the back", 0.031, 0.038, 9.9),
    ("unsportsmanlike conduct", 0.025, 0.032, 13.3),
    ("kickoff out of bounds", 0.070, 0.070, 0.0),
    ("kickoff short of the landing zone", 0.079, 0.079, 0.0),
];

/// Accepted fouls on scrimmage plays a team game and their yards (the same
/// count as `REAL_FOULS`).
const REAL_SCRIMMAGE_FOULS: (f64, f64) = (5.244, 42.6);

/// Real NFL seasons counted as the headline rows are
/// (`data/real-world/scripts/nfl_baseline.py`).
fn nfl_baseline() -> &'static Value {
    static REAL: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../../data/real-world/nfl_baseline.json")).expect("the real seasons")
    });
    &REAL
}

/// Team games in `games` games.
fn n_games(games: usize) -> f64 {
    2.0 * games as f64
}

fn main() {
    // AFM_QBSTATS=1: how the quarterbacks chose their throws (debug).
    let qb_stats = std::env::var("AFM_QBSTATS").is_ok();
    // AFM_DEFENDERS: the engine counts how its one-man tackles end too.
    if std::env::var("AFM_DEFENDERS").is_ok() {
        afm_engine::game::sim::TACKLE_DIAG.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let args: Vec<String> = std::env::args().collect();
    // The level, and for a college level its division: `fbs`, `fcs`, `d2`,
    // `naia`, `d3` and `juco` (the last four the small colleges' level).
    let (level, division) = match args.get(1).map(|s| s.as_str()) {
        Some("fbs") => (Level::FBS, "FBS"),
        Some("fcs") => (Level::FCS, "FCS"),
        Some("d2") => (Level::SmallCollege, "D2"),
        Some("naia") => (Level::SmallCollege, "NAIA"),
        Some("d3") => (Level::SmallCollege, "D3"),
        Some("juco") => (Level::SmallCollege, "JUCO"),
        Some("hs") => (Level::HS, ""),
        _ => (Level::NFL, ""),
    };
    // Another league's rule book (X7): `cfl`, `arena`, `nfle`, `xfl2001`,
    // `xfl`, `aaf`, `usfl1983`, `usfl`, `ufl2009`, `ufl`, with NFL-level
    // players; AFM_BOOK_YEAR picks the season (else the book's sample).
    let book = args.get(1).and_then(|k| afm_engine::game::books::Book::from_key(k)).map(|b| {
        let y = std::env::var("AFM_BOOK_YEAR").ok().and_then(|y| y.parse().ok()).unwrap_or(b.sample_year());
        (b, y)
    });
    let games: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(200);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let pbp = args.get(4).is_some_and(|s| s == "pbp");
    // AFM_AB_WORLD=<world file> at the NFL: the world's clubs as they
    // would dress today, on the same schedule as the synthetic league (as
    // `ab_check` and `fit_check` read it).
    let (mut teams, sched) = match (std::env::var("AFM_ROSTERS"), std::env::var("AFM_AB_WORLD")) {
        (Ok(path), _) => world_rosters(&path, level, seed),
        (_, Ok(path)) if level.is_college() || level == Level::HS => world_division(&path, division, level, seed),
        (_, Ok(path)) if level == Level::NFL => {
            // A league that has grown plays its first 32 clubs.
            let mut w = kept_teams(|| afm_tools::ab::world_nfl_teams(&path)).0;
            assert!(w.len() >= 32, "a world with 32 NFL clubs");
            w.truncate(32);
            (w, Vec::new())
        }
        _ => (test_league(level, 32, seed), Vec::new()),
    };
    let pair = |g: usize| if sched.is_empty() { pair_of(g) } else { sched[g % sched.len()] };
    // 0 games on a world's schedule: every game on it once, a season
    // (lane HS5: each team's season margin needs all its games).
    let games = if games == 0 && !sched.is_empty() { sched.len() } else { games };
    // AFM_DUMP=path writes the teams as a rosters file (the AFM_ROSTERS
    // format) and stops: with tools/rosters/export_rosters.py output it lets
    // a check swap one position group between test and world rosters.
    if let Ok(out) = std::env::var("AFM_DUMP") {
        use afm_engine::attributes::Attr;
        use afm_engine::tendencies::Tend;
        let ts: Vec<Value> = teams
            .iter()
            .map(|t| {
                let ps: Vec<Value> = t
                    .players
                    .iter()
                    .map(|p| {
                        let attrs: serde_json::Map<String, Value> =
                            Attr::ALL.into_iter().map(|a| (format!("{a:?}"), p.attrs.get(a).into())).collect();
                        let tend: serde_json::Map<String, Value> =
                            Tend::ALL.into_iter().map(|td| (td.key().to_string(), p.tend.get(td).into())).collect();
                        serde_json::json!({"pos": format!("{:?}", p.position), "attrs": attrs, "tend": tend})
                    })
                    .collect();
                serde_json::json!({"name": t.name, "conf": "", "players": ps})
            })
            .collect();
        std::fs::write(&out, serde_json::json!({"teams": ts}).to_string()).expect("write the rosters file");
        return;
    }
    // AFM_STARTERS=1.5: the teams' starters (each depth chart's) against the
    // level's typical starter, every rating that many points or more apart,
    // and their weight (audit item 1: are a world's rosters the test
    // league's?).
    if let Some(gap) = std::env::var("AFM_STARTERS").ok().map(|v| v.parse::<f64>().unwrap_or(1.5)) {
        use afm_engine::attributes::Attr;
        use afm_engine::game::roster::{depth_chart, starters};
        use afm_engine::game::synthetic::{typical_body, typical_starter};
        let charts: Vec<_> = teams.iter().map(|t| depth_chart(t, 99.0)).collect();
        for pos in afm_engine::positions::Position::ALL {
            let men: Vec<_> = teams
                .iter()
                .zip(&charts)
                .flat_map(|(t, d)| d.list(pos).iter().take(starters(pos)).map(move |&i| &t.players[i]))
                .collect();
            if men.is_empty() {
                continue;
            }
            let n = men.len() as f64;
            let wt = men.iter().map(|p| p.weight).sum::<f64>() / n;
            let ovr = men.iter().map(|p| afm_engine::positions::overall_for(pos, &p.attrs)).sum::<f64>() / n;
            let mut typ = afm_engine::attributes::Attributes::default();
            for a in Attr::ALL {
                typ.set(a, typical_starter(level, pos, a));
            }
            let mut line = format!(
                "starters {pos:?} n {} overall {ovr:.1} ({:.1}) weight {wt:.0} ({:.0})",
                men.len(),
                afm_engine::positions::overall_for(pos, &typ),
                typical_body(level, pos).1
            );
            for a in Attr::ALL {
                let m = men.iter().map(|p| p.a(a)).sum::<f64>() / n;
                let t = typical_starter(level, pos, a);
                if (m - t).abs() >= gap {
                    line += &format!(" | {a:?} {m:.1} ({:+.1})", m - t);
                }
            }
            println!("{line}");
        }
    }
    // AFM_STRETCH=2: every team moved away from the league's mean by that
    // many times its starters' gap to it, in every rating of every man
    // (audit item 7: would a world's high schools as far apart as real ones
    // give real margins and scores?). A measure only.
    if let Some(k) = std::env::var("AFM_STRETCH").ok().and_then(|v| v.parse::<f64>().ok()) {
        use afm_engine::attributes::Attr;
        let q = starters_overall(&teams);
        let m = q.iter().sum::<f64>() / q.len().max(1) as f64;
        for (t, qt) in teams.iter_mut().zip(&q) {
            let d = (k - 1.0) * (qt - m);
            for p in &mut t.players {
                for a in Attr::ALL {
                    let v = p.attrs.get(a);
                    p.attrs.set(
                        a,
                        (v + d).clamp(afm_engine::attributes::MIN_RATING, afm_engine::attributes::RATING_BOUND),
                    );
                }
            }
        }
    }
    // AFM_SPREAD=1: how far apart the teams are, each team's starters'
    // overall (every position but the kickers and the snapper) averaged,
    // and its spread across the teams (audit item 7: are a world's high
    // schools too alike?).
    if std::env::var("AFM_SPREAD").is_ok() {
        let mut q = starters_overall(&teams);
        // By the size of the team each dresses, in fifths.
        let mut by: Vec<(usize, f64)> = teams.iter().map(|t| t.players.len()).zip(q.iter().copied()).collect();
        by.sort_by_key(|x| x.0);
        let fifth = by.len().div_ceil(5).max(1);
        let parts: Vec<String> = by
            .chunks(fifth)
            .map(|c| {
                let n = c.len() as f64;
                format!("{}-{} men {:.1}", c[0].0, c[c.len() - 1].0, c.iter().map(|x| x.1).sum::<f64>() / n)
            })
            .collect();
        println!("teams' starters overall by the size of the team dressed: {}", parts.join(" | "));
        // Against its own schedule (lane HS5): each team's starters about
        // its opponents' in the games played, the gaps its games are
        // decided on.
        if !sched.is_empty() {
            let mut opp = vec![(0.0f64, 0.0f64); teams.len()];
            for g in 0..games {
                let (h, a) = pair(g);
                opp[h].0 += q[a];
                opp[h].1 += 1.0;
                opp[a].0 += q[h];
                opp[a].1 += 1.0;
            }
            let d: Vec<f64> =
                (0..teams.len()).filter(|&t| opp[t].1 > 0.0).map(|t| q[t] - opp[t].0 / opp[t].1).collect();
            let dm = d.iter().sum::<f64>() / d.len().max(1) as f64;
            let dsd = (d.iter().map(|x| (x - dm).same_powi(2)).sum::<f64>() / d.len().max(1) as f64).sqrt();
            println!(
                "teams' starters overall against their opponents' in the games played: sd {dsd:.2} ({} teams)",
                d.len()
            );
        }
        q.sort_by(|a, b| a.same_cmp(b));
        let m = q.iter().sum::<f64>() / q.len().max(1) as f64;
        let sd = (q.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / q.len().max(1) as f64).sqrt();
        let at = |f: f64| q[((q.len() - 1) as f64 * f).round() as usize];
        println!(
            "teams' starters overall: mean {m:.1}, sd {sd:.2} | 1st pct {:.1}, 10th {:.1}, 50th {:.1}, 90th {:.1}, 99th {:.1} ({} teams)",
            at(0.01),
            at(0.1),
            at(0.5),
            at(0.9),
            at(0.99),
            q.len()
        );
    }
    // AFM_TYPICAL="OT,IOL;RB:Speed,Acceleration;LB:weight": every player at
    // those positions moved by the gap between the teams' starters there and
    // the level's typical starter, in those ratings (all of them when none
    // is named; `weight` his weight), so his group's starters average the
    // typical starter's (which part of a world's rosters plays off the test
    // league's?).
    if let Ok(spec) = std::env::var("AFM_TYPICAL") {
        use afm_engine::attributes::Attr;
        use afm_engine::game::roster::{depth_chart, starters};
        use afm_engine::game::synthetic::{typical_body, typical_starter};
        let charts: Vec<_> = teams.iter().map(|t| depth_chart(t, 99.0)).collect();
        for part in spec.split(';').filter(|p| !p.is_empty()) {
            let (who, what) = part.split_once(':').unwrap_or((part, ""));
            let names: Vec<&str> = what.split(',').filter(|w| !w.is_empty()).collect();
            let all = afm_engine::positions::Position::ALL;
            for pos in all.into_iter().filter(|p| who == "ALL" || who.split(',').any(|n| format!("{p:?}") == n)) {
                let men: Vec<_> = teams
                    .iter()
                    .zip(&charts)
                    .flat_map(|(t, d)| d.list(pos).iter().take(starters(pos)).map(move |&i| &t.players[i]))
                    .collect();
                if men.is_empty() {
                    continue;
                }
                let n = men.len() as f64;
                let attrs: Vec<Attr> = Attr::ALL
                    .into_iter()
                    .filter(|a| names.is_empty() || names.contains(&format!("{a:?}").as_str()))
                    .collect();
                let gap: Vec<f64> = attrs
                    .iter()
                    .map(|&a| men.iter().map(|p| p.a(a)).sum::<f64>() / n - typical_starter(level, pos, a))
                    .collect();
                let wgap = if names.is_empty() || names.contains(&"weight") {
                    men.iter().map(|p| p.weight).sum::<f64>() / n - typical_body(level, pos).1
                } else {
                    0.0
                };
                for t in teams.iter_mut() {
                    for p in t.players.iter_mut().filter(|p| p.position == pos) {
                        for (&a, g) in attrs.iter().zip(&gap) {
                            p.attrs.set(a, (p.attrs.get(a) - g).clamp(1.0, 99.0));
                        }
                        p.weight -= wgap;
                        p.spot_r = afm_engine::spots::spot_ratings(&p.attrs, p.weight, p.height);
                    }
                }
                eprintln!("typical {pos:?}: {} ratings moved, weight {:+.1}", attrs.len(), -wgap);
            }
        }
    }
    // AFM_FLAT="RB;OT,IOL;STAFF": takes the differences between the teams
    // out of a part, so the spread left shows what that part gave (engine
    // gaps item 25: is the lasting spread the rosters' or the schemes'?).
    // A position group: every man there is moved by the gap between his
    // team's starters there and the league's starters there, in every
    // rating, his body and his habits, so each team's group stands at the
    // league's mean and keeps its depth; "RB!" makes every man there that
    // mean outright. STAFF gives every team the first team's staff (STAFF7
    // team 7's), CHEM
    // every team the league's mean line and player chemistry. A measure only.
    if let Ok(spec) = std::env::var("AFM_FLAT") {
        flatten(&mut teams, &spec);
    }
    // AFM_SPAM="mesh:1": every team's call sheet holds one pass in every box
    // and its coordinator sticks to it that often (1 every throw, 0.5 about
    // half), to see what going back to the same play gains
    // (`game/repeat.rs`). Several joined by "+" share the sheet.
    if let Ok(spec) = std::env::var("AFM_SPAM") {
        use afm_engine::game::playbook::{Backfield, PASS_CONCEPTS, Personnel, PlayKind, Set};
        use afm_engine::game::roster::SheetCall;
        let (names, stick) = spec.split_once(':').unwrap_or((&spec, "1"));
        let plays: Vec<_> = names
            .split('+')
            .map(|n| PASS_CONCEPTS.iter().position(|c| c.name == n).expect("AFM_SPAM: a pass concept's name"))
            .map(|i| SheetCall(Personnel::P11, Backfield::Shotgun, Set::Doubles, PlayKind::Pass(i), None, None))
            .collect();
        let stick = stick.parse().expect("AFM_SPAM: a share");
        for t in teams.iter_mut() {
            t.prep.sheet =
                (1..14).filter(|&b| b != afm_engine::game::sheet::SHOTS).map(|b| (b, plays.clone())).collect();
            t.prep.wet = t.prep.sheet.clone();
            t.prep.stick = stick;
        }
    }
    // AFM_FEED=1: every other team's plan throws to its best receiver first
    // (`Prep::first`, lane D06): what feeding one man gains.
    if std::env::var("AFM_FEED").is_ok() {
        for t in teams.iter_mut().step_by(2) {
            let best = t
                .players
                .iter()
                .filter(|p| p.position == afm_engine::positions::Position::WR)
                .max_by(|a, b| {
                    let r = |p| afm_engine::game::scrimmage::receiving_ability(level, p);
                    r(a).same_cmp(&r(b)).then(b.id.cmp(&a.id))
                })
                .map(|p| p.id);
            t.prep.first = best.into_iter().collect();
        }
    }
    // AFM_STAR=RB:15 makes each team's best player at a position that many
    // points better at everything, to see how a star shares the load.
    // A position ending in * (CB*:5) moves every player there.
    // Several at once: AFM_STAR="CB*:-4.7;LB*:5.1" (each spec as above).
    let stars: Vec<String> =
        std::env::var("AFM_STAR").map(|v| v.split(';').map(String::from).collect()).unwrap_or_default();
    for v in stars.iter().filter(|v| v.contains("*:")) {
        let Some((name, add)) = v.split_once(':') else { continue };
        let (Ok(add), Some(name)) = (add.parse::<f64>(), name.strip_suffix('*')) else { continue };
        for name in name.split(',') {
            let pos = afm_engine::positions::Position::ALL.into_iter().find(|p| format!("{p:?}") == name);
            for t in teams.iter_mut() {
                for p in t.players.iter_mut().filter(|p| Some(p.position) == pos) {
                    for a in afm_engine::attributes::Attr::ALL {
                        p.attrs.set(a, (p.attrs.get(a) + add).clamp(1.0, 99.0));
                    }
                    for r in p.spot_r.iter_mut() {
                        *r += add;
                    }
                }
            }
        }
    }
    if let Ok(v) = std::env::var("AFM_STAR")
        && !v.contains('*')
        && let Some((name, add)) = v.split_once(':')
        && let Ok(add) = add.parse::<f64>()
    {
        let pos = afm_engine::positions::Position::ALL.into_iter().find(|p| format!("{p:?}") == name);
        for t in teams.iter_mut() {
            let best = (0..t.players.len()).filter(|&i| Some(t.players[i].position) == pos).max_by(|&a, &b| {
                t.players[a].overall_at(pos.unwrap()).same_cmp(&t.players[b].overall_at(pos.unwrap()))
            });
            if let Some(i) = best {
                let p = &mut t.players[i];
                for a in afm_engine::attributes::Attr::ALL {
                    p.attrs.set(a, (p.attrs.get(a) + add).min(99.0));
                }
                for r in p.spot_r.iter_mut() {
                    *r += add;
                }
            }
        }
    }
    // AFM_BURNER=12 makes each team's second receiver that many points
    // faster (speed and burst only), the speed update's S10 proof: does a
    // burner raise his teammates' short catches and yards after the catch?
    // Run it beside AFM_BURNER=0 on the same seed.
    let mut burners: std::collections::HashSet<u32> = std::collections::HashSet::new();
    if let Some(add) = std::env::var("AFM_BURNER").ok().and_then(|v| v.parse::<f64>().ok()) {
        use afm_engine::positions::Position;
        for t in teams.iter_mut() {
            let mut wrs: Vec<usize> = (0..t.players.len()).filter(|&i| t.players[i].position == Position::WR).collect();
            wrs.sort_by(|&a, &b| {
                t.players[b].overall_at(Position::WR).same_cmp(&t.players[a].overall_at(Position::WR))
            });
            if let Some(&i) = wrs.get(1) {
                let p = &mut t.players[i];
                for a in [afm_engine::attributes::Attr::Speed, afm_engine::attributes::Attr::Acceleration] {
                    p.attrs.set(a, (p.attrs.get(a) + add).min(99.0));
                }
                burners.insert(p.id);
            }
        }
    }
    // AFM_TRACE=1 prints every agent's state (use with one game).
    if std::env::var("AFM_TRACE").is_ok() {
        afm_engine::game::sim::TRACE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // College and NFL coordinators draft a call sheet at kickoff (the
    // game's rule). AFM_SHEET=every has high school staffs draft too,
    // AFM_SHEET=none plays with no sheets, AFM_SHEET=home with the home
    // team's only; the home-side block below sets each against the others.
    let sheet = std::env::var("AFM_SHEET").ok();
    let mode = match sheet.as_deref() {
        Some("none") => 0,
        Some("home") => 2,
        Some("every") => 1,
        _ => 3,
    };
    afm_engine::game::sheet::KICKOFF.store(mode, std::sync::atomic::Ordering::Relaxed);
    let mode_name = ["none", "every team", "home only", "college and NFL teams"][mode as usize];
    // What a kickoff draft costs: one team's sheet from the other's film,
    // on one core, under the rule book the games are played on.
    {
        use afm_engine::world::plans::{DraftIn, film_tells, kickoff_card};
        let rules = match book {
            Some((b, y)) => afm_engine::game::Rules::for_book(b, y),
            None => afm_engine::game::Rules::for_level(level),
        };
        let n = 64;
        let t = std::time::Instant::now();
        let mut boxes = 0;
        let (mut plays, mut dboxes, mut dplays) = (0, 0, 0);
        for k in 0..n {
            let (h, a) = pair(k);
            let inp = DraftIn {
                film: teams[a].film.clone(),
                level,
                two_from: rules.two_point_from,
                qb_run: 0.3,
                qb_legs: 0.0,
                kill: 0.0,
                seed: seed ^ k as u32,
                favs: Vec::new(),
                tells: film_tells(&teams[h].film),
                designs: Vec::new(),
                players: rules.code.players,
                plan: Default::default(),
            };
            let card = kickoff_card(&teams[h], &inp);
            boxes += card.sheet.len();
            plays += card.sheet.iter().map(|b| b.1.len()).sum::<usize>();
            dboxes += card.dsheet.len();
            dplays += card.dsheet.iter().map(|b| b.1.len()).sum::<usize>();
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        println!(
            "kickoff sheet: {ms:.2} ms to draft on one core ({:.1} offense boxes a sheet, {:.1} plays a box; {:.1} defense boxes, {:.1} calls a box)",
            boxes as f64 / n as f64,
            plays as f64 / boxes.max(1) as f64,
            dboxes as f64 / n as f64,
            dplays as f64 / dboxes.max(1) as f64
        );
    }
    // AFM_FAKE=1 gives every team the fake punt "if the look shows",
    // AFM_FAKE=2 "called" (the first chance); the fakes are counted below.
    if let Some(f) = std::env::var("AFM_FAKE").ok().and_then(|v| v.parse::<u8>().ok()) {
        for t in teams.iter_mut() {
            t.prep.teams.fake = f;
        }
    }
    // AFM_MEDICAL=5 puts every team's game-day medical staff that many
    // points over the level's typical department (-5 under), for the
    // sideline's call (`game::sideline`); AFM_PLAYOFF=1 below plays every
    // game as a playoff game.
    if let Some(m) = std::env::var("AFM_MEDICAL").ok().and_then(|v| v.parse::<f32>().ok()) {
        for t in teams.iter_mut() {
            t.medical = m;
        }
    }
    let t0 = std::time::Instant::now();
    let results: Vec<_> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, a) = pair(g);
            let home = &teams[h];
            // An average road trip: the crowd of an average FBS conference
            // or NFL game (a 50,000-70,000 stadium) and about 500 miles and
            // half a time zone of travel for the visitors.
            // AFM_YEAR sets the season's rules (else the default venue's);
            // AFM_WIND a steady wind in mph and AFM_RAIN=1 rain, for the
            // weather splits.
            let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
            let mut venue = Venue {
                cond: Conditions { crowd: 0.65, ..Conditions::default() },
                wear: [0.0, 0.012],
                ..Venue::default()
            };
            if let Some(y) = env("AFM_YEAR") {
                venue.year = y as i32;
            }
            if env("AFM_RAIN").is_some() {
                venue.cond.rain = true;
            }
            if let Some(w) = env("AFM_WIND") {
                venue.cond.wind = w;
                venue.cond.wind_along = ((g as f64 * 0.618_034) % 1.0) * 2.0 - 1.0;
            }
            // AFM_TEMP the kickoff temperature in F (engine gaps item 14's
            // cold run; the default is 60).
            if let Some(t) = env("AFM_TEMP") {
                venue.cond.temperature = t;
            }
            // AFM_PLAYOFF=1: a playoff game (its stakes for the sideline's
            // call, and overtime played out).
            if env("AFM_PLAYOFF").is_some() {
                venue.playoff = true;
            }
            // AFM_BLITZ and AFM_DOUBLES keep each snap's line chart (who the
            // protection gave each rusher at the snap, how long two blockers
            // were on him); the chart only watches, and the replay setup
            // kept with it is dropped.
            venue.keep = std::env::var("AFM_BLITZ").is_ok() || std::env::var("AFM_DOUBLES").is_ok();
            let seed = seed as u64 * 1_000_003 + g as u64;
            let mut r = match book {
                Some((b, y)) => afm_engine::game::quick_game_book(&teams[h], &teams[a], b, y, seed, venue, false),
                None => quick_game_in(home, &teams[a], level, seed, Default::default(), venue),
            };
            r.replay = None;
            // AFM_LINES_ONLY=1 keeps only the box score and the players'
            // lines (a whole state's season of high school games, audit item
            // 7: the plays of 140,000 games don't fit in memory), so only
            // the season reads mean anything.
            if std::env::var("AFM_LINES_ONLY").is_ok() {
                r.stats.plays = Vec::new();
                r.log = Vec::new();
                r.decisions = Vec::new();
                r.frames = Vec::new();
            }
            r
        })
        .collect();
    let secs = t0.elapsed().as_secs_f64();
    // AFM_SEASONS=13: each team's games in seasons of that many, in order,
    // and the season lines they give, a year being one season of every
    // team (audit items 1, 5 and 8: the world's thousand-yard backs and
    // receivers, its rushing leader).
    if let Some(len) = std::env::var("AFM_SEASONS").ok().and_then(|v| v.parse::<usize>().ok()) {
        use afm_engine::positions::Position as P;
        use std::collections::{BTreeMap, HashMap};
        let pos: HashMap<u32, P> = teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
        // Each team's games this season, its seasons done and its lines:
        // [rushing yards, carries, receiving yards, catches, passing yards,
        // passing touchdowns, interceptions thrown, rushing and receiving
        // touchdowns, tackles, sacks, tackles for loss, interceptions].
        type Lines = BTreeMap<u32, [f64; 15]>;
        let mut cur: HashMap<usize, (usize, usize, Lines)> = HashMap::new();
        let mut done: Vec<(usize, Lines)> = Vec::new();
        for (g, r) in results.iter().enumerate() {
            let (h, a) = pair(g);
            for (k, ti) in [h, a].into_iter().enumerate() {
                let e = cur.entry(ti).or_default();
                for (id, l) in r.stats.players[k].iter() {
                    let v = e.2.entry(*id).or_default();
                    v[0] += l.rush_yds;
                    v[1] += l.rush as f64;
                    v[2] += l.rec_yds;
                    v[3] += l.rec as f64;
                    v[4] += l.pass_yds;
                    v[5] += l.pass_td as f64;
                    v[6] += l.int as f64;
                    v[7] += l.rush_td as f64;
                    v[8] += l.rec_td as f64;
                    v[9] += (l.tackles + l.assists) as f64;
                    v[10] += l.sacks;
                    v[11] += l.tfl;
                    v[12] += l.ints as f64;
                    v[13] += l.targets as f64;
                    v[14] += l.routes as f64;
                }
                e.0 += 1;
                if e.0 == len {
                    done.push((e.1, std::mem::take(&mut e.2)));
                    e.0 = 0;
                    e.1 += 1;
                }
            }
        }
        let years = done.iter().map(|d| d.0 + 1).max().unwrap_or(0);
        // Only years every team finished.
        let full: Vec<usize> =
            (0..years).filter(|&y| done.iter().filter(|d| d.0 == y).count() == teams.len()).collect();
        let lines = |y: usize| done.iter().filter(move |d| d.0 == y).flat_map(|d| d.1.iter());
        let ny = full.len().max(1) as f64;
        let count = |f: &dyn Fn(&u32, &[f64; 15]) -> bool| {
            full.iter().map(|&y| lines(y).filter(|(id, v)| f(id, v)).count()).sum::<usize>() as f64 / ny
        };
        let is = |id: &u32, p: P| pos.get(id) == Some(&p);
        let lead_rush = full.iter().map(|&y| lines(y).map(|(_, v)| v[0]).fold(0.0, f64::max)).sum::<f64>() / ny;
        let lead_rec = full.iter().map(|&y| lines(y).map(|(_, v)| v[2]).fold(0.0, f64::max)).sum::<f64>() / ny;
        let pct = |mut v: Vec<f64>, q: f64| {
            v.sort_by(|a, b| a.same_cmp(b));
            if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f64 * q).round() as usize] }
        };
        let backs: Vec<f64> = full
            .iter()
            .flat_map(|&y| lines(y).filter(|(id, v)| is(id, P::RB) && v[1] >= 100.0).map(|(_, v)| v[0] / v[1]))
            .collect();
        let recv: Vec<f64> = full
            .iter()
            .flat_map(|&y| {
                lines(y).filter(|(id, v)| (is(id, P::WR) || is(id, P::TE)) && v[3] >= 25.0).map(|(_, v)| v[2])
            })
            .collect();
        println!(
            "seasons of {len} games: {} years of {} teams | 1,000-yard rushers a year {:.1} (backs {:.1}), 2,000-yard {:.2}, the rushing leader {:.0} | backs with 100+ carries: median {:.2} a carry, 10th percentile {:.2} | 1,000-yard receivers a year {:.1}; with 25+ catches 90th percentile {:.0}, 99th {:.0}; the receiving leader {:.0}",
            full.len(),
            teams.len(),
            count(&|_, v| v[0] >= 1000.0),
            count(&|id, v| is(id, P::RB) && v[0] >= 1000.0),
            count(&|_, v| v[0] >= 2000.0),
            lead_rush,
            pct(backs.clone(), 0.5),
            pct(backs, 0.1),
            count(&|_, v| v[2] >= 1000.0),
            pct(recv.clone(), 0.9),
            pct(recv, 0.99),
            lead_rec,
        );
        // How a team's catches spread between its men (audit item 8): each
        // team season's men ranked by their targets and, apart, by their
        // receiving yards, each rank's share of the team's and of its top
        // five's (the fair read here, where the same starters play every
        // game and nobody's backup catches a ball), the groups' shares, the
        // position of its most targeted man and the top man's share at the
        // 10th, 50th and 90th percentiles, against cfbfastR's FBS and
        // nflverse's NFL 2022-24 (`receiver_shares.json`).
        {
            let real: Value =
                serde_json::from_str(include_str!("../../../../data/real-world/receiver_shares.json")).unwrap();
            let real = &real[if level == Level::NFL { "nfl" } else { "fbs" }];
            let real_list = |k: &str| {
                real[k].as_array().map_or(String::new(), |a| {
                    a.iter().map(|x| format!("{:.1}", x.as_f64().unwrap_or(0.0))).collect::<Vec<_>>().join(" / ")
                })
            };
            let real_of = |path: &[&str]| path.iter().fold(real, |v, k| &v[*k]).as_f64().unwrap_or(0.0);
            // [targets, yards] by rank of the team, by rank of the top five,
            // by group; the most targeted man's group; the top man's shares.
            let mut rank = [[0.0f64; 5]; 2];
            let mut rank5 = [[0.0f64; 5]; 2];
            let mut group = [[0.0f64; 3]; 2];
            let mut first = [0.0f64; 4];
            let mut tops: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
            let mut n = 0.0f64;
            let kind = |id: &u32| match pos.get(id) {
                Some(P::WR) => 0,
                Some(P::TE) => 1,
                Some(P::RB) => 2,
                _ => 3,
            };
            for d in done.iter().filter(|d| full.contains(&d.0)) {
                if d.1.values().map(|v| v[13]).sum::<f64>() < 150.0 {
                    continue;
                }
                for (w, col) in [13usize, 2].into_iter().enumerate() {
                    let mut men: Vec<(f64, u32)> = d.1.iter().map(|(id, v)| (v[col], *id)).collect();
                    men.sort_by(|a, b| b.0.same_cmp(&a.0));
                    let all: f64 = men.iter().map(|x| x.0).sum::<f64>().max(1.0);
                    let top5: f64 = men.iter().take(5).map(|x| x.0).sum::<f64>().max(1.0);
                    for k in 0..5 {
                        let x = men.get(k).map_or(0.0, |m| m.0);
                        rank[w][k] += x / all;
                        rank5[w][k] += x / top5;
                    }
                    for (x, id) in &men {
                        if kind(id) < 3 {
                            group[w][kind(id)] += x / all;
                        }
                    }
                    tops[w].push(men.first().map_or(0.0, |m| m.0) / all);
                    if w == 0 {
                        first[men.first().map_or(3, |m| kind(&m.1))] += 1.0;
                    }
                }
                n += 1.0;
            }
            let n = n.max(1.0);
            let pc = |a: &[f64]| a.iter().map(|x| format!("{:.1}", 100.0 * x / n)).collect::<Vec<_>>().join(" / ");
            for (w, (word, key)) in [("targets", "targets"), ("receiving yards", "yards")].into_iter().enumerate() {
                println!(
                    "a team's {word} by rank {} (real {}) | of its top five {} (real {}) | the top man's share 10th / 50th / 90th percentile {:.1} / {:.1} / {:.1} (real {:.1} / {:.1} / {:.1}) | receivers / tight ends / backs {} (real {:.1} / {:.1} / {:.1})",
                    pc(&rank[w]),
                    real_list(&format!("{key}_by_rank")),
                    pc(&rank5[w]),
                    real_list(&format!("{key}_top5")),
                    100.0 * pct(tops[w].clone(), 0.1),
                    100.0 * pct(tops[w].clone(), 0.5),
                    100.0 * pct(tops[w].clone(), 0.9),
                    real_of(&["top_share", key, "p10"]),
                    real_of(&["top_share", key, "p50"]),
                    real_of(&["top_share", key, "p90"]),
                    pc(&group[w]),
                    real_of(&["groups", key, "WR"]),
                    real_of(&["groups", key, "TE"]),
                    real_of(&["groups", key, "RB"]),
                );
            }
            println!(
                "its most targeted man a receiver / tight end / back {} (real {:.0} / {:.0} / {:.0})",
                first[..3].iter().map(|x| format!("{:.0}", 100.0 * x / n)).collect::<Vec<_>>().join(" / "),
                real_of(&["first", "WR"]),
                real_of(&["first", "TE"]),
                real_of(&["first", "RB"]),
            );
            // Who the catches go to: each team's receivers, tight ends and
            // backs with 50+ routes, ranked as receivers on one scale (the
            // feed's ratings about the level's typical wide receiver,
            // `receiving_ability`): their share of the team's targets,
            // targets a route, how far apart they read and their groups.
            let edge: HashMap<u32, f64> = teams
                .iter()
                .flat_map(|t| {
                    t.players.iter().map(|p| (p.id, afm_engine::game::scrimmage::receiving_ability(level, p)))
                })
                .collect();
            let mut tg = [0.0f64; 5];
            let mut rt = [0.0f64; 5];
            let mut gap = [0.0f64; 4];
            let mut kinds = [[0.0f64; 3]; 5];
            let mut m = 0.0f64;
            for d in done.iter().filter(|d| full.contains(&d.0)) {
                let mut men: Vec<(f64, &[f64; 15], usize)> =
                    d.1.iter()
                        .filter(|(_, v)| v[14] >= 50.0)
                        .filter_map(|(id, v)| {
                            let k = match pos.get(id)? {
                                P::WR => 0,
                                P::TE => 1,
                                P::RB => 2,
                                _ => return None,
                            };
                            Some((edge.get(id).copied().unwrap_or(0.0), v, k))
                        })
                        .collect();
                if men.len() < 5 {
                    continue;
                }
                men.sort_by(|a, b| b.0.same_cmp(&a.0));
                let all: f64 = d.1.values().map(|v| v[13]).sum::<f64>().max(1.0);
                for k in 0..5 {
                    tg[k] += men[k].1[13] / all;
                    rt[k] += men[k].1[13] / men[k].1[14].max(1.0);
                    kinds[k][men[k].2] += 1.0;
                }
                for k in 0..4 {
                    gap[k] += men[k].0 - men[k + 1].0;
                }
                m += 1.0;
            }
            let m = m.max(1.0);
            let row = |a: &[f64]| a.iter().map(|x| format!("{:.3}", x / m)).collect::<Vec<_>>().join(" / ");
            println!(
                "by receiving read, best to 5th (men with 50+ routes): share of targets {} | targets a route {} | points between them {} | WR/TE/RB {}",
                row(&tg),
                row(&rt),
                row(&gap),
                kinds
                    .iter()
                    .map(|k| format!("{:.0}/{:.0}/{:.0}", 100.0 * k[0] / m, 100.0 * k[1] / m, 100.0 * k[2] / m))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        // The year's leaders and the men at the top of each line (audit item
        // 7: a high school season's national leaders, as MaxPreps keeps
        // them): the best, the 10th best and the 100th best season a year.
        let tops = |k: usize| {
            let mut out = [0.0f64; 3];
            for &y in &full {
                let mut v: Vec<f64> = lines(y).map(|(_, x)| x[k]).collect();
                v.sort_by(|a, b| b.same_cmp(a));
                for (o, i) in out.iter_mut().zip([0usize, 9, 99]) {
                    *o += v.get(i).copied().unwrap_or(0.0) / ny;
                }
            }
            format!("{:.0} / {:.0} / {:.0}", out[0], out[1], out[2])
        };
        println!(
            "season leaders a year (1st / 10th / 100th): passing yards {} | receiving yards {} | rushing yards {} | sacks {} | tackles for loss {} | interceptions {} | 1,500-yard receivers {:.1}, 4,000-yard passers {:.1}",
            tops(4),
            tops(2),
            tops(0),
            tops(10),
            tops(11),
            tops(12),
            count(&|_, v| v[2] >= 1500.0),
            count(&|_, v| v[4] >= 4000.0),
        );
        // The Heisman voters' read of each line alone (item 5; no team,
        // hype or region), as `world::award_vote` reads it: the season over
        // a typical starter's in the same points at every position. The
        // kinds of each year's top read and top five.
        let (mut top, mut five) = ([0.0f64; 4], [0.0f64; 4]);
        for &y in &full {
            let seasons: Vec<(P, f64)> = lines(y)
                .filter_map(|(id, v)| {
                    let p = *pos.get(id)?;
                    award_vote::pool(p)?;
                    let scrim = (v[0] + v[2]) / 10.0 + 6.0 * (v[7] + v[8]);
                    let pass = v[4] / 20.0 + 4.0 * v[5] - 3.0 * v[6];
                    let tackles = if matches!(p, P::CB | P::S) { 0.5 * v[9] } else { v[9] };
                    let def = tackles + 6.0 * v[10] + 4.0 * v[11] + 10.0 * v[12];
                    Some((p, if award_vote::pool(p) >= Some(3) { def } else { pass + scrim }))
                })
                .collect();
            let read = award_vote::heisman_reads(&seasons, teams.len());
            let mut reads: Vec<(usize, f64)> =
                seasons.iter().zip(read).filter_map(|(s, r)| Some((award_vote::pool(s.0)?.min(3), r))).collect();
            reads.sort_by(|a, b| b.1.same_cmp(&a.1));
            for (i, r) in reads.iter().take(5).enumerate() {
                five[r.0] += 1.0 / (5.0 * ny);
                if i == 0 {
                    top[r.0] += 1.0 / ny;
                }
            }
        }
        println!(
            "the Heisman voters' read alone: the top read QB {:.0}%, back {:.0}%, receiver {:.0}%, defender {:.0}% | the top five QB {:.0}%, back {:.0}%, receiver {:.0}%, defender {:.0}%",
            100.0 * top[0],
            100.0 * top[1],
            100.0 * top[2],
            100.0 * top[3],
            100.0 * five[0],
            100.0 * five[1],
            100.0 * five[2],
            100.0 * five[3],
        );
    }
    // AFM_AWARDS=17: the NFL's voters on seasons of that many games (audit
    // item 5): the MVP and the players of the year as `world::award_vote`
    // reads them, by position, with the MVPs' cases.
    if let Some(len) = std::env::var("AFM_AWARDS").ok().and_then(|v| v.parse::<usize>().ok()) {
        let pairs: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        awards_read(&results, &teams, &pairs, len);
    }
    // AFM_DEFENDERS=13: the defenders' season lines in seasons of that many
    // games (audit item 3: the sack, tackle-for-loss and tackle leaders).
    if let Some(len) = std::env::var("AFM_DEFENDERS").ok().and_then(|v| v.parse::<usize>().ok()) {
        let pairs: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        defenders_read(&results, &teams, &pairs, len, level);
    }
    // AFM_BLITZ=1: the blitz by how many came, who came and who picked him up.
    if std::env::var("AFM_BLITZ").is_ok() {
        let pairs: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        blitz_read(&results, &teams, &pairs);
    }
    // AFM_PACKAGE=1: sacks by the backs on the field and the down, and the
    // front that rushes (the nickel and dime sacks lane).
    if std::env::var("AFM_PACKAGE").is_ok() {
        let pairs: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        package_read(&results, &teams, &pairs, level);
    }
    // AFM_RUSH=1: the four-man rush by the clock (lane D1).
    if std::env::var("AFM_RUSH").is_ok() {
        rush_clock_read(&results);
    }
    // AFM_QBPRESS=1: each passer's play under pressure against his play in
    // a clean pocket (the QB under pressure lane).
    if std::env::var("AFM_QBPRESS").is_ok() {
        qb_press_read(&results, &teams, level);
    }
    // AFM_DOUBLES=1: double teams on the pass rush and the plan's star.
    if std::env::var("AFM_DOUBLES").is_ok() {
        let pairs: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        doubles_read(&results, &teams, &pairs);
    }
    // AFM_QBRUN=1: who carries the ball, the quarterbacks' runs and
    // scrambles above all, by team and by scheme.
    if std::env::var("AFM_QBRUN").is_ok() {
        let pairs: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        qb_runs_read(&results, &teams, &pairs, level);
    }
    // Snap shares (topic: depth and rotation): starters' share of their
    // side's snaps by position, and the lead back's share of the backs'
    // carries, against real bands (proposed, not confirmed; see
    // data/real-world/README.md).
    {
        use afm_engine::positions::Position as P;
        let groups: [(P, usize, &str); 11] = [
            (P::QB, 1, "0.97-1.00"),
            (P::RB, 1, "0.55-0.70"),
            (P::WR, 3, "0.75-0.90"),
            (P::TE, 1, "0.70-0.85"),
            (P::OT, 2, "0.95-1.00"),
            (P::IOL, 3, "0.95-1.00"),
            (P::EDGE, 2, "0.65-0.85"),
            (P::DT, 2, "0.55-0.75"),
            (P::LB, 2, "0.80-0.98"),
            (P::CB, 2, "0.90-1.00"),
            (P::S, 2, "0.90-1.00"),
        ];
        let mut share = vec![0.0f64; groups.len()];
        // The line's men by rank (item 29): each rank's share of his side's
        // snaps, ranks 1-4, and the men on 10% or more.
        let mut ranks = [[0.0f64; 5]; 2];
        let mut carry = [0.0f64; 2];
        let mut nt = 0.0;
        // Sacks and tackles for loss by player over all a team's games.
        let mut rush: Vec<std::collections::BTreeMap<u32, (f64, f64)>> = vec![Default::default(); teams.len()];
        for (g, r) in results.iter().enumerate() {
            let (h, a) = pair(g);
            for (k, ti) in [h, a].into_iter().enumerate() {
                let lines = &r.stats.players[k];
                let team = &teams[ti];
                for (id, l) in lines.iter() {
                    let e = rush[ti].entry(*id).or_default();
                    e.0 += l.sacks;
                    e.1 += l.tfl;
                }
                let off = lines.values().map(|l| l.snaps_off).max().unwrap_or(1).max(1) as f64;
                let def = lines.values().map(|l| l.snaps_def).max().unwrap_or(1).max(1) as f64;
                nt += 1.0;
                for (gi, &(pos, n, _)) in groups.iter().enumerate() {
                    let defense = matches!(pos, P::EDGE | P::DT | P::LB | P::CB | P::S);
                    let mut v: Vec<f64> = team
                        .players
                        .iter()
                        .filter(|p| p.position == pos)
                        .filter_map(|p| lines.get(&p.id))
                        .map(|l| if defense { l.snaps_def } else { l.snaps_off } as f64)
                        .collect();
                    v.sort_by(|x, y| y.same_cmp(x));
                    let top: f64 = v.iter().take(n).sum();
                    share[gi] += top / (n as f64 * if defense { def } else { off });
                    if let Some(r) = match pos {
                        P::DT => Some(0),
                        P::EDGE => Some(1),
                        _ => None,
                    } {
                        for (k, x) in v.iter().take(4).enumerate() {
                            ranks[r][k] += x / def;
                        }
                        ranks[r][4] += v.iter().filter(|&&x| x / def >= 0.1).count() as f64;
                    }
                }
                let mut c: Vec<f64> = team
                    .players
                    .iter()
                    .filter(|p| p.position == P::RB)
                    .filter_map(|p| lines.get(&p.id))
                    .map(|l| l.rush as f64)
                    .collect();
                c.sort_by(|x, y| y.same_cmp(x));
                carry[0] += c.first().copied().unwrap_or(0.0);
                carry[1] += c.iter().sum::<f64>();
            }
        }
        if std::env::var("AFM_SNAPS").is_ok() {
            println!("starters' share of snaps (real band)");
            for (gi, &(pos, n, real)) in groups.iter().enumerate() {
                println!("  {:?} x{n}  {:.2}  ({real})", pos, share[gi] / nt);
            }
            // Real: nflverse snap counts 2021-25, a team game, PFR labels
            // (engine_targets.json, snap_shares): interior is DT and NT, so
            // a 3-4 end listed DE counts with the edges.
            for (r, name, real) in
                [(0, "DT", "0.68 0.50 0.31 0.16, 3.47 on 10%+"), (1, "EDGE", "0.67 0.45 0.26 0.13, 3.21 on 10%+")]
            {
                let x = ranks[r].map(|v| v / nt);
                println!(
                    "  {name} by rank  {:.2} {:.2} {:.2} {:.2}, {:.2} on 10%+  (real {real})",
                    x[0], x[1], x[2], x[3], x[4]
                );
            }
            println!(
                "  lead back's share of RB carries  {:.2}  (real NFL game 0.70, p10 0.50, p90 0.92)",
                carry[0] / carry[1].max(1.0)
            );
            let top = |f: &dyn Fn(&(f64, f64)) -> f64| {
                let v: Vec<f64> = rush
                    .iter()
                    .filter(|m| !m.is_empty())
                    .map(|m| {
                        let all: f64 = m.values().map(f).sum();
                        m.values().map(f).fold(0.0, f64::max) / all.max(1.0)
                    })
                    .collect();
                v.iter().sum::<f64>() / v.len().max(1) as f64
            };
            println!("  top man's share of team sacks  {:.2}  (about 0.25-0.35)", top(&|x| x.0));
            println!("  top man's share of team TFL    {:.2}  (about 0.20-0.30)", top(&|x| x.1));
        }
    }
    if pbp {
        // AFM_PBP_GAMES=n prints the first n games' play-by-play, each under
        // its own "Game" line (the scheme sequencing research reads them).
        let shown: usize = std::env::var("AFM_PBP_GAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        for (g, r) in results.iter().take(shown.max(1)).enumerate() {
            if shown > 1 {
                println!("Game {g}");
            }
            for p in &r.stats.plays {
                println!(
                    "Q{} {:>5.0} {:?} {} {}&{:.0} at {:.0} | {:?} {} | {} | {:+.1} yds air {:.0} ttt {:.1} EPA {:+.2} | {}",
                    p.quarter,
                    p.clock,
                    p.score,
                    p.offense,
                    p.down,
                    p.togo,
                    p.yardline_100,
                    p.kind,
                    p.call,
                    p.defense_call,
                    p.yards,
                    p.air_yards,
                    p.time_to_throw,
                    p.epa,
                    p.why
                );
            }
            println!("Final {:?}", r.stats.score);
        }
    }
    let n = (games * 2) as f64;
    let mut m = std::collections::BTreeMap::<&str, f64>::new();
    // The book the games play under (AFM_YEAR), for the kickoff's line and
    // its fair catch (engine gaps item 19).
    let ko_book = match book {
        Some((b, y)) => afm_engine::game::Rules::for_book(b, y),
        None => afm_engine::game::Rules::for_year(
            level,
            std::env::var("AFM_YEAR").ok().and_then(|v| v.parse::<f64>().ok()).map_or(0, |y| y as i32),
            false,
        ),
    };
    let mut fg = [[0.0f64; 2]; 4];
    let mut ay = [[0.0f64; 6]; 4];
    // The burner proof: [his teammates' catches under 10 air yards, their
    // yards after those catches, his own targets, his catches, his yards,
    // two-high snaps, coverage snaps].
    let mut bp = [0.0f64; 7];
    let mut by_cov = [[0.0f64; 3]; 2];
    let pos_of: std::collections::HashMap<u32, afm_engine::positions::Position> =
        teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    let mut tgt_pos = [0.0f64; 4];
    // First tackles on runs by line, linebackers and backs: [runs, yards].
    let mut first_tackle = [[0.0f64; 2]; 3];
    // Seconds between snaps: [running, stopped] x [normal, late, two-minute] x [seconds, plays].
    let mut between = [[[0.0f64; 2]; 3]; 2];
    // Stopped-clock snaps by why the clock stopped: [incomplete, out of
    // bounds, penalty, touchdown] x [normal, late, two-minute] x [seconds, plays].
    let mut stop_why = [[[0.0f64; 2]; 3]; 4];
    // Designed runs by where they crossed the line (outside the tackles,
    // the real "end" gap, against inside) and by the call: [runs, yards].
    let mut run_dir = [[0.0f64; 2]; 4];
    let mut emergencies = 0.0;
    // Targets by route group: [targets, catches, yards].
    let mut by_route = [[0.0f64; 5]; ROUTE_GROUPS.len()];
    let mut run_b = [0.0f64; 6];
    let mut cov_runs = std::collections::BTreeMap::<String, [f64; 5]>::new();
    // Passing by the coverage called: [dropbacks, dropback EPA, sacks,
    // targets, target EPA, completions].
    let mut cov_pass = std::collections::BTreeMap::<String, [f64; 6]>::new();
    // Dropbacks by shell (one-high with Cover 0, two-high) and situation
    // (mid, second or later and 8+ to go, 2 or less to go): [dropbacks, EPA,
    // yards, 20+ gains, sacks].
    let mut by_shell = [[[0.0f64; 5]; 3]; 2];
    // With AFM_SHELL: by shell [dropbacks, throws, completions, air yards,
    // yards after catches, throws 20+ in the air, 20+ gains off a 20+ throw,
    // 20+ gains off a shorter one, scrambles, 20+ scrambles, interceptions].
    let mut shell_more = [[0.0f64; 11]; 2];
    // With AFM_SHELL, by coverage as FTN charts it (Tampa 2 with Cover 2,
    // Cover 3 match with Cover 3, Cover 1 robber with Cover 1):
    // [dropbacks, throws, completions, air yards, throws 20+ in the air,
    // 20+ gains, EPA, separation on 20+ throws].
    let mut cov_more = std::collections::BTreeMap::<&'static str, [f64; 8]>::new();
    // Go, fade and seam balls by the same coverages: [throws, air yards,
    // time to throw, completions, breakups, picks].
    let mut goes = std::collections::BTreeMap::<&'static str, [f64; 6]>::new();
    let mut cov_route = std::collections::BTreeMap::<(String, usize), [f64; 3]>::new();
    let mut by_box = [[0.0f64; 2]; 3];
    let mut pts = Vec::new();
    let mut close = 0.0;
    let mut injuries = 0.0;
    for r in &results {
        let s = &r.stats;
        injuries += r.injuries.iter().filter(|i| i.1.weeks >= 1.0).count() as f64;
        pts.push(s.score[0] as f64);
        pts.push(s.score[1] as f64);
        if (s.score[0] - s.score[1]).abs() <= 8 {
            close += 1.0;
        }
        for t in &s.team {
            *m.entry("points").or_default() += t.points as f64;
            *m.entry("plays").or_default() += t.plays as f64;
            *m.entry("att").or_default() += t.att as f64;
            *m.entry("cmp").or_default() += t.cmp as f64;
            *m.entry("pass_yards").or_default() += t.pass_yards;
            *m.entry("carries").or_default() += t.carries as f64;
            *m.entry("rush_yards").or_default() += t.rush_yards;
            *m.entry("sacks").or_default() += t.sacks as f64;
            *m.entry("int").or_default() += t.ints as f64;
            *m.entry("fumbles_lost").or_default() += t.fumbles_lost as f64;
            *m.entry("penalties").or_default() += t.penalties as f64;
            *m.entry("penalty_yards").or_default() += t.penalty_yds;
            *m.entry("third").or_default() += t.third_att as f64;
            *m.entry("third_conv").or_default() += t.third_conv as f64;
            *m.entry("fourth_go").or_default() += t.fourth_att as f64;
            *m.entry("fourth_conv").or_default() += t.fourth_conv as f64;
            *m.entry("dropbacks").or_default() += t.dropbacks as f64;
            *m.entry("punts").or_default() += t.punts as f64;
            *m.entry("explosive").or_default() += t.explosive as f64;
            *m.entry("pressures").or_default() += t.pressures as f64;
            *m.entry("first_downs").or_default() += t.first_downs as f64;
        }
        // Game clock used from one snap to the next, after a play that kept it running.
        for w in s.plays.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if a.quarter == b.quarter
                && matches!(a.kind, PlayType::Run)
                && !a.first_down
                && !a.touchdown
                && !a.turnover
                && !a.out_of_bounds
                && a.penalties.is_empty()
                && matches!(b.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble)
            {
                *m.entry("run_gap_n").or_default() += 1.0;
                *m.entry("run_gap").or_default() += a.clock - b.clock;
                if a.quarter == 1 || a.quarter == 3 {
                    *m.entry("run_gap_q13_n").or_default() += 1.0;
                    *m.entry("run_gap_q13").or_default() += a.clock - b.clock;
                }
            }
        }
        // Fourth-quarter passes and runs by the offense's lead after three
        // quarters, as the world log keys them (`garbage_time.json`).
        if let Some(q4) =
            s.plays.iter().find(|p| p.quarter >= 4).map(|p| [p.score[0] - p.score[1], p.score[1] - p.score[0]])
        {
            for p in s.plays.iter().filter(|p| p.quarter == 4) {
                let pass = matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
                if !pass && p.kind != PlayType::Run {
                    continue;
                }
                let (n, k) = match q4[p.offense.min(1)] {
                    l if l >= 28 => ("q4_lead28", "q4_lead28_pass"),
                    l if (1..=14).contains(&l) => ("q4_lead14", "q4_lead14_pass"),
                    _ => continue,
                };
                *m.entry(n).or_default() += 1.0;
                *m.entry(k).or_default() += pass as u8 as f64;
            }
        }
        // Home and road offenses (the home side is team 0).
        for p in s.plays.iter().filter(|p| !p.nullified) {
            let home = p.offense == 0;
            let key = |h: &'static str, r: &'static str| if home { h } else { r };
            match p.kind {
                PlayType::Pass => {
                    *m.entry(key("ha_att_h", "ha_att_r")).or_default() += 1.0;
                    *m.entry(key("ha_cmp_h", "ha_cmp_r")).or_default() += p.complete as u8 as f64;
                    *m.entry(key("ha_pyds_h", "ha_pyds_r")).or_default() += if p.complete { p.yards } else { 0.0 };
                }
                PlayType::Sack => *m.entry(key("ha_sack_h", "ha_sack_r")).or_default() += 1.0,
                PlayType::Run => {
                    *m.entry(key("ha_car_h", "ha_car_r")).or_default() += 1.0;
                    *m.entry(key("ha_ryds_h", "ha_ryds_r")).or_default() += p.yards;
                }
                _ => {}
            }
        }
        // Fourth downs: the real go rate at the engine's own fourth downs,
        // so a gap in tries can be told apart from a gap in the downs faced.
        for p in s.plays.iter().filter(|p| p.down == 4 && !p.nullified) {
            let go = matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble);
            if !go && !matches!(p.kind, PlayType::Punt | PlayType::FieldGoal) {
                continue;
            }
            let o = p.offense.min(1);
            let diff = p.score[o] - p.score[1 - o];
            let left = p.clock + if p.quarter % 2 == 1 { ko_book.quarter } else { 0.0 };
            *m.entry("fourth_n").or_default() += 1.0;
            *m.entry("fourth_n_go").or_default() += go as u8 as f64;
            *m.entry("fourth_table").or_default() += afm_engine::game::tables::real_fourth_go_share(
                p.togo,
                p.yardline_100,
                diff,
                p.quarter,
                left,
                1.5,
                level != Level::NFL,
            );
        }
        // Drives: a new one starts when the offense changes.
        let mut last: Option<usize> = None;
        let (mut in_rz, mut rz_td) = (false, false);
        // The game's last drive has no next one to close it.
        let end = s.plays.iter().rposition(|p| {
            matches!(
                p.kind,
                PlayType::Run
                    | PlayType::Pass
                    | PlayType::Sack
                    | PlayType::Scramble
                    | PlayType::Punt
                    | PlayType::FieldGoal
            )
        });
        for (at, p) in s.plays.iter().enumerate() {
            if matches!(
                p.kind,
                PlayType::Run
                    | PlayType::Pass
                    | PlayType::Sack
                    | PlayType::Scramble
                    | PlayType::Punt
                    | PlayType::FieldGoal
            ) {
                if last != Some(p.offense) {
                    if in_rz {
                        *m.entry("rz").or_default() += 1.0;
                        *m.entry("rz_td").or_default() += rz_td as u8 as f64;
                    }
                    in_rz = false;
                    rz_td = false;
                    *m.entry("drives").or_default() += 1.0;
                    *m.entry("drive_start").or_default() += p.yardline_100;
                    if p.yardline_100 <= 50.0 {
                        *m.entry("short_fields").or_default() += 1.0;
                    }
                }
                last = Some(p.offense);
                if p.yardline_100 <= 20.0 {
                    in_rz = true;
                }
                if p.touchdown && !p.turnover && in_rz {
                    rz_td = true;
                }
                if end == Some(at) && in_rz {
                    *m.entry("rz").or_default() += 1.0;
                    *m.entry("rz_td").or_default() += rz_td as u8 as f64;
                }
            }
            emergencies += p.emergency as u8 as f64;
            let dropback = matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
            if dropback {
                let cv = p.defense_call.split(',').next().unwrap_or("").to_string();
                let two = matches!(cv.as_str(), "Cover 2" | "Tampa 2" | "Cover 4" | "2-man" | "Cover 6");
                let sit = if p.down >= 2 && p.togo >= 8.0 {
                    1
                } else if p.togo <= 2.0 {
                    2
                } else {
                    0
                };
                let e = &mut by_shell[two as usize][sit];
                e[0] += 1.0;
                e[1] += p.epa;
                e[2] += p.yards;
                e[3] += (p.yards >= 20.0) as u8 as f64;
                e[4] += (p.kind == PlayType::Sack) as u8 as f64;
                let e = &mut shell_more[two as usize];
                e[0] += 1.0;
                if p.kind == PlayType::Pass && !p.throw_away {
                    e[1] += 1.0;
                    e[2] += p.complete as u8 as f64;
                    e[3] += p.air_yards;
                    e[4] += if p.complete { p.yac } else { 0.0 };
                    e[5] += (p.air_yards >= 20.0) as u8 as f64;
                    e[6] += (p.air_yards >= 20.0 && p.yards >= 20.0) as u8 as f64;
                    e[7] += (p.air_yards < 20.0 && p.yards >= 20.0) as u8 as f64;
                    e[10] += p.interception as u8 as f64;
                }
                if p.kind == PlayType::Scramble {
                    e[8] += 1.0;
                    e[9] += (p.yards >= 20.0) as u8 as f64;
                }
                let ftn = match cv.as_str() {
                    "Cover 0" => Some("COVER_0"),
                    "Cover 1" | "Cover 1 robber" => Some("COVER_1"),
                    "Cover 2" | "Tampa 2" => Some("COVER_2"),
                    "2-man" => Some("2_MAN"),
                    "Cover 3" | "Cover 3 match" => Some("COVER_3"),
                    "Cover 4" => Some("COVER_4"),
                    "Cover 6" => Some("COVER_6"),
                    _ => None,
                };
                if let Some(k) = ftn {
                    let e = cov_more.entry(k).or_insert([0.0; 8]);
                    e[0] += 1.0;
                    e[5] += (p.yards >= 20.0) as u8 as f64;
                    e[6] += p.epa;
                    if p.kind == PlayType::Pass && !p.throw_away {
                        e[1] += 1.0;
                        e[2] += p.complete as u8 as f64;
                        e[3] += p.air_yards;
                        e[4] += (p.air_yards >= 20.0) as u8 as f64;
                        e[7] += if p.air_yards >= 20.0 { p.separation } else { 0.0 };
                        if matches!(p.route, "go" | "fade" | "seam") {
                            let e = goes.entry(k).or_insert([0.0; 6]);
                            e[0] += 1.0;
                            e[1] += p.air_yards;
                            e[2] += p.time_to_throw;
                            e[3] += p.complete as u8 as f64;
                            e[4] += (p.pbu.is_some() && !p.interception) as u8 as f64;
                            e[5] += p.interception as u8 as f64;
                        }
                    }
                }
                let e = cov_pass.entry(cv).or_insert([0.0; 6]);
                e[0] += 1.0;
                e[1] += p.epa;
                e[2] += (p.kind == PlayType::Sack) as u8 as f64;
                if p.kind == PlayType::Pass {
                    e[3] += 1.0;
                    e[4] += p.epa;
                    e[5] += p.complete as u8 as f64;
                }
            }
            if (dropback || p.kind == PlayType::Run)
                && p.down == 1
                && p.quarter <= 3
                && (p.score[0] - p.score[1]).abs() <= 8
            {
                *m.entry("neutral_plays").or_default() += 1.0;
                *m.entry("neutral_pass").or_default() += dropback as u8 as f64;
            }
            if p.kind == PlayType::Run {
                // Whole yards, as real spots are written (YAC below too).
                let y = p.yards.round();
                let b = if y <= 0.0 {
                    "run<=0"
                } else if y < 4.0 {
                    "run1-3"
                } else if y < 7.0 {
                    "run4-6"
                } else if y < 10.0 {
                    "run7-9"
                } else if y < 20.0 {
                    "run10-19"
                } else if y < 40.0 {
                    "run20-39"
                } else {
                    "run40+"
                };
                *m.entry(b).or_default() += 1.0;
                *m.entry("runs_all").or_default() += 1.0;
            }
            if p.kind == PlayType::FieldGoal {
                *m.entry("fg_att").or_default() += 1.0;
            }
            if p.touchdown && matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Scramble) && p.yards >= 40.0 {
                *m.entry("long_td").or_default() += 1.0;
                *m.entry(if p.kind == PlayType::Run { "long_td_run" } else { "long_td_pass" }).or_default() += 1.0;
            }
            if p.kind == PlayType::Kickoff && p.returner.is_some() && p.return_yards != 0.0 {
                *m.entry("kr").or_default() += 1.0;
                *m.entry("kr_yds").or_default() += p.return_yards;
                *m.entry("kr40").or_default() += (p.return_yards >= 40.0) as u8 as f64;
            }
            if p.kind == PlayType::Punt && p.returner.is_some() && p.return_yards != 0.0 {
                *m.entry("pr").or_default() += 1.0;
                *m.entry("pr_yds").or_default() += p.return_yards;
                *m.entry("pr20").or_default() += (p.return_yards >= 20.0) as u8 as f64;
            }
            if matches!(p.kind, PlayType::Kickoff | PlayType::Punt) && p.touchdown {
                *m.entry(if p.kind == PlayType::Kickoff { "return_td_ko" } else { "return_td_punt" }).or_default() +=
                    1.0;
            }
            if p.interception && p.defense_td {
                *m.entry("pick_six").or_default() += 1.0;
            }
        }
        // Seconds of game clock from a run or pass to the next snap, by
        // whether the play stopped the clock, as the nflverse script counts
        // them (`data/real-world/scripts/nfl_situations.py`).
        for pair in s.plays.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let gap = a.clock - b.clock;
            if a.quarter != b.quarter
                || !matches!(a.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble)
                || !(0.0..=60.0).contains(&gap)
            {
                continue;
            }
            let incomplete = a.kind == PlayType::Pass && !a.complete && !a.interception;
            let stopped = incomplete || a.out_of_bounds || a.touchdown || a.penalties.iter().any(|x| x.4);
            let half_left = a.clock + if a.quarter % 2 == 1 { 900.0 } else { 0.0 };
            let tb = if half_left <= 120.0 {
                2
            } else if a.quarter == 4 && half_left <= 420.0 {
                1
            } else {
                0
            };
            let e = &mut between[stopped as usize][tb];
            e[0] += gap;
            e[1] += 1.0;
            if stopped {
                let why = if a.touchdown {
                    3
                } else if a.penalties.iter().any(|x| x.4) {
                    2
                } else if incomplete {
                    0
                } else {
                    1
                };
                let e = &mut stop_why[why][tb];
                e[0] += gap;
                e[1] += 1.0;
            }
        }
        if !burners.is_empty() {
            for p in s.plays.iter().filter(|p| p.kind == PlayType::Pass && !p.nullified && !p.throw_away) {
                let his = p.target.is_some_and(|t| burners.contains(&t));
                if his {
                    bp[2] += 1.0;
                    bp[3] += p.complete as u8 as f64;
                    bp[4] += if p.complete { p.yards } else { 0.0 };
                } else if p.complete && p.air_yards < 10.0 {
                    bp[0] += 1.0;
                    bp[1] += p.yac;
                }
                let d = p.defense_call.to_lowercase();
                bp[5] += ["cover 2", "tampa", "cover 4", "cover 6", "2-man"].iter().any(|c| d.contains(c)) as u8 as f64;
                bp[6] += 1.0;
            }
        }
        // Plays ending out of bounds in normal time (fix list S6.2), as
        // nflverse's out_of_bounds flag counts them.
        for p in &s.plays {
            let half_left = p.clock + if p.quarter % 2 == 1 { 900.0 } else { 0.0 };
            let late = half_left <= 120.0 || (p.quarter == 4 && half_left <= 300.0);
            if late
                || p.nullified
                || !matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble)
            {
                continue;
            }
            let oob = p.out_of_bounds as u8 as f64;
            *m.entry("oob_n").or_default() += 1.0;
            *m.entry("oob").or_default() += oob;
            if p.kind == PlayType::Pass && p.complete {
                *m.entry("oob_cmp_n").or_default() += 1.0;
                *m.entry("oob_cmp").or_default() += oob;
            }
            if p.kind == PlayType::Run {
                *m.entry("oob_run_n").or_default() += 1.0;
                *m.entry("oob_run").or_default() += oob;
            }
        }
        // A kickoff after a safety is a free kick from the 20.
        let mut last_safety = false;
        for p in &s.plays {
            use afm_engine::game::stats::{KICK_FG_FLAG, KICK_PUNT_FLAG, try_no_play};
            let free_kick = std::mem::replace(&mut last_safety, p.safety);
            // A kick a flag wiped out (item 21) is a kick's foul too, and a
            // try a flag stopped no scrimmage play.
            let kick = matches!(
                p.kind,
                PlayType::Kickoff | PlayType::Punt | PlayType::FieldGoal | PlayType::ExtraPoint | PlayType::TwoPoint
            ) || p.kind == PlayType::NoPlay
                && ([KICK_PUNT_FLAG, KICK_FG_FLAG].contains(&p.call.as_str()) || try_no_play(p));
            for &(kind, _, _, yds, accepted) in &p.penalties {
                if accepted {
                    // The kinds read against nflverse's on scrimmage plays
                    // (`REAL_FOULS`): a kick's own fouls are AFM_GAPS's
                    // read-outs, but for the kickoff's two and targeting
                    // (cfbfastR's count is every play's).
                    use afm_engine::game::sim::FoulKind as K;
                    if !kick || matches!(kind, K::KickoffOutOfBounds | K::KickoffShort | K::Targeting) {
                        *m.entry(kind.name()).or_default() += 1.0;
                    }
                    if !kick {
                        *m.entry("pen_scrim").or_default() += 1.0;
                        *m.entry("pen_scrim_yds").or_default() += yds.abs();
                    }
                }
            }
            if matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
                // A rusher who beat his block within 2.5 s, as ESPN's win rate counts it.
                *m.entry("rw_n").or_default() += 1.0;
                *m.entry("rw_any").or_default() += !p.rush_wins.is_empty() as u8 as f64;
            }
            if p.pressured && matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
                *m.entry("pr_n").or_default() += 1.0;
                *m.entry("pr_sack").or_default() += (p.kind == PlayType::Sack) as u8 as f64;
                *m.entry("pr_comp").or_default() += p.complete as u8 as f64;
            }
            // Play action (scheme-fit item 3), as FTN charts it: dropbacks
            // with screens and RPOs left out, the boot on its own.
            if !p.nullified
                && matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
                && !p.call.contains("screen")
                && !p.call.contains("RPO")
            {
                *m.entry(if p.play_action { "pa_out" } else { "npa_out" }).or_default() += p.out_of_pocket as u8 as f64;
                let keys: [&'static str; 9] = if p.play_action {
                    ["pa_db", "pa_epa", "pa_sack", "pa_prs", "pa_scr", "pa_att", "pa_ttt", "pa_pyds", "pa_air"]
                } else {
                    ["npa_db", "npa_epa", "npa_sack", "npa_prs", "npa_scr", "npa_att", "npa_ttt", "npa_pyds", "npa_air"]
                };
                let att = p.kind == PlayType::Pass && !p.throw_away;
                let vals = [
                    1.0,
                    p.epa,
                    (p.kind == PlayType::Sack) as u8 as f64,
                    p.pressured as u8 as f64,
                    (p.kind == PlayType::Scramble) as u8 as f64,
                    att as u8 as f64,
                    if att { p.time_to_throw } else { 0.0 },
                    if att && p.complete { p.yards } else { 0.0 },
                    if att { p.air_yards } else { 0.0 },
                ];
                for (k, x) in keys.into_iter().zip(vals) {
                    *m.entry(k).or_default() += x;
                }
                // By where the quarterback lines up (real: under center
                // 14.1% of dropbacks with 79.8% play action, the pistol 3.2%
                // with 40.7%, the shotgun 81.4% with 10.4%).
                let (bk, bpa): (&'static str, &'static str) = if p.call.contains(" under center ") {
                    ("db_uc", "pa_uc")
                } else if p.call.contains(" pistol ") {
                    ("db_pi", "pa_pi")
                } else {
                    ("db_gun", "pa_gun")
                };
                *m.entry(bk).or_default() += 1.0;
                *m.entry(bpa).or_default() += p.play_action as u8 as f64;
                // By down (real 1st 36.6%, 2nd 20.8%, 3rd and 4th 4.2%).
                let (dk, dpa): (&'static str, &'static str) = match p.down {
                    1 => ("db_d1", "pa_d1"),
                    2 => ("db_d2", "pa_d2"),
                    _ => ("db_d3", "pa_d3"),
                };
                *m.entry(dk).or_default() += 1.0;
                *m.entry(dpa).or_default() += p.play_action as u8 as f64;
                // Throw depth on play action (real 2024: behind the line
                // 14.8%, 0-9 44.8%, 10-19 26.5%, 20+ 13.9%).
                if p.play_action && att {
                    let b = if p.air_yards < 0.0 {
                        "pa_ay0"
                    } else if p.air_yards < 10.0 {
                        "pa_ay1"
                    } else if p.air_yards < 20.0 {
                        "pa_ay2"
                    } else {
                        "pa_ay3"
                    };
                    *m.entry(b).or_default() += 1.0;
                }
                // Each play action concept on its own.
                for (name, k) in [
                    ("play-action shot", ["pas_db", "pas_epa", "pas_sack", "pas_prs", "pas_scr"]),
                    ("play-action dig", ["pad_db", "pad_epa", "pad_sack", "pad_prs", "pad_scr"]),
                    ("play-action boot", ["pab_db", "pab_epa", "pab_sack", "pab_prs", "pab_scr"]),
                ] {
                    if p.play_action && p.call.contains(name) {
                        let v = [
                            1.0,
                            p.epa,
                            (p.kind == PlayType::Sack) as u8 as f64,
                            p.pressured as u8 as f64,
                            (p.kind == PlayType::Scramble) as u8 as f64,
                        ];
                        for (k, x) in k.into_iter().zip(v) {
                            *m.entry(k).or_default() += x;
                        }
                    }
                }
                if p.call.contains("boot") {
                    *m.entry("boot_db").or_default() += 1.0;
                    *m.entry("boot_sack").or_default() += (p.kind == PlayType::Sack) as u8 as f64;
                    *m.entry("boot_epa").or_default() += p.epa;
                }
            }
            // Where the quarterback lines up for each kind of play (FTN,
            // NFL 2022-25: runs and play action 58% under center, straight
            // drops 4%, screens 19%), and screens off a fake (27%).
            if !p.nullified && !p.call.contains("RPO") {
                let kind = match p.kind {
                    PlayType::Run => Some(0),
                    PlayType::Pass | PlayType::Sack | PlayType::Scramble if p.call.contains("screen") => Some(3),
                    PlayType::Pass | PlayType::Sack | PlayType::Scramble => Some(if p.play_action { 1 } else { 2 }),
                    _ => None,
                };
                if let Some(k) = kind {
                    const SPOT: [[&str; 4]; 4] = [
                        ["sp_run", "sp_run_u", "sp_run_p", "sp_run_s"],
                        ["sp_pa", "sp_pa_u", "sp_pa_p", "sp_pa_s"],
                        ["sp_drop", "sp_drop_u", "sp_drop_p", "sp_drop_s"],
                        ["sp_scr", "sp_scr_u", "sp_scr_p", "sp_scr_s"],
                    ];
                    let at = if p.call.contains(" under center ") {
                        1
                    } else if p.call.contains(" pistol ") {
                        2
                    } else {
                        3
                    };
                    *m.entry(SPOT[k][0]).or_default() += 1.0;
                    *m.entry(SPOT[k][at]).or_default() += 1.0;
                    if k == 3 {
                        *m.entry("sp_scr_pa").or_default() += p.play_action as u8 as f64;
                    }
                }
            }
            // A play a flag wiped out never happened in the book: the team
            // lines these are divided by leave it out too.
            if p.nullified {
                continue;
            }
            match p.kind {
                PlayType::Pass => {
                    if p.complete {
                        *m.entry("pass_td").or_default() += p.touchdown as u8 as f64;
                        let band = if p.yardline_100 <= 5.0 {
                            "ptd_5"
                        } else if p.yardline_100 <= 20.0 {
                            "ptd_20"
                        } else {
                            "ptd_far"
                        };
                        *m.entry(band).or_default() += p.touchdown as u8 as f64;
                    }
                    if p.yardline_100 <= 20.0 && !p.throw_away {
                        *m.entry("rz_att").or_default() += 1.0;
                        *m.entry("rz_comp").or_default() += p.complete as u8 as f64;
                        *m.entry("rz_ptd").or_default() += (p.complete && p.touchdown) as u8 as f64;
                    }
                    if p.yards >= 20.0 {
                        *m.entry("explosive_pass").or_default() += 1.0;
                    }
                    *m.entry("air_yards").or_default() += p.air_yards;
                    *m.entry("ttt").or_default() += p.time_to_throw;
                    *m.entry("ttt_u16").or_default() += (p.time_to_throw < 1.6) as u8 as f64;
                    *m.entry("ttt_u25").or_default() += (p.time_to_throw < 2.5) as u8 as f64;
                    *m.entry("ttt_o39").or_default() += (p.time_to_throw > 3.94) as u8 as f64;
                    *m.entry("drops").or_default() += p.drop as u8 as f64;
                    if !p.complete && !p.interception && !p.drop && !p.throw_away {
                        *m.entry(if p.pbu.is_some() { "inc_pbu" } else { "inc_off" }).or_default() += 1.0;
                    }
                    *m.entry("throw_aways").or_default() += p.throw_away as u8 as f64;
                    if !p.throw_away {
                        // The two spots: where the target stood (the book's
                        // air yards, as nflverse's) and where the ball came
                        // down; past the end line on either is more than the
                        // field holds.
                        let field = p.yardline_100 + 10.0;
                        *m.entry("past_field").or_default() += (p.air_yards > field) as u8 as f64;
                        *m.entry("past_field_ball").or_default() += (p.ball_air as f64 > field) as u8 as f64;
                        for (spot, keys) in [(p.air_yards, &D10[0]), (p.ball_air as f64, &D10[1])] {
                            if spot >= 0.0 {
                                let b = ((spot / 10.0) as usize).min(3);
                                *m.entry(keys[b][0]).or_default() += 1.0;
                                *m.entry(keys[b][1]).or_default() += p.complete as u8 as f64;
                            }
                        }
                        // Real completion by air-yards band (nflverse 2021-2024).
                        let b = if p.air_yards < 0.0 {
                            0
                        } else if p.air_yards < 10.0 {
                            1
                        } else if p.air_yards < 20.0 {
                            2
                        } else {
                            3
                        };
                        ay[b][0] += 1.0;
                        ay[b][1] += p.complete as u8 as f64;
                        ay[b][2] += p.interception as u8 as f64;
                        ay[b][4] += p.separation;
                        ay[b][5] += (p.separation < 1.0) as u8 as f64;
                        if p.complete {
                            ay[b][3] += p.yac;
                        }
                        if p.complete {
                            *m.entry("yac").or_default() += p.yac;
                            // How far after the catch, rounded to the yard
                            // as real spots are (lane SF9b).
                            let y = p.yac.round();
                            let k = if y <= 0.0 {
                                "yac_0"
                            } else if y < 5.0 {
                                "yac_1"
                            } else if y < 10.0 {
                                "yac_5"
                            } else if y < 20.0 {
                                "yac_10"
                            } else {
                                "yac_20"
                            };
                            *m.entry(k).or_default() += 1.0;
                        }
                    }
                    if !p.throw_away
                        && let Some(g) = route_group(p.route, p.air_yards)
                    {
                        by_route[g][0] += 1.0;
                        by_route[g][1] += p.complete as u8 as f64;
                        by_route[g][2] += p.yards;
                        by_route[g][3] += p.air_yards;
                        by_route[g][4] += p.time_to_throw;
                        let cv = p.defense_call.split(',').next().unwrap_or("").to_string();
                        let e = cov_route.entry((cv, g)).or_insert([0.0; 3]);
                        e[0] += 1.0;
                        e[1] += p.complete as u8 as f64;
                        e[2] += p.yards;
                    }
                    let cov = if p.coverage_man { 1 } else { 0 };
                    by_cov[cov][0] += 1.0;
                    by_cov[cov][1] += p.complete as u8 as f64;
                    by_cov[cov][2] += p.yards;
                    if let Some(t) = p.target {
                        use afm_engine::positions::Position as P;
                        let k = match pos_of.get(&t) {
                            Some(P::WR) => 0,
                            Some(P::TE) => 1,
                            Some(P::RB) => 2,
                            _ => 3,
                        };
                        tgt_pos[k] += 1.0;
                    }
                }
                PlayType::Run => {
                    *m.entry("rush_td").or_default() += p.touchdown as u8 as f64;
                    if p.yards >= 10.0 {
                        *m.entry("explosive_run").or_default() += 1.0;
                    }
                    *m.entry("ybc").or_default() += p.before_contact;
                    // Who made the first tackle (not on touchdowns): line,
                    // linebacker or back, and the gain on those runs.
                    if !p.touchdown {
                        use afm_engine::positions::Position as P;
                        let k = match p.tacklers.first().and_then(|t| pos_of.get(t)) {
                            Some(P::EDGE | P::DT) => Some(0),
                            Some(P::LB) => Some(1),
                            Some(P::CB | P::S) => Some(2),
                            _ => None,
                        };
                        if let Some(k) = k {
                            first_tackle[k][0] += 1.0;
                            first_tackle[k][1] += p.yards;
                        }
                    }
                    if !p.call.contains("kneel") {
                        let y = p.yards;
                        let k = [0.5, 3.5, 9.5, 19.5, 39.5].iter().filter(|&&b| y >= b).count();
                        run_b[k] += 1.0;
                        let cv = p.defense_call.split(',').next().unwrap_or("").to_string();
                        let e = cov_runs.entry(cv).or_insert([0.0; 5]);
                        e[0] += 1.0;
                        e[1] += y;
                        e[2] += (k == 5) as u8 as f64;
                        e[3] += p.before_contact;
                        e[4] += p.box_count as f64;
                        if k == 5 && std::env::var("AFM_LONG").is_ok() {
                            println!(
                                "LONG {:.0} | {} | {} | box {} | {}",
                                y, p.call, p.defense_call, p.box_count, p.why
                            );
                        }
                        let bx = if p.box_count <= 6 {
                            0
                        } else if p.box_count == 7 {
                            1
                        } else {
                            2
                        };
                        by_box[bx][0] += 1.0;
                        by_box[bx][1] += y;
                        let gap = afm_engine::world::tally::expect::run_gap(&p.call);
                        // A run stopped behind the line counts where it was
                        // called, as a charter logs it (nflverse's run gaps
                        // cover every designed run, losses too).
                        let out = match p.tend.cross {
                            Some((dy, _)) => dy.abs() > 4.0,
                            None => matches!(gap, 0 | 4),
                        };
                        let e = &mut run_dir[out as usize];
                        e[0] += 1.0;
                        e[1] += y;
                        let e = &mut run_dir[2 + matches!(gap, 0 | 4) as usize];
                        e[0] += 1.0;
                        e[1] += y;
                    }
                    *m.entry("missed_tackles").or_default() += p.missed_tackles.len() as f64;
                }
                PlayType::Scramble => *m.entry("scrambles").or_default() += 1.0,
                PlayType::FieldGoal => {
                    let b = afm_engine::game::stats::fg_band(p.kick_distance);
                    fg[b][0] += 1.0;
                    fg[b][1] += p.kick_good as u8 as f64;
                }
                PlayType::ExtraPoint => {
                    *m.entry("xp_att").or_default() += 1.0;
                    *m.entry("xp_made").or_default() += p.kick_good as u8 as f64;
                }
                PlayType::Punt => {
                    *m.entry("punt_gross").or_default() += p.kick_distance;
                    *m.entry("punt_in20").or_default() += p.inside20 as u8 as f64;
                    if !p.blocked {
                        *m.entry("punt_kicked").or_default() += 1.0;
                        let k = if p.fair_catch {
                            "punt_fc"
                        } else if p.touchback {
                            "punt_tb"
                        } else if p.returner.is_some() {
                            "punt_ret"
                        } else {
                            "punt_downed"
                        };
                        *m.entry(k).or_default() += 1.0;
                    }
                }
                PlayType::Kickoff => {
                    *m.entry("kickoffs").or_default() += 1.0;
                    *m.entry("ko_tb").or_default() += p.touchback as u8 as f64;
                    *m.entry("ko_fc").or_default() += p.fair_catch as u8 as f64;
                    // Caught in the field of play inside the 25: where the
                    // kick came down, from the book's kickoff line or the 20
                    // after a safety (a kickoff a foul moved reads wrong;
                    // they are few).
                    let from = if free_kick { 20.0 } else { ko_book.kickoff_from };
                    let land = 100.0 - from - p.kick_distance;
                    let caught = p.fair_catch || p.returner.is_some() && !p.touchback;
                    if p.call == "kickoff" && caught && (0.0..25.0).contains(&land) {
                        *m.entry("ko_in25").or_default() += 1.0;
                        *m.entry("ko_in25_fc").or_default() += p.fair_catch as u8 as f64;
                    }
                    // Where the kicks came down (the staff's kickoff call):
                    // a touchback, then a kick caught from the end zone to
                    // the 2 (the play text writes a return out of the end
                    // zone as from the goal line), the 3 to the 9, the 10
                    // to the 24 and past the 25, of the book's kickoffs.
                    if p.call == "kickoff" && !free_kick {
                        *m.entry("ko_land_n").or_default() += 1.0;
                        let bin = if p.touchback {
                            "ko_land_tb"
                        } else if land < 2.5 {
                            "ko_land_0"
                        } else if land < 9.5 {
                            "ko_land_3"
                        } else if land < 24.5 {
                            "ko_land_10"
                        } else {
                            "ko_land_25"
                        };
                        *m.entry(bin).or_default() += 1.0;
                        if p.returner.is_some() && !p.touchback && !p.fair_catch {
                            let (k, y) = match bin {
                                "ko_land_0" => ("ko_ret_0", "ko_ret_0y"),
                                "ko_land_3" => ("ko_ret_3", "ko_ret_3y"),
                                "ko_land_10" => ("ko_ret_10", "ko_ret_10y"),
                                _ => ("ko_ret_25", "ko_ret_25y"),
                            };
                            *m.entry(k).or_default() += 1.0;
                            *m.entry(y).or_default() += p.return_yards;
                        }
                    }
                }
                _ => {}
            }
            if matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
                *m.entry("epa").or_default() += p.epa;
                *m.entry("success").or_default() += p.success() as u8 as f64;
                // cfbfastR's success: half the distance on 1st down, 70% on
                // 2nd, all of it on 3rd and 4th.
                let need = match p.down {
                    1 => 0.5,
                    2 => 0.7,
                    _ => 1.0,
                };
                let cfb_ok = !p.turnover && (p.touchdown || p.first_down || p.yards >= need * p.togo);
                *m.entry("success_cfb").or_default() += cfb_ok as u8 as f64;
                let k = if p.kind == PlayType::Run { "run" } else { "db" };
                *m.entry(if k == "run" { "run_n" } else { "db_n" }).or_default() += 1.0;
                *m.entry(if k == "run" { "run_epa" } else { "db_epa" }).or_default() += p.epa;
                *m.entry(if k == "run" { "run_succ" } else { "db_succ" }).or_default() += p.success() as u8 as f64;
            }
        }
    }
    let g = |k: &str| m.get(k).copied().unwrap_or(0.0);
    let mean = pts.iter().sum::<f64>() / pts.len() as f64;
    let sd = (pts.iter().map(|p| (p - mean).same_powi(2)).sum::<f64>() / pts.len() as f64).sqrt();
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/nfl_game_targets.json")).unwrap();
    let pt = &real["per_team_game"];
    let rr = &real["rates"];
    let row = |name: &str, ours: f64, theirs: Option<f64>| match theirs {
        Some(t) => println!("{:<28} {:>9.3} {:>9.3}  {:+6.1}%", name, ours, t, (ours / t - 1.0) * 100.0),
        None => println!("{:<28} {:>9.3}", name, ours),
    };
    println!("{} games at {:?} in {:.1}s ({:.1} ms/game)", games, level, secs, secs * 1000.0 / games as f64);
    println!("{:<28} {:>9} {:>9}", "per team game", "engine", "NFL");
    let f = |k: &str| pt[k].as_f64();
    if let Some((b, y)) = book {
        println!("rule book {} {y}: real points a team game {:.1}", b.key(), b.real_points().unwrap_or(0.0));
        row("points (league)", mean, b.real_points());
        let singles = results.iter().flat_map(|r| r.stats.plays.iter()).filter(|p| p.single).count();
        row("singles (rouge)", singles as f64 / n_games(games), None);
    }
    row("points", mean, real["points_per_team_game"].as_f64());
    row("points sd", sd, real["points_sd"].as_f64());
    row("games decided by <= 8", close / games as f64, real["share_games_decided_by_8_or_less"].as_f64());
    // Home field (trial 4 topic 3): the same matchups at both ends, crowd
    // 0.65. Real: NFL 2021-25 2.1 points (nfldata), FBS conference games
    // 2.4, FCS 2.0 (CFBD 2014-25).
    {
        let m: Vec<f64> = results.iter().map(|r| (r.stats.team[0].points - r.stats.team[1].points) as f64).collect();
        let hm = m.iter().sum::<f64>() / m.len() as f64;
        let se =
            (m.iter().map(|x| (x - hm).same_powi(2)).sum::<f64>() / m.len() as f64).sqrt() / (m.len() as f64).sqrt();
        let wins =
            m.iter().filter(|&&x| x > 0.0).count() as f64 / m.iter().filter(|&&x| x != 0.0).count().max(1) as f64;
        let target = if level == Level::NFL { 2.1 } else { 2.4 };
        println!("{:<28} {:>9.3} {:>9.3}  (se {:.2}, home wins {:.3})", "home margin", hm, target, se, wins);
    }
    {
        let mode = mode_name;
        // The home side against the road side, with sheets as `AFM_SHEET`
        // sets them: the offense [points, pass yards, rush yards, snaps,
        // EPA, runs, sacks taken, interceptions thrown] and the defense
        // [points allowed, snaps, EPA allowed, man, blitz, dropbacks faced,
        // pressures, sacks, interceptions].
        let (mut o, mut d) = ([0.0f64; 8], [0.0f64; 9]);
        for r in &results {
            let s = &r.stats;
            let (ht, at) = (&s.team[0], &s.team[1]);
            o[0] += ht.points as f64;
            o[1] += ht.pass_yards;
            o[2] += ht.rush_yards;
            o[6] += ht.sacks as f64;
            o[7] += ht.ints as f64;
            d[0] += at.points as f64;
            d[5] += at.dropbacks as f64;
            d[6] += at.pressures as f64;
            d[7] += at.sacks as f64;
            d[8] += at.ints as f64;
            for p in s
                .plays
                .iter()
                .filter(|p| matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble))
            {
                if p.offense == 0 {
                    o[3] += 1.0;
                    o[4] += p.epa;
                    o[5] += (p.kind == PlayType::Run) as u8 as f64;
                } else {
                    d[1] += 1.0;
                    d[2] += p.epa;
                    d[3] += p.coverage_man as u8 as f64;
                    d[4] += p.blitz as u8 as f64;
                }
            }
        }
        let gm = games as f64;
        println!(
            "home side, sheet {mode}: offense points {:.2}, pass yards {:.1}, rush yards {:.1}, run share {:.3}, EPA a snap {:.3}, sacks taken {:.2}, interceptions {:.3}",
            o[0] / gm,
            o[1] / gm,
            o[2] / gm,
            o[5] / o[3].max(1.0),
            o[4] / o[3].max(1.0),
            o[6] / gm,
            o[7] / gm
        );
        println!(
            "home side, sheet {mode}: defense points allowed {:.2}, man share {:.3}, blitz share {:.3}, pressure rate {:.3}, sacks {:.2}, interceptions {:.3}, EPA a snap allowed {:.3}",
            d[0] / gm,
            d[3] / d[1].max(1.0),
            d[4] / d[1].max(1.0),
            d[6] / d[5].max(1.0),
            d[7] / gm,
            d[8] / gm,
            d[2] / d[1].max(1.0)
        );
        // Fake punts (AFM_FAKE): how many, with the return team's look or
        // without it, and how many made the line to gain.
        let mut fk = [[0.0f64; 3]; 2];
        for r in &results {
            for p in r.stats.plays.iter().filter(|p| p.call_why.starts_with("a fake punt") && p.kind == PlayType::Run) {
                let k = p.look as usize;
                fk[k][0] += 1.0;
                fk[k][1] += (p.first_down || p.touchdown) as u8 as f64;
                fk[k][2] += p.yards;
            }
        }
        let f: Vec<u64> =
            afm_engine::game::sheet::FOUND.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect();
        let share = |a: &[u64]| {
            let n = a.iter().sum::<u64>().max(1) as f64;
            a.iter().map(|&x| format!("{:.3}", x as f64 / n)).collect::<Vec<_>>().join(" / ")
        };
        println!("box calls: offense own / second thought / closest {}, defense {}", share(&f[..3]), share(&f[3..]));
        for (k, name) in [(1, "with the look"), (0, "without it")] {
            if fk[k][0] > 0.0 {
                println!(
                    "fake punts {name}: {:.0}, converted {:.3}, yards {:.2}",
                    fk[k][0],
                    fk[k][1] / fk[k][0],
                    fk[k][2] / fk[k][0]
                );
            }
        }
    }
    row("plays", g("plays") / n, f("plays"));
    {
        // College beside real FBS snap clocks (`college_clock.json`); high
        // school beside the NFL, as no snap clocks of its own are known.
        let college = !matches!(level, Level::NFL | Level::HS);
        let sit: Value = serde_json::from_str(if college {
            include_str!("../../../../data/real-world/college_clock.json")
        } else {
            include_str!("../../../../data/real-world/nfl_situations.json")
        })
        .unwrap();
        for (si, sname) in ["running", "stopped"].iter().enumerate() {
            for (ti, tname) in ["normal", "late", "two_minute"].iter().enumerate() {
                let e = between[si][ti];
                let real = sit["seconds_between_snaps"][format!("{sname}_{tname}")].as_f64();
                row(&format!("snap to snap, {sname} {tname}"), e[0] / e[1].max(1.0), real);
            }
        }
        // By why it stopped (nflverse 2021-25, the same rows as
        // nfl_situations.py: penalty first, then incomplete, then out of
        // bounds; touchdowns before all).
        let real_why = [[5.0, 5.0, 4.8], [33.8, 15.9, 6.3], [21.5, 12.6, 8.3], [5.9, 5.85, 5.2]];
        for (wi, wname) in ["incomplete", "out of bounds", "penalty", "touchdown"].iter().enumerate() {
            for (ti, tname) in ["normal", "late", "two_minute"].iter().enumerate() {
                let e = stop_why[wi][ti];
                let real = if college {
                    sit["seconds_between_snaps"][format!("{wname}_{tname}")].as_f64()
                } else {
                    Some(real_why[wi][ti])
                };
                row(&format!("  stopped {tname}, {wname}"), e[0] / e[1].max(1.0), real);
                row(&format!("  share of stopped {tname}, {wname}"), e[1] / between[1][ti][1].max(1.0), None);
            }
        }
        let all = |si: usize| between[si].iter().map(|e| e[1]).sum::<f64>();
        row("share of plays stopping clock", all(1) / (all(0) + all(1)), None);
        // nflverse 2023, regular season, outside the last two minutes of a
        // half and the last five of the game.
        let real = |v: f64| if level == Level::NFL { Some(v) } else { None };
        row("plays ending out of bounds", g("oob") / g("oob_n").max(1.0), real(0.107));
        row("  completions out of bounds", g("oob_cmp") / g("oob_cmp_n").max(1.0), real(0.207));
        row("  designed runs out of bounds", g("oob_run") / g("oob_run_n").max(1.0), real(0.055));
    }
    row("pass attempts", g("att") / n, f("att"));
    row("completions", g("cmp") / n, f("cmp"));
    row("pass yards (net)", g("pass_yards") / n, Some(f("pass_yards").unwrap() - f("sack_yards").unwrap()));
    row("carries", g("carries") / n, f("carries"));
    row("rush yards", g("rush_yards") / n, f("rush_yards"));
    row("sacks", g("sacks") / n, f("sacks"));
    row("interceptions", g("int") / n, f("int"));
    row("fumbles lost", g("fumbles_lost") / n, f("fumbles_lost"));
    row("penalties", g("penalties") / n, f("penalties"));
    row("penalty yards", g("penalty_yards") / n, f("penalty_yards"));
    // The kinds on scrimmage plays only, as nflverse's own (2021-25,
    // `REAL_FOULS`; the returns' fouls and every other kick's are AFM_GAPS's
    // read-outs since bug 403 and item 21); the kickoff fouls against the
    // 2025 rule book's kicks.
    let nfl = level == Level::NFL;
    row("  on scrimmage plays", g("pen_scrim") / n, nfl.then_some(REAL_SCRIMMAGE_FOULS.0));
    row("  their yards", g("pen_scrim_yds") / n, nfl.then_some(REAL_SCRIMMAGE_FOULS.1));
    for &(k, real, _, _) in REAL_FOULS {
        row(&format!("  {k}"), g(k) / n, nfl.then_some(real));
    }
    // Targeting (coach fire): college and high school only, the NFL calls
    // those hits unnecessary roughness. FBS 0.031-0.043 a team game in
    // 2022-2025 (cfbfastR play-by-play); no high school count.
    row("  targeting", g("targeting") / n, matches!(level, Level::FBS).then_some(0.037));
    // The officials and the toss, per game (both teams): the targets in
    // docs/match-engine.md, "Live games, officials and the toss" (NFL 2024:
    // 133 coach's challenges in 285 games, 50 won; booth reviews about 0.7
    // a game, a little over half reversed; winners defer about 82%).
    {
        use afm_engine::game::live::{Reviewer, TossChoice};
        let per = games.max(1) as f64;
        let calls: Vec<&afm_engine::game::live::Officiating> =
            results.iter().flat_map(|r| r.stats.plays.iter().filter_map(|p| p.officiating.as_ref())).collect();
        let count =
            |f: &dyn Fn(&afm_engine::game::live::Officiating) -> bool| calls.iter().filter(|o| f(o)).count() as f64;
        let chal = count(&|o| matches!(o.reviewer, Reviewer::Challenge(_)));
        let booth = count(&|o| matches!(o.reviewer, Reviewer::Booth | Reviewer::Assist));
        let real_chal = matches!(level, Level::NFL).then_some(133.0 / 285.0);
        row("close calls a game", calls.len() as f64 / per, None);
        row("  wrong on the field", count(&|o| o.wrong) / per, matches!(level, Level::NFL).then_some(0.8));
        row("  wrong and left standing", count(&|o| o.wrong && !o.overturned) / per, None);
        row("coach's challenges a game", chal / per, real_chal);
        row(
            "  won",
            count(&|o| matches!(o.reviewer, Reviewer::Challenge(_)) && o.overturned) / chal.max(1.0),
            matches!(level, Level::NFL).then_some(50.0 / 133.0),
        );
        row("booth reviews a game", booth / per, matches!(level, Level::NFL).then_some(0.7));
        row(
            "  reversed",
            count(&|o| matches!(o.reviewer, Reviewer::Booth | Reviewer::Assist) && o.overturned) / booth.max(1.0),
            matches!(level, Level::NFL).then_some(0.55),
        );
        if std::env::var("AFM_REFS").is_ok() {
            let mut m: std::collections::BTreeMap<String, [u32; 6]> = Default::default();
            for o in &calls {
                let e = m.entry(format!("{:?}", o.call)).or_default();
                e[0] += 1;
                e[1] += o.wrong as u32;
                let k = match o.reviewer {
                    Reviewer::None => 2,
                    Reviewer::Booth | Reviewer::Assist => 3,
                    Reviewer::Challenge(_) => 4,
                };
                e[k] += 1;
                e[5] += (o.overturned) as u32;
            }
            for (k, e) in m {
                eprintln!(
                    "{k:12} close {:.3} wrong {:.3} none {:.3} booth {:.3} chal {:.3} over {:.3}",
                    e[0] as f64 / per,
                    e[1] as f64 / per,
                    e[2] as f64 / per,
                    e[3] as f64 / per,
                    e[4] as f64 / per,
                    e[5] as f64 / per
                );
            }
        }
        let tosses: Vec<TossChoice> = results.iter().filter_map(|r| r.toss.map(|t| t.1)).collect();
        let defer = tosses.iter().filter(|&&c| c == TossChoice::Defer).count() as f64 / tosses.len().max(1) as f64;
        row(
            "toss winners who defer",
            defer,
            Some(match level {
                Level::NFL => 0.82,
                Level::HS => 0.60,
                _ => 0.78,
            }),
        );
    }
    row("third downs", g("third") / n, f("third"));
    // Home against road offenses, real nflverse 2021-2025 regular season
    // without neutral sites: the road offense loses most of its edge
    // through the air (home completions 65.2%, road 63.8%; 7.15 and 6.95
    // yards an attempt; sacks 6.63% and 6.87% of dropbacks; 4.52 and 4.48
    // yards a carry).
    for (home, real) in [(true, [0.6523, 7.151, 0.0663, 4.521]), (false, [0.6383, 6.951, 0.0687, 4.484])] {
        let k = |h: &str, r: &str| g(if home { h } else { r });
        let name = if home { "home" } else { "road" };
        let (att, sacks, car) = (k("ha_att_h", "ha_att_r"), k("ha_sack_h", "ha_sack_r"), k("ha_car_h", "ha_car_r"));
        row(&format!("{name} offense completion"), k("ha_cmp_h", "ha_cmp_r") / att, Some(real[0]));
        row(&format!("{name} offense yards per att"), k("ha_pyds_h", "ha_pyds_r") / att, Some(real[1]));
        row(&format!("{name} offense sack rate"), sacks / (att + sacks), Some(real[2]));
        row(&format!("{name} offense yards per carry"), k("ha_ryds_h", "ha_ryds_r") / car, Some(real[3]));
    }
    row("fourth down tries", g("fourth_go") / n, f("fourth_go"));
    row("  fourth downs faced", g("fourth_n") / n, None);
    row("  go share (real table)", g("fourth_n_go") / g("fourth_n"), Some(g("fourth_table") / g("fourth_n")));
    row("pass TD", g("pass_td") / n, f("pass_td"));
    row("  from inside the 5", g("ptd_5") / n, None);
    row("  from the 6 to the 20", g("ptd_20") / n, None);
    row("  from outside the 20", g("ptd_far") / n, None);
    // Red zone passing without throwaways (lane EG6, nflverse play-by-play
    // and FTN charting, regular seasons 2022-25): 60.4% completed and a
    // touchdown on 24.6% of throws (with throwaways 56.7% and 23.2%; the
    // audit's 53% and 19% were an older reading).
    row("red zone completion", g("rz_comp") / g("rz_att"), Some(0.604));
    row("red zone TD per attempt", g("rz_ptd") / g("rz_att"), Some(0.246));
    row("rush TD", g("rush_td") / n, f("rush_td"));
    row("scrambles", g("scrambles") / n, None);
    row("punts", g("punts") / n, None);
    // Real drive numbers: NFL 2021-2024 averages (Pro Football Reference drive stats).
    row("pass rate 1st down neutral", g("neutral_pass") / g("neutral_plays").max(1.0), Some(0.50));
    let gt: Value = serde_json::from_str(include_str!("../../../../data/real-world/garbage_time.json")).unwrap();
    let gl = &gt[if level == Level::NFL { "nfl" } else { "fbs" }]["lead"];
    row(
        "Q4 pass rate, up 1-14 after Q3",
        g("q4_lead14_pass") / g("q4_lead14").max(1.0),
        gl["1-14"]["q4_pass_rate"].as_f64(),
    );
    row(
        "Q4 pass rate, up 28+ after Q3",
        g("q4_lead28_pass") / g("q4_lead28").max(1.0),
        gl["28+"]["q4_pass_rate"].as_f64(),
    );
    row("clock per run play (all)", g("run_gap") / g("run_gap_n").max(1.0), None);
    row("clock per run play (Q1/Q3)", g("run_gap_q13") / g("run_gap_q13_n").max(1.0), Some(38.0));
    // nfl_baseline.json (nflverse 2021-25): a trip is a drive with a snap at
    // or inside the 20, the try after a touchdown not among them
    // (engine_targets.json's 3.98 counted it).
    let bl = |k: &str| nfl_baseline()["mean"][k].as_f64();
    row("red zone trips", g("rz") / n, bl("red zone trips"));
    row("red zone TD rate", g("rz_td") / g("rz").max(1.0), bl("red zone TD rate"));
    row("drives", g("drives") / n, bl("drives"));
    row("drive start (to goal)", g("drive_start") / g("drives").max(1.0), bl("drive start (to goal)"));
    row("drives starting in opp half", g("short_fields") / g("drives").max(1.0), None);
    row("points per drive", g("points") / g("drives").max(1.0), bl("points per drive"));
    row("FG attempts", g("fg_att") / n, bl("FG attempts"));
    row("TDs of 40+ yards", g("long_td") / n, None);
    row("  of them runs", g("long_td_run") / n, None);
    // Designed runs by whole yards.
    for k in ["run<=0", "run1-3", "run4-6", "run7-9", "run10-19", "run20-39", "run40+"] {
        row(k, g(k) / g("runs_all").max(1.0), bl(k));
    }
    row("kickoff returns", g("kr") / n, None);
    // 2025 dynamic kickoff (touchback to the 35): 74.6% returned, 25.9 a
    // return (engine_targets.json, red_zone_and_returns); the 2021-25 mix
    // of rules is no target for one rule book.
    row("kickoff return avg", g("kr_yds") / g("kr").max(1.0), Some(25.9));
    row("kickoff returns 40+", g("kr40") / g("kr").max(1.0), Some(0.05));
    row("punt returns", g("pr") / n, None);
    row("punt return avg", g("pr_yds") / g("pr").max(1.0), Some(9.5));
    row("punt returns 20+", g("pr20") / g("pr").max(1.0), Some(0.08));
    row("kickoff return TDs", g("return_td_ko") / n, Some(0.012));
    row("punt return TDs", g("return_td_punt") / n, Some(0.012));
    row("pick sixes", g("pick_six") / n, Some(0.05));
    row("injuries (1+ week)", injuries / n, None);
    println!("{:<28} {:>9} {:>9}", "rates", "engine", "NFL");
    row("completion %", g("cmp") / g("att"), rr["completion_pct"].as_f64());
    row("sack rate", g("sacks") / g("dropbacks"), rr["sack_rate"].as_f64());
    // Gross, before sacks, as real yards an attempt are (the team's pass
    // yards are net of sacks).
    let ypa = (g("ha_pyds_h") + g("ha_pyds_r")) / (g("ha_att_h") + g("ha_att_r")).max(1.0);
    row("yards per attempt", ypa, rr["yards_per_attempt"].as_f64());
    row("int rate", g("int") / g("att"), rr["int_rate"].as_f64());
    row("yards per carry", g("rush_yards") / g("carries"), rr["yards_per_carry"].as_f64());
    row("pass rate", g("dropbacks") / g("plays"), rr["pass_rate"].as_f64());
    row("third down conv", g("third_conv") / g("third"), rr["third_down_conversion"].as_f64());
    row("fourth down conv", g("fourth_conv") / g("fourth_go"), rr["fourth_down_conversion"].as_f64());
    row("explosive run rate", g("explosive_run") / g("carries"), rr["explosive_run_rate"].as_f64());
    row("explosive pass rate", g("explosive_pass") / g("att"), rr["explosive_pass_rate"].as_f64());
    row("success rate", g("success") / g("plays"), rr["success_rate"].as_f64());
    row("EPA per play", g("epa") / g("plays"), rr["epa_per_play"].as_f64());
    // engine_targets.json: dropbacks success 0.454, EPA 0.029; designed runs
    // about 0.41 and -0.05 (box-count rows weighted; runs here include QB
    // keepers).
    row("  dropback success", g("db_succ") / g("db_n"), Some(0.454));
    row("  dropback EPA", g("db_epa") / g("db_n"), Some(0.029));
    row("  run success", g("run_succ") / g("run_n"), Some(0.41));
    row("  run EPA", g("run_epa") / g("run_n"), Some(-0.05));
    row("XP %", g("xp_made") / g("xp_att"), rr["xp_pct"].as_f64());
    row("punt gross", g("punt_gross") / g("punts"), rr["punt_gross"].as_f64());
    row("punt inside 20", g("punt_in20") / g("punts"), rr["punt_inside20_rate"].as_f64());
    // How unblocked punts end (nflverse 2021-2025 regular seasons, 10,469
    // punts): fair caught, returned (muffs too), touchbacks, and downed or
    // out of bounds (0.121 and 0.101).
    for (k, name, real) in [
        ("punt_fc", "  punts fair caught", 0.2745),
        ("punt_ret", "  punts returned", 0.4302),
        ("punt_tb", "  punts for a touchback", 0.0729),
        ("punt_downed", "  punts downed or out", 0.2223),
    ] {
        row(name, g(k) / g("punt_kicked").max(1.0), Some(real));
    }
    row("kickoff touchback", g("ko_tb") / g("kickoffs"), Some(0.22));
    // Kickoffs fair caught (engine gaps item 19) against the book the games
    // play under, of every kickoff and of the kicks caught in the field of
    // play inside the 25 (fair caught or returned): FBS from 2018 0.128 and
    // 0.279 (cfbfastR 2025, the play text where it names the fair catch:
    // the older feed writes most of them as a bare kick); the NFL in 2023
    // (AFM_YEAR=2023) 0.034 and 0.185 (nflverse). None where a fair catch
    // is the spot of the catch (the NFL in 2022: 0 of 2,698) and none under
    // the NFL's kickoff since 2024 (2025: 0.0007, free kicks after a
    // safety); no high school count.
    let (fc_all, fc_in25) = match level {
        Level::FBS if ko_book.fair_catch_touchback => (Some(0.128), Some(0.279)),
        Level::NFL if ko_book.fair_catch_touchback => (Some(0.034), Some(0.185)),
        _ => (None, None),
    };
    row("kickoff fair catch", g("ko_fc") / g("kickoffs"), fc_all);
    row("  of kicks caught inside the 25", g("ko_in25_fc") / g("ko_in25").max(1.0), fc_in25);
    // Where kickoffs came down (the staff's kickoff call): FBS v FBS 2025,
    // cfbfastR's play text in both feeds, 7,975 kickoffs that name their
    // length (onside kicks out); no count for the other books.
    // The NFL under its kickoff with the touchback at the 35 (2025):
    // nflverse's regular season, 2,706 kickoffs from the 35 (onside kicks
    // out), by where the play text has them fielded; past the 25 is the
    // kick short of the landing zone, at the 40.
    let nfl25 = level == Level::NFL && ko_book.nfl_kickoff && ko_book.kickoff_touchback >= 35.0;
    let land_real: [Option<f64>; 5] = if level == Level::FBS && ko_book.fair_catch_touchback && !ko_book.nfl_kickoff {
        [Some(0.569), Some(0.182), Some(0.151), Some(0.062), Some(0.035)]
    } else if nfl25 {
        [Some(0.212), Some(0.272), Some(0.432), Some(0.056), Some(0.025)]
    } else {
        [None; 5]
    };
    for (i, (k, name)) in [
        ("ko_land_tb", "  kickoffs: touchback"),
        ("ko_land_0", "  kickoffs: caught end zone to the 2"),
        ("ko_land_3", "  kickoffs: down at the 3 to the 9"),
        ("ko_land_10", "  kickoffs: down at the 10 to the 24"),
        ("ko_land_25", "  kickoffs: down past the 25"),
    ]
    .into_iter()
    .enumerate()
    {
        row(name, g(k) / g("ko_land_n").max(1.0), land_real[i]);
    }
    // Their returns' yards by where they came down (FBS 2025, the newer
    // feed: 23.8, 22.3, 14.4 and 5.5).
    // (The NFL 2025: 27.9, 25.4 and 21.2 from where he caught it.)
    let ret_real: [Option<f64>; 4] = if nfl25 {
        [Some(27.9), Some(25.4), Some(21.2), None]
    } else if land_real[0].is_some() {
        [Some(23.8), Some(22.3), Some(14.4), Some(5.5)]
    } else {
        [None; 4]
    };
    for (i, (k, name)) in [
        ("ko_ret_0", "  return from end zone to the 2"),
        ("ko_ret_3", "  return from the 3 to the 9"),
        ("ko_ret_10", "  return from the 10 to the 24"),
        ("ko_ret_25", "  return from past the 25"),
    ]
    .into_iter()
    .enumerate()
    {
        row(name, g(&format!("{k}y")) / g(k).max(1.0), ret_real[i]);
    }
    // Pressure as PFR counts it (ab_real.json means, 2018-25): the passer
    // pressured on 22.2% of dropbacks (times pressured over play-by-play
    // dropbacks), 28.3% of those a sack. The engine's flag follows PFR's
    // since minor bug 284 (the nearest rusher inside 3.2 yards after 0.6 s).
    // FTN's charting flag is wider and leaves some sacks out (28.3% of
    // dropbacks, 13.9% of them sacks, 48.9% completed), so it is not the
    // same count. Scrambles 4.9% of dropbacks (FTN 2021-25). Time to throw
    // (engine_targets.json): mean 2.71 s, p10 1.6, p50 2.5, p90 3.94.
    row("pressure rate", g("pressures") / g("dropbacks"), Some(0.222));
    row("scramble rate", g("scrambles") / g("dropbacks"), Some(0.049));
    row("time to throw", g("ttt") / g("att"), Some(2.71));
    row("  thrown under 1.6 s", g("ttt_u16") / g("att"), Some(0.1));
    row("  thrown under 2.5 s", g("ttt_u25") / g("att"), Some(0.5));
    row("  thrown after 3.94 s", g("ttt_o39") / g("att"), Some(0.1));
    row("sacks per pressure", g("pr_sack") / g("pr_n"), Some(0.283));
    // Play action (scheme-fit item 3; real 2024 NFL with FTN charting,
    // screens and RPOs left out, `afm/scheme-fit/full-pass.md`): 21.2% of
    // dropbacks, +0.149 EPA a dropback against +0.031, sacked 6.6% against
    // 7.3%, boots and rollouts 5.7% (play action out of the pocket, 36% of
    // play action, flushed passers too), 3.15 s to throw against 2.66, 8.60
    // yards an attempt against 6.93. The
    // pressure flag counts as PFR's does, a narrower one than the
    // participation data's (36.9% against 30.9%), so only its rise is real.
    let (pa, npa) = (g("pa_db").max(1.0), g("npa_db").max(1.0));
    row("play action share", pa / (pa + npa), Some(0.212));
    let dbs = pa + npa;
    row("  dropbacks under center", g("db_uc") / dbs, Some(0.141));
    row("    play action there", g("pa_uc") / g("db_uc").max(1.0), Some(0.798));
    row("  dropbacks from the pistol", g("db_pi") / dbs, Some(0.032));
    row("    play action there", g("pa_pi") / g("db_pi").max(1.0), Some(0.407));
    row("  dropbacks from the shotgun", g("db_gun") / dbs, Some(0.814));
    row("    play action there", g("pa_gun") / g("db_gun").max(1.0), Some(0.104));
    row("  on 1st down", g("pa_d1") / g("db_d1").max(1.0), Some(0.366));
    row("  on 2nd down", g("pa_d2") / g("db_d2").max(1.0), Some(0.208));
    row("  on 3rd and 4th down", g("pa_d3") / g("db_d3").max(1.0), Some(0.042));
    row("  EPA a dropback, play action", g("pa_epa") / pa, Some(0.149));
    row("  EPA a dropback, no play action", g("npa_epa") / npa, Some(0.031));
    row("  sack rate, play action", g("pa_sack") / pa, Some(0.066));
    row("  sack rate, no play action", g("npa_sack") / npa, Some(0.073));
    row("  sack rate, boots", g("boot_sack") / g("boot_db").max(1.0), Some(0.057));
    row("  boots, share of play action", g("boot_db") / pa, None);
    for (name, k) in [("shot", "pas"), ("dig", "pad"), ("boot", "pab")] {
        let n = g(&format!("{k}_db")).max(1.0);
        println!(
            "  {name:5} share of play action {:.3}, EPA {:+.3}, sacked {:.3}, pressured {:.3}, scrambles {:.3}",
            n / pa,
            g(&format!("{k}_epa")) / n,
            g(&format!("{k}_sack")) / n,
            g(&format!("{k}_prs")) / n,
            g(&format!("{k}_scr")) / n
        );
    }
    row("  pressure, play action / none", (g("pa_prs") / pa) / (g("npa_prs") / npa).max(1e-9), Some(1.19));
    row("  time to throw, play action", g("pa_ttt") / g("pa_att").max(1.0), Some(3.15));
    row("  time to throw, no play action", g("npa_ttt") / g("npa_att").max(1.0), Some(2.66));
    row("  yards an attempt, play action", g("pa_pyds") / g("pa_att").max(1.0), Some(8.60));
    row("  yards an attempt, no play action", g("npa_pyds") / g("npa_att").max(1.0), Some(6.93));
    row("  air yards an attempt, play action", g("pa_air") / g("pa_att").max(1.0), Some(9.2));
    row("  air yards an attempt, no play action", g("npa_air") / g("npa_att").max(1.0), Some(8.9));
    let pat = g("pa_att").max(1.0);
    row("  play action throws behind the line", g("pa_ay0") / pat, Some(0.148));
    row("  play action throws 0-9 air yards", g("pa_ay1") / pat, Some(0.448));
    row("  play action throws 10-19 air yards", g("pa_ay2") / pat, Some(0.265));
    row("  play action throws 20+ air yards", g("pa_ay3") / pat, Some(0.139));
    // Out of the pocket as FTN charts it (NFL 2023-25, regular seasons,
    // screens and RPOs left out): play action 32.8%, no fake 15.9%.
    row("  out of the pocket, play action", g("pa_out") / pa, Some(0.328));
    row("  out of the pocket, no play action", g("npa_out") / npa, Some(0.159));
    row("  scrambles, play action", g("pa_scr") / pa, Some(0.070));
    row("  scrambles, no play action", g("npa_scr") / npa, Some(0.054));
    // Where the quarterback lines up (FTN, NFL 2022-25).
    let all_snaps = ["sp_run", "sp_pa", "sp_drop", "sp_scr"].iter().map(|k| g(k)).sum::<f64>().max(1.0);
    let uc_all = ["sp_run_u", "sp_pa_u", "sp_drop_u", "sp_scr_u"].iter().map(|k| g(k)).sum::<f64>();
    row("snaps under center", uc_all / all_snaps, Some(0.319));
    for (name, k, real) in [
        ("runs", "sp_run", [0.580, 0.101, 0.314]),
        ("play action", "sp_pa", [0.581, 0.048, 0.368]),
        ("straight drops", "sp_drop", [0.040, 0.014, 0.941]),
        ("screens", "sp_scr", [0.187, 0.030, 0.781]),
    ] {
        let n = g(k).max(1.0);
        for (j, at) in ["under center", "pistol", "shotgun"].iter().enumerate() {
            row(&format!("  {name}, {at}"), g(&format!("{k}_{}", ["u", "p", "s"][j])) / n, Some(real[j]));
        }
    }
    row("  screens off a fake", g("sp_scr_pa") / g("sp_scr").max(1.0), Some(0.273));
    row("dropbacks with a rush win", g("rw_any") / g("rw_n"), None);
    row("completions per pressure", g("pr_comp") / g("pr_n"), None);
    row("air yards per att", g("air_yards") / g("att"), None);
    row("drops per att", g("drops") / g("att"), None);
    row("broken up per att", g("inc_pbu") / g("att"), None);
    row("off target per att", g("inc_off") / g("att"), None);
    row("throw aways per att", g("throw_aways") / g("att"), None);
    row("yards before contact", g("ybc") / g("carries"), None);
    row("missed tackles per run", g("missed_tackles") / g("carries"), None);
    // Real: nflverse play-by-play 2021-24, backs' designed runs, the first
    // tackler (solo, then shared tackle), touchdowns left out, grouped by
    // the role PFF lists for him (interior and edge are the line, off-ball
    // linebackers the linebackers). The roster position put the 3-4 edge
    // rushers with the linebackers (line 0.330, linebackers 0.371), but
    // the engine's EDGE is a lineman (bug 164).
    let ft: f64 = first_tackle.iter().map(|r| r[0]).sum();
    for (k, (name, share, yds)) in
        [("line", 0.431, 2.50), ("linebackers", 0.278, 3.69), ("backs", 0.291, 6.96)].into_iter().enumerate()
    {
        row(&format!("first tackle on runs: {name}"), first_tackle[k][0] / ft, Some(share));
        row("  gain when they make it", first_tackle[k][1] / first_tackle[k][0].max(1.0), Some(yds));
    }
    row("YAC per completion", g("yac") / g("cmp"), Some(5.2));
    // Real 2024 regular season (nflverse, completions with YAC recorded).
    for (k, name, real) in [
        ("yac_0", "YAC 0 or less", 0.247),
        ("yac_1", "YAC 1-4", 0.343),
        ("yac_5", "YAC 5-9", 0.229),
        ("yac_10", "YAC 10-19", 0.143),
        ("yac_20", "YAC 20+", 0.039),
    ] {
        row(name, g(k) / g("cmp").max(1.0), Some(real));
    }
    row("YAC 20+ of 10+", g("yac_20") / (g("yac_10") + g("yac_20")).max(1.0), Some(0.214));
    let real_ay = [(0.176, 0.788), (0.501, 0.709), (0.207, 0.545), (0.115, 0.360)];
    let tot: f64 = ay.iter().map(|b| b[0]).sum();
    // The book's air yards are where the target stood when the ball came
    // down, as nflverse's; the ball's own spot is kept beside them. Real by
    // 10 yards: nflverse with FTN 2022-24, no throwaways (the throw's miss
    // lane).
    row("throws past what the field holds, target", g("past_field") / g("att").max(1.0), Some(0.0));
    row("throws past what the field holds, ball", g("past_field_ball") / g("att").max(1.0), None);
    for (b, (name, real)) in [("0-9", 0.742), ("10-19", 0.581), ("20-29", 0.410), ("30+", 0.304)].iter().enumerate() {
        row(&format!("air {name} completion, target / ball"), g(D10[0][b][1]) / g(D10[0][b][0]).max(1.0), Some(*real));
        row("", g(D10[1][b][1]) / g(D10[1][b][0]).max(1.0), None);
    }
    println!("air bands below: where the target stood (as nflverse's air yards)");
    for (k, name) in ["air < 0", "air 0-9", "air 10-19", "air 20+"].iter().enumerate() {
        row(&format!("{name} share"), ay[k][0] / tot.max(1.0), Some(real_ay[k].0));
        row(&format!("{name} completion"), ay[k][1] / ay[k][0].max(1.0), Some(real_ay[k].1));
        row(&format!("{name} int rate"), ay[k][2] / ay[k][0].max(1.0), None);
        row(&format!("{name} YAC"), ay[k][3] / ay[k][1].max(1.0), Some([9.49, 4.09, 3.67, 5.72][k]));
        row(&format!("{name} separation"), ay[k][4] / ay[k][0].max(1.0), None);
        row(&format!("{name} tight window"), ay[k][5] / ay[k][0].max(1.0), None);
    }
    for (k, name) in ["zone", "man"].iter().enumerate() {
        row(&format!("{name}: att share / cmp / ypa"), by_cov[k][0] / (by_cov[0][0] + by_cov[1][0]).max(1.0), None);
        row("", by_cov[k][1] / by_cov[k][0].max(1.0), None);
        row("", by_cov[k][2] / by_cov[k][0].max(1.0), None);
    }
    // Targets by route against NFL 2023-25 (data/real-world/nfl_route_depth.json,
    // one route list), with the real route types pooled into the engine's
    // route groups.
    let rd: Value = serde_json::from_str(include_str!("../../../../data/real-world/nfl_route_depth.json")).unwrap();
    let tr = &rd["by_route"];
    let rt: f64 = by_route.iter().map(|b| b[0]).sum();
    let real_all = rd["all"]["n"].as_f64().unwrap_or(1.0);
    println!("targets by route                share  real  catch  real   ypt  real   air  real   ttt  real");
    for (k, (name, _, real_keys)) in ROUTE_GROUPS.iter().enumerate() {
        let mut v = [0.0; 5];
        for key in real_keys.iter() {
            let r = &tr[*key];
            let rn = r["n"].as_f64().unwrap_or(0.0);
            v[0] += rn;
            for (j, f) in ["catch", "ypt", "air", "ttt"].iter().enumerate() {
                v[j + 1] += rn * r[*f].as_f64().unwrap_or(0.0);
            }
        }
        let b = by_route[k];
        let n = v[0].max(1.0);
        println!(
            "  {name:<28} {:.3} {:.3}  {:.3} {:.3} {:5.2} {:5.2} {:5.1} {:5.1}  {:.2}  {:.2}",
            b[0] / rt.max(1.0),
            v[0] / real_all,
            b[1] / b[0].max(1.0),
            v[1] / n,
            b[2] / b[0].max(1.0),
            v[2] / n,
            b[3] / b[0].max(1.0),
            v[3] / n,
            b[4] / b[0].max(1.0),
            v[4] / n
        );
    }
    // Designed runs against nflverse 2021-25 (data/real-world/position_value.json).
    let pv: Value = serde_json::from_str(include_str!("../../../../data/real-world/position_value.json")).unwrap();
    let runs = &pv["designed_runs"];
    let rn: f64 = run_b.iter().sum();
    for (k, name) in ["<=0", "1-3", "4-9", "10-19", "20-39", "40+"].iter().enumerate() {
        row(&format!("runs {name} yards"), run_b[k] / rn.max(1.0), runs["share"][name].as_f64());
    }
    for (k, name) in ["<=6", "7", ">=8"].iter().enumerate() {
        row(
            &format!("ypc, {name} in the box"),
            by_box[k][1] / by_box[k][0].max(1.0),
            runs["by_box"][name]["ypc"].as_f64(),
        );
        row(&format!("share of runs, {name} in box"), by_box[k][0] / rn.max(1.0), None);
    }
    // Where designed runs crossed the line (or, stopped behind it, where
    // they were called) against nflverse 2021-25's run
    // gaps (end 5.06 a carry, 23% of designed runs; guard, tackle and
    // middle 4.05), and by the call (outside zone, toss, sweep, option).
    if games > 0 {
        let rd = |k: usize| run_dir[k][1] / run_dir[k][0].max(1.0);
        row("ypc, inside the tackles", rd(0), Some(4.05));
        row("ypc, outside the tackles", rd(1), Some(5.06));
        row("share outside the tackles", run_dir[1][0] / (run_dir[0][0] + run_dir[1][0]).max(1.0), Some(0.231));
        row("ypc, inside calls", rd(2), None);
        row("ypc, outside calls", rd(3), None);
        row("share of outside calls", run_dir[3][0] / (run_dir[2][0] + run_dir[3][0]).max(1.0), None);
    }
    let tt: f64 = tgt_pos.iter().sum::<f64>().max(1.0);
    row("emergency snaps per game", emergencies / games as f64, None);
    row("targets to WR", tgt_pos[0] / tt, Some(0.593));
    row("targets to TE", tgt_pos[1] / tt, Some(0.219));
    row("targets to RB", tgt_pos[2] / tt, Some(0.181));
    row("targets to others", tgt_pos[3] / tt, None);
    // Real EPA per target by coverage (NFL 2022-25, FTN charting pooled
    // over routes, `targets_by_route_and_coverage`): no coverage gives up
    // much more than another.
    println!("passing by coverage          share  db EPA  sack   tgt EPA  real   catch");
    let real_tgt = |k: &str| match k {
        "Cover 0" => Some(0.171),
        "Cover 1" => Some(0.179),
        "Cover 2" => Some(0.149),
        "Cover 3" => Some(0.190),
        "Cover 4" => Some(0.158),
        "2-man" => Some(0.134),
        "Cover 6" => Some(0.179),
        _ => None,
    };
    let dbs: f64 = cov_pass.values().map(|v| v[0]).sum::<f64>().max(1.0);
    for (k, v) in &cov_pass {
        println!(
            "  {:<26} {:.3}  {:+.3}  {:.3}  {:+.3}  {}  {:.3}",
            k,
            v[0] / dbs,
            v[1] / v[0].max(1.0),
            v[2] / v[0].max(1.0),
            v[4] / v[3].max(1.0),
            real_tgt(k).map_or("  -   ".to_string(), |r| format!("{r:+.3}")),
            v[5] / v[3].max(1.0)
        );
    }
    // Real NFL 2022-25 (`data/real-world/shells.json`: nflverse play-by-play
    // with participation's FTN coverage, regular seasons, spikes out):
    // two-high (Cover 2, 4, 6, 2-man) on 41.5% of the dropbacks charted
    // one-high or two-high, 47.7% on second or later and 8+ to go, 39.9% in
    // the middle downs, 24.9% with 2 or less; EPA a dropback 0.036 two-high
    // and 0.056 one-high, yards 6.27 and 6.49, 20+ gains 7.1% and 9.2%,
    // sacks 5.0% each.
    println!("dropbacks by shell           two-high share (real)  EPA two/one  yards two/one  20+ two/one");
    for (k, name, real) in [(0, "middle downs", 0.399), (1, "2nd+ and 8+", 0.477), (2, "2 or less", 0.249)] {
        let (t, o) = (by_shell[1][k], by_shell[0][k]);
        println!(
            "  {:<26} {:.3} ({:.3})        {:+.3}/{:+.3}   {:.2}/{:.2}      {:.3}/{:.3}",
            name,
            t[0] / (t[0] + o[0]).max(1.0),
            real,
            t[1] / t[0].max(1.0),
            o[1] / o[0].max(1.0),
            t[2] / t[0].max(1.0),
            o[2] / o[0].max(1.0),
            t[3] / t[0].max(1.0),
            o[3] / o[0].max(1.0)
        );
    }
    let sum = |two: usize| (0..3).fold([0.0f64; 5], |a, k| std::array::from_fn(|i| a[i] + by_shell[two][k][i]));
    let (t, o) = (sum(1), sum(0));
    println!(
        "  {:<26} {:.3} (0.415)        {:+.3}/{:+.3}   {:.2}/{:.2}      {:.3}/{:.3}   sacks {:.3}/{:.3} (real 0.050/0.050)",
        "all",
        t[0] / (t[0] + o[0]).max(1.0),
        t[1] / t[0].max(1.0),
        o[1] / o[0].max(1.0),
        t[2] / t[0].max(1.0),
        o[2] / o[0].max(1.0),
        t[3] / t[0].max(1.0),
        o[3] / o[0].max(1.0),
        t[4] / t[0].max(1.0),
        o[4] / o[0].max(1.0)
    );
    println!("  real EPA two/one +0.036/+0.056, yards 6.27/6.49, 20+ 0.071/0.092");
    if std::env::var("AFM_SHELL").is_ok() {
        // Real (`shells.json`, throws with an air yard charted): one-high
        // throws 0.908 a dropback, catch 0.624, air 8.20, after the catch
        // 5.31, 20+ in the air 0.125 of throws, 20+ gains a dropback off
        // those 0.040 and off shorter ones 0.050, scrambles 0.038 (20+
        // 0.0024), picks 0.0218 a throw; two-high 0.906, 0.682, 7.07, 5.03,
        // 0.101, 0.034, 0.035, 0.042 (0.0013), 0.0231.
        for (k, name) in [(0, "one-high"), (1, "two-high")] {
            let e = shell_more[k];
            let th = e[1].max(1.0);
            println!(
                "  {name}: throws {:.3} a dropback, catch {:.3}, air {:.2}, after the catch {:.2}, 20+ in the air {:.3}, 20+ off those {:.4} and off shorter {:.4} a dropback, scrambles {:.3} (20+ {:.4}), picks {:.4}",
                e[1] / e[0].max(1.0),
                e[2] / th,
                e[3] / th,
                e[4] / e[2].max(1.0),
                e[5] / th,
                e[6] / e[0].max(1.0),
                e[7] / e[0].max(1.0),
                e[8] / e[0].max(1.0),
                e[9] / e[0].max(1.0),
                e[10] / th
            );
        }
    }
    if std::env::var("AFM_SHELL").is_ok() {
        // Real by FTN's coverage (`shells.json`, `by_coverage`).
        let sh: Value = serde_json::from_str(include_str!("../../../../data/real-world/shells.json")).unwrap();
        let rc = &sh["by_coverage"];
        println!(
            "  by coverage: dropbacks, throws a dropback, catch, air, 20+ in the air, separation on those, 20+ gains a dropback, EPA (real after each)"
        );
        for (k, e) in &cov_more {
            let r = &rc[*k];
            let f = |n: &str| r[n].as_f64().unwrap_or(f64::NAN);
            let th = e[1].max(1.0);
            println!(
                "  {k:<8} {:>6.0}  {:.3} {:.3}  {:.3} {:.3}  {:5.2} {:5.2}  {:.3} {:.3}  {:.2}  {:.3} {:.3}  {:+.3} {:+.3}",
                e[0],
                e[1] / e[0].max(1.0),
                f("throws"),
                e[2] / th,
                f("catch"),
                e[3] / th,
                f("air_yards"),
                e[4] / th,
                f("throws_20_plus_air"),
                e[7] / e[4].max(1.0),
                e[5] / e[0].max(1.0),
                f("gains_20_plus"),
                e[6] / e[0].max(1.0),
                f("epa")
            );
        }
        // Real go routes by coverage (`go_balls.json`).
        let gb: Value = serde_json::from_str(include_str!("../../../../data/real-world/go_balls.json")).unwrap();
        println!(
            "  go, fade and seam balls: throws, share of throws, air, time to throw, catch, breakup, pick (real go after each)"
        );
        for (k, e) in &goes {
            let r = &gb[*k];
            let f = |n: &str| r[n].as_f64().unwrap_or(f64::NAN);
            let n = e[0].max(1.0);
            println!(
                "  {k:<8} {:>6.0}  {:.3} {:.3}  {:4.1} {:4.1}  {:.2} {:.2}  {:.3} {:.3}  {:.3} {:.3}  {:.3} {:.3}",
                e[0],
                e[0] / cov_more[k][1].max(1.0),
                f("share"),
                e[1] / n,
                f("air_yards"),
                e[2] / n,
                f("median_time"),
                e[3] / n,
                f("catch"),
                e[4] / n,
                f("breakup"),
                e[5] / n,
                f("pick")
            );
        }
    }
    if std::env::var("AFM_COVROUTE").is_ok() {
        let et: Value = serde_json::from_str(include_str!("../../../../data/real-world/engine_targets.json")).unwrap();
        let tc = &et["targets_by_route_and_coverage"];
        for (cov, key) in [("Cover 1", "COVER_1"), ("Cover 2", "COVER_2"), ("Cover 3", "COVER_3"), ("2-man", "2_MAN")] {
            let tot: f64 =
                (0..ROUTE_GROUPS.len()).map(|g| cov_route.get(&(cov.to_string(), g)).map_or(0.0, |v| v[0])).sum();
            let mut rtot = 0.0;
            for (_, keys, _) in ROUTE_GROUPS.iter() {
                for k in keys.iter() {
                    rtot += tc[*k][key]["n"].as_f64().unwrap_or(0.0);
                }
            }
            println!("{cov}: route share real catch real ypt real");
            for (g, (name, keys, _)) in ROUTE_GROUPS.iter().enumerate() {
                let (mut n, mut c, mut y) = (0.0, 0.0, 0.0);
                for k in keys.iter() {
                    let r = &tc[*k][key];
                    let rn = r["n"].as_f64().unwrap_or(0.0);
                    n += rn;
                    c += rn * r["catch"].as_f64().unwrap_or(0.0);
                    y += rn * r["ypt"].as_f64().unwrap_or(0.0);
                }
                let v = cov_route.get(&(cov.to_string(), g)).copied().unwrap_or([0.0; 3]);
                println!(
                    "  {name:<22} {:.3} {:.3}  {:.3} {:.3}  {:5.2} {:5.2}",
                    v[0] / tot.max(1.0),
                    n / rtot.max(1.0),
                    v[1] / v[0].max(1.0),
                    c / n.max(1.0),
                    v[2] / v[0].max(1.0),
                    y / n.max(1.0)
                );
            }
        }
    }
    if std::env::var("AFM_LONG").is_ok() {
        for (k, v) in &cov_runs {
            println!(
                "runs vs {k:<12} share {:.3} ypc {:.2} 40+ {:.3} before contact {:.2} box {:.2}",
                v[0] / rn,
                v[1] / v[0],
                v[2] / v[0],
                v[3] / v[0],
                v[4] / v[0]
            );
        }
    }
    let fgr = &real["field_goal_pct_by_distance"];
    for (k, name) in ["under30", "30-39", "40-49", "50+"].iter().enumerate() {
        row(&format!("FG {name} (n={:.0})", fg[k][0]), fg[k][1] / fg[k][0].max(1.0), fgr[name]["pct"].as_f64());
    }
    // College levels: the real cfbfastR figures (2022-24) for the main rows.
    if matches!(level, Level::FBS | Level::FCS) {
        let cr: Value =
            serde_json::from_str(include_str!("../../../../data/real-world/college_game_targets.json")).unwrap();
        let d = &cr["divisions"][if level == Level::FBS { "fbs" } else { "fcs" }];
        let (cp, cq) = (&d["per_team_game"], &d["rates"]);
        println!("{:<28} {:>9} {:>9}", "college (cfbfastR)", "engine", "real");
        row("points", mean, cp["final_score"].as_f64());
        row("plays", g("plays") / n, cp["plays"].as_f64());
        row("pass attempts", g("att") / n, cp["att"].as_f64());
        row("carries", g("carries") / n, cp["carries"].as_f64());
        row("rush yards", g("rush_yards") / n, cp["rush_yards"].as_f64());
        row("pass TD", g("pass_td") / n, cp["pass_td"].as_f64());
        row("rush TD", g("rush_td") / n, cp["rush_td"].as_f64());
        row("sacks", g("sacks") / n, cp["sacks"].as_f64());
        row("interceptions", g("int") / n, cp["int"].as_f64());
        row("completion %", g("cmp") / g("att"), cq["completion_pct"].as_f64());
        row("yards per attempt", ypa, cq["yards_per_attempt"].as_f64());
        row("yards per carry", g("rush_yards") / g("carries"), cq["yards_per_carry"].as_f64());
        row("pass rate", g("dropbacks") / g("plays"), cq["pass_rate"].as_f64());
        row("third down conv", g("third_conv") / g("third"), cq["third_down_conversion"].as_f64());
        row("explosive run rate", g("explosive_run") / g("carries"), cq["explosive_run_rate"].as_f64());
        row("success rate (cfbfastR's)", g("success_cfb") / g("plays"), cq["success_rate"].as_f64());
    }
    // A college division's games against real (realism audit item 6):
    // points, margins and shutouts in its same-division regular-season
    // games (`college_scores.json`, CFBD 2014-25; none for NAIA and junior
    // colleges), and how far apart its teams are: each team's strength in
    // points a game from the margins (`team_ratings`), and a game's own
    // luck about it.
    if level.is_college() || level == Level::HS {
        let cs: Value = serde_json::from_str(include_str!("../../../../data/real-world/college_scores.json")).unwrap();
        // High school's (audit item 7): MaxPreps' scores of the 2020s.
        let hs: Value = serde_json::from_str(include_str!("../../../../data/real-world/hs_scores.json")).unwrap();
        let key = match division {
            "FBS" => "fbs",
            "FCS" => "fcs",
            "D2" => "ii",
            "D3" => "iii",
            _ => "none",
        };
        let d = if level == Level::HS { &hs["all"] } else { &cs["divisions"][key]["all"] };
        let division = if level == Level::HS { "HS" } else { division };
        let margins: Vec<(usize, usize, f64)> = results
            .iter()
            .enumerate()
            .map(|(g, r)| {
                let (h, a) = pair(g);
                (h, a, (r.stats.score[0] - r.stats.score[1]) as f64)
            })
            .collect();
        let abs: Vec<f64> = margins.iter().map(|m| m.2.abs()).collect();
        let share = |f: &dyn Fn(f64) -> bool| abs.iter().filter(|&&x| f(x)).count() as f64 / abs.len().max(1) as f64;
        let shutouts = pts.iter().filter(|&&p| p == 0.0).count() as f64 / pts.len().max(1) as f64;
        println!("{:<28} {:>9} {:>9}", format!("{division} games (CFBD, MaxPreps)"), "engine", "real");
        row("points", mean, d["points_per_team_game"].as_f64());
        row("points sd", sd, d["points_sd"].as_f64());
        row("decided by 8 or less", share(&|x| x <= 8.0), d["decided_by_8_or_less"].as_f64());
        row("decided by 28 or more", share(&|x| x >= 28.0), d["decided_by_28_plus"].as_f64());
        row("shutouts a team game", shutouts, d["shutout_share_of_team_games"].as_f64());
        row("margin either way", abs.iter().sum::<f64>() / abs.len().max(1) as f64, d["margin_abs"].as_f64());
        let n = results.len().max(1) as f64;
        let hi = results.iter().map(|r| r.stats.score[0].max(r.stats.score[1]) as f64).sum::<f64>() / n;
        let lo = results.iter().map(|r| r.stats.score[0].min(r.stats.score[1]) as f64).sum::<f64>() / n;
        row("the winner's points", hi, d["winner_points"].as_f64());
        row("the loser's points", lo, d["loser_points"].as_f64());
        let (r, home, luck) = team_ratings(&margins, teams.len());
        let mut played: Vec<usize> = margins.iter().flat_map(|m| [m.0, m.1]).collect();
        played.sort_unstable();
        played.dedup();
        let mut v: Vec<f64> = played.iter().map(|&i| r[i]).collect();
        v.sort_by(|a, b| b.same_cmp(a));
        let rsd = (v.iter().map(|x| x * x).sum::<f64>() / v.len().max(1) as f64).sqrt();
        let at = |q: f64| v[((v.len() as f64 - 1.0) * q).round() as usize];
        row("teams' strength sd (points)", rsd, d["rating_sd"].as_f64());
        row("a game's own luck (sd)", luck, d["game_sd"].as_f64());
        row("home edge (fitted)", home, None);
        if !v.is_empty() {
            println!(
                "  teams' strength: best {:+.1}, 10th pct from the top {:+.1}, median {:+.1}, 10th pct from the bottom {:+.1}, worst {:+.1} ({} teams)",
                at(0.0),
                at(0.1),
                at(0.5),
                at(0.9),
                at(1.0),
                v.len()
            );
        }
    }
    // AFM_RPO=1: run-pass options, the throws and the handoffs, against FTN's.
    if std::env::var("AFM_RPO").is_ok() {
        rpo_read(&results, level);
    }
    // AFM_BACKS=1: who is on the backs and the tight ends when they are thrown
    // at, and which linebacker has a man on the man calls.
    if std::env::var("AFM_BACKS").is_ok() {
        backs_read(&results, &teams);
    }
    // AFM_DEPTH=1: how deep the throws go by down and field, and the screens.
    if std::env::var("AFM_DEPTH").is_ok() {
        depth_read(&results, level);
    }
    // AFM_LOOKS=1: whom the passer looks at first and why (lane D06).
    if std::env::var("AFM_LOOKS").is_ok() {
        look_read(&results, &teams, level);
    }
    // AFM_KICKS=1: what became of the punts, the place kicks by distance and
    // the kickoff returns, against `college_kicks.json`.
    if std::env::var("AFM_KICKS").is_ok() {
        kick_read(&results, level);
    }
    // AFM_TRIES=1: the tries after touchdowns and what a flag on one led to,
    // against `try_fouls.json`.
    if std::env::var("AFM_TRIES").is_ok() {
        try_read(&results, level);
    }
    // AFM_LATE=1: calls by score and clock (late-game calling, realism audit
    // item 11) against `late_calls.json`.
    if std::env::var("AFM_LATE").is_ok() {
        late_calls(&results, level);
    }
    // AFM_PLAYLOG=<file>: every play's quarter, clock, side, spot, kind
    // and the score before it, for the drives and quarters read; then its
    // distance, first down, completion, pick, lost fumble, air yards,
    // yards after the catch, throwaway, nullified, kick good, touchback,
    // kick distance and return, and last the fair catches, the blocked kicks
    // and the accepted fouls. `to` also marks a missed or blocked field
    // goal and a kick turned over: count turnovers on `int` and `fum`.
    if let Ok(f) = std::env::var("AFM_PLAYLOG") {
        use std::fmt::Write as _;
        let mut out = String::from(
            "game,home,away,q,clock,off,down,yl,kind,yards,td,to,sf,sh,sa,togo,fd,cmp,int,fum,air,yac,thrown_away,nullified,kick_good,touchback,dist,ret,blitz,man,hit,press,ttt,scr,rushers,pa,call,box,bc,dcall,pers,oob,dur,drop,pbu,sep,fc,blk,pens,route\n",
        );
        for (g, r) in results.iter().enumerate() {
            let (h, a) = pair(g);
            for pl in &r.stats.plays {
                let _ = writeln!(
                    out,
                    "{g},{h},{a},{},{:.0},{},{},{:.0},{:?},{:.0},{},{},{},{},{},{:.1},{},{},{},{},{:.1},{:.1},{},{},{},{},{:.1},{:.1},{},{},{},{},{:.2},{},{},{},{},{},{:.1},{},{},{},{},{},{},{:.1},{},{},{},{}",
                    pl.quarter,
                    pl.clock,
                    pl.offense,
                    pl.down,
                    pl.yardline_100,
                    pl.kind,
                    pl.yards,
                    pl.touchdown as u8,
                    pl.turnover as u8,
                    pl.safety as u8,
                    pl.score[0],
                    pl.score[1],
                    pl.togo,
                    pl.first_down as u8,
                    pl.complete as u8,
                    pl.interception as u8,
                    pl.fumble_lost as u8,
                    pl.air_yards,
                    pl.yac,
                    pl.throw_away as u8,
                    pl.nullified as u8,
                    pl.kick_good as u8,
                    pl.touchback as u8,
                    pl.kick_distance,
                    pl.return_yards,
                    pl.blitz as u8,
                    pl.coverage_man as u8,
                    !pl.hits.is_empty() as u8,
                    pl.pressured as u8,
                    pl.time_to_throw,
                    pl.scramble as u8,
                    pl.rushed.count_ones(),
                    pl.play_action as u8,
                    pl.call.replace(',', " "),
                    pl.box_count,
                    pl.before_contact,
                    pl.defense_call.replace(',', " "),
                    pl.personnel.replace(',', " "),
                    pl.out_of_bounds as u8,
                    pl.duration,
                    pl.drop as u8,
                    pl.pbu.is_some() as u8,
                    pl.separation,
                    pl.fair_catch as u8,
                    pl.blocked as u8,
                    pl.penalties.iter().filter(|p| p.4).count(),
                    pl.route
                );
            }
        }
        std::fs::write(&f, out).unwrap();
    }
    // AFM_BATTERED=1: the dropback after a sack or a hit as he threw against
    // the ones around it, beside the real plays (Gen 2 D07).
    if std::env::var("AFM_BATTERED").is_ok() {
        let sides: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        afm_tools::battered::print(&afm_tools::battered::rows(&results, &sides), results.len());
    }
    // AFM_GASH=file.csv: every scrimmage snap as a row, for how defenses
    // answer a run that is working (`run_answers.py rows file.csv` beside the real
    // slopes in `run_answers.json`).
    if let Ok(path) = std::env::var("AFM_GASH") {
        let sides: Vec<(usize, usize)> = (0..results.len()).map(&pair).collect();
        let sharp: Vec<f64> = teams.iter().map(|t| t.staff.defense.adaptation).collect();
        gash_rows(&results, &sides, &sharp, &path);
    }
    // The NFL's clubs, how far apart and how lucky (logic lane L1, champions
    // who repeat): each club's strength in points a game from the margins
    // (`team_ratings`), the games' own luck about it, and how often the
    // stronger club wins by the fitted spread, against nflverse 1999-2024
    // (`nfl_history.json` parity and closing lines). Real luck is about each
    // season's ratings, so it also holds the season's injuries and form.
    if level == Level::NFL {
        let h: Value = serde_json::from_str(include_str!("../../../../data/real-world/nfl_history.json")).unwrap();
        let p = &h["parity"];
        let margins: Vec<(usize, usize, f64)> = results
            .iter()
            .enumerate()
            .map(|(g, r)| {
                let (h, a) = pair(g);
                (h, a, (r.stats.score[0] - r.stats.score[1]) as f64)
            })
            .collect();
        let (r, home, luck) = team_ratings(&margins, teams.len());
        // The fit's degrees of freedom put back, as in the real one.
        let (m, n) = (margins.len() as f64, teams.len() as f64);
        let luck = if m > n + 1.0 { luck * (m / (m - n)).sqrt() } else { luck };
        let mut v: Vec<f64> = r.clone();
        v.sort_by(|a, b| b.same_cmp(a));
        let rsd = (v.iter().map(|x| x * x).sum::<f64>() / v.len().max(1) as f64).sqrt();
        // The fitted ratings carry each club's own games' noise.
        let per_team = 2.0 * margins.len() as f64 / teams.len().max(1) as f64;
        let true_sd = (rsd * rsd - luck * luck / per_team.max(1.0)).max(0.0).sqrt();
        println!("{:<28} {:>9} {:>9}", "NFL clubs (nflverse 99-24)", "engine", "real");
        row("clubs' strength sd (points)", true_sd, p["true_strength_sd"].as_f64());
        row("a game's own luck (sd)", luck, p["game_sd_about_srs"].as_f64());
        row("strength over luck", true_sd / luck.max(1e-9), None);
        row("home edge (fitted)", home, p["home_edge_fitted"].as_f64());
        if v.len() > 3 {
            println!(
                "  clubs' strength: best {:+.1}, 2nd {:+.1}, 4th {:+.1}, median {:+.1}, worst {:+.1}",
                v[0],
                v[1],
                v[3],
                v[v.len() / 2],
                v[v.len() - 1]
            );
        }
        // The favourite by the fitted spread against the closing line's.
        let fav = &h["betting_lines"]["favorite_win_rate_by_spread"];
        let bins = [("0_2.5", 0.0, 2.75), ("3_3.5", 2.75, 3.75), ("4_6.5", 3.75, 6.75), ("7_9.5", 6.75, 9.75)];
        let bins = bins.into_iter().chain([("10_13.5", 9.75, 13.75), ("14_plus", 13.75, f64::MAX)]);
        for (key, lo, hi) in bins {
            let (mut n, mut won) = (0.0f64, 0.0f64);
            for &(hh, a, m) in &margins {
                let e = r[hh] - r[a] + home;
                if e.abs() >= lo && e.abs() < hi && m != 0.0 {
                    n += 1.0;
                    won += f64::from(u8::from((m > 0.0) == (e > 0.0)));
                }
            }
            if n > 0.0 {
                row(&format!("favourite wins, {key}"), won / n, fav[key]["fav_win"].as_f64());
            }
        }
        // How the two sides' points move together. Real scores are near
        // independent (-0.034), and after each club's offense and defense
        // the two sides' luck in a game barely moves together (0.041): a
        // game's luck is the two sides' luck added. Where it moves together
        // it cancels in the margin, and the stronger club wins more often.
        let corr = |x: &[f64], y: &[f64]| {
            let n = x.len().max(1) as f64;
            let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
            let c = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>();
            let vx = x.iter().map(|a| (a - mx).same_powi(2)).sum::<f64>();
            let vy = y.iter().map(|b| (b - my).same_powi(2)).sum::<f64>();
            c / (vx * vy).sqrt().max(1e-9)
        };
        let sd = |x: &[f64]| {
            let n = x.len().max(1) as f64;
            let m = x.iter().sum::<f64>() / n;
            (x.iter().map(|t| (t - m).same_powi(2)).sum::<f64>() / n).sqrt()
        };
        // A side's points in quarters `q0..q1` (the fourth with overtime).
        let part = |r: &afm_engine::game::GameResult, k: usize, q0: usize, q1: usize| -> f64 {
            if q1 >= 4 {
                let before: i32 = r.stats.quarters.iter().take(q0).map(|q| q[k]).sum();
                (r.stats.score[k] - before) as f64
            } else {
                r.stats.quarters.iter().skip(q0).take(q1 - q0).map(|q| q[k] as f64).sum()
            }
        };
        let fit = |q0: usize, q1: usize| {
            let sc: Vec<(usize, usize, f64, f64)> = results
                .iter()
                .enumerate()
                .map(|(g, r)| {
                    let (h, a) = pair(g);
                    (h, a, part(r, 0, q0, q1), part(r, 1, q0, q1))
                })
                .collect();
            points_ratings(&sc, teams.len())
        };
        let (h_pts, a_pts): (Vec<f64>, Vec<f64>) =
            results.iter().map(|r| (r.stats.score[0] as f64, r.stats.score[1] as f64)).unzip();
        let total: Vec<f64> = h_pts.iter().zip(&a_pts).map(|(x, y)| x + y).collect();
        let one: Vec<f64> = h_pts.iter().chain(&a_pts).copied().collect();
        row("two sides' points, corr", corr(&h_pts, &a_pts), p["points_corr_home_away"].as_f64());
        row("game total sd", sd(&total), p["game_total_sd"].as_f64());
        row("one side's points sd", sd(&one), p["side_points_sd"].as_f64());
        let (o, dd, left) = fit(0, 4);
        let (lh, la): (Vec<f64>, Vec<f64>) = left.iter().cloned().unzip();
        let lucks: Vec<f64> = lh.iter().chain(&la).copied().collect();
        row("  luck on the two sides, corr", corr(&lh, &la), p["luck_corr_home_away"].as_f64());
        let dof = if m > n + 1.0 { (m / (m - n)).sqrt() } else { 1.0 };
        row("  one side's luck sd", sd(&lucks) * dof, p["side_luck_sd"].as_f64());
        row("  offense against points given up", corr(&o, &dd), p["offense_against_allowed_corr"].as_f64());
        // Quarter by quarter: in real games one side's points in a quarter
        // come out of the other's (the ball and the clock are shared), so
        // the two sides' luck pulls apart in each of the first three.
        let real_q = &p["quarter_luck_corr"];
        for q in 0..4 {
            let (_, _, left) = fit(q, q + 1);
            let (lh, la): (Vec<f64>, Vec<f64>) = left.iter().cloned().unzip();
            row(&format!("  quarter {} luck, corr", q + 1), corr(&lh, &la), real_q[q].as_f64());
        }
        // Where the next drive starts (yards to the goal) after a kickoff
        // and after a punt: real 2025 69.1 and 76.5 (nflverse), before 2024
        // the same. A start after a score far ahead of the one after a punt
        // gives each score a share of the other side's next drive.
        let scrim = |k: &PlayType| {
            matches!(
                k,
                PlayType::Pass
                    | PlayType::Run
                    | PlayType::Sack
                    | PlayType::Scramble
                    | PlayType::Kneel
                    | PlayType::Spike
                    | PlayType::Punt
                    | PlayType::FieldGoal
            )
        };
        let (mut after_ko, mut after_punt) = (Vec::new(), Vec::new());
        for r in &results {
            let pl = &r.stats.plays;
            for (i, x) in pl.iter().enumerate() {
                if !matches!(x.kind, PlayType::Kickoff | PlayType::Punt) {
                    continue;
                }
                if let Some(n) = pl[i + 1..].iter().find(|n| scrim(&n.kind)).filter(|n| n.offense != x.offense) {
                    if x.kind == PlayType::Kickoff { &mut after_ko } else { &mut after_punt }.push(n.yardline_100);
                }
            }
        }
        let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len().max(1) as f64;
        row("drive start after a kickoff", mean(&after_ko), p["start_after_kickoff_2025"].as_f64());
        row("  its sd", sd(&after_ko), p["start_after_kickoff_sd_2025"].as_f64());
        row("drive start after a punt", mean(&after_punt), p["start_after_punt_2025"].as_f64());
        // How returns spread (field position lane, 2026-12-10): the
        // returned kickoffs from the book's line and the returned punts,
        // their sd and quantiles, against nflverse's 2025 regular season
        // (2,056 kickoff returns from the 35, 827 punt returns).
        let (mut kr, mut pr) = (Vec::new(), Vec::new());
        for r in &results {
            for x in &r.stats.plays {
                let ret = x.returner.is_some() && !x.touchback && !x.fair_catch && !x.blocked;
                if ret && x.kind == PlayType::Kickoff && x.call == "kickoff" {
                    kr.push(x.return_yards);
                } else if ret && x.kind == PlayType::Punt {
                    pr.push(x.return_yards);
                }
            }
        }
        let quant = |v: &mut Vec<f64>, real: &str| {
            v.sort_by(f64::same_cmp);
            let q = |f: f64| v.get(((v.len() as f64 - 1.0) * f).round() as usize).copied().unwrap_or(0.0);
            format!(
                "sd {:.1}, 5/10/25/50/75/90/95/99%: {:.0}/{:.0}/{:.0}/{:.0}/{:.0}/{:.0}/{:.0}/{:.0} (real 2025 {real})",
                sd(v),
                q(0.05),
                q(0.10),
                q(0.25),
                q(0.50),
                q(0.75),
                q(0.90),
                q(0.95),
                q(0.99)
            )
        };
        println!("kickoff returns ({}): {}", kr.len(), quant(&mut kr, "sd 8.7, 16/18/22/25/29/33/38/57"));
        println!("punt returns ({}): {}", pr.len(), quant(&mut pr, "sd 12.7, 0/0/3/8/13/19/27/74"));
        // AFM_SCORES=<file>: every game's two scores by half and through
        // three quarters, drives, plays, turnovers and yards, for a closer
        // read beside nflverse's games.
        if let Ok(f) = std::env::var("AFM_SCORES") {
            let mut out = String::from("home,away,hp,ap,h1,a1,h3,a3,dh,da,ph,pa,ot,toh,toa,yh,ya\n");
            for (g, r) in results.iter().enumerate() {
                let (h, a) = pair(g);
                let q = |n: usize, k: usize| r.stats.quarters.iter().take(n).map(|q| q[k]).sum::<i32>();
                let t = &r.stats.team;
                out += &format!(
                    "{h},{a},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.0},{:.0}\n",
                    r.stats.score[0],
                    r.stats.score[1],
                    q(2, 0),
                    q(2, 1),
                    q(3, 0),
                    q(3, 1),
                    t[0].drives,
                    t[1].drives,
                    t[0].plays,
                    t[1].plays,
                    r.stats.overtime as u8,
                    t[0].turnovers,
                    t[1].turnovers,
                    t[0].yards,
                    t[1].yards
                );
            }
            std::fs::write(&f, out).unwrap();
        }
    }
    if level == Level::HS {
        hs_season_spread(&results, &pair, teams.len());
        hs_lines(&results);
        hs_kicks(&results);
    }
    if std::env::var("AFM_BUDGET").is_ok() {
        clock_budget(&results);
    }
    if qb_stats {
        let c: Vec<u64> =
            afm_engine::game::scrimmage::QB_WHY.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect();
        let total = c.iter().sum::<u64>().max(1) as f64;
        let names =
            ["read 1", "read 2", "read 3", "read 4+", "any open late", "checkdown", "forced", "throwaway", "scramble"];
        for (n, v) in names.iter().zip(&c) {
            println!("  QB choice {n:<14} {:.3}", *v as f64 / total);
        }
        let cc: Vec<u64> = afm_engine::game::scrimmage::QB_WHY_COV
            .iter()
            .map(|x| x.load(std::sync::atomic::Ordering::Relaxed))
            .collect();
        for (ci, cn) in ["C0", "C1", "C2", "T2", "C3", "C4", "2M", "C6"].iter().enumerate() {
            let row = &cc[ci * 9..ci * 9 + 9];
            let t = row.iter().sum::<u64>().max(1) as f64;
            let s: Vec<String> = row.iter().map(|v| format!("{:.3}", *v as f64 / t)).collect();
            println!("  QB choice {cn}: {}", s.join(" "));
        }
        // The read thrown as FTN charts it (engine gaps item 15): by why he
        // chose him, frozen when he decided, and the thrown man's place in
        // the progression; out of the pocket in the drill apart.
        let rt: Vec<f64> = afm_engine::game::scrimmage::READ_THROWN
            .iter()
            .map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64)
            .collect();
        let all = rt.iter().sum::<f64>().max(1.0);
        println!(
            "  read thrown (share of throws, screens out), by why down and his place in the reads across: 1st 2nd 3rd 4th+ none"
        );
        for (k, n) in
            ["read 1", "read 2", "read 3", "read 4+", "any open late", "checkdown", "forced"].iter().enumerate()
        {
            for (part, tag) in [(0, "pocket"), (7, "drill")] {
                let row = &rt[(part + k) * 5..(part + k) * 5 + 5];
                if row.iter().sum::<f64>() > 0.0 {
                    let s: Vec<String> = row.iter().map(|v| format!("{:.3}", v / all)).collect();
                    println!("    {n:<14} {tag:<6} {}", s.join(" "));
                }
            }
        }
        // FTN's classes (the checkdown lane, `scrimmage::read_thrown`): his
        // first read (the hot throw under the gun too), a later read, the
        // checkdown (a throw he made as his checkdown, to a man on his
        // check-release, or short after his reads ran out) and the scramble
        // drill; each with its time to throw, aim, outcome and groups, then
        // the checkdown's share by down, coverage, rushers and time, against
        // FTN 2022-24 with designed throws and throwaways out
        // (`data/real-world/checkdowns.json`). The read-order lane's line
        // read every throw after his reads ran out as the checkdown, hot
        // throws against the blitz among them, against FTN's shares with
        // the throwaways in (0.592, 0.136, 0.164, 0.109).
        {
            use std::sync::atomic::Ordering::Relaxed;
            let real: Value =
                serde_json::from_str(include_str!("../../../../data/real-world/checkdowns.json")).unwrap();
            let f = |v: &Value| v.as_f64().unwrap_or(0.0);
            let load =
                |a: &[std::sync::atomic::AtomicU64]| a.iter().map(|x| x.load(Relaxed) as f64).collect::<Vec<f64>>();
            let fr = load(&afm_engine::game::scrimmage::FTN_READ);
            let fs: Vec<f64> = afm_engine::game::scrimmage::FTN_SUMS.iter().map(|x| x.load(Relaxed) as f64).collect();
            let sp = load(&afm_engine::game::scrimmage::FTN_SPLIT);
            let tot = (0..4).map(|c| fs[c * 6]).sum::<f64>().max(1.0);
            let keys = ["first_read", "later_read", "checkdown", "scramble_drill"];
            println!(
                "  read thrown as FTN charts it   share  real   ttt  real    aim  real  catch  real  yds/tgt real    int   real |  WR   real   TE   real  back  real"
            );
            for (c, n) in ["first read", "a later read", "checkdown", "scramble drill"].iter().enumerate() {
                let k = fs[c * 6].max(1.0);
                let g = (0..4).map(|g| fr[c * 4 + g]).sum::<f64>().max(1.0);
                let r = &real["classes"][keys[c]];
                println!(
                    "    {n:<27} {:.3} {:.3}  {:.2} {:.2}  {:5.1} {:5.1}  {:.3} {:.3}  {:5.2} {:5.2}  {:.4} {:.4} | {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
                    fs[c * 6] / tot,
                    f(&r["share"]),
                    fs[c * 6 + 1] / 1000.0 / k,
                    f(&r["time_to_throw"]),
                    fs[c * 6 + 2] / 1000.0 / k,
                    f(&r["air_yards"]),
                    fs[c * 6 + 3] / k,
                    f(&r["catch"]),
                    fs[c * 6 + 4] / 1000.0 / k,
                    f(&r["yards_a_target"]),
                    fs[c * 6 + 5] / k,
                    f(&r["int"]),
                    fr[c * 4] / g,
                    f(&r["groups"]["WR"]),
                    fr[c * 4 + 1] / g,
                    f(&r["groups"]["TE"]),
                    fr[c * 4 + 2] / g,
                    f(&r["groups"]["back"])
                );
            }
            let backs: f64 = (0..4).map(|c| fr[c * 4 + 2]).sum::<f64>().max(1.0);
            let by: Vec<String> = (0..4).map(|c| format!("{:.3}", fr[c * 4 + 2] / backs)).collect();
            let rb: Vec<String> =
                keys.iter().map(|k| format!("{:.3}", f(&real["backs"]["by_class_designed_out"][*k]))).collect();
            println!("    backs' targets by class      {} (FTN {})", by.join(" "), rb.join(" "));
            let ck = |a: usize, n: usize| -> String {
                (0..n)
                    .map(|k| {
                        let all = sp[a + 2 * k] + sp[a + 2 * k + 1];
                        if all > 0.0 { format!("{:.3}", sp[a + 2 * k + 1] / all) } else { "  -  ".to_string() }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let rk =
                |v: &Value, ks: &[&str]| ks.iter().map(|k| format!("{:.3}", f(&v[*k]))).collect::<Vec<_>>().join(" ");
            println!(
                "    checkdown share by down 1-4  {} (FTN {})",
                ck(0, 4),
                rk(&real["checkdown_by_down"], &["1", "2", "3", "4"])
            );
            println!(
                "      third down, 1-3 4-6 7-10 11+ to go {} (FTN {})",
                ck(8, 4),
                rk(&real["checkdown_third_down_by_distance"], &["1-3", "4-6", "7-10", "11+"])
            );
            println!(
                "      against man, zone          {} (FTN {})",
                ck(16, 2),
                rk(&real["checkdown_by_coverage"], &["man", "zone"])
            );
            println!(
                "      rushers 3, 4, 5, 6, 7+     {} (FTN {})",
                ck(20, 5),
                rk(&real["checkdown_by_rushers"], &["3", "4", "5", "6", "7"])
            );
            let pocket = sp[30..54].iter().sum::<f64>().max(1.0);
            println!("    from the pocket by time to throw: first read, later, checkdown, share of throws (FTN)");
            for (b, n) in
                ["under 2.0 s", "2.0-2.5 s", "2.5-3.0 s", "3.0-3.5 s", "3.5-4.0 s", "4.0 s or more"].iter().enumerate()
            {
                let row = &sp[30 + b * 4..34 + b * 4];
                let all = row.iter().sum::<f64>().max(1.0);
                let key = ["<2.0", "2.0-2.5", "2.5-3.0", "3.0-3.5", "3.5-4.0", "4.0+"][b];
                let r = &real["in_pocket_by_time_to_throw"][key];
                println!(
                    "      {n:<13} {:.3} {:.3} {:.3} {:.3} ({})",
                    row[0] / all,
                    row[1] / all,
                    row[2] / all,
                    all / pocket,
                    rk(r, &["first_read", "later_read", "checkdown", "share_of_throws"])
                );
            }
        }
        let sd: Vec<u64> = afm_engine::game::scrimmage::THROW_SD
            .iter()
            .map(|x| x.load(std::sync::atomic::Ordering::Relaxed))
            .collect();
        for (k, n) in ["under 10", "10-20", "over 20"].iter().enumerate() {
            println!("  throw miss sd {n:<9} {:.2} yd", sd[2 * k] as f64 / 1000.0 / sd[2 * k + 1].max(1) as f64);
        }
        let throws = (sd[1] + sd[3] + sd[5]).max(1) as f64;
        let batted = afm_engine::game::scrimmage::BATTED.load(std::sync::atomic::Ordering::Relaxed);
        println!("  batted at the line {:.1}% of throws", 100.0 * batted as f64 / throws);
    }
    if std::env::var("AFM_RUNDIAG").is_ok() {
        let pairs: Vec<(usize, usize)> = (0..games).map(pair).collect();
        run_diag(&results, &pos_of, &pairs, &teams);
        block_rates(&results, &pos_of);
        // Each level's own real run-length curve (engine gaps item 29): the
        // NFL's for the NFL alone, cfbfastR's for FBS and FCS, none below.
        let real_key = match level {
            Level::NFL if book.is_none() => Some("nfl"),
            Level::FBS => Some("fbs"),
            Level::FCS => Some("fcs"),
            _ => None,
        };
        sf9_diag(&results, &pos_of, real_key);
        // Who starts the tackle on designed runs, by his block at the hit
        // (scheme-fit item 7, `sim::FIRST_TACKLE_BLOCK`).
        let h: Vec<f64> = afm_engine::game::sim::FIRST_TACKLE_BLOCK
            .iter()
            .map(|a| a.load(std::sync::atomic::Ordering::Relaxed) as f64)
            .collect();
        let n: f64 = h.iter().sum::<f64>().max(1.0);
        println!(
            "  the hit that starts the tackle on designed runs, by the tackler's block then: free {:.3}, on a block he isn't winning (w <= 0) {:.3}, winning it at w up to 0.3 {:.3}, 0.3-0.6 {:.3}, past 0.6 {:.3}",
            h[0] / n,
            h[1] / n,
            h[2] / n,
            h[3] / n,
            h[4] / n
        );
    }
    if std::env::var("AFM_RECDIAG").is_ok() {
        rec_diag(&results, &teams);
    }
    if std::env::var("AFM_PICKS").is_ok() {
        pick_diag(&results, &pos_of);
    }
    if std::env::var("AFM_GAPS").is_ok() {
        gaps_counts(&results, &pos_of, level);
        foul_counts(&results, level);
        red_zone_counts(&results, level);
        goal_line_runs(&results, &pos_of, level);
        off_script_counts(&results);
        clock_gap_counts(&results, level);
        kneel_counts(&results, level);
    }
    if !burners.is_empty() {
        println!(
            "\nBurner proof (AFM_BURNER): per team game, teammates' catches under 10 air yards {:.2}, their yards after the catch {:.2} a catch; the burner {:.2} targets, {:.2} catches, {:.1} yards; two-high on {:.1}% of passes",
            bp[0] / n,
            bp[1] / bp[0].max(1.0),
            bp[2] / n,
            bp[3] / n,
            bp[4] / n,
            100.0 * bp[5] / bp[6].max(1.0)
        );
    }
}

/// The real defenders' numbers `defenders_read` prints beside the engine's:
/// FBS 2024-25 from ESPN's boxes (every game an FBS team played, seasons of
/// about 13 games), the NFL's regular seasons 2021-24 from nflverse (17
/// games). All of it is read from `data/real-world/defenders.json`
/// (`data/real-world/scripts/defenders.py`).
struct DefReal {
    /// A team game's tackles, solo tackles, sacks and tackles for loss. The
    /// NFL's solo is the gamebook's: the tackles one man made alone and the
    /// first men of the tackles written with an assist.
    game: String,
    /// The nth best a year (1 2 3 5 10 25 50 100 200) and the men a year at or over four marks.
    sacks: ([f64; 9], [(f64, f64); 4]),
    tfl: ([f64; 9], [(f64, f64); 4]),
    tackles: ([f64; 9], [(f64, f64); 4]),
    /// The NFL's ladders with every man on the field for 17 full games
    /// (sacks, tackles for loss, tackles; empty at FBS: no snap counts):
    /// the read-out's starters never miss a game, so these are the ones to
    /// read them against.
    full: [Option<String>; 3],
    /// A team's tackles by rank, over a season and within one game.
    season_ranks: String,
    game_ranks: String,
    /// The same inside the line, the linebackers and the backs.
    group_ranks: String,
    /// A team game's tackles, sacks and tackles for loss by group.
    groups: String,
    /// A team leader's share and count: sacks, tackles for loss, tackles.
    leaders: String,
    /// The NFL's snap shares by rank in a game (Pro Football Reference),
    /// and from its plays (2023-24) the credits a 100 snaps by listed
    /// position with the men on the field, and the credits each kind of
    /// play gives (empty at FBS: no college snaps or tacklers by play).
    snaps: String,
    rates: String,
    plays: String,
    /// The NFL's runs by yards and catches by yards after the catch (share,
    /// two men in on a tackled play, out of bounds), and the credits on a
    /// carrier's play that ends out of bounds.
    depths: String,
    /// The NFL's kicking teams and the credits on kicks by position, and
    /// the backs a defense plays by the receivers and the down (2023-24).
    kicks: Option<String>,
    packages: Option<String>,
    /// How far the NFL's defenses differ in their packages (team seasons).
    teams: Option<String>,
    /// The NFL's pass rush by the backs on the field.
    rush: Option<String>,
    /// FBS team games by the final margin.
    margins: Option<String>,
    /// The NFL's tacklers on designed runs and on catches by the play's
    /// length (2023-24): who made a tackle alone and who shared one by
    /// listed position, how the scorer wrote it, the credits a 100 plays
    /// and the pairs on a shared run tackle. Lines for [runs, catches],
    /// then the two lines under them.
    tacklers: Option<([Vec<String>; 2], String, String)>,
}

impl DefReal {
    fn of(level: Level) -> DefReal {
        let all: Value = serde_json::from_str(include_str!("../../../../data/real-world/defenders.json")).unwrap();
        let (key, name, label) = if level == Level::NFL {
            ("nfl", "real NFL 2021-24", "by listed group (3-4 edges are listed LB)")
        } else {
            ("fbs", "real FBS 2024-25", "by roster label (some edges are listed LB)")
        };
        let v = &all[key];
        let f = |x: &Value| x.as_f64().unwrap_or(0.0);
        let arr = |x: &Value| -> Vec<f64> { x.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default() };
        let line = |x: &Value, d: usize| arr(x).iter().map(|y| format!("{y:.d$}")).collect::<Vec<_>>().join(" ");
        let ladder = |k: &str| -> [f64; 9] {
            let a = arr(&v["ladder"][k]);
            std::array::from_fn(|i| a.get(i).copied().unwrap_or(0.0))
        };
        let over = |k: &str, marks: [f64; 4]| -> [(f64, f64); 4] {
            marks.map(|m| (m, f(&v["a_year_at_or_over"][k][format!("{m:.0}").as_str()])))
        };
        let pg = &v["per_team_game"];
        let (sr, gr) = (&v["tackles_by_season_ranks"], &v["tackles_by_game_ranks"]);
        let names = ["line", "linebackers", "backs"];
        let group_ranks = names
            .iter()
            .map(|g| {
                let x = &v["by_group"][*g];
                format!(
                    "{g} {} ({:.2} men) | a season: {}",
                    line(&x["game_ranks_1_8"], 2),
                    f(&x["men_with_a_tackle"]),
                    line(&x["season_ranks_1_6_a_team_game"], 2)
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        let groups = names
            .iter()
            .map(|g| {
                let a = arr(&v["by_group"][*g]["a_team_game"]);
                format!("{g} {:.1}, {:.2}, {:.2}", a[0], a[1], a[2])
            })
            .collect::<Vec<_>>()
            .join("; ");
        let lead =
            |k: &str| format!("{:.3}, {:.1}", f(&v["team_leader"][k]["share"]), f(&v["team_leader"][k]["count"]));
        let listed = ["DE", "DT", "LB", "CB", "S"];
        let depths = if level == Level::NFL {
            let d = &v["pbp"]["depths"];
            let bins = |x: &Value, keys: &[&str], names: &[&str]| {
                keys.iter()
                    .zip(names.iter())
                    .map(|(k, n)| {
                        let a = arr(&x[*k]);
                        format!("{n} {:.3}, two men {:.3}, out of bounds {:.3}", a[0], a[1], a[2])
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            let ob = &v["pbp"]["carried_out_of_bounds"];
            format!(
                "real NFL 2023-24 runs by yards: {} | catches by yards after the catch: {} | a carrier out of bounds {:.2} a team game, credits none {:.3}, one {:.3}, two {:.3}",
                bins(
                    &d["runs_by_yards"],
                    &["-99_0", "0_3", "3_6", "6_10", "10_20", "20_999"],
                    &["<0", "0-3", "3-6", "6-10", "10-20", "20+"]
                ),
                bins(
                    &d["catches_by_yards_after_the_catch"],
                    &["-99_3", "3_6", "6_10", "10_20", "20_999"],
                    &["<3", "3-6", "6-10", "10-20", "20+"]
                ),
                f(&ob["a_team_game"]),
                f(&ob["credits"]["0"]),
                f(&ob["credits"]["1"]),
                f(&ob["credits"]["2"]),
            )
        } else {
            String::new()
        };
        let (snaps, rates, plays) = if level == Level::NFL {
            let s = &v["snap_share_by_rank_in_a_game"];
            let shares = listed
                .iter()
                .map(|g| format!("{g} {} ({:.2})", line(&s[*g]["ranks_1_6"], 2), f(&s[*g]["on_the_field"])))
                .collect::<Vec<_>>()
                .join("; ");
            let pb = &v["pbp"];
            let per = ["DE", "OLB", "DT", "LB", "CB", "S"]
                .iter()
                .map(|g| {
                    let a = arr(&pb["credits_a_100_snaps"][*g]);
                    format!(
                        "{g} {:.2} / {:.2} / {:.2} ({:.2} on the field)",
                        a[0],
                        a[1],
                        a[2],
                        f(&pb["on_the_field"][*g])
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let kinds = ["runs", "scrambles", "sacks", "catches", "interceptions"]
                .iter()
                .map(|k| {
                    let a = arr(&pb["by_play"][*k]);
                    format!("{k} {:.2}, {:.3}, {:.3}, {:.3}", a[0], a[1], a[2], a[3])
                })
                .collect::<Vec<_>>()
                .join("; ");
            let (sc, un, ob) = (&pb["scrimmage"], &pb["untackled_a_team_game"], &pb["out_of_bounds"]);
            (
                format!("{name} by listed position (3-4 edges are listed LB), by rank (on the field a snap): {shares}"),
                format!("real NFL 2023-24 plays by listed position (OLB: 3-4 edges and some 4-3 linebackers): {per}"),
                format!(
                    "real NFL 2023-24 plays: credits {:.2} a team game on {:.1} plays, two men {:.3} | untackled: incomplete {:.2}, touchdown {:.2}, out of bounds {:.2}, other {:.2} | out of bounds {:.2}, with a tackler {:.3} | {kinds}",
                    f(&sc["credits_a_team_game"]),
                    f(&sc["plays_a_team_game"]),
                    f(&sc["two_or_more"]),
                    f(&un["incomplete"]),
                    f(&un["touchdown"]),
                    f(&un["out_of_bounds"]),
                    f(&un["other"]),
                    f(&ob["a_team_game"]),
                    f(&ob["with_a_tackler"]),
                ),
            )
        } else {
            (String::new(), String::new(), String::new())
        };
        let (kicks, packages) = if level == Level::NFL {
            let k = &v["pbp"]["kicks"];
            let list = |x: &Value, d: usize| {
                x.as_object()
                    .map(|m| m.iter().map(|(a, b)| format!("{a} {:.d$}", f(b))).collect::<Vec<_>>().join(", "))
                    .unwrap_or_default()
            };
            let kicks = ["kickoff", "punt"]
                .iter()
                .map(|kind| {
                    format!(
                        "{kind}s {:.2} a team game: the kicking team's men a kick {} | tackles a team game by position {}",
                        f(&k["a_team_game"][*kind]),
                        list(&k["kicking_team_by_position"][*kind], 2),
                        list(&k["credits_a_team_game_by_position"][*kind], 2),
                    )
                })
                .collect::<Vec<_>>()
                .join(" || ");
            let pk = &v["pbp"]["packages"];
            let cols = ["early", "3rd 1-2", "3rd 3-6", "3rd 7+"];
            let rows = (1..=4)
                .map(|w| {
                    let r = &pk[w.to_string().as_str()];
                    let cells = (0..4)
                        .map(|c| {
                            let a = arr(&r[c]);
                            format!("{} {:.3}/{:.3}/{:.3}", cols[c], a[0], a[1], a[2])
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{w} WR {cells}")
                })
                .collect::<Vec<_>>()
                .join("; ");
            let dbs = &v["pbp"]["defensive_backs_on_the_field"];
            let saf = &v["pbp"]["safeties_on_the_field"];
            let three = |k: &str| {
                arr(&pk["three_or_more_safeties"][k]).iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join("/")
            };
            let rows = format!(
                "{rows} | three or more safeties by the receivers: with five backs {}, with six {}",
                three("five_backs"),
                three("six_backs")
            );
            let packages = format!(
                "backs (3 4 5 6 7) {:.3}/{:.3}/{:.3}/{:.3}/{:.3} | safeties (0-4) {:.3}/{:.3}/{:.3}/{:.3}/{:.3} | {rows}",
                f(&dbs["3"]),
                f(&dbs["4"]),
                f(&dbs["5"]),
                f(&dbs["6"]),
                f(&dbs["7"]),
                f(&saf["0"]),
                f(&saf["1"]),
                f(&saf["2"]),
                f(&saf["3"]),
                f(&saf["4"]),
            );
            (Some(kicks), Some(packages))
        } else {
            (None, None)
        };
        let teams = (level == Level::NFL).then(|| {
            let t = &v["pbp"]["packages"]["teams"];
            let one = |k: &str| {
                let a = arr(&t[k]);
                format!("{:.3} {:.3} {:.3} ({:.2})", a[1], a[2], a[3], a[4])
            };
            format!(
                "five or more backs {}, six {} | five or more against two receivers early {} | six against three on third and 7+ {} | a third safety with five backs {} | five with six r {:.2}, a club's own a season later {:.2} and {:.2}",
                one("five_or_more"),
                one("six_or_more"),
                one("five_or_more_two_receivers_early"),
                one("six_three_receivers_third_and_7"),
                one("third_safety_with_five_backs"),
                f(&t["five_with_six_r"]),
                f(&t["season_to_season_r"]["five_or_more"]),
                f(&t["season_to_season_r"]["six_or_more"]),
            )
        });
        let rush = (level == Level::NFL).then(|| {
            let t = &v["pbp"]["packages"]["rush"];
            ["four_backs", "five_backs", "six_backs", "all"]
                .iter()
                .map(|k| {
                    let a = arr(&t[*k]);
                    format!("{:.3} {:.2} {:.3} {:.3} {:.3}", a[0], a[1], a[2], a[3], a[4])
                })
                .collect::<Vec<_>>()
                .join(" | ")
        });
        let margins = v.get("by_margin").filter(|m| m.is_object()).map(|m| {
            let row = |k: &str| {
                m[k].as_array()
                    .map(|rows| {
                        rows.iter()
                            .map(|x| {
                                let a = arr(x);
                                format!("{:.3} {:.1} {:.2} {:.3} {:.3} {:.1}", a[0], a[1], a[2], a[3], a[4], a[5])
                            })
                            .collect::<Vec<_>>()
                            .join(" | ")
                    })
                    .unwrap_or_default()
            };
            format!("{name}, games between FBS teams, won: {} || lost: {}", row("won"), row("lost"))
        });
        let tacklers = (level == Level::NFL).then(|| {
            let t = &v["pbp"]["tacklers"];
            let rows = |kind: &str, keys: &[&str], names: &[&str]| -> Vec<String> {
                keys.iter()
                    .zip(names.iter())
                    .map(|(k, n)| {
                        let x = &t[kind]["by_length"][*k];
                        format!(
                            "    {n:<6} alone {} | shared {} | written {}",
                            line(&x["alone"], 3),
                            line(&x["shared"], 3),
                            line(&x["written"], 3)
                        )
                    })
                    .collect()
            };
            let per = &t["runs"]["credits_a_100_plays"];
            let (alone, shared) = (arr(&per["alone"]), arr(&per["shared"]));
            let credits = ["DE", "OLB", "DT", "LB", "CB", "S", "other"]
                .iter()
                .enumerate()
                .map(|(q, n)| format!("{n} {:.2} / {:.2}", alone[q], shared[q]))
                .collect::<Vec<_>>()
                .join(", ");
            let forms = |kind: &str| {
                let x = &t[kind]["forms"];
                format!("{:.3} and {:.3}", f(&x["a_tackle_with_an_assist"]), f(&x["an_assist_each"]))
            };
            let pairs = t["runs"]["pairs"]
                .as_object()
                .map(|m| {
                    let mut v: Vec<(&String, f64)> = m.iter().map(|(a, b)| (a, f(b))).collect();
                    v.sort_by(|a, b| b.1.same_cmp(&a.1));
                    v.iter().map(|(a, b)| format!("{a} {b:.3}")).collect::<Vec<_>>().join(", ")
                })
                .unwrap_or_default();
            (
                [
                    rows(
                        "runs",
                        &["-99_0", "0_3", "3_6", "6_10", "10_20", "20_999", "all"],
                        &["<0", "0-3", "3-6", "6-10", "10-20", "20+", "all"],
                    ),
                    rows(
                        "catches",
                        &["-99_3", "3_6", "6_10", "10_20", "20_999", "all"],
                        &["<3", "3-6", "6-10", "10-20", "20+", "all"],
                    ),
                ],
                format!(
                    "real NFL 2023-24 designed runs, credits a 100 runs alone / shared: {credits} | a shared tackle written with an assist and as an assist each: runs {}, catches {}",
                    forms("runs"),
                    forms("catches")
                ),
                format!("real NFL 2023-24 designed runs, the pairs on a shared tackle: {pairs}"),
            )
        });
        DefReal {
            tacklers,
            snaps,
            rates,
            plays,
            depths,
            kicks,
            packages,
            teams,
            rush,
            margins,
            game: if level == Level::NFL {
                format!(
                    "{name}: {:.1}, {:.1} ({:.1} alone and {:.1} with an assist), {:.2}, {:.2}",
                    f(&pg["tackles"]),
                    f(&pg["solo"]) + f(&pg["with_an_assist"]),
                    f(&pg["solo"]),
                    f(&pg["with_an_assist"]),
                    f(&pg["sacks"]),
                    f(&pg["tfl"])
                )
            } else {
                format!(
                    "{name}: {:.1}, {:.1}, {:.2}, {:.2}",
                    f(&pg["tackles"]),
                    f(&pg["solo"]),
                    f(&pg["sacks"]),
                    f(&pg["tfl"])
                )
            },
            sacks: (ladder("sacks"), over("sacks", [10.0, 12.0, 15.0, 20.0])),
            tfl: (ladder("tfl"), over("tfl", [15.0, 20.0, 25.0, 30.0])),
            tackles: (ladder("tackles"), over("tackles", [100.0, 120.0, 130.0, 150.0])),
            full: ["sacks", "tfl", "tackles"].map(|k| {
                let x = &v["ladder_17_full_games"];
                x[k].is_array().then(|| {
                    let marks = x["a_year_at_or_over"][k].as_object().into_iter().flatten();
                    let over = marks.map(|(m, n)| format!("{m}: {:.1}", f(n))).collect::<Vec<_>>().join(", ");
                    format!("{} | at or over {over}", line(&x[k], 1))
                })
            }),
            season_ranks: format!(
                "{name}: {} | the top 11 {:.3}, 12-22 {:.3}, the rest {:.3} | men with a tackle {:.1}",
                line(&sr["ranks_1_11"], 3),
                f(&sr["top_11"]),
                f(&sr["next_11"]),
                f(&sr["rest"]),
                f(&sr["men_with_a_tackle"])
            ),
            game_ranks: format!(
                "{name}: {} | the top 11 {:.3}, 12-22 {:.3} | men with a tackle {:.1}",
                line(&gr["ranks_1_11"], 3),
                f(&gr["top_11"]),
                f(&gr["next_11"]),
                f(&gr["men_with_a_tackle"])
            ),
            group_ranks: format!("{name} {label}: {group_ranks}"),
            groups: format!("{name} {label}: {groups}"),
            leaders: format!(
                "{name}, a team leader's share and count: sacks {}; tackles for loss {}; tackles {}",
                lead("sacks"),
                lead("tfl"),
                lead("tackles")
            ),
        }
    }
}

/// A high school team's game as MaxPreps keeps it (the high school engine
/// lane, `data/real-world/hs_games.json`): points, plays (runs and passes;
/// a sack, a scramble and a kneel are runs), runs, passes, run yards, pass
/// yards, completions, touchdowns, giveaways, picks thrown, times sacked,
/// punts, field goal tries and team games, summed.
const HS_LINE: usize = 14;

/// The same sums from a MaxPreps group in `hs_games.json` (each value a
/// team game's average over `team_games`).
fn hs_real_sums(v: &Value) -> [f64; HS_LINE] {
    let n = v["team_games"].as_f64().unwrap_or(0.0);
    let f = |k: &str| v[k].as_f64().unwrap_or(0.0) * n;
    [
        f("points"),
        f("plays"),
        f("runs"),
        f("passes"),
        f("run_yards"),
        f("pass_yards"),
        v["completion"].as_f64().unwrap_or(0.0) * f("passes"),
        f("touchdowns"),
        f("giveaways"),
        f("picks_thrown"),
        f("sacked"),
        f("punts"),
        f("field_goal_tries"),
        n,
    ]
}

/// High school team lines against MaxPreps' (the high school engine lane):
/// the 190 11-player games of a random 68 varsity teams in 2026 where both
/// schools' entries hold their scores, by the winners, the losers, the
/// close games (8 or less, both teams) and every game (both teams). The
/// drive ends are the ones MaxPreps can count (touchdowns, field goal
/// tries, punts and giveaways); it keeps no drives.
/// Each team's season as the read counts it (lane HS5, `hs_games.json`,
/// `season_spread_11_man`: 56 random 11-player teams of MaxPreps' 2026
/// season): the mean margin of its games, how far apart those stand from
/// team to team, and that spread with a game's luck taken out (each team's
/// games' variance over their number, averaged). Teams with 5 or more
/// games, as the read keeps them.
fn hs_season_spread(results: &[afm_engine::game::GameResult], pair: &dyn Fn(usize) -> (usize, usize), teams: usize) {
    let mut by: Vec<Vec<f64>> = vec![Vec::new(); teams];
    for (g, r) in results.iter().enumerate() {
        let (h, a) = pair(g);
        let m = (r.stats.score[0] - r.stats.score[1]) as f64;
        by[h].push(m);
        by[a].push(-m);
    }
    let season: Vec<(f64, f64)> = by
        .iter()
        .filter(|v| v.len() >= 5)
        .map(|v| {
            let n = v.len() as f64;
            let mu = v.iter().sum::<f64>() / n;
            (mu, v.iter().map(|x| (x - mu).same_powi(2)).sum::<f64>() / n / n)
        })
        .collect();
    if season.len() < 3 {
        return;
    }
    let n = season.len() as f64;
    let mu = season.iter().map(|s| s.0).sum::<f64>() / n;
    let seen = (season.iter().map(|s| (s.0 - mu).same_powi(2)).sum::<f64>() / n).sqrt();
    let luck = season.iter().map(|s| s.1).sum::<f64>() / n;
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/hs_games.json")).unwrap();
    let rs = &real["season_spread_11_man"];
    let games = by.iter().filter(|v| v.len() >= 5).map(|v| v.len()).sum::<usize>() as f64 / n;
    println!(
        "{:<28} {:>9.1} {:>9}",
        "season margin sd (a team's)",
        seen,
        rs["season_margin_sd"].as_f64().map_or(String::new(), |x| format!("{x:.1}"))
    );
    println!(
        "{:<28} {:>9.1} {:>9}",
        "  with a game's luck out",
        (seen * seen - luck).max(0.0).sqrt(),
        rs["season_margin_sd_without_game_luck"].as_f64().map_or(String::new(), |x| format!("{x:.1}"))
    );
    println!(
        "  ({} teams with 5 or more games, {games:.1} games each; a game's luck {:.1} a season)",
        season.len(),
        luck.sqrt()
    );
}

fn hs_lines(results: &[afm_engine::game::GameResult]) {
    // Winners, losers, by 8 or less, 9 to 27, 28 or more, every game.
    let mut acc = [[0.0f64; HS_LINE]; 6];
    for r in results {
        let s = &r.stats;
        if s.score[0] == s.score[1] {
            continue;
        }
        let margin = (s.score[0] - s.score[1]).abs();
        let won = if s.score[0] > s.score[1] { 0 } else { 1 };
        // Touchdowns from the score: each play holds the score at its snap,
        // and a try is a play of its own.
        let mut tds = [0.0f64; 2];
        let mut prev: Option<[i32; 2]> = None;
        for sc in s.plays.iter().map(|p| p.score).chain(std::iter::once(s.score)) {
            if let Some(a) = prev {
                for k in 0..2 {
                    tds[k] += (sc[k] - a[k] >= 6) as u8 as f64;
                }
            }
            prev = Some(sc);
        }
        for k in 0..2 {
            let mut v = [0.0f64; HS_LINE];
            v[0] = s.score[k] as f64;
            for p in s.plays.iter().filter(|p| !p.nullified && p.offense == k) {
                match p.kind {
                    PlayType::Run | PlayType::Scramble | PlayType::Sack | PlayType::Kneel => {
                        v[1] += 1.0;
                        v[2] += 1.0;
                        v[4] += p.yards;
                        v[10] += (p.kind == PlayType::Sack) as u8 as f64;
                    }
                    PlayType::Pass | PlayType::Spike => {
                        v[1] += 1.0;
                        v[3] += 1.0;
                        if p.complete {
                            v[5] += p.yards;
                            v[6] += 1.0;
                        }
                        v[8] += p.interception as u8 as f64;
                        v[9] += p.interception as u8 as f64;
                    }
                    PlayType::Punt => v[11] += 1.0,
                    PlayType::FieldGoal => v[12] += 1.0,
                    _ => {}
                }
                if p.fumble_lost
                    && matches!(p.kind, PlayType::Run | PlayType::Scramble | PlayType::Sack | PlayType::Pass)
                {
                    v[8] += 1.0;
                }
            }
            v[7] = tds[k];
            v[13] = 1.0;
            let band = if margin <= 8 {
                2
            } else if margin < 28 {
                3
            } else {
                4
            };
            for row in [if k == won { 0 } else { 1 }, band, 5] {
                for i in 0..HS_LINE {
                    acc[row][i] += v[i];
                }
            }
        }
    }
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/hs_games.json")).unwrap();
    let lines = &real["team_lines_11_man"];
    let both = |a: [f64; HS_LINE], b: [f64; HS_LINE]| -> [f64; HS_LINE] { std::array::from_fn(|i| a[i] + b[i]) };
    let pw = hs_real_sums(&lines["paired_games"]["winners"]);
    let pl = hs_real_sums(&lines["paired_games"]["losers"]);
    let band =
        |k: &str| both(hs_real_sums(&lines["by_margin"][k]["winners"]), hs_real_sums(&lines["by_margin"][k]["losers"]));
    let mut real_rows = [pw, pl, band("8_or_less"), band("9_to_27"), band("28_plus"), both(pw, pl)];
    // Times sacked comes from the games whose defense was kept: MaxPreps'
    // own totals read a defense nobody typed in as no sacks (`hs_sacks.json`;
    // too few of them to part by margin).
    let sacks: Value = serde_json::from_str(include_str!("../../../../data/real-world/hs_sacks.json")).unwrap();
    let kept = |k: &str| sacks[k]["sacked"].as_f64().unwrap_or(f64::NAN);
    let kept = [
        kept("winners"),
        kept("losers"),
        f64::NAN,
        f64::NAN,
        f64::NAN,
        kept("tackles_on_9_plays_in_10_and_losses_kept"),
    ];
    for (row, k) in real_rows.iter_mut().zip(kept) {
        row[10] = k * row[13];
    }
    type Metric = (&'static str, fn(&[f64; HS_LINE]) -> f64);
    let metrics: [Metric; 16] = [
        ("team games", |v| v[13]),
        ("points", |v| v[0] / v[13].max(1.0)),
        ("plays", |v| v[1] / v[13].max(1.0)),
        ("pass share", |v| v[3] / v[1].max(1.0)),
        ("yards a play", |v| (v[4] + v[5]) / v[1].max(1.0)),
        ("yards a carry (sacks in)", |v| v[4] / v[2].max(1.0)),
        ("yards a pass", |v| v[5] / v[3].max(1.0)),
        ("completions", |v| v[6] / v[3].max(1.0)),
        ("points a play", |v| v[0] / v[1].max(1.0)),
        ("touchdowns", |v| v[7] / v[13].max(1.0)),
        ("giveaways", |v| v[8] / v[13].max(1.0)),
        ("picks a pass", |v| v[9] / v[3].max(1.0)),
        ("sacked", |v| v[10] / v[13].max(1.0)),
        ("punts", |v| v[11] / v[13].max(1.0)),
        ("field goal tries", |v| v[12] / v[13].max(1.0)),
        ("drive ends counted", |v| (v[7] + v[8] + v[11] + v[12]) / v[13].max(1.0)),
    ];
    println!(
        "\nHigh school team lines against MaxPreps' (2026, 11-player, both teams' lines kept):\n{:<26} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15}",
        "a team game (engine real)", "winners", "losers", "by 8 or less", "by 9 to 27", "by 28 or more", "every game"
    );
    for (name, m) in metrics {
        let cells: Vec<String> = (0..6)
            .map(|c| {
                let (e, r) = (m(&acc[c]), m(&real_rows[c]));
                match name {
                    "team games" => format!("{e:>7.0} {r:>7.0}"),
                    _ if r.is_nan() => format!("{e:>7.3} {:>7}", ""),
                    _ => format!("{e:>7.3} {r:>7.3}"),
                }
            })
            .collect();
        println!("{:<26} {}", name, cells.join(" "));
    }
}

/// Where a game's clock goes (`AFM_BUDGET=1`, the high school engine
/// lane): a game's snaps and the seconds they took, its kicks, and the
/// clock that ran from the end of one snap to the next by how the snap
/// ended: in bounds short of the line to gain, a first down in bounds
/// (the chains stop a college or high school clock for the ball's spot),
/// or stopped (an incompletion, out of bounds, a score, a turnover, an
/// accepted foul) until the snap or the ready signal.
fn clock_budget(results: &[afm_engine::game::GameResult]) {
    // Snaps, their seconds, kicks, their seconds, then the clock after a
    // snap that ran on, ran on after a first down or stopped (each a count
    // and seconds), no-huddle snaps and pre-snap fouls.
    let mut a = [0.0f64; 12];
    let n = results.len().max(1) as f64;
    for r in results {
        let pl = &r.stats.plays;
        for (i, p) in pl.iter().enumerate() {
            let scrim = matches!(
                p.kind,
                PlayType::Run
                    | PlayType::Pass
                    | PlayType::Sack
                    | PlayType::Scramble
                    | PlayType::Kneel
                    | PlayType::Spike
            );
            if scrim {
                a[0] += 1.0;
                a[1] += p.duration;
                a[10] += p.hurry as u8 as f64;
            }
            if matches!(p.kind, PlayType::Kickoff | PlayType::Punt | PlayType::FieldGoal) {
                a[2] += 1.0;
                a[3] += p.duration;
            }
            a[11] += (p.kind == PlayType::NoPlay) as u8 as f64;
            let Some(b) = pl.get(i + 1) else { continue };
            if b.quarter != p.quarter || !scrim {
                continue;
            }
            let incomplete = p.kind == PlayType::Pass && !p.complete && !p.interception;
            let stopped = incomplete
                || p.out_of_bounds
                || p.touchdown
                || p.interception
                || p.fumble_lost
                || p.penalties.iter().any(|x| x.4);
            let k = if stopped {
                8
            } else if p.first_down {
                6
            } else {
                4
            };
            a[k] += 1.0;
            a[k + 1] += (p.clock - p.duration - b.clock).max(0.0);
        }
    }
    println!(
        "\nWhere a game's clock goes: {:.1} snaps ({:.0} s, {:.2} a snap, no huddle on {:.3}), {:.1} kicks ({:.0} s), {:.1} pre-snap fouls",
        a[0] / n,
        a[1] / n,
        a[1] / a[0].max(1.0),
        a[10] / a[0].max(1.0),
        a[2] / n,
        a[3] / n,
        a[11] / n
    );
    println!(
        "  after a snap that left it running {:.1} a game at {:.1} s ({:.0} s), a first down in bounds {:.1} at {:.1} s ({:.0} s), one that stopped it {:.1} at {:.1} s ({:.0} s)",
        a[4] / n,
        a[5] / a[4].max(1.0),
        a[5] / n,
        a[6] / n,
        a[7] / a[6].max(1.0),
        a[7] / n,
        a[8] / n,
        a[9] / a[8].max(1.0),
        a[9] / n
    );
}

/// High school kicks, returns and ball security against MaxPreps' (the high
/// school engine lane, `data/real-world/hs_special_teams.json`: the same 68
/// teams' 11-player games, each real rate from the tables a school filled
/// in). Every decided game, both teams. A kickoff's yards are to where it
/// came down (MaxPreps' statisticians: to where it was fielded or downed).
fn hs_kicks(results: &[afm_engine::game::GameResult]) {
    let mut m: std::collections::HashMap<&str, [f64; 2]> = std::collections::HashMap::new();
    let mut team_games = 0.0f64;
    // Drives by where they start (inside the 20, the 20s, the 30s, the
    // 40s, past midfield): count and points; after a kickoff: count and
    // the start's yards from its own goal line.
    let mut drives = [[0.0f64; 2]; 5];
    let mut ko_start = [0.0f64; 2];
    for r in results {
        let s = &r.stats;
        if s.score[0] == s.score[1] {
            continue;
        }
        team_games += 2.0;
        let mut add = |k: &'static str, v: f64, n: f64| {
            let e = m.entry(k).or_default();
            e[0] += v;
            e[1] += n;
        };
        let mut long = [0.0f64; 2];
        for p in s.plays.iter().filter(|p| !p.nullified) {
            let returned = p.returner.is_some() && !p.touchback && !p.fair_catch && !p.blocked;
            match p.kind {
                PlayType::Kickoff => {
                    add("kickoff_yards", p.kick_distance, 1.0);
                    add("kickoff_touchbacks", p.touchback as u8 as f64, 1.0);
                    if returned {
                        add("kickoff_return_yards", p.return_yards, 1.0);
                    }
                    add("KickoffReturnedTDNum", (p.touchdown && !p.turnover) as u8 as f64, 0.0);
                }
                PlayType::Punt => {
                    add("punt_yards", p.kick_distance, 1.0);
                    add("punt_inside_20", p.inside20 as u8 as f64, 1.0);
                    if returned {
                        add("punt_return_yards", p.return_yards, 1.0);
                    }
                    add("PuntReturnedTDNum", (p.touchdown && !p.turnover && !p.blocked) as u8 as f64, 0.0);
                    add("blocked_punts", p.blocked as u8 as f64, 0.0);
                }
                PlayType::ExtraPoint => add("pat_kick_made", p.kick_good as u8 as f64, 1.0),
                PlayType::FieldGoal => {
                    add("field_goals_made", p.kick_good as u8 as f64, 1.0);
                    add("blocked_field_goals", p.blocked as u8 as f64, 0.0);
                    if p.kick_good {
                        long[p.offense] = long[p.offense].max(p.kick_distance);
                    }
                }
                PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble => {
                    if p.fumbled.is_some() {
                        add("fumbles_lost_share", p.fumble_lost as u8 as f64, 1.0);
                        add("offensive_fumbles", 1.0, 0.0);
                    }
                    add("fumbles_lost", p.fumble_lost as u8 as f64, 0.0);
                    add("IntReturnedTDNum", (p.interception && p.defense_td) as u8 as f64, 0.0);
                    add("FumbleReturnedTDNum", (p.fumble_lost && p.defense_td) as u8 as f64, 0.0);
                }
                _ => {}
            }
        }
        for l in long {
            if l > 0.0 {
                add("longest_field_goal", l, 1.0);
            }
        }
        // Drives: plays in a row by one offense, ended by a kickoff or the
        // other side's snap; its points are its offense's score at that
        // snap less at its first, so a try's are in them. By where it
        // started, and where it started after a kickoff.
        let mut drive: Option<(usize, f64, i32, bool)> = None;
        let mut after_kick = false;
        let end =
            |d: Option<(usize, f64, i32, bool)>, score: [i32; 2], drives: &mut [[f64; 2]; 5], ko: &mut [f64; 2]| {
                if let Some((team, start, from, kicked)) = d {
                    let band = if start > 80.0 {
                        0
                    } else if start > 70.0 {
                        1
                    } else if start > 60.0 {
                        2
                    } else if start > 50.0 {
                        3
                    } else {
                        4
                    };
                    drives[band][0] += 1.0;
                    drives[band][1] += (score[team] - from) as f64;
                    if kicked {
                        ko[0] += 1.0;
                        ko[1] += 100.0 - start;
                    }
                }
            };
        for p in s.plays.iter() {
            match p.kind {
                PlayType::NoPlay | PlayType::ExtraPoint | PlayType::TwoPoint => {}
                PlayType::Kickoff => {
                    end(drive.take(), p.score, &mut drives, &mut ko_start);
                    after_kick = !p.touchdown && !p.turnover;
                }
                _ => {
                    if drive.is_some_and(|d| d.0 != p.offense) {
                        end(drive.take(), p.score, &mut drives, &mut ko_start);
                        after_kick = false;
                    }
                    if drive.is_none() {
                        drive = Some((p.offense, p.yardline_100, p.score[p.offense], after_kick));
                        after_kick = false;
                    }
                }
            }
        }
        end(drive.take(), s.score, &mut drives, &mut ko_start);
    }
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/hs_special_teams.json")).unwrap();
    let e = |k: &str| m.get(k).map(|a| a[0] / a[1].max(1.0)).unwrap_or(0.0);
    let a_game = |k: &str| m.get(k).map(|a| a[0]).unwrap_or(0.0) / team_games.max(1.0);
    let r = |k: &str, f: &str| real[k][f].as_f64();
    // Fumbles lost a team game from the team lines' giveaways less their
    // picks (the defense's tables, which schools keep better than the
    // offense's fumbles).
    let games: Value = serde_json::from_str(include_str!("../../../../data/real-world/hs_games.json")).unwrap();
    let pg = &games["team_lines_11_man"]["paired_games"];
    let lost = |v: &Value| {
        let f = |k: &str| v[k].as_f64().unwrap_or(0.0);
        (f("giveaways") - f("picks_thrown")) * f("team_games")
    };
    let real_lost = (lost(&pg["winners"]) + lost(&pg["losers"]))
        / (pg["winners"]["team_games"].as_f64().unwrap_or(0.0) + pg["losers"]["team_games"].as_f64().unwrap_or(0.0))
            .max(1.0);
    let td = |k: &str| r("a_whole_team_game", k);
    let rows: [(&str, f64, Option<f64>); 17] = [
        ("kickoff yards", e("kickoff_yards"), r("kickoff_average", "yards")),
        ("kickoff touchbacks", e("kickoff_touchbacks"), r("kickoff_touchback_share", "share")),
        ("kickoff return yards", e("kickoff_return_yards"), r("kickoff_return_average", "yards")),
        ("punt yards", e("punt_yards"), r("punt_average", "yards")),
        ("punts inside the 20", e("punt_inside_20"), r("punt_inside_20_share", "share")),
        ("punt return yards", e("punt_return_yards"), r("punt_return_average", "yards")),
        ("PAT kicks made", e("pat_kick_made"), r("pat_kick_share_made", "share")),
        ("field goals made", e("field_goals_made"), r("field_goal_share_made", "share")),
        ("a game's longest field goal made", e("longest_field_goal"), r("longest_field_goal_average", "yards")),
        ("fumbles a team game", a_game("offensive_fumbles"), None),
        ("fumbles lost a fumble", e("fumbles_lost_share"), r("fumbles_lost_share", "share")),
        ("fumbles lost a team game", a_game("fumbles_lost"), Some(real_lost)),
        ("pick sixes a team game", a_game("IntReturnedTDNum"), td("IntReturnedTDNum")),
        ("fumble return touchdowns a team game", a_game("FumbleReturnedTDNum"), td("FumbleReturnedTDNum")),
        (
            "kick and punt return touchdowns a team game",
            a_game("KickoffReturnedTDNum") + a_game("PuntReturnedTDNum"),
            td("KickoffReturnedTDNum").zip(td("PuntReturnedTDNum")).map(|(a, b)| a + b),
        ),
        ("blocked punts a team game", a_game("blocked_punts"), r("blocked_a_team_game", "punts")),
        // MaxPreps' blocked field goals may hold blocked PATs too.
        ("blocked field goals a team game", a_game("blocked_field_goals"), r("blocked_a_team_game", "field_goals")),
    ];
    println!(
        "\nHigh school kicks, returns and fumbles against MaxPreps' (2026, 11-player; a kick's, a return's, a try's or a fumble's unless a team game's):\n{:<44} {:>8} {:>8}",
        "", "engine", "real"
    );
    for (name, eng, real) in rows {
        match real {
            Some(x) => println!("{:<44} {:>8.3} {:>8.3}", name, eng, x),
            None => println!("{:<44} {:>8.3}", name, eng),
        }
    }
    let all: f64 = drives.iter().map(|d| d[0]).sum::<f64>().max(1.0);
    let bands: Vec<String> = ["inside the 20", "the 20s", "the 30s", "the 40s", "past midfield"]
        .iter()
        .zip(drives.iter())
        .map(|(n, d)| format!("{n} {:.3} at {:.2}", d[0] / all, d[1] / d[0].max(1.0)))
        .collect();
    println!(
        "drives by where they start (share, points a drive): {}; after a kickoff {:.2} a team game, from the {:.1}",
        bands.join(", "),
        ko_start[0] / team_games.max(1.0),
        ko_start[1] / ko_start[0].max(1.0)
    );
}

/// Each man's tackles on kicks in one game, solo and assists, where the
/// real lines leave them out: the NFL's weekly lines keep the defense's
/// tackles only (its kickers and punters have none, 2021-24), college boxes
/// keep every tackle. Empty at every other level.
fn kick_credits(r: &afm_engine::game::GameResult, level: Level) -> std::collections::HashMap<u32, (u32, u32)> {
    use afm_engine::game::stats::PlayType;
    let mut out = std::collections::HashMap::new();
    if level != Level::NFL {
        return out;
    }
    for p in r.stats.plays.iter().filter(|p| !p.nullified && matches!(p.kind, PlayType::Punt | PlayType::Kickoff)) {
        let two = p.tacklers.len() > 1;
        for (k, &id) in p.tacklers.iter().enumerate() {
            let e: &mut (u32, u32) = out.entry(id).or_default();
            // With a helper the first man keeps his tackle (`PlayRecord::helped`).
            if two && !(p.helped && k == 0) {
                e.1 += 1;
            } else {
                e.0 += 1;
            }
        }
    }
    out
}

/// One defender's season for `defenders_read`.
#[derive(Default, Clone)]
struct DefSeason {
    games: u32,
    snaps: u32,
    rush: u32,
    wins: u32,
    pressures: u32,
    sacks: f64,
    tfl: f64,
    solo: u32,
    assists: u32,
    missed: u32,
}

impl DefSeason {
    fn tackles(&self) -> f64 {
        (self.solo + self.assists) as f64
    }
}

/// AFM_DEFENDERS=<games>: the defenders' season lines when each team's
/// games are read as seasons of that many, in order (realism audit item 3,
/// freak defenders): the nth best sack, tackle-for-loss and tackle seasons
/// a year and the counts over the marks, against real FBS 2024-25 (ESPN
/// boxes, every game an FBS team played) or the NFL 2021-24 (`DefReal`,
/// `data/real-world/defenders.json`), each team leader's share of his team's count,
/// the top seasons' men with their rush lines, and the line rushers' rush
/// lines by how far their overall stands over the league's typical blocker.
/// The same rosters play every season, so a year's leaders are the same few
/// men: read the rungs and the counts, and the top men's lines for why.
fn defenders_read(
    results: &[afm_engine::game::GameResult],
    teams: &[afm_engine::game::GameTeam],
    pairs: &[(usize, usize)],
    len: usize,
    level: Level,
) {
    use afm_engine::positions::{Position as P, overall_for};
    use std::collections::{BTreeMap, HashMap};
    let who: HashMap<u32, (usize, &afm_engine::game::GamePlayer)> =
        teams.iter().enumerate().flat_map(|(ti, t)| t.players.iter().map(move |p| (p.id, (ti, p)))).collect();
    // Each team's games this season, its seasons done and its lines.
    type Lines = BTreeMap<u32, DefSeason>;
    let mut cur: HashMap<usize, (usize, usize, Lines, u32)> = HashMap::new();
    // (year, team, lines, the team's defense snaps)
    let mut done: Vec<(usize, usize, Lines, u32)> = Vec::new();
    for (g, r) in results.iter().enumerate() {
        let (h, a) = pairs[g];
        let kicks = kick_credits(r, level);
        for (k, ti) in [h, a].into_iter().enumerate() {
            let e = cur.entry(ti).or_default();
            let mut most = 0;
            for (id, l) in r.stats.players[k].iter() {
                most = most.max(l.snaps_def);
                if l.snaps_def == 0 {
                    continue;
                }
                let (ks, ka) = kicks.get(id).copied().unwrap_or_default();
                let v = e.2.entry(*id).or_default();
                v.games += 1;
                v.snaps += l.snaps_def;
                v.rush += l.rush_snaps;
                v.wins += l.rush_wins;
                v.pressures += l.pressures;
                v.sacks += l.sacks;
                v.tfl += l.tfl;
                v.solo += l.tackles - ks.min(l.tackles);
                v.assists += l.assists - ka.min(l.assists);
                v.missed += l.missed;
            }
            // The team's defense snaps: nobody plays more than all of them.
            e.3 += most;
            e.0 += 1;
            if e.0 == len {
                done.push((e.1, ti, std::mem::take(&mut e.2), e.3));
                e.0 = 0;
                e.3 = 0;
                e.1 += 1;
            }
        }
    }
    let years = done.iter().map(|d| d.0 + 1).max().unwrap_or(0);
    let full: Vec<usize> = (0..years).filter(|&y| done.iter().filter(|d| d.0 == y).count() == teams.len()).collect();
    if full.is_empty() {
        println!("defenders: no full season of {len} games (play more games)");
        return;
    }
    let ny = full.len() as f64;
    let tg = ny * teams.len() as f64 * len as f64;
    let all =
        |y: usize| done.iter().filter(move |d| d.0 == y).flat_map(|d| d.2.iter().map(move |(id, v)| (*id, d.1, v)));
    let sum = |f: &dyn Fn(&DefSeason) -> f64| full.iter().map(|&y| all(y).map(|x| f(x.2)).sum::<f64>()).sum::<f64>();
    let real = DefReal::of(level);
    println!(
        "defenders, seasons of {len} games: {} years of {} teams | per team game: tackles {:.2} (solo {:.2}), sacks {:.2}, tackles for loss {:.2} ({})",
        full.len(),
        teams.len(),
        sum(&|v| v.tackles()) / tg,
        sum(&|v| v.solo as f64) / tg,
        sum(&|v| v.sacks) / tg,
        sum(&|v| v.tfl) / tg,
        real.game,
    );
    let ranks = [1usize, 2, 3, 5, 10, 25, 50, 100, 200];
    type Stat = (&'static str, fn(&DefSeason) -> f64, [f64; 9], [(f64, f64); 4]);
    let stats: [Stat; 3] = [
        ("sacks", |v| v.sacks, real.sacks.0, real.sacks.1),
        ("tackles for loss", |v| v.tfl, real.tfl.0, real.tfl.1),
        ("tackles", |v| v.tackles(), real.tackles.0, real.tackles.1),
    ];
    for ((name, f, real_ranks, real_over), full_games) in stats.into_iter().zip(&real.full) {
        // The nth best a year, averaged over the years.
        let mut rung = [0.0f64; 9];
        let mut over = [0.0f64; 4];
        let (mut best, mut share, mut lead, mut shares) = (0.0f64, 0.0f64, 0.0f64, Vec::new());
        for &y in &full {
            let mut v: Vec<f64> = all(y).map(|x| f(x.2)).collect();
            v.sort_by(|a, b| b.same_cmp(a));
            for (k, &n) in ranks.iter().enumerate() {
                rung[k] += v.get(n - 1).copied().unwrap_or(0.0) / ny;
            }
            for (k, &(t, _)) in real_over.iter().enumerate() {
                over[k] += v.iter().filter(|&&x| x >= t).count() as f64 / ny;
            }
            best = best.max(v.first().copied().unwrap_or(0.0));
            // Each team's leader and his share of the team's count.
            for d in done.iter().filter(|d| d.0 == y) {
                let tot: f64 = d.2.values().map(f).sum();
                let top = d.2.values().map(f).fold(0.0, f64::max);
                if tot > 0.0 {
                    share += top / tot;
                    lead += top;
                    shares.push(top / tot);
                }
            }
        }
        shares.sort_by(|a, b| a.same_cmp(b));
        let n = shares.len().max(1) as f64;
        let line = |v: &[f64]| v.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" ");
        println!(
            "{name}: the nth best a year (1 2 3 5 10 25 50 100 200): {} | real {}",
            line(&rung),
            line(&real_ranks)
        );
        if let Some(x) = full_games {
            println!("  real men over 17 full games: {x}");
        }
        println!(
            "{name}: a year at or over {} | real {} | the best season {best:.1} | a team leader's share {:.3}, the 90th percentile {:.3}, the most {:.3}; his count {:.1}",
            real_over.iter().zip(&over).map(|(r, o)| format!("{:.0}: {o:.1}", r.0)).collect::<Vec<_>>().join(", "),
            real_over.iter().map(|r| format!("{:.1}", r.1)).collect::<Vec<_>>().join(", "),
            share / n,
            shares.get(((shares.len().max(1) - 1) as f64 * 0.9).round() as usize).copied().unwrap_or(0.0),
            shares.last().copied().unwrap_or(0.0),
            lead / n,
        );
    }
    println!("  {}", real.leaders);
    // The league's typical blocker and rusher, to place a man's overall.
    let mean_ovr = |ps: &[P]| {
        let v: Vec<f64> = teams
            .iter()
            .flat_map(|t| {
                let d = afm_engine::game::roster::depth_chart(t, 99.0);
                ps.iter()
                    .flat_map(|&p| {
                        d.list(p)
                            .iter()
                            .take(afm_engine::game::roster::starters(p))
                            .map(|&i| overall_for(p, &t.players[i].attrs))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    let blockers = mean_ovr(&[P::OT, P::IOL]);
    println!(
        "starters' overall at {level:?}: blockers {blockers:.1}, edges {:.1}, tackles {:.1}, linebackers {:.1}",
        mean_ovr(&[P::EDGE]),
        mean_ovr(&[P::DT]),
        mean_ovr(&[P::LB])
    );
    // Each man's seasons pooled (the same man every year): the top by sacks
    // and by tackles a season, with their rush lines.
    let mut men: BTreeMap<u32, (usize, DefSeason, u32)> = BTreeMap::new();
    for d in done.iter().filter(|d| full.contains(&d.0)) {
        for (id, v) in d.2.iter() {
            let e = men.entry(*id).or_insert((d.1, DefSeason::default(), 0));
            e.1.games += v.games;
            e.1.snaps += v.snaps;
            e.1.rush += v.rush;
            e.1.wins += v.wins;
            e.1.pressures += v.pressures;
            e.1.sacks += v.sacks;
            e.1.tfl += v.tfl;
            e.1.solo += v.solo;
            e.1.assists += v.assists;
            e.1.missed += v.missed;
            e.2 += d.3;
        }
    }
    let row = |id: u32, ti: usize, v: &DefSeason, team: u32| {
        let Some(&(_, p)) = who.get(&id) else { return String::new() };
        let ovr = overall_for(p.position, &p.attrs);
        let r = v.rush.max(1) as f64;
        format!(
            "  {:<22} {:?} {:.0} in {:.0} lb ovr {ovr:.1} ({:+.1} on blockers) | a season: sacks {:.1}, TFL {:.1}, tackles {:.1} | snap share {:.2}, rushes a game {:.1}, wins {:.3}, pressures {:.3}, sacks a 100 rushes {:.2}",
            teams[ti].name,
            p.position,
            p.height,
            p.weight,
            ovr - blockers,
            v.sacks / ny,
            v.tfl / ny,
            v.tackles() / ny,
            v.snaps as f64 / team.max(1) as f64,
            v.rush as f64 / v.games.max(1) as f64,
            v.wins as f64 / r,
            v.pressures as f64 / r,
            100.0 * v.sacks / r,
        )
    };
    let mut by: Vec<(&u32, &(usize, DefSeason, u32))> = men.iter().collect();
    by.sort_by(|a, b| b.1.1.sacks.same_cmp(&a.1.1.sacks));
    println!("the top 15 by sacks a season:");
    for (id, (ti, v, team)) in by.iter().take(15) {
        println!("{}", row(**id, *ti, v, *team));
    }
    by.sort_by(|a, b| b.1.1.tackles().same_cmp(&a.1.1.tackles()));
    println!("the top 10 by tackles a season:");
    for (id, (ti, v, team)) in by.iter().take(10) {
        println!("{}", row(**id, *ti, v, *team));
    }
    by.sort_by(|a, b| b.1.1.tfl.same_cmp(&a.1.1.tfl));
    println!("the top 10 by tackles for loss a season:");
    for (id, (ti, v, team)) in by.iter().take(10) {
        println!("{}", row(**id, *ti, v, *team));
    }
    // The line rushers' rush by overall over the typical blocker: how the
    // rush pays as a man stands further over the men who block him.
    for (name, pos) in [("edges", P::EDGE), ("tackles", P::DT)] {
        println!("{name} with 100+ rushes a season, by overall over the league's typical blocker:");
        println!("  over      men  rushes/game  snap share  wins   pressures  sacks/100  sacks/season  TFL/season");
        let edges = [-99.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 99.0];
        for w in edges.windows(2) {
            let rows: Vec<&(usize, DefSeason, u32)> = men
                .iter()
                .filter(|(id, m)| {
                    who.get(id).is_some_and(|x| {
                        let o = overall_for(x.1.position, &x.1.attrs) - blockers;
                        x.1.position == pos && o >= w[0] && o < w[1]
                    }) && m.1.rush as f64 / ny >= 100.0
                })
                .map(|x| x.1)
                .collect();
            if rows.is_empty() {
                continue;
            }
            let n = rows.len() as f64;
            let s = |f: &dyn Fn(&DefSeason) -> f64| rows.iter().map(|m| f(&m.1)).sum::<f64>();
            let rush = s(&|v| v.rush as f64).max(1.0);
            println!(
                "  {:>3.0}..{:<3.0} {:>4}  {:>10.1}  {:>10.2}  {:.3}  {:>9.3}  {:>9.2}  {:>12.1}  {:>10.1}",
                w[0].max(-9.0),
                w[1].min(40.0),
                rows.len(),
                rush / s(&|v| v.games as f64).max(1.0),
                s(&|v| v.snaps as f64) / rows.iter().map(|m| m.2 as f64).sum::<f64>().max(1.0),
                s(&|v| v.wins as f64) / rush,
                s(&|v| v.pressures as f64) / rush,
                100.0 * s(&|v| v.sacks) / rush,
                s(&|v| v.sacks) / n / ny,
                s(&|v| v.tfl) / n / ny,
            );
        }
    }
    // Tackles by position group: a team game's tackles and who makes them.
    let mut groups: Vec<(&str, f64, f64, f64)> = Vec::new();
    for (name, ps) in [("line", vec![P::EDGE, P::DT]), ("linebackers", vec![P::LB]), ("backs", vec![P::CB, P::S])] {
        let f = |g: &dyn Fn(&DefSeason) -> f64| {
            men.iter()
                .filter(|(id, _)| who.get(id).is_some_and(|x| ps.contains(&x.1.position)))
                .map(|x| g(&x.1.1))
                .sum::<f64>()
                / tg
        };
        groups.push((name, f(&|v| v.tackles()), f(&|v| v.sacks), f(&|v| v.tfl)));
    }
    println!(
        "a team game by group (tackles, sacks, TFL): {} | {}",
        groups.iter().map(|g| format!("{} {:.1}, {:.2}, {:.2}", g.0, g.1, g.2, g.3)).collect::<Vec<_>>().join("; "),
        real.groups
    );
    defenders_plays(results, teams, pairs, len, blockers, &real, level);
}

/// Scrimmage plays by what they were for `defenders_plays`: runs,
/// scrambles, sacks, catches and interceptions as [plays, tackled,
/// credits, two men]; the untackled plays by why (incomplete, touchdown,
/// out of bounds, other); a carrier out of bounds on a run or a catch [all,
/// with a tackler, with two];
/// kicks [plays, credits].
#[derive(Default)]
struct Kinds {
    kind: [[u32; 4]; 5],
    untackled: [u32; 4],
    oob: [u32; 3],
    kicks: [u32; 2],
    /// Runs by yards gained and catches by yards after the catch, in the
    /// bins of `DEPTHS`: [plays, tackled, two men, out of bounds].
    run_yards: [[u32; 4]; 6],
    catch_yac: [[u32; 4]; 6],
}

/// The bins of `Kinds::run_yards` and `Kinds::catch_yac`, as the real line
/// in `data/real-world/defenders.json` (`pbp.depths`) has them: under 0, 0-3,
/// 3-6, 6-10, 10-20, 20 and more (catches' first bin is under 3).
const DEPTHS: [&str; 6] = ["<0", "0-3", "3-6", "6-10", "10-20", "20+"];

/// A play's bin in `DEPTHS` by its yards.
fn depth_bin(y: f64) -> usize {
    [0.0, 3.0, 6.0, 10.0, 20.0].iter().position(|&e| y < e).unwrap_or(5)
}

/// One defender's snaps for `defenders_plays`.
#[derive(Default, Clone)]
struct DefPlays {
    snaps: u32,
    garbage: u32,
    drops: u32,
    rush: u32,
    wins: u32,
    press: u32,
    sacks: f64,
    free: u32,
    free_sacks: f64,
    runs: u32,
    run_tk: u32,
    run_tfl: f64,
    tfl_free: f64,
    tfl_shed: f64,
    pass_tk: u32,
    kick_tk: u32,
    tk: u32,
}

/// The second part of `defenders_read`, from the play log: who rushed on
/// each dropback and how it paid (the stat line's rush snaps count blocks,
/// so a man blocked by two counts twice), how often nobody blocked him,
/// each position's snap shares by depth rank, a team's tackles by rank
/// against real, the run defense by overall, who covers kicks, the losses
/// by their depth and how many men are in on a tackle.
fn defenders_plays(
    results: &[afm_engine::game::GameResult],
    teams: &[afm_engine::game::GameTeam],
    pairs: &[(usize, usize)],
    len: usize,
    blockers: f64,
    real: &DefReal,
    level: Level,
) {
    use afm_engine::game::stats::PlayType;
    use afm_engine::positions::{Position as P, overall_for};
    use std::collections::{BTreeMap, HashMap};
    let who: Vec<HashMap<u32, &afm_engine::game::GamePlayer>> =
        teams.iter().map(|t| t.players.iter().map(|p| (p.id, p)).collect()).collect();
    let mut men: BTreeMap<(usize, u32), DefPlays> = BTreeMap::new();
    let mut team_snaps = vec![0u32; teams.len()];
    let mut team_games = vec![0u32; teams.len()];
    // (dropbacks, rushers, five or more, runs)
    let mut calls = (0u32, 0u32, 0u32, 0u32);
    // Men in on a tackle on a scrimmage play: one, two, three or more.
    let mut in_on = [0u32; 3];
    // Losses with a tackler that aren't sacks: [runs, catches][under half a
    // yard, half a yard or more], and by the first tackler's group.
    let mut losses = [[0u32; 2]; 2];
    let mut loss_grp = [[0u32; 2]; 3];
    // A team season's tackles by man (everyone, the offense's too).
    let mut season: HashMap<usize, (usize, HashMap<u32, f64>)> = HashMap::new();
    let mut seasons: Vec<Vec<f64>> = Vec::new();
    // A team game's tackles by rank: the shares' sums, the men with one, the games.
    let mut in_game = ([0.0f64; 23], 0.0f64, 0.0f64);
    // A team game's tackles by rank inside the group (line, linebackers,
    // backs): the counts' sums and the men with one; and a team season's.
    let mut grp_game = [([0.0f64; 8], 0.0f64); 3];
    let mut grp_season: HashMap<usize, HashMap<u32, f64>> = HashMap::new();
    let mut grp_seasons = [([0.0f64; 8], 0.0f64); 3];
    // Tackles a 100 defense snaps on scrimmage plays by position and by
    // slot (`DSlot` order), on runs and on dropbacks: [run snaps, run
    // tackles, dropbacks, dropback tackles].
    let mut per_pos = [[0u32; 4]; 5];
    let mut per_slot = [[0u32; 4]; 14];
    // Scrimmage plays by what they were and kicks (`Kinds`).
    let mut by_kind = Kinds::default();
    // The kicking team's men by position on kickoffs and punts, the plays,
    // and the tackles on each by position (who covers kicks).
    let mut units: [std::collections::BTreeMap<String, f64>; 2] = Default::default();
    let mut unit_n = [0u32; 2];
    let mut unit_tk: [std::collections::BTreeMap<String, f64>; 2] = Default::default();
    // The defense's backs a scrimmage snap by the offense's listed
    // receivers (one or none, two, three, four or more) and the down
    // (`PACKAGES`' columns; inside the 3 apart), and its safeties a snap.
    let mut pk = [[[0u32; 3]; 4]; 4];
    // The same cells by the call (the backs' slots on the field), whoever
    // plays them, and the backs' slots (outside corners, nickel, dime, free
    // and strong safety) by the listed position of the man in each (CB, S,
    // LB, WR, anyone else).
    let mut pk_call = [[[0u32; 3]; 4]; 4];
    // Dropbacks by the call's backs (four, five, six) and the receivers:
    // dropbacks, rushers, those with five or more, pressured, sacked.
    let mut pk_rush = [[[0u32; 5]; 4]; 3];
    let mut slot_pos = [[0u32; 5]; 5];
    // The offense's receiver slots (outside, the slot) by the listed
    // position of the man in each (WR, CB, TE, RB, anyone else): how often
    // a two-way man lines up at receiver.
    let mut recv_pos = [[0u32; 5]; 2];
    // Designed runs and catches by the bin of `DEPTHS` (and all of them
    // last): the tackles by one man and the credits on a tackle by two, by
    // the credited man's listed position (EDGE, DT, LB, CB, S, anyone
    // else), and the pairs on a run.
    let mut who_one = [[[0u32; 6]; 7]; 2];
    let mut who_two = [[[0u32; 6]; 7]; 2];
    // The same plays by how the book writes the tackle: one man, a tackle
    // with an assist (`PlayRecord::helped`, or a shared loss in the pro
    // book), an assist each.
    let mut written = [[[0u32; 3]; 7]; 2];
    let pro_book = afm_engine::game::rules::helper_form(level);
    let mut run_pairs: std::collections::BTreeMap<(usize, usize), u32> = Default::default();
    let mut backs_n = [0u32; 8];
    let mut saf_n = [0u32; 6];
    // By the receivers, with five backs and with six or more: the snaps and
    // those with three or more safeties.
    let mut third = [[[0u32; 2]; 2]; 4];
    // Each defense's own packages (how far staffs differ): snaps, five or
    // more backs, six; against two receivers on early downs and five or
    // more; against three on third and 7 or more and six; with five backs
    // and a third safety among them.
    let mut team_pk: std::collections::HashMap<usize, [u32; 11]> = Default::default();
    // A team game by the final margin (0-7, 8-16, 17-27, 28 or more), won
    // then lost: games, men with a tackle, the top man's tackles and his
    // share, the top 11's share, the team's tackles.
    let mut by_margin = [[[0.0f64; 6]; 4]; 2];
    let pos_k = |p: P| [P::EDGE, P::DT, P::LB, P::CB, P::S].iter().position(|&x| x == p);
    let group = |p: P| match p {
        P::EDGE | P::DT => Some(0),
        P::LB => Some(1),
        P::CB | P::S => Some(2),
        _ => None,
    };
    for (g, r) in results.iter().enumerate() {
        let (h, a) = pairs[g];
        let ts = [h, a];
        // A man's tackles as the real lines count them (`kick_credits`).
        let kicks = kick_credits(r, level);
        let counted = |id: &u32, l: &afm_engine::game::stats::StatLine| {
            let (ks, ka) = kicks.get(id).copied().unwrap_or_default();
            (l.tackles - ks.min(l.tackles) + l.assists - ka.min(l.assists)) as f64
        };
        for (k, &ti) in ts.iter().enumerate() {
            team_games[ti] += 1;
            let e = season.entry(ti).or_default();
            let mut game: Vec<f64> = Vec::new();
            for (id, l) in r.stats.players[k].iter() {
                let t = counted(id, l);
                if t > 0.0 {
                    *e.1.entry(*id).or_default() += t;
                    game.push(t);
                }
            }
            let mut by_group: [Vec<f64>; 3] = Default::default();
            let gs = grp_season.entry(ti).or_default();
            for (id, l) in r.stats.players[k].iter() {
                let t = counted(id, l);
                if t > 0.0
                    && let Some(q) = who[ti].get(id).and_then(|p| group(p.position))
                {
                    by_group[q].push(t);
                    *gs.entry(*id).or_default() += t;
                }
            }
            for (q, v) in by_group.iter_mut().enumerate() {
                v.sort_by(|a, b| b.same_cmp(a));
                for (k, t) in v.iter().take(8).enumerate() {
                    grp_game[q].0[k] += t;
                }
                grp_game[q].1 += v.len() as f64;
            }
            game.sort_by(|a, b| b.same_cmp(a));
            let all: f64 = game.iter().sum();
            if all > 0.0 {
                for (k, t) in game.iter().enumerate() {
                    in_game.0[k.min(22)] += t / all;
                }
                in_game.1 += game.len() as f64;
                in_game.2 += 1.0;
                let margin = r.stats.score[k] - r.stats.score[1 - k];
                if margin != 0 {
                    let b = match margin.abs() {
                        0..=7 => 0,
                        8..=16 => 1,
                        17..=27 => 2,
                        _ => 3,
                    };
                    let m = &mut by_margin[(margin < 0) as usize][b];
                    m[0] += 1.0;
                    m[1] += game.len() as f64;
                    m[2] += game[0];
                    m[3] += game[0] / all;
                    m[4] += game.iter().take(11).sum::<f64>() / all;
                    m[5] += all;
                }
            }
            e.0 += 1;
            if e.0 == len {
                let mut v: Vec<f64> = e.1.values().copied().collect();
                v.sort_by(|a, b| b.same_cmp(a));
                seasons.push(v);
                e.0 = 0;
                e.1.clear();
                let gs = grp_season.entry(ti).or_default();
                for (q, out) in grp_seasons.iter_mut().enumerate() {
                    let mut v: Vec<f64> = gs
                        .iter()
                        .filter(|(id, _)| who[ti].get(id).and_then(|p| group(p.position)) == Some(q))
                        .map(|x| *x.1)
                        .collect();
                    v.sort_by(|a, b| b.same_cmp(a));
                    for (k, t) in v.iter().take(8).enumerate() {
                        out.0[k] += t / len as f64;
                    }
                    out.1 += 1.0;
                }
                gs.clear();
            }
        }
        for p in r.stats.plays.iter().filter(|p| !p.nullified) {
            let scrimmage = matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble);
            let kick = matches!(p.kind, PlayType::Punt | PlayType::Kickoff);
            let d = 1 - p.offense;
            // Tackles: whoever made them, on his own team.
            let n = p.tacklers.len();
            for &id in &p.tacklers {
                let Some(ti) = ts.iter().copied().find(|&t| who[t].contains_key(&id)) else { continue };
                let m = men.entry((ti, id)).or_default();
                m.tk += 1;
                if kick {
                    m.kick_tk += 1;
                }
            }
            if kick {
                by_kind.kicks[0] += 1;
                by_kind.kicks[1] += n as u32;
                let u = (p.kind == PlayType::Punt) as usize;
                let team_of = |id: u32| ts.iter().copied().find(|&t| who[t].contains_key(&id));
                if let Some(kt) = p.on_field[0].first().and_then(|&id| team_of(id)) {
                    unit_n[u] += 1;
                    for id in &p.on_field[0] {
                        if let Some(pl) = who[kt].get(id) {
                            *units[u].entry(format!("{:?}", pl.position)).or_default() += 1.0;
                        }
                    }
                }
                for &id in &p.tacklers {
                    let Some(pl) = team_of(id).and_then(|t| who[t].get(&id)) else { continue };
                    *unit_tk[u].entry(format!("{:?}", pl.position)).or_default() += 1.0;
                }
            }
            if !scrimmage {
                continue;
            }
            {
                use afm_engine::positions::Position;
                let count = |ids: &[u32], want: &[Position]| {
                    ids.iter()
                        .filter(|id| ts.iter().any(|&t| who[t].get(id).is_some_and(|pl| want.contains(&pl.position))))
                        .count()
                };
                let (o_ids, d_ids) = (&p.on_field[0], &p.on_field[1]);
                if d_ids.len() == 11 && o_ids.len() == 11 {
                    let backs = count(d_ids, &[Position::CB, Position::S]);
                    let saf = count(d_ids, &[Position::S]);
                    backs_n[backs.min(7)] += 1;
                    saf_n[saf.min(5)] += 1;
                    // By the offense's group, as the play caller answers
                    // it (the real table counts listed receivers, which a
                    // real group is by its name; a world's corner who plays
                    // receiver is one of the group's receivers here).
                    let group_wr = match p.personnel.as_str() {
                        "22" | "13" => Some(0),
                        "12" | "21" => Some(1),
                        "11" => Some(2),
                        "10" => Some(3),
                        _ => None,
                    };
                    if p.yardline_100 > 3.0
                        && p.down >= 1
                        && let Some(wr) = group_wr
                    {
                        let col = if p.down <= 2 {
                            0
                        } else if p.togo <= 2.0 {
                            1
                        } else if p.togo <= 6.0 {
                            2
                        } else {
                            3
                        };
                        pk[wr][col][backs.clamp(4, 6) - 4] += 1;
                        // The call's own package: the backs' slots filled.
                        let called = p.roles[1].iter().filter(|&&s| (8..=13).contains(&s)).count();
                        pk_call[wr][col][called.clamp(4, 6) - 4] += 1;
                        if p.rushed != 0 {
                            let r = &mut pk_rush[called.clamp(4, 6) - 4][wr];
                            r[0] += 1;
                            r[1] += p.rushed.count_ones();
                            r[2] += (p.rushed.count_ones() >= 5) as u32;
                            r[3] += p.pressured as u32;
                            r[4] += (p.kind == PlayType::Sack) as u32;
                        }
                        for (k, id) in d_ids.iter().enumerate() {
                            let slot = match p.roles[1].get(k) {
                                Some(8 | 9) => 0,
                                Some(10) => 1,
                                Some(11) => 2,
                                Some(12) => 3,
                                Some(13) => 4,
                                _ => continue,
                            };
                            let listed = match ts.iter().find_map(|&t| who[t].get(id)).map(|pl| pl.position) {
                                Some(Position::CB) => 0,
                                Some(Position::S) => 1,
                                Some(Position::LB) => 2,
                                Some(Position::WR) => 3,
                                _ => 4,
                            };
                            slot_pos[slot][listed] += 1;
                        }
                        for (k, id) in o_ids.iter().enumerate() {
                            let slot = match p.roles[0].get(k) {
                                Some(3 | 4) => 0,
                                Some(5 | 6 | 15) => 1,
                                _ => continue,
                            };
                            let listed = match ts.iter().find_map(|&t| who[t].get(id)).map(|pl| pl.position) {
                                Some(Position::WR) => 0,
                                Some(Position::CB) => 1,
                                Some(Position::TE) => 2,
                                Some(Position::RB) => 3,
                                _ => 4,
                            };
                            recv_pos[slot][listed] += 1;
                        }
                        if backs >= 5 {
                            let t = &mut third[wr][backs.min(6) - 5];
                            t[0] += 1;
                            t[1] += (saf >= 3) as u32;
                        }
                        let t = team_pk.entry(ts[d]).or_default();
                        t[0] += 1;
                        t[1] += (backs >= 5) as u32;
                        t[2] += (backs >= 6) as u32;
                        t[9] += (called >= 5) as u32;
                        t[10] += (called >= 6) as u32;
                        if wr == 1 && col == 0 {
                            t[3] += 1;
                            t[4] += (backs >= 5) as u32;
                        }
                        if wr == 2 && col == 3 {
                            t[5] += 1;
                            t[6] += (backs >= 6) as u32;
                        }
                        if backs == 5 {
                            t[7] += 1;
                            t[8] += (saf >= 3) as u32;
                        }
                    }
                }
            }
            if n > 0 {
                in_on[(n - 1).min(2)] += 1;
            }
            // Tackled or not, by what the play was.
            let kind = match p.kind {
                PlayType::Run if !p.scramble => Some(0),
                PlayType::Run | PlayType::Scramble => Some(1),
                PlayType::Sack => Some(2),
                PlayType::Pass if p.interception => Some(4),
                PlayType::Pass if p.complete => Some(3),
                _ => None,
            };
            if let Some(k) = kind {
                let row = &mut by_kind.kind[k];
                row[0] += 1;
                row[1] += (n > 0) as u32;
                row[2] += n as u32;
                row[3] += (n > 1) as u32;
                let depth = match k {
                    0 => Some(&mut by_kind.run_yards[depth_bin(p.yards)]),
                    3 => Some(&mut by_kind.catch_yac[depth_bin(p.yac).max(1)]),
                    _ => None,
                };
                if let Some(row) = depth {
                    row[0] += 1;
                    row[1] += (n > 0) as u32;
                    row[2] += (n > 1) as u32;
                    row[3] += p.out_of_bounds as u32;
                }
                if (k == 0 || k == 3) && n > 0 {
                    let kk = (k == 3) as usize;
                    let b = if k == 0 { depth_bin(p.yards) } else { depth_bin(p.yac).max(1) };
                    let q = |id: &u32| who[ts[d]].get(id).and_then(|x| pos_k(x.position)).unwrap_or(5);
                    let form = if n == 1 {
                        0
                    } else if pro_book && (p.helped || p.lost()) {
                        1
                    } else {
                        2
                    };
                    written[kk][b][form] += 1;
                    written[kk][6][form] += 1;
                    if n == 1 {
                        who_one[kk][b][q(&p.tacklers[0])] += 1;
                        who_one[kk][6][q(&p.tacklers[0])] += 1;
                    } else {
                        let (x, y) = (q(&p.tacklers[0]), q(&p.tacklers[1]));
                        for z in [x, y] {
                            who_two[kk][b][z] += 1;
                            who_two[kk][6][z] += 1;
                        }
                        if k == 0 {
                            *run_pairs.entry((x.min(y), x.max(y))).or_default() += 1;
                        }
                    }
                }
            }
            if n == 0 {
                let why = if kind.is_none() {
                    0
                } else if p.touchdown {
                    1
                } else if p.out_of_bounds {
                    2
                } else {
                    3
                };
                by_kind.untackled[why] += 1;
            }
            // A carrier out of bounds on a run or a catch, as the real line
            // counts them.
            if p.out_of_bounds && matches!(kind, Some(0 | 3)) {
                by_kind.oob[0] += 1;
                by_kind.oob[1] += (n > 0) as u32;
                by_kind.oob[2] += (n > 1) as u32;
            }
            let ti = ts[d];
            team_snaps[ti] += 1;
            if n > 0 && p.kind != PlayType::Sack && p.yards < 0.0 {
                let deep = (p.yards <= -0.5) as usize;
                losses[(p.kind != PlayType::Run) as usize][deep] += 1;
                if let Some(q) = p.tacklers.first().and_then(|id| who[ti].get(id)).and_then(|x| group(x.position)) {
                    loss_grp[q][deep] += 1;
                }
            }
            let drop = p.kind != PlayType::Run;
            if drop {
                calls.0 += 1;
                calls.1 += p.rushed.count_ones();
                calls.2 += (p.rushed.count_ones() >= 5) as u32;
            } else {
                calls.3 += 1;
            }
            let share = if p.sackers.len() > 1 { 0.5 } else { 1.0 };
            for (k, &id) in p.on_field[1].iter().enumerate() {
                let here = p.tacklers.contains(&id) as u32;
                let j = if drop { 2 } else { 0 };
                if let Some(s) = p.roles[1].get(k).and_then(|&s| per_slot.get_mut(s as usize)) {
                    s[j] += 1;
                    s[j + 1] += here;
                }
                if let Some(q) = who[ti].get(&id).and_then(|x| pos_k(x.position)) {
                    per_pos[q][j] += 1;
                    per_pos[q][j + 1] += here;
                }
                let m = men.entry((ti, id)).or_default();
                m.snaps += 1;
                m.garbage += (p.garbage[d] > 0) as u32;
                let on_him = p.blocks.iter().filter(|b| b.1 == id && b.2 == drop).count();
                let shed = p.blocks.iter().any(|b| b.1 == id && b.2 == drop && !b.3);
                if drop {
                    m.drops += 1;
                    if p.rushed >> k & 1 == 1 {
                        m.rush += 1;
                        let win = p.beat_pass_block(id);
                        let sack = if p.sackers.iter().take(2).any(|&s| s == id) { share } else { 0.0 };
                        m.wins += win as u32;
                        m.press += p.pressures.contains(&id) as u32;
                        m.sacks += sack;
                        m.free += (on_him == 0) as u32;
                        if on_him == 0 {
                            m.free_sacks += sack;
                        }
                    }
                    if p.kind == PlayType::Pass && p.complete && p.tacklers.contains(&id) {
                        m.pass_tk += 1;
                    }
                } else {
                    m.runs += 1;
                    if p.tacklers.contains(&id) {
                        m.run_tk += 1;
                        if p.lost() {
                            let c = if n > 1 { 0.5 } else { 1.0 };
                            m.run_tfl += c;
                            if on_him == 0 {
                                m.tfl_free += c;
                            } else if shed {
                                m.tfl_shed += c;
                            }
                        }
                    }
                }
            }
        }
    }
    let tg: f64 = team_games.iter().sum::<u32>() as f64;
    let snaps: f64 = team_snaps.iter().sum::<u32>() as f64;
    let tot = (in_on[0] + in_on[1] + in_on[2]).max(1) as f64;
    println!(
        "the play log: defense snaps a team game {:.1} | dropbacks {:.1} with {:.2} rushers, five or more on {:.3} | runs {:.1} | men in on a tackle: one {:.3}, two {:.3}, three or more {:.3}",
        snaps / tg,
        calls.0 as f64 / tg,
        calls.1 as f64 / calls.0.max(1) as f64,
        calls.2 as f64 / calls.0.max(1) as f64,
        calls.3 as f64 / tg,
        in_on[0] as f64 / tot,
        in_on[1] as f64 / tot,
        in_on[2] as f64 / tot,
    );
    println!(
        "losses that aren't sacks a team game: runs {:.2} (half a yard or more {:.2}), catches and scrambles {:.2} ({:.2}) | by the first tackler, all and half a yard or more: line {:.2} {:.2}, linebackers {:.2} {:.2}, backs {:.2} {:.2}",
        (losses[0][0] + losses[0][1]) as f64 / tg,
        losses[0][1] as f64 / tg,
        (losses[1][0] + losses[1][1]) as f64 / tg,
        losses[1][1] as f64 / tg,
        (loss_grp[0][0] + loss_grp[0][1]) as f64 / tg,
        loss_grp[0][1] as f64 / tg,
        (loss_grp[1][0] + loss_grp[1][1]) as f64 / tg,
        loss_grp[1][1] as f64 / tg,
        (loss_grp[2][0] + loss_grp[2][1]) as f64 / tg,
        loss_grp[2][1] as f64 / tg,
    );
    // The credits the plays give (every man in on a tackle has one).
    let k = &by_kind;
    let credits: u32 = k.kind.iter().map(|r| r[2]).sum();
    println!(
        "tackle credits on scrimmage plays a team game {:.2}, on kicks {:.2} ({:.2} kicks) | untackled a team game: incomplete {:.2}, touchdown {:.2}, out of bounds {:.2}, other {:.2} | a carrier out of bounds on a run or a catch {:.2} a team game, credits none {:.3}, one {:.3}, two {:.3}",
        credits as f64 / tg,
        k.kicks[1] as f64 / tg,
        k.kicks[0] as f64 / tg,
        k.untackled[0] as f64 / tg,
        k.untackled[1] as f64 / tg,
        k.untackled[2] as f64 / tg,
        k.untackled[3] as f64 / tg,
        k.oob[0] as f64 / tg,
        1.0 - k.oob[1] as f64 / k.oob[0].max(1) as f64,
        (k.oob[1] - k.oob[2]) as f64 / k.oob[0].max(1) as f64,
        k.oob[2] as f64 / k.oob[0].max(1) as f64,
    );
    println!(
        "  by play, a team game, tackled, credits a play, two men: {}",
        ["runs", "scrambles", "sacks", "catches", "interceptions"]
            .iter()
            .zip(k.kind.iter())
            .map(|(name, r)| {
                let n = r[0].max(1) as f64;
                format!(
                    "{name} {:.2}, {:.3}, {:.3}, {:.3}",
                    r[0] as f64 / tg,
                    r[1] as f64 / n,
                    r[2] as f64 / n,
                    r[3] as f64 / r[1].max(1) as f64
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    );
    if !real.plays.is_empty() {
        println!("  {}", real.plays);
    }
    // Runs by their yards and catches by the yards after the catch: the
    // share, two men in on the tackle, out of bounds.
    for (name, b) in [("runs by yards", &by_kind.run_yards), ("catches by yards after the catch", &by_kind.catch_yac)] {
        let all: u32 = b.iter().map(|r| r[0]).sum();
        println!(
            "  {name}: {}",
            DEPTHS
                .iter()
                .zip(b.iter())
                .map(|(d, r)| format!(
                    "{d} {:.3}, two men {:.3}, out of bounds {:.3}",
                    r[0] as f64 / all.max(1) as f64,
                    r[2] as f64 / r[1].max(1) as f64,
                    r[3] as f64 / r[0].max(1) as f64
                ))
                .collect::<Vec<_>>()
                .join("; ")
        );
    }
    if !real.depths.is_empty() {
        println!("  {}", real.depths);
    }
    // The debug counts: the nearest other defender on a tackle by one man.
    {
        use afm_engine::game::sim::{FALL_BINS, FALL_NEAR, FIGHT_LEN};
        use std::sync::atomic::Ordering::Relaxed;
        let edges: Vec<String> = FALL_BINS.iter().map(|e| format!("<{e}")).chain(["far".to_string()]).collect();
        for (k, name) in ["runs, free", "runs, in a block", "catches, free", "catches, in a block"].iter().enumerate() {
            let v: Vec<u64> = FALL_NEAR[k].iter().map(|x| x.load(Relaxed)).collect();
            let n = v.iter().sum::<u64>().max(1) as f64;
            println!(
                "  one man's tackle, the nearest other defender over the next 0.3 s, {name}: {}",
                edges
                    .iter()
                    .zip(v.iter())
                    .map(|(e, x)| format!("{e} {:.3}", *x as f64 / n))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        for (k, name) in ["runs", "catches"].iter().enumerate() {
            let v: Vec<u64> = FIGHT_LEN[k].iter().map(|x| x.load(Relaxed)).collect();
            let n = v.iter().sum::<u64>().max(1) as f64;
            println!(
                "  one man's tackle, held before he went down, {name}: {}",
                ["<0.1", "<0.2", "<0.3", "<0.5", "<0.8", "longer"]
                    .iter()
                    .zip(v.iter())
                    .map(|(e, x)| format!("{e} {:.3}", *x as f64 / n))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    // Who is credited alone and who with another man, by listed position.
    {
        let names = ["EDGE", "DT", "LB", "CB", "S", "other"];
        let sh = |v: &[u32; 6]| {
            let n = v.iter().sum::<u32>().max(1) as f64;
            v.iter().map(|x| format!("{:.3}", *x as f64 / n)).collect::<Vec<_>>().join(" ")
        };
        for (kk, name) in ["designed runs by yards", "catches by yards after the catch"].iter().enumerate() {
            println!(
                "  {name}: the tackler alone, then the two men on a shared tackle, by listed position (EDGE DT LB CB S other), then the tackled plays as the book writes them (one man, a tackle with an assist, an assist each):"
            );
            for b in 0..7 {
                // A catch's first bin is under 3 yards after it.
                if kk == 1 && b == 0 {
                    continue;
                }
                let label = if b == 6 {
                    "all"
                } else if kk == 1 && b == 1 {
                    "<3"
                } else {
                    DEPTHS[b]
                };
                let w = written[kk][b];
                let n = w.iter().sum::<u32>().max(1) as f64;
                println!(
                    "    {label:<6} alone {} | shared {} | written {:.3} {:.3} {:.3}",
                    sh(&who_one[kk][b]),
                    sh(&who_two[kk][b]),
                    w[0] as f64 / n,
                    w[1] as f64 / n,
                    w[2] as f64 / n
                );
            }
            if let Some(t) = &real.tacklers {
                println!(
                    "  real NFL 2023-24, the same (DE OLB DT LB CB S other; OLB is the 3-4 edges and the 4-3 outside linebackers):"
                );
                for row in &t.0[kk] {
                    println!("{row}");
                }
            }
        }
        let runs = by_kind.kind[0][0].max(1) as f64;
        println!(
            "  designed runs, credits a 100 runs alone / shared: {}",
            names
                .iter()
                .enumerate()
                .map(|(q, n)| format!(
                    "{n} {:.2} / {:.2}",
                    100.0 * who_one[0][6][q] as f64 / runs,
                    100.0 * who_two[0][6][q] as f64 / runs
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if let Some(t) = &real.tacklers {
            println!("  {}", t.1);
        }
        let two: u32 = run_pairs.values().sum();
        let mut v: Vec<_> = run_pairs.iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(*x.1));
        println!(
            "  designed runs, the pairs on a shared tackle: {}",
            v.iter()
                .take(14)
                .map(|(k, c)| format!("{}+{} {:.3}", names[k.0], names[k.1], **c as f64 / two.max(1) as f64))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if let Some(t) = &real.tacklers {
            println!("  {}", t.2);
        }
        use afm_engine::game::sim::{FRONT_AT_CONTACT, PILE_MASK, PILE_N, PILE_RULES, PILE_WHO};
        use std::sync::atomic::Ordering::Relaxed;
        let rules = [
            "arm 0.5s",
            "arm 1s",
            "miss 0.5s",
            "blocked 1.2",
            "blocked 1.6",
            "blocked 1.6 winning",
            "free 0.3s",
            "free 0.5s",
        ];
        for (kk, kind) in
            ["designed runs (by yards)", "catches (by seconds since the catch: <0.3, <0.7, <1.2, <2, <3.5, more)"]
                .iter()
                .enumerate()
        {
            println!(
                "  a second man by candidate rule on a tackle one man made in the fight (measured only: the built helper is the blocked man the runner falls into, `Sim::pile_credit`), {kind}: bin, one-man tackles, two-man share, then each rule's share of the one-man tackles and whom it names (EDGE DT LB CB S other)"
            );
            let secs = ["<0.3", "<0.7", "<1.2", "<2", "<3.5", "more"];
            let labels = if kk == 0 { &DEPTHS } else { &secs };
            for (b, label) in labels.iter().copied().map(Some).chain([None]).enumerate() {
                let bins: Vec<usize> = if label.is_some() { vec![b] } else { (0..6).collect() };
                let one: u64 = bins.iter().map(|&x| PILE_N[kk][x][0].load(Relaxed)).sum();
                let two: u64 = bins.iter().map(|&x| PILE_N[kk][x][1].load(Relaxed)).sum();
                let label = label.unwrap_or("all");
                println!("    {label:<6} {one} one-man, two-man share {:.3}", two as f64 / (one + two).max(1) as f64);
                for k in 0..PILE_RULES {
                    let w: Vec<u64> =
                        (0..6).map(|q| bins.iter().map(|&x| PILE_WHO[kk][x][k][q].load(Relaxed)).sum()).collect();
                    let n: u64 = w.iter().sum();
                    println!(
                        "      {:<20} {:.3} | {}",
                        rules[k],
                        n as f64 / one.max(1) as f64,
                        w.iter().map(|x| format!("{:.3}", *x as f64 / n.max(1) as f64)).collect::<Vec<_>>().join(" ")
                    );
                }
                // Unions of rules: any of the masks' bits.
                let any = |m: usize| {
                    let hit: u64 = (0..1usize << PILE_RULES)
                        .filter(|x| x & m != 0)
                        .map(|x| bins.iter().map(|&y| PILE_MASK[kk][y][x].load(Relaxed)).sum::<u64>())
                        .sum();
                    hit as f64 / one.max(1) as f64
                };
                println!(
                    "      any of: arm 0.5s or miss {:.3} | arm 1s or blocked 1.2 {:.3} | arm 1s or blocked 1.6 {:.3} | arm 0.5s, miss or blocked 1.2 {:.3} | blocked 1.6 or free 0.3s {:.3} | blocked 1.2 or free 0.3s {:.3} | arm, miss, blocked 1.6 or free 0.5s {:.3}",
                    any(0b101),
                    any(0b1010),
                    any(0b10010),
                    any(0b1101),
                    any(0b1010000),
                    any(0b1001000),
                    any(0b10010111),
                );
            }
        }
        let states = [
            "down",
            "blk OL",
            "blk TE",
            "blk other",
            "ahead <2",
            "ahead <4",
            "ahead <7",
            "ahead far",
            "behind <2",
            "behind <4",
            "behind <7",
            "behind far",
        ];
        println!("  the front at a designed run's first contact, each other man's state ({}):", states.join(", "));
        for (q, pos) in ["EDGE", "DT", "LB"].iter().enumerate() {
            for (db, depth) in ["<0", "0-2", "2-4", "4-7", "7+"].iter().enumerate() {
                for (by, who) in ["line", "linebacker", "back"].iter().enumerate() {
                    let v: Vec<u64> = FRONT_AT_CONTACT[q][db][by].iter().map(|x| x.load(Relaxed)).collect();
                    let n: u64 = v.iter().sum();
                    if n < 200 {
                        continue;
                    }
                    println!(
                        "    {pos:<5} contact at {depth:<4} by a {who:<10} n {n:>7}: {}",
                        v.iter().map(|x| format!("{:.3}", *x as f64 / n as f64)).collect::<Vec<_>>().join(" ")
                    );
                }
            }
        }
    }
    // A team season's tackles by rank.
    if !seasons.is_empty() {
        let n = seasons.len() as f64;
        let share = |lo: usize, hi: usize| {
            seasons
                .iter()
                .map(|v| {
                    let t: f64 = v.iter().sum();
                    v.iter().skip(lo).take(hi - lo).sum::<f64>() / t.max(1.0)
                })
                .sum::<f64>()
                / n
        };
        println!(
            "a team season's tackles by rank 1-11: {} | the top 11 {:.3}, 12-22 {:.3}, the rest {:.3} | men with a tackle {:.1}",
            (0..11).map(|k| format!("{:.3}", share(k, k + 1))).collect::<Vec<_>>().join(" "),
            share(0, 11),
            share(11, 22),
            share(22, 999),
            seasons.iter().map(|v| v.len() as f64).sum::<f64>() / n,
        );
        println!("  {}", real.season_ranks);
    }
    if in_game.2 > 0.0 {
        let g = in_game.2;
        println!(
            "a team game's tackles by rank 1-11: {} | the top 11 {:.3}, 12-22 {:.3} | men with a tackle {:.1}",
            (0..11).map(|k| format!("{:.3}", in_game.0[k] / g)).collect::<Vec<_>>().join(" "),
            in_game.0[..11].iter().sum::<f64>() / g,
            in_game.0[11..22].iter().sum::<f64>() / g,
            in_game.1 / g,
        );
        println!("  {}", real.game_ranks);
    }
    // By rank inside the group.
    println!(
        "a team game's tackles by rank inside the group (and the men with one), then a season's by rank a team game:"
    );
    for (q, name) in ["line", "linebackers", "backs"].iter().enumerate() {
        let g = in_game.2.max(1.0);
        let n = grp_seasons[q].1.max(1.0);
        println!(
            "  {:<11} {} ({:.2} men) | a season: {}",
            name,
            grp_game[q].0.iter().map(|t| format!("{:.2}", t / g)).collect::<Vec<_>>().join(" "),
            grp_game[q].1 / g,
            grp_seasons[q].0.iter().take(6).map(|t| format!("{:.2}", t / n)).collect::<Vec<_>>().join(" "),
        );
    }
    println!("  {}", real.group_ranks);
    // Snap shares by depth rank: each team's men at a position by snaps.
    let pos_of = |ti: usize, id: u32| who[ti].get(&id).map(|p| p.position);
    println!("snap shares of the team's defense snaps by rank at the position (and in garbage time):");
    for pos in [P::EDGE, P::DT, P::LB, P::CB, P::S] {
        let mut by = [0.0f64; 7];
        let (mut garb, mut all) = (0.0, 0.0);
        for (ti, &team) in team_snaps.iter().enumerate().take(teams.len()) {
            let mut v: Vec<&DefPlays> =
                men.iter().filter(|(k, _)| k.0 == ti && pos_of(ti, k.1) == Some(pos)).map(|x| x.1).collect();
            v.sort_by_key(|m| std::cmp::Reverse(m.snaps));
            for (k, m) in v.iter().take(7).enumerate() {
                by[k] += m.snaps as f64 / team.max(1) as f64 / teams.len() as f64;
            }
            garb += v.iter().map(|m| m.garbage as f64).sum::<f64>();
            all += v.iter().map(|m| m.snaps as f64).sum::<f64>();
        }
        println!(
            "  {:<5} {} | on the field a snap {:.2}, in garbage time {:.3}",
            format!("{pos:?}"),
            by.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join(" "),
            all / snaps,
            garb / all.max(1.0),
        );
    }
    if !real.snaps.is_empty() {
        println!("  {}", real.snaps);
    }
    // Who makes the tackle for his snaps: by position, then by the slot he
    // played on each snap.
    let rate = |t: u32, s: u32| 100.0 * t as f64 / s.max(1) as f64;
    println!(
        "tackle credits a 100 defense snaps on scrimmage plays, all / runs / dropbacks: {}",
        ["EDGE", "DT", "LB", "CB", "S"]
            .iter()
            .zip(per_pos.iter())
            .map(|(n, r)| {
                format!("{n} {:.2} / {:.2} / {:.2}", rate(r[1] + r[3], r[0] + r[2]), rate(r[1], r[0]), rate(r[3], r[2]))
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
    if !real.rates.is_empty() {
        println!("  {}", real.rates);
    }
    let slots: [(&str, &[usize]); 10] = [
        ("DE", &[0, 1]),
        ("DT", &[2, 3, 4]),
        ("Sam", &[5]),
        ("Mike", &[6]),
        ("Will", &[7]),
        ("CB", &[8, 9]),
        ("NCB", &[10]),
        ("DCB", &[11]),
        ("FS", &[12]),
        ("SS", &[13]),
    ];
    println!(
        "by the slot he played, tackles a 100 snaps on runs / on dropbacks (men in the slot a snap): {}",
        slots
            .iter()
            .map(|(n, ix)| {
                let s = |j: usize| ix.iter().map(|&i| per_slot[i][j]).sum::<u32>();
                format!("{n} {:.1}/{:.1} ({:.2})", rate(s(1), s(0)), rate(s(3), s(2)), (s(0) + s(2)) as f64 / snaps)
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
    // True rushes by position and overall over the typical blocker.
    let ovr = |ti: usize, id: u32| who[ti].get(&id).map(|p| overall_for(p.position, &p.attrs));
    println!("true rushes (a dropback he rushed on), by overall over the league's typical blocker:");
    println!(
        "  pos   over       men  rushes/game  of his dropbacks  wins   pressures  sacks/100  free   sacks a season | sacks/100: blocked, free"
    );
    let edges = [-99.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 99.0];
    for pos in [P::EDGE, P::DT, P::LB, P::CB, P::S] {
        let bins: Vec<[f64; 2]> = if matches!(pos, P::EDGE | P::DT) {
            edges.windows(2).map(|w| [w[0], w[1]]).collect()
        } else {
            vec![[-99.0, 99.0]]
        };
        for w in bins {
            let rows: Vec<(&(usize, u32), &DefPlays)> = men
                .iter()
                .filter(|(k, m)| {
                    pos_of(k.0, k.1) == Some(pos)
                        && ovr(k.0, k.1).is_some_and(|o| o - blockers >= w[0] && o - blockers < w[1])
                        && m.rush > 0
                        && (m.rush as f64 / team_games[k.0].max(1) as f64 >= 5.0 || !matches!(pos, P::EDGE | P::DT))
                })
                .collect();
            if rows.is_empty() {
                continue;
            }
            let s = |f: &dyn Fn(&DefPlays) -> f64| rows.iter().map(|x| f(x.1)).sum::<f64>();
            let rush = s(&|m| m.rush as f64).max(1.0);
            let games: f64 = rows.iter().map(|x| team_games[x.0.0] as f64).sum::<f64>().max(1.0);
            let free = s(&|m| m.free as f64);
            let blocked = (rush - free).max(1.0);
            println!(
                "  {:<5} {:>3.0}..{:<3.0} {:>5}  {:>10.2}  {:>15.3}  {:.3}  {:>9.3}  {:>9.2}  {:.3}  {:>14.1} | {:.2}, {:.2}",
                format!("{pos:?}"),
                w[0].max(-9.0),
                w[1].min(40.0),
                rows.len(),
                rush / games,
                rush / s(&|m| m.drops as f64).max(1.0),
                s(&|m| m.wins as f64) / rush,
                s(&|m| m.press as f64) / rush,
                100.0 * s(&|m| m.sacks) / rush,
                free / rush,
                len as f64 * s(&|m| m.sacks) / games,
                100.0 * (s(&|m| m.sacks) - s(&|m| m.free_sacks)) / blocked,
                100.0 * s(&|m| m.free_sacks) / free.max(1.0),
            );
        }
    }
    // The run defense by overall over the typical starter at his position.
    println!(
        "the run defense, by overall over the league's typical starter at his position (men with 10+ run snaps a game):"
    );
    println!(
        "  pos   over       men  run snaps/game  tackles/100  TFL/100  of TFLs: unblocked, off a block won  | tackles a season: runs, catches, kicks, all | TFL a season on runs"
    );
    let cuts = [-99.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 99.0];
    for pos in [P::EDGE, P::DT, P::LB, P::S, P::CB] {
        let start: Vec<f64> = teams
            .iter()
            .flat_map(|t| {
                let d = afm_engine::game::roster::depth_chart(t, 99.0);
                d.list(pos)
                    .iter()
                    .take(afm_engine::game::roster::starters(pos))
                    .map(|&i| overall_for(pos, &t.players[i].attrs))
                    .collect::<Vec<_>>()
            })
            .collect();
        let typical = start.iter().sum::<f64>() / start.len().max(1) as f64;
        for w in cuts.windows(2) {
            let rows: Vec<(&(usize, u32), &DefPlays)> = men
                .iter()
                .filter(|(k, m)| {
                    pos_of(k.0, k.1) == Some(pos)
                        && ovr(k.0, k.1).is_some_and(|o| o - typical >= w[0] && o - typical < w[1])
                        && m.runs as f64 / team_games[k.0].max(1) as f64 >= 10.0
                })
                .collect();
            if rows.is_empty() {
                continue;
            }
            let s = |f: &dyn Fn(&DefPlays) -> f64| rows.iter().map(|x| f(x.1)).sum::<f64>();
            let runs = s(&|m| m.runs as f64).max(1.0);
            let games: f64 = rows.iter().map(|x| team_games[x.0.0] as f64).sum::<f64>().max(1.0);
            let tfl = s(&|m| m.run_tfl).max(1e-9);
            println!(
                "  {:<5} {:>3.0}..{:<3.0} {:>5}  {:>13.1}  {:>11.2}  {:>7.2}  {:>8.3}, {:.3}  | {:.1}, {:.1}, {:.1}, {:.1} | {:.1}",
                format!("{pos:?}"),
                w[0].max(-15.0),
                w[1].min(25.0),
                rows.len(),
                runs / games,
                100.0 * s(&|m| m.run_tk as f64) / runs,
                100.0 * s(&|m| m.run_tfl) / runs,
                s(&|m| m.tfl_free) / tfl,
                s(&|m| m.tfl_shed) / tfl,
                len as f64 * s(&|m| m.run_tk as f64) / games,
                len as f64 * s(&|m| m.pass_tk as f64) / games,
                len as f64 * s(&|m| m.kick_tk as f64) / games,
                len as f64 * s(&|m| m.tk as f64) / games,
                len as f64 * s(&|m| m.run_tfl) / games,
            );
        }
    }
    // The top sack men again on true rushes.
    let mut by: Vec<(&(usize, u32), &DefPlays)> = men.iter().collect();
    by.sort_by(|a, b| {
        (b.1.sacks / team_games[b.0.0].max(1) as f64).same_cmp(&(a.1.sacks / team_games[a.0.0].max(1) as f64))
    });
    // Who covers kicks: tackles on kickoffs and punts a team game by position,
    // and the share made by men who play half their side's scrimmage snaps.
    {
        let mut by: std::collections::BTreeMap<String, (f64, f64)> = Default::default();
        let (mut all, mut st) = (0.0, 0.0);
        for (k, m) in men.iter().filter(|x| x.1.kick_tk > 0) {
            let Some(p) = who[k.0].get(&k.1) else { continue };
            let starter = m.snaps as f64 >= 0.5 * team_snaps[k.0] as f64;
            let e = by.entry(format!("{:?}", p.position)).or_default();
            e.0 += m.kick_tk as f64;
            all += m.kick_tk as f64;
            if starter {
                e.1 += m.kick_tk as f64;
                st += m.kick_tk as f64;
            }
        }
        println!(
            "tackles on kicks a team game {:.2}, by starters on defense {:.3} | by position (and its starters' part): {}",
            all / tg,
            st / all.max(1.0),
            by.iter().map(|(k, v)| format!("{k} {:.2} ({:.2})", v.0 / tg, v.1 / tg)).collect::<Vec<_>>().join(", "),
        );
        let list = |m: &std::collections::BTreeMap<String, f64>, d: f64| {
            let mut v: Vec<(&String, &f64)> = m.iter().collect();
            v.sort_by(|a, b| b.1.same_cmp(a.1));
            v.iter().map(|(k, x)| format!("{k} {:.2}", *x / d)).collect::<Vec<_>>().join(", ")
        };
        for (u, name) in ["kickoffs", "punts"].iter().enumerate() {
            let tk: f64 = unit_tk[u].values().sum();
            println!(
                "  {name} {:.2} a team game: the kicking team's men a kick {} | tackles a team game {:.2}, by position {}",
                unit_n[u] as f64 / tg,
                list(&units[u], unit_n[u].max(1) as f64),
                tk / tg,
                list(&unit_tk[u], tg),
            );
        }
        if let Some(k) = &real.kicks {
            println!("  real NFL 2023-24: {k}");
        }
    }
    {
        let snaps: u32 = backs_n.iter().sum();
        let sh = |v: &[u32]| {
            let m: u32 = v.iter().sum();
            v.iter().map(|&x| format!("{:.3}", x as f64 / m.max(1) as f64)).collect::<Vec<_>>().join("/")
        };
        let mean = |v: &[u32]| {
            v.iter().enumerate().map(|(k, &x)| k as f64 * x as f64).sum::<f64>() / v.iter().sum::<u32>().max(1) as f64
        };
        println!(
            "the defense's backs a snap (3 4 5 6 7): {} | mean {:.2} | safeties (0-5): {}, mean {:.2}",
            sh(&backs_n[3..8]),
            mean(&backs_n),
            sh(&saf_n),
            mean(&saf_n),
        );
        let cols = ["early", "3rd 1-2", "3rd 3-6", "3rd 7+"];
        let rows: Vec<String> = (0..4)
            .map(|w| {
                format!(
                    "{} WR {}",
                    w + 1,
                    (0..4).map(|c| format!("{} {}", cols[c], sh(&pk[w][c]))).collect::<Vec<_>>().join(", ")
                )
            })
            .collect();
        println!("  by the receivers and the down, 4/5/6 backs: {} | on {snaps} snaps", rows.join("; "));
        let rows: Vec<String> = (0..4)
            .map(|w| {
                format!(
                    "{} WR {}",
                    w + 1,
                    (0..4).map(|c| format!("{} {}", cols[c], sh(&pk_call[w][c]))).collect::<Vec<_>>().join(", ")
                )
            })
            .collect();
        println!("  by the call (the backs' slots on the field, whoever plays them): {}", rows.join("; "));
        // The pass rush by the call's backs (four, five, six, then all).
        let all: u32 = pk_rush.iter().flatten().map(|r| r[0]).sum();
        let rush = |rows: &[[u32; 5]]| {
            let r = rows.iter().fold([0u32; 5], |mut a, r| {
                (0..5).for_each(|k| a[k] += r[k]);
                a
            });
            let n = r[0].max(1) as f64;
            format!(
                "{:.3} {:.2} {:.3} {:.3} {:.3}",
                r[0] as f64 / all.max(1) as f64,
                r[1] as f64 / n,
                r[2] as f64 / n,
                r[3] as f64 / n,
                r[4] as f64 / n
            )
        };
        println!(
            "  dropbacks by the call's backs (four | five | six | all): share of dropbacks, rushers, five or more rushing, pressured, sacked: {} | {} | {} | {}",
            rush(&pk_rush[0]),
            rush(&pk_rush[1]),
            rush(&pk_rush[2]),
            rush(&pk_rush.concat()),
        );
        if let Some(k) = &real.rush {
            println!(
                "    real NFL 2023-24 (by listed backs; pressured is FTN's flag, a wider count than the book's): {k}"
            );
        }
        let by_wr: Vec<u32> = (0..4).map(|w| pk_call[w].iter().flatten().sum()).collect();
        let by_col: Vec<u32> = (0..4).map(|c| (0..4).map(|w| pk_call[w][c].iter().sum::<u32>()).sum()).collect();
        println!(
            "  these snaps by the offense's receivers (1 2 3 4): {} | by the down (early, 3rd 1-2, 3-6, 7+): {} | real NFL 2023-24: 0.063/0.287/0.641/0.009 | 0.770/0.050/0.076/0.104",
            sh(&by_wr),
            sh(&by_col)
        );
        let call_all: Vec<u32> = (0..3).map(|b| pk_call.iter().flatten().map(|c| c[b]).sum()).collect();
        println!("  by the call over all these snaps (four, five, six backs): {}", sh(&call_all));
        println!(
            "  the backs' slots by the listed position of the man in each (CB/S/LB/WR/other): outside corners {}, nickel {}, dime {}, free safety {}, strong safety {}",
            sh(&slot_pos[0]),
            sh(&slot_pos[1]),
            sh(&slot_pos[2]),
            sh(&slot_pos[3]),
            sh(&slot_pos[4]),
        );
        println!(
            "  the offense's receiver slots by the listed position of the man in each (WR/CB/TE/RB/other): outside {}, the slot {}",
            sh(&recv_pos[0]),
            sh(&recv_pos[1]),
        );
        let of = |b: usize| {
            (0..4)
                .map(|w| format!("{:.3}", third[w][b][1] as f64 / third[w][b][0].max(1) as f64))
                .collect::<Vec<_>>()
                .join("/")
        };
        println!("  three or more safeties by the receivers (1 2 3 4): with five backs {}, with six {}", of(0), of(1));
        if let Some(k) = &real.packages {
            println!("  real NFL 2023-24: {k}");
        }
        // How far the defenses differ: the 10th percentile, the median and
        // the 90th of the teams' shares and their spread on the log odds.
        let differ = |hit: usize, of: usize| {
            let mut v: Vec<f64> =
                team_pk.values().filter(|t| t[of] >= 40).map(|t| t[hit] as f64 / t[of] as f64).collect();
            v.sort_by(|a, b| a.same_cmp(b));
            if v.is_empty() {
                return "none".to_string();
            }
            let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
            let lg = |x: f64| (x.clamp(0.005, 0.995) / (1.0 - x.clamp(0.005, 0.995))).same_ln();
            let m = v.iter().map(|&x| lg(x)).sum::<f64>() / v.len() as f64;
            let sd = (v.iter().map(|&x| (lg(x) - m).same_powi(2)).sum::<f64>() / (v.len() - 1).max(1) as f64).sqrt();
            format!("{:.3} {:.3} {:.3} ({:.2})", at(0.1), at(0.5), at(0.9), sd)
        };
        println!(
            "  by team, the 10th percentile, median and 90th (spread on the log odds): five or more backs {}, six {} | five or more against two receivers early {} | six against three on third and 7+ {} | a third safety with five backs {}",
            differ(1, 0),
            differ(2, 0),
            differ(4, 3),
            differ(6, 5),
            differ(8, 7),
        );
        println!("  by team by the call: five or more backs {}, six {}", differ(9, 0), differ(10, 0));
        // The staffs' own habits (`Staff::nickel` in deviations from the
        // typical coordinator, `Staff::dime`) and the head coaches' asks.
        let spread = |v: &[f64]| {
            let m = v.iter().sum::<f64>() / v.len().max(1) as f64;
            let sd = (v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt();
            format!("{m:+.2} ({sd:.2})")
        };
        use afm_engine::game::roster::{NICKEL_SPREAD, NICKEL_TYPICAL};
        let nickel: Vec<f64> = teams.iter().map(|t| (t.staff.nickel - NICKEL_TYPICAL) / NICKEL_SPREAD).collect();
        let dime: Vec<f64> = teams.iter().map(|t| t.staff.dime).collect();
        let asks = teams.iter().fold([0usize; 2], |mut n, t| {
            if let Some((b, _)) = t.staff.guide.front.pull() {
                n[b.nickel_base() as usize] += 1;
            }
            n
        });
        println!(
            "  the {} staffs' habits, mean (spread): nickel {}, dime {} | head coaches asking for a 4-3 or 3-4 base {}, for a nickel base {}",
            teams.len(),
            spread(&nickel),
            spread(&dime),
            asks[0],
            asks[1]
        );
        // The men each staff names to its corner jobs at kickoff, by listed
        // position: a safety his staff taught the nickel, a receiver who
        // crosses over by the two-way rule.
        let mut named = [[0usize; 4]; 2];
        for (k, t) in teams.iter().enumerate() {
            for (sp, id) in afm_engine::game::flow::seating(t, level).jobs {
                let row = match sp {
                    afm_engine::spots::Spot::CB => 0,
                    afm_engine::spots::Spot::NB => 1,
                    _ => continue,
                };
                let col = match who[k].get(&id).map(|p| p.position) {
                    Some(P::CB) => 0,
                    Some(P::S) => 1,
                    Some(P::WR) => 2,
                    _ => 3,
                };
                named[row][col] += 1;
            }
        }
        println!(
            "  the men named to the corner jobs at kickoff by listed position (CB/S/WR/other): outside {}/{}/{}/{}, the nickel {}/{}/{}/{}",
            named[0][0], named[0][1], named[0][2], named[0][3], named[1][0], named[1][1], named[1][2], named[1][3]
        );
        if let Some(k) = &real.teams {
            println!("  real NFL 2023-24 team seasons: {k}");
        }
    }
    {
        let row = |w: usize| {
            let n: f64 = by_margin[w].iter().map(|m| m[0]).sum::<f64>().max(1.0);
            by_margin[w]
                .iter()
                .map(|m| {
                    let g = m[0].max(1.0);
                    format!(
                        "{:.3} {:.1} {:.2} {:.3} {:.3} {:.1}",
                        m[0] / n,
                        m[1] / g,
                        m[2] / g,
                        m[3] / g,
                        m[4] / g,
                        m[5] / g
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ")
        };
        println!(
            "a team game's tackles by the final margin (0-7 | 8-16 | 17-27 | 28+): share of games, men with a tackle, the top man's tackles, his share, the top 11's share, the team's tackles"
        );
        println!("  won: {}", row(0));
        println!("  lost: {}", row(1));
        if let Some(k) = &real.margins {
            println!("  {k}");
        }
    }
    println!("the top 12 by sacks, on true rushes:");
    for (k, m) in by.iter().take(12) {
        let Some(p) = who[k.0].get(&k.1) else { continue };
        let g = team_games[k.0].max(1) as f64;
        let rush = m.rush.max(1) as f64;
        println!(
            "  {:<22} {:?} ovr {:.1} ({:+.1}) | sacks a season {:.1} | snap share {:.2} | rushes a game {:.1} of {:.1} dropbacks on | wins {:.3}, pressures {:.3}, sacks/100 {:.2} | free {:.3} | run TFL a season {:.1} (unblocked {:.2}, off a block won {:.2}) on {:.1} run snaps a game",
            teams[k.0].name,
            p.position,
            overall_for(p.position, &p.attrs),
            overall_for(p.position, &p.attrs) - blockers,
            len as f64 * m.sacks / g,
            m.snaps as f64 / team_snaps[k.0].max(1) as f64,
            m.rush as f64 / g,
            m.drops as f64 / g,
            m.wins as f64 / rush,
            m.press as f64 / rush,
            100.0 * m.sacks / rush,
            m.free as f64 / rush,
            len as f64 * m.run_tfl / g,
            m.tfl_free / m.run_tfl.max(1e-9),
            m.tfl_shed / m.run_tfl.max(1e-9),
            m.runs as f64 / g,
        );
    }
}

/// AFM_QBRUN=1: who carries the ball (realism audit item 3, the college
/// quarterbacks' runs): every carry a team game by who carried it, the
/// quarterback's designed runs, sneaks, scrambles and kneels apart; his runs
/// and scrambles together a carry, by down and distance and a 100 plays, as
/// a college book keeps them; by team, by each staff's scheme and by the
/// starter's legs against his league's typical starter (`flow::qb_legs`);
/// and each run call a team game with the quarterback's share of its
/// carries, his yards a carry and everyone's. Real: FBS 2024 from cfbfastR
/// (FBS against FBS, the regular season; sacks out, scrambles in, as its
/// book keeps them), the NFL 2024 from nflverse (a quarterback is a man with
/// 20 or more throws; the sneaks are designed runs up the middle on 2 or
/// less to go); the scripts are in the project folder at `afm/item3-qb-runs/`.
fn qb_runs_read(
    results: &[afm_engine::game::GameResult],
    teams: &[afm_engine::game::GameTeam],
    pairs: &[(usize, usize)],
    level: Level,
) {
    use afm_engine::game::playbook::{RUN_CONCEPTS, RunConcept};
    use afm_engine::game::stats::PlayType;
    use afm_engine::positions::Position as P;
    use std::collections::HashMap;
    let who: Vec<HashMap<u32, P>> =
        teams.iter().map(|t| t.players.iter().map(|p| (p.id, p.position)).collect()).collect();
    let tg = 2.0 * results.len() as f64;
    // The run concept of a call: the longest run name the call's run part
    // ends with (an option's handoff reads its run part, as `run_gap` does).
    let concept = |call: &str| -> Option<RunConcept> {
        let c = call.trim_end_matches(" (audible)");
        let c = c.split(" with ").next().unwrap_or(c);
        let c = c.trim_end_matches(" left").trim_end_matches(" right");
        RUN_CONCEPTS.into_iter().filter(|rc| c.ends_with(rc.name())).max_by_key(|rc| rc.name().len())
    };
    // Carries by who carried: the quarterback's designed runs (sneaks out),
    // sneaks, scrambles, kneels; backs, receivers, tight ends, anyone else.
    const BY: [&str; 8] = ["QB designed", "QB sneaks", "QB scrambles", "kneels", "RB", "WR", "TE", "others"];
    let mut by = [[0.0f64; 2]; 8];
    // The quarterback's runs and scrambles together (kneels out): carries,
    // yards, 10+, 20+, losses; and designed alone, scrambles alone.
    let mut all = [0.0f64; 5];
    let mut des = [0.0f64; 5];
    let mut scr = [0.0f64; 5];
    let add = |v: &mut [f64; 5], y: f64| {
        v[0] += 1.0;
        v[1] += y;
        v[2] += (y >= 10.0) as u8 as f64;
        v[3] += (y >= 20.0) as u8 as f64;
        v[4] += (y < 0.0) as u8 as f64;
    };
    // By down and distance: his runs and scrambles, designed among them, yards.
    const DD: [&str; 7] =
        ["1st down", "2nd, 1-3", "2nd, 4-6", "2nd, 7+", "3rd/4th, 1-2", "3rd/4th, 3-6", "3rd/4th, 7+"];
    const REAL_DD: [(f64, f64); 7] =
        [(2.65, 5.78), (0.33, 4.87), (0.51, 5.78), (1.41, 5.92), (0.70, 3.87), (0.67, 6.03), (0.76, 7.85)];
    let mut dd = [[0.0f64; 3]; 7];
    // Each team: his runs and scrambles, designed, scrambles, team games,
    // plays (runs and dropbacks) and dropbacks.
    let mut team = vec![[0.0f64; 6]; teams.len()];
    // Each run call: called, the quarterback carried, his yards.
    let mut calls: HashMap<&'static str, [f64; 4]> = HashMap::new();
    for (g, r) in results.iter().enumerate() {
        let (h, a) = pairs[g];
        let ti = [h, a];
        for &t in &ti {
            team[t][3] += 1.0;
        }
        for p in &r.stats.plays {
            if p.nullified {
                continue;
            }
            let t = ti[p.offense];
            let pos = |id: Option<u32>| id.and_then(|i| who[t].get(&i).copied());
            match p.kind {
                PlayType::Kneel => {
                    by[3][0] += 1.0;
                    by[3][1] += p.yards;
                    continue;
                }
                PlayType::Pass | PlayType::Sack => {
                    team[t][4] += 1.0;
                    team[t][5] += 1.0;
                    continue;
                }
                PlayType::Scramble => {
                    team[t][4] += 1.0;
                    team[t][5] += 1.0;
                    by[2][0] += 1.0;
                    by[2][1] += p.yards;
                    add(&mut all, p.yards);
                    add(&mut scr, p.yards);
                    team[t][0] += 1.0;
                    team[t][2] += 1.0;
                }
                PlayType::Run => {
                    team[t][4] += 1.0;
                    let rc = concept(&p.call);
                    let qb = pos(p.carrier) == Some(P::QB);
                    if let Some(rc) = rc {
                        let e = calls.entry(rc.name()).or_default();
                        e[0] += 1.0;
                        e[3] += p.yards;
                        if qb {
                            e[1] += 1.0;
                            e[2] += p.yards;
                        }
                    }
                    let k = match pos(p.carrier) {
                        Some(P::QB) if rc == Some(RunConcept::Sneak) => 1,
                        Some(P::QB) => 0,
                        Some(P::RB) => 4,
                        Some(P::WR) => 5,
                        Some(P::TE) => 6,
                        _ => 7,
                    };
                    by[k][0] += 1.0;
                    by[k][1] += p.yards;
                    if !qb {
                        continue;
                    }
                    add(&mut all, p.yards);
                    add(&mut des, p.yards);
                    team[t][0] += 1.0;
                    team[t][1] += 1.0;
                }
                _ => continue,
            }
            let togo = p.togo.round().max(1.0);
            let b = match p.down {
                1 => 0,
                2 if togo <= 3.0 => 1,
                2 if togo <= 6.0 => 2,
                2 => 3,
                _ if togo <= 2.0 => 4,
                _ if togo <= 6.0 => 5,
                _ => 6,
            };
            dd[b][0] += 1.0;
            dd[b][1] += (p.kind == PlayType::Run) as u8 as f64;
            dd[b][2] += p.yards;
        }
    }
    let fbs = level == Level::FBS;
    let nfl = level == Level::NFL;
    println!("\n=== Who carries the ball (AFM_QBRUN) {tg:.0} team games ===");
    let real_by: [Option<f64>; 8] = if fbs {
        [None, None, None, None, Some(23.67), Some(1.13), Some(0.18), None]
    } else if nfl {
        [Some(1.27), Some(0.35), Some(1.95), Some(0.74), None, None, None, None]
    } else {
        [None; 8]
    };
    let mut line = String::from("carries a team game by who carried (yards a carry; real a team game)");
    for (k, name) in BY.iter().enumerate() {
        line.push_str(&format!(
            " | {name} {:.2} ({:.2}{})",
            by[k][0] / tg,
            by[k][1] / by[k][0].max(1.0),
            real_by[k].map_or(String::new(), |r| format!("; {r:.2}"))
        ));
    }
    println!("{line}");
    let ln = |v: &[f64; 5]| {
        format!(
            "{:.2} a team game, {:.2} a carry, 10+ {:.3}, 20+ {:.3}, losses {:.3}",
            v[0] / tg,
            v[1] / v[0].max(1.0),
            v[2] / v[0].max(1.0),
            v[3] / v[0].max(1.0),
            v[4] / v[0].max(1.0)
        )
    };
    let plays: f64 = team.iter().map(|t| t[4]).sum();
    let drops: f64 = team.iter().map(|t| t[5]).sum();
    let real_all = if fbs {
        " | real FBS 2024: 7.03 a team game, 5.82 a carry, 10+ 0.193, 20+ 0.045, losses 0.075; 10.66 a 100 plays"
    } else if nfl {
        " | real NFL 2024: 3.55 a team game, 5.91 a carry, 10+ 0.205, 20+ 0.042; 5.80 a 100 plays"
    } else {
        ""
    };
    println!(
        "the quarterbacks' runs and scrambles: {}; {:.2} a 100 plays (runs and dropbacks){real_all}",
        ln(&all),
        100.0 * all[0] / plays.max(1.0)
    );
    println!(
        "  designed (sneaks in): {} | scrambles: {}, {:.4} of dropbacks{}",
        ln(&des),
        ln(&scr),
        scr[0] / drops.max(1.0),
        if nfl {
            " (real NFL 2024: designed 1.62 at 3.56 a carry; scrambles 1.95 at 7.85, 0.0528 of dropbacks)"
        } else {
            ""
        }
    );
    let mut line = String::from("  by down and distance, a team game (designed among them), yards a carry");
    for (b, name) in DD.iter().enumerate() {
        line.push_str(&format!(
            " | {name} {:.2} ({:.2}) {:.2}{}",
            dd[b][0] / tg,
            dd[b][1] / tg,
            dd[b][2] / dd[b][0].max(1.0),
            if fbs { format!(" [real {:.2} {:.2}]", REAL_DD[b].0, REAL_DD[b].1) } else { String::new() }
        ));
    }
    println!("{line}");
    // By team: each team's runs and scrambles a game.
    let pct = |mut v: Vec<f64>, q: f64| {
        v.sort_by(|a, b| a.same_cmp(b));
        if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f64 * q).round() as usize] }
    };
    let per: Vec<f64> = team.iter().filter(|t| t[3] > 0.0).map(|t| t[0] / t[3]).collect();
    let qs = [0.1, 0.25, 0.5, 0.75, 0.9];
    println!(
        "  by team, a game, the 10th/25th/50th/75th/90th: {}{}",
        qs.iter().map(|&q| format!("{:.2}", pct(per.clone(), q))).collect::<Vec<_>>().join(" "),
        if fbs {
            " (real FBS 2024 2.85 4.32 6.48 8.95 12.31)"
        } else if nfl {
            " (real NFL 2024 1.24 2.28 2.79 4.46 5.78)"
        } else {
            ""
        }
    );
    // By scheme, and by the starter's legs against his league's typical
    // starter (`flow::qb_legs`), in points.
    const THREAT_AT: [f64; 4] = [-10.0, -3.0, 3.0, 10.0];
    let mut schemes: Vec<(String, [f64; 5])> = Vec::new();
    let mut threat = [[0.0f64; 5]; 5];
    let mut legs_all: Vec<f64> = Vec::new();
    for (i, t) in teams.iter().enumerate() {
        let v = &team[i];
        if v[3] == 0.0 {
            continue;
        }
        let name = format!("{:?}", t.staff.off_scheme);
        let k = match schemes.iter().position(|s| s.0 == name) {
            Some(k) => k,
            None => {
                schemes.push((name, [0.0; 5]));
                schemes.len() - 1
            }
        };
        let s = &mut schemes[k].1;
        s[0] += 1.0;
        s[1] += v[0];
        s[2] += v[1];
        s[3] += v[2];
        s[4] += v[3];
        let chart = afm_engine::game::roster::depth_chart(t, 99.0);
        let q = chart
            .list(P::QB)
            .first()
            .map_or(0.0, |&j| afm_engine::game::flow::qb_legs(&t.players[j], level, t.league.as_deref()));
        legs_all.push(q);
        let b = THREAT_AT.iter().filter(|&&x| q >= x).count();
        let e = &mut threat[b];
        e[0] += 1.0;
        e[1] += v[0];
        e[2] += v[1];
        e[3] += v[2];
        e[4] += v[3];
    }
    schemes.sort_by(|a, b| a.0.cmp(&b.0));
    let mut line = String::from("  by scheme: teams, a game all (designed, scrambles)");
    for (name, s) in &schemes {
        line.push_str(&format!(
            " | {name} {:.0}, {:.2} ({:.2}, {:.2})",
            s[0],
            s[1] / s[4].max(1.0),
            s[2] / s[4].max(1.0),
            s[3] / s[4].max(1.0)
        ));
    }
    println!("{line}");
    const THREAT: [&str; 5] = ["under -10", "-10 to -3", "-3 to 3", "3 to 10", "10 and up"];
    let mut line = format!(
        "  by the starter's legs against his league's typical starter (10th/50th/90th {:.1} {:.1} {:.1}): teams, a game all (designed, scrambles)",
        pct(legs_all.clone(), 0.1),
        pct(legs_all.clone(), 0.5),
        pct(legs_all.clone(), 0.9)
    );
    for (b, name) in THREAT.iter().enumerate() {
        let e = &threat[b];
        line.push_str(&format!(
            " | {name} {:.0}, {:.2} ({:.2}, {:.2})",
            e[0],
            e[1] / e[4].max(1.0),
            e[2] / e[4].max(1.0),
            e[3] / e[4].max(1.0)
        ));
    }
    println!("{line}");
    let mut cs: Vec<(&&str, &[f64; 4])> = calls.iter().collect();
    cs.sort_by(|a, b| b.1[0].same_cmp(&a.1[0]).then(a.0.cmp(b.0)));
    let mut line = String::from(
        "  the run calls a team game (the quarterback's share of the carries, his yards a carry; everyone's yards a carry)",
    );
    for (name, v) in cs {
        line.push_str(&format!(
            " | {name} {:.2} ({:.2}, {:.2}; {:.2})",
            v[0] / tg,
            v[1] / v[0].max(1.0),
            v[2] / v[1].max(1.0),
            v[3] / v[0].max(1.0)
        ));
    }
    println!("{line}");
}

/// AFM_BLITZ=1: the blitz, by how many came, who came and who picked him up
/// (realism audit item 3's second lane, linebackers and backs behind the
/// line). Dropbacks by the number of rushers and with and without a blitz
/// called against the NFL's 2021-25 (`engine_targets.json`), and by the
/// defense's rush call; each call's blitzers by who picked them up and how
/// often a back pass blocked; each group's rushes a team game, pressures a
/// rush and sacks a 100 rushes against Pro Football Reference's blitz counts
/// 2018-24 (`data/real-world/blitz.json`, NFL only: nobody charts college
/// blitzes by player), split by the first kind of blocker on him (a lineman,
/// a back, a tight end or receiver, nobody), with when he first met a blocker
/// and how long the passer had the ball, and the linebackers by spot; and
/// runs with and without a blitz called. AFM_BLITZ=2 adds the free blitzers
/// by the rush call and the offense's call, and the edges nobody touched.
fn blitz_read(
    results: &[afm_engine::game::GameResult],
    teams: &[afm_engine::game::GameTeam],
    pairs: &[(usize, usize)],
) {
    use afm_engine::game::stats::PlayType;
    use afm_engine::positions::Position as P;
    use std::collections::HashMap;
    let who: Vec<HashMap<u32, P>> =
        teams.iter().map(|t| t.players.iter().map(|p| (p.id, p.position)).collect()).collect();
    const WHO: [&str; 5] = ["edges", "tackles", "linebackers", "corners", "safeties"];
    const BY: [&str; 6] = [
        "a lineman",
        "a back",
        "a tight end or receiver",
        "a block that left no record",
        "nobody touched him: a blocker had him at the snap",
        "nobody touched him, nobody had him",
    ];
    #[derive(Default, Clone, Copy)]
    struct Cell {
        n: f64,
        press: f64,
        any: f64,
        sacks: f64,
        hits: f64,
        contact: f64,
        contacts: f64,
        held: f64,
        early: f64,
        doubled: f64,
    }
    #[derive(Default, Clone, Copy)]
    struct Drop {
        n: f64,
        press: f64,
        sacks: f64,
        epa: f64,
        scr: f64,
        thrown: f64,
        ttt: f64,
        comp: f64,
        yards: f64,
        ints: f64,
    }
    #[derive(Default, Clone, Copy)]
    struct Runs {
        n: f64,
        yards: f64,
        lost: f64,
        stuffed: f64,
        ten: f64,
    }
    let mut cells = [[Cell::default(); 6]; 5];
    // Dropbacks by the defense's rush call, and the rushers it sent.
    const RUSH: [&str; 6] =
        ["four-man rush", "linebacker blitz", "DB blitz", "double-A blitz", "simulated pressure", "fire zone"];
    let mut by_call = [Drop::default(); 6];
    let mut by_call_n = [0.0f64; 6];
    // The blitzers on each call by who picked them up, and their sacks; the
    // dropbacks a back pass blocked on, and the ones he ran a route on.
    let mut call_by = [[[0.0f64; 2]; 6]; 6];
    let mut free_names: HashMap<String, [u32; 3]> = HashMap::new();
    let mut back_blocked = [[0.0f64; 3]; 6];
    // Scrambles: all, stopped behind the line, at it, and the men who made
    // the stop behind it by group (line, linebackers, backs).
    let mut scr = [0.0f64; 3];
    let mut scr_by = [0.0f64; 3];
    // Edge rushes and the ones nobody touched, by the offense's call:
    // screens, RPOs, boots, other play action, straight drops.
    let mut edge_calls = [[0.0f64; 2]; 5];
    let mut edge_names: HashMap<String, u32> = HashMap::new();
    // Sacks by when the passer went down: under 2.0 s, to 2.5, 3.0, 3.5,
    // 4.5 and later, and the seconds summed.
    let mut sack_t = [0.0f64; 7];
    let mut by_n = [Drop::default(); 5];
    let mut by_flag = [Drop::default(); 2];
    let mut runs = [Runs::default(); 2];
    let tg = 2.0 * results.len() as f64;
    use afm_engine::game::scrimmage::DSlot;
    const LB_SPOTS: [DSlot; 3] = [DSlot::Sam, DSlot::Mike, DSlot::Will];
    let mut lb_spot = [[0.0f64; 3]; 3];
    for (g, r) in results.iter().enumerate() {
        let (h, a) = pairs[g];
        let ts = [h, a];
        for p in r.stats.plays.iter().filter(|p| !p.nullified) {
            if p.kind == PlayType::Run {
                let x = &mut runs[p.blitz as usize];
                x.n += 1.0;
                x.yards += p.yards;
                x.lost += p.lost() as u8 as f64;
                x.stuffed += (p.yards <= 0.0) as u8 as f64;
                x.ten += (p.yards >= 10.0) as u8 as f64;
                continue;
            }
            if !matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) || p.rushed == 0 {
                continue;
            }
            let (ot, dt) = (ts[p.offense], ts[1 - p.offense]);
            if p.kind == PlayType::Scramble {
                scr[0] += 1.0;
                if p.yards < 0.0 {
                    scr[1] += 1.0;
                    match p.tacklers.first().and_then(|id| who[dt].get(id)) {
                        Some(P::EDGE | P::DT) => scr_by[0] += 1.0,
                        Some(P::LB) => scr_by[1] += 1.0,
                        Some(P::CB | P::S) => scr_by[2] += 1.0,
                        _ => {}
                    }
                } else if p.yards < 0.5 {
                    scr[2] += 1.0;
                }
            }
            if p.kind == PlayType::Sack {
                let t = p.time_to_throw;
                let k = [2.0, 2.5, 3.0, 3.5, 4.5].iter().position(|&x| t < x).unwrap_or(5);
                sack_t[k] += 1.0;
                sack_t[6] += t;
            }
            let n = p.rushed.count_ones() as usize;
            let thrown = p.kind == PlayType::Pass;
            let add = |d: &mut Drop| {
                d.n += 1.0;
                d.press += p.pressured as u8 as f64;
                d.sacks += (p.kind == PlayType::Sack) as u8 as f64;
                d.epa += p.epa;
                d.scr += (p.kind == PlayType::Scramble) as u8 as f64;
                if thrown {
                    d.thrown += 1.0;
                    d.ttt += p.time_to_throw;
                    d.comp += p.complete as u8 as f64;
                    d.yards += if p.complete { p.yards } else { 0.0 };
                    d.ints += p.interception as u8 as f64;
                }
            };
            add(&mut by_n[n.clamp(3, 7) - 3]);
            add(&mut by_flag[p.blitz as usize]);
            // The defense's rush call, as the play record names it.
            let k = RUSH.iter().position(|x| p.defense_call.split(", ").nth(1) == Some(*x)).unwrap_or(0);
            add(&mut by_call[k]);
            by_call_n[k] += n as f64;
            let call = k;
            back_blocked[call][0] += 1.0;
            if p.blocks.iter().any(|b| b.2 && who[ot].get(&b.0) == Some(&P::RB)) {
                back_blocked[call][1] += 1.0;
            }
            if p.on_field[0].iter().any(|id| who[ot].get(id) == Some(&P::RB)) {
                back_blocked[call][2] += 1.0;
            }
            let share = if p.sackers.len() > 1 { 0.5 } else { 1.0 };
            for (k, id) in p.on_field[1].iter().enumerate() {
                if p.rushed >> k & 1 == 0 {
                    continue;
                }
                let w = match who[dt].get(id) {
                    Some(P::EDGE) => 0,
                    Some(P::DT) => 1,
                    Some(P::LB) => 2,
                    Some(P::CB) => 3,
                    Some(P::S) => 4,
                    _ => continue,
                };
                // The first kind of blocker on him: a lineman before a back
                // before anyone else (a block is logged when it ends, so the
                // log's order isn't the snap's).
                let touched = p.contact.iter().find(|x| x.0 == *id);
                // The line chart's read of the snap: a blocker was given him.
                let picked = p.line.as_ref().is_some_and(|c| {
                    c.rush.iter().any(|x| x.id == *id && x.flags & afm_engine::game::chart::Rusher::PICKED != 0)
                });
                let mut by = if touched.is_some() {
                    3
                } else if picked {
                    4
                } else {
                    5
                };
                for b in p.blocks.iter().filter(|b| b.1 == *id && b.2) {
                    by = by.min(match who[ot].get(&b.0) {
                        Some(P::OT | P::IOL) => 0,
                        Some(P::RB) => 1,
                        _ => 2,
                    });
                }
                if w == 0 {
                    // An edge nobody touched, by the offense's call.
                    let kind = if p.call.contains("screen") {
                        0
                    } else if p.call.contains(" with ") {
                        1
                    } else if p.call.contains("boot") || p.call.contains("naked") {
                        2
                    } else if p.play_action {
                        3
                    } else {
                        4
                    };
                    edge_calls[kind][0] += 1.0;
                    edge_calls[kind][1] += (by >= 4) as u8 as f64;
                    if by >= 4 && std::env::var("AFM_BLITZ").is_ok_and(|v| v == "2") {
                        *edge_names.entry(format!("{} | {}", p.call, p.defense_call)).or_insert(0u32) += 1;
                    }
                }
                let c = &mut cells[w][by];
                c.n += 1.0;
                let sacked = p.sackers.iter().take(2).any(|s| s == id);
                if w >= 2 {
                    call_by[call][by][0] += 1.0;
                    call_by[call][by][1] += if sacked { share } else { 0.0 };
                    if std::env::var("AFM_BLITZ").is_ok_and(|v| v == "2") {
                        let key =
                            format!("{} | {}{}", RUSH[call], p.call, if p.play_action { " (play action)" } else { "" });
                        let e = free_names.entry(key).or_insert([0u32; 3]);
                        e[0] += 1;
                        e[1] += (by >= 5) as u32;
                        e[2] += (by >= 5 && sacked) as u32;
                    }
                }
                c.press += p.pressures.contains(id) as u8 as f64;
                c.hits += p.hits.contains(id) as u8 as f64;
                // As Pro Football Reference counts a pressure: a hurry, a
                // knockdown or a sack.
                let any = p.pressures.contains(id) || p.hits.contains(id) || sacked;
                c.any += any as u8 as f64;
                // A linebacker by the spot he plays (the Sam, the Mike, the Will).
                if w == 2
                    && let Some(j) = p.roles[1].get(k).and_then(|&x| LB_SPOTS.iter().position(|d| *d as u8 == x))
                {
                    lb_spot[j][0] += 1.0;
                    lb_spot[j][1] += any as u8 as f64;
                    lb_spot[j][2] += if sacked { share } else { 0.0 };
                }
                if sacked {
                    c.sacks += share;
                }
                if let Some(x) = touched {
                    c.contact += x.1 as f64;
                    c.contacts += 1.0;
                }
                c.held += p.time_to_throw;
                c.early += (p.time_to_throw < 2.0) as u8 as f64;
                // Two blockers on him when a pass block of his ended.
                c.doubled +=
                    p.line.as_ref().is_some_and(|l| l.reps.iter().any(|x| x.defender == *id && x.pass() && x.double()))
                        as u8 as f64;
            }
        }
    }
    let et: Value = serde_json::from_str(include_str!("../../../../data/real-world/engine_targets.json")).unwrap();
    let bz: Value = serde_json::from_str(include_str!("../../../../data/real-world/blitz.json")).unwrap();
    let f = |x: &Value| x.as_f64().unwrap_or(0.0);
    println!("\n=== The blitz (AFM_BLITZ) {tg:.0} team games ===");
    let drops: f64 = by_n.iter().map(|d| d.n).sum();
    println!(
        "dropbacks by rushers, engine (real NFL 2021-25): share | pressured | sacked | EPA | time to throw | complete | yards an attempt"
    );
    for (k, d) in by_n.iter().enumerate() {
        let name = ["3 or fewer", "4", "5", "6", "7 or more"][k];
        let rv = &et["dropbacks"]["pressure_rate_by_rushers"][["3", "4", "5", "6", "7"][k]];
        let n = d.n.max(1.0);
        println!(
            "  {name:<10} {:.3} ({:.3}) | {:.3} ({:.3}) | {:.3} ({:.3}) | {:+.3} ({:+.3}) | {:.2} ({:.2}) | {:.3} | {:.2}",
            d.n / drops.max(1.0),
            f(&rv["share"]),
            d.press / n,
            f(&rv["pressure"]),
            d.sacks / n,
            f(&rv["sack_rate"]),
            d.epa / n,
            f(&rv["epa"]),
            d.ttt / d.thrown.max(1.0),
            f(&rv["time_to_throw"]),
            d.comp / d.thrown.max(1.0),
            d.yards / d.thrown.max(1.0),
        );
    }
    let rb = &et["ftn_flags"]["blitz_any"];
    println!(
        "a blitz called on {:.3} of dropbacks (real {:.3}): sacked | complete | yards an attempt | picked | scrambles | EPA | pressured | time to throw",
        by_flag[1].n / drops.max(1.0),
        f(&rb["rate_of_dropbacks"]),
    );
    for (k, name) in [(1, "with"), (0, "without")] {
        let d = by_flag[k];
        let rv = &rb[name];
        let n = d.n.max(1.0);
        println!(
            "  {name:<8} {:.3} ({:.3}) | {:.3} ({:.3}) | {:.2} ({:.2}) | {:.3} ({:.3}) | {:.3} ({:.3}) | {:+.3} ({:+.3}) | {:.3} | {:.2}",
            d.sacks / n,
            f(&rv["sack_rate"]),
            d.comp / d.thrown.max(1.0),
            f(&rv["comp"]),
            d.yards / d.thrown.max(1.0),
            f(&rv["ypa"]),
            d.ints / d.thrown.max(1.0),
            f(&rv["int_rate"]),
            d.scr / n,
            f(&rv["scramble_rate"]),
            d.epa / n,
            f(&rv["epa"]),
            d.press / n,
            d.ttt / d.thrown.max(1.0),
        );
    }
    println!(
        "dropbacks by the defense's rush call: a team game (share) | rushers | pressured | sacked | time to throw | complete | yards an attempt"
    );
    for (k, name) in RUSH.iter().enumerate() {
        let d = by_call[k];
        let n = d.n.max(1.0);
        println!(
            "  {name:<20} {:.2} ({:.3}) | {:.2} | {:.3} | {:.3} | {:.2} | {:.3} | {:.2}",
            d.n / tg,
            d.n / drops.max(1.0),
            by_call_n[k] / n,
            d.press / n,
            d.sacks / n,
            d.ttt / d.thrown.max(1.0),
            d.comp / d.thrown.max(1.0),
            d.yards / d.thrown.max(1.0),
        );
    }
    println!(
        "blitzers on each call by who picked them up: share of the call's blitzers (his sacks a 100) | a back pass blocked on, of dropbacks with a back"
    );
    for (k, name) in RUSH.iter().enumerate() {
        let all: f64 = call_by[k].iter().map(|x| x[0]).sum();
        if all < 1.0 {
            continue;
        }
        let cells: Vec<String> = call_by[k]
            .iter()
            .enumerate()
            .filter(|(_, x)| x[0] > 0.0)
            .map(|(b, x)| format!("{} {:.3} ({:.1})", BY[b], x[0] / all, 100.0 * x[1] / x[0]))
            .collect();
        println!("  {name:<20} {} | {:.3}", cells.join("; "), back_blocked[k][1] / back_blocked[k][2].max(1.0));
    }
    if !free_names.is_empty() {
        let mut v: Vec<(String, [u32; 3])> = free_names.into_iter().collect();
        v.sort_by(|a, b| b.1[1].cmp(&a.1[1]).then(a.0.cmp(&b.0)));
        println!(
            "  blitzers nobody had, by the rush call and the offense's call: blitzers | free | his sacks when free"
        );
        for (k, n) in v.iter().take(45) {
            println!(
                "    {k:<70} {:>5} | {:.3} | {:.3}",
                n[0],
                n[1] as f64 / n[0] as f64,
                n[2] as f64 / n[1].max(1) as f64
            );
        }
    }
    println!(
        "  a back pass blocked on {:.3} of all dropbacks with a back on the field",
        back_blocked.iter().map(|x| x[1]).sum::<f64>() / back_blocked.iter().map(|x| x[2]).sum::<f64>().max(1.0)
    );
    println!(
        "who came and who picked him up: rushes a team game (share) | pressures a rush as the book keeps them | as PFR does (a hurry, a hit or a sack) | hits a rush | sacks a 100 rushes | sacks a team game | first contact, s | the passer had the ball, s (under 2.0 s) | two blockers on him"
    );
    for (w, name) in WHO.iter().enumerate() {
        let all = cells[w].iter().fold(Cell::default(), |mut x, c| {
            x.n += c.n;
            x.press += c.press;
            x.any += c.any;
            x.sacks += c.sacks;
            x.hits += c.hits;
            x.contact += c.contact;
            x.contacts += c.contacts;
            x.held += c.held;
            x.early += c.early;
            x.doubled += c.doubled;
            x
        });
        let line = |label: &str, c: &Cell| {
            let n = c.n.max(1.0);
            println!(
                "  {label:<30} {:6.2} ({:.3}) | {:.3} | {:.3} | {:.3} | {:5.2} | {:.3} | {:.2} | {:.2} ({:.3}) | {:.3}",
                c.n / tg,
                c.n / all.n.max(1.0),
                c.press / n,
                c.any / n,
                c.hits / n,
                100.0 * c.sacks / n,
                c.sacks / tg,
                c.contact / c.contacts.max(1.0),
                c.held / n,
                c.early / n,
                c.doubled / n,
            );
        };
        line(name, &all);
        for (k, by) in BY.iter().enumerate() {
            if cells[w][k].n > 0.0 {
                line(&format!("  {by}"), &cells[w][k]);
            }
        }
        if w == 2 {
            let spot = |j: usize| {
                let x = lb_spot[j];
                format!(
                    "{} {:.2} rushes a team game, {:.3} pressures a rush, {:.2} sacks a 100",
                    ["Sam", "Mike", "Will"][j],
                    x[0] / tg,
                    x[1] / x[0].max(1.0),
                    100.0 * x[2] / x[0].max(1.0)
                )
            };
            println!("    by his spot (pressures as PFR counts them): {} | {} | {}", spot(0), spot(1), spot(2));
        }
        let rv = &bz["groups"][*name];
        if rv["blitzes_a_team_game"].is_number() {
            println!(
                "    real NFL 2018-24 (PFR): {:.2} blitzes a team game, {:.3} pressures a blitz, {:.2} sacks a 100 blitzes, {:.3} sacks a team game",
                f(&rv["blitzes_a_team_game"]),
                f(&rv["pressures_a_blitz"]),
                100.0 * f(&rv["sacks_a_blitz"]),
                f(&rv["sacks_a_team_game"]),
            );
        }
    }
    let sacks: f64 = sack_t[..6].iter().sum();
    println!(
        "sacks by when he went down: under 2.0 s {:.3}, to 2.5 {:.3}, to 3.0 {:.3}, to 3.5 {:.3}, to 4.5 {:.3}, later {:.3} | the average {:.2} s",
        sack_t[0] / sacks.max(1.0),
        sack_t[1] / sacks.max(1.0),
        sack_t[2] / sacks.max(1.0),
        sack_t[3] / sacks.max(1.0),
        sack_t[4] / sacks.max(1.0),
        sack_t[5] / sacks.max(1.0),
        sack_t[6] / sacks.max(1.0),
    );
    let g = &bz["groups"];
    println!(
        "    real NFL 2018-24 sacks a team game: ends {:.3}, tackles {:.3}, edges listed as linebackers {:.3}, off-ball linebackers {:.3}, backs {:.3}; all {:.3}",
        f(&g["ends"]["sacks_a_team_game"]),
        f(&g["tackles"]["sacks_a_team_game"]),
        f(&g["edges_listed_linebacker"]["sacks_a_team_game"]),
        f(&g["linebackers"]["sacks_a_team_game"]),
        f(&g["backs"]["sacks_a_team_game"]),
        f(&bz["sacks_a_team_game_all_rows"]),
    );
    // By PFF's position, where a man lines up, as the engine's groups go
    // (the inside rushers and blitzers lane): a 3-4 end is interior.
    let pp = &bz["by_pff_position"];
    let row = |k: &str| {
        format!(
            "{} {:.3} sacks, {:.2} blitzes, {:.3} pressures and {:.3} knockdowns",
            k,
            f(&pp[k]["sacks_a_team_game"]),
            f(&pp[k]["blitzes_a_team_game"]),
            f(&pp[k]["pressures_a_team_game"]),
            f(&pp[k]["knockdowns_a_team_game"])
        )
    };
    println!(
        "    real NFL 2018-24 a team game by PFF's position: {}",
        ["edges", "interior", "linebackers", "corners", "safeties"].map(row).join("; ")
    );
    println!(
        "an edge nobody touched, by the offense's call (share of edge rushes on it): screens {:.3} of {:.2} a team game, RPOs {:.3} of {:.2}, boots {:.3} of {:.2}, other play action {:.3} of {:.2}, straight drops {:.3} of {:.2}",
        edge_calls[0][1] / edge_calls[0][0].max(1.0),
        edge_calls[0][0] / tg,
        edge_calls[1][1] / edge_calls[1][0].max(1.0),
        edge_calls[1][0] / tg,
        edge_calls[2][1] / edge_calls[2][0].max(1.0),
        edge_calls[2][0] / tg,
        edge_calls[3][1] / edge_calls[3][0].max(1.0),
        edge_calls[3][0] / tg,
        edge_calls[4][1] / edge_calls[4][0].max(1.0),
        edge_calls[4][0] / tg,
    );
    if !edge_names.is_empty() {
        let mut v: Vec<(&String, &u32)> = edge_names.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (name, n) in v.iter().take(40) {
            println!("    {n:6} {name}");
        }
    }
    println!(
        "scrambles {:.2} a team game: stopped behind the line {:.3} (the books keep those as sacks; by the first man in on it: line {:.3}, linebackers {:.3}, backs {:.3}), within half a yard past it {:.3}",
        scr[0] / tg,
        scr[1] / tg,
        scr_by[0] / tg,
        scr_by[1] / tg,
        scr_by[2] / tg,
        scr[2] / tg,
    );
    let all_runs = (runs[0].n + runs[1].n).max(1.0);
    for (k, name) in [(1, "with a blitz called"), (0, "without")] {
        let x = runs[k];
        let n = x.n.max(1.0);
        println!(
            "runs {name}: {:.3} of runs | {:.2} yards a carry | lost half a yard or more {:.3} | no gain or less {:.3} | 10 or more {:.3}",
            x.n / all_runs,
            x.yards / n,
            x.lost / n,
            x.stuffed / n,
            x.ten / n,
        );
    }
}

/// Muffed punts against the real NFL's (nflverse play text, regular
/// seasons 2021-25: 233 muffs in 7,382 fielded punts, 2,710 team games):
/// how often, who came up with it, how far from the muff and what came of
/// it. A fielded punt is fair caught, returned or muffed. Where the
/// kicking team has it is its next snap's spot; the return side's
/// recovery is where its play ended less the yards it ran.
fn muff_counts(results: &[afm_engine::game::GameResult]) {
    use afm_engine::game::stats::PlayType as PT;
    let tg = results.len() as f64 * 2.0;
    // [fielded, muffs, kicking team, returner, his teammates, out of
    // bounds, touchback, kicking team touchdowns, the return side ran on,
    // its yards when it did].
    let mut n = [0.0f64; 10];
    let (mut k_far, mut r_far): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for r in results {
        let plays = &r.stats.plays;
        for (i, p) in plays.iter().enumerate() {
            if p.kind != PT::Punt || p.blocked || p.nullified {
                continue;
            }
            if !(p.fair_catch || p.tend.muffed || p.returner.is_some() && !p.touchback) {
                continue;
            }
            n[0] += 1.0;
            if !p.tend.muffed {
                continue;
            }
            n[1] += 1.0;
            // The returner's frame: his goal line at 0.
            let at = p.yardline_100 - p.kick_distance;
            let start = p.tend.start.unwrap_or(at);
            let next = plays[i + 1..].iter().find(|q| !q.nullified);
            let kicking = match p.recovered {
                Some(id) => p.side_of(id) == Some(p.offense),
                None => next.is_some_and(|q| q.offense == p.offense),
            };
            let out = p.fumble.is_some_and(|f| f.out);
            if p.touchback {
                n[6] += 1.0;
            } else if out {
                n[5] += 1.0;
            } else if kicking {
                n[2] += 1.0;
                n[7] += (p.touchdown && p.turnover) as u8 as f64;
                k_far.push((100.0 - start).min(100.0) - at);
            } else {
                if p.recovered.is_some() && p.recovered == p.returner {
                    n[3] += 1.0;
                } else {
                    n[4] += 1.0;
                }
                let ran = p.return_yards != 0.0;
                if ran {
                    n[8] += 1.0;
                    n[9] += p.return_yards;
                }
                r_far.push(start - p.return_yards - at);
            }
        }
    }
    let m = n[1].max(1.0);
    let q = |v: &mut Vec<f64>, f: f64| {
        if v.is_empty() {
            return 0.0;
        }
        v.sort_by(f64::same_cmp);
        v[((v.len() - 1) as f64 * f).round() as usize]
    };
    let near = |v: &[f64]| v.iter().filter(|x| x.abs() <= 3.0).count() as f64 / (v.len() as f64).max(1.0);
    println!(
        "muffed punts {:.4} a team game (real 0.086), {:.4} of fielded punts (real 0.0316); lost {:.4} a team game (real 0.031)",
        n[1] / tg,
        n[1] / n[0].max(1.0),
        n[2] / tg
    );
    println!(
        "  who has it: the kicking team {:.3} (real 0.361), the returner {:.3} (0.433), his teammates {:.3} (0.094), out of bounds {:.3} (0.103), a touchback {:.3} (0.009); kicking team TDs {:.4} a team game (real 0.0004)",
        n[2] / m,
        n[3] / m,
        n[4] / m,
        n[5] / m,
        n[6] / m,
        n[7] / tg
    );
    let rr = (n[3] + n[4]).max(1.0);
    println!(
        "  the return side ran on {:.3} of its recoveries (real 0.301), {:.1} yards when it did (real 7.2)",
        n[8] / rr,
        n[9] / n[8].max(1.0)
    );
    let (kn, rn) = (near(&k_far), near(&r_far));
    println!(
        "  yards from the muff to the kicking team's recovery: p10 {:+.1} p25 {:+.1} median {:+.1} p75 {:+.1} p90 {:+.1}, within 3 {:.3} (real -6.4 -3 0 +2 +4, 0.619); the return side's p10 {:+.1} p25 {:+.1} median {:+.1} p75 {:+.1} p90 {:+.1}, within 3 {:.3} (real -5 -2 0 +1 +2.8, 0.780)",
        q(&mut k_far, 0.1),
        q(&mut k_far, 0.25),
        q(&mut k_far, 0.5),
        q(&mut k_far, 0.75),
        q(&mut k_far, 0.9),
        kn,
        q(&mut r_far, 0.1),
        q(&mut r_far, 0.25),
        q(&mut r_far, 0.5),
        q(&mut r_far, 0.75),
        q(&mut r_far, 0.9),
        rn
    );
}

/// AFM_GAPS=1: the engine gaps audit's counts (`docs/design/engine-gaps.md`),
/// so every EG lane measures its items the same way before and after:
/// points by quarter and late in each half, margins and overtime, injuries
/// by position, field goals by distance with blocks, punts and kickoffs with
/// their returns, tries, safeties, fumbles by kind, the RPO share,
/// quarterback runs, pass interference yards, penalties by kind and the call
/// on a half's last snap. Per team game unless named.
fn gaps_counts(
    results: &[afm_engine::game::GameResult],
    pos_of: &std::collections::HashMap<u32, afm_engine::positions::Position>,
    level: Level,
) {
    use afm_engine::game::sim::FoulKind;
    use afm_engine::game::stats::PlayType as PT;
    use afm_engine::positions::Position;
    use std::collections::BTreeMap;
    let tg = results.len() as f64 * 2.0;
    let is_qb = |id: Option<u32>| id.and_then(|c| pos_of.get(&c)) == Some(&Position::QB);
    let mut q = [0.0f64; 5];
    // Injuries by position: [all, a week or more, plays on hurt].
    let mut inj: BTreeMap<String, [f64; 3]> = BTreeMap::new();
    // Field goals by distance: [tries, made, blocked].
    let mut fg: BTreeMap<&str, [f64; 3]> = BTreeMap::new();
    // Punts: [punts, blocked, returned, return yards, fair catches].
    let mut punt = [0.0f64; 5];
    // Kickoffs: [kickoffs, returned, return yards].
    let mut ko = [0.0f64; 3];
    // Tries: [extra points, good, blocked, two-point tries, good].
    let mut tries = [0.0f64; 5];
    // Scrimmage: [plays, RPOs, runs, QB designed runs, scrambles, kneels].
    let mut scrim = [0.0f64; 6];
    // Safeties, fumbles, fumbles lost.
    let mut fum = [0.0f64; 3];
    // Penalties by kind: [flagged, accepted].
    let mut pens: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    // Offensive holding on a dropback and on a designed run: the plays, the
    // flags and the accepted ones.
    let mut holds = [[0.0_f64; 3]; 2];
    // Fumbles by kind: [fumbles, lost].
    let mut fcat: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    // Fumbles by nflverse's kinds and precedence (engine gaps items 4-7; the
    // spec's `real_fumbles` reading): [fumbles, lost, out of bounds, the
    // defense's recoveries, advanced, 10+ yards, returned for a score, the
    // fumbler's own recoveries, a teammate's].
    let mut fnv: BTreeMap<&str, [f64; 9]> = BTreeMap::new();
    // Who came up with it by group (engine gaps item 22 of 2026-12-08):
    // himself, his line, his other teammates, the defensive line,
    // linebackers, the secondary, out of bounds.
    let mut fwho: BTreeMap<&str, [f64; 7]> = BTreeMap::new();
    // What each kind is a share of: [sacks, designed runs, catches, snaps
    // under center, in the gun, fumbled snaps under center, in the gun].
    let mut per = [0.0f64; 7];
    // Plays and fumbles by the man's position: "sack by EDGE" and the like.
    let mut bypos: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    // Accepted pass interference: [yards, flags].
    let mut dpi = [0.0f64; 2];
    // The half's last snap: each call's count, then [snaps, touchdowns].
    let mut last: BTreeMap<String, f64> = BTreeMap::new();
    let mut last_n = [0.0f64; 2];
    // Laterals (item 16): passes thrown with 5 s or less left in the
    // fourth quarter from 40+ yards out, tied or down 1-8, and those with
    // a lateral.
    let mut lat = [0.0f64; 2];
    // Hail Marys (item 15) by yards out (under 40, 40s, 50s, 60s, 70+):
    // [snaps, touchdowns, interceptions], for the win chance's credit.
    let mut hail = [[0.0f64; 3]; 5];
    // Points in the last 2:00 of the second and fourth quarters.
    let mut late = [0.0f64; 2];
    // Timeouts in the last 4:00 of the second and fourth quarters (engine
    // gaps item 17): [Q2 defense, Q2 offense, Q4 defense, Q4 offense], and
    // the games with a defensive one in the second quarter's.
    let mut tos = [0.0f64; 4];
    let mut to_games = 0.0f64;
    // Out of bounds (item 18): [designed runs, out, catches, out] by the
    // side ahead in the last 5:00, then in the first three quarters.
    let mut oob = [[0.0f64; 4]; 2];
    // AI fakes (item 21): [fake punts, converted, fake field goals,
    // converted]; snaps at 0:00 (item 22, untimed downs).
    let mut fakes = [0.0f64; 4];
    let mut untimed = 0.0f64;
    let mut ot_games = 0.0f64;
    let mut margins: Vec<i32> = Vec::new();
    // The kicking game (lane EG3): kickoff returns of 40+, punt returns of
    // 20+, kickoff and punt return touchdowns; blocked kicks of every kind;
    // blocked punts kept by the punting team (with a first down), returned
    // for a touchdown and safeties; blocked field goals advanced and
    // returned for a touchdown; field goals of 50+ tried and made.
    let mut kk = [0.0f64; 14];
    // 55+ tries in a half's last 30 seconds and the rest; fourth downs from
    // their 36-44 outside a half's last two minutes: field goal, punt, go.
    let mut long = [0.0f64; 2];
    let mut f4 = [[0.0f64; 3]; 3];
    let mut rets: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    // Accepted fouls on kickoffs and punts by team and kind (bug 403).
    let mut kfoul: BTreeMap<String, f64> = BTreeMap::new();
    for r in results {
        if r.stats.overtime {
            ot_games += 1.0;
        }
        margins.push((r.stats.score[0] - r.stats.score[1]).abs());
        let mut q2_def_to = false;
        for w in r.stats.plays.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            let (Some(ta), Some(tb)) = (a.timeouts, b.timeouts) else { continue };
            if a.quarter != b.quarter || !(b.quarter == 2 || b.quarter == 4) || b.clock > 240.0 {
                continue;
            }
            for k in 0..2 {
                if tb[k] < ta[k] {
                    let used = (ta[k] - tb[k]) as f64;
                    let def = k != b.offense;
                    let i = if b.quarter == 2 { 0 } else { 2 } + if def { 0 } else { 1 };
                    tos[i] += used;
                    q2_def_to |= def && b.quarter == 2;
                }
            }
        }
        if q2_def_to {
            to_games += 1.0;
        }
        for (qi, qs) in r.stats.quarters.iter().enumerate() {
            q[qi.min(4)] += (qs[0] + qs[1]) as f64;
        }
        for (_, i) in &r.injuries {
            let pos = pos_of.get(&i.id).map_or_else(|| "?".to_string(), |p| format!("{p:?}"));
            let e = inj.entry(pos).or_default();
            e[0] += 1.0;
            if i.weeks >= 1.0 {
                e[1] += 1.0;
            }
            if i.plays_on {
                e[2] += 1.0;
            }
        }
        let ps = &r.stats.plays;
        for (k, p) in ps.iter().enumerate() {
            if matches!(p.kind, PT::Kickoff | PT::Punt) {
                let ko = p.kind == PT::Kickoff;
                let returned = p.returner.is_some() && !p.touchback && !p.fair_catch && !p.blocked;
                if returned {
                    rets[usize::from(!ko)].push(p.return_yards);
                }
                if returned && p.return_yards >= if ko { 40.0 } else { 20.0 } {
                    kk[if ko { 0 } else { 1 }] += 1.0;
                }
                if returned && p.touchdown && !p.turnover {
                    kk[if ko { 2 } else { 3 }] += 1.0;
                }
                let kicking = p.kicker.and_then(|id| p.side_of(id)).unwrap_or(p.offense);
                for f in p.penalties.iter().filter(|f| f.4) {
                    let by = if f.1 == kicking { "kicking" } else { "receiving" };
                    *kfoul
                        .entry(format!("{} {by} {}", if ko { "kickoff" } else { "punt" }, f.0.name()))
                        .or_default() += 1.0;
                }
            }
            if p.kind == PT::NoPlay && p.call == afm_engine::game::stats::KICK_PUNT_FLAG {
                // A punt a flag wiped out (item 21).
                let kicking = p.offense;
                for f in p.penalties.iter().filter(|f| f.4) {
                    let by = if f.1 == kicking { "kicking" } else { "receiving" };
                    *kfoul.entry(format!("punt {by} {}", f.0.name())).or_default() += 1.0;
                }
            }
            if p.blocked && matches!(p.kind, PT::FieldGoal | PT::Punt | PT::ExtraPoint) {
                kk[4] += 1.0;
                let next = ps[k + 1..].iter().find(|n| {
                    matches!(
                        n.kind,
                        PT::Run | PT::Pass | PT::Sack | PT::Scramble | PT::Kneel | PT::Spike | PT::Punt | PT::FieldGoal
                    )
                });
                if p.kind == PT::Punt {
                    kk[5] += 1.0;
                    if !p.touchdown
                        && !p.safety
                        && next.is_some_and(|n| n.offense == p.offense && n.quarter == p.quarter)
                    {
                        kk[6] += 1.0;
                        if next.is_some_and(|n| n.down == 1) {
                            kk[7] += 1.0;
                        }
                    }
                    if p.touchdown {
                        kk[8] += 1.0;
                    }
                    if p.safety {
                        kk[9] += 1.0;
                    }
                } else if p.kind == PT::FieldGoal {
                    kk[10] += 1.0;
                    if p.return_yards > 0.0 {
                        kk[11] += 1.0;
                    }
                    if p.touchdown {
                        kk[12] += 1.0;
                    }
                }
            }
            let half_left = if p.quarter == 2 || p.quarter == 4 { p.clock } else { 999.0 };
            if p.kind == PT::FieldGoal && p.kick_distance >= 55.0 {
                long[usize::from(half_left > 30.0)] += 1.0;
            }
            if p.down == 4 && half_left > 120.0 && (36.0..45.0).contains(&p.yardline_100) && p.quarter <= 4 {
                let b = ((p.yardline_100 - 36.0) / 3.0) as usize;
                let k = match p.kind {
                    PT::FieldGoal => Some(0),
                    PT::Punt => Some(1),
                    PT::Run | PT::Pass | PT::Sack | PT::Scramble => Some(2),
                    _ => None,
                };
                if let Some(k) = k {
                    f4[b.min(2)][k] += 1.0;
                }
            }
            if p.kind == PT::FieldGoal && p.kick_distance >= 50.0 && p.kick_good {
                kk[13] += 1.0;
            }
            let snap = match p.kind {
                PT::Pass | PT::Sack | PT::Scramble => Some(0),
                PT::Run => Some(1),
                _ => None,
            };
            if let Some(k) = snap {
                let held = p.penalties.iter().filter(|f| f.0 == FoulKind::OffensiveHolding);
                holds[k][0] += 1.0;
                holds[k][1] += held.clone().count() as f64;
                holds[k][2] += held.filter(|f| f.4).count() as f64;
            }
            for f in &p.penalties {
                let e = pens.entry(f.0.name().to_string()).or_default();
                e[0] += 1.0;
                if f.4 {
                    e[1] += 1.0;
                    if f.0 == FoulKind::PassInterference {
                        dpi[0] += f.3;
                        dpi[1] += 1.0;
                    }
                }
            }
            if p.safety {
                fum[0] += 1.0;
            }
            if p.fumbled.is_some() {
                fum[1] += 1.0;
                if p.fumble_lost {
                    fum[2] += 1.0;
                }
                // How it came out (the engine's own kinds), and who had it.
                use afm_engine::game::sim::FumbleHow;
                let note = p.fumble.unwrap_or_default();
                let fpos = p.fumbled.and_then(|f| pos_of.get(&f)).map_or("?".to_string(), |x| format!("{x:?}"));
                let cat =
                    format!("{:?}{}", note.how, if matches!(p.kind, PT::Kickoff | PT::Punt) { " (kick)" } else { "" });
                let e = fcat.entry(format!("{cat:<16} by {fpos}")).or_default();
                e[0] += 1.0;
                if p.fumble_lost {
                    e[1] += 1.0;
                }
                // nflverse's order: a kick, then an aborted snap, a sack and
                // a scramble over it, then a designed run, a catch and a
                // pass without one. A snap he picked up and threw from is a
                // pass's.
                let nv = match p.kind {
                    PT::Kickoff | PT::Punt => "kick or punt play",
                    _ if note.how == FumbleHow::Snap && p.kind != PT::Pass => "aborted snap",
                    PT::Sack => "sack",
                    PT::Scramble => "scramble",
                    PT::Run => "designed run",
                    PT::Pass if p.complete => "after a catch",
                    PT::Pass => "pass, no catch",
                    _ => "other",
                };
                let e = fnv.entry(nv).or_default();
                e[0] += 1.0;
                if p.fumble_lost {
                    e[1] += 1.0;
                }
                if note.out {
                    e[2] += 1.0;
                }
                // The defense of the play came up with it (on an
                // interception the offense's man is the one who recovers).
                let d = 1 - p.offense;
                if p.recovered.is_some_and(|id| p.side_of(id) == Some(d)) {
                    e[3] += 1.0;
                    if note.ran >= 0.5 {
                        e[4] += 1.0;
                    }
                    if note.ran >= 10.0 {
                        e[5] += 1.0;
                    }
                    if p.defense_td && !p.interception {
                        e[6] += 1.0;
                    }
                } else if p.recovered.is_some() && p.recovered == p.fumbled {
                    e[7] += 1.0;
                } else if p.recovered.is_some() {
                    e[8] += 1.0;
                }
                let g = if note.out {
                    Some(6)
                } else if p.recovered.is_some() && p.recovered == p.fumbled {
                    Some(0)
                } else {
                    p.recovered.and_then(|id| pos_of.get(&id)).map(|pos| match pos {
                        Position::OT | Position::IOL => 1,
                        Position::EDGE | Position::DT => 3,
                        Position::LB => 4,
                        Position::CB | Position::S => 5,
                        _ => 2,
                    })
                };
                if let Some(g) = g {
                    fwho.entry(nv).or_default()[g] += 1.0;
                }
            }
            if matches!(p.kind, PT::Run | PT::Pass | PT::Sack | PT::Scramble) {
                let uc = p.call.contains("under center");
                per[3 + (!uc) as usize] += 1.0;
                if p.fumble.is_some_and(|f| f.how == afm_engine::game::sim::FumbleHow::Snap) {
                    per[5 + (!uc) as usize] += 1.0;
                }
                match p.kind {
                    PT::Sack => per[0] += 1.0,
                    PT::Run => per[1] += 1.0,
                    PT::Pass if p.complete => per[2] += 1.0,
                    _ => {}
                }
                // Each kind's rate by the man's position (engine gaps items 6
                // and 7): the sacker, the designed run's carrier, the catcher.
                let snap = p.fumble.is_some_and(|f| f.how == afm_engine::game::sim::FumbleHow::Snap);
                let key = match p.kind {
                    PT::Sack => p.sackers.first().map(|s| ("sack by", *s)),
                    PT::Run if !snap => p.carrier.map(|c| ("designed run by", c)),
                    PT::Pass if p.complete => p.target.map(|c| ("catch by", c)),
                    _ => None,
                };
                if let Some((k, id)) = key {
                    let pos = pos_of.get(&id).map_or("?".to_string(), |x| format!("{x:?}"));
                    let e = bypos.entry(format!("{k} {pos}")).or_default();
                    e[0] += 1.0;
                    if p.fumbled.is_some() && !snap {
                        e[1] += 1.0;
                    }
                }
            }
            match p.kind {
                PT::Run | PT::Pass | PT::Sack | PT::Scramble => {
                    scrim[0] += 1.0;
                    if p.call.contains("RPO") {
                        scrim[1] += 1.0;
                    }
                    if p.kind == PT::Scramble {
                        scrim[4] += 1.0;
                    }
                    if p.kind == PT::Run {
                        scrim[2] += 1.0;
                        if is_qb(p.carrier) && !p.call.contains("kneel") {
                            scrim[3] += 1.0;
                        }
                    }
                }
                PT::Kneel => scrim[5] += 1.0,
                PT::Punt => {
                    punt[0] += 1.0;
                    if p.blocked {
                        punt[1] += 1.0;
                    }
                    if p.fair_catch {
                        punt[4] += 1.0;
                    } else if p.returner.is_some() && !p.touchback && !p.blocked {
                        punt[2] += 1.0;
                        punt[3] += p.return_yards;
                    }
                }
                PT::Kickoff => {
                    ko[0] += 1.0;
                    if p.returner.is_some() && !p.touchback && !p.fair_catch {
                        ko[1] += 1.0;
                        ko[2] += p.return_yards;
                    }
                }
                PT::FieldGoal => {
                    let d = p.kick_distance;
                    let b = match d {
                        d if d < 30.0 => "a <30",
                        d if d < 40.0 => "b 30-39",
                        d if d < 50.0 => "c 40-49",
                        d if d < 55.0 => "d 50-54",
                        _ => "e 55+",
                    };
                    let e = fg.entry(b).or_default();
                    e[0] += 1.0;
                    if p.kick_good {
                        e[1] += 1.0;
                    }
                    if p.blocked {
                        e[2] += 1.0;
                    }
                }
                PT::ExtraPoint => {
                    tries[0] += 1.0;
                    if p.kick_good {
                        tries[1] += 1.0;
                    }
                    if p.blocked {
                        tries[2] += 1.0;
                    }
                }
                PT::TwoPoint => {
                    tries[3] += 1.0;
                    if p.touchdown || p.kick_good {
                        tries[4] += 1.0;
                    }
                }
                _ => {}
            }
            // Out of bounds by the side ahead late, against the first three
            // quarters: designed runs (no kneels or sneaks) and catches.
            if !p.nullified && matches!(p.kind, PT::Run | PT::Pass) && !p.scramble {
                let ahead_late = p.quarter == 4 && p.clock <= 300.0 && p.score[p.offense] > p.score[1 - p.offense];
                let w = if ahead_late {
                    Some(0)
                } else if p.quarter <= 3 {
                    Some(1)
                } else {
                    None
                };
                if let Some(w) = w {
                    let run = p.kind == PT::Run && !p.call.contains("kneel") && !p.call.contains("sneak");
                    let catch = p.kind == PT::Pass && p.complete;
                    let k = if run {
                        Some(0)
                    } else if catch {
                        Some(2)
                    } else {
                        None
                    };
                    if let Some(k) = k {
                        oob[w][k] += 1.0;
                        if p.out_of_bounds {
                            oob[w][k + 1] += 1.0;
                        }
                    }
                }
            }
            if p.call_why.starts_with("a fake punt") && matches!(p.kind, PT::Run | PT::Pass) {
                fakes[0] += 1.0;
                fakes[1] += (p.first_down || p.touchdown) as u8 as f64;
            }
            if p.call_why.starts_with("a Hail Mary") {
                let b = ((p.yardline_100 - 30.0) / 10.0).clamp(0.0, 4.0) as usize;
                hail[b][0] += 1.0;
                hail[b][1] += p.touchdown as u8 as f64;
                hail[b][2] += p.interception as u8 as f64;
            }
            if p.call_why.starts_with("a fake field goal") && matches!(p.kind, PT::Run | PT::Pass) {
                fakes[2] += 1.0;
                fakes[3] += (p.first_down || p.touchdown) as u8 as f64;
            }
            if p.clock <= 0.0 && p.quarter <= 4 && !matches!(p.kind, PT::ExtraPoint | PT::TwoPoint | PT::NoPlay) {
                untimed += 1.0;
            }
            // The half's last snap from scrimmage or a kick, 5 s or less:
            // every second-quarter one, and the fourth quarter's when tied or
            // down 1-8.
            let ends_half = (p.quarter == 2 || p.quarter == 4) && p.clock <= 5.0;
            if ends_half && !matches!(p.kind, PT::NoPlay | PT::ExtraPoint | PT::TwoPoint | PT::Kickoff) {
                let lead = p.score[p.offense] - p.score[1 - p.offense];
                if p.quarter == 2 || (-8..=0).contains(&lead) {
                    let deep = if p.kind == PT::Pass && p.air_yards >= 35.0 { " 35+ air" } else { "" };
                    *last.entry(format!("Q{} {:?}{deep}", p.quarter, p.kind)).or_default() += 1.0;
                    last_n[0] += 1.0;
                    if p.touchdown {
                        last_n[1] += 1.0;
                    }
                    if p.quarter == 4 && p.kind == PT::Pass && p.yardline_100 >= 40.0 {
                        lat[0] += 1.0;
                        lat[1] += (p.laterals > 0) as u8 as f64;
                    }
                }
            }
            if let Some(nx) = ps.get(k + 1) {
                let pts = ((nx.score[0] + nx.score[1]) - (p.score[0] + p.score[1])) as f64;
                if p.clock <= 120.0 && p.quarter == 2 {
                    late[0] += pts;
                }
                if p.clock <= 120.0 && p.quarter == 4 {
                    late[1] += pts;
                }
            }
        }
    }
    let share =
        |f: &dyn Fn(i32) -> bool| margins.iter().filter(|&&x| f(x)).count() as f64 / margins.len().max(1) as f64;
    println!("\n=== Engine gaps counts (AFM_GAPS) {tg} team games ===");
    println!(
        "points a team game by quarter: Q1 {:.2} Q2 {:.2} Q3 {:.2} Q4 {:.2} OT {:.2}",
        q[0] / tg,
        q[1] / tg,
        q[2] / tg,
        q[3] / tg,
        q[4] / tg
    );
    println!("points a team game in the last 2:00 of Q2 {:.2}, of Q4 {:.2}", late[0] / tg, late[1] / tg);
    println!("overtime games {:.3}", ot_games / (tg / 2.0));
    println!(
        "margin <=3 {:.3}, <=7 {:.3}, 14+ {:.3}, 21+ {:.3}",
        share(&|x| x <= 3),
        share(&|x| x <= 7),
        share(&|x| x >= 14),
        share(&|x| x >= 21)
    );
    // The key numbers (realism audit item 19): games by the final margin,
    // against FBS against FBS 2014-2025 (`college_history.json`,
    // `fbs_margin_table`) at a college level.
    {
        let hist: Value =
            serde_json::from_str(include_str!("../../../../data/real-world/college_history.json")).unwrap();
        let real = &hist["fbs_margin_table"]["share_by_final_margin"];
        let cells: Vec<String> = (0..=17)
            .map(|m| {
                let r = if level.is_college() { real[m.to_string()].as_f64() } else { None };
                match r {
                    Some(r) => format!("{m} {:.3} ({r:.3})", share(&|x| x == m)),
                    None => format!("{m} {:.3}", share(&|x| x == m)),
                }
            })
            .collect();
        println!("final margins (real FBS 2014-25): {}", cells.join(", "));
    }
    println!("injuries a team game by position (all / 1+ week / plays on):");
    let mut tot = [0.0f64; 3];
    for e in inj.values() {
        for (t, v) in tot.iter_mut().zip(e) {
            *t += v;
        }
    }
    for (k, e) in &inj {
        println!(
            "  {k:<5} {:.3} {:.3} {:.3}  share of 1+wk {:.3}",
            e[0] / tg,
            e[1] / tg,
            e[2] / tg,
            e[1] / tot[1].max(1.0)
        );
    }
    println!("  all   {:.3} {:.3} {:.3}", tot[0] / tg, tot[1] / tg, tot[2] / tg);
    injury_counts(results, pos_of);
    again_counts(results);
    println!("field goals by distance (att a team game, make, blocked share):");
    for (k, e) in &fg {
        println!("  {k:<8} {:.3}  {:.3}  {:.4}", e[0] / tg, e[1] / e[0].max(1.0), e[2] / e[0].max(1.0));
    }
    let fga: f64 = fg.values().map(|e| e[0]).sum();
    let fgb: f64 = fg.values().map(|e| e[2]).sum();
    println!("  all FG blocked {:.4} of tries", fgb / fga.max(1.0));
    println!(
        "punts {:.2} a team game, blocked {:.4}; punt returns {:.3} a punt avg {:.2}, fair catch {:.3} a punt",
        punt[0] / tg,
        punt[1] / punt[0].max(1.0),
        punt[2] / punt[0].max(1.0),
        punt[3] / punt[2].max(1.0),
        punt[4] / punt[0].max(1.0)
    );
    muff_counts(results);
    println!(
        "kickoffs {:.2} a team game, returned {:.3} avg {:.2}",
        ko[0] / tg,
        ko[1] / ko[0].max(1.0),
        ko[2] / ko[1].max(1.0)
    );
    let fg50: f64 = fg.iter().filter(|(k, _)| k.starts_with('d') || k.starts_with('e')).map(|(_, e)| e[0]).sum();
    println!(
        "  50+ {:.3} a team game, make {:.3} (real NFL 2021-25 outdoor: calm and dry 0.386 made 0.657, wind 15+ 0.335 made 0.780, 32 F or colder 0.286 made 0.594)",
        fg50 / tg,
        kk[13] / fg50.max(1.0)
    );
    println!(
        "returns: kickoff 40+ {:.3} of returns (real 0.050), punt 20+ {:.3} (real 0.080); return TDs a team game kickoff {:.4} punt {:.4} (real all 0.024)",
        kk[0] / ko[1].max(1.0),
        kk[1] / punt[2].max(1.0),
        kk[2] / tg,
        kk[3] / tg
    );
    println!(
        "  55+ tries a team game: in a half's last 30 seconds {:.3}, the rest {:.3} (real NFL 2024-25 0.060 and 0.125)",
        long[0] / tg,
        long[1] / tg
    );
    for (b, row) in f4.iter().enumerate() {
        let t = row.iter().sum::<f64>().max(1.0);
        println!(
            "  fourth downs from their {}-{} outside a half's last two minutes: field goal {:.2}, punt {:.2}, go {:.2} of {:.0} (real NFL 2024-25: {})",
            36 + 3 * b,
            38 + 3 * b,
            row[0] / t,
            row[1] / t,
            row[2] / t,
            t,
            ["0.56 0.05 0.39", "0.24 0.33 0.43", "0.02 0.60 0.37"][b]
        );
    }
    for (n, v) in rets.iter_mut().enumerate() {
        v.sort_by(f64::same_cmp);
        let q = |f: f64| v.get(((v.len() as f64 - 1.0) * f).round().max(0.0) as usize).copied().unwrap_or(0.0);
        let share = |y: f64| v.iter().filter(|&&r| r >= y).count() as f64 / v.len().max(1) as f64;
        let marks: [f64; 3] = if n == 0 { [30.0, 40.0, 60.0] } else { [10.0, 20.0, 40.0] };
        println!(
            "  {} return yards: p10 {:.0} p25 {:.0} p50 {:.0} p75 {:.0} p90 {:.0} p95 {:.0} p99 {:.0}; {:.0}+ {:.3} {:.0}+ {:.3} {:.0}+ {:.3}",
            if n == 0 { "kickoff" } else { "punt" },
            q(0.1),
            q(0.25),
            q(0.5),
            q(0.75),
            q(0.9),
            q(0.95),
            q(0.99),
            marks[0],
            share(marks[0]),
            marks[1],
            share(marks[1]),
            marks[2],
            share(marks[2])
        );
    }
    println!(
        "blocked kicks {:.4} a team game (real 0.072); blocked punts {:.0}: kept by the punting team {:.3} (with a first down {:.3}), returned for TDs {:.3} (real 17 of 51), safeties {:.3} (3 of 51); blocked FGs {:.0}: advanced {:.3}, returned for TDs {:.3} (real 8 of 101)",
        kk[4] / tg,
        kk[5],
        kk[6] / kk[5].max(1.0),
        kk[7] / kk[5].max(1.0),
        kk[8] / kk[5].max(1.0),
        kk[9] / kk[5].max(1.0),
        kk[10],
        kk[11] / kk[10].max(1.0),
        kk[12] / kk[10].max(1.0)
    );
    let kf: f64 = kfoul.values().sum();
    println!(
        "accepted fouls on kicks {:.3} a team game (real NFL 2025 0.86: kickoffs 0.54, punts 0.32), by kind:",
        kf / tg
    );
    for (k, v) in &kfoul {
        println!("  {k:<48} {:.4}", v / tg);
    }
    {
        use afm_engine::attributes::Attr;
        use afm_engine::game::synthetic::typical_starter as ts;
        let k = Position::K;
        println!(
            "the typical starting kicker: kick power {:.1}, short accuracy {:.1}, long accuracy {:.1}, trajectory {:.1}, get off {:.1}",
            ts(level, k, Attr::KickPower),
            ts(level, k, Attr::ShortKickAccuracy),
            ts(level, k, Attr::LongKickAccuracy),
            ts(level, k, Attr::KickTrajectory),
            ts(level, k, Attr::GetOff)
        );
    }
    println!(
        "XP {:.2} a team game make {:.3} blocked {:.4}; two-point {:.3} a team game, good {:.3}",
        tries[0] / tg,
        tries[1] / tries[0].max(1.0),
        tries[2] / tries[0].max(1.0),
        tries[3] / tg,
        tries[4] / tries[3].max(1.0)
    );
    println!(
        "safeties {:.4} a team game; fumbles {:.3} a team game, lost {:.3} of them",
        fum[0] / tg,
        fum[1] / tg,
        fum[2] / fum[1].max(1.0)
    );
    println!(
        "RPO share of scrimmage plays {:.3}; QB designed runs {:.2} a team game ({:.3} of runs); scrambles {:.2}; kneels {:.2}",
        scrim[1] / scrim[0].max(1.0),
        scrim[3] / tg,
        scrim[3] / scrim[2].max(1.0),
        scrim[4] / tg,
        scrim[5] / tg
    );
    println!("fumbles by how the ball came out and who had it:");
    for (k, e) in &fcat {
        println!("  {k:<28} {:.4} a team game, lost {:.3}", e[0] / tg, e[1] / e[0].max(1.0));
    }
    // Real, nflverse 2021-25 (`real_eg2.py`): sack 0.298 lost 0.510 out
    // 0.038 advanced 0.327 10+ 0.147 scores 46; after a catch 0.244 0.500
    // 0.190 0.313 0.166 17; designed run 0.197 0.576 0.058 0.241 0.122 18;
    // aborted snap 0.185 0.247 0.026 0.134 0.067 5; pass, no catch 0.036
    // 0.082 0.072; scramble 0.024 0.469 0.281. All: 0.983 a team game,
    // lost 0.455, out of bounds 0.085, advanced 0.280, 10+ 0.136, return
    // touchdowns 0.032 a team game.
    // Who came up with it, real (`real_eg2e.py`; the defense, the fumbler
    // himself, a teammate, out of bounds): designed run 0.564 0.185 0.193
    // 0.058; after a catch 0.488 0.156 0.166 0.190; sack 0.503 0.153
    // 0.305 0.038; aborted snap 0.237 0.374 0.364 0.026; all from
    // scrimmage 0.448 0.214 0.253 0.085.
    println!(
        "fumbles by nflverse's kinds (a team game, lost, out of bounds; the defense's recoveries advanced, 10+, scores; who came up with it: the defense, himself, a teammate):"
    );
    let mut all = [0.0f64; 9];
    for (k, e) in &fnv {
        for (a, v) in all.iter_mut().zip(e) {
            *a += v;
        }
        println!(
            "  {k:<18} {:.3}  lost {:.3}  out {:.3}  adv {:.3}  10+ {:.3}  TDs {:<4}  who {:.3} {:.3} {:.3}",
            e[0] / tg,
            e[1] / e[0].max(1.0),
            e[2] / e[0].max(1.0),
            e[4] / e[3].max(1.0),
            e[5] / e[3].max(1.0),
            e[6],
            e[3] / e[0].max(1.0),
            e[7] / e[0].max(1.0),
            e[8] / e[0].max(1.0)
        );
    }
    println!(
        "  all                {:.3}  lost {:.3}  out {:.3}  adv {:.3}  10+ {:.3}  return TDs {:.4} a team game  who {:.3} {:.3} {:.3}",
        all[0] / tg,
        all[1] / all[0].max(1.0),
        all[2] / all[0].max(1.0),
        all[4] / all[3].max(1.0),
        all[5] / all[3].max(1.0),
        all[6] / tg,
        all[3] / all[0].max(1.0),
        all[7] / all[0].max(1.0),
        all[8] / all[0].max(1.0)
    );
    // Real (nflverse 2021-25 with the players table, NGS's positions first
    // so the edge rushers nflverse lists as linebackers count on the line;
    // `real_groups.py`, engine gaps item 22 of 2026-12-08): sack 0.153
    // 0.213 0.091 0.346 0.103 0.056 0.038; after a catch 0.156 0.042 0.124
    // 0.085 0.110 0.293 0.190; designed run 0.185 0.092 0.099 0.181 0.123
    // 0.262 0.058; aborted snap 0.374 0.008 0.356 0.143 0.058 0.036 0.026.
    println!(
        "who came up with it by group (himself, his line, his other teammates, the defensive line, linebackers, the secondary, out of bounds):"
    );
    for k in ["sack", "after a catch", "designed run", "aborted snap"] {
        let Some(e) = fwho.get(k) else { continue };
        let n = e.iter().sum::<f64>().max(1.0);
        let v: Vec<String> = e.iter().map(|x| format!("{:.3}", x / n)).collect();
        println!("  {k:<18} {}", v.join(" "));
    }
    let rate = |k: &str, n: f64| fnv.get(k).map_or(0.0, |e| e[0]) / n.max(1.0);
    // Real: 12.4% of sacks, 0.81% of designed runs, 1.13% of catches;
    // snaps on the ground 0.467% under center, 0.227% in the gun.
    println!(
        "fumble rates: a sack {:.4}, a designed run {:.4}, a catch {:.4}; fumbled snaps under center {:.5}, in the gun {:.5}",
        rate("sack", per[0]),
        rate("designed run", per[1]),
        rate("after a catch", per[2]),
        per[5] / per[3].max(1.0),
        per[6] / per[4].max(1.0)
    );
    // Real (nflverse 2021-25): sacks fumble by the sacker's spot DE 12.6%,
    // OLB 15.7%, DT 7.7%, NT 9.3%, ILB 7.2%, CB 10.5%, S 12.0%; designed
    // runs by the carrier RB 0.70%, QB 2.12%, WR 1.34%; catches WR 1.09%,
    // TE 1.23%, RB 1.14%.
    println!("fumble rates by position (plays, rate):");
    for (k, e) in &bypos {
        if e[0] >= 50.0 {
            println!("  {k:<24} {:>7.0}  {:.4}", e[0], e[1] / e[0]);
        }
    }
    println!("DPI accepted avg yards {:.2}", dpi[0] / dpi[1].max(1.0));
    println!("penalties a team game (flagged / accepted):");
    let mut pv: Vec<_> = pens.iter().collect();
    pv.sort_by(|a, b| b.1[1].same_cmp(&a.1[1]));
    for (k, e) in pv {
        println!("  {k:<32} {:.3} {:.3}", e[0] / tg, e[1] / tg);
    }
    // Real: nflverse 2023-24, every offensive holding in the play text, by the
    // play it was called on (no-plays too).
    let held = |h: [f64; 3]| [h[1] / h[0].max(1.0), h[2] / h[0].max(1.0)].map(|x| 100.0 * x);
    let (pass, run) = (held(holds[0]), held(holds[1]));
    println!(
        "offensive holding a 100 dropbacks {:.2} flagged, {:.2} accepted; a 100 designed runs {:.2}, {:.2} (real NFL 2023-24 1.50 1.14; 2.18 2.01)",
        pass[0], pass[1], run[0], run[1]
    );
    println!(
        "last snap of a half (Q2 any, Q4 down 0-8): {} snaps, TD {:.3}",
        last_n[0],
        last_n[1] / last_n[0].max(1.0)
    );
    for (b, h) in hail.iter().enumerate() {
        println!(
            "  Hail Marys {}: {} snaps, TD {:.3}, INT {:.3}",
            ["under 40 out", "40-49 out", "50-59 out", "60-69 out", "70+ out"][b],
            h[0],
            h[1] / h[0].max(1.0),
            h[2] / h[0].max(1.0)
        );
    }
    println!("  Q4 passes from 40+ out with a lateral {:.3} of {} (real 0.22 of 74)", lat[1] / lat[0].max(1.0), lat[0]);
    for (k, v) in &last {
        println!("  {k:<28} {:.3}", v / last_n[0].max(1.0));
    }
    let g = results.len() as f64;
    println!(
        "timeouts a game, last 4:00: Q2 defense {:.3} offense {:.3}, Q4 defense {:.3} offense {:.3}; games with a Q2 defensive one {:.3} (real 1.346 1.544 1.834 0.773; 0.748)",
        tos[0] / g,
        tos[1] / g,
        tos[2] / g,
        tos[3] / g,
        to_games / g
    );
    let sh = |a: f64, b: f64| a / b.max(1.0);
    println!(
        "out of bounds, ahead in the last 5:00: designed runs {:.3}, catches {:.3}; first three quarters {:.3}, {:.3} (real 0.023 0.147; 0.058 0.213)",
        sh(oob[0][1], oob[0][0]),
        sh(oob[0][3], oob[0][2]),
        sh(oob[1][1], oob[1][0]),
        sh(oob[1][3], oob[1][2])
    );
    println!(
        "fake punts {:.4} a team game, converted {:.3}; fake field goals {:.4}, converted {:.3}; untimed snaps at 0:00 one in {:.0} games (real 0.0361 0.551; 0.0044 0.083; one in 68)",
        fakes[0] / tg,
        sh(fakes[1], fakes[0]),
        fakes[2] / tg,
        sh(fakes[3], fakes[2]),
        g / untimed.max(1.0)
    );
}

/// AFM_GAPS=1, lane EG5 (each level's rule book and the flags): every foul
/// kind flagged, accepted and declined with its yards and first downs
/// (against `REAL_FOULS` at the NFL), safeties on a foul in the end zone,
/// pass interference by depth against every target there, ineligible men
/// downfield by the call, the RPO throw's time, kickoffs dead without a
/// return, free plays and the pre-snap fouls by down. Per team game unless
/// named.
fn foul_counts(results: &[afm_engine::game::GameResult], level: Level) {
    use afm_engine::game::stats::PlayType as PT;
    use std::collections::BTreeMap;
    let tg = results.len() as f64 * 2.0;
    let nfl = level == Level::NFL;
    // By kind: [flagged, accepted, declined, accepted yards, first downs].
    let mut kinds: BTreeMap<&'static str, [f64; 5]> = BTreeMap::new();
    // Air yards bands: [targets, PI flagged, PI accepted, PI accepted yards].
    const BANDS: [(f64, &str); 6] =
        [(5.0, "1-5"), (10.0, "6-10"), (15.0, "11-15"), (20.0, "16-20"), (30.0, "21-30"), (99.0, "31+")];
    // Real NFL DPI accepted a target in each band (nflverse 2021-25: the
    // DPI's yards against every target's air yards).
    const REAL_PI: [f64; 6] = [0.0077, 0.0170, 0.0284, 0.0270, 0.0379, 0.0432];
    let mut bands = [[0.0f64; 4]; 6];
    // Ineligible men downfield: [on RPO calls, on other calls]; RPO throws:
    // [throws, time to throw sum], and the times.
    let mut inel = [0.0f64; 4];
    // The same accepted, by where the passer was: [in the pocket, out of it].
    let mut inel_out = [[0.0f64; 2]; 4];
    let mut inel_calls: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
    let mut rpo_t: Vec<f64> = Vec::new();
    // Kickoffs: [kickoffs, dead at the spot without a return, booked fouls].
    let mut ko = [0.0f64; 3];
    // Free plays (a live-ball offside and the play ran): [plays, accepted].
    let mut free = [0.0f64; 2];
    // Safeties on an accepted foul by the offense.
    let mut foul_safety = 0.0f64;
    // Snaps by down and the pre-snap fouls flagged on them:
    // [snaps, false starts, delays, offside + neutral zone].
    let mut by_down = [[0.0f64; 4]; 4];
    let mut backups = 0.0;
    // Kick snaps (punts, field goals, tries) and the fouls before them:
    // [snaps, false starts, delays, jumps]; the hard count on fourth and
    // short: [tried, drew the defense, own false start, delay].
    let mut kick_snaps = [[0.0f64; 4]; 3];
    let mut gambits = [0.0f64; 4];
    // The fouls during a kick (item 21), flagged (taken, declined or
    // offset) on punts, field goals and tries: [the kicking team's holds,
    // the receiving team's holds, running into the kicker, roughing the
    // kicker, roughing the snapper, offside at the snap, blocked kicks];
    // and on punts not returned and returned: [punts, the receiving team's
    // holds].
    let mut during = [[0.0f64; 7]; 3];
    let mut r_holds = [[0.0f64; 2]; 2];
    // The defense's hit fouls by where they came, flagged: [unnecessary
    // roughness, targeting] at the catch point (an incomplete pass), on a
    // scramble (a slide or the tackle) and on any other play (the tackle).
    let mut hits = [[0.0f64; 2]; 3];
    // The defense's hand fight by the play's coverage (engine gaps item 23
    // of 2026-12-08): [man dropbacks, zone dropbacks, runs] and on each the
    // flagged [holding, illegal contact, illegal use of hands].
    let mut fight = [[0.0f64; 4]; 3];
    let ff = |r: &afm_engine::game::stats::PlayRecord, k: &str| r.penalties.iter().any(|p| p.0.name() == k);
    for g in results {
        for p in &g.stats.plays {
            let fight_on = match p.kind {
                PT::Pass | PT::Sack | PT::Scramble => Some(usize::from(!p.coverage_man)),
                PT::Run => Some(2),
                _ => None,
            };
            if let Some(w) = fight_on {
                fight[w][0] += 1.0;
                for &(kind, team, _, _, _) in &p.penalties {
                    let k = match kind.name() {
                        "defensive holding" => 1,
                        "illegal contact" => 2,
                        "illegal use of hands" => 3,
                        _ => continue,
                    };
                    if team != p.offense {
                        fight[w][k] += 1.0;
                    }
                }
            }
            for &(kind, team, _, yds, acc) in &p.penalties {
                let e = kinds.entry(kind.name()).or_default();
                e[0] += 1.0;
                let hit = match kind.name() {
                    "unnecessary roughness" => Some(0),
                    "targeting" => Some(1),
                    _ => None,
                };
                if let Some(h) = hit
                    && team != p.offense
                {
                    let w = if p.kind == PT::Pass && !p.complete {
                        0
                    } else if p.kind == PT::Scramble {
                        1
                    } else {
                        2
                    };
                    hits[w][h] += 1.0;
                }
                if acc {
                    e[1] += 1.0;
                    e[3] += yds.abs();
                    if p.first_down {
                        e[4] += 1.0;
                    }
                    if p.safety && team == p.offense {
                        foul_safety += 1.0;
                    }
                } else {
                    e[2] += 1.0;
                }
            }
            let scrim =
                matches!(p.kind, PT::Run | PT::Pass | PT::Sack | PT::Scramble | PT::NoPlay | PT::Kneel | PT::Spike);
            {
                use afm_engine::game::sim::FoulKind as K;
                use afm_engine::game::stats::{
                    KICK_FG, KICK_FG_FLAG, KICK_PUNT, KICK_PUNT_FLAG, KICK_TRY, KICK_TRY_FLAG,
                };
                let call = p.call.as_str();
                let unit = match p.kind {
                    PT::Punt => Some(0),
                    PT::FieldGoal => Some(1),
                    PT::ExtraPoint => Some(2),
                    PT::NoPlay if call == KICK_PUNT || call == KICK_PUNT_FLAG => Some(0),
                    PT::NoPlay if call == KICK_FG || call == KICK_FG_FLAG => Some(1),
                    PT::NoPlay if call == KICK_TRY || call == KICK_TRY_FLAG => Some(2),
                    _ => None,
                };
                // Before the snap: a dead ball under the kick's own call.
                let dead = p.kind == PT::NoPlay && [KICK_PUNT, KICK_FG, KICK_TRY].contains(&call);
                if let Some(u) = unit {
                    let k = &mut kick_snaps[u];
                    k[0] += 1.0;
                    if dead {
                        k[1] += ff(p, "false start") as u8 as f64;
                        k[2] += ff(p, "delay of game") as u8 as f64;
                        k[3] += (ff(p, "offside") || ff(p, "neutral zone infraction")) as u8 as f64;
                    } else {
                        let k = &mut during[u];
                        let mut theirs = 0.0;
                        for &(kind, team, ..) in &p.penalties {
                            let kicking = team == p.offense;
                            match kind {
                                K::OffensiveHolding | K::IllegalUseOfHands if kicking => k[0] += 1.0,
                                K::OffensiveHolding | K::IllegalUseOfHands => {
                                    k[1] += 1.0;
                                    theirs += 1.0;
                                }
                                K::RunningIntoKicker => k[2] += 1.0,
                                K::RoughingKicker => k[3] += 1.0,
                                K::RoughingSnapper => k[4] += 1.0,
                                K::Offside => k[5] += 1.0,
                                _ => {}
                            }
                        }
                        k[6] += p.blocked as u8 as f64;
                        if p.kind == PT::Punt && !p.blocked {
                            let returned = p.returner.is_some() && !p.touchback && !p.fair_catch;
                            let h = &mut r_holds[returned as usize];
                            h[0] += 1.0;
                            h[1] += theirs;
                        }
                    }
                }
                if p.kind == PT::NoPlay && p.call == "hard count on fourth down" {
                    gambits[0] += 1.0;
                    gambits[1] += p.penalties.iter().any(|f| f.1 != p.offense) as u8 as f64;
                    gambits[2] += ff(p, "false start") as u8 as f64;
                    gambits[3] += ff(p, "delay of game") as u8 as f64;
                }
            }
            if scrim
                && (1..=4).contains(&p.down)
                && !afm_engine::game::stats::try_no_play(p)
                && ![afm_engine::game::stats::KICK_PUNT_FLAG, afm_engine::game::stats::KICK_FG_FLAG]
                    .contains(&p.call.as_str())
            {
                let d = &mut by_down[p.down as usize - 1];
                d[0] += 1.0;
                d[1] += ff(p, "false start") as u8 as f64;
                d[2] += ff(p, "delay of game") as u8 as f64;
                d[3] += (ff(p, "offside") || ff(p, "neutral zone infraction")) as u8 as f64;
                if p.call == "delay of game to back up the punt" {
                    backups += 1.0;
                }
            }
            if p.kind == PT::Pass && !p.throw_away && p.passer.is_some() && p.air_yards > 0.0 {
                let b = BANDS.iter().position(|b| p.air_yards <= b.0).unwrap_or(5);
                bands[b][0] += 1.0;
                for &(kind, _, _, yds, acc) in &p.penalties {
                    if kind.name() == "pass interference" {
                        bands[b][1] += 1.0;
                        if acc {
                            bands[b][2] += 1.0;
                            bands[b][3] += yds;
                        }
                    }
                }
            }
            if ff(p, "ineligible man downfield") {
                if !p.call.contains("RPO") {
                    *inel_calls.entry(p.call.clone()).or_default() += 1.0;
                }
                let k = if p.call.contains("RPO") {
                    0
                } else if p.call.contains("screen") {
                    2
                } else if p.play_action {
                    3
                } else {
                    1
                };
                inel[k] += 1.0;
                if p.penalties.iter().any(|x| x.0.name() == "ineligible man downfield" && x.4) {
                    inel_out[k][p.out_of_pocket as usize] += 1.0;
                }
            }
            if p.kind == PT::Pass && p.call.contains("RPO") && p.passer.is_some() && !p.throw_away {
                rpo_t.push(p.time_to_throw);
            }
            if p.kind == PT::Kickoff && p.call == "kickoff" {
                ko[0] += 1.0;
                if p.returner.is_none() && !p.touchback && !p.fair_catch && !p.turnover {
                    ko[1] += 1.0;
                }
                if p.penalties.iter().any(|x| x.0.name().starts_with("kickoff")) {
                    ko[2] += 1.0;
                }
            }
            if ff(p, "offside") && p.kind != PT::NoPlay {
                free[0] += 1.0;
                if p.penalties.iter().any(|x| x.0.name() == "offside" && x.4) {
                    free[1] += 1.0;
                }
            }
        }
    }
    println!("\n=== Rule books and flags (EG5) {tg} team games ===");
    println!(
        "  {:<34} {:>7} {:>7} {:>7} {:>6} {:>6}   real NFL scrimmage: flagged accepted yards",
        "per team game", "flagged", "accepted", "declined", "yds", "1st dn"
    );
    let mut list: Vec<_> = kinds.iter().collect();
    list.sort_by(|a, b| b.1[1].same_cmp(&a.1[1]));
    for (k, e) in list {
        let real = REAL_FOULS.iter().find(|r| r.0 == *k).filter(|_| nfl);
        println!(
            "  {k:<34} {:>7.3} {:>7.3} {:>7.3} {:>6.1} {:>6.2}   {}",
            e[0] / tg,
            e[1] / tg,
            e[2] / tg,
            e[3] / e[1].max(1.0),
            e[4] / e[1].max(1.0),
            real.map_or(String::new(), |r| format!("{:.3} {:.3} {:.1}", r.2, r.1, r.3))
        );
    }
    println!("  safeties on an accepted foul by the offense {:.4} a team game (real NFL 0.0044)", foul_safety / tg);
    // Real NFL 2023-25 regular seasons (nflverse play-by-play, every
    // penalty in the play text, flagged with the declined; the play's
    // coverage from NGS's man or zone label on the participation file,
    // which labels every dropback from 2023 and calls 41.0% of them man;
    // before 2023 it leaves most flagged plays out): the defense's holding,
    // illegal contact and illegal use of hands a dropback in man and in
    // zone, and a run; a team game it has 39.1 dropbacks and 24.8 runs.
    const REAL_FIGHT: [[f64; 3]; 3] =
        [[0.01818, 0.00821, 0.00294], [0.00393, 0.00356, 0.00165], [0.00282, 0.0, 0.00129]];
    println!(
        "  the defense's hand fight flagged a play by the coverage (holding, illegal contact, illegal use of hands; real NFL 2023-25 with NGS's labels):"
    );
    for (w, name) in ["man dropbacks", "zone dropbacks", "runs"].iter().enumerate() {
        let x = &fight[w];
        println!(
            "    {name:<15} {:>6.2} a team game  {:.5} {:.5} {:.5}   {}",
            x[0] / tg,
            x[1] / x[0].max(1.0),
            x[2] / x[0].max(1.0),
            x[3] / x[0].max(1.0),
            if nfl {
                format!("{:.5} {:.5} {:.5}", REAL_FIGHT[w][0], REAL_FIGHT[w][1], REAL_FIGHT[w][2])
            } else {
                String::new()
            }
        );
    }
    let on = |k: usize| (fight[0][k] + fight[1][k] + fight[2][k]).max(1.0);
    println!(
        "    against zone: {:.0}% of the holding, {:.0}% of the contact, {:.0}% of the hands on dropbacks (real 23.7%, 38.4%, 44.6%); on runs {:.0}% of all the holding (real 15.5%)",
        100.0 * fight[1][1] / (fight[0][1] + fight[1][1]).max(1.0),
        100.0 * fight[1][2] / (fight[0][2] + fight[1][2]).max(1.0),
        100.0 * fight[1][3] / (fight[0][3] + fight[1][3]).max(1.0),
        100.0 * fight[2][1] / on(1)
    );
    println!(
        "  the defense's hit fouls flagged (unnecessary roughness, targeting): at the catch point {:.3} {:.3}, on a scramble {:.3} {:.3}, on any other play (the tackle) {:.3} {:.3}",
        hits[0][0] / tg,
        hits[0][1] / tg,
        hits[1][0] / tg,
        hits[1][1] / tg,
        hits[2][0] / tg,
        hits[2][1] / tg
    );
    println!(
        "  pass interference by air yards (targets a team game, PI flagged and accepted a target, accepted yards; real accepted a target):"
    );
    for (b, (_, name)) in bands.iter().zip(BANDS) {
        println!(
            "    {name:<6} {:>6.2}  {:.4} {:.4} {:>5.1}   {}",
            b[0] / tg,
            b[1] / b[0].max(1.0),
            b[2] / b[0].max(1.0),
            b[3] / b[2].max(1.0),
            if nfl {
                format!("{:.4}", REAL_PI[BANDS.iter().position(|x| x.1 == name).unwrap()])
            } else {
                String::new()
            }
        );
    }
    rpo_t.sort_by(f64::same_cmp);
    let q = |f: f64| rpo_t.get(((rpo_t.len() as f64 - 1.0) * f).round().max(0.0) as usize).copied().unwrap_or(0.0);
    println!(
        "  ineligible men downfield flagged: on RPO calls {:.3}, screens {:.3}, play action {:.3}, other calls {:.3} a team game; RPO throws {:.2} a team game, time to throw p25 {:.2} p50 {:.2} p75 {:.2} s",
        inel[0] / tg,
        inel[2] / tg,
        inel[3] / tg,
        inel[1] / tg,
        rpo_t.len() as f64 / tg,
        q(0.25),
        q(0.5),
        q(0.75)
    );
    // Real NFL accepted, nflverse with FTN's charting 2022-25 (FTN's
    // out-of-the-pocket flag): [in, out] a team game.
    const REAL_INEL: [[f64; 2]; 4] = [[0.0193, 0.0074], [0.0101, 0.0078], [0.0304, 0.0037], [0.0152, 0.0193]];
    println!(
        "    accepted, by where the passer was, in the pocket / out of it (real NFL 2022-25 in brackets): RPO calls {:.3} / {:.3} ({:.3} / {:.3}), \
         dropbacks {:.3} / {:.3} ({:.3} / {:.3}), screens {:.3} / {:.3} ({:.3} / {:.3}), play action {:.3} / {:.3} ({:.3} / {:.3})",
        inel_out[0][0] / tg,
        inel_out[0][1] / tg,
        REAL_INEL[0][0],
        REAL_INEL[0][1],
        inel_out[1][0] / tg,
        inel_out[1][1] / tg,
        REAL_INEL[1][0],
        REAL_INEL[1][1],
        inel_out[2][0] / tg,
        inel_out[2][1] / tg,
        REAL_INEL[2][0],
        REAL_INEL[2][1],
        inel_out[3][0] / tg,
        inel_out[3][1] / tg,
        REAL_INEL[3][0],
        REAL_INEL[3][1],
    );
    let mut calls: Vec<(String, f64)> = inel_calls.into_iter().collect();
    calls.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    println!(
        "    on other calls, the most: {}",
        calls.iter().take(8).map(|(c, n)| format!("{c} {:.3}", n / tg)).collect::<Vec<_>>().join(", ")
    );
    println!(
        "  kickoffs {:.2} a team game: dead without a return or touchback {:.3} a team game, kickoff fouls booked {:.3}",
        ko[0] / tg,
        ko[1] / tg,
        ko[2] / tg
    );
    println!(
        "  free plays (live-ball offside, the play ran) {:.3} a team game, the offside taken {:.3} of them",
        free[0] / tg,
        free[1] / free[0].max(1.0)
    );
    let aw: Vec<f64> =
        afm_engine::game::scrimmage::AWAY.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect();
    let ie: Vec<f64> = afm_engine::game::scrimmage::INELIGIBLE
        .iter()
        .map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64)
        .collect();
    println!(
        "    linemen past the limit at a throw past the line a team game: run block {:.3}, pass block on a man {:.3}, \
         looking for work {:.3}, on a block begun past it {:.3}, escort {:.3}, other {:.3}; on dropbacks {:.3}: passer within 2.5 of the line {:.3}, \
         after 3.5 s {:.3}, scramble drill {:.3}",
        ie[0] / tg,
        ie[1] / tg,
        ie[2] / tg,
        ie[3] / tg,
        ie[4] / tg,
        ie[5] / tg,
        ie[6] / tg,
        ie[7] / tg,
        ie[8] / tg,
        ie[9] / tg
    );
    println!(
        "    of them on dropbacks: in a pass block {:.3} (a helper {:.3}), in a run-style block {:.3}, on a finished block {:.3}, \
         in no block {:.3}, over a yard past the limit {:.3}; on RPOs: in a block {:.3}, in none {:.3}, over a yard past {:.3}; \
         on dropbacks every lineman past the limit on a block begun inside it {:.3}, pass blocks driving the man back {:.3}",
        ie[10] / tg,
        ie[13] / tg,
        ie[11] / tg,
        ie[12] / tg,
        ie[14] / tg,
        ie[18] / tg,
        ie[15] / tg,
        ie[16] / tg,
        ie[17] / tg,
        ie[19] / tg,
        ie[20] / tg
    );
    println!(
        "    dropback pass blocks begun past the limit: begun within a yard past it {:.3}, farther {:.3}; on a man not rushing {:.3}; \
         begun under 0.3 s before the throw {:.3}; on a man off the line {:.3}; the lineman 3+ yards past the line {:.3}; the passer near the line {:.3}",
        ie[21] / tg,
        ie[22] / tg,
        ie[23] / tg,
        ie[24] / tg,
        ie[25] / tg,
        ie[26] / tg,
        ie[27] / tg
    );
    let flicks = aw[2].max(1.0);
    println!(
        "  throwaways a team game: in the pocket {:.3}, outside it {:.3} (real NFL 0.549 and 0.829, FTN 2022-24); \
         outside with a rusher on him (a flick) {:.3}, of them over 20, 25, 30, 35 yards {:.3} {:.3} {:.3} {:.3}, short of the line {:.3}; \
         in the pocket nowhere near a receiver {:.3} of them; grounding flagged {:.3} a team game (real 0.080, 35% from outside the pocket)",
        aw[0] / tg,
        aw[1] / tg,
        aw[2] / tg,
        aw[4] / flicks,
        aw[5] / flicks,
        aw[6] / flicks,
        aw[7] / flicks,
        aw[3] / tg,
        aw[8] / aw[0].max(1.0),
        aw[9] / tg
    );
    // Real NFL per snap from scrimmage by down (nflverse 2021-25, no plays
    // included): false starts, delays, defensive offside and neutral zone.
    const REAL_DOWN: [[f64; 3]; 4] =
        [[0.0132, 0.0014, 0.0069], [0.0125, 0.0022, 0.0075], [0.0232, 0.0053, 0.0133], [0.0620, 0.0816, 0.0391]];
    println!("  pre-snap fouls a snap by down (false start, delay, offside or neutral zone; real NFL):");
    for (k, d) in by_down.iter().enumerate() {
        let r = REAL_DOWN[k];
        println!(
            "    down {} {:>6.2} snaps  {:.4} {:.4} {:.4}   {:.4} {:.4} {:.4}",
            k + 1,
            d[0] / tg,
            d[1] / d[0].max(1.0),
            d[2] / d[0].max(1.0),
            d[3] / d[0].max(1.0),
            r[0],
            r[1],
            r[2]
        );
    }
    println!(
        "    delays on fourth down {:.3} a team game, of them backing up the punt {:.3} (real NFL 0.142 and 0.066, FBS 0.148 and 0.052; nflverse 2021-25, cfbfastR 2023-24)",
        by_down[3][2] / tg,
        backups / tg
    );
    // Real NFL 2021-25 a kick snap, from the formation on each no-play
    // (nflverse): false starts, delays not backing up a punt, jumps (the
    // jumps counted again for item 21, the place kicks split by the play
    // that came next).
    const REAL_KICK: [[f64; 3]; 3] = [[0.0128, 0.0055, 0.0015], [0.0039, 0.0043, 0.0032], [0.0036, 0.0036, 0.0028]];
    println!("  fouls before a kick, a kick snap (false start, delay, jump; real NFL 2021-25):");
    for (u, name) in ["punts", "field goals", "tries"].iter().enumerate() {
        let (k, r) = (kick_snaps[u], REAL_KICK[u]);
        println!(
            "    {name:<12} {:>5.2} a team game  {:.4} {:.4} {:.4}   {:.4} {:.4} {:.4}",
            k[0] / tg,
            k[1] / k[0].max(1.0),
            k[2] / k[0].max(1.0),
            k[3] / k[0].max(1.0),
            r[0],
            r[1],
            r[2]
        );
    }
    // Real NFL 2021-25 a kick snap, flagged (nflverse play text, every
    // penalty on a punt, field goal or try formation, taken, declined or
    // offset; 10,735 punts, 5,430 field goals, 6,138 tries): the kicking
    // team's holds; the receiving team's (on punts by whether it was
    // returned, below); running into the kicker; roughing the kicker;
    // roughing the snapper (the NFL's unnecessary roughness on a field goal
    // or try, a defenseless snapper; it guards no punt snapper); offside at
    // the snap; blocked punts (blocked field goals in the kicking game's
    // read-out). A dash: no real count, or none the engine draws.
    const REAL_DURING: [[f64; 7]; 3] = [
        [0.00587, f64::NAN, 0.00484, 0.00242, f64::NAN, 0.00326, 0.00484],
        [0.00018, f64::NAN, 0.00074, 0.00018, 0.00405, 0.01087, f64::NAN],
        [0.0, f64::NAN, 0.00033, 0.00033, 0.00358, 0.00554, f64::NAN],
    ];
    println!(
        "  fouls during a kick, flagged a kick snap (the kicking team's holds, the receiving team's, running into the kicker, roughing him, roughing the snapper, offside at the snap, blocked; real NFL 2021-25 below each):"
    );
    for (u, name) in ["punts", "field goals", "tries"].iter().enumerate() {
        let n = kick_snaps[u][0].max(1.0);
        let k = during[u].map(|x| x / n);
        let show = |x: f64| if x.is_nan() { "     -".to_string() } else { format!("{x:.4}") };
        println!("    {name:<12} {}", k.iter().map(|&x| format!("{x:.4}")).collect::<Vec<_>>().join(" "));
        if nfl {
            println!("    {:<12} {}", "  real", REAL_DURING[u].iter().map(|&x| show(x)).collect::<Vec<_>>().join(" "));
        }
    }
    println!(
        "    the receiving team's holds on punts not returned {:.4} a punt, returned {:.4} (real NFL 2025, the season lane EG3 sized the return on, 0.0334 and 0.0617; 2021-25 0.0196 and 0.0513)",
        r_holds[0][1] / r_holds[0][0].max(1.0),
        r_holds[1][1] / r_holds[1][0].max(1.0)
    );
    println!(
        "  hard counts on fourth and short before a kick {:.3} a team game: drew the defense {:.3}, own false start {:.3}, delay {:.3} (real NFL delays 0.024 a team game)",
        gambits[0] / tg,
        gambits[1] / tg,
        gambits[2] / tg,
        gambits[3] / tg
    );
}

/// AFM_GAPS=1: kneels and the two-minute warning (engine gaps item 27).
/// Kneels a team game by quarter, the fourth quarter's by the down and
/// whether a kneel on fourth down gave the ball back with time left, how
/// many kneels each run of them took, when the leader's first kneel came;
/// and at the NFL the first snap after the two-minute warning (exactly 2:00
/// unless a play ran through it) and two snaps in a row at 2:00. Real: NFL
/// 2022-24, nflverse (`qb_kneel`), counted the same way.
fn kneel_counts(results: &[afm_engine::game::GameResult], level: Level) {
    use afm_engine::game::stats::PlayType as PT;
    let tg = 2.0 * results.len() as f64;
    let mut by_q = [0.0f64; 3];
    let mut by_down = [0.0f64; 4];
    let mut runs = [0.0f64; 5];
    let mut first = Vec::new();
    let mut fourth_back = 0.0;
    let mut given = [0.0f64; 2];
    let (mut halves, mut at_120, mut pairs) = (0.0f64, 0.0f64, 0.0f64);
    for r in results {
        let plays = &r.stats.plays;
        let mut run: Option<(usize, u8)> = None;
        let mut len = 0usize;
        let close = |len: usize, runs: &mut [f64; 5]| {
            if len > 0 {
                runs[len.min(4)] += 1.0;
            }
        };
        for (i, p) in plays.iter().enumerate() {
            if p.kind == PT::NoPlay {
                continue;
            }
            if p.kind != PT::Kneel {
                if p.kind != PT::Spike {
                    close(len, &mut runs);
                    len = 0;
                    run = None;
                }
                continue;
            }
            let lead = p.score[p.offense] - p.score[1 - p.offense];
            by_q[match p.quarter {
                2 => 0,
                4 => 1,
                _ => 2,
            }] += 1.0;
            if p.quarter == 4 && lead > 0 {
                by_down[(p.down.clamp(1, 4) - 1) as usize] += 1.0;
                if run != Some((p.offense, p.quarter)) {
                    first.push(p.clock);
                }
                if p.down == 4 && plays[i + 1..].iter().any(|n| n.kind != PT::NoPlay && n.offense != p.offense) {
                    fourth_back += 1.0;
                }
            }
            // A side not ahead whose fourth-down kneel left the other side a
            // snap before the half was over.
            if p.down == 4 && (p.quarter == 2 || p.quarter == 4 && lead <= 0) {
                let next = plays[i + 1..].iter().find(|n| n.kind != PT::NoPlay);
                if next.is_some_and(|n| n.quarter == p.quarter && n.offense != p.offense) {
                    given[(p.quarter == 4) as usize] += 1.0;
                }
            }
            if run == Some((p.offense, p.quarter)) {
                len += 1;
            } else {
                close(len, &mut runs);
                run = Some((p.offense, p.quarter));
                len = 1;
            }
        }
        close(len, &mut runs);
        if level == Level::NFL {
            for q in [2u8, 4] {
                let snaps: Vec<_> = plays
                    .iter()
                    .filter(|p| p.quarter == q && !matches!(p.kind, PT::Kickoff | PT::ExtraPoint | PT::TwoPoint))
                    .collect();
                if let Some(k) = snaps.iter().position(|p| p.clock <= 120.0)
                    && k > 0
                {
                    halves += 1.0;
                    at_120 += (snaps[k].clock >= 119.95) as u8 as f64;
                }
                pairs += snaps
                    .windows(2)
                    .filter(|w| {
                        w[0].clock >= 119.95 && w[0].clock <= 120.05 && w[1].clock >= 119.95 && w[1].clock <= 120.05
                    })
                    .count() as f64;
            }
        }
    }
    let real = level == Level::NFL;
    let rl = |x: &str| if real { format!(" ({x})") } else { String::new() };
    println!("\nKneels and the two-minute warning (AFM_GAPS, engine gaps item 27), engine{}", rl("real NFL 2022-24"));
    println!(
        "  kneels a team game {:.3}{}: second quarter {:.3}{}, fourth {:.3}{}, other {:.3}",
        by_q.iter().sum::<f64>() / tg,
        rl("0.782"),
        by_q[0] / tg,
        rl("0.176"),
        by_q[1] / tg,
        rl("0.604"),
        by_q[2] / tg
    );
    println!(
        "  the leader's fourth-quarter kneels by down: 1st {:.3}{}, 2nd {:.3}{}, 3rd {:.3}{}, 4th {:.4}{}; 4th-down kneels that gave the ball back {:.0}",
        by_down[0] / tg,
        rl("0.285"),
        by_down[1] / tg,
        rl("0.182"),
        by_down[2] / tg,
        rl("0.090"),
        by_down[3] / tg,
        rl("0.0047"),
        fourth_back
    );
    println!(
        "  4th-down kneels by a side not ahead that gave the ball back: second quarter {:.0}, fourth {:.0} in {} games{}",
        given[0],
        given[1],
        results.len(),
        rl("none in 1,424, 2021-25")
    );
    let n = runs.iter().sum::<f64>().max(1.0);
    println!(
        "  kneels in a row: 1 {:.1}%, 2 {:.1}%, 3 {:.1}%, 4 {:.1}%{}",
        100.0 * runs[1] / n,
        100.0 * runs[2] / n,
        100.0 * runs[3] / n,
        100.0 * runs[4] / n,
        rl("62.7%, 21.2%, 15.8%, 0.5%")
    );
    first.sort_by(f64::same_cmp);
    let q = |f: f64| first.get(((first.len() as f64 - 1.0) * f).round() as usize).copied().unwrap_or(0.0);
    let early = first.iter().filter(|&&t| t > 120.0).count() as f64 / first.len().max(1) as f64;
    println!(
        "  the leader's first kneel, seconds left: 25th {:.0}, median {:.0}, 75th {:.0}, 95th {:.0}{}; before the warning {:.1}%{}",
        q(0.25),
        q(0.5),
        q(0.75),
        q(0.95),
        rl("29, 57, 83, 120"),
        100.0 * early,
        rl("0.2%")
    );
    if level == Level::NFL {
        println!(
            "  the first snap after the warning at 2:00 {:.1}% of halves (83.1%); two snaps in a row at 2:00 {:.3} a half (0.023, almost all after a flag)",
            100.0 * at_120 / halves.max(1.0),
            pairs / halves.max(1.0)
        );
    }
}

/// AFM_GAPS=1: the clock after an in-bounds run (`GAPS.md`, "The clock
/// barely runs between some in-bounds snaps"). Every designed run or
/// scramble that ends in bounds with no score, accepted flag or turnover,
/// followed by the same offense's next snap in the same quarter: the share
/// of each time of the half, the seconds to that snap and the share 2-8 s
/// later by what stopped the clock (the offense's timeout, the defense's,
/// the two-minute warning, the chains on a college or high school first
/// down, a pre-snap flag, or nothing). Real: NFL regular seasons 2021-25
/// (nflverse), counted the same way, timeouts and flags read from their own
/// rows.
fn clock_gap_counts(results: &[afm_engine::game::GameResult], level: Level) {
    use afm_engine::game::stats::PlayType as PT;
    // [normal, late, two-minute] x [runs, seconds, 2-8 s, of them: the
    // offense's timeout, the defense's, the warning, the chains, a flag,
    // nothing].
    let mut c = [[0.0f64; 9]; 3];
    for r in results {
        let plays = &r.stats.plays;
        for (i, a) in plays.iter().enumerate() {
            if !matches!(a.kind, PT::Run | PT::Scramble)
                || a.nullified
                || a.out_of_bounds
                || a.touchdown
                || a.turnover
                || a.safety
                || a.penalties.iter().any(|p| p.4)
            {
                continue;
            }
            let Some(k) = plays[i + 1..].iter().position(|p| p.kind != PT::NoPlay) else { continue };
            let b = &plays[i + 1 + k];
            let snap = matches!(
                b.kind,
                PT::Run | PT::Pass | PT::Sack | PT::Scramble | PT::Kneel | PT::Spike | PT::Punt | PT::FieldGoal
            );
            if !snap || b.quarter != a.quarter || b.offense != a.offense {
                continue;
            }
            let gap = a.clock - b.clock;
            let half_left = if a.quarter % 2 == 1 && a.quarter < 5 { a.clock + 900.0 } else { a.clock };
            let t = if half_left <= 120.0 {
                2
            } else if a.quarter >= 4 && half_left <= 420.0 {
                1
            } else {
                0
            };
            let e = &mut c[t];
            e[0] += 1.0;
            e[1] += gap;
            if !(2.0..=8.0).contains(&gap) {
                continue;
            }
            e[2] += 1.0;
            let (o, d) = (a.offense, 1 - a.offense);
            let used = |s: usize| match (a.timeouts, b.timeouts) {
                (Some(x), Some(y)) => y[s] < x[s],
                _ => false,
            };
            let why = if used(o) {
                3
            } else if used(d) {
                4
            } else if level == Level::NFL && (a.quarter == 2 || a.quarter == 4) && a.clock > 120.0 && b.clock == 120.0 {
                5
            } else if level != Level::NFL && a.first_down {
                6
            } else if k > 0 {
                7
            } else {
                8
            };
            e[why] += 1.0;
        }
    }
    let nfl = level == Level::NFL;
    // NFL 2021-25 (nflverse, regular seasons): [share of the runs, seconds
    // to the next snap, 2-8 s, the offense's timeout, the defense's, the
    // warning, a flag or another stop, nothing].
    let real = [
        [0.826, 39.2, 0.0027, 0.0000, 0.0008, 0.0009, 0.0000, 0.0010],
        [0.107, 31.3, 0.1964, 0.0036, 0.1702, 0.0151, 0.0006, 0.0105],
        [0.067, 21.4, 0.3906, 0.1018, 0.2991, 0.0000, 0.0002, 0.0042],
    ];
    let all: f64 = c.iter().map(|e| e[0]).sum();
    println!("\nThe clock after an in-bounds run (AFM_GAPS), engine{}", if nfl { " (real NFL 2021-25)" } else { "" });
    for (t, name) in ["normal", "late in Q4 (7:00-2:00)", "a half's last 2:00"].iter().enumerate() {
        let e = c[t];
        let n = e[0].max(1.0);
        let rl = |v: f64| if nfl { format!(" ({v:.3})") } else { String::new() };
        let rs = |v: f64| if nfl { format!(" ({v:.1})") } else { String::new() };
        println!(
            "  {name}: {:.3}{} of the runs, {:.1} s to the next snap{}, 2-8 s {:.3}{}: the offense's timeout {:.3}{}, the defense's {:.3}{}, the warning {:.3}{}, the chains {:.3}, a flag {:.3}{}, nothing {:.3}{}",
            e[0] / all.max(1.0),
            rl(real[t][0]),
            e[1] / n,
            rs(real[t][1]),
            e[2] / n,
            rl(real[t][2]),
            e[3] / n,
            rl(real[t][3]),
            e[4] / n,
            rl(real[t][4]),
            e[5] / n,
            rl(real[t][5]),
            e[6] / n,
            e[7] / n,
            rl(real[t][6]),
            e[8] / n,
            rl(real[t][7]),
        );
    }
    let short: f64 = c.iter().map(|e| e[2]).sum();
    println!("  all: 2-8 s {:.3}{}", short / all.max(1.0), if nfl { " (0.049)" } else { "" });
    // Timeouts a team game: every one (a side's count falling from one snap
    // to the next in a half), the half's last 2:00 of the second and fourth
    // quarters, and those after a play that left the clock running (as
    // above, catches and sacks too) in the half's last 7:00: the defense's
    // in the fourth quarter behind or tied and in the second, the
    // offense's within 15 s of the play's snap in the fourth behind or tied
    // and in the second. Real NFL 2021-25 the same way.
    let mut t = [0.0f64; 7];
    for r in results {
        let plays = &r.stats.plays;
        for (i, a) in plays.iter().enumerate() {
            let Some(b) = plays.get(i + 1) else { continue };
            let half = |q: u8| if q >= 5 { 3 } else { q.div_ceil(2) };
            if let (Some(x), Some(y)) = (a.timeouts, b.timeouts)
                && half(a.quarter) == half(b.quarter)
            {
                let used = f64::from(x[0].saturating_sub(y[0]) + x[1].saturating_sub(y[1]));
                t[0] += used;
                if (b.quarter == 2 || b.quarter == 4) && b.clock <= 120.0 {
                    t[if b.quarter == 2 { 1 } else { 2 }] += used;
                }
            }
            let ran = matches!(a.kind, PT::Run | PT::Scramble | PT::Sack) || a.kind == PT::Pass && a.complete;
            if !ran
                || a.nullified
                || a.out_of_bounds
                || a.touchdown
                || a.turnover
                || a.safety
                || a.interception
                || a.penalties.iter().any(|p| p.4)
                || !(a.quarter == 2 || a.quarter == 4)
                || a.clock > 420.0
            {
                continue;
            }
            let Some(k) = plays[i + 1..].iter().position(|p| p.kind != PT::NoPlay) else { continue };
            let b = &plays[i + 1 + k];
            if b.quarter != a.quarter || b.offense != a.offense {
                continue;
            }
            let (Some(x), Some(y)) = (a.timeouts, b.timeouts) else { continue };
            let (o, d) = (a.offense, 1 - a.offense);
            let lead = a.score[o] - a.score[d];
            if y[d] < x[d] && (a.quarter == 2 || lead >= 0) {
                t[if a.quarter == 4 { 3 } else { 4 }] += 1.0;
            }
            if y[o] < x[o] && a.clock - b.clock <= 15.0 && (a.quarter == 2 || lead <= 0) {
                t[if a.quarter == 4 { 5 } else { 6 }] += 1.0;
            }
        }
    }
    let tg = results.len() as f64 * 2.0;
    let real = [3.851, 1.372, 0.794, 0.779, 0.540, 0.150, 0.578];
    let names = [
        "timeouts a team game",
        "  in the second quarter's last 2:00",
        "  in the fourth quarter's last 2:00",
        "  the defense's after a play in bounds, Q4 behind or tied (last 7:00)",
        "  the defense's after a play in bounds, Q2 (last 7:00)",
        "  the offense's to stop the clock, Q4 behind or tied",
        "  the offense's to stop the clock, Q2",
    ];
    for (k, name) in names.iter().enumerate() {
        println!("  {name}: {:.3}{}", t[k] / tg, if nfl { format!(" ({:.3})", real[k]) } else { String::new() });
    }
}

/// AFM_QBPRESS=1, the QB under pressure lane: each passer's play under
/// pressure against his play in a clean pocket, beside real NFL passer
/// seasons (nflverse 2023-25 with Next Gen Stats' pressure, sacks counted as
/// pressured, 250+ charted dropbacks; `data/real-world/qb_pressure.json`).
/// The spread of each part across passers less its sampling noise (the true
/// spread), the true correlation between his clean and pressured play, and
/// the slopes of a pressured dropback's parts on his pressure ratings (each
/// about his level's typical starter, a 10 points).
fn qb_press_read(results: &[afm_engine::game::GameResult], teams: &[afm_engine::game::GameTeam], level: Level) {
    use afm_engine::attributes::Attr;
    use afm_engine::game::stats::PlayType as PT;
    use afm_engine::game::synthetic::typical_starter;
    use afm_engine::positions::Position as P;
    // Per passer: dropbacks, then [clean, pressured]: plays, EPA, EPA², and
    // for the pressured side sacks; throws, completed, intercepted.
    #[derive(Default, Clone)]
    struct Q {
        n: f64,
        m: [[f64; 3]; 2],
        sacks: f64,
        thr: [[f64; 3]; 2],
        hit: [[f64; 3]; 2],
        scr: f64,
    }
    let mut by: std::collections::BTreeMap<u32, Q> = std::collections::BTreeMap::new();
    for r in results {
        for p in &r.stats.plays {
            if p.nullified || !matches!(p.kind, PT::Pass | PT::Sack | PT::Scramble) {
                continue;
            }
            let Some(id) = p.passer.or(if p.kind == PT::Scramble { p.carrier } else { None }) else { continue };
            let q = by.entry(id).or_default();
            q.n += 1.0;
            let k = p.pressured as usize;
            q.m[k][0] += 1.0;
            q.m[k][1] += p.epa;
            q.m[k][2] += p.epa * p.epa;
            if p.pressured {
                q.sacks += (p.kind == PT::Sack) as u8 as f64;
                q.scr += (p.kind == PT::Scramble) as u8 as f64;
            }
            if p.kind == PT::Pass {
                q.thr[k][0] += 1.0;
                q.thr[k][1] += p.complete as u8 as f64;
                q.thr[k][2] += p.interception as u8 as f64;
                if !p.out_of_pocket && !p.throw_away {
                    let h = &mut q.hit[!p.hits.is_empty() as usize];
                    h[0] += 1.0;
                    h[1] += p.complete as u8 as f64;
                    h[2] += p.interception as u8 as f64;
                }
            }
        }
    }
    let rating: std::collections::HashMap<u32, [f64; 3]> = teams
        .iter()
        .flat_map(|t| t.players.iter())
        .filter(|p| p.position == P::QB)
        .map(|p| {
            let d = |a: Attr| (p.attrs.get(a) - typical_starter(level, P::QB, a)) / 10.0;
            (p.id, [d(Attr::PocketPresence), d(Attr::Composure), d(Attr::ThrowOnMove)])
        })
        .collect();
    let all: Q = by.values().fold(Q::default(), |mut a, q| {
        a.n += q.n;
        for k in 0..2 {
            for j in 0..3 {
                a.m[k][j] += q.m[k][j];
                a.thr[k][j] += q.thr[k][j];
                a.hit[k][j] += q.hit[k][j];
            }
        }
        a.sacks += q.sacks;
        a.scr += q.scr;
        a
    });
    let f = |a: f64, b: f64| a / b.max(1.0);
    println!(
        "\n=== Passers under pressure (AFM_QBPRESS), engine (real NFL 2023-25, NGS pressure with sacks; the book's pressure is narrower) ==="
    );
    println!(
        "  pressured {:.3} of dropbacks (NGS 0.300); a pressure a sack {:.3} (0.221), a scramble {:.3} (0.076); EPA pressured {:+.3} (-0.358), clean {:+.3} (+0.195)",
        f(all.m[1][0], all.n),
        f(all.sacks, all.m[1][0]),
        f(all.scr, all.m[1][0]),
        f(all.m[1][1], all.m[1][0]),
        f(all.m[0][1], all.m[0][0])
    );
    println!(
        "  throws: clean complete {:.3} (0.705) picked {:.4} (0.0198); pressured complete {:.3} (0.475) picked {:.4} (0.0308)",
        f(all.thr[0][1], all.thr[0][0]),
        f(all.thr[0][2], all.thr[0][0]),
        f(all.thr[1][1], all.thr[1][0]),
        f(all.thr[1][2], all.thr[1][0])
    );
    println!(
        "  in the pocket, not thrown away: not hit complete {:.3} (0.667) picked {:.4} (0.0229); hit {:.3} of them, complete {:.3} (0.445) picked {:.4} (0.0486)",
        f(all.hit[0][1], all.hit[0][0]),
        f(all.hit[0][2], all.hit[0][0]),
        f(all.hit[1][0], all.hit[0][0] + all.hit[1][0]),
        f(all.hit[1][1], all.hit[1][0]),
        f(all.hit[1][2], all.hit[1][0])
    );
    // Passers with enough dropbacks: their parts, each with its sampling
    // noise, then the spread less the mean noise.
    let min = std::env::var("AFM_QBPRESS_MIN").ok().and_then(|v| v.parse().ok()).unwrap_or(300.0);
    let men: Vec<(&u32, &Q)> =
        by.iter().filter(|(_, q)| q.n >= min && q.m[1][0] >= 30.0 && q.m[0][0] >= 30.0).collect();
    if men.len() < 4 {
        println!("  too few passers with {min} dropbacks");
        return;
    }
    let part = |q: &Q, k: usize| -> (f64, f64) {
        let n = q.m[k][0];
        let mean = q.m[k][1] / n;
        let var = (q.m[k][2] / n - mean * mean).max(0.0);
        (mean, var / n)
    };
    let sack = |q: &Q| -> (f64, f64) {
        let n = q.m[1][0];
        let p = q.sacks / n;
        (p, p * (1.0 - p) / n)
    };
    let spread = |v: &[(f64, f64)]| -> (f64, f64, f64) {
        let n = v.len() as f64;
        let m = v.iter().map(|x| x.0).sum::<f64>() / n;
        let var = v.iter().map(|x| (x.0 - m).same_powi(2)).sum::<f64>() / n;
        let noise = v.iter().map(|x| x.1).sum::<f64>() / n;
        (m, var.sqrt(), (var - noise).max(0.0).sqrt())
    };
    let clean: Vec<(f64, f64)> = men.iter().map(|(_, q)| part(q, 0)).collect();
    let press: Vec<(f64, f64)> = men.iter().map(|(_, q)| part(q, 1)).collect();
    let sacks: Vec<(f64, f64)> = men.iter().map(|(_, q)| sack(q)).collect();
    let (cm, co, ct) = spread(&clean);
    let (pm, po, pt) = spread(&press);
    let (sm, so, st) = spread(&sacks);
    let cov = |a: &[(f64, f64)], b: &[(f64, f64)]| -> f64 {
        let n = a.len() as f64;
        let (ma, mb) = (a.iter().map(|x| x.0).sum::<f64>() / n, b.iter().map(|x| x.0).sum::<f64>() / n);
        a.iter().zip(b).map(|(x, y)| (x.0 - ma) * (y.0 - mb)).sum::<f64>() / n
    };
    // Pressured dropbacks a team game (the starter takes nearly all).
    let a_game = |k: usize| -> f64 { all.m[k][0] / (2.0 * results.len() as f64).max(1.0) };
    println!(
        "  {} passers with {min}+ dropbacks: mean, observed spread, true spread (real 107 passer seasons, 250+)",
        men.len()
    );
    println!("    clean EPA a dropback        {cm:+.3}, {co:.4}, {ct:.4} (+0.205, 0.1042, 0.0770)");
    println!("    pressured EPA a dropback    {pm:+.3}, {po:.4}, {pt:.4} (-0.350, 0.1551, 0.0960)");
    println!("    a pressure a sack           {sm:.3}, {so:.4}, {st:.4} (0.216, 0.0550, 0.0414)");
    let pg = a_game(1);
    println!(
        "    a step under pressure: {:.2} points a game ({:.1} pressured dropbacks a passer's game; real 1.01 at 10.5); its sacks alone {:.2} (real 0.59)",
        pt * pg,
        pg,
        st * pg * 1.35
    );
    println!(
        "    true correlation: clean with pressured EPA {:+.2} (real +0.69, 90% +0.42 to +1.05); clean EPA with sacks a pressure {:+.2} (-0.34)",
        cov(&clean, &press) / (ct * pt).max(1e-9),
        cov(&clean, &sacks) / (ct * st).max(1e-9)
    );
    // The slopes of his pressured dropbacks' parts on his pressure ratings
    // (one at a time, across the passers; the ratings move together in
    // rosters, so read them as leanings).
    let names = ["Pocket Presence", "Composure", "Throw on the Move"];
    for (j, name) in names.iter().enumerate() {
        let xs: Vec<(f64, f64, f64)> =
            men.iter().filter_map(|(id, q)| rating.get(id).map(|r| (r[j], sack(q).0, part(q, 1).0))).collect();
        let s1: Vec<(f64, f64)> = xs.iter().map(|x| (x.0, x.1)).collect();
        let s2: Vec<(f64, f64)> = xs.iter().map(|x| (x.0, x.2)).collect();
        let (b1, r1) = slope(&s1);
        let (b2, r2) = slope(&s2);
        println!(
            "    {name}: a 10 points over his level's typical starter, a pressure a sack {b1:+.4} (r {r1:+.2}), pressured EPA {b2:+.4} (r {r2:+.2})"
        );
    }
}

/// AFM_PACKAGE=1 (the nickel and dime sacks lane, 2026-12-22): dropbacks by
/// the backs the call put on the field and the down, beside real NFL regular
/// seasons 2022-25 (`data/real-world/package_rush.json`, there by listed
/// backs): sacked, hit, five or more rushing, time to throw, the interior
/// men and edges on the field by the man's own position (PFF's position in
/// the real rows) and who gets the sacks.
fn package_read(
    results: &[afm_engine::game::GameResult],
    teams: &[afm_engine::game::GameTeam],
    pairs: &[(usize, usize)],
    level: Level,
) {
    use afm_engine::game::stats::PlayType as PT;
    use afm_engine::positions::Position as P;
    use std::collections::HashMap;
    let who: Vec<HashMap<u32, P>> =
        teams.iter().map(|t| t.players.iter().map(|p| (p.id, p.position)).collect()).collect();
    let lb: Vec<HashMap<u32, f64>> =
        teams.iter().map(|t| t.players.iter().map(|p| (p.id, p.weight)).collect()).collect();
    #[derive(Default, Clone)]
    struct Cell {
        n: f64,
        sack: f64,
        hit: f64,
        press: f64,
        five: f64,
        // The tackles on: how many and their pounds.
        lb: [f64; 2],
        pa: f64,
        di: f64,
        ed: f64,
        one_di: f64,
        three_ed: f64,
        by: [f64; 5],
        ttt: Vec<f64>,
        // Four rushers, no fake, no screen: dropbacks, pressured, sacked.
        four: [f64; 3],
        four_ttt: Vec<f64>,
    }
    const SITS: [&str; 4] = ["early", "3rd_1_2", "3rd_3_6", "3rd_7_plus"];
    const PKGS: [&str; 3] = ["four_backs", "five_backs", "six_backs"];
    let mut cells = vec![vec![Cell::default(); 4]; 5];
    // Line stunts on four-man straight rushes by down: dropbacks, pressured
    // and sacked, without and with one.
    let mut games = [[[0.0f64; 3]; 2]; 3];
    for (r, &(h, a)) in results.iter().zip(pairs) {
        let at = |id: &u32| who[h].get(id).or_else(|| who[a].get(id)).copied();
        for p in &r.stats.plays {
            if p.nullified || p.down < 1 || !matches!(p.kind, PT::Pass | PT::Sack | PT::Scramble) {
                continue;
            }
            let sit = match (p.down, p.togo) {
                (1 | 2, _) => 0,
                (_, t) if t <= 2.0 => 1,
                (_, t) if t <= 6.0 => 2,
                _ => 3,
            };
            let backs = p.roles[1].iter().filter(|&&s| (8..=13).contains(&s)).count().clamp(4, 6) - 4;
            let count = |want: P| p.on_field[1].iter().filter(|&id| at(id) == Some(want)).count() as f64;
            let (di, ed) = (count(P::DT), count(P::EDGE));
            let pounds: f64 = p.on_field[1]
                .iter()
                .filter(|&id| at(id) == Some(P::DT))
                .filter_map(|id| lb[h].get(id).or_else(|| lb[a].get(id)))
                .sum();
            let sack = (p.kind == PT::Sack) as u8 as f64;
            let mut by = [0.0; 5];
            for id in p.sackers.iter().take(2) {
                if let Some(k) = at(id).and_then(|q| [P::EDGE, P::DT, P::LB, P::CB, P::S].iter().position(|&x| x == q))
                {
                    by[k] += 1.0 / p.sackers.len().min(2) as f64;
                }
            }
            let rushers = p.rushed.count_ones();
            let four = rushers == 4 && !p.play_action && !p.call.contains("screen");
            if four {
                let ran = p.defense_call.contains("stunt") || p.defense_call.contains("twist");
                let c = &mut games[if sit == 0 { p.down as usize - 1 } else { 2 }][ran as usize];
                c[0] += 1.0;
                c[1] += p.pressured as u8 as f64;
                c[2] += sack;
            }
            for (s, b) in [(sit, backs), (sit, 3), (4, backs), (4, 3)] {
                let c = &mut cells[s][b];
                c.n += 1.0;
                c.sack += sack;
                c.hit += (sack > 0.0 || !p.hits.is_empty()) as u8 as f64;
                c.press += p.pressured as u8 as f64;
                c.five += (rushers >= 5) as u8 as f64;
                c.pa += p.play_action as u8 as f64;
                c.di += di;
                c.ed += ed;
                c.lb[0] += di;
                c.lb[1] += pounds;
                c.one_di += (di <= 1.0) as u8 as f64;
                c.three_ed += (ed >= 3.0) as u8 as f64;
                (0..5).for_each(|k| c.by[k] += by[k]);
                if p.kind == PT::Pass {
                    c.ttt.push(p.time_to_throw);
                }
                if four {
                    c.four[0] += 1.0;
                    c.four[1] += p.pressured as u8 as f64;
                    c.four[2] += sack;
                    if p.kind == PT::Pass {
                        c.four_ttt.push(p.time_to_throw);
                    }
                }
            }
        }
    }
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/package_rush.json")).unwrap();
    let nfl = level == Level::NFL;
    let mid = |v: &mut Vec<f64>| {
        v.sort_by(f64::same_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    let all = cells[4][3].n.max(1.0);
    println!(
        "\n=== Sacks by the backs on the field and the down (AFM_PACKAGE), engine{} ===",
        if nfl { ", real NFL 2022-25 below" } else { " (no real count at this level: the NFL's below)" }
    );
    println!(
        "  {:<26} share  sacked  hit    press  five+  PA     ttt   DI    ED    1DI-   3ED+   sacks per 1000: ED DI LB CB S | four-man straight: share press sacked ttt",
        ""
    );
    for s in [4, 0, 1, 2, 3] {
        for b in [3, 0, 1, 2] {
            let c = &mut cells[s][b];
            let n = c.n.max(1.0);
            let f = c.four[0].max(1.0);
            let name = format!("{} {}", if s == 4 { "all downs" } else { SITS[s] }, if b == 3 { "" } else { PKGS[b] });
            println!(
                "  {name:<26} {:.3}  {:.4}  {:.3}  {:.3}  {:.3}  {:.3}  {:.2}  {:.2}  {:.2}  {:.3}  {:.3}  {:.1} {:.1} {:.1} {:.1} {:.1} | {:.3} {:.3} {:.4} {:.2}",
                c.n / all,
                c.sack / n,
                c.hit / n,
                c.press / n,
                c.five / n,
                c.pa / n,
                mid(&mut c.ttt),
                c.di / n,
                c.ed / n,
                c.one_di / n,
                c.three_ed / n,
                1000.0 * c.by[0] / n,
                1000.0 * c.by[1] / n,
                1000.0 * c.by[2] / n,
                1000.0 * c.by[3] / n,
                1000.0 * c.by[4] / n,
                c.four[0] / n,
                c.four[1] / f,
                c.four[2] / f,
                mid(&mut c.four_ttt),
            );
            let v = match (s, b) {
                (4, 3) => continue,
                (4, _) => &real["by_package"][PKGS[b]],
                (_, 3) => &real["by_situation"][SITS[s]],
                _ => &real["by_situation_and_package"][SITS[s]][PKGS[b]],
            };
            let g = |v: &Value| v.as_f64().unwrap_or(0.0);
            let (k, q) = (&v["sacks_per_1000"], &v["four_man_straight"]);
            println!(
                "    {:<24} {:.3}  {:.4}  {:.3}  {:.3}  {:.3}  {:.3}  {:.2}  {:.2}  {:.2}  {:.3}  {:.3}  {:.1} {:.1} {:.1} {:.1} {:.1} | {:.3} {:.3} {:.4} {:.2}",
                "real",
                g(&v["dropbacks"]) / 80649.0,
                g(&v["sacked"]),
                g(&v["hit"]),
                g(&v["pressured"]),
                g(&v["five_or_more"]),
                g(&v["play_action"]),
                g(&v["time_to_throw"]),
                g(&v["interior"]),
                g(&v["edges"]),
                g(&v["one_interior_or_none"]),
                g(&v["three_or_more_edges"]),
                g(&k["ED"]),
                g(&k["DI"]),
                g(&k["LB"]),
                g(&k["CB"]),
                g(&k["S"]),
                g(&q["dropbacks"]) / g(&v["dropbacks"]).max(1.0),
                g(&q["pressured"]),
                g(&q["sacked"]),
                g(&q["time_to_throw"]),
            );
        }
    }
    for (name, [no, ran]) in ["1st", "2nd", "3rd and 4th"].iter().zip(&games) {
        println!(
            "  stunts on a four-man straight rush, {name}: {:.3} of them | with one pressured {:.3} sacked {:.4} | without {:.3} {:.4}",
            ran[0] / (ran[0] + no[0]).max(1.0),
            ran[1] / ran[0].max(1.0),
            ran[2] / ran[0].max(1.0),
            no[1] / no[0].max(1.0),
            no[2] / no[0].max(1.0),
        );
    }
    println!(
        "    real NFL 2017, third down (PFF): with one 0.418 0.0910 | without 0.358 0.0690; stunts on 25-29% of pass plays, more each down"
    );
    let mean = |s: usize| cells[s][3].lb[1] / cells[s][3].lb[0].max(1.0);
    let of = |s: usize| {
        let was = real["tackles_on"][SITS[s]]["pounds"].as_f64().unwrap_or(0.0);
        format!("{} {:.1}{}", SITS[s], mean(s), if nfl { format!(" (real {was:.1})") } else { String::new() })
    };
    println!("  the tackles on, pounds: {}, {}, {}", of(0), of(2), of(3));
}

/// AFM_RUSH=1, lane D1 (the four-man rush wins late): four-man rushes by the
/// clock beside real NFL regular seasons 2023-25 (nflverse play-by-play,
/// Next Gen Stats participation for the rushers, time to throw and pressure,
/// FTN charting for out of the pocket; win probability 10-90%, quarters 1-4;
/// `afm/four-man-rush/rush_time.py` in the project folder). Real pressure is
/// Next Gen Stats' flag, wider than the engine's (PFR's), so its column
/// compares in shape only; a hit is the official one, so it compares
/// straight. Real times are on throws only (Next Gen Stats keeps none on
/// sacks).
fn rush_clock_read(results: &[afm_engine::game::GameResult]) {
    use afm_engine::game::stats::PlayType as PT;
    const BINS: [f64; 9] = [0.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 99.0];
    // Real throws by when they came out: share, pressured, hit, thrown away,
    // completed; in the pocket and out of it.
    const IN: [[f64; 5]; 8] = [
        [0.087, 0.022, 0.005, 0.002, 0.881],
        [0.191, 0.064, 0.020, 0.003, 0.764],
        [0.265, 0.131, 0.060, 0.008, 0.690],
        [0.225, 0.198, 0.098, 0.018, 0.651],
        [0.142, 0.217, 0.106, 0.019, 0.628],
        [0.059, 0.275, 0.131, 0.035, 0.592],
        [0.024, 0.390, 0.192, 0.105, 0.542],
        [0.007, 0.593, 0.226, 0.186, 0.373],
    ];
    const OUT: [[f64; 5]; 8] = [
        [0.000, 0.000, 0.000, 0.000, 0.000],
        [0.015, 0.211, 0.018, 0.035, 0.807],
        [0.057, 0.289, 0.046, 0.050, 0.766],
        [0.109, 0.289, 0.053, 0.062, 0.782],
        [0.131, 0.450, 0.115, 0.075, 0.623],
        [0.147, 0.481, 0.172, 0.138, 0.513],
        [0.250, 0.633, 0.192, 0.198, 0.432],
        [0.290, 0.743, 0.213, 0.287, 0.353],
    ];
    let (mut n, mut press, mut sack, mut scr, mut hit, mut nosack, mut out, mut all) =
        (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut ttt: Vec<f64> = Vec::new();
    let mut sacks: Vec<f64> = Vec::new();
    let mut prs: Vec<f64> = Vec::new();
    // [pocket][bin]: throws, pressured, hit, thrown away, completed.
    let mut cell = [[[0.0f64; 5]; 8]; 2];
    // In the pocket, without and with a hit on him: throws, completed,
    // intercepted.
    let mut hit_cmp = [[0.0f64; 3]; 2];
    for r in results {
        for p in &r.stats.plays {
            if p.nullified || !matches!(p.kind, PT::Pass | PT::Sack | PT::Scramble) {
                continue;
            }
            all += 1.0;
            if p.rushed.count_ones() != 4 {
                continue;
            }
            n += 1.0;
            press += p.pressured as u8 as f64;
            sack += (p.kind == PT::Sack) as u8 as f64;
            scr += (p.kind == PT::Scramble) as u8 as f64;
            out += p.out_of_pocket as u8 as f64;
            if p.kind != PT::Sack {
                nosack += 1.0;
                hit += !p.hits.is_empty() as u8 as f64;
            }
            if p.pressured {
                prs.push(p.pressure_at as f64);
            }
            match p.kind {
                PT::Sack => sacks.push(p.time_to_throw),
                PT::Pass => {
                    ttt.push(p.time_to_throw);
                    let b = BINS.iter().rposition(|&x| p.time_to_throw >= x).unwrap_or(0).min(7);
                    let c = &mut cell[p.out_of_pocket as usize][b];
                    c[0] += 1.0;
                    c[1] += p.pressured as u8 as f64;
                    c[2] += !p.hits.is_empty() as u8 as f64;
                    c[3] += p.throw_away as u8 as f64;
                    c[4] += p.complete as u8 as f64;
                    if !p.out_of_pocket {
                        let h = &mut hit_cmp[!p.hits.is_empty() as usize];
                        h[0] += 1.0;
                        h[1] += p.complete as u8 as f64;
                        h[2] += p.interception as u8 as f64;
                    }
                }
                _ => {}
            }
        }
    }
    let q = |v: &mut Vec<f64>, x: f64| {
        v.sort_by(f64::same_cmp);
        v.get(((v.len().max(1) - 1) as f64 * x) as usize).copied().unwrap_or(0.0)
    };
    let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let nn = n.max(1.0);
    println!("\n=== The four-man rush by the clock (AFM_RUSH, lane D1), engine (real NFL 2023-25) ===");
    println!(
        "  share of dropbacks {:.3} (0.668); pressured {:.3} (Next Gen Stats 0.268, shape only); sacked {:.3} (0.059); scrambles {:.3} (0.057); hit on the dropbacks that weren't sacks {:.3} (0.078); out of the pocket {:.3} (0.189)",
        n / all.max(1.0),
        press / nn,
        sack / nn,
        scr / nn,
        hit / nosack.max(1.0),
        out / nn
    );
    let late = ttt.iter().filter(|&&x| x > 3.94).count() as f64 / ttt.len().max(1) as f64;
    let (m, p10, p50, p90) = (mean(&ttt), q(&mut ttt, 0.1), q(&mut ttt, 0.5), q(&mut ttt, 0.9));
    println!(
        "  time to throw {m:.2} (2.69), p10 {p10:.2} (1.60), p50 {p50:.2} (2.50), p90 {p90:.2} (4.00), after 3.94 s {late:.3} (0.101)"
    );
    let (m, p50, p90) = (mean(&sacks), q(&mut sacks, 0.5), q(&mut sacks, 0.9));
    println!(
        "  sacks at {m:.2} s, p50 {p50:.2}, p90 {p90:.2} (Next Gen Stats keeps no time on sacks; its leaders' seasons average 3.8 to 4.8 s)"
    );
    let early = prs.iter().filter(|&&x| x <= 2.5).count() as f64 / prs.len().max(1) as f64;
    println!("  pressure at {:.2} s (all dropbacks: Next Gen Stats 2.9), inside 2.5 s {early:.3}", mean(&prs));
    for (k, (name, real)) in [("in the pocket", &IN), ("out of the pocket", &OUT)].iter().enumerate() {
        let tot: f64 = cell[k].iter().map(|c| c[0]).sum::<f64>().max(1.0);
        println!("  throws {name}: thrown at | share | pressured | hit | thrown away | completed");
        for b in 0..8 {
            let c = &cell[k][b];
            let cn = c[0].max(1.0);
            println!(
                "    {:>3.1}-{:<4.1} {:.3} ({:.3}) | {:.3} ({:.3}) | {:.3} ({:.3}) | {:.3} ({:.3}) | {:.3} ({:.3})",
                BINS[b],
                BINS[b + 1].min(9.9),
                c[0] / tot,
                real[b][0],
                c[1] / cn,
                real[b][1],
                c[2] / cn,
                real[b][2],
                c[3] / cn,
                real[b][3],
                c[4] / cn,
                real[b][4]
            );
        }
    }
    let (no, yes) = (&hit_cmp[0], &hit_cmp[1]);
    println!(
        "  in the pocket, not hit / hit as he throws: completed {:.3} / {:.3} (0.708 / 0.466), intercepted {:.4} / {:.4} (0.0203 / 0.0435), of throws hit {:.3} (0.071)",
        no[1] / no[0].max(1.0),
        yes[1] / yes[0].max(1.0),
        no[2] / no[0].max(1.0),
        yes[2] / yes[0].max(1.0),
        yes[0] / (no[0] + yes[0]).max(1.0)
    );
    // Every throw's completions over the level's expected ones
    // (`stats::XCOMP`, fitted on its own throws, so near 0 until a lane
    // changes how throws land).
    let (mut att, mut cmp, mut xc) = (0.0f64, 0.0f64, 0.0f64);
    for r in results {
        for side in &r.stats.players {
            for l in side.values() {
                att += l.att as f64;
                cmp += l.cmp as f64;
                xc += l.x_cmp;
            }
        }
    }
    println!(
        "  every throw: completion {:.3}, CPOE {:.2} points",
        cmp / att.max(1.0),
        100.0 * (cmp - xc) / att.max(1.0)
    );
}

/// AFM_GAPS=1, lane EG7 (the quarterback off script): dropbacks in and out
/// of the pocket, as FTN charts it (`PlayRecord::out_of_pocket`: he got
/// outside the tackle box with the ball, or scrambled; lane D2), beside
/// real NFL regular seasons 2023-25 (nflverse play-by-play with FTN
/// charting, time to throw from Next Gen Stats participation;
/// `afm/engine-gaps/tools/real_off_script.py.txt`). Real
/// pressure is Next Gen Stats' flag (30% of dropbacks), wider than the
/// engine's (PFR's, 22%), so its rows compare in shape only. The real
/// column is the NFL's at every level.
fn off_script_counts(results: &[afm_engine::game::GameResult]) {
    use afm_engine::game::stats::PlayType as PT;
    let tg = results.len() as f64 * 2.0;
    // Real: share of dropbacks, sack, scramble, throws, throwaways of
    // throws, completion of aimed throws, yards an attempt, air yards of
    // aimed throws, yards a dropback, EPA a dropback; time to throw mean,
    // p10, p50, p90 and the share after 3.94 s.
    const ROWS: [(&str, [f64; 15]); 5] = [
        ("all", [1.0, 0.066, 0.052, 0.882, 0.041, 0.674, 7.05, 7.80, 6.18, 0.035, 2.65, 1.6, 2.5, 3.9, 0.096]),
        (
            "in the pocket",
            [0.812, 0.061, 0.005, 0.933, 0.019, 0.682, 7.18, 7.57, 6.31, 0.039, 2.40, 1.5, 2.3, 3.4, 0.029],
        ),
        (
            "out of the pocket",
            [0.188, 0.087, 0.256, 0.658, 0.175, 0.610, 6.26, 9.47, 5.61, 0.016, 4.18, 2.5, 4.0, 6.1, 0.505],
        ),
        (
            "pressured, in",
            [0.193, 0.257, 0.011, 0.732, 0.062, 0.548, 6.01, 8.31, 2.66, -0.435, 2.75, 1.8, 2.6, 3.7, 0.071],
        ),
        (
            "pressured, out",
            [0.107, 0.152, 0.194, 0.654, 0.262, 0.524, 4.95, 9.83, 3.90, -0.227, 4.58, 2.8, 4.4, 6.5, 0.626],
        ),
    ];
    #[derive(Default)]
    struct Acc {
        db: f64,
        sack: f64,
        scr: f64,
        att: f64,
        away: f64,
        aim: f64,
        comp_aim: f64,
        yds: f64,
        air: f64,
        ydb: f64,
        epa: f64,
        boot: f64,
        ttt: Vec<f64>,
    }
    let mut acc: Vec<Acc> = (0..ROWS.len()).map(|_| Acc::default()).collect();
    for r in results {
        for p in &r.stats.plays {
            if p.nullified || !matches!(p.kind, PT::Pass | PT::Sack | PT::Scramble) {
                continue;
            }
            let out = p.out_of_pocket;
            let mut rows = vec![0, if out { 2 } else { 1 }];
            if p.pressured {
                rows.push(if out { 4 } else { 3 });
            }
            for k in rows {
                let a = &mut acc[k];
                a.db += 1.0;
                a.sack += (p.kind == PT::Sack) as u8 as f64;
                a.scr += (p.kind == PT::Scramble) as u8 as f64;
                a.ydb += p.yards;
                a.epa += p.epa;
                a.boot += p.call.contains("boot") as u8 as f64;
                if p.kind == PT::Pass {
                    a.att += 1.0;
                    a.away += p.throw_away as u8 as f64;
                    a.yds += if p.complete { p.yards } else { 0.0 };
                    if !p.throw_away {
                        a.aim += 1.0;
                        a.comp_aim += p.complete as u8 as f64;
                        a.air += p.air_yards;
                    }
                    a.ttt.push(p.time_to_throw);
                }
            }
        }
    }
    // Sacks: when they come (seconds after the snap) and the passers who
    // slipped a rusher's try (a missed tackle on him) on a throw or a sack.
    let mut sacks: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    let mut slipped = [0.0f64; 2];
    for r in results {
        for p in &r.stats.plays {
            if p.nullified || !matches!(p.kind, PT::Pass | PT::Sack) {
                continue;
            }
            let k = p.out_of_pocket as usize;
            if p.kind == PT::Sack {
                sacks[k].push(p.time_to_throw);
            }
            if p.passer.is_some_and(|q| p.missed_tackles.iter().any(|&(_, by)| by == q)) {
                slipped[k] += 1.0;
            }
        }
    }
    // When the pressure comes (Next Gen Stats: on average 2.9 s after the
    // snap; a quick one inside 2.5 s).
    let mut prs: Vec<f64> = Vec::new();
    for r in results {
        for p in &r.stats.plays {
            if !p.nullified && p.pressured && matches!(p.kind, PT::Pass | PT::Sack | PT::Scramble) {
                prs.push(p.pressure_at as f64);
            }
        }
    }
    prs.sort_by(f64::same_cmp);
    let pq = |x: f64| prs.get(((prs.len().max(1) - 1) as f64 * x) as usize).copied().unwrap_or(0.0);
    println!(
        "  pressure at {:.2} s (real 2.9), p10 {:.2}, p50 {:.2}, p90 {:.2}; inside 2.5 s {:.3}",
        prs.iter().sum::<f64>() / prs.len().max(1) as f64,
        pq(0.1),
        pq(0.5),
        pq(0.9),
        prs.iter().filter(|&&x| x <= 2.5).count() as f64 / prs.len().max(1) as f64
    );
    for (k, name) in ["in the pocket", "out of the pocket"].iter().enumerate() {
        let v = &mut sacks[k];
        v.sort_by(f64::same_cmp);
        let q = |x: f64| v.get(((v.len().max(1) - 1) as f64 * x) as usize).copied().unwrap_or(0.0);
        println!(
            "  sacks {name}: {:.3} a team game, at {:.2} s (p10 {:.2}, p50 {:.2}, p90 {:.2}); passers who slipped a rusher on a throw or sack {:.3} a team game",
            v.len() as f64 / tg,
            v.iter().sum::<f64>() / v.len().max(1) as f64,
            q(0.1),
            q(0.5),
            q(0.9),
            slipped[k] / tg
        );
    }
    let all = acc[0].db.max(1.0);
    println!(
        "\nThe quarterback off script (AFM_GAPS, lane EG7), engine (real NFL 2023-25): {:.2} dropbacks a team game ({:.2}), out of the pocket {:.2} ({:.2})",
        acc[0].db / tg,
        37.27,
        acc[2].db / tg,
        7.00
    );
    println!(
        "  {:>18} {:>13} {:>13} {:>13} {:>13} {:>13} {:>13} {:>11} {:>11} {:>11} {:>13}",
        "", "share", "sack", "scramble", "throws", "throwaways", "comp aimed", "Y/A", "air aimed", "yds/db", "EPA/db"
    );
    for (k, (name, real)) in ROWS.iter().enumerate() {
        let a = &mut acc[k];
        let n = a.db.max(1.0);
        let v = [
            a.db / all,
            a.sack / n,
            a.scr / n,
            a.att / n,
            a.away / a.att.max(1.0),
            a.comp_aim / a.aim.max(1.0),
            a.yds / a.att.max(1.0),
            a.air / a.aim.max(1.0),
            a.ydb / n,
            a.epa / n,
        ];
        let mut line = format!("  {name:>18}");
        for (j, x) in v.iter().enumerate() {
            let w = if (6..9).contains(&j) { 5 } else { 6 };
            line += &format!(" {:>w$.3} ({:>w$.3})", x, real[j], w = w);
        }
        println!("{line}");
        a.ttt.sort_by(f64::same_cmp);
        let q = |x: f64| a.ttt.get(((a.ttt.len().max(1) - 1) as f64 * x) as usize).copied().unwrap_or(0.0);
        let mean = a.ttt.iter().sum::<f64>() / a.ttt.len().max(1) as f64;
        let late = a.ttt.iter().filter(|&&x| x > 3.94).count() as f64 / a.ttt.len().max(1) as f64;
        println!(
            "  {:>18} time to throw {:.2} ({:.2}), p10 {:.2} ({:.2}), p50 {:.2} ({:.2}), p90 {:.2} ({:.2}), after 3.94 s {:.3} ({:.3}); boots {:.3} of these dropbacks",
            "",
            mean,
            real[10],
            q(0.1),
            real[11],
            q(0.5),
            real[12],
            q(0.9),
            real[13],
            late,
            real[14],
            a.boot / n
        );
    }
    // The pocket lane (2026-12-08): the passer's moves against the rush
    // (`scrimmage::POCKET`), a dropback, and how the dropbacks with a move
    // in the pocket and with a break-out ended. Real NFL 2023-24 (nflverse
    // with FTN charting and Next Gen Stats' pressure): pressured passers in
    // the pocket are sacked 0.261, scramble 0.014, throw it away 0.045;
    // pressured and out of it 0.144, 0.200, 0.170.
    let pk: Vec<f64> = afm_engine::game::scrimmage::POCKET
        .iter()
        .map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64)
        .collect();
    let db = pk[15].max(1.0);
    let ended = |b: usize| {
        let n = (pk[b] + pk[b + 1] + pk[b + 2] + pk[b + 3]).max(1.0);
        format!(
            "{:.3} of dropbacks: sack {:.3}, scramble {:.3}, throw {:.3}, throwaway {:.3}",
            n / db,
            pk[b] / n,
            pk[b + 1] / n,
            pk[b + 2] / n,
            pk[b + 3] / n
        )
    };
    println!(
        "  the pocket, a dropback: step-ups {:.3}, slides {:.3}; broke out under the rush {:.3}, spun out of a sack {:.3}; \
         sack tries {:.3}, slipped {:.3} of them; eyes down on a move {:.3}",
        pk[0] / db,
        pk[1] / db,
        pk[2] / db,
        pk[3] / db,
        pk[4] / db,
        pk[5] / pk[4].max(1.0),
        pk[6] / db
    );
    println!("    a move in the pocket, no break-out: {}", ended(7));
    println!("    broke out under the rush or spun out: {}", ended(11));
}

/// AFM_GAPS=1, lane EG6 (the red zone): throws, dropbacks and runs by how
/// far the snap is from the goal line, beside real NFL regular seasons
/// (nflverse play-by-play 2021-25; throws without throwaways and spikes,
/// 2022-25 with FTN's throwaway flag; coverage, rushers, time to throw and
/// pressure from Next Gen Stats participation 2023-25). The real column is
/// the NFL's at every level.
fn red_zone_counts(results: &[afm_engine::game::GameResult], level: Level) {
    use afm_engine::game::stats::PlayType as PT;
    let tg = results.len() as f64 * 2.0;
    const BANDS: [(f64, &str); 5] = [(5.0, "1-5"), (10.0, "6-10"), (15.0, "11-15"), (20.0, "16-20"), (100.0, "21+")];
    // Real per band: throws a team game, completion, TD a throw, INT a
    // throw, air yards, share thrown at or past the goal line.
    const REAL_T: [[f64; 6]; 5] = [
        [0.865, 0.561, 0.480, 0.0255, 2.13, 0.725],
        [0.961, 0.564, 0.295, 0.0239, 4.41, 0.463],
        [1.111, 0.614, 0.165, 0.0232, 5.64, 0.292],
        [1.174, 0.659, 0.111, 0.0266, 6.45, 0.195],
        [27.399, 0.686, 0.015, 0.0233, 8.25, 0.015],
    ];
    // Real per band, dropbacks: sack rate, scramble rate, throwaway share
    // of throws, man coverage, Cover 0, rushers, time to throw, pressure.
    const REAL_D: [[f64; 8]; 5] = [
        [0.0515, 0.0460, 0.0784, 0.751, 0.402, 4.72, 2.64, 0.335],
        [0.0662, 0.0547, 0.0756, 0.554, 0.142, 4.27, 2.70, 0.333],
        [0.0596, 0.0571, 0.0541, 0.473, 0.073, 4.26, 2.61, 0.298],
        [0.0582, 0.0562, 0.0481, 0.435, 0.041, 4.24, 2.52, 0.301],
        [0.0654, 0.0485, 0.0364, 0.379, 0.019, 4.26, 2.66, 0.298],
    ];
    // Real per band, designed runs: yards a carry, TD a carry, and the
    // dropback share of snaps.
    // On first down too (2021-25), and Cover 0's rushers and sacks (2023-25).
    const REAL_R: [[f64; 6]; 5] = [
        [1.06, 0.410, 0.451, 0.311, 5.26, 0.042],
        [2.85, 0.117, 0.561, 0.384, 5.15, 0.069],
        [3.58, 0.056, 0.565, 0.436, 5.22, 0.050],
        [3.96, 0.035, 0.583, 0.455, 5.49, 0.011],
        [4.62, 0.006, 0.618, 0.519, 5.60, 0.076],
    ];
    // Per band: throws, completions, TDs, INTs, air yards, end zone throws,
    // throwaways, dropbacks, sacks, scrambles, man, Cover 0, rushers (and
    // dropbacks with a count), time to throw (and throws with one),
    // pressured, runs, run yards, run TDs, contested throws and their
    // catches, separation, drops, breakups, Cover 0's rushers (and dropbacks
    // with a count), sacks and dropbacks, first-down dropbacks and snaps.
    let mut b = [[0.0f64; 31]; 5];
    // Inside the 20: [man, zone] x [inside the 10, 11-20] x [throws, comp, TD];
    // end zone throws and short of it: [throws, comp, TD].
    let mut mz = [[0.0f64; 3]; 6];
    let mut ez = [[0.0f64; 3]; 2];
    // Targets by the target's route inside the 10 and from 11 to 20:
    // throws, completions, TDs, air yards.
    let mut routes: [std::collections::BTreeMap<&str, [f64; 4]>; 3] = Default::default();
    // Goal-line snaps: third and fourth and goal from the 1 and from the 2
    // (garbage time and overtime out, as `decide_fit` reads them), and
    // two-point tries: [snaps, scores, dropbacks, their scores, Cover 0 and
    // man of the dropbacks, runs against Cover 0, their scores, runs
    // against man, their scores].
    let mut gl = [[0.0f64; 10]; 3];
    // Slants, fades and go routes, and corners: throws and catches inside
    // the 10 and outside the 20 (the goal-line passing lane).
    let mut rg = [[0.0f64; 2]; 6];
    let group = |r: &str| match r {
        "slant" => Some(0),
        "fade" | "go" => Some(1),
        "corner" => Some(2),
        _ => None,
    };
    for r in results {
        for p in &r.stats.plays {
            if p.nullified {
                continue;
            }
            let row = if p.kind == PT::TwoPoint {
                Some(2)
            } else if matches!(p.kind, PT::Run | PT::Pass | PT::Sack | PT::Scramble)
                && matches!(p.down, 3 | 4)
                && p.quarter <= 4
                && p.garbage == [0, 0]
                && p.togo >= p.yardline_100 - 0.01
                && p.togo <= 2.0
            {
                Some(usize::from(p.togo > 1.0))
            } else {
                None
            };
            if let Some(row) = row {
                let g = &mut gl[row];
                let one = |v: bool| f64::from(u8::from(v));
                let score = p.touchdown && !p.defense_td && !p.turnover;
                let dropback = p.passer.is_some() || !p.sackers.is_empty() || p.scramble;
                let zero = p.defense_call.split(',').next() == Some("Cover 0");
                g[0] += 1.0;
                g[1] += one(score);
                if dropback {
                    g[2] += 1.0;
                    g[3] += one(score);
                    g[4] += one(zero);
                    g[5] += one(p.coverage_man);
                } else if zero {
                    g[6] += 1.0;
                    g[7] += one(score);
                } else if p.coverage_man {
                    g[8] += 1.0;
                    g[9] += one(score);
                }
            }
            // nflverse writes the spot in whole yards, so a spot 5.3 out is
            // its 5 (goal-line runs lane: cut at 5.0, the row left out the
            // runs from 5.0 to 5.5 and read main's runs inside the 5 at 0.71
            // a carry where whole yards read 0.85).
            let k = BANDS.iter().position(|x| p.yardline_100.round() <= x.0).unwrap_or(4);
            let x = &mut b[k];
            let one = |v: bool| f64::from(u8::from(v));
            match p.kind {
                PT::Pass | PT::Sack | PT::Scramble => {
                    x[7] += 1.0;
                    x[8] += one(p.kind == PT::Sack);
                    x[9] += one(p.kind == PT::Scramble);
                    x[10] += one(p.coverage_man);
                    let zero = p.defense_call.split(',').next() == Some("Cover 0");
                    x[11] += one(zero);
                    if zero {
                        x[27] += one(p.kind == PT::Sack);
                        x[28] += 1.0;
                        if p.rushed != 0 {
                            x[25] += f64::from(p.rushed.count_ones());
                            x[26] += 1.0;
                        }
                    }
                    if p.down == 1 {
                        x[29] += 1.0;
                        x[30] += 1.0;
                    }
                    if p.rushed != 0 {
                        x[12] += f64::from(p.rushed.count_ones());
                        x[13] += 1.0;
                    }
                    x[16] += one(p.pressured);
                    if p.kind == PT::Pass {
                        x[6] += one(p.throw_away);
                        if p.time_to_throw > 0.0 {
                            x[14] += p.time_to_throw;
                            x[15] += 1.0;
                        }
                        if !p.throw_away {
                            x[0] += 1.0;
                            x[1] += one(p.complete);
                            x[2] += one(p.complete && p.touchdown);
                            x[3] += one(p.interception);
                            // Contested (under a yard of separation at the
                            // throw's end) and its catches; separation summed.
                            let tight = p.separation < 1.0;
                            x[20] += one(tight);
                            x[21] += one(tight && p.complete);
                            x[22] += p.separation;
                            x[23] += one(p.drop);
                            x[24] += one(p.pbu.is_some());
                            // nflverse measures air yards to the goal line at most.
                            x[4] += p.air_yards.min(p.yardline_100);
                            let at_goal = p.air_yards >= p.yardline_100;
                            x[5] += one(at_goal);
                            if let Some(g) = group(p.route)
                                && (p.yardline_100 <= 10.0 || p.yardline_100 > 20.0)
                            {
                                let t = &mut rg[2 * g + usize::from(p.yardline_100 > 20.0)];
                                t[0] += 1.0;
                                t[1] += one(p.complete);
                            }
                            if p.yardline_100 > 20.0 {
                                let m = &mut mz[4 + usize::from(!p.coverage_man)];
                                m[0] += 1.0;
                                m[1] += one(p.complete);
                                m[2] += one(p.complete && p.touchdown);
                            } else {
                                let m = &mut mz[usize::from(!p.coverage_man) * 2 + usize::from(p.yardline_100 > 10.0)];
                                let e = &mut ez[usize::from(!at_goal)];
                                for t in [m, e] {
                                    t[0] += 1.0;
                                    t[1] += one(p.complete);
                                    t[2] += one(p.complete && p.touchdown);
                                }
                                let name: &str = p.route;
                                let name = if name == "out" && p.air_yards >= 8.0 { "out 8+" } else { name };
                                let ks: &[usize] = if p.yardline_100 <= 10.0 && p.coverage_man {
                                    &[0, 2]
                                } else if p.yardline_100 <= 10.0 {
                                    &[0]
                                } else {
                                    &[1]
                                };
                                for &k in ks {
                                    let t = routes[k].entry(name).or_default();
                                    t[0] += 1.0;
                                    t[1] += one(p.complete);
                                    t[2] += one(p.complete && p.touchdown);
                                    t[3] += p.air_yards.min(p.yardline_100);
                                }
                            }
                        }
                    }
                }
                // nflverse keeps kneels out of its runs (`qb_kneel`), so
                // they stay out here (goal-line runs lane).
                PT::Run if !p.call.contains("kneel") => {
                    x[17] += 1.0;
                    x[30] += one(p.down == 1);
                    x[18] += p.yards;
                    x[19] += one(p.touchdown);
                }
                _ => {}
            }
        }
    }
    let d = |a: f64, b: f64| a / b.max(1.0);
    println!(
        "\nThe red zone (AFM_GAPS, lane EG6) by yards to the goal, engine (real NFL 2021-25){}",
        if level == Level::NFL { "" } else { "; the real column is the NFL's" }
    );
    println!(
        "  throws (no throwaways): a team game, completion, TD a throw, INT a throw, air yards, at or past the goal line"
    );
    for (k, (_, name)) in BANDS.iter().enumerate() {
        let (x, r) = (&b[k], &REAL_T[k]);
        println!(
            "    {name:>5}: {:.3} ({:.3})  {:.3} ({:.3})  {:.3} ({:.3})  {:.4} ({:.4})  {:.2} ({:.2})  {:.3} ({:.3})",
            x[0] / tg,
            r[0],
            d(x[1], x[0]),
            r[1],
            d(x[2], x[0]),
            r[2],
            d(x[3], x[0]),
            r[3],
            d(x[4], x[0]),
            r[4],
            d(x[5], x[0]),
            r[5]
        );
    }
    // Real contested share of throws (FTN charting 2022-25): 22.7%, 20.0%,
    // 17.1%, 15.7%, 13.4%.
    const REAL_C: [f64; 5] = [0.227, 0.200, 0.171, 0.157, 0.134];
    println!(
        "  throws under a yard of separation (FTN's contested share), their catch rate, the rest's, mean separation, drops, breakups"
    );
    for (k, (_, name)) in BANDS.iter().enumerate() {
        let x = &b[k];
        println!(
            "    {name:>5}: {:.3} ({:.3})  {:.3}  {:.3}  {:.2}  {:.3}  {:.3}",
            d(x[20], x[0]),
            REAL_C[k],
            d(x[21], x[20]),
            d(x[1] - x[21], x[0] - x[20]),
            d(x[22], x[0]),
            d(x[23], x[0]),
            d(x[24], x[0])
        );
    }
    println!("  dropbacks: sacks, scrambles, throwaways of throws, man, Cover 0, rushers, time to throw, pressured");
    for (k, (_, name)) in BANDS.iter().enumerate() {
        let (x, r) = (&b[k], &REAL_D[k]);
        println!(
            "    {name:>5}: {:.4} ({:.4})  {:.4} ({:.4})  {:.4} ({:.4})  {:.3} ({:.3})  {:.3} ({:.3})  {:.2} ({:.2})  {:.2} ({:.2})  {:.3} ({:.3})",
            d(x[8], x[7]),
            r[0],
            d(x[9], x[7]),
            r[1],
            d(x[6], x[0] + x[6]),
            r[2],
            d(x[10], x[7]),
            r[3],
            d(x[11], x[7]),
            r[4],
            d(x[12], x[13]),
            r[5],
            d(x[14], x[15]),
            r[6],
            d(x[16], x[7]),
            r[7]
        );
    }
    println!(
        "  designed runs: yards a carry, TD a carry; dropbacks of snaps, on first down; Cover 0's rushers and sacks"
    );
    for (k, (_, name)) in BANDS.iter().enumerate() {
        let (x, r) = (&b[k], &REAL_R[k]);
        println!(
            "    {name:>5}: {:.2} ({:.2})  {:.3} ({:.3})  {:.3} ({:.3})  {:.3} ({:.3})  {:.2} ({:.2})  {:.3} ({:.3})",
            d(x[18], x[17]),
            r[0],
            d(x[19], x[17]),
            r[1],
            d(x[7], x[7] + x[17]),
            r[2],
            d(x[29], x[30]),
            r[3],
            d(x[25], x[26]),
            r[4],
            d(x[27], x[28]),
            r[5]
        );
    }
    // Real inside the 20 (no throwaways, 2023-25 for coverage, 2022-25 for
    // the end zone): [man, zone] x [inside the 10, 11-20] completion and TD
    // a throw; at or past the goal line and short of it.
    const REAL_MZ: [[f64; 2]; 6] =
        [[0.540, 0.409], [0.602, 0.160], [0.613, 0.347], [0.682, 0.124], [0.619, 0.020], [0.729, 0.013]];
    const REAL_EZ: [[f64; 2]; 2] = [[0.418, 0.418], [0.725, 0.134]];
    println!("  by coverage, completion and TD a throw:");
    for (k, name) in ["man, inside the 10", "man, 11-20", "zone, inside the 10", "zone, 11-20", "man, 21+", "zone, 21+"]
        .iter()
        .enumerate()
    {
        let (x, r) = (&mz[k], &REAL_MZ[k]);
        println!(
            "    {name:>19}: {:.3} ({:.3})  {:.3} ({:.3})  n {:.0}",
            d(x[1], x[0]),
            r[0],
            d(x[2], x[0]),
            r[1],
            x[0]
        );
    }
    // Real targets by route (NGS, 2023-25, no throwaways): inside the 10
    // quick out 23.7% (65.6% caught, 40.0% TDs), corner 10.9% (41.5%,
    // 41.2%), drag 10.5% (62.4%, 37.0%), slant 9.8% (58.3%, 45.2%), hitch
    // and curl 8.5% (58.6%, 37.8%), in and dig 7.4% (49.8%, 44.7%), go 6.8%
    // (31.5%, 31.5%), screen 6.1% (85.0%, 22.8%), deep out 5.9% (42.5%,
    // 40.8%), post 5.1% (50.7%, 50.0%), swing 2.3%; from 11 to 20 quick out
    // 18.2% (78.5%), screen 13.9% (90.2%), hitch and curl 11.7% (73.1%), go
    // 10.1% (32.5%), drag 7.5% (71.7%), slant 6.6% (68.0%), dig 6.3%
    // (54.9%), corner 6.2% (37.9%), post 6.0% (48.0%), deep out 4.7%
    // (40.1%), swing 4.1% (86.4%).
    for (k, name) in ["inside the 10", "11-20", "inside the 10 in man"].iter().enumerate() {
        let n: f64 = routes[k].values().map(|x| x[0]).sum();
        let mut v: Vec<_> = routes[k].iter().collect();
        v.sort_by(|a, b| b.1[0].same_cmp(&a.1[0]));
        let line: Vec<String> = v
            .iter()
            .take(12)
            .map(|(r, x)| {
                format!(
                    "{r} {:.1}% ({:.1}%, {:.1}%, air {:.1})",
                    100.0 * x[0] / n,
                    100.0 * d(x[1], x[0]),
                    100.0 * d(x[2], x[0]),
                    d(x[3], x[0])
                )
            })
            .collect();
        println!("  targets by route {name} (share, caught, TDs): {}", line.join("; "));
    }
    // Real (nflverse participation 2023-25 with FTN's throwaways out): NGS
    // slants caught 58.5% inside the 10 and 68.5% outside the 20, go routes
    // (the fade near the goal) 31.8% and 36.2%, corners 41.6% and 47.9%.
    // In percent (31.8 as a share reads as 1/π to clippy).
    const REAL_RG: [[f64; 2]; 3] = [[58.5, 68.5], [31.8, 36.2], [41.6, 47.9]];
    let line: Vec<String> = ["slant", "fade and go", "corner"]
        .iter()
        .enumerate()
        .map(|(g, name)| {
            let (a, b) = (&rg[2 * g], &rg[2 * g + 1]);
            format!(
                "{name} {:.3} ({:.3}) and {:.3} ({:.3}), n {:.0}",
                d(a[1], a[0]),
                REAL_RG[g][0] / 100.0,
                d(b[1], b[0]),
                REAL_RG[g][1] / 100.0,
                a[0]
            )
        })
        .collect();
    println!("  caught inside the 10 and outside the 20: {}", line.join("; "));
    let all = ez[0][0] + ez[1][0];
    for (k, name) in ["at the goal line or past", "short of the goal line"].iter().enumerate() {
        let (x, r) = (&ez[k], &REAL_EZ[k]);
        println!(
            "    {name:>24}: {:.3} ({:.3})  {:.3} ({:.3})  {:.3} of red zone throws",
            d(x[1], x[0]),
            r[0],
            d(x[2], x[0]),
            r[1],
            d(x[0], all)
        );
    }
    // Real (2021-25, garbage time and overtime out for the downs): scored,
    // dropbacks of snaps, their scores, the runs' scores; Cover 0 and man of
    // the dropbacks (2023-25; from the 1 and the 2 together).
    const REAL_GL: [[f64; 6]; 3] = [
        [0.556, 0.347, 0.533, 0.567, 0.500, 0.795],
        [0.445, 0.744, 0.418, 0.525, 0.500, 0.795],
        [0.475, 0.716, 0.440, 0.564, 0.348, 0.678],
    ];
    println!(
        "  goal line: scored, dropbacks of snaps, their scores, the runs' scores; Cover 0 and man of the dropbacks; runs against Cover 0 and against man (share of runs, scored)"
    );
    for (k, name) in
        ["3rd/4th and goal from the 1", "3rd/4th and goal from the 2", "two-point tries"].iter().enumerate()
    {
        let (x, r) = (&gl[k], &REAL_GL[k]);
        let runs = x[0] - x[2];
        println!(
            "    {name:>27}: n {:.0}  {:.3} ({:.3})  {:.3} ({:.3})  {:.3} ({:.3})  {:.3} ({:.3})  {:.3} ({:.3})  {:.3} ({:.3})  v Cover 0 {:.3} {:.3}  v man {:.3} {:.3}",
            x[0],
            d(x[1], x[0]),
            r[0],
            d(x[2], x[0]),
            r[1],
            d(x[3], x[2]),
            r[2],
            d(x[1] - x[3], runs),
            r[3],
            d(x[4], x[2]),
            r[4],
            d(x[5], x[2]),
            r[5],
            d(x[6], runs),
            d(x[7], x[6]),
            d(x[8], runs),
            d(x[9], x[8])
        );
    }
}

/// AFM_GAPS=1, goal-line runs: designed runs by yards to the goal, each
/// beside real NFL regular seasons (nflverse play-by-play 2021-25, no
/// two-point tries; the box and the carrier's spot from nflverse
/// participation data 2023-25): carries, yards, touchdowns, losses and no
/// gains, then inside the 5 by the carrier, the defense's call, the box,
/// the package, the run and who made the first tackle.
fn goal_line_runs(
    results: &[afm_engine::game::GameResult],
    pos_of: &std::collections::HashMap<u32, afm_engine::positions::Position>,
    level: Level,
) {
    use afm_engine::game::stats::PlayType as PT;
    use afm_engine::positions::Position as P;
    use std::collections::BTreeMap;
    let tg = results.len() as f64 * 2.0;
    // Real by yards to the goal (1 to 10): carries a team game, yards a
    // carry, touchdowns, losses and no gains a carry. The NFL's designed
    // runs (nflverse 2021-25), and FBS against FBS (cfbfastR 2022-24, whose
    // runs keep the quarterbacks' scrambles), read at every college level and
    // in high school.
    const REAL_NFL: [[f64; 5]; 10] = [
        [0.476, 0.31, 0.570, 0.139, 0.291],
        [0.222, 0.86, 0.446, 0.146, 0.146],
        [0.204, 1.26, 0.346, 0.164, 0.130],
        [0.203, 1.77, 0.259, 0.130, 0.121],
        [0.200, 2.15, 0.208, 0.123, 0.118],
        [0.189, 2.52, 0.158, 0.101, 0.076],
        [0.196, 2.78, 0.158, 0.111, 0.107],
        [0.189, 2.80, 0.103, 0.123, 0.088],
        [0.196, 2.87, 0.071, 0.118, 0.090],
        [0.157, 3.37, 0.093, 0.086, 0.112],
    ];
    const REAL_FBS: [[f64; 5]; 10] = [
        [0.571, 0.55, 0.644, 0.072, 0.262],
        [0.356, 1.12, 0.516, 0.104, 0.114],
        [0.291, 1.55, 0.392, 0.100, 0.103],
        [0.273, 2.03, 0.314, 0.102, 0.099],
        [0.275, 2.41, 0.289, 0.101, 0.120],
        [0.240, 2.79, 0.223, 0.096, 0.076],
        [0.253, 3.17, 0.202, 0.102, 0.060],
        [0.260, 3.31, 0.163, 0.089, 0.086],
        [0.268, 3.62, 0.154, 0.090, 0.089],
        [0.282, 3.70, 0.129, 0.090, 0.099],
    ];
    let nfl = level == Level::NFL;
    let (real, bands, source) = if nfl {
        (&REAL_NFL, [[1.304, 1.06, 0.410, 0.140, 0.188], [0.927, 2.85, 0.117, 0.109, 0.094]], "NFL 2021-25")
    } else {
        (&REAL_FBS, [[1.777, 1.38, 0.469, 0.092, 0.158], [1.303, 3.34, 0.172, 0.093, 0.083]], "FBS 2022-24")
    };
    // [carries, yards, touchdowns, losses, no gains, loss yards]
    let mut by = [[0.0f64; 6]; 10];
    let mut groups: BTreeMap<String, [f64; 6]> = BTreeMap::new();
    let one = |v: bool| f64::from(u8::from(v));
    for r in results {
        for p in &r.stats.plays {
            if p.nullified || p.kind != PT::Run || p.call.contains("kneel") || p.yardline_100 > 10.0 {
                continue;
            }
            let yl = p.yardline_100.round().clamp(1.0, 10.0) as usize;
            let y = p.yards.round();
            let td = p.touchdown && !p.defense_td && !p.turnover;
            let row = [1.0, p.yards, one(td), one(y < 0.0), one(y == 0.0), if y < 0.0 { p.yards } else { 0.0 }];
            for (a, b) in by[yl - 1].iter_mut().zip(row) {
                *a += b;
            }
            if yl > 5 {
                continue;
            }
            let mut add = |k: String| {
                let e = groups.entry(k).or_default();
                for (a, b) in e.iter_mut().zip(row) {
                    *a += b;
                }
            };
            let carrier = match p.carrier.and_then(|c| pos_of.get(&c)) {
                Some(P::QB) => "QB",
                Some(P::RB) => "RB",
                Some(P::TE) => "TE",
                Some(P::WR) => "WR",
                _ => "other",
            };
            add(format!("a carrier {carrier}"));
            let cov = p.defense_call.split(',').next().unwrap_or("");
            let cov = if cov == "Cover 0" {
                "Cover 0"
            } else if p.coverage_man {
                "other man"
            } else {
                "zone"
            };
            add(format!("b call {cov}"));
            add(format!("c box {:>2}", p.box_count.min(11)));
            add(format!("d package {}", ["?", "base", "nickel", "dime", "goal line"][p.dpers.min(4) as usize]));
            let concept = afm_engine::game::playbook::RUN_CONCEPTS
                .iter()
                .map(|c| c.name())
                .filter(|n| p.call.contains(n))
                .max_by_key(|n| n.len())
                .unwrap_or("other");
            add(format!("e run {concept}"));
            add(format!("f personnel {}", p.personnel));
            if !td {
                let slot = p
                    .tacklers
                    .first()
                    .and_then(|t| p.on_field[1].iter().position(|x| x == t))
                    .and_then(|k| p.roles[1].get(k).copied());
                let name = match slot {
                    Some(0 | 1) => "DE",
                    Some(2..=4) => "DT",
                    Some(5..=7) => "LB",
                    Some(8 | 9) => "CB",
                    Some(10 | 11) => "NB",
                    Some(12) => "FS",
                    Some(13) => "SS",
                    _ => "none",
                };
                add(format!("g stopped by {name}{}", if y < 0.0 { " (loss)" } else { "" }));
            }
        }
    }
    let d = |a: f64, b: f64| a / b.max(1.0);
    println!(
        "\nGoal-line runs (AFM_GAPS) by yards to the goal: carries a team game, yards a carry, TD, loss, no gain a carry, a loss's yards; real {source} in brackets"
    );
    let line = |name: &str, x: &[f64; 6], r: Option<&[f64; 5]>| {
        let rr = |k: usize| r.map(|r| format!(" ({:.3})", r[k])).unwrap_or_default();
        println!(
            "  {name:>14}: {:.4}{}  {:.2}{}  {:.3}{}  {:.3}{}  {:.3}{}  {:.2}",
            x[0] / tg,
            rr(0),
            d(x[1], x[0]),
            rr(1),
            d(x[2], x[0]),
            rr(2),
            d(x[3], x[0]),
            rr(3),
            d(x[4], x[0]),
            rr(4),
            d(x[5], x[3])
        );
    };
    let sum = |a: usize, b: usize| {
        let mut t = [0.0f64; 6];
        for x in &by[a..b] {
            for (u, v) in t.iter_mut().zip(x) {
                *u += v;
            }
        }
        t
    };
    line("1-5", &sum(0, 5), Some(&bands[0]));
    line("6-10", &sum(5, 10), Some(&bands[1]));
    for (k, x) in by.iter().enumerate() {
        line(&format!("from the {}", k + 1), x, Some(&real[k]));
    }
    let all = sum(0, 5)[0];
    println!("  inside the 5: share of carries, yards a carry, TD, loss, no gain, a loss's yards");
    for (k, x) in &groups {
        if x[0] / all < 0.005 {
            continue;
        }
        println!(
            "    {:>34}: {:.3}  {:.2}  {:.3}  {:.3}  {:.3}  {:.2}",
            &k[2..],
            x[0] / all,
            d(x[1], x[0]),
            d(x[2], x[0]),
            d(x[3], x[0]),
            d(x[4], x[0]),
            d(x[5], x[3])
        );
    }
    if nfl {
        println!(
            "  real NFL inside the 5 (2023-25): carrier QB 0.138 (0.75, TD 0.518, loss 0.097), RB 0.831 (1.06, 0.386, 0.156); box 6 0.212 (1.40, 0.362), 7 0.358 (0.98, 0.396), 8 0.202 (1.03, 0.428), 9 0.112 (0.67, 0.405), 10 0.071 (0.44, 0.448), 11 0.035 (0.82, 0.539); first tackler of the carries: DT 0.145 (a loss 0.034), LB 0.131 (0.030), DE 0.096 (0.028), S 0.087 (0.019), OLB 0.084 (0.024), CB 0.043 (0.013)"
        );
    }
}

/// AFM_RUNDIAG=1, scheme-fit lane SF9: the backs' designed runs by how far
/// they go and who ends them (item 9), and short yardage (item 8). The run
/// lengths sit beside the level's own real curve (`real_key`: `nfl`, `fbs`
/// or `fcs` in `data/real-world/run_lengths.json`; none for the levels with
/// no real play-by-play); every other real column is nflverse's NFL 2024
/// (regular season, designed runs without a flag, the first tackler by his
/// PFF role) and says "real NFL" at any other level. Engine yards are
/// rounded to the nearest yard, as spots are.
fn sf9_diag(
    results: &[afm_engine::game::GameResult],
    pos_of: &std::collections::HashMap<u32, afm_engine::positions::Position>,
    real_key: Option<&str>,
) {
    use afm_engine::positions::Position as P;
    // "real" where the column is this level's own, "real NFL" where it is
    // the NFL's read beside another level's runs.
    let tag = if real_key == Some("nfl") { "real" } else { "real NFL" };
    let mut backs: Vec<&afm_engine::game::stats::PlayRecord> = Vec::new();
    let mut qbs: Vec<&afm_engine::game::stats::PlayRecord> = Vec::new();
    for r in results {
        for p in r.stats.plays.iter() {
            if p.nullified
                || p.kind != PlayType::Run
                || p.scramble
                || p.call.contains("kneel")
                || !p.penalties.is_empty()
            {
                continue;
            }
            match p.carrier.and_then(|c| pos_of.get(&c)) {
                Some(P::RB) => backs.push(p),
                Some(P::QB) => qbs.push(p),
                _ => {}
            }
        }
    }
    let n = backs.len().max(1) as f64;
    let gained = |p: &afm_engine::game::stats::PlayRecord| p.yards.round();
    let ge = |k: f64| backs.iter().filter(|p| gained(p) >= k).count() as f64;
    let lengths: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/run_lengths.json")).unwrap();
    let ks: Vec<f64> = lengths["k"].as_array().unwrap().iter().map(|k| k.as_f64().unwrap()).collect();
    let ypc = backs.iter().map(|p| p.yards).sum::<f64>() / n;
    match real_key.map(|key| &lengths[key]) {
        Some(real) => {
            let cells: Vec<String> = ks
                .iter()
                .zip(real["ge"].as_array().unwrap())
                .map(|(&k, r)| format!("{k}:{:.4}({})", ge(k) / n, r.as_f64().unwrap()))
                .collect();
            println!(
                "  SF9 backs' designed runs {:.0}, ypc {ypc:.2} (real {}), gaining k or more (real {}): {}",
                n,
                real["ypc"].as_f64().unwrap(),
                real["source"].as_str().unwrap(),
                cells.join(" ")
            );
            println!(
                "  SF9 20+ of 10+ {:.3} (real {}), 40+ of 20+ {:.3} (real {})",
                ge(20.0) / ge(10.0).max(1.0),
                real["ge20_of_ge10"].as_f64().unwrap(),
                ge(40.0) / ge(20.0).max(1.0),
                real["ge40_of_ge20"].as_f64().unwrap()
            );
        }
        None => {
            let cells: Vec<String> = ks.iter().map(|&k| format!("{k}:{:.4}", ge(k) / n)).collect();
            println!(
                "  SF9 backs' designed runs {:.0}, ypc {ypc:.2}, gaining k or more (no real curve at this level): {}",
                n,
                cells.join(" ")
            );
            println!(
                "  SF9 20+ of 10+ {:.3}, 40+ of 20+ {:.3} (no real curve at this level)",
                ge(20.0) / ge(10.0).max(1.0),
                ge(40.0) / ge(20.0).max(1.0)
            );
        }
    }
    // Wide of the tackles (crossed more than 4 yards from the ball, as the
    // run rows above) and inside, against nflverse 2024's end gap and the
    // others (guard, tackle, middle).
    for (wide, name, real) in
        [(true, "wide", "ypc 4.72 10+ 0.135 20+ 0.0369"), (false, "inside", "ypc 4.26 10+ 0.096 20+ 0.0193")]
    {
        let out = |p: &afm_engine::game::stats::PlayRecord| match p.tend.cross {
            Some((dy, _)) => dy.abs() > 4.0,
            None => matches!(afm_engine::world::tally::expect::run_gap(&p.call), 0 | 4),
        };
        let v: Vec<_> = backs.iter().filter(|p| out(p) == wide).collect();
        let m = v.len().max(1) as f64;
        println!(
            "  SF9 {name}: {} runs, ypc {:.2} 10+ {:.3} 20+ {:.4} | {tag} {real}",
            v.len(),
            v.iter().map(|p| p.yards).sum::<f64>() / m,
            v.iter().filter(|p| gained(p) >= 10.0).count() as f64 / m,
            v.iter().filter(|p| gained(p) >= 20.0).count() as f64 / m
        );
        let cells: Vec<String> = [1.0, 3.0, 5.0, 8.0, 10.0, 15.0, 20.0, 30.0]
            .iter()
            .map(|&k| format!("{k}:{:.3}", v.iter().filter(|p| gained(p) >= k).count() as f64 / m))
            .collect();
        println!("  SF9 {name} gaining k or more: {}", cells.join(" "));
    }
    // Who ends them: the first tackler's group, out of bounds with nobody on
    // him, a touchdown (real 2024 by run length below). The real side groups
    // each tackler by his PFF role (`players.parquet`, `pff_position`: DI,
    // ED, LB, CB, S), as the engine's positions are roles; the depth chart's
    // listing put every DE and OLB at edge, where 35% of listed OLBs' run
    // tackles are off-ball linebackers' and 31% of listed DEs' interior
    // linemen's (corrected 2026-12-07; `afm/item3-lb-fill-edges/` in the
    // project folder, `real_pff4.py`).
    let group = |p: &afm_engine::game::stats::PlayRecord| -> &'static str {
        if p.touchdown {
            return "td";
        }
        match p.tacklers.first().and_then(|t| pos_of.get(t)) {
            Some(P::DT) => "DT",
            Some(P::EDGE) => "EDGE",
            Some(P::LB) => "LB",
            Some(P::CB) => "CB",
            Some(P::S) => "S",
            Some(_) => "other",
            None if p.out_of_bounds => "oob",
            None => "none",
        }
    };
    let bins: [(f64, f64, &str, &str); 5] = [
        (-99.0, 1.0, "0-", "DT .271 EDGE .241 LB .279 CB .086 S .109 td .000"),
        (1.0, 5.0, "1-4", "DT .280 EDGE .194 LB .281 CB .075 S .121 td .041"),
        (5.0, 10.0, "5-9", "DT .163 EDGE .129 LB .302 CB .136 S .241 td .021"),
        (10.0, 20.0, "10-19", "DT .042 EDGE .048 LB .181 CB .200 S .486 td .035"),
        (20.0, 999.0, "20+", "DT .000 EDGE .046 LB .081 CB .243 S .394 td .216"),
    ];
    let mut c = std::collections::BTreeMap::<&str, f64>::new();
    for p in &backs {
        *c.entry(group(p)).or_default() += 1.0;
    }
    let cells: Vec<String> = ["DT", "EDGE", "LB", "CB", "S", "td"]
        .iter()
        .map(|k| format!("{k} {:.3}", c.get(k).copied().unwrap_or(0.0) / n))
        .collect();
    println!("  SF9   all runs ended by {} | {tag} DT .224 EDGE .171 LB .273 CB .106 S .184 td .032", cells.join(" "));
    for (lo, hi, name, real) in bins {
        let v: Vec<_> = backs.iter().filter(|p| (lo..hi).contains(&gained(p))).collect();
        let m = v.len().max(1) as f64;
        let mut c = std::collections::BTreeMap::<&str, f64>::new();
        for p in &v {
            *c.entry(group(p)).or_default() += 1.0;
        }
        let oob = v.iter().filter(|p| p.out_of_bounds).count() as f64 / m;
        let cells: Vec<String> = ["DT", "EDGE", "LB", "CB", "S", "oob", "td", "none"]
            .iter()
            .map(|k| format!("{k} {:.3}", c.get(k).copied().unwrap_or(0.0) / m))
            .collect();
        println!(
            "  SF9 {name:>5} {:.4} of runs, out of bounds {oob:.3}, ended by {} | {tag} {real}",
            v.len() as f64 / n,
            cells.join(" ")
        );
    }
    println!("  SF9 {tag} 10-19 out of bounds 0.123, 20+ 0.290");
    // Missed tackles by the missing man's group, a run, and as a share of
    // his group's tries (its misses over its misses and first tackles).
    for (lo, hi, name) in [(-99.0, 5.0, "0-4"), (5.0, 10.0, "5-9"), (10.0, 999.0, "10+"), (-99.0, 999.0, "all")] {
        let v: Vec<_> = backs.iter().filter(|p| (lo..hi).contains(&gained(p))).collect();
        let m = v.len().max(1) as f64;
        let mut miss = std::collections::BTreeMap::<&str, f64>::new();
        let mut tk = std::collections::BTreeMap::<&str, f64>::new();
        for p in &v {
            for (d, _) in &p.missed_tackles {
                let g = match pos_of.get(d) {
                    Some(P::DT) => "DT",
                    Some(P::EDGE) => "EDGE",
                    Some(P::LB) => "LB",
                    Some(P::CB) => "CB",
                    Some(P::S) => "S",
                    _ => "other",
                };
                *miss.entry(g).or_default() += 1.0;
            }
            *tk.entry(group(p)).or_default() += 1.0;
        }
        let cells: Vec<String> = ["DT", "EDGE", "LB", "CB", "S"]
            .iter()
            .map(|k| {
                let a = miss.get(k).copied().unwrap_or(0.0);
                let b = tk.get(k).copied().unwrap_or(0.0);
                format!("{k} {:.3}/{:.2}", a / m, a / (a + b).max(1.0))
            })
            .collect();
        println!("  SF9 missed tackles on {name:>4} runs, a run / of the group's tries: {}", cells.join(" "));
    }
    // Short yardage: third and fourth down, two or less to go, the distance
    // rounded to the yard as real spots are (the audit's `fit_check` rows
    // read 2.0 or less).
    let conv = |v: &[&&afm_engine::game::stats::PlayRecord]| {
        v.iter().filter(|p| p.first_down || p.touchdown).count() as f64 / v.len().max(1) as f64
    };
    let sy: Vec<_> = backs.iter().filter(|p| p.down >= 3 && p.togo < 2.5).collect();
    println!("  SF9 short yardage, backs: {} runs, converted {:.3} ({tag} 0.669)", sy.len(), conv(&sy));
    for (tg, real_c, real_h) in [
        (1.0, 0.691, "-1-:.101 0:.210 1:.122 2:.180 3:.112 4-5:.108 6+:.167"),
        (2.0, 0.608, "-1-:.078 0:.093 1:.222 2:.077 3:.124 4-5:.175 6+:.232"),
    ] {
        let v: Vec<_> = sy.iter().copied().filter(|p| p.togo.round().max(1.0) == tg).collect();
        let m = v.len().max(1) as f64;
        let h = |lo: f64, hi: f64| v.iter().filter(|p| (lo..hi).contains(&gained(p))).count() as f64 / m;
        println!(
            "  SF9   to go {tg}: {} runs, converted {:.3} ({tag} {real_c}) | gain -1-:{:.3} 0:{:.3} 1:{:.3} 2:{:.3} 3:{:.3} 4-5:{:.3} 6+:{:.3} | {tag} {real_h}",
            v.len(),
            conv(&v),
            h(-99.0, 0.0),
            h(0.0, 1.0),
            h(1.0, 2.0),
            h(2.0, 3.0),
            h(3.0, 4.0),
            h(4.0, 6.0),
            h(6.0, 999.0)
        );
    }
    let cells: Vec<String> =
        [(0u8, 5u8, ".043/.719"), (6, 6, ".369/.682"), (7, 7, ".375/.694"), (8, 8, ".144/.620"), (9, 99, ".069/.537")]
            .iter()
            .map(|&(lo, hi, real)| {
                let v: Vec<_> = sy.iter().copied().filter(|p| (lo..=hi).contains(&p.box_count)).collect();
                format!(
                    "{}:{:.3}/{:.3}({real})",
                    if hi == 99 { 9 } else { hi },
                    v.len() as f64 / sy.len().max(1) as f64,
                    conv(&v)
                )
            })
            .collect();
    println!("  SF9   by the box, share/converted ({tag} in brackets): {}", cells.join(" "));
    let cells: Vec<String> = [
        (50.0, 100.0, "own half", 0.683),
        (20.0, 50.0, "their 50-20", 0.690),
        (4.0, 20.0, "their 20-4", 0.611),
        (0.0, 4.0, "inside 3", 0.644),
    ]
    .iter()
    .map(|&(lo, hi, name, real)| {
        let v: Vec<_> = sy.iter().copied().filter(|p| (lo..hi).contains(&p.yardline_100)).collect();
        format!("{name} {:.3}/{}({real})", conv(&v), v.len())
    })
    .collect();
    println!("  SF9   by the field, converted/runs ({tag} in brackets): {}", cells.join(" "));
    // Who ends them, short yardage against every other run (real 2024).
    for (name, short, real) in [
        ("short", true, "CB .111@5.27 DT .193@2.10 EDGE .159@1.95 LB .285@2.02 S .184@6.18 td .062"),
        ("other", false, "CB .105@6.58 DT .226@2.49 EDGE .172@2.65 LB .273@3.76 S .184@7.25 td .030"),
    ] {
        let v: Vec<_> = backs.iter().filter(|p| (p.down >= 3 && p.togo < 2.5) == short).collect();
        let m = v.len().max(1) as f64;
        let cells: Vec<String> = ["CB", "DT", "EDGE", "LB", "S", "oob", "td"]
            .iter()
            .map(|k| {
                let w: Vec<f64> = v.iter().filter(|p| group(p) == *k).map(|p| gained(p)).collect();
                format!("{k} {:.3}@{:.2}", w.len() as f64 / m, w.iter().sum::<f64>() / w.len().max(1) as f64)
            })
            .collect();
        println!("  SF9   ended by, {name}: {} | {tag} {real}", cells.join(" "));
    }
    let ybc = |v: &[&&afm_engine::game::stats::PlayRecord]| {
        v.iter().map(|p| p.before_contact).sum::<f64>() / v.len().max(1) as f64
    };
    let all: Vec<_> = backs.iter().collect();
    println!("  SF9   yards before contact: short yardage {:.2}, all runs {:.2}", ybc(&sy), ybc(&all));
    let qsy: Vec<_> = qbs.iter().filter(|p| p.down >= 3 && p.togo < 2.5).collect();
    let sneaks: Vec<_> = qsy.iter().copied().filter(|p| p.call.contains("sneak")).collect();
    let other: Vec<_> = qsy.iter().copied().filter(|p| !p.call.contains("sneak")).collect();
    println!(
        "  SF9 short yardage, quarterbacks: {} runs, converted {:.3} ({tag} 0.827); sneaks {} at {:.3} ({tag} 0.852), other {} at {:.3} ({tag} 0.757)",
        qsy.len(),
        conv(&qsy),
        sneaks.len(),
        conv(&sneaks),
        other.len(),
        conv(&other)
    );
    // Wide runs and inside runs (as above) by length: share, out of bounds
    // and who ends them, against nflverse 2024's end-gap runs and the others.
    let wide_of = |p: &afm_engine::game::stats::PlayRecord| match p.tend.cross {
        Some((dy, _)) => dy.abs() > 4.0,
        None => matches!(afm_engine::world::tally::expect::run_gap(&p.call), 0 | 4),
    };
    for (lo, hi, name, side, real) in [
        (-99.0, 1.0, "0-", "wide", "share .230 oob .071 DT .185 EDGE .223 LB .318 CB .152 S .116"),
        (1.0, 5.0, "1-4", "wide", "share .380 oob .129 DT .152 EDGE .177 LB .311 CB .166 S .150"),
        (5.0, 10.0, "5-9", "wide", "share .255 oob .188 DT .091 EDGE .117 LB .282 CB .199 S .274"),
        (10.0, 999.0, "10+", "wide", "share .135 oob .354 DT .035 EDGE .035 LB .156 CB .210 S .465"),
        (-99.0, 1.0, "0-", "inside", "share .167 oob .002 DT .301 EDGE .247 LB .265 CB .063 S .106"),
        (1.0, 5.0, "1-4", "inside", "share .494 oob .000 DT .305 EDGE .197 LB .275 CB .057 S .115"),
        (5.0, 10.0, "5-9", "inside", "share .243 oob .008 DT .182 EDGE .133 LB .308 CB .119 S .232"),
        (10.0, 999.0, "10+", "inside", "share .096 oob .090 DT .032 EDGE .052 LB .160 CB .209 S .466"),
    ] {
        let wide: Vec<_> = backs.iter().filter(|p| wide_of(p) == (side == "wide")).collect();
        let wn = wide.len().max(1) as f64;
        let v: Vec<_> = wide.iter().filter(|p| (lo..hi).contains(&gained(p))).collect();
        let m = v.len().max(1) as f64;
        let mut c = std::collections::BTreeMap::<&str, f64>::new();
        for p in &v {
            *c.entry(group(p)).or_default() += 1.0;
        }
        let cells: Vec<String> = ["DT", "EDGE", "LB", "CB", "S"]
            .iter()
            .map(|g| format!("{g} {:.3}", c.get(g).copied().unwrap_or(0.0) / m))
            .collect();
        println!(
            "  SF9 {side} {name:>4}: share {:.3} oob {:.3} {} | {tag} {real}",
            v.len() as f64 / wn,
            v.iter().filter(|p| p.out_of_bounds).count() as f64 / m,
            cells.join(" ")
        );
    }
}

/// How often each group has a block on the play's record and wins it, a snap
/// at a time as charting counts them (`PlayRecord::block_rep`), on backs'
/// designed runs and on dropbacks: the blockers' share of snaps with one,
/// won and (on the pass) a pressure given up; the defenders' share with a
/// block on them and beaten. ESPN's run block win rate put 2024's best
/// teams at 75% and its best run stop win rate at 41%.
fn block_rates(
    results: &[afm_engine::game::GameResult],
    pos_of: &std::collections::HashMap<u32, afm_engine::positions::Position>,
) {
    use afm_engine::positions::Position as P;
    const G: [P; 5] = [P::OT, P::IOL, P::TE, P::WR, P::RB];
    const D: [P; 5] = [P::EDGE, P::DT, P::LB, P::CB, P::S];
    // Run or pass, group: [snaps, with a block, won or beaten, pressures].
    let mut off = [[[0.0f64; 4]; 5]; 2];
    let mut def = [[[0.0f64; 4]; 5]; 2];
    let mut plays = [0.0f64; 2];
    for p in results.iter().flat_map(|r| &r.stats.plays).filter(|p| !p.nullified) {
        let pass = match p.kind {
            PlayType::Run if p.call.contains("kneel") || p.call.contains("sneak") => continue,
            PlayType::Run if p.carrier.and_then(|c| pos_of.get(&c)) == Some(&P::RB) => false,
            PlayType::Pass | PlayType::Sack | PlayType::Scramble => true,
            _ => continue,
        };
        plays[pass as usize] += 1.0;
        let at = |id: &u32, of: &[P; 5]| pos_of.get(id).and_then(|x| of.iter().position(|g| g == x));
        for id in p.on_field[0].iter().filter(|&&id| p.carrier != Some(id) || pass) {
            let Some(g) = at(id, &G) else { continue };
            let e = &mut off[pass as usize][g];
            e[0] += 1.0;
            if let Some(x) = p.block_rep(*id, pass) {
                e[1] += 1.0;
                e[2] += f64::from(x.win);
                e[3] += f64::from(x.pressure);
            }
        }
        for id in &p.on_field[1] {
            let Some(g) = at(id, &D) else { continue };
            let e = &mut def[pass as usize][g];
            e[0] += 1.0;
            if let Some(beat) = p.beat_block(*id, pass) {
                e[1] += 1.0;
                e[2] += f64::from(if pass { p.beat_pass_block(*id) } else { beat });
            }
        }
    }
    println!("\nBlocks on the record, a snap at a time (snaps a play, share with a block, of those won)");
    for (k, kind) in ["run", "pass"].into_iter().enumerate() {
        let cell = |e: &[f64; 4], x: &P, pr: bool| {
            let m = e[1].max(1.0);
            let give = if pr { format!(" pressure {:.3}", e[3] / m) } else { String::new() };
            format!("{x:?} {:.2} {:.3} {:.3}{give}", e[0] / plays[k].max(1.0), e[1] / e[0].max(1.0), e[2] / m)
        };
        let o: Vec<String> = off[k].iter().zip(&G).map(|(e, x)| cell(e, x, k == 1)).collect();
        let d: Vec<String> = def[k].iter().zip(&D).map(|(e, x)| cell(e, x, false)).collect();
        let line = |v: &[[f64; 4]; 5], n: usize| {
            let (a, w) = v[..n].iter().fold((0.0, 0.0), |s, e| (s.0 + e[1], s.1 + e[2]));
            w / a.max(1.0)
        };
        println!("  {kind} blockers: {} | line and tight ends won {:.3}", o.join(", "), line(&off[k], 3));
        println!("  {kind} blocked: {} | the front beat {:.3}", d.join(", "), line(&def[k], 3));
    }
}

/// AFM_RUNDIAG=1: where backs' designed runs are stopped and by whom
/// (minor bug 164).
fn run_diag(
    results: &[afm_engine::game::GameResult],
    pos_of: &std::collections::HashMap<u32, afm_engine::positions::Position>,
    pairs: &[(usize, usize)],
    teams: &[afm_engine::game::GameTeam],
) {
    // Each team's line on runs (scheme-fit item 7): its five best blockers'
    // Run Blocking, and its four best linemen's Block Shedding.
    use afm_engine::attributes::Attr;
    let top = |t: &afm_engine::game::GameTeam, ps: &[afm_engine::positions::Position], a: Attr, n: usize| {
        let mut v: Vec<f64> = t.players.iter().filter(|p| ps.contains(&p.position)).map(|p| p.attrs.get(a)).collect();
        v.sort_by(|x, y| y.same_cmp(x));
        v.truncate(n);
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    {
        use afm_engine::positions::Position as Q;
        let ol: Vec<f64> = teams.iter().map(|t| top(t, &[Q::OT, Q::IOL], Attr::RunBlocking, 5)).collect();
        let dl: Vec<f64> = teams.iter().map(|t| top(t, &[Q::EDGE, Q::DT], Attr::BlockShedding, 4)).collect();
        // Per team game: the backs' yards before contact a carry against
        // the line's edge (its blockers' Run Blocking less the other side's
        // shedders' Block Shedding), weighted by carries.
        let (mut sw, mut sx, mut sy, mut sxx, mut sxy) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for (gi, r) in results.iter().enumerate() {
            let (h, a) = pairs[gi];
            for off in 0..2usize {
                let (me, them) = if off == 0 { (h, a) } else { (a, h) };
                let (mut n, mut y) = (0.0, 0.0);
                for p in r.stats.plays.iter().filter(|p| !p.nullified && p.offense == off && p.kind == PlayType::Run) {
                    if p.call.contains("kneel") || p.call.contains("sneak") {
                        continue;
                    }
                    if !matches!(p.carrier.and_then(|c| pos_of.get(&c)), Some(Q::RB)) {
                        continue;
                    }
                    n += 1.0;
                    y += p.before_contact;
                }
                if n == 0.0 {
                    continue;
                }
                let x = ol[me] - dl[them];
                let yy = y / n;
                sw += n;
                sx += n * x;
                sy += n * yy;
                sxx += n * x * x;
                sxy += n * x * yy;
            }
        }
        let mx = sx / sw.max(1.0);
        let my = sy / sw.max(1.0);
        let slope = (sxy / sw.max(1.0) - mx * my) / (sxx / sw.max(1.0) - mx * mx).max(1e-9);
        let sd = |v: &[f64]| {
            let m = v.iter().sum::<f64>() / v.len().max(1) as f64;
            (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len().max(2) - 1) as f64).sqrt()
        };
        println!(
            "  the line on runs: before contact {slope:.4} a point of the line's edge (its five blockers' Run Blocking less the other four linemen's Block Shedding); teams' blockers sd {:.2}, shedders sd {:.2}: the line's spread {:.3} a carry on offense, {:.3} on defense",
            sd(&ol),
            sd(&dl),
            slope * sd(&ol),
            slope * sd(&dl)
        );
    }
    // Each team's backs' designed runs in 17-game seasons: [runs, yards, games].
    let mut team_season = std::collections::HashMap::<usize, [f64; 3]>::new();
    let mut team_ypc: Vec<f64> = Vec::new();
    // Each team's backs' runs over every game (engine gaps item 25), on
    // offense and against its defense: [runs, yards, yards², before contact,
    // before contact², after contact, after contact²].
    let mut team_all = std::collections::BTreeMap::<usize, [[f64; 7]; 2]>::new();
    // And by the call's side on offense: [inside runs, yards, outside, yards].
    let mut team_dir = std::collections::BTreeMap::<usize, [f64; 4]>::new();
    use afm_engine::positions::Position as P;
    // [runs, yards, before contact, contact behind the line, stuffs]
    let mut g = [[0.0f64; 6]; 4];
    let mut why = std::collections::BTreeMap::<String, f64>::new();
    let mut sheds = [0.0f64; 3];
    let mut held_to_end = std::collections::BTreeMap::<&str, f64>::new();
    // [neutral, to go 2 or less, inside the 5, other, all] x box 5..9 x [runs, yards, stuffs]
    let mut box_sit = [[[0.0f64; 3]; 5]; 5];
    // Each back's carries in blocks of 204 (a real 120+ carry season's mean):
    // the spread of yards a carry across blocks, all and within one back.
    let mut per_back = std::collections::HashMap::<u32, [f64; 4]>::new();
    // The same blocks' broken tackles a carry, and each club's backs over
    // every game ([carries, before contact, yards, broken tackles]), and
    // the yards after contact by where contact came (before contact under
    // -2, -1, 0, 1, 2, 3, 5, 8 and past: [runs, after contact, broken
    // tackles, two men in, after contact²]).
    let mut brk_blocks: Vec<(u32, f64)> = Vec::new();
    let mut mates = std::collections::BTreeMap::<(usize, u32), [f64; 4]>::new();
    let mut yac_at = [[0.0f64; 5]; 9];
    // Each back's games ([carries, before contact, yards, broken tackles]),
    // for the slopes of after contact on before contact and on broken
    // tackles within one back (real, PFR by week 2018-25, backs' 100+ carry
    // seasons, games of 5+ carries: -0.009 and 4.19).
    let mut back_games = std::collections::BTreeMap::<(u32, usize), [f64; 4]>::new();
    let mut blocks: Vec<(u32, f64)> = Vec::new();
    // The same blocks' yards before contact a carry (scheme-fit item 7):
    // real backs' seasons have a true spread of 0.36 (PFR 2018-25), mostly
    // the line's work.
    let mut ybc_blocks: Vec<(u32, f64)> = Vec::new();
    // First tackles: [all, by a man on a block he never shed, by one who shed]
    let mut ftk_blk = [0.0f64; 3];
    // Broken tackles a carry in blocks of 182 carries (the real qualifying
    // season's mean, 100+ carries; minor bug 334): real sd 0.0301, season to
    // season r 0.209 (nflverse 2018-25, `results_real.json`, Broken).
    let mut bt_back = std::collections::HashMap::<u32, (f64, f64)>::new();
    let mut bt_blocks: Vec<(u32, f64)> = Vec::new();
    let mut shed_by = std::collections::BTreeMap::<String, f64>::new();
    let mut contact_at = std::collections::BTreeMap::<String, [f64; 10]>::new();
    // Box 5..9 x first tackler group x [runs, yards, before contact]
    let mut box_tk = [[[0.0f64; 3]; 4]; 5];
    let mut n = 0.0;
    let mut hist = [0.0f64; 16];
    for (gi, r) in results.iter().enumerate() {
        let (h, a) = pairs[gi];
        for side in [h, a] {
            let e = team_season.entry(side).or_default();
            e[2] += 1.0;
            if e[2] > 17.0 {
                team_ypc.push(e[1] / e[0].max(1.0));
                *e = [0.0, 0.0, 1.0];
            }
        }
        for p in r.stats.plays.iter().filter(|p| !p.nullified) {
            if p.kind != PlayType::Run || p.call.contains("kneel") || p.call.contains("sneak") {
                continue;
            }
            if !matches!(p.carrier.and_then(|c| pos_of.get(&c)), Some(P::RB)) {
                continue;
            }
            n += 1.0;
            let team = if p.offense == 0 { h } else { a };
            let e = team_season.entry(team).or_default();
            e[0] += 1.0;
            e[1] += p.yards;
            {
                let o = matches!(afm_engine::world::tally::expect::run_gap(&p.call), 0 | 4) as usize;
                let d = team_dir.entry(team).or_default();
                d[2 * o] += 1.0;
                d[2 * o + 1] += p.yards;
            }
            for (t, k) in [(team, 0usize), (if p.offense == 0 { a } else { h }, 1)] {
                let x = &mut team_all.entry(t).or_default()[k];
                x[0] += 1.0;
                x[1] += p.yards;
                x[2] += p.yards * p.yards;
                x[3] += p.before_contact;
                x[4] += p.before_contact * p.before_contact;
                let yac = p.yards - p.before_contact;
                x[5] += yac;
                x[6] += yac * yac;
            }
            let bx = (p.box_count as usize).clamp(5, 9) - 5;
            let diff = (p.score[0] - p.score[1]).abs();
            let neutral = p.down <= 2
                && p.togo >= 5.0
                && (20.0..=80.0).contains(&p.yardline_100)
                && (diff <= 16 && p.quarter < 4 || diff <= 8);
            let sit = if neutral {
                0
            } else if p.togo <= 2.0 {
                1
            } else if p.yardline_100 <= 5.0 {
                2
            } else {
                3
            };
            for k in [sit, 4] {
                box_sit[k][bx][0] += 1.0;
                box_sit[k][bx][1] += p.yards;
                box_sit[k][bx][2] += (p.yards < 0.5) as u8 as f64;
            }
            if let Some(c) = p.carrier {
                let e = bt_back.entry(c).or_default();
                e.0 += 1.0;
                e.1 += p.missed_tackles.iter().filter(|m| m.1 == c).count() as f64;
                if e.0 >= 182.0 {
                    bt_blocks.push((c, e.1 / e.0));
                    *e = (0.0, 0.0);
                }
                let brk = p.missed_tackles.iter().filter(|m| m.1 == c).count() as f64;
                let e = per_back.entry(c).or_default();
                e[0] += 1.0;
                e[1] += p.yards;
                e[2] += p.before_contact;
                e[3] += brk;
                if e[0] >= 204.0 {
                    blocks.push((c, e[1] / e[0]));
                    ybc_blocks.push((c, e[2] / e[0]));
                    brk_blocks.push((c, e[3] / e[0]));
                    *e = [0.0; 4];
                }
                let bg = back_games.entry((c, gi)).or_default();
                bg[0] += 1.0;
                bg[1] += p.before_contact;
                bg[2] += p.yards;
                bg[3] += brk;
                let m = mates.entry((team, c)).or_default();
                m[0] += 1.0;
                m[1] += p.before_contact;
                m[2] += p.yards;
                m[3] += brk;
                let at = [-2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 5.0, 8.0].iter().filter(|&&x| p.before_contact >= x).count();
                let yac = p.yards - p.before_contact;
                let y = &mut yac_at[at];
                y[0] += 1.0;
                y[1] += yac;
                y[2] += brk;
                y[3] += f64::from(u8::from(p.tacklers.len() >= 2));
                y[4] += yac * yac;
            }
            // The first tackler's run blocks on record (scheme-fit item 7,
            // the audit's count): one he never shed (still on it at the
            // whistle, put down in it, or left once the runner was by), one
            // he shed, or none. Who was on a block at the hit itself is
            // `sim::FIRST_TACKLE_BLOCK`.
            if let Some(&d) = p.tacklers.first() {
                let held = p.blocks.iter().any(|b| b.1 == d && !b.2 && b.3);
                let shed = p.blocks.iter().any(|b| b.1 == d && !b.2 && !b.3);
                ftk_blk[0] += 1.0;
                ftk_blk[1] += f64::from(u8::from(held));
                ftk_blk[2] += f64::from(u8::from(shed && !held));
            }
            let k = match p.tacklers.first().and_then(|t| pos_of.get(t)) {
                Some(P::EDGE | P::DT) => 0,
                Some(P::LB) => 1,
                Some(P::CB | P::S) => 2,
                _ => 3,
            };
            box_tk[bx][k][0] += 1.0;
            box_tk[bx][k][1] += p.yards;
            box_tk[bx][k][2] += p.before_contact;
            let e = &mut g[k];
            e[0] += 1.0;
            e[1] += p.yards;
            e[2] += p.before_contact;
            e[3] += (p.before_contact < 0.0) as u8 as f64;
            e[4] += (p.yards < 0.5) as u8 as f64;
            e[5] += p.missed_tackles.len() as f64;
            let b = ((p.yards + 3.5).floor().max(0.0) as usize).min(15);
            hist[b] += 1.0;
            if p.yards < 0.5 {
                let w = if p.why.contains("came free") {
                    "came free"
                } else if p.why.contains(" shed ") {
                    "shed"
                } else {
                    "other"
                };
                let lab =
                    p.tacklers.first().and_then(|t| pos_of.get(t)).map(|x| format!("{x:?}")).unwrap_or("-".into());
                *why.entry(format!("{w} {lab}")).or_default() += 1.0;
            }
            for bl in p.blocks.iter().filter(|b| !b.2) {
                if !bl.3 {
                    let tb = if bl.4 < 1.2 {
                        0
                    } else if bl.4 < 2.5 {
                        1
                    } else {
                        2
                    };
                    sheds[tb] += 1.0;
                    let grp = |id: u32| match pos_of.get(&id) {
                        Some(P::EDGE | P::DT) => "DL",
                        Some(P::LB) => "LB",
                        Some(P::CB | P::S) => "DB",
                        Some(P::OT | P::IOL) => "OL",
                        Some(P::TE) => "TE",
                        Some(P::WR) => "WR",
                        _ => "RB",
                    };
                    *shed_by
                        .entry(format!("{}>{} {}", grp(bl.1), grp(bl.0), ["<1.2", "1.2-2.5", "2.5+"][tb]))
                        .or_default() += 1.0;
                }
            }
            for bl in p.blocks.iter().filter(|b| !b.2 && b.3) {
                let g = match pos_of.get(&bl.1) {
                    Some(P::EDGE | P::DT) => "DL",
                    Some(P::LB) => "LB",
                    Some(P::CB | P::S) => "DB",
                    _ => "other",
                };
                *held_to_end.entry(g).or_default() += 1.0;
            }
            let lab = p.tacklers.first().and_then(|t| pos_of.get(t)).map(|x| format!("{x:?}")).unwrap_or("-".into());
            let bcb = ((p.before_contact + 3.0).floor().clamp(0.0, 9.0)) as usize;
            contact_at.entry(lab).or_insert([0.0; 10])[bcb] += 1.0;
        }
    }
    println!("\nRun diagnostic (backs' designed runs, {n:.0})");
    for (bx, row) in box_tk.iter().enumerate() {
        let tot: f64 = row.iter().map(|e| e[0]).sum::<f64>().max(1.0);
        let cells: Vec<String> = row
            .iter()
            .map(|e| format!("{:.2}@{:.1}/{:.1}", e[0] / tot, e[1] / e[0].max(1.0), e[2] / e[0].max(1.0)))
            .collect();
        println!(
            "  box {} tackler share@ypc/before contact: line {} lb {} db {} none {}",
            bx + 5,
            cells[0],
            cells[1],
            cells[2],
            cells[3]
        );
    }
    for (k, name) in ["line", "linebackers", "backs", "none/other"].iter().enumerate() {
        let e = g[k];
        println!(
            "  {name:<12} share {:.3} ypc {:.2} before contact {:.2} contact behind the line {:.3} stuffed {:.3} missed {:.2}",
            e[0] / n,
            e[1] / e[0].max(1.0),
            e[2] / e[0].max(1.0),
            e[3] / e[0].max(1.0),
            e[4] / e[0].max(1.0),
            e[5] / e[0].max(1.0)
        );
    }
    let tot: f64 = g.iter().map(|e| e[0]).sum();
    println!(
        "  all: ypc {:.2} before contact {:.2} contact behind {:.3}",
        g.iter().map(|e| e[1]).sum::<f64>() / tot,
        g.iter().map(|e| e[2]).sum::<f64>() / tot,
        g.iter().map(|e| e[3]).sum::<f64>() / tot
    );
    println!(
        "  run sheds a run: under 1.2 s {:.2}, 1.2-2.5 s {:.2}, later {:.2}",
        sheds[0] / n,
        sheds[1] / n,
        sheds[2] / n
    );
    let h: Vec<String> = hist.iter().enumerate().map(|(i, v)| format!("{}:{:.3}", i as i32 - 3, v / n)).collect();
    println!("  yards (floor, -3..12+): {}", h.join(" "));
    for (k, v) in &held_to_end {
        println!("  blocks never shed: {k} {:.2} a run", v / n);
    }
    for (k, v) in shed_by.iter().filter(|x| *x.1 / n > 0.02) {
        println!("  shed {k:<16} {:.3} a run", v / n);
    }
    for (k, v) in &contact_at {
        let h: Vec<String> = v.iter().map(|x| format!("{:.3}", x / n)).collect();
        println!("  first contact (yards -3..6+) by first tackler {k:<5} {}", h.join(" "));
    }
    // Real (RB designed runs 2021-25, engine_targets.json runs_by_box):
    // neutral 5-9 in the box 5.12 4.85 4.68 4.39 3.89; all 5.27 4.61 4.18 3.69 2.30;
    // to go 2 or less 3.27 a carry, inside the 5 1.09.
    for (k, name) in ["neutral", "to go <=2", "inside 5", "other", "all"].iter().enumerate() {
        let tot: f64 = box_sit[k].iter().map(|b| b[0]).sum();
        let y: f64 = box_sit[k].iter().map(|b| b[1]).sum();
        let cells: Vec<String> = box_sit[k]
            .iter()
            .enumerate()
            .map(|(b, v)| {
                format!("{}:{:.2}/{:.2}/{:.2}", b + 5, v[1] / v[0].max(1.0), v[2] / v[0].max(1.0), v[0] / tot.max(1.0))
            })
            .collect();
        println!(
            "  box {name:<10} n {:.3} ypc {:.2} | box: ypc/stuffed/share {}",
            tot / n,
            y / tot.max(1.0),
            cells.join(" ")
        );
    }
    let sd = |v: &[f64]| {
        let m = v.iter().sum::<f64>() / v.len().max(1) as f64;
        (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len().max(2) - 1) as f64).sqrt()
    };
    let all: Vec<f64> = blocks.iter().map(|b| b.1).collect();
    let mut within = 0.0;
    let mut wn = 0.0;
    let mut ids: Vec<u32> = blocks.iter().map(|b| b.0).collect();
    ids.sort();
    ids.dedup();
    for id in &ids {
        let v: Vec<f64> = blocks.iter().filter(|b| b.0 == *id).map(|b| b.1).collect();
        if v.len() >= 2 {
            within += sd(&v).same_powi(2) * (v.len() - 1) as f64;
            wn += (v.len() - 1) as f64;
        }
    }
    // Consecutive blocks of one back (real season to season 0.29, 120+ carries).
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for id in &ids {
        let v: Vec<f64> = blocks.iter().filter(|b| b.0 == *id).map(|b| b.1).collect();
        for w in v.windows(2) {
            xs.push(w[0]);
            ys.push(w[1]);
        }
    }
    let corr = {
        let mx = xs.iter().sum::<f64>() / xs.len().max(1) as f64;
        let my = ys.iter().sum::<f64>() / ys.len().max(1) as f64;
        let c: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
        let vx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
        let vy: f64 = ys.iter().map(|y| (y - my) * (y - my)).sum();
        c / (vx * vy).sqrt().max(1e-9)
    };
    // A spread's lasting part from consecutive blocks of one back: the
    // covariance of block k and k+1 (noise doesn't carry over).
    let lasting = |bl: &[(u32, f64)]| {
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for id in &ids {
            let v: Vec<f64> = bl.iter().filter(|b| b.0 == *id).map(|b| b.1).collect();
            for w in v.windows(2) {
                xs.push(w[0]);
                ys.push(w[1]);
            }
        }
        let k = xs.len().max(2) as f64;
        let mx = xs.iter().sum::<f64>() / k;
        let my = ys.iter().sum::<f64>() / k;
        let c: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / (k - 1.0);
        let vx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum::<f64>() / (k - 1.0);
        let vy: f64 = ys.iter().map(|y| (y - my) * (y - my)).sum::<f64>() / (k - 1.0);
        (c.max(0.0).sqrt(), c / (vx * vy).sqrt().max(1e-9), xs.len())
    };
    let ybc: Vec<f64> = ybc_blocks.iter().map(|b| b.1).collect();
    let (ybc_true, ybc_r, ybc_n) = lasting(&ybc_blocks);
    let (ypc_true, _, _) = lasting(&blocks);
    // After contact, the same blocks (real true spread 0.263, ypc 0.402:
    // PFR and nflverse 2018-25, 100+ rushes, `ab_real.json`).
    let yac_blocks: Vec<(u32, f64)> = blocks.iter().zip(&ybc_blocks).map(|(b, c)| (b.0, b.1 - c.1)).collect();
    let (yac_true, yac_r, _) = lasting(&yac_blocks);
    println!(
        "  backs' 204-carry blocks, after contact: lasting spread {yac_true:.3}, consecutive r {yac_r:.3} (real true spread 0.263; yards a carry 0.402)"
    );
    // The lasting link between two parts: one block's first part against
    // the next block's second and the other way round (a block's own split
    // shares its noise). Real (PFR by week 2018-25, backs' 100+ carry
    // seasons split by alternate games): before and after contact -0.21
    // (-0.13 at 150+), broken tackles and after contact +0.81 at 12.4
    // yards a broken tackle a carry, broken tackles' lasting sd 0.018.
    let link = |a: &[(u32, f64)], b: &[(u32, f64)]| {
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for id in &ids {
            let va: Vec<f64> = a.iter().filter(|x| x.0 == *id).map(|x| x.1).collect();
            let vb: Vec<f64> = b.iter().filter(|x| x.0 == *id).map(|x| x.1).collect();
            for k in 1..va.len().min(vb.len()) {
                xs.push(va[k - 1]);
                ys.push(vb[k]);
                xs.push(va[k]);
                ys.push(vb[k - 1]);
            }
        }
        let k = xs.len().max(2) as f64;
        let mx = xs.iter().sum::<f64>() / k;
        let my = ys.iter().sum::<f64>() / k;
        xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / (k - 1.0)
    };
    let (brk_true, brk_r, _) = lasting(&brk_blocks);
    let c_ba = link(&ybc_blocks, &yac_blocks);
    let c_ka = link(&brk_blocks, &yac_blocks);
    println!(
        "  backs' blocks, the lasting link: before and after contact cov {c_ba:+.4}, corr {:+.3} (real -0.21); broken tackles a carry lasting sd {brk_true:.4} (real 0.018), consecutive r {brk_r:.3}, corr with after contact {:+.3} (real +0.81) at {:.1} yards a broken tackle a carry (real 12.4)",
        c_ba / (ybc_true * yac_true).max(1e-9),
        c_ka / (brk_true * yac_true).max(1e-9),
        c_ka / (brk_true * brk_true).max(1e-9)
    );
    // The body (real, the same halves: a back's weight, sd 12.1 lb, moves
    // before contact -0.128 and after contact +0.051 a carry per 10 lb, and
    // with weight held the lasting link is -0.13, cov -0.0109).
    {
        let wt_of: std::collections::HashMap<u32, f64> =
            teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.weight))).collect();
        let w: Vec<f64> = ybc_blocks.iter().map(|b| wt_of.get(&b.0).copied().unwrap_or(215.0)).collect();
        let k = w.len().max(2) as f64;
        let mw = w.iter().sum::<f64>() / k;
        let vw = w.iter().map(|x| (x - mw).same_powi(2)).sum::<f64>() / (k - 1.0);
        let slope = |bl: &[(u32, f64)]| {
            let m = bl.iter().map(|b| b.1).sum::<f64>() / k;
            bl.iter().zip(&w).map(|(b, x)| (x - mw) * (b.1 - m)).sum::<f64>() / (k - 1.0) / vw.max(1e-9)
        };
        let (sb, sa) = (slope(&ybc_blocks), slope(&yac_blocks));
        let held = |bl: &[(u32, f64)], s: f64| -> Vec<(u32, f64)> {
            bl.iter().zip(&w).map(|(b, x)| (b.0, b.1 - s * (x - mw))).collect()
        };
        let (hb, ha) = (held(&ybc_blocks, sb), held(&yac_blocks, sa));
        let (hb_true, _, _) = lasting(&hb);
        let (ha_true, _, _) = lasting(&ha);
        let c = link(&hb, &ha);
        println!(
            "  the body: weight sd {:.1} lb, a carry per 10 lb before contact {:+.3} (real -0.128), after contact {:+.3} (real +0.051); weight held, the lasting link cov {c:+.4}, corr {:+.3} (real -0.0109, -0.13)",
            vw.sqrt(),
            10.0 * sb,
            10.0 * sa,
            c / (hb_true * ha_true).max(1e-9)
        );
    }
    // Teammates (real, backs' 40+ carry seasons with a mate: his after
    // contact against his mates' before -0.09, his before against theirs
    // +0.20, his after against theirs +0.21).
    {
        let mut rows = Vec::new();
        let teams_seen: std::collections::BTreeSet<usize> = mates.keys().map(|k| k.0).collect();
        for t in teams_seen {
            let backs: Vec<(u32, [f64; 4])> =
                mates.iter().filter(|(k, v)| k.0 == t && v[0] >= 100.0).map(|(k, v)| (k.1, *v)).collect();
            for (id, v) in &backs {
                let o: Vec<&[f64; 4]> = backs.iter().filter(|b| b.0 != *id).map(|b| &b.1).collect();
                let oc: f64 = o.iter().map(|x| x[0]).sum();
                if oc < 100.0 {
                    continue;
                }
                let ob = o.iter().map(|x| x[1]).sum::<f64>() / oc;
                let oa = o.iter().map(|x| x[2] - x[1]).sum::<f64>() / oc;
                rows.push([v[1] / v[0], (v[2] - v[1]) / v[0], ob, oa]);
            }
        }
        // Each row: [his before contact, his after, his mates' before, theirs after].
        let corr = |a: usize, b: usize| {
            let v: Vec<(f64, f64)> = rows.iter().map(|r: &[f64; 4]| (r[a], r[b])).collect();
            let k = v.len().max(2) as f64;
            let mx = v.iter().map(|x| x.0).sum::<f64>() / k;
            let my = v.iter().map(|x| x.1).sum::<f64>() / k;
            let c: f64 = v.iter().map(|x| (x.0 - mx) * (x.1 - my)).sum();
            let vx: f64 = v.iter().map(|x| (x.0 - mx).same_powi(2)).sum();
            let vy: f64 = v.iter().map(|x| (x.1 - my).same_powi(2)).sum();
            c / (vx * vy).sqrt().max(1e-9)
        };
        println!(
            "  teammates ({} backs with 100+ carries and a mate): his after contact against his mates' before contact {:+.3} (real -0.09), before against before {:+.3} (+0.20), after against after {:+.3} (+0.21)",
            rows.len(),
            corr(1, 2),
            corr(0, 2),
            corr(1, 3)
        );
    }
    {
        // Within one back, game by game: after contact a carry on before
        // contact a carry, each game weighted by its carries.
        let mut tot = std::collections::BTreeMap::<u32, [f64; 4]>::new();
        for ((c, _), v) in &back_games {
            let t = tot.entry(*c).or_default();
            for (a, b) in t.iter_mut().zip(v) {
                *a += b;
            }
        }
        let (mut sxx, mut sxy, mut skk, mut sky) = (0.0, 0.0, 0.0, 0.0);
        for ((c, _), v) in back_games.iter().filter(|(_, v)| v[0] >= 5.0) {
            let t = tot[c];
            if t[0] < 100.0 {
                continue;
            }
            let x = v[1] / v[0] - t[1] / t[0];
            let y = (v[2] - v[1]) / v[0] - (t[2] - t[1]) / t[0];
            let k = v[3] / v[0] - t[3] / t[0];
            sxx += v[0] * x * x;
            sxy += v[0] * x * y;
            skk += v[0] * k * k;
            sky += v[0] * k * y;
        }
        println!(
            "  within one back, game by game: after contact {:+.3} a yard before contact (real -0.009), {:+.2} a broken tackle (real 4.19)",
            sxy / sxx.max(1e-9),
            sky / skk.max(1e-9)
        );
    }
    let cells: Vec<String> = ["<-2", "-2", "-1", "0", "1", "2", "3", "5", "8+"]
        .iter()
        .zip(&yac_at)
        .map(|(l, y)| {
            let k = y[0].max(1.0);
            format!(
                "{l}:{:.3}/{:.2}/{:.3}/{:.2}/{:.2}",
                y[0] / n.max(1.0),
                y[1] / k,
                y[2] / k,
                y[3] / k,
                (y[4] / k - (y[1] / k).same_powi(2)).max(0.0).sqrt()
            )
        })
        .collect();
    println!(
        "  after contact by where contact came (yards before contact: share/after contact/broken tackles/two men in/after contact sd): {}",
        cells.join(" ")
    );
    println!(
        "  backs' 204-carry blocks, before contact: mean {:.2}, sd {:.3}, consecutive r {ybc_r:.3} ({ybc_n} pairs), lasting spread {ybc_true:.3} (real true spread 0.36); yards a carry lasting spread {ypc_true:.3}",
        ybc.iter().sum::<f64>() / ybc.len().max(1) as f64,
        sd(&ybc)
    );
    println!(
        "  first tackles on backs' runs, his blocks on record: one he never shed {:.3}, one he shed {:.3}",
        ftk_blk[1] / ftk_blk[0].max(1.0),
        ftk_blk[2] / ftk_blk[0].max(1.0)
    );
    println!("  team seasons (17 games): {} , backs' ypc sd {:.3} (real 0.448)", team_ypc.len(), sd(&team_ypc));
    // The teams' lasting spread over every game: the sd of the teams' means
    // with each mean's own noise (its carries' variance over their count)
    // taken out, on offense and on defense, yards a carry and before contact.
    for (k, side) in ["offense", "defense"].into_iter().enumerate() {
        let mut parts = Vec::new();
        for (m, q, what) in [(1usize, 2usize, "ypc"), (3, 4, "before contact"), (5, 6, "after contact")] {
            let rows: Vec<(f64, f64)> = team_all
                .values()
                .map(|x| {
                    let x = x[k];
                    let mean = x[m] / x[0].max(1.0);
                    (mean, (x[q] / x[0].max(1.0) - mean * mean) / x[0].max(1.0))
                })
                .collect();
            let means: Vec<f64> = rows.iter().map(|r| r.0).collect();
            let noise = rows.iter().map(|r| r.1).sum::<f64>() / rows.len().max(1) as f64;
            let raw = sd(&means);
            parts.push(format!("{what} sd {raw:.3}, lasting {:.3}", (raw * raw - noise).max(0.0).sqrt()));
        }
        // Real team seasons' lasting parts (PFR by week 2018-25, split by
        // alternate games, 100+ carries each half): offense before contact
        // 0.27, after 0.23; defense 0.25 and 0.17.
        let real = if k == 0 { "real 0.27 and 0.23" } else { "real 0.25 and 0.17" };
        println!(
            "  teams' backs' runs over every game, {side}: {} (before and after contact, {real})",
            parts.join(" | ")
        );
    }
    let list: Vec<String> = team_all.iter().map(|(t, x)| format!("{t}:{:.2}", x[0][1] / x[0][0].max(1.0))).collect();
    println!("  teams' backs' ypc on offense: {}", list.join(" "));
    // How much of the teams' spread is the run mix: each team's outside
    // share, its inside and outside yards a carry, and the spread its ypc
    // would have at the league's mix.
    {
        let tot = team_dir.values().fold([0.0f64; 4], |mut a, d| {
            for k in 0..4 {
                a[k] += d[k];
            }
            a
        });
        let share = tot[2] / (tot[0] + tot[2]).max(1.0);
        let rows: Vec<[f64; 4]> = team_dir
            .values()
            .map(|d| {
                let s = d[2] / (d[0] + d[2]).max(1.0);
                let i = d[1] / d[0].max(1.0);
                let o = d[3] / d[2].max(1.0);
                [s, i, o, (1.0 - share) * i + share * o]
            })
            .collect();
        let col = |k: usize| rows.iter().map(|r| r[k]).collect::<Vec<f64>>();
        println!(
            "  teams' run mix: outside share {:.3} (sd {:.3}), inside ypc sd {:.3}, outside ypc sd {:.3}, ypc at the league's mix sd {:.3}",
            share,
            sd(&col(0)),
            sd(&col(1)),
            sd(&col(2)),
            sd(&col(3))
        );
        let list: Vec<String> =
            team_dir.iter().zip(&rows).map(|((t, _), r)| format!("{t}:{:.2}/{:.2}/{:.2}", r[0], r[1], r[2])).collect();
        println!("  teams' outside share/inside ypc/outside ypc: {}", list.join(" "));
    }
    println!("  backs' consecutive blocks: {} pairs, correlation {corr:.3} (real season to season 0.29)", xs.len());
    println!(
        "  backs' 204-carry blocks: {} from {} backs, ypc sd {:.3} (real 120+ carry seasons 0.573), within one back {:.3} (real noise about 0.42)",
        all.len(),
        ids.len(),
        sd(&all),
        (within / wn.max(1.0)).sqrt()
    );
    {
        let v: Vec<f64> = bt_blocks.iter().map(|b| b.1).collect();
        let m = v.iter().sum::<f64>() / v.len().max(1) as f64;
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        let mut bids: Vec<u32> = bt_blocks.iter().map(|b| b.0).collect();
        bids.sort();
        bids.dedup();
        for id in &bids {
            let v: Vec<f64> = bt_blocks.iter().filter(|b| b.0 == *id).map(|b| b.1).collect();
            for w in v.windows(2) {
                xs.push(w[0]);
                ys.push(w[1]);
            }
        }
        let mx = xs.iter().sum::<f64>() / xs.len().max(1) as f64;
        let my = ys.iter().sum::<f64>() / ys.len().max(1) as f64;
        let c: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
        let vx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
        let vy: f64 = ys.iter().map(|y| (y - my) * (y - my)).sum();
        println!(
            "  backs' 182-carry blocks: {} from {} backs, broken tackles a carry {:.4}, sd {:.4} (real 0.0301; chance alone {:.4}), consecutive r {:.3} (real 0.209)",
            v.len(),
            bids.len(),
            m,
            sd(&v),
            (m / 182.0).sqrt(),
            c / (vx * vy).sqrt().max(1e-9)
        );
    }
    let mut w: Vec<_> = why.into_iter().collect();
    w.sort_by(|a, b| b.1.same_cmp(&a.1));
    for (k, v) in w.iter().take(12) {
        println!("  stuff: {k:<16} {:.3} of runs", v / n);
    }
}

/// Engine gaps lane EG1's injury counts (`AFM_GAPS=1`): each position's
/// share of the week-plus injuries against real (nflverse injury reports,
/// episodes a player-season by the men a team plays at each position), what
/// did it, the body parts against real, and the sideline (back in the same
/// game, concussions and their checks). Per team game unless named.
fn injury_counts(
    results: &[afm_engine::game::GameResult],
    pos_of: &std::collections::HashMap<u32, afm_engine::positions::Position>,
) {
    use afm_engine::game::sim::InjuryKind as K;
    use afm_engine::positions::Position as P;
    use std::collections::BTreeMap;
    let tg = results.len() as f64 * 2.0;
    let dev: Value =
        serde_json::from_str(include_str!("../../../../data/real-world/development_injuries.json")).unwrap();
    // Real: episodes a player-season times the men a team plays four games
    // or more at each position (Claude's count of a typical NFL team).
    let eps = &dev["injury_episodes_per_player_season"];
    let men = [
        ("QB", "QB", 1.6),
        ("RB", "RB", 3.3),
        ("WR", "WR", 5.5),
        ("TE", "TE", 3.3),
        ("OL", "OL", 8.0),
        ("DT", "DL", 5.0),
        ("EDGE", "EDGE", 4.0),
        ("LB", "LB", 5.0),
        ("CB", "CB", 5.2),
        ("S", "S", 4.0),
        ("K", "K", 1.0),
        ("P", "P", 1.0),
    ];
    let real: Vec<(&str, f64)> = men.iter().map(|&(g, k, n)| (g, eps[k].as_f64().unwrap_or(0.0) * n)).collect();
    let real_total: f64 = real.iter().map(|x| x.1).sum();
    let group = |p: Option<&P>| match p {
        Some(P::OT | P::IOL) => "OL",
        Some(P::LS) => "K",
        Some(p) => p.name(),
        None => "?",
    };
    let mut by_group: BTreeMap<&str, f64> = BTreeMap::new();
    let mut by_cause: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
    // Week-plus ones by position and what did it.
    let mut grid: BTreeMap<(&str, &str), f64> = BTreeMap::new();
    let mut by_part: BTreeMap<&str, f64> = BTreeMap::new();
    // Sideline: [hurt, played on, went off and came back, out for the game],
    // plays sat by those who came back, and the same for week-plus ones.
    let mut side = [0.0f64; 4];
    let mut side_wk = [0.0f64; 4];
    let mut back_plays = Vec::new();
    // The sideline's call (`game::sideline`): men cleared but held out with
    // the game decided, and of the men who went off, the share back in by
    // how long the injury keeps him out (under 3 days, 3-6 days, a week or
    // more): a sharper staff's read sends back fewer of the long ones.
    let mut held = 0.0f64;
    let mut off_band = [[0.0f64; 2]; 3];
    // Concussions: [all, played on (nobody caught it), back in, out].
    let mut conc = [0.0f64; 4];
    let mut checks = [0.0f64; 3];
    let mut check_plays = Vec::new();
    let mut nc = [0.0f64; 2];
    let mut wk_total = 0.0f64;
    for r in results {
        for (_, i) in &r.injuries {
            let wk = i.weeks >= 1.0;
            let e = by_cause.entry(i.cause.name()).or_default();
            e[0] += 1.0;
            let k = if i.plays_on {
                1
            } else if i.back.is_some() {
                2
            } else {
                3
            };
            side[0] += 1.0;
            side[k] += 1.0;
            if let Some(b) = i.back {
                back_plays.push(b as f64);
            }
            if i.held {
                held += 1.0;
            }
            if !i.plays_on && !matches!(i.kind, K::Acl | K::Achilles | K::Fracture | K::Concussion) {
                let band = if i.weeks < 3.0 / 7.0 {
                    0
                } else if i.weeks < 1.0 {
                    1
                } else {
                    2
                };
                off_band[band][0] += 1.0;
                if i.back.is_some() {
                    off_band[band][1] += 1.0;
                }
            }
            if i.cause.non_contact() {
                nc[0] += 1.0;
            }
            if i.kind == K::Concussion {
                conc[0] += 1.0;
                conc[k] += 1.0;
            }
            if wk {
                e[1] += 1.0;
                wk_total += 1.0;
                side_wk[0] += 1.0;
                side_wk[k] += 1.0;
                *by_group.entry(group(pos_of.get(&i.id))).or_default() += 1.0;
                *grid.entry((group(pos_of.get(&i.id)), i.cause.name())).or_default() += 1.0;
                if i.cause.non_contact() {
                    nc[1] += 1.0;
                }
                let part = match i.kind {
                    K::Knee | K::Acl => "Knee",
                    K::AnkleSprain | K::HighAnkleSprain => "Ankle",
                    K::Hamstring => "Hamstring",
                    K::Concussion => "Concussion",
                    K::Shoulder => "Shoulder",
                    K::Foot => "Foot",
                    K::Groin => "Groin",
                    K::Calf => "Calf",
                    K::Back => "Back",
                    K::Neck => "Neck",
                    K::Hip => "Hip",
                    K::Quad => "Quadricep",
                    K::Achilles => "(Achilles)",
                    _ => "(bruise, ribs, hand, bone)",
                };
                *by_part.entry(part).or_default() += 1.0;
            }
        }
        for c in &r.checks {
            checks[0] += 1.0;
            if let Some(b) = c.2 {
                checks[1] += 1.0;
                check_plays.push(b as f64);
            } else {
                checks[2] += 1.0;
            }
        }
    }
    println!("injuries of a week or more by position (share; real share from nflverse episodes):");
    for (g, rv) in &real {
        let v = by_group.get(g).copied().unwrap_or(0.0);
        println!("  {g:<5} {:.3} a team game  share {:.3}  real {:.3}", v / tg, v / wk_total.max(1.0), rv / real_total);
    }
    let causes: Vec<&str> = by_cause.keys().copied().collect();
    println!("injuries of a week or more a team game by position and what did it:");
    println!("  {:<5} {}", "", causes.iter().map(|c| format!("{c:>9}")).collect::<String>());
    for (g, _) in &real {
        let row: String =
            causes.iter().map(|c| format!("{:>9.3}", grid.get(&(*g, *c)).copied().unwrap_or(0.0) / tg)).collect();
        println!("  {g:<5} {row}");
    }
    // How long (NFL games missed, 2026-12-23): game injuries a team game
    // by weeks out, as the world books them before its medical staff. The
    // four weeks or more are injured reserve from 2022.
    let mut long = [0.0f64; 5];
    for r in results {
        for (_, i) in &r.injuries {
            let k = match i.weeks {
                x if x < 1.0 => 0,
                x if x < 2.0 => 1,
                x if x < 4.0 => 2,
                x if x < 8.0 => 3,
                _ => 4,
            };
            long[k] += 1.0;
        }
    }
    println!(
        "injuries by weeks out a team game: under 1 {:.3}, 1-2 {:.3}, 2-4 {:.3}, 4-8 {:.3}, 8+ {:.3}",
        long[0] / tg,
        long[1] / tg,
        long[2] / tg,
        long[3] / tg,
        long[4] / tg
    );
    println!("injuries by what did it (all / 1+ week a team game):");
    for (c, e) in &by_cause {
        println!("  {c:<9} {:.3} {:.3}", e[0] / tg, e[1] / tg);
    }
    println!(
        "  nobody touching him: {:.3} of all, {:.3} of 1+ week (the mix's non-contact share: 0.246)",
        nc[0] / side[0].max(1.0),
        nc[1] / wk_total.max(1.0)
    );
    println!("injuries of a week or more by body part (share; real nflverse):");
    let parts = &dev["injury_episodes_by_body_part"];
    for (p, v) in &by_part {
        let rv = parts[*p]["share"].as_f64();
        println!(
            "  {p:<26} {:.3}  real {}",
            v / wk_total.max(1.0),
            rv.map_or_else(|| "-".to_string(), |x| format!("{x:.3}"))
        );
    }
    let mean = |v: &[f64]| if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 };
    println!(
        "the sideline: of all injuries {:.3} played on, {:.3} went off and came back (after {:.1} plays on average), {:.3} out for the game; 1+ week {:.3} / {:.3} / {:.3}",
        side[1] / side[0].max(1.0),
        side[2] / side[0].max(1.0),
        mean(&back_plays),
        side[3] / side[0].max(1.0),
        side_wk[1] / side_wk[0].max(1.0),
        side_wk[2] / side_wk[0].max(1.0),
        side_wk[3] / side_wk[0].max(1.0)
    );
    println!(
        "the sideline's call: {:.3} of all injuries cleared but held out with the game decided; of the men who went off (not a torn ligament, a broken bone or a concussion), back in: under 3 days {:.3} ({:.0}), 3-6 days {:.3} ({:.0}), a week or more {:.3} ({:.0})",
        held / side[0].max(1.0),
        off_band[0][1] / off_band[0][0].max(1.0),
        off_band[0][0],
        off_band[1][1] / off_band[1][0].max(1.0),
        off_band[1][0],
        off_band[2][1] / off_band[2][0].max(1.0),
        off_band[2][0]
    );
    println!(
        "men back in the same game {:.3} a team game; concussions {:.3} a game ({:.3} nobody caught, {:.3} back in, {:.3} out); cleared concussion checks {:.3} a game ({:.3} back in after {:.1} plays, {:.3} sat)",
        side[2] / tg,
        conc[0] / (tg / 2.0),
        conc[1] / conc[0].max(1.0),
        conc[2] / conc[0].max(1.0),
        conc[3] / conc[0].max(1.0),
        checks[0] / (tg / 2.0),
        checks[1] / checks[0].max(1.0),
        mean(&check_plays),
        checks[2] / checks[0].max(1.0)
    );
}

/// Engine gaps item 17's re-injury counts (`AFM_GAPS=1`): what each kind
/// costs a thousand men's snaps (22 a play in the log), all and a week or
/// more, the rates a weak part multiplies; the men who played snaps on a
/// hurt part (playing on it or back in from the sideline) and how many
/// made it worse, with the weeks before and after; and concussions played
/// on against those taken out at once (`sim::concussion_dose`).
fn again_counts(results: &[afm_engine::game::GameResult]) {
    use afm_engine::game::sim::InjuryKind as K;
    use std::collections::BTreeMap;
    let tg = results.len() as f64 * 2.0;
    let snaps: f64 = results.iter().map(|r| r.stats.plays.len() as f64 * 22.0).sum::<f64>().max(1.0);
    let mut by_kind: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
    // Men who played snaps on a hurt part: [men, snaps], and those who made
    // it worse: [men, weeks before, weeks after], by kind too.
    let mut on = [0.0f64; 2];
    let mut worse = [0.0f64; 3];
    let mut worse_kind: BTreeMap<&str, f64> = BTreeMap::new();
    // Concussions taken out at once: [men, weeks]; played on: [men, weeks, snaps].
    let mut conc_out = [0.0f64; 2];
    let mut conc_on = [0.0f64; 3];
    for r in results {
        for (_, i) in &r.injuries {
            let e = by_kind.entry(i.kind.name()).or_default();
            e[0] += 1.0;
            if i.weeks >= 1.0 {
                e[1] += 1.0;
            }
            if i.played > 0 {
                on[0] += 1.0;
                on[1] += i.played as f64;
            }
            if let Some(b) = i.again {
                worse[0] += 1.0;
                worse[1] += b;
                worse[2] += i.weeks;
                *worse_kind.entry(i.kind.name()).or_default() += 1.0;
            }
            if i.kind == K::Concussion {
                if i.played > 0 {
                    conc_on[0] += 1.0;
                    conc_on[1] += i.weeks;
                    conc_on[2] += i.played as f64;
                } else if !i.plays_on && i.back.is_none() {
                    conc_out[0] += 1.0;
                    conc_out[1] += i.weeks;
                }
            }
        }
    }
    println!(
        "re-injury (engine gaps item 17): each kind a thousand men's snaps, all / 1+ week; made worse in the game:"
    );
    for (k, e) in &by_kind {
        println!(
            "  {k:<18} {:.4} {:.4}  made worse {:.4} a team game",
            e[0] * 1000.0 / snaps,
            e[1] * 1000.0 / snaps,
            worse_kind.get(k).copied().unwrap_or(0.0) / tg
        );
    }
    let mean = |a: f64, n: f64| if n > 0.0 { a / n } else { 0.0 };
    println!(
        "  men who played on a hurt part {:.3} a team game ({:.1} snaps on it); made it worse {:.4} a team game ({:.3} of them), {:.2} weeks before and {:.2} after",
        on[0] / tg,
        mean(on[1], on[0]),
        worse[0] / tg,
        mean(worse[0], on[0]),
        mean(worse[1], worse[0]),
        mean(worse[2], worse[0])
    );
    println!(
        "  concussions taken out at once {:.3} a team game, {:.2} weeks; played on {:.4} a team game ({:.1} snaps), {:.2} weeks",
        conc_out[0] / tg,
        mean(conc_out[1], conc_out[0]),
        conc_on[0] / tg,
        mean(conc_on[2], conc_on[0]),
        mean(conc_on[1], conc_on[0])
    );
}

/// A rate's spread between men with `min` or more tries, the binomial noise
/// of each man's count taken out: (men, pooled rate, true sd). Each row is
/// (hits, tries).
fn true_sd(rows: &[(f64, f64)], min: f64) -> (usize, f64, f64) {
    let r: Vec<&(f64, f64)> = rows.iter().filter(|x| x.1 >= min).collect();
    let n = r.len();
    if n < 3 {
        return (n, 0.0, 0.0);
    }
    let pb = r.iter().map(|x| x.0).sum::<f64>() / r.iter().map(|x| x.1).sum::<f64>();
    let p: Vec<f64> = r.iter().map(|x| x.0 / x.1).collect();
    let m = p.iter().sum::<f64>() / n as f64;
    let var = p.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / (n - 1) as f64;
    let noise = r.iter().map(|x| pb * (1.0 - pb) / x.1).sum::<f64>() / n as f64;
    (n, pb, (var - noise).max(0.0).sqrt())
}

/// The slope of y on x and their correlation, over (x, y) rows.
fn slope(rows: &[(f64, f64)]) -> (f64, f64) {
    let n = rows.len().max(1) as f64;
    let (mx, my) = (rows.iter().map(|r| r.0).sum::<f64>() / n, rows.iter().map(|r| r.1).sum::<f64>() / n);
    let sxy: f64 = rows.iter().map(|r| (r.0 - mx) * (r.1 - my)).sum();
    let sxx: f64 = rows.iter().map(|r| (r.0 - mx).same_powi(2)).sum();
    let syy: f64 = rows.iter().map(|r| (r.1 - my).same_powi(2)).sum();
    (sxy / sxx.max(1e-9), sxy / (sxx * syy).sqrt().max(1e-9))
}

/// AFM_RECDIAG=1: the spread between receivers (scheme-fit lane SF4, items
/// 6 and 25). Every man with 40 or more targets (12 or more contested: under
/// a yard of separation at the catch, picks left out), with the binomial
/// noise of his counts taken out, beside the real NFL's receiver seasons
/// (FTN charting 2022-24 joined to nflverse play by play and rosters, the
/// same cuts), the slope of drops on Catching, and the forty's slopes of his
/// aDOT and deep targets across men with 40 or more targets, so read it at
/// the NFL.
fn rec_diag(results: &[afm_engine::game::GameResult], teams: &[afm_engine::game::GameTeam]) {
    use afm_engine::attributes::Attr;
    use afm_engine::positions::Position as P;
    let who: std::collections::HashMap<u32, (P, f64, f64, f64, f64)> = teams
        .iter()
        .flat_map(|t| {
            t.players.iter().map(|p| {
                (p.id, (p.position, p.height, p.attrs.get(Attr::Speed), p.forty(), p.attrs.get(Attr::Catching)))
            })
        })
        .collect();
    // Per man: [targets, catches, drops, contested, contested catches, and
    // over the throws not picked (a pick keeps no separation) separation,
    // its square and the throws; then air yards and targets 20+ yards
    // downfield].
    let mut by = std::collections::BTreeMap::<u32, [f64; 10]>::new();
    for r in results {
        for p in &r.stats.plays {
            if p.nullified || p.kind != PlayType::Pass || p.throw_away {
                continue;
            }
            let Some(t) = p.target else { continue };
            let e = by.entry(t).or_default();
            e[0] += 1.0;
            e[1] += f64::from(u8::from(p.complete));
            e[2] += f64::from(u8::from(p.drop));
            if p.separation < 1.0 && !p.interception {
                e[3] += 1.0;
                e[4] += f64::from(u8::from(p.complete));
            }
            if !p.interception {
                e[5] += p.separation;
                e[6] += p.separation * p.separation;
                e[7] += 1.0;
            }
            e[8] += p.air_yards;
            e[9] += f64::from(u8::from(p.air_yards >= 20.0));
        }
    }
    println!(
        "\nReceivers (AFM_RECDIAG): men with 40+ targets (12+ contested), each man's binomial noise taken out; real: NFL receiver seasons, FTN charting 2022-24 with nflverse"
    );
    // Real: contested share, contested catch rate, drops a target, and the
    // true sd of the catch rate, contested catch rate (too few real backs
    // reach 12 contested) and drops a target; the height slopes (an inch)
    // of the contested catch rate and share.
    // The forty's slopes (a 0.1 s) of aDOT and of the share of targets 20+
    // yards downfield (`data/real-world/ab_real.json`, nflverse 2018-25 with
    // combine forties, 40+ targets; too few backs ran a forty for it).
    let real = [
        (P::WR, [0.170, 0.462, 0.0345, 0.0567, 0.0888, 0.0054], Some([0.0072, 0.0107]), Some([-0.79, -0.0285])),
        (P::TE, [0.137, 0.511, 0.0369, 0.0330, 0.1135, 0.0101], Some([-0.0157, 0.0128]), Some([-0.31, f64::NAN])),
        (P::RB, [0.054, 0.513, 0.0487, 0.0358, f64::NAN, 0.0112], None, None),
    ];
    for (pos, r, ht, fr) in real {
        let men: Vec<(u32, [f64; 10])> =
            by.iter().filter(|(id, _)| who.get(id).map(|w| w.0) == Some(pos)).map(|(&id, &v)| (id, v)).collect();
        let sum = |k: usize| men.iter().map(|m| m.1[k]).sum::<f64>();
        let rows = |a: usize, b: usize| men.iter().map(|m| (m.1[a], m.1[b])).collect::<Vec<_>>();
        let (n, _, sd_cat) = true_sd(&rows(1, 0), 40.0);
        let (_, _, sd_drop) = true_sd(&rows(2, 0), 40.0);
        let (nc, _, sd_cont) = true_sd(&rows(4, 3), 12.0);
        println!(
            "  {pos:?}: {n} men; contested {:.1}% of targets (real {:.1}), caught {:.1}% (real {:.1}); dropped {:.2}% of targets (real {:.2})",
            100.0 * sum(3) / sum(0).max(1.0),
            100.0 * r[0],
            100.0 * sum(4) / sum(3).max(1.0),
            100.0 * r[1],
            100.0 * sum(2) / sum(0).max(1.0),
            100.0 * r[2]
        );
        println!(
            "      true sd between men: catch rate {:.1} pts (real {:.1}), contested catch rate {:.1} ({nc} men, real {}), drops a target {:.2} (real {:.2})",
            100.0 * sd_cat,
            100.0 * r[3],
            100.0 * sd_cont,
            if r[4].is_nan() { "too few".to_string() } else { format!("{:.1}", 100.0 * r[4]) },
            100.0 * sd_drop,
            100.0 * r[5]
        );
        let ht_of = |id: u32| who.get(&id).map(|w| w.1).unwrap_or(0.0);
        let cc: Vec<(f64, f64)> =
            men.iter().filter(|m| m.1[3] >= 12.0).map(|m| (ht_of(m.0), m.1[4] / m.1[3])).collect();
        let share: Vec<(f64, f64)> =
            men.iter().filter(|m| m.1[0] >= 40.0).map(|m| (ht_of(m.0), m.1[3] / m.1[0])).collect();
        let sep: Vec<(f64, f64)> = men
            .iter()
            .filter(|m| m.1[7] >= 40.0)
            .map(|m| (who.get(&m.0).map(|w| w.2).unwrap_or(0.0), m.1[5] / m.1[7]))
            .collect();
        // Separation's spread between men: the variance of their means less
        // the mean of each man's own variance over his throws.
        let (sep_m, sep_noise) = {
            let k = sep.len().max(2) as f64;
            let m = sep.iter().map(|x| x.1).sum::<f64>() / k;
            let var = sep.iter().map(|x| (x.1 - m).same_powi(2)).sum::<f64>() / (k - 1.0);
            let noise = men
                .iter()
                .filter(|m| m.1[7] >= 40.0)
                .map(|m| (m.1[6] / m.1[7] - (m.1[5] / m.1[7]).same_powi(2)) / m.1[7])
                .sum::<f64>()
                / k;
            (m, (var - noise).max(0.0).sqrt())
        };
        let real_ht = |k: usize| ht.map(|h| format!(" (real {:+.2})", 100.0 * h[k])).unwrap_or_default();
        println!(
            "      an inch of height: contested catch rate {:+.2} pts{}, contested share {:+.2}{}",
            100.0 * slope(&cc).0,
            real_ht(0),
            100.0 * slope(&share).0,
            real_ht(1),
        );
        println!(
            "      separation at the catch {sep_m:.2} yd, true sd {sep_noise:.2} (real WR 0.42, Next Gen Stats 2018-25), {:+.3} yd a 10 points of Speed (correlation {:+.2}, real about none)",
            10.0 * slope(&sep).0,
            slope(&sep).1
        );
        // Drops on Catching across men with 40 or more targets: the slope,
        // the spread of Catching between them, and the drops' spread that
        // Catching alone gives (slope × that spread), beside the true sd above.
        let hands: Vec<(f64, f64)> = men
            .iter()
            .filter(|m| m.1[0] >= 40.0)
            .map(|m| (who.get(&m.0).map(|w| w.4).unwrap_or(0.0), m.1[2] / m.1[0]))
            .collect();
        let sd_hands = {
            let k = hands.len().max(2) as f64;
            let m = hands.iter().map(|x| x.0).sum::<f64>() / k;
            (hands.iter().map(|x| (x.0 - m).same_powi(2)).sum::<f64>() / (k - 1.0)).sqrt()
        };
        println!(
            "      a 10 points of Catching: drops a target {:+.2} pts; Catching spreads {:.1} points between them, so it alone spreads drops {:.2}",
            1000.0 * slope(&hands).0,
            sd_hands,
            100.0 * slope(&hands).0.abs() * sd_hands
        );
        if let Some(fr) = fr {
            let forty_of = |id: u32| who.get(&id).map(|w| w.3).unwrap_or(0.0);
            let fast: Vec<&(u32, [f64; 10])> = men.iter().filter(|m| m.1[0] >= 40.0).collect();
            let adot: Vec<(f64, f64)> = fast.iter().map(|m| (forty_of(m.0), m.1[8] / m.1[0])).collect();
            let deep: Vec<(f64, f64)> = fast.iter().map(|m| (forty_of(m.0), m.1[9] / m.1[0])).collect();
            let real_deep = if fr[1].is_nan() { String::new() } else { format!(" (real {:+.2})", 100.0 * fr[1]) };
            println!(
                "      a 0.1 s slower forty: aDOT {:+.2} yd (real {:+.2}), targets 20+ yards {:+.2} pts{real_deep}",
                0.1 * slope(&adot).0,
                fr[0],
                10.0 * slope(&deep).0,
            );
            let k = fast.len().max(2) as f64;
            let mean = |v: &[(f64, f64)], f: fn(&(f64, f64)) -> f64| v.iter().map(f).sum::<f64>() / k;
            let m40 = mean(&adot, |x| x.0);
            let sd40 = (adot.iter().map(|x| (x.0 - m40).same_powi(2)).sum::<f64>() / (k - 1.0)).sqrt();
            println!(
                "      the same men: forty {m40:.2} s (sd {sd40:.3}), aDOT {:.2} yd, targets 20+ yards {:.1}%",
                mean(&adot, |x| x.1),
                100.0 * mean(&deep, |x| x.1),
            );
        }
    }
}

/// AFM_PICKS=1: where picks and breakups come from (scheme-fit lane SF5,
/// items 15 to 17, and the catch point lane, 2026-12-25), over every targeted
/// throw in the league: throws, picks, catches and breakups by air yards, who
/// picks them off (all, behind man coverage, by band), how often a man holds
/// a ball he gets a hand on, the linemen's picks made while in a block, and
/// breakups a 100 targeted throws by position with picks left out. Real: the
/// NFL 2022-25 (`data/real-world/catch_point.json`; its targets, so without
/// throwaways and spikes, and the line's share with 3-4 outside linebackers).
fn pick_diag(
    results: &[afm_engine::game::GameResult],
    pos_of: &std::collections::HashMap<u32, afm_engine::positions::Position>,
) {
    use afm_engine::positions::Position as P;
    // 0 the line (tackles and edges), 1 linebackers, 2 corners, 3 safeties, 4 anyone else.
    let grp = |id: Option<u32>| match id.and_then(|i| pos_of.get(&i)) {
        Some(P::DT | P::EDGE) => 0,
        Some(P::LB) => 1,
        Some(P::CB) => 2,
        Some(P::S) => 3,
        _ => 4,
    };
    // Upper end of each band, its name, and the real share of throws, picked,
    // caught, broken up, broken up by the line (%), and each group's share of
    // the band's picks.
    type Band = (f64, &'static str, [f64; 5], [f64; 4]);
    const BANDS: [Band; 5] = [
        (0.0, "behind the line", [17.8, 0.75, 82.9, 8.1, 5.9], [67.0, 13.0, 9.0, 11.0]),
        (10.0, "0-9", [49.9, 1.44, 74.4, 9.2, 1.8], [8.0, 25.0, 37.0, 30.0]),
        (20.0, "10-19", [20.7, 3.69, 57.8, 13.6, 0.9], [1.0, 17.0, 39.0, 43.0]),
        (30.0, "20-29", [7.2, 5.54, 41.5, 15.8, 0.5], [0.0, 5.0, 39.0, 57.0]),
        (f64::INFINITY, "30+", [4.4, 6.95, 30.3, 17.2, 0.1], [0.0, 2.0, 41.0, 57.0]),
    ];
    // Per band: throws, picks, completions, breakups by the line, by the back seven.
    let mut band = [[0.0f64; 5]; 5];
    let mut int_by = [[0.0f64; 5]; 2];
    // Picks by band and the interceptor's group (scheme-fit lane SF6).
    let mut int_band = [[0.0f64; 5]; 5];
    let mut pbu_by = [0.0f64; 5];
    let (mut tgt, mut dl_blk, mut drops) = (0.0f64, 0.0f64, 0.0f64);
    for r in results {
        for p in &r.stats.plays {
            if p.nullified || p.kind != PlayType::Pass || p.throw_away || p.target.is_none() {
                continue;
            }
            tgt += 1.0;
            let b = BANDS.iter().position(|x| p.air_yards < x.0).unwrap_or(4);
            band[b][0] += 1.0;
            band[b][2] += f64::from(u8::from(p.complete));
            drops += f64::from(u8::from(p.drop));
            if p.interception {
                band[b][1] += 1.0;
                let g = grp(p.interceptor);
                int_by[0][g] += 1.0;
                int_band[b][g] += 1.0;
                if p.coverage_man {
                    int_by[1][g] += 1.0;
                }
                if g == 0 && p.interceptor.is_some_and(|id| p.blocks.iter().any(|x| x.1 == id)) {
                    dl_blk += 1.0;
                }
            } else if p.pbu.is_some() && !p.complete {
                let g = grp(p.pbu);
                pbu_by[g] += 1.0;
                band[b][if g == 0 { 3 } else { 4 }] += 1.0;
            }
        }
    }
    let picks: f64 = int_by[0].iter().sum();
    let per = |x: f64| 100.0 * x / tgt.max(1.0);
    println!(
        "\nWhere picks and breakups come from (AFM_PICKS): {tgt:.0} targeted throws, picked {:.2}% (real 2.33%), caught {:.1}% (68.1%), broken up {:.1}% (10.7%)",
        per(picks),
        per(band.iter().map(|b| b[2]).sum()),
        per(pbu_by.iter().sum())
    );
    println!(
        "  bands by the book's air yards, where the ball came down (real: where the target was, so a miss lands in another band)"
    );
    for (b, (_, name, real, _)) in band.iter().zip(&BANDS) {
        let n = b[0].max(1.0) / 100.0;
        println!(
            "  {name:<16} share {:5.1}% ({:4.1}%)  picked {:5.2}% ({:4.2}%)  caught {:5.1}% ({:4.1}%)  broken up {:5.2} ({:5.2})  by the line {:4.2} ({:4.2})",
            per(b[0]),
            real[0],
            b[1] / n,
            real[1],
            b[2] / n,
            real[2],
            (b[3] + b[4]) / n,
            real[3],
            b[3] / n,
            real[4]
        );
    }
    let who = |name: &str, row: &[f64; 5], real: &[f64; 4]| {
        let n = row.iter().sum::<f64>().max(1.0) / 100.0;
        println!(
            "  picks {name:<16} ({:.0}): line {:4.1}% ({:.0}%), linebackers {:4.1}% ({:.0}%), corners {:4.1}% ({:.0}%), safeties {:4.1}% ({:.0}%)",
            100.0 * n,
            row[0] / n,
            real[0],
            row[1] / n,
            real[1],
            row[2] / n,
            real[2],
            row[3] / n,
            real[3]
        );
    };
    who("in all", &int_by[0], &[7.0, 15.0, 37.0, 41.0]);
    who("behind man", &int_by[1], &[7.0, 11.0, 40.0, 42.0]);
    for (row, (_, name, _, real)) in int_band.iter().zip(&BANDS) {
        who(name, row, real);
    }
    println!("  the line's picks made while in a block: {dl_blk:.0} of {:.0}", int_by[0][0]);
    println!(
        "  breakups a 100 targeted throws, picks left out: the line {:.2} (real 2.15), linebackers {:.2} (1.52), corners {:.2} (4.79), safeties {:.2} (2.28); drops {:.2}",
        per(pbu_by[0]),
        per(pbu_by[1]),
        per(pbu_by[2]),
        per(pbu_by[3]),
        per(drops)
    );
    let held = |g: usize| 100.0 * int_by[0][g] / (int_by[0][g] + pbu_by[g]).max(1.0);
    println!(
        "  a man holds what he gets a hand on: linebackers {:.0}% (real 19%), corners {:.0}% (15%), safeties {:.0}% (30%)",
        held(1),
        held(2),
        held(3)
    );
}

/// AFM_DOUBLES=1: double teams on the pass rush, a star rusher's pull on his
/// partners (gap test 2026-12-05; the double-team tally lane). A double team
/// as ESPN counts one from NFL Next Gen Stats: two blockers on a rusher for
/// 0.4 s or more in one block, a back or tight end counting
/// (`chart::Rep::double_team`). Each group's rushes doubled, the rusher the
/// protection slid to (`chart::Rusher::STAR`, the plan's star) and whether
/// he was the defense's best rusher as the plan rates them (`calling::
/// make_plan`, `HELP_GAP`), the star's line mates on his snaps against the
/// snaps nobody was named, and the most doubled men against ESPN's marks
/// (`data/real-world/double_teams.json`). It reads the line chart, which
/// only watches; a game plays the same with it.
fn doubles_read(
    results: &[afm_engine::game::GameResult],
    teams: &[afm_engine::game::GameTeam],
    pairs: &[(usize, usize)],
) {
    use afm_engine::game::stats::PlayType;
    use afm_engine::positions::Position as P;
    use afm_engine::spots::Spot;
    use std::collections::HashMap;
    // Each man's group (edges, interior linemen, linebackers, backs) and
    // his rating at his group's spot, as the plan reads a rusher.
    let group = |p: P| match p {
        P::EDGE => Some(0),
        P::DT => Some(1),
        P::LB => Some(2),
        P::CB | P::S => Some(3),
        _ => None,
    };
    let who: Vec<HashMap<u32, (usize, f64)>> = teams
        .iter()
        .map(|t| {
            t.players
                .iter()
                .filter_map(|p| {
                    let g = group(p.position)?;
                    let r = match g {
                        0 => p.spot_r[Spot::EDGE.index()],
                        1 => p.spot_r[Spot::DT.index()],
                        _ => 0.0,
                    };
                    Some((p.id, (g, r)))
                })
                .collect()
        })
        .collect();
    // The defense's best rusher of its two best edges and two best inside
    // men, and the offense's two best tackles at left tackle (the plan's
    // read without its film error, `flow::make_plans`).
    let top = |t: &afm_engine::game::GameTeam, pos: P, sp: Spot, n: usize| -> Vec<(u32, f64)> {
        let mut v: Vec<(u32, f64)> =
            t.players.iter().filter(|p| p.position == pos).map(|p| (p.id, p.spot_r[sp.index()])).collect();
        v.sort_by(|a, b| b.1.same_cmp(&a.1));
        v.truncate(n);
        v
    };
    let best: Vec<(u32, f64)> = teams
        .iter()
        .map(|t| {
            let mut v = top(t, P::EDGE, Spot::EDGE, 2);
            v.extend(top(t, P::DT, Spot::DT, 2));
            v.into_iter().max_by(|a, b| a.1.same_cmp(&b.1)).unwrap_or((0, 0.0))
        })
        .collect();
    let tackles: Vec<f64> = teams
        .iter()
        .map(|t| {
            let v = top(t, P::OT, Spot::LT, 2);
            v.iter().map(|x| x.1).sum::<f64>() / v.len().max(1) as f64
        })
        .collect();
    #[derive(Default, Clone, Copy)]
    struct Cell {
        n: f64,
        dbl: f64,
        two: f64,
        chip: f64,
        star: f64,
        press: f64,
        press_dbl: f64,
        sacks: f64,
    }
    impl Cell {
        fn add(&mut self, dbl: bool, two: bool, chip: bool, star: bool, press: bool, sack: f64) {
            self.n += 1.0;
            self.dbl += dbl as u8 as f64;
            self.two += two as u8 as f64;
            self.chip += chip as u8 as f64;
            self.star += star as u8 as f64;
            self.press += press as u8 as f64;
            self.press_dbl += (press && dbl) as u8 as f64;
            self.sacks += sack;
        }
    }
    const GROUPS: [&str; 4] = ["edges", "interior linemen", "linebackers", "defensive backs"];
    let mut cells = [Cell::default(); 4];
    // The star when named, his line mates on those snaps and the line's
    // men on snaps nobody was named, each split edges and inside men.
    let mut star_c = [Cell::default(); 2];
    let mut mates = [Cell::default(); 2];
    let mut alone = [Cell::default(); 2];
    let mut men: HashMap<(usize, u32), Cell> = HashMap::new();
    // Dropbacks, the ones with a star named and the ones he was the best
    // rusher, by the best rusher's gap over the offense's tackles: under 0,
    // 0-3, 3-6 and 6 points or more.
    let mut drops = [[0.0f64; 3]; 4];
    let mut star_edge = 0.0;
    let mut charted = 0.0;
    let tg = 2.0 * results.len() as f64;
    for (g, r) in results.iter().enumerate() {
        let (h, a) = pairs[g];
        let ts = [h, a];
        for p in r.stats.plays.iter().filter(|p| !p.nullified) {
            if !matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) || p.rushed == 0 {
                continue;
            }
            let Some(chart) = p.line.as_ref() else { continue };
            charted += 1.0;
            let (ot, dt) = (ts[p.offense], ts[1 - p.offense]);
            let star = chart.rush.iter().find(|x| x.star()).map(|x| x.id);
            let gap = best[dt].1 - tackles[ot];
            let b = [0.0, 3.0, 6.0].iter().filter(|&&x| gap >= x).count();
            drops[b][0] += 1.0;
            if let Some(s) = star {
                drops[b][1] += 1.0;
                drops[b][2] += (s == best[dt].0) as u8 as f64;
                star_edge += who[dt].get(&s).is_some_and(|x| x.0 == 0) as u8 as f64;
            }
            let share = if p.sackers.len() > 1 { 0.5 } else { 1.0 };
            for (k, id) in p.on_field[1].iter().enumerate() {
                if p.rushed >> k & 1 == 0 {
                    continue;
                }
                let Some(&(w, _)) = who[dt].get(id) else { continue };
                let reps = chart.reps.iter().filter(|x| x.defender == *id && x.pass());
                let (mut dbl, mut two) = (false, false);
                for x in reps {
                    dbl |= x.double_team();
                    two |= x.dbl > 0 || x.double();
                }
                let flags = chart.rush.iter().find(|x| x.id == *id);
                let chip = flags.is_some_and(|x| x.chipped());
                let is_star = flags.is_some_and(|x| x.star());
                let sacked = p.sackers.iter().take(2).any(|s| s == id);
                let press = p.pressures.contains(id) || p.hits.contains(id) || sacked;
                let sack = if sacked { share } else { 0.0 };
                cells[w].add(dbl, two, chip, is_star, press, sack);
                men.entry((dt, *id)).or_default().add(dbl, two, chip, is_star, press, sack);
                if w < 2 {
                    if is_star {
                        star_c[w].add(dbl, two, chip, true, press, sack);
                    } else if star.is_some() {
                        mates[w].add(dbl, two, chip, false, press, sack);
                    } else {
                        alone[w].add(dbl, two, chip, false, press, sack);
                    }
                }
            }
        }
    }
    let dt: Value = serde_json::from_str(include_str!("../../../../data/real-world/double_teams.json")).unwrap();
    let f = |x: &Value| x.as_f64().unwrap_or(f64::NAN);
    println!(
        "\n=== Double teams on the pass rush (AFM_DOUBLES) {tg:.0} team games, {charted:.0} charted dropbacks ==="
    );
    println!(
        "a double team as ESPN counts one (NFL Next Gen Stats): two blockers on a rusher for 0.4 s or more in one block, a back or tight end counting; a rush is a dropback he rushed on, a pressure a hurry, a hit or a sack"
    );
    let pct = |x: f64, n: f64| if n > 0.0 { format!("{:5.1}%", 100.0 * x / n) } else { "    –".into() };
    let row = |label: &str, c: &Cell| {
        println!(
            "  {label:<34} {:6.2} | {} | {} | {} | {} | {} | {} | {:5.2}",
            c.n / tg,
            pct(c.dbl, c.n),
            pct(c.two, c.n),
            pct(c.chip, c.n),
            pct(c.star, c.n),
            pct(c.press - c.press_dbl, c.n - c.dbl),
            pct(c.press_dbl, c.dbl),
            100.0 * c.sacks / c.n.max(1.0),
        );
    };
    println!(
        "by group: rushes a team game | doubled (0.4 s+) | two blockers at all | chipped | the protection's star | pressures a rush when single | when doubled | sacks a 100 rushes"
    );
    for (w, name) in GROUPS.iter().enumerate() {
        row(name, &cells[w]);
    }
    let named: f64 = drops.iter().map(|x| x[1]).sum();
    let drops_n: f64 = drops.iter().map(|x| x[0]).sum();
    println!(
        "the protection slid to a star on {} of dropbacks; the star was the defense's best rusher (its two best edges and inside men against the offense's two best tackles, as the plan rates them before its film error) on {} of them; an edge on {}",
        pct(named, drops_n),
        pct(drops.iter().map(|x| x[2]).sum(), named),
        pct(star_edge, named),
    );
    println!(
        "  by the best rusher's edge over the offense's tackles: share of dropbacks | slid to a star | to the best rusher"
    );
    for (b, name) in ["under 0 points", "0 to 3 points", "3 to 6 points", "6 points or more"].iter().enumerate() {
        println!(
            "    {name:<18} {} | {} | {}",
            pct(drops[b][0], drops_n),
            pct(drops[b][1], drops[b][0]),
            pct(drops[b][2], drops[b][0])
        );
    }
    println!(
        "the star and his line mates: rushes a team game | doubled | two blockers at all | chipped | the protection's star | pressures a rush when single | when doubled | sacks a 100 rushes"
    );
    for (w, name) in ["edges", "inside men"].iter().enumerate() {
        row(&format!("the star, {name}"), &star_c[w]);
        row(&format!("his line mates, {name}"), &mates[w]);
        row(&format!("nobody named, {name}"), &alone[w]);
    }
    if let Some(x) = dt["partner"].as_array().and_then(|v| v.first()) {
        println!(
            "    real: {} beside {} in {}, doubled on under {:.0}% of his rushes (ESPN)",
            x["player"].as_str().unwrap_or(""),
            x["beside"].as_str().unwrap_or(""),
            f(&x["season"]),
            100.0 * f(&x["rate_under"])
        );
    }
    // The most doubled men with a starter's rushes: ESPN's leaderboards
    // ask about 200 pass rushes a 17-game season.
    let per_team = tg / teams.len().max(1) as f64;
    let min = 200.0 * per_team / 17.0;
    println!(
        "the most doubled men with {min:.0} rushes or more (ESPN's 200 a season over {per_team:.1} games a team): team, id, rating at his spot | rushes | doubled | the protection's star | pressures a rush | sacks"
    );
    for (w, key) in [(0usize, "edges"), (1, "interior")] {
        let mut v: Vec<(&(usize, u32), &Cell)> =
            men.iter().filter(|(k, c)| c.n >= min && who[k.0].get(&k.1).is_some_and(|x| x.0 == w)).collect();
        v.sort_by(|a, b| (b.1.dbl / b.1.n).same_cmp(&(a.1.dbl / a.1.n)).then(a.0.cmp(b.0)));
        println!("  {} ({} men)", GROUPS[w], v.len());
        for (i, (k, c)) in v.iter().take(8).enumerate() {
            println!(
                "    {:>2}. {:<22} {:>7} {:5.1} | {:5.0} | {} | {} | {} | {:4.1}",
                i + 1,
                teams[k.0].name,
                k.1,
                who[k.0][&k.1].1,
                c.n,
                pct(c.dbl, c.n),
                pct(c.star, c.n),
                pct(c.press, c.n),
                c.sacks
            );
        }
        let at = |r: usize| v.get(r - 1).map_or(f64::NAN, |x| 100.0 * x.1.dbl / x.1.n);
        let mid = v.get(v.len() / 2).map_or(f64::NAN, |x| 100.0 * x.1.dbl / x.1.n);
        println!(
            "    doubled by rank: 1st {:.1}%, 2nd {:.1}%, 4th {:.1}%, 8th {:.1}%, 16th {:.1}%, the middle man {:.1}%",
            at(1),
            at(2),
            at(4),
            at(8),
            at(16),
            mid
        );
        let marks: Vec<String> = dt[key]
            .as_array()
            .map(|v| {
                v.iter()
                    .map(|x| {
                        format!(
                            "{} {:.1}% ({}, rank {})",
                            x["player"].as_str().unwrap_or(""),
                            100.0 * f(&x["rate"]),
                            f(&x["season"]),
                            f(&x["rank"])
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        println!("    real (ESPN): {}", marks.join("; "));
    }
}

/// The scrimmage snaps of the games as CSV rows for `run_answers.py` (AFM_GASH):
/// the situation, the call, what came of it and how the defense lined up,
/// with the columns the real NFL's rows have.
fn gash_rows(results: &[afm_engine::game::GameResult], sides: &[(usize, usize)], sharp: &[f64], path: &str) {
    use std::fmt::Write;
    let mut out = String::from(
        "g,off,de,sharp,q,down,togo,yl,sd,hl,run,epa,yds,wr,db,box,two,man,five,front,call,te,ngun,motion,passer,route,target,air,kind,cmp,hit,ttt,pick,press,first,drop,pbu,sep\n",
    );
    for (g, r) in results.iter().enumerate() {
        for p in &r.stats.plays {
            let run = p.kind == PlayType::Run;
            if p.nullified
                || p.down == 0
                || !matches!(p.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble)
            {
                continue;
            }
            let o = p.offense.min(1);
            let ids = [sides[g].0, sides[g].1];
            // The real rows' two-high is Cover 2, 4, 6 and 2-man; nothing
            // on a run, where no coverage is charted.
            let cov = p.defense_call.split(',').next().unwrap_or("").to_lowercase();
            let two = ["cover 2", "tampa", "cover 4", "quarters", "cover 6", "2-man"].iter().any(|c| cov.contains(c));
            let half = p.clock + if p.quarter % 2 == 1 { 900.0 } else { 0.0 };
            let wr = match p.personnel.as_str() {
                "10" => 4,
                "11" => 3,
                "12" | "21" => 2,
                _ => 1,
            };
            let te = match p.personnel.as_str() {
                "13" => 3,
                "12" | "22" => 2,
                "10" => 0,
                _ => 1,
            };
            let backs = p.roles[1].iter().filter(|&&s| (8..=13).contains(&s)).count();
            let pass = |x: bool| if run { String::new() } else { (x as u8).to_string() };
            let _ = writeln!(
                out,
                "{g},{},{},{:.1},{},{},{:.1},{:.1},{},{:.0},{},{:.3},{:.1},{wr},{backs},{},{},{},{},{},{},{te},{},{},{},{},{},{:.1},{},{},{},{:.3},{},{},{},{},{},{:.2}",
                ids[o],
                ids[1 - o],
                sharp[ids[1 - o]],
                p.quarter,
                p.down,
                p.togo,
                p.yardline_100,
                p.score[o] - p.score[1 - o],
                half,
                run as u8,
                p.epa,
                p.yards,
                p.box_count,
                pass(two),
                pass(p.coverage_man),
                pass(p.rushed.count_ones() >= 5),
                p.defense_call.replace(',', "/"),
                p.call.replace(',', "/"),
                !p.under_center as u8,
                (p.call.contains("motion") || p.call.starts_with("shift")) as u8,
                p.passer.unwrap_or(0),
                p.route,
                p.target.unwrap_or(0),
                p.air_yards,
                match p.kind {
                    PlayType::Run => 'r',
                    PlayType::Sack => 's',
                    PlayType::Scramble => 'c',
                    _ => 'p',
                },
                p.complete as u8,
                p.hits.len(),
                p.time_to_throw,
                p.interception as u8,
                p.pressured as u8,
                p.first_look.as_ref().map_or(0, |f| f.man),
                p.drop as u8,
                p.pbu.is_some() as u8,
                p.separation,
            );
        }
    }
    std::fs::write(path, out).expect("AFM_GASH file");
}

/// Calls by score and clock (late-game calling, realism audit item 11): on
/// first and second down, the pass rate (sacks and scrambles are passes)
/// and turnovers a play by the offense's margin in five windows, against
/// nflverse 2021-25 or cfbfastR's FBS 2023-24 (`late_calls.json`). Every
/// level below the NFL reads the FBS line; high school has no real play
/// by play. The clock windows are the game clock's, so a high school
/// fourth quarter's first window is 12:00 to 8:00.
fn late_calls(results: &[afm_engine::game::GameResult], level: Level) {
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/late_calls.json")).unwrap();
    let real = &real[if level == Level::NFL { "nfl" } else { "fbs" }];
    let bins: [(i32, i32, &str); 9] = [
        (-99, -17, "down 17+"),
        (-16, -9, "down 9-16"),
        (-8, -4, "down 4-8"),
        (-3, -1, "down 1-3"),
        (0, 0, "tied"),
        (1, 3, "up 1-3"),
        (4, 8, "up 4-8"),
        (9, 16, "up 9-16"),
        (17, 99, "up 17+"),
    ];
    let windows = ["Q1", "Q2", "Q3", "Q4 15:00-8:00", "Q4 8:00-2:00"];
    // [window][bin] = (passes, turnovers, plays, interceptions)
    let mut t = [[(0.0f64, 0.0f64, 0.0f64, 0.0f64); 9]; 5];
    for r in results {
        for pl in &r.stats.plays {
            let pass = match pl.kind {
                PlayType::Pass | PlayType::Sack | PlayType::Scramble => true,
                PlayType::Run => false,
                _ => continue,
            };
            if !(1..=2).contains(&pl.down) {
                continue;
            }
            let w = match pl.quarter {
                1 | 3 => pl.quarter as usize - 1,
                2 if pl.clock > 120.0 => 1,
                4 if pl.clock > 480.0 => 3,
                4 if pl.clock > 120.0 => 4,
                _ => continue,
            };
            let o = pl.offense.min(1);
            let m = pl.score[o] - pl.score[1 - o];
            let Some(b) = bins.iter().position(|&(lo, hi, _)| (lo..=hi).contains(&m)) else { continue };
            let c = &mut t[w][b];
            c.0 += pass as u8 as f64;
            c.1 += pl.turnover as u8 as f64;
            c.2 += 1.0;
            c.3 += pl.interception as u8 as f64;
        }
    }
    let src = if level == Level::NFL { "nflverse 2021-25" } else { "cfbfastR FBS 2023-24" };
    println!("Late-game calls (1st and 2nd down; engine / real, {src}):");
    for (wi, w) in windows.iter().enumerate() {
        println!("  {w}");
        for (bi, (_, _, b)) in bins.iter().enumerate() {
            let (p, to, n, i) = t[wi][bi];
            let rr = &real[*w][*b];
            let rp = rr["pass"].as_f64().map_or("  -  ".to_string(), |x| format!("{:.3}", x));
            let rt = rr["to_per_play"].as_f64().map_or("  -  ".to_string(), |x| format!("{:.2}%", 100.0 * x));
            let ri = rr["int_per_pass"].as_f64().map_or("  -  ".to_string(), |x| format!("{:.2}%", 100.0 * x));
            println!(
                "    {b:<10} pass {:.3} / {rp}   turnovers {:.2}% / {rt}   picks a pass {:.2}% / {ri}   plays {n:.0}",
                p / n.max(1.0),
                100.0 * to / n.max(1.0),
                100.0 * i / p.max(1.0)
            );
        }
    }
}

/// `AFM_LOOKS=1`: whom the passer looks at first (lane D06, `first_look`): how
/// often it is the man on the call's card and why when it isn't, his position
/// and how the first looks spread over a team's men, against FTN's charting
/// (2022-25, `data/real-world/checkdowns.json`), and how often a second man is
/// on him.
fn look_read(results: &[afm_engine::game::GameResult], teams: &[afm_engine::game::GameTeam], level: Level) {
    use afm_engine::game::first_look::LookWhy;
    use afm_engine::positions::Position as P;
    use std::collections::{BTreeMap, HashMap};
    let pos: HashMap<u32, P> = teams.iter().flat_map(|t| &t.players).map(|p| (p.id, p.position)).collect();
    let of: HashMap<u32, usize> =
        teams.iter().enumerate().flat_map(|(k, t)| t.players.iter().map(move |p| (p.id, k))).collect();
    let mut why = [0.0f64; 10];
    let (mut n, mut kept, mut two) = (0.0f64, 0.0f64, 0.0f64);
    // By position (receiver, tight end, back): on the card, looked at first,
    // and thrown to on the first look; then each team's.
    let mut kinds = [[0.0f64; 3]; 3];
    let mut by_team: BTreeMap<usize, (BTreeMap<u32, f64>, [f64; 3])> = BTreeMap::new();
    for p in results.iter().flat_map(|g| &g.stats.plays) {
        let Some(l) = p.first_look.as_deref().filter(|_| !p.nullified) else { continue };
        n += 1.0;
        kept += l.as_called() as u8 as f64;
        two += (l.on_him >= 2) as u8 as f64;
        why[match l.why {
            LookWhy::Card => 0,
            LookWhy::Tag(t) => 1 + t as usize,
            LookWhy::Covered(_) => 6,
            LookWhy::Alone => 7,
            LookWhy::Hot => 8,
            LookWhy::Checked(_) => 9,
        }] += 1.0;
        let kind = |id: u32| match pos.get(&id) {
            Some(P::WR) => Some(0),
            Some(P::TE) => Some(1),
            Some(P::RB) => Some(2),
            _ => None,
        };
        if let Some(k) = kind(l.card) {
            kinds[0][k] += 1.0;
        }
        if let Some(k) = kind(l.man) {
            kinds[1][k] += 1.0;
        }
        if l.thrown == 1
            && let Some(t) = p.target
            && let Some(k) = kind(t)
        {
            kinds[2][k] += 1.0;
            let x = by_team.entry(of[&t]).or_default();
            *x.0.entry(t).or_default() += 1.0;
            x.1[k] += 1.0;
        }
    }
    let pc = |v: &[f64]| {
        let all = v.iter().sum::<f64>().max(1.0);
        v.iter().map(|x| format!("{:.1}", 100.0 * x / all)).collect::<Vec<_>>().join(" / ")
    };
    println!("\n=== The first look (AFM_LOOKS, {level:?}) === {n:.0} dropbacks read in order");
    // The even teams are the ones AFM_FEED feeds: set beside a plain run of
    // the same games, what naming one man gains or costs them.
    let mut half = [[0.0f64; 4]; 2];
    for g in results {
        for o in 0..2u8 {
            let mine = g.stats.plays.iter().filter(|p| p.offense == o as usize && !p.nullified);
            let Some(&t) = mine.clone().find_map(|p| of.get(&p.first_look.as_deref()?.card)) else { continue };
            let h = &mut half[t % 2];
            h[0] += 1.0;
            h[1] += g.stats.score[o as usize] as f64;
            for p in mine.filter(|p| p.first_look.is_some()) {
                h[2] += 1.0;
                h[3] += p.epa;
            }
        }
    }
    println!(
        "the even teams (AFM_FEED's) and the odd ones: points a game {:.2} / {:.2}, EPA a dropback read in order {:+.4} / {:+.4}",
        half[0][1] / half[0][0].max(1.0),
        half[1][1] / half[1][0].max(1.0),
        half[0][3] / half[0][2].max(1.0),
        half[1][3] / half[1][2].max(1.0),
    );
    println!(
        "the man on the card is the man he looks at first: {:.1} of 100 | why: card, you, matchup, word, plan, a man who needs the ball, a deep man on the tag, alone outside, hot, checked out of it {}",
        100.0 * kept / n.max(1.0),
        pc(&why),
    );
    println!(
        "receivers / tight ends / backs: on the card {} | looked at first {} | thrown to on the first look {} (real NFL 72 / 23 / 5) | two or more on him {:.1} of 100",
        pc(&kinds[0]),
        pc(&kinds[1]),
        pc(&kinds[2]),
        100.0 * two / n.max(1.0),
    );
    // A second man on a receiver against the same receivers without one: his
    // share of the throws, what a throw to him and the whole dropback gain,
    // and his picks, by man and zone.
    let doubled: std::collections::HashSet<u32> = results
        .iter()
        .flat_map(|g| &g.stats.plays)
        .filter_map(|p| p.first_look.as_deref().map(|l| l.doubled).filter(|&d| d != 0))
        .collect();
    let mut cells = [[[0.0f64; 7]; 2]; 2];
    let mut second = 0.0;
    for g in results {
        for p in &g.stats.plays {
            let Some(l) = p.first_look.as_deref().filter(|_| !p.nullified) else { continue };
            second += (l.doubled != 0) as u8 as f64;
            let on = |id: u32| of.get(&id).is_some_and(|&t| Some(&t) == of.get(&l.card));
            // His teammates' receiver who gets doubled most.
            let Some(man) = doubled.iter().copied().filter(|&d| on(d)).min() else { continue };
            let man = if l.doubled != 0 { l.doubled } else { man };
            // Only plays he is on the field for.
            if !p.on_field[p.offense.min(1)].contains(&man) {
                continue;
            }
            let c = &mut cells[p.coverage_man as usize][(l.doubled != 0) as usize];
            c[0] += 1.0;
            c[1] += p.epa;
            let thrown = matches!(p.kind, PlayType::Pass) && p.target.is_some();
            c[2] += thrown as u8 as f64;
            if thrown && p.target == Some(man) {
                c[3] += 1.0;
                c[4] += p.epa;
                c[5] += p.interception as u8 as f64;
            }
            c[6] += (thrown && p.interception) as u8 as f64;
        }
    }
    // Screens (real NFL, FTN charting with nflverse 2022-25: 8.8 of 100
    // dropbacks; receivers, backs and tight ends 46 / 40 / 14).
    let (mut drops, mut thrown) = (0.0f64, [0.0f64; 3]);
    let mut calls: std::collections::BTreeMap<String, [f64; 2]> = Default::default();
    for p in results.iter().flat_map(|g| &g.stats.plays) {
        let drop = matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
        if p.nullified || !drop {
            continue;
        }
        drops += 1.0;
        let fake = if p.play_action { " off a fake" } else { "" };
        let c = calls.entry(format!("{}{fake}", p.call)).or_default();
        c[0] += 1.0;
        c[1] += p.epa;
        if p.call.contains("screen")
            && let Some(k) = p.target.and_then(|t| match pos.get(&t) {
                Some(P::WR) => Some(0),
                Some(P::TE) => Some(1),
                Some(P::RB) => Some(2),
                _ => None,
            })
        {
            thrown[k] += 1.0;
        }
    }
    let screens: f64 = calls.iter().filter(|k| k.0.contains("screen")).map(|k| k.1[0]).sum();
    println!(
        "screens: {:.1} of 100 dropbacks (real NFL 8.8), to receivers / tight ends / backs {} (real 46 / 14 / 40)",
        100.0 * screens / drops.max(1.0),
        pc(&thrown),
    );
    let mut by: Vec<_> = calls.into_iter().filter(|k| k.1[0] >= 0.002 * drops).collect();
    by.sort_by(|a, b| (b.1[1] / b.1[0]).same_cmp(&(a.1[1] / a.1[0])).then(a.0.cmp(&b.0)));
    let say =
        |k: &(String, [f64; 2])| format!("{} {:+.3} ({:.1})", k.0, k.1[1] / k.1[0], 100.0 * k.1[0] / drops.max(1.0));
    println!("worth a play (and calls of 100 dropbacks): {}", by.iter().map(say).collect::<Vec<_>>().join(" | "));
    println!("a second man on a receiver: {:.1} of 100 dropbacks", 100.0 * second / n.max(1.0));
    for (m, name) in ["zone", "man"].iter().enumerate() {
        for (d, what) in ["alone", "two on him"].iter().enumerate() {
            let c = cells[m][d];
            println!(
                "  {name}, {what}: {:.0} dropbacks at {:+.3} | his share of throws {:.1} at {:+.3} with {:.2} picks of 100 | all picks {:.2}",
                c[0],
                c[1] / c[0].max(1.0),
                100.0 * c[3] / c[2].max(1.0),
                c[4] / c[3].max(1.0),
                100.0 * c[5] / c[3].max(1.0),
                100.0 * c[6] / c[2].max(1.0),
            );
        }
    }
    let (mut top, mut ends): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for (men, k) in by_team.values() {
        let all: f64 = men.values().sum();
        if all >= 100.0 {
            top.push(men.values().copied().fold(0.0, f64::max) / all);
            ends.push(k[1] / all);
        }
    }
    let at = |v: &mut Vec<f64>, q: f64| {
        v.sort_by(f64::same_cmp);
        v.get(((v.len().max(1) - 1) as f64 * q).round() as usize).map_or(f64::NAN, |x| 100.0 * x)
    };
    println!(
        "a team's first-look throws: its top man's share 10th / 50th / 90th {:.1} / {:.1} / {:.1} (real top man 29 on average) | its tight ends' {:.1} / {:.1} / {:.1} (real 15 to 33 for the middle eight in ten)",
        at(&mut top, 0.1),
        at(&mut top, 0.5),
        at(&mut top, 0.9),
        at(&mut ends, 0.1),
        at(&mut ends, 0.5),
        at(&mut ends, 0.9),
    );
}

/// `AFM_BACKS=1`: throws at the backs, the tight ends and the receivers, on
/// man calls, zone calls and both: how many, what they are worth and who was
/// charged with them by where he lined up; and on the man calls, how often
/// each spot had a man of his own when he covered.
fn backs_read(results: &[afm_engine::game::GameResult], teams: &[afm_engine::game::GameTeam]) {
    use afm_engine::game::playbook::ORole;
    use afm_engine::game::scrimmage::DSlot;
    use afm_engine::positions::Position;
    #[derive(Default)]
    struct Cut {
        n: f64,
        caught: f64,
        yards: f64,
        twenty: f64,
        ints: f64,
        who: [f64; 5],
    }
    let spot = |s: u8| {
        [DSlot::Mike, DSlot::Will, DSlot::Sam]
            .iter()
            .position(|d| *d as u8 == s)
            .unwrap_or(if [DSlot::FS, DSlot::SS].iter().any(|d| *d as u8 == s) { 3 } else { 4 })
    };
    let group = |r: u8| match r {
        r if r == ORole::RB as u8 || r == ORole::FB as u8 => 0,
        r if [ORole::TE, ORole::TE2, ORole::TE3].iter().any(|t| *t as u8 == r) => 1,
        _ => 2,
    };
    let mut cuts: [[Cut; 3]; 3] = Default::default();
    // Man calls: each spot's snaps in coverage and those with a man.
    let mut man = [[0.0f64; 2]; 5];
    // Every call, by where he lined up (`DSlot` order).
    let mut covers = [[0.0f64; 2]; 14];
    // The same by his own position, whichever spots he lined up at.
    let own: std::collections::HashMap<u32, Position> =
        teams.iter().flat_map(|t| &t.players).map(|p| (p.id, p.position)).collect();
    let mut usual = [[0.0f64; 2]; 3];
    for p in results.iter().flat_map(|g| &g.stats.plays) {
        if p.nullified || !matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
            continue;
        }
        for (k, &s) in p.roles[1].iter().enumerate().take(16) {
            if s >= DSlot::Sam as u8 && p.rushed & 1 << k == 0 {
                let has = f64::from(u8::from(p.in_man & 1 << k != 0));
                covers[usize::from(s)][0] += 1.0;
                covers[usize::from(s)][1] += has;
                let his = p.on_field[1].get(k).and_then(|id| own.get(id));
                if let Some(u) = his.and_then(|h| [Position::LB, Position::CB, Position::S].iter().position(|x| x == h))
                {
                    usual[u][0] += 1.0;
                    usual[u][1] += has;
                }
                if p.coverage_man {
                    man[spot(s)][0] += 1.0;
                    man[spot(s)][1] += has;
                }
            }
        }
        let Some(t) = p.target.filter(|_| p.kind == PlayType::Pass && !p.throw_away) else { continue };
        let Some(k) = p.on_field[0].iter().position(|&x| x == t) else { continue };
        let g = group(p.roles[0][k]);
        let who = p.defender.and_then(|d| p.on_field[1].iter().position(|&x| x == d)).map(|k| spot(p.roles[1][k]));
        for c in [usize::from(!p.coverage_man), 2] {
            let c = &mut cuts[c][g];
            c.n += 1.0;
            c.ints += f64::from(u8::from(p.interception));
            if p.complete {
                c.caught += 1.0;
                c.yards += p.yards;
                c.twenty += f64::from(u8::from(p.yards >= 20.0));
            }
            if let Some(w) = who {
                c.who[w] += 1.0;
            }
        }
    }
    println!("\n=== Who has the backs and the tight ends (AFM_BACKS) ===");
    println!(
        "  {:16} {:>7} {:>6} {:>6} {:>6} {:>6} {:>6} | charged: {:>5} {:>5} {:>5} {:>6} {:>6}  Mike of Mike+Will",
        "", "throws", "share", "caught", "yards", "20+", "int", "Mike", "Will", "Sam", "safety", "corner"
    );
    for (c, name) in ["man", "zone", "all"].iter().enumerate() {
        let all: f64 = cuts[c].iter().map(|x| x.n).sum();
        for (g, to) in ["backs", "tight ends", "receivers"].iter().enumerate() {
            let x = &cuts[c][g];
            let n = x.n.max(1.0);
            let on: f64 = x.who.iter().sum::<f64>().max(1.0);
            println!(
                "  {:16} {:7.0} {:6.3} {:6.3} {:6.2} {:6.3} {:6.4} |          {:5.3} {:5.3} {:5.3} {:6.3} {:6.3}  {:.3}",
                format!("{name}, {to}"),
                x.n,
                x.n / all.max(1.0),
                x.caught / n,
                x.yards / n,
                x.twenty / n,
                x.ints / n,
                x.who[0] / on,
                x.who[1] / on,
                x.who[2] / on,
                x.who[3] / on,
                x.who[4] / on,
                x.who[0] / (x.who[0] + x.who[1]).max(1.0)
            );
        }
    }
    let rows = |names: &[&str], v: &[[f64; 2]]| {
        names.iter().zip(v).map(|(n, x)| format!("{n} {:.3}", x[1] / x[0].max(1.0))).collect::<Vec<_>>().join("  ")
    };
    println!(
        "  has a man of his own when he covers, man calls: {}",
        rows(&["Mike", "Will", "Sam", "safety", "corner"], &man)
    );
    println!(
        "  every call (last_season's HAS_A_MAN): {}",
        rows(&["Sam", "Mike", "Will", "CBL", "CBR", "NCB", "DCB", "FS", "SS"], &covers[DSlot::Sam as usize..])
    );
    println!("  every call, the usual man: {}", rows(&["linebacker", "corner", "safety"], &usual));
}

/// `AFM_DEPTH=1`: how often a throw goes 20 or more yards by down and field,
/// how far the ball is in the air when it is caught and what comes after,
/// and the screens, against the real league's (`data/real-world/fbs_depth.json`,
/// college against FBS, the NFL against its own). Throwaways and picks are
/// left out of the deep shares, as there.
fn depth_read(results: &[afm_engine::game::GameResult], level: Level) {
    let book: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/fbs_depth.json")).unwrap();
    let (deep, caught) = match level {
        Level::NFL => (&book["nfl"]["deep_2023_25"], &book["nfl"]["caught_2023_25"]),
        _ => (&book["fbs"]["deep_2025"], &book["fbs"]["caught_2025"]),
    };
    let real = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
    let thrown: Vec<_> = results
        .iter()
        .flat_map(|g| &g.stats.plays)
        .filter(|p| p.kind == PlayType::Pass && !p.nullified && !p.throw_away)
        .collect();
    let share = |of: &dyn Fn(&afm_engine::game::stats::PlayRecord) -> bool| {
        let v: Vec<_> = thrown.iter().filter(|p| !p.interception && of(p)).collect();
        v.iter().filter(|p| p.air_yards.round() >= 20.0).count() as f64 / v.len().max(1) as f64
    };
    println!(
        "\n=== How deep they throw (AFM_DEPTH; real {}) ===",
        if level == Level::NFL { "NFL 2023-25" } else { "FBS 2025" }
    );
    println!("  throws of 20+ yards: {:.3} (real {:.3})", share(&|_| true), real(&deep["deep_share"]));
    for (down, lo, hi) in
        [(1, 7, 10), (2, 1, 3), (2, 4, 6), (2, 7, 10), (2, 11, 40), (3, 1, 3), (3, 4, 6), (3, 7, 10), (3, 11, 40)]
    {
        let togo = |p: &afm_engine::game::stats::PlayRecord| {
            p.down == down && (lo as f64..=hi as f64).contains(&p.togo.round())
        };
        println!(
            "    down {down}, {lo} to {hi} to go: {:.3} (real {:.3})",
            share(&togo),
            real(&deep[format!("down_{down}_and_{lo}_{hi}")])
        );
    }
    for (lo, hi) in [(21, 40), (41, 60), (61, 80), (81, 99)] {
        println!(
            "    {lo} to {hi} yards to the goal: {:.3} (real {:.3})",
            share(&|p| (lo as f64..=hi as f64).contains(&p.yardline_100.round())),
            real(&deep[format!("to_goal_{lo}_{hi}")])
        );
    }
    let catches = thrown.iter().filter(|p| p.complete).count().max(1) as f64;
    println!("  by air yards: share of throws, completion | share of catches, yards after");
    for (lo, hi, key) in [
        (-99.0, 0.0, "behind_or_at_line"),
        (0.0, 5.0, "1_5"),
        (5.0, 10.0, "6_10"),
        (10.0, 15.0, "11_15"),
        (15.0, 20.0, "16_20"),
        (20.0, 30.0, "21_30"),
        (30.0, 99.0, "31_plus"),
    ] {
        let v: Vec<_> = thrown.iter().filter(|p| p.air_yards.round() > lo && p.air_yards.round() <= hi).collect();
        let c: Vec<_> = v.iter().filter(|p| p.complete).collect();
        println!(
            "    {key:18} {:.3} {:.3} | {:.3} (real {:.3}) {:.2} ({:.2})",
            v.len() as f64 / thrown.len().max(1) as f64,
            c.len() as f64 / v.len().max(1) as f64,
            c.len() as f64 / catches,
            real(&caught[key]["share_of_catches"]),
            c.iter().map(|p| p.yac).sum::<f64>() / c.len().max(1) as f64,
            real(&caught[key]["yards_after"])
        );
    }
    for name in ["RB screen", "tunnel screen", "bubble screen"] {
        let v: Vec<_> = thrown.iter().filter(|p| p.call.ends_with(name)).collect();
        println!(
            "  {name}: {:.2} a team game, completed {:.3}",
            v.len() as f64 / (2.0 * results.len() as f64),
            v.iter().filter(|p| p.complete).count() as f64 / v.len().max(1) as f64
        );
    }
}

/// AFM_TRIES=1: tries after touchdowns in regulation and overtime's kickoff
/// periods and series (the shootout's plays are left out): how many for two
/// and how many good, by spot, the snaps a flag wiped out, and the next try
/// after each flag, against the real NFL's (`try_fouls.json`; no college or
/// high school count).
fn try_read(results: &[afm_engine::game::GameResult], level: Level) {
    use afm_engine::game::stats::{KICK_TRY, KICK_TRY_FLAG, TWO_TRY, TWO_TRY_FLAG, try_no_play};
    use std::collections::BTreeMap;
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/try_fouls.json")).unwrap();
    let nfl = level == Level::NFL;
    let tg = 2.0 * results.len() as f64;
    let shot = |p: &afm_engine::game::PlayRecord| p.why.starts_with("Overtime shootout");
    let (mut two, mut good, mut kicks, mut made) = (0.0, 0.0, 0.0, 0.0);
    // By the snap's yards from the goal line: tries for two, good ones.
    let mut spots: BTreeMap<u32, [f64; 2]> = BTreeMap::new();
    let mut next: BTreeMap<String, u32> = BTreeMap::new();
    for r in results {
        let tries: Vec<&afm_engine::game::PlayRecord> = r.stats.plays.iter().filter(|p| !shot(p)).collect();
        for (i, p) in tries.iter().enumerate() {
            let is_two = p.kind == PlayType::TwoPoint;
            if is_two {
                two += 1.0;
                let g = (p.touchdown && !p.turnover) as u8 as f64;
                good += g;
                let e = spots.entry((p.yardline_100 * 2.0).round() as u32).or_default();
                e[0] += 1.0;
                e[1] += g;
            } else if p.kind == PlayType::ExtraPoint {
                kicks += 1.0;
                made += p.kick_good as u8 as f64;
            }
            let was = match p.call.as_str() {
                _ if is_two => "two, played",
                _ if p.kind == PlayType::ExtraPoint => "kick, played",
                TWO_TRY if try_no_play(p) => "two, before the snap",
                TWO_TRY_FLAG if try_no_play(p) => "two, wiped out",
                KICK_TRY if try_no_play(p) => "kick, before the snap",
                KICK_TRY_FLAG if try_no_play(p) => "kick, wiped out",
                _ => continue,
            };
            let Some(f) = p.penalties.iter().find(|f| f.4).or(p.penalties.first()) else { continue };
            let side = match () {
                () if try_no_play(p) && !p.penalties.iter().any(|f| f.4) => "both sides' fouls",
                () if f.1 == p.offense => "offense's foul",
                () => "defense's foul",
            };
            let after = match tries.get(i + 1) {
                _ if !try_no_play(p) && f.4 => "kept, yards marked off",
                _ if !try_no_play(p) => "stands, foul declined",
                Some(q) if q.kind == PlayType::TwoPoint || [TWO_TRY, TWO_TRY_FLAG].contains(&q.call.as_str()) => "two",
                Some(_) => "kick",
                None => "nothing",
            };
            *next.entry(format!("{was}, {side}, then {after}")).or_default() += 1;
        }
    }
    let r = &real["2021_2025_regular_season"];
    let real = |k: &str| if nfl { format!(" (real {})", r[k]) } else { String::new() };
    println!("\nTries (AFM_TRIES) {tg} team games");
    println!(
        "  for two {:.3} a team game{}, good {:.1}%{}; kicks {:.2}{}, good {:.1}%",
        two / tg,
        real("two_point_tries_a_team_game"),
        100.0 * good / f64::max(two, 1.0),
        real("good"),
        kicks / tg,
        real("extra_points_a_team_game"),
        100.0 * made / f64::max(kicks, 1.0)
    );
    for (y, [n, g]) in &spots {
        println!("  for two from the {:<4} {n:>6} tries, {:.1}% good", *y as f64 / 2.0, 100.0 * g / n);
    }
    for (k, n) in &next {
        println!("  {n:>6}  {k}");
    }
}

/// `AFM_KICKS=1`: what became of the punts by where they were kicked from,
/// place kicks by distance and the spread of the returns, beside the real
/// FBS's (`data/real-world/college_kicks.json`, whose play text leaves some
/// returns out: box scores have 30% to 34% of FBS punts returned) and, at
/// the NFL, nflverse's 2021-25 regular seasons.
fn kick_read(results: &[afm_engine::game::GameResult], level: Level) {
    let real: Value = serde_json::from_str(include_str!("../../../../data/real-world/college_kicks.json")).unwrap();
    let nfl = level == Level::NFL;
    println!("\n=== The kicking game (AFM_KICKS; real: {}) ===", if nfl { "NFL 2021-25" } else { "FBS 2022-25" });
    let plays = || results.iter().flat_map(|r| r.stats.plays.iter()).filter(|p| !p.nullified);
    let spread = |name: &str, mut v: Vec<f64>, real: &str| {
        v.sort_by(f64::same_cmp);
        let n = v.len().max(1) as f64;
        let q = |x: f64| v.get(((v.len() as f64 - 1.0) * x).round().max(0.0) as usize).copied().unwrap_or(0.0);
        let over = |c: f64| v.iter().filter(|&&x| x >= c).count() as f64 / n;
        println!(
            "  {name}: n {:.0} mean {:.2} | 10% {:.0} 25% {:.0} 50% {:.0} 75% {:.0} 90% {:.0} 95% {:.0} 99% {:.0} | 10+ {:.3} 20+ {:.3} 30+ {:.3} 40+ {:.4}  (real {real})",
            v.len(),
            v.iter().sum::<f64>() / n,
            q(0.1),
            q(0.25),
            q(0.5),
            q(0.75),
            q(0.9),
            q(0.95),
            q(0.99),
            over(10.0),
            over(20.0),
            over(30.0),
            over(40.0)
        );
    };
    let shares = |name: &str, lo: f64, hi: f64, real: &str| {
        let v: Vec<_> = plays()
            .filter(|p| p.kind == PlayType::Punt && !p.blocked && p.yardline_100 >= lo && p.yardline_100 < hi)
            .collect();
        let n = v.len().max(1) as f64;
        let s = |f: &dyn Fn(&afm_engine::game::stats::PlayRecord) -> bool| v.iter().filter(|p| f(p)).count() as f64 / n;
        let back = |p: &afm_engine::game::stats::PlayRecord| p.returner.is_some() && !p.fair_catch && !p.tend.muffed;
        let dead = |p: &afm_engine::game::stats::PlayRecord| p.returner.is_none() && !p.touchback;
        let net =
            v.iter().map(|p| p.kick_distance - p.return_yards - if p.touchback { 20.0 } else { 0.0 }).sum::<f64>() / n;
        println!(
            "  {name}: n {n:.0} gross {:.1} hang {:.2} | returned {:.3} fair caught {:.3} dead {:.3} out of bounds {:.3} touchback {:.3} muffed {:.3} | net {net:.1}, return touchdowns per 100 {:.2}  (real {real})",
            v.iter().map(|p| p.kick_distance).sum::<f64>() / n,
            v.iter().map(|p| p.hang as f64).sum::<f64>() / n,
            s(&back),
            s(&|p| p.fair_catch),
            s(&|p| dead(p) && !p.why.contains("out of bounds")),
            s(&|p| dead(p) && p.why.contains("out of bounds")),
            s(&|p| p.touchback),
            s(&|p| p.tend.muffed),
            100.0 * s(&|p| p.touchdown),
        );
    };
    for (name, key, lo, hi, pro) in [
        ("punts", "all", 0.0, 101.0, "0.408 0.275 0.121 0.101 0.073 0.022, 0.34 per 100"),
        ("  from their own 1-19", "own_1_19", 81.0, 101.0, "0.645 0.177 0.075 0.080 0.004 0.020"),
        ("  from their own 20-38", "own_20_38", 62.0, 81.0, "0.529 0.225 0.088 0.103 0.030 0.025"),
        ("  from their own 39-50", "own_39_50", 50.0, 62.0, "0.260 0.340 0.134 0.117 0.127 0.022"),
        ("  from the other side", "their_side", 25.0, 50.0, "0.070 0.406 0.242 0.090 0.177 0.015"),
    ] {
        let r = if key == "all" { &real["punts"]["all"] } else { &real["punts"]["by_line"][key] };
        let g = |k: &str| r[k].as_f64().unwrap_or(0.0);
        let fbs = format!(
            "{:.1} gross, {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}, net {:.1}, {:.2} per 100",
            g("gross"),
            g("returned"),
            g("fair_catch"),
            g("downed"),
            g("out_of_bounds"),
            g("touchback"),
            g("muff"),
            g("net"),
            g("return_td_per_100_punts")
        );
        shares(name, lo, hi, if nfl { pro } else { &fbs });
    }
    let punts = || plays().filter(|p| p.kind == PlayType::Punt && !p.blocked);
    let back: Vec<f64> =
        punts().filter(|p| p.returner.is_some() && !p.fair_catch && !p.tend.muffed).map(|p| p.return_yards).collect();
    let line = |v: &Value| {
        let g = |k: &str| v[k].as_f64().unwrap_or(0.0);
        format!(
            "{:.2} | {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} | {:.3} {:.3} {:.3} {:.4}",
            g("mean"),
            g("q10"),
            g("q25"),
            g("q50"),
            g("q75"),
            g("q90"),
            g("q95"),
            g("q99"),
            g("10+"),
            g("20+"),
            g("30+"),
            g("40+")
        )
    };
    let pr = line(&real["punts"]["all"]["return_yards"]);
    spread("punt returns", back, if nfl { "9.90 | 0 4 9 13 19 | 20+ 0.086 40+ 0.0201" } else { &pr });
    spread(
        "gross from inside their own 30",
        punts().filter(|p| p.yardline_100 >= 70.0).map(|p| p.kick_distance).collect(),
        "FBS 44.2 | 34 39 44 49 55 59 68",
    );
    for (xp, name) in [(true, "extra points"), (false, "field goals")] {
        let kind = if xp { PlayType::ExtraPoint } else { PlayType::FieldGoal };
        let cuts: &[(f64, f64, &str, &str)] = if xp {
            &[(0.0, 99.0, "all", "0.951 0.0070")]
        } else {
            &[
                (17.0, 25.0, "17-24", "0.992 0.0040"),
                (25.0, 30.0, "25-29", "0.972 0.0044"),
                (30.0, 35.0, "30-34", "0.964 0.0111"),
                (35.0, 40.0, "35-39", "0.906 0.0220"),
                (40.0, 45.0, "40-44", "0.832 0.0199"),
                (45.0, 50.0, "45-49", "0.764 0.0268"),
                (50.0, 99.0, "50-69", "0.686 0.0305"),
                (0.0, 99.0, "all", "0.853 0.0197"),
            ]
        };
        println!("  {name}: yards, tries a team game, made, blocked (real made, blocked)");
        for &(lo, hi, key, pro) in cuts {
            let v: Vec<_> =
                plays().filter(|p| p.kind == kind && p.kick_distance >= lo && p.kick_distance < hi).collect();
            let n = v.len().max(1) as f64;
            let r = if xp { &real["extra_points"] } else { &real["field_goals"][key] };
            println!(
                "    {key:6} {:.3} {:.3} {:.4}  ({})",
                n / (2.0 * results.len() as f64),
                v.iter().filter(|p| p.kick_good).count() as f64 / n,
                v.iter().filter(|p| p.blocked).count() as f64 / n,
                if nfl {
                    pro.to_string()
                } else {
                    format!("{:.3} {:.4}", r["made"].as_f64().unwrap_or(0.0), r["blocked"].as_f64().unwrap_or(0.0))
                }
            );
        }
    }
    let kos: Vec<_> =
        plays().filter(|p| p.kind == PlayType::Kickoff && p.returner.is_some() && !p.fair_catch).collect();
    let kos: Vec<_> = kos.into_iter().filter(|p| !p.touchback).collect();
    let all = plays().filter(|p| p.kind == PlayType::Kickoff).count().max(1) as f64;
    let ko = line(&real["kickoffs"]["all"]);
    spread(
        "kickoff returns",
        kos.iter().map(|p| p.return_yards).collect(),
        if nfl { "2025 26.0 | 16 18 22(q25) 25 29 33 38 57" } else { &ko },
    );
    println!(
        "  kickoff return touchdowns per 100 returns {:.2} (real FBS {:.2}), returned {:.3} of kickoffs",
        100.0 * kos.iter().filter(|p| p.touchdown).count() as f64 / kos.len().max(1) as f64,
        real["kickoffs"]["all"]["td_per_100_returns"].as_f64().unwrap_or(0.0),
        kos.len() as f64 / all
    );
}

/// `AFM_RPO=1`: run-pass options against the real NFL's (nflverse with FTN's
/// charting, 2022-25 regular seasons, `data/real-world/rpo.json`): how often
/// they are called and thrown, what the throws and the handoffs are worth,
/// the throws by which one was tagged on and by how far the ball went.
fn rpo_read(results: &[afm_engine::game::GameResult], level: Level) {
    #[derive(Default, Clone)]
    struct Cut {
        n: f64,
        epa: f64,
        epa2: f64,
        success: f64,
        sacks: f64,
        scrambles: f64,
        att: f64,
        comp: f64,
        ints: f64,
        air: f64,
        yac: f64,
        yards: f64,
        twenty: f64,
        td: f64,
        sep: f64,
        ttt: f64,
    }
    impl Cut {
        fn add(&mut self, p: &afm_engine::game::stats::PlayRecord) {
            self.n += 1.0;
            self.epa += p.epa;
            self.epa2 += p.epa * p.epa;
            self.success += (p.epa > 0.0) as u8 as f64;
            self.sacks += (p.kind == PlayType::Sack) as u8 as f64;
            self.scrambles += (p.kind == PlayType::Scramble) as u8 as f64;
            if p.kind == PlayType::Pass {
                self.att += 1.0;
                self.comp += p.complete as u8 as f64;
                self.ints += p.interception as u8 as f64;
                self.air += p.air_yards;
                self.ttt += p.time_to_throw;
                self.sep += p.separation;
                self.td += (p.touchdown && !p.defense_td) as u8 as f64;
                if p.complete {
                    self.yac += p.yac;
                    self.yards += p.yards;
                    self.twenty += (p.yards >= 20.0) as u8 as f64;
                }
            }
        }
        fn row(&self, name: &str, all: f64) {
            let (n, a, c) = (self.n.max(1.0), self.att.max(1.0), self.comp.max(1.0));
            let m = self.epa / n;
            println!(
                "  {name:22} {:6.0} {:.3} | {m:+.3} ({:.3}) {:.3} | sack {:.3} scr {:.3} | {:.3} int {:.4} air {:5.2} yac {:5.2} ypa {:5.2} 20+ {:.3} td {:.3} | sep {:.2} ttt {:.2}",
                self.n,
                self.n / all.max(1.0),
                ((self.epa2 / n - m * m) / n).max(0.0).sqrt(),
                self.success / n,
                self.sacks / n,
                self.scrambles / n,
                self.comp / a,
                self.ints / a,
                self.air / a,
                self.yac / c,
                self.yards / a,
                self.twenty / a,
                self.td / a,
                self.sep / a,
                self.ttt / a,
            );
        }
    }
    let mut plays = 0.0;
    let (mut every, mut quick, mut thrown, mut handed, mut runs) =
        (Cut::default(), Cut::default(), Cut::default(), Cut::default(), Cut::default());
    let mut by_tag: std::collections::BTreeMap<String, [Cut; 2]> = Default::default();
    let mut by_cov: std::collections::BTreeMap<String, Cut> = Default::default();
    let mut by_air = vec![Cut::default(); 6];
    for g in results {
        for p in &g.stats.plays {
            let dropback = matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
            if p.nullified || p.down == 0 || !(dropback || p.kind == PlayType::Run) {
                continue;
            }
            plays += 1.0;
            let Some(tag) = p.call.find("RPO ").map(|k| &p.call[k..]) else {
                if dropback {
                    every.add(p);
                    if p.kind == PlayType::Pass && p.time_to_throw < 2.0 {
                        quick.add(p);
                    }
                } else {
                    runs.add(p);
                }
                continue;
            };
            by_tag.entry(tag.to_string()).or_default()[!dropback as usize].add(p);
            if !dropback {
                handed.add(p);
                continue;
            }
            every.add(p);
            thrown.add(p);
            by_cov.entry(p.defense_call.split(", ").next().unwrap_or("").to_string()).or_default().add(p);
            if p.kind == PlayType::Pass {
                let k = [0.0, 4.0, 8.0, 12.0, 18.0].iter().position(|&x| p.air_yards <= x).unwrap_or(5);
                by_air[k].add(p);
            }
        }
    }
    let rpos = thrown.n + handed.n;
    println!(
        "\n=== Run-pass options (AFM_RPO) === {:.4} of plays (real NFL 0.050), thrown {:.3} of them (0.318)",
        rpos / f64::max(plays, 1.0),
        thrown.n / rpos.max(1.0)
    );
    println!("  what, plays, share | expected points a play (its error), success | sacks, scrambles | completion ...");
    if level == Level::NFL {
        println!(
            "  real throws: +0.065 (0.022) 0.502 | sack 0.029 scr 0.031 | 0.790 int 0.0090 air 2.19 yac 6.87 ypa 6.25 20+ 0.049 td 0.038"
        );
        println!("  real handoffs: -0.027 (0.010) 0.414; other runs -0.031 (0.004); every dropback +0.025 (0.005)");
    }
    thrown.row("throws", rpos);
    handed.row("handoffs", rpos);
    runs.row("other runs", plays);
    every.row("every dropback", plays);
    quick.row("no RPO, under 2.0 s", plays);
    for (k, [t, h]) in &by_tag {
        t.row(k, thrown.n);
        h.row(&format!("{k}, handed"), handed.n);
    }
    for (k, c) in &by_cov {
        c.row(k, thrown.n);
    }
    let real = [(0.572, -0.038), (0.149, 0.189), (0.131, 0.268), (0.067, 0.407), (0.044, 0.377), (0.037, 0.234)];
    for (k, name) in ["air to 0", "air to 4", "air to 8", "air to 12", "air to 18", "air past 18"].iter().enumerate() {
        by_air[k].row(&format!("{name} ({:.2} {:+.2})", real[k].0, real[k].1), thrown.att);
    }
}

/// The MVP and the players of the year on seasons of `len` games, a year
/// being one season of every team.
fn awards_read(
    results: &[afm_engine::game::GameResult],
    teams: &[afm_engine::game::GameTeam],
    pairs: &[(usize, usize)],
    len: usize,
) {
    use afm_engine::game::stats::StatLine;
    use afm_engine::positions::Position as P;
    use std::collections::BTreeMap;
    let pos: BTreeMap<u32, P> = teams.iter().flat_map(|t| t.players.iter().map(|p| (p.id, p.position))).collect();
    // Each team's games and wins this season and its men's lines.
    #[derive(Default)]
    struct Year {
        games: usize,
        wins: f64,
        lines: BTreeMap<u32, StatLine>,
    }
    let mut years: Vec<Vec<Year>> = (0..teams.len()).map(|_| vec![Year::default()]).collect();
    for (r, &(h, a)) in results.iter().zip(pairs) {
        for (k, ti) in [h, a].into_iter().enumerate() {
            if years[ti].last().unwrap().games == len {
                years[ti].push(Year::default());
            }
            let y = years[ti].last_mut().unwrap();
            y.games += 1;
            y.wins += match r.stats.score[k].cmp(&r.stats.score[1 - k]) {
                std::cmp::Ordering::Greater => 1.0,
                std::cmp::Ordering::Equal => 0.5,
                std::cmp::Ordering::Less => 0.0,
            };
            for (id, l) in r.stats.players[k].iter() {
                y.lines.entry(*id).or_default().add(l);
            }
        }
    }
    let full = years.iter().map(|y| y.iter().filter(|x| x.games == len).count()).min().unwrap_or(0);
    let mut won: [BTreeMap<String, usize>; 3] = Default::default();
    let mut cases = Vec::new();
    for y in 0..full {
        let mut men = Vec::new();
        for t in &years {
            for (id, l) in &t[y].lines {
                if let Some(&p) = pos.get(id) {
                    men.push((award_vote::Season::of(l, p, 0.0), t[y].wins / len as f64, l));
                }
            }
        }
        let reads = award_vote::read_seasons(&men.iter().map(|m| m.0).collect::<Vec<_>>(), teams.len());
        let best = |kinds: &[P], case: &dyn Fn(usize) -> f64| {
            (0..men.len()).filter(|&k| kinds.contains(&men[k].0.pos)).max_by(|&a, &b| case(a).same_cmp(&case(b)))
        };
        let offense = [P::QB, P::RB, P::WR, P::TE];
        let defense = [P::EDGE, P::DT, P::LB, P::CB, P::S];
        let all: Vec<P> = offense.iter().chain(&defense).copied().collect();
        let mvp = |k: usize| reads[k].worth + award_vote::MVP_WINS * men[k].1;
        let player = |k: usize| reads[k].points + award_vote::PLAYER_WINS * men[k].1;
        for (w, k) in won.iter_mut().zip([best(&all, &mvp), best(&offense, &player), best(&defense, &player)]) {
            if let Some(k) = k {
                *w.entry(men[k].0.pos.to_string()).or_default() += 1;
            }
        }
        if let Some(k) = best(&all, &mvp) {
            let (s, win, l) = &men[k];
            cases.push(format!(
                "{} {:.0} wins, {:.0} pass, {:.0} rush, {:.0} receiving yards, {} touchdowns, {:.1} sacks",
                s.pos,
                win * len as f64,
                l.pass_yds,
                l.rush_yds,
                l.rec_yds,
                l.pass_td + l.rush_td + l.rec_td,
                l.sacks
            ));
        }
    }
    let list = |m: &BTreeMap<String, usize>| m.iter().map(|(p, n)| format!("{p} {n}")).collect::<Vec<_>>().join(", ");
    println!(
        "awards on {full} seasons of {len} games: MVP {} (real 1999-2025: QB 23, RB 4) | OPOY {} (real RB 14, QB 9, WR 4) | DPOY {} (real EDGE 12, LB 5, DT 4, CB 3, S 3)",
        list(&won[0]),
        list(&won[1]),
        list(&won[2])
    );
    for c in cases.iter().take(12) {
        println!("  MVP: {c}");
    }
}
