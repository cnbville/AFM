//! Game day talks (dialogue D4-D6, lane 14): the pregame room, the halftime
//! talk beside your coordinators' adjustments, a word on the sideline after
//! a costly mistake, and what each did on the game page. The talks are the
//! engine's (`game::talk`), the same for every team; these screens show
//! your staff's read of them in words and bars, never the numbers.

use afm_engine::calendar::{Date, Level as CalLevel};
use afm_engine::game::GameTeam;
use afm_engine::game::live::{Ask, BallOffer, Input, Pending, WordOffer};
use afm_engine::game::stats::{self, PlayRecord};
use afm_engine::game::talk::{self, Ctx, Landing, Mind, Moment, Move, Pick, Record, Subject, Tilt, Tone, Unit, Why};
use afm_engine::game::wants_ball::Answer;
use afm_engine::player::Trait;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::folk::{Team, gametalk};
use serde_json::{Value, json};

use super::film::Names;
use crate::Reply;
use crate::views;

/// The team as your seat names it, for the world's helpers.
fn seat_team(w: &World) -> Option<Team> {
    let (level, t) = w.seat_team()?;
    Some(match level {
        CalLevel::Nfl => Team::Nfl(t),
        CalLevel::HighSchool => Team::High(t),
        CalLevel::Other => Team::Other(t),
        _ => Team::College(t),
    })
}

/// The captain a captain's talk goes to: the one you named, or, when the
/// pick names anyone else (the player the staff's pick was about, a captain
/// not dressed), the first captain, the one who speaks at kickoff
/// (`talk::room`).
fn captain_for(team: &GameTeam, cx: &Ctx, who: u32) -> u32 {
    let caps = talk::captains(team, cx.day);
    let id = |i: &usize| team.players[*i].id;
    caps.iter().map(id).find(|&c| c == who).or_else(|| caps.first().map(id)).unwrap_or(0)
}

fn pick_of(a: &Value, base: Pick) -> Pick {
    let s = |k: &str| a.get(k).and_then(Value::as_str);
    Pick {
        mv: s("move").and_then(Move::from_key).unwrap_or(base.mv),
        tone: s("tone").and_then(Tone::from_key).unwrap_or(base.tone),
        subject: s("subject").and_then(Subject::from_key).unwrap_or(base.subject),
        who: a.get("who").and_then(Value::as_u64).map_or(base.who, |x| x as u32),
    }
}

/// Each man's own part of a typed speech (live talks v3, lane N5d), from a
/// command's `tilts`: `[{id, move, tone, share}]`. A move a word to one man
/// can't be is dropped, and a share is held to `speech::MAX_SHARE`.
pub(crate) fn tilts_of(a: &Value) -> Vec<Tilt> {
    use afm_engine::world::folk::persona::gameday::speech::MAX_SHARE;
    a.get("tilts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let id = t.get("id").and_then(Value::as_u64)? as u32;
            let mv = t.get("move").and_then(Value::as_str).and_then(Move::from_key)?;
            if !matches!(mv, Move::Praise | Move::Straight | Move::Criticize | Move::Challenge | Move::Warn) {
                return None;
            }
            let tone = t.get("tone").and_then(Value::as_str).and_then(Tone::from_key).unwrap_or_default();
            let share = t.get("share").and_then(Value::as_f64)?.clamp(0.0, f64::from(MAX_SHARE)) as f32;
            Some(Tilt { id, pick: Pick { mv, tone, subject: Subject::One, who: id }, share })
        })
        .take(26)
        .collect()
}

/// Tilts as a command's args carry them.
pub(crate) fn tilts_json(ts: &[Tilt]) -> Value {
    json!(
        ts.iter()
            .map(|t| json!({ "id": t.id, "move": t.pick.mv.key(), "tone": t.pick.tone.key(), "share": t.share }))
            .collect::<Vec<_>>()
    )
}

fn pick_json(p: &Pick) -> Value {
    json!({ "move": p.mv.key(), "move_name": p.mv.name(), "tone": p.tone.key(), "tone_name": p.tone.name(),
            "subject": p.subject.key(), "subject_name": subject_name(p.subject), "who": p.who })
}

fn subject_name(s: Subject) -> &'static str {
    match s {
        Subject::Stakes => "The stakes",
        Subject::Us => "Us",
        Subject::Them => "Them",
        Subject::Seniors => "The seniors",
        Subject::Plan => "The plan",
        Subject::One => "One player",
    }
}

fn seed_of(d: Date, p: &Pick, half: bool) -> u64 {
    (d.0 as u64) << 24
        ^ (p.mv as u64) << 16
        ^ (p.tone as u64) << 12
        ^ (p.subject as u64) << 8
        ^ p.who as u64
        ^ if half { 0x4A1F_0000_0000 } else { 0 }
}

fn first(name: &str) -> String {
    name.split_whitespace().next().unwrap_or(name).to_string()
}

/// Your staff's read of one value: off by a little, by your own read of a
/// room (motivation), the same each time you look at the same talk.
fn read(v: f32, motivation: f64, seed: u64, k: u64) -> f32 {
    let sd = 0.06 * (1.7 - 0.07 * motivation).max(0.25);
    (v as f64 + sd * talk::normal(seed, k)).clamp(0.02, 0.98) as f32
}

fn mind_json(m: &Mind) -> Value {
    json!({ "fire": m.fire, "poise": m.poise, "focus": m.focus })
}

/// What the staff calls a player: name, spot, year, and the few words
/// they'd use about how he takes a talk (only the strong ones).
fn tag_line(p: &afm_engine::game::GamePlayer, level: afm_engine::player::Level) -> String {
    let t = &p.personality.traits;
    let mut v: Vec<&str> = Vec::new();
    if t.get(Trait::Temper) >= 14.0 {
        v.push("short fuse");
    } else if t.get(Trait::Temper) <= 7.0 {
        v.push("even temper");
    }
    if t.get(Trait::Ego) >= 14.0 {
        v.push("big ego");
    }
    if t.get(Trait::Leadership) >= 14.0 {
        v.push("leads");
    }
    let c = p.composure(level);
    if c <= 7.5 {
        v.push("nervy");
    } else if c >= 14.0 {
        v.push("unflappable");
    }
    if p.experience < 1.0 {
        v.push("first season playing");
    } else if p.experience >= 6.0 {
        v.push("seen it all");
    }
    if v.is_empty() { "Nothing stands out".into() } else { afm_engine::text::upper_first(&v.join(", ")) }
}

/// One sentence on what it does to him on the field.
fn effect_line(l: &Landing) -> String {
    let mut v: Vec<&str> = Vec::new();
    if l.ear < 0.25 {
        v.push("It barely reaches him.");
    }
    // Fire by the kind of work (coach fire): his drive and effort, his
    // reads and touch past his own pitch, how often he goes for the big play.
    if l.power > 0.4 {
        v.push("More drive and pursuit in him.");
    } else if l.power < -0.4 {
        v.push("Less of him early on.");
    }
    if l.fine < -0.4 {
        v.push("Too hot for his reads and touch.");
    } else if l.fine > 0.4 {
        v.push("Calmer, his reads come back.");
    }
    if l.habits > 0.6 {
        v.push("He'll go for the big play more.");
    } else if l.habits < -0.6 {
        v.push("He'll play it safer.");
    }
    if l.focus < -0.4 {
        v.push("Likelier to jump the count or lose his man.");
    } else if l.focus > 0.4 {
        v.push("Locked in on his assignment.");
    }
    if l.poise < -0.5 {
        v.push("A mistake will bite harder.");
    } else if l.poise > 0.5 {
        v.push("A bad play won't rattle him.");
    }
    if l.heat > 0.06 {
        v.push("More likely to hit late.");
    }
    if v.is_empty() {
        v.push("No change, and that is fine for him.");
    }
    v.join(" ")
}

/// A unit's read in words, from the players who will play.
fn unit_words(team: &GameTeam, ls: &[Landing], w: &[f64], unit: Unit) -> (String, bool) {
    let mut count: Vec<(Why, f64)> = Vec::new();
    for (k, l) in ls.iter().enumerate() {
        if Unit::of(team.players[k].position) != unit || w[k] < 1.0 {
            continue;
        }
        match count.iter_mut().find(|c| c.0 == l.why) {
            Some(c) => c.1 += 1.0,
            None => count.push((l.why, 1.0)),
        }
    }
    count.sort_by(|a, b| b.1.same_cmp(&a.1));
    let Some(&(top, _)) = count.first() else { return ("No one dressed.".into(), false) };
    let worry = count.iter().filter(|c| c.0.worry() && c.0 != top).map(|c| c.1).sum::<f64>();
    let mut s = top.words().to_string();
    if !top.worry()
        && worry >= 2.0
        && let Some(c) = count.iter().find(|c| c.0.worry())
    {
        s = format!("{} {} of them: {}", s.trim_end_matches('.'), worry as u32, afm_engine::text::lower(c.0.words()));
        return (s, true);
    }
    (s, top.worry())
}

/// The risk your staff names: who could go over the top or tighten up.
fn risk(team: &GameTeam, ls: &[Landing], w: &[f64], names: &Names) -> (String, &'static str) {
    let mut amped: Vec<&str> = Vec::new();
    let mut tight: Vec<&str> = Vec::new();
    let mut heat = 0.0;
    for (k, l) in ls.iter().enumerate() {
        if w[k] < 1.0 {
            continue;
        }
        let name = names.get(&team.players[k].id).map_or("", |x| x.0.as_str());
        match l.why {
            Why::OverAmped => amped.push(name),
            Why::Tight | Why::Shrank => tight.push(name),
            _ => {}
        }
        heat += l.heat.max(0.0) as f64;
    }
    let n = amped.len() + tight.len();
    let level = if n >= 4 || heat > 0.6 {
        "high"
    } else if n >= 2 || heat > 0.3 {
        "some"
    } else {
        "low"
    };
    let mut parts: Vec<String> = Vec::new();
    if !amped.is_empty() {
        parts.push(format!(
            "{} over the top: flags on the first series{}",
            list(&amped),
            if heat > 0.3 { " and a late hit or two" } else { "" }
        ));
    }
    if !tight.is_empty() {
        parts.push(format!("{} wound tight: a mistake will bite", list(&tight)));
    }
    if parts.is_empty() {
        parts.push("Little: nobody goes over the top and nobody tightens up".into());
    }
    (parts.join(". ") + ".", level)
}

fn list(v: &[&str]) -> String {
    let n: Vec<String> = v.iter().take(3).map(|s| afm_engine::world::names::surname_of(s).to_string()).collect();
    let more = v.len().saturating_sub(3);
    let s = match n.len() {
        0 => String::new(),
        1 => n[0].clone(),
        2 => format!("{} and {}", n[0], n[1]),
        _ => format!("{}, {} and {}", n[0], n[1], n[2]),
    };
    if more > 0 { format!("{s} and {more} more") } else { s }
}

/// The room for one pick: units, key players, the risk, the other tones,
/// your coordinators' reads.
#[allow(clippy::too_many_arguments)]
fn room_json(
    w: &World,
    team: &GameTeam,
    cx: &Ctx,
    pick: &Pick,
    names: &Names,
    date: Date,
    half: bool,
    lcx: &gametalk::LineCx,
) -> Value {
    // Your typed speech said before kickoff lands man by man (lane N5d).
    let tilts: &[Tilt] = if !half && w.gameday.pregame == Some((date, *pick)) { &w.gameday.tilts } else { &[] };
    let ls = talk::room_tilted(team, pick, cx, tilts);
    let wt = talk::weights(team);
    let mot = team.staff.motivation;
    let seed = seed_of(date, pick, half);
    let units: Vec<Value> = Unit::ALL
        .iter()
        .filter_map(|&u| {
            let (b, a) = talk::by_unit(team, &ls, u)?;
            let (words, worry) = unit_words(team, &ls, &wt, u);
            let k = u.index() as u64 * 8;
            let a = Mind {
                fire: read(a.fire, mot, seed, k),
                poise: read(a.poise, mot, seed, k + 1),
                focus: read(a.focus, mot, seed, k + 2),
            };
            let b = Mind {
                fire: read(b.fire, mot, seed ^ 0xB, k),
                poise: read(b.poise, mot, seed ^ 0xB, k + 1),
                focus: read(b.focus, mot, seed ^ 0xB, k + 2),
            };
            Some(json!({ "unit": u.name(), "words": words, "worry": worry, "before": mind_json(&b), "after": mind_json(&a) }))
        })
        .collect();
    // The men it moves most, with why.
    let mut moved: Vec<usize> = (0..ls.len()).filter(|&i| wt[i] >= 1.0).collect();
    let size = |i: usize| (ls[i].lift + 0.3 * ls[i].poise).abs() + if ls[i].why.worry() { 0.2 } else { 0.0 };
    moved.sort_by(|&a, &b| size(b).same_cmp(&size(a)));
    let captains = talk::captains(team, cx.day);
    let key: Vec<Value> = moved
        .iter()
        .take(5)
        .map(|&i| {
            let p = &team.players[i];
            let (name, pos) = names.get(&p.id).cloned().unwrap_or((format!("No. {}", p.id), p.position.name().into()));
            let class = views::person_index(w, p.id).map(|k| views::class_text(w, &w.people[k])).unwrap_or_default();
            json!({
                "id": p.id, "name": name, "pos": pos, "class": class,
                "captain": captains.contains(&i),
                "tag": tag_line(p, cx.level),
                "why": ls[i].why.words(), "worry": ls[i].why.worry(),
                "detail": effect_line(&ls[i]),
                "before": mind_json(&ls[i].before),
                "after": mind_json(&Mind {
                    fire: read(ls[i].after.fire, mot, seed ^ p.id as u64, 1),
                    poise: read(ls[i].after.poise, mot, seed ^ p.id as u64, 2),
                    focus: read(ls[i].after.focus, mot, seed ^ p.id as u64, 3),
                }),
            })
        })
        .collect();
    let (risk_text, risk_level) = risk(team, &ls, &wt, names);
    // The other tones for the same move and subject, roughly.
    let here = talk::worth(&ls, &wt) + 0.05 * talk::normal(seed, 99);
    let others: Vec<Value> = if matches!(pick.mv, Move::Nothing | Move::Captain | Move::Listen) {
        Vec::new()
    } else {
        Tone::ALL
            .iter()
            .filter(|&&t| t != pick.tone)
            .map(|&t| {
                let p2 = Pick { tone: t, ..*pick };
                let l2 = talk::room(team, &p2, cx);
                let v = talk::worth(&l2, &wt) + 0.05 * talk::normal(seed, 100 + t.index() as u64);
                let worries = l2.iter().zip(&wt).filter(|(l, k)| **k >= 1.0 && l.why.worry()).count();
                let mine = ls.iter().zip(&wt).filter(|(l, k)| **k >= 1.0 && l.why.worry()).count();
                let d = v - here;
                let text = if d > 0.08 {
                    "More of an edge than this."
                } else if d > 0.02 {
                    "A little more of an edge."
                } else if d > -0.02 {
                    "About the same."
                } else if d > -0.08 {
                    "A little less of an edge."
                } else {
                    "Much less of an edge."
                };
                let calm = if worries + 1 < mine {
                    " Fewer go over the top or tighten up."
                } else if worries > mine + 1 {
                    " More go over the top or tighten up."
                } else {
                    ""
                };
                json!({ "tone": t.name(), "key": t.key(), "text": format!("{text}{calm}") })
            })
            .collect()
    };
    // Your coordinators' reads, in their own voices.
    let me = seat_team(w);
    let coords = me.map(|t| gametalk::coordinators(w, t)).unwrap_or([None; 2]);
    let worst = moved.iter().find(|&&i| ls[i].why.worry()).map(|&i| {
        let n = names.get(&team.players[i].id).map_or(String::new(), |x| x.0.clone());
        (first(&n), ls[i].why)
    });
    let side_has = |off: bool| {
        moved.iter().take(8).any(|&i| {
            ls[i].why.worry()
                && matches!(Unit::of(team.players[i].position), Unit::Qb | Unit::Line | Unit::Skill) == off
        })
    };
    let worn = cx.day.worn[pick.tone.index()] >= 0.6 && pick.mv != Move::Captain;
    let staff: Vec<Value> = coords
        .iter()
        .enumerate()
        .filter_map(|(k, c)| {
            let c = (*c)?;
            let off = k == 0;
            let kind = if pick.mv == Move::Captain {
                "captain"
            } else if worn {
                "hollow"
            } else if side_has(off) {
                match worst {
                    Some((_, Why::OverAmped)) => "amped",
                    Some(_) => "tight",
                    None => "good",
                }
            } else if here.abs() < 0.04 {
                "flat"
            } else {
                "good"
            };
            let player = worst.as_ref().map(|x| x.0.as_str());
            let text = gametalk::staff_line(w, c, kind, player, seed).or_else(|| {
                gametalk::staff_line(w, c, if kind == "tight" || kind == "amped" { "good" } else { kind }, None, seed)
            })?;
            Some(json!({
                "coach": c, "name": w.coaches[c].name.clone(),
                "role": if off { "OC" } else { "DC" }, "text": text,
            }))
        })
        .collect();
    json!({
        "pick": pick_json(pick),
        "line": gametalk::talk_line(w, pick, lcx),
        "units": units,
        "key": key,
        "risk": { "text": risk_text, "level": risk_level },
        "others": others,
        "staff": staff,
        "worn": worn,
    })
}

/// Who the room listens to: each captain's voice and yours, how far each
/// carries, and what the captain you'd hand it to would say.
/// `says`: the captain whose words the screen shows (you handed him the
/// room and he has spoken). Only his lines are drawn, since what a screen
/// draws counts as said and heard (minor bug 314).
fn captains_json(
    w: &World,
    team: &GameTeam,
    cx: &Ctx,
    names: &Names,
    lcx: &gametalk::LineCx,
    says: Option<u32>,
) -> Value {
    let wt = talk::weights(team);
    let n: f64 = wt.iter().sum::<f64>().max(1.0);
    let caps = talk::captains(team, cx.day);
    let mut v: Vec<Value> = caps
        .iter()
        .map(|&i| {
            let c = &team.players[i];
            let reach =
                team.players.iter().zip(&wt).map(|(p, k)| k * talk::reach(c, p)).sum::<f64>() / n;
            let (name, pos) = names.get(&c.id).cloned().unwrap_or((format!("No. {}", c.id), c.position.name().into()));
            let lead = c.personality.traits.get(Trait::Leadership);
            let words = if reach > 0.7 {
                "The whole room"
            } else if reach > 0.5 {
                match Unit::of(c.position) {
                    Unit::Qb | Unit::Line | Unit::Skill => "The offense",
                    Unit::Specialists => "The kickers",
                    _ => "The defense",
                }
            } else {
                "His own unit"
            };
            let says = views::person_index(w, c.id)
                .filter(|_| says == Some(c.id))
                .map(|k| gametalk::captain_lines(w, k, lcx))
                .unwrap_or_default();
            json!({
                "id": c.id, "name": name, "pos": pos, "reach": reach, "reach_words": words,
                "leadership": if lead >= 15.0 { "Very high" } else if lead >= 12.0 { "High" } else if lead >= 9.0 { "Fair" } else { "Low" },
                "years": c.experience.round(),
                "says": says,
            })
        })
        .collect();
    // Your own voice: how much of a talk reaches the room today.
    let pick = Pick::new(Move::Straight, Tone::Firm, Subject::Us);
    let ls = talk::room(team, &pick, cx);
    let ear = ls.iter().zip(&wt).map(|(l, k)| k * l.ear as f64).sum::<f64>() / n;
    v.push(json!({
        "you": true, "name": "You", "reach": ear.min(1.0),
        "reach_words": if ear > 0.75 { "The whole room" } else if ear > 0.55 { "Most of them" } else { "Mixed" },
    }));
    json!({ "voices": v, "handed": cx.day.handed })
}

/// The day's stakes in words: the headline and why.
fn stakes_json(team: &GameTeam, stakes: f64, playoff: bool, why: &[String]) -> Value {
    let head = if stakes >= 0.85 {
        "Everything is on this one."
    } else if stakes >= 0.6 {
        "A big one."
    } else if stakes >= 0.4 {
        "It matters more than most."
    } else {
        "A regular week."
    };
    let mut lines: Vec<String> = why.to_vec();
    if team.day.rival {
        lines.push("A rivalry game.".into());
    }
    if playoff {
        lines.push("Lose and the season is over.".into());
    }
    if team.day.seniors {
        lines.push("The seniors' last home game.".into());
    }
    json!({ "head": head, "level": stakes, "why": lines })
}

/// The week as your staff tells it: last week, practice, how your talks
/// have worn.
fn week_json(team: &GameTeam) -> Value {
    let pr = talk::practice(team);
    let practice = if pr > 0.5 {
        "Sharp. A good week of practice."
    } else if pr > 0.1 {
        "Prepared."
    } else if pr > -0.3 {
        "Loose in spots."
    } else {
        "Underprepared. Too many missed reps."
    };
    let worn: Vec<Value> = Tone::ALL
        .iter()
        .filter(|t| team.day.worn[t.index()] > 0.0)
        .map(|t| json!({ "tone": t.name(), "worn": team.day.worn[t.index()] }))
        .collect();
    json!({
        "last": match team.day.last { 1 => "A win last week.", -1 => "A loss last week.", _ => "No game last week." },
        "practice": practice,
        "worn": worn,
        "handed": team.day.handed,
    })
}

/// Who isn't dressing among the starters (the room plays without them).
fn hurt_json(w: &World, team: &GameTeam) -> Vec<Value> {
    let Some(t) = seat_team(w) else { return Vec::new() };
    let here: std::collections::HashSet<u32> = team.players.iter().map(|p| p.id).collect();
    t.roster(w)
        .into_iter()
        .filter(|&i| {
            let p = &w.people[i];
            p.last_role == Some(afm_engine::player::PlayingTime::Starter) && !here.contains(&p.player.id)
        })
        .take(5)
        .map(|i| {
            let p = &w.people[i];
            json!({ "id": p.player.id, "name": p.name.clone(), "pos": p.player.position.name(),
                    "room": team.day.hurt == Some(p.player.id) })
        })
        .collect()
}

/// The pregame clock: in the room, out for the tunnel, kickoff.
fn clock_json(kick: Option<u32>, level: CalLevel) -> Value {
    let Some(k) = kick else { return Value::Null };
    // Real pregame: back in after warm-ups about 20 minutes out (high
    // school about 22), out for the anthem and the coin toss 8-12 minutes
    // before (proposed, not confirmed).
    let (inn, out) = match level {
        CalLevel::Nfl => (20, 10),
        CalLevel::HighSchool => (22, 8),
        _ => (20, 12),
    };
    let t = |m: u32| afm_engine::calendar::clock(m as u16);
    json!({ "in": t(k.saturating_sub(inn)), "out": t(k.saturating_sub(out)), "kick": t(k), "minutes": inn - out })
}

/// The team's talks before kickoff and at halftime are its head coach's.
fn room_yours(w: &World) -> Result<(), String> {
    if w.your_role().is_some() {
        return Err(format!("{} talks to the team before kickoff.", afm_engine::world::folk::head_coach(w)));
    }
    if super::super::lane_compliance::sits::on_game(w, w.today).is_some() {
        return Err("You're suspended: your staff has the locker room and the game today.".into());
    }
    // Home on your doctor's orders, the locker room is your staff's too.
    afm_engine::world::folk::scene::can_hold(w, afm_engine::world::folk::scene::Kind::TeamTalk)
}

/// The pregame room (D4), or the halftime room (D5) while your live game
/// waits at halftime.
pub(super) fn room(w: &World, a: &Value) -> Reply {
    // No team, or not a game day: an answer (`none`, why), not a failure, so
    // the screen draws it as a closed room and keeps its error part for a
    // call that failed.
    let closed = |why: &str| Ok(json!({ "status": "closed", "none": why }));
    let (Some(me), Some((level, t))) = (seat_team(w), w.seat_team()) else { return closed("You have no team.") };
    if let Some(l) = w.live.as_ref().filter(|l| l.date == w.today) {
        let mut g = l.game.clone();
        let step = g.run();
        return match step.pending {
            Some(p) if p.ask == Ask::Halftime => halftime_room(w, l, &p, a),
            _ => Ok(
                json!({ "status": "played", "pregame": step.result.talks.pregame[l.game.ctl.team].as_ref().map(pick_json) }),
            ),
        };
    }
    if let Err(why) = room_yours(w) {
        return closed(&why);
    }
    let Some(s) = w.seat_setup_today() else { return closed("The room opens on the day of the game.") };
    let side = if s.teams[0] == t { 0 } else { 1 };
    let team = if side == 0 { &s.home } else { &s.away };
    let cx = talk::ctx(team, s.params.rules.level, s.params.playoff, &s.params.context[side], Moment::Pregame);
    let refs = [super::team_ref(level, s.teams[0]), super::team_ref(level, s.teams[1])];
    let names = super::names(w, &refs);
    let said = w.gameday.pregame.filter(|p| p.0 == w.today).map(|p| p.1);
    let staff_pick = talk::coach_pick(team, &cx, s.params.seed ^ 0x7A1C_0000 ^ ((side as u64) << 40));
    let base = said.unwrap_or(staff_pick);
    let mut pick = pick_of(a, base);
    if pick.mv == Move::Captain {
        pick.who = captain_for(team, &cx, pick.who);
    }
    if pick.subject == Subject::One && pick.who == 0 {
        pick.who = team.day.hurt.unwrap_or(0);
    }
    let opp = s.teams[1 - side];
    let nm = |id: u32| names.get(&id).map(|x| first(&x.0));
    let lcx = gametalk::LineCx {
        them: s.names[1 - side].clone(),
        halftime: None,
        last: team.day.last,
        player: nm(pick.who).filter(|_| pick.subject == Subject::One),
        captain: nm(pick.who).filter(|_| pick.mv == Move::Captain),
        rival: team.day.rival,
        // The day reaches the words (talk facts lane L9, item 26).
        stakes: cx.stakes as f32,
        playoff: s.params.playoff,
        seniors: team.day.seniors,
        hurt: team.day.hurt.and_then(nm),
        seed: seed_of(w.today, &pick, false),
    };
    let next = super::next_game(w);
    let quote = team.day.quote.and_then(|(id, u)| {
        let unit = Unit::ALL.get(u as usize).copied()?;
        let text = gametalk::quote_line(w, id, unit, &s.names[side], w.today)?;
        let k = views::person_index(w, id)?;
        let p = &w.people[k];
        Some(json!({ "id": id, "name": p.name.clone(), "pos": p.player.position.name(),
                     "class": views::class_text(w, p), "unit": unit.name(), "text": text }))
    });
    let mut v = room_json(w, team, &cx, &pick, &names, w.today, false, &lcx);
    let ones: Vec<Value> = {
        let wt = talk::weights(team);
        let mut v: Vec<Value> = Vec::new();
        if let Some(h) = team.day.hurt {
            let n = views::person_index(w, h).map(|k| w.people[k].name.clone()).unwrap_or_default();
            v.push(json!({ "id": h, "name": n, "note": "out today" }));
        }
        for (k, p) in team.players.iter().enumerate() {
            if wt[k] >= 1.0 && v.len() < 26 {
                let (n, pos) = names.get(&p.id).cloned().unwrap_or_default();
                v.push(json!({ "id": p.id, "name": n, "note": pos }));
            }
        }
        v
    };
    v["status"] = json!(if said.is_some() { "said" } else { "choose" });
    v["moment"] = json!("pregame");
    v["staff_pick"] = pick_json(&staff_pick);
    v["me"] = views::team_brief(w, refs[side]);
    v["opp"] = views::team_brief(w, refs[1 - side]);
    v["opp_index"] = json!(opp);
    v["home"] = json!(side == 0);
    v["neutral"] = json!(s.params.neutral);
    // Before a team's first game the record is last season's, so it says which.
    let rec = |t| match views::season_record(w, t) {
        (r, n) if n == "this season" => r,
        (r, n) => format!("{r} {n}"),
    };
    v["records"] = json!([rec(refs[side]), rec(refs[1 - side])]);
    v["date"] = json!(views::date_text(w.today));
    v["level"] = json!(level_name(level));
    v["stakes"] = stakes_json(team, cx.stakes, s.params.playoff, next.as_ref().map_or(&[][..], |n| &n.why[..]));
    v["name"] = json!(next.as_ref().and_then(|n| n.name.clone()));
    v["quote"] = quote.unwrap_or(Value::Null);
    v["week"] = week_json(team);
    v["hurt"] = json!(hurt_json(w, team));
    v["clock"] = clock_json(next.as_ref().and_then(|n| n.kick_min), level);
    let says = (said.is_some() && pick.mv == Move::Captain).then_some(pick.who);
    v["captains"] = captains_json(w, team, &cx, &names, &lcx, says);
    v["ones"] = json!(ones);
    v["dressed"] = json!(team.players.len());
    v["options"] = options_json(team, &cx);
    let _ = me;
    Ok(v)
}

fn level_name(l: CalLevel) -> &'static str {
    match l {
        CalLevel::Nfl => "NFL",
        CalLevel::HighSchool => "High school",
        CalLevel::Other => "Pro",
        _ => "College",
    }
}

/// The moves, tones and subjects you can pick today.
fn options_json(team: &GameTeam, cx: &Ctx) -> Value {
    let moves: Vec<Value> = Move::ALL.iter().map(|m| json!({ "key": m.key(), "name": m.name() })).collect();
    let tones: Vec<Value> =
        Tone::ALL.iter().map(|t| json!({ "key": t.key(), "name": t.name(), "worn": cx.day.worn[t.index()] })).collect();
    let subjects: Vec<Value> = Subject::ALL
        .iter()
        .filter(|s| {
            **s != Subject::Seniors
                || cx.day.seniors
                || !team.players.is_empty() && cx.level != afm_engine::player::Level::NFL
        })
        .map(|s| json!({ "key": s.key(), "name": subject_name(*s) }))
        .collect();
    json!({ "moves": moves, "tones": tones, "subjects": subjects })
}

/// The halftime room (D5): the same reads at the break, with the score.
fn halftime_room(
    w: &World,
    l: &afm_engine::world::live_seat::LiveSeat,
    p: &afm_engine::game::live::Pending,
    a: &Value,
) -> Reply {
    let mine = l.game.ctl.team;
    let team = if mine == 0 { &l.game.home } else { &l.game.away };
    let margin = p.view.score[mine] - p.view.score[1 - mine];
    let cx = talk::ctx(
        team,
        l.game.params.rules.level,
        l.game.params.playoff,
        &l.game.params.context[mine],
        Moment::Halftime { margin },
    );
    let refs = [super::team_ref(l.level, l.teams[0]), super::team_ref(l.level, l.teams[1])];
    let names = super::names(w, &refs);
    let staff_pick = talk::coach_pick(team, &cx, l.game.params.seed ^ 0x7A1C_0000 ^ ((mine as u64) << 40) ^ (1 << 44));
    let mut pick = pick_of(a, p.talked.unwrap_or(staff_pick));
    if pick.mv == Move::Captain {
        pick.who = captain_for(team, &cx, pick.who);
    }
    let nm = |id: u32| names.get(&id).map(|x| first(&x.0));
    let lcx = gametalk::LineCx {
        them: l.names[1 - mine].clone(),
        halftime: Some(margin),
        last: team.day.last,
        player: nm(pick.who).filter(|_| pick.subject == Subject::One),
        captain: nm(pick.who).filter(|_| pick.mv == Move::Captain),
        rival: team.day.rival,
        stakes: cx.stakes as f32,
        playoff: l.game.params.playoff,
        seniors: team.day.seniors,
        hurt: team.day.hurt.and_then(nm),
        seed: seed_of(l.date, &pick, true),
    };
    let mut v = room_json(w, team, &cx, &pick, &names, l.date, true, &lcx);
    v["status"] = json!(if p.talked.is_some() { "said" } else { "choose" });
    v["moment"] = json!("halftime");
    v["margin"] = json!(margin);
    v["score"] = json!([p.view.score[mine], p.view.score[1 - mine]]);
    v["staff_pick"] = pick_json(&staff_pick);
    v["me"] = views::team_brief(w, refs[mine]);
    v["opp"] = views::team_brief(w, refs[1 - mine]);
    v["home"] = json!(mine == 0);
    v["neutral"] = json!(l.game.params.neutral);
    v["level"] = json!(level_name(l.level));
    v["break"] = json!(match l.level {
        CalLevel::Nfl => 13,
        CalLevel::Other => 15,
        _ => 20,
    });
    let says = (p.talked.is_some() && pick.mv == Move::Captain).then_some(pick.who);
    v["captains"] = captains_json(w, team, &cx, &names, &lcx, says);
    v["options"] = options_json(team, &cx);
    v["week"] = week_json(team);
    Ok(v)
}

/// What a typed line may reach in a room (live talks lane 5): the subjects
/// offered today, the people it may name (the men the room's own picker
/// lists, then the captains) and the room in one line. Only what the room
/// shows you; never a rating (`live_talk::say::rooms`).
pub(crate) struct Typed {
    pub half: bool,
    pub setting: String,
    pub coach: String,
    /// (key, name) of each subject the room offers today.
    pub subjects: Vec<(String, String)>,
    /// Who a line may name: id, "Name, POS, class" and whether he is a captain.
    pub people: Vec<(u32, String, bool)>,
}

/// The most men a typed line may name beyond the captains: the room's own
/// picker shows 26 (proposed, not confirmed).
const NAMEABLE: usize = 26;

/// The room as a typed line sees it, for `moment` ("pregame" or "halftime").
/// The same checks as the room's own commands: the pregame room is open
/// until the team is on the field, and the halftime talk happens once.
pub(crate) fn typed_room(w: &World, moment: &str) -> Result<Typed, String> {
    let half = match moment {
        "pregame" => false,
        "halftime" => true,
        _ => return Err("That room is not open.".into()),
    };
    room_yours(w)?;
    let (level, t) = w.seat_team().ok_or("You have no team.")?;
    let me = seat_team(w).ok_or("You have no team.")?;
    let coach = format!("{}, head coach at {}", afm_engine::world::folk::scene::your_name(w), me.name(w));
    let lv = afm_engine::text::lower(level_name(level));
    if half {
        let l = w.live.as_ref().filter(|l| l.date == w.today).ok_or("The halftime talk opens at the break.")?;
        let mut g = l.game.clone();
        let step = g.run();
        let p = step.pending.filter(|p| p.ask == Ask::Halftime).ok_or("The halftime talk opens at the break.")?;
        if p.talked.is_some() {
            return Err("The talk is for halftime, once.".into());
        }
        let mine = l.game.ctl.team;
        let team = if mine == 0 { &l.game.home } else { &l.game.away };
        let margin = p.view.score[mine] - p.view.score[1 - mine];
        let cx = talk::ctx(
            team,
            l.game.params.rules.level,
            l.game.params.playoff,
            &l.game.params.context[mine],
            Moment::Halftime { margin },
        );
        let refs = [super::team_ref(l.level, l.teams[0]), super::team_ref(l.level, l.teams[1])];
        let names = super::names(w, &refs);
        let score = format!("{} to {}", p.view.score[mine], p.view.score[1 - mine]);
        let state = match margin {
            0 => format!("level at {score}"),
            m if m > 0 => format!("up {score}"),
            _ => format!("down {score}"),
        };
        let setting = format!(
            "Halftime talk in the locker room, {}, {lv}, against {}, {state}",
            views::date_text(l.date),
            l.names[1 - mine]
        );
        return Ok(typed_of(w, team, &cx, &names, true, setting, coach));
    }
    if w.live.as_ref().is_some_and(|l| l.date == w.today) {
        return Err("The team is already on the field.".into());
    }
    let s = w.seat_setup_today().ok_or("The room opens on the day of the game.")?;
    let side = if s.teams[0] == t { 0 } else { 1 };
    let team = if side == 0 { &s.home } else { &s.away };
    let cx = talk::ctx(team, s.params.rules.level, s.params.playoff, &s.params.context[side], Moment::Pregame);
    let refs = [super::team_ref(level, s.teams[0]), super::team_ref(level, s.teams[1])];
    let names = super::names(w, &refs);
    let setting = format!(
        "Pregame talk in the locker room, {}, {lv}, {} {}",
        views::date_text(w.today),
        match (s.params.neutral, side) {
            (true, _) => "at a neutral site against",
            (_, 0) => "at home against",
            _ => "away at",
        },
        s.names[1 - side]
    );
    Ok(typed_of(w, team, &cx, &names, false, setting, coach))
}

fn typed_of(w: &World, team: &GameTeam, cx: &Ctx, names: &Names, half: bool, setting: String, coach: String) -> Typed {
    let subjects = options_json(team, cx)["subjects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some((s["key"].as_str()?.to_string(), s["name"].as_str()?.to_string())))
        .collect();
    let caps: Vec<u32> = talk::captains(team, cx.day).iter().map(|&i| team.players[i].id).collect();
    let line = |id: u32| {
        let (name, pos) = names.get(&id).cloned().unwrap_or((format!("No. {id}"), String::new()));
        let class = views::person_index(w, id).map(|k| views::class_text(w, &w.people[k])).unwrap_or_default();
        [name, pos, class].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ")
    };
    let mut people: Vec<(u32, String, bool)> = caps.iter().map(|&id| (id, line(id), true)).collect();
    // The room's own picker: the man who is out, then the men who play.
    let wt = talk::weights(team);
    let mut ids: Vec<u32> = team.day.hurt.into_iter().collect();
    ids.extend(team.players.iter().zip(&wt).filter(|(_, k)| **k >= 1.0).map(|(p, _)| p.id));
    for id in ids.into_iter().take(NAMEABLE) {
        if !people.iter().any(|p| p.0 == id) {
            people.push((id, line(id), false));
        }
    }
    Typed { half, setting, coach, subjects, people }
}

/// Your pregame talk said (D4): kept for kickoff.
pub(super) fn say(w: &mut World, a: &Value) -> Reply {
    if w.live.as_ref().is_some_and(|l| l.date == w.today) {
        return Err("The team is already on the field.".into());
    }
    room_yours(w)?;
    let s = w.seat_setup_today().ok_or("You have no game today.")?;
    let (_, t) = w.seat_team().ok_or("You have no team.")?;
    let side = if s.teams[0] == t { 0 } else { 1 };
    let team = if side == 0 { &s.home } else { &s.away };
    let nothing = a.get("nothing").and_then(Value::as_bool).unwrap_or(false);
    let mut pick = if nothing { Pick { mv: Move::Nothing, ..Pick::default() } } else { pick_of(a, Pick::default()) };
    if pick.mv == Move::Captain {
        let cx = talk::ctx(team, s.params.rules.level, s.params.playoff, &s.params.context[side], Moment::Pregame);
        pick.who = captain_for(team, &cx, pick.who);
    }
    let ids: Vec<u32> = team.players.iter().map(|p| p.id).collect();
    if a.get("undo").and_then(Value::as_bool).unwrap_or(false) {
        w.gameday.pregame = None;
        w.gameday.tilts.clear();
    } else {
        w.gameday.pregame = Some((w.today, pick));
        w.gameday.tilts = tilts_of(a).into_iter().filter(|t| ids.contains(&t.id)).collect();
    }
    room(w, &json!({}))
}

/// Your halftime talk (D5): an answer to the halftime stop.
pub(super) fn halftime_input(a: &Value) -> Input {
    let nothing = a.get("nothing").and_then(Value::as_bool).unwrap_or(false);
    let pick = if nothing { Pick { mv: Move::Nothing, ..Pick::default() } } else { pick_of(a, Pick::default()) };
    let tilts = if nothing { Vec::new() } else { tilts_of(a) };
    if tilts.is_empty() { Input::Talk(pick) } else { Input::Speech { pick, tilts } }
}

/// A typed word on the sideline (lane N5d): the word and how much of it
/// reached him.
pub(super) fn said_input(a: &Value) -> Result<Input, String> {
    let id = a.get("id").and_then(Value::as_u64).ok_or("Missing player.")? as u32;
    let pick = pick_of(a, Pick { mv: Move::Straight, tone: Tone::Calm, subject: Subject::One, who: id });
    let share = a.get("share").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0) as f32;
    Ok(Input::Said { id, pick: Pick { subject: Subject::One, who: id, ..pick }, share })
}

/// How a word would land on one of your players waiting for one in your
/// live game, with `share` of it reaching him.
pub(crate) fn word_landing(w: &World, id: u32, pick: &Pick, share: f32) -> Option<Landing> {
    let l = w.live.as_ref()?;
    let mine = l.game.ctl.team;
    let team = if mine == 0 { &l.game.home } else { &l.game.away };
    let mut g = l.game.clone();
    let o = g.run().pending?.words.into_iter().find(|o| o.id == id)?;
    let p = team.players.iter().find(|p| p.id == id)?;
    let cx = talk::ctx(
        team,
        l.game.params.rules.level,
        l.game.params.playoff,
        &l.game.params.context[mine],
        Moment::Sideline { mistake: o.mistake },
    );
    Some(talk::land_share(p, &Pick { subject: Subject::One, who: id, ..*pick }, &cx, share))
}

/// A word on the sideline (D6): the answer that gives it.
pub(super) fn word_input(a: &Value) -> Result<Input, String> {
    let id = a.get("id").and_then(Value::as_u64).ok_or("Missing player.")? as u32;
    let pick = pick_of(a, Pick { mv: Move::Straight, tone: Tone::Calm, subject: Subject::One, who: id });
    Ok(Input::Word { id, pick: Pick { subject: Subject::One, who: id, ..pick } })
}

/// Your answer to a man who needs the ball (`wants_ball`).
pub(super) fn ball_input(a: &Value, p: &Pending) -> Result<Input, String> {
    let id = a.get("id").and_then(Value::as_u64).ok_or("Missing player.")? as u32;
    if p.ball.as_ref().is_none_or(|b| b.id != id) {
        return Err("He isn't on your sideline waiting for an answer.".into());
    }
    let how = match a.get("how").and_then(Value::as_str) {
        Some("feed") => Answer::Feed,
        Some("word") => Answer::Word,
        Some("keep") => Answer::Keep,
        _ => return Err("Call one for him, have a word, or keep your plan.".into()),
    };
    Ok(Input::Ball { id, how })
}

/// The man who needs the ball, for the live screen: how long he has waited,
/// your three choices with what each gives and costs, and the one your staff
/// would take.
pub(super) fn ball_json(w: &World, o: &BallOffer, names: &Names) -> Value {
    let (name, pos) = names.get(&o.id).cloned().unwrap_or((format!("No. {}", o.id), String::new()));
    let team = w.live.as_ref().map(|l| if l.game.ctl.team == 0 { &l.game.home } else { &l.game.away });
    let back = team.is_some_and(|t| t.players.iter().any(|p| p.id == o.id && p.position == Position::RB));
    let what = if back { "plays" } else { "passes" };
    let wait = match o.balls {
        0 => format!("{} {what} on the field and no ball yet", o.chances),
        n => format!("{} {what} since his last ball, {n} today", o.chances),
    };
    let feed = if back {
        "He goes in for your next three snaps. The most he can get back, until he has waited again. The man you planned for those snaps sits."
    } else {
        "His name goes on your next two calls on first or second down that send him out. A ball gives him the most back, until he has waited again. A better look elsewhere can go by."
    };
    let choices: Vec<Value> = [
        (Answer::Feed, "feed", "Call one early for him", feed),
        (
            Answer::Word,
            "word",
            "Have a word",
            "He gives some of it back, and it wears off sooner. The plan stays as it is.",
        ),
        (Answer::Keep, "keep", "Keep the plan", "Nothing changes. He works like this until a ball finds him."),
    ]
    .into_iter()
    .filter(|c| o.feed || c.0 != Answer::Feed)
    .map(|(a, key, label, text)| json!({ "how": key, "label": label, "text": text, "staff": o.staff == a }))
    .collect();
    let others: Vec<Value> = o
        .others
        .iter()
        .map(|id| json!({ "id": id, "name": names.get(id).map_or(format!("No. {id}"), |x| x.0.clone()) }))
        .collect();
    json!({ "id": o.id, "name": name, "pos": pos, "wait": wait, "choices": choices, "others": others })
}

/// The players waiting for a word, for the live screen: the mistake, the
/// word your staff would give and how each word you could give would land.
pub(super) fn words_json(w: &World, offers: &[WordOffer], plays: &[PlayRecord], names: &Names) -> Vec<Value> {
    let Some(l) = w.live.as_ref() else { return Vec::new() };
    let mine = l.game.ctl.team;
    let team = if mine == 0 { &l.game.home } else { &l.game.away };
    // The card shows one player at a time, the first, and what a screen
    // draws counts as said and heard (minor bug 314), so only his words
    // are drawn. The others get theirs when their card comes up.
    let mut drawn = false;
    offers
        .iter()
        .filter_map(|o| {
            let p = team.players.iter().find(|p| p.id == o.id)?;
            let shows = !std::mem::replace(&mut drawn, true);
            let cx = talk::ctx(
                team,
                l.game.params.rules.level,
                l.game.params.playoff,
                &l.game.params.context[mine],
                Moment::Sideline { mistake: o.mistake },
            );
            let (name, pos) = names.get(&o.id).cloned().unwrap_or((format!("No. {}", o.id), p.position.name().into()));
            let f = first(&name);
            let seed = (l.date.0 as u64) << 20 ^ o.play as u64 ^ (o.id as u64) << 32;
            let opts: Vec<Value> = talk::word_options(o.id)
                .iter()
                .enumerate()
                .map(|(k, pk)| {
                    let land = talk::land(p, pk, &cx, None);
                    let good = land.lift + 0.3 * land.poise;
                    let noisy = good as f64
                        + 0.25 * (1.7 - 0.07 * team.staff.motivation).max(0.25) * talk::normal(seed, k as u64);
                    let read = if noisy > 0.5 {
                        "Should settle him."
                    } else if noisy > 0.1 {
                        "Should help a little."
                    } else if noisy > -0.2 {
                        "Hard to say."
                    } else {
                        "Could rattle him more."
                    };
                    json!({
                        "pick": pick_json(pk),
                        "label": format!("{} · {}", pk.mv.name(), pk.tone.name()),
                        "line": if shows { gametalk::word_line(w, pk, o.mistake, &f, seed ^ k as u64) } else { String::new() },
                        "read": read,
                        "staff": *pk == Pick { subject: Subject::One, who: o.id, ..o.staff },
                    })
                })
                .collect();
            // What the word is for (lane J24): the mistake's play, or a
            // pattern's three small ones, each with its time and down.
            let at = |n: u32| {
                plays.iter().rev().find(|r| r.n == n).map_or(String::new(), |r| {
                    let dd = if stats::downless(r) {
                        String::new()
                    } else {
                        format!(", {}", super::down_text(r.down, r.togo, r.yardline_100))
                    };
                    format!("{} {}{dd}", super::quarter_text(r.quarter, r.quarter > 4), super::clock_text(r.clock))
                })
            };
            let counts: Vec<Value> = if o.slips.is_empty() {
                vec![json!({ "what": o.mistake.words(), "at": at(o.play) })]
            } else {
                o.slips.iter().map(|&(s, n)| json!({ "what": s.words(), "at": at(n) })).collect()
            };
            let others: Vec<Value> = o
                .others
                .iter()
                .map(|id| {
                    let (nm, _) = names.get(id).cloned().unwrap_or((format!("No. {id}"), String::new()));
                    json!({ "id": id, "name": nm })
                })
                .collect();
            Some(json!({
                "id": o.id, "name": name, "pos": pos, "tag": tag_line(p, cx.level),
                "mistake": o.mistake.words(), "play": o.play, "options": opts,
                "counts": counts, "others": others,
            }))
        })
        .collect()
}

/// A game's talks for its page: each talk, what it did to your room by
/// unit, who stood out, the first quarter, and every sideline word.
pub(crate) fn record_json(w: &World, rec: &Record, mine: Option<usize>, names: &Names) -> Value {
    let name = |id: u32| names.get(&id).map_or(format!("No. {id}"), |x| x.0.clone());
    let rooms: Vec<Value> = rec
        .rooms
        .iter()
        .filter(|r| mine.is_none_or(|m| r.side as usize == m))
        .map(|r| {
            let pick = if r.halftime { rec.halftime[r.side as usize] } else { rec.pregame[r.side as usize] };
            let units: Vec<Value> = r
                .units
                .iter()
                .filter_map(|(u, b, a)| {
                    let u = Unit::ALL.get(*u as usize)?;
                    let dp = a.poise - b.poise;
                    let df = a.focus - b.focus;
                    let words = if dp < -0.06 {
                        "Tighter."
                    } else if a.fire > 0.8 {
                        "Amped, a bit loose."
                    } else if df > 0.05 && dp >= 0.0 {
                        "Locked in."
                    } else if a.fire - b.fire > 0.06 {
                        "Fired up."
                    } else if dp > 0.05 {
                        "Settled."
                    } else {
                        "Unmoved."
                    };
                    Some(json!({ "unit": u.name(), "words": words, "worry": dp < -0.06 || a.fire > 0.8,
                                 "before": mind_json(b), "after": mind_json(a) }))
                })
                .collect();
            let stood: Vec<Value> = r
                .stood
                .iter()
                .map(|(id, why, lift)| {
                    json!({ "id": id, "name": name(*id), "pos": names.get(id).map_or(String::new(), |x| x.1.clone()),
                            "why": why.words(), "worry": why.worry(), "up": *lift > 0.0 })
                })
                .collect();
            let first_q = if r.quarter > 0.4 {
                "A real edge through the first quarter."
            } else if r.quarter > 0.15 {
                "A small edge early, gone by the second quarter."
            } else if r.quarter > -0.15 {
                "About even: the room played as it came in."
            } else {
                "It cost a little early on."
            };
            json!({
                "halftime": r.halftime, "side": r.side,
                "pick": pick.as_ref().map(pick_json),
                "units": units, "stood": stood,
                "first": first_q, "worries": r.worries,
                "poise": if r.poise < -0.4 { "Composure down: mistakes bit harder." } else if r.poise > 0.4 { "Composure up: mistakes bit less." } else { "Composure about the same." },
            })
        })
        .collect();
    let words: Vec<Value> = rec
        .words
        .iter()
        .filter(|n| mine.is_none_or(|m| n.side as usize == m))
        .map(|n| {
            json!({
                "id": n.id, "name": name(n.id), "mistake": n.mistake.words(), "play": n.play,
                "pick": pick_json(&n.pick), "yours": n.yours, "why": n.why.words(), "worry": n.why.worry(),
                "trust": if !n.yours { "" } else if n.trust > 0.005 { "Trusts you a little more." } else if n.trust < -0.005 { "Trusts you a little less." } else { "" },
            })
        })
        .collect();
    let _ = w;
    json!({ "rooms": rooms, "words": words })
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::game::OffScheme;
    use afm_engine::game::garbage::Context;
    use afm_engine::game::synthetic::synthetic_team;
    use afm_engine::player::Level;

    /// A captain's talk goes to a captain: the one you named, or the first
    /// one when the pick names anyone else (so the screen shows the words of
    /// the captain who speaks at kickoff).
    #[test]
    fn a_captains_talk_goes_to_a_captain() {
        let team = synthetic_team("Iowa", Level::FBS, 0.5, OffScheme::WestCoast, 7);
        let cx = talk::ctx(&team, Level::FBS, false, &Context::default(), Moment::Pregame);
        let caps: Vec<u32> = talk::captains(&team, cx.day).iter().map(|&i| team.players[i].id).collect();
        assert_eq!(caps.len(), 2);
        assert_eq!(captain_for(&team, &cx, caps[1]), caps[1]);
        let other = team.players.iter().map(|p| p.id).find(|id| !caps.contains(id)).unwrap();
        assert_eq!(captain_for(&team, &cx, other), caps[0]);
        assert_eq!(captain_for(&team, &cx, 0), caps[0]);
    }
}
