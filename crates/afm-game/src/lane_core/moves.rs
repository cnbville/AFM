//! The moves for a player, a coach or a team for your seat (minor bugs
//! 62-64): one list, by your seat and by who he is to you, shared by every
//! menu on every page (the right-click menu, the player page's More, the
//! hover card and the rows' ⋯ button). Each move is `{k, t, main?, why?,
//! ...}`: `k` names what the screens do with it, `t` is its words, `main`
//! puts it among the hero's buttons, and the rest is what the move needs
//! (an argument, a confirm line, the numbers a dialog shows).
//!
//! What a kind of player has (yours, a recruit, a transfer, another club's)
//! never changes with the day: a move he has that can't be made now stays
//! on the list with `why`, in the words of the rule that makes the move, so
//! it never drops out of a menu without a word (Cain, 2026-12-23).

use afm_engine::calendar::short_text;
use afm_engine::world::deadlines::yours;
use afm_engine::world::folk::captain::taken;
use afm_engine::world::folk::persona::negotiate::pay_cut::cuttable;
use afm_engine::world::folk::{arrests, reach};
use afm_engine::world::front_office::college::{self as fc, Standing};
use afm_engine::world::front_office::planned::{self, When, Who};
use afm_engine::world::front_office::{
    asking, errands, finder, nfl, portal, redshirt, reserve, roster, school, walk_ons,
};
use afm_engine::world::pro::Status;
use afm_engine::world::pro::asks::Said;
use afm_engine::world::pro::pay_cut;
use afm_engine::world::scouting::{own as scouting_own, predraft, public};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use crate::views::{self, TeamRef};

fn mv(k: &str, t: impl Into<String>) -> Value {
    json!({ "k": k, "t": t.into() })
}

fn main(mut v: Value) -> Value {
    v["main"] = json!(true);
    v
}

/// The move, with why it can't be made now when its rule says no.
fn ruled<T, E: Into<String>>(mut v: Value, rule: Result<T, E>) -> Value {
    if let Err(why) = rule {
        v["why"] = json!(why.into());
    }
    v
}

/// The move with the words its question shows, or why it can't be made.
fn worded(mut v: Value, words: Result<String, String>) -> Value {
    match words {
        Ok(t) => v["words"] = json!(t),
        Err(why) => v["why"] = json!(why),
    }
    v
}

/// Player `id`'s menu: his name and his moves.
pub fn menu(w: &World, id: u32) -> Value {
    let name = views::person_index(w, id).map(|k| w.people[k].name.clone());
    json!({ "id": id, "name": name, "moves": player(w, id) })
}

/// The Cut player button on his page: the cut or release on his move list
/// (`moves`) as what you can do today, the same cut after the season, and
/// for a college player another day or the plan he has. None when letting
/// him go isn't your move. It opens the moves the list has, under the same
/// rules, and `why` shuts the button when nothing in it can be picked.
pub fn cut_button(w: &World, id: u32, moves: &[Value]) -> Option<Value> {
    let of = |k: &str| moves.iter().find(|m| m["k"] == k).cloned();
    let mut today = of("cut").or_else(|| of("release"))?;
    today["t"] = json!("Today");
    let who = Who::Player(id);
    let filed = planned::of(w, who).is_some_and(|p| p.on && p.when == When::Season);
    let rule =
        if filed { Err("That's your plan already.".to_string()) } else { planned::preview(w, who, When::Season) };
    let mut rows = vec![today, ruled(mv("cut_season", "After the season"), rule)];
    if let Some(mut m) = of("plan_cut") {
        if planned::of(w, who).is_none() {
            m["t"] = json!("On another day");
        }
        rows.push(m);
    }
    // "After the season" is built here, so it is marked here too.
    crate::off_duty::mark(w, &mut rows);
    let shut = rows.iter().all(|m| !m["why"].is_null());
    let mut v = mv("cut_player", "Cut player");
    v["why"] = if shut { rows[0]["why"].clone() } else { Value::Null };
    v["rows"] = json!(rows);
    Some(v)
}

/// Every move player `id` has for your seat.
pub fn player(w: &World, id: u32) -> Vec<Value> {
    let Some(k) = views::person_index(w, id) else { return Vec::new() };
    let p = &w.people[k];
    let seat = views::mine(w);
    let team = views::team_of(w, p);
    // A club in another league keeps its roster on the league's own list.
    let other_own =
        matches!(seat, Some(TeamRef::Other(f)) if w.others.team(f).is_some_and(|t| t.roster.contains(&(k as u32))));
    let own = team.is_some_and(|t| views::is_mine(w, t)) || other_own;
    let mut out: Vec<Value> = Vec::new();
    if own && p.stage != Stage::Done {
        out.push(main(mv("talk", "Talk to him")));
    }
    // Out until you say so: your word that he is back.
    if own && w.seat_head() && arrests::indefinite(w, id) {
        out.push(ruled(main(mv("reinstate", "Reinstate him")), arrests::can_return(w, id).map(|_| ())));
    }
    // A captaincy you took from him over what he did.
    if own && w.seat_head() && taken::find(w, id).is_some() {
        out.push(ruled(mv("captaincy_back", "Give his captaincy back"), taken::can_give(w, id).map(|_| ())));
    }
    match seat {
        Some(TeamRef::Nfl(_)) => nfl_moves(w, k, own, &mut out),
        Some(TeamRef::College(j)) => college_moves(w, k, j, own, &mut out),
        Some(TeamRef::HighSchool(h)) => school_moves(w, k, h, own, &mut out),
        _ => {}
    }
    if own {
        out.push(mv("dev", "Development"));
    }
    // Your staff's looks: the file, and a new look where the rules allow.
    if p.stage != Stage::Done && afm_engine::world::scouting::readers::seat_staff(w).is_some() {
        let film = afm_engine::world::scouting::own::film_cost(w, id).map(|_| ());
        let kinds = crate::lane_scouting::ask_kinds(w, p);
        let mut v = mv("ask", "Ask for a new look");
        v["kinds"] = json!(kinds);
        // No look to ask for is no film to look at.
        out.push(if kinds.is_empty() { ruled(v, film.clone()) } else { v });
        out.push(mv("scout", "Scouting file"));
        // Your own eye on his tape, in the film room (lane 9, bug 82).
        out.push(ruled(mv("film", "Watch his film"), film));
        // The hunt (next update, lane 11): yours, or one you could name.
        let hunt = afm_engine::world::hunt::yours(w);
        if hunt.is_some_and(|h| h.id == id) {
            out.push(mv("hunt_page", "Your hunt"));
        } else {
            // Who a hunt is for: a schoolboy who isn't yours, or at a club a
            // college player on his way to the draft.
            let rule = afm_engine::world::hunt::can_hunt(w, id);
            let kind = match seat {
                Some(TeamRef::College(_)) => !own && matches!(p.stage, Stage::HighSchool | Stage::PrepSchool),
                Some(TeamRef::HighSchool(_)) => !own && p.stage == Stage::HighSchool,
                _ => false,
            };
            if kind || rule.is_ok() {
                let mut v = mv("hunt", "Make him your hunt");
                v["busy"] = json!(hunt.map(|h| h.name.clone()));
                out.push(ruled(v, rule));
            }
        }
    }
    out.push(if crate::lane_core::desk::is_listed(w, id) {
        mv("list_remove", "Take off my players")
    } else {
        mv("list_add", "Add to my players")
    });
    out.push(mv("note", "Write a note"));
    out.push(mv("compare", "Compare"));
    crate::off_duty::mark(w, &mut out);
    out
}

fn nfl_moves(w: &World, k: usize, own: bool, out: &mut Vec<Value>) {
    let p = &w.people[k];
    let id = p.player.id;
    let c = p.pro.as_ref();
    // The front office's moves are the head coach's (he is the GM).
    let head = w.seat_head();
    let talk = nfl::talk_open(w, k);
    let words = match talk {
        Ok(nfl::TalkKind::ReSign) => Some("Re-sign him"),
        Ok(nfl::TalkKind::Extension) => Some("Offer an extension"),
        Ok(nfl::TalkKind::FreeAgent) => Some("Make an offer"),
        Ok(nfl::TalkKind::OfferSheet) => Some("Offer sheet"),
        // Deals are the front office's: an assistant has none to make.
        Err(_) if !head => None,
        // Your own man always has a deal to talk about, and a man no club
        // holds an offer to get; another club's has neither.
        Err(_) if own => Some(if c.and_then(|c| c.contract.as_ref()).is_some_and(|k| k.last_year() < w.year) {
            "Re-sign him"
        } else {
            "Offer an extension"
        }),
        Err(_) if p.stage == Stage::Pro && c.is_some_and(|c| c.team.is_none()) => Some("Make an offer"),
        Err(_) => None,
    };
    if let Some(t) = words {
        out.push(ruled(main(mv("deal", t)), talk));
    }
    if own {
        if let Some(cap) = crate::lane_frontoffice::nfl::cap_moves(w, k).filter(|_| head) {
            let mut v = mv("restructure", "Restructure");
            v["cap"] = cap.clone();
            out.push(ruled(v, cap["why"].as_str().map_or(Ok(()), Err)));
            out.push(ruled(mv("pay_cut", "Ask for a pay cut"), pay_cut::can(w, k)));
            let mut v = mv("release", "Release him");
            v["cap"] = cap;
            out.push(v);
        }
        // From cutdown day on, down to the practice squad (Roster moves).
        if head && !c.is_some_and(|c| c.status == Status::PracticeSquad) {
            out.push(ruled(mv("to_squad", "Send to the practice squad"), roster::to_squad_words(w, id)));
        }
        if head {
            // Ask every club what it would give for him (the trade finder).
            let request = w.front_office.trades.shop.as_ref().filter(|s| !s.closed);
            out.push(if request.is_some_and(|s| s.player == id) {
                main(mv("shop", "Review trade proposals"))
            } else {
                ruled(main(mv("shop", "Request trade proposals")), finder::can_start(w, k))
            });
            let on = w.front_office.trades.block.contains(&id);
            let mut v = mv("block", if on { "Take off the trading block" } else { "Put on the trading block" });
            v["on"] = json!(!on);
            out.push(v);
        }
        // Your answer to his trade request (`pro::asks`).
        if head && let Some(c) = c.filter(|c| c.wants_out) {
            let said = c.open_ask().map(|a| a.said);
            for (k, t, is) in [
                ("trade_yes", "Let his agent find a trade", Said::Seek),
                ("trade_no", "Tell him you won't trade him", Said::No),
            ] {
                let new = if said == Some(is) { Err("That's your answer to him already.") } else { Ok(()) };
                out.push(ruled(main(mv(k, t)), new));
            }
        }
        // Injured reserve: your call, with your medical staff's word (bug
        // 73). A man on the list has the way back, everyone else the way on.
        let v = if c.is_some_and(|c| c.status == Status::Reserve) {
            worded(mv("ir_back", "Bring him back from injured reserve"), reserve::activate_words(w, id))
        } else {
            worded(mv("ir", "Place on injured reserve"), reserve::place_words(w, id))
        };
        if head {
            out.push(main(v));
        }
        return;
    }
    // Another club's player: a trade, and a look.
    if let Some(t) = c.and_then(|c| c.team).filter(|_| p.stage == Stage::Pro && head) {
        let mut v = mv("trade", "Trade for him");
        v["team"] = json!(t);
        let squad = c.is_some_and(|c| !matches!(c.status, Status::Roster | Status::Reserve));
        let shut = squad.then_some("Only players on a club's roster can be traded.");
        out.push(ruled(main(v), shut.map_or(Ok(()), Err)));
    }
    // A free agent you can bring in.
    if head && p.stage == Stage::Pro && (c.is_some_and(|c| c.team.is_none()) || talk == Ok(nfl::TalkKind::FreeAgent)) {
        out.push(ruled(mv("visit", "Bring him in for a visit"), nfl::visit_rule(w, id)));
    }
    // A prospect of the coming draft: the four pre-draft lists.
    if head && public::is_prospect(w, k) {
        for (n, name) in predraft::LIST_NAMES.iter().enumerate() {
            let on = w.scouting.predraft.lists.iter().any(|x| x.0 == id && x.1 as usize == n);
            let mut v = mv(
                "predraft",
                if on {
                    format!("Take off {}", afm_engine::text::lower(name))
                } else {
                    format!("Add to {}", afm_engine::text::lower(name))
                },
            );
            v["list"] = json!(n);
            v["on"] = json!(!on);
            out.push(v);
        }
    }
}

/// A coach of yours talks to him for you (delegation step 5).
fn send_coach(w: &World, id: u32, out: &mut Vec<Value>) {
    out.push(ruled(mv("send_coach", "Send a coach to talk to him"), errands::blocked(w, id).map_or(Ok(()), Err)));
}

/// A coach of yours finds out what other schools offered him (step 6), in
/// the years schools pay.
fn ask_offers(w: &World, id: u32, out: &mut Vec<Value>) {
    if w.today >= afm_engine::calendar::Date::ymd(afm_engine::world::ncaa::NIL_START, 7, 1) {
        out.push(ruled(mv("ask_offers", "Find out what others offered"), asking::rule(w, id)));
    }
}

fn college_moves(w: &World, k: usize, j: usize, own: bool, out: &mut Vec<Value>) {
    // The program's moves are the head coach's.
    if !w.seat_head() {
        return;
    }
    let p = &w.people[k];
    let id = p.player.id;
    if own {
        send_coach(w, id, out);
        // Talk about staying (the portal) and stay or go (the draft).
        out.push(ruled(mv("keep", "Talk about staying"), fc::keep_rule(w, id)));
        out.push(ruled(mv("stay_go", "Stay or go for the draft"), scouting_own::stay_or_go_rule(w, id)));
        // His NIL deal, set here as on the NIL desk (`fc::set_deal`): only
        // where the desk would show his boxes.
        if nil_desk_open(w, j) {
            let paid = if fc::on_payroll(w, p, j) {
                Ok(())
            } else {
                Err("He has no season left after this one, so next July pays him nothing.")
            };
            out.push(ruled(mv("nil_deal", "Change NIL"), paid));
            out.push(ruled(
                mv("pay_cut", "Ask for a pay cut"),
                paid.map_err(String::from).and_then(|()| pay_cut_rule(w, id)),
            ));
        }
        let r = redshirt::read(w, id);
        // Out of season the mark is last season's: there's nothing to undo.
        let on = r.as_ref().is_ok_and(|r| r.redshirt && r.can.is_ok());
        let mut v = mv("redshirt", if on { "Play him" } else { "Redshirt him" });
        v["on"] = json!(!on);
        if let Ok(r) = &r {
            v["games"] = json!(r.games);
            v["free"] = json!(r.free);
        }
        out.push(ruled(v, r.and_then(|r| r.can)));
        out.push(worded(mv("cut", "Cut him"), fc::cut_words(w, id)));
        // The same cut on a day of its own (summer start, lane SS4).
        let (t, rule) = crate::lane_planned::line(w, Who::Player(id));
        out.push(ruled(mv("plan_cut", t), rule));
        // A walk-on earns a scholarship (lane B of the Jan 1 start).
        if p.walk_on {
            out.push(worded(mv("scholarship", "Put him on scholarship"), walk_ons::scholarship_words(w, id)));
        }
        return;
    }
    // A transfer in the portal: his file (your talks, visits, promise and
    // offer, as a recruit's), a call and the offer.
    if p.cal.portal.is_some() && p.stage == Stage::College {
        let t = w.front_office.college.portal.iter().find(|t| t.id == id && !t.settled);
        out.push(main(mv("portal", "His portal file")));
        out.push(ruled(mv("pcall", "Call him"), portal::call_rule(w, id)));
        send_coach(w, id, out);
        ask_offers(w, id, out);
        out.push(if t.is_some_and(|t| t.offered.is_some()) {
            ruled(mv("ppull", "Pull the offer"), fc::portal_yes(w, id))
        } else {
            ruled(mv("poffer", "Offer him a spot"), fc::portal_offer_rule(w, id))
        });
        // His yes taken today past a full roster, as a recruit's is.
        if t.is_some_and(|t| t.offered.is_some() && t.committed.is_none()) {
            out.push(main(ruled(mv("pforce", "Force Sign"), portal::force_block(w, id).map_or(Ok(()), Err))));
        }
        return;
    }
    // A recruit: a schoolboy, or a junior college player moving up.
    let open = fc::recruitable(w, k);
    if open.is_err() && !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) {
        return;
    }
    let st = fc::standing(&w.programs, p, j);
    if matches!(st, Standing::Enrolled | Standing::Gone) {
        out.push(mv("file", "His recruit file"));
        return;
    }
    // Signed anywhere, only his file is left to open.
    let open = open.and(match st {
        Standing::SignedHere => Err("He has signed with you.".to_string()),
        Standing::SignedElsewhere => Err("He signed with another school: a signed letter binds him.".to_string()),
        _ => Ok(()),
    });
    let board = w.front_office.college.board.iter().find(|t| t.id == id);
    let offered = board.is_some_and(|t| t.offered.is_some() && t.pulled.is_none());
    // He'd say yes today: you take it yourself, past your staff's plan or a
    // full class (Cain 2026-12-23), whoever runs the board.
    if offered && matches!(st, Standing::Open | Standing::CommittedElsewhere) {
        out.push(main(ruled(mv("force_sign", "Force Sign"), fc::force_block(w, id).map_or(Ok(()), Err))));
    }
    // Offers and pulls wait on the board's owner: your coordinator's while
    // he runs it. The old staff's offer in your fresh start costs nothing to
    // pull.
    let offer = if offered {
        let free = board.is_some_and(|t| fc::free_pull(w, t));
        let mut m = mv("pull", if free { "Pull the old staff's offer" } else { "Pull the offer" });
        if free {
            m["free"] = json!(true);
        }
        ruled(m, fc::pull_rule(w, id))
    } else {
        let offer = format!("Offer a {}", fc::offer_word(w, j));
        ruled(mv("offer", offer), fc::offer_rule(w, id))
    };
    out.push(main(offer));
    // A day on his offer, or the one running: his file has the moves
    // (`docs/design/exploding-offers.md`).
    out.push(match yours::open(w, id) {
        Some(x) => mv("date", format!("Your date: {}", short_text(x.by))),
        None => ruled(mv("date", "Commit by a date"), yours::set_rule(w, id)),
    });
    out.push(if board.is_none() {
        main(ruled(mv("board", "Add to the board"), open.clone()))
    } else {
        let first = if offered { Err("Pull his offer first.") } else { Ok(()) };
        ruled(mv("unboard", "Take off the board"), first)
    });
    // A call or a message, when the era's rules allow it today (talk facts
    // L6, `calendar::contact`).
    out.push(ruled(mv("rcall", "Call him"), reach::call_rule(w, id)));
    send_coach(w, id, out);
    ask_offers(w, id, out);
    let medium = reach::message_rule(w, id);
    let noun = medium.as_ref().map_or("message", |m| m.noun());
    out.push(ruled(mv("rmsg", format!("Send him a {noun}")), medium));
    out.push(ruled(mv("visit_plan", "Plan a visit"), open.clone()));
    if afm_engine::world::ncaa::nil_era(w.year) {
        out.push(ruled(mv("nil", "NIL promise"), open));
    }
    out.push(main(mv("file", "His recruit file")));
}

/// Why your college player can't be asked to play for less.
fn pay_cut_rule(w: &World, id: u32) -> Result<(), String> {
    cuttable(w, id).map(|_| ())
}

/// Whether your desk at program `j` hands out NIL deals: it pays the
/// program, NIL is open and it isn't a service academy.
fn nil_desk_open(w: &World, j: usize) -> bool {
    use afm_engine::calendar::Date;
    use afm_engine::world::ncaa;
    fc::paying(w) == Some(j)
        && (ncaa::nil_era(w.today.year()) || w.today >= Date::ymd(ncaa::NIL_START, 6, 1))
        && !ncaa::service_academy(&w.programs[j])
}

fn school_moves(w: &World, k: usize, h: usize, own: bool, out: &mut Vec<Value>) {
    if !own || !w.seat_head() {
        return;
    }
    let p = &w.people[k];
    let (jv, fr) = school::fields(w, h);
    let grade = school::grade(w, p);
    let now = school::squads(w).into_iter().find(|x| x.0 == k).map(|x| x.1);
    for to in school::Squad::ALL {
        // The teams your school fields; the one he is on stays, greyed.
        let fielded = match to {
            school::Squad::Varsity => true,
            school::Squad::Jv => jv,
            school::Squad::Freshman => fr,
        };
        if fielded {
            let rule = if Some(to) == now {
                Err("He's on that team now.".to_string())
            } else {
                school::squad_takes(to, grade)
            };
            let mut v = mv(
                "squad",
                format!(
                    "Move to {}",
                    if to == school::Squad::Jv { "JV".into() } else { afm_engine::text::lower(to.name()) }
                ),
            );
            v["squad"] = json!(to.key());
            out.push(ruled(v, rule));
        }
    }
    if p.stage == Stage::HighSchool {
        let old = if grade >= 10 { Ok(()) } else { Err("Colleges recruit from the sophomore class up.") };
        out.push(ruled(main(mv("call", "Call a college")), old));
    }
}

/// The moves for a coach (your assistants and the candidates for your openings).
pub fn coach(w: &World, c: usize) -> Vec<Value> {
    let mut out = crate::lane_people::coach_moves(w, c);
    crate::off_duty::mark(w, &mut out);
    out
}

/// The moves for a team: a trade with another NFL club.
pub fn team(w: &World, t: TeamRef) -> Vec<Value> {
    match (views::mine(w), t) {
        (Some(TeamRef::Nfl(me)), TeamRef::Nfl(o)) if me != o && w.seat_head() => {
            let mut v = mv("trade_with", "Trade with them");
            v["team"] = json!(o);
            let mut v = vec![v];
            crate::off_duty::mark(w, &mut v);
            v
        }
        _ => Vec::new(),
    }
}
