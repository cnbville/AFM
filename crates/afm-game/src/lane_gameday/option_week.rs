//! An option team is next (option offense lane OP3): your staff's note on
//! the opponent page and in the week's plan. Assignment football: who of
//! your men has the dive, the quarterback and the pitch, and who your staff
//! expects to leave his job, by the engine's own rule for it
//! (`option::loses_job`) on your staff's reads of him.

use afm_engine::attributes::Attr;
use afm_engine::calendar::Level as Cal;
use afm_engine::game::option;
use afm_engine::game::playbook::Family;
use afm_engine::game::synthetic::typical_starter;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::option_staff;
use afm_engine::world::plans;
use afm_engine::world::tape::Snap;
use serde_json::{Value, json};

use super::film::options_on;
use crate::views::person_index;

/// The parts of the option by group: the group's starters shown, what it
/// has and what its men do.
const JOBS: [(Position, usize, &str, &str); 3] = [
    (
        Position::EDGE,
        2,
        "The first man he reads",
        "The end man on the line. Most snaps he takes the dive; when he sits for the quarterback, the ball is given.",
    ),
    (
        Position::LB,
        3,
        "Behind him",
        "The linebacker has what the end leaves: the quarterback when the end takes the dive, the dive when he sits.",
    ),
    (
        Position::S,
        2,
        "The edge",
        "The next man out is read for the pitch. He takes the pitch or the quarterback, and the man behind him has the other.",
    ),
];

/// A man who leaves his job this often on an option snap, or more, is a
/// worry, and this seldom steady (proposed, not confirmed; a typical
/// starter who knows his front leaves it about one snap in ten).
const WORRY: f64 = 0.13;
const STEADY: f64 = 0.07;

/// The note when your next opponent runs the option, else null. A college
/// program's offense is public; a high school's shows on its film.
pub(crate) fn next(w: &World) -> Value {
    let Some(n) = plans::next_game(w) else { return Value::Null };
    let Some((level, _)) = w.seat_team() else { return Value::Null };
    let tapes = w.tapes_of(n.opp);
    let snaps: Vec<&Snap> = tapes
        .iter()
        .filter_map(|t| t.side_of(n.opp).map(|s| (t, s)))
        .flat_map(|(t, s)| t.snaps.iter().filter(move |x| x.off == s && !x.null && x.kind <= 1))
        .collect();
    let (on, lives) = options_on(&snaps);
    let runs = level == Cal::College && w.programs.get(n.opp).is_some_and(option_staff::runs_it);
    if !runs && !lives {
        return Value::Null;
    }
    let Some(team) = plans::our_team(w) else { return Value::Null };
    let engine = match w.seat_team() {
        Some((Cal::College, p)) => afm_engine::world::division_level(w.programs[p].division),
        _ => plans::level_of(level),
    };
    let order = plans::depth_order(&team, level);
    let jobs: Vec<Value> = JOBS
        .iter()
        .map(|&(pos, k, title, what)| {
            let ids = order.iter().find(|x| x.0 == pos).map_or(&[][..], |x| &x.1);
            let men: Vec<Value> = ids.iter().take(k).filter_map(|&id| man(w, &team, engine, id)).collect();
            json!({ "title": title, "what": what, "men": men })
        })
        .collect();
    let opp = plans::team_name(w, level, n.opp);
    json!({
        "opp": opp,
        "why": if runs { format!("{opp} run the option") } else { format!("{opp} live on the option") },
        "share": if snaps.is_empty() { None } else { Some((100.0 * on as f64 / snaps.len() as f64).round()) },
        "snaps": snaps.len(),
        "says": "Every man has one part of it and stays on it, whoever he thinks has the ball. A man who leaves his part leaves it open.",
        "jobs": jobs,
    })
}

/// One of your men and how he holds his part, as your staff reads him.
fn man(w: &World, team: &afm_engine::game::GameTeam, level: afm_engine::player::Level, id: u32) -> Option<Value> {
    let gp = team.players.iter().find(|p| p.id == id)?;
    let i = person_index(w, id)?;
    let reads = crate::reads::attributes(w, i);
    let read = |a: Attr| reads.iter().find(|r| r.0 == a).and_then(|r| r.1.mid());
    let mut out = json!({ "id": id, "name": w.people[i].name, "pos": gp.position.name() });
    let (Some(discipline), Some(sees)) = (read(Attr::Discipline), read(Attr::PlayRecognition)) else {
        out["word"] = json!("not seen");
        return Some(out);
    };
    let leaves = option::loses_job(gp, level, discipline, sees);
    let word = if leaves >= WORRY {
        "worry"
    } else if leaves <= STEADY {
        "steady"
    } else {
        "holds up"
    };
    // Why: the part he would gain most from having like the typical starter.
    let norm = afm_engine::game::rules::trait_norm(level, Attr::Discipline);
    let typical = typical_starter(level, gp.position, Attr::PlayRecognition);
    let mut knows = gp.clone();
    let front = &mut knows.know[Family::Front as usize];
    *front = front.max(0.9);
    let parts = [
        (option::loses_job(gp, level, norm, sees), "he freelances (Discipline)"),
        (option::loses_job(gp, level, discipline, typical), "he sees it late (Play Recognition)"),
        (option::loses_job(&knows, level, discipline, sees), "he is still learning your front"),
    ];
    let why = parts.iter().filter(|x| x.0 < leaves).min_by(|a, b| a.0.same_cmp(&b.0));
    out["word"] = json!(word);
    out["leaves"] = json!((100.0 * leaves).round());
    if let Some(why) = why.filter(|_| word == "worry") {
        out["why"] = json!(why.1);
    }
    Some(out)
}
