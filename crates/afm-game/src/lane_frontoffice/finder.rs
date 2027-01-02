//! The trade finder's commands (TF1-TF19): the shop around one of your
//! players, its offers and talks, the closing, moving a bad contract and
//! draft night. The clubs' top prices stay in the engine: the screens get
//! the offers, your staff's ranges and your own chart's points.

use afm_engine::calendar::{Date, day_text, zone};
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::front_office::{self as fo, deals, finder};
use afm_engine::world::pro::{self, bargain, handshake, money};
use afm_engine::world::scouting::live;
use serde_json::{Value, json};

use super::nfl::{pick_json, prow};
use crate::views::{self, TeamRef};
use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let r = match cmd {
        "tf_view" => game.world.as_ref().map(|w| view(w, args)),
        "tf_start" => game.world.as_mut().map(|w| {
            let clubs: Vec<usize> = args
                .get("clubs")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|x| x.as_u64().map(|v| v as usize)).collect())
                .unwrap_or_default();
            finder::start(
                w,
                id(args)?,
                flag(args, "open"),
                ask(args),
                clubs,
                num(args, "paydown"),
                flag(args, "agent"),
            )?;
            view(w, args)
        }),
        "tf_counter" => game.world.as_mut().map(|w| {
            let text = finder::counter(w, club(args)?, wanted(args).as_ref())?;
            with_text(w, args, text)
        }),
        "tf_rival" => game.world.as_mut().map(|w| {
            let rival = args.get("rival").and_then(Value::as_u64).ok_or("Missing rival.")? as usize;
            let text = finder::rival(w, club(args)?, rival, flag(args, "bluff"))?;
            with_text(w, args, text)
        }),
        "tf_accept" => game.world.as_mut().map(|w| {
            finder::accept(w, club(args)?)?;
            view(w, args)
        }),
        "tf_lapse" => game.world.as_mut().map(|w| {
            finder::lapse(w, club(args)?, flag(args, "walk"))?;
            view(w, args)
        }),
        "tf_close" => game.world.as_mut().map(|w| {
            finder::close(w)?;
            view(w, args)
        }),
        "tf_revised" => game.world.as_mut().map(|w| {
            finder::revised(w, flag(args, "yes"))?;
            view(w, args)
        }),
        "tf_dump" => game.world.as_mut().map(|w| {
            let text = finder::dump(w, id(args)?, club(args)?)?;
            Ok(json!({ "text": text }))
        }),
        "tf_night" => game.world.as_mut().map(|w| {
            let text = finder::night_accept(w, id(args)?, club(args)?)?;
            Ok(json!({ "text": text }))
        }),
        _ => return None,
    };
    Some(r.unwrap_or_else(|| Err("No world is loaded.".into())))
}

fn id(args: &Value) -> Result<u32, String> {
    args.get("id").and_then(Value::as_u64).map(|v| v as u32).ok_or_else(|| "Missing id.".into())
}

fn club(args: &Value) -> Result<usize, String> {
    args.get("club").and_then(Value::as_u64).map(|v| v as usize).ok_or_else(|| "Missing club.".into())
}

fn flag(args: &Value, k: &str) -> bool {
    args.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn num(args: &Value, k: &str) -> f64 {
    args.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

fn ask(args: &Value) -> finder::Ask {
    match args.get("ask").and_then(Value::as_str) {
        Some("first") => finder::Ask::Round(1),
        Some("second") => finder::Ask::Round(2),
        Some("starter") => finder::Ask::StarterAndPick,
        _ => finder::Ask::Best,
    }
}

fn ask_key(a: finder::Ask) -> &'static str {
    match a {
        finder::Ask::Round(1) => "first",
        finder::Ask::Round(_) => "second",
        finder::Ask::StarterAndPick => "starter",
        finder::Ask::Best => "best",
    }
}

fn pick_of(v: &Value) -> Option<deals::Pick> {
    Some(deals::Pick {
        year: v.get("year")?.as_i64()? as i32,
        round: v.get("round")?.as_u64()? as u32,
        orig: v.get("orig")?.as_u64()? as usize,
        comp: v.get("comp").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// The ticks of a counter (`want`); none asks for more.
pub(crate) fn wanted(args: &Value) -> Option<finder::Wanted> {
    let x = args.get("want").filter(|x| x.is_object())?;
    let list = |k: &str| x.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    Some(finder::Wanted {
        picks: list("picks").iter().filter_map(pick_of).collect(),
        back: list("back").iter().filter_map(Value::as_u64).map(|id| id as u32).collect(),
        change: flag(x, "change"),
    })
}

/// The counter the talks are building with one club: what is ticked (their
/// offer until you touch it), and what that comes to beside their offer.
/// Ticks made against an offer that has changed since (`sig`) are dropped.
fn counter_json(w: &World, args: &Value, club: usize, b: &finder::Bid) -> Value {
    let (Some(now), finder::State::Offer) = (&b.package, &b.state) else { return Value::Null };
    let sig = format!("{}|{}", finder::package_words(w, now, club), now.worth.round());
    let asked = args.get("want").filter(|x| x["sig"] == sig.as_str() && x["club"] == club);
    let want = asked.and_then(|_| wanted(args)).unwrap_or_else(|| finder::Wanted::of(now));
    let mut men = now.back.clone();
    men.extend(b.earlier.iter().flat_map(|e| e.back.iter().filter(|id| !now.back.contains(id))));
    let back: Vec<Value> = men
        .iter()
        .filter_map(|&id| fo::index_of(w, id))
        .map(|j| {
            let mut v = prow(w, j);
            v["points"] = json!(views::mine(w).map_or(0.0, |t| match t {
                TeamRef::Nfl(me) => deals::player_points(w, me, j).max(0.0).round(),
                _ => 0.0,
            }));
            v["offered"] = json!(now.back.contains(&w.people[j].player.id));
            v
        })
        .collect();
    let change = now.change.or(b.earlier.as_ref().and_then(|e| e.change));
    let mut out = json!({
        "sig": sig, "club": club, "picks": want.picks.iter().map(|p| pick_json(w, p)).collect::<Vec<_>>(),
        "offer": now.picks.iter().map(|p| pick_json(w, p)).collect::<Vec<_>>(),
        "back": want.back, "men": back, "keeps_change": want.change,
        "change": change.map(|p| pick_json(w, &p)),
        "same": want.is(now), "before": now.worth.round(),
    });
    match finder::draft(w, club, &want) {
        Ok(c) => {
            let pick_words = |p: &deals::Pick| deals::pick_words(w, p);
            let name = |id: &u32| fo::index_of(w, *id).map(|j| w.people[j].name.clone()).unwrap_or_default();
            let pk = &c.package;
            let mut added: Vec<String> = pk.picks.iter().filter(|p| !now.picks.contains(p)).map(pick_words).collect();
            added.extend(pk.back.iter().filter(|id| !now.back.contains(id)).map(name));
            let mut dropped: Vec<String> = now.picks.iter().filter(|p| !pk.picks.contains(p)).map(pick_words).collect();
            dropped.extend(now.back.iter().filter(|id| !pk.back.contains(id)).map(name));
            // Your own pick going with him is something you give.
            match (now.change, pk.change) {
                (Some(p), None) => added.push(format!("you keep your {} round {} pick", p.year, p.round)),
                (None, Some(p)) => dropped.push(format!("you add your {} round {} pick", p.year, p.round)),
                _ => {}
            }
            out["text"] = json!(finder::package_words(w, pk, club));
            out["after"] = json!(pk.worth.round());
            out["less"] = json!(c.less);
            out["added"] = json!(added);
            out["dropped"] = json!(dropped);
        }
        Err(why) => out["stop"] = json!(why),
    }
    out
}

fn with_text(w: &World, args: &Value, text: String) -> Reply {
    let mut v = view(w, args)?;
    v["text"] = json!(text);
    Ok(v)
}

fn package_json(w: &World, pk: &bargain::Package, from: usize) -> Value {
    json!({
        "picks": pk.picks.iter().map(|p| {
            let mut v = pick_json(w, p);
            if let Some((_, c)) = pk.cond.filter(|c| c.0 == *p) {
                v["cond"] = json!(c.words());
            }
            v
        }).collect::<Vec<_>>(),
        "back": pk.back.iter().filter_map(|&id| fo::index_of(w, id)).map(|j| prow(w, j)).collect::<Vec<_>>(),
        "change": pk.change.map(|p| pick_json(w, &p)),
        "worth": pk.worth.round(),
        "text": finder::package_words(w, pk, from),
    })
}

fn state_words(s: &finder::State) -> (&'static str, String) {
    use finder::State::*;
    match s {
        Waiting => ("waiting", "Still thinking".into()),
        Offer => ("offer", "Offer".into()),
        Passed(why) => ("passed", why.clone()),
        Lapsed => ("lapsed", "Lapsed".into()),
        Dropped => ("dropped", "Dropped out".into()),
        Ended(why) => ("ended", why.clone()),
        Won => ("won", "Accepted".into()),
    }
}

fn step_json(s: &finder::Step) -> Value {
    json!({ "what": s.what, "due": views::date_text(s.due), "done": s.done })
}

fn reply_text(w: &World, (day, minute): (Date, u16)) -> String {
    w.when_text(zone::moment(day, minute))
}

pub(super) fn reply_time(w: &World) -> Option<String> {
    finder::reply_time(w).map(|at| reply_text(w, at))
}

/// A shortcut back to the same request after leaving the finder or loading a save.
pub(super) fn active(w: &World) -> Option<Value> {
    let s = w.front_office.trades.shop.as_ref().filter(|s| !s.closed)?;
    let i = fo::index_of(w, s.player)?;
    Some(json!({
        "id": s.player, "name": w.people[i].name,
        "offers": s.bids.iter().filter(|b| b.state == finder::State::Offer).count(),
        "waiting": s.bids.iter().filter(|b| b.state == finder::State::Waiting).count(),
        "replies_at": s.replies_at.map(|at| reply_text(w, at)),
        "closing": s.closing.as_ref().is_some_and(|c| c.result.is_none()),
    }))
}

/// How he's taking it (TF19): his trust in the club, and whether he knows.
fn mood(w: &World, i: usize, knows: bool) -> Value {
    let trust = w.people[i].pro.as_ref().map_or(0.5, |c| c.trust);
    let asked = w.people[i].pro.as_ref().is_some_and(|c| c.wants_out);
    let words = if !knows {
        "He doesn't know he's being shopped."
    } else if asked {
        "He asked for a trade, so he's glad you're looking."
    } else if trust >= 0.6 {
        "He knows, and takes it as business."
    } else if trust >= 0.35 {
        "He knows, and he's hurt by it."
    } else {
        "He knows, and he's angry with the club."
    };
    json!({ "trust": (trust * 100.0).round(), "knows": knows, "words": words })
}

/// Everything the finder's tabs show. `id` picks the player (else the one
/// in the shop); the setup choices (`open`, `ask`, `paydown`, `agent`)
/// shape the market's read; `club` picks the talks; `move` adds the cost
/// of moving his contract; `night` the draft's offers for him.
fn view(w: &World, args: &Value) -> Reply {
    let me = match views::mine(w) {
        Some(TeamRef::Nfl(t)) => t,
        _ => return Err("You don't run an NFL club.".into()),
    };
    let shop = w.front_office.trades.shop.as_ref();
    let Some(pid) = id(args).ok().or(shop.map(|s| s.player)) else {
        return Ok(json!({ "pick": true }));
    };
    let i = fo::index_of(w, pid).ok_or("No such player.")?;
    let year = handshake::first_year(w);
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
    let mut player = prow(w, i);
    player["points"] = json!(deals::player_points(w, me, i).round());
    player["hit"] = json!(k.map_or(0.0, |k| k.cap_hit(year)).round());
    player["through"] = json!(k.map(|k| k.last_year()));
    player["leverage"] = json!(finder::leverage(w, pid));
    player["wants_out"] = json!(w.people[i].pro.as_ref().is_some_and(|c| c.wants_out));
    // Traded away (the shop closed on a deal): what he was worth is gone.
    let ours = w.people[i].pro.as_ref().and_then(|c| c.team) == Some(me);
    player["mine"] = json!(ours);
    player["unavailable"] = json!(finder::eligible(w, i).err());
    if !ours {
        player["points"] = Value::Null;
        player["gone_to"] = w.people[i].pro.as_ref().and_then(|c| c.team).map_or(Value::Null, |o| json!(w.nfl[o].name));
    }
    let this = shop.filter(|s| s.player == pid);
    let live = this.filter(|s| !s.closed);
    let ask_v = live.map_or_else(|| ask(args), |s| s.ask);
    let paydown = live.map_or_else(|| num(args, "paydown"), |s| s.paydown);
    let agent = live.map_or_else(|| flag(args, "agent"), |s| s.agent);
    // The bonus you'd keep can put you over the cap: said before you ask
    // the league, since no offer could be accepted until you make room.
    player["over"] = json!(finder::over_cap(w, i, paydown).filter(|_| ours).map(f64::round));
    let reads: Vec<Value> = if ours { finder::reads(w, pid, ask_v, paydown, agent)? } else { vec![] }
        .into_iter()
        .map(|r| {
            let mut v = views::team_brief(w, TeamRef::Nfl(r.club));
            let off = &w.clubs[r.club].office;
            json!({
                "team": std::mem::take(&mut v), "club": r.club, "gm": off.gm.name,
                "record": record(w, r.club), "mode": r.mode, "race": (r.race * 100.0).round(),
                "need": need_words(r.need), "need_n": r.need, "room": r.room.round(), "fits": r.fits,
                "low": r.low.round(), "high": r.high.round(), "pass": r.pass,
            })
        })
        .collect();
    let paydowns: Vec<Value> = [0.0, 0.25, 0.5]
        .iter()
        .map(|&f| json!({ "share": f, "amount": finder::paydown_amount(w, i, f).round() }))
        .collect();
    let mut out = json!({
        "team": views::team_brief(w, TeamRef::Nfl(me)),
        "player": player,
        "open": deals::window_open(w),
        "deadline": views::date_text(w.dates.trade_deadline.date),
        "deadline_short": day_text(w.dates.trade_deadline.date),
        "deadline_day": finder::last_day(w),
        "later": super::nfl::later(w),
        "reply_time": reply_time(w),
        "today": views::date_text(w.today),
        "ask": ask_key(ask_v),
        "ask_points": finder::ask_points(w, me, i, ask_v).round(),
        "paydown": paydown, "agent": agent, "paydowns": paydowns,
        "reads": reads,
        "classic": w.clubs[me].office.gm.classic_chart,
        "mood": mood(w, i, this.is_some_and(|s| s.open || s.leaked) || shop.is_none() && w.people[i].pro.as_ref().is_some_and(|c| c.wants_out)),
        "shopping_other": shop.filter(|s| s.player != pid && !s.closed).and_then(|s| fo::index_of(w, s.player)).map(|j| w.people[j].name.clone()),
        "other_id": shop.filter(|s| s.player != pid && !s.closed).map(|s| s.player),
    });
    if let Some(s) = this {
        let mine_worth = deals::player_points(w, me, i).max(1.0);
        let bids: Vec<Value> = s
            .bids
            .iter()
            .map(|b| {
                let (key, words) = state_words(&b.state);
                json!({
                    "club": b.club, "team": views::team_brief(w, TeamRef::Nfl(b.club)),
                    "gm": w.clubs[b.club].office.gm.name, "state": key, "words": words,
                    "due": views::date_text(b.due), "until": views::date_text(b.until), "until_short": day_text(b.until),
                    "package": b.package.as_ref().map(|p| package_json(w, p, b.club)),
                    "against": b.package.as_ref().map(|p| (100.0 * p.worth / mine_worth).round()),
                    "ext": b.ext.map(|o| json!({ "apy": o.apy.round(), "years": o.years })),
                    "patience": (b.patience * 100.0).round(), "counters": b.counters,
                    "earlier": b.earlier.as_ref().map(|p| package_json(w, p, b.club)),
                })
            })
            .collect();
        let log: Vec<Value> = s
            .log
            .iter()
            .map(|l| json!({ "date": views::date_text(l.date), "club": l.club, "text": l.text, "you": l.you }))
            .collect();
        let closing = s.closing.as_ref().map(|c| {
            let cap = c.cap.unwrap_or_else(|| finder::cap_effect(w, i, &c.package, s.paydown));
            json!({
                "club": c.club, "team": views::team_brief(w, TeamRef::Nfl(c.club)),
                "package": package_json(w, &c.package, c.club),
                "revised": c.revised.as_ref().map(|p| package_json(w, p, c.club)),
                "owners": c.owners.iter().map(|(_, st)| step_json(st)).collect::<Vec<_>>(),
                "deal": c.deal.as_ref().map(step_json),
                "ext": c.ext.map(|o| json!({ "apy": o.apy.round(), "years": o.years })),
                "physical": step_json(&c.physical),
                "result": c.result,
                "cap": { "hit": cap.hit.round(), "dead": cap.dead.round(), "paydown": cap.paydown.round(),
                         "back": cap.back.round(), "room": deals::room_for(w, me).round(),
                         "saved": cap.saved.round() },
            })
        });
        let counts = |k: &str| bids.iter().filter(|b| b["state"] == k).count();
        out["shop"] = json!({
            "open": s.open, "opened": views::date_text(s.opened), "closed": s.closed, "leaked": s.leaked,
            "replies_at": s.replies_at.map(|at| reply_text(w, at)),
            "next_due": s.bids.iter().filter(|b| b.state == finder::State::Waiting).map(|b| b.due).min().map(views::date_text),
            "ask": ask_key(s.ask), "paydown": s.paydown, "agent": s.agent,
            "bids": bids, "log": log, "closing": closing,
            "count": { "offers": counts("offer"), "waiting": counts("waiting"),
                       "passed": counts("passed") + counts("dropped") + counts("ended") + counts("lapsed"),
                       "called": s.bids.len() },
        });
        // The talks with one club: his picks to ask for, the rivals to
        // name (true, or a bluff with your staff's read of how believable).
        let talk = args.get("club").and_then(Value::as_u64).map(|c| c as usize).or_else(|| {
            s.bids
                .iter()
                .filter(|b| b.state == finder::State::Offer)
                .max_by(|a, b| {
                    let worth = |x: &finder::Bid| x.package.as_ref().map_or(0.0, |p| p.worth);
                    worth(a).same_cmp(&worth(b)).then(b.club.cmp(&a.club))
                })
                .map(|b| b.club)
        });
        if let Some(c) = talk.filter(|&c| c < w.nfl.len()) {
            let theirs: Vec<Value> = deals::picks_of(w, c).iter().map(|p| pick_json(w, p)).collect();
            // Any club can be named: one with a higher offer in hand is
            // the truth, the rest are bluffs, the likeliest believed first.
            let mut rivals: Vec<(bool, f64, Value)> = afm_engine::world::franchise::active_teams_in(w, w.year)
                .into_iter()
                .filter(|&r| r != c && r != me)
                .map(|r| {
                    let bid = s.bids.iter().find(|b| b.club == r && b.state == finder::State::Offer);
                    let truth = finder::better_offer(w, s, i, c, r).is_some();
                    let believe = if truth { 100.0 } else { (finder::believable(w, c, r, i) * 100.0).round() };
                    let v = json!({
                        "club": r, "team": views::team_brief(w, TeamRef::Nfl(r)),
                        "true": truth,
                        "believe": believe,
                        "package": bid.and_then(|b| b.package.as_ref()).map(|p| package_json(w, p, r)),
                    });
                    (truth, believe, v)
                })
                .collect();
            rivals.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.same_cmp(&a.1)));
            let rivals: Vec<Value> = rivals.into_iter().map(|x| x.2).collect();
            let counter = s.bids.iter().find(|b| b.club == c).map_or(Value::Null, |b| counter_json(w, args, c, b));
            out["talk"] = json!({
                "club": c, "team": views::team_brief(w, TeamRef::Nfl(c)), "gm": w.clubs[c].office.gm.name,
                "picks": theirs, "rivals": rivals, "counter": counter,
                "lines": s.log.iter().filter(|l| l.club == Some(c)).map(|l| json!({ "date": views::date_text(l.date), "text": l.text, "you": l.you })).collect::<Vec<_>>(),
            });
        }
    }
    if flag(args, "move") && ours {
        let (worth, list) = finder::dumps(w, pid)?;
        let release = pro::release::if_cut(w, i, w.today, pro::after_june1(w, w.today))
            .map(|x| json!({ "dead": x.now.round(), "later": x.later.round(), "saved": x.saves.round() }));
        out["move"] = json!({
            "worth": worth.round(),
            "options": list.iter().map(|d| json!({
                "club": d.club, "team": views::team_brief(w, TeamRef::Nfl(d.club)), "kind": d.kind,
                "picks": d.picks.iter().map(|p| pick_json(w, p)).collect::<Vec<_>>(),
                "paydown": d.paydown, "back": d.back.and_then(|id| fo::index_of(w, id)).map(|j| prow(w, j)),
                "cost": d.cost.round(), "dead": d.dead.round(), "saved": d.saved.round(),
            })).collect::<Vec<_>>(),
            "release": release,
        });
    }
    if let Some(l) = w.scouting.live.as_ref() {
        let at = l.run.next as usize - 1;
        let mine_next = (at..l.run.board.len()).find(|&s| l.run.board[s].0 == me);
        let strip: Vec<Value> = (at.saturating_sub(2)..(at + 9).min(l.run.board.len()))
            .map(|s| json!({ "slot": s, "pick": s + 1, "round": l.run.board[s].1, "team": views::team_brief(w, TeamRef::Nfl(l.run.board[s].0)), "mine": l.run.board[s].0 == me, "now": s == at }))
            .collect();
        let quotes: Vec<Value> = mine_next
            .map(|m| (at..m).filter_map(|s| live::quote(w, l, s).map(|q| (s, q))).take(5).collect::<Vec<_>>())
            .unwrap_or_default()
            .iter()
            .map(|(s, q)| {
                let mut v = crate::lane_scouting::offer_json(w, l, q, 0);
                v["slot"] = json!(s);
                v["pick"] = json!(s + 1);
                v
            })
            .collect();
        let nights: Vec<Value> = if flag(args, "night") && ours {
            finder::night_offers(w, pid)
                .unwrap_or_default()
                .iter()
                .map(|n| {
                    json!({
                        "club": n.club, "team": views::team_brief(w, TeamRef::Nfl(n.club)),
                        "slots": n.slots.iter().map(|s| s + 1).collect::<Vec<_>>(),
                        "worth": n.worth.round(),
                    })
                })
                .collect()
        } else {
            vec![]
        };
        out["draft"] = json!({
            "on_clock": live::on_clock(l), "pick": at + 1, "round": l.run.board.get(at).map(|x| x.1),
            "my_next": mine_next.map(|s| s + 1),
            "strip": strip,
            "offers": l.offers.iter().enumerate().map(|(k, o)| crate::lane_scouting::offer_json(w, l, o, k)).collect::<Vec<_>>(),
            "quotes": quotes,
            "nights": nights,
        });
    }
    let _ = money::capped(year);
    Ok(out)
}

fn record(w: &World, t: usize) -> String {
    bargain::record(w, t)
        .map_or(String::new(), |(wn, l, tie)| if tie > 0 { format!("{wn}-{l}-{tie}") } else { format!("{wn}-{l}") })
}

/// His lift over a club's weakest starter at his spot, in words.
fn need_words(n: f64) -> &'static str {
    if n >= 8.0 {
        "Big hole"
    } else if n >= 2.0 {
        "Starter wanted"
    } else if n >= -3.0 {
        "Depth only"
    } else {
        "Set there"
    }
}
