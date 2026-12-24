//! The world's cases (infractions lane IS3, `docs/design/infractions.md`
//! IN14): the Data section's Infractions page. Every case out in the open
//! by year, level, school and penalty: the NCAA's, the Commission's and the
//! courts' at the colleges, the state associations' rulings and the NFL
//! league office's.
//!
//! - `infractions_world {level, division, state, year, rule, penalty,
//!   running}`: the level's cases that meet the filters, newest first, the
//!   count of them by year (every filter but the year), and at the colleges
//!   the notices of allegations still on their way to a decision.
//!
//! Every seat sees the same: only what is public (`case_page::public`). A
//! college case is from its notice of allegations; an investigation, one
//! closed with nothing proven, a Level III letter and the Commission's
//! warning letter stay the school's own. A state association's and the
//! league office's inquiries are private until they rule. Who told by name,
//! what a man said and how firm a charge is are the school's record (the
//! case page's), never here.

use std::collections::BTreeMap;

use afm_engine::calendar::infractions::{self as book, Body};
use afm_engine::calendar::{Date, iso, short_text_year};
use afm_engine::text::{lower_first, upper_first};
use afm_engine::world::World;
use afm_engine::world::data::Division;
use afm_engine::world::folk::facts::state_name;
use afm_engine::world::folk::person;
use afm_engine::world::infractions::case::{self, Stage};
use afm_engine::world::infractions::{self as inf, Case, Forum, Org, Party, Penalty, association, league, yours};
use afm_engine::world::marks::Tier;
use serde_json::{Value, json};

use super::case_page::{self, public};
use crate::lane_core::links;
use crate::lane_data;
use crate::views::{self, TeamRef};

/// The most rows the page draws at once; the year and state narrow it.
const SHOWN: usize = 400;

pub(crate) fn view(w: &World, args: &Value) -> Value {
    let tier = lane_data::tier_arg(w, args);
    let text = |k: &str| args.get(k).and_then(Value::as_str).filter(|s| !s.is_empty());
    let all = |k: &str| text(k) == Some("all");
    let division = (tier == Tier::College && !all("division")).then(|| lane_data::division_arg(w, args));
    // A high school page opens on your own state; from any other seat on
    // every state.
    let own_state = matches!(views::mine(w), Some(TeamRef::HighSchool(_)));
    let state = (tier == Tier::Hs && !all("state") && (own_state || text("state").is_some()))
        .then(|| lane_data::state_arg(w, args));
    let year = args.get("year").and_then(Value::as_i64).map(|y| y as i32).filter(|&y| y > 0);
    let (rule, penalty) = (text("rule"), text("penalty"));
    let running = args.get("running").and_then(Value::as_bool).unwrap_or(false);

    // The level's public cases, and what the menus can ask of them.
    let place: Vec<(u32, &Case)> = (0u32..)
        .zip(&w.infractions.cases)
        .filter(|(_, c)| public(c) && tier_of(c.at) == tier)
        .filter(|(_, c)| match c.at {
            Org::Program(j) => division.is_none_or(|d| lane_data::season_place(w, j, year_of(c)).0 == d),
            Org::School(h) => state.is_none_or(|s| w.high_schools[h].state == s),
            Org::Club(_) => true,
        })
        .collect();
    let mut rules: Vec<&str> = place.iter().flat_map(|(_, c)| rules_of(w, c)).collect();
    rules.sort_unstable();
    rules.dedup();
    let penalties: Vec<Value> = KINDS
        .iter()
        .filter(|k| place.iter().any(|(_, c)| c.penalties.iter().any(|p| kind(p) == Some(k.0))))
        .map(|k| json!([k.0, k.1]))
        .collect();

    let about = |c: &Case| rule.is_none_or(|r| rules_of(w, c).any(|x| x == r));
    let mut ruled: Vec<(Date, u32, &Case)> = place
        .iter()
        .filter(|(_, c)| c.ruled && about(c))
        .filter(|(_, c)| penalty.is_none_or(|k| c.penalties.iter().any(|p| kind(p) == Some(k))))
        .filter(|(_, c)| !running || c.penalties.iter().any(|p| runs(w, c, p)))
        .map(|&(k, c)| (day_of(c), k, c))
        .collect();
    ruled.sort_by_key(|x| std::cmp::Reverse((x.0, x.1)));
    let mut by_year: BTreeMap<i32, usize> = BTreeMap::new();
    for x in &ruled {
        *by_year.entry(x.0.year()).or_default() += 1;
    }
    // Every year between the first and the last, a quiet one at none.
    let years: Vec<Value> = match (by_year.keys().next(), by_year.keys().next_back()) {
        (Some(&a), Some(&b)) => {
            (a..=b).map(|y| json!({ "year": y, "n": by_year.get(&y).copied().unwrap_or(0) })).collect()
        }
        _ => Vec::new(),
    };
    ruled.retain(|x| year.is_none_or(|y| x.0.year() == y));
    let mut open: Vec<(Date, u32, &Case)> = place
        .iter()
        .filter(|(_, c)| !c.ruled && about(c))
        .map(|&(k, c)| (c.steps.as_ref().and_then(|s| s.notice).unwrap_or_else(|| day_of(c)), k, c))
        .collect();
    open.sort_by_key(|x| std::cmp::Reverse((x.0, x.1)));

    json!({
        "level": lane_data::tier_key(tier),
        "division": division.map_or("all", Division::name),
        "divisions": Division::ALL.iter().map(|d| d.name()).collect::<Vec<_>>(),
        "state": state.map_or("all", |s| w.states[s].code.as_str()),
        "states": if tier == Tier::Hs { states(w) } else { Vec::new() },
        "year": year,
        "years": years,
        "rule": rule,
        "rules": rules,
        "penalty": penalty,
        "penalties": penalties,
        "running": running,
        "any": !place.is_empty(),
        "total": ruled.len(),
        "rows": ruled.iter().take(SHOWN).map(|x| row(w, x.1, x.2, x.0)).collect::<Vec<_>>(),
        "open": open.iter().map(|x| row(w, x.1, x.2, x.0)).collect::<Vec<_>>(),
        // Your own cases have their own page at a college or a high school.
        "yours": matches!(views::mine(w), Some(TeamRef::College(_) | TeamRef::HighSchool(_))),
    })
}

fn tier_of(at: Org) -> Tier {
    match at {
        Org::Program(_) => Tier::College,
        Org::School(_) => Tier::Hs,
        Org::Club(_) => Tier::Nfl,
    }
}

fn team_of(at: Org) -> TeamRef {
    match at {
        Org::Program(j) => TeamRef::College(j),
        Org::School(h) => TeamRef::HighSchool(h),
        Org::Club(t) => TeamRef::Nfl(t),
    }
}

/// The states with a high school, by name.
fn states(w: &World) -> Vec<Value> {
    let mut has = vec![false; w.states.len()];
    for h in &w.high_schools {
        has[h.state] = true;
    }
    let mut v: Vec<(&str, &str)> =
        w.states.iter().zip(has).filter(|x| x.1).map(|(s, _)| (state_name(&s.code), s.code.as_str())).collect();
    v.sort_unstable();
    v.into_iter().map(|(name, code)| json!([code, name])).collect()
}

/// The day a case counts on: its ruling's, else (an older file's) the end
/// of its year.
fn day_of(c: &Case) -> Date {
    c.decided.unwrap_or_else(|| Date::ymd(c.year, 12, 1))
}

fn year_of(c: &Case) -> i32 {
    day_of(c).year()
}

/// The rules in a case by name: its acts' and what was charged beyond them.
fn rules_of<'a>(w: &'a World, c: &'a Case) -> impl Iterator<Item = &'static str> + 'a {
    let acts = c.acts.iter().map(|&a| w.infractions.acts[a as usize].rule);
    acts.chain(c.steps.iter().flat_map(|s| s.charges.iter().copied())).map(|r| book::rule(r).name)
}

// --- Penalties ------------------------------------------------------------------------

/// The kinds of penalty the page filters by, the heaviest first.
const KINDS: [(&str, &str); 11] = [
    ("postseason", "No postseason"),
    ("wins", "Wins taken away"),
    ("scholarships", "Scholarships"),
    ("picks", "Draft picks"),
    ("showcause", "Show-cause order"),
    ("coach", "Coach suspended"),
    ("player", "Player held out"),
    ("probation", "Probation"),
    ("recruiting", "Recruiting limits"),
    ("practice", "Practices"),
    ("fine", "Fine"),
];

fn kind(p: &Penalty) -> Option<&'static str> {
    Some(match p {
        Penalty::Postseason { .. } => "postseason",
        Penalty::Vacated { .. } | Penalty::Forfeits { .. } => "wins",
        Penalty::Scholarships { .. } => "scholarships",
        Penalty::Pick { .. } => "picks",
        Penalty::ShowCause { .. } => "showcause",
        Penalty::Suspension { .. } | Penalty::CoachOut { .. } => "coach",
        Penalty::Ineligible { .. } | Penalty::SitOut { .. } => "player",
        Penalty::Probation { .. } => "probation",
        Penalty::Visits { .. } | Penalty::Calls { .. } => "recruiting",
        Penalty::Practices { .. } => "practice",
        Penalty::Fine { .. } | Penalty::Settlement { .. } => "fine",
        Penalty::Sanction
        | Penalty::Standing { .. }
        | Penalty::Disassociation
        | Penalty::Warning
        | Penalty::Referral => return None,
    })
}

/// Whether a penalty still holds someone today, or is still to come.
fn runs(w: &World, c: &Case, p: &Penalty) -> bool {
    let (today, season) = (w.today, w.dates.season);
    match *p {
        Penalty::Probation { until }
        | Penalty::Visits { until, .. }
        | Penalty::Calls { until, .. }
        | Penalty::CoachOut { until, .. } => until > today,
        Penalty::Ineligible { through, .. } => through >= today,
        Penalty::Postseason { until, .. } | Penalty::Scholarships { until, .. } => until >= season,
        Penalty::ShowCause { until, .. } => until >= w.year,
        Penalty::Suspension { .. } => inf::suspension::holds(w, c, p),
        Penalty::Practices { season: s, .. } => s > season,
        Penalty::Pick { year, .. } => Date::ymd(year, 5, 1) > today,
        _ => false,
    }
}

/// A penalty in a few words, in its body's own way of saying it; none for
/// what no ruling says out loud (a coach's name).
fn words(w: &World, c: &Case, p: &Penalty) -> Option<String> {
    let club = matches!(c.at, Org::Club(_));
    let t = match *p {
        Penalty::Standing { .. } => return None,
        Penalty::Practices { lost, .. } if !club => super::noun(lost as usize, "practice", "practices") + " taken away",
        Penalty::SitOut { player } => format!("{} sits out", yours::party_words(w, Party::Player(player))),
        Penalty::Sanction => "sanctioned".into(),
        Penalty::Settlement { dollars } => {
            format!("a {} settlement", afm_engine::world::front_office::dollars(dollars))
        }
        Penalty::Referral => "sent to NCAA enforcement".into(),
        Penalty::Warning => "a warning letter".into(),
        _ => {
            let one = Case { penalties: vec![p.clone()], ..c.clone() };
            let v = match c.at {
                Org::Program(_) => case::penalty_words(w, &one),
                Org::School(_) => association::words(w, &one),
                Org::Club(_) => league::words(w, &one),
            };
            v.into_iter().next()?
        }
    };
    Some(linked(w, p, t))
}

/// A row's penalties in words, each with whether it still runs. A
/// school's fines come as parts (the flat one, the budget's share, the
/// scholarships' cost): one sum here, each its own on the case page. An
/// association's formal sanction is said only when nothing came with it.
fn penalties_of(w: &World, c: &Case) -> Vec<Value> {
    let fine = |p: &Penalty| match *p {
        Penalty::Fine { dollars, who: None } => Some(dollars),
        _ => None,
    };
    let fines: Vec<f64> = c.penalties.iter().filter_map(fine).collect();
    let bare = c.penalties.iter().all(|p| matches!(p, Penalty::Sanction | Penalty::Standing { .. }));
    let mut summed = false;
    let mut v = Vec::new();
    for p in &c.penalties {
        if matches!(p, Penalty::Sanction) && !bare {
            continue;
        }
        if fines.len() > 1 && fine(p).is_some() {
            if !std::mem::replace(&mut summed, true) {
                let sum = afm_engine::world::front_office::dollars(fines.iter().sum());
                v.push(json!({ "text": format!("fines of {sum} in all"), "on": false }));
            }
            continue;
        }
        if let Some(text) = words(w, c, p) {
            v.push(json!({ "text": text, "on": runs(w, c, p) }));
        }
    }
    v
}

/// The man a penalty names, linked in its words.
fn linked(w: &World, p: &Penalty, text: String) -> String {
    let (name, link) = match *p {
        Penalty::ShowCause { coach, .. } => coach_link(w, coach),
        Penalty::CoachOut { coach, .. } | Penalty::Fine { who: Some(coach), .. } => match inf::coach_of(w, coach) {
            Some(k) => coach_link(w, k),
            None => return text,
        },
        Penalty::Ineligible { player, .. } | Penalty::SitOut { player } => match person(w, player) {
            Some(i) => {
                let name = &w.people[i].name;
                (name.clone(), links::player(player, name))
            }
            None => return text,
        },
        _ => return text,
    };
    text.replacen(&name, &link, 1)
}

fn coach_link(w: &World, k: usize) -> (String, String) {
    let name = &w.coaches[k].name;
    (name.clone(), links::coach(k, name))
}

// --- A row ------------------------------------------------------------------------------

fn row(w: &World, k: u32, c: &Case, day: Date) -> Value {
    let s = c.steps.as_deref();
    let mut into = upper_first(&yours::case_words(w, k));
    if into.is_empty() {
        into = "Rules violations".into();
    }
    let charges: Vec<String> =
        s.map(|s| s.charges.iter().map(|&r| lower_first(book::rule(r).name)).collect()).unwrap_or_default();
    let grade = match c.forum {
        Forum::Court => Some("Lawsuit".to_string()),
        Forum::Rules(Body::Commission) => Some("Commission ruling".to_string()),
        Forum::Rules(Body::Ncaa) => s.and_then(|s| s.grade).map(|g| match s.and_then(|s| s.class) {
            Some(x) => format!("{}-{}", upper_first(g.name()), x.words()),
            None => upper_first(g.name()),
        }),
        // An association's or the league's ruling has no level.
        Forum::Rules(Body::Association | Body::League) => None,
    };
    let penalties = penalties_of(w, c);
    let appeal = s.and_then(|s| s.appeal).map(|a| match a.cut {
        Some(true) => "Cut on appeal",
        Some(false) => "Upheld on appeal",
        None => "Under appeal",
    });
    let stands = match s.map(|s| (s.stage, s.path)) {
        _ if c.ruled => None,
        Some((Stage::Resolution, Some(p))) => Some(format!("On its way to a decision through {}", p.words())),
        Some((Stage::Resolution, None)) => Some("On its way to a decision".into()),
        _ => Some("The notice of allegations is out".into()),
    };
    json!({
        "id": k,
        "day": iso(day),
        "year": day.year(),
        "when": if c.ruled && c.decided.is_none() { c.year.to_string() } else { short_text_year(day) },
        "team": views::team_brief(w, team_of(c.at)),
        "state": if let Org::School(h) = c.at { Some(state_name(&w.states[w.high_schools[h].state].code)) } else { None },
        "division": if let Org::Program(j) = c.at { Some(lane_data::season_place(w, j, day.year()).0.name()) } else { None },
        "into": into,
        "charges": charges,
        // How it came out is part of a ruling; before one only the school
        // has the record.
        "how": (c.ruled && !c.how.is_empty()).then(|| upper_first(&c.how)),
        "grade": grade,
        "path": s.and_then(|s| s.path).filter(|_| c.ruled).map(|p| upper_first(p.words())),
        "none": (c.ruled && penalties.is_empty())
            .then_some(if matches!(c.at, Org::Program(_)) { "A public reprimand" } else { "A warning" }),
        "penalties": penalties,
        "on": c.penalties.iter().any(|p| runs(w, c, p)),
        "appeal": appeal,
        "aside": c.set_aside(),
        "stands": stands,
        "mine": inf::your_org(w) == Some(c.at),
        "page": case_page::yours_to_open(w, k),
    })
}
