//! A pay cut asked from a contract menu (2026-12-31): the same offer a talk
//! makes (`folk::persona::negotiate::pay_cut`), with no talk around it.
//! `pay_cut` is what you see while you pick the number (his pay, and what a
//! number does to your cap or your money); `pay_cut_ask` puts it to him,
//! after its confirm (`big`).

use afm_engine::world::World;
use afm_engine::world::folk::persona::negotiate::contract::has_agent;
use afm_engine::world::folk::persona::negotiate::pay_cut::{self as cut, Verdict, Whose};
use afm_engine::world::front_office::college as desk;
use afm_engine::world::pro::money;
use afm_engine::world::pro::pay_cut::{self as pro, Cut};
use serde_json::{Value, json};

use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let r = match cmd {
        "pay_cut" => game.world.as_ref().map(|w| view(w, args)),
        "pay_cut_ask" => game.world.as_mut().map(|w| ask(w, args)),
        _ => return None,
    };
    Some(r.unwrap_or_else(|| Err("No world is loaded.".into())))
}

fn id(args: &Value) -> Result<u32, String> {
    args.get("id").and_then(Value::as_u64).map(|v| v as u32).ok_or_else(|| "Missing id.".into())
}

fn num(args: &Value, k: &str) -> f64 {
    args.get(k).and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(0.0).max(0.0)
}

fn whose(w: &World, id: u32) -> Result<Whose, String> {
    cut::paid_by_you(w, id).filter(|_| w.seat_head()).ok_or_else(|| "He isn't yours to pay.".into())
}

fn view(w: &World, args: &Value) -> Reply {
    let id = id(args)?;
    let amount = args.get("amount").and_then(Value::as_f64);
    let mut v = json!({ "id": id });
    match whose(w, id)? {
        Whose::Pro(i) => {
            v["level"] = json!("pro");
            v["name"] = json!(w.people[i].name);
            let r = match pro::read(w, i, 0.0) {
                Ok(r) => r,
                Err(why) => {
                    v["why"] = json!(why);
                    return Ok(v);
                }
            };
            v["now"] = json!(r.now.round());
            v["had"] = json!(r.had.round());
            v["floor"] = json!(r.floor.round());
            v["year"] = json!(r.year);
            v["capped"] = json!(money::capped(r.year));
            v["agent"] = json!(
                w.people[i]
                    .pro
                    .as_ref()
                    .and_then(|c| c.agent)
                    .filter(|_| has_agent(w, i))
                    .map(|a| w.market.agents[a].name.clone())
            );
            if let Some(x) = amount {
                let c = Cut {
                    pay: Some(x.round()),
                    guaranteed: num(args, "guaranteed"),
                    incentives: num(args, "incentives"),
                    on: Vec::new(),
                };
                match pro::books(w, i, &c) {
                    Ok(b) => {
                        v["after"] = json!({
                            "hit": b.hit.round(), "hit_after": b.hit_after.round(),
                            "room": b.room.round(), "room_after": b.room_after.round(),
                        });
                    }
                    Err(e) => v["bad"] = json!(e),
                }
            }
        }
        Whose::College(i) => {
            v["level"] = json!("college");
            v["name"] = json!(w.people[i].name);
            let m = match cut::college_money(w, i, None) {
                Ok(m) => m,
                Err(why) => {
                    v["why"] = json!(why);
                    return Ok(v);
                }
            };
            v["now"] = json!(m.now.round());
            let after = match amount.map(|x| cut::college_money(w, i, Some(x.round()))) {
                Some(Ok(x)) => x,
                Some(Err(e)) => {
                    v["bad"] = json!(e);
                    return Ok(v);
                }
                None => return Ok(v),
            };
            v["after"] = json!({
                "left": after.left.round(), "left_after": after.left_after.round(),
                "coll": after.coll.map(|x| [x.0.round(), x.1.round()]),
            });
        }
        Whose::Coach(_) => return Err("A coach's pay is talked over with him.".into()),
    }
    Ok(v)
}

fn ask(w: &mut World, args: &Value) -> Reply {
    let id = id(args)?;
    let who = whose(w, id)?;
    let x = args.get("amount").and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 0.0).ok_or("No number.")?;
    let a = cut::ask(w, id, x, num(args, "guaranteed"), num(args, "incentives"))?;
    let verdict = match a.verdict {
        Verdict::Agreed => "Agreed",
        Verdict::Counter => "Counter",
        Verdict::Lowball => "Lowball",
        Verdict::No => "No",
    };
    let level = if matches!(who, Whose::College(_)) { "college" } else { "pro" };
    // A college player's answer is the NIL desk's own (his row and Change NIL).
    let desk = (level == "college").then(|| desk::reaction(w, id, desk::MoneyKind::Deal)).flatten();
    Ok(json!({
        "level": level, "verdict": verdict, "text": a.lines.join(" "),
        "number": a.number.map(f64::round), "guaranteed": a.guaranteed.map(f64::round),
        "answer": desk.map_or(Value::Null, super::college::answer_json),
    }))
}
