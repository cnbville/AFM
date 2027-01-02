//! Whose each talk is, on screen (`folk::calm`): the Calm or Full switch,
//! the page of the men who may leave and your answer to it.

use afm_engine::calendar::date_text;
use afm_engine::world::folk::scene::Scene;
use afm_engine::world::folk::{self, calm, persona};
use afm_engine::world::stay_seen::Seer;
use afm_engine::world::{World, front_office, portal_day};
use serde_json::{Value, json};

use crate::Reply;

/// `calm`: the switch, and where your month stands.
pub(super) fn read(w: &World) -> Value {
    json!({
        "career": w.career.is_some(),
        "pace": calm::pace(w).name(),
        // The seats it does anything for today: a college head coach's.
        "college": front_office::program(w).is_some(),
        // Whether your staff takes what is theirs today, and whether you are
        // still in the first month, when nobody minds the wait.
        "staff": calm::on(w),
        "on": calm::month(w),
        "days": calm::MONTH,
        "last": calm::last_day(w).filter(|d| *d >= w.today).map(date_text),
    })
}

/// `calm_set {pace}`: turns the switch, any day.
pub(super) fn set(w: &mut World, args: &Value) -> Reply {
    if w.career.is_none() {
        return Err("Start a career first.".into());
    }
    let to = args.get("pace").and_then(Value::as_str).and_then(calm::Pace::from_name).ok_or("Calm or full?")?;
    calm::set(w, to);
    Ok(read(w))
}

fn ids(args: &Value, k: &str) -> Vec<u32> {
    args.get(k)
        .and_then(Value::as_array)
        .map(|v| v.iter().filter_map(Value::as_u64).map(|x| x as u32).collect())
        .unwrap_or_default()
}

/// `calm_leavers {scene, see, go}`: the men you see yourself and the men
/// you let go; every other man on the page is his position coach's.
pub(super) fn leavers(w: &mut World, args: &Value) -> Reply {
    let id = args.get("scene").and_then(Value::as_u64).ok_or("Missing page.")? as u32;
    let say = calm::decide(w, id, &ids(args, "see"), &ids(args, "go"))?;
    // On a window's opening day the page comes before the day's board, so
    // the board is next once you have picked.
    let board = portal_day::opening(w, w.today).is_some();
    Ok(json!({ "say": say, "next": board.then_some("portalday") }))
}

/// The page's men, for the meeting's screen (`people_scene`). None for any
/// other meeting.
pub(crate) fn page(w: &World, s: &Scene) -> Option<Value> {
    if !calm::is_page(s) || s.done {
        return None;
    }
    let seer = Seer::new(w);
    let men: Vec<Value> = calm::men(w, s)
        .iter()
        .filter_map(|m| {
            let i = folk::person(w, m.id)?;
            Some(json!({
                "id": m.id,
                "link": folk::player_link(w, i),
                "name": w.people[i].name,
                "words": persona::coming::him_words(w, i),
                "read": seer.read(w, i).map(|x| crate::lane_people::stay_json(w, &x)),
                "why": afm_engine::text::upper_first(&m.why),
                "asked": m.asked.map(|(talk, decides)| json!({ "talk": date_text(talk), "decides": date_text(decides) })),
                "yours": m.yours,
                "see": m.see,
                "told": m.told,
            }))
        })
        .collect();
    Some(json!({ "men": men, "welcome": s.c == calm::WELCOME }))
}
