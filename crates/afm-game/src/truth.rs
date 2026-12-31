//! The sandbox's truth switch (Cain, 2026-12-13): while it is lifted
//! (`World::truth_on`), the screens carry the truth beside every read of a
//! player, so the player page's Truth switch flips every read into the true
//! value and its confirmed limits with no new call and no lag.
//!
//! Two shapes. `brief` is what a range needs, for every player a screen
//! shows (`sandbox_truth`, asked once a screen has drawn, and kept by the
//! screens for the day): his overall now and his potential, the same at
//! every position, each attribute now with its ceiling and limit, and each
//! tendency. `full` adds what the player page's truth panel shows: his
//! knacks, aptitude, bloom, hidden makeup, projects, flaws and tools,
//! Dynamic Links and his grown body.
//!
//! Only your screens read it. Nothing in the world, your staff or the AI
//! reads `World::truth`, and with the switch down every function here
//! returns null, so a normal career never carries a hidden number.

use afm_engine::attributes::Attr;
use afm_engine::body::body_now;
use afm_engine::positions::{Position, overall_for};
use afm_engine::progression::{self, KINDS};
use afm_engine::same::Same;
use afm_engine::tendencies::Tend;
use afm_engine::world::World;
use serde_json::{Map, Value, json};

/// One decimal, as the truth panel shows a number.
fn r1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// What a range needs for one player (by his place in the people list):
/// null unless the truth switch is lifted.
///
/// `ovr` and `pot`: his overall now and with every attribute at its
/// ceiling, at his position. `at`: the same pair at every position, by its
/// name ("at:QB" on the screens). `a`: each attribute by key, now, its
/// ceiling and its limit (null for a skill with no limit). `tend`: each
/// tendency on the reads' 1-99, by its place. In an open career the
/// forecast everyone reads stands where the ceilings do, and nothing has a
/// limit.
pub fn brief(w: &World, k: usize) -> Value {
    let Some(p) = w.people.get(k) else { return Value::Null };
    let pl = &p.player;
    let Some(t) = w.truth(pl) else { return Value::Null };
    let ceil = t.ceilings();
    let open = w.open_development();
    let at: Map<String, Value> = Position::ALL
        .iter()
        .map(|&pos| {
            (pos.name().to_string(), json!([r1(overall_for(pos, &pl.attributes)), r1(overall_for(pos, &ceil))]))
        })
        .collect();
    let a: Map<String, Value> = Attr::ALL
        .iter()
        .map(|&x| {
            let lim = progression::limit(pl, x).filter(|_| !open).map(r1);
            (x.key().to_string(), json!([r1(pl.attributes.get(x)), r1(ceil.get(x)), lim]))
        })
        .collect();
    let tend: Map<String, Value> =
        Tend::ALL.iter().map(|&x| (x.index().to_string(), json!(r1(pl.tend.get(x) * 99.0 / 20.0)))).collect();
    json!({
        "id": pl.id,
        "ovr": r1(pl.overall()),
        "pot": r1(overall_for(pl.position, &ceil)),
        "at": at,
        "a": a,
        "tend": tend,
    })
}

/// Words for a knack's z, as the knack's tier reads it (`progression::tier`).
fn knack_words(z: f64) -> &'static str {
    match progression::tier(z) {
        0 => "has the knack",
        1 => "middling",
        _ => "no knack",
    }
}

/// Words for his bloom: how far his growth window sits from the usual one.
fn bloom_words(b: f64) -> String {
    if b.abs() < 0.25 {
        "on the usual clock".into()
    } else if b < 0.0 {
        format!("early, by {:.1} years", -b)
    } else {
        format!("late, by {:.1} years", b)
    }
}

/// Everything the player page's truth panel shows (null unless the truth
/// switch is lifted): `brief`, then his hidden makeup and his grown body.
pub fn full(w: &World, k: usize) -> Value {
    let mut v = brief(w, k);
    if v.is_null() {
        return v;
    }
    let p = &w.people[k];
    let pl = &p.player;
    let pe = &pl.personality;
    let tr = &pe.traits;
    // An open career's skills have no knack behind them and no limit.
    let open = w.open_development();
    let knacks: Vec<Value> = KINDS
        .iter()
        .filter(|_| !open)
        .map(|&kd| {
            let z = progression::knack(pl, kd);
            json!({ "name": kd.name(), "z": r1(z), "words": knack_words(z) })
        })
        .collect();
    let bz = progression::body_knack(pl);
    // Each skill with a limit: its room over today's ceiling.
    let limits: Vec<Value> = progression::LIMITED
        .iter()
        .filter(|_| !open)
        .filter_map(|&a| {
            let lim = progression::limit(pl, a)?;
            let c = w.truth(pl)?.ceilings().get(a);
            Some(json!({ "key": a.key(), "label": a.label(), "now": r1(pl.attributes.get(a)), "ceiling": r1(c), "limit": r1(lim), "room": r1((lim - c).max(0.0)) }))
        })
        .collect();
    let now = body_now(pl);
    let g = pl.body;
    let crafts: Vec<Value> = pl
        .craft
        .iter()
        .map(|(c, it)| json!({ "name": c.name(), "flaw": c.is_flaw(), "games": r1(it.sev() * 100.0), "practice": r1(it.prac() * 100.0) }))
        .collect();
    let links = |l: afm_engine::links::Links| -> Vec<Value> {
        let mut out: Vec<(f64, Value)> = afm_engine::links::Link::ALL
            .iter()
            .filter(|&&x| l.get(x) >= 0.2)
            .map(|&x| (l.get(x), json!({ "name": x.name(), "strength": r1(l.get(x) * 100.0), "words": afm_engine::links::strength_words(l.get(x)) })))
            .collect();
        out.sort_by(|a, b| b.0.same_cmp(&a.0));
        out.into_iter().map(|x| x.1).collect()
    };
    let projects = json!({
        "skill": pl.prog.project().map(|a| a.label()),
        "skill_years": pl.prog.project_years,
        "skill_lift": r1(pl.prog.project_lift as f64 / 2.0),
        "body": pl.prog.body_project().map(|b| format!("{b:?}").to_lowercase()),
        "body_years": pl.prog.body_years,
        "body_lbs": pl.prog.body_lbs,
        "clicks": pl.prog.clicks,
    });
    v["full"] = json!({
        "open": open,
        "knacks": knacks,
        "body_knack": { "z": r1(bz), "words": knack_words(bz) },
        "limits": limits,
        "aptitude": (!open).then_some(tr.aptitude),
        "bloom": r1(pl.bloom),
        "bloom_words": bloom_words(pl.bloom),
        "longevity": r1(afm_engine::lasting::years(pl)),
        "longevity_parts": {
            "born": r1(afm_engine::lasting::born(pl)),
            "build": r1(afm_engine::lasting::build(pl)),
            "injuries": r1(afm_engine::lasting::injuries(pl)),
            "habits": r1(afm_engine::lasting::care(pl)),
        },
        "injury_proneness": r1(pl.injury_proneness),
        "wear": r1(pl.wear),
        "game": { "consistency": r1(pl.game.consistency), "temperament": r1(pl.game.temperament), "recovery": r1(pl.game.recovery) },
        "makeup": [
            ["Work ethic", r1(pe.work_ethic)], ["Coachability", r1(pe.coachability)], ["Competitiveness", r1(pe.competitiveness)], ["Love of the game", r1(pe.love_of_game)],
            ["Ambition", tr.ambition], ["Loyalty", tr.loyalty], ["Greed", tr.greed], ["Temper", tr.temper], ["Ego", tr.ego],
            ["Leadership", tr.leadership], ["Professionalism", tr.professionalism], ["Adaptability", tr.adaptability], ["Aura", tr.aura],
        ],
        "body": {
            "height": r1(now.height), "grown_height": r1(g.height),
            "weight": now.weight.round(), "grown_weight": g.weight.round(), "frame_weight": g.frame_weight.round(),
            "arm": r1(g.arm), "hand": r1(g.hand), "wingspan": r1(g.wingspan),
            "ht": crate::views::ft_in(now.height), "grown_ht": crate::views::ft_in(g.height),
        },
        "projects": projects,
        "crafts": crafts,
        "links_now": links(afm_engine::links::links_of(pl)),
        "links_grown": links(afm_engine::links::projected(pl)),
    });
    v
}

/// The `sandbox_truth` command: `brief` for each player id asked (`ids`),
/// keyed by id. Empty while the switch is down.
pub fn many(w: &World, args: &Value) -> Value {
    let mut out = Map::new();
    if !w.truth_on() {
        return Value::Object(out);
    }
    for id in args.get("ids").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64) {
        if let Some(k) = crate::views::person_index(w, id as u32) {
            out.insert(id.to_string(), brief(w, k));
        }
    }
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    //! The truth comes only through the switch, holds what the reads read,
    //! and the player page carries it whole.

    use afm_engine::world::sandbox::Switch;
    use afm_engine::world::seat::{Job, You};
    use afm_engine::world::{Stage, World, WorldOptions};
    use serde_json::json;

    fn you() -> You {
        let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
        serde_json::from_value(json!({
            "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
            "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
            "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
            "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
            "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
        }))
        .unwrap()
    }

    #[test]
    fn the_truth_comes_only_through_the_switch_and_holds_every_read() {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let p = (0..w.programs.len()).find(|&p| w.programs[p].plays(w.year)).unwrap();
        w.start_career(&you(), Job::College(p), 7);
        w.add_class_aged(15);
        let k = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).expect("a boy");
        let id = w.people[k].player.id;

        // Down: nothing hidden anywhere.
        assert!(super::brief(&w, k).is_null() && super::full(&w, k).is_null());
        assert!(super::many(&w, &json!({ "ids": [id] })).as_object().unwrap().is_empty());
        let page = crate::lane_core::pages::profile(&w, id).unwrap();
        assert!(page["truth"].is_null(), "no truth on a normal career's page");
        assert_eq!(crate::views::status(&w)["truth_switch"], false);

        // Lifted: the career is a sandbox career and every read has its truth.
        w.set_sandbox_switch(Switch::Truth, true);
        assert!(w.career.as_ref().unwrap().sandbox.since.is_some(), "marked as a sandbox career");
        assert_eq!(crate::views::status(&w)["truth_switch"], true);
        let t = super::brief(&w, k);
        let pl = &w.people[k].player;
        assert!((t["ovr"].as_f64().unwrap() - pl.overall()).abs() <= 0.05, "{t}");
        assert!(t["pot"].as_f64().unwrap() >= t["ovr"].as_f64().unwrap() - 0.05, "a boy's ceiling sits over him: {t}");
        assert_eq!(t["a"].as_object().unwrap().len(), afm_engine::attributes::ATTRIBUTE_COUNT);
        assert_eq!(t["at"].as_object().unwrap().len(), afm_engine::positions::Position::ALL.len());
        for (key, v) in t["a"].as_object().unwrap() {
            let (now, ceil) = (v[0].as_f64().unwrap(), v[1].as_f64().unwrap());
            assert!(ceil >= now - 0.05, "{key}: {v}");
            if let Some(lim) = v[2].as_f64() {
                assert!(lim >= ceil - 0.05, "a limit never sits under its ceiling, {key}: {v}");
            }
        }
        assert!(super::many(&w, &json!({ "ids": [id] }))[id.to_string()]["ovr"] == t["ovr"]);

        // The page holds both, so the switch flips with no new call.
        let page = crate::lane_core::pages::profile(&w, id).unwrap();
        let f = &page["truth"]["full"];
        assert!(page["ovr"].is_null() || page["ovr"].is_array(), "the reads stay as they were");
        assert_eq!(f["knacks"].as_array().unwrap().len(), 6, "{f}");
        let b = &f["body"];
        assert!(b["grown_height"].as_f64().unwrap() >= b["height"].as_f64().unwrap() - 0.05, "{b}");
        assert!(f["bloom_words"].is_string() && f["aptitude"].is_u64(), "{f}");

        // Down again: hidden again.
        w.set_sandbox_switch(Switch::Truth, false);
        assert!(super::brief(&w, k).is_null());
    }
}
