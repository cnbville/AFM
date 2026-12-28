//! V2, the needs map in the stadium: every starting spot now, next fall
//! and two falls out, by who stays (eligibility, graduation, contracts),
//! who likely leaves early (the draft) and who arrives (your commits), each
//! man's read carried forward by how players his age grow in this world.
//! Each spot gets a verdict against the level's starters, why it changes
//! and how to fill it. The staff's guess from its reads, never a ceiling.
//!
//! A college player in the transfer portal counts as gone (Cain
//! 2026-11-12): he is off every fall the map plans, and the map says the
//! place he would have had if he had stayed, from the same reads and the
//! same picking.
//!
//! The map itself is the engine's (`world::needs`, lane J11), so your
//! staff's portal board reads the same spots; here are the screen's words.

use afm_engine::attributes::Attributes;
use afm_engine::league::depth_slots;
use afm_engine::player::PlayingTime;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::needs::{self as map, Man, SPOTS, pick_starters, role_of, verdict};
use afm_engine::world::norms::{Marks, Rated};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use super::{first_last, growth_table, level_name, marks, my_team, ordinal};
use crate::Reply;
use crate::reads::{self, Read};
use crate::views::{self, TeamRef};

pub(super) use afm_engine::world::needs::portal_entry;

/// The needs map as your screens draw it (`world::needs::map`): your
/// staff's reads as every screen keeps them for the day, the kept growth
/// table and the kept marks. The portal memo reads the same map.
pub(crate) fn draw(w: &World, t: TeamRef) -> map::Map {
    let table = growth_table(w);
    let read = |i: usize| -> map::Read {
        let overall = match reads::overall(w, i) {
            Read::Range(lo, hi) => Some((lo, hi)),
            Read::NotSeen => None,
        };
        let mut a = Attributes::default();
        let mut all = true;
        for (attr, r) in reads::attributes(w, i) {
            match r.mid() {
                Some(m) => a.set(attr, m),
                None => all = false,
            }
        }
        map::Read { overall, attrs: all.then_some(a) }
    };
    let marks_of = |pos: Position| marks(w, t, pos, Rated::Overall);
    map::map(w, crate::counts::team(t), &map::Tools { read: &read, growth: &table, marks: &marks_of })
}

/// A man's place in a fall once the starters are picked.
struct Place {
    /// The spot he starts at.
    spot: Option<usize>,
    /// His place in line at his position: the starters first, in the map's
    /// order, then the rest by their reads.
    line: usize,
    /// How many play his position that fall.
    of: usize,
    role: PlayingTime,
}

/// Where man `j` stands in fall `n` (None: he isn't there). His role is the
/// game's own depth chart rule (`season::depth_chart`: the starters, then
/// the next man up rotates in, the rest back up), with every spot on the
/// map a starter.
fn place(
    men: &[Man],
    starters: &[[Option<usize>; 3]],
    j: usize,
    n: usize,
    val: &dyn Fn(usize, usize) -> Option<f64>,
) -> Option<Place> {
    let v = val(j, n)?;
    let pos = men[j].pos;
    let first: Vec<usize> =
        SPOTS.iter().zip(starters).filter(|(s, _)| s.1 == pos).filter_map(|(_, st)| st[n]).collect();
    let spot = (0..SPOTS.len()).find(|&k| starters[k][n] == Some(j));
    let at_pos = |m: usize| men[m].pos == pos && val(m, n).is_some();
    let of = (0..men.len()).filter(|&m| at_pos(m)).count();
    let line = match first.iter().position(|&m| m == j) {
        Some(k) => k + 1,
        None => {
            let better = |m: usize| val(m, n).is_some_and(|x| x > v || (x == v && m < j));
            first.len()
                + 1
                + (0..men.len()).filter(|&m| m != j && at_pos(m) && !first.contains(&m) && better(m)).count()
        }
    };
    let slots = depth_slots(pos);
    // A position the map has no spot for (the long snapper) starts as
    // many as the game's depth chart does.
    let spots = SPOTS.iter().filter(|s| s.1 == pos).count();
    let start = if spots == 0 { slots.starters } else { spots };
    let role = if spot.is_some() || (spots == 0 && line <= start) {
        PlayingTime::Starter
    } else if line <= start.max(slots.starters + slots.rotation.max(1)) {
        PlayingTime::Rotation
    } else {
        PlayingTime::Backup
    };
    Some(Place { spot, line, of, role })
}

/// A place in plain words: "Starter at left tackle", "Second running back".
fn place_words(pos: Position, pl: &Place) -> String {
    let one = crate::lane_ratings::pos_words(pos).0;
    match (pl.role, pl.spot) {
        (PlayingTime::Starter, Some(k)) => {
            let low = afm_engine::text::lower_first(SPOTS[k].2);
            format!("Starter at {low}")
        }
        (PlayingTime::Starter, None) => format!("Starter at {one}"),
        _ => {
            const WORDS: [&str; 10] =
                ["First", "Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Eighth", "Ninth", "Tenth"];
            match WORDS.get(pl.line.wrapping_sub(1)) {
                Some(word) => format!("{word} {one}"),
                None => format!("{} {one}", ordinal(pl.line as u32)),
            }
        }
    }
}

/// His class in a fall to come: "Jr", "RS So", "Sr"; a pro's age.
pub(super) fn class_in(w: &World, i: usize, fall: i32) -> String {
    let p = &w.people[i];
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool if !is_commit(w, i) => {
            ["Sr", "Jr", "So", "Fr"][(p.class_of - fall - 1).clamp(0, 3) as usize].to_string()
        }
        Stage::HighSchool | Stage::PrepSchool | Stage::College => {
            use afm_engine::world::eligibility as el;
            let (y, rs) = el::college_class(p, fall, el::next_season(w), el::division_of(p, &w.programs));
            let c = ["Fr", "So", "Jr", "Sr", "Sr"][y as usize];
            if rs { format!("RS {c}") } else { c.to_string() }
        }
        _ => format!("age {}", p.player.age as i32 + (fall - w.year)),
    }
}

/// Whether a recruit is in one of your classes, committed or signed and
/// not yet on campus (`world::needs::is_commit`).
pub(super) fn is_commit(w: &World, i: usize) -> bool {
    matches!(views::mine(w), Some(TeamRef::College(c)) if map::is_commit(w, c, i))
}

pub(crate) fn view(w: &World, args: &Value) -> Reply {
    let t = my_team(w)?;
    let year = args.get("year").and_then(Value::as_u64).unwrap_or(0).min(2) as usize;
    Ok(view_of(w, t, &draw(w, t), year))
}

/// The needs screen of a map already drawn.
pub(crate) fn view_of(w: &World, t: TeamRef, mp: &map::Map, year: usize) -> Value {
    let falls = mp.falls;
    let f0 = falls[0];
    let men = &mp.men;
    let order = &mp.order;
    let starters = &mp.starters;
    let name_of = |j: usize| first_last(&w.people[men[j].i].name).1;
    let full_of = |j: usize| w.people[men[j].i].name.clone();
    // The next fall to start: this one until camp opens, then the next.
    let coming = mp.coming;
    // Your players in the portal: the place each would have had if he
    // alone had stayed, from the same reads and the same picking. A spot
    // he would have started at says so (spot, fall, man).
    let mut in_portal: Vec<Value> = Vec::new();
    let mut would_start: Vec<(usize, usize, usize)> = Vec::new();
    for (j, man) in men.iter().enumerate() {
        let Some(ip) = &man.portal else { continue };
        let val = |m: usize, n: usize| if m == j { ip.stay[n] } else { men[m].vals[n] };
        let with_him = pick_starters(men, order, &val);
        // His position's marks (the long snapper's too, though the map has
        // no spot for him).
        let m = mp.marks_at(man.pos);
        let mut first_start = None;
        let stayed: Vec<Value> = (0..3)
            .map(|n| {
                let Some(pl) = place(men, &with_him, j, n, &val) else { return Value::Null };
                // The first fall still to start that he would have started in.
                if first_start.is_none() && n >= coming {
                    first_start = pl.spot.map(|k| (k, n, j));
                }
                json!({
                    "fall": falls[n], "role": views::role_words(pl.role),
                    "spot": pl.spot.map(|k| SPOTS[k].0), "spot_full": pl.spot.map(|k| SPOTS[k].2),
                    "line": pl.line, "of": pl.of, "val": ip.stay[n].map(f64::round),
                    "verdict": verdict(ip.stay[n], m), "class": class_in(w, man.i, falls[n]),
                    "words": place_words(man.pos, &pl),
                })
            })
            .collect();
        // A man on hold still starts now, and his spot says when he goes.
        would_start.extend(first_start.filter(|_| !ip.on_hold));
        in_portal.push(json!({
            "id": man.id, "name": full_of(j), "pos": man.pos.name(), "class": class_in(w, man.i, falls[coming]),
            "why": ip.why, "on_hold": ip.on_hold,
            "stay_gone": ip.stay_gone.as_ref().map(|g| json!({ "at": g.0, "why": g.1 })),
            "stayed": stayed,
        }));
    }
    let mut spots: Vec<Value> = Vec::new();
    for (k, &(key, pos, words, x, y)) in SPOTS.iter().enumerate() {
        let m = mp.marks_at(pos);
        let vals: Vec<Option<f64>> = (0..3).map(|n| mp.val(k, n)).collect();
        let verdicts: Vec<&str> = vals.iter().map(|v| verdict(*v, m)).collect();
        let names: Vec<Value> = (0..3)
            .map(|n| {
                starters[k][n].map_or(Value::Null, |j| {
                    json!({ "id": w.people[men[j].i].player.id, "name": full_of(j), "class": class_in(w, men[j].i, falls[n]), "commit": men[j].commit })
                })
            })
            .collect();
        // Why it changes.
        let mut why: Vec<String> = Vec::new();
        for &(_, n, j) in would_start.iter().filter(|x| x.0 == k) {
            why.push(format!(
                "{} is in the transfer portal and counts as gone: he would have started here in {}.",
                full_of(j),
                falls[n]
            ));
        }
        if let Some(j) = starters[k][0] {
            if let Some((n, reason)) = &men[j].gone {
                why.push(format!("{} {reason}.", full_of(j)));
                if let Some(j2) = starters[k][*n] {
                    let mj = &men[j2];
                    let who = if mj.commit {
                        let st = stars(w, mj.i);
                        format!("{} ({} {st} commit)", full_of(j2), if st.starts_with('u') { "an" } else { "a" })
                    } else {
                        full_of(j2)
                    };
                    why.push(format!("{who} takes over in {}.", falls[*n]));
                } else {
                    why.push(format!("Nobody on the roster is ready to take over in {}.", falls[*n]));
                }
            } else {
                let g = vals[2].zip(vals[0]).map(|(b, a)| (b - a) / 2.0);
                match g {
                    Some(g) if g >= 1.5 => {
                        why.push(format!("{} should keep growing, about {g:.0} a year at his age.", full_of(j)))
                    }
                    Some(g) if g <= -1.0 => {
                        why.push(format!("{} is past his best years: about {:.0} a year down.", full_of(j), -g))
                    }
                    _ => why.push(format!("{} holds the spot all three falls.", full_of(j))),
                }
            }
        } else {
            why.push("Nobody plays here now.".into());
        }
        // How to fill it.
        let mut fix: Vec<String> = Vec::new();
        let weak_later = verdicts.iter().skip(1).any(|v| matches!(*v, "Hole" | "Thin"));
        let commits: Vec<usize> = (0..men.len()).filter(|&j| men[j].commit && men[j].pos == pos).collect();
        for &j in commits.iter().take(2) {
            let class = w.people[men[j].i].class_of;
            let st = stars(w, men[j].i);
            let a = if st.starts_with('u') { "an" } else { "a" };
            fix.push(format!("{}, {a} {st} commit, arrives in fall {class}.", full_of(j)));
        }
        if let Some(j) = starters[k][0]
            && w.people[men[j].i].mood <= -0.15
            && men[j].vals[1].is_some()
        {
            fix.push(match t {
                TeamRef::College(_) => {
                    // The real next window (minor bug B12).
                    let when = match afm_engine::world::front_office::college::next_window(w) {
                        Some((a, b, _)) if a <= w.today => format!("the portal is open until {}", views::date_text(b)),
                        Some((a, _, _)) => format!("the portal opens {}", views::date_text(a)),
                        None => "he can leave through the portal".to_string(),
                    };
                    format!("Talk with {}: he's unhappy, and {when}.", name_of(j))
                }
                _ => format!("Talk with {}: he's unhappy.", name_of(j)),
            });
        }
        if weak_later {
            // A man at another position your staff reads as a fit here.
            if let Some((who, lo, hi, from)) = best_move(w, t, men, starters, pos, m) {
                fix.push(format!("Move {who} from {from}: your staff reads him {lo}-{hi} here."));
            }
            fix.push(match t {
                TeamRef::College(_) if commits.is_empty() => format!(
                    "No {} commits yet for the class of {}. The portal fills a spot at once: a transfer with two years left.",
                    pos.name(),
                    f0 + 1
                ),
                TeamRef::College(_) => "The portal fills a spot at once: a transfer with two years left.".into(),
                TeamRef::Nfl(_) => {
                    format!("The draft or free agency: plan a {} for {}.", pos.name(), falls[1])
                }
                _ => "Next year's freshmen come up in August: your staff sees them then.".into(),
            });
        }
        if fix.is_empty() {
            fix.push("Nothing to do.".into());
        }
        spots.push(json!({
            "key": key, "pos": pos.name(), "full": words, "x": x, "y": y,
            "role": role_of(key).0, "role_short": role_of(key).1,
            "vals": vals.iter().map(|v| v.map(f64::round)).collect::<Vec<_>>(),
            "verdicts": verdicts, "names": names, "why": why.join(" "), "fix": fix.join(" "),
        }));
    }
    // The three falls in a line each.
    let years: Vec<Value> = (0..3)
        .map(|n| {
            let vs: Vec<f64> = spots.iter().filter_map(|s| s["vals"][n].as_f64()).collect();
            let avg = if vs.is_empty() { None } else { Some((vs.iter().sum::<f64>() / vs.len() as f64).round()) };
            let holes = spots.iter().filter(|s| s["verdicts"][n] == "Hole").count();
            let thin = spots.iter().filter(|s| s["verdicts"][n] == "Thin").count();
            json!({ "fall": falls[n], "label": (["Now", "Next fall", "Two falls out"][n]), "avg": avg, "holes": holes, "thin": thin })
        })
        .collect();
    // Who leaves after this season, who may, who arrives.
    let names_list = |v: &[usize]| v.iter().take(6).map(|&j| full_of(j)).collect::<Vec<_>>();
    let last: Vec<usize> = (0..men.len())
        .filter(|&j| {
            !men[j].commit
                && men[j].gone.as_ref().is_some_and(|g| g.0 == 1)
                && !men[j].draft_risk
                && men[j].portal.is_none()
        })
        .collect();
    let entered: Vec<usize> = (0..men.len()).filter(|&j| men[j].portal.is_some()).collect();
    let draft: Vec<usize> = (0..men.len()).filter(|&j| men[j].draft_risk).collect();
    let portal: Vec<usize> = (0..men.len())
        .filter(|&j| {
            matches!(t, TeamRef::College(_))
                && !men[j].commit
                && w.people[men[j].i].mood <= -0.15
                && men[j].vals[1].is_some()
        })
        .collect();
    let arriving: Vec<usize> =
        (0..men.len()).filter(|&j| men[j].commit && w.people[men[j].i].class_of == f0 + 1).collect();
    let leaving_label = match t {
        TeamRef::HighSchool(_) => "Seniors",
        TeamRef::Nfl(_) => "Contracts ending",
        _ => "Out of eligibility",
    };
    let mut leaving = vec![json!({ "label": leaving_label, "n": last.len(), "names": names_list(&last) })];
    if let TeamRef::College(_) = t {
        leaving.push(json!({ "label": "Draft risks", "n": draft.len(), "names": names_list(&draft) }));
        leaving.push(json!({ "label": "In the portal", "n": entered.len(), "names": names_list(&entered) }));
        leaving.push(json!({ "label": "Portal risks", "n": portal.len(), "names": names_list(&portal) }));
        let label = format!("Commits for {}", f0 + 1);
        leaving.push(json!({ "label": label, "n": arriving.len(), "names": names_list(&arriving) }));
    }
    let roster_n = views::roster_people(w, t).len();
    let roster_line = match t {
        TeamRef::College(c) => {
            // The roster on the books and the count against the limit, in
            // the words every screen uses (`counts`).
            let on = afm_engine::world::counts::roster_count(w, afm_engine::world::folk::Team::College(c));
            let head = crate::counts::head_json(w, c);
            format!("{} · {}", on.words(), head["standing"].as_str().unwrap_or_default())
        }
        TeamRef::Nfl(n) => {
            // The front office's own count: the men on the roster, not the
            // practice squad or the injured list.
            use afm_engine::world::front_office::roster;
            let on = roster::count(w, n, afm_engine::world::pro::Status::Roster);
            format!("{on} on the roster of {}", roster::roster_limit(w))
        }
        _ => format!("{roster_n} on the roster"),
    };
    // Every man the map counts, for the screens that show a group's depth:
    // his read and class each fall he is there, the spot he starts at, and
    // why he goes.
    let men_rows: Vec<Value> = men
        .iter()
        .enumerate()
        .map(|(j, m)| {
            json!({
                "id": m.id, "name": full_of(j), "pos": m.pos.name(), "commit": m.commit, "portal": m.portal.is_some(),
                "classes": (0..3).map(|n| m.vals[n].map(|_| class_in(w, m.i, falls[n]))).collect::<Vec<_>>(),
                "vals": m.vals.iter().map(|v| v.map(f64::round)).collect::<Vec<_>>(),
                "spots": (0..3)
                    .map(|n| (0..SPOTS.len()).find(|&k| starters[k][n] == Some(j)).map(|k| SPOTS[k].0))
                    .collect::<Vec<_>>(),
                "gone": m.gone.as_ref().map(|g| json!({ "at": g.0, "why": g.1 })),
                "draft_risk": m.draft_risk,
                // The spot whose job he reads best at, for a man who starts
                // nowhere (the first of his position's spots on a tie).
                "fit": SPOTS
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.1 == m.pos)
                    .fold(None::<(usize, f64)>, |b, (k, _)| match b {
                        Some((_, f)) if f >= m.fit[k] - 1e-9 => b,
                        _ => Some((k, m.fit[k])),
                    })
                    .map(|(k, _)| SPOTS[k].0),
            })
        })
        .collect();
    let now_note = match (mp.season_on, views::next_game(w, t).is_some()) {
        (false, _) => "now, before the fall",
        (true, true) => "now, in the season",
        (true, false) => "now, the season over",
    };
    json!({
        "team": views::team_brief(w, t),
        "level": level_name(w, t),
        "kind": match t { TeamRef::HighSchool(_) => "hs", TeamRef::Nfl(_) => "nfl", _ => "college" },
        "year": year,
        "falls": falls,
        "notes": [now_note, if matches!(t, TeamRef::College(_)) { "next fall, with commits" } else { "next fall" }, if matches!(t, TeamRef::College(_)) { "two falls out, with commits" } else { "two falls out" }],
        "roster_line": roster_line,
        // Your own program: the Roster count page takes the line apart.
        "counts": matches!(t, TeamRef::College(c) if w.seat.is_some_and(|s| s.program == Some(c))),
        "spots": spots,
        "years": years,
        "leaving": leaving,
        "coming": coming,
        "portal": in_portal,
        "men": men_rows,
        "draft_note": "A draft risk is a player among the level's best a year from being eligible: the staff counts him gone.",
    })
}

/// The best man at another position your staff reads as a fit at `pos`
/// (not a starter at his own spot that fall): name, his read there, and
/// where he plays now.
fn best_move(
    w: &World,
    t: TeamRef,
    men: &[Man],
    starters: &[[Option<usize>; 3]],
    pos: Position,
    m: Option<&Marks>,
) -> Option<(String, u8, u8, &'static str)> {
    let m = m?;
    let reader = views::reader_key(w);
    let starting: Vec<usize> = starters.iter().filter_map(|s| s[1]).collect();
    men.iter()
        .enumerate()
        .filter(|(j, x)| !x.commit && x.pos != pos && x.vals[1].is_some() && !starting.contains(j))
        .filter(|(_, x)| !x.pos.is_specialist() && !pos.is_specialist())
        .filter_map(|(_, x)| {
            let p = &w.people[x.i];
            let eye = views::eye_for(w, t, p.player.position);
            let half = 2.0 + (20.0 - eye.clamp(1.0, 20.0)) * 0.12;
            let v = afm_engine::positions::overall_for(pos, &p.player.attributes);
            match reads::range(v, half + 1.0, reader, p.player.id, 300 + pos.index()) {
                Read::Range(lo, hi)
                    if (lo as f64 + hi as f64) / 2.0
                        >= m.backup.max((x.read.0 as f64 + x.read.1 as f64) / 2.0 - 6.0) =>
                {
                    Some(((lo as f64 + hi as f64) / 2.0, p.name.clone(), lo, hi, x.pos.name()))
                }
                _ => None,
            }
        })
        .max_by(|a, b| a.0.same_cmp(&b.0))
        .map(|x| (x.1, x.2, x.3, x.4))
}

fn stars(w: &World, i: usize) -> String {
    let s = w.people[i].stars;
    if s > 0 { format!("{s}-star") } else { "unrated".into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::world::needs::leave_through_portal;

    fn man(i: usize, pos: Position, vals: [Option<f64>; 3]) -> Man {
        Man {
            i,
            id: 100 + i as u32,
            pos,
            vals,
            read: (60, 70),
            commit: false,
            gone: None,
            draft_risk: false,
            portal: None,
            fit: [0.0; map::SPOT_COUNT],
        }
    }

    fn all(v: f64) -> [Option<f64>; 3] {
        [Some(v), Some(v + 1.0), Some(v + 2.0)]
    }

    /// Puts man `j` in the portal, as the map does.
    fn enters(men: &mut [Man], j: usize, on_hold: bool) {
        let m = &mut men[j];
        m.portal = Some(leave_through_portal(&mut m.vals, &mut m.gone, &mut m.draft_risk, "playing time", on_hold));
    }

    fn spot(key: &str) -> usize {
        SPOTS.iter().position(|s| s.0 == key).unwrap()
    }

    /// The place man `j` would have had if he alone had stayed.
    fn stayed(men: &[Man], order: &[(Position, Vec<u32>)], j: usize, n: usize) -> Option<Place> {
        let ip = men[j].portal.as_ref().unwrap();
        let val = |m: usize, n: usize| if m == j { ip.stay[n] } else { men[m].vals[n] };
        let with_him = pick_starters(men, order, &val);
        place(men, &with_him, j, n, &val)
    }

    #[test]
    fn the_place_he_would_have_had_if_he_stayed() {
        use Position::*;
        // Two quarterbacks; the better one, a likely early entrant, enters the portal.
        let mut men = vec![man(0, QB, all(80.0)), man(1, QB, all(70.0)), man(2, RB, all(75.0))];
        men[0].draft_risk = true;
        men[0].vals[2] = None;
        men[0].gone = Some((2, "is likely to declare for the draft after 2027".into()));
        enters(&mut men, 0, false);
        // If he had stayed: the starter this fall and next, then off to the draft as before.
        for n in 0..2 {
            let pl = stayed(&men, &[], 0, n).unwrap();
            assert_eq!((pl.spot, pl.line, pl.of, pl.role), (Some(spot("QB")), 1, 2, PlayingTime::Starter));
            assert_eq!(place_words(QB, &pl), "Starter at quarterback");
        }
        assert!(stayed(&men, &[], 0, 2).is_none(), "gone by then anyway");
    }

    #[test]
    fn the_depth_order_places_a_man_in_the_portal() {
        use Position::*;
        // Your order starts the lesser back; he enters the portal.
        let mut men = vec![man(0, RB, all(60.0)), man(1, RB, all(72.0)), man(2, RB, all(66.0))];
        let order = vec![(RB, vec![100, 102, 101])];
        enters(&mut men, 0, false);
        // Had he stayed he starts now by your order; next fall he is third by the reads.
        let now = stayed(&men, &order, 0, 0).unwrap();
        assert_eq!((now.spot, now.line, now.role), (Some(spot("RB")), 1, PlayingTime::Starter));
        let next = stayed(&men, &order, 0, 1).unwrap();
        assert_eq!((next.spot, next.line, next.of, next.role), (None, 3, 3, PlayingTime::Backup));
        assert_eq!(place_words(RB, &next), "Third running back");
    }

    #[test]
    fn the_place_he_would_have_had_follows_the_depth_chart_rule() {
        use Position::*;
        // Five receivers, four linebackers, two quarterbacks and a long
        // snapper stay; one more of each is in the portal.
        let mut men: Vec<Man> = Vec::new();
        for (k, v) in [80.0, 78.0, 76.0, 72.0, 70.0].into_iter().enumerate() {
            men.push(man(k, WR, all(v)));
        }
        for (k, v) in [80.0, 78.0, 76.0, 70.0].into_iter().enumerate() {
            men.push(man(10 + k, LB, all(v)));
        }
        men.push(man(20, QB, all(80.0)));
        men.push(man(21, QB, all(60.0)));
        men.push(man(30, LS, all(60.0)));
        let role = |pos: Position, v: f64| {
            let mut men: Vec<Man> = men.iter().map(|m| man(m.i, m.pos, m.vals)).collect();
            men.push(man(99, pos, all(v)));
            let j = men.len() - 1;
            enters(&mut men, j, false);
            let pl = stayed(&men, &[], j, 1).unwrap();
            (pl.role, pl.line, pl.spot.map(|k| SPOTS[k].0), place_words(pos, &pl))
        };
        assert_eq!(role(WR, 79.0), (PlayingTime::Starter, 2, Some("Z"), "Starter at wide receiver (Z)".into()));
        assert_eq!(role(WR, 75.0), (PlayingTime::Rotation, 4, None, "Fourth wide receiver".into()));
        assert_eq!(role(WR, 71.5), (PlayingTime::Backup, 5, None, "Fifth wide receiver".into()));
        // Every spot on the map starts: the third linebacker too.
        assert_eq!(role(LB, 77.5), (PlayingTime::Starter, 3, Some("SAM"), "Starter at strongside linebacker".into()));
        assert_eq!(role(LB, 75.0), (PlayingTime::Backup, 4, None, "Fourth linebacker".into()));
        // The game's depth chart calls the next quarterback rotation.
        assert_eq!(role(QB, 70.0), (PlayingTime::Rotation, 2, None, "Second quarterback".into()));
        assert_eq!(role(QB, 50.0), (PlayingTime::Backup, 3, None, "Third quarterback".into()));
        // No spot on the map for the long snapper: the depth chart's one starter.
        assert_eq!(role(LS, 65.0), (PlayingTime::Starter, 1, None, "Starter at long snapper".into()));
        assert_eq!(role(LS, 55.0), (PlayingTime::Rotation, 2, None, "Second long snapper".into()));
    }
}
