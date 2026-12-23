//! "Asking for you": the people who want a word with you, as the Inbox's
//! screen shows them. The engine reads the list from the world
//! (`persona::coming::comes`: a buried player, a trade ask, the portal, a
//! family crisis, a parent, an agent's deadline, a recruit with a rival's
//! offer); this turns it into rows. Reading changes nothing. An urgent
//! one is a meeting that holds Continue (`coming::day`), opened from here;
//! the rest you answer from here too: a talk with your own man, a call back
//! to his family or to a recruit.

use afm_engine::world::World;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::coming::{self, Approach, Come};
use afm_engine::world::folk::persona::makeup;
use serde_json::{Value, json};

use crate::views;

/// How many wait on you (the Inbox button's count).
pub fn count(w: &World) -> usize {
    coming::comes(w).len()
}

/// The player an approach is about, when he is a person on your books.
fn player_id(a: &Approach) -> Option<u32> {
    match a.who {
        Them::Player(id) | Them::Kin(id, _) => Some(id),
        _ => None,
    }
}

fn name(w: &World, a: &Approach) -> String {
    match a.who {
        Them::Player(id) => views::person_index(w, id).map(|k| w.people[k].name.clone()).unwrap_or_default(),
        Them::Kin(id, _) => views::person_index(w, id)
            .map(|k| format!("{}'s family", w.people[k].name))
            .unwrap_or_else(|| "A family".into()),
        Them::Agent(i) => w.market.agents.get(i).map(|x| x.name.clone()).unwrap_or_else(|| "An agent".into()),
        _ => "Someone".into(),
    }
}

fn sub(a: &Approach) -> &'static str {
    match a.why {
        Come::Snaps => "His snaps",
        Come::TradeRequest => "Wants to be traded",
        Come::Pay => "His contract",
        Come::Future => "His future",
        Come::FamilyCrisis => "Something at home",
        Come::ParentTime => "His playing time",
        Come::AgentDeadline => "An offer on the clock",
        Come::RivalOffer => "A rival's offer",
    }
}

/// The subject of the one-on-one you can open with him, for a man on your
/// roster.
fn subject(a: &Approach) -> Option<&'static str> {
    match (a.who, a.why) {
        (Them::Player(_), Come::Snaps) => Some("role"),
        (Them::Player(_), Come::TradeRequest | Come::Future) => Some("future"),
        (Them::Player(_), Come::Pay) => Some("money"),
        (Them::Player(_), Come::FamilyCrisis) => Some("life"),
        _ => None,
    }
}

fn ini(n: &str) -> String {
    n.split_whitespace().filter_map(|p| p.chars().next()).take(2).collect::<String>().to_uppercase()
}

fn key(a: &Approach) -> String {
    format!("k{}", makeup::key(a.who))
}

/// `talk_asking {open?}`: the list, the one you opened (its page and what
/// you can do), and the urgent one's card.
pub fn page(w: &World, args: &Value) -> Value {
    let list = coming::comes(w);
    let open_key = args.get("open").and_then(Value::as_str).map(str::to_owned);
    let items: Vec<Value> = list
        .iter()
        .map(|a| {
            let n = name(w, a);
            json!({
                "id": key(a), "ini": ini(&n), "name": n, "sub": sub(a), "text": a.words,
                "tag": if a.urgent { "Now" } else { "" }, "urgent": a.urgent,
            })
        })
        .collect();
    // The person you opened, else the first urgent one.
    let at = open_key
        .as_deref()
        .and_then(|k| list.iter().position(|a| key(a) == k))
        .or_else(|| list.iter().position(|a| a.urgent));
    let open = open_key.as_deref().and_then(|k| list.iter().find(|a| key(a) == k)).map(|a| {
        let n = name(w, a);
        json!({
            "id": key(a), "ini": ini(&n), "name": n, "sub": sub(a),
            "quiet": { "tag": if a.urgent { "Now" } else { "Waiting" }, "text": a.words },
            "days": [],
        })
    });
    let stops = at.and_then(|i| list.get(i)).map(|a| {
        let n = name(w, a);
        let mut options = Vec::new();
        // An urgent ask is a meeting that waits for you (`coming::day`):
        // his call or his agent's opens as it is; your own man's talk opens
        // through the one-on-one below, which goes to the same meeting.
        // A family's call that rang today, or a call you set, opens as it
        // is (`coming::open_meeting`).
        let set = coming::meeting(w, a).or_else(|| coming::open_meeting(w, a));
        if let Some(sid) = set
            && subject(a).is_none()
        {
            options.push(json!({ "text": "Take it now", "primary": true, "go": "people_scene", "args": { "id": sid } }));
        }
        if let Some(s) = subject(a)
            && let Some(id) = player_id(a)
        {
            options.push(json!({ "text": "Talk to him now", "primary": true, "cmd": "people_talk", "args": { "id": id, "subject": s }, "scene": true }));
        }
        // Your answer to a trade request, on the spot (`pro::asks`).
        if let (Come::TradeRequest, Some(id), true) = (a.why, player_id(a), w.seat_head()) {
            options.push(json!({ "text": "Let his agent find a trade", "cmd": "fo_trade_ask", "args": { "id": id, "yes": true } }));
            options.push(json!({ "text": "Tell him you won't trade him", "cmd": "fo_trade_ask", "args": { "id": id, "yes": false } }));
        }
        // Calls you return from here: his family about his playing time
        // (`coming::call_family`), a recruit by the contact rules
        // (`recruit_call`, `recruit_message`).
        if set.is_none() {
            match (a.why, player_id(a)) {
                (Come::ParentTime, Some(id)) => options.push(json!({ "text": "Call his family back", "primary": true, "cmd": "people_call_family", "args": { "id": id }, "scene": true })),
                (Come::RivalOffer, Some(id)) => {
                    options.push(json!({ "text": "Call him back", "primary": true, "cmd": "recruit_call", "args": { "id": id }, "scene": true }));
                    options.push(json!({ "text": "Write to him", "cmd": "recruit_message", "args": { "id": id }, "scene": true }));
                }
                _ => {}
            }
        }
        let go = match (a.why, player_id(a)) {
            (Come::RivalOffer, Some(id)) => Some(json!({ "text": "Open his recruiting file", "go": "player", "args": { "id": id, "tab": "Recruiting" } })),
            (_, Some(id)) => Some(json!({ "text": "Open his page", "go": "player", "args": { "id": id } })),
            _ => None,
        };
        options.extend(go);
        json!({
            "tag": if a.urgent { "Now" } else { "Waiting" },
            "kind": sub(a), "name": n, "ini": ini(&n), "sub": sub(a), "text": a.words,
            "options": options,
            "why": if a.urgent {
                "This one can't wait: Continue holds for it. Sent to your staff, he takes it as being left waiting."
            } else if subject(a).is_some() {
                "He waits on you. A week with no talk, he takes it as being left waiting."
            } else {
                match a.why {
                    Come::ParentTime => "His family waits on your call. A week with no call, they take it as being left waiting.",
                    Come::RivalOffer => "He waits on you. A week with no call or message, he takes it as being left waiting.",
                    _ => "",
                }
            },
        })
    });
    json!({ "items": items, "open": open, "stops": stops })
}
