//! What each big command does, in words (big actions, lane A1): what
//! happens, to whom, what it costs and whether it can be taken back. The
//! numbers are the ones the screens already show beside the move (the cap
//! sheet's dead money, the trainer's word on injured reserve, a cut's
//! cost), read from the same functions, so the confirm and the screen
//! never disagree. Wording is proposed, not confirmed.

use afm_engine::calendar::text::date_words;
use afm_engine::calendar::{Date, Moment, date_text};
use afm_engine::positions::Position;
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::deadlines::yours::{self, Ask};
use afm_engine::world::folk::persona::negotiate::contract::has_agent;
use afm_engine::world::folk::persona::negotiate::pay_cut::{self as cut, Whose};
use afm_engine::world::folk::{self, scene, talks};
use afm_engine::world::front_office::college::{self as fc, VisitKind};
use afm_engine::world::front_office::{
    deals, finder, market, nfl, redshirt, reserve, roster, walk_ons, your_deal as deal,
};
use afm_engine::world::pro::money as pro_money;
use afm_engine::world::pro::pay_cut as pro_cut;
use afm_engine::world::pro::{self, Status, handshake};
use afm_engine::world::sandbox::Switch;
use afm_engine::world::scouting::{live, own};
use afm_engine::world::{Stage, World};
use serde_json::Value;

/// One confirm's words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    /// The question: "Cut Jake Moore?"
    pub title: String,
    /// What happens, to whom.
    pub what: String,
    /// What it costs (money, a pick, trust), or empty.
    pub cost: String,
    /// Whether it can be taken back.
    pub back: String,
    /// The button's words.
    pub ok: String,
    /// The promises it would break, each in words (custom promises PW1,
    /// `folk::parts::warn`): "It breaks your word to Marcus Hill: ...".
    pub word: Vec<String>,
}

fn said(title: String, what: impl Into<String>, cost: impl Into<String>, back: &str, ok: &str) -> Option<Said> {
    Some(Said { title, what: what.into(), cost: cost.into(), back: back.into(), ok: ok.into(), word: Vec::new() })
}

const FINAL: &str = "It can't be taken back.";

fn num(a: &Value, k: &str) -> Option<u64> {
    a.get(k).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
}

fn id(a: &Value) -> Option<u32> {
    num(a, "id").map(|v| v as u32)
}

fn flag(a: &Value, k: &str) -> bool {
    a.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn ids(a: &Value) -> Vec<u32> {
    a.get("ids")
        .and_then(Value::as_array)
        .map_or(Vec::new(), |v| v.iter().filter_map(Value::as_u64).map(|x| x as u32).collect())
}

/// A player's name, or "him" when the id names nobody (the command then
/// says why on its own).
fn name(w: &World, id: Option<u32>) -> String {
    id.and_then(|id| folk::person(w, id)).map_or_else(|| "him".into(), |i| w.people[i].name.clone())
}

fn coach(w: &World, c: Option<u64>) -> String {
    c.and_then(|c| w.coaches.get(c as usize)).map_or_else(|| "him".into(), |c| c.name.clone())
}

fn club(w: &World, t: Option<u64>) -> String {
    t.and_then(|t| w.nfl.get(t as usize)).map_or_else(|| "other club".into(), |c| c.name.to_string())
}

/// Money in the screens' words: $1.2M, $350K.
fn money(v: f64) -> String {
    afm_engine::numbers::money(v)
}

fn noun(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// What your college offers a recruit: a scholarship, or a roster place where
/// the school gives none.
fn offer_word(w: &World) -> &'static str {
    w.seat_college().map_or("scholarship", |j| fc::offer_word(w, j))
}

// --- The college desk ------------------------------------------------------------------------

pub fn recruit_offer(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Offer {} a {}?", name(w, id(a)), offer_word(w)),
        "The offer goes out today. He and his family hear it, and so do the schools after him.",
        [short(w, id(a)), id(a).and_then(|id| again(w, id))].into_iter().flatten().collect::<Vec<_>>().join(" "),
        "You can pull it later, but a pulled offer costs you with him and his high school coach.",
        "Offer him",
    )
}

/// What an offer to him says about your dates when the last one took his
/// place away not long ago (`deadlines::yours::again`).
fn again(w: &World, id: u32) -> Option<String> {
    let by = yours::again(w, id)?;
    Some(format!(
        "You told him his place was gone after {}. Offering him again tells everyone your dates can be waited out.",
        date_words(by)
    ))
}

/// A day on his offer (`docs/design/exploding-offers.md`): what is his
/// until then and what ends with it, how your staff sees it going, and
/// what a day that moves costs. A day that can't be set asks nothing: the
/// desk says why.
pub fn recruit_date_set(w: &World, a: &Value) -> Option<Said> {
    use crate::lane_frontoffice::dates::{ask_arg, day_arg};
    let id = id(a)?;
    let i = folk::person(w, id)?;
    let (by, ask) = (day_arg(a).ok()?, ask_arg(a).ok()?);
    let read = yours::preview(w, id, by, ask).ok()?;
    let day = date_words(by);
    let what = match ask {
        Ask::Place => format!(
            "He and his family hear it today. Your class holds his place until {day}, so no other yes takes it. Without his word by then your offer is gone, and his place goes to the next man."
        ),
        Ask::More { money, promise } => {
            let two = afm_engine::world::ncaa::two_pots(w.today);
            let up = money.map(|(s, c)| {
                let (s0, c0) = fc::numbers(w, id);
                format!(
                    "Your number goes up to {} today, from {}.",
                    nil_words(two, s.unwrap_or(0.0), c.unwrap_or(0.0)),
                    nil_words(two, s0.unwrap_or(0.0), c0.unwrap_or(0.0))
                )
            });
            let word = promise.map(|k| format!("You promise him {} today.", k.words(w.people[i].player.position)));
            let ups: Vec<String> = [up, word].into_iter().flatten().collect();
            let (good, off) = if ups.len() > 1 { ("Both are", "they are") } else { ("It is", "it is") };
            format!(
                "{} {good} good until {day}. Without his word by then {off} off the table, and your offer stands at what it was.",
                ups.join(" ")
            )
        }
    };
    let cost =
        [Some(format!("Your staff: {}", afm_engine::text::lower_first(&read.words))), read.cost, short(w, Some(id))]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
    said(
        format!("Give {} until {day}?", name(w, Some(id))),
        what,
        cost,
        "You can give him more time or take the day off again, but a date that moves is believed less the next time.",
        "Set the date",
    )
}

/// More time for him: nothing to ask when he asked for it himself.
pub fn recruit_date_more(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let to = crate::lane_frontoffice::dates::day_arg(a).ok()?;
    let x = yours::extend_rule(w, id).ok()?;
    if yours::waits(w, &x) || to <= x.by || to > yours::last_day(w) {
        return None;
    }
    said(
        format!("Give {} until {} instead?", name(w, Some(id)), date_words(to)),
        format!("Your date of {} moves back, and he has the days in between.", date_words(x.by)),
        "Nobody asked you to move it: people see that your dates can, so the next one you name weighs less.",
        "You can't move it forward again.",
        "Give him the time",
    )
}

/// Your day taken off his offer.
pub fn recruit_date_off(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let x = yours::open(w, id)?;
    let what = if x.is_extra() {
        format!("Your offer stands as it is, {} with it, and he can take his time.", yours::what(&x.ends))
    } else {
        "He can take his time again, and your class no longer holds his place for him.".to_string()
    };
    said(
        format!("Take the date off {}'s offer?", name(w, Some(id))),
        what,
        "You named a day and it meant nothing: the next one you name weighs less.",
        "You can set a new date later.",
        "Take it off",
    )
}

/// Your staff's word on a recruit who can't sign with you as things stand
/// (hands-on lane J17), or None.
fn short(w: &World, id: Option<u32>) -> Option<String> {
    let i = id.and_then(|id| folk::person(w, id))?;
    crate::lane_frontoffice::college::cant_sign(w, i)
}

/// What you give a recruit who can't sign with you as things stand: your
/// staff say so first, and nothing is asked for anyone else (hands-on lane
/// J17). `title` is the question, `what` what happens.
fn heed(w: &World, id: Option<u32>, title: String, what: &str, ok: &str) -> Option<Said> {
    let why = short(w, id)?;
    said(title, what, why, "You can change it later.", ok)
}

/// A visit set for a recruit under the academic line.
pub fn visit_set(w: &World, a: &Value) -> Option<Said> {
    let (k, _) = visit_words(a, None);
    heed(
        w,
        id(a),
        format!("Set {}'s {k}?", name(w, id(a))),
        "He and his family come on the date you picked, and your staff's time goes with it.",
        "Set it",
    )
}

/// Your own time on a recruit under the academic line (taking it back asks
/// nothing).
pub fn recruit_priority(w: &World, a: &Value) -> Option<Said> {
    if !a.get("on").and_then(Value::as_bool).unwrap_or(true) {
        return None;
    }
    heed(
        w,
        id(a),
        format!("Give {} your own time?", name(w, id(a))),
        "You recruit him yourself from today, and that time comes out of your week.",
        "Give it",
    )
}

/// Handing the small asks to your position coaches at once (screen gaps
/// 12-22, gap 8): who they are, and what it costs with each.
pub fn asking_hand(w: &World, _a: &Value) -> Option<Said> {
    let (who, _, n) = crate::lane_core::asking::hand_small_said(w)?;
    let s = if n == 1 { "" } else { "s" };
    said(
        format!("Hand {n} small ask{s} to your position coaches?"),
        format!("Your position coaches take them for you: {who}."),
        "What it does for each is his coach's: how good he is with people and how close the two are. A man who wants to hear it from you takes it as being left waiting: a little of his trust and his mood.",
        FINAL,
        "Hand them on",
    )
}

/// The new position a `practice_plan` call puts on his plan, when it isn't
/// there yet: None for the rest of his plan and for keeping him where he is.
pub fn new_spot(w: &World, a: &Value) -> Option<u8> {
    let (id, to) = (id(a)?, a.get("moving")?.as_str()?);
    let to = Position::ALL.iter().position(|p| p.name() == to)?;
    let now = w.people[folk::person(w, id)?].player.position as usize;
    let on = w.training.plan_of(id).moving.is_some_and(|m| m.0 as usize == to);
    (to != now && !on && w.may_plan(id)).then_some(to as u8)
}

/// A move to a new position on his practice plan that goes back on a
/// promise you gave him, or changes a plan you told him, and that he never
/// said yes to: the promises are named (`parts::warn`).
pub fn plan_move(w: &World, a: &Value) -> Option<Said> {
    let (man, to) = (id(a)?, new_spot(w, a)?);
    let word = super::word(w, "practice_plan", a);
    let plan = talks::spot_plan_against(w, man, to);
    if word.is_empty() && plan.is_none() {
        return None;
    }
    let who = name(w, Some(man));
    let cost = match (&plan, word.is_empty()) {
        (Some(p), _) => format!("You told him the plan was {p}. This changes it, and he counted on it."),
        (None, false) => "Once he has made the move, he judges your promise by where he plays.".into(),
        (None, true) => String::new(),
    };
    let spot = folk::claims::words::spot(Position::ALL[to as usize]);
    said(
        format!("Move {who} to {spot}?"),
        "He hasn't said yes to it. Ask him in a one-on-one first: if he agrees, the move goes back on nothing.",
        cost,
        "You can take the move off his plan until he has made it.",
        "Move him",
    )
    .map(|s| Said { word, ..s })
}

pub fn recruit_offer_many(w: &World, a: &Value) -> Option<Said> {
    let n = ids(a).len();
    if n == 1 {
        return recruit_offer(w, &serde_json::json!({ "id": ids(a)[0] }));
    }
    // Those of them your staff say can't sign as things stand (lane J17).
    let under: Vec<String> =
        ids(a).into_iter().filter(|&id| short(w, Some(id)).is_some()).map(|id| name(w, Some(id))).collect();
    let cost = match under.len() {
        0 => String::new(),
        1 => format!(
            "Your staff: {} is under the NCAA's academic line today. As things stand he can't sign with you.",
            under[0]
        ),
        k => format!(
            "Your staff: {k} of them are under the NCAA's academic line today ({}). As things stand they can't sign with you.",
            under.join(", ")
        ),
    };
    said(
        format!("Offer {} a {}?", noun(n, "recruit", "recruits"), offer_word(w)),
        "Each offer goes out today. The recruits and their families hear it, and so do the schools after them.",
        cost,
        "You can pull them later, but a pulled offer costs you with him and his high school coach.",
        "Offer them",
    )
}

/// Force Sign: his yes taken today past your staff's plan or a full class
/// (`fc::take_yes`), with where it puts the class and what has to give.
pub fn recruit_force(w: &World, a: &Value) -> Option<Said> {
    let i = folk::person(w, id(a)?)?;
    // Nothing to ask when he can't be taken: the command says why.
    if fc::force_block(w, id(a)?).is_some() {
        return None;
    }
    let r = fc::force_read(w, id(a)?)?;
    let pos = w.people[i].player.position.name();
    let signs = match fc::next_signing(w) {
        // Today's letters are the men's who had committed this morning.
        Some((d, _)) if d <= w.today => " He signs at the next signing period after today's.".to_string(),
        Some((d, _)) => {
            format!(" He signs when the next signing period opens, {}.", afm_engine::calendar::date_text(d))
        }
        None => String::new(),
    };
    let mut cost = if r.over > 0 {
        let of = if r.whole_roster { "players" } else { "scholarships" };
        format!(
            "The class goes {} over your staff's estimate of its places. No other commitment loses his place for him, so {} to leave or be cut before the {} season: the limit is {} {of}.",
            r.over,
            noun(r.opened, "man on the roster has", "men on the roster have"),
            r.season,
            r.limit,
        )
    } else if r.at > r.plan {
        format!(
            "He is commitment {} at {pos}, and your staff planned {} there. The class has places, so he takes one it planned for another position.",
            r.at, r.plan
        )
    } else {
        "The class has a place for him: nothing has to give.".to_string()
    };
    if let Some(s) = short(w, id(a)) {
        cost = format!("{cost} {s}");
    }
    said(
        format!("Force Sign {}?", name(w, id(a))),
        format!("He commits to you today and holds his place: your staff never tells him there is none.{signs}"),
        cost,
        "You can pull his offer later, but a broken commitment costs you with him, his family and his high school coach.",
        "Force Sign",
    )
}

/// Not Signed Yet's yes on the spot (`headhunter::on_the_spot`): one a
/// season, so it says which season it uses up.
pub fn coach_spot(w: &World, a: &Value) -> Option<Said> {
    // Nothing to ask when he can't be asked: the command says why.
    afm_engine::world::ten::headhunter::spot_open(w, id(a)?).ok()?;
    said(
        format!("Ask {} for a yes on the spot?", name(w, id(a))),
        "He says yes today, on the offer he has from you, whoever else is after him.",
        "Not Signed Yet gives you one of these a season.",
        "Once he says yes, your next one is a season away.",
        "Get his yes",
    )
}

/// Whether an offer you'd pull is the old staff's, free in your fresh start.
fn free(w: &World, id: u32) -> bool {
    w.front_office.college.board.iter().find(|t| t.id == id).is_some_and(|t| fc::free_pull(w, t))
}

/// The pull's words, as the screens had them (`pullWords`).
fn pull_words(free: bool, n: usize) -> (String, &'static str) {
    if free {
        (
            if n == 1 { "Pull the old staff's offer?".into() } else { format!("Pull {n} of the old staff's offers?") },
            "Your fresh start is on: a new staff resets the board it inherits, so it costs you nothing with the recruit, his family or his high school coach. A commitment goes with its offer.",
        )
    } else {
        (
            if n == 1 { "Pull the offer?".into() } else { format!("Pull {n} offers?") },
            "A committed recruit's commitment goes with it, and his high school coach remembers.",
        )
    }
}

pub fn recruit_pull(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    // A commitment your class has no place for (J16): pulling his offer is
    // telling him so.
    if !free(w, id) && afm_engine::world::front_office::class_places::over(w).contains(&id) {
        return said(
            format!("Tell {} there's no place for him?", name(w, Some(id))),
            "You call him and his family: the class has no place left for him, his commitment ends and he is free to sign elsewhere. Heard from you now, with time to find another school, it costs you half what it would on signing day with his family and his high school coach.",
            "",
            FINAL,
            "Tell him",
        );
    }
    let (title, what) = pull_words(free(w, id), 1);
    let title = title.replace("offer?", &format!("offer to {}?", name(w, Some(id))));
    // A day of yours still runs on it.
    let cost = yours::open(w, id).map_or(String::new(), |x| {
        format!(
            "You gave him until {}. Pulling it before then breaks your word, and your next dates are believed less.",
            date_words(x.by)
        )
    });
    said(title, what, cost, FINAL, "Pull it")
}

pub fn recruit_pull_many(w: &World, a: &Value) -> Option<Said> {
    let ids = ids(a);
    if ids.is_empty() {
        return None;
    }
    let (title, what) = pull_words(ids.iter().all(|&id| free(w, id)), ids.len());
    said(title, what, "", FINAL, if ids.len() == 1 { "Pull it" } else { "Pull them" })
}

pub fn recruit_reset(w: &World, a: &Value) -> Option<Said> {
    let keep = flag(a, "keep_commits");
    let out = fc::inherited_out(w);
    let commits = out.iter().filter(|x| x.1).count();
    let n = if keep { out.len() - commits } else { out.len() };
    let commit_words = if keep {
        "The commitments stay. ".to_string()
    } else if commits > 0 {
        format!(
            "{} with {}. ",
            noun(commits, "commitment goes", "commitments go"),
            if commits == 1 { "its offer" } else { "their offers" }
        )
    } else {
        String::new()
    };
    said(
        if n == 1 { "Pull the old staff's offer?".into() } else { format!("Pull the old staff's {n} offers?") },
        format!(
            "{commit_words}Your fresh start is on: a new staff resets the board, so it costs you nothing. They leave your board; Find recruits still has every one of them."
        ),
        "",
        FINAL,
        "Pull them",
    )
}

pub fn chain_sign(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let r = w.front_office.chain.recs.iter().find(|r| r.id == id)?;
    let who = name(w, Some(id));
    if r.pull {
        let (_, what) = pull_words(free(w, id), 1);
        said(format!("Sign off on pulling {who}'s offer?"), what, "", FINAL, "Pull it")
    } else {
        said(
            format!("Sign off on an offer to {who}?"),
            format!(
                "{} recommended him. The offer goes out today, and he and his family hear it.",
                coach(w, Some(r.coach as u64))
            ),
            short(w, Some(id)).unwrap_or_default(),
            "You can pull it later, but a pulled offer costs you with him and his high school coach.",
            "Offer him",
        )
    }
}

pub fn chain_sign_all(w: &World, _: &Value) -> Option<Said> {
    let today = w.today;
    let waiting: Vec<_> = w
        .front_office
        .chain
        .recs
        .iter()
        .filter(|r| r.answer == afm_engine::world::front_office::chain::Answer::Waiting && r.ready <= today)
        .collect();
    let pulls = waiting.iter().filter(|r| r.pull).count();
    let offers = waiting.len() - pulls;
    let what = match (offers, pulls) {
        (o, 0) => format!("{} go out today.", noun(o, "offer", "offers")),
        (0, p) => format!("{} pulled today.", noun(p, "offer is", "offers are")),
        (o, p) => format!("{} go out and {} pulled today.", noun(o, "offer", "offers"), noun(p, "is", "are")),
    };
    said(
        "Sign the whole list?".into(),
        what,
        "",
        "An offer can be pulled later, at a cost with the recruit; a pull can't be taken back.",
        "Sign them all",
    )
}

/// A visit you set: its kind's name and its day.
fn visit_words(a: &Value, set: Option<afm_engine::calendar::Date>) -> (String, String) {
    let kind = a.get("kind").and_then(Value::as_str).and_then(VisitKind::from_key);
    let k = kind.map_or("visit".to_string(), |k| afm_engine::text::lower(k.name()));
    (k, set.map_or(String::new(), |d| format!(" on {}", afm_engine::calendar::date_words(d))))
}

pub fn visit_cancel(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let kind = a.get("kind").and_then(Value::as_str).and_then(VisitKind::from_key);
    let set = w.front_office.college.visits.iter().find(|v| v.id == id && Some(v.kind) == kind).map(|v| v.date);
    let (k, on) = visit_words(a, set);
    said(
        format!("Call off {}'s {k}?", name(w, Some(id))),
        format!("The {k}{on} is off, and he and his family hear it today."),
        "",
        "To see him again you set a new one, if the calendar still allows it.",
        "Call it off",
    )
}

pub fn portal_offer(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Offer {} a spot?", name(w, id(a))),
        "The offer goes out today. He hears it, and so does every school after him.",
        "",
        "You can pull it later, but a pulled offer costs you with him.",
        "Offer him",
    )
}

/// Force Sign for a transfer (`portal::take_yes`): his yes taken today past
/// a full roster, with what has to give before the season.
pub fn portal_force(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::front_office::portal;
    // Nothing to ask when he can't be taken: the command says why.
    if portal::force_block(w, id(a)?).is_some() {
        return None;
    }
    let cost = match portal::your_room(w) {
        Some((n, limit)) if n >= limit => {
            let over = n + 1 - limit;
            format!(
                "Your roster for next season goes to {} of {limit}. Nobody loses his place for him today, so {} to leave or be cut before the first game.",
                n + 1,
                noun(over, "man has", "men have"),
            )
        }
        _ => "Your roster has a place for him: nothing has to give.".to_string(),
    };
    said(
        format!("Force Sign {}?", name(w, id(a))),
        "He says yes to you today and signs tonight.",
        cost,
        "Once he signs he is on your roster, and letting him go is a cut.",
        "Force Sign",
    )
}

pub fn portal_pull(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Pull your offer to {}?", name(w, id(a))),
        "He hears it today. If he committed to you, his commitment goes with it.",
        "",
        FINAL,
        "Pull it",
    )
}

pub fn portal_visit_cancel(w: &World, a: &Value) -> Option<Said> {
    let (k, _) = visit_words(a, None);
    said(
        format!("Call off {}'s {k}?", name(w, id(a))),
        format!("The {k} is off, and he hears it today."),
        "",
        "To see him again you set a new one, if the calendar still allows it.",
        "Call it off",
    )
}

pub fn college_cut(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = fc::cut_words(w, id).unwrap_or_else(|_| "He's off your roster today.".into());
    said(format!("Cut {}?", name(w, Some(id))), what, "", FINAL, "Cut him")
}

/// Seeing a man today asks only when his hour is another man's: that man's
/// talk moves to a later day (the portal's opening day, J8).
pub fn portal_day_see(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let how = afm_engine::world::portal_day::seeing(w, id).ok()?;
    let other = how.bumps?;
    let when = afm_engine::world::portal_day::talk_day(w, id)?;
    said(
        format!("See {} today?", name(w, Some(id))),
        format!(
            "He takes the {} hour. {}'s talk moves to {}.",
            afm_engine::calendar::zone::clock(how.at),
            name(w, Some(other)),
            afm_engine::calendar::date_text(when)
        ),
        "Your six hours today are all held.",
        "You can move either man back the same way.",
        "See him today",
    )
}

/// Letting a man go: no talk, and he decides tomorrow.
pub fn portal_day_go(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let who = name(w, Some(id));
    said(
        format!("Let {who} go?"),
        "You won't hold his talk. He decides tomorrow morning, and nothing you could have said will reach him.",
        if afm_engine::world::folk::calm::waits(w) {
            ""
        } else {
            "He asked for your time and had none of it: a little of his trust."
        },
        "It can't be taken back.",
        "Let him go",
    )
}

/// The page of the men who may leave: it asks when you let a man go.
pub fn calm_leavers(w: &World, a: &Value) -> Option<Said> {
    let go: Vec<String> = a
        .get("go")
        .and_then(Value::as_array)?
        .iter()
        .filter_map(Value::as_u64)
        .map(|x| name(w, Some(x as u32)))
        .collect();
    let (who, him) = match go.len() {
        0 => return None,
        1 => (go[0].clone(), "He decides"),
        n => (format!("{n} men"), "They decide"),
    };
    said(
        format!("Let {who} go?"),
        format!(
            "Nobody holds the talk: {}. {him} tomorrow morning, and nothing you could have said will be heard.",
            go.join(", ")
        ),
        "",
        "It can't be taken back.",
        if go.len() == 1 { "Let him go" } else { "Let them go" },
    )
}

pub fn college_scholarship(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = walk_ons::scholarship_words(w, id).unwrap_or_else(|_| "He goes on scholarship today.".into());
    said(format!("Put {} on scholarship?", name(w, Some(id))), what, "", FINAL, "Put him on scholarship")
}

pub fn tryout_keep(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Keep {} as a walk-on?", name(w, id(a))),
        "He joins your roster today as a walk-on.",
        "",
        "Letting him go later is a cut.",
        "Keep him",
    )
}

pub fn redshirt_set(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let on = a.get("on").and_then(Value::as_bool).unwrap_or(true);
    let who = name(w, Some(id));
    let r = redshirt::read(w, id).ok();
    let (games, free) = r.as_ref().map_or((0, 0), |r| (r.games, r.free));
    let what = if on {
        let played = if games > 0 {
            format!("He has played {}. ", noun(games as usize, "game", "games"))
        } else {
            String::new()
        };
        format!(
            "{played}{}",
            if free > 0 {
                format!("He can play {free} games in all and keep the year.")
            } else {
                "Any game now costs him the year.".to_string()
            }
        )
    } else if free > 0 {
        format!("{free} games or fewer and he still keeps his redshirt year; one more costs it.")
    } else {
        "His first game costs his redshirt year.".to_string()
    };
    if on {
        said(format!("Redshirt {who}?"), what, "", "You can play him later, on the same rule.", "Redshirt him")
    } else {
        said(format!("Play {who}?"), what, "", "Once the year is spent it can't be taken back.", "Play him")
    }
}

pub fn hs_pitch(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Talk to {}'s family about your school?", name(w, id(a))),
        "They decide by the June transfer season.",
        "Most state associations bar recruiting. In Texas an athletic transfer sits out a year. If it comes out, your school forfeits the games he played and you are suspended for a year.",
        "What you said can't be unsaid.",
        "Make the pitch",
    )
}

pub fn eval_athlete(w: &World, a: &Value) -> Option<Said> {
    let key = num(a, "key")?;
    let who = own::athletes(w).into_iter().find(|x| x.key == key);
    let (n, sport) = who.map_or(("him".to_string(), "his sport".to_string()), |x| {
        (x.name.clone(), afm_engine::text::lower(own::SPORTS[x.sport].0))
    });
    said(
        format!("Ask {n} to come out for football?"),
        format!("If he says yes, he joins your roster today and plays less {sport}."),
        "",
        "You ask each athlete once a year.",
        "Ask him",
    )
}

pub fn outside_sign(w: &World, a: &Value) -> Option<Said> {
    let key = num(a, "key")?;
    let n = afm_engine::world::scouting::outside::list(w)
        .into_iter()
        .find(|x| x.key == key)
        .map_or_else(|| "him".to_string(), |x| x.name);
    let club = w.seat.and_then(|s| s.nfl_team).is_some();
    said(
        format!("Sign {n}?"),
        if club {
            "He signs to your practice squad today."
        } else {
            "He signs with you today and joins your roster as a freshman."
        },
        "",
        "Letting him go later is a release.",
        "Sign him",
    )
}

// --- The NFL desk -----------------------------------------------------------------------------

fn pro_index(w: &World, a: &Value) -> Option<usize> {
    id(a).and_then(|id| folk::person(w, id)).filter(|&i| w.people[i].stage == Stage::Pro)
}

pub fn fo_offer(w: &World, a: &Value) -> Option<Said> {
    let who = name(w, id(a));
    let years = num(a, "years");
    let total = a.get("total").and_then(Value::as_f64);
    let cost = match (years, total) {
        (Some(y), Some(t)) => {
            format!("{} over {}, on your cap from the day he signs.", money(t), noun(y as usize, "year", "years"))
        }
        _ => "His money goes on your cap from the day he signs.".into(),
    };
    said(
        format!("Make {who} this offer?"),
        "If he says yes, he signs today on these terms.",
        cost,
        "A signed deal can't be taken back: cutting him later leaves dead money.",
        "Make the offer",
    )
}

pub fn fo_tag(w: &World, a: &Value) -> Option<Said> {
    let what = a.get("kind").and_then(Value::as_str).unwrap_or("franchise");
    let i = pro_index(w, a);
    let price = i.map(|i| nfl::tag_prices(w, i)).map(|(f, e, t)| match what {
        "exclusive" => e,
        "transition" => t,
        _ => f,
    });
    let tag = if what == "exclusive" { "exclusive franchise".to_string() } else { what.to_string() };
    said(
        format!("Put the {tag} tag on {}?", name(w, id(a))),
        match what {
            "transition" => {
                "He's yours for one more year at the tag's price. Another club can sign him to an offer sheet; you get the right to match it, and no picks if you don't."
            }
            "exclusive" => "He's yours for one more year at the tag's price, and no other club can talk to him.",
            _ => {
                "He's yours for one more year at the tag's price. Another club can sign him to an offer sheet; you can match it or take two first-round picks."
            }
        },
        price.map_or(String::new(), |p| format!("About {} on this year's cap, in full.", money(p))),
        "You can rescind it: before the new league year it's withdrawn; after, he's a free agent.",
        "Tag him",
    )
}

pub fn fo_tender(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::pro::money::{self as pm, Tender};
    let level = a.get("level").and_then(Value::as_str).unwrap_or("original");
    let who = name(w, id(a));
    let c = pro_index(w, a).and_then(|i| w.people[i].pro.as_deref());
    let year = w.year;
    let own = c.and_then(|c| c.contract.as_ref()).map_or(0.0, |k| k.cap_hit(year - 1));
    let erfa = level == "erfa" || c.is_some_and(|c| c.accrued < 3);
    let (price, what) = if erfa {
        (
            c.map(|c| pm::minimum(year, c.credited)),
            "An exclusive-rights tender: he can't talk to other clubs, and he's yours for one more year.",
        )
    } else {
        let tend = match level {
            "first" => Tender::First,
            "second" => Tender::Second,
            "original" if c.is_some_and(|c| c.draft.is_some()) => Tender::Original,
            _ => Tender::RightOfFirstRefusal,
        };
        (
            Some(pm::tender_price(year, tend).max(own * 1.1)),
            match tend {
                Tender::First => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it or take its first-round pick."
                }
                Tender::Second => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it or take its second-round pick."
                }
                Tender::Original => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it or take a pick in the round he was drafted."
                }
                _ => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it, and if you don't you get nothing."
                }
            },
        )
    };
    said(
        format!("Tender {who}?"),
        what,
        price.map_or(String::new(), |p| format!("{} on your cap the moment it's placed.", money(p))),
        "You can rescind it: before the new league year it's withdrawn; after, he's a free agent.",
        "Tender him",
    )
}

pub fn fo_rescind(w: &World, a: &Value) -> Option<Said> {
    let before = w.today < w.dates.league_year.date;
    said(
        format!("Rescind {}'s tag or tender?", name(w, id(a))),
        if before {
            "It's withdrawn today, before the new league year opens."
        } else {
            "He's off your roster today: an unrestricted free agent any club can sign."
        },
        "",
        FINAL,
        "Rescind it",
    )
}

pub fn fo_restructure(w: &World, a: &Value) -> Option<Said> {
    let voids = num(a, "voids").unwrap_or(0);
    said(
        format!("Restructure {}'s deal?", name(w, id(a))),
        format!(
            "His base salary above the minimum becomes a signing bonus spread over the years left{}.",
            if voids > 0 { format!(" and {} void years", voids) } else { String::new() }
        ),
        "Room on this year's cap; more on later caps.",
        FINAL,
        "Restructure",
    )
}

/// A pay cut put to him from a contract menu: who hears it, and what his
/// yes does to your cap or your money.
pub fn pay_cut_ask(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let x = a.get("amount").and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 0.0)?.round();
    let extra = |k: &str| a.get(k).and_then(Value::as_f64).filter(|x| x.is_finite() && *x > 0.0);
    let who = cut::paid_by_you(w, id)?;
    let him = name(w, Some(id));
    let (title, how, cost) = match who {
        Whose::Pro(i) => {
            let r = pro_cut::read(w, i, 0.0).ok()?;
            let c = pro_cut::Cut { pay: Some(x), incentives: extra("incentives").unwrap_or(0.0), ..Default::default() };
            let b = pro_cut::books(w, i, &c).ok()?;
            let mut how = String::new();
            if has_agent(w, i) {
                how.push_str("His agent answers at once.");
            } else {
                how.push_str("He answers at once.");
            }
            how.push_str(" If he agrees, it's written on his deal");
            if let Some(g) = extra("guaranteed") {
                how.push_str(&format!(", with {} of it guaranteed", money(g)));
            }
            if let Some(y) = extra("incentives") {
                how.push_str(&format!(", with {} he can earn back", money(y)));
            }
            how.push('.');
            let room = if pro_money::capped(r.year) {
                format!(" Your cap room this year: {} to {}.", money(b.room), money(b.room_after))
            } else {
                " There's no salary cap this year.".into()
            };
            (
                format!("Ask {him} to take {} for {}?", money(x), r.year),
                how,
                format!("If yes, his cap number goes from {} to {}.{room}", money(b.hit), money(b.hit_after)),
            )
        }
        Whose::College(i) => {
            let m = cut::college_money(w, i, Some(x)).ok()?;
            let mut cost = format!(
                "If yes, he gets {} a year from 1 July in place of {}. Your money left goes from {} to {}.",
                money(x),
                money(m.now),
                money(m.left),
                money(m.left_after)
            );
            if let Some((c0, c1)) = m.coll
                && money(c0) != money(c1)
            {
                cost.push_str(&format!(" The collective's goes from {} to {}.", money(c0), money(c1)));
            }
            (
                format!("Ask {him} to play for {} a year?", money(x)),
                "He answers at once. If he agrees, it's written on his deal.".into(),
                cost,
            )
        }
        Whose::Coach(_) => return None,
    };
    said(title, how, cost, "A yes can't be taken back.", "Ask him")
}

/// What releasing him costs today, in words, as the game books it: dead
/// money this year and next, what it saves, a veteran's termination pay, and
/// a hurt player's settlement.
fn release_cost(w: &World, a: &Value, june1: bool) -> String {
    let i = pro_index(w, a);
    let cap = i.and_then(|i| crate::lane_frontoffice::nfl::cap_moves(w, i));
    let f = |k: &str| cap.as_ref().and_then(|c| c[k].as_f64()).unwrap_or(0.0);
    let mut cost = if cap.is_none() {
        String::new()
    } else if june1 {
        format!(
            "{} dead now, {} next year. Saves {} this year once June 1 passes.",
            money(f("dj")),
            money(f("dj2")),
            money(f("sj"))
        )
    } else {
        let s = f("saves");
        let next = f("next");
        format!(
            "{} dead money{}; {} {} this year.",
            money(f("dead")),
            if next > 0.0 { format!(" this year and {} next year", money(next)) } else { String::new() },
            if s >= 0.0 { "saves" } else { "costs" },
            money(s.abs())
        )
    };
    if f("termination") >= 1.0 {
        cost += &format!(
            " {} of that is termination pay: with four seasons in the league, he's owed it once you let him go in season.",
            money(f("termination"))
        );
    } else if f("locks") >= 1.0 && w.today >= w.dates.cutdown.date {
        cost += &format!(
            " On your roster for the first game, he'd be owed {} more of his salary if you let him go later.",
            money(f("locks"))
        );
    }
    if let Some((owed, weeks)) = i.and_then(|i| nfl::settlement_due(w, i)).filter(|x| x.0 >= 1.0) {
        cost += &format!(
            " He's hurt: his injury settlement adds {} for {weeks} week{}.",
            money(owed),
            if weeks == 1 { "" } else { "s" }
        );
    }
    cost.trim_start().to_string()
}

pub fn fo_release(w: &World, a: &Value) -> Option<Said> {
    let june1 = flag(a, "june1");
    let what = if pro_index(w, a).is_some_and(|i| roster::over_waivers(w, i)) {
        "He goes on waivers today: any club can claim him, on his contract, until 4 PM ET tomorrow. If none does, he's free to sign anywhere."
    } else {
        "He's off your roster today, free to sign with any club."
    };
    said(
        format!("Release {}{}?", name(w, id(a)), if june1 { " with the post-June 1 designation" } else { "" }),
        what,
        format!("{}{}", release_cost(w, a, june1), agreed_trade(w, id(a))),
        FINAL,
        "Release him",
    )
}

/// A man in a trade you have agreed: letting him go breaks your word.
fn agreed_trade(w: &World, id: Option<u32>) -> String {
    let h = id.and_then(|id| w.market.handshakes.iter().find(|h| h.men().any(|m| m.0 == id)));
    let Some((h, me)) = h.zip(my_club(w)) else { return String::new() };
    let other = w.nfl[h.with(me)].name;
    format!(
        " He is in the trade you agreed with the {other}: that is off, and their GM will want more from you for a year."
    )
}

/// One side of a trade in words: its players and picks.
fn side(w: &World, a: &Value, players: &str, picks: &str) -> String {
    let mut out: Vec<String> = a
        .get(players)
        .and_then(Value::as_array)
        .map_or(Vec::new(), |v| v.iter().filter_map(Value::as_u64).map(|id| name(w, Some(id as u32))).collect());
    if let Some(v) = a.get(picks).and_then(Value::as_array) {
        for p in v {
            let (y, r) = (p.get("year").and_then(Value::as_i64), p.get("round").and_then(Value::as_u64));
            if let (Some(y), Some(r)) = (y, r) {
                out.push(format!("a {y} round {r} pick"));
            }
        }
    }
    if out.is_empty() { "nothing".into() } else { out.join(", ") }
}

/// When a trade you agree now counts, and what going back on it costs:
/// today and for good, or on the first day of the new league year.
fn trade_when(w: &World) -> (String, &'static str, &'static str) {
    match handshake::official(w) {
        None => ("it's done today".into(), "A trade can't be taken back.", "Make the trade"),
        Some(d) => (
            format!("it's agreed today and becomes official on {}, when the new league year opens", date_words(d)),
            "You can back out until then, but their GM will want more from you for a year.",
            "Agree the trade",
        ),
    }
}

pub fn fo_trade_propose(w: &World, a: &Value) -> Option<Said> {
    let other = club(w, num(a, "team"));
    // The condition on one of your picks, as the trade itself reads it.
    let cond = crate::lane_frontoffice::nfl::proposal(w, a).ok().and_then(|p| p.conditional).map_or(
        String::new(),
        |(pk, c, pid)| {
            format!(
                " Your {} round {} pick moves up a round {} ({}).",
                pk.year,
                pk.round,
                c.words(),
                name(w, Some(pid))
            )
        },
    );
    let (when, back, _) = trade_when(w);
    // Their call is still open and this asks less of them than it offered.
    let under = under_call(w, a).map_or(String::new(), |(words, theirs, yours)| {
        format!(" Their call offered {words} ({theirs} points on your chart): you'd get {yours}.")
    });
    said(
        if under.is_empty() {
            format!("Propose this trade to the {other}?")
        } else {
            format!("Ask the {other} for less than they offered?")
        },
        format!(
            "If they say yes, {when}: you give {} and get {}.{cond}{under}",
            side(w, a, "give_players", "give_picks"),
            side(w, a, "get_players", "get_picks")
        ),
        "Every player in it comes with his contract and its cap money.",
        back,
        "Propose it",
    )
}

/// An open call about a man in your offer that gives you more than this
/// trade does: its picks in words, their points and this trade's on your chart.
fn under_call(w: &World, a: &Value) -> Option<(String, f64, f64)> {
    let me = my_club(w)?;
    let p = crate::lane_frontoffice::nfl::proposal(w, a).ok()?;
    let call = w
        .front_office
        .trades
        .calls
        .iter()
        .find(|c| !c.answered && c.buyer == p.other && p.give.players.contains(&c.player))?;
    let worth = |picks: &[deals::Pick]| picks.iter().map(|x| deals::pick_points(w, me, x)).sum::<f64>();
    let men: f64 = p
        .get
        .players
        .iter()
        .filter_map(|&id| folk::person(w, id))
        .map(|j| deals::player_points(w, me, j).max(0.0))
        .sum();
    let (theirs, yours) = (worth(&call.picks), worth(&p.get.picks) + men);
    let words = call.picks.iter().map(|x| deals::pick_words(w, x)).collect::<Vec<_>>().join(" and ");
    (yours < theirs - 0.5).then(|| (words, theirs.round(), yours.round()))
}

/// Going back on a trade that waits for the new league year.
pub fn fo_trade_backout(w: &World, a: &Value) -> Option<Said> {
    let me = my_club(w)?;
    let h = w.market.handshakes.iter().find(|h| Some(h.id as u64) == num(a, "id") && h.clubs().contains(&me))?;
    let other = w.nfl[h.with(me)].name;
    let (cost, back) = match &h.finding {
        Some(who) => (
            format!("Your doctors found something on {who}, so nobody holds it against you."),
            "Agreeing it again needs their GM's yes.",
        ),
        None => (
            "Their GM will want more from you in every trade for a year.".into(),
            "Agreeing it again needs their GM's yes, at a higher price.",
        ),
    };
    said(
        format!("Back out of the trade with the {other}?"),
        "It isn't official yet, so either club can still walk away. Every player and pick in it stays where it is, and the men who thought they were leaving trust their club a little less.",
        cost,
        back,
        "Back out",
    )
}

pub fn fo_call(w: &World, a: &Value) -> Option<Said> {
    if !flag(a, "yes") {
        return None;
    }
    let call = w.front_office.trades.calls.get(num(a, "k")? as usize)?;
    let picks: Vec<String> = call.picks.iter().map(|p| format!("a {} round {} pick", p.year, p.round)).collect();
    let (when, back, ok) = trade_when(w);
    said(
        format!("Trade {} to the {}?", name(w, Some(call.player)), w.nfl[call.buyer].name),
        format!(
            "If you say yes, {when}: he goes with his contract, and you get {}.",
            if picks.is_empty() { "what they offered".into() } else { picks.join(", ") }
        ),
        "",
        back,
        ok,
    )
}

/// A counter asks first when it asks for less than the club has offered.
pub fn tf_counter(w: &World, a: &Value) -> Option<Said> {
    let c = num(a, "club")? as usize;
    let want = crate::lane_frontoffice::finder::wanted(a)?;
    let pid = id(a)?;
    let draft = finder::draft(w, pid, c, &want).ok().filter(|d| d.less)?;
    let bid = finder::shop(w, pid)?.bids.iter().find(|b| b.club == c)?;
    let stood = bid.stood()?;
    said(
        format!("Ask the {} for less than they offered?", club(w, Some(c as u64))),
        format!(
            "They offered {} ({} points on your chart). You'd ask for {} ({} points).",
            finder::package_words(w, stood, c),
            stood.worth.round(),
            finder::package_words(w, &draft.package, c),
            draft.package.worth.round()
        ),
        format!("That is {} points less than they already offered.", (stood.worth - draft.package.worth).round()),
        "Their better offer stays open until it runs out, and you can take it back.",
        "Ask for less",
    )
}

pub fn tf_accept(w: &World, a: &Value) -> Option<Said> {
    let to = club(w, num(a, "club"));
    let shop = id(a).and_then(|i| finder::shop(w, i));
    let who = name(w, shop.map(|s| s.player));
    let bid = shop.and_then(|s| s.bids.iter().find(|b| Some(b.club as u64) == num(a, "club")));
    let pk = bid.and_then(|b| b.package.as_ref());
    let get = bid.zip(pk).map_or("their package".into(), |(b, pk)| finder::package_words(w, pk, b.club));
    let i = shop.and_then(|s| afm_engine::world::front_office::index_of(w, s.player));
    let cost = i.zip(pk).zip(shop).map_or(String::new(), |((i, pk), s)| {
        let c = finder::cap_effect(w, i, pk, s.paydown);
        let net =
            if c.saved >= 0.0 { format!("{} freed", money(c.saved)) } else { format!("{} more used", money(-c.saved)) };
        format!("{} in dead money on your {} cap, {net} in all.", money(c.dead), handshake::first_year(w))
    });
    let back = trade_when(w).1;
    let when = handshake::official(w).map_or(String::new(), |d| {
        format!(" It becomes official on {}, when the new league year opens.", date_words(d))
    });
    said(
        format!("Take the {} offer for {who}?", pro::possessive(&to)),
        format!(
            "{who} goes to them with his contract, and you get {get}. It counts once he passes their physical.{when}"
        ),
        cost,
        back,
        "Take it",
    )
}

/// New terms after the physical: taking them closes the deal; walking
/// away moves nothing.
pub fn tf_revised(w: &World, a: &Value) -> Option<Said> {
    if !flag(a, "yes") {
        return None;
    }
    let shop = id(a).and_then(|i| finder::shop(w, i));
    let who = name(w, shop.map(|s| s.player));
    let to = club(w, shop.and_then(|s| s.closing.as_ref()).map(|c| c.club as u64));
    let when = handshake::official(w).map_or(String::new(), |d| {
        format!(" It becomes official on {}, when the new league year opens.", date_words(d))
    });
    said(
        format!("Take the {} new terms for {who}?", pro::possessive(&to)),
        format!(
            "The deal closes today on the terms they set after his physical: {who} goes to them with his contract.{when}"
        ),
        "",
        trade_when(w).1,
        "Take the terms",
    )
}

/// A salary dump: priced at the other club's walk-away, so it is done on
/// the spot, with what you send along and what it does to your cap.
pub fn tf_dump(w: &World, a: &Value) -> Option<Said> {
    let who = name(w, id(a));
    let to = club(w, num(a, "club"));
    let d = id(a)
        .and_then(|i| finder::dumps(w, i).ok())
        .and_then(|(_, ds)| ds.into_iter().find(|d| Some(d.club as u64) == num(a, "club")));
    let mut with: Vec<String> = Vec::new();
    let mut cost = String::new();
    if let Some(d) = &d {
        with.extend(d.picks.iter().map(|p| format!("a {} round {} pick", p.year, p.round)));
        if d.paydown > 0.0 {
            with.push(format!("{} of his pay", money(d.paydown)));
        }
        if let Some(b) = d.back {
            with.push(format!("{} comes back to you with his deal", name(w, Some(b))));
        }
        let year = handshake::first_year(w);
        cost = format!("{} in dead money in {year}, and {} off your cap that year.", money(d.dead), money(d.saved));
    }
    let (when, back, ok) = trade_when(w);
    let with = if with.is_empty() { String::new() } else { format!("; with him: {}", with.join(", ")) };
    said(
        format!("Trade {who} to the {to}?"),
        format!("They said yes at this price, so {when}: {who} goes to them with his contract{with}."),
        cost,
        back,
        ok,
    )
}

/// A club's picks tonight for one of your players, during the draft.
pub fn tf_night(w: &World, a: &Value) -> Option<Said> {
    let who = name(w, id(a));
    let to = club(w, num(a, "club"));
    let o = id(a)
        .and_then(|i| finder::night_offers(w, i).ok())
        .and_then(|os| os.into_iter().find(|o| Some(o.club as u64) == num(a, "club")));
    let slots = o.map_or_else(
        || "their picks".to_string(),
        |o| o.slots.iter().map(|s| format!("pick {}", s + 1)).collect::<Vec<_>>().join(" and "),
    );
    said(
        format!("Trade {who} to the {to} for {slots}?"),
        format!("It's done tonight: {who} joins them with his contract, and {slots} in this draft are yours."),
        "",
        "A trade can't be taken back.",
        "Make the trade",
    )
}

pub fn fo_sign_squad(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Sign {} to your practice squad?", name(w, id(a))),
        "He joins your practice squad today at the squad's weekly pay.",
        "",
        "Letting him go later is a release.",
        "Sign him",
    )
}

pub fn fo_sign_up(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Sign {} to your active roster?", name(w, id(a))),
        "He moves up from your practice squad today on a contract of his own.",
        "His pay counts on your cap from today.",
        "Sending him back down means waivers, where any club can claim him.",
        "Sign him up",
    )
}

pub fn fo_to_squad(w: &World, a: &Value) -> Option<Said> {
    // Not possible for him: the move itself says why.
    let what = roster::to_squad_words(w, id(a)?).ok()?;
    said(
        format!("Send {} to your practice squad?", name(w, id(a))),
        what,
        release_cost(w, a, false),
        "He's released to get there, so it can't be taken back.",
        "Send him down",
    )
}

pub fn ir_place(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = reserve::place_words(w, id).unwrap_or_default();
    said(format!("Put {} on injured reserve?", name(w, Some(id))), what, "", "", "Place him")
}

pub fn ir_back(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = reserve::activate_words(w, id).unwrap_or_default();
    said(format!("Bring {} back from injured reserve?", name(w, Some(id))), what, "", "", "Bring him back")
}

// --- The draft rooms -------------------------------------------------------------------------

fn pick_no(w: &World) -> String {
    w.scouting.live.as_ref().map_or(String::new(), |l| format!(" with pick {}", l.run.next))
}

pub fn draft_pick(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Draft {}{}?", name(w, id(a)), pick_no(w)),
        "The pick is in: his rights are your club's, and the league hears it now.",
        "",
        "A pick can't be taken back.",
        "Make the pick",
    )
}

pub fn draft_auto(w: &World, _: &Value) -> Option<Said> {
    let l = w.scouting.live.as_ref()?;
    let who = live::staff_choice(w, l).map(|id| name(w, Some(id)));
    said(
        format!("Let your staff make the pick{}?", pick_no(w)),
        match who {
            Some(n) => format!("They take {n}, the top man left on your board."),
            None => "They take the top man left on their board.".into(),
        },
        "",
        "A pick can't be taken back.",
        "Let them pick",
    )
}

pub fn draft_accept(w: &World, a: &Value) -> Option<Said> {
    let l = w.scouting.live.as_ref()?;
    let o = l.offers.get(num(a, "offer").unwrap_or(0) as usize)?;
    let mut get = vec![format!("pick {}", o.their_slot + 1)];
    get.extend(o.slots.iter().map(|x| format!("pick {}", x + 1)));
    get.extend(o.futures.iter().map(|(y, r)| format!("their {y} round {r} pick")));
    said(
        format!("Trade pick {} to the {}?", l.run.next, w.nfl[o.from].name),
        format!("You move down and get {}.", get.join(" and ")),
        "",
        "A trade can't be taken back.",
        "Make the trade",
    )
}

pub fn draft_trade_up(w: &World, a: &Value) -> Option<Said> {
    let l = w.scouting.live.as_ref()?;
    let slot = num(a, "slot")? as usize;
    let o = live::quote(w, l, slot);
    // Your next pick, not the one on the clock.
    let mut give = vec![format!("pick {}", o.as_ref().map_or(l.run.next as usize, |o| o.their_slot + 1))];
    if let Some(o) = o.as_ref() {
        give.extend(o.slots.iter().map(|x| format!("pick {}", x + 1)));
        give.extend(o.futures.iter().map(|(y, r)| format!("your {y} round {r} pick")));
    }
    said(
        format!("Trade up to pick {}?", slot + 1),
        format!("You give {}.", give.join(" and ")),
        "",
        "A trade can't be taken back.",
        "Trade up",
    )
}

pub fn draft_rush(w: &World, _: &Value) -> Option<Said> {
    let rush = w.scouting.live.as_ref().is_some_and(|l| l.rush);
    said(
        "Go to the undrafted rush?".into(),
        if rush {
            "The rush opens: your staff signs the undrafted men it wants most."
        } else {
            "Your staff makes every pick you have left from your board, then the rush opens and it signs the undrafted men it wants most."
        },
        "",
        "Picks and signings can't be taken back.",
        "Go to the rush",
    )
}

pub fn cfl_pick(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Draft {}?", name(w, id(a))),
        "The pick is in: his rights are your club's.",
        "",
        "A pick can't be taken back.",
        "Make the pick",
    )
}

pub fn cfl_auto(_: &World, _: &Value) -> Option<Said> {
    said(
        "Let your staff make the pick?".into(),
        "They take the top man left on their board.",
        "",
        "A pick can't be taken back.",
        "Let them pick",
    )
}

pub fn cfl_offer(_: &World, a: &Value) -> Option<Said> {
    if a.get("say").and_then(Value::as_str) != Some("take") {
        return None;
    }
    said(
        "Take their offer for your pick?".into(),
        "The trade is done today.",
        "",
        "A trade can't be taken back.",
        "Take it",
    )
}

// --- Your staff -------------------------------------------------------------------------------

pub fn staff_offer(w: &World, a: &Value) -> Option<Said> {
    // A high school's principal hires on your word: the same question as
    // for a man who applied.
    if afm_engine::world::hs_assistants::your_school(w).is_some() {
        return hs_recommend(w, a, afm_engine::world::hs_assistants::Who::Coach(num(a, "coach")? as usize));
    }
    let c = num(a, "coach");
    let role = crate::lane_people::role_arg(a)
        .map_or("the job".to_string(), |r| format!("the {} job", afm_engine::text::lower(r.name())));
    let t = crate::lane_hiring::terms(a).ok();
    let cost = t.map_or(String::new(), |t| {
        format!("{} a year for {}.", money(t.salary), noun(t.years.clamp(1, 5) as usize, "year", "years"))
    });
    said(
        format!("Offer {} {role}?", coach(w, c)),
        "If he says yes, he joins your staff today on these terms.",
        cost,
        "Letting him go later means paying out what's left of his deal.",
        "Make the offer",
    )
}

pub fn people_raise(w: &World, a: &Value) -> Option<Said> {
    let share = a.get("share").and_then(Value::as_f64).unwrap_or(0.1);
    said(
        format!("Give {} a {}% raise?", coach(w, num(a, "coach")), (share * 100.0).round()),
        "His pay goes up today for the rest of his deal.",
        "",
        "A raise can't be taken back.",
        "Give the raise",
    )
}

/// Recommending a man for your high school staff (coaching careers gap 4).
pub fn hs_hire(w: &World, a: &Value) -> Option<Said> {
    hs_recommend(w, a, crate::lane_people::hs_who(a.get("who")?.as_str()?).ok()?)
}

fn hs_recommend(w: &World, a: &Value, who: afm_engine::world::hs_assistants::Who) -> Option<Said> {
    use afm_engine::world::hs_assistants as hsa;
    let role = crate::lane_people::role_arg(a).ok()?;
    // A job that isn't open, or a man the school can't hire, is refused
    // with its reason, not asked about first.
    if !hsa::openings(w, hsa::your_school(w)?).contains(&role) {
        return None;
    }
    let pick = hsa::up_for(w, role, &who).filter(|p| p.blocked.is_none())?;
    let inside = matches!(who, hsa::Who::Own(_)) || pick.now.ends_with("here");
    let teach = match (&pick.subject, inside) {
        (Some(s), false) => format!(" The principal hires him to teach {s}, which fills this year's opening in it."),
        _ => String::new(),
    };
    said(
        format!("Recommend {} as your {}?", pick.name, role.name()),
        format!("He coaches for a stipend of {} a season.{teach}", money(pick.stipend as f64)),
        "",
        "You can let him go later; his classroom stays his.",
        "Recommend him",
    )
}

/// A man you suspended indefinitely, taken back: the games he has sat against
/// what he did usually costs. Nothing to ask when he
/// can't be taken back today (the command says why).
pub fn reinstate(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let r = folk::arrests::can_return(w, id).ok()?;
    let sat = match r.sat {
        Some(0) => " No game has come up since you suspended him.".to_string(),
        Some(n) => format!(" He has sat {}.", noun(n as usize, "game", "games")),
        None => String::new(),
    };
    let back =
        if r.case { "His court day still comes to you, and the games he sat count toward that ruling." } else { FINAL };
    said(
        format!("Reinstate {}?", name(w, Some(id))),
        format!("He's back with the team and can play from today.{sat}"),
        r.weighed.unwrap_or_default(),
        back,
        "Reinstate him",
    )
}

/// His captaincy given back: whether the room thinks he has earned it.
/// Nothing to ask when he can't have it today (the command says why).
pub fn captaincy_back(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let soon = folk::captain::taken::can_give(w, id).ok()?;
    let days = folk::captain::taken::find(w, id)?.on.days_to(w.today).max(0);
    let when = if days == 0 { "today".into() } else { format!("{} ago", noun(days as usize, "day", "days")) };
    said(
        format!("Give {} his captaincy back?", name(w, Some(id))),
        format!("You took it {when}. He's a captain again from today."),
        if soon {
            "The room thinks it's too soon, and your name with it drops."
        } else {
            "The room thinks he has earned it."
        },
        "It takes a new break of the rules to take it away again.",
        "Give it back",
    )
}

/// Letting a man on your high school staff go.
pub fn hs_let_go(w: &World, a: &Value) -> Option<Said> {
    let slot = num(a, "slot")? as u32;
    let m = afm_engine::world::hs_assistants::by_slot(w, slot)?;
    let keeps = match &m.subject {
        Some(s) => format!(" He keeps teaching {s} at the school."),
        None => String::new(),
    };
    said(
        format!("Let {} go?", m.name),
        format!("His coaching stipend ends today and the job opens on your staff.{keeps}"),
        "",
        if m.coach.is_some() {
            "He goes on the coaching market; you can hire him back only if he's still free."
        } else {
            "He won't apply again this year."
        },
        "Let him go",
    )
}

pub fn junior_hire(w: &World, a: &Value) -> Option<Said> {
    let who = match (num(a, "coach"), num(a, "former")) {
        (Some(c), _) => coach(w, Some(c)),
        (_, Some(f)) => w
            .formers
            .list
            .binary_search_by_key(&(f as u32), |x| x.id)
            .ok()
            .map_or_else(|| "him".into(), |k| w.formers.list[k].name.clone()),
        _ => "him".into(),
    };
    said(
        format!("Hire {who}?"),
        "He takes the post at its pay, and the call takes an hour of your week.",
        "",
        "His post is year to year: letting him go later costs nothing owed.",
        "Hire him",
    )
}

/// How much you back your compliance office (infractions lane IS1): who
/// comes or goes today, and what it costs beside a standard one.
pub fn compliance_back(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::infractions::office::{self, Backing};
    let to = crate::lane_compliance::backing_of(a)?;
    let j = afm_engine::world::ground::week::seat_program(w)?;
    let who = afm_engine::world::people::Who::Prog(j);
    if office::backing(w, who) == to {
        return None;
    }
    let plan = office::plans(w)?.into_iter().find(|p| p.backing == to)?;
    let now = 1 + office::of(w, who).staff.len();
    let n = plan.people;
    let people = |k: usize| noun(k, "person", "people");
    let moves = match n.cmp(&now) {
        std::cmp::Ordering::Greater => format!("The office hires {} today and has {n} in all.", people(n - now)),
        std::cmp::Ordering::Less => {
            format!("The office lets {} go today, the least able first, and has {n} in all.", people(now - n))
        }
        std::cmp::Ordering::Equal => format!("The office stays at {} this year.", people(n)),
    };
    let does = match to {
        Backing::Lean => " It teaches your staff less, so they make more mistakes, and it finds fewer of them.",
        Backing::Standard => "",
        Backing::Full => " It teaches your staff more, so they make fewer mistakes, and it finds more of them first.",
    };
    let cost = match plan.extra.round() {
        x if x > 0.0 => format!("About {} a year more than a standard office.", money(x)),
        x if x < 0.0 => format!("It saves about {} a year against a standard office.", money(-x)),
        _ => String::new(),
    };
    said(
        match to {
            Backing::Lean => "Run a lean compliance office?",
            Backing::Standard => "Go back to a standard compliance office?",
            Backing::Full => "Back your compliance office in full?",
        }
        .into(),
        format!("{moves}{does}"),
        cost,
        "You can change it any day, but the people who go don't come back.",
        match to {
            Backing::Lean => "Make it lean",
            Backing::Standard => "Make it standard",
            Backing::Full => "Back it in full",
        },
    )
}

pub fn junior_pick(_: &World, _: &Value) -> Option<Said> {
    said(
        "Let the room's coach bring in his own man?".into(),
        "He hires the man he wants for the post, at its pay, today.",
        "",
        "His post is year to year: letting him go later costs nothing owed.",
        "Let him hire",
    )
}

pub fn eval_sign(w: &World, a: &Value) -> Option<Said> {
    let s = w.scouting.market.get(num(a, "k")? as usize)?;
    said(
        format!("Sign {} to your scouting staff?", s.name),
        "He joins your staff today on the market's terms.",
        "",
        "Letting him go later is your call at the next May review.",
        "Sign him",
    )
}

pub fn eval_hire(w: &World, a: &Value) -> Option<Said> {
    let key = num(a, "key")?;
    let n = own::personnel_market(w).into_iter().find(|h| h.key == key).map_or_else(|| "him".into(), |h| h.name);
    said(
        format!("Hire {n} for your personnel staff?"),
        "He joins your staff today at the post's pay.",
        "",
        "Letting him go later is your call.",
        "Hire him",
    )
}

pub fn eval_let_go(w: &World, a: &Value) -> Option<Said> {
    let post = num(a, "post")? as usize;
    let n =
        w.scouting.own.personnel.get(post).and_then(|h| h.as_ref()).map_or_else(|| "him".into(), |h| h.name.clone());
    said(format!("Let {n} go?"), "He leaves your staff today.", "", FINAL, "Let him go")
}

/// Your May review closes today instead of June 1 (SK8): your calls on
/// your scouts take hold.
pub fn eval_review_close(w: &World, _: &Value) -> Option<Said> {
    let r = w.scouting.own.review.as_ref()?;
    let count = |c: own::Call| r.calls.iter().filter(|x| x.1 == c).count();
    let (go, up, raise) = (count(own::Call::LetGo), count(own::Call::Promote), count(own::Call::Raise));
    let mut calls = Vec::new();
    if go > 0 {
        calls.push(format!("{} let go", noun(go, "scout", "scouts")));
    }
    if up > 0 {
        calls.push(format!("{} promoted", noun(up, "scout", "scouts")));
    }
    if raise > 0 {
        calls.push(format!("{} raised", noun(raise, "scout", "scouts")));
    }
    said(
        "Close your scouting review now?".into(),
        format!(
            "Your calls take hold today{}. The good men you didn't raise may take another club's offer, and empty posts are filled from the market.",
            if calls.is_empty() { String::new() } else { format!(": {}", calls.join(", ")) }
        ),
        "",
        FINAL,
        "Close it",
    )
}

/// A deal on one of your tables in one line, as you'd sign it: its length
/// and pay, what they'd owe you, and what you'd owe to leave.
fn deal_line(p: &deal::Package, e: Employer) -> String {
    let mut out = format!("{}.", afm_engine::text::upper_first(&deal::words::line(p, e)));
    if p.exit > 0.0 {
        out.push_str(&format!(
            " Leave for another college or NFL job before it ends and your new team pays them {} of the rest.",
            deal::words::percent(p.exit)
        ));
    }
    out
}

/// The table a page's call is about: a team's offer, or the one at your own
/// job.
fn on_table(w: &World, a: &Value) -> Option<(deal::Which, deal::Table)> {
    let at = crate::lane_frontoffice::your_deal::which(w, a).ok()?;
    Some((at, deal::table(w, at)?))
}

/// The new deal at your own job, signed.
pub fn your_deal_sign(w: &World, _: &Value) -> Option<Said> {
    let t = deal::table(w, deal::Which::Home)?;
    let at = market::employer_name(w, t.employer);
    let what = if t.why == deal::Why::Tag {
        format!("You're the {} at {at} from today, no longer the interim.", t.role.name())
    } else {
        "It takes the place of the deal you have now, from today.".into()
    };
    said(format!("Sign the new deal with {at}?"), what, deal_line(&t.now, t.employer), FINAL, "Sign it")
}

/// Walking off from the table at your own job. The tag's offer is the job
/// itself; any other leaves you with the deal you have.
pub fn your_deal_leave(w: &World, _: &Value) -> Option<Said> {
    let t = deal::table(w, deal::Which::Home)?;
    let at = market::employer_name(w, t.employer);
    let man = deal::across(w, t.employer, t.role);
    match t.why {
        // This one can't be left: the game says so itself.
        deal::Why::Expired => None,
        deal::Why::Tag => said(
            format!("Turn down the job at {at}?"),
            "You leave today, out of work, and the school looks for its next head coach.",
            "",
            FINAL,
            "Turn it down",
        ),
        _ => {
            let through = w.coaches[market::me(w)?].contract.map_or(w.year, |k| k.through);
            said(
                "Leave the new deal unsigned?".into(),
                format!("Your deal runs on as it is, through the {through} season."),
                match t.why {
                    deal::Why::Offer(_) => String::new(),
                    _ => format!("{} offered it to you and won't like it.", man.name),
                },
                FINAL,
                "Leave it",
            )
        }
    }
}

/// Asking again after he said it was his last number: he may mean it. At
/// your own job it costs you nothing you hold, so it asks nothing.
pub fn your_deal_ask(w: &World, a: &Value) -> Option<Said> {
    let (_, t) = on_table(w, a)?;
    past_last(w, &t, "Ask again?", "Ask again")
}

/// The same when your agent does the asking.
pub fn your_deal_finish(w: &World, a: &Value) -> Option<Said> {
    let (_, t) = on_table(w, a)?;
    let name = deal::agent::yours(w)?.0.name;
    past_last(w, &t, &format!("Let {name} ask again?"), "Ask again")
}

fn past_last(w: &World, t: &deal::Table, title: &str, ok: &str) -> Option<Said> {
    if !deal::talk::risky(t) {
        return None;
    }
    let man = deal::across(w, t.employer, t.role);
    let (he, his) = (man.pro().he(), man.pro().his());
    let what = format!(
        "{} said that was the end of it. If {he} meant it, {he} may take the job back and call the next name on {his} list.",
        man.name
    );
    said(title.into(), what, "", FINAL, ok)
}

/// Letting your agent go.
pub fn your_agent_drop(w: &World, _: &Value) -> Option<Said> {
    let (x, _) = deal::agent::yours(w)?;
    said(
        format!("Let {} go?", x.name),
        "You do your own talking until you hire another agent. The deals signed so far stay as they are.",
        "",
        "You can hire an agent again any day, but this one may say no.",
        "Let go",
    )
}

pub fn market_accept(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::infractions::arrive;
    let k = num(a, "k")? as usize;
    let o = w.career.as_ref()?.market.offers.get(k)?;
    // The deal as it lies on the table, whatever you talked it to.
    let t = deal::table(w, deal::Which::Offer(k))?;
    // A rules case there is yours from the day you start.
    let cases = arrive::org_of(o.employer).map_or(Vec::new(), |at| arrive::disclose(w, at, true));
    let cases =
        if cases.is_empty() { String::new() } else { format!(" You'd take over this too: {}", cases.join(" ")) };
    let others = if w.career.as_ref()?.market.offers.len() > 1 { " Every other offer on the table goes." } else { "" };
    said(
        format!("Take the {} job at {}?", afm_engine::text::lower(o.role.name()), market::employer_name(w, o.employer)),
        match market::start_words(w, o.employer, o.role) {
            Some(wait) => format!("{wait}{others}{cases}"),
            None => match market::your_job(w) {
                Some(j) => format!("You leave {} today.{others}{cases}", market::employer_name(w, j.employer)),
                None => format!("You start today.{others}{cases}"),
            },
        },
        deal_line(&t.now, t.employer),
        FINAL,
        "Take the job",
    )
}

/// A job you turn down goes to the next name the same day.
pub fn market_decline(w: &World, a: &Value) -> Option<Said> {
    let o = w.career.as_ref()?.market.offers.get(num(a, "k")? as usize)?;
    said(
        format!("Turn down {}?", market::employer_name(w, o.employer)),
        format!(
            "The {} job goes to the next name on their list, and they won't call you again for 60 days.",
            afm_engine::text::lower(&market::role_title(o.role))
        ),
        "",
        FINAL,
        "Turn it down",
    )
}

/// What ends with your job the day you give it up, then what it costs you.
fn leaving(w: &World) -> Option<(String, String)> {
    use afm_engine::world::staff::{
        deals,
        roads::{self, Moment as When},
    };
    let me = market::me(w)?;
    let job = market::your_job(w)?;
    let head = job.role == Role::HeadCoach;
    let mut what = vec!["Your job ends today.".to_string()];
    if let (Employer::College(p), true) = (job.employer, head) {
        what.push("Your players may enter the transfer portal, and your staff waits on the next head coach.".into());
        let n = roads::unsigned(w, p);
        if n > 0 {
            what.push(format!(
                "{} may reopen his recruitment.",
                if n == 1 { "Your one commit".into() } else { format!("Each of your {n} commits") }
            ));
        }
    } else if head {
        what.push("Your staff waits on the next head coach.".into());
    }
    let mut cost = Vec::new();
    let pay = folk::hiring::pay_now(w, me);
    if pay > 0.0 {
        let through = deals::of(w, me).map(|k| k.through);
        cost.push(match through.filter(|t| *t >= w.year) {
            Some(t) => format!("You give up {} a year through {t}; nobody owes you the rest.", money(pay)),
            None => format!("You give up {} a year.", money(pay)),
        });
    }
    // Leaving first doesn't get him out of his deal.
    if let Some(x) = deals::leaving(w, me) {
        cost.push(deals::exit_words(w, &x));
    }
    match roads::moment(w, folk::Team::from_employer(job.employer)) {
        When::Offseason => {}
        When::Season => cost.push("You leave a team with games left: your reputation takes a hit everywhere.".into()),
        When::Postseason => cost.push(
            "You leave a team still playing in the postseason: your reputation takes a big hit everywhere.".into(),
        ),
    }
    Some((what.join(" "), cost.join(" ")))
}

pub fn career_resign(w: &World, _: &Value) -> Option<Said> {
    let job = market::your_job(w)?;
    let (mut what, cost) = leaving(w)?;
    if let (Employer::HighSchool(_), Role::HeadCoach) = (job.employer, job.role) {
        what.push_str(" You still teach at the school.");
    }
    what.push_str(" You can look for another job from today.");
    let at = market::employer_name(w, job.employer);
    said(format!("Resign at {at}?"), what, cost, FINAL, "Resign")
}

pub fn career_retire(w: &World, _: &Value) -> Option<Said> {
    let me = market::me(w)?;
    if w.coaches[me].done() {
        return None;
    }
    let (what, cost) = leaving(w).unwrap_or_default();
    let what =
        format!("{what} No one calls you about jobs, and every offer on the table goes. The game goes on without you.");
    let back = if market::your_job(w).is_some() {
        "You can come back to coaching any day, but not to this job."
    } else {
        "You can come back to coaching any day."
    };
    said("Retire from coaching?".into(), what.trim(), cost, back, "Retire")
}

/// A road out of work that changes something you'd have to rebuild: a post
/// started or given up, or offers you lose. Going on television, or back to
/// looking, from nothing asks nothing.
pub fn career_road(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::staff::roads::{self, Choice};
    let me = market::me(w)?;
    if market::your_job(w).is_some() {
        return None;
    }
    let choice = crate::lane_frontoffice::setup::road_choice(a).ok()?;
    let post = w.coaches[me].junior_now().map(|j| market::employer_name(w, j.employer));
    let offers = w.career.as_ref()?.market.offers.len();
    let ends = post.as_ref().map(|at| format!("Your analyst post at {at} ends today."));
    let with = |s: &str| ends.iter().cloned().chain([s.to_string()]).collect::<Vec<_>>().join(" ");
    match choice {
        Choice::Analyst(p) => {
            let x = roads::analyst_posts(w).into_iter().find(|x| x.program == p)?;
            said(
                format!("Become an analyst at {}?", w.program_name(p)),
                with(
                    "You work in the building and never coach on the field. The head coach gets to know you month by month, and searches still call you.",
                ),
                format!("It pays {} a year.", money(x.pay)),
                "You can leave it any day.",
                "Take the post",
            )
        }
        Choice::YearOut => said(
            "Take a year out?".into(),
            with(&format!("No one calls you about jobs until {}.", date_text(roads::back_on(w)))),
            match offers {
                0 => "Your name fades a little while you're away.".to_string(),
                1 => "The offer on the table goes, and your name fades a little while you're away.".to_string(),
                n => format!("The {n} offers on the table go, and your name fades a little while you're away."),
            },
            "You can end it early and take calls again.",
            "Take the year",
        ),
        Choice::Television | Choice::Look => {
            ends.as_ref()?;
            let to = if choice == Choice::Look { "You look for the next job from home." } else { "You go on the air." };
            said("Leave your analyst post?".into(), with(to), "", "They won't hold it for you.", "Leave it")
        }
    }
}

// --- Meetings ---------------------------------------------------------------------------------

/// A meeting's answer: only one that can't be undone asks first (the
/// talks' own list, `folk::finals`, and the picks marked final).
pub fn people_answer(w: &World, a: &Value) -> Option<Said> {
    let (sid, code) = (num(a, "id")? as u32, num(a, "code")? as u32);
    let s = w.folk.scenes.iter().find(|s| s.id == sid && !s.done)?;
    let p = scene::options(s).into_iter().find(|p| p.code == code)?;
    if !scene::asks_first(s, p) {
        return None;
    }
    let line = folk::plain(&p.label);
    let (what, cost) = answer_words(w, s, p);
    said(
        if line.is_empty() { "Say it?".into() } else { format!("Say it: \u{201c}{line}\u{201d}?") },
        what,
        cost,
        "Once it's said, it can't be taken back.",
        "Say it",
    )
}

/// What a final answer does, and what it costs: an answer that lets a
/// coach go names him, his post and what his deal still owes (the sum his
/// meeting and the books use, `staffing::owed`); a one-on-one's move gets
/// your staff's read of how he'll take it (`talks::expect`); every other
/// meeting's answer its own words for the pick, which say what it does.
fn answer_words(w: &World, s: &scene::Scene, p: &scene::Pick) -> (String, String) {
    let hint = folk::plain(&p.hint);
    let gone = |c: usize| {
        let post = match w.coaches[c].junior_now() {
            Some(j) if w.coaches[c].job.is_none() => format!("{} with the {}", j.post.name(), j.group.name()),
            _ => folk::facts::coach_role(w, c),
        };
        let what = format!("{} is let go as your {post} today.", w.coaches[c].name);
        (if hint.is_empty() { what } else { format!("{what} {hint}") }, folk::staffing::owed_words(w, c))
    };
    match (s.kind, p.code) {
        // Letting a coach go, and a holdover told you're bringing your own man.
        (scene::Kind::Firing, 70..=72) | (scene::Kind::Holdover, 22) => gone(s.a as usize),
        _ => {
            let read = talks::expect(w, s, p.code).map(|e| e.0).filter(|x| !x.is_empty());
            (read.unwrap_or(hint), String::new())
        }
    }
}

// --- Time --------------------------------------------------------------------------------------

/// "Finish the day" (lane T5 of the seed 402 sanity check): the rest of
/// today plays without you, to tomorrow's first section, so it names what
/// that skips first, each with what happens instead (the open-decisions
/// list's `if_not`) and what it costs (`cost`): the postgame press
/// conference, a meeting of tonight, a letter or a calendar call due
/// today. When nothing lapses tonight it asks nothing and plays at once.
pub fn finish_day(w: &World, _: &Value) -> Option<Said> {
    let skips = afm_engine::world::decisions::tonight(w);
    if skips.is_empty() {
        return None;
    }
    let items: Vec<String> = skips.iter().map(|d| format!("{}: {}", d.what, d.if_not)).collect();
    let cost: Vec<&str> = skips.iter().map(|d| d.cost.as_str()).filter(|c| !c.is_empty()).collect();
    said(
        "Finish the day?".into(),
        format!(
            "It skips {} tonight. {}",
            if skips.len() == 1 { "one thing".to_string() } else { noun(skips.len(), "thing", "things") },
            items.join(" ")
        ),
        cost.join(" "),
        "What it skips can't be held later.",
        "Finish the day",
    )
}

// --- Plans that land later --------------------------------------------------------------------
//
// A plan you file today makes its move on a day of its own: a claim when
// the wire closes, an option or an answer to an offer sheet at its
// deadline, the cut at cutdown, a squad player left open at Tuesday's
// moves, a bid on the supplemental draft's day, the NIL desk's numbers on
// 1 July, a promise to a recruit when he signs. A real front office signs
// off when it files, so the question comes now: what the plan does when it
// lands, the day and hour it lands, and that you can change it until then.
// A plan that keeps things as they are asks nothing (a man kept on the 53
// or handed back to your staff, a squad player protected, a claim
// withdrawn, a bid taken back); its answer says when it takes hold.

/// A day in a plan's words: "Tue 26 Aug", with its year when it isn't
/// this one.
pub(crate) fn day_of(w: &World, d: Date) -> String {
    if d.year() == w.today.year() { afm_engine::calendar::day_text(d) } else { afm_engine::calendar::date_text(d) }
}

/// A plan's landing in words: "4 PM ET on Tue 26 Aug".
pub(crate) fn at(w: &World, m: Moment) -> String {
    format!("{} on {}", m.clock(), day_of(w, m.date))
}

/// Your NFL club, when you run one.
fn my_club(w: &World) -> Option<usize> {
    match crate::views::mine(w) {
        Some(crate::views::TeamRef::Nfl(t)) => Some(t),
        _ => None,
    }
}

/// A waiver claim put in (withdrawing one asks nothing): it is decided when
/// the wire closes, in the league's order, and takes over his deal. What
/// `roster::seat_claim` reads when your turn comes is said now: a full
/// roster with nobody named to let go, or too little cap room, and the
/// claim can't go through.
pub fn fo_claim(w: &World, a: &Value) -> Option<Said> {
    if !flag(a, "on") {
        return None;
    }
    let i = pro_index(w, a)?;
    let t = my_club(w)?;
    let c = w.people[i].pro.as_ref()?;
    if !c.on_waivers {
        return None;
    }
    let year = w.year;
    let k = c.contract.as_ref();
    let hit = k.map_or(0.0, |k| k.cap_hit(year));
    let mut cost = vec![match k.map(|k| k.last_year()) {
        Some(y) if y > year => format!("His deal comes with him: {} on this year's cap, through {y}.", money(hit)),
        _ => format!("His deal comes with him: {} on this year's cap.", money(hit)),
    }];
    let room = pro::cap_room(w, t, year);
    if pro::money::cap_books(year) && !w.sandbox(Switch::SalaryCap) && room < hit {
        cost.push(format!(
            "You have {} of cap room today: as things stand the claim can't go through.",
            money(room.max(0.0))
        ));
    }
    let limit = roster::roster_limit(w);
    if !w.sandbox(Switch::RosterLimits) && roster::count(w, t, Status::Roster) >= limit {
        match num(a, "drop") {
            Some(d) => cost.push(format!("{} is released to make room.", name(w, Some(d as u32)))),
            None => cost
                .push(format!("Your roster is at {limit}: with nobody named to let go, the claim can't go through.")),
        }
    }
    let place = roster::waiver_place(w, t).map_or(String::new(), |p| format!(" You're #{p} in the order."));
    said(
        format!("Claim {} off waivers?", name(w, id(a))),
        format!(
            "Your claim goes to the league today. At {} he's yours if no club ahead of you in the order claims him.{place}",
            at(w, roster::claim_due(w, w.people[i].player.id))
        ),
        cost.join(" "),
        "You can withdraw the claim until then. Once he's yours, letting him go is a release.",
        "Put in the claim",
    )
}

/// A fifth-year option picked up or declined: your staff files it at the
/// deadline, and you can change your mind until then. Only where
/// `nfl::set_option` takes a choice; elsewhere the command says why.
pub fn fo_option(w: &World, a: &Value) -> Option<Said> {
    let i = pro_index(w, a)?;
    let c = w.people[i].pro.as_ref()?;
    let k = c.contract.as_ref()?;
    let open = k.kind == pro::money::Kind::Rookie && k.option.is_none() && c.draft.is_some_and(|x| x.1 == 1);
    if !open || c.team != my_club(w) || w.year < 2011 || w.now() >= nfl::option_due(w) {
        return None;
    }
    let who = name(w, id(a));
    let when = at(w, nfl::option_due(w));
    let (last, price) = (k.last_year(), nfl::option_price(w, i));
    if flag(a, "take") {
        // Guaranteed for injury before the 2020 CBA, in full after
        // (`pro::market::set_option`).
        let held = if w.year >= 2021 { "fully guaranteed" } else { "guaranteed for injury" };
        said(
            format!("Pick up {who}'s fifth-year option?"),
            format!("Your staff files it at {when}: he's under contract for {} at {}.", last + 1, money(price)),
            format!("{} on the {} cap, {held}.", money(price), last + 1),
            "You can change your mind until then. Once it's filed it can't be taken back.",
            "Pick it up",
        )
    } else {
        said(
            format!("Decline {who}'s fifth-year option?"),
            format!(
                "At {when} it lapses: he plays out his rookie deal and can reach free agency after the {last} season."
            ),
            format!("Picking it up would cost {} for {}.", money(price), last + 1),
            "You can change your mind until then.",
            "Decline it",
        )
    }
}

/// Your answer to an offer sheet on your restricted player: it stands when
/// his five days run out (undecided, he isn't matched).
pub fn fo_sheet(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::pro::money::Tender;
    let i = pro_index(w, a)?;
    let (s, due) = nfl::sheet_on(w, i)?;
    let who = name(w, id(a));
    let club = w.nfl[s.offer.team].name;
    let when = at(w, due);
    let terms = format!("{} at {} a year", noun(s.offer.years as usize, "year", "years"), money(s.offer.apy));
    if flag(a, "match") {
        return said(
            format!("Match the {} offer sheet for {who}?", pro::possessive(club)),
            format!("At {when} he stays with you on their terms: {terms}."),
            format!("{} a year on your cap from the day it's matched.", money(s.offer.apy)),
            "You can change your answer until then. Once matched it's a signed deal: cutting him later leaves dead money.",
            "Match it",
        );
    }
    // The pick his tender named (`pro::market::offer_sheets`).
    let round = match s.tender {
        Tender::First => Some(1),
        Tender::Second => Some(2),
        Tender::Original => w.people[i].pro.as_ref().and_then(|c| c.draft).map(|x| x.1),
        Tender::RightOfFirstRefusal => None,
    };
    said(
        format!("Let {who} go to the {club}?"),
        format!("At {when} he signs their offer sheet: {terms}."),
        match round {
            Some(r) => format!("You get their round {r} pick in the {} draft.", w.year),
            None => "You get nothing back: his tender named no pick.".into(),
        },
        "You can change your answer until then.",
        "Let him go",
    )
}

/// A player's cut on a day of its own (summer start, lane SS4): what it
/// will do and the day it lands. A plan the desk would refuse asks nothing
/// (the command says why).
pub fn plan_cut(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::front_office::planned::{self, Who};
    let id = id(a)?;
    let who = Who::Player(id);
    let p = planned::preview(w, who, crate::lane_planned::when(a).ok()?).ok()?;
    let name = name(w, Some(id));
    let man = &w.people[folk::person(w, id)?];
    let costs = fc::cut_costs(w, man, man.college?);
    let myself = a.get("myself").and_then(Value::as_bool).unwrap_or(p.myself);
    let teller = match planned::teller(w, id) {
        _ if myself => "You tell him yourself that day".into(),
        Some(t) => format!("{t}, his position coach, tells him that day"),
        None => "Your staff tells him that day".into(),
    };
    said(
        format!("Plan to cut {name}?"),
        format!(
            "He's cut {}, at 5 PM. Until then he isn't told; your staff knows. {teller}, and he's free to find a new school through the transfer portal.",
            planned::day_words(w, &p)
        ),
        format!("{costs} Next fall's count leaves him out from today."),
        "You can take it off any time before it lands. A line reminds you a week ahead and again that morning.",
        if planned::of(w, who).is_some() { "Change the plan" } else { "Plan it" },
    )
}

/// A coach's release on a day of its own (summer start, lane SS4).
pub fn plan_release(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::front_office::planned::{self, Who};
    let c = num(a, "coach")? as usize;
    let who = Who::Coach(c);
    let p = planned::preview(w, who, crate::lane_planned::when(a).ok()?).ok()?;
    let owed = planned::owed_then(w, &p, c);
    said(
        format!("Plan to let {} go?", planned::name(w, who)),
        format!(
            "You let him go {}, at 5 PM. Until then he isn't told and he coaches on. The talk is on your calendar that morning; hold it or not, he's gone by five.",
            planned::day_words(w, &p)
        ),
        if owed > 0.0 {
            format!("About {} of his deal, owed on that day.", money(owed))
        } else {
            "You'll owe him nothing.".to_string()
        },
        "You can take it off any time before it lands. If another school hires him first, the plan is off and you owe him nothing.",
        if planned::of(w, who).is_some() { "Change the plan" } else { "Plan it" },
    )
}

/// The men a cutdown plan will cut (`fo_plan`'s `cut` of "release" or
/// "squad"): yours, and for the practice squad only men who can go there,
/// as each man's id and row. None when it cuts nobody, and once the final
/// cuts are made (from then on a man is released on the day). The question
/// and the promises it would break (`big::word`) both read it.
pub(crate) fn plan_cuts(w: &World, a: &Value) -> Option<(bool, Vec<(u32, usize)>)> {
    if roster::cuts_made(w) {
        return None;
    }
    let squad = match a.get("cut").and_then(Value::as_str) {
        Some("release") => false,
        Some("squad") => true,
        _ => return None,
    };
    let t = my_club(w)?;
    let list: Vec<u32> = if a.get("ids").is_some() { ids(a) } else { id(a).into_iter().collect() };
    let men: Vec<(u32, usize)> = list
        .iter()
        .filter_map(|&id| folk::person(w, id).map(|i| (id, i)))
        .filter(|&(_, i)| w.people[i].pro.as_ref().is_some_and(|c| c.team == Some(t)))
        .filter(|&(_, i)| !squad || roster::squad_ok(w, i))
        .collect();
    (!men.is_empty()).then_some((squad, men))
}

/// Your call on the cut to 53 for one man or many (the move bar's ticked
/// players, `ids`): a cut, or a cut with a try for the practice squad, made
/// at the cutdown. Keeping a man or handing him back to your staff asks
/// nothing.
pub fn fo_plan(w: &World, a: &Value) -> Option<Said> {
    let (squad, men) = plan_cuts(w, a)?;
    let men: Vec<usize> = men.into_iter().map(|(_, i)| i).collect();
    let when = format!("at {}, cutdown day,", at(w, w.dates.cutdown));
    let (dead, saves) = men
        .iter()
        .filter_map(|&i| crate::lane_frontoffice::nfl::cut_dead(w, i))
        .fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
    let cost = format!(
        "{} dead money; {} {} this year.",
        money(dead),
        if saves >= 0.0 { "saves" } else { "costs" },
        money(saves.abs())
    );
    let (title, what) = match (men.len(), squad) {
        (1, false) => (
            format!("Cut {} at the cutdown?", w.people[men[0]].name),
            format!("Your call stands: {when} he's released, free to sign with any club."),
        ),
        (1, true) => (
            format!("Cut {} and try for the practice squad?", w.people[men[0]].name),
            format!(
                "Your call stands: {when} he's released, and if no club claims him he signs to your practice squad."
            ),
        ),
        (n, false) => (
            format!("Cut {n} players at the cutdown?"),
            format!("Your call stands: {when} they're released, free to sign with any club."),
        ),
        (n, true) => (
            format!("Cut {n} players and try for the practice squad?"),
            format!("Your call stands: {when} they're released, and each no club claims signs to your practice squad."),
        ),
    };
    said(
        title,
        what,
        cost,
        "You can change your call until then; once the cuts are filed, it can't be taken back.",
        if squad { "Make the call" } else { "Plan the cut" },
    )
}

/// A squad player you stop protecting (protecting one asks nothing): from
/// the next Tuesday's moves any club can sign him to its 53.
pub fn fo_protect(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    if flag(a, "on") || !w.front_office.roster.protect.contains(&id) {
        return None;
    }
    let from = match roster::protect_from(w) {
        Some(m) => format!("From Tuesday's moves at {}", at(w, m)),
        None => "From next season's cutdown".into(),
    };
    said(
        format!("Stop protecting {}?", name(w, Some(id))),
        format!("{from}, any club can sign him to its 53, and you get nothing back."),
        "",
        "You can protect him again before then.",
        "Stop protecting him",
    )
}

/// A bid in the supplemental draft (through 2019; taking a bid back asks
/// nothing): the league opens the bids on its day, and the club that takes
/// him gives up that round's pick in the next draft.
pub fn supp_bid(w: &World, a: &Value) -> Option<Said> {
    let round = num(a, "round").unwrap_or(0).min(7);
    let day = afm_engine::world::scouting::supp::date(w.year);
    if round == 0 || w.year > 2019 || w.today >= day {
        return None;
    }
    said(
        format!("Bid a round {round} pick for {}?", name(w, id(a))),
        format!(
            "Your bid goes to the league in secret. On {} the bids are opened: the earliest round wins, ties go to the worse record.",
            day_of(w, day)
        ),
        format!("If he's yours, you give up your round {round} pick in the {} draft.", w.year + 1),
        "You can change or take back your bid until then. Once he's yours, the pick is gone.",
        "Put in the bid",
    )
}

/// Money in a pot's words: "$40k revenue share and a $10k collective deal
/// a year" in two pots (from 1 July 2025; a pot at nothing left out),
/// "$40k a year" before.
fn nil_words(two: bool, school: f64, coll: f64) -> String {
    match (two, school >= 0.5, coll >= 0.5) {
        (true, true, true) => {
            format!("{} revenue share and a {} collective deal a year", money(school), money(coll))
        }
        (true, false, true) => format!("a {} collective deal a year", money(coll)),
        (true, true, false) => format!("{} revenue share a year", money(school)),
        (_, false, false) => "$0 a year".into(),
        _ => format!("{} a year", money(school + coll)),
    }
}

/// A money argument, as the college desk reads it.
fn cash(a: &Value, k: &str) -> Option<f64> {
    a.get(k).and_then(Value::as_f64)
}

/// A promise of NIL money to a recruit, made, changed or taken back: he and
/// his family hear it today, and if he signs with you it is his first deal,
/// paid each 1 July from his first summer with you. Your staff's word on a
/// recruit who can't sign as things stand comes with it (hands-on J17).
/// Clearing a promise he never had asks nothing.
pub fn recruit_promise(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let i = folk::person(w, id)?;
    let j = fc::paying(w)?;
    let today = w.today;
    if !afm_engine::world::ncaa::nil_era(today.year()) && today < Date::ymd(afm_engine::world::ncaa::NIL_START, 7, 1) {
        return None;
    }
    let two = afm_engine::world::ncaa::two_pots(today);
    let (nil, coll) = (cash(a, "nil"), cash(a, "coll"));
    if nil.is_some_and(|x| x < 0.0) || coll.is_some_and(|x| x < 0.0) || (coll.is_some() && !two) {
        return None;
    }
    let row = w.front_office.college.board.iter().find(|t| t.id == id);
    let before = row
        .filter(|t| t.nil.is_some() || t.nil_coll.is_some())
        .map(|t| (t.nil.unwrap_or(0.0), t.nil_coll.unwrap_or(0.0)));
    let who = name(w, Some(id));
    let heed = short(w, Some(id)).unwrap_or_default();
    if nil.is_none() && coll.is_none() {
        before?;
        return said(
            format!("Take back your money for {who}?"),
            format!("He and his family hear it today: your offer is the {} alone.", offer_word(w)),
            heed,
            "You can promise money again later; he hears every change.",
            "Take it back",
        );
    }
    let (s, c) = (nil.unwrap_or(0.0), coll.unwrap_or(0.0));
    let (s0, c0) = before.unwrap_or((0.0, 0.0));
    if before.is_some() && (s - s0).abs() < 0.5 && (c - c0).abs() < 0.5 {
        return None;
    }
    // What the desk itself checks (a number that doesn't fit asks
    // nothing: the desk says why). Your hunt draws on what you set aside
    // for him (SK67).
    let b = fc::budget(w, j);
    let banked = if afm_engine::world::hunt::is_yours(w, id) { b.hunt } else { 0.0 };
    if nil.is_some_and(|x| !b.fits_new(x - s0 - banked)) || coll.is_some_and(|x| !b.fits_coll(x - c0)) {
        return None;
    }
    // He is paid from the summer he arrives: a high school class's own year.
    let p = &w.people[i];
    let from = match p.stage {
        Stage::HighSchool | Stage::PrepSchool if p.class_of >= fc::payday(w).date.year() => {
            format!("paid each 1 July from {}", p.class_of)
        }
        _ => "paid each 1 July from his first summer on your roster".into(),
    };
    said(
        format!("Promise {who} {}?", nil_words(two, s, c)),
        format!(
            "He and his family hear your number today and weigh it against the other schools' money. If he signs with you, it's his first deal, {from}."
        ),
        heed,
        "You can change it later; he hears every change.",
        "Promise it",
    )
}

/// One of your players' NIL deal set on the desk: he hears it today and
/// answers, and 1 July pays it, then every 1 July after until you change
/// it. A number that doesn't fit your pots, or lowers a multi-year deal,
/// asks nothing: the desk says why.
pub fn nil_set(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::ncaa;
    let id = id(a)?;
    let j = fc::paying(w)?;
    let i = folk::person(w, id).filter(|&i| w.people[i].college == Some(j) && w.people[i].stage == Stage::College)?;
    if !ncaa::nil_era(w.today.year()) && w.today < Date::ymd(ncaa::NIL_START, 6, 1) {
        return None;
    }
    let two = ncaa::two_pots(w.today);
    let (school, coll) = (cash(a, "amount"), cash(a, "coll"));
    if school.is_none() && coll.is_none() || school.is_some_and(|x| x < 0.0) || coll.is_some_and(|x| x < 0.0) {
        return None;
    }
    if coll.is_some() && !two {
        return None;
    }
    // What the desk reads before it changes anything (`fc::put_deal`).
    let (s0, c0) = fc::deal_now(w, id).unwrap_or((0.0, 0.0));
    let (s, c) = (school.unwrap_or(s0), coll.unwrap_or(c0));
    let deal = fc::contract_of(w, id);
    // The same numbers change nothing, unless they lift a multi-year deal
    // to what NIL Go clears today.
    let lifts = deal.is_some_and(|(_, held)| s + fc::coll_cleared(w, j, id, c) > held + 0.5);
    if (s - s0).abs() < 0.5 && (c - c0).abs() < 0.5 && !lifts {
        return None;
    }
    if deal.is_some() && (s < s0 - 0.5 || c < c0 - 0.5) {
        return None;
    }
    let b = fc::budget(w, j);
    if school.is_some_and(|x| x > s0 + 0.5 && !b.fits(x - s0))
        || coll.is_some_and(|x| x > c0 + 0.5 && !b.fits_coll(x - c0))
    {
        return None;
    }
    let pay = fc::payday(w);
    said(
        format!("Set {}'s deal at {}?", w.people[i].name, nil_words(two, s, c)),
        format!(
            "He hears it today and answers. It's paid at {}, then every 1 July after until you change it.",
            at(w, pay)
        ),
        if s + c < s0 + c0 - 0.5 { "A cut lands with him today, before the money does." } else { "" },
        "You can change it until then.",
        "Set it",
    )
}

/// A quiet NIL cut (summer start, section 9): next July's deal cut on the
/// books today, the money free at once, and the man told when his season
/// is over. Only who tells him changing asks nothing, nor a plan the desk
/// would refuse (it says why).
pub fn nil_quiet(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::front_office::quiet_cut;
    let id = id(a)?;
    let (school, coll) = (cash(a, "amount"), cash(a, "coll"));
    if school.is_none() && coll.is_none() && quiet_cut::of(w, id).is_some() {
        return None;
    }
    let q = quiet_cut::preview(w, id, school, coll).ok()?;
    let i = folk::person(w, id)?;
    let two = afm_engine::world::ncaa::two_pots(w.today);
    let name = w.people[i].name.clone();
    let myself = a.get("myself").and_then(Value::as_bool).or(quiet_cut::of(w, id).map(|x| x.myself)).unwrap_or(false);
    let teller = if myself { "You tell him yourself" } else { "His position coach tells him" };
    said(
        format!("Cut {name}'s deal quietly to {}?", nil_words(two, q.to.0, q.to.1)),
        format!(
            "His deal for next July drops on your books today, from {} to {}: the money is yours for recruits and transfers now. He isn't told yet. {teller} on {} (the day after your last game, no later than a week before the winter window).",
            money(q.was.0 + q.was.1),
            money(q.to.0 + q.to.1),
            afm_engine::calendar::date_text(q.on)
        ),
        "When he hears, he answers as he would any cut, and a deal well under his worth pushes him toward the portal. Your staff who know may let it slip first: then he hears it from someone else and trusts you a little less.",
        "You can take it off until he's told, if the money is still on the books.",
        if q.again { "Change the plan" } else { "Plan it" },
    )
}

/// The going rate in every empty box on the NIL desk: what 1 July pays them.
pub fn nil_usual(w: &World, _: &Value) -> Option<Said> {
    let j = fc::paying(w)?;
    let two = afm_engine::world::ncaa::two_pots(w.today);
    let empty = |id: u32, coll: bool| fc::deal_now(w, id).is_none_or(|d| if coll { d.1 } else { d.0 } <= 0.0);
    let mut boxes: Vec<f64> =
        fc::usual_deals(w, j).into_iter().filter(|x| empty(x.0, false) && x.1 >= 500.0).map(|x| x.1).collect();
    if two {
        boxes.extend(fc::collective_deals(w, j).into_iter().filter(|x| empty(x.0, true) && x.1 >= 500.0).map(|x| x.1));
    }
    if boxes.is_empty() {
        return None;
    }
    let n = boxes.len();
    said(
        format!("Fill {} at the going rate?", noun(n, "empty box", "empty boxes")),
        format!(
            "Each gets the usual split for his role, rounded to $500, as far as your pots go. Nobody is singled out, so nobody answers. 1 July pays them at {}.",
            at(w, fc::payday(w))
        ),
        format!("About {} a year in all.", money(boxes.iter().sum())),
        "You can change any of them until then.",
        "Fill them",
    )
}

/// Every deal on the desk set to nothing (multi-year deals stand): 1 July
/// pays them nothing until you set them again.
pub fn nil_clear(w: &World, _: &Value) -> Option<Said> {
    let j = fc::paying(w)?;
    let n = w.programs[j]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| p.stage == Stage::College && p.college == Some(j))
        .filter(|p| fc::contract_of(w, p.player.id).is_none())
        .count();
    if n == 0 {
        return None;
    }
    said(
        "Clear every deal?".into(),
        format!(
            "Every box on the roster goes to $0: {} paid nothing at {} until you set {} again. Multi-year deals stand.",
            noun(n, "player is", "players are"),
            at(w, fc::payday(w)),
            if n == 1 { "his" } else { "theirs" }
        ),
        "A player paid under half his worth leans toward the portal.",
        "You can set each one again until then.",
        "Clear them",
    )
}

/// A multi-year NIL deal (from July 2025): for one of your players he signs
/// it today, guaranteed through its last money year; for a recruit or a
/// transfer it is the term of your promise, his if he signs. One year asks
/// nothing, nor a term he won't take.
pub fn nil_term(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::nil_bid;
    let id = id(a)?;
    let j = fc::paying(w)?;
    let years = num(a, "years")?.min(9) as u8;
    if !afm_engine::world::ncaa::two_pots(w.today) || !(1..=4).contains(&years) {
        return None;
    }
    let i = folk::person(w, id)?;
    let who = w.people[i].name.clone();
    let on_roster = w.people[i].college == Some(j) && w.people[i].stage == Stage::College;
    if !on_roster {
        let desk = &w.front_office.college;
        let had = desk
            .board
            .iter()
            .map(|t| (t.id, t.years))
            .chain(desk.portal.iter().map(|t| (t.id, t.years)))
            .find(|x| x.0 == id)?
            .1;
        if had.max(1) == years {
            return None;
        }
        let (title, what) = if years >= 2 {
            (
                format!("Guarantee your money to {who} for {years} years?"),
                format!("If he signs with you, your number is guaranteed for {years} years, paid each 1 July."),
            )
        } else {
            (
                format!("Make your money to {who} one year at a time?"),
                "If he signs with you, your number is paid one year at a time, and each year's is yours to set."
                    .to_string(),
            )
        };
        return said(title, what, "", "You can change the term until he signs.", "Set the term");
    }
    // What `fc::set_term` signs: his deal as it stands, if he takes the term.
    let year = fc::deals_year(w);
    if years < 2
        || fc::contract_of(w, id).is_some()
        || (afm_engine::world::eligibility::seasons_open(w, &w.people[i], w.programs[j].division, year) as u8) < years
        || nil_bid::term_taken(nil_bid::guarantee(&w.people[i]), years) < 2
    {
        return None;
    }
    let (s, c) = fc::deal_now(w, id).unwrap_or((0.0, 0.0));
    if s + fc::coll_cleared(w, j, id, c) <= 0.0 {
        return None;
    }
    said(
        format!("Sign {who} to a {years}-year NIL deal?"),
        format!(
            "He signs today: his deal as it stands ({}) is guaranteed through the {} money year.",
            nil_words(true, s, c),
            year + years as i32 - 1
        ),
        "You can raise it later, never lower it, until it runs out.",
        "It can't be taken back: cutting him ends it with no buyout.",
        "Sign it",
    )
}
