//! Front office: the college desk's commands (lane 10). The recruiting
//! board, offers, visits, the transfer portal and NIL for your program,
//! through `afm_engine::world::front_office::college`. Every rating is
//! your staff's read as a range, potential only in words, and a recruit's
//! interest in your staff's words, never a number.

use afm_engine::calendar::date_text;
use afm_engine::calendar::day_text;
use afm_engine::same::Same;
use std::collections::HashMap;

use afm_engine::calendar::Date;
use afm_engine::player::PlayingTime;
use afm_engine::positions::Position;
use afm_engine::world::deadlines::yours;
use afm_engine::world::folk::Team;
use afm_engine::world::folk::claims::Group as PullGroup;
use afm_engine::world::front_office::college::{self as desk, Source, Standing, VisitKind, VisitState};
use afm_engine::world::front_office::{Duty, Owner, chain, dollars, places, portal, walk_ons as walk};
use afm_engine::world::program::NilTrend;
use afm_engine::world::{Person, Stage, Visit, World, class_rank, geo, ncaa};
use serde_json::{Value, json};

use crate::views::{self, TeamRef};
use crate::{Game, Reply, colors, reads};
use afm_engine::world::counts;

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let reply = match cmd {
        "recruit_board" => with(game, board),
        "recruit_map" => with(game, map),
        "recruit_area" => set_area(game, args),
        "recruit_file" => with_args(game, args, file),
        "recruit_date_read" => with_args(game, args, super::dates::read),
        "visits_desk" => with(game, visits),
        "visit_options" => with_args(game, args, visit_choice),
        "portal_desk" => with_args(game, args, portal),
        "portal_file" => with_args(game, args, portal_file),
        "portal_call" => portal_call(game, args),
        "recruit_call" | "recruit_message" => recruit_reach(game, cmd, args),
        "nil_desk" => with(game, nil),
        "nil_player" => with_args(game, args, nil_player),
        "walkons_desk" => with(game, walk_ons),
        "recruit_chain" => with(game, chain_view),
        "chain_sign" | "chain_decline" | "chain_sign_all" | "chain_back" => chain_act(game, cmd, args),
        "recruit_add"
        | "recruit_remove"
        | "recruit_move"
        | "recruit_priority"
        | "recruit_offer"
        | "recruit_offer_many"
        | "recruit_force"
        | "recruit_pull"
        | "recruit_pull_many"
        | "recruit_remove_many"
        | "recruit_reset"
        | "recruit_promise"
        | "recruit_date_set"
        | "recruit_date_more"
        | "recruit_date_stand"
        | "recruit_date_off"
        | "visit_set"
        | "visit_cancel"
        | "portal_offer"
        | "portal_pull"
        | "portal_force"
        | "portal_forget"
        | "portal_contact"
        | "portal_visit_set"
        | "portal_visit_cancel"
        | "keep_talk"
        | "nil_set"
        | "nil_quiet"
        | "nil_quiet_off"
        | "nil_agreed"
        | "nil_term"
        | "nil_usual"
        | "nil_clear"
        | "college_duty"
        | "college_fill"
        | "college_cut"
        | "college_scholarship"
        | "tryout_hold"
        | "tryout_keep" => act(game, cmd, args),
        _ => return None,
    };
    Some(reply)
}

/// Your word on the chain's list (SK26, SK31).
fn chain_act(game: &mut Game, cmd: &str, args: &Value) -> Reply {
    let w = game.world.as_mut().ok_or("No world is loaded.")?;
    program(w)?;
    desk::ready(w);
    let text = match cmd {
        "chain_sign" => chain::sign(w, id_arg(args)?)?,
        "chain_decline" => chain::decline(w, id_arg(args)?)?,
        "chain_back" => chain::back_on_board(w, id_arg(args)?)?,
        _ => chain::sign_all(w)?,
    };
    Ok(json!({ "text": text }))
}

/// You call an entrant: the call is a scene, opened on its page.
fn portal_call(game: &mut Game, args: &Value) -> Reply {
    let w = game.world.as_mut().ok_or("No world is loaded.")?;
    program(w)?;
    desk::ready(w);
    let sid = portal::call(w, id_arg(args)?)?;
    Ok(json!({ "scene": sid }))
}

/// You call or message a high school recruit (talk facts L6): the talk is
/// a scene, opened on its page.
fn recruit_reach(game: &mut Game, cmd: &str, args: &Value) -> Reply {
    let w = game.world.as_mut().ok_or("No world is loaded.")?;
    program(w)?;
    desk::ready(w);
    let id = id_arg(args)?;
    let sid = if cmd == "recruit_call" {
        afm_engine::world::folk::reach::call(w, id)?
    } else {
        afm_engine::world::folk::reach::message(w, id)?
    };
    Ok(json!({ "scene": sid }))
}

fn with(game: &mut Game, f: fn(&World, usize) -> Reply) -> Reply {
    let w = game.world.as_mut().ok_or("No world is loaded.")?;
    desk::ready(w);
    let w: &World = w;
    // A desk view reads the NIL medians for many men: one read (SP7), of
    // the kept college lists rather than everyone.
    let _kept = afm_engine::world::NilKept::screen(w);
    f(w, program(w)?)
}

fn with_args(game: &mut Game, args: &Value, f: fn(&World, usize, &Value) -> Reply) -> Reply {
    let w = game.world.as_mut().ok_or("No world is loaded.")?;
    desk::ready(w);
    let w: &World = w;
    let _kept = afm_engine::world::NilKept::screen(w);
    f(w, program(w)?, args)
}

fn program(w: &World) -> Result<usize, String> {
    match views::mine(w) {
        Some(TeamRef::College(j)) => Ok(j),
        _ => Err("The college desk is for a college head coach.".into()),
    }
}

/// Your staff's word on a recruit who can't sign with your program as
/// things stand (hands-on lane J17, `desk::short_of_line`): the reason under
/// the "Can't sign yet" pill and the line in the dialog before you spend an
/// offer, a visit, a promise or your own time on him. None at another seat.
pub(crate) fn cant_sign(w: &World, i: usize) -> Option<String> {
    match views::mine(w) {
        Some(TeamRef::College(j)) => desk::short_of_line(w, j, i),
        _ => None,
    }
}

fn id_arg(args: &Value) -> Result<u32, String> {
    args.get("id").and_then(Value::as_u64).map(|v| v as u32).ok_or_else(|| "Missing id.".into())
}

/// The setup's "Start with no offers out" (a college head seat): the old
/// staff's offers to recruits who haven't signed are pulled on your first
/// day and leave your board.
pub(crate) fn start_clean(w: &mut World, args: &Value) {
    if args.get("no_offers").and_then(Value::as_bool) == Some(true)
        && matches!(views::mine(w), Some(TeamRef::College(_)))
    {
        desk::start_clean(w);
    }
}

fn ids_arg(args: &Value) -> Result<Vec<u32>, String> {
    let ids: Vec<u32> = args
        .get("ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).map(|v| v as u32).collect())
        .unwrap_or_default();
    if ids.is_empty() { Err("Tick at least one recruit.".into()) } else { Ok(ids) }
}

fn money_arg(args: &Value, k: &str) -> Option<f64> {
    args.get(k).and_then(Value::as_f64)
}

/// Every action: the desk's answer in words, for a toast.
fn act(game: &mut Game, cmd: &str, args: &Value) -> Reply {
    let w = game.world.as_mut().ok_or("No world is loaded.")?;
    let j = program(w)?;
    desk::ready(w);
    let text = match cmd {
        "recruit_add" => desk::add(w, id_arg(args)?)?,
        "recruit_remove" => desk::remove(w, id_arg(args)?)?,
        "recruit_move" => {
            let to = args.get("to").and_then(Value::as_u64).ok_or("Missing place.")? as usize;
            desk::reorder(w, id_arg(args)?, to)?
        }
        "recruit_priority" => {
            desk::set_priority(w, id_arg(args)?, args.get("on").and_then(Value::as_bool).unwrap_or(true))?
        }
        "recruit_offer" => desk::offer(w, id_arg(args)?)?,
        // The board's ticks: every offer in one call, with one confirm and
        // one answer (big actions, lane A1).
        "recruit_offer_many" => {
            let ids = ids_arg(args)?;
            let mut why = None;
            let n = ids.iter().filter(|&&id| desk::offer(w, id).map_err(|e| why = Some(e)).is_ok()).count();
            let noun = afm_engine::world::folk::noun;
            match (n, why) {
                (0, Some(e)) => return Err(e),
                (n, None) => format!("{n} {} out.", noun(n, "offer")),
                (n, Some(e)) => format!("{n} {} out; {} not: {e}", noun(n, "offer"), ids.len() - n),
            }
        }
        "recruit_force" => desk::take_yes(w, id_arg(args)?)?,
        "recruit_pull" => desk::pull(w, id_arg(args)?)?,
        // The board's ticks, and the fresh start's reset of the old staff's offers.
        "recruit_pull_many" => desk::pull_many(w, &ids_arg(args)?)?,
        "recruit_remove_many" => {
            let ids = ids_arg(args)?;
            let n = ids.iter().filter(|&&id| desk::remove(w, id).is_ok()).count();
            let noun = afm_engine::world::folk::noun;
            match (n, ids.len() - n) {
                (0, _) => {
                    return Err("Pull their offers first: a recruit holding your offer stays on the board.".into());
                }
                (n, 0) => format!("Took {n} {} off your board.", noun(n, "recruit")),
                (n, k) => {
                    format!("Took {n} {} off your board; {k} still holding your offer stayed.", noun(n, "recruit"))
                }
            }
        }
        "recruit_reset" => desk::reset_board(w, args.get("keep_commits").and_then(Value::as_bool).unwrap_or(false))?,
        "recruit_promise" => desk::set_promise(w, id_arg(args)?, money_arg(args, "nil"), money_arg(args, "coll"))?,
        // A day on his offer (`docs/design/exploding-offers.md`): set it,
        // give him more time, hold him to it, take it off.
        "recruit_date_set" => yours::set(w, id_arg(args)?, super::dates::day_arg(args)?, super::dates::ask_arg(args)?)?,
        "recruit_date_more" => yours::extend(w, id_arg(args)?, super::dates::day_arg(args)?)?,
        "recruit_date_stand" => yours::stand(w, id_arg(args)?)?,
        "recruit_date_off" => yours::take_off(w, id_arg(args)?)?,
        "visit_set" | "visit_cancel" => {
            let kind =
                args.get("kind").and_then(Value::as_str).and_then(VisitKind::from_key).ok_or("Missing visit kind.")?;
            if cmd == "visit_cancel" {
                desk::cancel_visit(w, id_arg(args)?, kind)?
            } else {
                let d = args.get("date").and_then(Value::as_i64).ok_or("Missing date.")? as i32;
                match desk::set_visit(w, id_arg(args)?, kind, Date(d)) {
                    Ok(t) => t,
                    // A no is an answer, not an error: the screen shows it.
                    Err(t) => return Ok(json!({ "text": t, "declined": true })),
                }
            }
        }
        "portal_force" => portal::take_yes(w, id_arg(args)?)?,
        "portal_offer" => desk::portal_offer(w, id_arg(args)?, money_arg(args, "nil"), money_arg(args, "coll"))?,
        // A multi-year NIL deal (the new NIL scheme, item 12): the years on
        // a recruit's promise, a transfer's offer, or one of your players'.
        "nil_term" => {
            let years = args.get("years").and_then(Value::as_u64).ok_or("Missing years.")?;
            desk::set_term(w, id_arg(args)?, years.min(9) as u8)?
        }
        "portal_pull" => desk::portal_pull(w, id_arg(args)?)?,
        "portal_forget" => desk::portal_forget(w, id_arg(args)?)?,
        "portal_contact" => desk::portal_contact(w, id_arg(args)?)?,
        "portal_visit_set" | "portal_visit_cancel" => {
            let kind =
                args.get("kind").and_then(Value::as_str).and_then(VisitKind::from_key).ok_or("Missing visit kind.")?;
            if cmd == "portal_visit_cancel" {
                portal::cancel_visit(w, id_arg(args)?, kind)?
            } else {
                let d = args.get("date").and_then(Value::as_i64).ok_or("Missing date.")? as i32;
                match portal::set_visit(w, id_arg(args)?, kind, Date(d)) {
                    Ok(t) => t,
                    Err(t) if !t.starts_with("He isn't") && !t.starts_with("A ") && !t.starts_with("Offer") => {
                        return Ok(json!({ "text": t, "declined": true }));
                    }
                    Err(t) => return Err(t),
                }
            }
        }
        "keep_talk" => desk::keep_talk(w, id_arg(args)?)?,
        "college_cut" => desk::cut(w, id_arg(args)?)?,
        "college_scholarship" => walk::award(w, id_arg(args)?)?,
        "tryout_hold" => walk::hold_tryout(w)?,
        "tryout_keep" => walk::keep(w, id_arg(args)?)?,
        "nil_set" => desk::set_deal(w, id_arg(args)?, money_arg(args, "amount"), money_arg(args, "coll"))?,
        // A quiet cut (summer start, section 9): next July's deal cut on the
        // books today, kept from him until his season is over.
        "nil_quiet" => afm_engine::world::front_office::quiet_cut::plan(
            w,
            id_arg(args)?,
            money_arg(args, "amount"),
            money_arg(args, "coll"),
            args.get("myself").and_then(Value::as_bool),
        )?,
        // Less pay he agreed to in a talk: his own yes, so no answer to it.
        "nil_agreed" => afm_engine::world::folk::persona::negotiate::pay_cut::set_college(
            w,
            id_arg(args)?,
            money_arg(args, "amount").ok_or("No number.")?,
        )?,
        "nil_quiet_off" => afm_engine::world::front_office::quiet_cut::take_off(w, id_arg(args)?)?,
        "nil_usual" => {
            let (n, blank) = desk::set_usual_deals(w)?;
            let noun = afm_engine::world::folk::noun;
            if blank == 0 {
                "Every box already has a number.".into()
            } else if n == blank {
                format!("{n} empty {} filled at the going rate. Adjust any of them.", noun(n, "box"))
            } else {
                let rest = blank - n;
                format!(
                    "{n} of {blank} empty boxes filled at the going rate. {rest} {} still {} nothing: the going rate is under $500, or the pot has too little left.",
                    noun(rest, "box"),
                    if rest == 1 { "pays" } else { "pay" }
                )
            }
        }
        "nil_clear" => {
            let n = desk::clear_deals(w)?;
            format!(
                "{n} {} set to nothing. Each pays nothing on 1 July until you set it.",
                afm_engine::world::folk::noun(n, "deal")
            )
        }
        "college_duty" => {
            let duty = args.get("duty").and_then(Value::as_str).and_then(Duty::from_key).ok_or("Missing duty.")?;
            if duty == Duty::Nil {
                return Err("NIL is always yours: you set every player's money.".into());
            }
            if !matches!(duty, Duty::Board | Duty::Visits | Duty::Portal) {
                return Err("That duty isn't the college desk's.".into());
            }
            let yours = args.get("owner").and_then(Value::as_str) == Some("you");
            let was = w.front_office.owner(duty);
            w.front_office.set_owner(duty, if yours { Owner::You } else { Owner::Staff });
            if duty == Duty::Board && yours && was == Owner::Staff {
                // Taking the board back: your staff's offers become yours.
                desk::seed(w, j);
            }
            let who = desk::coordinator_name(w, j);
            if yours {
                format!("{}: yours now.", duty.name())
            } else {
                format!("{}: your staff's now. {}", duty.name(), staff_line(&who, duty))
            }
        }
        "college_fill" => {
            let on = args.get("on").and_then(Value::as_bool).unwrap_or(true);
            w.front_office.fill_board = on;
            if on {
                "Your coordinator fills the spots your board leaves open.".into()
            } else {
                "Only your own offers go out.".into()
            }
        }
        _ => return Err(format!("Unknown command: {cmd}")),
    };
    Ok(json!({ "text": text }))
}

fn staff_line(who: &str, d: Duty) -> String {
    match d {
        Duty::Board => format!("{who} ranks the board; his offers and pulls wait for your signature each week."),
        Duty::Visits => format!("{who} brings the board's top names in for visits."),
        Duty::Portal => {
            "Your staff watches the transfers at your thin spots and chases the ones its tape calls fits.".into()
        }
        _ => "Your collective pays the roster by what each player means to the team.".into(),
    }
}

// --- Words ------------------------------------------------------------------------------

/// The services' stars (a kicker, punter or snapper gets 3 at most from
/// them; his specialist camps' own stars are shown beside).
/// The offer chain (SK26-SK31): your staff's recommendations waiting for
/// your word, the ones you answered, and the recruits they passed on.
fn chain_view(w: &World, _j: usize) -> Reply {
    let c = &w.front_office.chain;
    let who = |id: u32| -> Option<(usize, &Person)> {
        let k = views::person_index(w, id)?;
        Some((k, &w.people[k]))
    };
    let coach = |c: usize| json!({ "id": c, "name": w.coaches.get(c).map(|x| x.name.as_str()).unwrap_or("") });
    let argue = |n: u8| match n {
        15.. => "Bangs the table for him",
        9..=14 => "Wants him",
        _ => "Would take him",
    };
    let rec = |r: &chain::Rec| -> Option<Value> {
        let (k, p) = who(r.id)?;
        Some(json!({
            "id": r.id, "name": p.name, "pos": p.player.position.name(), "cls": views::class_text(w, p),
            "stars": stars_of(p), "hs": hs_brief(w, p.hs), "coach": coach(r.coach),
            "film": r.film.map(coach), "date": day_text(r.date), "read": [r.read.0, r.read.1], "line": r.line,
            "now": reads::overall(w, k).json(), "yours": reads::mine(w, k).json(),
            "conviction": r.conviction, "argue": argue(r.conviction), "why": r.why, "gem": r.gem, "pull": r.pull,
            "answer": format!("{:?}", r.answer), "answered": r.answered.map(day_text),
        }))
    };
    let waiting: Vec<Value> = chain::waiting(w).into_iter().filter_map(rec).collect();
    let answered: Vec<Value> =
        c.recs.iter().rev().filter(|r| r.answer != chain::Answer::Waiting).take(30).filter_map(rec).collect();
    let passed: Vec<Value> = c
        .passed
        .iter()
        .rev()
        .filter_map(|x| {
            let (k, p) = who(x.id)?;
            Some(json!({
                "id": x.id, "name": p.name, "pos": p.player.position.name(), "cls": views::class_text(w, p),
                "stars": x.stars, "hs": hs_brief(w, p.hs), "coach": coach(x.coach), "date": day_text(x.date),
                "why": x.why, "then": [x.read.0, x.read.1], "now": reads::overall(w, k).json(),
                "yours": reads::mine(w, k).json(), "flag": x.flag, "back": x.back,
                "where": views::where_now(w, p),
            }))
        })
        .collect();
    let gems = waiting.iter().filter(|r| r["gem"] == true).count();
    Ok(json!({
        "board_yours": chain::board_is_yours(w),
        "waiting": waiting, "answered": answered, "passed": passed, "gems": gems,
        "flags": c.passed.iter().filter(|x| x.flag).count(),
    }))
}

fn stars_of(p: &Person) -> u8 {
    p.stars
}

fn camp_stars(p: &Person) -> Option<u8> {
    (p.player.position.is_specialist() && p.camp_stars > 0 && p.camp_stars != p.stars).then_some(p.camp_stars)
}

fn name(w: &World, j: usize) -> String {
    w.program_name(j).to_string()
}

pub(super) fn brief(w: &World, j: usize) -> Value {
    views::team_brief(w, TeamRef::College(j))
}

fn hs_brief(w: &World, h: usize) -> Value {
    views::team_brief(w, TeamRef::HighSchool(h))
}

fn month(d: Date) -> &'static str {
    afm_engine::calendar::month_name(d.month())
}

fn standing_key(s: Standing) -> &'static str {
    match s {
        Standing::Open => "open",
        Standing::CommittedHere => "committed",
        Standing::SignedHere => "signed",
        Standing::CommittedElsewhere => "committed_elsewhere",
        Standing::SignedElsewhere => "signed_elsewhere",
        Standing::Enrolled => "enrolled",
        Standing::Gone => "gone",
    }
}

fn source_word(s: Source) -> &'static str {
    match s {
        Source::You => "You",
        Source::Coordinator => "Coordinator",
        Source::Inherited => "Staff, before you",
    }
}

/// The services' public ranks of a class as last printed (update 2, minor
/// bug 14): by position nationally, in each state, and overall.
struct Ranks {
    by_id: HashMap<u32, (u32, u32, u32)>,
}

impl Ranks {
    fn new(w: &World, classes: &[i32]) -> Ranks {
        let mut by_id = HashMap::new();
        for &c in classes {
            let Some(r) = afm_engine::world::scouting::services::class_ranks(w, c) else { continue };
            let mut pos = [0u32; afm_engine::positions::POSITION_COUNT];
            let mut state: HashMap<usize, u32> = HashMap::new();
            for (n, &id) in r.ids.iter().enumerate() {
                let Some(i) = afm_engine::world::scouting::place(w, id) else { continue };
                let p = &w.people[i];
                let k = p.player.position.index();
                pos[k] += 1;
                let st = state.entry(p.home_state).or_insert(0);
                *st += 1;
                by_id.insert(id, (pos[k], *st, n as u32 + 1));
            }
        }
        Ranks { by_id }
    }

    fn text(&self, w: &World, p: &Person) -> String {
        match self.by_id.get(&p.player.id) {
            Some(&(k, s, _)) => {
                let st = w.states.get(p.home_state).map_or("", |x| x.code.as_str());
                format!("No. {k} {} · No. {s} in {}", p.player.position.name(), views::state_name(st))
            }
            None => "Unranked by the services".into(),
        }
    }

    fn overall(&self, p: &Person) -> Option<u32> {
        self.by_id.get(&p.player.id).map(|r| r.2)
    }
}

/// Your staff's read of a recruit and its potential words, from his
/// scouting file (minor bug 54: the same read every screen shows), and
/// your own read beside it (SK23).
fn staff_read(w: &World, p: &Person) -> (Value, Value, Value) {
    let Some(k) = views::person_index(w, p.player.id) else { return (Value::Null, Value::Null, Value::Null) };
    let s = reads::seen(w, k);
    (s.overall().json(), reads::potential_words(w, k), s.mine().json())
}

/// The coach who reads him: his position coach on your staff.
fn reader_name(w: &World, j: usize, pos: Position) -> String {
    let prog = &w.programs[j];
    let g = afm_engine::world::coach::Group::of(pos);
    prog.position_coaches[g as usize]
        .or(if g.offense() { prog.oc } else { prog.dc })
        .map_or_else(|| "your staff".to_string(), |c| w.coaches[c].name.clone())
}

fn reader_role(w: &World, j: usize, pos: Position) -> String {
    let prog = &w.programs[j];
    let g = afm_engine::world::coach::Group::of(pos);
    match prog.position_coaches[g as usize] {
        Some(_) => g.coach_title().to_string(),
        None if g.offense() => "offensive coordinator".into(),
        None => "defensive coordinator".into(),
    }
}

/// His interest in your program in your staff's words: a headline, a
/// tone, a reason, who leads, and your place in his race while you are in
/// it (lane J6: the same read as his file).
pub(crate) struct Interest {
    pub(crate) words: String,
    pub(crate) tone: &'static str,
    pub(crate) reason: String,
    pub(crate) leader: Option<usize>,
    pub(crate) place: Option<super::place::Line>,
}

impl Interest {
    fn new(words: impl Into<String>, tone: &'static str, reason: impl Into<String>, leader: Option<usize>) -> Interest {
        Interest { words: words.into(), tone, reason: reason.into(), leader, place: None }
    }
}

pub(crate) fn interest(w: &World, j: usize, i: usize, offered: bool) -> Interest {
    let p = &w.people[i];
    match desk::standing(&w.programs, p, j) {
        Standing::SignedHere if p.cal.signed.is_some_and(|x| x.walk_on) => {
            return Interest::new(
                "Walking on with you",
                "good",
                "A preferred walk-on: a roster place without a scholarship.",
                Some(j),
            );
        }
        Standing::SignedHere => {
            return Interest::new("Signed with you", "good", "His letter is in. He's yours.", Some(j));
        }
        Standing::Enrolled => return Interest::new("On campus", "good", "Enrolled with you.", Some(j)),
        Standing::SignedElsewhere => {
            let x = p.cal.signed.unwrap();
            return if x.walk_on {
                Interest::new(
                    format!("Walking on at {}", name(w, x.program)),
                    "bad",
                    "A preferred walk-on there: no letter, but his mind is made up.",
                    Some(x.program),
                )
            } else {
                Interest::new(
                    format!("Signed with {}", name(w, x.program)),
                    "bad",
                    "A signed letter binds him.",
                    Some(x.program),
                )
            };
        }
        Standing::Gone => return Interest::new("Off the market", "bad", "", None),
        _ => {}
    }
    // His race is live: the words, and your place in it from the same read.
    let race = desk::race_at(w, i);
    let mut it = live_interest(w, j, i, offered, &race);
    it.place = super::place::line(w, j, p.player.id, false, &race);
    it
}

/// His interest while his race is live (open, or committed to you or to
/// another school), from his race (`race`, best first).
fn live_interest(w: &World, j: usize, i: usize, offered: bool, race: &[(usize, f64)]) -> Interest {
    let p = &w.people[i];
    let first = p.name.split_whitespace().next().unwrap_or("He").to_string();
    let mine = if offered { race.iter().find(|r| r.0 == j).map(|r| r.1) } else { None };
    let yours = mine.unwrap_or_else(|| desk::appeal_of(w, i, j) - 0.12);
    let best = race.iter().find(|r| r.0 != j).copied();
    let hold = desk::hold(w, i);
    let reason = reason(w, j, i, best.map(|b| b.0));
    if let Some(c) = p.cal.commit {
        if c.0 == j {
            let pushing = best.filter(|b| b.1 > yours - 0.5 * hold);
            return match pushing {
                Some(b) => Interest::new(
                    format!("Committed to you, {} pushing", name(w, b.0)),
                    "warn",
                    format!("{} keeps calling. Keep him close.", name(w, b.0)),
                    Some(j),
                ),
                None => Interest::new(
                    "Committed to you",
                    "good",
                    format!("{first} committed on {}. He sounds settled.", day_text(c.1)),
                    Some(j),
                ),
            };
        }
        let theirs = race.iter().find(|r| r.0 == c.0).map_or(0.0, |r| r.1);
        let listening = yours > theirs - hold;
        return Interest::new(
            if listening {
                format!("Committed to {}, listening", name(w, c.0))
            } else {
                format!("Committed to {}, firm", name(w, c.0))
            },
            if listening { "warn" } else { "bad" },
            if listening {
                format!("He still takes your calls. {reason}")
            } else {
                format!("He committed on {}. It would take something big.", day_text(c.1))
            },
            Some(c.0),
        );
    }
    let Some(b) = best else {
        return Interest::new(
            if offered { "Your offer is his only one" } else { "Nobody has offered" },
            if offered { "good" } else { "" },
            reason,
            offered.then_some(j),
        );
    };
    let gap = yours - b.1;
    let other = name(w, b.0);
    if !offered {
        return Interest::new(
            if gap > -0.05 { "Would listen to an offer".to_string() } else { format!("Looking at {other}") },
            "",
            reason,
            Some(b.0),
        );
    }
    let (words, tone) = super::place::margin(gap, &other);
    Interest::new(words, tone, reason, Some(if gap > 0.025 { j } else { b.0 }))
}

/// The one thing your staff would say about where he leans (and, against
/// a school ahead of you, why you're behind): the public facts, read
/// through what his file shows pulls him (talk facts lane L7), never his
/// own wants.
fn reason(w: &World, j: usize, i: usize, rival: Option<usize>) -> String {
    let p = &w.people[i];
    let file = super::pulls::file(w, i);
    let leans = |g: PullGroup| super::pulls::leans(&file, g);
    let miles_you = desk::miles_to_campus(w, i, j);
    let decider = super::pulls::subject(w, i);
    let known = super::pulls::decider(w, i).is_some();
    let visited = |x: usize, v: Visit| p.cal.visits.iter().any(|e| e.0 == x && e.2 == v);
    if let Some(r) = rival {
        let rn = name(w, r);
        if visited(r, Visit::Official) && !visited(j, Visit::Official) {
            return format!("He took an official visit to {rn}; you haven't hosted him.");
        }
        let miles_them = desk::miles_to_campus(w, i, r);
        if leans(PullGroup::Home) && miles_them + 150.0 < miles_you {
            return format!(
                "{decider} want{} him close to home: {rn} is {:.0} miles away, you {:.0}.",
                if decider == "He" { "s" } else { "" },
                miles_them,
                miles_you
            );
        }
        if leans(PullGroup::Home) && miles_you + 150.0 < miles_them {
            return format!("Home is {miles_you:.0} miles from you: being the close school helps.");
        }
        if ncaa::nil_open(&w.programs[j], w.year) && leans(PullGroup::Money) {
            let theirs = desk::usual_offer(w, r, p.player.id);
            let ours = desk::weighed_offer(w, j, p.player.id);
            if theirs > 1.4 * ours + 10_000.0 {
                return format!(
                    "Money matters to {}: {rn}'s collective can pay more.",
                    if decider == "He" { "him".to_string() } else { "the family".to_string() }
                );
            }
            if ours > 1.4 * theirs + 10_000.0 {
                return "Your NIL number is the best he has.".into();
            }
        }
        if leans(PullGroup::PlayingTime) {
            return "He wants to play early: he's counting who is ahead of him.".into();
        }
        if leans(PullGroup::School) {
            return format!("Academics weigh with {}.", if decider == "He" { "him" } else { "the family" });
        }
        if w.programs[r].prestige_rel > w.programs[j].prestige_rel + 0.1 && leans(PullGroup::Winning) {
            return format!("{rn}'s name and its titles pull at him.");
        }
        if w.programs[j].prestige_rel > w.programs[r].prestige_rel + 0.1 {
            return "Your program's name carries weight with him.".into();
        }
    }
    if known && p.childhood_team.map(usize::from) == Some(j) {
        return "He grew up cheering for you.".into();
    }
    if visited(j, Visit::Official) {
        return "He's seen your campus on an official visit.".into();
    }
    let first = p.name.split_whitespace().next().unwrap_or("he");
    if let Some(s) = super::pulls::summary(&file, first) {
        return s;
    }
    if miles_you <= 250.0 {
        return format!("He lives {miles_you:.0} miles away: you can be around him often.");
    }
    "Your staff is still learning what matters to him. Ask him.".into()
}

/// His recruitment's schools for the file: best first, each with what
/// happened between them.
fn schools(w: &World, j: usize, i: usize) -> Vec<Value> {
    let p = &w.people[i];
    let race = desk::race_at(w, i);
    // Who leads, or the top two neck and neck (inside a few hundredths).
    let close = race.len() > 1 && race[1].1 > race[0].1 - 0.025;
    // His top six (`places::TOP`: a school that passes you into them is
    // marked on your lists), and your program where it stands when it is
    // further down.
    let yours_at = race.iter().position(|r| r.0 == j).filter(|&k| k >= places::TOP);
    race.iter()
        .enumerate()
        .filter(|&(n, _)| n < places::TOP || Some(n) == yours_at)
        .map(|(n, &(x, _))| {
            let mut bits: Vec<String> = Vec::new();
            if p.cal.signed.is_some_and(|s| s.program == x) {
                bits.push("Signed".into());
            } else if let Some(c) = p.cal.commit.filter(|c| c.0 == x) {
                bits.push(format!("Committed {}", day_text(c.1)));
            } else {
                bits.push("Offer".into());
            }
            if let Some(v) = p.cal.visits.iter().find(|v| v.0 == x && v.2 == Visit::Official) {
                bits.push(format!("official visit {}", day_text(v.1)));
            } else if x == j
                && let Some(v) =
                    w.front_office.college.visits.iter().find(|v| v.id == p.player.id && v.state == VisitState::Set)
            {
                bits.push(format!("{} set {}", afm_engine::text::lower(v.kind.name()), day_text(v.date)));
            } else if let Some(v) = p.cal.visits.iter().find(|v| v.0 == x && v.2 == Visit::Unofficial) {
                bits.push(format!("unofficial in {}", month(v.1)));
            } else if p.cal.visits.iter().any(|v| v.0 == x && v.2 == Visit::Home) {
                bits.push("home visit".into());
            } else if p.cal.early_offers.iter().any(|o| o.0 == x) {
                bits.push("offered early".into());
            }
            // A day on its offer: yours, or one you have heard of.
            bits.extend(super::dates::school_line(w, p.player.id, x, j));
            let pill = match n {
                0 | 1 if close => "Neck and neck",
                0 if race.len() > 1 => "Leads",
                _ => "",
            };
            json!({ "n": n + 1, "team": brief(w, x), "status": bits.join(" · "), "pill": pill, "yours": x == j })
        })
        .collect()
}

fn visits_of(w: &World, j: usize, p: &Person) -> Vec<Value> {
    let mut v: Vec<(Date, Value)> = Vec::new();
    for e in p.cal.visits.iter().filter(|e| e.0 == j) {
        let kind = match e.2 {
            Visit::Official => "Official visit",
            Visit::Unofficial => "Unofficial visit",
            Visit::Home => "Home visit",
            Visit::DropIn => "Drop-in at practice",
        };
        v.push((e.1, json!({ "date": date_text(e.1), "d": e.1.0, "kind": kind, "state": "Done", "note": "" })));
    }
    for x in w.front_office.college.visits.iter().filter(|x| x.id == p.player.id && x.state != VisitState::Done) {
        let state = match x.state {
            VisitState::Set => "Set",
            VisitState::Declined => "Declined",
            VisitState::Off => "Off",
            VisitState::Done => "Done",
        };
        v.push((x.date, json!({ "date": date_text(x.date), "d": x.date.0, "kind": x.kind.name(), "key": x.kind.key(), "state": state, "note": x.note })));
    }
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

fn next_step(w: &World, p: &Person) -> Option<(Date, String)> {
    w.front_office
        .college
        .visits
        .iter()
        .filter(|v| v.id == p.player.id && v.state == VisitState::Set && v.date > w.today)
        .min_by_key(|v| v.date)
        .map(|v| (v.date, v.kind.name().to_string()))
}

/// One recruit as a board row.
#[allow(clippy::too_many_arguments)]
fn recruit_row(
    w: &World,
    j: usize,
    i: usize,
    ranks: &Ranks,
    t: Option<&desk::Target>,
    place: Option<usize>,
    committable: Option<bool>,
) -> Value {
    let p = &w.people[i];
    let offered = t.is_some_and(|t| t.offered.is_some() && t.pulled.is_none());
    let (read, pot, yours) = staff_read(w, p);
    let it = interest(w, j, i, offered);
    let s = desk::standing(&w.programs, p, j);
    let hs = p.hs;
    // The usual offer as you hand it out (in two pots the school's part; B18).
    let (usual, usual_coll) =
        if ncaa::nil_open(&w.programs[j], w.year) { desk::usual_parts(w, j, p.player.id) } else { (0.0, 0.0) };
    let next = next_step(w, p);
    let offers = views::offers_of(p).len();
    let mut v = json!({
        "id": p.player.id,
        "name": p.name,
        "pos": p.player.position.name(),
        "cls": views::class_text(w, p),
        "class_of": p.class_of,
        "juco": p.stage == Stage::College,
        "stars": stars_of(p),
        "camp": camp_stars(p),
        "rank": ranks.text(w, p),
        "nat": ranks.overall(p),
        "hs": if p.stage == Stage::College { p.college.map(|c| brief(w, c)) } else { Some(hs_brief(w, hs)) },
        "hs_colors": colors::high_school(hs),
        "town": views::hometown(w, p),
        "ht": afm_engine::body::height_text(afm_engine::body::body_now(&p.player).height),
        "wt": afm_engine::body::body_now(&p.player).weight.round(),
        "read": read,
        "yours": yours,
        // Best for us beside best player (SK64): the projected path's score.
        "for_us": views::person_index(w, p.player.id).and_then(|k| crate::lane_paths::path(w, k)).map(|v| v["for_us"].clone()),
        "pot": pot,
        "standing": standing_key(s),
        "interest": it.words,
        "tone": it.tone,
        "reason": it.reason,
        "leader": it.leader.map(|x| brief(w, x)),
        // Your place in his race (lane J6): the same line as his file.
        "race": it.place.as_ref().map(|l| l.json(w)),
        "offers": offers,
        "offered": offered,
        "offered_on": t.and_then(|t| t.offered).map(date_text),
        "pulled": t.and_then(|t| t.pulled).map(date_text),
        "by": t.map(|t| source_word(t.by)),
        "why": t.and_then(|t| t.why.clone()),
        "priority": t.is_some_and(|t| t.priority),
        "nil": t.and_then(|t| t.nil),
        "usual": usual,
        "qualifies": desk::qualifies(w, j, i),
        "committable": committable,
        "place": place.map(|k| k + 1),
        "next": next.map(|n| json!({ "date": day_text(n.0), "what": n.1 })),
        "on_board": t.is_some(),
        "reader": reader_name(w, j, p.player.position),
    });
    // The old staff's offer, and whether pulling it now costs nothing (your
    // fresh start at a new job).
    v["inherited"] = json!(t.is_some_and(|t| t.by == Source::Inherited));
    // Under the academic line today (lane J17): the pill's reason.
    v["cant_sign"] = json!(desk::short_of_line(w, j, i));
    // Your collective deal beside your revenue share (two pots, B18).
    v["nil_coll"] = json!(t.and_then(|t| t.nil_coll));
    v["years"] = json!(t.map_or(0, |t| t.years));
    v["usual_coll"] = json!(usual_coll);
    v["free_pull"] = json!(t.is_some_and(|t| desk::free_pull(w, t)));
    // A commitment your class has no place for (J16).
    v["no_place"] = json!(
        s == Standing::CommittedHere && afm_engine::world::front_office::class_places::over(w).contains(&p.player.id)
    );
    super::dates::on_row(w, p.player.id, &mut v);
    v
}

// --- The board --------------------------------------------------------------------------

/// The class signing next on your board: the class counted
/// (`counts::class`, everyone committed, signed or on campus, on your board
/// or not), its places still open (`counts::places_left`) and the plan by
/// position. Home, the portal desk, the map and the calendar read the same
/// class.
fn class_plan(w: &World, j: usize) -> Value {
    let o = desk::outlook(w, j);
    let class = counts::class(w, j, o.sign_year);
    let left = counts::left_of(&o, &class);
    // At each spot, on scholarship: the plan's places are what is left
    // after the signees and the men on campus (`class_plan`), so the
    // class's need there is them plus those; walk-ons apart.
    let by_pos: Vec<Value> = desk::BOARD_ORDER
        .iter()
        .map(|pos| {
            let k = pos.index();
            let [c, s, e] = class.aid[k];
            json!({
                "pos": pos.name(), "need": o.need[k] + s + e, "committed": c, "signed": s + e,
                "walk_ons": class.walk_on[k].iter().sum::<usize>(), "offers": class.offers[k], "open": left.at[k],
            })
        })
        .collect();
    let public = class_rank::place(w, &class_rank::scores(w, o.sign_year), j);
    // Each body's own rules (minor bug B7): the yearly signee cap only where
    // one exists, the body's name, and how its aid is counted.
    use afm_engine::world::data::Division;
    let div = w.programs[j].division;
    let yearly =
        if o.whole_roster { None } else { ncaa::scholarship_rules(div, o.sign_year, true).1.map(|_| o.signees) };
    let body = match div {
        Division::NAIA => "NAIA",
        Division::JUCO => "NJCAA",
        _ => "NCAA",
    };
    // Division III, the service academies and the leagues without athletic
    // aid give none (`ncaa::no_aid_words`), whatever their division.
    let no_aid = ncaa::no_aid_words(&w.programs[j], o.sign_year);
    let aid = match div {
        _ if no_aid.is_some() => "none",
        Division::D2 | Division::NAIA => "shared",
        Division::FCS if !o.whole_roster => "shared",
        _ => "heads",
    };
    let equiv = match div {
        _ if no_aid.is_some() => None,
        Division::D2 => Some(36),
        Division::NAIA => Some(24),
        Division::FCS if !o.whole_roster => Some(if o.sign_year < 1994 { 70 } else { 63 }),
        _ => None,
    };
    json!({
        "year": o.sign_year,
        "yearly": yearly,
        "body": body,
        "aid": aid,
        "aid_why": no_aid,
        "equiv": equiv,
        "aid_max": (div == Division::FCS && !o.whole_roster && aid == "shared").then_some(o.limit),
        "rank": public.rank,
        "rank_of": public.of,
        "slots": o.slots,
        "room": o.room,
        "limit": o.limit,
        // Why the limit is what it is, an NCAA penalty named.
        "limit_why": afm_engine::world::under_limit::limit(w, j, o.sign_year).why,
        "roster": crate::counts::head_json(w, j),
        "signees": o.signees,
        "whole_roster": o.whole_roster,
        // Signed letters toward a yearly cap: the signees and the men on
        // campus early, on scholarship.
        "signed": class.aid.iter().map(|x| x[1] + x[2]).sum::<usize>(),
        "count": crate::counts::class_json(&class),
        "left": crate::counts::left_json(&left),
        // The places left that your dates hold for the men you gave them.
        "held": yours::held(w, j).all,
        "places": places_ledger(w, j),
        "by_pos": by_pos,
    })
}

/// What the class's places are made of today and what moved them (lane J7,
/// `class_places`): the sum with its minus, the dated lines newest first,
/// and the men whose yes waits for a place. Your staff's estimate.
fn places_ledger(w: &World, j: usize) -> Value {
    use afm_engine::world::front_office::class_places as cp;
    let now = cp::read(w, j);
    let book = cp::book(w);
    let raw = now.raw();
    let lines: Vec<Value> = book
        .lines
        .iter()
        .rev()
        .take(12)
        .map(|l| json!({ "date": views::date_text(l.date), "text": cp::words(w, l), "delta": l.delta, "ids": l.ids }))
        .collect();
    let since = book.last.as_ref().map(|x| views::date_text(x.0));
    let waiting: Vec<Value> = cp::waiting(w)
        .into_iter()
        .filter_map(|(id, d)| {
            let i = afm_engine::world::front_office::index_of(w, id)?;
            Some(json!({ "id": id, "name": w.people[i].name, "pos": w.people[i].player.position.name(), "since": views::date_text(d) }))
        })
        .collect();
    json!({
        "raw": raw,
        "left": raw.max(0),
        "over": (-raw).max(0),
        "sum": now.sum().into_iter().map(|(label, n)| json!({ "label": label, "n": n })).collect::<Vec<_>>(),
        "lines": lines,
        "since": since,
        "waiting": waiting,
    })
}

fn duties(w: &World, j: usize) -> Value {
    let who = desk::coordinator_name(w, j);
    // NIL is always yours (Cain 2026-11-07), so it has no switch.
    let list: Vec<Value> = [Duty::Board, Duty::Visits, Duty::Portal]
        .into_iter()
        .map(|d| {
            json!({
                "key": d.key(),
                "name": d.name(),
                "yours": w.front_office.owner(d) == Owner::You,
                "staff": staff_line(&who, d),
            })
        })
        .collect();
    json!({
        "list": list,
        "fill": w.front_office.fill_board,
        "coordinator": who.trim_start_matches("Your recruiting coordinator, ").trim_end_matches(','),
        "report": super::report_json(w),
    })
}

fn calendar(w: &World) -> Value {
    let (period, rule) = desk::period_today(w);
    // The season's dates with the ones running out on a recruit of yours.
    let mut ahead = desk::key_dates(w);
    ahead.extend(super::dates::ahead(w));
    ahead.sort_by_key(|x| x.0);
    let dates: Vec<Value> = ahead
        .into_iter()
        .take(14)
        .map(|(d, t)| json!({ "date": day_text(d), "full": date_text(d), "in": w.today.days_to(d), "text": t }))
        .collect();
    let next = desk::next_signing(w);
    json!({
        "today": date_text(w.today),
        "period": period,
        "rule": rule,
        "dates": dates,
        "signing": next.map(|(d, n)| json!({ "date": day_text(d), "full": date_text(d), "in": w.today.days_to(d), "name": n })),
    })
}

fn board(w: &World, j: usize) -> Reply {
    let sign_year = desk::next_class(w);
    let ranks = Ranks::new(w, &[sign_year, sign_year + 1, sign_year + 2]);
    let d = &w.front_office.college;
    let ids: Vec<u32> = d.board.iter().map(|t| t.id).collect();
    let at = index_map(w, &ids);
    let mut list: Vec<(usize, &desk::Target)> = Vec::new();
    for t in &d.board {
        if let Some(&i) = at.get(&t.id) {
            list.push((i, t));
        }
    }
    // Whether your staff takes his yes without you (`class_room`): places
    // are taken by commitments only, and a commitment you hold keeps his.
    // If not, why: the class is full ("Past the class") or your staff's plan
    // at his position is. A man whose yes waits today can be taken.
    let room = desk::class_room(w, j);
    let waiting: std::collections::HashSet<u32> =
        afm_engine::world::front_office::class_places::waiting(w).into_iter().map(|x| x.0).collect();
    let places = desk::PlacesToday::read(w, j);
    let rows: Vec<Value> = list
        .iter()
        .enumerate()
        .map(|(k, &(i, t))| {
            let fits = room.get(&t.id).copied();
            let mut v = recruit_row(w, j, i, &ranks, Some(t), Some(k), fits);
            if fits == Some(false) {
                let why = places.why(w, t.id);
                v["past"] = json!(why.map(|n| n.key()));
                // Whose place he waits for, and until when.
                if why == Some(desk::NoPlace::Held) {
                    v["past_why"] = json!(places.words(w, t.id));
                }
                v["force"] = json!(waiting.contains(&t.id));
            }
            v
        })
        .collect();
    let plan = class_plan(w, j);
    let homes: Vec<Value> = home_weekends(w, j);
    Ok(json!({
        "team": brief(w, j),
        "conference": w.programs[j].conference,
        "division": w.programs[j].division.name(),
        "class": plan,
        "calendar": calendar(w),
        "duties": duties(w, j),
        "rows": rows,
        "homes": homes,
        "nil_era": ncaa::nil_open(&w.programs[j], w.year),
        "budget": budget_json(w, j),
        "classes": [sign_year, sign_year + 1, sign_year + 2],
        "fresh": fresh_json(w),
    }))
}

/// Your fresh start at this job (a new staff resets the board): its last
/// day, the days left and the old staff's offers still out, while both last.
fn fresh_json(w: &World) -> Value {
    let Some(until) = desk::fresh_until(w) else { return Value::Null };
    let out = desk::inherited_out(w);
    if out.is_empty() {
        return Value::Null;
    }
    json!({
        "until": date_text(until),
        "days": w.today.days_to(until) + 1,
        "offers": out.len(),
        "commits": out.iter().filter(|x| x.1).count(),
    })
}

// --- The map (screens topic 7) -----------------------------------------------------------

/// You give a state to an assistant's area, or back to the staff's split.
fn set_area(game: &mut Game, args: &Value) -> Reply {
    let w = game.world.as_mut().ok_or("No world is loaded.")?;
    let j = program(w)?;
    if !w.seat_head() {
        return Err("The recruiting areas are the head coach's call.".into());
    }
    let code = args.get("state").and_then(Value::as_str).unwrap_or("");
    let st = w.states.iter().position(|s| s.code == code).ok_or("No such state.")? as u8;
    let coach = args.get("coach").and_then(Value::as_u64).map(|c| c as usize);
    if coach.is_some_and(|c| !area_staff(w, j).contains(&c)) {
        return Err("He isn't one of your on-field assistants.".into());
    }
    afm_engine::world::scouting::dept::set_area(w, st, coach);
    map(w, j)
}

/// Your on-field assistants, who recruit an area each.
fn area_staff(w: &World, j: usize) -> Vec<usize> {
    let mut v: Vec<usize> = w.programs[j].position_coaches.iter().flatten().copied().collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The country for this class (screens topic 7; board 7 of update 2): your
/// board, its commits and offers, who leans elsewhere, every prospect at
/// your level, your conference rivals' commits, and the assistant whose
/// area each state is, by state; and on the real map (latitude and
/// longitude: the screen draws it) your board at each prospect's hometown,
/// the talent's metro areas, the rivals' campuses and your class so far.
fn map(w: &World, j: usize) -> Reply {
    let o = desk::outlook(w, j);
    let year = o.sign_year;
    let n = w.states.len();
    let pr = &w.programs[j];
    let campus = geo::campus(pr.state, &pr.city);
    let floor = level_floor(pr.division);
    let mut board = vec![0u32; n];
    let mut commits = vec![0u32; n];
    let mut offers = vec![0u32; n];
    let mut leaning = vec![0u32; n];
    let mut all = vec![0u32; n];
    let mut rivals = vec![0u32; n];
    let mut top: Vec<Vec<Value>> = vec![Vec::new(); n];
    let mut dots: Vec<Value> = Vec::new();
    let d = &w.front_office.college;
    let ids: Vec<u32> = d.board.iter().map(|t| t.id).collect();
    let at = index_map(w, &ids);
    let home_of = |p: &Person| -> (usize, &str) {
        match w.high_schools.get(p.hs) {
            Some(h) => (h.state.min(n - 1), h.town.as_str()),
            None => (p.home_state.min(n - 1), ""),
        }
    };
    // Your class on scholarship (`counts::class`), by home state: the same
    // men as the class card below.
    let class_count = counts::class(w, j, year);
    let left = counts::left_of(&o, &class_count);
    let class: Vec<usize> = counts::class_members(w, j, year).into_iter().filter(|m| !m.2).map(|m| m.0).collect();
    for &i in &class {
        commits[w.people[i].home_state.min(n - 1)] += 1;
    }
    for t in &d.board {
        let Some(&i) = at.get(&t.id) else { continue };
        let p = &w.people[i];
        if p.class_of != year {
            continue;
        }
        let s = p.home_state.min(n - 1);
        board[s] += 1;
        let offered = t.offered.is_some() && t.pulled.is_none();
        let st = desk::standing(&w.programs, p, j);
        let here = matches!(st, Standing::CommittedHere | Standing::SignedHere | Standing::Enrolled);
        if offered {
            offers[s] += 1;
        }
        let it = interest(w, j, i, offered);
        if it.tone == "bad" {
            leaning[s] += 1;
        }
        let kind = if here {
            "c"
        } else if it.tone == "bad" {
            "b"
        } else if offered {
            "g"
        } else {
            "n"
        };
        let (hs, town) = home_of(p);
        let place = geo::place(hs, town);
        dots.push(json!({
            "id": p.player.id, "name": p.name, "k": kind, "at": [round3(place.0), round3(place.1)],
            "mi": geo::miles_between(campus, place).round(), "st": w.states[s].code,
        }));
        if top[s].len() < 6 {
            top[s].push(json!({
                "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "stars": stars_of(p),
                "town": views::hometown(w, p), "words": it.words, "tone": it.tone, "k": kind,
            }));
        }
    }
    // Every prospect at your level, by state and by metro area; your
    // conference rivals' commits.
    let conf = &pr.conference;
    let mut towns: HashMap<(usize, &str), u32> = HashMap::new();
    let mut rival_towns: HashMap<(usize, &str), u32> = HashMap::new();
    let stars_in: Vec<u8> = class.iter().map(|&i| stars_of(&w.people[i])).collect();
    for p in &w.people {
        if p.class_of != year || !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::College) {
            continue;
        }
        if p.stage == Stage::College && p.cal.signed.is_none() {
            continue;
        }
        let s = p.home_state.min(n - 1);
        if stars_of(p) >= floor || (floor <= 1 && !views::offers_of(p).is_empty()) {
            all[s] += 1;
            *towns.entry(home_of(p)).or_default() += 1;
        }
        let to = match (p.cal.signed, p.cal.commit) {
            (Some(x), _) if !x.walk_on => Some(x.program),
            (None, Some(c)) if !c.2 => Some(c.0),
            _ => None,
        };
        if let Some(c) = to
            && c != j
            && w.programs[c].conference == *conf
        {
            rivals[s] += 1;
            *rival_towns.entry(home_of(p)).or_default() += 1;
        }
    }
    // How much of each lies within 250 and 500 miles of campus.
    let near = |towns: &HashMap<(usize, &str), u32>| -> [u32; 2] {
        let mut v = [0u32; 2];
        for (&(s, town), &c) in towns {
            let mi = geo::miles_between(campus, geo::place(s, town));
            if mi <= 250.0 {
                v[0] += c;
            }
            if mi <= 500.0 {
                v[1] += c;
            }
        }
        v
    };
    let all_near = near(&towns);
    let rivals_near = near(&rival_towns);
    let staff = area_staff(w, j);
    let coach_json = |c: usize| {
        let g = w.programs[j].position_coaches.iter().position(|x| *x == Some(c));
        json!({ "id": c, "name": w.coaches[c].name, "job": g.map_or("Head coach".to_string(), |g| format!("{} coach", afm_engine::world::coach::Group::ALL[g].name())) })
    };
    let set: std::collections::HashSet<u8> = w.scouting.dept.areas.iter().flat_map(|a| a.1.iter().copied()).collect();
    let states: Vec<Value> = (0..n)
        .map(|s| {
            let c = afm_engine::world::scouting::dept::area_coach(w, j, s as u8);
            let code = &w.states[s].code;
            // The state's biggest town, and how far it is from campus.
            let main = afm_engine::world::high_school::state_towns(code).first().map(|t| {
                let mi = geo::miles_between(campus, (t.lat as f64, t.lon as f64)).round();
                json!({ "town": t.town, "mi": mi })
            });
            json!({
                "code": code, "board": board[s], "commits": commits[s], "offers": offers[s],
                "leaning": leaning[s], "all": all[s], "rivals": rivals[s],
                "coach": c.map(coach_json), "set": set.contains(&(s as u8)), "top": top[s], "main": main,
            })
        })
        .collect();
    let areas: Vec<Value> = staff
        .iter()
        .map(|&c| {
            let mut v = coach_json(c);
            v["states"] = json!(
                (0..n)
                    .filter(|&s| afm_engine::world::scouting::dept::area_coach(w, j, s as u8) == Some(c))
                    .map(|s| w.states[s].code.clone())
                    .collect::<Vec<_>>()
            );
            v
        })
        .collect();
    let metros: Vec<Value> = metro_areas(w, towns)
        .into_iter()
        .map(|(name, at, v)| json!({ "name": name, "at": [round3(at.0), round3(at.1)], "v": v }))
        .collect();
    let campuses: Vec<Value> = w
        .programs
        .iter()
        .enumerate()
        .filter(|(k, x)| *k != j && x.conference == *conf && x.plays(w.year))
        .map(|(k, x)| {
            let at = geo::campus(x.state, &x.city);
            json!({ "id": k, "name": w.program_name(k), "at": [round3(at.0), round3(at.1)] })
        })
        .collect();
    // Your class: commits against the places, by stars at your level, its
    // public rank nationally and in your conference, and its average
    // composite rating.
    let top_band = floor + 1;
    let split = [
        stars_in.iter().filter(|&&s| s >= top_band).count(),
        stars_in.iter().filter(|&&s| s == floor).count(),
        stars_in.iter().filter(|&&s| s < floor).count(),
    ];
    let public = class_rank::place(w, &class_rank::scores(w, year), j);
    let comp = afm_engine::world::scouting::services::class_ranks(w, year)
        .map(|c| afm_engine::world::scouting::services::composite(w, c))
        .unwrap_or_default();
    let rated: Vec<f64> = class.iter().filter_map(|&i| comp.get(&w.people[i].player.id).map(|c| c.1)).collect();
    let average = (!rated.is_empty()).then(|| (rated.iter().sum::<f64>() / rated.len() as f64 * 1000.0).round() / 10.0);
    let next = desk::next_signing(w);
    Ok(json!({
        "year": year,
        "home": w.states[pr.state].code,
        "campus": { "name": w.program_name(j), "city": pr.city, "at": [round3(campus.0), round3(campus.1)] },
        "level": pr.division.name(),
        "floor": floor,
        "conference": w.conference_name(conf),
        "rivals_n": w.programs.iter().filter(|p| p.conference == *conf && p.plays(w.year)).count().saturating_sub(1),
        "states": states,
        "staff": areas,
        "dots": dots,
        "metros": metros,
        "campuses": campuses,
        "all_near": all_near,
        "rivals_near": rivals_near,
        // The class on scholarship against its places (the plan's places
        // left and the men already in), and the places left.
        "class": {
            "commits": class.len(), "slots": class.len() - class_count.aid_committed() + o.slots, "open": left.open,
            "open_words": left.words(),
            "aid": ncaa::no_aid_words(&w.programs[j], o.sign_year).is_none(),
            "split": [
                { "k": format!("{top_band}+ stars"), "v": split[0] },
                { "k": format!("{floor} star{}", if floor == 1 { "" } else { "s" }), "v": split[1] },
                { "k": match floor { 0 | 1 => "Unrated".to_string(), 2 => "1 star or none".to_string(), f => format!("{} or fewer", f - 1) }, "v": split[2] },
            ],
            "rank": public.rank, "rank_of": public.of, "conf_rank": public.conf_rank, "conf_of": public.conf_of, "average": average,
            "signing": next.map(|(d, n)| json!({ "date": day_text(d), "name": n })),
        },
    }))
}

/// The stars a staff at each level counts as its talent: three and up for
/// the FBS, two and up for the FCS, any star or any offer below.
fn level_floor(d: afm_engine::world::data::Division) -> u8 {
    use afm_engine::world::data::Division;
    match d {
        Division::FBS => 3,
        Division::FCS => 2,
        _ => 1,
    }
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// Prospects' hometowns gathered into metro areas: the biggest town takes
/// in every town within 35 miles. The 60 biggest areas, by prospects.
fn metro_areas(w: &World, towns: HashMap<(usize, &str), u32>) -> Vec<(String, (f64, f64), u32)> {
    let mut list: Vec<((usize, &str), u32)> = towns.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut areas: Vec<(String, (f64, f64), u32)> = Vec::new();
    for ((s, town), c) in list {
        let at = geo::place(s, town);
        if let Some(m) = areas.iter_mut().find(|m| geo::miles_between(m.1, at) <= 35.0) {
            m.2 += c;
        } else if areas.len() < 400 {
            let code = w.states.get(s).map_or("", |x| x.code.as_str());
            let name = if town.is_empty() { code.to_string() } else { format!("{town}, {code}") };
            areas.push((name, at, c));
        }
    }
    areas.sort_by_key(|a| std::cmp::Reverse(a.2));
    areas.truncate(60);
    areas
}

fn home_weekends(w: &World, j: usize) -> Vec<Value> {
    let set: Vec<(Date, u32)> = w
        .front_office
        .college
        .visits
        .iter()
        .filter(|v| v.state == VisitState::Set && v.kind == VisitKind::Official)
        .map(|v| (v.date.add(1), v.id))
        .collect();
    desk::home_games(w, j)
        .into_iter()
        .filter(|(d, _)| *d > w.today)
        .map(|(d, opp)| {
            let n = set.iter().filter(|s| s.0 == d).count();
            json!({ "date": day_text(d), "opp": brief(w, opp), "officials": n })
        })
        .collect()
}

/// Each id's place in `people`, by binary search (the list is in id
/// order; a pass over everyone read about 1.8 GB on a full world).
fn index_map(w: &World, ids: &[u32]) -> HashMap<u32, usize> {
    ids.iter().filter_map(|&id| views::person_index(w, id).map(|i| (id, i))).collect()
}

// --- One recruit's file -----------------------------------------------------------------

fn file(w: &World, j: usize, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let i = views::person_index(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let ranks = Ranks::new(w, &[p.class_of]);
    let t = w.front_office.college.board.iter().find(|t| t.id == id);
    let mut v = recruit_row(w, j, i, &ranks, t, w.front_office.college.board.iter().position(|t| t.id == id), None);
    let (_, pot, _) = staff_read(w, p);
    v["pot"] = pot;
    // He'd say yes today: Force Sign takes it.
    v["force"] = json!(desk::force_block(w, id).is_none());
    v["archetype"] = crate::lane_coach::on_him(w, i);
    v["schools"] = json!(schools(w, j, i));
    v["visits"] = json!(visits_of(w, j, p));
    v["reader_role"] = json!(reader_role(w, j, p.player.position));
    v["options"] = json!(visit_options(w, i, id));
    // His offers in order: the dated early ones first (yours among them),
    // then the ones the signing stages brought, as many as the file's
    // count says.
    let offers: Vec<Value> = {
        let mut early = p.cal.early_offers.clone();
        early.sort_by_key(|o| o.1);
        views::offers_of(p)
            .into_iter()
            .map(|x| {
                let date = early.iter().find(|o| o.0 == x).map_or_else(|| "Later".to_string(), |o| day_text(o.1));
                json!({ "team": brief(w, x), "date": date })
            })
            .collect()
    };
    v["early"] = json!(offers);
    let fam = desk::family_read(w, i);
    v["gpa"] = json!(format!("{:.2}", fam.gpa));
    v["test"] = json!(p.cal.test_score);
    // Who decides as far as you know, and what pulls him as his file reads
    // it (talk facts lane L7): what your talks showed, never his wants.
    v["decides"] = json!(super::pulls::decides_words(w, i));
    v["pulls"] = super::pulls::section(w, i);
    v["asked"] = super::errands::asked(w, id);
    v["schools_n"] = json!(desk::race_at(w, i).len());
    // How close your offer is to what he needs to commit now (the
    // satisfaction bar), while he holds it and isn't yours yet.
    let open = p.stage == Stage::HighSchool && p.cal.signed.is_none() && p.cal.commit.is_none_or(|c| c.0 != j);
    v["bar"] = t
        .filter(|t| open && t.offered.is_some() && t.pulled.is_none() && p.class_of == desk::next_class(w))
        .and_then(|_| desk::hs_meter(w, i))
        .map_or(Value::Null, |m| {
            let (words, tone) = bar_words(m);
            json!({ "m": (m * 100.0).round() / 100.0, "words": words, "tone": tone })
        });
    v["officials_used"] = json!(p.cal.visits.iter().filter(|e| e.2 == Visit::Official).count());
    // The NCAA's five to June 2023; no limit since (B1).
    v["official_cap"] = json!(desk::official_cap(w.today));
    v["miles"] = json!(desk::miles_to_campus(w, i, j).round());
    v["followers"] = json!(p.followers);
    v["camera"] = json!(afm_engine::world::fame::aura_read(
        p,
        views::eye_for(w, TeamRef::College(j), p.player.position),
        views::reader_key(w)
    ));
    v["nil_era"] = json!(ncaa::nil_open(&w.programs[j], w.year));
    v["offer_word"] = json!(desk::offer_word(w, j));
    v["board_yours"] = json!(w.front_office.owner(Duty::Board) == Owner::You);
    // Whether he can be recruited now: a player page shows your moves only then (minor bug 58).
    v["recruitable"] = json!(desk::recruitable(w, i).is_ok());
    v["visits_yours"] = json!(w.front_office.owner(Duty::Visits) == Owner::You);
    v["nil_max"] = json!(ncaa::position_nil_max(p.player.position));
    // In two pots your promise is a revenue share and a collective deal,
    // the second through NIL Go (B18); his first answer to it (N1).
    v["two_pots"] = json!(ncaa::two_pots(w.today));
    v["answer"] = desk::reaction(w, p.player.id, desk::MoneyKind::Promise).map_or(Value::Null, answer_json);
    v["budget"] = budget_json(w, j);
    v["high_school"] = json!(w.school_name(p.hs));
    // The clock on the choice (DL5): for any kid you are ahead on, found on
    // Ground or not.
    v["clock"] = crate::lane_leads::clock_json(w, id);
    // A day on his offer: yours, and the other schools' you know of.
    v["deadline"] = super::dates::section(w, j, id);
    // Your own film session (bug 82): its hours, or why not today.
    v["film_now"] = afm_engine::world::scouting::own::film_cost(w, p.player.id).ok().map_or(Value::Null, |(_, h, _)| {
        json!({ "hours": h, "left": afm_engine::world::scouting::own::film_left(w), "blocked": afm_engine::world::scouting::own::film_blocked(w, p.player.id) })
    });
    Ok(v)
}

// --- Visits -----------------------------------------------------------------------------

/// What the rules allow now, by kind, with the next days or why not (the
/// recruit's file and the Visits desk's invite).
fn visit_options(w: &World, i: usize, id: u32) -> Vec<Value> {
    VisitKind::ALL
        .into_iter()
        .map(|k| {
            let days = desk::visit_dates(w, id, k);
            let why = if days.is_empty() {
                // The reason on the first day it would otherwise have been possible.
                let mut why = String::new();
                for n in 1..=180 {
                    if let Some(r) = desk::visit_rule(w, i, k, w.today.add(n)) {
                        if why.is_empty() || r.contains("used") || r.contains("One ") || r.contains("signed") {
                            why = r;
                        }
                        if why.contains("used") || why.contains("One ") || why.contains("signed") {
                            break;
                        }
                    }
                }
                why
            } else {
                String::new()
            };
            let set = w.front_office.college.visits.iter().find(|x| x.id == id && x.kind == k && x.state == VisitState::Set && x.date >= w.today);
            json!({
                "key": k.key(),
                "name": k.name(),
                "set": set.map(|x| json!({ "d": x.date.0, "date": date_text(x.date), "note": x.note })),
                "days": days.iter().map(|(d, w2)| json!({ "d": d.0, "date": day_text(*d), "word": w2 })).collect::<Vec<_>>(),
                "why": why,
            })
        })
        .collect()
}

/// `visit_options` (`id`): one target's visits for the Visits desk's
/// invite, each kind with his open days or why not, and the official
/// visits he has used.
fn visit_choice(w: &World, _j: usize, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let i = views::person_index(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    Ok(json!({
        "id": id,
        "name": p.name,
        "officials_used": p.cal.visits.iter().filter(|e| e.2 == Visit::Official).count(),
        "official_cap": desk::official_cap(w.today),
        "options": visit_options(w, i, id),
    }))
}

fn visits(w: &World, j: usize) -> Reply {
    let d = &w.front_office.college;
    let ids: Vec<u32> = d.visits.iter().map(|v| v.id).collect();
    let at = index_map(w, &ids);
    // Your board's recruits still in school or at a junior college, in its
    // order: whom the desk can invite.
    let board_ids: Vec<u32> = d.board.iter().map(|t| t.id).collect();
    let on_board = index_map(w, &board_ids);
    let targets: Vec<Value> = d
        .board
        .iter()
        .enumerate()
        .filter_map(|(k, t)| {
            let i = *on_board.get(&t.id)?;
            let p = &w.people[i];
            (matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
                || desk::is_juco_recruit(&w.programs, p))
            .then(|| {
                json!({
                    "id": t.id, "rank": k + 1, "name": p.name, "pos": p.player.position.name(), "stars": stars_of(p),
                    "offered": t.offered.is_some() && t.pulled.is_none(),
                })
            })
        })
        .collect();
    let mut list: Vec<&desk::Plan> = d.visits.iter().collect();
    list.sort_by_key(|v| v.date);
    let row = |v: &desk::Plan| -> Option<Value> {
        let i = *at.get(&v.id)?;
        let p = &w.people[i];
        let state = match v.state {
            VisitState::Set => "Set",
            VisitState::Done => "Done",
            VisitState::Declined => "Declined",
            VisitState::Off => "Off",
        };
        Some(json!({
            "id": v.id, "name": p.name, "pos": p.player.position.name(), "stars": stars_of(p),
            "cls": views::class_text(w, p), "town": views::hometown(w, p),
            "kind": v.kind.name(), "key": v.kind.key(), "date": day_text(v.date), "d": v.date.0,
            "in": w.today.days_to(v.date), "state": state, "note": v.note,
            "interest": interest(w, j, i, w.front_office.college.board.iter().any(|t| t.id == v.id && t.offered.is_some() && t.pulled.is_none())).words,
        }))
    };
    let ahead: Vec<Value> =
        list.iter().filter(|v| v.state == VisitState::Set && v.date > w.today).filter_map(|v| row(v)).collect();
    let past: Vec<Value> = list
        .iter()
        .rev()
        .filter(|v| !(v.state == VisitState::Set && v.date > w.today))
        .take(80)
        .filter_map(|v| row(v))
        .collect();
    // Your program's visits the world recorded (your staff's, before you).
    let mut taken = 0;
    let mut officials = 0;
    let class = desk::next_class(w);
    for p in w.people.iter() {
        if matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) && p.class_of == class {
            for e in p.cal.visits.iter().filter(|e| e.0 == j) {
                taken += 1;
                if e.2 == Visit::Official {
                    officials += 1;
                }
            }
        }
    }
    // The NCAA calendar ahead, period by period (16 weeks).
    let y = &w.dates;
    let mut weeks: Vec<Value> = Vec::new();
    let mut day = w.today;
    while day.weekday() != afm_engine::calendar::Weekday::Mon {
        day = day.add(-1);
    }
    // None where the division keeps no calendar.
    let shown = if afm_engine::calendar::has_calendar(w.programs[j].division) { 16 } else { 0 };
    for _ in 0..shown {
        let start = day;
        let mut days = Vec::new();
        for k in 0..7 {
            let dd = start.add(k);
            if dd > y.super_bowl {
                break;
            }
            days.push(json!({ "d": dd.0, "wd": dd.weekday().short(), "day": dd.parts().2, "period": w.period(j, dd).name(), "past": dd < w.today, "today": dd == w.today }));
        }
        if days.is_empty() {
            break;
        }
        weeks.push(json!({ "start": day_text(start), "days": days }));
        day = start.add(7);
    }
    Ok(json!({
        "team": brief(w, j),
        "ahead": ahead,
        "past": past,
        "homes": home_weekends(w, j),
        "calendar": calendar(w),
        "weeks": weeks,
        "class": class,
        "taken": taken,
        "officials": officials,
        "duties": duties(w, j),
        "junior_officials": w.changes.rules(y.season).junior_officials,
        "official_cap": desk::official_cap(w.today),
        "targets": targets,
    }))
}

// --- The portal -------------------------------------------------------------------------

/// The seasons a transfer could play for you from next season on, at your
/// division (minor bug B9; `world::needs::seasons_ahead`, which your
/// staff's portal board reads too).
pub(crate) fn seasons_ahead(w: &World, p: &Person, div: afm_engine::world::data::Division) -> u32 {
    afm_engine::world::needs::seasons_ahead(w, p, div)
}

fn portal(w: &World, j: usize, args: &Value) -> Reply {
    // A position, or one of the position menu's groups (OL, DL, DB, Specialists,
    // as Find recruits takes them); a name that is neither takes in nobody.
    let pos: Option<Vec<Position>> = args
        .get("pos")
        .and_then(Value::as_str)
        .filter(|s| *s != "ALL")
        .map(|s| crate::lane_find::fields::positions(s).unwrap_or_default());
    let div = args.get("division").and_then(Value::as_str).filter(|s| *s != "ALL");
    let today = w.today;
    let d = &w.front_office.college;
    let one_time = w.changes.rules(w.year + 1).one_time_transfer;
    let mine_div = w.programs[j].division;
    // The money you hand out: the school's revenue share and the
    // collective's pot in two pots (B18).
    let b = desk::budget(w, j);
    let pot = b.yours;
    let coll_pot = if b.two_pots { b.collective } else { 0.0 };
    let mut entrants: Vec<(f64, Value)> = Vec::new();
    let mut in_portal = 0;
    let movers = w.people_where(|r| r.stage == Stage::College && r.has(afm_engine::world::scan::Row::PORTAL));
    for (_, p) in movers {
        let Some(e) = p.cal.portal else { continue };
        if p.stage != Stage::College || e.on_hold() {
            continue;
        }
        let Some(c) = p.college else { continue };
        if c == j {
            continue;
        }
        // A man whose day hasn't come is listed with it, not counted in.
        in_portal += usize::from(e.open(today));
        if pos.as_ref().is_some_and(|v| !v.contains(&p.player.position)) {
            continue;
        }
        if div.is_some_and(|x| x != w.programs[c].division.name()) {
            continue;
        }
        let t = d.portal.iter().find(|t| t.id == p.player.id && !t.settled);
        let sits = desk::would_sit(w, p, mine_div);
        let read = views::person_index(w, p.player.id).map_or(reads::Read::NotSeen, |k| reads::overall(w, k));
        let key = p.last_performance.get().unwrap_or(p.player.overall()) * 0.0
            + stars_of(p) as f64 * 10.0
            + if p.last_role == Some(PlayingTime::Starter) { 30.0 } else { 0.0 };
        entrants.push((
            key,
            json!({
                "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "stars": stars_of(p),
                "from": brief(w, c), "division": w.programs[c].division.name(), "cls": views::class_text(w, p),
                "left": seasons_ahead(w, p, mine_div), "role": afm_engine::world::eligibility::label_role(w, p).map(views::role_words), "read": read.json(),
                "why": e.why, "entered": day_text(e.entered), "decide": day_text(e.decide_by),
                "days": today.days_to(e.decide_by).max(0), "held": e.on_hold(), "open": e.open(today),
                "offered": t.is_some_and(|t| t.offered.is_some()), "nil": t.and_then(|t| t.nil),
                "coll": t.and_then(|t| t.nil_coll), "years": t.map_or(0, |t| t.years),
                "contacted": t.is_some_and(|t| t.contacted.is_some()), "sits": sits,
                "committed": t.is_some_and(|t| t.committed.is_some()),
                "usual": if ncaa::nil_open(&w.programs[j], w.year) { pot / 40.0 } else { 0.0 },
                "coll_usual": if ncaa::nil_open(&w.programs[j], w.year) { coll_pot / 40.0 } else { 0.0 },
            }),
        ));
    }
    entrants.sort_by(|a, b| b.0.same_cmp(&a.0));
    // Every entrant the filters keep goes to the screen (no cut at 400): the
    // table draws them in steps as you scroll and searches all of them.
    let shown = entrants.len();
    let entrants: Vec<Value> = entrants.into_iter().map(|e| e.1).collect();
    // Your own roster, everyone on the books (`counts::roster`): who might
    // leave, in your staff's words, and the men whose college football is
    // over, who leave whatever you say.
    let mut roster: Vec<Value> = Vec::new();
    // Your staff's read of where each man stands (sanity check J1): how set
    // he is in words, what they hear and what would keep him, never his
    // lean itself.
    let seer = afm_engine::world::stay_seen::Seer::new(w);
    for i in counts::roster(w, Team::College(j)) {
        let p = &w.people[i];
        let done = counts::done(w, i);
        let talk = d.talks.iter().find(|t| t.id == p.player.id);
        let gone = p.cal.portal.is_some() || p.stage == Stage::Declared || done;
        let st = if gone { None } else { seer.read(w, i) };
        let (risk, tone, rank) = if let Some(e) = p.cal.portal {
            (views::portal_words(e, today), "bad", 0)
        } else if p.stage == Stage::Declared {
            ("Declared for the draft".into(), "", 5)
        } else if done {
            ("His college football is over".into(), "", 5)
        } else {
            st.as_ref().map_or(("Settled".into(), "", 4), |x| (x.word.into(), x.tone, x.rank))
        };
        // What your staff hears: the loudest pull away (else his role at
        // fall camp, the base) and the loudest reason he has to stay.
        let why = st.as_ref().and_then(|x| x.pushes.first().copied().or(x.base)).unwrap_or("");
        let hold = st.as_ref().and_then(|x| x.holds.first().copied());
        roster.push(json!({
            "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "cls": views::class_text(w, p),
            "role": afm_engine::world::eligibility::label_role(w, p).map(views::role_words), "read": reads::overall(w, i).json(), "yours": reads::mine(w, i).json(),
            "risk": risk, "tone": tone, "why": why, "hold": hold, "talk": talk.map(|t| json!({ "date": day_text(t.date), "answer": t.answer })),
            "in_portal": p.cal.portal.is_some(), "nil": p.nil_income, "stars": stars_of(p), "done": done,
            "rank": rank, "stay": st.as_ref().map(|x| crate::lane_people::stay_json(w, x)),
        }));
    }
    // The counts beside the list: the roster on the books, and the places
    // taken next fall, the room your portal moves read (`counts`).
    let next = counts::next_fall(w);
    let counts_json = json!({
        "roster": crate::counts::roster_json(&counts::roster_count(w, Team::College(j))),
        "next": crate::counts::places_json(&counts::places_next(w, j, next)),
        "head": crate::counts::head_json(w, j),
    });
    // Players elsewhere with whispers about them: a quiet word is possible.
    let mut whispers: Vec<(u8, Value)> = Vec::new();
    let quiet = w.people_where(|r| {
        use afm_engine::world::scan::Row;
        r.stage == Stage::College && !r.has(Row::PORTAL) && r.has(Row::WHISPERED) && !Row::is(r.college, j)
    });
    for (_, p) in quiet {
        if p.stage != Stage::College || p.cal.portal.is_some() || !p.cal.whispered || p.college == Some(j) {
            continue;
        }
        let Some(c) = p.college else { continue };
        let t = d.portal.iter().find(|t| t.id == p.player.id && !t.settled);
        whispers.push((
            stars_of(p),
            json!({
                "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "from": brief(w, c),
                "division": w.programs[c].division.name(), "cls": views::class_text(w, p), "stars": stars_of(p),
                "role": afm_engine::world::eligibility::label_role(w, p).map(views::role_words), "read": views::person_index(w, p.player.id).map_or(reads::Read::NotSeen, |k| reads::overall(w, k)).json(),
                "contacted": t.and_then(|t| t.contacted).map(day_text), "leaked": t.is_some_and(|t| t.leaked),
            }),
        ));
    }
    whispers.sort_by_key(|x| std::cmp::Reverse(x.0));
    let whispers: Vec<Value> = whispers.into_iter().take(150).map(|x| x.1).collect();
    // Your targets and how they went.
    let ids: Vec<u32> = d.portal.iter().map(|t| t.id).collect();
    let at = index_map(w, &ids);
    let targets: Vec<Value> = d
        .portal
        .iter()
        .filter_map(|t| {
            let i = *at.get(&t.id)?;
            let p = &w.people[i];
            let open = p.cal.portal.is_some_and(|e| e.open(w.today));
            let it = (!t.settled && open).then(|| portal_interest(w, j, i, t, &portal::race(w, i)));
            let status = if let Some(e) = p.cal.portal {
                if t.offered.is_some() && open { "Offered, deciding".to_string() } else { views::portal_words(e, w.today) }
            } else if p.college == Some(j) && t.from != j {
                "Transferred to you".to_string()
            } else if p.college.is_some_and(|c| c != t.from) {
                format!("Chose {}", name(w, p.college.unwrap()))
            } else if p.stage == Stage::Done {
                "Left football".to_string()
            } else if t.contacted.is_some() {
                "Reached out; hasn't entered".to_string()
            } else {
                "Watching".to_string()
            };
            Some(json!({
                "id": t.id, "name": p.name, "pos": p.player.position.name(), "from": brief(w, t.from),
                "status": status, "offered": t.offered.map(day_text), "nil": t.nil, "coll": t.nil_coll,
                "decide": p.cal.portal.filter(|e| !e.on_hold()).map(|e| day_text(e.decide_by)), "settled": t.settled,
                "answer": desk::reaction(w, t.id, desk::MoneyKind::Portal).map(answer_json),
                "interest": it.as_ref().map(|it| json!({ "words": it.words, "tone": it.tone })),
                // Your place in his race (lane J6): the same line as his file.
                "race": it.as_ref().and_then(|it| it.place.as_ref()).map(|l| l.json(w)),
                "promise": t.promise.map(|x| promise_words(x.0)), "committed": t.committed.filter(|_| !t.settled).map(day_text),
                "next": t.visits.iter().filter(|v| v.state == VisitState::Set && v.date >= today).min_by_key(|v| v.date).map(|v| format!("{}, {}", v.kind.name(), day_text(v.date))),
            }))
        })
        .collect();
    let windows: Vec<Value> = desk::windows(w)
        .into_iter()
        .map(|(o, c, n)| json!({ "name": n, "opens": day_text(o), "closes": day_text(c), "open": o <= today && today <= c, "in": today.days_to(o) }))
        .collect();
    let rule = w.changes.rules(w.year).transfer;
    use afm_engine::calendar::rules::TransferRule;
    let rule_text = match rule {
        TransferRule::Permission => {
            "Before the portal: a player needs his school's release, and a transfer into FBS sits a year."
        }
        TransferRule::OpenPortal => {
            "The portal is open year round; a transfer into FBS sits a year unless he graduated."
        }
        TransferRule::Windows => "Two windows a year, winter and spring; a coaching change opens its own.",
        TransferRule::January => "One window in January, and a coaching change's own.",
    };
    let sit_text = if afm_engine::world::sports_act::in_force(w) {
        "One free transfer between four-year schools as an undergraduate (federal law, counted since it was signed); each later one sits a season, unless he graduated, his head coach left or his school dropped football."
    } else if one_time && desk::multi_transfers_free(w.today) {
        "Any transfer who is academically eligible plays at once (since April 2024)."
    } else if one_time {
        "A first undergraduate transfer plays at once (the one-time exception, 2021); a second one sits a season."
    } else {
        "A transfer into FBS sits out a season unless he graduated or comes from a junior college."
    };
    Ok(json!({
        "team": brief(w, j),
        "windows": windows,
        "rule": rule_text,
        "sit": sit_text,
        "entrants": entrants,
        "shown": shown,
        "in_portal": in_portal,
        "roster": roster,
        "counts": counts_json,
        "whispers": whispers,
        "targets": targets,
        "talks": d.talks.len(),
        "yours": w.front_office.owner(Duty::Portal) == Owner::You,
        "nil_era": ncaa::nil_open(&w.programs[j], w.year),
        // Two pots from July 2025 (B18): a revenue share and a collective deal.
        "house": ncaa::two_pots(w.today),
        "budget": budget_json(w, j),
        "duties": duties(w, j),
        // A service academy takes no transfers: the screen says why its
        // portal has nobody for you.
        "closed": (!ncaa::takes_transfers(&w.programs[j])).then_some(desk::NO_TRANSFERS),
    }))
}

// --- A transfer's file (portal recruiting) ---------------------------------------------

fn promise_words(kind: u8) -> &'static str {
    if kind == 0 { "A starting job" } else { "A real role, every week" }
}

/// His interest in your program while he shops, in your staff's words,
/// and your place in his race (`portal::race`, best first) once your offer
/// is in it (lane J6: the same read as his file's "Where you stand").
pub(crate) fn portal_interest(
    w: &World,
    j: usize,
    i: usize,
    t: &desk::PortalTarget,
    race: &[(usize, f64)],
) -> Interest {
    let mut it = portal_words(w, j, i, t, race);
    if t.offered.is_some() && t.committed.is_none() {
        it.place = super::place::line(w, j, t.id, true, race);
    }
    it
}

/// [`portal_interest`]'s words from his race (`race`, best first).
fn portal_words(w: &World, j: usize, i: usize, t: &desk::PortalTarget, race: &[(usize, f64)]) -> Interest {
    let first = w.people[i].name.split_whitespace().next().unwrap_or("He").to_string();
    if t.committed.is_some() {
        return Interest::new("Committed to you", "good", format!("{first} told you yes. He signs tonight."), Some(j));
    }
    let mine = race.iter().find(|r| r.0 == j).map(|r| r.1);
    let best = race.iter().find(|r| r.0 != j).copied();
    // Offered, and still not in his race: your roster has no place for him.
    if mine.is_none()
        && t.offered.is_some()
        && let Some((n, limit)) = portal::your_room(w).filter(|r| r.0 >= r.1)
    {
        return Interest::new(
            "Your offer doesn't count yet",
            "bad",
            format!(
                "Your roster for next season is full ({n} of {limit}, your unsigned commitments in), so {first} can't weigh a place you don't have. Free a spot, or pull a commitment's offer, and he will. If he is ready to say yes, Force Sign takes him past the limit."
            ),
            best.map(|b| b.0),
        );
    }
    let (Some(yours), true) = (mine, t.offered.is_some()) else {
        return Interest::new(
            match best {
                Some(b) => format!("Looking at {}", name(w, b.0)),
                None => "Nobody has called".into(),
            },
            "",
            "Offer him to get into his race.",
            best.map(|b| b.0),
        );
    };
    let Some(b) = best else {
        return Interest::new(
            "Your offer is his only one",
            "good",
            "Nobody else has a place for him. He may still wait for one.",
            Some(j),
        );
    };
    let gap = yours - b.1;
    let (words, tone) = super::place::margin(gap, &name(w, b.0));
    // What pulls him, as his file reads it (talk facts design, section 7):
    // what your talks have shown, never his own numbers.
    let file = super::pulls::file(w, i);
    let reason = if t.talks.is_empty() {
        "Call him: every staff with a place for him has.".to_string()
    } else {
        super::pulls::summary(&file, &first)
            .unwrap_or_else(|| format!("Your talks haven't shown what {first} is after yet. Ask him."))
    };
    Interest::new(words, tone, reason, Some(if gap > 0.025 { j } else { b.0 }))
}

/// How close your offer is to what he needs (the satisfaction bar), in
/// your staff's words.
fn bar_words(m: f64) -> (&'static str, &'static str) {
    match m {
        m if m >= 0.95 => ("There: he'd say yes", "good"),
        m if m >= 0.75 => ("Close: a little more and he's yours", "good"),
        m if m >= 0.5 => ("Getting there", "warn"),
        m if m >= 0.25 => ("Short of what he wants", "warn"),
        _ => ("Far off", "bad"),
    }
}

/// `portal_file` (`id`): an entrant as your staff reads him while he
/// shops, with your moves: who he is and where he played, your staff's
/// read, his interest in your program and his top schools as your staff
/// hears them, how close your offer is to what he needs, his clock, your
/// calls, visits and promise, and what the rules allow.
fn portal_file(w: &World, j: usize, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let i = views::person_index(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let today = w.today;
    let d = &w.front_office.college;
    let t = d.portal.iter().find(|t| t.id == id && !t.settled);
    let (read, pot, yours) = staff_read(w, p);
    let e = p.cal.portal;
    let open = e.filter(|e| !e.on_hold());
    let c = p.college;
    let shopping = e.is_some_and(|e| e.open(today)) && p.stage == Stage::College;
    let race = if shopping { portal::race(w, i) } else { Vec::new() };
    let it = t.filter(|_| shopping).map(|t| portal_interest(w, j, i, t, &race));
    // His top six, and your program where it stands when it is further
    // down, as a recruit's file lists them (lane J6).
    let schools: Vec<Value> = race
        .iter()
        .enumerate()
        .filter(|&(n, r)| n < places::TOP || r.0 == j)
        .map(|(n, r)| {
            json!({ "n": n + 1, "team": brief(w, r.0), "yours": r.0 == j, "status": format!("{} · {}", name(w, r.0).split(" (").next().unwrap_or(""), w.programs[r.0].division.name()), "pill": if n == 0 { "Leads" } else { "" } })
        })
        .collect();
    let meter = t.filter(|t| t.offered.is_some() && shopping).and_then(|_| portal::meter(w, i));
    let sits = c.is_some() && desk::would_sit(w, p, w.programs[j].division);
    let talks: Vec<Value> = t
        .map(|t| {
            t.talks
                .iter()
                .map(|x| {
                    let place = ["A call", "At his home", "On your campus"][x.at.min(2) as usize];
                    // The talk's own words for how it ended (pitch::close).
                    let how = match afm_engine::world::folk::pitch::mood_of(x.lean, x.at == 0) {
                        "warm" => "He leaned your way",
                        "flat" => "Polite, he'll think it over",
                        _ => "It cooled him",
                    };
                    json!({ "date": day_text(x.date), "place": place, "pitch": x.pitch, "how": how })
                })
                .collect()
        })
        .unwrap_or_default();
    let visits: Vec<Value> = t
        .map(|t| {
            t.visits
                .iter()
                .map(|v| {
                    let state = match v.state {
                        VisitState::Set => "Set",
                        VisitState::Declined => "Declined",
                        VisitState::Off => "Off",
                        VisitState::Done => "Done",
                    };
                    json!({ "date": date_text(v.date), "kind": v.kind.name(), "key": v.kind.key(), "state": state, "note": v.note })
                })
                .collect()
        })
        .unwrap_or_default();
    let options: Vec<Value> = [VisitKind::Official, VisitKind::Home]
        .into_iter()
        .map(|k| {
            let days = if shopping { portal::visit_dates(w, id, k) } else { Vec::new() };
            let set = t.and_then(|t| t.visits.iter().find(|v| v.kind == k && v.state == VisitState::Set));
            let had = t.is_some_and(|t| t.visits.iter().any(|v| v.kind == k && v.state == VisitState::Done));
            let why = if had {
                "Done.".to_string()
            } else if days.is_empty() {
                (1..=30).find_map(|n| portal::visit_rule(w, i, k, today.add(n))).unwrap_or_else(|| "Not while he shops.".into())
            } else {
                String::new()
            };
            json!({
                "key": k.key(), "name": if k == VisitKind::Official { "Campus visit" } else { "Home visit" },
                "set": set.map(|x| json!({ "d": x.date.0, "date": date_text(x.date), "note": x.note })),
                "days": if had { Vec::new() } else { days.iter().map(|(d, w2)| json!({ "d": d.0, "date": day_text(*d), "word": w2 })).collect::<Vec<_>>() },
                "why": why,
            })
        })
        .collect();
    let status = if shopping {
        "In the portal".to_string()
    } else if let Some(x) = e.filter(|x| !x.on_hold() && p.stage == Stage::College) {
        format!("He enters the portal on {}", day_text(x.entered))
    } else if e.is_some() {
        "His team is still playing: he enters when its season ends".to_string()
    } else if c == Some(j) && t.is_none_or(|t| t.from != j) {
        "On your roster".to_string()
    } else if let Some(c) = c.filter(|_| p.stage == Stage::College) {
        format!("At {}", name(w, c))
    } else {
        "Out of college football".to_string()
    };
    let b = desk::budget(w, j);
    let (pot_total, coll_pot) = (b.yours, if b.two_pots { b.collective } else { 0.0 });
    let mut v = json!({
        "id": id, "name": p.name, "pos": p.player.position.name(), "stars": stars_of(p),
        "from": c.map(|c| brief(w, c)), "division": c.map(|c| w.programs[c].division.name()),
        "colors": c.map(|c| colors::college(&w.programs[c].real_name, c)),
        "cls": views::class_text(w, p), "left": seasons_ahead(w, p, w.programs[j].division),
        "role": afm_engine::world::eligibility::label_role(w, p).map(views::role_words), "town": views::hometown(w, p),
        "ht": afm_engine::body::height_text(afm_engine::body::body_now(&p.player).height),
        "wt": afm_engine::body::body_now(&p.player).weight.round(),
        "miles": desk::miles_to_campus(w, i, j).round(),
        "read": read, "pot": pot, "yours": yours,
        "reader": reader_name(w, j, p.player.position), "reader_role": reader_role(w, j, p.player.position),
    });
    v["archetype"] = crate::lane_coach::on_him(w, i);
    let more = json!({
        "status": status, "shopping": shopping,
        // His word is out but his day hasn't come: nobody may call him yet.
        "entering": e.is_some() && !shopping && p.stage == Stage::College, "why": e.map(|e| e.why.to_string()),
        // A held entrant's dates wait for his team's season to end.
        "entered": open.map(|e| day_text(e.entered)), "decide": open.map(|e| day_text(e.decide_by)),
        "days": open.map(|e| today.days_to(e.decide_by).max(0)), "sits": sits,
        "interest": it.as_ref().map(|it| it.words.clone()), "tone": it.as_ref().map(|it| it.tone), "reason": it.as_ref().map(|it| it.reason.clone()),
        // Your place in his race (lane J6): the same line as the portal desk's.
        "race": it.as_ref().and_then(|it| it.place.as_ref()).map(|l| l.json(w)),
        "schools": schools, "schools_n": race.len(),
        // Where you stand (Cain 2026-11-14): your staff's read of his
        // reasons against his top three, once your offer is out.
        "stand": t.filter(|t| shopping && t.offered.is_some() && t.committed.is_none()).and_then(|t| super::stand::panel(w, j, i, t)),
        "bar": meter.map(|m| { let (w2, tone) = bar_words(m); json!({ "m": (m * 100.0).round() / 100.0, "words": w2, "tone": tone }) }),
        "offered": t.is_some_and(|t| t.offered.is_some()), "nil": t.and_then(|t| t.nil), "coll": t.and_then(|t| t.nil_coll), "years": t.map_or(0, |t| t.years),
        "usual": if ncaa::nil_open(&w.programs[j], w.year) { pot_total / 40.0 } else { 0.0 },
        "coll_usual": if ncaa::nil_open(&w.programs[j], w.year) { coll_pot / 40.0 } else { 0.0 },
        "answer": desk::reaction(w, id, desk::MoneyKind::Portal).map(answer_json),
        "committed": t.and_then(|t| t.committed).map(day_text),
        "promise": t.and_then(|t| t.promise).map(|x| json!({ "words": promise_words(x.0), "date": day_text(x.1) })),
        "called_today": t.is_some_and(|t| t.called == Some(today)),
        "contacted": t.and_then(|t| t.contacted).map(day_text),
        "talks": talks, "visits": visits, "options": options,
        // What pulls him, as his file reads it (talk facts lane L7).
        "pulls": super::pulls::section(w, i),
        "nil_era": ncaa::nil_open(&w.programs[j], w.year), "two_pots": ncaa::two_pots(today), "budget": budget_json(w, j),
        "portal_yours": w.front_office.owner(Duty::Portal) == Owner::You,
        // Your own film session on him (minor bug 353), as on a recruit's
        // file: its hours, or why not today, and whose tape it is.
        "film_now": afm_engine::world::scouting::own::film_cost(w, id).ok().map(|(_, h, _)| json!({
            "hours": h,
            "left": afm_engine::world::scouting::own::film_left(w),
            "blocked": afm_engine::world::scouting::own::film_blocked(w, id),
            "source": afm_engine::world::scouting::film::tape::source_words(w, i),
        })),
    });
    v["asked"] = super::errands::asked(w, id);
    if let (Value::Object(v), Value::Object(more)) = (&mut v, more) {
        v.extend(more);
    }
    // He'd say yes today: Force Sign takes it.
    v["force"] = json!(shopping && portal::force_block(w, id).is_none());
    Ok(v)
}

// --- NIL --------------------------------------------------------------------------------

/// A player's first answer to your money (N1), for a screen.
pub(super) fn answer_json(r: &desk::Reaction) -> Value {
    json!({ "mood": r.mood.key(), "word": r.mood.word(), "text": r.text, "date": day_text(r.date), "money": r.money })
}

fn budget_json(w: &World, j: usize) -> Value {
    let b = desk::budget(w, j);
    json!({
        "total": b.total, "revenue_share": b.revenue_share, "collective": b.collective,
        "two_pots": b.two_pots, "yours": b.yours, "collective_roster": b.collective_roster, "nil_go_held": b.nil_go_held,
        "roster": b.roster, "recruits": b.recruits, "portal": b.portal, "left": b.left,
        "retention": b.retention, "for_new": b.for_new,
        "coll_roster": b.coll_roster, "coll_recruits": b.coll_recruits, "coll_portal": b.coll_portal, "coll_left": b.coll_left,
        "total_text": dollars(b.total), "left_text": dollars(b.left),
    })
}

/// One player's row of the NIL desk, for Change NIL on his page: the same
/// numbers the desk shows him, with the pots' money left and the payday.
fn nil_player(w: &World, j: usize, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let mut x = nil(w, j)?;
    let row = x["rows"]
        .as_array()
        .and_then(|r| r.iter().find(|r| r["id"].as_u64() == Some(id as u64)))
        .cloned()
        .ok_or("He isn't on your roster.")?;
    if row["off"].as_bool() == Some(true) {
        return Err("He has no eligibility left: no NIL payday comes for him.".into());
    }
    Ok(json!({
        "row": row,
        "house": x["house"].take(),
        "era": x["era"].take(),
        "year": x["year"].take(),
        "pay_day": x["pay_day"].take(),
        "budget": x["budget"].take(),
    }))
}

/// The last NIL payday as it was paid: what went out and the players it
/// left with nothing or far under their worth, one who has left since
/// marked gone. The walk-ons without money are a count.
fn payday_json(w: &World, j: usize, x: &desk::Payday) -> Value {
    let named = |m: &&desk::Unpaid| m.upset || !m.walk_on;
    let ids: Vec<u32> = x.men.iter().filter(named).map(|m| m.id).collect();
    let at = index_map(w, &ids);
    let men: Vec<Value> = x
        .men
        .iter()
        .filter(named)
        .filter_map(|m| {
            let p = &w.people[*at.get(&m.id)?];
            Some(json!({
                "id": m.id, "name": p.name, "pos": p.player.position.name(), "cls": views::class_text(w, p),
                "money": m.money, "worth": m.worth, "upset": m.upset,
                "gone": p.stage != Stage::College || p.college != Some(j),
            }))
        })
        .collect();
    json!({
        "on": day_text(x.at.date), "year": x.at.date.year(), "house": ncaa::two_pots(x.at.date),
        "fresh": x.at.date.days_to(w.today) <= PAYDAY_FRESH,
        "school": x.school, "coll": x.coll, "players": x.players,
        "none": men.iter().filter(|m| m["money"].as_f64() == Some(0.0)).count(),
        "upset": x.men.iter().filter(|m| m.upset).count(),
        "walk_ons": x.men.iter().filter(|m| !named(m)).count(),
        "men": men,
    })
}

/// The days after a payday its list stands open on the NIL desk (proposed,
/// not confirmed); later it is folded to its line.
const PAYDAY_FRESH: i32 = 14;

fn nil(w: &World, j: usize) -> Reply {
    use afm_engine::world::front_office::quiet_cut as quiet;
    let reader = views::reader_key(w);
    let d = &w.front_office.college;
    let year = desk::deals_year(w);
    let two = ncaa::two_pots(w.today);
    // The going rate in each pot: the usual split, the collective's as NIL
    // Go clears it (B18).
    let usual: HashMap<u32, f64> = desk::usual_deals(w, j).into_iter().collect();
    let own: HashMap<u32, f64> = desk::collective_deals(w, j).into_iter().map(|x| (x.0, x.1)).collect();
    // Your deals as July 1 would pay them: every NIL dollar is yours, and
    // each stands until you change it (Cain 2026-11-07); a player without
    // one shows the deal he starts on.
    let (deals, coll) = desk::deals_now(w, j).unwrap_or_default();
    // What a rival would pay to take each one (Cain 2026-11-17).
    let market = desk::market_prices(w, j);
    let mut rows: Vec<Value> = Vec::new();
    for &i in &w.programs[j].roster {
        let p = &w.people[i];
        if p.stage != Stage::College || p.college != Some(j) {
            continue;
        }
        let eye = views::eye_for(w, TeamRef::College(j), p.player.position);
        rows.push(json!({
            "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "cls": views::class_text(w, p), "spent": crate::views::spent(w, p),
            "role": afm_engine::world::eligibility::label_role(w, p).map(views::role_words), "read": reads::overall(w, i).json(), "yours": reads::mine(w, i).json(),
            "walk_on": p.walk_on,
            "usual": usual.get(&p.player.id).copied().unwrap_or(0.0), "deal": deals.get(&p.player.id).copied(),
            "coll_usual": own.get(&p.player.id).copied().unwrap_or(0.0),
            "coll": coll.get(&p.player.id).copied(),
            "cleared": coll.get(&p.player.id).filter(|_| two).map(|&x| desk::coll_cleared(w, j, p.player.id, x)),
            // A multi-year deal (the new NIL scheme, item 12): the last money
            // year it guarantees and its money a year.
            "through": desk::contract_of(w, p.player.id).map(|c| c.0),
            "guaranteed": desk::contract_of(w, p.player.id).map(|c| c.1),
            "answer": desk::reaction(w, p.player.id, desk::MoneyKind::Deal).map(answer_json),
            // A quiet cut (summer start, section 9): what he still thinks he
            // makes, the day he is told and who tells him, or when he heard.
            "quiet": quiet::any_of(w, p.player.id).map(|q| json!({
                "was": q.was.0 + q.was.1, "to": q.to.0 + q.to.1, "myself": q.myself,
                "told": q.heard.map(date_text), "leaked": q.leaked,
                "on": q.heard.is_none().then(|| date_text(quiet::tell_on(w, j))),
            })),
            // Last July's pay from the school and the collective, his own
            // brand deals apart (they have their own column).
            "now": p.nil_paid(), "stars": stars_of(p), "left": desk::payroll_seasons(w, p, j),
            "market": market.get(&p.player.id).copied(),
            "inherited": d.inherited.contains(&p.player.id),
            // No eligibility left: off next July's payroll, no deal to set.
            "off": desk::off_payroll(w, p, j),
            // Public: his followers and the brand money he earns himself,
            // apart from the collective (lane 1's fame); his presence on
            // camera only in his position coach's words.
            "followers": p.followers,
            "brand": (p.brand >= 1000.0).then(|| (p.brand as f64 / 1000.0).round() * 1000.0),
            "camera": afm_engine::world::fame::aura_read(p, eye, reader),
        }));
    }
    let money = |a: Option<f64>, b: Option<f64>| a.unwrap_or(0.0) + b.unwrap_or(0.0);
    // Promised to recruits as the ledger counts it: the open promises, and
    // each signee's numbers until he arrives (what he signed for).
    let on: std::collections::HashSet<u32> = rows.iter().filter_map(|r| r["id"].as_u64()).map(|x| x as u32).collect();
    let waiting: std::collections::HashSet<u32> = d.signed.iter().filter(|x| !on.contains(&x.0)).map(|x| x.0).collect();
    let ids: Vec<u32> = d
        .board
        .iter()
        .filter(|t| t.nil.is_some() || t.nil_coll.is_some())
        .map(|t| t.id)
        .chain(d.signed.iter().map(|x| x.0))
        .collect();
    let at = index_map(w, &ids);
    let mut promised: Vec<Value> = d
        .board
        .iter()
        .filter(|t| (t.nil.is_some() || t.nil_coll.is_some()) && t.offered.is_some() && t.pulled.is_none())
        .filter(|t| !d.signed.iter().any(|x| x.0 == t.id) && !on.contains(&t.id))
        .filter_map(|t| {
            let p = &w.people[*at.get(&t.id)?];
            Some(json!({ "id": t.id, "name": p.name, "pos": p.player.position.name(), "stars": stars_of(p), "nil": money(t.nil, t.nil_coll), "school": t.nil, "coll": t.nil_coll, "standing": standing_key(desk::standing(&w.programs, p, j)) }))
        })
        .collect();
    for x in d.signed.iter().filter(|x| waiting.contains(&x.0)) {
        let Some(&i) = at.get(&x.0) else { continue };
        let p = &w.people[i];
        promised.push(json!({ "id": x.0, "name": p.name, "pos": p.player.position.name(), "stars": stars_of(p), "nil": x.1 + x.2, "school": x.1, "coll": (x.2 > 0.0).then_some(x.2), "standing": "signed" }));
    }
    let ids: Vec<u32> = d.portal.iter().filter(|t| t.nil.is_some() || t.nil_coll.is_some()).map(|t| t.id).collect();
    let at = index_map(w, &ids);
    let portal: Vec<Value> = d
        .portal
        .iter()
        .filter(|t| (t.nil.is_some() || t.nil_coll.is_some()) && t.offered.is_some() && !t.settled)
        .filter_map(|t| {
            let p = &w.people[*at.get(&t.id)?];
            Some(json!({ "id": t.id, "name": p.name, "pos": p.player.position.name(), "nil": money(t.nil, t.nil_coll), "school": t.nil, "coll": t.nil_coll, "from": brief(w, t.from) }))
        })
        .collect();
    let prog = &w.programs[j];
    let history: Vec<Value> = prog
        .era
        .ledger
        .iter()
        .rev()
        .take(6)
        .map(|e| json!({ "season": e.season, "budget": e.nil_budget, "boosters": e.boosters }))
        .collect();
    Ok(json!({
        "team": brief(w, j),
        "era": ncaa::nil_era(w.today.year()) || w.today >= Date::ymd(ncaa::NIL_START, 6, 1),
        "house": two,
        "yours": true,
        "year": year,
        "pay_day": day_text(Date::ymd(if w.today >= Date::ymd(w.today.year(), 7, 1) { w.today.year() + 1 } else { w.today.year() }, 7, 1)),
        "budget": budget_json(w, j),
        "rows": rows,
        "paid": d.paid.as_ref().filter(|_| d.program == Some(j)).map(|x| payday_json(w, j, x)),
        "promised": promised,
        "portal": portal,
        "trend": match prog.collective.trend {
            NilTrend::Growing => "Growing",
            NilTrend::Steady => "Steady",
            NilTrend::Falling => "Falling",
            NilTrend::BoosterLeft => "A booster left",
        },
        "trend_line": match prog.collective.trend {
            NilTrend::Growing => "Boosters are giving more after the wins.",
            NilTrend::Steady => "The booster base gives about what it gave last year.",
            NilTrend::Falling => "Donations are falling after the losing seasons.",
            NilTrend::BoosterLeft => "A big booster walked away; the base carries it now.",
        },
        "big_booster": prog.collective.big_booster.is_some(),
        "history": history,
        "duties": duties(w, j),
    }))
}

/// Your walk-ons (lane B): who walks on, the scholarships and roster room
/// you have, the walk-ons your staff thinks earned aid, and your open
/// tryout: when you can hold it, who came out with your staff's grade and
/// 40 time, and who you kept.
fn walk_ons(w: &World, j: usize) -> Reply {
    let season = w.dates.season;
    let prog = &w.programs[j];
    let aid = walk::aid_room(w, j);
    let (squad, cap, whole) = walk::squad_room(w, j);
    let mut rows: Vec<(u8, f64, Value)> = Vec::new();
    for &i in &prog.roster {
        let p = &w.people[i];
        if p.stage != Stage::College || p.college != Some(j) || !p.walk_on {
            continue;
        }
        let words = walk::scholarship_words(w, p.player.id);
        let here = p.college_staff.last().is_some_and(|s| s.1 == prog.id);
        let role = p.last_role.filter(|_| here);
        let earned = walk::in_two_deep(w, i, j);
        let read = reads::overall(w, i);
        rows.push((
            if earned { 0 } else { 1 },
            reads::centre(w, i).unwrap_or(0.0),
            json!({
                "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "cls": views::class_text(w, p),
                "role": role.map(views::role_words), "read": read.json(), "yours": reads::mine(w, i).json(),
                "earned": earned, "can": words.is_ok(), "words": words.unwrap_or_else(|e| e),
                "since": p.path.first().map(|&c| c == j).unwrap_or(false),
            }),
        ));
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.same_cmp(&a.1)));
    let (from, to) = walk::window(w);
    let held = w.front_office.college.tryout.as_ref().filter(|t| t.season == season);
    let came: Vec<Value> = held
        .map(|t| {
            t.came
                .iter()
                .filter_map(|r| {
                    let i = views::person_index(w, r.id)?;
                    let p = &w.people[i];
                    let (ht, wt) = afm_engine::world::scouting::file::listed(&p.player);
                    let kept = t.kept.contains(&r.id);
                    // His junior college: the last school on his path before yours.
                    let from_school = if p.juco {
                        p.path.iter().rev().find(|&&c| c != j).map(|&c| w.program_name(c).to_string())
                    } else {
                        Some(w.school_name(p.hs).to_string())
                    };
                    Some(json!({
                        "id": r.id, "name": p.name, "pos": p.player.position.name(),
                        "from": from_school, "juco": p.juco,
                        "state": w.states.get(p.home_state).map(|s| s.code.clone()),
                        "ht": ht, "wt": wt, "forty": (r.forty as f64 * 100.0).round() / 100.0,
                        "low": r.low.round() as i32, "high": r.high.round() as i32,
                        "kept": kept, "gone": !kept && p.stage != Stage::Done,
                        "reader": reader_name(w, j, p.player.position),
                    }))
                })
                .collect()
        })
        .unwrap_or_default();
    let rule = walk::tryout_rule(w);
    Ok(json!({
        "team": brief(w, j),
        "season": season,
        "aid": match &aid {
            Ok((on, limit)) => json!({ "on": on, "limit": limit, "whole": whole }),
            Err(e) => json!({ "none": e }),
        },
        "squad": { "n": squad, "cap": cap, "whole": whole },
        "count": crate::counts::head_json(w, j),
        "rows": rows.into_iter().map(|r| r.2).collect::<Vec<_>>(),
        "tryout": {
            "from": day_text(from), "to": day_text(to),
            "can": rule.is_ok(), "why": rule.err(),
            "held": held.map(|t| day_text(t.date)),
            "came": came,
            "looks": walk::TRYOUT_LOOKS,
        },
    }))
}
