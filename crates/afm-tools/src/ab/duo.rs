//! Two men head to head: player A against player B, each with several
//! things set at once, in the same spot on the same games.
//!
//! The spot is every team's starter at the position. He stays the starter in
//! both arms, everything not named stays as the league's own man, and so
//! does everyone else.

use std::collections::HashSet;
use std::fmt::Write as _;

use afm_engine::attributes::Attr;
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::tendencies::Tend;

use super::run::{Ctx, Lens, Rows, diff, play, set, show, show_d};
use super::table::{self, Kind};
use super::{Arm, Knob, Part, Squad, Who, teams_for};

fn plain(s: &str) -> String {
    s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase()
}

/// A position by its name (`edge`, `cb`, `qb`).
pub fn position(s: &str) -> Option<Position> {
    Position::ALL.into_iter().find(|p| p.name().eq_ignore_ascii_case(s))
}

fn part(s: &str) -> Option<Part> {
    Some(match s {
        "height" => Part::Height,
        "weight" => Part::Weight,
        "arm" | "arms" => Part::Arm,
        "forty" => Part::Forty,
        "split" => Part::Split,
        "cone" => Part::Cone,
        "shuttle" => Part::Shuttle,
        "bench" => Part::Bench,
        _ => return None,
    })
}

/// A body number or drill: at the NFL the number itself; below it, read at
/// his own level by the position's test values (`Knob::AtLevel`).
fn body_knob(pos: Position, level: Level, p: Part, v: f64) -> Result<Knob, String> {
    if level == Level::NFL {
        return Ok(Knob::Set(p, v));
    }
    table::all()
        .iter()
        .find_map(|t| match t.kind {
            Kind::Body { part, v: vals, .. } if part == p && t.who.pos == [pos] => Some(set(p, v, &vals)),
            _ => None,
        })
        .ok_or_else(|| format!("no {p:?} range for {} below the NFL: set a rating, or play it at the NFL", pos.name()))
}

/// One change: `speed=85` (a rating), `strength+10`, `weight=250`,
/// `height=6-4`, `forty=4.55`, or `tend:scramble=16` (a habit).
fn knob(pos: Position, level: Level, s: &str) -> Result<Knob, String> {
    let bad = || format!("can't read '{s}'");
    if let Some(rest) = s.strip_prefix("tend:") {
        let (k, v) = rest.split_once('=').ok_or_else(bad)?;
        let t = Tend::ALL.into_iter().find(|t| plain(t.key()) == plain(k) || plain(t.label()) == plain(k));
        return Ok(Knob::Tend(t.ok_or_else(bad)?, v.trim().parse().map_err(|_| bad())?));
    }
    let at = s.find(['=', '+']).or_else(|| s.rfind('-')).ok_or_else(bad)?;
    let (k, op, v) = (plain(&s[..at]), &s[at..at + 1], s[at + 1..].trim());
    let number = || -> Result<f64, String> {
        match v.split_once('-') {
            Some((ft, inch)) => {
                Ok(12.0 * ft.parse::<f64>().map_err(|_| bad())? + inch.parse::<f64>().map_err(|_| bad())?)
            }
            None => v.parse().map_err(|_| bad()),
        }
    };
    if let Some(p) = part(&k) {
        return if op == "=" { body_knob(pos, level, p, number()?) } else { Err(bad()) };
    }
    let a = Attr::ALL.into_iter().find(|a| plain(a.key()) == k || plain(a.label()) == k).ok_or_else(bad)?;
    let v = number()?;
    Ok(match op {
        "=" => Knob::Rated(a, v),
        "+" => Knob::Rating(a, v),
        _ => Knob::Rating(a, -v),
    })
}

/// A player's changes, comma separated (empty: the league's own man).
pub fn knobs(pos: Position, level: Level, spec: &str) -> Result<Vec<Knob>, String> {
    spec.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| knob(pos, level, s)).collect()
}

/// The rows the position's own tests read, headline first.
fn chain(pos: Position) -> Vec<&'static str> {
    let mut tests: Vec<_> =
        table::all().into_iter().filter(|t| t.who.pos == [pos] && !matches!(t.kind, Kind::Swap { .. })).collect();
    tests.sort_by_key(|t| !t.headline);
    let mut out: Vec<&'static str> = Vec::new();
    for k in tests.iter().flat_map(|t| t.chain.iter()) {
        if !out.contains(k) {
            out.push(k);
        }
    }
    out
}

/// The league with each team's starter at the position held at the top of
/// its order, so a weaker A or B is not benched out of the comparison.
fn hold_starters(base: &[Squad], who: &Who) -> (Vec<Squad>, HashSet<u32>) {
    let mut focus = HashSet::new();
    let squads = base
        .iter()
        .map(|sq| {
            let mut team = sq.team.clone();
            if let Some(&k) = who.on(&team).first() {
                let id = team.players[k].id;
                focus.insert(id);
                let pos = who.pos[0];
                let mut ids = team.order.iter().find(|(p, _)| *p == pos).map(|o| o.1.clone()).unwrap_or_default();
                ids.retain(|&i| i != id);
                ids.insert(0, id);
                team.order.retain(|(p, _)| *p != pos);
                team.order.push((pos, ids));
            }
            Squad { team, people: sq.people.clone() }
        })
        .collect();
    (squads, focus)
}

/// Play A and B and write the table.
pub fn run(cx: &Ctx, pos: Position, a: &str, b: &str, games: usize) -> Result<String, String> {
    let who = Who { pos: vec![pos], spot: None, first: true };
    let (squads, focus) = hold_starters(cx.base, &who);
    let st = cx.st;
    let stats: Vec<usize> = chain(pos).iter().filter_map(|k| st.iter().position(|s| s.key == *k)).collect();
    if stats.is_empty() {
        return Err(format!("no stats for {}", pos.name()));
    }
    let lens = [Lens { focus: focus.clone(), stats: stats.clone() }];
    let arm = |spec: &str| -> Result<(Rows, Vec<String>), String> {
        let arm = Arm { label: spec.into(), groups: vec![(who.clone(), knobs(pos, cx.level, spec)?)], mine: false };
        let teams = teams_for(&squads, &arm, cx.level);
        // What the men came out as, averaged over the starters.
        let men: Vec<_> = teams.iter().flat_map(|t| t.players.iter()).filter(|p| focus.contains(&p.id)).collect();
        let n = men.len().max(1) as f64;
        let avg = |f: &dyn Fn(&afm_engine::game::GamePlayer) -> f64| men.iter().map(|p| f(p)).sum::<f64>() / n;
        let mut shown = vec![
            Part::Height.show(avg(&|p| p.height)),
            Part::Weight.show(avg(&|p| p.weight)),
            format!("{} forty", Part::Forty.show(avg(&|p| p.forty()))),
        ];
        for k in knobs(pos, cx.level, spec)? {
            if let Knob::Rating(r, _) | Knob::Rated(r, _) = k {
                shown.push(format!("{} {:.0}", r.label(), avg(&|p| p.a(r))));
            }
        }
        let rows = play(&teams, false, cx.level, cx.seed, 0, games, &lens, st, &cx.pos).pop().unwrap();
        Ok((rows, shown))
    };
    let (ra, men_a) = arm(a)?;
    let (rb, men_b) = arm(b)?;
    let mut md = format!(
        "# {} {:?}: A against B ({games} games each, seed {})\n\n\
         Each team's starter ({} men). Averages of what they came out as:\n\n\
         - A (`{a}`): {}\n- B (`{b}`): {}\n\n\
         | What happens | A | B | B minus A [95%] |\n|---|---|---|---|\n",
        pos.name(),
        cx.level,
        cx.seed,
        focus.len(),
        men_a.join(", "),
        men_b.join(", "),
    );
    for (k, &s) in stats.iter().enumerate() {
        let s = &st[s];
        let d = diff(&rb, &ra, k, s.value);
        let _ =
            writeln!(md, "| {} | {} | {} | {} |", s.label, show(d.b, s.unit), show(d.a, s.unit), show_d(&d, s.unit));
    }
    Ok(md)
}
