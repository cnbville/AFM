//! What your own work teaches you (the ten attributes, `ten::growth`): one
//! table from what you do on the screens to the attribute it works. The
//! meetings you hold count in the engine (`growth::meetings`), a week's end
//! turns it all into points. A new screen where you do a coach's work gets
//! its row here.

use afm_engine::world::ten::Attr;
use afm_engine::world::ten::growth;
use serde_json::Value;

use crate::Game;

/// The command, the attribute, how much of a stretch of work it is, and
/// what it is called on Coach development.
const WORK: &[(&str, Attr, f64, &str)] = &[
    // Judging players and coaches.
    ("film_verdict", Attr::Evaluation, 1.0, "Film sessions on players"),
    ("there_choose", Attr::Evaluation, 1.0, "Watching players in person"),
    ("camp_coach", Attr::Evaluation, 1.0, "Coaching at your camp"),
    ("eval_interview", Attr::Evaluation, 1.0, "Interviews and second opinions"),
    ("draft_pick", Attr::Evaluation, 1.0, "Draft picks you made"),
    ("people_interview", Attr::Evaluation, 1.0, "Interviews and second opinions"),
    ("scout_assign", Attr::Evaluation, 0.25, "Work you gave your scouts"),
    ("board_move", Attr::Evaluation, 0.1, "Your own board"),
    // People.
    ("people_check_in", Attr::Relationships, 0.5, "Check-ins"),
    ("people_call_family", Attr::Relationships, 0.5, "Talks with families"),
    ("recruit_call", Attr::Relationships, 0.5, "Talks with recruits and their coaches"),
    ("recruit_message", Attr::Relationships, 0.25, "Talks with recruits and their coaches"),
    ("portal_call", Attr::Relationships, 0.5, "Talks with recruits and their coaches"),
    ("visit_set", Attr::Relationships, 0.5, "Visits you set up"),
    ("portal_visit_set", Attr::Relationships, 0.5, "Visits you set up"),
    ("fo_visit", Attr::Relationships, 0.5, "Visits you set up"),
    ("ground_call", Attr::Relationships, 0.5, "Talks with recruits and their coaches"),
    // Deals.
    ("nil_set", Attr::Negotiation, 0.5, "Offers you set yourself"),
    ("nil_term", Attr::Negotiation, 0.25, "Offers you set yourself"),
    ("fo_offer", Attr::Negotiation, 1.0, "Offers you set yourself"),
    ("fo_say", Attr::Negotiation, 0.25, "Deals you talked out yourself"),
    ("talk_agent", Attr::Negotiation, 0.25, "Deals you talked out yourself"),
    ("talk_gm", Attr::Negotiation, 0.25, "Trades you worked on"),
    ("talk_rush", Attr::Negotiation, 0.25, "Deals you talked out yourself"),
    ("fo_trade_propose", Attr::Negotiation, 1.0, "Trades you worked on"),
    ("tf_counter", Attr::Negotiation, 1.0, "Trades you worked on"),
    ("fo_restructure", Attr::Negotiation, 0.5, "Deals you talked out yourself"),
    ("people_offer", Attr::Negotiation, 1.0, "Offers to coaches"),
    ("hiring_offer", Attr::Negotiation, 1.0, "Offers to coaches"),
    ("people_raise", Attr::Negotiation, 1.0, "Offers to coaches"),
    ("your_deal_ask", Attr::Negotiation, 1.0, "Your own contract"),
    // Making players better.
    ("practice_points", Attr::Development, 1.0, "Focus points for your players"),
    ("player_dev_project_start", Attr::Development, 1.0, "Projects with your players"),
    ("player_dev_body_start", Attr::Development, 1.0, "Projects with your players"),
    ("set_focus", Attr::Development, 0.5, "Focus points for your players"),
    ("practice_plan", Attr::Development, 1.0, "Practice you planned yourself"),
    ("practice_week", Attr::Development, 1.0, "Practice you planned yourself"),
    ("practice_hour", Attr::Development, 0.25, "Practice you planned yourself"),
    ("practice_template", Attr::Development, 1.0, "Practice you planned yourself"),
    ("redshirt_set", Attr::Development, 0.5, "Projects with your players"),
    // Leading.
    ("talk_say", Attr::Leadership, 1.0, "Talks to your team on game day"),
    ("people_line", Attr::Leadership, 0.5, "Meetings with your team"),
    // What you run.
    ("plans_install", Attr::Scheme, 1.0, "Plays you installed"),
    ("dp_install_extra", Attr::Scheme, 1.0, "Plays you installed"),
    ("design_save", Attr::Scheme, 2.0, "Plays you drew"),
    ("plans_set", Attr::Scheme, 0.5, "What you run"),
    ("dp_like_us_add", Attr::Scheme, 0.5, "What you run"),
    ("dp_depth_set", Attr::Scheme, 0.25, "Who plays where"),
    ("dp_rotation_set", Attr::Scheme, 0.25, "Who plays where"),
    ("sb_depth_put", Attr::Scheme, 0.25, "Who plays where"),
    ("set_depth", Attr::Scheme, 0.25, "Who plays where"),
    // Getting ready for a team.
    ("gameday_study", Attr::Preparation, 1.0, "Film on your next opponent"),
    ("film_opp", Attr::Preparation, 1.0, "Film on your next opponent"),
    ("dp_study", Attr::Preparation, 1.0, "Film on your next opponent"),
    ("schedule_scout", Attr::Preparation, 0.5, "Film on your next opponent"),
    ("gameday_plan", Attr::Preparation, 0.5, "Your plan for the week"),
    ("dp_week_set", Attr::Preparation, 0.5, "Your plan for the week"),
    ("dp_sheet_edit", Attr::Preparation, 0.25, "Your call sheet"),
    ("plans_sheet", Attr::Preparation, 0.25, "Your call sheet"),
    // Rules.
    ("people_rules_set", Attr::Discipline, 1.0, "Rulings and rules"),
    ("people_reinstate", Attr::Discipline, 1.0, "Rulings and rules"),
];

/// What a decision on the sideline works.
fn sideline(kind: &str, args: &Value) -> Option<(Attr, f64, &'static str)> {
    let fourth = args.get("fourth").and_then(Value::as_str).is_some();
    Some(match kind {
        "call" if fourth => (Attr::GameManagement, 1.0, "Hard decisions you made in games"),
        "pat" | "onside" | "challenge" | "timeout" | "end_early" => {
            (Attr::GameManagement, 1.0, "Hard decisions you made in games")
        }
        "tempo" => (Attr::GameManagement, 0.5, "Hard decisions you made in games"),
        // Sixty calls a side: a game you call yourself is about four
        // stretches of work.
        "call" | "defense" => (Attr::Adjustments, 0.06, "Plays you called yourself"),
        "plan" | "lineup" | "ball" => (Attr::Adjustments, 1.0, "Changes you made during games"),
        "halftime" => (Attr::Adjustments, 2.0, "Changes you made during games"),
        "talk" => (Attr::Leadership, 1.0, "Talks to your team on game day"),
        "word" | "said" => (Attr::Leadership, 0.5, "Talks to your team on game day"),
        _ => return None,
    })
}

/// You did something and it worked (`Game::call`).
pub fn after_call(g: &mut Game, cmd: &str, args: &Value) {
    let Some(w) = g.world.as_mut().filter(|w| w.career.is_some()) else { return };
    if cmd == "live_answer" {
        let kind = args.get("kind").and_then(Value::as_str).unwrap_or("staff");
        if let Some((a, size, what)) = sideline(kind, args) {
            growth::part(w, a, what, size);
        }
        return;
    }
    if let Some(&(_, a, size, what)) = WORK.iter().find(|x| x.0 == cmd) {
        growth::part(w, a, what, size);
    }
}
