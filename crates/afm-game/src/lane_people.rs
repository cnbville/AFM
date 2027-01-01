//! Lane commands: people (docs/final-build/plan.md). `call` answers the
//! commands this lane owns and returns None for any other.
//!
//! Lane 6 of the final build is section 6 on your side: the meetings and
//! talks played as scenes (the takeover's first two weeks, one-on-ones,
//! team talks, press conferences, your boss, parents, staff interviews),
//! your rules and the room, your staff's deals and the market, your
//! coaching network, and the people around your team. The world side lives
//! in `afm_engine::world::folk`.
//!
//! Every text the engine writes carries the screens' link marks
//! (`[[p:12|Name]]` and the like); the screens draw them with `rich`.

use afm_engine::calendar::{Date, Level};
use afm_engine::same::Same;
use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::coach::{Group, Role};
use afm_engine::world::folk::cast::{self, CastRef};
use afm_engine::world::folk::persona::{Them, office};
use afm_engine::world::folk::rules::{Broke, Response, RuleKind};
use afm_engine::world::folk::scene::{Kind, Scene, Who};
use afm_engine::world::folk::talks::{self, Line, PromiseTo, Subject};
use afm_engine::world::folk::{self as folk, Team, bar_goals, boss, facts, juniors, network, staffing, ties};
use afm_engine::world::front_office::planned;
use afm_engine::world::staff::deals;
use afm_engine::world::stay_seen::{self, Seer};
use serde_json::{Value, json};

use crate::views::date_text;
use crate::{Game, Reply};

pub(crate) mod holds;
#[cfg(test)]
mod ledger_tests;

const COMMANDS: [&str; 55] = [
    "people_agenda",
    "people_call_family",
    "people_pay_wait",
    "people_sitdown",
    "people_reference",
    "people_expect",
    "people_scene",
    "people_move_up",
    "people_answer",
    "people_hand",
    "people_handoff",
    "people_holiday_preview",
    "people_duty_preview",
    "people_talk",
    "people_check_in",
    "people_rule_case",
    "people_subject",
    "people_subject_look",
    "people_team_talk",
    "people_line",
    "people_player",
    "people_room",
    "people_rules",
    "people_rules_set",
    "people_reinstate",
    "people_captaincy_back",
    "people_council",
    "people_council_meet",
    "people_position_meet",
    "people_boss",
    "people_boss_meeting",
    "people_staff",
    "people_candidates",
    "people_interview",
    "people_offer",
    "people_fire",
    "people_hs_applicants",
    "people_hs_hire",
    "people_hs_let_go",
    "people_raise",
    "people_junior_candidates",
    "people_junior_hire",
    "people_junior_pick",
    "people_contacts",
    "people_reach",
    "people_cast",
    "people_league",
    "people_log",
    "people_takeover",
    "people_promise_plan",
    "people_promise_facts",
    "people_promise_missing",
    "people_promise_preview",
    "people_promise_make",
    "people_promise_tell",
];

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    if !COMMANDS.contains(&cmd) {
        return None;
    }
    let Some(w) = game.world.as_mut() else { return Some(Err("No world is loaded.".into())) };
    Some(match cmd {
        "people_agenda" => Ok(agenda(w)),
        // Turn the plan setting that keeps a promise on usage off or back
        // on (lane N2): `index` in the agenda's promises, `off`.
        "people_promise_plan" => (|| {
            let k = num(args, "index")? as usize;
            let off = args.get("off").and_then(Value::as_bool).unwrap_or(true);
            folk::usage::set_off(w, k, off)?;
            Ok(agenda(w))
        })(),
        // Promises in your own words (custom promises PW1): what you can
        // give your word on to the man across from you in an open meeting
        // (`id`, the meeting), a draft's confirm card, the promise made and
        // said in the meeting, and telling him (or his family) the real
        // reason before one breaks (`index` in the agenda's promises).
        "people_promise_facts" => (|| {
            let c = word_to(w, args)?;
            Ok(promise_facts(w, &c))
        })(),
        // The promises the world couldn't hold you to, most said first
        // (custom promises lane PW2): kept with your save, so the facts
        // people promise most can be added later.
        "people_promise_missing" => Ok(json!({
            "missing": folk::parts::heard::missing(w)
                .iter()
                .map(|m| json!({ "label": m.label, "count": m.count, "first": m.first.to_string(), "last": m.last.to_string() }))
                .collect::<Vec<_>>()
        })),
        "people_promise_preview" => (|| {
            let c = word_to(w, args)?;
            Ok(json!(folk::parts::preview(w, &c, &draft(args))?))
        })(),
        "people_promise_make" => (|| {
            let id = num(args, "id")? as u32;
            let c = word_to(w, args)?;
            let k = folk::parts::make(w, &c, &draft(args))?;
            folk::parts::in_scene(w, id, k);
            scene(w, id)
        })(),
        "people_promise_tell" => (|| {
            let k = num(args, "index")? as usize;
            let family = args.get("family").and_then(Value::as_bool).unwrap_or(false);
            let told = folk::parts::tell(w, k, family)?;
            let mut v = agenda(w);
            v["told"] = json!(told);
            Ok(v)
        })(),
        "people_scene" => num(args, "id").and_then(|id| scene(w, id as u32)),
        // Call a man in today for a meeting set for a later day.
        "people_move_up" => num(args, "id").and_then(|id| {
            folk::scene::move_up(w, id as u32)?;
            scene(w, id as u32)
        }),
        // Live talks v3, lane N5c: a sit-down with someone in your building
        // (`{coach}`, `{cast}` by link token, or `{compliance: true}`; an
        // `about` player id) and a reference call about a coach
        // (`{coach, source}`, the source's code from his page).
        "people_sitdown" => (|| {
            let who = if let Some(tok) = args.get("cast").and_then(Value::as_str) {
                let c = afm_engine::world::folk::cast::from_token(w, tok).ok_or("No such person.")?;
                Them::Cast(c.r, c.term)
            } else if args.get("compliance").and_then(Value::as_bool) == Some(true) {
                let team = Team::seat(w).ok_or("You have no team.")?;
                office::rules::director(w, team).ok_or("Only a college has a compliance office.")?
            } else {
                Them::Coach(num(args, "coach")? as usize)
            };
            let about = num(args, "about").ok().map(|x| x as u32);
            let id = office::sit::start(w, who, about)?;
            scene(w, id)
        })(),
        "people_reference" => (|| {
            let c = num(args, "coach")? as usize;
            let src = args.get("source").and_then(Value::as_str).ok_or("Missing source.")?;
            let id = office::refs::start(w, c, src)?;
            scene(w, id)
        })(),
        "people_answer" => (|| {
            let id = num(args, "id")? as u32;
            let code = num(args, "code")? as u32;
            // A pick that ends the meeting ends its talk too (a proposal's
            // yes or no while you're still talking).
            if folk::scene::answer(w, id, code)?.done {
                folk::persona::office::prune(w);
            }
            scene(w, id)
        })(),
        "people_expect" => (|| {
            let id = num(args, "id")? as u32;
            let code = num(args, "code")? as u32;
            let s = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?;
            Ok(match talks::expect(w, s, code) {
                Some((what, sure, who)) => json!({ "what": what, "sure": sure, "who": who }),
                None => Value::Null,
            })
        })(),
        // Both sides of handing a meeting on, before you choose (hand-off
        // projections): nothing is changed.
        "people_handoff" => (|| {
            let id = num(args, "id")? as u32;
            let h = folk::handoff::preview(w, id)?;
            Ok(json!(h))
        })(),
        // A standing duty read ahead: who runs it, what you keep and give
        // up, their next two weeks (hand-off projections, item 8).
        "people_duty_preview" => (|| {
            let key = args.get("duty").and_then(Value::as_str).ok_or("Missing duty.")?;
            let d = afm_engine::world::front_office::Duty::from_key(key).ok_or("No such duty.")?;
            let mut v = json!(afm_engine::world::front_office::preview::duty(w, d));
            if let Some(plan) = v["plan"].as_array_mut() {
                for r in plan.iter_mut() {
                    if let Some(d) = r["date"].as_i64() {
                        r["dateText"] = json!(date_text(Date(d as i32)));
                    }
                }
            }
            Ok(v)
        })(),
        // What a holiday of `days` would do to the meetings already set.
        "people_holiday_preview" => {
            let days = num(args, "days").unwrap_or(7) as i32;
            let until = w.today.add(days);
            let mut v = json!(folk::handoff::holiday(w, until));
            if let Some(rows) = v["rows"].as_array_mut() {
                for r in rows.iter_mut() {
                    let d = r["date"].as_i64().unwrap_or(0) as i32;
                    r["dateText"] = json!(date_text(Date(d)));
                }
            }
            v["untilText"] = json!(date_text(until));
            // The huge dates inside and the open decisions that fall due
            // (T3): which bring you back, which your staff takes.
            let extra = crate::lane_core::holiday::preview(w, until);
            v["big"] = extra["big"].clone();
            v["decisions"] = extra["decisions"].clone();
            Ok(v)
        }
        // Hands a meeting on. A stay-or-go talk takes what you want from it
        // (`aim`: keep, let_go or find_out; sanity check J12), else your
        // standing order; `standing: true` makes the aim your standing
        // order for the ones handed on without the sheet.
        "people_hand" => (|| {
            let id = num(args, "id")? as u32;
            let aim = match args.get("aim").and_then(Value::as_str) {
                Some(k) => Some(folk::aim::Aim::from_key(k).ok_or("No such aim.")?),
                None => None,
            };
            if let Some(a) = aim
                && args.get("standing").and_then(Value::as_bool) == Some(true)
            {
                w.folk.hand_aim = a;
            }
            folk::scene::hand_with(w, id, aim)?;
            scene(w, id)
        })(),
        "people_subject" => (|| {
            let id = num(args, "id")? as u32;
            let key = args.get("subject").and_then(Value::as_str).unwrap_or("role");
            let topic = talks::Topic::from_key(key).ok_or("Unknown subject.")?;
            // Turning the talk and the move you set for it are one confirmed
            // step: nothing is said until you say it.
            let code = args.get("code").and_then(Value::as_u64).map(|c| c as u32);
            if let Some(code) = code {
                let ok = talks::turn_preview(w, id, topic)?.is_some_and(|ps| ps.iter().any(|p| p.code == code));
                if !ok {
                    return Err("That isn't on the table for him.".to_string());
                }
            }
            talks::change_topic(w, id, topic)?;
            if let Some(code) = code {
                folk::scene::answer(w, id, code)?;
            }
            scene(w, id)
        })(),
        // What a subject chip would put on the table, before you say it:
        // its moves and tones, and no words from him.
        "people_subject_look" => (|| {
            let id = num(args, "id")? as u32;
            let key = args.get("subject").and_then(Value::as_str).unwrap_or("role");
            let topic = talks::Topic::from_key(key).ok_or("Unknown subject.")?;
            Ok(match talks::turn_preview(w, id, topic)? {
                Some(picks) => json!({ "asks_first": false, "picks": picks }),
                None => json!({ "asks_first": true, "picks": [] }),
            })
        })(),
        // Call his family back about his playing time, or his money (`pay`),
        // from "Asking for you" (`coming::call_family`).
        "people_call_family" => (|| {
            let id = num(args, "id")? as u32;
            let pay = args.get("pay").and_then(Value::as_bool).unwrap_or(false);
            let sid = folk::persona::coming::call_family(w, id, pay)?;
            Ok(json!({ "scene": sid }))
        })(),
        // Tell whoever asked for more money for him that it's not now
        // (`coming::pay_not_now`): nothing about his deal changes.
        "people_pay_wait" => (|| {
            let id = num(args, "id")? as u32;
            let text = folk::persona::coming::pay_not_now(w, id)?;
            Ok(json!({ "done": true, "text": text }))
        })(),
        "people_talk" => (|| {
            let id = num(args, "id")? as u32;
            let subject = args.get("subject").and_then(Value::as_str).unwrap_or("role");
            let topic = talks::Topic::from_key(subject).unwrap_or(talks::Topic::Subject(Subject::Role));
            let sid = talks::start_talk_on(w, id, topic)?;
            Ok(json!({ "scene": sid }))
        })(),
        // Stop for a man's moment at your stop (mentoring day lane CD2): a
        // short talk where you are, at no talk hour.
        "people_check_in" => (|| {
            let id = num(args, "id")? as u32;
            let sid = folk::check_in::check_in(w, id)?;
            Ok(json!({ "scene": sid }))
        })(),
        // His skipped lift, taken up under your team rules from the stop.
        "people_rule_case" => (|| {
            let id = num(args, "id")? as u32;
            Ok(json!({ "scene": folk::rules::take_up(w, id)? }))
        })(),
        "people_team_talk" => talks::start_team_talk(w).map(|sid| json!({ "scene": sid })),
        "people_line" => (|| {
            let id = num(args, "id")? as u32;
            let line = match args.get("line").and_then(Value::as_str).unwrap_or("") {
                "level" => Some(Line::Level),
                "push" => Some(Line::Push),
                "watch" => Some(Line::Watch),
                _ => None,
            };
            talks::set_line(w, id, line);
            player(w, id)
        })(),
        "people_player" => num(args, "id").and_then(|id| player(w, id as u32)),
        "people_room" => Ok(room(w)),
        "people_rules" => Ok(rules(w)),
        "people_rules_set" => rules_set(w, args),
        // A man you suspended indefinitely, taken back.
        "people_reinstate" => (|| {
            let said = folk::arrests::reinstate(w, num(args, "id")? as u32)?;
            let mut v = rules(w);
            v["said"] = json!(said);
            Ok(v)
        })(),
        // His captaincy, taken away over what he did, given back.
        "people_captaincy_back" => (|| {
            let said = folk::captain::taken::give_back(w, num(args, "id")? as u32)?;
            let mut v = rules(w);
            v["said"] = json!(said);
            Ok(v)
        })(),
        "people_council" => (|| {
            let ids: Vec<u32> = args
                .get("ids")
                .and_then(Value::as_array)
                .ok_or("Missing ids.")?
                .iter()
                .filter_map(|v| v.as_u64().map(|x| x as u32))
                .take(8)
                .collect();
            Team::to_run(w, "The leadership council")?;
            w.folk.rules.council = ids;
            Ok(rules(w))
        })(),
        "people_council_meet" => {
            afm_engine::world::folk::persona::gameday::group::start_council(w).map(|sid| json!({ "scene": sid }))
        }
        // A position room's meeting (group talks, item 9): `group` is the
        // room, 0 quarterbacks to 7 specialists.
        "people_position_meet" => (|| {
            use afm_engine::world::coach::Group;
            let g = num(args, "group")? as usize;
            let g = *Group::ALL.get(g).ok_or("No such position room.")?;
            afm_engine::world::folk::persona::crowd::start_position_room(w, g).map(|sid| json!({ "scene": sid }))
        })(),
        "people_boss" => Ok(boss_page(w)),
        "people_boss_meeting" => boss::request_meeting(w).map(|sid| json!({ "scene": sid })),
        "people_staff" => Ok(staff(w)),
        "people_candidates" => role_arg(args).map(|r| crate::lane_hiring::search(w, r, args)),
        "people_interview" => (|| {
            let c = num(args, "coach")? as usize;
            let r = role_arg(args)?;
            staffing::start_interview(w, c, r).map(|sid| json!({ "scene": sid }))
        })(),
        "people_offer" => (|| {
            let c = num(args, "coach")? as usize;
            let r = role_arg(args)?;
            let text = folk::hiring::offer(w, c, r, crate::lane_hiring::offer_terms(w, args)?)?;
            Ok(json!({ "text": text, "staff": staff(w) }))
        })(),
        "people_fire" => {
            num(args, "coach").and_then(|c| staffing::start_firing(w, c as usize).map(|sid| json!({ "scene": sid })))
        }
        // Your high school staff (coaching careers gap 4): who could take an
        // open stipend, recommending one to the principal, letting one go.
        "people_hs_applicants" => role_arg(args).map(|r| hs_applicants(w, r)),
        "people_hs_hire" => (|| {
            let r = role_arg(args)?;
            let who = hs_who(args.get("who").and_then(Value::as_str).ok_or("Missing who.")?)?;
            let text = afm_engine::world::hs_assistants::hire(w, r, who)?;
            Ok(json!({ "text": text, "staff": staff(w) }))
        })(),
        "people_hs_let_go" => (|| {
            let slot = num(args, "slot")? as u32;
            let text = afm_engine::world::hs_assistants::let_go(w, slot)?;
            Ok(json!({ "text": text, "staff": staff(w) }))
        })(),
        "people_raise" => (|| {
            let c = num(args, "coach")? as usize;
            let share = args.get("share").and_then(Value::as_f64).unwrap_or(0.1);
            let text = staffing::raise(w, c, share)?;
            Ok(json!({ "text": text, "staff": staff(w) }))
        })(),
        // Your graduate assistants, analysts and quality-control coaches
        // (C36): who could take an open post, hiring one, and letting the
        // room's coach bring one in.
        "people_junior_candidates" => junior_post(args).map(|p| junior_candidates(w, p)),
        "people_junior_hire" => (|| {
            let post = junior_post(args)?;
            let who = match (num(args, "coach"), num(args, "former")) {
                (Ok(c), _) => juniors::Applicant::Coach(c as usize),
                (_, Ok(f)) => juniors::Applicant::Former(f as u32),
                _ => return Err("Missing coach or former.".to_string()),
            };
            let text = juniors::hire(w, who, post, group_arg(args))?;
            Ok(json!({ "text": text, "staff": staff(w) }))
        })(),
        "people_junior_pick" => (|| {
            let post = junior_post(args)?;
            let g = group_arg(args).ok_or("Missing group.")?;
            let text = juniors::staff_pick(w, post, g)?;
            Ok(json!({ "text": text, "staff": staff(w) }))
        })(),
        "people_contacts" => Ok(contacts(w)),
        "people_reach" => (|| {
            let c = num(args, "coach")? as usize;
            let how = network::How::from(args.get("how").and_then(Value::as_str).unwrap_or("call"));
            let why = network::Why::from(args.get("why").and_then(Value::as_str).unwrap_or("catchup"));
            let p = args.get("player").and_then(Value::as_u64).map(|x| x as u32);
            let text = network::reach_out(w, c, how, why, p)?;
            Ok(json!({ "text": text, "contacts": contacts(w) }))
        })(),
        "people_cast" => args
            .get("tok")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing tok.".to_string())
            .and_then(|t| cast_page(w, t)),
        "people_league" => Ok(league(w)),
        "people_log" => Ok(log(w, args)),
        "people_takeover" => Ok(takeover(w)),
        _ => Err(format!("Unknown command: {cmd}")),
    })
}

pub(crate) fn num(args: &Value, k: &str) -> Result<u64, String> {
    args.get(k)
        .and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .ok_or_else(|| format!("Missing {k}."))
}

/// A staff role from `{role}`: "oc", "dc" or a position group's name.
pub(crate) fn role_arg(args: &Value) -> Result<Role, String> {
    let r = args.get("role").and_then(Value::as_str).ok_or("Missing role.")?;
    Ok(match r {
        "oc" => Role::OffensiveCoordinator,
        "dc" => Role::DefensiveCoordinator,
        g => Role::PositionCoach(
            Group::ALL.iter().copied().find(|x| group_key(*x) == g).ok_or_else(|| format!("No such role: {g}"))?,
        ),
    })
}

pub(crate) fn group_key(g: Group) -> &'static str {
    match g {
        Group::QB => "qb",
        Group::RB => "rb",
        Group::Receivers => "wr",
        Group::OL => "ol",
        Group::DL => "dl",
        Group::LB => "lb",
        Group::DB => "db",
        Group::Specialists => "st",
    }
}

fn junior_post(args: &Value) -> Result<afm_engine::world::coach::Post, String> {
    args.get("post").and_then(Value::as_str).and_then(juniors::post_from).ok_or_else(|| "Missing post.".to_string())
}

/// A room from `group` (its key, "qb" to "st").
fn group_arg(args: &Value) -> Option<Group> {
    let g = args.get("group").and_then(Value::as_str)?;
    Group::ALL.iter().copied().find(|x| group_key(*x) == g)
}

/// Who could take an open junior post on your staff.
fn junior_candidates(w: &World, post: afm_engine::world::coach::Post) -> Value {
    let rows: Vec<Value> = juniors::candidates(w, post)
        .into_iter()
        .map(|p| {
            json!({
                "coach": p.coach,
                "former": p.former,
                "link": p.coach.map_or_else(|| p.name.clone(), |c| folk::coach_link(w, c)),
                "age": p.age,
                "now": p.now,
                "played": p.played,
                "tie": p.tie,
                "group": group_key(p.group),
                "room": upper_first(p.group.name()),
                "read": p.read.map(|r| json!([r.0, r.1])),
                "potential": p.potential,
                "takes": p.takes,
            })
        })
        .collect();
    let open = juniors::posts(w).iter().find(|x| x.0 == post).map_or(0, |x| x.2);
    json!({
        "post": juniors::post_key(post),
        "postName": upper_first(post.name()),
        "open": open,
        "pay": Team::seat(w).map(|t| money(afm_engine::world::staff::junior_pay(w, t.employer(), post))),
        "rows": rows,
        "hours": talks::hours_left(w),
    })
}

pub(crate) fn role_key(r: Role) -> String {
    match r {
        Role::OffensiveCoordinator => "oc".into(),
        Role::DefensiveCoordinator => "dc".into(),
        Role::PositionCoach(g) => group_key(g).into(),
        Role::HeadCoach => "hc".into(),
    }
}

/// A text without its link marks: "[[p:7|Jalen Carter]]" reads "Jalen Carter".
pub(crate) fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(a) = rest.find("[[") {
        out.push_str(&rest[..a]);
        let Some(z) = rest[a..].find("]]") else {
            out.push_str(&rest[a..]);
            return out;
        };
        let inner = &rest[a + 2..a + z];
        out.push_str(inner.rsplit_once('|').map_or(inner, |(_, n)| n));
        rest = &rest[a + z + 2..];
    }
    out.push_str(rest);
    out
}

fn team_json(w: &World, t: Team) -> Value {
    let (k, i) = t.parts();
    json!({ "kind": k, "id": i, "name": t.name(w), "link": t.link(w) })
}

fn level_key(l: Level) -> &'static str {
    match l {
        Level::Nfl => "nfl",
        Level::College => "college",
        _ => "hs",
    }
}

pub(crate) fn money(d: f64) -> String {
    afm_engine::numbers::money(d)
}

/// Trust in words (players, staff and the people around you).
fn trust_words(t: f32) -> &'static str {
    match t {
        x if x >= 0.8 => "Would run through a wall for you",
        x if x >= 0.65 => "Trusts you",
        x if x >= 0.5 => "Buying in",
        x if x >= 0.38 => "Waiting to see",
        x if x >= 0.25 => "Doubts you",
        _ => "Has stopped listening",
    }
}

fn warmth_words(t: f32) -> &'static str {
    match t {
        x if x >= 0.8 => "Close friend",
        x if x >= 0.6 => "Good friend",
        x if x >= 0.4 => "Friendly",
        x if x >= 0.2 => "Acquaintance",
        _ => "A name in your phone",
    }
}

/// Whether someone in a scene is your own coach.
fn is_you(w: &World, who: &Who) -> bool {
    matches!(who, Who::Coach(c) if afm_engine::world::stories::seat_coach(w) == Some(*c))
}

fn who_json(w: &World, who: &Who) -> Value {
    match who {
        Who::Player(id) => match folk::person(w, *id) {
            Some(i) => {
                json!({ "kind": "player", "id": id, "link": folk::player_link(w, i), "pos": w.people[i].player.position.name() })
            }
            None => json!({ "kind": "player", "id": id, "link": "A former player" }),
        },
        Who::Coach(c) => {
            json!({ "kind": "coach", "id": c, "link": folk::coach_link(w, *c), "role": facts::coach_role(w, *c) })
        }
        Who::Cast(tok) => match cast::from_token(w, tok) {
            Some(c) => json!({ "kind": "cast", "tok": tok, "link": c.link(), "role": c.title, "she": c.she }),
            None => json!({ "kind": "cast", "tok": tok, "link": "" }),
        },
        Who::Group(g) => json!({ "kind": "group", "link": g }),
    }
}

fn scene_brief(w: &World, s: &Scene) -> Value {
    json!({
        "id": s.id,
        "kind": format!("{:?}", s.kind),
        "kindName": afm_engine::world::ground::scenes::kind_of(s).map_or(s.kind.name(), |g| g.name()),
        "title": s.title,
        "date": s.date.0,
        "dateText": date_text(s.date),
        "today": s.date == w.today,
        "late": s.date < w.today,
        "place": s.place,
        "stops": s.stops,
        "withStaff": s.with_staff && !s.done,
        "opened": s.opened,
        "done": s.done,
        "handed": s.handed,
        "hand": { "tone": folk::handoff::label(w, s).0, "label": folk::handoff::label(w, s).1 },
        "outcome": s.outcome,
        // Scenes filed by older versions can hold your own coach.
        "who": s.who.iter().filter(|x| !is_you(w, x)).take(4).map(|x| who_json(w, x)).collect::<Vec<_>>(),
    })
}

/// One scene, opened when you look at it.
/// Who you give your word to in an open meeting of today's (`id`).
fn word_to(w: &World, args: &Value) -> Result<folk::parts::Ctx, String> {
    let id = num(args, "id")? as u32;
    let open = w.folk.scenes.iter().any(|s| s.id == id && !s.done && s.date <= w.today);
    open.then(|| folk::parts::Ctx::of_scene(w, id))
        .flatten()
        .ok_or_else(|| "There's nobody here to give your word to.".to_string())
}

/// A promise as the builder sends it: the fact's code (0, vague words),
/// the coach it's about, its argument, mark, number and span, his side,
/// in writing, in public and your own words.
fn draft(args: &Value) -> folk::parts::Draft {
    let n = |k: &str| {
        args.get(k).and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))).unwrap_or(0.0)
    };
    let b = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    folk::parts::Draft {
        fact: n("fact") as u16,
        about: n("about") as u32,
        arg: n("arg") as u16,
        mark: n("mark") as u8,
        n: n("n") as f32,
        span: n("span") as u8,
        side: n("side") as u16,
        written: b("written"),
        public: b("public"),
        words: args.get("words").and_then(Value::as_str).unwrap_or("").to_string(),
    }
}

/// The builder's choices for the man across from you: every fact that fits
/// him at your seat with its marks, arguments, number and spans, his side's
/// choices, and whether vague words (a promise of care) are open.
fn promise_facts(w: &World, c: &folk::parts::Ctx) -> Value {
    let name = match c.to {
        PromiseTo::Player(id) => folk::person(w, id).map_or_else(|| "him".into(), |i| w.people[i].name.clone()),
        PromiseTo::Coach(k) => w.coaches.get(k).map_or_else(|| "him".into(), |x| x.name.clone()),
        PromiseTo::Cast(..) => "them".into(),
    };
    let player = matches!(c.to, PromiseTo::Player(_));
    let sides: Vec<Value> = folk::parts::catalogue::sides(w, c)
        .into_iter()
        .map(|(code, name)| json!({ "code": code, "name": name }))
        .collect();
    json!({
        "to": name,
        "family": c.family,
        "care": player,
        "facts": folk::parts::catalogue::offers(w, c),
        "sides": sides,
        "wordsMax": folk::parts::WORDS_MAX,
    })
}

fn scene(w: &mut World, id: u32) -> Reply {
    // A meeting set for a later day stays closed until its day.
    let future = w.folk.scenes.iter().find(|s| s.id == id).is_some_and(|s| s.date > w.today && !s.opened);
    let mut s = if future { w.folk.scenes.iter().find(|s| s.id == id).cloned() } else { folk::scene::open(w, id) }
        .ok_or("No such meeting.")?;
    // Before its day a meeting names who it's with from the calendar, so
    // the page shows the man and your staff's read on him to prepare with.
    if future {
        s.who = folk::scene::across(w, &s);
    }
    let mut v = scene_brief(w, &s);
    v["future"] = json!(future);
    // The calm month's page of the men who may leave.
    v["leavers"] = json!(crate::lane_core::calm::page(w, &s));
    v["canMoveUp"] = json!(future && folk::scene::can_move_up(w, &s));
    // The talk a story meeting's private answer opened (J9): the screen goes to it.
    v["opens"] = json!(afm_engine::world::storylines::private::opened_by(w, s.id));
    v["lines"] = if future {
        let at = if s.place.is_empty() { String::new() } else { format!(", {}", s.place) };
        let mut lines = vec![
            json!({ "by": 0, "name": "", "text": format!("Set for {}{at}. Your staff has it on the calendar; it opens that morning.", date_text(s.date)), "tell": null }),
        ];
        if let Some(about) = future_about(w, &s) {
            lines.push(json!({ "by": 0, "name": "", "text": about, "tell": null }));
        }
        json!(lines)
    } else {
        let mut lines = json!(s.lines);
        // Before your first word to your own man: what this talk weighs when
        // it is a rare one or one of many (`folk::talk_worth`).
        if let Some(t) = weighs(w, &s).filter(|_| !s.done && s.lines.iter().all(|l| l.by != 1))
            && let Some(v) = lines.as_array_mut()
        {
            v.push(json!({ "by": 0, "name": "", "text": t, "tell": null }));
        }
        lines
    };
    // A move's name speaks to whoever is across from you: "Tell them
    // straight" to the team, "Tell her straight" to the principal.
    let them = match s.who.first() {
        Some(Who::Group(_)) | None => "them",
        Some(Who::Cast(tok)) if cast::from_token(w, tok).is_some_and(|c| c.she) => "her",
        _ => "him",
    };
    let picks: Vec<Value> = s
        .picks
        .iter()
        .map(|p| {
            let mut v = json!(p);
            v["mv"] = json!(p.mv.replace(" him ", &format!(" {them} ")));
            v
        })
        .collect();
    v["picks"] = json!(picks);
    // Face to face (lane 14, D1): his face for the last thing he said, the
    // subject chips of a one-on-one and a timed room's clock.
    if matches!(s.kind, Kind::OneOnOne | Kind::CombineTalk) && matches!(s.who.first(), Some(Who::Player(_))) {
        let last = s.lines.iter().rev().find(|l| l.by == 2);
        let mood = match s.who.first() {
            Some(Who::Player(id)) => folk::person(w, *id).map_or(0.0, |i| w.people[i].mood),
            _ => 0.0,
        };
        v["face"] = face_cue(last.and_then(|l| l.tell.as_deref()), mood);
        v["room"] = json!(if s.kind == Kind::CombineTalk {
            if s.place.contains("Indianapolis") { "combine" } else { "office" }
        } else {
            Team::seat(w).map_or("college", |t| level_key(t.level()))
        });
    }
    if s.kind == Kind::OneOnOne {
        // Where he stands on staying, in a stay-or-go talk: your staff's read,
        // words only (sanity check J1).
        v["stay"] = stay_seen::in_talk(w, &s).map_or(Value::Null, |x| stay_json(w, &x));
        v["subject"] = json!(talks::Topic::of(s.b).key());
        // His friend's leaving is a chip only while it weighs on him.
        v["subjects"] = json!(
            talks::subjects_for(w, s.a as u32)
                .into_iter()
                .map(|(key, name)| json!({ "key": key, "name": name }))
                .collect::<Vec<_>>()
        );
        // The bars move with each line (new bugs, Cain 2026-11-03): where he
        // came in, and where he is now. His mood lands when the talk ends, so
        // until then it is where he came in plus the talk so far.
        if s.c & 2 != 0
            && let Some(i) = folk::person(w, s.a as u32)
        {
            let p = &w.people[i];
            let you = w.career.as_ref().map(|c| c.coach as u32);
            let mood = if s.done { p.mood } else { (p.mood + s.f[1]).clamp(-1.0, 1.0) };
            v["bars"] = json!({
                "trust": (Some(p.trust_in) == you).then(|| json!({ "from": s.f[2], "now": p.trust, "words": trust_words(p.trust) })),
                "mood": { "from": s.f[3], "now": mood, "words": talks::mood_words(mood) },
            });
        }
    }
    if s.kind == Kind::CombineTalk {
        v["clock"] = json!({ "left": s.c.max(0), "of": s.f[0] as i64 });
    }
    // A ground scene's running state is a table the screens never show.
    v["docs"] = json!(s.docs.iter().filter(|d| !afm_engine::world::ground::scenes::is_state(d)).collect::<Vec<_>>());
    if let Some(g) = afm_engine::world::ground::scenes::kind_of(&s) {
        v["kindName"] = json!(g.name());
        v["ground"] = crate::lane_groundweek::scene_part(w, &s);
    }
    // You can give your word to the man across from you (custom promises
    // PW1): a player, or a coach on your staff with something to promise.
    v["promise"] = json!(
        !future
            && !s.done
            && folk::parts::Ctx::of_scene(w, s.id).is_some_and(|c| {
                matches!(c.to, PromiseTo::Player(_)) || !folk::parts::catalogue::offers(w, &c).is_empty()
            })
    );
    v["step"] = json!(s.step);
    v["hours"] = json!(talks::hours_left(w));
    v["team"] = s.team.map_or(Value::Null, |t| team_json(w, t));
    // A compliance meeting's case, once you know of it: the way back to it.
    v["case"] = json!(crate::lane_compliance::case_page::of_scene(w, &s));
    // The others waiting today, for "next meeting".
    let next = w
        .folk
        .scenes
        .iter()
        .filter(|x| !x.done && x.id != id && x.date <= w.today)
        .map(|x| json!({ "id": x.id, "title": x.title, "kindName": x.kind.name() }))
        .next();
    v["next"] = next.unwrap_or(Value::Null);
    Ok(v)
}

/// How rare this one-on-one is, in a sentence; None for an ordinary one and
/// every other meeting.
fn weighs(w: &World, s: &Scene) -> Option<&'static str> {
    (s.kind == Kind::OneOnOne && !folk::talks::is_check_in(s))
        .then(|| folk::person(w, s.a as u32))
        .flatten()
        .and_then(|i| folk::talk_worth::rare_words(w, w.people[i].player.id))
}

/// What a one-on-one set for a later day is about, as your staff hears it:
/// the subject he comes in with, named as its chip is on the talk page
/// ("Stuck behind Marcus"), else the subject's own name.
fn future_about(w: &World, s: &Scene) -> Option<String> {
    if s.kind != Kind::OneOnOne || talks::is_check_in(s) {
        return None;
    }
    let id = s.a as u32;
    folk::person(w, id)?;
    let topic = afm_engine::world::folk::talk_points::Topic::of(s.b);
    let name = talks::subjects_for(w, id)
        .into_iter()
        .find(|(key, _)| *key == topic.key())
        .map_or_else(|| upper_first(topic.subject().name()), |(_, name)| name);
    Some(format!("What it's about, as your staff hears it: {name}."))
}

/// Your staff's read of where he stands on staying (sanity check J1), for
/// the talk page and the portal desk: words only, never his lean or bar.
pub(crate) fn stay_json(w: &World, st: &stay_seen::Stay) -> Value {
    json!({
        "word": st.word, "tone": st.tone, "sure": st.sure,
        "who": talks::adviser_words(w, st.adviser),
        "asked": st.asked.map(date_text), "told": st.told,
        "base": st.base.map(upper_first), "pushes": st.pushes.iter().map(|x| upper_first(x)).collect::<Vec<_>>(),
        "holds": st.holds.iter().map(|x| upper_first(x)).collect::<Vec<_>>(), "keep": st.keep,
    })
}

/// His face for a tell your read caught (dialogue D1): the drawn head's
/// expression and how strongly, which way he turns (degrees, to his left)
/// and how far he drops his eyes, with the words. A line with no tell reads
/// from his mood.
fn face_cue(tell: Option<&str>, mood: f32) -> Value {
    let (expr, strength, yaw, down, words) = match tell.unwrap_or("") {
        t if t.starts_with("He nods like he already knew it") => ("smirk", 0.8, 0, -3, "A half smile, chin up"),
        t if t.starts_with("He looks you in the eye") => ("game_face", 0.8, 0, 0, "Eyes on yours"),
        t if t.starts_with("His shoulders drop") => ("slight_smile", 1.0, 4, 5, "Softer"),
        t if t.starts_with("His jaw works") => ("game_face", 1.3, 14, 2, "Jaw set, looking off"),
        t if t.starts_with("He mentions his agent") => ("smirk", 0.5, -10, 0, "Glances away"),
        t if t.starts_with("He says his dad") => ("tight_smile", 1.0, 8, 0, "A tight smile"),
        t if t.starts_with("Short answers") => ("game_face", 1.0, 24, 4, "Looking at the door"),
        t if t.starts_with("He gives you nothing") => ("game_face", 0.6, 0, 0, "Nothing on his face"),
        t if t.starts_with("He shifts in his chair") => ("tight_smile", 0.6, -8, 3, "Shifting"),
        t if t.starts_with("He held your eyes") => ("game_face", 0.9, 0, 0, "Steady eyes"),
        t if t.starts_with("His jaw set") => ("game_face", 1.5, 6, -4, "Jaw set, leaning back"),
        t if t.starts_with("He looked at the table") => ("game_face", 0.5, 4, 14, "Eyes on the table"),
        _ if mood < -0.35 => ("game_face", 1.1, 10, 6, "Closed off"),
        _ if mood < -0.1 => ("tight_smile", 0.8, 6, 2, "Guarded"),
        _ if mood > 0.35 => ("smile", 0.9, 0, 0, "At ease"),
        _ => ("slight_smile", 0.9, 0, 0, "Waiting"),
    };
    json!({ "expression": expr, "strength": strength, "yaw": yaw, "down": down, "words": words })
}

/// The people hub: what waits for you, your week's hours, the room, your
/// boss, the takeover and the latest of the log.
fn agenda(w: &World) -> Value {
    let Some(team) = Team::seat(w) else { return json!({ "none": true }) };
    let level = team.level();
    // What your staff has in your calm first month waits on them.
    let (mut theirs, mut waiting): (Vec<&Scene>, Vec<&Scene>) =
        w.folk.scenes.iter().filter(|s| !s.done).partition(|s| s.with_staff);
    waiting.sort_by_key(|s| (s.date, s.id));
    theirs.sort_by_key(|s| (s.date, s.id));
    let recent: Vec<Value> = w.folk.scenes.iter().rev().filter(|s| s.done).take(8).map(|s| scene_brief(w, s)).collect();
    let b = boss::over_you(w, team);
    let mood = talks::team_mood(w, team);
    let season = w.year;
    let goals: Vec<Value> = w
        .folk
        .goals
        .iter()
        .filter(|g| Team::run(w).is_some() && g.season >= season - 1)
        .map(|g| json!({ "season": g.season, "words": upper_first(&g.kind.words(level)), "met": g.met, "stretch": g.tier > 0, "tier": bar_goals::tier_words(g.tier) }))
        .collect();
    let (promises, closed) = ledger(w);
    let due: Vec<Value> =
        facts::due(w, team).into_iter().take(6).map(|(d, t)| json!({ "date": date_text(d), "text": t })).collect();
    json!({
        "team": team_json(w, team),
        "level": level_key(level),
        "date": date_text(w.today),
        "hours": { "left": talks::hours_left(w), "week": talks::week_budget(w) },
        "mood": { "value": mood, "words": talks::mood_words(mood) },
        "boss": { "link": b.link, "title": b.title, "trust": b.trust, "words": b.words },
        "run": Team::run(w).is_some(),
        "expectation": w.folk.mine.expectation,
        "waiting": waiting.iter().map(|s| scene_brief(w, s)).collect::<Vec<_>>(),
        "withStaff": theirs.iter().map(|s| json!({ "id": s.id, "title": s.title, "date": date_text(s.date) })).collect::<Vec<_>>(),
        "waitingOn": holds::waiting(w),
        "recent": recent,
        "goals": goals,
        "promises": promises,
        "closed": closed,
        "plans": plans(w, None),
        "due": due,
        "takeover": w.folk.takeover.as_ref().and_then(|t| t.started).is_some_and(|d| d.days_to(w.today) <= 30),
        "subjects": Subject::ALL.iter().map(|s| json!({ "key": s.key(), "name": upper_first(s.name()) })).collect::<Vec<_>>(),
        "log": w.folk.log.iter().rev().take(14).map(log_entry).collect::<Vec<_>>(),
    })
}

/// Your promises at this job (sanity check J5): every open one, behind or
/// owed first and then by the day each is judged, and the ones closed here,
/// newest first, which the screen folds. A promise made at a job you left
/// closed then (`talks::job_left`).
fn ledger(w: &World) -> (Vec<Value>, Vec<Value>) {
    let here = |p: &folk::talks::Promise| p.team.is_none_or(|t| Team::seat(w) == Some(t));
    let mut open: Vec<(bool, Date, Date, Value)> = Vec::new();
    let mut closed: Vec<(Date, usize, Value)> = Vec::new();
    for (k, p) in w.folk.promises.iter().enumerate().filter(|(_, p)| here(p)) {
        let (row, state) = promise_row(w, k, p);
        match state {
            Some(s) => open.push((!s.slipping(), p.due, p.made, row)),
            None => closed.push((p.due, k, row)),
        }
    }
    open.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(b.2.cmp(&a.2)));
    closed.sort_by_key(|x| std::cmp::Reverse((x.0, x.1)));
    (open.into_iter().map(|x| x.3).collect(), closed.into_iter().map(|x| x.2).collect())
}

/// The plans you told your people here (`folk::plans`), one man's or all,
/// newest first: what he counts on, your words, and where it stands or how
/// it ended. One you told a room is one row for all who count on it, and a
/// recruit's waits until he is on your team. A plan about something nobody
/// can hold you to shows only on his own page, as what you told him.
fn plans(w: &World, him: Option<u32>) -> Vec<Value> {
    use folk::plans::{End, Plan};
    let here = Team::seat(w);
    let shown = |x: &&Plan| {
        Some(x.team) == here
            && him.map_or(x.what.is_some() || x.heard.is_some(), |id| x.to == id)
            && !matches!(x.end, Some((End::Closed, _)))
    };
    let mut rows: Vec<(&Plan, usize)> = Vec::new();
    for x in w.folk.plans.iter().rev().filter(shown) {
        let same =
            |y: &&mut (&Plan, usize)| him.is_none() && x.room && y.0.room && y.0.day == x.day && y.0.words == x.words;
        match rows.iter_mut().find(same) {
            Some(r) => r.1 += 1,
            None => rows.push((x, 1)),
        }
    }
    rows.into_iter()
        .map(|(x, men)| {
            let (key, name) = match (x.end.map(|e| e.0), folk::plans::state(w, x)) {
                (Some(End::Done), _) => ("kept", "Happened"),
                (Some(End::Changed), _) => ("closed", "You changed it"),
                (Some(_), _) => ("broken", "Didn't happen"),
                (None, Some(s)) => (s.key(), s.name()),
                (None, None) if x.heard.is_some() => ("closed", "Once he's here"),
                (None, None) => ("closed", "Told him"),
            };
            let who = match (men, x.coach) {
                (2.., _) => Some(format!("{men} of your men")),
                (_, Some(c)) => Some(folk::coach_link(w, c)),
                _ => folk::person(w, x.to).map(|i| folk::player_link(w, i)),
            };
            json!({
                "who": who,
                "men": men,
                "what": x.what.as_deref().map(folk::plans::about),
                "words": folk::plain(&x.words),
                "made": date_text(x.day),
                "due": x.what.as_deref().map(|p| date_text(p.due)),
                "state": key,
                "stateName": name,
            })
        })
        .collect()
}

/// One promise as your screens show it (sanity check J5): who and what,
/// where it stands and why, the test it is judged by, the Monday read it
/// stands on and the next, the day it is judged, and the plan setting that
/// keeps it. The state for an open one (`promise::standing`).
fn promise_row(
    w: &World,
    k: usize,
    p: &folk::talks::Promise,
) -> (Value, Option<afm_engine::world::folk::promise::State>) {
    use afm_engine::calendar::day_text;
    // A promise on usage: what keeps it, and whether you turned its plan
    // setting off (lane N2).
    let plan = p.terms.usage.map(|u| json!({ "kept_by": folk::usage::kept_by(&u), "off": p.terms.off }));
    // A captaincy: you name him beside the room's vote, unless you let the
    // vote stand.
    let plan = plan.or_else(|| {
        (p.kind == folk::talks::PromiseKind::Captain && p.kept.is_none()).then(|| {
            json!({ "kept_by": "When your room names its captains, you name him one beside the men it votes. Off, you let the vote stand.", "off": p.terms.off })
        })
    });
    // A man of yours in the portal is still yours until he lands: his
    // promise stays open, marked (sanity check J4).
    let portal = p.kept.is_none()
        && matches!(p.to, PromiseTo::Player(id) if folk::person(w, id).is_some_and(|i| {
            w.people[i].cal.portal.is_some() && Team::seat(w).is_some_and(|t| folk::leaving::on_books(w, i, t))
        }));
    let mut v = json!({
        "index": k, "who": p.who, "what": p.words(), "made": date_text(p.made), "due": date_text(p.due),
        "kept": p.kept, "quiet": p.quiet(), "public": p.public, "plan": plan, "portal": portal,
    });
    // A promise in your own words (custom promises PW1): what you said.
    if let Some(sh) = p.shape.as_deref() {
        v["words"] = json!(sh.words);
    }
    // The real reason, while it's open: what your staff found on him since
    // your word, which you can tell him (and his family, when they heard
    // it) before it breaks.
    if p.kept.is_none()
        && let PromiseTo::Player(id) = p.to
        && let Some(i) = folk::person(w, id)
    {
        let found = folk::parts::reasons::found(w, i, p.made, w.today);
        if found.any() {
            let told = p.shape.as_deref().map_or(0, |s| s.told);
            v["reason"] = json!({
                "words": found.words,
                "him": told & folk::parts::TOLD_HIM != 0,
                "family": p.shape.as_deref().map(|s| s.family.then_some(told & folk::parts::TOLD_FAMILY != 0)),
            });
        }
    }
    let state = if p.kept.is_none() {
        let s = folk::promise::standing(w, p);
        v["state"] = json!(s.state.key());
        v["stateName"] = json!(s.state.name());
        v["why"] = json!(s.why);
        v["test"] = json!(s.test);
        v["read"] = json!(s.read.map(day_text));
        v["next"] = json!(s.next.map(day_text));
        Some(s.state)
    } else {
        let (key, name) = match p.kept {
            _ if p.quiet() => ("closed", "Closed"),
            Some(true) => ("kept", "Kept"),
            _ => ("broken", "Broken"),
        };
        v["state"] = json!(key);
        v["stateName"] = json!(name);
        None
    };
    (v, state)
}

fn log_entry(e: &folk::Entry) -> Value {
    json!({ "date": e.date.map(date_text), "topic": e.topic, "source": e.source, "text": e.text, "angle": e.angle, "check": e.check })
}

fn log(w: &World, args: &Value) -> Value {
    let topic = args.get("topic").and_then(Value::as_str).unwrap_or("");
    let rows: Vec<Value> =
        w.folk.log.iter().rev().filter(|e| topic.is_empty() || e.topic == topic).take(300).map(log_entry).collect();
    let mut topics: Vec<&str> = w.folk.log.iter().map(|e| e.topic.as_str()).collect();
    topics.sort_unstable();
    topics.dedup();
    json!({ "rows": rows, "topics": topics })
}

/// The takeover file: the first two weeks' meetings, what each found, the
/// flight risks, the holdovers and the claims to check after spring.
fn takeover(w: &World) -> Value {
    let Some(t) = w.folk.takeover.as_ref() else { return json!({ "none": true }) };
    let meetings: Vec<Value> = t
        .scenes
        .iter()
        .filter_map(|id| w.folk.scenes.iter().find(|s| s.id == *id))
        .map(|s| scene_brief(w, s))
        .collect();
    let risks: Vec<Value> = t
        .risks
        .iter()
        .filter_map(|(id, why)| {
            folk::person(w, *id).map(
                |i| json!({ "link": folk::player_link(w, i), "pos": w.people[i].player.position.name(), "why": why }),
            )
        })
        .collect();
    let claims: Vec<Value> = t
        .claims
        .iter()
        .filter_map(|(by, id, dir)| {
            folk::person(w, *id).map(|i| json!({ "by": by, "link": folk::player_link(w, i), "dir": if *dir > 0 { "oversold" } else { "undersold" } }))
        })
        .collect();
    json!({
        "team": t.team.map(|x| team_json(w, x)),
        "started": t.started.map(date_text),
        "old": t.old_coach.map(|c| folk::coach_link(w, c)),
        "fit": facts::hire_grade(t.fit as f64),
        "meetings": meetings,
        "risks": risks,
        "kept": t.kept.iter().map(|&c| folk::coach_link(w, c)).collect::<Vec<_>>(),
        "letGo": t.let_go.iter().map(|&c| folk::coach_link(w, c)).collect::<Vec<_>>(),
        "claims": claims,
        "checked": t.checked,
        "window": w.folk.window.map(|(_, a, b)| json!({ "open": date_text(a), "close": date_text(b) })),
    })
}

/// A player's people side: his mood and its reasons, his trust in you, his
/// ties, his life and any case, your line to his position coach.
fn player(w: &World, id: u32) -> Reply {
    let i = folk::person(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let you = w.career.as_ref().map(|c| c.coach as u32);
    let mine = Team::seat(w).is_some_and(|t| t.roster(w).contains(&i));
    let reasons: Vec<Value> = talks::reasons(w, id)
        .into_iter()
        .map(|(d, why, by)| json!({ "date": date_text(d), "why": why, "up": by > 0.0 }))
        .collect();
    let ties: Vec<Value> = ties::of(w, id)
        .into_iter()
        .filter_map(|(o, words)| folk::person(w, o).map(|j| json!({ "link": folk::player_link(w, j), "words": words })))
        .collect();
    let line = w.folk.lines.iter().find(|x| x.0 == id).map(|x| x.1.words());
    let out =
        w.folk.out.iter().find(|x| x.0 == id && x.1 >= w.today).map(|x| match folk::arrests::open_ended(w, id, &x.2) {
            // No last day: what ends it, unless the words say so themselves.
            Some(_) if x.2 == folk::arrests::HELD => x.2.clone(),
            Some(until) => format!("{}, {until}", x.2),
            None => format!("{} (through {})", x.2, date_text(x.1)),
        });
    // Your word to him, each with where it stands (sanity check J5).
    let promises: Vec<Value> = w
        .folk
        .promises
        .iter()
        .enumerate()
        .filter(|(_, x)| matches!(x.to, PromiseTo::Player(pid) if pid == id))
        .map(|(k, x)| promise_row(w, k, x).0)
        .collect();
    // Your staff's read of who might leave (sanity check J1): what they think
    // is on his mind never reads his lean itself.
    let seer = Seer::new(w);
    let (_, worry) = talks::concern_seen(w, i, &seer);
    let trust = (Some(p.trust_in) == you).then_some(p.trust);
    // In his ear (screens topic 8): who he listens to, each with how sure
    // your staff is about it.
    let mut ear: Vec<Value> = Vec::new();
    for (o, words) in ties::of(w, id) {
        if let Some(j) = folk::person(w, o) {
            let sure = if words.starts_with("very close") || words == "family" || words.contains("mentor") {
                "Sure"
            } else {
                "Likely"
            };
            ear.push(json!({ "who": folk::player_link(w, j), "what": upper_first(&words), "sure": sure }));
        }
    }
    let parent = talks::parent_word(w, i);
    let style = talks::parent_voice(w, i);
    if p.stage != afm_engine::world::Stage::Pro || p.player.age < 25 {
        ear.push(json!({ "who": upper_first(parent), "what": style.0, "sure": style.1 }));
    }
    if p.pro.as_ref().is_some_and(|c| c.agent.is_some()) {
        ear.push(
            json!({ "who": "His agent", "what": "Talks to him about his next deal more than you do", "sure": "Sure" }),
        );
    }
    // Your staff's read for your own man, the whispers for anyone's.
    if p.stage == afm_engine::world::Stage::College && (p.cal.whispered || seer.thinks_portal(w, i)) {
        ear.push(json!({ "who": "Outside voices", "what": "People around him are telling him to look at the portal", "sure": "Likely" }));
    }
    Ok(json!({
        "id": id,
        "mine": mine,
        "mood": { "value": p.mood, "words": talks::mood_words(p.mood) },
        "reasons": reasons,
        "trust": trust.map(|t| json!({ "value": t, "words": trust_words(t) })),
        "ties": ties,
        "mentor": ties::mentor_of(w, id).and_then(|m| folk::person(w, m)).map(|j| folk::player_link(w, j)),
        "life": folk::life::known_event(w, id),
        "case": w.folk.courts.open_case(id),
        "out": out,
        "line": line,
        "promises": promises,
        "plans": plans(w, Some(id)),
        // Your staff's sense of what's on his mind, only for your own players
        // (what your position coach would tell you).
        // What he holds, and what he has asked for or remembers.
        "stand": if mine { holds::player(w, id) } else { Value::Null },
        "staffSays": if mine { Some(upper_first(&worry)) } else { None },
        "ear": ear,
        // His bonds with his coaches (coach and player bonds): yours with
        // what built it, your staff's in their words; for someone else's
        // player only yours.
        "bonds": folk::bonds::seen(w, i)
            .into_iter()
            .filter(|b| mine || b.name == "You")
            .map(|b| json!({
                "who": if b.name == "You" { "You".to_string() } else { folk::coach_link(w, b.coach) },
                "role": b.role,
                "step": b.step,
                "sign": b.sign,
                "met": b.met,
                "moments": b.moments.iter().take(8).map(|(d, t)| json!({ "date": date_text(*d), "what": t })).collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>(),
        "bondSays": if mine { folk::bonds::staff_words(w, i) } else { None },
        "subjects": talks::subjects_for(w, id).into_iter().map(|(key, name)| json!({ "key": key, "name": name })).collect::<Vec<_>>(),
        "hours": talks::hours_left(w),
    }))
}

/// The room: every player of yours by mood, with what your staff hears.
fn room(w: &World) -> Value {
    let Some(team) = Team::seat(w) else { return json!({ "none": true }) };
    let you = w.career.as_ref().map(|c| c.coach as u32);
    let seer = Seer::new(w);
    let rows: Vec<Value> = team
        .roster(w)
        .into_iter()
        .map(|i| {
            let p = &w.people[i];
            let id = p.player.id;
            let why = talks::reasons(w, id).into_iter().next().map(|x| x.1);
            let friends = ties::friends(w, id).len();
            json!({
                "id": id,
                "link": folk::player_link(w, i),
                "pos": p.player.position.name(),
                // The dated age, as the roster shows it (minor bug 39).
                "age": p.age_on(w.today),
                "mood": p.mood,
                "moodWords": talks::mood_words(p.mood),
                "trust": if Some(p.trust_in) == you { Some(p.trust) } else { None },
                "why": why.unwrap_or_else(|| upper_first(&talks::concern_seen(w, i, &seer).1)),
                "friends": friends,
                "captain": folk::captain::is_captain(w, team, i),
                "council": w.folk.rules.council.contains(&id),
                "line": w.folk.lines.iter().find(|x| x.0 == id).map(|x| x.1.words()),
                "out": folk::rules::sitting(w, id, w.today),
            })
        })
        .collect();
    let mood = talks::team_mood(w, team);
    json!({ "team": team_json(w, team), "mood": { "value": mood, "words": talks::mood_words(mood), "why": folk::season_mood::room_why(w, team) }, "rows": rows, "hours": talks::hours_left(w),
        // The position rooms your job meets.
        "rooms": afm_engine::world::coach::Group::ALL.iter().enumerate().filter(|(_, g)| w.runs_room(**g)).map(|(k, _)| k).collect::<Vec<_>>() })
}

/// How your men are going to class this term, beside their level: what your
/// class rule and your rulings are doing (college and high school).
fn class_line(w: &World, team: Team) -> Option<String> {
    let (own, all) = afm_engine::world::classes::skipped(w, team)?;
    let (level, term) = match team {
        Team::College(c) => (w.programs[c].division.name(), "term"),
        Team::High(h) => (crate::views::state_name(&w.states[w.high_schools[h].state].code), "semester"),
        _ => return None,
    };
    Some(format!(
        "Your men have skipped {:.1}% of their days of class this {term}. Across {level} it's {:.1}%.",
        100.0 * own,
        100.0 * all
    ))
}

/// How your men are showing up to lifts, beside their level: what your rule
/// on lifts and your rulings are doing.
fn lifts_line(w: &World, team: Team) -> Option<String> {
    let (n, own, all) = afm_engine::training::attend::rule::a_man(w, team)?;
    let level = match team {
        Team::College(c) => w.programs[c].division.name(),
        Team::Nfl(_) => "the NFL",
        _ => "high schools",
    };
    let lifts = afm_engine::world::news::count(n, "lift");
    Some(format!(
        "Your men have skipped {lifts} with no excuse in the last four weeks, {own:.2} a man. Across {level} it's {all:.2}."
    ))
}

/// Your rulebook, the council, rituals and the rulings so far.
fn rules(w: &World) -> Value {
    let Some(team) = Team::seat(w) else { return json!({ "none": true }) };
    let level = team.level();
    let book = &w.folk.rules;
    let kinds: Vec<Value> = RuleKind::ALL
        .iter()
        .filter(|k| k.at(level))
        .map(|k| {
            let now = match k {
                RuleKind::Class => class_line(w, team),
                RuleKind::Lifts => lifts_line(w, team),
                _ => None,
            };
            json!({ "key": k.key(), "name": k.name(), "about": k.about(), "strict": book.strict(*k), "now": now })
        })
        .collect();
    let council: Vec<Value> = book
        .council
        .iter()
        .filter_map(|&id| folk::person(w, id).map(|i| json!({ "id": id, "link": folk::player_link(w, i) })))
        .collect();
    // Rulings on team rules and on arrests, in one list.
    let rulings: Vec<Value> = book
        .answers()
        .iter()
        .rev()
        .take(60)
        .map(|r| {
            let (rule, held) = match r.over {
                Broke::Rule { kind, held } => (kind.name().to_string(), held),
                Broke::Arrest { charge, court: false, held, .. } => (upper_first(charge), held),
                Broke::Arrest { charge, .. } => (format!("{}, his court day", upper_first(charge)), 0),
            };
            let mut response = r.words(level);
            if held > 0 {
                let games = afm_engine::world::news::count(held as u32, "game");
                response.push_str(&match r.response {
                    Response::Reinstate => format!(" after {games}"),
                    _ => format!(" ({games} already sat)"),
                });
            }
            json!({
                "date": date_text(r.date),
                "who": folk::person(w, r.id).map_or_else(|| "A former player".to_string(), |i| folk::player_link(w, i)),
                "rule": rule,
                "response": response,
                // The ruling that took his captaincy, while he hasn't it back.
                "captaincy_back": (r.captain > 0
                    && folk::captain::taken::find(w, r.id).is_some_and(|t| t.on == r.date)
                    && folk::captain::taken::can_give(w, r.id).is_ok())
                .then_some(r.id),
                "star": r.star,
            })
        })
        .collect();
    // The rulings still to make: a rule broken, an arrest, a court day.
    let mut open: Vec<&Scene> = w.folk.scenes.iter().filter(|s| !s.done && folk::rules::unruled(w, s)).collect();
    open.sort_by_key(|s| (s.date, s.id));
    let waiting: Vec<Value> = open.iter().map(|s| scene_brief(w, s)).collect();
    let out: Vec<Value> = w
        .folk
        .out
        .iter()
        .filter(|x| x.1 >= w.today)
        .filter_map(|x| {
            // Your men only: a league's sit goes with a man who left
            // (sanity check J4); one in the portal is still yours, marked.
            folk::person(w, x.0).filter(|&i| folk::leaving::on_books(w, i, team)).map(|i| {
                let until = folk::arrests::open_ended(w, x.0, &x.2);
                // A man held for your ruling: the meeting to rule in.
                let scene = w.folk.scenes.iter().find(|s| s.a == x.0 as u64 && folk::arrests::is_held(w, s));
                json!({
                    "id": x.0,
                    "link": folk::player_link(w, i),
                    // No last day while he is out until someone decides.
                    "through": until.is_none().then(|| date_text(x.1)),
                    "why": x.2,
                    "until": until.filter(|_| x.2 != folk::arrests::HELD),
                    "back": folk::arrests::can_return(w, x.0).is_ok(),
                    "scene": scene.map(|s| s.id),
                    "portal": w.people[i].cal.portal.is_some(),
                })
            })
        })
        .collect();
    // The grades rule (talk direction TD13): who academic support flagged
    // and who sits, each with how his classes stand.
    let grade_row = |id: u32, since: Option<afm_engine::calendar::Date>| {
        folk::person(w, id).map(|i| {
            let p = &w.people[i];
            let held = since.is_some();
            let how = folk::grades_rule::standing(w, p, held).map(|(g, failing)| {
                let mut s = if p.stage == afm_engine::world::Stage::College {
                    format!("a {g:.2} term so far")
                } else {
                    format!("a {g:.2} grading period so far")
                };
                if failing > 0 {
                    s.push_str(&format!(", failing {failing} class{}", if failing == 1 { "" } else { "es" }));
                }
                s
            });
            json!({ "id": id, "link": folk::player_link(w, i), "how": how, "since": since.map(date_text) })
        })
    };
    let grades = json!({
        "you": book.grades_you,
        "setting": folk::grades_rule::setting(w),
        "flagged": book.flagged.iter().filter_map(|&id| grade_row(id, None)).collect::<Vec<_>>(),
        "held": book.held.iter().filter_map(|&(id, d)| grade_row(id, Some(d))).collect::<Vec<_>>(),
        "inTerm": folk::grades_rule::school_on(w, team, w.today).is_some(),
    });
    json!({
        "level": level_key(level),
        // An assistant's team plays by its head coach's rules.
        "run": Team::run(w).is_some(),
        "headCoach": folk::head_coach(w),
        "kinds": kinds,
        "grades": grades,
        "load": book.load(),
        "rituals": book.rituals,
        "ritualsOn": level != Level::HighSchool,
        "council": council,
        "rulings": rulings,
        "waiting": waiting,
        "out": out,
        "trouble": folk::rules::trouble_factor(w),
    })
}

fn rules_set(w: &mut World, args: &Value) -> Reply {
    Team::to_run(w, "The team's rules")?;
    if let Some(r) = args.get("rituals").and_then(Value::as_u64) {
        w.folk.rules.rituals = r.min(2) as u8;
    }
    if let Some(k) = args.get("key").and_then(Value::as_str) {
        let kind = RuleKind::from_key(k).ok_or("No such rule.")?;
        let strict = args.get("strict").and_then(Value::as_u64).unwrap_or(0).min(3) as u8;
        if kind == RuleKind::Grades {
            // Its own settings (TD13): off, practice, practice and games.
            let you = w.folk.rules.grades_you;
            folk::grades_rule::set(w, strict.min(2), you);
            folk::grades_rule::check(w, w.today, false);
        } else {
            w.folk.rules.set_rule(kind, strict);
        }
    }
    if let Some(you) = args.get("gradesYou").and_then(Value::as_bool) {
        let games = folk::grades_rule::setting(w);
        folk::grades_rule::set(w, games, you);
    }
    if let Some(id) = args.get("pull").and_then(Value::as_u64) {
        let sit = args.get("sit").and_then(Value::as_bool).unwrap_or(true);
        folk::grades_rule::decide(w, id as u32, sit)?;
    }
    Ok(rules(w))
}

/// Your boss: who, his trust, the goals by season, what you've asked for.
fn boss_page(w: &World) -> Value {
    let Some(team) = Team::seat(w) else { return json!({ "none": true }) };
    let level = team.level();
    // An assistant answers to his head coach: no goals of the boss's, no
    // asks, and his way up is a word with him.
    let over = boss::over_you(w, team);
    let Some(b) = over.cast else {
        return json!({
            "team": team_json(w, team),
            "run": false,
            "boss": {
                "coach": over.coach,
                "link": over.link,
                "name": over.name,
                "title": over.title,
                "age": over.coach.map(|c| w.coaches[c].age_on(w.today)),
                "since": over.since,
                "she": over.she,
                "trust": { "value": over.trust, "words": over.words },
            },
            "controls": w.your_controls(),
            "deal": crate::lane_frontoffice::your_deal::door_json(w),
        });
    };
    let t = over.trust;
    let mut seasons: Vec<i32> = w.folk.goals.iter().map(|g| g.season).collect();
    seasons.sort_unstable();
    seasons.dedup();
    let goals: Vec<Value> = seasons
        .iter()
        .rev()
        .map(|&s| {
            json!({
                "season": s,
                "rows": w.folk.goals.iter().filter(|g| g.season == s).map(|g| json!({
                    "words": upper_first(&g.kind.words(level)),
                    "met": g.met,
                    "stretch": g.tier > 0,
                    "tier": bar_goals::tier_words(g.tier),
                    "now": if g.met.is_none() { Some(boss::goal_met(w, team, g.kind, s)) } else { None },
                    "deal": g.deal,
                    "dealWords": boss::deal_words(w, g, level),
                })).collect::<Vec<_>>(),
                "dropped": boss::dropped_goals(w, s).map(|k| upper_first(&k.words(level))).collect::<Vec<_>>(),
            })
        })
        .collect();
    let asks: Vec<Value> = w
        .folk
        .asks
        .iter()
        .rev()
        .map(|a| json!({ "date": date_text(a.date), "what": upper_first(a.kind.words()), "granted": a.granted, "words": a.words }))
        .collect();
    let meetings: Vec<Value> = w
        .folk
        .scenes
        .iter()
        .filter(|s| matches!(s.kind, Kind::BossMeeting | Kind::BossFirst))
        .rev()
        .take(10)
        .map(|s| scene_brief(w, s))
        .collect();
    let others: Vec<Value> = folk::takeover::roles_around(team)
        .into_iter()
        .filter(|r| {
            matches!(
                r,
                cast::Role::President
                    | cast::Role::Superintendent
                    | cast::Role::OwnerKin
                    | cast::Role::TeamPresident
                    | cast::Role::Gm
                    | cast::Role::Principal
                    | cast::Role::AthleticDirector
                    | cast::Role::SchoolAd
                    | cast::Role::Owner
            )
        })
        .filter(|&r| r != cast::boss_role(team) && cast::has(w, team, r))
        .map(|r| {
            let c = cast::get(w, CastRef::new(team, r, 0));
            json!({ "link": c.link(), "title": c.title, "trust": w.folk.mine.trust_of(c.key()).map(|t| boss::trust_short(t, w.folk.mine.fell(c.key()))) })
        })
        .collect();
    let can = !w.folk.scenes.iter().any(|s| s.kind == Kind::BossMeeting && s.c == 3 && s.date.days_to(w.today) < 30);
    json!({
        "team": team_json(w, team),
        "run": true,
        "boss": cast_json(w, &b),
        "trust": t,
        "trustWords": boss::trust_words(t, boss::fell(w, team), b.she),
        "expectation": w.folk.mine.expectation,
        "goals": goals,
        "asks": asks,
        "meetings": meetings,
        "others": others,
        "canRequest": can,
        "stand": holds::you(w),
        "deal": crate::lane_frontoffice::your_deal::door_json(w),
    })
}

fn cast_json(w: &World, c: &cast::Cast) -> Value {
    let years = (w.year - c.since).max(0);
    let mut v = json!({
        "tok": c.r.token(),
        "link": c.link(),
        "name": c.name,
        "title": c.title,
        "age": c.age,
        "since": c.since,
        "years": years,
        "she": c.she,
        "reputation": c.reputation(),
        "trust": w.folk.mine.trust_of(c.key()).map(|t| json!({ "value": t, "words": trust_words(t) })),
        "team": team_json(w, c.r.team),
    });
    if let Some(b) = &c.booster {
        v["booster"] = json!({
            // Stored as written for a man; shown in the booster's own words.
            "business": afm_engine::world::pronoun::Pro::of_she(c.she).say(&b.business),
            "gift": b.gift,
            "yearly": if b.yearly > 0.0 { Some(money(b.yearly)) } else { None },
            "wants": b.wants.iter().map(|x| upper_first(x.words())).collect::<Vec<_>>(),
            "closeTo": b.close_to,
            "big": b.big,
            "loyalOld": b.loyal_old > 0.5,
        });
    }
    if let Some(r) = &c.reporter {
        v["reporter"] = json!({
            "outlet": r.outlet,
            "beat": r.beat,
            "lean": match r.lean { x if x > 0.35 => "Friendly to the program", x if x < -0.35 => "A critic", _ => "Down the middle" },
            "accuracy": match r.accuracy { x if x > 0.8 => "His reports hold up", x if x > 0.6 => "Usually right", _ => "Hit and miss" },
            "sources": r.sources,
            "leaks": r.leaks,
            "national": r.national,
        });
    }
    v
}

/// A person around a team, by link token.
fn cast_page(w: &World, tok: &str) -> Reply {
    let c = cast::from_token(w, tok).ok_or("No such person.")?;
    let mut v = cast_json(w, &c);
    let scenes: Vec<Value> = w
        .folk
        .scenes
        .iter()
        .rev()
        .filter(|s| s.who.iter().any(|x| matches!(x, Who::Cast(t) if t == tok)))
        .take(12)
        .map(|s| scene_brief(w, s))
        .collect();
    v["scenes"] = json!(scenes);
    let name = c.name.clone();
    v["log"] = json!(
        w.folk
            .log
            .iter()
            .rev()
            .filter(|e| e.source.contains(&name) || e.text.contains(&name))
            .take(20)
            .map(log_entry)
            .collect::<Vec<_>>()
    );
    Ok(v)
}

/// Your staff: each assistant's deal, what he's like to work with, the
/// openings and the support staff.
fn staff(w: &World) -> Value {
    let Some(team) = Team::seat(w) else { return json!({ "none": true }) };
    let rows: Vec<Value> = facts::assistants(w, team)
        .into_iter()
        .map(|(c, r)| {
            let co = &w.coaches[c];
            let deal = deals::of(w, c);
            json!({
                "coach": c,
                "link": folk::coach_link(w, c),
                "role": upper_first(r.name()),
                "roleKey": role_key(r),
                "age": co.age_on(w.today),
                "since": co.job.map(|j| j.first_season()),
                "salary": deal.map(|d| money(d.salary)),
                "through": deal.map(|d| d.through),
                "buyout": deal.map(|d| format!("{:.0}%", d.buyout_share * 100.0)),
                "owed": deal.map(|_| money(staffing::owed(w, c))),
                "exit": deal.map(|_| money(deals::exit_owed(w, c, r))),
                "cameUp": co.came_up.name(),
                "trust": w.folk.mine.trust_of(folk::coach_key(c)).map(trust_words),
                "leave": folk::life::on_leave(w, c),
                "family": folk::life::family_words(w, c),
                "planned": planned::of(w, planned::Who::Coach(c)).map(|p| crate::lane_planned::row(w, p)),
                "climber": co.personality.ambition >= 14.0,
            })
        })
        .collect();
    let openings: Vec<Value> = staffing::openings(w)
        .into_iter()
        .map(|r| json!({ "key": role_key(r), "name": upper_first(r.name()) }))
        .collect();
    // Your graduate assistants, analysts and quality-control coaches (C36).
    let mine = staffing::my_juniors(w);
    let junior_rows: Vec<Value> = mine
        .iter()
        .filter_map(|&c| {
            let co = &w.coaches[c];
            let j = co.junior_now()?;
            Some(json!({
                "coach": c,
                "link": folk::coach_link(w, c),
                "post": upper_first(j.post.name()),
                "postKey": juniors::post_key(j.post),
                "room": upper_first(j.group.name()),
                "age": co.age_on(w.today),
                "since": j.since,
                // A graduate assistant's two years (C36).
                "ends": (j.post == afm_engine::world::coach::Post::GradAssistant).then_some(j.since + 1),
                "salary": staffing::junior_salary(w, c).map(money),
                "planned": planned::of(w, planned::Who::Coach(c)).map(|p| crate::lane_planned::row(w, p)),
                "trust": w.folk.mine.trust_of(folk::coach_key(c)).map(trust_words),
                "potential": afm_engine::world::folk::coach_look::potential_in(
                    w,
                    &afm_engine::world::folk::coach_look::Ctx::new(w),
                    c
                )
                .0,
            }))
        })
        .collect();
    let junior_posts: Vec<Value> = juniors::posts(w)
        .into_iter()
        .map(|(p, n, open)| json!({ "key": juniors::post_key(p), "name": upper_first(p.name()), "posts": n, "open": open }))
        .collect();
    let support: Vec<Value> = staffing::drawn_staff(w, team)
        .into_iter()
        .filter(|d| d.coach.is_none_or(|c| !mine.contains(&c)))
        .map(|d| {
            json!({
                "name": d.name,
                "link": d.coach.map(|c| folk::coach_link(w, c)),
                "title": d.title,
                "age": d.age,
                "since": d.since,
                "subject": d.subject,
                "pay": money(d.pay),
            })
        })
        .collect();
    let owed = deals::owed_to_staff(w, team.employer());
    json!({
        "team": team_json(w, team),
        "level": level_key(team.level()),
        // Jobs and pay on the staff are the head coach's to give.
        "run": Team::run(w).is_some(),
        "headCoach": folk::head_coach(w),
        "controls": w.your_controls(),
        "rows": rows,
        "openings": openings,
        "juniors": junior_rows,
        "juniorPosts": junior_posts,
        "support": support,
        "hs": hs_rows(w),
        "stipends": afm_engine::world::hs_assistants::your_school(w).map(|h| json!({
            "paid": afm_engine::world::hs_assistants::stipends(w, h),
            "used": w.career.as_ref().map_or(0, |k| k.hs_staff.len()),
        })),
        "owed": if owed > 0.0 { Some(money(owed)) } else { None },
        "pool": w.folk.staff.pool_bonus,
        "hours": talks::hours_left(w),
    })
}

/// Your read of a high school coach's teaching on the 1 to 20 scale: two
/// points either side for a man who works for you, four for one you've
/// only met, its middle off his true number by a keyed draw (proposed,
/// not confirmed).
fn hs_read(w: &World, teaching: f64, wide: f64, key: u64) -> [u8; 2] {
    // A keyed draw about 0 (four mixed uniforms, about a normal's spread).
    let mut x = w.options.seed as u64 ^ 0x004A_5EAD ^ key;
    let mut sum = 0.0;
    for _ in 0..4 {
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        sum += ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64;
    }
    let off = (sum - 2.0) * 1.7 * wide / 2.0;
    let mid = teaching + off;
    let lo = (mid - wide).round().clamp(1.0, 20.0) as u8;
    let hi = (mid + wide).round().clamp(1.0, 20.0) as u8;
    [lo, hi.max(lo)]
}

/// Your high school staff on the Staff screen: every man by his slot, his
/// job, what he teaches, his stipend and your read of him.
fn hs_rows(w: &World) -> Vec<Value> {
    let Some(k) = w.career.as_ref() else { return Vec::new() };
    k.hs_staff
        .iter()
        .map(|a| {
            let job = match a.coordinator {
                Some(true) => "Offensive coordinator".to_string(),
                Some(false) => "Defensive coordinator".to_string(),
                None => upper_first(Group::ALL[a.group as usize % Group::ALL.len()].coach_title()),
            };
            json!({
                "slot": a.slot,
                "name": a.name,
                "link": a.coach.map(|c| folk::coach_link(w, c)),
                "job": job,
                "coordinator": a.coordinator.is_some(),
                "age": a.age_on(w.today),
                "since": a.since,
                "subject": a.subject,
                "stipend": money(a.stipend as f64),
                "read": hs_read(w, a.teaching, 2.0, a.key()),
            })
        })
        .collect()
}

/// Who could take a job on your high school staff, and the school's
/// teaching openings this year.
fn hs_applicants(w: &World, r: Role) -> Value {
    use afm_engine::world::hs_assistants::{self as hsa, Who};
    let Some(h) = hsa::your_school(w) else { return json!({ "none": true }) };
    let rows: Vec<Value> = hsa::applicants(w, r)
        .into_iter()
        .map(|a| {
            let (who, link) = match a.who {
                Who::Own(s) => (format!("own:{s}"), None),
                Who::Coach(c) => (format!("coach:{c}"), Some(folk::coach_link(w, c))),
                Who::Drawn(k) => (format!("drawn:{k}"), None),
            };
            let wide = if matches!(a.who, Who::Own(_)) { 2.0 } else { 4.0 };
            json!({
                "who": who,
                "name": a.name,
                "link": link,
                "age": a.age,
                "now": a.now,
                "subject": a.subject,
                "read": hs_read(w, a.teaching, wide, a.name.len() as u64 ^ (a.age as u64) << 8 ^ (w.year as u64) << 16),
                "blocked": a.blocked,
                "stipend": money(a.stipend as f64),
            })
        })
        .collect();
    json!({
        "role": role_key(r),
        "roleName": upper_first(r.name()),
        "open": hsa::openings(w, h).contains(&r),
        "subjects": hsa::subject_openings(w, h),
        "rows": rows,
    })
}

/// "own:3", "coach:12" or "drawn:1".
pub(crate) fn hs_who(s: &str) -> Result<afm_engine::world::hs_assistants::Who, String> {
    use afm_engine::world::hs_assistants::Who;
    let (k, n) = s.split_once(':').ok_or("Bad who.")?;
    let n: u64 = n.parse().map_err(|_| "Bad who.".to_string())?;
    Ok(match k {
        "own" => Who::Own(n as u32),
        "coach" => Who::Coach(n as usize),
        "drawn" => Who::Drawn(n as u32),
        _ => return Err("Bad who.".into()),
    })
}

/// Letting him go on a day of its own (summer start, lane SS4).
fn plan_move(w: &World, c: usize) -> Value {
    let (t, rule) = crate::lane_planned::line(w, planned::Who::Coach(c));
    json!({ "k": "plan_release", "t": t, "coach": c, "why": rule.err() })
}

/// Why no staff could hire coach `c` today, if none could.
fn no_hire(w: &World, c: usize) -> Option<String> {
    use afm_engine::world::staff::teachers;
    let co = w.coaches.get(c)?;
    if co.retired {
        if let Some(now) = teachers::now(co) {
            return Some(format!("He is done coaching. {now}."));
        }
        return Some("He has retired from coaching.".into());
    }
    if co.age > 70 {
        return Some("He's past 70 and isn't looking for a new job.".into());
    }
    if teachers::teaching(w, c) {
        return Some("He gave up coaching to teach and isn't ready to come back.".into());
    }
    let y = co.show_cause.filter(|&y| y >= w.year)?;
    Some(format!("He has a show-cause penalty through {y}."))
}

/// The moves that fit a coach for your seat (minor bug 62): a raise or
/// letting him go for one of your assistants; an interview or the job for
/// a coach outside your staff at one of your openings (the offer is
/// lane 18's dialog). A move he has that can't be made now stays with its
/// `why`, as a player's does (`lane_core::moves`).
pub(crate) fn coach_moves(w: &World, c: usize) -> Vec<Value> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    if w.career.as_ref().is_some_and(|x| x.coach == c) {
        return Vec::new();
    }
    // An assistant hires, pays and lets go of nobody: his word is with his
    // head coach.
    if Team::run(w).is_none() {
        return if w.your_boss() == Some(c) {
            vec![json!({ "k": "boss_meeting", "t": "Ask him for a word" })]
        } else {
            Vec::new()
        };
    }
    if let Some((_, r)) = facts::assistants(w, team).into_iter().find(|x| x.0 == c) {
        let mut out = vec![json!({ "k": "fire", "t": "Let him go", "coach": c })];
        // A high school's pay is the district's: there is no raise to give.
        if !matches!(team, Team::High(_)) {
            out.insert(0, json!({ "k": "raise", "t": "Give him a raise", "coach": c, "role": role_key(r) }));
        }
        out.push(plan_move(w, c));
        return out;
    }
    if w.coaches.get(c).is_none() {
        return Vec::new();
    }
    // At a high school the school's own rules: a college show-cause doesn't
    // reach it.
    let barred = match team {
        Team::High(h) => afm_engine::world::hs_assistants::barred(w, h, c),
        _ => no_hire(w, c),
    };
    let mut out = Vec::new();
    // Your graduate assistant, analyst or quality-control coach (C36): his
    // raise, letting him go, and any full-time opening as his promotion.
    if staffing::my_junior(w, c) {
        out.push(json!({ "k": "raise", "t": "Give him a raise", "coach": c, "junior": true }));
        out.push(json!({ "k": "fire", "t": "Let him go", "coach": c, "junior": true }));
        out.push(plan_move(w, c));
    } else if barred.is_none() {
        // An open junior post he could take.
        for (p, _, open) in juniors::posts(w) {
            if open > 0 && juniors::fits(w, c, p) {
                out.push(json!({
                    "k": "junior_hire",
                    "t": format!("Hire him as your {}", p.name()),
                    "coach": c,
                    "post": juniors::post_key(p),
                }));
            }
        }
    }
    // The jobs you hire for: with none open, or a man nobody could hire,
    // the two moves stay with the reason.
    if !matches!(team, Team::College(_) | Team::Nfl(_) | Team::High(_)) {
        return out;
    }
    let open = staffing::openings(w);
    let why = barred.or_else(|| open.is_empty().then(|| "You have no coaching job open on your staff.".to_string()));
    if let Some(why) = why {
        out.push(json!({ "k": "interview", "t": "Interview him for a job", "coach": c, "why": why }));
        out.push(json!({ "k": "hire", "t": "Offer him a job", "coach": c, "why": why }));
        return out;
    }
    for r in open {
        let role = upper_first(r.name());
        out.push(
            json!({ "k": "interview", "t": format!("Interview him for {role}"), "coach": c, "role": role_key(r) }),
        );
        out.push(json!({ "k": "hire", "t": format!("Offer him {role}"), "coach": c, "role": role_key(r) }));
    }
    out
}

/// Your coaching network: every contact with how you know him, how warm,
/// the favours between you, and what people have said about you.
fn contacts(w: &World) -> Value {
    let today = w.today;
    let mut list: Vec<&network::Contact> = w.folk.network.contacts.iter().collect();
    list.sort_by(|a, b| b.warmth.same_cmp(&a.warmth));
    // Coaches and, from lane 5 (C13, C15, C19), former players in their
    // lives after football, agents and athletic directors.
    let rows: Vec<Value> = list
        .iter()
        .filter_map(|c| {
            let (link, now, coach) = match (c.coach_id(), c.other) {
                (Some(k), _) if k < w.coaches.len() => {
                    let now = facts::team_of_coach(w, k).map_or_else(
                        || afm_engine::world::staff::roads::words(w, k).unwrap_or_else(|| "Out of work".to_string()),
                        |t| format!("{}, {}", upper_first(&facts::coach_role(w, k)), t.link(w)),
                    );
                    (folk::coach_link(w, k), now, Some(k))
                }
                (_, Some(network::Other::Former(id))) => {
                    let f = w.formers.get(id)?;
                    (f.name.clone(), f.now(w), None)
                }
                (_, Some(network::Other::Agent(a))) => {
                    let g = w.market.agents.get(a)?;
                    (g.name.clone(), format!("Agent, {}", g.agency), None)
                }
                (_, Some(network::Other::Ad(p, since))) => {
                    let ad = w.programs.get(p)?.ad.as_ref().filter(|a| a.since == since)?;
                    (ad.name.clone(), format!("Athletic director, {}", Team::College(p).link(w)), None)
                }
                _ => return None,
            };
            let record = (c.record.0 > 0).then(|| {
                format!("{} of {} {} held up", c.record.1, c.record.0, afm_engine::world::folk::noun(c.record.0, "tip"))
            });
            Some(json!({
                "coach": coach,
                "link": link,
                "now": now,
                "how": c.how,
                "warmth": c.warmth,
                "warmthWords": warmth_words(c.warmth),
                "last": c.last.map(date_text),
                "recent": c.recent.iter().filter(|d| d.days_to(today) < 30).count(),
                "balance": c.balance,
                "record": record,
                "sent": c.sent,
            }))
        })
        .collect();
    let ledger: Vec<Value> = w
        .folk
        .network
        .ledger
        .iter()
        .rev()
        .take(30)
        .filter(|f| f.coach < w.coaches.len())
        .map(|f| json!({ "date": date_text(f.date), "who": folk::coach_link(w, f.coach), "words": f.words, "asked": f.asked }))
        .collect();
    let interest: Vec<Value> = w
        .folk
        .network
        .interest
        .iter()
        .rev()
        .take(12)
        .map(|(y, t, words)| json!({ "year": y, "team": t.link(w), "words": words }))
        .collect();
    json!({
        "rows": rows,
        "tips": crate::lane_coaching::tips(w),
        "ledger": ledger,
        "interest": interest,
        "run": Team::run(w).is_some(),
        "clinics": w.folk.network.clinics,
        "allstar": w.folk.network.allstar.iter().rev().map(|(y, g)| json!({ "year": y, "game": g })).collect::<Vec<_>>(),
        "hours": talks::hours_left(w),
    })
}

/// League discipline (P2): the season's fines, ejections and suspensions,
/// and the year's counts.
fn league(w: &World) -> Value {
    let book = &w.folk.discipline;
    let recent: Vec<Value> = book
        .recent
        .iter()
        .rev()
        .take(200)
        .map(|f| {
            json!({
                "date": date_text(f.date),
                "who": folk::person(w, f.id).map_or_else(|| "A former player".to_string(), |i| folk::player_link(w, i)),
                "level": level_key(f.level),
                "what": f.what,
                "amount": if f.amount > 0 { Some(afm_engine::numbers::money_full(f.amount as f64, 0)) } else { None },
                "games": f.games,
                "appealed": f.appealed,
                "reduced": f.reduced,
            })
        })
        .collect();
    let years: Vec<Value> = book
        .years
        .iter()
        .rev()
        .map(|y| json!({ "year": y.0, "nflFines": y.1, "nflSuspensions": y.2, "targeting": y.3, "hsEjections": y.4 }))
        .collect();
    let cases: Vec<Value> = w
        .folk
        .courts
        .open
        .iter()
        .chain(w.folk.courts.closed.iter().rev())
        .take(80)
        .map(|c| {
            json!({
                "who": folk::person(w, c.id).map_or_else(|| "A former player".to_string(), |i| folk::player_link(w, i)),
                "what": c.what,
                "opened": date_text(c.opened),
                "step": c.step.words(),
                "outcome": c.outcome,
            })
        })
        .collect();
    json!({ "recent": recent, "years": years, "cases": cases })
}
