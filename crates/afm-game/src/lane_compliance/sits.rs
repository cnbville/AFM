//! Your own suspension on the Compliance screen, at every seat: how long,
//! the games it takes, who has them, the day you are back, and the case it
//! came from. The engine's reader is `infractions::sitting`.

use afm_engine::calendar::{Date, iso, short_text_from, short_text_year};
use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::folk::{Team, facts};
use afm_engine::world::infractions::sitting::{self, Leads, Sitting, Stands};
use afm_engine::world::infractions::suspension::By;
use afm_engine::world::infractions::{self as inf, Org};
use serde_json::{Value, json};

use super::{case_page, noun};
use crate::lane_core::links;
use crate::views::{self, TeamRef};

/// Your suspensions, the one that holds you today first; empty when none.
pub(super) fn view(w: &World) -> Vec<Value> {
    sitting::yours(w).iter().map(|s| row(w, s)).collect()
}

/// The line Game day shows over a game you can't coach: who has it and the
/// day you are back.
pub(crate) fn on_game(w: &World, d: Date) -> Option<Value> {
    let covers =
        |s: &&Sitting| matches!(s.stands, Stands::Now | Stands::Ahead) && s.from <= d && s.back.is_none_or(|b| d < b);
    let all = sitting::yours(w);
    let s = all.iter().find(covers)?;
    let who = runs(w, s).unwrap_or_else(|| "Your staff".into());
    Some(json!({ "who": who, "back": s.back.map(|b| short_text_from(b, w.today)) }))
}

/// The man who has your games, by name.
fn runs(w: &World, s: &Sitting) -> Option<String> {
    let coach = |c: usize| links::coach(c, &w.coaches[c].name);
    match sitting::leads(w) {
        Some(Leads::Coach(c)) => Some(coach(c)),
        Some(Leads::Teacher(k)) => w.hs_assistant(k).map(|a| a.name.clone()),
        None => s.interim.map(coach),
    }
}

/// How long, in words: ten games are a year at a high school, seventeen a
/// season at a club.
fn length(at: Option<Org>, games: u8) -> String {
    match (at, games) {
        (Some(Org::School(_)), 20..) => "two years".into(),
        (Some(Org::School(_)), 10..) => "a year".into(),
        (Some(Org::Club(_)), 17..) => "a season".into(),
        (_, n) => noun(n as usize, "game", "games"),
    }
}

fn row(w: &World, s: &Sitting) -> Value {
    let today = w.today;
    let c = s.case.map(|k| &w.infractions.cases[k as usize]);
    let at = c.map(|c| c.at).or_else(|| inf::your_org(w));
    // The board's cut brings a high school coach back sooner than his games.
    let cut = c.and_then(|c| c.steps.as_ref()?.appeal).filter(|a| a.cut == Some(true));
    let until = match (s.games, at) {
        (None, _) if s.back.is_none() => Some("until you answer the Commission".to_string()),
        (Some(n), at) if cut.is_none() || !matches!(at, Some(Org::School(_))) => Some(format!("for {}", length(at, n))),
        _ => s.back.map(|b| format!("until {}", short_text_from(b, today))),
    };
    let until = until.unwrap_or_default();
    let what = match s.stands {
        Stands::Now => format!("You are suspended {until}"),
        Stands::Ahead => format!("You will be suspended {until}"),
        Stands::Waits => format!("You are suspended {until} in college"),
        Stands::Served => format!("You were suspended {until}"),
    };
    let games = if s.stands == Stands::Waits { Vec::new() } else { missed(w, s) };
    let left = games.iter().filter(|g| g["done"] == false).count();
    let next =
        s.back.filter(|_| s.stands != Stands::Served && s.stands != Stands::Waits).and_then(|b| first_back(w, b));
    let school = c.is_some_and(|c| matches!(c.at, Org::Program(_)));
    let whose = match s.by {
        By::Ruling => match c {
            Some(c) => case_page::body_name(w, c),
            None => "Your state's association".into(),
        },
        By::School => "The school itself".into(),
        By::Conference => "The conference".into(),
    };
    let on = matches!(s.stands, Stands::Now | Stands::Ahead);
    let who = if on { runs(w, s) } else { None };
    let appeal = c.and_then(|c| c.steps.as_ref()?.appeal).map(|a| {
        let body = if matches!(c.map(|c| c.at), Some(Org::Club(_))) { "The commissioner" } else { "The board" };
        match a.cut {
            None => format!("{body} hears the appeal on {}", short_text_from(a.hearing, today)),
            Some(true) => format!("{body} eased it on appeal"),
            Some(false) => format!("{body} upheld it on appeal"),
        }
    });
    json!({
        "state": match s.stands {
            Stands::Now => "now",
            Stands::Ahead => "ahead",
            Stands::Waits => "waits",
            Stands::Served => "served",
        },
        "what": what,
        "by": whose,
        "into": s.case.map(|k| case_page::into_words(w, k, &w.infractions.cases[k as usize])),
        "case": s.case.filter(|&k| case_page::yours_to_open(w, k)),
        "from": short_text_from(s.from, today),
        "back": s.back.filter(|_| s.stands != Stands::Waits).map(short_text_year),
        "waits": s.waits.map(|y| format!("It waits for the next time you are a college head coach, through the {y} season.")),
        "games": games,
        "left": left,
        "who": on.then(|| who.clone().unwrap_or_else(|| "Your staff".into())),
        // Whose record they go on, and what is still yours while you sit.
        "record": on.then_some(match s.by {
            By::Conference => "They stay on your record.",
            _ if who.is_some() => "They go on his record, not yours.",
            _ => "They go on the record of the man who coaches them, not yours.",
        }),
        "week": (on && !school).then_some("The week stays yours: practice, the plan and your meetings."),
        "next": next,
        "appeal": appeal.map(|a| upper_first(&a)),
    })
}

/// Your team's games inside a suspension, played or still to come, as the
/// schedule has them today.
fn missed(w: &World, s: &Sitting) -> Vec<Value> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    facts::team_games(w, team)
        .into_iter()
        .filter(|g| s.from <= g.0 && s.back.is_none_or(|b| g.0 < b))
        .map(|g| game(w, g))
        .collect()
}

/// The first game you have again.
fn first_back(w: &World, back: Date) -> Option<Value> {
    let g = facts::team_games(w, Team::seat(w)?).into_iter().find(|g| g.0 >= back)?;
    Some(game(w, g))
}

fn game(w: &World, (d, opp, home): (Date, Team, bool)) -> Value {
    let opp = match opp {
        Team::College(i) => TeamRef::College(i),
        Team::Nfl(i) => TeamRef::Nfl(i),
        Team::High(i) => TeamRef::HighSchool(i),
        Team::Other(i) => TeamRef::Other(i),
    };
    json!({
        "day": iso(d),
        "when": short_text_from(d, w.today),
        "opp": views::team_brief(w, opp),
        "home": home,
        "done": d < w.today,
    })
}
