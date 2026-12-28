//! Who gets pulled during a game (`game::pull`, game day topics 5 and 8):
//! plays a level's teams and counts what their staffs change, beside real
//! football: how often a healthy quarterback gives way in a live game, what
//! his day looked like, who else loses his place, and what a back's lost
//! fumble costs him in carries. The real numbers and how they were read are
//! in `data/real-world/pulls.json`. Then whole seasons, week by week, for
//! what a staff does between games (`world::qb_job`, `weekly_chance`).
//! Then seasons with every hurt man out his weeks, for whether a starter has
//! his job when he is healthy (`world::fill_in`, `job_after_injury.json`).
//! Usage: pull_check <nfl|fbs|hs> [games] [seed] [world file]
//! (the test league without a world file).

use afm_engine::game::pull::{Note, Span, Why};
use afm_engine::game::roster::depth_chart;
use afm_engine::game::stats::{GameStats, PlayType};
use afm_engine::game::{GameTeam, quick_game};
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::fill_in::{self, Case};
use afm_engine::world::qb_job::{self, Form, Week};
use afm_engine::world::stories::TeamKey;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// A change, as the real ones were read.
struct Pull {
    pos: Position,
    note: Note,
    /// Points ahead when he came out.
    margin: i32,
    /// The quarter of the first snap after it (halftime is the third) and
    /// whether his team's chance to win still stood between 2% and 98%.
    quarter: u8,
    live: bool,
    /// His dropbacks and their expected points.
    dropbacks: usize,
    epa: f64,
}

/// The staff's choice for the next game (`world::qb_job`), the week of the
/// season drawn for the game: the old man has started every game so far and
/// the new man none.
struct Next {
    chance: f64,
    starts: f64,
    gap: f64,
}

/// What one game gives the count.
#[derive(Default)]
struct Seen {
    subs: Vec<Pull>,
    two_qbs: usize,
    next: Vec<Next>,
    /// The quarterbacks' dropbacks and their expected points.
    passes: (f64, f64),
    /// A lead back's first fumble on a run in a close first three quarters
    /// (45% or more of the backs' first four carries or more, four or more
    /// after it, as the real ones were read), lost or not:
    /// (lost, carried again, carried on his team's next drive with a run).
    fumbles: Vec<(bool, bool, bool)>,
}

fn see(teams: [&GameTeam; 2], s: &GameStats, week: f64) -> Seen {
    let mut out = Seen::default();
    for (side, t) in teams.into_iter().enumerate() {
        let d = qb_job::day(s, side, &t.quarterbacks());
        for (_, x) in &d.played {
            out.passes.0 += x.dropbacks as f64;
            out.passes.1 += x.epa as f64;
        }
        let Some(c) = d.change else { continue };
        let ovr = |id| t.players.iter().find(|p| p.id == id).map_or(0.0, |p| p.overall_at(Position::QB));
        let case = qb_job::Case {
            starts: [week, 0.0],
            dropbacks: c.today.dropbacks,
            epa: c.today.epa as f64,
            won: d.won,
            gap: ovr(c.out) - ovr(c.inn),
        };
        out.next.push(Next { chance: qb_job::chance(&case), starts: week, gap: case.gap });
    }
    for n in &s.subs {
        let k = n.team as usize;
        let pos = teams[k].players.iter().find(|p| p.id == n.out).map_or(Position::QB, |p| p.position);
        // The score and his day when he came out.
        let before = || s.plays.iter().filter(|r| r.n <= n.play);
        let margin = before().next_back().map_or(0, |r| r.score[k] - r.score[1 - k]);
        let mine = || {
            before().filter(|r| {
                r.passer == Some(n.out)
                    && !r.nullified
                    && matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
            })
        };
        let next = s.plays.iter().find(|r| r.n > n.play);
        out.subs.push(Pull {
            pos,
            note: *n,
            margin,
            quarter: next.map_or(4, |r| r.quarter),
            live: next.is_some_and(|r| r.wp_before > 0.02 && r.wp_before < 0.98),
            dropbacks: mine().count(),
            epa: mine().map(|r| r.epa).sum(),
        });
    }
    for k in 0..2 {
        let mut by: BTreeMap<u32, u32> = BTreeMap::new();
        for r in s.plays.iter().filter(|r| r.offense == k && !r.nullified) {
            if let (Some(q), PlayType::Pass | PlayType::Sack | PlayType::Scramble) = (r.passer, r.kind) {
                *by.entry(q).or_default() += 1;
            }
        }
        out.two_qbs += (by.values().filter(|&&n| n >= 5).count() >= 2) as usize;
        // His carries by drive, as nflverse has them.
        let mut drive = 0;
        let mut last = None;
        let mut runs: Vec<(usize, u32, bool, bool, bool)> = Vec::new();
        for r in &s.plays {
            if last != Some(r.offense) {
                drive += 1;
                last = Some(r.offense);
            }
            if r.offense == k
                && r.kind == PlayType::Run
                && !r.nullified
                && let Some(c) = r.carrier
                && !by.contains_key(&c)
            {
                let close = r.quarter <= 3 && (r.score[0] - r.score[1]).abs() <= 16;
                runs.push((drive, c, r.fumbled == Some(c), r.fumble_lost, close));
            }
        }
        let mut counted: Vec<u32> = Vec::new();
        for (i, &(d, c, fum, lost, close)) in runs.iter().enumerate() {
            let so_far = runs[..i].iter().filter(|x| x.1 == c).count();
            if !fum || !close || i < 4 || (so_far as f64) < 0.45 * i as f64 || counted.contains(&c) {
                continue;
            }
            counted.push(c);
            let after: Vec<_> = runs[i + 1..].iter().filter(|x| x.0 > d).collect();
            if after.len() < 4 {
                continue;
            }
            let Some(next) = after.first().map(|x| x.0) else { continue };
            let again = after.iter().any(|x| x.1 == c);
            out.fumbles.push((lost, again, after.iter().any(|x| x.0 == next && x.1 == c)));
        }
    }
    out
}

/// A quarterback's season with his team.
#[derive(Clone, Copy)]
struct Man {
    form: Form,
    starts: f64,
    /// Weeks he is still out hurt.
    out: u32,
}

/// One team's season: its quarterbacks, the man with the job, and whose it
/// is again once he is healthy.
#[derive(Clone, Default)]
struct Season {
    men: HashMap<u32, Man>,
    job: Option<(u32, Option<u32>)>,
}

/// A week a healthy starter finished the game.
struct Between {
    week: Week,
    chance: f64,
    changed: bool,
    /// He was filling in for a hurt man.
    fill: bool,
}

/// The weeks of a season: the schedule's games in order, each team once a
/// week (the NFL's clubs meet a new one every week).
fn rounds(n: usize, sched: &[(usize, usize)], games: usize) -> Vec<Vec<(usize, usize)>> {
    if sched.is_empty() {
        let circle = |k: usize, i: usize| if i == 0 { 0 } else { 1 + (i - 1 + k) % (n - 1) };
        return (0..17).map(|k| (0..n / 2).map(|i| (circle(k, i), circle(k, n - 1 - i))).collect()).collect();
    }
    let mut v: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut free = vec![0usize; n];
    for &(h, a) in sched.iter().take(games) {
        let k = free[h].max(free[a]);
        if v.len() <= k {
            v.resize(k + 1, Vec::new());
        }
        v[k].push((h, a));
        free[h] = k + 1;
        free[a] = k + 1;
    }
    v
}

/// Plays one season as a world does: hurt quarterbacks sit out their weeks,
/// a man pulled for his play may lose the job (`chance`), and a healthy
/// starter is looked at after every game (`weekly_chance`).
fn season(
    teams: &[GameTeam],
    weeks: &[Vec<(usize, usize)>],
    level: Level,
    seed: u64,
    usual: f64,
    picks: &HashMap<u32, (u32, i32)>,
) -> Vec<Between> {
    let mut at = vec![Season::default(); teams.len()];
    let mut out = Vec::new();
    for (k, week) in weeks.iter().enumerate() {
        let dress = |t: usize| {
            let mut team = teams[t].clone();
            let up = |id: u32| at[t].men.get(&id).is_none_or(|m| m.out == 0);
            team.players.retain(|p| p.position != Position::QB || up(p.id));
            if let Some((id, until)) = at[t].job
                && up(id)
                && !until.is_some_and(up)
            {
                team.order = vec![(Position::QB, vec![id])];
            }
            team
        };
        let played: Vec<_> = week
            .par_iter()
            .enumerate()
            .map(|(g, &(h, a))| {
                let (th, ta) = (dress(h), dress(a));
                let r = quick_game(&th, &ta, level, seed << 20 ^ (k as u64) << 12 ^ g as u64);
                let days = [(0, &th), (1, &ta)].map(|(s, t)| qb_job::day(&r.stats, s, &t.quarterbacks()));
                (days, r.injuries)
            })
            .collect();
        for (&(h, a), (days, injuries)) in week.iter().zip(&played) {
            for (side, t) in [h, a].into_iter().enumerate() {
                let d = &days[side];
                let last = k + 1 == weeks.len();
                let qbs = teams[t].quarterbacks();
                let s = &mut at[t];
                for m in s.men.values_mut() {
                    m.out = m.out.saturating_sub(1);
                }
                for &(id, _) in &qbs {
                    let today = d.played.iter().find(|x| x.0 == id).map(|x| &x.1);
                    if !s.men.contains_key(&id) && today.is_none() {
                        continue;
                    }
                    let team = TeamKey::Nfl(t as u16);
                    let form = Form { team, dropbacks: 0.0, epa: 0.0, games: 0 };
                    s.men.entry(id).or_insert(Man { form, starts: 0.0, out: 0 }).form.add(today);
                }
                let Some(&(id, _)) = d.played.iter().find(|x| qbs.iter().any(|q| q.0 == x.0)) else { continue };
                s.men.get_mut(&id).unwrap().starts += 1.0;
                for i in injuries.iter().map(|x| &x.1).filter(|i| i.side == side && !i.plays_on && i.back.is_none()) {
                    if let Some(m) = s.men.get_mut(&i.id) {
                        m.out = i.weeks.ceil().max(1.0) as u32;
                    }
                }
                let key = seed << 32 ^ (k as u64) << 16 ^ t as u64;
                let gm = teams[t].staff.game_management;
                let rated = |id: u32| qbs.iter().find(|x| x.0 == id).map_or(0.0, |x| x.1);
                let starts = |id: u32| s.men.get(&id).map_or(0.0, |m| m.starts);
                let up = |id: u32| s.men.get(&id).is_none_or(|m| m.out == 0);
                let read = |id: u32, man: u32| qb_job::seen_gap(rated(id) - rated(man), gm, key, man as u64);
                let waiting = qbs.iter().map(|x| x.0).find(|&x| x != id && !up(x) && rated(x) > rated(id));
                if let Some(c) = d.change {
                    let case = qb_job::Case {
                        starts: [starts(c.out), starts(c.inn)],
                        dropbacks: c.today.dropbacks,
                        epa: c.today.epa as f64,
                        won: d.won,
                        gap: read(c.out, c.inn),
                    };
                    if qb_job::falls(key, 0, qb_job::chance(&case)) {
                        s.job = Some((c.inn, waiting));
                    }
                    continue;
                }
                if last || !up(id) {
                    continue;
                }
                let high = |id: u32, round: u32| picks.get(&id).is_some_and(|p| p.0 <= round && p.1 <= 2);
                let base = Week {
                    nfl: level == Level::NFL,
                    form: s.men[&id].form.over(usual),
                    lost: !d.won,
                    games: (k + 1) as f64,
                    starts: starts(id),
                    gap: 0.0,
                    first_rounder: high(id, 1),
                    young: false,
                };
                let best = d
                    .room
                    .iter()
                    .map(|x| x.0)
                    .filter(|&x| x != id && up(x))
                    .map(|x| {
                        let week = Week { gap: read(id, x), young: high(x, 2) && starts(x) < 4.0, ..base };
                        (qb_job::weekly_chance(&week), x, week)
                    })
                    .max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1)));
                let Some((chance, man, week)) = best else { continue };
                let changed = qb_job::falls(key, 1, chance);
                if changed {
                    s.job = Some((man, waiting));
                }
                out.push(Between { week, chance, changed, fill: waiting.is_some() });
            }
        }
    }
    out
}

/// A hurt starter who is healthy again, and what his staff weighs.
struct Return {
    case: Case,
    stays: bool,
    /// Whether the staff went back to him later, by week.
    later: Vec<bool>,
}

/// A man out hurt and the one in his place.
struct Gone {
    out: u32,
    man: u32,
    missed: u32,
    /// The new man's games, wins, snaps and film.
    done: (f64, f64, f64, f64),
    starts: f64,
    before: f64,
    held: Option<usize>,
}

/// Plays one season with every hurt man out his weeks, and each hurt
/// starter's return as `world::fill_in` weighs it.
fn returns(
    teams: &[GameTeam],
    weeks: &[Vec<(usize, usize)>],
    level: Level,
    seed: u64,
    epa: f64,
) -> (Vec<Return>, Vec<(Position, f64)>) {
    let margin = afm_engine::game::flow::two_way_margin(level);
    #[derive(Clone, Copy, Default)]
    struct Line {
        starts: f64,
        snaps: f64,
        film: f64,
        out: u32,
    }
    let mut men: Vec<HashMap<u32, Line>> = teams.iter().map(|_| HashMap::new()).collect();
    let mut gone: Vec<Vec<Gone>> = teams.iter().map(|_| Vec::new()).collect();
    let mut usual: HashMap<Position, (f64, f64)> = HashMap::new();
    // The passers' recent games.
    let mut forms: Vec<HashMap<u32, Form>> = teams.iter().map(|_| HashMap::new()).collect();
    let form = |f: &HashMap<u32, Form>, id: u32| f.get(&id).map_or(0.0, |f| f.over(epa)) / fill_in::QB_SPREAD;
    let mut out: Vec<Return> = Vec::new();
    for (k, week) in weeks.iter().enumerate() {
        let dress = |t: usize| {
            let mut team = teams[t].clone();
            let up = |id: u32| men[t].get(&id).is_none_or(|m| m.out == 0);
            for g in gone[t].iter().filter(|g| g.held.is_some() && up(g.out) && up(g.man)) {
                let rated = |id: u32| {
                    let p = team.players.iter().find(|p| p.id == id).unwrap();
                    p.overall_at(p.position) + p.impression
                };
                let over = rated(g.out) - rated(g.man);
                let o = team.players.iter_mut().find(|p| p.id == g.out).unwrap();
                o.impression -= over.max(0.0) + 0.01;
            }
            team.players.retain(|p| up(p.id));
            team
        };
        let played: Vec<_> = week
            .par_iter()
            .enumerate()
            .map(|(g, &(h, a))| {
                let (th, ta) = (dress(h), dress(a));
                let r = quick_game(&th, &ta, level, seed << 20 ^ (k as u64) << 12 ^ g as u64);
                let look = [(0, &th), (1, &ta)].map(|(s, t)| {
                    let look = fill_in::look(&r.stats, s, t, &depth_chart(t, margin));
                    (look, qb_job::day(&r.stats, s, &t.quarterbacks()).played)
                });
                (look, r.injuries)
            })
            .collect();
        for (looks, _) in &played {
            for m in looks.iter().flat_map(|l| &l.0.men).filter(|m| m.start) {
                let u = usual.entry(m.pos).or_default();
                *u = (u.0 + m.snaps as f64, u.1 + m.film as f64);
            }
        }
        for (&(h, a), (looks, injuries)) in week.iter().zip(&played) {
            for (side, t) in [h, a].into_iter().enumerate() {
                let (l, passers) = &looks[side];
                for (id, _) in teams[t].quarterbacks() {
                    let today = passers.iter().find(|x| x.0 == id).map(|x| &x.1);
                    let new = Form { team: TeamKey::Nfl(t as u16), dropbacks: 0.0, epa: 0.0, games: 0 };
                    forms[t].entry(id).or_insert(new).add(today);
                }
                let won = l.won as u8 as f64;
                for m in men[t].values_mut() {
                    m.out = m.out.saturating_sub(1);
                }
                for m in &l.men {
                    let e = men[t].entry(m.id).or_default();
                    e.starts += m.start as u8 as f64;
                    e.snaps += m.snaps as f64;
                    e.film += m.film as f64;
                }
                let starts = |id: u32| l.men.iter().any(|m| m.id == id && m.start);
                let there = |id: u32| l.men.iter().any(|m| m.id == id);
                // The men who sat behind their fill-ins, and those out.
                gone[t].retain(|g| starts(g.man) && (g.held.is_some() || !there(g.out)));
                let squad = &teams[t].players;
                let rated = |id: u32| {
                    let p = squad.iter().find(|p| p.id == id).unwrap();
                    (p.position, p.overall_at(p.position) + p.impression)
                };
                let mut missing: Vec<u32> = squad.iter().map(|p| p.id).filter(|&id| !there(id)).collect();
                missing.sort_by(|&a, &b| rated(b).1.same_cmp(&rated(a).1).then(a.cmp(&b)));
                let mut now: Vec<Gone> = gone[t].extract_if(.., |g| g.held.is_some()).collect();
                for id in missing.into_iter().filter(|&id| men[t].get(&id).is_some_and(|m| m.starts > 0.0)) {
                    if now.iter().any(|g| g.out == id) {
                        continue;
                    }
                    let (pos, r) = rated(id);
                    let weakest = l
                        .men
                        .iter()
                        .filter(|m| m.pos == pos && m.start && !now.iter().any(|g| g.man == m.id))
                        .min_by(|a, b| a.rated.same_cmp(&b.rated).then(b.id.cmp(&a.id)));
                    let Some(man) = weakest.filter(|m| m.rated < r) else { continue };
                    let last = gone[t].iter().find(|g| g.out == id);
                    let line = men[t][&id];
                    let u = usual[&pos];
                    now.push(Gone {
                        out: id,
                        man: man.id,
                        missed: last.map_or(0, |g| g.missed) + 1,
                        done: last.filter(|g| g.man == man.id).map_or_else(Default::default, |g| g.done),
                        starts: line.starts,
                        before: if pos == Position::QB {
                            form(&forms[t], id)
                        } else {
                            fill_in::stands(pos, line.snaps, line.film, u.1 / u.0.max(1.0))
                        },
                        held: None,
                    });
                }
                for g in &mut now {
                    let m = l.men.iter().find(|m| m.id == g.man).unwrap();
                    g.done = (g.done.0 + 1.0, g.done.1 + won, g.done.2 + m.snaps as f64, g.done.3 + m.film as f64);
                }
                for i in injuries.iter().map(|x| &x.1).filter(|i| i.side == side && !i.plays_on && i.back.is_none()) {
                    if let Some(m) = men[t].get_mut(&i.id) {
                        m.out = ((i.weeks * 7.0).ceil() / 7.0) as u32;
                    }
                }
                let key = seed << 32 ^ (k as u64) << 16 ^ t as u64;
                let up = |id: u32| men[t].get(&id).is_none_or(|m| m.out == 0);
                now.retain_mut(|g| {
                    if !up(g.out) || !up(g.man) {
                        return true;
                    }
                    let (pos, r) = rated(g.out);
                    let gap = qb_job::seen_gap(
                        r - rated(g.man).1,
                        teams[t].staff.game_management,
                        seed ^ t as u64,
                        g.man as u64,
                    );
                    let u = usual[&pos];
                    let new = if pos == Position::QB {
                        form(&forms[t], g.man)
                    } else {
                        fill_in::stands(pos, g.done.2, g.done.3, u.1 / u.0.max(1.0))
                    };
                    if let Some(k) = g.held {
                        let back = qb_job::falls(key, g.out as u64, fill_in::goes_back(gap, new));
                        out[k].later.push(back);
                        return !back;
                    }
                    let case = Case {
                        pos,
                        missed: g.missed as f64,
                        starts: g.starts,
                        play: [g.before, new],
                        won: g.done.1 / g.done.0,
                        gap,
                    };
                    let stays = qb_job::falls(key ^ 0xF111, g.out as u64, fill_in::chance(&case));
                    out.push(Return { case, stays, later: Vec::new() });
                    g.held = stays.then_some(out.len() - 1);
                    stays
                });
                gone[t] = now;
            }
        }
    }
    // How far the season's starters stand apart, for `fill_in::stands`.
    let mut apart = Vec::new();
    for (t, team) in teams.iter().enumerate() {
        for p in &team.players {
            if let Some(m) = men[t].get(&p.id).filter(|m| m.starts >= 4.0) {
                // Read over a few games, as a hurt man's play is.
                let u = usual[&p.position];
                apart.push((p.position, fill_in::stands(p.position, m.snaps, m.film, u.1 / u.0.max(1.0))));
            }
        }
    }
    (out, apart)
}

/// The returns beside the real ones (`job_after_injury.json`).
fn back(v: &[Return], apart: &[(Position, f64)], seasons: usize) {
    let share = |keep: &dyn Fn(&&Return) -> bool| {
        let x: Vec<_> = v.iter().filter(keep).collect();
        let n = x.len().max(1) as f64;
        format!(
            "{:.1}% ({:.1}% expected, {})",
            100.0 * x.iter().filter(|b| b.stays).count() as f64 / n,
            100.0 * x.iter().map(|b| fill_in::chance(&b.case)).sum::<f64>() / n,
            x.len()
        )
    };
    let qb = |r: &&Return| r.case.pos == Position::QB;
    println!("\nA hurt starter is healthy again and has lost his job, over {seasons} seasons of the league");
    println!("  quarterbacks {} (real NFL 20%), the rest {} (real NFL 10%)", share(&qb), share(&|r| !qb(r)));
    let missed = |lo: f64, hi: f64| share(&|r| !qb(r) && r.case.missed >= lo && r.case.missed <= hi);
    println!(
        "  the rest by games missed: one {}, two {}, three or four {}, five to eight {}, more {} (real NFL 8%, 11%, 13%, 18%, 29%)",
        missed(1.0, 1.0),
        missed(2.0, 2.0),
        missed(3.0, 4.0),
        missed(5.0, 8.0),
        missed(9.0, 99.0)
    );
    let starts = |lo: f64, hi: f64| share(&|r| !qb(r) && r.case.starts >= lo && r.case.starts <= hi);
    println!(
        "  by his starts before it: up to three {}, four to six {}, more {} (real NFL 15%, 11%, 7%)",
        starts(0.0, 3.0),
        starts(4.0, 6.0),
        starts(7.0, 99.0)
    );
    let gap = |lo: f64, hi: f64| share(&|r| r.case.gap >= lo && r.case.gap < hi);
    println!("  by the rating gap: under 3 {}, to 8 {}, more {}", gap(-99.0, 3.0), gap(3.0, 8.0), gap(8.0, 99.0));
    for (k, who) in ["his own play before", "the new man's play"].into_iter().enumerate() {
        let play = |lo: f64, hi: f64| share(&|r| r.case.play[k] >= lo && r.case.play[k] < hi);
        println!("  by {who}: poor {}, usual {}, good {}", play(-9.0, -0.5), play(-0.5, 0.5), play(0.5, 9.0));
    }
    let weeks: Vec<bool> = v.iter().flat_map(|r| r.later.iter().copied()).collect();
    println!(
        "  one who lost it has it back in {:.1}% of the weeks after ({}; real NFL 4.3%)",
        100.0 * weeks.iter().filter(|&&b| b).count() as f64 / weeks.len().max(1) as f64,
        weeks.len()
    );
    let sd = |x: Vec<f64>| {
        let n = x.len().max(1) as f64;
        let m = x.iter().sum::<f64>() / n;
        (x.iter().map(|v| (v - m).same_powi(2)).sum::<f64>() / n).sqrt()
    };
    println!("  position: lost it; how far the starters' and the new men's play stand apart; the gap");
    for pos in Position::ALL {
        let of = |f: &dyn Fn(&Return) -> f64| v.iter().filter(|r| r.case.pos == pos).map(f).collect::<Vec<_>>();
        let g = of(&|r| r.case.gap);
        println!(
            "    {pos:?} {}; {:.2} {:.2} {:.2}; {:.1}",
            share(&|r| r.case.pos == pos),
            sd(apart.iter().filter(|x| x.0 == pos).map(|x| x.1).collect()),
            sd(of(&|r| r.case.play[0])),
            sd(of(&|r| r.case.play[1])),
            g.iter().sum::<f64>() / g.len().max(1) as f64
        );
    }
}

/// The seasons beside the real weeks (`pulls.json`, `between_games`).
fn between(v: &[Between], teams: usize) {
    let share = |keep: &dyn Fn(&&Between) -> bool| {
        let x: Vec<_> = v.iter().filter(keep).collect();
        let n = x.len().max(1) as f64;
        format!(
            "{:.1}% ({:.1}% expected, {} weeks)",
            100.0 * x.iter().filter(|b| b.changed).count() as f64 / n,
            100.0 * x.iter().map(|b| b.chance).sum::<f64>() / n,
            x.len()
        )
    };
    println!(
        "\nBetween games, over {teams} team seasons: a healthy starter who finished loses the job for the next one"
    );
    println!("  in {} of the weeks (real NFL 1.5%, FBS about 2% to 3.5%)", share(&|_| true));
    let form = |lo: f64, hi: f64| share(&|b| b.week.form >= lo && b.week.form < hi);
    // The engine's passers swing 1.45 times as far as real ones.
    println!(
        "  by his recent form a dropback against a usual passer: under -0.29 {}, to -0.145 {}, to 0 {}, over 0 {} (real NFL under -0.20 30%, to -0.10 4.4%, to 0 1.8%, over 0 0.2%)",
        form(-9.0, -0.29),
        form(-0.29, -0.145),
        form(-0.145, 0.0),
        form(0.0, 9.0),
    );
    println!("  after a loss {}, a win {} (real NFL 3.0%, 0.2%)", share(&|b| b.week.lost), share(&|b| !b.week.lost));
    println!("  filling in for a hurt man {}, else {} (real NFL 4.3%, 1.1%)", share(&|b| b.fill), share(&|b| !b.fill));
    println!(
        "  a first-round pick in his first three seasons {}, else {} (real NFL 0.6%, 1.7%); a high pick waiting {}, else {} (4.6%, 1.2%)",
        share(&|b| b.week.first_rounder),
        share(&|b| !b.week.first_rounder),
        share(&|b| b.week.young),
        share(&|b| !b.week.young),
    );
    println!(
        "  in games 1 to 8 {}, later {} (real NFL 1.0%, 2.1%)",
        share(&|b| b.week.games <= 8.0),
        share(&|b| b.week.games > 8.0),
    );
    println!(
        "  behind by under 4 rating points {}, 4 to 10 {}, 10 or more {}",
        share(&|b| b.week.gap < 4.0),
        share(&|b| b.week.gap >= 4.0 && b.week.gap < 10.0),
        share(&|b| b.week.gap >= 10.0),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let level = match args.get(1).map(|s| s.as_str()) {
        Some("fbs") => Level::FBS,
        Some("hs") => Level::HS,
        _ => Level::NFL,
    };
    let games: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4000);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    // Each man's draft round and his seasons since, in a world's NFL.
    let mut picks: HashMap<u32, (u32, i32)> = HashMap::new();
    let (teams, sched): (Vec<GameTeam>, Vec<(usize, usize)>) = match args.get(4) {
        Some(w) if level == Level::NFL => {
            let w = afm_engine::save::read_world(std::path::Path::new(w)).expect("read the world file");
            for p in &w.people {
                if let Some(c) = p.pro.as_ref()
                    && let Some(d) = c.draft
                {
                    picks.insert(p.player.id, (d.1, w.year - c.first_year));
                }
            }
            (afm_tools::ab::nfl_squads(&w).into_iter().map(|s| s.team).collect(), Vec::new())
        }
        Some(w) if level == Level::HS => {
            let (t, _, g) = afm_tools::ab::world_hs(w);
            (t, g)
        }
        Some(w) => {
            let (t, _, g) = afm_tools::ab::world_college(w, "FBS");
            (t, g)
        }
        None => (afm_engine::game::synthetic::synthetic_league(level, 32, seed), Vec::new()),
    };
    let n = teams.len();
    let pair = |g: usize| {
        if sched.is_empty() {
            let (r, h) = (1 + g / n % (n - 1), g % n);
            (h, (h + r) % n)
        } else {
            sched[g % sched.len()]
        }
    };
    let seen: Vec<Seen> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, a) = pair(g);
            let r = quick_game(&teams[h], &teams[a], level, seed as u64 * 1_000_003 + g as u64);
            // Any week of the regular season but the last.
            let weeks = if level == Level::NFL { 16 } else { 11 };
            see([&teams[h], &teams[a]], &r.stats, 1.0 + (g * 7 % weeks) as f64)
        })
        .collect();
    let tg = 2.0 * games as f64;
    println!("{level:?}, {games} games, {} teams", n);
    let subs: Vec<_> = seen.iter().flat_map(|s| &s.subs).collect();
    println!(
        "\nTwo quarterbacks with 5+ dropbacks: {:.2}% of team games (real NFL 7.5%, FBS 19.2% with 5+ passes)",
        100.0 * seen.iter().map(|s| s.two_qbs).sum::<usize>() as f64 / tg
    );
    let all = subs.iter().filter(|s| s.pos == Position::QB).count();
    let qb: Vec<_> = subs.iter().filter(|s| s.pos == Position::QB && s.live).collect();
    let m = qb.len().max(1) as f64;
    println!(
        "Quarterback pulled in a live game: {:.2}% of team games, {:.2}% in all (real NFL 0.85%, FBS about 4%)\n  behind {:.0}% (NFL 91%, FBS 70%), ahead {:.0}%, by {:.1} points (NFL -10), {:.0} dropbacks (NFL 19), {:.1} expected points (NFL -5.7); quarters 1-4 {:?} (NFL 1, 3, 13, 6)",
        100.0 * qb.len() as f64 / tg,
        100.0 * all as f64 / tg,
        100.0 * qb.iter().filter(|s| s.margin < 0).count() as f64 / m,
        100.0 * qb.iter().filter(|s| s.margin > 0).count() as f64 / m,
        qb.iter().map(|s| s.margin as f64).sum::<f64>() / m,
        qb.iter().map(|s| s.dropbacks as f64).sum::<f64>() / m,
        qb.iter().map(|s| s.epa).sum::<f64>() / m,
        [1u8, 2, 3, 4].map(|q| qb.iter().filter(|s| s.quarter == q).count()),
    );
    let next: Vec<&Next> = seen.iter().flat_map(|s| &s.next).collect();
    let share = |keep: &dyn Fn(&&&Next) -> bool| {
        let v: Vec<f64> = next.iter().filter(keep).map(|x| x.chance).collect();
        format!("{:.0}% ({})", 100.0 * v.iter().sum::<f64>() / v.len().max(1) as f64, v.len())
    };
    println!(
        "The new man starts the next game: {} (real NFL 74%, FBS 63% or more); the old man in his first two starts {} (NFL 88%, FBS 68%+), 3 to 6 {} (71%, 60%+), 7 or more {} (59%, 45%+); behind by under 4 rating points {}, 4 to 9 {}, 10 or more {}",
        share(&|_| true),
        share(&|x| x.starts <= 2.0),
        share(&|x| x.starts > 2.0 && x.starts <= 6.0),
        share(&|x| x.starts > 6.0),
        share(&|x| x.gap < 4.0),
        share(&|x| x.gap >= 4.0 && x.gap < 10.0),
        share(&|x| x.gap >= 10.0),
    );
    let (n_drop, epa) = seen.iter().fold((0.0, 0.0), |x, s| (x.0 + s.passes.0, x.1 + s.passes.1));
    let usual = epa / f64::max(n_drop, 1.0);
    println!("A dropback is worth {usual:.3} expected points here");
    let weeks = rounds(n, &sched, games);
    let per: usize = weeks.iter().map(|w| w.len()).sum();
    let seasons = (games / per.max(1)).max(1);
    let all: Vec<Between> =
        (0..seasons).flat_map(|s| season(&teams, &weeks, level, seed as u64 * 977 + s as u64, usual, &picks)).collect();
    if let Ok(path) = std::env::var("AFM_QB_WEEKS") {
        let mut f = String::from("form,lost,games,starts,gap,first,young,fill,changed\n");
        for b in &all {
            let w = &b.week;
            f += &format!(
                "{:.4},{},{},{},{:.2},{},{},{},{}\n",
                w.form,
                w.lost as u8,
                w.games,
                w.starts,
                w.gap,
                w.first_rounder as u8,
                w.young as u8,
                b.fill as u8,
                b.changed as u8
            );
        }
        std::fs::write(path, f).expect("write the weeks");
    }
    between(&all, seasons * weeks.iter().flatten().flat_map(|g| [g.0, g.1]).collect::<HashSet<_>>().len());
    let all: Vec<_> =
        (0..seasons).map(|s| returns(&teams, &weeks, level, seed as u64 * 991 + s as u64, usual)).collect();
    let (men, apart): (Vec<_>, Vec<_>) = all.into_iter().unzip();
    back(&men.into_iter().flatten().collect::<Vec<_>>(), &apart.concat(), seasons);
    println!("\nEveryone else, a team game (and % of a starter's games):");
    for pos in Position::ALL.into_iter().filter(|p| *p != Position::QB) {
        let at: Vec<_> = subs.iter().filter(|s| s.pos == pos).collect();
        if at.is_empty() {
            continue;
        }
        let starters = afm_engine::league::depth_slots(pos).starters as f64;
        let count = |w: Why, sp: Span| at.iter().filter(|s| s.note.why == w && s.note.span == sp).count() as f64 / tg;
        println!(
            "  {pos:<5} struggling {:.4} ({:.2}%)  fumble game {:.4} series {:.4}  foul {:.4}",
            count(Why::Struggling, Span::Game),
            100.0 * count(Why::Struggling, Span::Game) / starters,
            count(Why::Fumble, Span::Game),
            count(Why::Fumble, Span::Series),
            count(Why::Foul, Span::Series),
        );
    }
    println!("  (real, an upper bound: CB 1.9%, S 1.2%, LB 0.9%, WR 0.9%, OL 0.7%)");
    println!("\nThe lead back after a fumble, quarters 1-3 within 16 points:");
    for lost in [true, false] {
        let f: Vec<_> = seen.iter().flat_map(|s| &s.fumbles).filter(|f| f.0 == lost).collect();
        let k = f.len().max(1) as f64;
        println!(
            "  {} ({}): never carries again {:.1}% (NFL {}), no carry on the next drive {:.0}% (NFL {})",
            if lost { "lost" } else { "kept" },
            f.len(),
            100.0 * f.iter().filter(|x| !x.1).count() as f64 / k,
            if lost { "7.6%" } else { "1.3%" },
            100.0 * f.iter().filter(|x| !x.2).count() as f64 / k,
            if lost { "33%" } else { "18%" },
        );
    }
}
