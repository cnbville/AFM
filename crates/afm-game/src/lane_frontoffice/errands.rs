//! Sending a coach to talk for you (delegation step 5,
//! `afm_engine::world::front_office::errands`): the order sheet, the coaches
//! you have out, and the text message with its Yes and No. And sending one
//! to find out what other schools offered him (step 6, `asking`): who knows
//! whom, and what he heard.

use afm_engine::calendar::zone;
use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::front_office::errands::{
    self as er, Answer, Errand, Goal, How, Kind, Order, State, Tone, Who, Word,
};
use afm_engine::world::front_office::{asking, college, dollars};
use serde_json::{Value, json};

use crate::views;
use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let r = match cmd {
        "errand_sheet" => game.world.as_mut().map(|w| {
            // A new job's desk sets its deals up on the first look.
            college::ready(w);
            sheet(w, args)
        }),
        "errand_send" => game.world.as_mut().map(|w| send(w, args)),
        "ask_sheet" => game.world.as_mut().map(|w| {
            college::ready(w);
            ask_sheet(w, args)
        }),
        "ask_send" => game.world.as_mut().map(|w| {
            let coach = args.get("coach").and_then(Value::as_u64).ok_or("Pick a coach.")? as usize;
            asking::send(w, id_arg(args)?, coach).map(|text| json!({ "text": text }))
        }),
        "errand_answer" => game.world.as_mut().map(|w| answer(w, args)),
        "errands" => game.world.as_ref().map(|w| Ok(list(w))),
        _ => return None,
    };
    Some(r.unwrap_or_else(|| Err("No world is loaded.".into())))
}

fn word_key(x: Word) -> String {
    match x {
        Word::Visit => "visit".into(),
        Word::Family(id) => format!("family:{id}"),
        Word::Role => "role".into(),
        Word::Tutor => "tutor".into(),
        Word::Council => "council".into(),
    }
}

fn word_of(k: &str) -> Option<Word> {
    Some(match k.split_once(':') {
        Some(("family", id)) => Word::Family(id.parse().ok()?),
        _ => match k {
            "visit" => Word::Visit,
            "role" => Word::Role,
            "tutor" => Word::Tutor,
            "council" => Word::Council,
            _ => return None,
        },
    })
}

fn goal_key(g: Goal) -> &'static str {
    match g {
        Goal::Commit => "commit",
        Goal::Visit => "visit",
        Goal::Keep => "keep",
        Goal::Offers => "offers",
    }
}

fn goal_of(k: &str) -> Option<Goal> {
    [Goal::Commit, Goal::Visit, Goal::Keep].into_iter().find(|g| goal_key(*g) == k)
}

fn goal_words(g: Goal) -> &'static str {
    match g {
        Goal::Commit => "His commitment",
        Goal::Visit => "An official visit",
        Goal::Keep => "His word that he stays",
        Goal::Offers => "What others offered him",
    }
}

fn how_key(h: How) -> &'static str {
    match h {
        How::Call => "call",
        How::Home => "home",
        How::Here => "here",
        How::Around => "around",
    }
}

fn how_of(k: &str) -> Option<How> {
    [How::Call, How::Home, How::Here].into_iter().find(|h| how_key(*h) == k)
}

fn how_words(h: How) -> &'static str {
    match h {
        How::Call => "A phone call",
        How::Home => "A visit to his home",
        How::Here => "A sit-down here",
        How::Around => "Asking around by phone",
    }
}

fn id_arg(args: &Value) -> Result<u32, String> {
    args.get("id").and_then(Value::as_u64).map(|x| x as u32).ok_or_else(|| "Missing id.".into())
}

fn str_arg<'a>(args: &'a Value, k: &str) -> Result<&'a str, String> {
    args.get(k).and_then(Value::as_str).ok_or_else(|| format!("Missing {k}."))
}

/// Who could find out what other schools offered him, or `why` nobody can.
fn ask_sheet(w: &World, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let i = views::person_index(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let name = p.name.clone();
    let s = match asking::sheet(w, id) {
        Ok(s) => s,
        Err(why) => return Ok(json!({ "id": id, "name": name, "why": why })),
    };
    let coaches: Vec<Value> = s
        .coaches
        .iter()
        .map(|c| {
            json!({
                "id": c.coach, "name": w.coaches[c.coach].name, "role": c.role, "why": c.why,
                "reads": [{ "name": "Negotiation", "lo": c.money.0, "hi": c.money.1 }],
            })
        })
        .collect();
    Ok(json!({
        "id": id, "name": name, "pos": p.player.position.name(), "coaches": coaches,
        "back": w.when_text(zone::moment(s.back.0, s.back.1)),
        "schools": s.schools.iter().map(|&k| w.program_name(k)).collect::<Vec<_>>(),
        "more": s.more,
        "last": heard(w, id),
    }))
}

/// The panel on a man's file: what was heard, and whether a coach can ask
/// around now. Null in the years before schools paid.
pub fn asked(w: &World, id: u32) -> Value {
    let (last, why) = (heard(w, id), asking::rule(w, id).err());
    if w.today < afm_engine::calendar::Date::ymd(afm_engine::world::ncaa::NIL_START, 7, 1)
        || (last.is_null() && !w.seat_head())
    {
        return Value::Null;
    }
    json!({ "last": last, "why": why })
}

/// What your coaches last found out about his offers: each school's range,
/// how sure, and who said so. Null when nobody asked.
pub fn heard(w: &World, id: u32) -> Value {
    let Some(f) = asking::found(w, id) else { return Value::Null };
    let school = |k: usize| super::college::brief(w, k);
    json!({
        "on": views::date_text(f.on),
        "days": f.on.days_to(w.today),
        "coach": er::coach_name(w, f.coach),
        "rows": f.heard.iter().map(|h| json!({
            "school": school(h.school), "range": asking::range(h.lo, h.hi), "sure": h.sure.words(), "from": h.from,
        })).collect::<Vec<_>>(),
        "silent": f.silent.iter().map(|&k| school(k)).collect::<Vec<_>>(),
        "doubted": f.doubted.as_ref().map(|(k, x, who)| json!({
            "school": school(*k), "money": dollars(*x), "who": upper_first(who), "say": asking::say(who),
        })),
        "knows": f.knows.iter().map(|&k| school(k)).collect::<Vec<_>>(),
    })
}

/// The order sheet for a man, or `why` nobody can go today.
fn sheet(w: &World, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let i = views::person_index(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let name = p.name.clone();
    let s = match er::sheet(w, id) {
        Ok(s) => s,
        Err(why) => return Ok(json!({ "id": id, "name": name, "why": why })),
    };
    let coaches: Vec<Value> = s
        .coaches
        .iter()
        .map(|c| {
            json!({
                "id": c.coach, "name": w.coaches[c.coach].name, "role": c.role, "why": c.why,
                "reads": [
                    { "name": "Relationships", "lo": c.people.0, "hi": c.people.1 },
                    { "name": "Negotiation", "lo": c.money.0, "hi": c.money.1 },
                ],
            })
        })
        .collect();
    let goals: Vec<Value> =
        s.goals.iter().map(|(g, why)| json!({ "k": goal_key(*g), "t": goal_words(*g), "why": why })).collect();
    let hows: Vec<Value> = s
        .hows
        .iter()
        .map(|(h, r)| {
            json!({
                "k": how_key(*h), "t": how_words(*h),
                "back": r.as_ref().ok().map(|b| w.when_text(zone::moment(b.0, b.1))),
                "why": r.as_ref().err(),
            })
        })
        .collect();
    let words: Vec<Value> = s
        .words
        .iter()
        .map(|(x, on)| json!({ "k": word_key(*x), "t": upper_first(&er::word_text(w, *x, None)), "on": on }))
        .collect();
    Ok(json!({
        "id": id,
        "name": name,
        "pos": p.player.position.name(),
        "who": match s.who { Who::Recruit => "recruit", Who::Transfer => "transfer", Who::Own => "own" },
        "coaches": coaches,
        "goals": goals,
        "hows": hows,
        "words": words,
        "money": s.money.map(|m| json!({
            "now": m.now.round(), "usual": m.usual.round(), "room": m.room.map(f64::round),
        })),
        "heard": heard(w, id),
        // What no coach may do for you (the spec's "Only you").
        "yours": match s.who {
            Who::Own => "A starting job and a number of snaps stay yours to promise.",
            _ => "A starting job, a number of snaps and your own visit stay yours to give.",
        },
    }))
}

fn send(w: &mut World, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let may = args.get("may").and_then(Value::as_array).cloned().unwrap_or_default();
    let may: Option<Vec<Word>> = may.iter().map(|x| x.as_str().and_then(word_of)).collect();
    let order = Order {
        coach: args.get("coach").and_then(Value::as_u64).ok_or("Pick a coach.")? as usize,
        goal: goal_of(str_arg(args, "goal")?).ok_or("No such goal.")?,
        how: how_of(str_arg(args, "how")?).ok_or("No such way to talk.")?,
        limit: args.get("limit").and_then(Value::as_f64),
        may: may.ok_or("No such promise.")?,
        walk: args.get("walk").and_then(Value::as_bool).unwrap_or(false),
    };
    let text = er::send(w, id, order)?;
    Ok(json!({ "text": text }))
}

fn answer(w: &mut World, args: &Value) -> Reply {
    let id = id_arg(args)?;
    let a = Answer::from_key(str_arg(args, "answer")?).ok_or("No such answer.")?;
    let text = er::answer(w, id, a)?;
    Ok(json!({ "text": text, "message": first_text(w) }))
}

fn who_is(w: &World, e: &Errand) -> Value {
    let i = views::person_index(w, e.player);
    json!({
        "id": e.player,
        "name": i.map(|i| w.people[i].name.clone()),
        "pos": i.map(|i| w.people[i].player.position.name()),
    })
}

/// The oldest text that waits for you, as the pop-up shows it: who it is
/// from, his words, each condition on its own line, and the answers.
pub fn first_text(w: &World) -> Value {
    let all = er::waiting(w);
    let Some(e) = all.first() else { return Value::Null };
    let Some(t) = &e.text else { return Value::Null };
    let coach = er::coach_name(w, e.order.coach);
    let player = who_is(w, e);
    let told = t.kind == Kind::Told;
    let offers = t.kind == Kind::Heard;
    let mut lines: Vec<Value> = Vec::new();
    if let Some(m) = t.money {
        lines.push(json!({ "k": "Money", "v": format!("{} a year", dollars(m)) }));
    }
    for x in &t.terms {
        let yours = t.extra.contains(x);
        lines.push(json!({
            "k": if yours { "Yours to promise" } else { "Promise" },
            "v": upper_first(&er::word_text(w, *x, t.visit)),
            "new": yours,
        }));
    }
    if offers && let Some(f) = asking::found(w, e.player) {
        lines.extend(f.heard.iter().map(|h| {
            json!({ "k": w.program_name(h.school), "v": asking::range(h.lo, h.hi), "sub": format!("{}, from {}", h.sure.words(), h.from) })
        }));
    }
    let answers: Vec<[&str; 2]> = match (told, e.declined) {
        _ if offers => vec![["read", "Got it"]],
        (true, _) => vec![["stand", "Back your coach"], ["correct", "Tell him it isn't so"]],
        (_, true) => vec![["back", "Send him back in"], ["home", "Bring him home"]],
        _ => vec![["yes", "Yes"], ["no", "No"]],
    };
    json!({
        "id": e.id,
        "from": if told { player["name"].clone() } else { json!(coach) },
        "coach": e.order.coach,
        "player": player,
        "told": told,
        "goal": goal_key(e.order.goal),
        "body": if e.declined {
            "OK, that's a no. I can go back in once, or leave it there.".to_string()
        } else {
            t.body.clone()
        },
        "lines": if e.declined { Vec::new() } else { lines },
        // Each promise you say yes to goes on your list.
        "promises": !t.terms.iter().all(|x| *x == Word::Visit) && !e.declined,
        "answers": answers,
        "more": all.len() - 1,
        "when": views::date_text(t.since),
    })
}

/// The coaches you have out, and how the last ones went.
fn list(w: &World) -> Value {
    let row = |e: &Errand| {
        json!({
            "id": e.id,
            "player": who_is(w, e),
            "coach": er::coach_name(w, e.order.coach),
            "goal": goal_words(e.order.goal),
            "how": how_words(e.order.how),
            "sent": views::date_text(e.sent),
            "state": match e.state { State::Out => "out", State::Waiting => "waiting", State::Done => "done" },
            "back": (e.state == State::Out).then(|| w.when_text(zone::moment(e.back.0, e.back.1))),
            "text": match e.state {
                State::Waiting => e.text.as_ref().map(|t| t.body.clone()),
                State::Done => Some(e.outcome.clone()),
                State::Out => None,
            },
            "tone": match e.tone { Tone::Good => "good", Tone::Plain => "plain", Tone::Bad => "bad" },
        })
    };
    let all = &w.front_office.errands.list;
    let (done, open): (Vec<&Errand>, Vec<&Errand>) = all.iter().partition(|e| e.state == State::Done);
    json!({
        "out": open.into_iter().map(row).collect::<Vec<_>>(),
        "done": done.into_iter().rev().take(30).map(row).collect::<Vec<_>>(),
        "message": first_text(w),
    })
}

#[cfg(test)]
mod tests {
    use afm_engine::world::seat::{Job, You};
    use afm_engine::world::{Stage, World, WorldOptions};
    use serde_json::{Value, json};

    use crate::Game;

    fn you() -> You {
        serde_json::from_value(json!({
            "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
            "ability": afm_engine::world::ten::Ability::all(12.0), "contacts": 12.0, "pace": "full",
            "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
        }))
        .unwrap()
    }

    /// The order, the text over any screen, Continue waiting for the answer
    /// and the answer itself, through the game's own commands.
    #[test]
    fn a_coach_goes_texts_you_and_nothing_plays_before_your_answer() {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let p = (0..w.programs.len())
            .find(|&p| w.programs[p].plays(w.year) && w.programs[p].division == afm_engine::world::data::Division::D2)
            .unwrap();
        w.start_career(&you(), Job::College(p), 7);
        w.add_class_aged(17);
        let ids: Vec<u32> =
            w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.player.id).take(40).collect();
        let mut g = Game::new(std::env::temp_dir().join("afm-errands-test"));
        g.world = Some(w);
        // A man somebody can go to today, for whatever is open.
        let (id, s, goal) = ids
            .iter()
            .find_map(|&id| {
                let s = g.call("errand_sheet", &json!({ "id": id })).unwrap();
                let goal = s["goals"].as_array()?.iter().find(|x| x["why"].is_null())?["k"].as_str()?.to_string();
                Some((id, s, goal))
            })
            .expect("a recruit to send for");
        let how = s["hows"].as_array().unwrap().iter().find(|x| x["why"].is_null()).unwrap();
        assert!(how["back"].as_str().is_some_and(|x| !x.is_empty()), "{how}");
        let c = &s["coaches"][0];
        assert!(c["name"].is_string() && c["reads"][1]["name"] == "Negotiation", "{c}");
        let moves = crate::lane_core::moves::menu(g.world.as_ref().unwrap(), id);
        assert!(moves.to_string().contains("send_coach"), "{moves}");

        let limit = s["money"]["usual"].clone();
        let args = json!({ "id": id, "coach": c["id"], "goal": goal, "how": how["k"], "limit": limit, "may": [], "walk": false });
        let r = g.call("errand_send", &args).unwrap();
        assert!(r["text"].as_str().unwrap().contains("texts you by"), "{r}");
        let why = g.call("errand_sheet", &json!({ "id": id })).unwrap();
        assert!(why["why"].as_str().unwrap().contains("already"), "{why}");
        assert!(g.call("errand_send", &args).is_err());
        assert_eq!(g.call("errands", &json!({})).unwrap()["out"].as_array().unwrap().len(), 1);

        // Put a text there whatever he found, so the rest is always seen.
        let w = g.world.as_mut().unwrap();
        let e = w.front_office.errands.list.last().unwrap().clone();
        let text = super::er::Text {
            kind: super::Kind::Deal,
            money: None,
            raise: false,
            terms: vec![super::Word::Visit],
            extra: Vec::new(),
            visit: None,
            told: None,
            body: "He says yes. OK?".into(),
            since: w.today,
        };
        let x = w.front_office.errands.list.last_mut().unwrap();
        (x.state, x.text) = (super::State::Waiting, Some(text));
        let m = &g.call("status", &Value::Null).unwrap()["message"];
        assert_eq!(m["id"], e.id);
        assert_eq!(m["lines"][0]["v"], "An official visit");
        assert_eq!(m["answers"][0], json!(["yes", "Yes"]));
        let today = g.world.as_ref().unwrap().today;
        let r = g.call("continue", &json!({})).unwrap();
        assert_eq!(r["blocked"]["message"], true);
        assert_eq!(g.world.as_ref().unwrap().today, today, "no day plays before your answer");
        g.call("errand_answer", &json!({ "id": e.id, "answer": "no" })).unwrap();
        let m = g.call("status", &Value::Null).unwrap()["message"].clone();
        if !m.is_null() {
            assert_eq!(m["answers"][0][0], "back");
            g.call("errand_answer", &json!({ "id": e.id, "answer": "home" })).unwrap();
        }
        let x = g.call("errands", &json!({})).unwrap();
        assert!(x["message"].is_null() && x["out"].as_array().unwrap().is_empty(), "{x}");
        assert_eq!(x["done"].as_array().unwrap().len(), 1);
        assert!(g.call("continue", &json!({ "staff": true })).unwrap()["blocked"].is_null());
    }

    /// Finding out what others offered (step 6): who could ask, the text over
    /// any screen with the schools in it, and the panel on his file.
    #[test]
    fn a_coach_asks_around_and_what_he_heard_is_on_the_file() {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let of = |w: &World, d| {
            (0..w.programs.len())
                .filter(|&p| w.programs[p].plays(w.year) && w.programs[p].division == d)
                .take(4)
                .collect()
        };
        let v: Vec<usize> = of(&w, afm_engine::world::data::Division::FBS);
        w.start_career(&you(), Job::College(v[0]), 7);
        w.add_class_aged(17);
        let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
        w.people[i].cal.offers = v[1..].to_vec();
        let id = w.people[i].player.id;
        let mut g = Game::new(std::env::temp_dir().join("afm-asking-test"));
        g.world = Some(w);
        let moves = crate::lane_core::moves::menu(g.world.as_ref().unwrap(), id).to_string();
        assert!(moves.contains("ask_offers"), "{moves}");
        let file = g.call("recruit_file", &json!({ "id": id })).unwrap();
        assert!(file["asked"]["last"].is_null() && file["asked"]["why"].is_null(), "{}", file["asked"]);
        let s = g.call("ask_sheet", &json!({ "id": id })).unwrap();
        assert_eq!(s["schools"].as_array().unwrap().len(), 3, "{s}");
        let r = g.call("ask_send", &json!({ "id": id, "coach": s["coaches"][0]["id"] })).unwrap();
        assert!(r["text"].as_str().unwrap().contains("texts you what he hears"), "{r}");
        assert_eq!(g.call("errands", &json!({})).unwrap()["out"][0]["goal"], "What others offered him");
        let w = g.world.as_mut().unwrap();
        let e = w.front_office.errands.list.last().unwrap().clone();
        super::er::step_at(w, e.back.0, e.back.1);
        let m = g.call("status", &Value::Null).unwrap()["message"].clone();
        assert_eq!(m["answers"], json!([["read", "Got it"]]));
        assert!(!m["body"].as_str().unwrap().is_empty());
        g.call("errand_answer", &json!({ "id": e.id, "answer": "read" })).unwrap();
        let file = g.call("recruit_file", &json!({ "id": id })).unwrap();
        let last = &file["asked"]["last"];
        let n = last["rows"].as_array().unwrap().len() + last["silent"].as_array().unwrap().len();
        assert_eq!((n, last["days"].as_i64()), (3, Some(0)), "{last}");
        // The page links each school.
        let all = last["rows"].as_array().unwrap().iter().map(|r| &r["school"]);
        for k in all.chain(last["silent"].as_array().unwrap()) {
            assert_eq!(k["ref"]["kind"], "college", "{k}");
        }
    }
}
