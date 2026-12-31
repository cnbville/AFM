//! V15, the locker room: who's close to whom on your team, how each man
//! feels and why, who has a say in the room, where there's friction, and
//! how well each unit knows each other. Ties, moods, their dated reasons
//! and the captains are the world's own (section 6); the friction and the
//! say in the room are read from them, and the chemistry is the seasons
//! the starters have played together, as the engine reads it.

use afm_engine::calendar::day_text;
use afm_engine::same::Same;
use afm_engine::text::upper_first;
use std::collections::{HashMap, HashSet};

use afm_engine::game::stats::{GameStats, PlayType, SPRUNG_RUN};
use afm_engine::player::PlayingTime;
use afm_engine::positions::Position;
use afm_engine::training::room::{self, Mover};
use afm_engine::world::World;
use afm_engine::world::charts::pair_chemistry;
use afm_engine::world::folk::ties::Kind;
use afm_engine::world::folk::{Team, captain, life, rules, season_mood, takeover, talks, ties};
use afm_engine::world::people::Why;
use afm_engine::world::stay_seen::Seer;
use serde_json::{Value, json};

use crate::Reply;
use crate::views;

/// The map shows this many men at most.
const SHOWN: usize = 18;

const GROUPS: [&str; 4] = ["Offensive line", "Backs and receivers", "Defense", "Kicking"];

/// Where a position sits on the map.
fn group(p: Position) -> usize {
    match p {
        Position::OT | Position::IOL => 0,
        Position::QB | Position::RB | Position::WR | Position::TE => 1,
        Position::K | Position::P | Position::LS => 3,
        _ => 2,
    }
}

/// The mood in five steps (1 very unhappy to 5 very happy), the bands the
/// player pages use.
fn mood_step(m: f32) -> u8 {
    match m {
        x if x > 0.5 => 5,
        x if x > 0.15 => 4,
        x if x > -0.15 => 3,
        x if x > -0.5 => 2,
        _ => 1,
    }
}

const MOOD: [&str; 5] = ["Very unhappy", "Unhappy", "Settled", "Happy", "Very happy"];
const SAY: [&str; 5] = ["little", "some", "fair", "a lot", "the most"];

fn surname(n: &str) -> &str {
    afm_engine::world::names::surname_of(n)
}

/// One friction: the starter, the man who wants his place, the position,
/// and whether the starter took his place from him.
struct Friction {
    starter: usize,
    rival: usize,
    pos: Position,
    benched: bool,
}

impl Friction {
    /// The man who wants the place, against the starter's name.
    fn wants(&self, starter: &str) -> String {
        if self.benched { format!("lost his snaps to {starter}") } else { format!("wants {starter}'s snaps") }
    }

    /// The man who wants the place, as the starter's card names him.
    fn wants_his(&self) -> &'static str {
        if self.benched { "lost his snaps to him" } else { "wants his snaps" }
    }

    /// The starter, as the man who wants his place sees him.
    fn holder(&self) -> &'static str {
        if self.benched { "took his snaps" } else { "starts ahead of him" }
    }
}

pub fn board(w: &World) -> Reply {
    let team = Team::seat(w).ok_or("Start a career first.")?;
    let tref = views::mine(w).ok_or("Start a career first.")?;
    let roster: Vec<usize> = team.roster(w);
    if roster.is_empty() {
        return Ok(json!({ "none": true, "team": views::team_brief(w, tref) }));
    }
    let on: HashMap<u32, usize> = roster.iter().map(|&i| (w.people[i].player.id, i)).collect();
    let captains: HashSet<usize> = takeover::captains_of(w, team).into_iter().collect();
    // Who is a captain by a vote or a pick: a man leading a room that has
    // none is no captain on a card.
    let named: HashSet<usize> = captains.iter().copied().filter(|&i| captain::is_captain(w, team, i)).collect();
    let council = &w.folk.rules.council;
    // Your staff's read of who might leave (sanity check J1): what they think
    // is on a man's mind never reads his lean itself.
    let seer = Seer::new(w);
    let starters = starters_of(w, &roster, &on);
    let starter: HashSet<usize> = starters.iter().flat_map(|(_, v)| v.iter().copied()).collect();

    // The say in the room: where his standing ranks on the roster
    // (captains at least "a lot").
    let mut ranked = roster.clone();
    ranked.sort_by(|&a, &b| takeover::standing(w, b).same_cmp(&takeover::standing(w, a)));
    let n = roster.len();
    let say: HashMap<usize, u8> = ranked
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let pct = k as f64 / n as f64;
            let s = match pct {
                x if x < 0.05 => 5,
                x if x < 0.2 => 4,
                x if x < 0.5 => 3,
                x if x < 0.8 => 2,
                _ => 1,
            };
            (i, if captains.contains(&i) { s.max(4) } else { s })
        })
        .collect();

    // Friction: a man behind a starter at his position, unhappy and saying
    // it's his role (his mood's own reason: a man who won't say why isn't
    // read as wanting a starter's snaps), and the starter at the bottom of
    // that position's order.
    let mut friction: Vec<Friction> = Vec::new();
    for (pos, list) in &starters {
        let Some(&last) = list.last() else { continue };
        let mut rivals: Vec<usize> = roster
            .iter()
            .copied()
            .filter(|&i| w.people[i].player.position == *pos && !list.contains(&i))
            .filter(|&i| w.people[i].mood < -0.15 && Why::from_u8(w.people[i].mood_why) == Why::Role)
            .collect();
        rivals.sort_by(|&a, &b| w.people[a].mood.same_cmp(&w.people[b].mood));
        if let Some(&r) = rivals.first() {
            let benched = talks::reasons(w, w.people[r].player.id).iter().any(|x| x.1 == "was benched");
            friction.push(Friction { starter: last, rival: r, pos: *pos, benched });
        }
    }
    friction.sort_by(|a, b| w.people[a.rival].mood.same_cmp(&w.people[b.rival].mood));
    friction.truncate(4);

    // Trouble: unhappy, sitting out, or something at home.
    let trouble = |i: usize| {
        let p = &w.people[i];
        p.mood <= -0.15 || rules::sitting(w, p.player.id, w.today) || life::known_event(w, p.player.id).is_some()
    };

    // Who the map shows: captains, the friction, the starters in trouble
    // and the most unhappy, then the starters by their say in the room.
    let mut pick: Vec<usize> = Vec::new();
    let push = |pick: &mut Vec<usize>, i: usize| {
        if !pick.contains(&i) && pick.len() < SHOWN {
            pick.push(i);
        }
    };
    for &i in &ranked {
        if captains.contains(&i) {
            push(&mut pick, i);
        }
    }
    for f in &friction {
        push(&mut pick, f.rival);
        push(&mut pick, f.starter);
    }
    let mut sad: Vec<usize> = roster.iter().copied().filter(|&i| trouble(i)).collect();
    sad.sort_by(|&a, &b| {
        (!starter.contains(&a)).cmp(&!starter.contains(&b)).then(w.people[a].mood.same_cmp(&w.people[b].mood))
    });
    for &i in sad.iter().take(4) {
        push(&mut pick, i);
    }
    for &i in &ranked {
        if starter.contains(&i) && group(w.people[i].player.position) < 3 {
            push(&mut pick, i);
        }
    }
    for &i in &ranked {
        push(&mut pick, i);
    }
    let at: HashMap<usize, usize> = pick.iter().enumerate().map(|(k, &i)| (i, k)).collect();

    // The links on the map, among the men it shows.
    let mut edges: Vec<Value> = Vec::new();
    for (ka, &a) in pick.iter().enumerate() {
        let id = w.people[a].player.id;
        // A tie of a man with himself (an old save's) is left out, and a
        // tie drawn twice shows once.
        for t in w.folk.ties.of_id(id).filter(|t| t.a == id && t.b != id && t.together) {
            let Some(&b) = on.get(&t.b) else { continue };
            let Some(&kb) = at.get(&b) else { continue };
            let (k, why) = tie_words(t.kind, t.strength, t.since);
            let e = json!({ "a": ka, "b": kb, "k": k, "why": why });
            if !edges.contains(&e) {
                edges.push(e);
            }
        }
    }
    for f in &friction {
        if let (Some(&a), Some(&b)) = (at.get(&f.rival), at.get(&f.starter)) {
            let (r, s) = (&w.people[f.rival].name, &w.people[f.starter].name);
            edges.push(json!({ "a": a, "b": b, "k": "t", "why": format!("{} {}", surname(r), f.wants(surname(s))) }));
        }
    }

    // Snaps this season.
    let snaps = snap_shares(w);
    let nodes: Vec<Value> =
        pick.iter().map(|&i| node(w, i, &on, &named, &starter, &say, &friction, &snaps, &seer)).collect();

    // Chemistry: how well each unit's starters know each other (none kept
    // in another league).
    let unit = |f: &dyn Fn(Position) -> bool| -> Value {
        let set: Vec<usize> = starter.iter().copied().filter(|&i| f(w.people[i].player.position)).collect();
        mean_chemistry(w, &set)
    };
    let kept = roster.len() >= 2 && pair_chemistry(w, roster[0], roster[1]).is_some();
    let chem = if kept {
        json!([
            { "n": "Team", "v": unit(&|p| group(p) < 3), "of": "the starters together" },
            { "n": "Offense", "v": unit(&|p| group(p) < 2), "of": "the offense's starters" },
            { "n": "Defense", "v": unit(&|p| group(p) == 2), "of": "the defense's starters" },
            { "n": "O-line", "v": unit(&|p| group(p) == 0), "of": "the five up front" },
        ])
    } else {
        json!([])
    };

    // Worth knowing.
    let mut notes: Vec<Value> = Vec::new();
    for f in &friction {
        let (a, b) = (&w.people[f.starter], &w.people[f.rival]);
        notes.push(json!({
            "tag": "Friction",
            "t": format!("{} and {}", surname(&a.name), surname(&b.name)),
            "s": format!("{}: {} {}", f.pos.name(), b.name, f.wants(surname(&a.name))),
            "sel": at.get(&f.rival),
            "act": { "k": "talk", "id": b.player.id, "s": "role", "label": format!("Talk to {}", surname(&b.name)) },
            "warn": true,
        }));
    }
    let mut unhappy: Vec<usize> =
        pick.iter().copied().filter(|&i| w.people[i].mood <= -0.15 && !friction.iter().any(|f| f.rival == i)).collect();
    unhappy.sort_by(|&a, &b| w.people[a].mood.same_cmp(&w.people[b].mood));
    for &i in unhappy.iter().take(2) {
        let p = &w.people[i];
        let (subject, words) = talks::concern_seen(w, i, &seer);
        // Low without one thing he points to: say so, not "settled".
        let words =
            if words.starts_with("nothing much") { "down, with no one thing he points to".into() } else { words };
        notes.push(json!({
            "tag": "Unhappy",
            "t": p.name,
            "s": upper_first(&words),
            "sel": at.get(&i),
            "act": { "k": "talk", "id": p.player.id, "s": subject.key(), "label": format!("Talk to {}", surname(&p.name)) },
            "warn": true,
        }));
    }
    // The strongest mentor tie of a man on the map, from the shown men's
    // own ties (not the world's whole list).
    let mentor = pick
        .iter()
        .flat_map(|&i| w.folk.ties.of_id(w.people[i].player.id))
        .filter(|t| t.kind == Kind::Mentor && t.together && t.a != t.b)
        .filter_map(|t| Some((on.get(&t.a)?, on.get(&t.b)?, t.strength)))
        .max_by_key(|x| x.2);
    if let Some((&a, &b, _)) = mentor {
        let (m, s) = (&w.people[a], &w.people[b]);
        notes.push(json!({
            "tag": "Mentor",
            "t": m.name,
            "s": format!("Teaching {}, {}", s.name, s.player.position.name()),
            "sel": at.get(&a).or(at.get(&b)),
            "act": { "k": "page", "id": m.player.id, "label": "His page" },
            "warn": false,
        }));
    }

    // Every man, for the groups, morale and leaders views.
    let rows: Vec<Value> = ranked
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            let id = p.player.id;
            let why = talks::reasons(w, id)
                .into_iter()
                .next()
                .map(|x| upper_first(&x.1))
                .unwrap_or_else(|| upper_first(&talks::concern_seen(w, i, &seer).1));
            let sc = snaps_cell(w, i, &snaps);
            json!({
                "id": id,
                "name": p.name,
                "pos": p.player.position.name(),
                "g": group(p.player.position),
                "cls": views::class_text(w, p),
                "m": mood_step(p.mood),
                "say": say[&i],
                "cap": named.contains(&i),
                "council": council.contains(&id),
                "starter": starter.contains(&i),
                "friends": friends_here(w, id, &on),
                "why": why,
                "snaps": sc["v"],
                // The table's head says snaps: only last year's role needs a word.
                "snapsSub": if sc["sub"] == "last year" { sc["sub"].clone() } else { Value::Null },
                "shown": at.get(&i),
            })
        })
        .collect();

    // The rooms: each position's mood, ties inside it, its starters'
    // chemistry, the unlock it gave this season and who takes the others
    // along or keeps them back in what they do on their own.
    let unlock = unlocks(w);
    let movers = room::movers(w);
    let mover = |m: &Mover| {
        let p = &w.people[m.man];
        let men = if m.others == 1 { "1 other".to_string() } else { format!("{} others", m.others) };
        let does = if m.lifts {
            format!("is always there first: {men} here put in more on their own beside him.")
        } else {
            format!("starts without putting in the work: {men} here put in less on their own.")
        };
        json!({ "id": p.player.id, "name": p.name, "lifts": m.lifts, "words": does })
    };
    let rooms: Vec<Value> = Position::ALL
        .iter()
        .filter_map(|&pos| {
            let men: Vec<usize> = roster.iter().copied().filter(|&i| w.people[i].player.position == pos).collect();
            if men.is_empty() {
                return None;
            }
            let mood = men.iter().map(|&i| w.people[i].mood).sum::<f32>() / men.len() as f32;
            let ids: HashSet<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
            // Each pair's ties from its men's own lists, counted once (a
            // tie drawn twice counts once, as on the map).
            let mut pairs: HashSet<(u32, u32, u8)> = HashSet::new();
            for &id in &ids {
                for t in w.folk.ties.of_id(id).filter(|t| t.together && t.a != t.b) {
                    if ids.contains(&t.a) && ids.contains(&t.b) {
                        pairs.insert((t.a.min(t.b), t.a.max(t.b), t.kind as u8));
                    }
                }
            }
            let links = pairs.len();
            let st: Vec<usize> = men.iter().copied().filter(|i| starter.contains(i)).collect();
            let chem = mean_chemistry(w, &st);
            Some(json!({
                "pos": pos.name(),
                "g": group(pos),
                "n": men.len(),
                "mood": MOOD[mood_step(mood) as usize - 1],
                "low": mood <= -0.15,
                "unhappy": men.iter().filter(|&&i| w.people[i].mood <= -0.15).count(),
                "links": links,
                "chem": chem,
                "unlock": unlock.get(&pos),
                "movers": movers.iter().filter(|m| w.people[m.man].player.position == pos).map(mover).collect::<Vec<_>>(),
            }))
        })
        .collect();

    let mood = talks::team_mood(w, team);
    // The last game, when it was this past week and your team's (a game
    // from the job you just left isn't).
    let last = w.seat_team().and_then(|(level, t)| {
        let g = w.seat_games().last().filter(|g| g.date.days_to(w.today) <= 7 && g.level == level)?;
        let us = g.teams.iter().position(|&x| x == t)?;
        Some(g.names[1 - us].clone())
    });
    Ok(json!({
        "team": views::team_brief(w, tref),
        "date": day_text(w.today),
        "after": last,
        "mood": { "words": talks::mood_words(mood), "step": mood_step(mood), "why": season_mood::room_why(w, team) },
        "roster": n,
        "shown": pick.len(),
        "groups": GROUPS,
        "chem": chem,
        "nodes": nodes,
        "edges": edges,
        "notes": notes,
        "rows": rows,
        "rooms": rooms,
        "say": SAY,
        "moods": MOOD,
    }))
}

/// A room's word for its men, in the unlock lines.
fn room_men(p: Position) -> &'static str {
    match p {
        Position::OT => "tackles",
        Position::IOL => "interior linemen",
        Position::TE => "tight ends",
        Position::WR => "receivers",
        Position::RB => "backs",
        Position::EDGE => "edge rushers",
        Position::DT => "defensive tackles",
        _ => "linebackers",
    }
}

/// A rusher's room reads his double teams once he has this many rushes
/// this season (developer's loop DL12; proposed, not confirmed).
const UNLOCK_RUSHES: u32 = 30;
/// The blocking rooms read the runs of 20 yards or more once the team has
/// this many, else the runs of 10 or more (DL12; proposed, not confirmed).
const UNLOCK_RUNS: usize = 4;

/// One of our long runs: the carrier, the yards and who sprang it.
type LongRun = (u32, f64, Option<u32>);

/// "7 sacks", "1 sack", "6.5 sacks".
fn count_of(n: f64, one: &str) -> String {
    let v = if n.fract() == 0.0 { format!("{n:.0}") } else { format!("{n:.1}") };
    if n == 1.0 { format!("1 {one}") } else { format!("{v} {one}s") }
}

/// The unlock (developer's loop DL12): one line a room from this season's
/// kept games, only what happened on the field. A blocking room: the long
/// runs its men sprang (`PlayRecord::sprung`), of the lead back's when he
/// had at least half of them. A rushing room: its man doubled most often
/// (`PlayRecord::doubles`, `chips`) and the teammate with the most
/// pressures without a double on him on those dropbacks. The counts are the Data section's
/// (`PlayRecord::rushers`, the sack shared half to each man).
fn unlocks(w: &World) -> HashMap<Position, String> {
    let Some((level, t)) = w.seat_team() else { return HashMap::new() };
    let now = w.season_now();
    let games: Vec<(&GameStats, usize)> = w
        .seat_games()
        .iter()
        .filter(|g| g.level == level && w.season_of(g.date) == now)
        .filter_map(|g| Some((&g.stats, g.teams.iter().position(|&x| x == t)?)))
        .collect();
    let man = |id: u32| {
        views::person_index(w, id).map(|i| (w.people[i].player.position, surname(&w.people[i].name).to_string()))
    };
    unlock_lines(&games, &man)
}

/// The rooms' lines from a season's games (each with the side that is
/// yours) and each man's position and name.
fn unlock_lines(
    games: &[(&GameStats, usize)],
    man: &dyn Fn(u32) -> Option<(Position, String)>,
) -> HashMap<Position, String> {
    let mut out = HashMap::new();
    let pos_of = |id: u32| man(id).map(|m| m.0);
    let name_of = |id: u32| man(id).map(|m| m.1);
    let mut runs: Vec<LongRun> = Vec::new();
    // Each of our rushers' rushes, double teams and chips.
    let mut rush: HashMap<u32, [u32; 3]> = HashMap::new();
    // Each of their dropbacks: our rushers, doubled or not, sack share,
    // pressure.
    let mut drops: Vec<Vec<(u32, bool, f64, bool)>> = Vec::new();
    for &(stats, us) in games {
        for r in stats.plays.iter().filter(|r| !r.nullified) {
            if r.offense == us {
                if let Some(c) = r.carrier.filter(|_| r.kind == PlayType::Run && r.yards >= SPRUNG_RUN) {
                    runs.push((c, r.yards, r.sprung));
                }
                continue;
            }
            if !matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
                continue;
            }
            let share = if r.sackers.len() > 1 { 0.5 } else { 1.0 };
            let mut d = Vec::new();
            for id in r.rushers().into_iter().filter(|&id| r.side_of(id).unwrap_or(us) == us) {
                let doubled = r.defenders_in(r.doubles).any(|x| x == id);
                let e = rush.entry(id).or_default();
                e[0] += 1;
                e[1] += doubled as u32;
                e[2] += r.defenders_in(r.chips).any(|x| x == id) as u32;
                let sacked = r.sackers.iter().take(2).any(|&x| x == id);
                let pressured = sacked || r.pressures.contains(&id) || r.hits.contains(&id);
                d.push((id, doubled, if sacked { share } else { 0.0 }, pressured));
            }
            drops.push(d);
        }
    }

    // The blocking rooms: runs of 20 or more once there are enough, else
    // of 10 or more.
    let long = if runs.iter().filter(|r| r.1 >= 20.0).count() >= UNLOCK_RUNS { 20.0 } else { SPRUNG_RUN };
    runs.retain(|r| r.1 >= long);
    if runs.len() >= UNLOCK_RUNS {
        let mut backs: HashMap<u32, usize> = HashMap::new();
        for r in &runs {
            *backs.entry(r.0).or_default() += 1;
        }
        let lead = backs.iter().max_by_key(|&(&id, &n)| (n, std::cmp::Reverse(id))).map(|(&id, &n)| (id, n));
        let (whose, set): (String, Vec<&LongRun>) =
            match lead.and_then(|(id, n)| (2 * n >= runs.len() && n >= UNLOCK_RUNS).then_some(id).zip(name_of(id))) {
                Some((id, name)) => (format!("{name}'s"), runs.iter().filter(|r| r.0 == id).collect()),
                None => ("our".into(), runs.iter().collect()),
            };
        for room in [Position::OT, Position::IOL, Position::TE, Position::WR, Position::RB] {
            let mut men: HashMap<u32, usize> = HashMap::new();
            for b in set.iter().filter_map(|r| r.2).filter(|&b| pos_of(b) == Some(room)) {
                *men.entry(b).or_default() += 1;
            }
            let n: usize = men.values().sum();
            if n == 0 && room == Position::RB {
                continue;
            }
            let of = format!("{whose} {} runs of {long:.0} yards or more", set.len());
            let mut line = match n {
                0 => format!("Our {} sprang none of {of}.", room_men(room)),
                _ => format!("Our {} sprang {n} of {of}", room_men(room)),
            };
            let top = men.iter().max_by_key(|&(&id, &k)| (k, std::cmp::Reverse(id))).map(|(&id, &k)| (id, k));
            if let Some((id, k)) = top {
                let who = name_of(id).unwrap_or_else(|| "one man".into());
                line += &match (men.len(), k) {
                    (1, 1) => format!(": {who}'s block."),
                    (1, 2) => format!(", both by {who}."),
                    (1, _) => format!(", all by {who}."),
                    _ => format!("; {who} sprang {k}."),
                };
            }
            out.insert(room, line);
        }
    }

    // The rushing rooms: the man doubled most often and who won without a
    // double on him while he was.
    for room in [Position::EDGE, Position::DT, Position::LB] {
        let rate = |c: &[u32; 3]| c[1] as f64 / c[0] as f64;
        let best = rush
            .iter()
            .filter(|&(&id, c)| c[0] >= UNLOCK_RUSHES && c[1] > 0 && pos_of(id) == Some(room))
            .max_by(|a, b| rate(a.1).same_cmp(&rate(b.1)).then(b.0.cmp(a.0)))
            .map(|(&id, &c)| (id, c));
        let Some((a, c)) = best else { continue };
        let Some(name) = name_of(a) else { continue };
        let mut line = format!("{name} drew a double team on {:.0}% of his rushes", 100.0 * rate(&c));
        if c[2] > 0 {
            line += &format!(" and a chip on {:.0}%", 100.0 * c[2] as f64 / c[0] as f64);
        }
        line.push('.');
        let mut gain: HashMap<u32, (f64, u32)> = HashMap::new();
        for d in drops.iter().filter(|d| d.iter().any(|x| x.0 == a && x.1)) {
            for x in d.iter().filter(|x| x.0 != a && !x.1) {
                let e = gain.entry(x.0).or_default();
                e.0 += x.2;
                e.1 += x.3 as u32;
            }
        }
        let top = gain.iter().max_by(|p, q| p.1.1.cmp(&q.1.1).then(p.1.0.same_cmp(&q.1.0)).then(q.0.cmp(p.0)));
        if let Some((&b, &(sacks, prs))) = top.filter(|t| t.1.1 > 0)
            && let Some(other) = name_of(b)
        {
            let mut what = count_of(prs as f64, "pressure");
            if sacks > 0.0 {
                what += &format!(" and {}", count_of(sacks, "sack"));
            }
            line += &format!(" On those snaps {other} had {what} without a double on him.");
        }
        out.insert(room, line);
    }
    out
}

/// The mean chemistry of every pair in a set of men, 0-100: None for
/// fewer than two, or in another league.
fn mean_chemistry(w: &World, set: &[usize]) -> Value {
    let mut sum = 0.0;
    let mut c = 0;
    for x in 0..set.len() {
        for y in x + 1..set.len() {
            let Some(v) = pair_chemistry(w, set[x], set[y]) else { return Value::Null };
            sum += v as f64;
            c += 1;
        }
    }
    if c == 0 { Value::Null } else { json!((100.0 * sum / c as f64).round()) }
}

/// A tie's kind on the map and its words.
fn tie_words(kind: Kind, strength: u8, since: i16) -> (&'static str, String) {
    match kind {
        Kind::Family => ("c", "family".into()),
        Kind::Mentor => ("m", format!("teaching him since {since}")),
        Kind::Friend if strength >= 70 => ("c", format!("very close since {since}")),
        Kind::Friend if strength >= 45 => ("c", format!("close since {since}")),
        Kind::Friend => ("f", format!("friends since {since}")),
    }
}

/// His close friends on the team.
fn friends_here(w: &World, id: u32, on: &HashMap<u32, usize>) -> usize {
    ties::friends(w, id).iter().filter(|f| on.contains_key(f)).count()
}

/// The starters at each position: the game team's depth chart, else who
/// started last season.
fn starters_of(w: &World, roster: &[usize], on: &HashMap<u32, usize>) -> Vec<(Position, Vec<usize>)> {
    let starters = |pos| afm_engine::world::folk::parts::catalogue::your_places(w, pos).starters;
    if let Some(depth) = w.seat_game_depth() {
        return depth
            .into_iter()
            .map(|(pos, ids)| (pos, ids.iter().filter_map(|id| on.get(id).copied()).take(starters(pos)).collect()))
            .collect();
    }
    Position::ALL
        .iter()
        .map(|&pos| {
            let v: Vec<usize> = roster
                .iter()
                .copied()
                .filter(|&i| w.people[i].player.position == pos && w.people[i].last_role == Some(PlayingTime::Starter))
                .take(starters(pos))
                .collect();
            (pos, v)
        })
        .collect()
}

/// This season's snaps from your kept games: each man's on his side of the
/// ball, and the team's on each side (offense, defense, kicking).
struct Snaps {
    his: HashMap<u32, u32>,
    team: [u32; 3],
}

fn side(p: Position) -> usize {
    match group(p) {
        0 | 1 => 0,
        2 => 1,
        _ => 2,
    }
}

fn snap_shares(w: &World) -> Snaps {
    let mut s = Snaps { his: HashMap::new(), team: [0; 3] };
    let Some((level, t)) = w.seat_team() else { return s };
    let now = w.season_now();
    for g in w.seat_games().iter().filter(|g| g.level == level && w.season_of(g.date) == now) {
        let Some(us) = g.teams.iter().position(|&x| x == t) else { continue };
        let lines = &g.stats.players[us];
        let most = [
            lines.values().map(|l| l.snaps_off).max().unwrap_or(0),
            lines.values().map(|l| l.snaps_def).max().unwrap_or(0),
            lines.values().map(|l| l.snaps_st).max().unwrap_or(0),
        ];
        for (t, m) in s.team.iter_mut().zip(most) {
            *t += m;
        }
        for (&id, l) in lines {
            let Some(i) = views::person_index(w, id) else { continue };
            let n = [l.snaps_off, l.snaps_def, l.snaps_st][side(w.people[i].player.position)];
            *s.his.entry(id).or_default() += n;
        }
    }
    s
}

/// The snaps cell: this season's share, else his role last year.
fn snaps_cell(w: &World, i: usize, s: &Snaps) -> Value {
    let t = snaps_text(w, i, s);
    match t.strip_suffix(" last year") {
        Some(role) => json!({ "k": "Snaps", "v": upper_first(role), "sub": "last year" }),
        None if t.ends_with('%') => json!({ "k": "Snaps", "v": t, "sub": "of the team's" }),
        None => json!({ "k": "Snaps", "v": "None yet" }),
    }
}

fn snaps_text(w: &World, i: usize, s: &Snaps) -> String {
    let p = &w.people[i];
    let k = side(p.player.position);
    if s.team[k] == 0 {
        return match p.last_role {
            Some(PlayingTime::Starter) => "started last year".into(),
            Some(PlayingTime::Rotation) => "rotation last year".into(),
            Some(PlayingTime::Backup) => "backup last year".into(),
            _ => "no snaps yet".into(),
        };
    }
    let his = s.his.get(&p.player.id).copied().unwrap_or(0);
    format!("{}%", (100.0 * his as f64 / s.team[k] as f64).round().min(100.0))
}

/// One man on the map, with his card.
#[allow(clippy::too_many_arguments)]
fn node(
    w: &World,
    i: usize,
    on: &HashMap<u32, usize>,
    named: &HashSet<usize>,
    starter: &HashSet<usize>,
    say: &HashMap<usize, u8>,
    friction: &[Friction],
    snaps: &Snaps,
    seer: &Seer,
) -> Value {
    let p = &w.people[i];
    let id = p.player.id;
    let m = mood_step(p.mood);
    let reasons = talks::reasons(w, id);
    // The trend: what moved him these last two weeks, the season by what it
    // moved in them, not by all it has put on him.
    let mut recent = talks::dated(w, id);
    recent.retain(|x| x.0.days_to(w.today) <= 14);
    if let Some((day, _)) = season_mood::part(w, i) {
        recent.push((day, String::new(), season_mood::moved(w, i, 14)));
    }
    let net: f32 = recent.iter().map(|x| x.2).sum();
    let trend = if net > 0.05 {
        recent.iter().find(|x| x.2 > 0.0).map_or("rising".into(), |x| format!("rising since {}", day_text(x.0)))
    } else if net < -0.05 {
        recent.iter().find(|x| x.2 < 0.0).map_or("falling".into(), |x| format!("falling since {}", day_text(x.0)))
    } else {
        "steady".to_string()
    };
    // Why: the dated reasons first, then what anyone can see.
    let mut why: Vec<(bool, String)> = reasons.iter().take(3).map(|x| (x.2 > 0.0, upper_first(&x.1))).collect();
    let cap = named.contains(&i);
    if cap {
        why.push((true, "A captain: the room listens to him".into()));
    }
    if starter.contains(&i) {
        why.push((true, format!("Starting at {}", p.player.position.name())));
    }
    if let Some(mt) = ties::mentor_of(w, id).filter(|&m| m != id).and_then(|x| on.get(&x)) {
        why.push((true, format!("{} is teaching him", w.people[*mt].name)));
    }
    let friends = friends_here(w, id, on);
    if friends >= 2 {
        why.push((true, format!("{friends} close friends on the team")));
    }
    if rules::sitting(w, id, w.today) {
        why.push((false, "Sitting out under your team rules".into()));
    }
    if p.mood <= -0.15 {
        let c = talks::concern_seen(w, i, seer).1;
        if !c.starts_with("nothing much") {
            why.push((false, upper_first(&c)));
        }
    }
    for f in friction.iter().filter(|f| f.rival == i) {
        why.push((false, upper_first(&f.wants(&w.people[f.starter].name))));
    }
    let mut seen = HashSet::new();
    why.retain(|x| seen.insert(x.1.clone()));
    why.truncate(5);
    // His links: friction, mentors, close, friends.
    let mut links: Vec<(u8, Value)> = Vec::new();
    for t in w.folk.ties.of_id(id).filter(|t| t.together && t.a != t.b) {
        let other = if t.a == id { t.b } else { t.a };
        let Some(&j) = on.get(&other) else { continue };
        let (k, words) = tie_words(t.kind, t.strength, t.since);
        let (rank, kind) = match (t.kind, k) {
            (Kind::Mentor, _) if t.a == id => (1, "mentoring"),
            (Kind::Mentor, _) => (1, "mentor"),
            (Kind::Family, _) => (2, "family"),
            (_, "c") => (2, "close"),
            _ => (3, "friends"),
        };
        let words = if kind == "mentoring" { words.replace("teaching him", "teaching") } else { words };
        let l = (rank, json!({ "id": other, "name": w.people[j].name, "why": words, "k": kind }));
        if !links.contains(&l) {
            links.push(l);
        }
    }
    for f in friction.iter().filter(|f| f.rival == i || f.starter == i) {
        let o = if f.rival == i { f.starter } else { f.rival };
        let words = if f.rival == i {
            f.holder().to_string()
        } else {
            format!("{} {}", surname(&w.people[f.rival].name), f.wants_his())
        };
        links
            .push((0, json!({ "id": w.people[o].player.id, "name": w.people[o].name, "why": words, "k": "friction" })));
    }
    links.sort_by_key(|x| x.0);
    let s = say.get(&i).copied().unwrap_or(1);
    json!({
        "id": id,
        "name": p.name,
        "pos": p.player.position.name(),
        "g": group(p.player.position),
        "cls": views::class_text(w, p),
        "home": views::hometown(w, p),
        "say": s,
        "m": m,
        "mood": MOOD[m as usize - 1],
        "trend": trend,
        "cap": cap,
        "starter": starter.contains(&i),
        "cells": [
            snaps_cell(w, i, snaps),
            { "k": "Friends here", "v": friends.to_string() },
            { "k": "Say", "v": SAY[s as usize - 1] },
        ],
        "why": why.iter().map(|(up, t)| json!({ "s": if *up { "+" } else { "−" }, "t": t })).collect::<Vec<_>>(),
        "links": links.into_iter().take(4).map(|x| x.1).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::game::quick_game;
    use afm_engine::game::synthetic::synthetic_league;
    use afm_engine::player::Level;

    /// The rooms read the unlock off a season of engine games (developer's
    /// loop DL12): the blocking rooms count the long runs they sprang, and
    /// a rushing room names its man doubled most.
    #[test]
    fn the_rooms_read_the_unlock_off_the_play_log() {
        let teams = synthetic_league(Level::NFL, 32, 7);
        let men: HashMap<u32, (Position, String)> = teams
            .iter()
            .flat_map(|t| t.players.iter())
            .map(|p| (p.id, (p.position, format!("Man {}", p.id))))
            .collect();
        let games: Vec<GameStats> = (0..10)
            .map(|g| quick_game(&teams[0], &teams[1 + g % 31], Level::NFL, 9_100_003 + g as u64).stats)
            .collect();
        let ours: Vec<(&GameStats, usize)> = games.iter().map(|s| (s, 0)).collect();
        let lines = unlock_lines(&ours, &|id| men.get(&id).cloned());
        eprintln!("{lines:#?}");
        for room in [Position::OT, Position::IOL, Position::TE, Position::WR] {
            let line = lines.get(&room).unwrap_or_else(|| panic!("no {room:?} line"));
            assert!(line.starts_with("Our ") && line.contains(" sprang ") && line.ends_with('.'), "{room:?}: {line}");
        }
        let rush: Vec<&String> = [Position::EDGE, Position::DT].iter().filter_map(|p| lines.get(p)).collect();
        assert!(!rush.is_empty(), "no rushing room line");
        for line in rush {
            assert!(line.contains("drew a double team on ") && line.ends_with('.'), "{line}");
        }
        // Nobody's games, no lines.
        assert!(unlock_lines(&[], &|id| men.get(&id).cloned()).is_empty());
    }
}
