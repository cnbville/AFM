//! Throws into the end zone and throws to a covered man (`docs/match-engine.md`,
//! "Throws into the end zone"; real: `data/real-world/end_zone.json`): the deep
//! men hold the goal line instead of the end line, a fade comes down by the
//! sideline short of the back line, a throw to a covered man misses more, and
//! a man in front of the receiver costs a catch more than one behind him.

use afm_engine::game::flow::{GameSetup, play_game};
use afm_engine::game::pose::BallMode;
use afm_engine::game::sim::Frame;
use afm_engine::game::stats::PlayType;
use afm_engine::player::Level;
use afm_engine::same::Same;
use afm_tools::league::test_league;
use afm_tools::schedule::league_pair;
use rayon::prelude::*;

/// One throw past the line of scrimmage, yards from the goal line and the
/// sideline.
struct Throw {
    to_go: f64,
    route: String,
    caught: bool,
    /// The deepest man in coverage at the throw, past the goal line.
    deepest: f64,
    /// Where the receiver is as it comes down.
    depth: f64,
    side: f64,
    split: f64,
    /// The nearest defender at the throw and as it comes down, and how far on
    /// the passer's side of the receiver he stands then.
    near: (f64, f64),
    ahead: f64,
    miss: f64,
}

fn read(teams: &[afm_engine::game::roster::GameTeam], level: Level, g: usize) -> Vec<Throw> {
    let (h, v) = league_pair(g, teams.len());
    let mut s = GameSetup::new(&teams[h], &teams[v], level, 21_000 + g as u64);
    s.record = true;
    let r = play_game(&s);
    let man = |f: &Frame, id: u32| f.players.iter().find(|q| q.0 == id).map(|q| (q.1 as f64, q.2 as f64));
    let gap = |a: (f64, f64), b: (f64, f64)| {
        let (x, y) = (a.0 - b.0, a.1 - b.1);
        (x * x + y * y).sqrt()
    };
    let mut out = Vec::new();
    for (n, fr) in &r.frames {
        let Some(p) = r.stats.plays.iter().find(|p| p.n == *n) else { continue };
        if p.kind != PlayType::Pass || p.nullified || p.throw_away || p.ball_air < 1.0 {
            continue;
        }
        let Some(his) = p.target else { continue };
        let Some(i0) = fr.iter().position(|f| f.ball_mode == BallMode::Air) else { continue };
        let i1 = fr[i0..].iter().position(|f| f.ball_mode != BallMode::Air).map_or(fr.len(), |k| k + i0) - 1;
        let (at, down) = (&fr[i0.saturating_sub(1)], &fr[i1]);
        let (Some(h0), Some(h1)) = (man(at, his), man(down, his)) else { continue };
        let foes = |f: &Frame| -> Vec<(f64, f64)> {
            let cover = p.on_field[1].iter().enumerate().filter(|(j, _)| p.rushed >> j & 1 == 0);
            cover.filter_map(|(_, id)| man(f, *id)).collect()
        };
        let (d0, d1) = (foes(at), foes(down));
        let near = |d: &[(f64, f64)], h| d.iter().copied().min_by(|a, b| gap(*a, h).same_cmp(&gap(*b, h)));
        let (Some(n0), Some(n1)) = (near(&d0, h0), near(&d1, h1)) else { continue };
        let from = (at.ball.x, at.ball.y);
        let len = gap(h1, from).max(0.1);
        let way = ((h1.0 - from.0) / len, (h1.1 - from.1) / len);
        let width = 160.0 / 3.0;
        out.push(Throw {
            to_go: p.yardline_100,
            route: p.route.to_string(),
            caught: p.complete,
            deepest: d0.iter().map(|d| d.0 - 100.0).fold(f64::MIN, f64::max),
            depth: h1.0 - 100.0,
            side: h1.1.min(width - h1.1),
            split: (h0.1 - width / 2.0).abs(),
            near: (gap(n0, h0), gap(n1, h1)),
            ahead: -((n1.0 - h1.0) * way.0 + (n1.1 - h1.1) * way.1),
            miss: gap((down.ball.x, down.ball.y), h1),
        });
    }
    out
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.same_cmp(b));
    v[v.len() / 2]
}

#[test]
fn the_end_line_covers_what_is_behind_the_defense() {
    for level in [Level::NFL, Level::FBS, Level::HS] {
        let teams = test_league(level, 32, 11);
        let all: Vec<Throw> = (0..960).into_par_iter().flat_map_iter(|g| read(&teams, level, g)).collect();
        let of = |f: &dyn Fn(&Throw) -> bool| all.iter().filter(|t| f(t)).collect::<Vec<_>>();
        let share =
            |v: &[&Throw], f: &dyn Fn(&Throw) -> bool| v.iter().filter(|t| f(t)).count() as f64 / v.len() as f64;

        // From the 6 to the 10 the deepest man in coverage: real 2.6 yards into
        // the end zone at the throw, 7.9 before this lane.
        let near = of(&|t| t.to_go > 5.5 && t.to_go < 10.5);
        let deepest = median(near.iter().map(|t| t.deepest).collect());
        assert!(near.len() > 150 && deepest < 4.5, "{level:?}: {deepest:.1} deep on {} throws", near.len());

        // Fades: real 3.7 yards deep and 2.1 from the sideline, 7.1 and 5.2
        // before. The NFL's lie about 7.0 deep over many games, before and after
        // the red zone throws and the first downs lanes, and sets of 240 games
        // ran from 5.8 to 7.5: the depth is read on four times as many and only
        // has to stay clear of the back line.
        let fades =
            of(&|t| (t.route == "fade" || t.route == "go") && t.split > 12.0 && t.depth >= 0.0 && t.to_go <= 20.0);
        let (deep, side) =
            (median(fades.iter().map(|t| t.depth).collect()), median(fades.iter().map(|t| t.side).collect()));
        assert!(fades.len() > 60, "{level:?}: {} fades", fades.len());
        assert!(deep < 7.8 && side < 3.9, "{level:?}: fades come down {deep:.1} deep, {side:.1} from the sideline");

        // A covered man's ball lands away from him more often than an open
        // man's: real 32% past 2.25 yards against 14%, 8% to 10% whoever was
        // on him before.
        let (tight, open) = (of(&|t| t.near.0 < 1.0), of(&|t| t.near.0 > 2.5));
        let (missed, clean) = (share(&tight, &|t| t.miss > 2.25), share(&open, &|t| t.miss > 2.25));
        assert!(
            missed > 1.35 * clean,
            "{level:?}: {missed:.3} of throws to a covered man miss, {clean:.3} to an open one"
        );

        // In front of him costs more than behind him: real 27% caught against
        // 53% in the field.
        let by = |lo: f64, hi: f64| share(&of(&|t| t.near.1 < 1.5 && t.ahead > lo && t.ahead <= hi), &|t| t.caught);
        let (front, behind) = (by(0.35, 9.0), by(-9.0, -0.35));
        assert!(front + 0.08 < behind, "{level:?}: caught {front:.2} with him in front, {behind:.2} behind");
        println!(
            "{level:?}: deepest {deepest:.1}, fades {deep:.1}/{side:.1}, miss {missed:.3}/{clean:.3}, front {front:.2} behind {behind:.2}"
        );
    }
}

/// Near the goal receivers run to the goal line and staffs call them there, so
/// throws go over it and passers leave the pocket and throw balls away more than
/// in the field (`docs/match-engine.md`, "Throws near the goal"; real:
/// `data/real-world/goal_passing.json`: 45% of FBS throws from the 6 to the 15
/// go into the end zone and 53% are caught).
#[test]
fn college_throws_near_the_goal_go_over_the_line() {
    let teams = test_league(Level::FBS, 32, 1);
    let plays: Vec<_> = (0..400usize)
        .into_par_iter()
        .flat_map_iter(|g| {
            let (h, v) = league_pair(g, teams.len());
            play_game(&GameSetup::new(&teams[h], &teams[v], Level::FBS, 21_000 + g as u64)).stats.plays
        })
        .filter(|p| {
            p.down > 0 && !p.nullified && matches!(p.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
        })
        .collect();
    let share = |from: f64, to: f64, hit: &dyn Fn(&afm_engine::game::stats::PlayRecord) -> bool, throws: bool| {
        let band = plays.iter().filter(|p| p.yardline_100 > from && p.yardline_100 <= to);
        let band: Vec<_> = band.filter(|p| !throws || p.kind == PlayType::Pass && !p.throw_away).collect();
        band.iter().filter(|p| hit(p)).count() as f64 / band.len() as f64
    };
    let over = share(5.0, 15.0, &|p| p.air_yards >= p.yardline_100, true);
    let caught = share(5.0, 15.0, &|p| p.complete, true);
    let out = (share(0.0, 10.0, &|p| p.out_of_pocket, false), share(20.0, 80.0, &|p| p.out_of_pocket, false));
    let away = (share(0.0, 10.0, &|p| p.throw_away, false), share(20.0, 80.0, &|p| p.throw_away, false));
    println!("over the line {over:.3}, caught {caught:.3}, out of the pocket {out:?}, thrown away {away:?}");
    assert!((0.36..0.56).contains(&over), "{over:.3} of throws from the 6 to the 15 go into the end zone");
    assert!(caught < 0.61, "{caught:.3} of them are caught");
    assert!(out.0 > out.1 && away.0 > away.1, "near the goal and in the field: {out:?}, {away:?}");
}
