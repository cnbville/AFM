//! The week's plan against one opponent (G16-G21, board 25: game day's
//! Game plan tab): your answer to each of their personnel groups, snap
//! limits, the "if they do this, we go to that" lines, instructions for
//! this opponent, the quarterback's checks, special teams, the keys to the
//! game and last game's keys checked, and the game rules from your
//! identity with this game's changes.

use afm_engine::attributes::Attr;
use afm_engine::game::Film;
use afm_engine::game::calling::{ANSWERS, Answer};
use afm_engine::game::flow::fg_make;
use afm_engine::game::guide;
use afm_engine::game::playbook::{LOOK_GROUPS, Personnel, SET_COUNT};
use afm_engine::game::roster::{CHECKS, IFS};
use afm_engine::game::week::Part;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::plan_back::{if_side, order_side};
use afm_engine::world::plans::{self, ORDERS};
use afm_engine::world::rest;
use serde_json::{Value, json};

use super::rules::rules_json;
use super::{SIDES, head, lvl, may, may_json, pct, seat, side, team_link};
use crate::Reply;
use crate::lane_training::practice_status;
use crate::views::{date_text, person_index};

/// The snap-limit rows shown before "more on load management" (proposed,
/// not confirmed).
const LIMIT_ROWS: usize = 8;
/// The groups you answer, in `answer_slot`'s order.
const GROUPS: [Personnel; ANSWERS] = [Personnel::P11, Personnel::P12, Personnel::P10, Personnel::P21, Personnel::Flex];
const PKG: [&str; 4] = ["staff", "base", "nickel", "dime"];

/// Their offense's snaps by personnel group from the film: (snaps, runs).
fn by_group(f: &Film, p: Personnel) -> (f64, f64) {
    let k = LOOK_GROUPS.iter().position(|&x| x == p).unwrap_or(0);
    let (mut n, mut r) = (0.0, 0.0);
    for (look, v) in f.look.iter().enumerate() {
        if look / (3 * SET_COUNT) == k {
            n += (v[0] + v[1]) as f64;
            r += v[0] as f64;
        }
    }
    (n, r)
}

fn checks_on(bits: u8) -> [bool; 4] {
    [bits & 1 == 0, bits & 2 == 0, bits & 4 != 0, bits & 8 != 0]
}

fn bits_of(on: [bool; 4]) -> u8 {
    (!on[0] as u8) | (!on[1] as u8) << 1 | (on[2] as u8) << 2 | (on[3] as u8) << 3
}

/// The groups an instruction is for.
fn order_positions(k: usize) -> &'static [Position] {
    match ORDERS[k].1 {
        "QB" => &[Position::QB],
        "ball carriers" => &[Position::RB, Position::WR, Position::TE],
        "pass rushers" => &[Position::EDGE, Position::DT],
        "coverage" => &[Position::CB, Position::S, Position::LB],
        "kick returners" | "punt returners" => &[Position::RB, Position::WR, Position::CB, Position::S],
        _ => &[Position::LB, Position::S, Position::CB, Position::EDGE, Position::DT],
    }
}

fn order_name(k: usize) -> &'static str {
    [
        "Slide early",
        "Protect the ball",
        "Take your shots",
        "Ball high and tight",
        "Keep contain",
        "Stay home",
        "Wrap up, no big hits",
        "Kneel if deeper than 4 yards",
        "Fair catch inside the 10",
        "No snap guessing",
    ][k]
}

pub(super) fn view(w: &World) -> Reply {
    let s = seat(w)?;
    let Some(next) = plans::next_game(w) else {
        return Ok(json!({ "has": false, "level": lvl(s.level), "why": crate::lane_gameday::no_game(w) }));
    };
    let film = plans::opp_film(w, s.level, next.opp);
    let wk = &w.plans.week;
    let this = wk.game == Some(next.date);
    let st = &s.team.staff;
    let man_own = guide::expected_man(st.shell, &st.guide);
    let rush_own = st.guide.pressure.pull().map_or(guide::habit_pressure(st.defense.aggressiveness), |(t, k)| {
        guide::expected(guide::habit_pressure(st.defense.aggressiveness), t, k)
    });
    let total: f64 = GROUPS.iter().map(|&p| by_group(&film, p).0).sum::<f64>().max(1.0);
    let all: f64 = film.look.iter().map(|v| (v[0] + v[1]) as f64).sum::<f64>().max(1.0);
    let option = crate::lane_gameday::option_week::next(w);
    let answers: Vec<Value> = GROUPS
        .iter()
        .enumerate()
        // The flexbone only against a team that runs the option.
        .filter(|&(_, &p)| p != Personnel::Flex || !option.is_null())
        .map(|(k, &p)| {
            let (n, r) = by_group(&film, p);
            let a: Answer = if this { wk.answers[k] } else { Answer::default() };
            let staff_pkg = match p {
                Personnel::P10 => "dime",
                Personnel::P11 => "nickel",
                _ => "base",
            };
            let does = if n < 0.5 {
                "haven't shown it on film yet".to_string()
            } else if n < 8.0 {
                "seldom show it on their film".to_string()
            } else {
                format!("run {:.0}% · throw {:.0}%", 100.0 * r / n, 100.0 * (n - r) / n)
            };
            json!({
                "k": k, "name": p.name(), "share": pct(n / all), "snaps": n.round(), "does": does,
                "pkg": PKG[(a.pkg as usize).min(3)], "man": a.man.map(|x| pct(x as f64)), "rush": a.rush.map(|x| pct(x as f64)),
                "staff": { "pkg": staff_pkg, "man": pct(man_own), "rush": pct(rush_own) },
                "of_four": pct(n / total),
            })
        })
        .collect();
    // Snap limits: the two-deep, the ones your trainers flag first. A man
    // still hurt on game day doesn't dress, so he isn't here; one back
    // before it is, and so is a load spike, the biggest first. Your own
    // limits always show.
    let mut flagged: Vec<(f64, Value)> = Vec::new();
    // The two-deep as the engine dresses it (your order, then your staff's).
    let order = plans::depth_order(&s.team, s.level);
    for (pos, ids) in &order {
        for &id in ids.iter().take(if pos.is_specialist() { 1 } else { 2 }) {
            let Some(i) = person_index(w, id) else { continue };
            if flagged.iter().any(|x| x.1["id"] == id) {
                continue;
            }
            let (practice, note) = practice_status(w, id, i);
            let limit = if this { wk.limits.iter().find(|l| l.0 == id).map(|l| l.1) } else { None };
            let out_for_game = w.training.hurt_on(id, next.date).is_some();
            if limit.is_none() && (practice == "full" || out_for_game || note == "a rest day each week") {
                continue;
            }
            let key = if limit.is_some() {
                9.0
            } else if practice == "out" {
                5.0
            } else {
                w.people[i].player.train.spike()
            };
            flagged.push((key, json!({ "id": id, "name": w.people[i].name, "pos": pos.name(), "practice": practice, "note": note, "limit": limit, "may": may_limit(w, *pos) })));
        }
    }
    flagged.sort_by(|a, b| b.0.same_cmp(&a.0));
    let more_limits = flagged.len().saturating_sub(LIMIT_ROWS);
    let limit_rows: Vec<Value> = flagged.into_iter().take(LIMIT_ROWS).map(|x| x.1).collect();
    let two_deep: Vec<Value> = order
        .iter()
        .flat_map(|(pos, ids)| ids.iter().take(2).map(move |&id| (*pos, id)))
        .filter_map(|(pos, id)| {
            person_index(w, id)
                .map(|i| json!({ "id": id, "name": w.people[i].name, "pos": pos.name(), "may": may_limit(w, pos) }))
        })
        .collect();
    // The "if they do this" lines.
    let staff_ifs = plans::staff_ifs(&film);
    let armed: Vec<u8> = wk.ifs.clone().filter(|_| this).unwrap_or_else(|| staff_ifs.clone());
    let ifs: Vec<Value> = IFS
        .iter()
        .enumerate()
        .map(|(k, (when, then))| {
            let k = k as u8;
            json!({ "k": k, "side": SIDES[if_side(k) as usize], "when": when, "then": then, "on": armed.contains(&k), "staff": staff_ifs.contains(&k) })
        })
        .collect();
    // The quarterback's checks.
    let staff_bits = plans::staff_checks(&film);
    let bits = wk.checks.filter(|_| this).unwrap_or(staff_bits);
    let on = checks_on(bits);
    let staff_on = checks_on(staff_bits);
    let checks: Vec<Value> = CHECKS
        .iter()
        .enumerate()
        .map(|(k, t)| json!({ "k": k, "text": t, "on": on[k], "staff": staff_on[k] }))
        .collect();
    // Instructions for this opponent.
    let roster_at = |ps: &[Position]| -> Vec<Value> {
        order
            .iter()
            .filter(|(p, _)| ps.contains(p))
            .flat_map(|(_, ids)| ids.iter().take(3).copied())
            .filter_map(|id| {
                person_index(w, id)
                    .map(|i| json!({ "id": id, "name": w.people[i].name, "pos": w.people[i].player.position.name() }))
            })
            .collect()
    };
    let orders: Vec<Value> = ORDERS
        .iter()
        .enumerate()
        .map(|(k, (order, group))| {
            let given: Vec<Value> = if this {
                wk.orders
                    .iter()
                    .filter(|o| o.1 as usize == k)
                    .filter_map(|o| person_index(w, o.0).map(|i| json!({ "id": o.0, "name": w.people[i].name })))
                    .collect()
            } else {
                Vec::new()
            };
            let side = SIDES.get(order_side(*order) as usize).copied().unwrap_or("kicks");
            json!({ "k": k, "side": side, "name": order_name(k), "for": group, "given": given, "players": roster_at(order_positions(k)) })
        })
        .collect();
    // Special teams.
    let t = if this { wk.teams } else { Default::default() };
    // The range your staff gives him from practice: his leg and accuracy
    // as your staff reads them, not the truth (minor bug B50).
    let read_kicker = |p: &afm_engine::game::GamePlayer| {
        let mut q = p.clone();
        if let Some(i) = person_index(w, p.id) {
            for (a, r) in crate::reads::attributes(w, i) {
                if matches!(a, Attr::KickPower | Attr::ShortKickAccuracy | Attr::LongKickAccuracy)
                    && let crate::reads::Read::Range(lo, hi) = r
                {
                    q.attrs.set(a, (lo as f64 + hi as f64) / 2.0);
                }
            }
        }
        q
    };
    let kickers: Vec<afm_engine::game::GamePlayer> =
        s.team.players.iter().filter(|p| p.position == Position::K).map(read_kicker).collect();
    let kicker = kickers.iter().max_by(|a, b| fg_make(a, 40.0).same_cmp(&fg_make(b, 40.0)));
    let range = kicker.map(|k| (20..=65).rev().find(|&d| fg_make(k, d as f64) >= 0.5).unwrap_or(20));
    // Their return teams on the tapes your staff keeps (G18): the punts and
    // kickoffs they fielded, and how often they showed the look a fake or
    // a surprise onside kick waits for.
    let (mut punts, mut punt_looks, mut kicks, mut kick_looks) = (0u32, 0u32, 0u32, 0u32);
    for tp in &w.gameday.tapes {
        let Some(side) = tp.side_of(next.opp) else { continue };
        for sn in tp.snaps.iter().filter(|x| x.off != side && !x.null) {
            match sn.kind {
                2 => (punts, punt_looks) = (punts + 1, punt_looks + sn.ret_look as u32),
                4 => (kicks, kick_looks) = (kicks + 1, kick_looks + sn.ret_look as u32),
                _ => {}
            }
        }
    }
    let on_tape = |looks: u32, n: u32, what: &str, look: &str| {
        if n == 0 {
            format!("No {what} on the tapes your staff keeps.")
        } else {
            format!("{look} on {looks} of {n} {} on tape.", if n == 1 { what.trim_end_matches('s') } else { what })
        }
    };
    let teams = json!({
        "kick": t.kick, "punt": t.punt, "ret": t.ret, "pret": t.pret, "fake": t.fake, "onside": t.onside,
        "fg_range": range.map(|d| format!("{d} yards: their {}", (d - 17).max(1))),
        "film": {
            "fake": on_tape(punt_looks, punts, "punts", "Their return team left nobody home"),
            "onside": on_tape(kick_looks, kicks, "kickoffs", "Their front line left early"),
        },
    });
    // The keys.
    let keys: Vec<Value> =
        if this { wk.keys.iter().map(|k| json!({ "kind": k.kind, "text": k.text })).collect() } else { Vec::new() };
    let last = w.plans.keys.last().map(|k| {
        json!({ "date": date_text(k.date), "opp": k.opp, "keys": k.keys.iter().map(|(t, met, what)| json!({ "text": t, "met": met, "what": what })).collect::<Vec<_>>(), "met": k.keys.iter().filter(|x| x.1).count(), "of": k.keys.len() })
    });
    let plan_day = plans::plan_day(s.level, next.date);
    let change = changes_json(w, &s, &next, this);
    let d = w.plans.draft.as_ref().filter(|d| d.game == next.date && d.opp == next.opp);
    // The parts still to check: your own side's for a coordinator.
    let mine = w.plan_sides();
    let waiting = d.map_or(0, |d| {
        let sides = d.status.iter().zip(mine).filter(|x| x.1 || mine == [false; 2]);
        sides.flat_map(|x| x.0).filter(|&&x| x == 0).count()
    });
    Ok(json!({
        "has": true, "level": lvl(s.level), "head": w.seat_head(), "may": may_json(w), "plan": side::view(w),
        "game": date_text(next.date), "opp": team_link(w, s.level, next.opp), "opp_name": plans::team_name(w, s.level, next.opp), "home": next.home,
        "locked": this && wk.locked,
        "film_snaps": (film.off_snaps + film.def_snaps).round(),
        "change": change,
        "answers": answers,
        "rest": rest_json(w, this),
        "limits": limit_rows, "more_limits": more_limits, "two_deep": two_deep,
        "ifs": ifs, "checks": checks, "orders": orders, "teams": teams,
        "keys": keys, "keys_day": date_text(plan_day), "last_keys": last,
        "rules": rules_json(&w.gameday.rules),
        "week_rules": rules_json(&w.gameday.rules_for(next.date)),
        "rules_changed": matches!(w.gameday.week_rules, Some((dd, _)) if dd == next.date),
        "sheet": { "drafted": d.is_some(), "waiting": waiting },
        "option": option,
        "first": first_json(w, &s),
    }))
}

/// "Throw to first" (D06): the men your passing game runs through, up to
/// two, and everyone it could.
fn first_json(w: &World, s: &super::Seat) -> Value {
    let depth = crate::looks::depth_of(&s.team, plans::level_of(s.level));
    let men: Vec<Value> = [(Position::WR, 5), (Position::TE, 2), (Position::RB, 2)]
        .into_iter()
        .flat_map(|(pos, n)| depth.list(pos).iter().take(n).map(move |&k| (pos, k)))
        .map(|(pos, k)| {
            let id = s.team.players[k].id;
            json!({ "id": id, "name": crate::looks::name_in(w, id), "pos": format!("{pos:?}") })
        })
        .collect();
    let keep = &s.team.prep.keep;
    let word: Vec<String> =
        keep.feature.iter().chain(&keep.shots).map(|&id| crate::looks::last(&crate::looks::name_in(w, id))).collect();
    json!({
        "men": men,
        "now": w.plans.first,
        "word": word,
        "may": w.plan_sides()[0],
    })
}

/// Whether a man's snaps are yours to limit: your side of the plan, and a
/// kicker's the head coach's.
fn may_limit(w: &World, pos: Position) -> bool {
    w.plan_sides().contains(&true) && w.controls(pos)
}

/// Snaps this season before a usual share is told (runs for the gun and
/// throws for man need fewer; proposed, not confirmed).
const USUAL: usize = 60;
const USUAL_FEW: usize = 40;

/// The five things as the rows name them, and what each is a share of.
const SHOWN: [(&str, &str); 5] = [
    ("Two tight ends or more", "snaps"),
    ("Runs from the gun", "runs"),
    ("Motion", "snaps"),
    ("Man coverage", "throws"),
    ("Blitzes", "snaps"),
];

/// What your coordinators show more and less of this week, a row for each
/// of the five things the plan leans on: the staff's change and why, your
/// own say on it, your usual share this season and about where the plan
/// puts it.
fn changes_json(w: &World, s: &super::Seat, next: &plans::Next, this: bool) -> Value {
    let m = plans::week_made(w, &s.team, next);
    let wk = &w.plans.week;
    let (oc, dc) = plans::callers(w);
    // Your coordinators by last name; your staff where you call that side.
    let who = |offense: bool| {
        let c = if offense { oc } else { dc };
        c.and_then(|c| w.coaches.get(c))
            .filter(|c| !c.is_yours())
            .map_or_else(|| "your staff".to_string(), |c| afm_engine::world::names::surname_of(&c.name).to_string())
    };
    let games = plans::own_games(w);
    let snaps = |offense: bool| {
        games.iter().flat_map(move |(g, me)| {
            g.stats.plays.iter().filter(move |r| (r.offense == *me) == offense && plans::scout_counts(r))
        })
    };
    let mut groups: Vec<(Personnel, f64)> = Vec::new();
    for p in snaps(true).filter_map(|r| Personnel::of_name(&r.personnel)) {
        match groups.iter_mut().find(|x| x.0 == p) {
            Some(x) => x.1 += 1.0,
            None => groups.push((p, 1.0)),
        }
    }
    let keep = &s.team.prep.keep;
    let identity = if w.seat_head() {
        "Your identity holds part of it back."
    } else {
        "The head coach's identity holds part of it back."
    };
    let answered = |man: bool| this && wk.answers.iter().any(|a| if man { a.man.is_some() } else { a.rush.is_some() });
    let rows: Vec<Value> = Part::ALL
        .iter()
        .enumerate()
        .map(|(k, &part)| {
            let on: Vec<bool> = snaps(part.offense()).filter_map(|r| part.showed(r)).collect();
            let least = if matches!(part, Part::Gun | Part::Man) { USUAL_FEW } else { USUAL };
            let usual = (on.len() >= least).then(|| on.iter().filter(|x| **x).count() as f64 / on.len() as f64);
            let (made, staff) = (m.made.level(part), m.staff.level(part));
            let promised = m.promised[k];
            let mut notes: Vec<&str> = Vec::new();
            if promised >= 1.0 {
                notes.push("Your word to a player sets this.");
            } else if promised > 0.0 {
                notes.push("Your word to a player holds most of it back.");
            } else if made != staff {
                notes.push(identity);
            }
            if part == Part::Man && keep.man > 0.0 {
                notes.push("Your word to a player on man coverage still holds.");
            }
            if part == Part::Man && answered(true) || part == Part::Rush && answered(false) {
                notes.push("Your answers to their groups below come first.");
            }
            json!({
                "k": k,
                "side": SIDES[usize::from(!part.offense())],
                "name": SHOWN[k].0,
                "of": SHOWN[k].1,
                "staff": staff,
                "why": if promised >= 1.0 { String::new() } else { m.why.words(part, &m.made, &who(part.offense())) },
                "who": who(part.offense()),
                "yours": wk.shows.iter().find(|x| this && x.part == part).map(|x| x.to),
                "steps": (-2..=2).map(|n| json!({ "to": n, "says": part.says(n) })).collect::<Vec<_>>(),
                "usual": usual.map(pct),
                "about": usual.map(|u| pct(part.expected(u, &groups, m.plan.part(part)))),
                "set": promised >= 1.0,
                "notes": notes,
            })
        })
        .collect();
    // The parts of each side's sheet you approved or changed keep their
    // plays when you change the plan.
    let kept = |side: usize| {
        w.plans
            .draft
            .as_ref()
            .filter(|d| d.game == next.date && d.opp == next.opp)
            .map_or(0, |d| d.status[side].iter().zip(d.edits[side]).filter(|&(&s, e)| s == 1 || e > 0).count())
    };
    json!({ "rows": rows, "yours": this && !wk.shows.is_empty(), "kept": [kept(0), kept(1)] })
}

/// Your say on one of the week's changes (`k`, `to` steps or null for your
/// coordinator's), or all of yours back to the staff's (`all` "staff").
fn set_show(w: &mut World, x: &Value) -> Result<(), String> {
    if x.get("all").is_some() {
        let mine = w.plan_sides();
        for part in Part::ALL.into_iter().filter(|p| mine[usize::from(!p.offense())]) {
            plans::set_show(w, part, None)?;
        }
        return Ok(());
    }
    let part = shown_part(x)?;
    let to = x.get("to").and_then(Value::as_i64).map(|n| n.clamp(-2, 2) as i8);
    plans::set_show(w, part, to)
}

fn shown_part(x: &Value) -> Result<Part, String> {
    let k = x.get("k").and_then(Value::as_u64).ok_or("Missing change.")? as usize;
    Part::ALL.get(k).copied().ok_or_else(|| "No such change.".into())
}

fn pick_share(v: Option<&Value>) -> Option<Option<f32>> {
    match v {
        None => None,
        Some(Value::Null) => Some(None),
        Some(x) => x.as_f64().map(|p| Some((p / 100.0).clamp(0.0, 1.0) as f32)),
    }
}

/// Who sits in a last game that changes nothing (`world::rest`): what is
/// settled, your coordinator's word and list, and each man held back with
/// the most snaps he plays. Null while the game still matters.
fn rest_json(w: &World, this: bool) -> Value {
    let Some(a) = rest::advice(w).filter(|_| w.seat_head()) else { return Value::Null };
    let held: &[(u32, u16)] = if this { &w.plans.week.rest } else { &[] };
    let row = |id: u32, n: Option<u16>, staff: Option<u16>| {
        let i = person_index(w, id)?;
        let p = &w.people[i];
        Some(json!({ "id": id, "name": p.name, "pos": p.player.position.name(), "n": n, "staff": staff }))
    };
    let of = |list: &[(u32, u16)], id: u32| list.iter().find(|m| m.0 == id).map(|m| m.1);
    let men: Vec<Value> = a
        .men
        .iter()
        .filter_map(|m| row(m.0, of(held, m.0), Some(m.1)))
        .chain(held.iter().filter(|m| of(&a.men, m.0).is_none()).filter_map(|m| row(m.0, Some(m.1), None)))
        .collect();
    json!({
        "race": afm_engine::text::upper_first(&a.race.words()),
        "by": a.by.map(|c| w.coaches[c].name.clone()),
        "lean": a.rest, "men": men, "held": held.len(),
    })
}

/// Who you hold back from a game that changes nothing: your staff's whole
/// list (`all` "staff"), nobody ("none"), or one man's snaps (`n`: 0 sits,
/// null plays as usual).
fn set_rest(w: &mut World, x: &Value) -> Result<(), String> {
    if !w.seat_head() {
        return Err("Who sits is your head coach's call.".into());
    }
    let advice = rest::advice(w).ok_or("This game still matters: use a snap limit.")?;
    let men = &mut plans::week_mut(w).rest;
    match x.get("all").and_then(Value::as_str) {
        Some("staff") => *men = advice.men,
        Some(_) => men.clear(),
        None => {
            let id = x.get("id").and_then(Value::as_u64).ok_or("Missing player.")? as u32;
            men.retain(|m| m.0 != id);
            if let Some(n) = x.get("n").and_then(Value::as_u64) {
                men.push((id, n.min(120) as u16));
            }
        }
    }
    rest::changed(w);
    Ok(())
}

/// Whose change it is: the kicking teams, who rests and the lock are the head
/// coach's, everything else belongs to the side of the ball it is on
/// (`lane_gameplan::may`).
fn yours(w: &World, a: &Value) -> Result<(), String> {
    if ["rest", "teams", "lock"].iter().any(|k| a.get(*k).is_some()) {
        head(w)?;
    }
    if a.get("answer").is_some() {
        may(w, 1)?;
    }
    if a.get("check").is_some() {
        may(w, 0)?;
    }
    if a.get("first").is_some() {
        may(w, 0)?;
    }
    let line = |x: &Value| x.get("k").and_then(Value::as_u64).unwrap_or(0) as usize;
    if let Some(x) = a.get("if") {
        may(w, if_side(line(x) as u8) as usize)?;
    }
    if let Some(x) = a.get("order") {
        match ORDERS.get(line(x)).map(|o| order_side(o.0) as usize) {
            Some(side) if side < SIDES.len() => may(w, side)?,
            _ => head(w)?,
        }
    }
    if let Some(x) = a.get("show").filter(|x| x.get("all").is_none()) {
        may(w, usize::from(!shown_part(x)?.offense()))?;
    }
    if let Some(x) = a.get("limit") {
        let id = x.get("id").and_then(Value::as_u64).ok_or("Missing player.")? as u32;
        let i = person_index(w, id).ok_or("No such player.")?;
        if !may_limit(w, w.people[i].player.position) {
            return Err("His snaps aren't yours to limit.".into());
        }
    }
    Ok(())
}

/// One change to the week's plan.
pub(super) fn set(w: &mut World, a: &Value) -> Result<(), String> {
    yours(w, a)?;
    let next = plans::next_game(w).ok_or("No game left on your schedule.")?;
    let level = w.seat_team().map(|x| x.0).ok_or("You have no team.")?;
    let film = plans::opp_film(w, level, next.opp);
    let staff_ifs = plans::staff_ifs(&film);
    let staff_bits = plans::staff_checks(&film);
    if let Some(x) = a.get("rest") {
        set_rest(w, x)?;
    }
    if let Some(x) = a.get("show") {
        return set_show(w, x);
    }
    if let Some(v) = a.get("first").and_then(Value::as_array) {
        let mut men: Vec<u32> = v.iter().filter_map(Value::as_u64).filter(|&x| x > 0).map(|x| x as u32).collect();
        men.dedup();
        men.truncate(2);
        w.plans.first = men;
        w.refresh_seat_team();
        return Ok(());
    }
    let wk = plans::week_mut(w);
    if let Some(x) = a.get("answer") {
        let k = x.get("k").and_then(Value::as_u64).ok_or("Missing group.")? as usize;
        let ans = wk.answers.get_mut(k).ok_or("No such group.")?;
        if let Some(p) = x.get("pkg").and_then(Value::as_str) {
            ans.pkg = PKG.iter().position(|&q| q == p).unwrap_or(0) as u8;
        }
        if let Some(m) = pick_share(x.get("man")) {
            ans.man = m;
        }
        if let Some(r) = pick_share(x.get("rush")) {
            ans.rush = r.map(|v| v.min(0.7));
        }
    }
    if let Some(x) = a.get("limit") {
        let id = x.get("id").and_then(Value::as_u64).ok_or("Missing player.")? as u32;
        let n = x.get("n").and_then(Value::as_u64).unwrap_or(0) as u16;
        wk.limits.retain(|l| l.0 != id);
        if n > 0 {
            wk.limits.push((id, n.clamp(5, 120)));
        }
    }
    if let Some(x) = a.get("if") {
        let k = x.get("k").and_then(Value::as_u64).ok_or("Missing line.")? as u8;
        if k as usize >= IFS.len() {
            return Err("No such line.".into());
        }
        let on = x.get("on").and_then(Value::as_bool).unwrap_or(true);
        let mut v = wk.ifs.clone().unwrap_or_else(|| staff_ifs.clone());
        v.retain(|&q| q != k);
        if on {
            v.push(k);
            v.sort_unstable();
        }
        wk.ifs = Some(v);
    }
    if let Some(x) = a.get("check") {
        let k = x.get("k").and_then(Value::as_u64).ok_or("Missing check.")? as usize;
        if k >= CHECKS.len() {
            return Err("No such check.".into());
        }
        let mut on = checks_on(wk.checks.unwrap_or(staff_bits));
        on[k] = x.get("on").and_then(Value::as_bool).unwrap_or(!on[k]);
        wk.checks = Some(bits_of(on));
    }
    if let Some(x) = a.get("order") {
        let id = x.get("id").and_then(Value::as_u64).ok_or("Missing player.")? as u32;
        let k = x.get("k").and_then(Value::as_u64).ok_or("Missing instruction.")? as u8;
        if k as usize >= ORDERS.len() {
            return Err("No such instruction.".into());
        }
        let on = x.get("on").and_then(Value::as_bool).unwrap_or(true);
        wk.orders.retain(|o| !(o.0 == id && o.1 == k));
        if on {
            wk.orders.push((id, k));
        }
    }
    if let Some(x) = a.get("teams") {
        let g = |key: &str, cur: u8, max: u8| x.get(key).and_then(Value::as_u64).map_or(cur, |v| (v as u8).min(max));
        let t = &mut wk.teams;
        t.kick = g("kick", t.kick, 3);
        t.punt = g("punt", t.punt, 2);
        t.ret = g("ret", t.ret, 2);
        t.pret = g("pret", t.pret, 2);
        t.fake = g("fake", t.fake, 2);
        t.onside = g("onside", t.onside, 2);
    }
    if let Some(l) = a.get("lock").and_then(Value::as_bool) {
        wk.locked = l;
        if l {
            wk.checks = Some(wk.checks.unwrap_or(staff_bits));
            wk.ifs = Some(wk.ifs.clone().unwrap_or(staff_ifs));
        }
    }
    w.refresh_seat_team();
    Ok(())
}
