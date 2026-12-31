//! Starting a talk while you're off the job: out on your doctor's orders or
//! suspended. Every command and move that starts one is listed here with the
//! meeting it opens, and the engine's `scene::can_hold` decides.

use serde_json::Value;

use afm_engine::world::World;
use afm_engine::world::folk::scene::{self, Kind};

/// The meeting a command starts, when it starts a talk with a player, a staff
/// member, a recruit or whoever speaks for them.
fn starts(w: &World, cmd: &str, args: &Value) -> Option<Kind> {
    Some(match cmd {
        "people_sitdown" | "dp_talk" => Kind::Sitdown,
        "people_reference" => Kind::Reference,
        "people_call_family" | "people_pay_wait" => Kind::ParentCall,
        "people_talk" | "people_check_in" | "keep_talk" | "eval_talk" => Kind::OneOnOne,
        "people_promise_tell" if args.get("family").and_then(Value::as_bool) == Some(true) => Kind::ParentCall,
        "people_promise_tell" => Kind::OneOnOne,
        "people_team_talk" => Kind::TeamTalk,
        "people_council_meet" => Kind::Council,
        "people_position_meet" => Kind::PositionRoom,
        // A coordinator's boss is his head coach: a sit-down.
        "people_boss_meeting" if w.your_boss().is_some() => Kind::Sitdown,
        "people_boss_meeting" | "ground_goal_tell" => Kind::BossMeeting,
        "people_interview" => Kind::Interview,
        "people_fire" => Kind::Firing,
        // A meeting set for later, brought to today.
        "people_move_up" => {
            let id = args.get("id").and_then(Value::as_u64)?;
            w.folk.scenes.iter().find(|s| u64::from(s.id) == id)?.kind
        }
        "talk_agent" | "talk_gm" | "talk_rush" | "fo_say" => Kind::Negotiation,
        "recruit_call" => Kind::RecruitCall,
        "recruit_message" => Kind::RecruitMessage,
        "portal_call" => Kind::PortalCall,
        "draft_talk" => Kind::DraftTalk,
        "eval_interview" | "eval_interview_talk" => Kind::CombineTalk,
        "ground_call" | "ground_take" => Kind::Ground,
        _ => return None,
    })
}

/// Turns away a command that starts a talk you can't hold today.
pub(crate) fn guard(w: &World, cmd: &str, args: &Value) -> Result<(), String> {
    starts(w, cmd, args).map_or(Ok(()), |k| scene::can_hold(w, k))
}

/// Why each talk move on a page is off, on the moves themselves.
pub(crate) fn mark(w: &World, moves: &mut [Value]) {
    for m in moves {
        let cmd = match m["k"].as_str() {
            Some("talk") => "people_talk",
            Some("keep") => "keep_talk",
            Some("stay_go") => "eval_talk",
            Some("pcall") => "portal_call",
            Some("rcall") => "recruit_call",
            Some("rmsg") => "recruit_message",
            Some("boss_meeting") => "people_boss_meeting",
            Some("fire") => "people_fire",
            Some("interview") => "people_interview",
            _ => continue,
        };
        if let Err(why) = guard(w, cmd, &Value::Null) {
            m["why"] = why.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Game;
    use afm_engine::world::infractions::association::Out;
    use afm_engine::world::seat::{Job, You};
    use afm_engine::world::{World, WorldOptions};
    use serde_json::json;

    #[test]
    fn a_suspended_nfl_coach_cant_start_a_talk() {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let you: You = serde_json::from_value(json!({
            "name": "Cal Sample", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false,
            "reputation": 60.0, "ability": afm_engine::world::ten::Ability::all(12.0), "contacts": 12.0,
            "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
        }))
        .unwrap();
        w.start_career(&you, Job::Nfl(0), 7);
        let me = w.career.as_ref().unwrap().coach;
        let (from, until) = (w.today, w.today.add(30));
        w.infractions.held.coaches.push(Out { coach: me, from, until, games: 4, case: 0 });
        let home = std::env::temp_dir().join(format!("afm-off-duty-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let mut g = Game::new(home);
        g.world = Some(w);
        for cmd in ["people_team_talk", "people_boss_meeting", "people_talk", "recruit_call", "talk_gm"] {
            let why = g.call(cmd, &json!({ "id": 1 })).unwrap_err();
            assert!(why.starts_with("You're suspended."), "{cmd}: {why}");
        }
    }
}
