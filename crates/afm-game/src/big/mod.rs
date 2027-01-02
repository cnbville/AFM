//! Big actions (sanity check lane A1, agreed 2026-12-01): every command
//! that makes a move in the world (a cut, a release, a tag, a trade, a
//! signing, a hire or a firing, an offer made or pulled, a visit called
//! off and the like) is in one table. Sent without `confirmed`, the game
//! refuses it and answers with its consequence: what happens, to whom,
//! what it costs and whether it can be taken back. The screens' `api()`
//! shows that one dialog and sends the command again with `confirmed`.
//!
//! A move in the world gets no undo, as in real life: the confirm carries
//! the consequence instead. Your own lists (a board's order, a player
//! taken off your list) change nothing in the world and get an undo on
//! the toast (`undo`).
//!
//! The watch (`print`) keeps the table whole: in debug builds and tests,
//! a command that changes a roster, a staff, a contract or an offer
//! without being in the table panics with its name, so a new move can't
//! slip in without its confirm. Commands that play days or load a world
//! (`TIME`) move everything and are left alone (one still asks before it
//! plays past something it would skip: `TIME_ASKS`, the live game's
//! "Finish the day", lane T5), and so is the talk card
//! that lands a move you already confirmed (`CONFIRMS`). A table command
//! whose arguments ask nothing (a meeting's answer that isn't final) is
//! held to its word: it may change none of the four.
//!
//! A plan that lands later (a waiver claim, an option, an answer to an
//! offer sheet, the cut to 53, a squad player left open, a supplemental
//! bid, an NIL number or promise) is in the table too (lane L6): it asks
//! the day you file it, with the day and hour it lands, as a front office
//! signs off when it files. Its move is made later, inside a command that
//! plays days, so the watch can't see it land; the row is what holds it.

pub mod print;
mod said;
pub mod undo;

#[cfg(test)]
mod tests;

use afm_engine::world::World;
use serde_json::{Value, json};

pub use said::Said;
pub(crate) use said::at;

/// What a big command changes: the watch's four parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Roster,
    Staff,
    Contract,
    Offer,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Roster, Kind::Staff, Kind::Contract, Kind::Offer];

    pub fn key(self) -> &'static str {
        match self {
            Kind::Roster => "roster",
            Kind::Staff => "staff",
            Kind::Contract => "contract",
            Kind::Offer => "offer",
        }
    }
}

/// One big command: its name, what it changes, and its consequence for
/// these arguments (None when they make no move, as a trade call turned
/// down or a talk's answer that moves nothing).
pub struct Big {
    pub cmd: &'static str,
    pub kind: Kind,
    pub said: fn(&World, &Value) -> Option<Said>,
}

const fn big(cmd: &'static str, kind: Kind, said: fn(&World, &Value) -> Option<Said>) -> Big {
    Big { cmd, kind, said }
}

/// Every big command in the game.
pub const TABLE: &[Big] = &[
    // The college desk: offers, pulls, visits called off, cuts and
    // scholarships.
    big("recruit_offer", Kind::Offer, said::recruit_offer),
    big("recruit_offer_many", Kind::Offer, said::recruit_offer_many),
    big("camp_offer", Kind::Offer, said::recruit_offer),
    big("recruit_force", Kind::Offer, said::recruit_force),
    big("coach_spot", Kind::Offer, said::coach_spot),
    big("recruit_pull", Kind::Offer, said::recruit_pull),
    big("recruit_pull_many", Kind::Offer, said::recruit_pull_many),
    big("recruit_reset", Kind::Offer, said::recruit_reset),
    big("chain_sign", Kind::Offer, said::chain_sign),
    big("chain_sign_all", Kind::Offer, said::chain_sign_all),
    big("visit_cancel", Kind::Offer, said::visit_cancel),
    big("portal_offer", Kind::Offer, said::portal_offer),
    big("portal_force", Kind::Offer, said::portal_force),
    big("portal_pull", Kind::Offer, said::portal_pull),
    big("portal_visit_cancel", Kind::Offer, said::portal_visit_cancel),
    big("college_cut", Kind::Roster, said::college_cut),
    // The portal's opening day (J8): a talk moved, a man let go.
    big("portal_day_see", Kind::Roster, said::portal_day_see),
    big("portal_day_go", Kind::Roster, said::portal_day_go),
    big("calm_leavers", Kind::Roster, said::calm_leavers),
    big("college_scholarship", Kind::Contract, said::college_scholarship),
    big("tryout_keep", Kind::Roster, said::tryout_keep),
    big("redshirt_set", Kind::Roster, said::redshirt_set),
    big("hs_pitch", Kind::Offer, said::hs_pitch),
    big("eval_athlete", Kind::Roster, said::eval_athlete),
    big("l7_outside_sign", Kind::Roster, said::outside_sign),
    // The NFL desk: deals, tags, tenders, releases, trades and the squad.
    big("fo_offer", Kind::Contract, said::fo_offer),
    big("fo_tag", Kind::Contract, said::fo_tag),
    big("fo_tender", Kind::Contract, said::fo_tender),
    big("fo_rescind", Kind::Contract, said::fo_rescind),
    big("fo_restructure", Kind::Contract, said::fo_restructure),
    big("pay_cut_ask", Kind::Contract, said::pay_cut_ask),
    big("fo_release", Kind::Roster, said::fo_release),
    big("fo_trade_propose", Kind::Roster, said::fo_trade_propose),
    big("fo_trade_backout", Kind::Roster, said::fo_trade_backout),
    big("fo_call", Kind::Roster, said::fo_call),
    big("tf_counter", Kind::Offer, said::tf_counter),
    big("tf_accept", Kind::Roster, said::tf_accept),
    big("tf_revised", Kind::Roster, said::tf_revised),
    big("tf_dump", Kind::Roster, said::tf_dump),
    big("tf_night", Kind::Roster, said::tf_night),
    big("fo_sign_squad", Kind::Roster, said::fo_sign_squad),
    big("fo_sign_up", Kind::Roster, said::fo_sign_up),
    big("fo_to_squad", Kind::Roster, said::fo_to_squad),
    big("ir_place", Kind::Roster, said::ir_place),
    big("ir_back", Kind::Roster, said::ir_back),
    // The draft rooms.
    big("draft_pick", Kind::Roster, said::draft_pick),
    big("draft_auto", Kind::Roster, said::draft_auto),
    big("draft_accept", Kind::Roster, said::draft_accept),
    big("draft_trade_up", Kind::Roster, said::draft_trade_up),
    big("draft_rush", Kind::Roster, said::draft_rush),
    big("cfl_pick", Kind::Roster, said::cfl_pick),
    big("cfl_auto", Kind::Roster, said::cfl_auto),
    big("cfl_offer", Kind::Roster, said::cfl_offer),
    // Your staff: hires, raises and your own job.
    big("people_reinstate", Kind::Roster, said::reinstate),
    big("people_captaincy_back", Kind::Roster, said::captaincy_back),
    big("people_offer", Kind::Staff, said::staff_offer),
    big("hiring_offer", Kind::Staff, said::staff_offer),
    big("people_raise", Kind::Contract, said::people_raise),
    big("people_junior_hire", Kind::Staff, said::junior_hire),
    big("people_junior_pick", Kind::Staff, said::junior_pick),
    big("people_hs_hire", Kind::Staff, said::hs_hire),
    big("people_hs_let_go", Kind::Staff, said::hs_let_go),
    big("eval_sign", Kind::Staff, said::eval_sign),
    big("eval_hire", Kind::Staff, said::eval_hire),
    big("eval_let_go", Kind::Staff, said::eval_let_go),
    big("eval_review_close", Kind::Staff, said::eval_review_close),
    big("market_accept", Kind::Staff, said::market_accept),
    big("market_decline", Kind::Staff, said::market_decline),
    big("your_deal_sign", Kind::Staff, said::your_deal_sign),
    big("your_deal_leave", Kind::Staff, said::your_deal_leave),
    big("your_deal_ask", Kind::Staff, said::your_deal_ask),
    big("your_deal_finish", Kind::Staff, said::your_deal_finish),
    big("your_agent_drop", Kind::Staff, said::your_agent_drop),
    big("career_resign", Kind::Staff, said::career_resign),
    big("career_retire", Kind::Staff, said::career_retire),
    big("career_road", Kind::Staff, said::career_road),
    big("compliance_back", Kind::Staff, said::compliance_back),
    // Plans that land later: filed today, made on a day of their own (the
    // wire's close, a deadline, the cutdown, Tuesday's moves, the
    // supplemental draft, 1 July's NIL payday, a recruit's signing). They
    // ask when filed, as a front office signs off then; a plan that keeps
    // things as they are asks nothing (`said`, "Plans that land later").
    big("fo_claim", Kind::Roster, said::fo_claim),
    big("fo_option", Kind::Contract, said::fo_option),
    big("fo_sheet", Kind::Contract, said::fo_sheet),
    big("fo_plan", Kind::Roster, said::fo_plan),
    big("fo_protect", Kind::Roster, said::fo_protect),
    big("plan_cut", Kind::Roster, said::plan_cut),
    big("plan_release", Kind::Staff, said::plan_release),
    big("supp_bid", Kind::Roster, said::supp_bid),
    big("recruit_promise", Kind::Offer, said::recruit_promise),
    // A day on his offer: set, moved back unasked, taken off.
    big("recruit_date_set", Kind::Offer, said::recruit_date_set),
    big("recruit_date_more", Kind::Offer, said::recruit_date_more),
    big("recruit_date_off", Kind::Offer, said::recruit_date_off),
    big("nil_set", Kind::Contract, said::nil_set),
    big("nil_quiet", Kind::Contract, said::nil_quiet),
    big("nil_usual", Kind::Contract, said::nil_usual),
    big("nil_clear", Kind::Contract, said::nil_clear),
    big("nil_term", Kind::Contract, said::nil_term),
    // A meeting's answer that can't be undone: letting a coach go, a
    // ruling on a player, a signee let out, a job taken (the talks'
    // own list, `folk::finals`, and the picks marked final).
    big("people_answer", Kind::Roster, said::people_answer),
];

/// Commands that play days, build, open or load a world, or start a
/// career, a game or the draft's clock: everything in the world moves
/// under them, so the watch leaves them alone. The moves inside them were
/// yours to set before, each asked when you filed it (a cutdown plan, a
/// waiver claim, a match on an offer sheet: the table's plans), or are
/// the world's own.
pub const TIME: &[&str] = &[
    "continue",
    "day",
    "finish_day",
    "holiday",
    "play_on",
    "build_world",
    "build_world_file",
    "open_world",
    "load",
    "import_world",
    "download_world",
    "job",
    "job_stop",
    "start_career",
    "start_career_seat",
    "sandbox_jump",
    "draft_go",
    "draft_timeout",
    "gameday_now",
    "gameday_kickoff",
    "live_answer",
    "live_take",
    "live_staff",
];

/// What a step of the clock asks before it plays: its words, or None when
/// it skips nothing and plays at once.
pub type TimeAsk = fn(&World, &Value) -> Option<Said>;

/// The commands that play time and still ask first (lane T5 of the seed
/// 402 sanity check): the live game's "Finish the day" names what the rest
/// of the day skips (the postgame press conference, a meeting of tonight,
/// a letter due today) and what each costs, before it plays. Each is in
/// `TIME` too, so the watch leaves what the day moves alone. Its words
/// are None when nothing lapses: it plays at once.
pub const TIME_ASKS: &[(&str, TimeAsk)] = &[("finish_day", said::finish_day)];

/// The commands that ask first only when your staff have a word on the
/// man (hands-on lane J17): a visit or your own time on a recruit who
/// can't sign with you as things stand. They move nothing the watch reads,
/// so it watches them as before; with nothing to say they play at once.
/// An NIL promise is a plan of its own and asks every time (the table),
/// with your staff's word in it. A new position on a man's practice plan
/// asks when it goes back on your word to him.
pub const HEEDS: &[(&str, TimeAsk)] = &[
    ("visit_set", said::visit_set),
    ("recruit_priority", said::recruit_priority),
    ("talk_asking_hand", said::asking_hand),
    ("practice_plan", said::plan_move),
];

/// The confirms that land a move asked about on a card of their own (a
/// talk's action or final answer, `live_talk`), and your Yes to a coach's
/// text message, which names every condition itself
/// (`lane_frontoffice::errands`).
pub const CONFIRMS: &[&str] = &["talk_confirm", "errand_answer"];

/// The table's row for a command.
pub fn of(cmd: &str) -> Option<&'static Big> {
    TABLE.iter().find(|b| b.cmd == cmd)
}

/// Whether the call carries your yes.
pub fn confirmed(args: &Value) -> bool {
    args.get("confirmed").and_then(Value::as_bool) == Some(true)
}

/// The consequence of a big command with these arguments, or None when it
/// makes no move (or there is no world, where it fails on its own).
pub fn consequence(w: &World, cmd: &str, args: &Value) -> Option<(&'static Big, Said)> {
    let b = of(cmd)?;
    (b.said)(w, args).map(|mut s| {
        s.word = word(w, cmd, args);
        (b, s)
    })
}

/// The promises a big command would break (custom promises PW1, section
/// 5): the move it makes read as a cut, a trade, a signing at a man's
/// position, a coach let go or a job taken, and every open promise at
/// your seat it goes against, built kinds and promises of parts alike.
pub fn word(w: &World, cmd: &str, args: &Value) -> Vec<String> {
    use afm_engine::world::folk::parts::warn::{self, Act};
    use afm_engine::world::folk::scene::Kind as Meet;
    use afm_engine::world::front_office::your_deal as deal;
    let num = |k: &str| args.get(k).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())));
    let id = num("id").map(|x| x as u32);
    let acts: Vec<Act> = match cmd {
        "college_cut" | "fo_release" | "fo_to_squad" | "plan_cut" => id.map(Act::Cut).into_iter().collect(),
        // Plans that land later (UI lane L6) warn when you file them: a cut
        // at the cutdown, a waiver claim and a supplemental bid if they land.
        "fo_plan" => said::plan_cuts(w, args)
            .map_or(Vec::new(), |(_, men)| men.into_iter().map(|(id, _)| Act::Cut(id)).collect()),
        "plan_release" => num("coach").map(|c| Act::Fire(c as usize)).into_iter().collect(),
        "fo_claim" if args.get("on").and_then(Value::as_bool) == Some(true) => id.map(Act::Sign).into_iter().collect(),
        "supp_bid" if num("round").is_some_and(|r| r > 0) => id.map(Act::Sign).into_iter().collect(),
        "tf_dump" | "tf_night" => id.map(Act::Trade).into_iter().collect(),
        "fo_trade_propose" => args
            .get("give_players")
            .and_then(Value::as_array)
            .map_or(Vec::new(), |v| v.iter().filter_map(Value::as_u64).map(|x| Act::Trade(x as u32)).collect()),
        "fo_call" => num("k")
            .and_then(|k| w.front_office.trades.calls.get(k as usize))
            .map(|c| Act::Trade(c.player))
            .into_iter()
            .collect(),
        "tf_accept" | "tf_revised" => {
            w.front_office.trades.shop.as_ref().map(|s| Act::Trade(s.player)).into_iter().collect()
        }
        "recruit_offer" | "recruit_force" | "coach_spot" | "camp_offer" | "portal_offer" | "portal_force"
        | "fo_offer" | "fo_sign_squad" | "draft_pick" | "cfl_pick" | "l7_outside_sign" => {
            id.map(Act::Sign).into_iter().collect()
        }
        "chain_sign" => id
            .filter(|i| w.front_office.chain.recs.iter().any(|r| r.id == *i && !r.pull))
            .map(Act::Sign)
            .into_iter()
            .collect(),
        "practice_plan" => id.zip(said::new_spot(w, args)).map(|(i, to)| Act::Move(i, to)).into_iter().collect(),
        "market_accept" | "career_resign" | "career_retire" => vec![Act::Leave],
        // An interim's offer is the job itself: turned down, you're gone.
        "your_deal_leave" if deal::table(w, deal::Which::Home).is_some_and(|t| t.why == deal::Why::Tag) => {
            vec![Act::Leave]
        }
        "people_answer" => {
            let (sid, code) = (num("id").unwrap_or(0) as u32, num("code").unwrap_or(0) as u32);
            w.folk
                .scenes
                .iter()
                .find(|s| s.id == sid && !s.done)
                .filter(|s| matches!((s.kind, code), (Meet::Firing, 70..=72) | (Meet::Holdover, 22)))
                .map(|s| Act::Fire(s.a as usize))
                .into_iter()
                .collect()
        }
        _ => Vec::new(),
    };
    let mut out: Vec<String> = Vec::new();
    // A quiet NIL cut names every promise he holds (summer start, section
    // 9, item 6).
    if cmd == "nil_quiet"
        && let Some(id) = id
        && (args.get("amount").is_some()
            || args.get("coll").is_some()
            || afm_engine::world::front_office::quiet_cut::of(w, id).is_none())
    {
        out.extend(warn::pay_cut(w, id));
    }
    // So does a pay cut put to him from a contract menu.
    if cmd == "pay_cut_ask"
        && let Some(id) = id
    {
        out.extend(warn::pay_cut(w, id));
    }
    for a in acts {
        for line in warn::breaks(w, a) {
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

/// The gate before every command: a big command without `confirmed` is
/// refused with its consequence, as JSON the screens read (`api()`), and
/// so is a command that plays time past something it would skip
/// (`TIME_ASKS`) and one your staff have a word on first (`HEEDS`).
pub fn gate(w: Option<&World>, cmd: &str, args: &Value) -> Option<String> {
    if confirmed(args) {
        return None;
    }
    let w = w?;
    if let Some((c, ask)) = TIME_ASKS.iter().find(|(c, _)| *c == cmd) {
        return ask(w, args).map(|s| asked(c, "time", &s));
    }
    if let Some((c, ask)) = HEEDS.iter().find(|(c, _)| *c == cmd) {
        return ask(w, args).map(|s| asked(c, "heed", &s));
    }
    let (b, s) = consequence(w, cmd, args)?;
    Some(refusal(b, &s))
}

/// The refusal: `{"confirm": {...}}`, the one dialog's words.
pub fn refusal(b: &Big, s: &Said) -> String {
    asked(b.cmd, b.kind.key(), s)
}

/// The one dialog's words for a command, with what it changes ("roster",
/// "staff", "contract", "offer", or "time" for a step of the clock).
pub(crate) fn asked(cmd: &str, kind: &str, s: &Said) -> String {
    json!({ "confirm": {
        "cmd": cmd,
        "kind": kind,
        "title": s.title,
        "what": s.what,
        "cost": s.cost,
        "back": s.back,
        "ok": s.ok,
        "word": s.word,
    } })
    .to_string()
}

/// Whether the watch runs: on in debug builds and tests, off in the app;
/// `AFM_WATCH_BIG=1` turns it on anywhere and `0` off.
pub fn watching() -> bool {
    match std::env::var("AFM_WATCH_BIG").ok().as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => cfg!(debug_assertions),
    }
}

/// The world's prints before a command the watch reads, or None for the
/// commands it leaves alone: those that play days and the confirmed card,
/// a table command whose arguments make a move (it asked first), and a
/// typed line's final reading landed from its own card. A table command
/// whose arguments make no move (a trade call turned down, a meeting's
/// answer that isn't final) is watched, so its "no move" holds.
pub fn before(w: Option<&World>, cmd: &str, args: &Value) -> Option<print::Print> {
    if TIME.contains(&cmd) || CONFIRMS.contains(&cmd) {
        return None;
    }
    let w = w?;
    if of(cmd).is_some_and(|b| (b.said)(w, args).is_some()) || final_reading(w, cmd, args) {
        return None;
    }
    Some(print::of(w))
}

/// A typed line in a meeting that read as an answer that can't be undone
/// comes back unsure, on a card with that one reading, and lands only when
/// you pick it there (`people_say` with `ticket` and `pick`): that card is
/// its question, as the talk card is a talk's (`live_talk/say`).
fn final_reading(w: &World, cmd: &str, args: &Value) -> bool {
    cmd == "people_say"
        && args.get("pick").and_then(Value::as_u64).is_some_and(|code| {
            said::people_answer(w, &json!({ "id": args.get("id").cloned().unwrap_or(Value::Null), "code": code }))
                .is_some()
        })
}

/// After the command: a roster, staff, contract or offer it changed
/// without asking is a move nobody was asked about.
pub fn after(w: Option<&World>, cmd: &str, was: print::Print) {
    let Some(w) = w else { return };
    let Some(k) = was.changed(&print::of(w)) else { return };
    if of(cmd).is_some() {
        panic!(
            "`{cmd}` changed a {} on arguments its row says make no move: give them their consequence in big/said.rs (sanity check lane A1).",
            k.key()
        );
    }
    panic!(
        "`{cmd}` changed a {} without asking first: give it a row in big::TABLE with its consequence (sanity check lane A1).",
        k.key()
    );
}
