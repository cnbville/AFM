//! "Asking for you": the people who want a word with you, as the Inbox's
//! screen shows them. Two kinds of ask make the list: the people coming to
//! you (`persona::coming::waiting`: a buried player, a trade ask, the
//! portal, a family crisis, a parent, an agent's deadline, a recruit with a
//! rival's offer), less those you have heard or left since they asked; and
//! the families' calls that rang for you and are still open (a recruit's
//! family, your own player's). Reading changes nothing.
//!
//! Each row says who he is (his year, his spot, his role, or a recruit's
//! stars, school and word), your staff's read of where he stands, the
//! reason he gave, what happens if your staff takes it, and whether
//! Continue holds for it, read from the meeting it holds (screen gaps
//! 12-22, gap 8: every row was a name and one sentence, and every urgent
//! row said Continue held for it). Rows go by how much he matters, and the
//! small ones can go to your position coaches in one press
//! (`talk_asking_hand`). Only what your staff could know: public stars,
//! your depth chart, his own words and your staff's read, never a hidden
//! rating.

use afm_engine::calendar::date_text;
use afm_engine::player::PlayingTime;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::Stage;
use afm_engine::world::World;
use afm_engine::world::folk::handoff;
use afm_engine::world::folk::parts::catalogue::your_places;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::coming::{self, Approach, Come, Wait};
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::folk::persona::own_pay;
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{self, pitch, talks};
use afm_engine::world::front_office::offer_read;
use afm_engine::world::stay_seen::Seer;
use serde_json::{Value, json};

use crate::views;

/// One ask on the list: a man coming to you, or a family's call that rang.
enum Ask<'a> {
    Coming(Approach, Wait),
    Call(&'a Scene),
}

impl Ask<'_> {
    fn key(&self) -> String {
        match self {
            // An agent can ask for two of his clients, and a family about
            // his money beside his playing time.
            Ask::Coming(a, _) if a.why == Come::Pay => format!("p{}", a.about),
            Ask::Coming(a, _) => format!("k{}", makeup::key(a.who)),
            Ask::Call(s) => format!("s{}", s.id),
        }
    }
    /// The man it is about.
    fn about(&self) -> u32 {
        match self {
            Ask::Coming(a, _) => a.about,
            Ask::Call(s) => s.a as u32,
        }
    }
    /// The player himself, when he is the one asking: his face goes with it.
    fn man(&self) -> Option<u32> {
        match self {
            Ask::Coming(Approach { who: Them::Player(_), about, .. }, _) => Some(*about),
            _ => None,
        }
    }
    /// The open meeting that answers it, to hand on or take now.
    fn meeting(&self, w: &World) -> Option<u32> {
        match self {
            Ask::Coming(a, k) => match *k {
                Wait::Now(id) | Wait::Set { scene: id, .. } => Some(id),
                _ => coming::meeting(w, a).or_else(|| coming::open_meeting(w, a)),
            },
            Ask::Call(s) => Some(s.id),
        }
    }
}

/// A family's call that rang for you and is still open: a recruit's
/// family, or your own man's (your own call back to them is yours, not
/// theirs).
fn inbound_call(s: &Scene) -> bool {
    !s.done
        && match s.kind {
            Kind::FamilyCall => true,
            Kind::ParentCall => !matches!(s.c, talks::PARENT_CALL_BACK | talks::PARENT_PAY_BACK),
            _ => false,
        }
}

/// Every ask still waiting on you, in no order.
fn asks(w: &World) -> Vec<Ask<'_>> {
    let mut v: Vec<Ask> = coming::waiting(w).into_iter().map(|(a, k)| Ask::Coming(a, k)).collect();
    let held: Vec<u32> = v.iter().filter_map(|x| x.meeting(w)).collect();
    v.extend(w.folk.scenes.iter().filter(|s| inbound_call(s) && !held.contains(&s.id)).map(Ask::Call));
    v
}

/// How many wait on you (the Inbox button's count): the list's own rows.
pub fn count(w: &World) -> usize {
    asks(w).len()
}

fn ini(n: &str) -> String {
    n.split_whitespace().filter_map(|p| p.chars().next()).take(2).collect::<String>().to_uppercase()
}

fn name(w: &World, x: &Ask) -> String {
    let him = || views::person_index(w, x.about()).map(|k| w.people[k].name.clone());
    match x {
        Ask::Coming(a, _) => match a.who {
            Them::Player(_) => him().unwrap_or_default(),
            Them::Kin(..) => him().map_or_else(|| "A family".into(), |n| format!("{n}'s family")),
            Them::Agent(i) => w.market.agents.get(i).map(|x| x.name.clone()).unwrap_or_else(|| "An agent".into()),
            _ => "Someone".into(),
        },
        Ask::Call(s) => folk::plain(&s.title),
    }
}

fn sub(x: &Ask) -> &'static str {
    match x {
        Ask::Coming(a, _) => match a.why {
            Come::Snaps => "His snaps",
            Come::TradeRequest => "Wants to be traded",
            Come::Pay => "His contract",
            Come::Future => "His future",
            Come::Bowl => "Sitting out the bowl",
            Come::FamilyCrisis => "Something at home",
            Come::ParentTime => "His playing time",
            Come::AgentDeadline => "An offer on the clock",
            Come::RivalOffer => "A rival's offer",
        },
        Ask::Call(s) if s.kind == Kind::FamilyCall => "His family calls",
        Ask::Call(_) => "His parents call",
    }
}

/// The subject of the one-on-one you can open with him, for a man on your
/// roster.
fn subject(a: &Approach) -> Option<&'static str> {
    match (a.who, a.why) {
        (Them::Player(_), Come::Snaps) => Some("role"),
        (Them::Player(_), Come::TradeRequest | Come::Future | Come::Bowl) => Some("future"),
        (Them::Player(_), Come::FamilyCrisis) => Some("life"),
        _ => None,
    }
}

/// Your depth chart today, built once for the page.
struct Depth(Option<Vec<(Position, Vec<u32>)>>);

impl Depth {
    /// His place on your chart at his own spot: 0 the first man.
    fn place(&self, w: &World, i: usize) -> Option<(usize, usize)> {
        let p = &w.people[i];
        let pos = p.player.position;
        let list = self.0.as_ref()?.iter().find(|(x, _)| *x == pos)?;
        let k = list.1.iter().position(|&id| id == p.player.id)?;
        Some((k, your_places(w, pos).starters))
    }
}

/// Where he stands on your chart, in words: "Starting", "Second team",
/// "Third team or lower"; None when he isn't on it.
fn chart_words(place: Option<(usize, usize)>) -> Option<&'static str> {
    let (k, n) = place?;
    Some(if k < n {
        "Starting on your depth chart"
    } else if k < 2 * n {
        "Second team on your depth chart"
    } else {
        "Third team or lower on your depth chart"
    })
}

/// What one row knows, for the list and the card.
struct Read {
    /// Who he is: "Junior linebacker, a starter last season".
    who: String,
    /// Where he stands on your chart, your own man only.
    chart: Option<&'static str>,
    /// Your staff's read, in one line, and its tone.
    read: Option<(String, &'static str)>,
    /// The reason he gave, or what the call is about.
    reason: Option<String>,
    /// What would keep him, for a man who asked about his future.
    keep: Vec<String>,
    /// How much he matters, for the order.
    matters: f64,
    /// Small enough to hand to his position coach with the rest.
    small: bool,
}

fn read_of(w: &World, x: &Ask, depth: &Depth, seer: &Seer) -> Read {
    let Some(i) = folk::person(w, x.about()) else {
        return Read {
            who: String::new(),
            chart: None,
            read: None,
            reason: None,
            keep: Vec::new(),
            matters: 0.0,
            small: false,
        };
    };
    let p = &w.people[i];
    let who = coming::him_words(w, i);
    let recruit = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool);
    let why = match x {
        Ask::Coming(a, _) => Some(a.why),
        Ask::Call(_) => None,
    };
    let mut read = None;
    let mut reason = None;
    let mut keep = Vec::new();
    let place = (!recruit).then(|| depth.place(w, i)).flatten();
    // Your staff's read: on staying, for your own man; on your offer, for
    // a recruit.
    if recruit {
        let j = match x {
            Ask::Call(s) => s.b as usize,
            Ask::Coming(..) => afm_engine::world::front_office::program(w).unwrap_or(usize::MAX),
        };
        if j < w.programs.len()
            && let Some(r) = offer_read::read(w, i, j, None, 0.0)
        {
            let s = offer_read::shown(w, i, &r);
            read = Some((format!("Your offer: {}", afm_engine::text::lower_first(&s.words)), s.tone));
        }
    } else if let Some(st) = seer.read(w, i) {
        read = Some((
            format!("On staying: {} ({})", afm_engine::text::lower(st.word), afm_engine::text::lower(st.sure)),
            st.tone,
        ));
        if matches!(why, Some(Come::Future | Come::TradeRequest)) {
            reason = st.told.map(|t| format!("He says: {}", afm_engine::text::lower_first(t)));
            keep = st.keep.iter().map(|k| afm_engine::text::upper_first(k)).collect();
        }
    }
    match x {
        Ask::Call(s) if s.kind == Kind::FamilyCall => {
            reason = pitch::family_about_words(w, s).map(|t| format!("They call after {t}"));
        }
        Ask::Coming(a, _) if reason.is_none() => reason = Some(folk::plain(&a.words)),
        _ => {}
    }
    // How much he matters: a crisis, a trade ask and an agent's clock
    // first; then your own man by his place (your chart, else last season),
    // the likeliest to go ahead of the settled; a recruit by his public
    // stars, your commit ahead.
    let urgent = match x {
        Ask::Coming(a, _) => a.urgent,
        Ask::Call(s) => s.stops,
    };
    let matters = match why {
        Some(Come::FamilyCrisis) => 20.0,
        Some(Come::TradeRequest | Come::AgentDeadline) => 15.0,
        _ if recruit => {
            let base = match p.stars {
                5 => 4.5,
                4 => 3.5,
                3 => 2.0,
                _ => 1.0,
            };
            let mine = afm_engine::world::front_office::program(w);
            base + if p.cal.commit.is_some_and(|c| Some(c.0) == mine) { 1.0 } else { 0.0 }
        }
        _ => {
            let base = match place {
                Some((k, n)) if k < n => 4.0,
                Some((k, n)) if k < 2 * n => 2.5,
                Some(_) => 1.0,
                None => match p.last_role {
                    Some(PlayingTime::Starter) => 4.0,
                    Some(PlayingTime::Rotation) => 3.0,
                    Some(PlayingTime::Backup) => 1.5,
                    _ => 1.0,
                },
            };
            let risk = seer.read(w, i).map_or(0.0, |st| match st.rank {
                1 => 1.0,
                2 => 0.5,
                _ => 0.0,
            });
            base + risk
        }
    } + if urgent { 0.5 } else { 0.0 };
    // Small: not a crisis, a trade ask or an agent's clock; your own man
    // off the two-deep (or a backup or less last season with no chart), or
    // a recruit of three stars or fewer who isn't yours and whose call can
    // wait.
    let small = !matches!(why, Some(Come::FamilyCrisis | Come::TradeRequest | Come::AgentDeadline))
        && if recruit {
            p.stars <= 3
                && !urgent
                && p.cal.commit.is_none_or(|c| Some(c.0) != afm_engine::world::front_office::program(w))
        } else {
            match place {
                Some((k, n)) => k >= 2 * n,
                None => !matches!(p.last_role, Some(PlayingTime::Starter | PlayingTime::Rotation)),
            }
        };
    Read { who, chart: (!recruit).then(|| chart_words(place)).flatten(), read, reason, keep, matters, small }
}

/// When a meeting is set, in words: "Tue 15 Jul, 3:00 PM", "today at 3:00
/// PM".
fn when_words(w: &World, date: afm_engine::calendar::Date, minute: Option<u16>) -> String {
    let at = minute.map(|m| {
        let (h, mm) = (m / 60, m % 60);
        let (h12, ap) = match h {
            0 => (12, "AM"),
            1..=11 => (h, "AM"),
            12 => (12, "PM"),
            _ => (h - 12, "PM"),
        };
        format!("{h12}:{mm:02} {ap}")
    });
    let day = if date == w.today { "today".to_string() } else { date_text(date) };
    match at {
        Some(t) => format!("{day} at {t}"),
        None => day,
    }
}

/// Whether Continue holds for it, in a tag and a sentence, from the
/// meeting it holds (never from the ask alone).
fn wait_words(w: &World, x: &Ask) -> (&'static str, String, bool) {
    let set = |s: &Scene| -> (&'static str, String, bool) {
        let waiting = s.stops && scene::waiting(w).iter().any(|y| y.id == s.id);
        if waiting {
            ("Now", "Continue holds for it until you take it or hand it to your staff.".into(), true)
        } else if s.stops {
            ("Set", format!("Set for {}. Continue holds for it from then.", when_words(w, s.date, s.minute)), false)
        } else if s.kind == Kind::FamilyCall {
            ("Waiting", "A message to call back this week. Continue doesn't hold for it; after a week your staff returns the call.".into(), false)
        } else {
            ("Set", format!("Set for {}. Continue doesn't hold for it.", when_words(w, s.date, s.minute)), false)
        }
    };
    match x {
        Ask::Call(s) => set(s),
        Ask::Coming(a, k) => match *k {
            Wait::Now(_) => ("Now", "Continue holds for it until you take it or hand it to your staff.".into(), true),
            Wait::Set { scene: id, .. } => {
                w.folk.scenes.iter().find(|s| s.id == id).map_or_else(|| ("Waiting", String::new(), false), set)
            }
            Wait::Pending => {
                ("Today", "No meeting set yet: your office puts it on your calendar at its next hour.".into(), false)
            }
            _ if coming::his_coach_takes(w, a) => (
                "Waiting",
                if a.why == Come::ParentTime {
                    "Continue doesn't hold for it. A week with no call, his position coach calls them back.".into()
                } else {
                    "Continue doesn't hold for it. A week with no talk, his position coach sits down with him.".into()
                },
                false,
            ),
            _ if subject(a).is_some() => (
                "Waiting",
                "Continue doesn't hold for it. A week with no talk, he takes it as being left waiting.".into(),
                false,
            ),
            _ => match a.why {
                Come::ParentTime => (
                    "Waiting",
                    "Continue doesn't hold for it. A week with no call, his family takes it as being left waiting."
                        .into(),
                    false,
                ),
                Come::RivalOffer => (
                    "Waiting",
                    "Continue doesn't hold for it. A week with no call or message, he takes it as being left waiting."
                        .into(),
                    false,
                ),
                Come::Pay => (
                    "Waiting",
                    "Continue doesn't hold for it. It stays here until you answer, and nobody agrees to anything for you. A week with no answer, he takes it as being left waiting."
                        .into(),
                    false,
                ),
                _ => ("Waiting", "Continue doesn't hold for it.".into(), false),
            },
        },
    }
}

/// What happens if your staff takes it: the man who takes it and what he
/// does, and what it costs (`handoff::if_not`, `handoff::costs`); with no
/// meeting to hand, what waiting costs.
fn if_staff(w: &World, x: &Ask) -> String {
    match x.meeting(w).and_then(|id| w.folk.scenes.iter().find(|s| s.id == id)) {
        Some(s) => {
            let mut v = vec![handoff::if_not(w, s)];
            v.extend(handoff::costs(w, s));
            v.retain(|t| !t.is_empty());
            v.join(" ")
        }
        None => "Nobody takes it for you: it waits on you.".into(),
    }
}

/// The page's rows in order: how much he matters, then who asked first.
fn rows<'a>(w: &'a World) -> Vec<(Ask<'a>, Read)> {
    let depth = Depth(w.seat_game_depth());
    let seer = Seer::new(w);
    let mut v: Vec<(Ask, Read)> = asks(w)
        .into_iter()
        .map(|x| {
            let r = read_of(w, &x, &depth, &seer);
            (x, r)
        })
        .collect();
    v.sort_by(|a, b| b.1.matters.same_cmp(&a.1.matters).then_with(|| a.0.key().cmp(&b.0.key())));
    v
}

/// The small asks that hold a meeting your position coaches can take.
fn small_meetings(w: &World) -> Vec<(u32, String)> {
    rows(w).into_iter().filter(|(_, r)| r.small).filter_map(|(x, _)| x.meeting(w).map(|id| (id, name(w, &x)))).collect()
}

/// `talk_asking {open?}`: the list, the one you opened, and its card (what
/// he is, your staff's read, what you can do, what happens if your staff
/// takes it).
pub fn page(w: &World, args: &Value) -> Value {
    let list = rows(w);
    let open_key = args.get("open").and_then(Value::as_str).map(str::to_owned);
    let items: Vec<Value> = list
        .iter()
        .map(|(x, r)| {
            let n = name(w, x);
            let (tag, wait, now) = wait_words(w, x);
            let text = match x {
                Ask::Coming(a, _) => a.words.clone(),
                Ask::Call(s) => {
                    pitch::family_about_words(w, s).map_or_else(|| folk::plain(&s.place), |t| format!("After {t}."))
                }
            };
            json!({
                "id": x.key(), "ini": ini(&n), "man": x.man(), "name": n, "sub": sub(x), "text": text,
                "who": r.who, "read": r.read.as_ref().map(|t| &t.0), "tone": r.read.as_ref().map_or("", |t| t.1),
                "tag": tag, "urgent": now, "wait": wait, "small": r.small,
            })
        })
        .collect();
    // The one you opened, else the first that holds Continue, else the top.
    let at = open_key
        .as_deref()
        .and_then(|k| list.iter().position(|(x, _)| x.key() == k))
        .or_else(|| list.iter().position(|(x, _)| wait_words(w, x).2))
        .or(if list.is_empty() { None } else { Some(0) });
    let stops = at.and_then(|k| list.get(k)).map(|(x, r)| card(w, x, r));
    let small = small_meetings(w);
    let hand = (!small.is_empty()).then(|| {
        json!({
            "text": format!("Hand the {} small one{} to your position coaches", small.len(), if small.len() == 1 { "" } else { "s" }),
            "note": "Backups off your two-deep, and families of recruits of three stars or fewer who aren't yours, whose calls can wait. What the talk does for each is his coach's: how good he is with people and how close the two are. A man who wants to hear it from you takes it as being left waiting.",
            "cmd": "talk_asking_hand", "args": {},
        })
    });
    json!({ "items": items, "open": Value::Null, "stops": stops, "hand": hand })
}

/// The card of one ask.
fn card(w: &World, x: &Ask, r: &Read) -> Value {
    let n = name(w, x);
    let (tag, wait, _) = wait_words(w, x);
    let about = x.about();
    let mut options = Vec::new();
    let set = x.meeting(w);
    let a = match x {
        Ask::Coming(a, _) => Some(a),
        Ask::Call(_) => None,
    };
    let sub_talk = a.and_then(subject);
    if let Some(sid) = set
        && sub_talk.is_none()
    {
        options.push(json!({ "text": "Take it now", "primary": true, "go": "people_scene", "args": { "id": sid } }));
    }
    if let Some(s) = sub_talk {
        options.push(json!({ "text": "Talk to him now", "primary": true, "cmd": "people_talk", "args": { "id": about, "subject": s }, "scene": true }));
    }
    if let Some(a) = a {
        // Your answer to a trade request, on the spot (`pro::asks`).
        if a.why == Come::TradeRequest && w.seat_head() {
            options.push(json!({ "text": "Let his agent find a trade", "cmd": "fo_trade_ask", "args": { "id": about, "yes": true } }));
            options.push(json!({ "text": "Tell him you won't trade him", "cmd": "fo_trade_ask", "args": { "id": about, "yes": false } }));
        }
        // Calls you return from here: his family about his playing time
        // (`coming::call_family`), a recruit by the contact rules.
        if set.is_none() {
            match a.why {
                // His pay: talk it out with whoever speaks for him, look
                // at the money, or say not now. The deal is yours alone.
                Come::Pay => {
                    let college = folk::person(w, about).is_some_and(|i| w.people[i].pro.is_none());
                    if college {
                        options.push(json!({ "text": "Call his family back", "primary": true, "cmd": "people_call_family", "args": { "id": about, "pay": true }, "scene": true }));
                        options.push(json!({ "text": "Open the NIL desk", "go": "nil_desk", "args": {} }));
                    } else {
                        let to = if matches!(a.who, Them::Agent(_)) { "Talk terms with his agent" } else { "Talk terms" };
                        options.push(json!({ "text": to, "go": "fo_talk", "args": { "id": about } }));
                    }
                    options.push(json!({ "text": "Not now", "cmd": "people_pay_wait", "args": { "id": about } }));
                }
                Come::ParentTime => options.push(json!({ "text": "Call his family back", "primary": true, "cmd": "people_call_family", "args": { "id": about }, "scene": true })),
                Come::RivalOffer => {
                    options.push(json!({ "text": "Call him back", "primary": true, "cmd": "recruit_call", "args": { "id": about }, "scene": true }));
                    options.push(json!({ "text": "Write to him", "cmd": "recruit_message", "args": { "id": about }, "scene": true }));
                }
                _ => {}
            }
        }
    }
    if let Some(sid) = set {
        let label = w
            .folk
            .scenes
            .iter()
            .find(|s| s.id == sid)
            .map_or_else(|| "Hand to your staff".to_string(), |s| handoff::label(w, s).1);
        options.push(json!({ "text": label, "cmd": "people_hand", "args": { "id": sid } }));
    }
    let recruit =
        folk::person(w, about).is_some_and(|i| matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool));
    let go = match (recruit, views::person_index(w, about)) {
        (true, Some(_)) => Some(
            json!({ "text": "Open his recruiting file", "go": "player", "args": { "id": about, "tab": "Recruiting" } }),
        ),
        (false, Some(_)) => Some(json!({ "text": "Open his page", "go": "player", "args": { "id": about } })),
        _ => None,
    };
    options.extend(go);
    let text = match x {
        Ask::Coming(a, _) => a.words.clone(),
        Ask::Call(s) => folk::plain(&s.title),
    };
    let mut know = vec![json!({ "head": "Who he is", "text": format!("{}.", r.who) })];
    if let Some(c) = r.chart {
        know.push(json!({ "head": "Your chart", "text": format!("{c}.") }));
    }
    if let Some((t, _)) = &r.read {
        know.push(json!({ "head": "Your staff's read", "text": format!("{t}.") }));
    }
    if let Some(t) = &r.reason {
        let t = t.trim_end_matches('.');
        know.push(json!({ "head": "Why", "text": format!("{t}.") }));
    }
    if !r.keep.is_empty() {
        know.push(json!({ "head": "What would keep him", "text": format!("{}.", r.keep.join(", ")) }));
    }
    if let (Some(Come::Pay), Some(i)) = (a.map(|a| a.why), folk::person(w, about)) {
        if let Some(t) = own_pay::numbers(w, i) {
            know.push(json!({ "head": "The numbers", "text": t }));
        }
        if let Some(t) = own_pay::view(w, i) {
            know.push(json!({ "head": "Your people's view", "text": t }));
        }
    }
    know.push(json!({ "head": "If your staff takes it", "text": if_staff(w, x) }));
    json!({
        "tag": tag, "kind": sub(x), "name": n, "ini": ini(&n), "man": x.man(), "sub": sub(x), "text": text,
        "know": know, "options": options, "why": wait,
    })
}

/// `talk_asking_hand`: hands every small ask's meeting to your staff at
/// once (his position coach for your own man, his recruiter for a family's
/// call), as each meeting's own hand-off does: what it does for him is his
/// coach's (`talk_worth`), and only a man who wanted to hear it from you
/// takes it as being left waiting (`coming::handed`).
pub fn hand_small(w: &mut World) -> Result<Value, String> {
    let list = small_meetings(w);
    if list.is_empty() {
        return Err("Nothing small is waiting on you.".into());
    }
    let mut n = 0;
    for (id, _) in &list {
        if scene::hand(w, *id).is_ok() {
            n += 1;
        }
    }
    let text = format!("Your position coaches took {n} of them.");
    Ok(json!({ "done": true, "text": text, "page": page(w, &json!({})) }))
}

/// The confirm's words for `talk_asking_hand` (`big::HEEDS`).
pub fn hand_small_said(w: &World) -> Option<(String, String, usize)> {
    let list = small_meetings(w);
    if list.is_empty() {
        return None;
    }
    let names: Vec<&str> = list.iter().map(|x| x.1.as_str()).take(8).collect();
    let more = list.len().saturating_sub(names.len());
    let mut who = names.join(", ");
    if more > 0 {
        who.push_str(&format!(" and {more} more"));
    }
    Some((who, String::new(), list.len()))
}

#[cfg(test)]
#[path = "asking_tests.rs"]
mod asking_tests;
