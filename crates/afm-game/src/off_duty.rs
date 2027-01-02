//! Starting a talk while you're off the job (out on your doctor's orders or
//! suspended), and making a roster move while you're suspended. Every command
//! and move that starts a talk is listed here with the meeting it opens, and
//! the engine's `scene::can_hold` decides; every roster move is listed too,
//! and `scene::can_move` decides.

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

/// A command that moves your roster: an offer, a cut or release, NIL money,
/// a trade or your answer to one, a signing, a hurt list, a squad.
fn moves(cmd: &str) -> bool {
    matches!(
        cmd,
        // College recruiting, the portal and your roster.
        "recruit_offer" | "recruit_offer_many" | "recruit_pull" | "recruit_pull_many" | "recruit_force"
            | "recruit_promise" | "recruit_reset" | "recruit_date_set" | "recruit_date_more"
            | "recruit_date_stand" | "recruit_date_off" | "portal_offer" | "portal_pull" | "portal_force"
            | "college_cut" | "college_scholarship" | "tryout_keep" | "camp_offer"
            // NIL, and your staff's calls waiting on your yes.
            | "nil_set" | "nil_clear" | "nil_usual" | "nil_quiet" | "nil_quiet_off" | "nil_agreed" | "nil_term"
            | "chain_sign" | "chain_decline" | "chain_sign_all"
            // Planned moves.
            | "plan_cut" | "plan_release" | "plan_switch"
            // The NFL front office, trades and the trade finder.
            | "fo_offer" | "fo_tag" | "fo_tender" | "fo_rescind" | "fo_option" | "fo_sheet" | "fo_restructure"
            | "fo_release" | "fo_trade_propose" | "fo_trade_backout" | "fo_trade_ask" | "fo_call" | "fo_shop"
            | "fo_block" | "fo_protect" | "fo_sign_squad" | "fo_sign_up" | "fo_to_squad" | "fo_claim"
            | "fo_plan" | "fo_visit" | "tf_start" | "tf_accept" | "tf_counter" | "tf_rival" | "tf_lapse"
            | "tf_close" | "tf_revised" | "tf_dump" | "tf_night" | "pay_cut_ask" | "errand_send" | "ask_send" | "ir_place"
            | "ir_back"
            // Drafts and signings elsewhere.
            | "supp_bid" | "draft_pick" | "draft_accept" | "draft_trade_up" | "l7_outside_sign" | "cfl_offer"
            // High school squads.
            | "set_squad" | "reset_squads" | "squad_suggestion"
    )
}

/// Turns away a command you can't give today: a talk you can't hold, or a
/// roster move while you're suspended.
pub(crate) fn guard(w: &World, cmd: &str, args: &Value) -> Result<(), String> {
    if moves(cmd) {
        return scene::can_move(w);
    }
    starts(w, cmd, args).map_or(Ok(()), |k| scene::can_hold(w, k))
}

/// Why each talk or roster move on a page is off, on the moves themselves.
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
            Some("deal") => "fo_offer",
            Some("restructure") => "fo_restructure",
            Some("pay_cut") => "pay_cut_ask",
            Some("send_coach") => "errand_send",
            Some("ask_offers") => "ask_send",
            Some("release") => "fo_release",
            Some("to_squad") => "fo_to_squad",
            Some("shop") => "tf_start",
            Some("block") => "fo_block",
            Some("trade_yes" | "trade_no") => "fo_trade_ask",
            Some("ir") => "ir_place",
            Some("ir_back") => "ir_back",
            Some("trade" | "trade_with") => "fo_trade_propose",
            Some("visit") => "fo_visit",
            Some("nil_deal") => "nil_set",
            Some("nil") => "recruit_promise",
            Some("cut") => "college_cut",
            Some("cut_season" | "plan_cut") => "plan_cut",
            Some("plan_release") => "plan_release",
            Some("scholarship") => "college_scholarship",
            Some("pforce") => "portal_force",
            Some("poffer") => "portal_offer",
            Some("ppull") => "portal_pull",
            Some("force_sign") => "recruit_force",
            Some("pull") => "recruit_pull",
            Some("offer") => "recruit_offer",
            Some("date") => "recruit_date_set",
            Some("squad") => "set_squad",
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
    fn a_suspended_nfl_coach_cant_start_a_talk_or_make_a_move() {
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
        for cmd in ["fo_offer", "fo_release", "fo_call", "tf_accept", "recruit_offer", "nil_set", "plan_cut"] {
            let why = g.call(cmd, &json!({ "id": 1, "confirmed": true })).unwrap_err();
            assert!(why.starts_with("You're suspended. You can do this again on "), "{cmd}: {why}");
        }
    }
}
