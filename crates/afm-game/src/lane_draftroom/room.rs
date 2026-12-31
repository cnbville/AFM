//! V9 at an NFL club: the war room's data (the clock, the picks, the
//! offers, the reveal) and on top of it the board in tiers with the chance
//! each man is there at your pick, your staff's mock of the picks before
//! yours, your needs, the trade calls priced on your GM's chart and the
//! picks so far against your board.

use afm_engine::same::Same;
use std::collections::{HashMap, HashSet};

use afm_engine::positions::Position;
use afm_engine::world::World;
use afm_engine::world::draft_case;
use afm_engine::world::pro::scouts::Role;
use afm_engine::world::scouting::file::{Evidence, PROFESSIONALISM, TEMPER, TRAIT_NAMES, TraitRead, worry_depth};
use afm_engine::world::scouting::lines::trait_word;
use afm_engine::world::scouting::{self as sc, Kind, board, jobs, live, nature, readers};
use serde_json::{Value, json};

use super::sim::{self, DRAFT_POS};
use crate::Reply;
use crate::lane_scouting::{row, war_room};
use crate::views::{TeamRef, team_brief};

/// The board's cards: your top so many, the gone ones struck through.
const CARDS: usize = 40;
/// Players on your board the analytics staff watches for a trade call.
const WATCH: usize = 15;

/// Your needs by position, highest first: your club's starting jobs
/// (`scouting::jobs`), the one that asks most at a position deciding it, for
/// the positions a club drafts for (not the kicker or punter). A job you
/// closed asks for nothing, and so does one you have already drafted a man
/// for tonight or on a night before.
pub(crate) fn own_needs(w: &World) -> Vec<(String, f64)> {
    let Ok(t) = crate::lane_squadboards::my_team(w) else { return Vec::new() };
    let map = crate::lane_squadboards::needs::draw(w, t);
    let mut by: Vec<(String, f64)> = Vec::new();
    // The kicker and the punter are needs too, but not the board's fit.
    for j in jobs::list(w, &map).iter().filter(|j| j.spot.is_some() && DRAFT_POS.contains(&j.pos)) {
        match by.iter_mut().find(|x| x.0 == j.pos.name()) {
            Some(x) => x.1 = x.1.max(j.asks()),
            None => by.push((j.pos.name().to_string(), j.asks())),
        }
    }
    by.sort_by(|a, b| b.1.same_cmp(&a.1));
    by
}

/// A club's top needs as anyone reads them off its depth chart.
fn public_needs(w: &World, run: &afm_engine::world::DraftRun, club: usize) -> Vec<&'static str> {
    let mut v: Vec<(f64, Position)> = DRAFT_POS.iter().map(|&p| (sim::need(w, run, club, p), p)).collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0));
    v.into_iter().filter(|x| x.0 > 0.0).take(3).map(|x| x.1.name()).collect()
}

fn director(w: &World, t: usize) -> String {
    w.clubs
        .get(t)
        .and_then(|c| c.scouts.iter().find(|s| s.role == Role::Director))
        .map_or("Your director".into(), |s| s.name.clone())
}

fn last_name(n: &str) -> &str {
    afm_engine::world::names::surname_of(n)
}

/// Whether anybody has asked about him. The board keeps a character number
/// for every man on file, but with nobody asking it is only his record and
/// the services' talk, so a clean number there means nobody looked. A look the
/// board reads character from counts, and so does anything your staff has been
/// told of his temper or his professionalism, the two things trouble is made
/// of (a background check, a call). Film and workouts never do.
fn asked(looks: &[Evidence], traits: &[TraitRead]) -> bool {
    looks.iter().any(|l| matches!(l.kind, Kind::School | Kind::Interview | Kind::Visit | Kind::Director | Kind::Gm))
        || [TEMPER, PROFESSIONALISM].iter().any(|&k| traits.get(k).is_some_and(|t| t.seen))
}

/// Whether your staff noticed anything on the worrying side, of what the
/// card shows under the character line: a trait they flagged (his work in the
/// week among them), or how he plays without the ball.
fn noticed(traits: &[TraitRead], without_ball: i8) -> bool {
    without_ball < 0 || traits.iter().enumerate().any(|(k, t)| t.seen && worry_depth(k, t.centre).is_some())
}

/// The card's character line: the board's read of him and your staff's notes
/// under it, so the two can't disagree. A worry shows however the club came by
/// it.
fn character_word(risk: Option<f32>, asked: bool, noticed: bool) -> &'static str {
    match risk {
        Some(r) if r >= 1.0 => "Concern",
        Some(r) if r >= 0.5 => "Some questions",
        _ if noticed => "Some questions",
        Some(_) if asked => "No concerns",
        _ => "Not read yet",
    }
}

/// Why the board's read of his character makes the line say "Concern" or
/// "Some questions", from what the club knows: the trouble on his record,
/// and your staff's own reads of the two things trouble is made of. With
/// neither it is only talk, which is all the board's number is then.
fn character_why(record: &[String], traits: &[TraitRead], asked: bool) -> String {
    let mut why: Vec<String> = Vec::new();
    if !record.is_empty() {
        why.push(format!("On his record: {}.", record.iter().take(2).cloned().collect::<Vec<_>>().join("; ")));
    }
    for k in [TEMPER, PROFESSIONALISM] {
        if let Some(t) = traits.get(k).filter(|t| t.seen && worry_depth(k, t.centre).is_some()) {
            why.push(format!("{}: {}.", TRAIT_NAMES[k], trait_word(k, t.centre)));
        }
    }
    if why.is_empty() {
        let more = if asked { "nothing your staff can pin down" } else { "nobody on your staff has asked yet" };
        why.push(format!("Only talk around him: {more}."));
    }
    why.join(" ")
}

pub fn view(w: &World) -> Reply {
    let mut out = war_room(w)?;
    let Some(l) = &w.scouting.live else { return Ok(out) };
    let me = l.team;
    let run = &l.run;
    let now = (run.next as usize).saturating_sub(1);
    // Your next pick (board index): the one on the clock if it's yours.
    let target = (now..run.board.len()).find(|&k| run.board[k].0 == me);
    let teams = afm_engine::world::franchise::active_teams_in(w, run.year).len().max(1);
    // Your board's grades for everyone still there and everyone taken, so a
    // man keeps his number on the board when he's gone.
    let mine = run.boards.get(me);
    let mut grades: HashMap<u32, f64> = live::grades(w, l);
    for &(i, _, _, _) in &run.picked {
        if let Some(&g) = mine.and_then(|b| b.grade.get(&i)) {
            grades.insert(w.people[i].player.id, g);
        }
    }
    let order = board::ordered(w, &grades);
    let picked: HashMap<usize, (u32, usize)> = run.picked.iter().map(|&(i, pk, t, _)| (i, (pk, t))).collect();
    let public: HashMap<u32, usize> = run.public_rank.iter().map(|(&i, &r)| (w.people[i].player.id, r)).collect();
    let b = &w.scouting.board;
    let needs = own_needs(w);
    // The three that ask most. A position where every job is a strength,
    // closed by you or drafted for is no need at all.
    let nothing = afm_engine::world::needs::need("Strength");
    let top3: HashSet<&str> = needs.iter().filter(|x| x.1 > nothing).take(3).map(|x| x.0.as_str()).collect();
    // The staff's mock: to your pick and to each slot a club offers you.
    let mut checks: Vec<usize> = target.into_iter().collect();
    for o in &l.offers {
        checks.push(o.their_slot);
    }
    let left_ids: Vec<(usize, u32)> = order.iter().filter_map(|&id| sc::place(w, id).map(|i| (i, id))).collect();
    let watch: Vec<usize> = left_ids
        .iter()
        .filter(|(i, id)| {
            !picked.contains_key(i) && !b.is_dnd(*id) && top3.contains(w.people[*i].player.position.name())
        })
        .take(WATCH)
        .map(|x| x.0)
        .collect();
    let mock = sim::run(w, run, me, &checks, &watch, me as u64 * 7919 + run.year as u64);
    let there = |i: usize| match target {
        Some(t) if !picked.contains_key(&i) => Some(mock.there_at(t, i)),
        _ => None,
    };
    // The cards and the tiers.
    let staff = readers::Staff::Club(me);
    let mut cards: Vec<Value> = Vec::new();
    let mut tiers: Vec<(u8, u32, f64)> = Vec::new();
    for (k, &(i, id)) in left_ids.iter().take(CARDS).enumerate() {
        let p = &w.people[i];
        let tier = b.tier_of(id).unwrap_or_else(|| board::tier_of_rank(k, teams));
        let gone = picked.get(&i);
        let pub_rank = public.get(&id).copied();
        let file = readers::read(w, staff, id);
        let medical = file.as_ref().map(|(_, _, f)| f.medical.grade);
        let character = mine.and_then(|b| b.risk.get(&i)).copied();
        let mut flags = Vec::new();
        if w.scouting.predraft.lists.iter().any(|x| x.0 == id && x.1 == 0) {
            flags.push("V");
        }
        if medical.is_some_and(|g| g >= 2) {
            flags.push("M");
        }
        if character.is_some_and(|r| r >= 1.0) {
            flags.push("C");
        }
        // An academy graduate who would serve his active duty before he
        // plays (`ncaa::active_first`).
        let serve = if gone.is_none() {
            afm_engine::world::ncaa::service_years(w, run.picked.iter().map(|x| x.0), i, run.year)
        } else {
            0
        };
        if serve > 0 {
            flags.push("S");
        }
        let th = there(i);
        let mut r = row(w, i);
        r["rank"] = json!(k + 1);
        r["tier"] = json!(tier);
        r["grade_words"] = json!(board::round_words(tier));
        r["public"] = json!(pub_rank.map(|x| x + 1));
        r["limb"] = json!(board::limb(k, pub_rank));
        r["dnd"] = json!(b.is_dnd(id));
        r["fit"] = json!(gone.is_none() && top3.contains(p.player.position.name()));
        r["flags"] = json!(flags);
        r["serve"] = json!(serve);
        let (looked, flagged) = file.as_ref().map_or((false, false), |(rds, looks, f)| {
            let lines = nature::read(w, p, readers::staff_key(staff), rds, looks, f);
            (asked(looks, &f.traits), noticed(&f.traits, lines.ball.tone))
        });
        r["character"] = json!(character_word(character, looked, flagged));
        r["character_why"] = json!(character.filter(|&x| x >= 0.5).map(|_| {
            let traits = file.as_ref().map_or(&[][..], |(_, _, f)| &f.traits[..]);
            character_why(&draft_case::record_words(p), traits, looked)
        }));
        // The job your staff graded him for in your scheme.
        r["job"] = json!(mine.and_then(|b| b.role.get(&i)).map(|j| j.words()));
        r["there"] = json!(th.map(|x| (x * 100.0).round()));
        r["gone"] = json!(gone.map(|&(pk, t)| json!({ "pick": pk, "team": team_brief(w, TeamRef::Nfl(t)) })));
        cards.push(r);
        match tiers.iter_mut().find(|x| x.0 == tier) {
            Some(x) => {
                if gone.is_none() {
                    x.1 += 1;
                    x.2 += th.unwrap_or(1.0);
                }
            }
            None => tiers.push((tier, u32::from(gone.is_none()), if gone.is_none() { th.unwrap_or(1.0) } else { 0.0 })),
        }
    }
    tiers.sort_by_key(|x| x.0);
    let tiers: Vec<Value> = tiers
        .iter()
        .map(|&(t, left, exp)| {
            let (name, desc) = board::TIERS[(t as usize - 1).min(7)];
            json!({ "tier": t, "name": name, "desc": desc, "left": left, "exp": (exp * 10.0).round() / 10.0 })
        })
        .collect();
    // Before your pick: the staff's mock of each slot, with the club's needs.
    let away = target.map_or(0, |t| t - now);
    let strip: Vec<Value> = target
        .map(|t| now..t)
        .into_iter()
        .flatten()
        .filter(|&k| run.board[k].0 != me)
        .take(6)
        .map(|k| {
            let club = run.board[k].0;
            let guess = mock.likely(k).map(|(i, share)| {
                let mut r = row(w, i);
                r["share"] = json!((share * 100.0).round());
                r["rank"] = json!(order.iter().position(|&x| x == w.people[i].player.id).map(|x| x + 1));
                r
            });
            json!({
                "pick": k + 1, "slot": k, "round": run.board[k].1, "team": team_brief(w, TeamRef::Nfl(club)),
                "needs": public_needs(w, run, club), "guess": guess, "on_clock": k == now,
            })
        })
        .collect();
    let left_cards: Vec<&Value> = cards.iter().filter(|c| c["gone"].is_null() && c["dnd"] == json!(false)).collect();
    let exp_gone: f64 = left_cards.iter().map(|c| 1.0 - c["there"].as_f64().unwrap_or(100.0) / 100.0).sum();
    // Your pick: the best need-fit likely there, else the best likely there.
    let likely = |c: &&&Value| c["there"].as_f64().unwrap_or(100.0) >= 50.0;
    let ours = left_cards
        .iter()
        .filter(likely)
        .find(|c| c["fit"] == json!(true))
        .map(|c| (c, true))
        .or_else(|| left_cards.iter().find(likely).map(|c| (c, false)))
        .map(|(c, fit)| json!({ "id": c["id"], "name": c["name"], "pos": c["pos"], "there": c["there"], "fit": fit }));
    // The trade calls on your GM's chart, with what the room says.
    let classic = w.clubs.get(me).is_none_or(|c| c.office.gm.classic_chart);
    let chart = |slot: usize| afm_engine::world::pro::trades::chart(classic, slot as f64 + 1.0);
    let future = |&(y, r): &(i32, u32)| afm_engine::world::pro::climb::future_points(w, me, y, r, run.year);
    let need_word = needs.first().map_or("starter".to_string(), |n| n.0.clone());
    let calls: Vec<Value> = l
        .offers
        .iter()
        .enumerate()
        .map(|(k, o)| {
            let give = chart(now);
            let get = chart(o.their_slot) + o.slots.iter().map(|&s| chart(s)).sum::<f64>()
                + o.futures.iter().map(future).sum::<f64>();
            let any = mock.any_at(o.their_slot);
            let tens = (any * 10.0).round() as u32;
            let says = if watch.is_empty() {
                json!({ "who": director(w, me), "says": "Nobody we need is on the board anyway. Take the value." })
            } else if tens >= 6 {
                json!({ "who": "Analytics", "says": format!("A need-fit is still there at {} in {tens} of 10 of our mocks.", o.their_slot + 1) })
            } else {
                json!({ "who": last_name(&director(w, me)).to_string(), "says": format!("Too far down for the {need_word} we need: {tens} of 10 mocks have one left at {}.", o.their_slot + 1) })
            };
            json!({
                "k": k, "from": team_brief(w, TeamRef::Nfl(o.from)), "their_pick": o.their_slot + 1,
                "give": give.round(), "get": get.round(), "need_fit": (any * 100.0).round(), "line": says,
            })
        })
        .collect();
    // The picks so far, newest first, against your board.
    let picks: Vec<Value> = run
        .picked
        .iter()
        .rev()
        .take(40)
        .map(|&(i, pk, t, _)| {
            let id = w.people[i].player.id;
            let rank = order.iter().position(|&x| x == id).map(|x| x + 1);
            json!({
                "pick": pk, "team": team_brief(w, TeamRef::Nfl(t)), "mine": t == me,
                "id": id, "name": w.people[i].name, "pos": w.people[i].player.position.name(),
                "board": rank, "early": rank.is_some_and(|r| r as i64 - pk as i64 >= 4),
            })
        })
        .collect();
    out["dr"] = json!({
        "target": target.map(|t| t + 1),
        "away": away,
        "cards": cards,
        "tiers": tiers,
        "strip": strip,
        "strip_more": target.map_or(0, |t| (now..t).filter(|&k| run.board[k].0 != me).count().saturating_sub(6)),
        "ours": ours,
        "gone_note": { "left": left_cards.len(), "likely_go": (exp_gone * 10.0).round() / 10.0, "off_board": ((away as f64 - exp_gone).max(0.0) * 10.0).round() / 10.0 },
        "needs": needs.iter().take(6).map(|n| json!({ "pos": n.0, "v": n.1.round(), "top": top3.contains(n.0.as_str()) })).collect::<Vec<_>>(),
        "calls": calls,
        "picks": picks,
        "runs": sim::RUNS,
        "chart": if classic { "classic" } else { "surplus" },
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::calendar::Date;

    fn look(kind: Kind) -> Evidence {
        Evidence { reader: 0, kind, date: Date(0) }
    }

    #[test]
    fn a_clean_word_takes_somebody_asking() {
        let unread = vec![TraitRead::default(); 13];
        let film = [look(Kind::Film), look(Kind::CrossCheck), look(Kind::Coach), look(Kind::Combine)];
        assert!(!asked(&film, &unread), "film and workouts ask nobody");
        assert!(asked(&[look(Kind::School)], &unread));
        let mut told = unread.clone();
        told[TEMPER].seen = true;
        assert!(asked(&film, &told), "a background check or a call told you");

        assert_eq!(character_word(Some(0.0), false, false), "Not read yet");
        assert_eq!(character_word(Some(0.0), true, false), "No concerns");
        assert_eq!(character_word(Some(0.7), false, false), "Some questions", "the board docks him for it");
        assert_eq!(character_word(Some(1.2), true, false), "Concern");
        assert_eq!(character_word(None, true, false), "Not read yet");
    }

    #[test]
    fn a_concern_says_what_is_behind_it() {
        let mut t = vec![TraitRead::default(); 13];
        t[TEMPER].seen = true;
        t[TEMPER].centre = 14.0;
        t[PROFESSIONALISM].seen = true;
        t[PROFESSIONALISM].centre = 10.0;
        let record = vec!["a DUI, sat 1 game".to_string()];
        assert_eq!(character_why(&record, &t, true), "On his record: a DUI, sat 1 game. Temper: a short fuse.");
        let none = vec![TraitRead::default(); 13];
        assert_eq!(character_why(&[], &none, false), "Only talk around him: nobody on your staff has asked yet.");
        assert_eq!(character_why(&[], &none, true), "Only talk around him: nothing your staff can pin down.");
    }

    #[test]
    fn a_clean_word_never_sits_over_a_flagged_note() {
        let read = |k: usize, centre: f64| {
            let mut t = vec![TraitRead::default(); 13];
            t[k].seen = true;
            t[k].centre = centre;
            t
        };
        assert!(noticed(&read(TEMPER, 14.0), 0), "a short fuse");
        assert!(noticed(&read(2, 6.0), 0), "shies from the fight");
        assert!(!noticed(&read(TEMPER, 10.0), 0), "can flare up is no worry");
        assert!(!noticed(&read(TEMPER, 12.3), 0), "still reads can flare up");
        assert!(noticed(&read(TEMPER, 12.5), 0), "reads a short fuse");
        assert!(!noticed(&read(2, 10.0), 1), "competes is no worry");
        assert!(noticed(&read(2, 10.0), -1), "eases off without the ball");
        assert!(!noticed(&vec![TraitRead::default(); 13], 0), "nothing read");

        assert_eq!(character_word(Some(0.0), true, true), "Some questions");
        assert_eq!(character_word(Some(0.0), false, true), "Some questions", "film alone can flag him");
        assert_eq!(character_word(None, false, true), "Some questions");
        assert_eq!(character_word(Some(1.2), true, true), "Concern");
    }
}
