//! The Identity tab (G1-G3, board 19): your guidelines for the
//! coordinators, each with its firmness, what your roster fits, what each
//! coordinator thinks of it, what a change costs and what you can expect
//! on game day, against the season so far game by game.

use afm_engine::calendar::Level as Cal;
use afm_engine::game::guide::{self, BaseFront, Firm, Guidelines, Pace, Want};
use afm_engine::game::playbook::Personnel;
use afm_engine::game::{OffScheme, PlayType};
use afm_engine::player::Level as PlayerLevel;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::folk::coach_key;
use afm_engine::world::plans;
use afm_engine::world::systems::{self, FRONTS, Kind, OFFENSES, OPTION, OPTION_SLOT, PerSystem, SHELLS, SLOTS};
use serde_json::{Value, json};

use super::{Seat, abbr, coach_link, head, is_pass, is_snap, lvl, opp_of, pct, season_games, season_words, seat};
use crate::Reply;
use crate::views::{date_text, reader_key, roster_people, team_brief};

const SHELL_NAMES: [&str; 4] = ["Cover 3", "quarters", "man and pressure", "Cover 2"];
const PERSONNEL: [Personnel; 4] = [Personnel::P10, Personnel::P11, Personnel::P12, Personnel::P21];
/// The flexbone is the option's: with another offense in and none asked
/// for, a wish for it is over.
fn flexbone_wish(mut g: Guidelines, installed: OffScheme) -> Guidelines {
    if g.personnel.to == Some(Personnel::Flex) && g.system.to.unwrap_or(installed) != OffScheme::Option {
        g.personnel = Want::default();
    }
    g
}
/// The groups you can ask for: an option offense has its flexbone too
/// (option offense lane OP3).
fn personnel_groups(option: bool) -> Vec<Personnel> {
    option.then_some(Personnel::Flex).into_iter().chain(PERSONNEL).collect()
}
pub(crate) const FIT_WORDS: [&str; 4] = ["Poor", "Thin", "Good", "Strong"];

/// The offenses you can ask for at your level: the wing-T at high school,
/// the triple option at high school and college.
fn offenses(level: Cal) -> Vec<OffScheme> {
    let mut v = OFFENSES.to_vec();
    if matches!(level, Cal::Nfl | Cal::Other) {
        v.retain(|&o| o != OffScheme::Option);
    }
    if level == Cal::HighSchool {
        v.push(OffScheme::WingT);
    }
    v
}

fn fronts(level: Cal) -> Vec<BaseFront> {
    if matches!(level, Cal::Nfl | Cal::Other) {
        vec![BaseFront::FourThree, BaseFront::ThreeFour]
    } else {
        BaseFront::ALL.to_vec()
    }
}

fn scheme_key(s: OffScheme) -> &'static str {
    ["west_coast", "air_raid", "wide_zone", "power_gap", "spread_option", "wing_t", "option"][s as usize]
}

fn scheme_name(s: OffScheme) -> String {
    afm_engine::text::upper_first(s.name())
}

fn pace_key(p: Pace) -> &'static str {
    ["huddle", "mixed", "no_huddle"][p as usize]
}

/// Your staff's read of how a system fits the roster, in points a game
/// against the average of its kind (`systems::roster_fit`), blurred by the
/// staff's eye the way every read is (a fixed lean per reader and system).
pub(crate) fn fit_reads(w: &World, s: &Seat) -> PerSystem {
    let roster = roster_people(w, s.tr);
    let v = systems::roster_fit(w, &roster);
    let reader = reader_key(w);
    let mut out = [0.0; SLOTS];
    for kind in Kind::ALL {
        let r = kind.common();
        let mean = r.iter().map(|&s| v[s]).sum::<f64>() / r.len() as f64;
        for &slot in kind.slots() {
            let rel = v[slot] - mean;
            let read = match crate::reads::range(50.0 + 10.0 * rel, 4.0, reader, s.t as u32 ^ 0x5F17, 200 + slot) {
                crate::reads::Read::Range(lo, hi) => (lo as f64 + hi as f64) / 2.0,
                crate::reads::Read::NotSeen => 50.0,
            };
            out[slot] = (read - 50.0) / 10.0;
        }
    }
    out
}

/// A fit read in words: 0 poor, 1 thin, 2 good, 3 strong (proposed, not
/// confirmed: a point a game either side of the average is a strong or a
/// poor fit).
pub(crate) fn fit_level(p: f64) -> usize {
    if p >= 0.8 {
        3
    } else if p >= 0.0 {
        2
    } else if p >= -0.8 {
        1
    } else {
        0
    }
}

fn fit_json(p: f64) -> Value {
    let l = fit_level(p);
    json!({ "word": FIT_WORDS[l], "n": l + 1 })
}

/// A coordinator's knowledge in words.
/// "McConnell knows the 3-4 well", or "You know the 3-4 well".
fn knows(name: &str, k: f64, what: &str) -> String {
    let (verb, adv) = match k {
        x if x >= 0.85 => ("know", " inside out"),
        x if x >= 0.7 => ("know", " well"),
        x if x >= 0.5 => ("know", " in part"),
        _ => ("barely know", ""),
    };
    if name == "you" { format!("You {verb} {what}{adv}") } else { format!("{name} {verb}s {what}{adv}") }
}

/// The line under a guideline's name: the play caller's own habit (yours
/// when you call that side), or whether he agreed with yours.
fn own_sub(name: &str, set: bool, agree: bool, own: &str) -> String {
    if name == "you" {
        format!("your own: {own}")
    } else if !set {
        format!("{name}'s own: {own}")
    } else if agree {
        format!("agreed with {name}")
    } else {
        format!("{name}: {own}")
    }
}

/// The common system of a kind a coach knows best, by its place in the
/// kind's list.
pub(super) fn best(know: &PerSystem, kind: Kind) -> usize {
    let v = kind.common().iter().enumerate();
    v.max_by(|a, b| know[*a.1].same_cmp(&know[*b.1])).map_or(0, |x| x.0)
}

/// The offense a coach knows best, by its place in `OFFENSES`: the triple
/// option when he comes from it (nobody hides that), else his best common
/// one in your staff's read.
pub(super) fn best_offense(w: &World, c: Option<usize>, know: &PerSystem) -> usize {
    if c.is_some_and(|c| afm_engine::world::option_staff::from_it(w, c)) { OPTION } else { best(know, Kind::Offense) }
}

/// One game's measure for a guideline: (value 0-1, snaps it counts).
fn measure(key: &str, g: &afm_engine::world::seat::SeatGame, side: usize, pick: &Value) -> Option<f64> {
    let plays = g.stats.plays.iter().filter(|r| !r.nullified && is_snap(r.kind));
    let ours = |r: &&afm_engine::game::PlayRecord| r.offense == side;
    let theirs = |r: &&afm_engine::game::PlayRecord| r.offense != side;
    let share = |n: usize, d: usize| (d >= 6).then_some(n as f64 / d as f64);
    match key {
        "front" => {
            let v: Vec<_> = plays.filter(theirs).filter(|r| r.dpers > 0).collect();
            let nickel = matches!(pick.as_str(), Some("4-2-5" | "3-3-5"));
            let n = v.iter().filter(|r| if nickel { matches!(r.dpers, 2 | 3) } else { r.dpers == 1 }).count();
            share(n, v.len())
        }
        "man" => {
            let v: Vec<_> = plays.filter(theirs).filter(|r| is_pass(r.kind)).collect();
            share(v.iter().filter(|r| r.coverage_man).count(), v.len())
        }
        "pressure" => {
            let v: Vec<_> = plays.filter(theirs).collect();
            share(v.iter().filter(|r| r.blitz).count(), v.len())
        }
        "personnel" => {
            let p = pick.as_str()?;
            let v: Vec<_> = plays.filter(ours).collect();
            share(v.iter().filter(|r| r.personnel == p).count(), v.len())
        }
        "pace" => {
            // Outside the two-minute drills and the hurry-up of a team behind late.
            let v: Vec<_> = plays
                .filter(ours)
                .filter(|r| !(matches!(r.quarter, 2 | 4) && r.clock <= 120.0))
                .filter(|r| !(r.quarter == 4 && r.score[side] < r.score[1 - side]))
                .collect();
            share(v.iter().filter(|r| r.hurry).count(), v.len())
        }
        "run" => {
            let v: Vec<_> = plays.filter(ours).collect();
            share(v.iter().filter(|r| r.kind == PlayType::Run).count(), v.len())
        }
        "stick" => {
            let v: Vec<_> = plays.filter(ours).collect();
            let n = v
                .iter()
                .filter(|r| {
                    matches!(r.call_why, "the opening script" | "on the call sheet" | "a shot play off the call sheet")
                })
                .count();
            share(n, v.len())
        }
        _ => None,
    }
}

/// The level's usual share of snaps in the base package, by the call, as
/// defenses play it since the real table of backs (realism audit item 3,
/// `calling::PACKAGES`; `match_check` with `AFM_DEFENDERS`, seed 1): 16% on
/// world seed 321's NFL clubs, 21% on its FBS teams and 25% in the high
/// school test league. The real NFL is at 23%: the world's offenses line up
/// with three receivers more often. It was 25%, 35% and a half. Proposed,
/// not confirmed.
fn typical_base(level: Cal) -> f64 {
    match level {
        Cal::Nfl | Cal::Other => 0.16,
        Cal::HighSchool => 0.25,
        _ => 0.21,
    }
}

pub(super) fn view(w: &World) -> Reply {
    let s = seat(w)?;
    let is_head = w.seat_head();
    let g = if is_head { w.plans.guide } else { s.team.staff.guide };
    let st = &s.team.staff;
    let g = flexbone_wish(g, st.off_scheme);
    // When a system change goes in: a high school's at summer camp.
    let install_at = if s.level == Cal::HighSchool { "summer camp" } else { "the spring install" };
    let (oc, dc) = plans::callers(w);
    let games = season_games(w, &s);
    let fits = fit_reads(w, &s);
    let roster = roster_people(w, s.tr);
    let count = |f: &dyn Fn(afm_engine::positions::Position) -> bool| {
        roster.iter().filter(|&&i| f(w.people[i].player.position)).count()
    };
    use afm_engine::positions::Position as P;
    let (cbs, ss, lbs, tes, rbs, wrs) = (
        count(&|p| p == P::CB),
        count(&|p| p == P::S),
        count(&|p| p == P::LB),
        count(&|p| p == P::TE),
        count(&|p| p == P::RB),
        count(&|p| p == P::WR),
    );
    // The coordinators' knowledge as your staff reads it (hidden values).
    let know_of = |c: Option<usize>| c.map_or([0.75; SLOTS], |c| super::know_read(w, c, 8.0));
    let oknow = know_of(oc);
    let dknow = know_of(dc);
    let you = |c: Option<usize>| c.is_some_and(|c| w.coaches[c].is_yours());
    let caller_name = |c: Option<usize>, side: &str| match c {
        Some(c) if w.coaches[c].is_yours() => "you".to_string(),
        Some(c) => afm_engine::world::names::surname_of(&w.coaches[c].name).to_string(),
        None => format!("the {side}"),
    };
    let oname = caller_name(oc, "offense");
    let dname = caller_name(dc, "defense");
    let off_label = if you(oc) { "Your call" } else { "OC's call" };
    let def_label = if you(dc) { "Your call".to_string() } else { "DC's call".to_string() };
    let dis = |c: Option<usize>, offense: bool| -> Vec<&'static str> {
        c.filter(|&c| !w.coaches[c].is_yours())
            .map(|c| plans::disagreements(w, c, &g, offense).into_iter().map(|x| x.0).collect())
            .unwrap_or_default()
    };
    let odis = dis(oc, true);
    let ddis = dis(dc, false);
    let firm_text = |want: Option<String>, own: String, f: Firm, who: &str| -> String {
        match want {
            None if who == "you" => format!("Nothing said: you call it as you see it ({own})."),
            Some(t) if who == "you" => format!("You call this side yourself: {t} is yours to keep."),
            None => format!("Nothing said: {who} calls his own game ({own})."),
            Some(t) => match f {
                Firm::Firm => format!(
                    "Firm: \"this is how we play\". He moves most of the way (85%) from his own {own} toward {t}."
                ),
                Firm::Lean => format!("A lean: he moves about halfway (55%) from his own {own} toward {t}."),
                Firm::Theirs => format!("His call: a nudge (15%) from his own {own} toward {t}."),
            },
        }
    };
    let firm_of = |f: Firm, set: bool| if set { f.key() } else { "lean" };
    let games_json = |key: &str, pick: &Value| -> Vec<Value> {
        games
            .iter()
            .rev()
            .take(8)
            .rev()
            .filter_map(|(gm, side)| {
                let v = measure(key, gm, *side, pick)?;
                let (_, name) = opp_of(gm, *side);
                Some(json!({ "o": abbr(name, s.level, *side == 1), "title": name, "v": pct(v) }))
            })
            .collect()
    };
    let avg = |v: &[Value]| -> Option<f64> {
        (!v.is_empty()).then(|| v.iter().filter_map(|x| x["v"].as_f64()).sum::<f64>() / v.len() as f64)
    };
    let mut rows: Vec<Value> = Vec::new();

    // ---- Defense: the base front.
    // The front he knows best, and his own: what went in this season when
    // nothing is said (his pick for the roster), else the one he knows best.
    let best_front = {
        let f = FRONTS[best(&dknow, Kind::Front)];
        if f == afm_engine::game::Front::FourThree { BaseFront::FourThree } else { BaseFront::ThreeFour }
    };
    let own_front = match g.front.to {
        None if st.front == afm_engine::game::Front::FourThree => BaseFront::FourThree,
        None => BaseFront::ThreeFour,
        Some(_) => best_front,
    };
    let front_pick = g.front.to.unwrap_or(if st.front == afm_engine::game::Front::FourThree {
        BaseFront::FourThree
    } else {
        BaseFront::ThreeFour
    });
    let fplace = |b: BaseFront| FRONTS.iter().position(|&x| x == b.front()).unwrap_or(0);
    let fslot = |b: BaseFront| Kind::Front.slot(fplace(b));
    let nickel_fit =
        |b: BaseFront| if b.nickel_base() { 0.3 * ((cbs + ss) as f64 - 9.0).clamp(-3.0, 3.0) } else { 0.0 };
    let front_fit = |b: BaseFront| fits[fslot(b)] + nickel_fit(b);
    {
        let pick = json!(front_pick.name());
        let gj = games_json("front", &pick);
        let k = g.front.pull().map_or(0.0, |x| x.1);
        let base = typical_base(s.level);
        // What the ask does to the share: the play caller leans the odds
        // of five or more backs by it in every situation
        // (`calling::PACKAGE_FRONT_NICKEL`, `PACKAGE_FRONT_BASE`). On the
        // typical staff a nickel base front takes two thirds of the base
        // snaps at full pull, and a 4-3 or 3-4 base adds a third to them
        // (the real table's cells weighed by how often offenses line up
        // with one, two, three and four receivers).
        let expect = if front_pick.nickel_base() { (1.0 - base) + k * 0.67 * base } else { base * (1.0 + 0.33 * k) };
        let installed = if st.front == front_pick.front() { "installed" } else { "not installed" };
        let ov =
            systems::overlap(Kind::Front, fplace(front_pick), FRONTS.iter().position(|&x| x == st.front).unwrap_or(0));
        let agree = !ddis.contains(&"front");
        rows.push(json!({
            "key": "front", "group": "Defense", "name": "Base front",
            "sub": own_sub(&dname, g.front.to.is_some(), agree, own_front.name()),
            "kind": "options",
            "options": fronts(s.level).into_iter().map(|b| json!({ "v": b.name(), "label": b.name(), "own": b == own_front, "fit": FIT_WORDS[fit_level(front_fit(b))] })).collect::<Vec<_>>(),
            "value": g.front.to.map(|b| b.name()),
            "own": own_front.name(),
            "firm": firm_of(g.front.firm, g.front.to.is_some()), "firm_labels": ["Firm", "Lean", def_label],
            "fit": fit_json(front_fit(front_pick)),
            "expect": pct(expect), "unit": format!("in {}", if front_pick.nickel_base() { "nickel" } else { "base" }),
            "season": avg(&gj).map(|x| x.round()), "games": gj, "target": pct(expect), "own_line": Value::Null,
            "measure": if front_pick.nickel_base() { "share of their snaps you played nickel or dime" } else { "share of their snaps you played base" },
            "who": "Defensive coordinator",
            "set_text": match g.front.to { Some(b) => format!("You asked for the {} as the base front ({installed} this season).", b.name()), None if you(dc) => format!("Nothing set: the {} is in this season.", own_front.name()), None => format!("Nothing said: the {} goes in as the staff likes.", own_front.name()) },
            "firm_text": firm_text(g.front.to.map(|b| b.name().to_string()), own_front.name().to_string(), g.front.firm, &dname),
            "kv": [
                { "k": "Your roster · fit", "v": format!("Your staff reads the roster as a {} fit for the {}: {}, {}, {}.", afm_engine::text::lower(FIT_WORDS[fit_level(front_fit(front_pick))]), front_pick.name(), men(cbs, "corner"), men(ss, "safety"), men(lbs, "linebacker")) },
                { "k": "The coordinator's view", "v": if you(dc) { "You call the defense yourself: your guidelines are yours to keep.".to_string() } else if g.front.to.is_none() { if own_front == best_front { format!("Nothing asked of him: the {} is his own, and the front he knows best.", own_front.name()) } else { format!("Nothing asked of him: he put in the {} for this roster, though he knows the {} best.", own_front.name(), best_front.name()) } } else if agree { format!("Agrees: {dname} knows the {} best.", best_front.name()) } else { format!("He'd rather not: {dname} knows the {} best.", best_front.name()) } },
                { "k": "How well it gets called", "v": format!("{}.", knows(&dname, dknow[fslot(front_pick)], &format!("the {}", front_pick.name()))) },
                { "k": "If you change it", "v": if (ov - 1.0).abs() < 1e-9 { "No new learning: the same front, more or less nickel.".to_string() } else { format!("About {:.0}% of the front's calls carry over; the rest goes in at {install_at} and is new learning for the line and the linebackers.", 100.0 * ov) } },
                { "k": "Elsewhere it shows", "v": "The depth chart's packages, recruiting and the draft board's fit reads for the front seven." },
            ],
        }));
    }

    // ---- Defense: coverage, man share.
    {
        let own = guide::habit_man(st.shell);
        let want = g.man.to;
        let k = g.man.pull().map_or(0.0, |x| x.1);
        let expect = want.map_or(own, |t| guide::expected(own, t, k));
        let near = (0..4)
            .min_by(|&a, &b| {
                (guide::habit_man(SHELLS[a]) - expect).abs().same_cmp(&(guide::habit_man(SHELLS[b]) - expect).abs())
            })
            .unwrap_or(0);
        let gj = games_json("man", &Value::Null);
        let agree = !ddis.contains(&"man");
        let dbest = best(&dknow, Kind::Shell);
        rows.push(json!({
            "key": "man", "group": "Defense", "name": "Coverage",
            "sub": own_sub(&dname, want.is_some(), agree, &format!("{:.0}% man", 100.0 * own)),
            "kind": "track", "min": 0, "max": 100, "step": 5, "label_lo": "zone", "label_hi": "man",
            "value": want.map(pct), "own": pct(own),
            "firm": firm_of(g.man.firm, want.is_some()), "firm_labels": ["Firm", "Lean", def_label],
            "fit": fit_json(fits[7 + near]),
            "expect": pct(expect), "unit": "% man",
            "season": avg(&gj).map(|x| x.round()), "games": gj, "target": pct(expect), "own_line": pct(own),
            "measure": "man coverage on their throws",
            "who": "Defensive coordinator",
            "set_text": match want { Some(t) => format!("You asked for man coverage on {:.0}% of their throws.", 100.0 * t), None => "Nothing said: the coverage mix is the coordinator's.".to_string() },
            "firm_text": firm_text(want.map(|t| format!("{:.0}%", 100.0 * t)), format!("{:.0}%", 100.0 * own), g.man.firm, &dname),
            "kv": [
                { "k": "Your roster · fit", "v": format!("At about {:.0}% man the secondary plays mostly {}: your staff reads the roster as a {} fit for it ({}, {}).", 100.0 * expect, SHELL_NAMES[near], afm_engine::text::lower(FIT_WORDS[fit_level(fits[7 + near])]), men(cbs, "corner"), men(ss, "safety")) },
                { "k": "The coordinator's view", "v": if you(dc) { "You call the defense yourself.".to_string() } else if g.man.to.is_none() { format!("Nothing asked of him: he knows {} best.", SHELL_NAMES[dbest]) } else if agree { format!("Agrees: close to the {} he knows best.", SHELL_NAMES[dbest]) } else { format!("He'd rather not: {dname} knows {} best.", SHELL_NAMES[dbest]) } },
                { "k": "How well it gets called", "v": if you(dc) { format!("{}.", knows(&dname, dknow[7 + near], SHELL_NAMES[near])) } else { format!("{}; a coordinator moved off his own coverages calls them as well as he knows them.", knows(&dname, dknow[7 + near], SHELL_NAMES[near])) } },
                { "k": "If you change it", "v": "No install of its own: the same coverages, called more or less often. A big move pulls next spring's install toward the family that plays it." },
                { "k": "Elsewhere it shows", "v": "Recruiting and the draft board grade corners for press-man or zone against it; game day's answers start from it." },
            ],
        }));
    }

    // ---- Defense: pressure.
    {
        let own = guide::habit_pressure(st.defense.aggressiveness);
        let want = g.pressure.to;
        let k = g.pressure.pull().map_or(0.0, |x| x.1);
        let expect = want.map_or(own, |t| guide::expected(own, t, k));
        let gj = games_json("pressure", &Value::Null);
        let agree = !ddis.contains(&"pressure");
        let edges = count(&|p| p == P::EDGE);
        rows.push(json!({
            "key": "pressure", "group": "Defense", "name": "Pressure",
            "sub": own_sub(&dname, want.is_some(), agree, &format!("{:.0}%", 100.0 * own)),
            "kind": "track", "min": 0, "max": 60, "step": 5, "label_lo": "four", "label_hi": "five or more",
            "value": want.map(pct), "own": pct(own),
            "firm": firm_of(g.pressure.firm, want.is_some()), "firm_labels": ["Firm", "Lean", def_label],
            "fit": fit_json(fits[7 + 2] * if expect > own { 1.0 } else { 0.5 }),
            "expect": pct(expect), "unit": "% 5+ rush",
            "season": avg(&gj).map(|x| x.round()), "games": gj, "target": pct(expect), "own_line": pct(own),
            "measure": "snaps with five or more rushers",
            "who": "Defensive coordinator",
            "set_text": match want { Some(t) => format!("You asked for five or more rushers on {:.0}% of snaps.", 100.0 * t), None => "Nothing said: the pressure is the coordinator's.".to_string() },
            "firm_text": firm_text(want.map(|t| format!("{:.0}%", 100.0 * t)), format!("{:.0}%", 100.0 * own), g.pressure.firm, &dname),
            "kv": [
                { "k": "Your roster · fit", "v": format!("Pressure leans on the corners behind it: your staff reads man and pressure as a {} fit ({}, {}).", afm_engine::text::lower(FIT_WORDS[fit_level(fits[9])]), men(cbs, "corner"), men(edges, "edge rusher")) },
                { "k": "The coordinator's view", "v": if you(dc) { "You call the defense yourself.".to_string() } else if g.pressure.to.is_none() { "Nothing asked of him: he sends what his nature brings.".to_string() } else if agree { "Agrees: about what his nature brings.".to_string() } else { format!("He'd rather not: {dname} sends {:.0}% on his own.", 100.0 * own) } },
                { "k": "How well it gets called", "v": format!("{}.", knows(&dname, dknow[9], "man and pressure")) },
                { "k": "If you change it", "v": "No new learning: the same pressures, sent more or less often." },
                { "k": "Elsewhere it shows", "v": "The 5+ rush on game day's answers to each personnel group starts here." },
            ],
        }));
    }

    // ---- Offense: the system.
    {
        let best_o = OFFENSES[best_offense(w, oc, &oknow)];
        let own_o = if g.system.to.is_none() && OFFENSES.contains(&st.off_scheme) { st.off_scheme } else { best_o };
        let pick = g.system.to.unwrap_or(st.off_scheme);
        let place = |o: OffScheme| OFFENSES.iter().position(|&x| x == o).unwrap_or(3);
        let slot = |o: OffScheme| Kind::Offense.slot(place(o));
        let ofit = |o: OffScheme| if o == OffScheme::WingT { fits[3] - 0.2 } else { fits[slot(o)] };
        let ov = systems::overlap(Kind::Offense, place(pick), place(st.off_scheme));
        let agree = !odis.contains(&"system");
        let spring = match (g.system.to, g.system.firm) {
            _ if you(oc) => "your call",
            (None, _) => "his call",
            (Some(_), Firm::Firm) => "goes in",
            (Some(_), Firm::Lean) => "likely",
            (Some(_), Firm::Theirs) => "his call",
        };
        let how = {
            let k = if pick == OffScheme::WingT { oknow[3] * 0.75 } else { oknow[slot(pick)] };
            let line = knows(&oname, k, &format!("the {}", scheme_name(pick)));
            if you(oc) {
                format!("{line}.")
            } else {
                format!("{line}; asked to call what he knows less, he calls it as well as he knows it.")
            }
        };
        rows.push(json!({
            "key": "system", "group": "Offense", "name": "System",
            "sub": own_sub(&oname, g.system.to.is_some(), agree, &scheme_name(own_o)),
            "kind": "options",
            "options": offenses(s.level).into_iter().map(|o| json!({ "v": scheme_key(o), "label": scheme_name(o), "own": o == own_o, "fit": FIT_WORDS[fit_level(ofit(o))] })).collect::<Vec<_>>(),
            "value": g.system.to.map(scheme_key), "own": scheme_key(own_o),
            "firm": firm_of(g.system.firm, g.system.to.is_some()), "firm_labels": ["Firm", "Lean", off_label],
            "fit": fit_json(ofit(pick)),
            "expect": spring, "unit": "next spring",
            "season": Value::Null, "games": [], "target": Value::Null, "own_line": Value::Null,
            "measure": format!("the system goes in each spring: {} this season", scheme_name(st.off_scheme)),
            "who": "Offensive coordinator",
            "set_text": match g.system.to { Some(o) => format!("You asked for the {} offense. This season's install: {}.", scheme_name(o), scheme_name(st.off_scheme)), None => format!("Nothing said: {} is installed.", scheme_name(st.off_scheme)) },
            "firm_text": firm_text(g.system.to.map(scheme_name), scheme_name(own_o), g.system.firm, &oname),
            "kv": [
                { "k": "Your roster · fit", "v": format!("Your staff reads the roster as a {} fit for the {} ({}, {}, {}).", afm_engine::text::lower(FIT_WORDS[fit_level(ofit(pick))]), scheme_name(pick), men(wrs, "receiver"), men(tes, "tight end"), men(rbs, "back")) },
                { "k": "The coordinator's view", "v": if you(oc) { "You call the offense yourself.".to_string() } else if g.system.to.is_none() { if own_o == best_o { format!("Nothing asked of him: the {} is his own, and the system he knows best.", scheme_name(own_o)) } else { format!("Nothing asked of him: he put in the {} for this roster, though he knows the {} best.", scheme_name(own_o), scheme_name(best_o)) } } else if agree { format!("Agrees: {oname} knows the {} best.", scheme_name(best_o)) } else { format!("He'd rather not: {oname} knows the {} best.", scheme_name(best_o)) } },
                { "k": "How well it gets called", "v": how },
                { "k": "If you change it", "v": if (ov - 1.0).abs() < 1e-9 { "Nothing to learn: it's the system in now.".to_string() } else { format!("About {:.0}% of the playbook carries over from the {}; the rest is new learning at {install_at}, and the call sheet thins until it goes in.", 100.0 * ov, scheme_name(st.off_scheme)) } },
                { "k": "Elsewhere it shows", "v": format!("The install at {install_at}, the call sheet's plays, recruiting's quarterback and receiver fit.") },
            ],
        }));
    }

    // ---- Offense: personnel.
    {
        let season_share = |p: Personnel| -> Option<f64> {
            let (mut n, mut d) = (0usize, 0usize);
            for (gm, side) in &games {
                for r in gm.stats.plays.iter().filter(|r| r.offense == *side && !r.nullified && is_snap(r.kind)) {
                    d += 1;
                    if r.personnel == p.name() {
                        n += 1;
                    }
                }
            }
            (d >= 60).then_some(n as f64 / d as f64)
        };
        let groups = personnel_groups(st.off_scheme == OffScheme::Option || g.system.to == Some(OffScheme::Option));
        let own_p = groups
            .iter()
            .copied()
            .max_by(|a, b| season_share(*a).unwrap_or(0.0).same_cmp(&season_share(*b).unwrap_or(0.0)))
            .filter(|p| season_share(*p).is_some())
            .unwrap_or(afm_engine::game::groups::base_group(
                st.off_scheme,
                match s.level {
                    Cal::Nfl | Cal::Other => PlayerLevel::NFL,
                    Cal::HighSchool => PlayerLevel::HS,
                    _ => PlayerLevel::FBS,
                },
            ));
        let pick = g.personnel.to.unwrap_or(own_p);
        let own_share = season_share(pick).unwrap_or(if pick == own_p { 0.55 } else { 0.15 });
        let k = g.personnel.pull().map_or(0.0, |x| x.1);
        // The guideline leans every normal down's call toward its group (85%
        // of snaps; short yardage and the hurry-up keep their own): firmness
        // k adds k times the scheme's table to it (`calling::Groups::of`,
        // lane SF2), closing k / (1 + k) of the gap before the group fits
        // the call.
        let expect = own_share + 0.85 * k * (1.0 - own_share) / (1.0 + k);
        let pfit = |p: Personnel| match p {
            Personnel::P10 => fits[1] + 0.2 * (wrs as f64 - 7.0).clamp(-2.0, 2.0),
            Personnel::P12 => fits[2] + 0.3 * (tes as f64 - 3.0).clamp(-2.0, 2.0),
            Personnel::Flex => fits[OPTION_SLOT],
            Personnel::P21 => fits[3] + 0.3 * (rbs as f64 - 4.0).clamp(-2.0, 2.0),
            _ => fits[0],
        };
        let gj = games_json("personnel", &json!(pick.name()));
        rows.push(json!({
            "key": "personnel", "group": "Offense", "name": "Personnel",
            "sub": own_sub(&oname, g.personnel.to.is_some(), pick == own_p, own_p.name()),
            "kind": "options",
            "options": groups.iter().map(|&p| json!({ "v": p.name(), "label": p.name(), "own": p == own_p, "fit": FIT_WORDS[fit_level(pfit(p))] })).collect::<Vec<_>>(),
            "value": g.personnel.to.map(|p| p.name()), "own": own_p.name(),
            "firm": firm_of(g.personnel.firm, g.personnel.to.is_some()), "firm_labels": ["Firm", "Lean", off_label],
            "fit": fit_json(pfit(pick)),
            "expect": pct(expect), "unit": format!("in {}", pick.name()),
            "season": avg(&gj).map(|x| x.round()), "games": gj, "target": pct(expect), "own_line": Value::Null,
            "measure": format!("snaps in {} personnel", pick.name()),
            "who": "Offensive coordinator",
            "set_text": match g.personnel.to { Some(p) => format!("You asked for {} personnel as the base group.", p.name()), None => "Nothing said: the groups are the coordinator's.".to_string() },
            "firm_text": firm_text(g.personnel.to.map(|p| p.name().to_string()), own_p.name().to_string(), g.personnel.firm, &oname),
            "kv": [
                { "k": "Your roster · fit", "v": format!("{}, {}, {}: your staff reads {} personnel as a {} fit.", men(wrs, "receiver"), men(tes, "tight end"), men(rbs, "back"), pick.name(), afm_engine::text::lower(FIT_WORDS[fit_level(pfit(pick))])) },
                { "k": "The coordinator's view", "v": if you(oc) { "You call the offense yourself.".to_string() } else if g.personnel.to.is_none() { format!("Nothing asked of him: {} is his base group.", own_p.name()) } else if pick == own_p { "Agrees: it's his base group.".to_string() } else { format!("He'd rather stay in {}, his base group.", own_p.name()) } },
                { "k": "How well it gets called", "v": "Short yardage and the hurry-up keep their own groups. On the other downs the guideline leans every call toward it, and the group still fits the call: more of the runs and play action, fewer of the straight drops." },
                { "k": "If you change it", "v": "No new calls: the same plays from a different group, and the depth chart's next man up gets the snaps." },
                { "k": "Elsewhere it shows", "v": "The depth chart's jumbo and goal line packages, and recruiting's tight end and fullback needs." },
            ],
        }));
    }

    // ---- Offense: tempo.
    {
        let at_college = s.level == Cal::College;
        let own = guide::habit_pace(at_college, st.off_scheme, st.tempo, w.year);
        // The tempo nearest his own.
        let far = |p: Pace| (p.share(at_college) - own).abs();
        let own_p = Pace::ALL.into_iter().min_by(|&a, &b| far(a).same_cmp(&far(b))).unwrap_or(Pace::Huddle);
        let k = g.pace.pull().map_or(0.0, |x| x.1);
        let expect = g.pace.to.map_or(own, |p| guide::expected(own, p.share(at_college), k));
        let gj = games_json("pace", &Value::Null);
        let agree = !odis.contains(&"pace");
        rows.push(json!({
            "key": "pace", "group": "Offense", "name": "Tempo",
            "sub": own_sub(&oname, g.pace.to.is_some(), agree, &format!("{:.0}% no-huddle", 100.0 * own)),
            "kind": "options",
            "options": Pace::ALL.iter().map(|&p| json!({ "v": pace_key(p), "label": p.name(), "own": p == own_p, "fit": Value::Null })).collect::<Vec<_>>(),
            "value": g.pace.to.map(pace_key), "own": pace_key(own_p), "own_share": own,
            "shares": Pace::ALL.iter().map(|p| p.share(at_college)).collect::<Vec<_>>(),
            "firm": firm_of(g.pace.firm, g.pace.to.is_some()), "firm_labels": ["Firm", "Lean", off_label],
            "fit": fit_json(if g.pace.to == Some(Pace::NoHuddle) { (fits[1] + fits[4]) / 2.0 } else { fits[Kind::Offense.slot(OFFENSES.iter().position(|&o| o == st.off_scheme).unwrap_or(0))] }),
            "expect": pct(expect), "unit": "% no-huddle",
            "season": avg(&gj).map(|x| x.round()), "games": gj, "target": pct(expect), "own_line": pct(own),
            "measure": "no-huddle snaps outside the two-minute drill",
            "who": "Offensive coordinator",
            "set_text": match g.pace.to { Some(p) => format!("You asked for {} tempo.", afm_engine::text::lower(p.name())), None => "Nothing said: the tempo is the system's.".to_string() },
            "firm_text": firm_text(g.pace.to.map(|p| format!("{:.0}% no-huddle", 100.0 * p.share(at_college))), format!("{:.0}%", 100.0 * own), g.pace.firm, &oname),
            "kv": [
                { "k": "Your roster · fit", "v": "No-huddle leans on the line's legs and the quarterback's grasp: the conditioning in your practice week carries it." },
                { "k": "The coordinator's view", "v": if you(oc) { "You call the offense yourself.".to_string() } else if g.pace.to.is_none() { "Nothing asked of him: his system plays at its own pace.".to_string() } else if agree { "Agrees.".to_string() } else { "He'd rather huddle: his system plays at its own pace.".to_string() } },
                { "k": "How well it gets called", "v": "Without a huddle the defense can't substitute or disguise as much; your own players tire faster too." },
                { "k": "If you change it", "v": "No new calls; game day's tempo rule can still change it for one game." },
                { "k": "Elsewhere it shows", "v": "Game day's tempo rule and the practice week's conditioning." },
            ],
        }));
    }

    // ---- Offense: run or pass.
    {
        // The league's book leans too (the other leagues throw more or less
        // than the NFL's habits say).
        let lean = plans::book_lean(w);
        let own = 1.0
            - (guide::habit_pass(
                afm_engine::world::guide::calls_of(s.level),
                st.off_scheme,
                st.offense.aggressiveness,
            ) + lean)
                .clamp(0.05, 0.95);
        let want = g.run.to;
        let k = g.run.pull().map_or(0.0, |x| x.1);
        let expect = want.map_or(own, |t| guide::expected(own, t, k));
        let gj = games_json("run", &Value::Null);
        let agree = !odis.contains(&"run");
        let option = st.off_scheme == OffScheme::Option;
        let runfit = match expect >= own {
            true if option => fits[OPTION_SLOT],
            true => (fits[2] + fits[3]) / 2.0,
            false => (fits[0] + fits[1]) / 2.0,
        };
        rows.push(json!({
            "key": "run", "group": "Offense", "name": "Run or pass",
            "sub": own_sub(&oname, want.is_some(), agree, &format!("{:.0}% runs", 100.0 * own)),
            "kind": "track", "min": 20, "max": if option { 90 } else { 80 }, "step": 5, "label_lo": "throw", "label_hi": "run",
            "value": want.map(pct), "own": pct(own),
            "firm": firm_of(g.run.firm, want.is_some()), "firm_labels": ["Firm", "Lean", off_label],
            "fit": fit_json(runfit),
            "expect": pct(expect), "unit": "% runs",
            "season": avg(&gj).map(|x| x.round()), "games": gj, "target": pct(expect), "own_line": pct(own),
            "measure": "runs of your snaps (sacks and scrambles count as throws)",
            "who": "Offensive coordinator",
            "set_text": match want { Some(t) => format!("You asked for runs on {:.0}% of snaps.", 100.0 * t), None => "Nothing said: the mix is the coordinator's.".to_string() },
            "firm_text": firm_text(want.map(|t| format!("{:.0}%", 100.0 * t)), format!("{:.0}%", 100.0 * own), g.run.firm, &oname),
            "kv": [
                { "k": "Your roster · fit", "v": format!("Your staff reads the roster as a {} fit for {}.", afm_engine::text::lower(FIT_WORDS[fit_level(runfit)]), if expect >= own { "running more" } else { "throwing more" }) },
                { "k": "The coordinator's view", "v": if you(oc) { "You call the offense yourself.".to_string() } else if want.is_none() { "Nothing asked of him: he calls his own mix.".to_string() } else if agree { "Agrees: about his own mix.".to_string() } else { format!("He'd rather run {:.0}%.", 100.0 * own) } },
                { "k": "How well it gets called", "v": "On every down the down, the distance and the score still rule: a third and long is a throw whatever the guideline." },
                { "k": "If you change it", "v": "No new learning: the same plays, called in a different mix." },
                { "k": "Elsewhere it shows", "v": "The call sheet's boxes and the self-scout's tells." },
            ],
        }));
    }

    // ---- Program: stick to the card.
    {
        let own = guide::habit_stick(st.offense.creativity);
        let want = g.stick.to;
        let k = g.stick.pull().map_or(0.0, |x| x.1);
        let expect = want.map_or(own, |t| guide::expected(own, t, k));
        let gj = games_json("stick", &Value::Null);
        let fams = plans::sheet_families(w);
        let grasp = plans::unit_grasp(&s.team, s.level, 0, &fams);
        let gl = if grasp >= 0.85 {
            3.0
        } else if grasp >= 0.75 {
            0.5
        } else if grasp >= 0.65 {
            -0.5
        } else {
            -1.5
        };
        rows.push(json!({
            "key": "stick", "group": "Program", "name": "Stick to the card",
            "sub": if want.is_none() { format!("the play callers' own: {:.0}%", 100.0 * own) } else { "both play callers".to_string() },
            "kind": "track", "min": 40, "max": 100, "step": 5, "label_lo": "feel", "label_hi": "the card",
            "value": want.map(pct), "own": pct(own),
            "firm": firm_of(g.stick.firm, want.is_some()), "firm_labels": ["Firm", "Lean", "Their call"],
            "fit": fit_json(gl),
            "expect": pct(expect), "unit": "% from the card",
            "season": avg(&gj).map(|x| x.round()), "games": gj, "target": pct(expect), "own_line": pct(own),
            "measure": "your snaps called off the call sheet and the script",
            "who": "Both play callers",
            "set_text": match want { Some(t) => format!("You asked for {:.0}% of calls from the card when a card play fits.", 100.0 * t), None => "Nothing said: each play caller sticks to it as he likes.".to_string() },
            "firm_text": firm_text(want.map(|t| format!("{:.0}%", 100.0 * t)), format!("{:.0}%", 100.0 * own), g.stick.firm, "each play caller"),
            "kv": [
                { "k": "Your roster · fit", "v": format!("The offense knows about {:.0}% of this week's card: the more they know it, the more the card pays.", 100.0 * grasp) },
                { "k": "The coordinators' view", "v": "A creative play caller goes off the card more; a firm guideline keeps him on it." },
                { "k": "How well it gets called", "v": "Off the card, a call is the play caller's own read: less practiced this week." },
                { "k": "If you change it", "v": "No new learning." },
                { "k": "Elsewhere it shows", "v": "The call sheet: what your coordinators draft is what gets called." },
            ],
        }));
    }

    // ---- The coordinators.
    let mut coords: Vec<Value> = Vec::new();
    let mut seen: Vec<usize> = Vec::new();
    // A coordinator's seat that stands empty (his head coach is still
    // searching, or the men hired since the season left when you started):
    // the plays are the head coach's until it is filled, whatever you set for
    // your own calls, and the page says so instead of showing only you.
    let (seat_oc, seat_dc) = plans::coordinators(w);
    for (c, offense) in [(oc, true), (dc, false)] {
        let Some(c) = c else { continue };
        if (if offense { seat_oc } else { seat_dc }).is_none() && is_head {
            let (word, side) = if offense { ("Offensive", "offense") } else { ("Defensive", "defense") };
            coords.push(json!({
                "id": Value::Null, "name": format!("No {} coordinator", side), "plain": format!("No {side} coordinator"),
                "mood": "open seat", "warn": true, "role": format!("{word} coordinator"),
                "agree": 0, "of": 0, "knows": format!("Nobody calls the {side} but you"),
                "line": format!("You call the {side} until you hire a coordinator: your guidelines on it are yours to keep."),
                "side": side, "yours": true, "open": true,
            }));
            continue;
        }
        let both = oc == dc && seat_oc.is_some() && seat_dc.is_some();
        if both && seen.contains(&c) {
            continue;
        }
        seen.push(c);
        let co = &w.coaches[c];
        let keys: &[&str] = if both {
            &["front", "man", "pressure", "system", "personnel", "pace", "run"]
        } else if offense {
            &["system", "personnel", "pace", "run"]
        } else {
            &["front", "man", "pressure"]
        };
        let set = keys
            .iter()
            .filter(|k| match **k {
                "front" => g.front.to.is_some(),
                "man" => g.man.to.is_some(),
                "pressure" => g.pressure.to.is_some(),
                "system" => g.system.to.is_some(),
                "personnel" => g.personnel.to.is_some(),
                "pace" => g.pace.to.is_some(),
                _ => g.run.to.is_some(),
            })
            .count();
        let mut against: Vec<(&str, Firm)> = Vec::new();
        if !co.is_yours() {
            if both || offense {
                against.extend(plans::disagreements(w, c, &g, true));
            }
            if both || !offense {
                against.extend(plans::disagreements(w, c, &g, false));
            }
        }
        let firm_n = against.iter().filter(|x| x.1 == Firm::Firm).count();
        let talked = w.plans.talks.iter().filter(|t| t.0 == c).map(|t| t.1).max();
        let talked_recent = talked.is_some_and(|d| w.today.0 - d.0 <= 31);
        // Your staff's read of what he knows best (never his true numbers).
        let know = super::know_read(w, c, 8.0);
        let knows = if both {
            format!(
                "Knows the {} and {} best",
                scheme_name(OFFENSES[best_offense(w, Some(c), &know)]),
                SHELL_NAMES[best(&know, Kind::Shell)]
            )
        } else if offense {
            let b = best_offense(w, Some(c), &know);
            let how = match know[Kind::Offense.slot(b)] {
                x if x >= 0.85 => "inside out",
                x if x >= 0.7 => "well",
                _ => "in part",
            };
            format!("Knows the {} best, {how}", scheme_name(OFFENSES[b]))
        } else {
            let f = best(&know, Kind::Front);
            let sh = best(&know, Kind::Shell);
            format!("Knows the {} and {} best", if f == 0 { "4-3" } else { "3-4" }, SHELL_NAMES[sh])
        };
        let trust = w.folk.mine.trust_of(coach_key(c)).unwrap_or(0.5);
        let (mood, warn) = if co.is_yours() {
            ("you call it".to_string(), false)
        } else if firm_n > 0 && !talked_recent {
            ("wants a talk".to_string(), true)
        } else if trust < 0.35 {
            ("frustrated".to_string(), true)
        } else {
            ("fine with them".to_string(), false)
        };
        let role = if co.is_yours() {
            if both {
                "You call both sides".to_string()
            } else if offense {
                "You call the offense".to_string()
            } else {
                "You call the defense".to_string()
            }
        } else if both {
            "Calls both sides".to_string()
        } else if offense {
            "Offensive coordinator".to_string()
        } else {
            "Defensive coordinator".to_string()
        };
        let line = if co.is_yours() {
            "Your guidelines on your own side are yours to keep.".to_string()
        } else if firm_n > 0 {
            match talked.filter(|_| talked_recent) {
                Some(d) => format!("{firm_n} firm against his views · talked through {}", date_text(d)),
                None => format!("{firm_n} firm against his views: his trust slips each month"),
            }
        } else if !against.is_empty() {
            format!("{} against his views, none firm", against.len())
        } else {
            "No guideline against his views".to_string()
        };
        coords.push(json!({
            "id": c, "name": coach_link(w, c), "plain": co.name, "mood": mood, "warn": warn, "role": role,
            "agree": set.saturating_sub(against.len()), "of": set, "knows": knows, "line": line,
            "side": if both { "both" } else if offense { "offense" } else { "defense" },
            "yours": co.is_yours(),
        }));
    }

    Ok(json!({
        "team": team_brief(w, s.tr),
        "level": lvl(s.level),
        "head": is_head,
        "set": w.plans.guide_set.map(date_text),
        "season": season_words(w, &s),
        "games": games.len(),
        "rows": rows,
        "coords": coords,
        "pulls": { "firm": Firm::Firm.pull(), "lean": Firm::Lean.pull(), "theirs": Firm::Theirs.pull() },
    }))
}

fn firm_arg(v: &Value) -> Firm {
    v.as_str().and_then(Firm::from_key).unwrap_or(Firm::Lean)
}

fn share_arg(v: &Value, lo: f64, hi: f64) -> Result<Option<f64>, String> {
    if v.is_null() {
        return Ok(None);
    }
    let x = v.as_f64().ok_or("Give a share from 0 to 100.")?;
    Ok(Some((x / 100.0).clamp(lo, hi)))
}

/// One guideline change: key, to (None clears it) and firmness.
fn apply_one(g: &mut Guidelines, c: &Value) -> Result<(), String> {
    let key = c.get("key").and_then(Value::as_str).ok_or("Missing key.")?;
    let to = c.get("to").cloned().unwrap_or(Value::Null);
    let firm_given = c.get("firm").filter(|v| !v.is_null());
    macro_rules! upd {
        ($f:ident, $val:expr) => {{
            let firm = firm_given.map(firm_arg).unwrap_or(g.$f.firm);
            if c.get("to").is_some() {
                g.$f = match $val {
                    Some(x) => Want::new(x, firm),
                    None => Want::default(),
                };
            } else {
                g.$f.firm = firm;
            }
        }};
    }
    match key {
        "front" => upd!(front, to.as_str().and_then(|s| BaseFront::ALL.into_iter().find(|b| b.name() == s))),
        "man" => upd!(man, share_arg(&to, 0.0, 1.0)?),
        "pressure" => upd!(pressure, share_arg(&to, 0.0, 0.6)?),
        "system" => upd!(
            system,
            to.as_str().and_then(|s| [
                OffScheme::WestCoast,
                OffScheme::AirRaid,
                OffScheme::WideZone,
                OffScheme::PowerGap,
                OffScheme::SpreadOption,
                OffScheme::WingT,
                OffScheme::Option
            ]
            .into_iter()
            .find(|&o| scheme_key(o) == s))
        ),
        "personnel" => {
            upd!(personnel, to.as_str().and_then(|s| personnel_groups(true).into_iter().find(|p| p.name() == s)))
        }
        "pace" => upd!(pace, to.as_str().and_then(|s| Pace::ALL.into_iter().find(|&p| pace_key(p) == s))),
        "run" => upd!(run, share_arg(&to, 0.2, 0.9)?),
        "stick" => upd!(stick, share_arg(&to, 0.4, 1.0)?),
        _ => return Err(format!("No guideline called {key}.")),
    }
    Ok(())
}

/// Set guidelines: one `{key, to, firm}` or `{changes: [...]}`. Only the
/// head coach; the wing-T only at high school; the triple option, the
/// 4-2-5 and the 3-3-5 not in the NFL.
pub(super) fn set(w: &mut World, args: &Value) -> Result<(), String> {
    head(w)?;
    let level = w.seat_team().map(|x| x.0).ok_or("You have no team.")?;
    // A guideline this level can't hold (a save from before a job change)
    // is dropped, not kept in the way of every other change.
    let mut g = afm_engine::world::guide::fit_level(w.plans.guide, level);
    match args.get("changes").and_then(Value::as_array) {
        Some(list) => {
            for c in list {
                apply_one(&mut g, c)?;
            }
        }
        None => apply_one(&mut g, args)?,
    }
    if level != Cal::HighSchool && g.system.to == Some(OffScheme::WingT) {
        return Err("The wing-T is a high school offense: no college or NFL staff installs it.".into());
    }
    if matches!(level, Cal::Nfl | Cal::Other) && g.system.to == Some(OffScheme::Option) {
        return Err("No pro staff runs the triple option.".into());
    }
    if g.personnel.to == Some(Personnel::Flex) {
        g = flexbone_wish(g, seat(w)?.team.staff.off_scheme);
    }
    if matches!(level, Cal::Nfl | Cal::Other) && g.front.to.is_some_and(|b| b.nickel_base()) {
        return Err("NFL staffs list a 4-3 or a 3-4 base; nickel is a package for the depth chart.".into());
    }
    if g != w.plans.guide {
        w.plans.guide = g;
        w.plans.guide_set = Some(w.today);
        w.refresh_seat_team();
    }
    Ok(())
}

/// Talk the identity through with the coordinators: for a month a firm
/// guideline against their views costs a little less trust.
pub(super) fn talk(w: &mut World) -> Result<(), String> {
    head(w)?;
    let (oc, dc) = plans::callers(w);
    let today = w.today;
    let mut n = 0;
    for c in [oc, dc].into_iter().flatten() {
        if w.coaches[c].is_yours() {
            continue;
        }
        w.plans.talks.retain(|t| t.0 != c);
        w.plans.talks.push((c, today));
        n += 1;
    }
    if n == 0 {
        return Err("You call it yourself: there's nobody to talk it through with.".into());
    }
    Ok(())
}

/// A count of players: "1 corner", "3 safeties".
fn men(n: usize, one: &str) -> String {
    format!("{n} {}", afm_engine::world::folk::noun(n, one))
}
