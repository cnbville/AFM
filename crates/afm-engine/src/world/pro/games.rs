//! NFL games on the match engine (section 5, topic 1): each team's game-day
//! actives from its depth chart, its staff's calling and installed systems,
//! the weather at its stadium. The box score goes on each player's season:
//! games, starts, snaps (and how strong the teams he took them against
//! were), his statistics and his injuries.

use crate::same::Same;
use std::collections::HashMap;

use rayon::prelude::*;

use super::{Status, depth_slots};
use crate::attributes::Attr;
use crate::calendar::Moment;
use crate::calendar::data::et_offset;
use crate::calendar::sky::{self, Sky, Slot};
use crate::calendar::weather::weather_in;
use crate::game::playbook::{FAMILY_COUNT, Family};
use crate::game::{Caller, Conditions, GamePlayer, GameResult, GameTeam, Staff as GameStaff, Venue, quick_game_in};
use crate::positions::Position;
use crate::rng::clamp;
use crate::world::season::{key_normal, key_uniform};
use crate::world::{Stage, World, franchise, geo};

/// About a season of snaps for a starter on one side of the ball in the
/// NFL (real: about 1,000-1,100 offensive snaps a team plays in 17 games).
pub(crate) const NFL_SEASON_SNAPS: u32 = 1000;

/// A team ready for one game: the engine's side and, for each player, his
/// person and whether he starts.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Side {
    pub team: GameTeam,
    pub who: HashMap<u32, (usize, bool)>,
}

/// On the roster, healthy and free to play today.
pub(crate) fn can_dress(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    p.pro.as_ref().is_some_and(|c| c.status == Status::Roster && c.out_weeks == 0 && crate::world::people::available(c))
        && !crate::world::folk::rules::sitting(w, p.player.id, w.today)
        && !w.training.hurt_out(p.player.id, w.today)
}

/// The game-day actives (the era's number): the starters and rotation at
/// every spot first, then the next man at each spot in turn (the backup
/// quarterback and linemen first), until the list is full. Players out
/// hurt are inactive.
pub(crate) fn actives(w: &World, t: usize) -> Vec<(usize, bool)> {
    let limit = w.rules.nfl_actives as usize;
    let club = &w.clubs[t];
    // A man held out of a game that changes nothing (`world::rest`) goes
    // behind everyone at his spot: he dresses only where there is room.
    let rest = crate::world::rest::men(w, t);
    let sits = |i: &usize| rest.iter().any(|r| r.1 == 0 && r.0 == w.people[*i].player.id);
    let lists: Vec<Vec<usize>> = Position::ALL
        .iter()
        .map(|p| {
            let ok = club.depth.get(p.index()).map_or(&[][..], |d| d.as_slice()).iter().copied();
            let (out, mut v): (Vec<usize>, Vec<usize>) = ok.filter(|&i| can_dress(w, i)).partition(sits);
            v.extend(out);
            v
        })
        .collect();
    let mut out: Vec<(usize, bool)> = Vec::new();
    for pos in Position::ALL {
        let s = depth_slots(pos);
        for (k, &i) in lists[pos.index()].iter().take(s.starters + s.rotation).enumerate() {
            out.push((i, k < s.starters));
        }
    }
    // The backups in turn: quarterback, line, then the rest.
    let order = [
        Position::QB,
        Position::IOL,
        Position::OT,
        Position::DT,
        Position::EDGE,
        Position::LB,
        Position::CB,
        Position::S,
        Position::WR,
        Position::RB,
        Position::TE,
    ];
    let mut depth = 0;
    while out.len() < limit && depth < 6 {
        let mut added = false;
        for pos in order {
            if out.len() >= limit {
                break;
            }
            let s = depth_slots(pos);
            if let Some(&i) = lists[pos.index()].get(s.starters + s.rotation + depth) {
                out.push((i, false));
                added = true;
            }
        }
        if !added {
            break;
        }
        depth += 1;
    }
    out.truncate(limit);
    super::squad::elevate(w, t, &mut out);
    eight_linemen(w, &mut out);
    out
}

/// From 2020 a club dresses its full number (48) only when eight of them
/// are offensive linemen, otherwise one fewer (minor bug B29): the last
/// backup who isn't a lineman sits. The emergency third quarterback of 2023
/// on, who dresses outside the count, isn't played here.
fn eight_linemen(w: &World, out: &mut Vec<(usize, bool)>) {
    let limit = w.rules.nfl_actives as usize;
    let line = |i: usize| matches!(w.people[i].player.position, Position::IOL | Position::OT);
    if w.year < 2020 || out.len() < limit || out.iter().filter(|x| line(x.0)).count() >= 8 {
        return;
    }
    if let Some(k) = out.iter().rposition(|x| !x.1 && !line(x.0)) {
        out.remove(k);
    }
}

/// A pro's snaps over his career so far, both sides of the ball, his
/// playoff snaps too (game experience).
fn pro_snaps(p: &super::super::Person) -> f64 {
    p.pro.as_ref().map_or(0.0, |c| c.seasons.iter().map(|s| s.snaps_all() as f64).sum())
}

/// An NFL team for the match engine, its game-day actives dressed.
pub(crate) fn game_side(w: &World, t: usize) -> Option<Side> {
    let mut side = build_side(w, t, actives(w, t))?;
    // The men held back today and the young quarterback on trial
    // (`world::rest`).
    let limits = &mut side.team.prep.limits;
    for r in crate::world::rest::men(w, t) {
        limits.retain(|l| l.0 != r.0);
        limits.push(r);
    }
    let order = &mut side.team.order;
    if let Some(id) = crate::world::rest::trial(w, t)
        && !order.iter().any(|x| x.0 == Position::QB)
    {
        order.push((Position::QB, vec![id]));
    }
    Some(side)
}

/// An NFL club's practice team (section 6b, minor bug 361): everyone
/// healthy on its roster and its practice squad, not only the game-day
/// actives. A practice squad's whole job is practice (the scout team), and
/// a healthy scratch practises all week; both were left out of every
/// practice snap, so they missed the practice grades the depth order
/// reads, practice injuries and, with item 16, practice results. Out hurt,
/// sitting out or away, a man doesn't practise, as on game day.
pub(crate) fn practice_side(w: &World, t: usize) -> Option<Side> {
    let club = w.clubs.get(t)?;
    let ok = |i: usize| {
        let p = &w.people[i];
        p.pro.as_ref().is_some_and(|c| {
            matches!(c.status, Status::Roster | Status::PracticeSquad)
                && c.out_weeks == 0
                && crate::world::people::available(c)
        }) && !crate::world::folk::rules::sitting(w, p.player.id, w.today)
            && !w.training.hurt_out(p.player.id, w.today)
    };
    let mut list: Vec<(usize, bool)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    // The depth chart's order first (its starters marked), then the rest.
    for pos in Position::ALL {
        let s = depth_slots(pos);
        let at = club.depth.get(pos.index()).map_or(&[][..], |d| d.as_slice());
        for (k, &i) in at.iter().filter(|&&i| ok(i)).enumerate() {
            if seen.insert(i) {
                list.push((i, k < s.starters));
            }
        }
    }
    for &i in &club.roster {
        if ok(i) && seen.insert(i) {
            list.push((i, false));
        }
    }
    build_side(w, t, list)
}

/// A preseason team (topic 1, by era: four games, none in 2020, three
/// from 2021): the backups, rookies and camp bodies play; the starters sit
/// unless it is the staff's dress rehearsal (the next-to-last game) and the
/// head coach plays his starters then. Real habits run from a half of
/// football to none at all (Sean McVay's Rams from 2017); proposed, not
/// confirmed: each head coach has his own habit, and fewer play them from
/// 2017 on.
pub(crate) fn preseason_side(w: &World, t: usize, week: usize, weeks: usize) -> Option<Side> {
    let club = w.clubs.get(t)?;
    let coach = w.nfl[t].head_coach.unwrap_or(usize::MAX) as u64;
    let habit = key_uniform(0x9E5E, coach) - if w.year >= 2017 { 0.35 } else { 0.0 };
    let rehearsal = week + 2 == weeks && habit > 0.3;
    let mut list = Vec::new();
    for pos in Position::ALL {
        let s = depth_slots(pos);
        for (k, &i) in club.depth.get(pos.index()).map_or(&[][..], |d| d.as_slice()).iter().enumerate() {
            let ok =
                w.people[i].pro.as_ref().is_some_and(|c| {
                    c.status == Status::Roster && c.out_weeks == 0 && crate::world::people::available(c)
                }) && !crate::world::folk::rules::sitting(w, w.people[i].player.id, w.today)
                    && !w.training.hurt_out(w.people[i].player.id, w.today);
            if !ok || (k < s.starters && !rehearsal) {
                continue;
            }
            list.push((i, k < s.starters));
        }
    }
    build_side(w, t, list)
}

fn build_side(w: &World, t: usize, list: Vec<(usize, bool)>) -> Option<Side> {
    let club = w.clubs.get(t)?;
    let inst = club.installed;
    let fam = club.film.families();
    let fam_top = |off: bool| {
        let r = if off { 0..Family::Front as usize } else { Family::Front as usize..FAMILY_COUNT };
        fam[r].iter().copied().fold(0.0, f64::max)
    };
    let (top_off, top_def) = (fam_top(true), fam_top(false));
    let has_film = club.film.off_snaps >= 40.0;
    // The interim at your club while he has its games (the Jan 1 start).
    let head = w.nfl_head(t);
    let seat = w.seat_club(t);
    let mut who = HashMap::new();
    let usual = super::Usual::default();
    let mut players: Vec<GamePlayer> = Vec::with_capacity(list.len());
    for &(i, starter) in &list {
        let p = &w.people[i];
        let Some(c) = p.pro.as_ref() else { continue };
        // Seasons in this playbook (`playbook::years`): with this team,
        // the years before a new staff's playbook or a new system at what
        // carried over, this one counted.
        let here = crate::world::playbook::years(w, p, w.year);
        // Rust (topic 1.2): a player back from a long layoff is off his game
        // until he has a few games in (proposed, not confirmed: up to 10%
        // of what he knows, gone within three games).
        let rust = 1.0 - 0.1 * (1.0 - c.sharpness);
        let know = crate::world::playbook::known(here, 1.0, 0.82, 0.05, 0.97) * rust;
        let experience =
            p.college_snaps as f64 / crate::world::season::SEASON_SNAPS as f64 + pro_snaps(p) / NFL_SEASON_SNAPS as f64;
        let mut g = GamePlayer::from_player(&p.player, know, experience);
        let held = super::held_beside(w, t, i, &usual);
        g.impression += held;
        if w.open_development() {
            g.held = held;
        }
        (g.mood, g.belief) = crate::world::season::game_mind(p, seat, head);
        crate::world::season::bond_mind(w, p.player.id, head, &mut g);
        let iq = 0.5 * (p.player.attributes.get(Attr::FootballIq) + p.player.attributes.get(Attr::PlayRecognition));
        let mind = clamp(0.92 + 0.08 * (iq - 60.0) / 25.0, 0.82, 1.04);
        for f in Family::ALL {
            let (use_, top) = if f.offense() { (fam[f as usize], top_off) } else { (fam[f as usize], top_def) };
            let reps = if has_film && top > 0.0 { 0.78 + 0.22 * clamp(use_ / top, 0.0, 1.0).sqrt() } else { 0.92 };
            g.know[f as usize] = clamp(know * reps * mind, 0.0, 1.0) as f32;
        }
        who.insert(p.player.id, (i, starter));
        players.push(g);
    }
    if players.len() < 30 {
        return None;
    }
    // Line chemistry (topic 4.9): the share of the five most experienced
    // linemen who started up front here last season (its playoff games too).
    let mut line: Vec<&super::super::Person> = list
        .iter()
        .map(|x| &w.people[x.0])
        .filter(|p| matches!(p.player.position, Position::OT | Position::IOL))
        .collect();
    line.sort_by(|a, b| pro_snaps(b).same_cmp(&pro_snaps(a)));
    let back = line
        .iter()
        .take(5)
        .filter(|p| {
            p.pro.as_ref().is_some_and(|c| {
                c.seasons.iter().any(|s| s.year == w.year - 1 && s.team == Some(t) && s.starts_all() >= 8)
            })
        })
        .count();
    let tm = &w.nfl[t];
    let ab = |c: Option<usize>| c.map(|c| *w.coaches[c].ability());
    let hc = ab(head);
    let caller = |c: Option<usize>, slot: usize| {
        let who = c.or(head);
        let a = ab(c).or(hc);
        let temper = who.map_or(10.0, |c| w.coaches[c].personality.ambition);
        let know = who.map_or(0.8, |c| w.coaches[c].systems.know[slot]);
        let id = who.unwrap_or(usize::MAX) as u64;
        let spread = |k: u64, sd: f64| if who.is_some() { sd * key_normal(k, id) } else { 0.0 };
        let fit = 0.7 + 0.3 * know;
        let base = a.map_or(10.0, |a| 0.6 * a.scheme + 0.4 * a.game_management);
        let (shift, adaptation) = crate::world::season::your_calls(w, who, base, a.map_or(10.0, |a| a.game_management));
        let reading = a
            .map_or(10.0, |a| clamp(0.7 * a.scheme + 0.3 * a.game_management + spread(0x5EAD, 2.0) + shift, 1.0, 20.0));
        let situational = a
            .map_or(10.0, |a| clamp(0.7 * a.game_management + 0.3 * a.scheme + spread(0x517A, 2.0) + shift, 1.0, 20.0));
        let creativity = a.map_or(10.0, |a| clamp(a.scheme + spread(0xC4EA, 3.0) + shift, 1.0, 20.0));
        let nerve = clamp(0.04 * (temper - 10.0) + spread(0x4E4E, 0.4), -1.0, 1.0);
        Caller {
            skill: (base + shift) * fit,
            adaptation,
            aggressiveness: temper,
            reading: reading * fit,
            situational,
            creativity: creativity * fit,
            nerve,
        }
    };
    // Film study: the coordinators' eye and the quality-control staff; an
    // NFL budget buys a full one, a cheap owner a little less (proposed,
    // not confirmed).
    let eye = |c: Option<usize>| ab(c.or(head)).map_or(10.0, |a| a.scheme);
    // Section 6 topic 10: the analytics department's work takes the
    // budget's place (support departments: the head and his analysts).
    let analytics = crate::world::people::Support::zf(crate::world::departments::team(
        w,
        crate::world::people::Who::Club(t),
        crate::world::departments::Area::Analytics,
    ));
    let budget = clamp(0.85 + 0.15 * analytics, 0.7, 1.0);
    // The film rooms around the league's typical (Capital lane C6).
    let film_study = clamp(
        0.35 * (eye(tm.oc) + eye(tm.dc)) + 7.0 * budget + crate::world::capital::nfl::film_lift(&w.capital, t),
        1.0,
        20.0,
    );
    let oc_call = crate::world::season::play_caller(w, tm.oc, head, true);
    let dc_call = crate::world::season::play_caller(w, tm.dc, head, false);
    let dc = dc_call;
    let aware = players.iter().map(|p| p.a(Attr::FootballIq)).sum::<f64>() / players.len().max(1) as f64;
    let install = {
        let oc = caller(oc_call, inst.off);
        let who = oc_call.unwrap_or(usize::MAX) as u64;
        let miss = 0.15 * (1.0 - oc.skill / 20.0).max(0.0) * key_normal(0x1257 ^ w.year as u64, who);
        clamp(crate::game::roster::absorb(aware) + miss + 0.01 * (oc.aggressiveness - 10.0), 0.35, 1.0)
    };
    let mut team = GameTeam::new(
        tm.name.to_string(),
        players,
        GameStaff {
            offense: caller(oc_call, inst.slot(crate::world::systems::Kind::Offense)),
            defense: caller(dc_call, inst.slot(crate::world::systems::Kind::Shell)),
            game_management: hc.map_or(10.0, |a| a.game_management),
            strictness: hc.map_or(10.0, |a| a.discipline),
            off_scheme: inst.offense(),
            front: inst.front(),
            shell: inst.shell(),
            playbook: 1.0,
            sportsmanship: head.map_or(10.0, |c| w.coaches[c].sportsmanship),
            // The same habits as a college coordinator's (`season::staff`):
            // their sizes are the real NFL's (it was 0.9 and 0.06 here).
            nickel: dc.map_or(crate::game::roster::NICKEL_TYPICAL, |c| {
                crate::game::roster::nickel_habit(key_normal(0x41C8, c as u64))
            }),
            dime: dc.map_or(0.0, |c| key_normal(0x41C9, c as u64)),
            tight: oc_call.map_or(0.0, |c| key_normal(0x41CB, c as u64)),
            tempo: oc_call.map_or(0.0, crate::world::guide::tempo),
            // The head coach's kickoff habit, kept for his career.
            kick_lean: head.map_or(0.0, |c| key_normal(0x41CA, c as u64)),
            option: Default::default(),
            year: w.year,
            film_study,
            install,
            style: head.map_or_else(Default::default, |c| w.coaches[c].style()),
            guide: Default::default(),
            motivation: hc.map_or(10.0, |a| a.motivation),
            temper: head.map_or(10.0, |c| w.coaches[c].personality.temper),
            head: head.map(|c| crate::world::season::coach_bold(w, c)),
        },
    );
    // The head coach's guidelines (update 2, G2).
    let g = crate::world::guide::club_guidelines(w, t);
    crate::world::guide::apply(w, &mut team, g, oc_call.or(head), dc_call.or(head));
    team.give_orders(crate::player::Level::NFL);
    if w.seat_club(t) && w.seat_interim().is_none() {
        team.order = w.seat_order();
        crate::training::seat::sit_hurt(w, &mut team);
        crate::training::seat::prepare(w, &mut team);
    }
    // The man who took the quarterback's job after a benching.
    crate::world::qb_job::apply(w, crate::world::stories::TeamKey::Nfl(t as u16), &mut team);
    team.film = club.film.clone();
    team.line_chem = 0.25 + 0.15 * back as f64;
    // The strength staff's guard on muscle strains and backs (minor bug 303)
    // with the sports scientists' (support departments, question 5). The
    // sports science lab's guard too (Capital lane C6).
    let guard = (crate::world::departments::game_guard(w, crate::world::people::Who::Club(t), nfl_lab(w, t))
        * crate::world::capital::nfl::soft_tissue_guard(&w.capital, t)) as f32;
    team.players.iter_mut().for_each(|g| g.soft = guard);
    // The sideline's trainers and team doctors (the sideline's call).
    team.medical = crate::world::departments::sideline(w, crate::world::people::Who::Club(t)) as f32;
    // The parts still healing (engine gaps item 17).
    w.training.mark_weak(&mut team, w.today);
    // His word to you: special teams, playing hurt.
    crate::training::word::field::mark(w, &mut team, w.today);
    w.battered.mark(&mut team, w.today);
    super::super::chemistry::apply(w, &mut team, super::super::chemistry::Unit::Nfl);
    // The league's own typical men this season (realism audit, the run lean).
    team.league = w.nfl_season.as_ref().and_then(|s| s.men.clone());
    Some(Side { team, who })
}

/// The NFL's own typical men this season (realism audit, the run lean): the
/// men each active club would dress today at the roster lean's slots,
/// averaged over the league (`game::league_men`). Worked out the day
/// before the season's first game and kept with the season
/// (`NflSeason::men`), so the preseason, the season and the playoffs read
/// the same men and a save plays the same.
pub(crate) fn ensure_league(w: &mut World, d: crate::calendar::Date) {
    let year = w.year;
    let on = w.options.nfl_on_engine(year) && !w.clubs.is_empty();
    let Some(s) = w.nfl_season.as_ref() else { return };
    if !on || s.men.is_some() {
        return;
    }
    let first = super::preseason_dates(w).first().copied().map_or(w.dates.hof_game, |p| p.min(w.dates.hof_game));
    if d.add(1) < first {
        return;
    }
    let teams: Vec<GameTeam> = (0..w.clubs.len())
        .filter(|&t| franchise::active_in(w, t, year))
        .collect::<Vec<_>>()
        .par_iter()
        .filter_map(|&t| game_side(w, t).map(|s| s.team))
        .collect();
    if teams.is_empty() {
        return;
    }
    let refs: Vec<&GameTeam> = teams.iter().collect();
    let mut men = crate::game::league_men(&refs, crate::player::Level::NFL);
    if w.open_development() {
        men.thirds = crate::game::thirds_ahead(&refs);
        let now = crate::game::third_backs(&refs);
        static SCRATCH: std::sync::OnceLock<[f64; 3]> = std::sync::OnceLock::new();
        let first = *SCRATCH.get_or_init(|| now);
        eprintln!("THIRDS {year} {now:.2?} first {first:.2?}");
        men.thirds[2] = (now[2] - first[2]) as f32;
    }
    w.nfl_season.as_mut().unwrap().men = Some(std::sync::Arc::new(men));
}

/// The weather and crowd at an NFL game: the home team's stadium in its
/// era (a dome is indoors; a retractable roof closes for cold, wind or
/// rain), or a neutral site.
pub(crate) fn venue(w: &World, home: usize, away: usize, at: Moment, neutral: bool, loud: f64) -> Venue {
    let year = w.year;
    let seed = w.options.seed as u64;
    let era = franchise::era_in(w, home, year.min(franchise::PRESENT));
    // The club's town: its own after a move (later extras topic 1).
    let (town, st) = crate::world::finance::nfl::city(w, home, year);
    let code = if st.is_empty() { "NY" } else { st.as_str() };
    let state = geo::state_index(code).unwrap_or(0);
    let local = (at.minute / 60) as i32 - et_offset(code);
    // Its stadium's roof: the real one through today, a new stadium's after.
    let roof = if neutral {
        era.map_or(franchise::Roof::Open, |e| e.roof)
    } else {
        crate::world::finance::nfl::roof(w, home, year)
    };
    // The stadium town's own climate (U-e), with the state's swing for the day.
    let outside = weather_in(seed, state, code, &town, at.date, local.clamp(9, 23) as u32);
    let closed = match roof {
        franchise::Roof::Dome => true,
        franchise::Roof::Retractable => outside.temperature < 55.0 || outside.rain || outside.wind > 15.0,
        franchise::Roof::Open => false,
    };
    let wx = if neutral || closed { crate::calendar::weather::indoors() } else { outside };
    let along = (key_uniform(seed ^ 0xA11, (at.date.0 as u64) << 16 ^ (home as u64) << 8 ^ away as u64) * 2.0 - 1.0)
        .clamp(-1.0, 1.0);
    let altitude = if code == "CO" { 5280.0 } else { 0.0 };
    // A full NFL stadium: loud, louder at night and when it matters.
    let crowd = if neutral { 0.3 } else { clamp(0.68 + if local >= 18 { 0.08 } else { 0.0 } + loud, 0.1, 1.0) };
    let cond = Conditions {
        temperature: wx.temperature,
        wind: wx.wind,
        wind_along: along,
        rain: wx.rain,
        snow: wx.snow,
        altitude,
        crowd,
        // The home field's own surface (update 3, F24); a neutral site
        // reads as turf under a roof.
        turf: if neutral { closed } else { crate::world::finance::nfl::turf(w, home, year) },
        ..Conditions::default()
    };
    // When in the game the rain comes and goes, and the lightning.
    let sky = if neutral || closed {
        Sky::default()
    } else {
        let slot = Slot {
            seed,
            key: (home as u64) << 8 ^ away as u64 ^ 1 << 32,
            level: crate::player::Level::NFL,
            state,
            code,
            town: Some(&town),
            date: at.date,
            hour: at.minute as f64 / 60.0 - et_offset(code) as f64,
            // The NFL waits it out.
            if_late: sky::Resume::Tonight,
        };
        sky::game_sky(&slot, &wx, along)
    };
    // Travel (proposed, not confirmed: the college rule's weights): miles,
    // time zones and a body clock kickoff.
    let home_of = |t: usize| franchise::era_in(w, t, year.min(franchise::PRESENT)).map_or("NY", |e| e.state);
    let wear_of = |t: usize| {
        if t == home && !neutral {
            return 0.0;
        }
        let from = home_of(t);
        let a = geo::state_index(from).unwrap_or(0);
        let miles = geo::miles(a, state).min(2500.0);
        let body = (at.minute / 60) as i32 - et_offset(from);
        let early = (11 - body).max(0) as f64;
        let thin = if code == "CO" && from != "CO" { 0.03 } else { 0.0 };
        0.015 * miles / 1000.0 + 0.008 * (et_offset(code) - et_offset(from)).abs() as f64 + 0.01 * early + thin
    };
    let cold_of = |t: usize| {
        if closed || neutral {
            return 0.0;
        }
        let e = franchise::era_in(w, t, year.min(franchise::PRESENT));
        let usual = match e {
            Some(e) if e.roof == franchise::Roof::Dome => 72.0,
            Some(e) => crate::calendar::weather::usual_high_in(e.state, e.city, at.date),
            None => 60.0,
        };
        clamp((usual - wx.temperature - 15.0) / 25.0, 0.0, 1.0) * clamp((45.0 - wx.temperature) / 15.0, 0.0, 1.0)
    };
    Venue {
        cond,
        sky,
        neutral,
        wear: [wear_of(home), wear_of(away)],
        cold_unused: [cold_of(home), cold_of(away)],
        year: w.year,
        kickoff: at.minute as f32 / 60.0 - et_offset(code) as f32,
        indoor: neutral || closed,
        keep: w.seat_plays(crate::calendar::Level::Nfl, [home, away]),
        playoff: false,
        routes: false,
    }
}

/// One NFL game to play: home, away, kickoff, a neutral site, how much it
/// matters to the home crowd.
pub(crate) struct Fixture {
    pub home: usize,
    pub away: usize,
    pub at: Moment,
    pub neutral: bool,
    pub loud: f64,
    pub seed: u64,
    /// A playoff game or the Super Bowl: overtime is played out (update 3,
    /// F25).
    pub playoff: bool,
}

/// Plays a day's games on the engine, all cores. A team that can't field
/// 30 players gets None (the stand-in decides).
pub(crate) fn play(w: &World, games: &[Fixture]) -> Vec<Option<(GameResult, [Side; 2])>> {
    // Each club's side and each game's setup only read the world: on all
    // cores (world speed lane).
    let mut teams: Vec<usize> = games.iter().flat_map(|g| [g.home, g.away]).collect();
    teams.sort_unstable();
    teams.dedup();
    let sides: HashMap<usize, Option<Side>> = teams.par_iter().map(|&t| (t, game_side(w, t))).collect();
    let jobs: Vec<Option<(Side, Side, Venue, u64)>> = games
        .par_iter()
        .map(|g| {
            let mut a = sides.get(&g.home)?.clone()?;
            let mut b = sides.get(&g.away)?.clone()?;
            a.team.day = nfl_day(w, g.home, g.away, &a.team);
            b.team.day = nfl_day(w, g.away, g.home, &b.team);
            let v = Venue { playoff: g.playoff, ..venue(w, g.home, g.away, g.at, g.neutral, g.loud) };
            Some((a, b, v, g.seed))
        })
        .collect();
    // Your game, played live on the game day screens (section 9).
    let live = w.live_result(crate::calendar::Level::Nfl);
    jobs.into_par_iter()
        .zip(games.par_iter())
        .map(|(j, g)| {
            let (a, b, v, seed) = j?;
            if let Some((t, r)) = &live
                && *t == [g.home, g.away]
            {
                return Some((r.clone(), [a, b]));
            }
            let r = quick_game_in(&a.team, &b.team, crate::player::Level::NFL, seed, Default::default(), v);
            Some((r, [a, b]))
        })
        .collect()
}

/// The world reader's game log: an NFL game's row (with the caller's
/// facts in `head`: kind, week, window, line, crowd), its snaps and its
/// situation totals. Only watches.
pub(crate) fn log_game(
    w: &mut World,
    mut head: serde_json::Map<String, serde_json::Value>,
    f: &Fixture,
    r: &GameResult,
    sides: &[Side; 2],
) {
    if !w.logging() {
        return;
    }
    let season = w.nfl_season.as_ref().map_or(w.year, |s| s.year);
    let v = venue(w, f.home, f.away, f.at, f.neutral, f.loud);
    head.insert("level".into(), "nfl".into());
    head.insert("season".into(), season.into());
    head.insert("date".into(), f.at.date.to_string().into());
    head.insert("kickoff".into(), f.at.clock().into());
    head.insert("teams".into(), serde_json::json!([f.home, f.away]));
    head.insert("neutral".into(), f.neutral.into());
    head.insert("indoor".into(), v.indoor.into());
    head.insert("conditions".into(), serde_json::json!(v.cond));
    let body = crate::world::wlog::games::game_body(r, Some([&sides[0].team, &sides[1].team]));
    let row = crate::world::wlog::games::game_row(head, body);
    let plays = crate::world::wlog::games::plays(&r.stats);
    let situ = crate::world::game_log::game_situations(&r.stats, true);
    let Some(l) = w.wlog.as_mut() else { return };
    l.add_situations(season, "nfl", "NFL", [f.home, f.away], situ);
    l.game("games-nfl", "plays-nfl", &row, Some(plays));
}

/// The Data section's tallies for an NFL game (lane NB1): `kind` is
/// regular, wild card, divisional, conference title or super bowl. Only
/// watches.
/// `line`: the closing line (the home side's spread and the total), for
/// the analysts' model (lane NB8).
pub(crate) fn tally_game(
    w: &mut World,
    f: &Fixture,
    r: &GameResult,
    sides: &[Side; 2],
    kind: &'static str,
    line: Option<[f32; 2]>,
) {
    if !w.tallying() {
        return;
    }
    let part = tally_part(w, f, r, sides, kind, line);
    w.tally_game(part);
}

/// An NFL game's tally part (`tally_game`), worked out from the world as
/// it stands: it only reads, so a day's games can be worked out on all
/// cores and added in their order.
pub(crate) fn tally_part(
    w: &World,
    f: &Fixture,
    r: &GameResult,
    sides: &[Side; 2],
    kind: &'static str,
    line: Option<[f32; 2]>,
) -> crate::world::tally::games::Part {
    use crate::world::tally::{Level, games};
    let season = w.nfl_season.as_ref().map_or(w.year, |s| s.year);
    let v = venue(w, f.home, f.away, f.at, f.neutral, f.loud);
    let pos: [std::collections::HashMap<u32, crate::positions::Position>; 2] =
        [0, 1].map(|s| sides[s].team.players.iter().map(|p| (p.id, p.position)).collect());
    let facts = games::Facts {
        level: Level::Nfl,
        season,
        date: f.at.date,
        kind,
        teams: [f.home as u32, f.away as u32],
        group: "NFL".into(),
        neutral: f.neutral,
        conference: false,
        weather: games::Weather {
            temp: v.cond.temperature as f32,
            wind: v.cond.wind as f32,
            rain: v.cond.rain,
            snow: v.cond.snow,
            indoor: v.indoor,
        },
        ranked: [false, false],
        spread: line.map(|l| -l[0]),
        lv: Some(crate::player::Level::NFL),
    };
    games::part(facts, &r.stats, true, &|s, id| pos[s].get(&id).copied())
}

/// The day a club brings into a game (dialogue D4): a division game is the
/// rivalry; the playoffs the engine reads itself.
fn nfl_day(w: &World, t: usize, opp: usize, dressed: &crate::game::GameTeam) -> crate::game::talk::Day {
    use crate::world::folk::Team;
    let year = w.year;
    let div = |x: usize| crate::world::franchise::era_in(w, x, year).map(|e| e.div);
    let rival = div(t).is_some() && div(t) == div(opp);
    crate::world::folk::gametalk::day_for(w, Team::Nfl(t), Team::Nfl(opp), 0.0, rival, dressed)
}

/// Your NFL game today as the day will play it (section 9).
pub(crate) fn seat_setup(w: &World, f: &Fixture) -> Option<super::super::live_seat::SeatSetup> {
    let mut a = game_side(w, f.home)?;
    let mut b = game_side(w, f.away)?;
    a.team.day = nfl_day(w, f.home, f.away, &a.team);
    b.team.day = nfl_day(w, f.away, f.home, &b.team);
    let v = venue(w, f.home, f.away, f.at, f.neutral, f.loud);
    let mut setup = crate::game::GameSetup::new(&a.team, &b.team, crate::player::Level::NFL, f.seed);
    // The season's book, and a playoff game's overtime (update 3, F25).
    setup.rules = crate::game::Rules::for_year(crate::player::Level::NFL, v.year, f.playoff);
    setup.playoff = f.playoff;
    setup.year = v.year;
    setup.cond = v.cond;
    setup.sky = v.sky;
    setup.neutral = v.neutral;
    setup.wear = v.wear;
    setup.cold_unused = v.cold_unused;
    setup.kickoff = v.kickoff;
    setup.indoor = v.indoor;
    let params = crate::game::live::Params::of(&setup);
    Some(super::super::live_seat::SeatSetup {
        begun: None,
        level: crate::calendar::Level::Nfl,
        teams: [f.home, f.away],
        names: [w.nfl_team_name(f.home), w.nfl_team_name(f.away)],
        home: a.team,
        away: b.team,
        params,
    })
}

/// A preseason game: no stats on the season, but the staff's camp read
/// (each player's grade for the game, weighted by his snaps) and the
/// injuries count.
pub(crate) fn record_preseason(w: &mut World, r: &GameResult, sides: &[Side; 2]) {
    let year = w.year;
    for side in 0..2 {
        for (&id, l) in &r.stats.players[side] {
            let Some(&(i, _)) = sides[side].who.get(&id) else { continue };
            let Some(c) = w.people[i].pro.as_mut() else { continue };
            let n = (l.snaps_off + l.snaps_def) as f64;
            if n > 0.0 && l.graded > 0 {
                let (g, m) = c.preseason;
                c.preseason = (g + l.grade() * n, m + n);
            }
        }
    }
    // Injuries by the team he plays for, not his side on the snap (B1: a
    // defender hurt on a snap read the offense's list and never carried),
    // out day by day from the day after the game, as in college. One he
    // finished the game on, playing on or back in, heals its weeks too
    // (engine gaps item 3).
    for &(team, ref inj) in &r.injuries {
        if team > 1 {
            continue;
        }
        let Some(&(i, _)) = sides[team].who.get(&inj.id) else { continue };
        let days = (inj.weeks * 7.0).ceil().max(1.0) as u32;
        let weeks = days.div_ceil(7);
        // Your club decides its own list (minor bug 73).
        let you = crate::world::front_office::reserve::you_decide(w, i);
        w.hurt_pros.0.push(w.people[i].player.id);
        w.training.log_hurt(inj.id, inj.kind, 1 + days, w.today);
        crate::training::word::field::hurt_in_game(w, w.today, inj);
        if days >= 28 {
            crate::world::folk::bonds::injured(w, inj.id);
            crate::world::folk::season_mood::hurt(w, inj.id, 1 + days as i32);
        }
        let season = out_for_season(w, w.today, 1 + days);
        let Some(c) = w.people[i].pro.as_mut() else { continue };
        c.hurt_for(1 + days);
        if weeks >= 6 {
            // A vested veteran out for the season goes straight to injured
            // reserve (`out_for_season`); anyone else hurt before the
            // cutdown must be waived/injured first (real rule), so the
            // cutdown decides: kept, he goes to reserve after it; not kept,
            // he is released with an injury settlement, or reverts to the
            // list when out for the season (trial 9: every camp injury went
            // to reserve, so settlements almost never happened).
            let vested = c.accrued >= 4 && season;
            let placed = vested && !you;
            if placed {
                c.status = Status::Reserve;
                c.pup = false;
                // Placed before the cutdown: out for the season.
                c.ir_out = true;
            }
            let p = &mut w.people[i];
            let age = p.row_age();
            p.note(format!(
                "Hurt in the preseason at {age} ({}, about {weeks} weeks){}.",
                inj.kind.name(),
                if placed { ": injured reserve" } else { "" }
            ));
            if vested && you {
                crate::world::front_office::reserve::recommend(w, i, weeks);
            }
        }
    }
    let _ = year;
}

/// Puts a game on the players' seasons and the teams' film: games, starts,
/// snaps and the opponent's strength, the box score, and injuries (a
/// player out for a long spell goes on injured reserve).
/// `neutral`: a neutral site (an international game, the Super Bowl).
pub(crate) fn record(
    w: &mut World,
    teams: [usize; 2],
    r: &GameResult,
    sides: &[Side; 2],
    opp_z: [f64; 2],
    neutral: bool,
) {
    let year = w.year;
    w.keep_seat_game(crate::calendar::Level::Nfl, teams, &r.stats, r.replay.as_deref(), &r.talks);
    // Growth from results: his plays move his skills, his snaps land.
    if w.options.results.on {
        use crate::world::stories::TeamKey;
        let playoff = w.nfl_season.as_ref().is_some_and(|s| s.booked);
        let (level, pair) = (crate::player::Level::NFL, [&sides[0].team, &sides[1].team]);
        let mut ev = crate::results::evidence(level, &r.stats, pair, playoff);
        if w.open_development() {
            crate::results::faced(level, &r.stats, pair, &mut ev);
        }
        // order-ok: a man plays for one side.
        let ids: HashMap<u32, (usize, Option<TeamKey>)> = (0..2)
            .flat_map(|s| sides[s].who.iter().map(move |(&id, &(i, _))| (id, (i, Some(TeamKey::Nfl(teams[s] as u16))))))
            .collect();
        crate::results::world_game(w, level, ev, &|id| ids.get(&id).copied());
    }
    // The league's numbers for the game boards (lane 9), by season.
    let season = w.nfl_season.as_ref().map_or(year, |s| s.year);
    crate::world::charts::add_game(w, season, crate::world::charts::NFL, &r.stats);
    if let Some(o) = w.tape_watch(crate::calendar::Level::Nfl) {
        w.keep_tape(&o, crate::calendar::Level::Nfl, teams, &r.stats, &r.film);
    }
    // The stories around the game (final build lane 8): the home side's
    // chance from the two strengths read at kickoff, and whether the
    // regular season is over.
    let postseason = w.nfl_season.as_ref().is_some_and(|s| s.booked);
    let pre = 1.0 / (1.0 + (-(1.1 * (opp_z[1] - opp_z[0]) + 0.1)).same_exp());
    crate::world::stories::nfl_game(w, teams, &r.stats, postseason, pre);
    if w.options.keep_game_log && w.recording {
        w.game_log.add_nfl(year, teams, &r.stats);
    }
    for side in 0..2 {
        let t = teams[side];
        if let Some(c) = w.clubs.get_mut(t) {
            c.film.add(&r.film[side]);
        }
        // Every practice squad player dressed for the game used one of his
        // elevations, whether he played a snap or not (bug check, build 9:
        // only those with a stat line counted).
        for &(i, _) in sides[side].who.values() {
            super::squad::count_elevation(w, i);
        }
        // The most snaps any man played on each side of the ball: a man
        // on for half of them on his side started it as he saw it.
        let most = [
            r.stats.players[side].values().map(|l| l.snaps_off).max().unwrap_or(0),
            r.stats.players[side].values().map(|l| l.snaps_def).max().unwrap_or(0),
        ];
        for (&id, l) in &r.stats.players[side] {
            let Some(&(i, starter)) = sides[side].who.get(&id) else { continue };
            let pos = w.people[i].player.position;
            let Some(c) = w.people[i].pro.as_mut() else { continue };
            let dressed = l.snaps_off + l.snaps_def + l.snaps_st > 0;
            if dressed {
                // A game back sharpens him (rust lasts at most three games).
                c.sharpness = (c.sharpness + 0.34).min(1.0);
            }
            let s = c.season_mut(year);
            s.team = Some(t);
            // A playoff game goes on his playoff line, not the season's
            // (minor bug 93); the opponents' strength stays a regular-season
            // read.
            if postseason {
                s.playoffs.get_or_insert_with(Default::default).add(l);
                if dressed && starter {
                    s.playoff_starts += 1;
                }
                continue;
            }
            if dressed {
                s.games += 1;
                if starter {
                    s.starts += 1;
                }
                if let Some(n) = s.field_starts.as_mut() {
                    *n += field_start(pos, l, most) as u32;
                }
            }
            s.snaps[0] += l.snaps_off;
            s.snaps[1] += l.snaps_def;
            s.snaps[2] += l.snaps_st;
            s.opp += opp_z[side] * (l.snaps_off + l.snaps_def) as f64;
            s.stats.add(l);
        }
    }
    // Who each team played without (minor bug 96): a man on its reserve
    // list, or on its roster and still out hurt at kickoff, missed the
    // game, and his season row counts it. The real 2.35 games a season
    // count both, every week on the list (a healed man with no return
    // missed those games to his injury too) and the men listed out on the
    // 53, as nflverse's weekly rosters and injury reports have them
    // (2022-2025, `nfl_injured_lists.json`; NFL games missed, 2026-12-23:
    // the rows had left the list out against the reports' 1.2, which leave
    // out every man put on reserve without a report entry). The rows used
    // to keep the yearly step's roll (0.56).
    if !postseason {
        for t in teams {
            let men = w.clubs.get(t).map_or(Vec::new(), |c| c.roster.clone());
            for i in men {
                let p = &mut w.people[i];
                let out = p
                    .pro
                    .as_ref()
                    .is_some_and(|c| c.status == Status::Reserve || c.status == Status::Roster && c.out_weeks > 0);
                if let Some(row) = p.player.history.last_mut().filter(|h| out && h.level == crate::player::Level::NFL) {
                    row.games_missed += 1;
                }
            }
        }
    }
    // The record store's game marks (update 3, lane L20).
    crate::world::marks::nfl_game(w, teams, &r.stats, neutral);
    // The hits the officials flagged, for the league office (coach fire).
    use crate::world::folk::Team;
    crate::world::folk::rules::game_flags(
        w,
        crate::calendar::Level::Nfl,
        [Team::Nfl(teams[0]), Team::Nfl(teams[1])],
        &r.stats.hit_flags(),
        [&[], &[]],
    );
    // By team, day by day (B1; see `record_preseason`).
    for &(team, ref inj) in &r.injuries {
        if team > 1 {
            continue;
        }
        let Some(&(i, _)) = sides[team].who.get(&inj.id) else { continue };
        // The medical staff: a good one brings a player back sooner
        // (section 6 topic 10; proposed, not confirmed: up to 12%); the
        // injured get the department's time first (support departments).
        let t = teams[team];
        // And the training room (Capital lane C6).
        let med = if t < w.clubs.len() {
            crate::world::people::Support::zf(crate::world::departments::first(
                w,
                crate::world::people::Who::Club(t),
                crate::world::departments::Area::Medical,
            ))
        } else {
            0.0
        } + crate::world::capital::nfl::recovery_units(&w.capital, t);
        let days = (inj.weeks * (1.0 - 0.12 * med) * 7.0).ceil().max(1.0) as u32;
        let weeks = days.div_ceil(7);
        let ir = ir_due_at(w, t, w.today, days);
        // Your club decides its own list (minor bug 73): the medical staff
        // recommends.
        let you = crate::world::front_office::reserve::you_decide(w, i);
        w.hurt_pros.0.push(w.people[i].player.id);
        w.training.log_hurt(inj.id, inj.kind, 1 + days, w.today);
        crate::training::word::field::hurt_in_game(w, w.today, inj);
        if days >= 28 {
            crate::world::folk::bonds::injured(w, inj.id);
            crate::world::folk::season_mood::hurt(w, inj.id, 1 + days as i32);
        }
        let Some(c) = w.people[i].pro.as_mut() else { continue };
        c.hurt_for(1 + days);
        if ir && you && c.status == Status::Roster {
            crate::world::front_office::reserve::recommend(w, i, weeks);
        } else if ir && c.status == Status::Roster {
            c.status = Status::Reserve;
            c.pup = false;
            let name = w.nfl[t].name;
            let p = &mut w.people[i];
            let age = p.row_age();
            p.note(format!(
                "Placed on injured reserve by the {name} at {age} ({}, about {weeks} weeks).",
                inj.kind.name()
            ));
        }
    }
    seat_hurt(w, crate::calendar::Level::Nfl, teams, &r.injuries);
    // Who has the quarterback's job after a benching.
    for (side, t) in teams.into_iter().enumerate() {
        let day = crate::world::qb_job::team_day(&r.stats, side, &sides[side].team, crate::player::Level::NFL);
        crate::world::qb_job::after_game(w, crate::world::stories::TeamKey::Nfl(t as u16), &day);
    }
    let _ = Stage::Pro;
}

/// He started the game as he saw it: on for half the
/// most snaps any teammate played on his side of the ball
/// (`seen::START_SHARE`, as your own games read it), whoever the club
/// listed; a kicker, punter or long snapper who kicked in it.
pub(crate) fn field_start(pos: crate::positions::Position, l: &crate::game::stats::StatLine, most: [u32; 2]) -> bool {
    if pos.is_specialist() {
        return l.snaps_st > 0;
    }
    let off = crate::world::folk::seen::offense(pos);
    let (snaps, top) = if off { (l.snaps_off, most[0]) } else { (l.snaps_def, most[1]) };
    top > 0 && snaps as f64 >= crate::world::folk::seen::START_SHARE * top as f64
}

/// Your club's men a kept game said nothing about (code oddity 29): out
/// hurt at kickoff (his own days, `ProCareer::out_days`, whatever hurt
/// him) or hurt in it and done for the game. A man who played on hurt or
/// came back in finished it, so his game counts, though `record` has
/// already put this game's days on him (engine gaps item 3: the injury
/// stays after the game). A pro's injuries are not on your trainers' list,
/// so the game keeps them (`SeatGame::hurt`) for `seen::games`, which
/// reads a game he missed hurt as nothing against your word.
pub(crate) fn seat_hurt(
    w: &mut World,
    level: crate::calendar::Level,
    teams: [usize; 2],
    injuries: &[(usize, crate::game::sim::Injury)],
) {
    if !w.seat_plays(level, teams) {
        return;
    }
    let (Some((_, t)), Some(team)) = (w.seat_team(), crate::world::folk::Team::seat(w)) else { return };
    let side = if teams[0] == t { 0 } else { 1 };
    let ours = || injuries.iter().filter(|x| x.0 == side).map(|x| &x.1);
    let done = |x: &crate::game::sim::Injury| !x.plays_on && x.back.is_none();
    // Hurt in it and finished it: his days are this game's, not kickoff's.
    let finished: Vec<u32> = ours().filter(|x| !done(x)).map(|x| x.id).collect();
    let mut ids: Vec<u32> = team
        .roster(w)
        .into_iter()
        .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.out_days > 0 || c.out_weeks > 0))
        .map(|i| w.people[i].player.id)
        .filter(|id| !finished.contains(id))
        .collect();
    ids.extend(ours().filter(|x| done(x)).map(|x| x.id));
    ids.sort_unstable();
    ids.dedup();
    let today = w.today;
    if let Some(g) = w.seat_games.last_mut().filter(|g| g.level == level && g.teams == teams && g.date == today) {
        g.hurt = ids;
    }
}

/// A week of practice (Tuesday, from the veterans' report to the Super
/// Bowl): each healthy player on a roster or practice squad may get hurt
/// in practice, more in camp's long padded days than in season, more for
/// the injury-prone and for older bodies (soft tissue). Trial 9 finding
/// 13: injuries only came from games, while real practices give about
/// 41% of NFL time-loss injuries (lower body, 2015-2018: Mack et al., Am J
/// Sports Med 2020, PMID 32485114). The mix leans to hamstrings and
/// ankles; how long each lasts is the game's (`injury_weeks`). A camp
/// injury is handled as a preseason one (the cutdown decides a
/// non-vested player), a season one as a game's (injured reserve past its
/// minimum). Proposed, not confirmed: about 0.35 week-plus injuries a
/// team a season week, and camp's from `CAMP_HURT`.
///
/// The six-part day: each practice day draws its own share of the week's
/// risk (`share`), for the clubs practicing then (`clubs`), right after
/// their practice (`training::days`).
pub(crate) fn practice_injuries(w: &mut World, d: crate::calendar::Date, clubs: &[usize], share: f64) {
    use crate::game::sim::{InjuryKind as K, injury_weeks_in};
    let camp = d < w.dates.cutdown.date;
    let base = if camp { CAMP_HURT } else { 0.009 } * share;
    const MIX: [(K, f64); 12] = [
        (K::Hamstring, 22.0),
        (K::AnkleSprain, 15.0),
        (K::Knee, 14.0),
        (K::Bruise, 10.0),
        (K::Shoulder, 7.0),
        (K::Back, 6.0),
        (K::Hand, 6.0),
        (K::HighAnkleSprain, 4.0),
        (K::Concussion, 4.0),
        (K::Acl, 2.5),
        (K::Ribs, 2.0),
        (K::Fracture, 2.0),
    ];
    let sev = crate::game::sim::injury_severe_level(crate::player::Level::NFL);
    let seed = w.options.seed as u64 ^ 0x9AC7 ^ (d.0 as u64) << 20;
    for &t in clubs {
        // The medical department, the injured first (support departments).
        let who = crate::world::people::Who::Club(t);
        let med = crate::world::people::Support::zf(crate::world::departments::first(
            w,
            who,
            crate::world::departments::Area::Medical,
        ));
        // The strength staff's guard on muscle strains and backs (minor bug
        // 303) with the sports scientists' (support departments).
        let guard = crate::world::departments::game_guard(w, who, nfl_lab(w, t));
        let (mix, guarded) = crate::game::sim::guarded_mix(&MIX, guard);
        // The serious grades a club puts straight on reserve (`sim::severe`).
        let (mix, serious) = crate::game::sim::severe_mix(&mix, sev);
        let name = w.nfl[t].name;
        let roster = w.clubs[t].roster.clone();
        // The week's practice plan (section 6b): more padded and full-speed
        // work than an average staff's raises the risk, less lowers it.
        let plan = w.training.club_risk.get(t).map_or(1.0, |&r| r as f64);
        for i in roster {
            let p = &w.people[i];
            let Some(c) = p.pro.as_ref() else { continue };
            if !matches!(c.status, Status::Roster | Status::PracticeSquad) || c.out_weeks > 0 {
                continue;
            }
            let prone = 0.55 + p.player.injury_proneness / 18.0;
            let age = 1.0 + 0.03 * (p.player.age as f64 - 26.0).max(0.0);
            let spec = if p.player.position.is_specialist() { 0.25 } else { 1.0 };
            // A sudden jump in load (topic 7): soft tissue gives.
            let spike = p.player.train.spike();
            let load = if spike > 1.3 { 1.0 + 0.8 * (spike - 1.3) } else { 1.0 };
            // A part still healing goes again more easily (engine gaps item
            // 17): its weight in the mix and the chance with it.
            let weak = w.training.weak(p.player.id, d);
            let (wmix, again) = crate::game::sim::weak_mix(&mix, weak);
            if key_uniform(seed, p.player.id as u64)
                >= base * prone * age * spec * plan * load * guarded * serious * again
            {
                continue;
            }
            let mut rng = crate::rng::Rng::new((seed as u32) ^ p.player.id.wrapping_mul(0x9E37_79B1));
            let kind = rng.weighted(&wmix);
            let recovery = p.player.game.recovery;
            let weeks = injury_weeks_in(kind, sev, &mut rng) * (1.3 - 0.03 * recovery) * (1.0 - 0.12 * med);
            let (weeks, _) = crate::game::sim::again_weeks(weak, kind, weeks);
            // Day by day from tomorrow (B1).
            let days = (weeks * 7.0).ceil() as u32;
            if days == 0 {
                continue;
            }
            let weeks = days.div_ceil(7);
            let vested = c.accrued >= 4;
            let squad = c.status == Status::PracticeSquad;
            let season = out_for_season(w, d, days);
            let long = ir_due_at(w, t, d, days);
            let you = crate::world::front_office::reserve::you_decide(w, i);
            w.hurt_pros.0.push(w.people[i].player.id);
            w.training.log_hurt(w.people[i].player.id, kind, days, d);
            let c = w.people[i].pro.as_mut().unwrap();
            c.hurt_for(days);
            let due = if camp { season && vested } else { long && !squad };
            // Your club decides its own list (minor bug 73).
            let ir = due && !you;
            if ir {
                c.status = Status::Reserve;
                c.pup = false;
                // Placed in camp, before the cutdown: out for the season.
                c.ir_out = camp;
            }
            let p = &mut w.people[i];
            let age = p.row_age();
            if camp && weeks >= 6 {
                p.note(format!(
                    "Hurt in camp practice at {age} ({}, about {weeks} weeks){}.",
                    kind.name(),
                    if ir { ": injured reserve" } else { "" }
                ));
            } else if ir {
                p.note(format!(
                    "Placed on injured reserve by the {name} at {age} ({} in practice, about {weeks} weeks).",
                    kind.name()
                ));
            }
            if due && you {
                crate::world::front_office::reserve::recommend(w, i, weeks);
            }
        }
    }
}

/// A healthy man's chance a camp week to be hurt in practice, before his
/// own lean (`practice_injuries`; 0.0155 until 2026-12-23, when camp gave a
/// club 1.2 injuries of 18 weeks or more a year and its list 3.4 men in
/// week 1). Real: 72.8 injuries a camp at one club in 1998-2007, 0.4 of
/// them season-ending per 1,000 practice exposures and 5.4 per 1,000 in
/// preseason games (Feeley et al. 2008), so about 2.4 a club over a camp and
/// three games; 10.4 torn ACLs a year in the league's preseason practices
/// (IQVIA, 2016-2020); 5.6 men a club on injured reserve in week 1, three in
/// four of them for the season (nflverse weekly rosters, 2022-2025).
/// Proposed, not confirmed.
const CAMP_HURT: f64 = 0.0255;

/// The shortest stay on injured reserve (minor bug B28): before 2012 the
/// list ended a season, so only long injuries went on it (about six weeks,
/// proposed, not confirmed); 2012-2019 a player designated to return sat
/// eight games; three in 2020-21, four from 2022.
pub(crate) fn ir_minimum(year: i32) -> u32 {
    match year {
        ..=2011 => 6,
        2012..=2019 => 8,
        2020 | 2021 => 3,
        _ => 4,
    }
}

/// Whether a club puts a man out `days` on injured reserve in season (NFL
/// games missed, 2026-12-23): only when he will miss more than the list's
/// shortest stay, a week past it. A man due back about when the minimum
/// would let him stays on the 53 and sits: the list costs his roster place
/// nothing then but takes one of the season's returns and holds him past
/// his healing if he heals early. Real 2022-2025 (nflverse injury reports
/// and weekly rosters): about 6.5 of a club's men listed out a season
/// missed four games or more, and 3.6 of them went on reserve. Proposed, not
/// confirmed: the week.
pub(crate) fn ir_due(days: u32, year: i32) -> bool {
    days >= 7 * (ir_minimum(year) + 1)
}

/// Whether club `t` puts a man hurt on `d` for `days` on injured reserve in
/// season: `ir_due`, or, once the club is out of the playoff race
/// (`nfl_year::out_of_race`), whenever he is out past its last game. The
/// list then costs the club none of his games and gives his place to a man
/// who can play. Real 2022-2025 (nflverse weekly rosters): 0.55 to 0.6 of
/// a club's men a week go on the list to week 14, then 0.71, 0.73, 0.93 and
/// 0.98 in weeks 15 to 18.
pub(crate) fn ir_due_at(w: &World, t: usize, d: crate::calendar::Date, days: u32) -> bool {
    ir_due(days, w.year)
        || out_for_season(w, d, days)
            && w.nfl_season.as_ref().is_some_and(|s| {
                !s.booked && crate::world::nfl_year::out_of_race(s, t, (w.rules.nfl_playoff_teams / 2) as usize)
            })
}

/// Whether a man hurt on `d` for `days` is out past the regular season's
/// last Sunday (NFL games missed, 2026-12-23). Before the cutdown a club
/// puts a vested man on injured reserve only then, since a list made
/// before the cutdown ends his season (real rule); anyone out less waits
/// for the cutdown and goes on the list after it with his return open.
/// A man cut while out for the season who clears waivers reverts to the
/// club's list (real: waived/injured) rather than taking a settlement,
/// which would cost the club the same and its rights to him.
pub(crate) fn out_for_season(w: &World, d: crate::calendar::Date, days: u32) -> bool {
    w.dates.nfl_weeks.last().is_some_and(|&last| d.add(days as i32) > last)
}

/// How many players a team may bring back from injured reserve in a
/// season (real: none before 2012, one 2012-16, two 2017-19, unlimited in
/// 2020-21, eight from 2022).
pub fn ir_returns(year: i32) -> u32 {
    match year {
        ..=2011 => 0,
        2012..=2016 => 1,
        2017..=2019 => 2,
        2020 | 2021 => 99,
        _ => 8,
    }
}

/// The returns a club may use by today: from 2024 a playoff club gets two
/// more in the postseason, ten in all (minor bug B28).
pub fn ir_returns_on(w: &World) -> u32 {
    let n = ir_returns(w.year);
    if w.year >= 2024 && w.today >= w.dates.wild_card { n + 2 } else { n }
}

/// A club's sports science lab level, 0-5 (Capital lane C6), for the
/// sports scientists' read (support departments).
pub(crate) fn nfl_lab(w: &crate::world::World, t: usize) -> f64 {
    crate::world::capital::nfl::rooms_of(&w.capital, t)
        .map_or(0.0, |r| r.level(crate::world::capital::rooms::Room::SportsScience))
}
