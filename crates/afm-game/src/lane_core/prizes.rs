//! The awards of `world/prizes.rs` as the screens show them: coaches of the
//! year in college and high school, the leagues' players of the year and
//! the high school players'.

use afm_engine::world::World;
use afm_engine::world::coach::Employer;
use afm_engine::world::honor_teams::league_of;
use afm_engine::world::prizes::{self, Prize, Who, Won};
use serde_json::{Value, json};

use crate::views::{self, TeamRef};

pub(crate) fn level(x: &Won) -> &'static str {
    if matches!(x.at, Employer::HighSchool(_)) { "High school" } else { "College" }
}

pub(crate) fn team(w: &World, x: &Won) -> Value {
    let t = match x.at {
        Employer::College(p) => TeamRef::College(p),
        Employer::HighSchool(h) => TeamRef::HighSchool(h),
        Employer::Nfl(t) => TeamRef::Nfl(t),
        Employer::Other(_) => return Value::Null,
    };
    json!(views::team_brief(w, t))
}

/// Whether a league's or a state's award is from your own league or state.
pub(crate) fn near(w: &World, x: &Won) -> bool {
    let Some(seat) = w.seat else { return false };
    let field = field(w, x);
    match x.at {
        Employer::College(_) => {
            seat.college().is_some_and(|p| league_of(w, p, x.year as i32).is_some_and(|l| Some(l) == field.as_deref()))
        }
        Employer::HighSchool(h) => seat.school().is_some_and(|m| w.high_schools[m].state == w.high_schools[h].state),
        _ => false,
    }
}

/// The league or the state a vote was held in; none for the country's.
pub(crate) fn field(w: &World, x: &Won) -> Option<String> {
    if x.prize.national() {
        return None;
    }
    match x.at {
        Employer::College(p) => league_of(w, p, x.year as i32).map(str::to_string),
        Employer::HighSchool(h) => Some(views::state_name(&w.states[w.high_schools[h].state].code).to_string()),
        _ => None,
    }
}

/// The name a vote goes by across every league or state.
pub(crate) fn kind(w: &World, x: &Won) -> String {
    match x.prize {
        Prize::LeagueCoach | Prize::LeagueOffense | Prize::LeagueDefense => {
            format!("Conference {}", x.prize.name(x.year as i32))
        }
        Prize::StateCoach => "State Coach of the Year".into(),
        Prize::StatePlayer => x.prize.name(x.year as i32).into(),
        _ => prizes::words(w, x),
    }
}

/// One award as a row of the History tables. A coach's row carries his
/// index, a player's his id.
pub(crate) fn row(w: &World, x: &Won) -> Value {
    let mut v = json!({
        "year": x.year, "award": prizes::words(w, x), "level": level(x), "name": x.name, "team": team(w, x),
    });
    match x.who {
        Who::Coach(c) => {
            v["coach"] = json!(true);
            v["coachId"] = json!(c);
        }
        Who::Player(id) => {
            let k = views::person_index(w, id);
            v["id"] = json!(id);
            v["linked"] = json!(k.is_some());
            v["pos"] = json!(k.map(|k| w.people[k].player.position.name()));
        }
    }
    v
}

/// Every award a coach has won, the NFL's too, newest first.
pub(crate) fn coach(w: &World, c: usize) -> Vec<Value> {
    let mut v: Vec<(i32, Value)> = prizes::of_coach(w, c).map(|x| (x.year as i32, row(w, x))).collect();
    v.extend(w.nfl_book.coach_awards.iter().rev().filter(|a| a.2 == c).map(|a| {
        (a.0, json!({ "year": a.0, "award": a.1, "level": "NFL", "team": views::team_brief(w, TeamRef::Nfl(a.4)) }))
    }));
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().map(|x| x.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::calendar::Date;
    use afm_engine::world::WorldOptions;

    /// History lists the country's awards by year and every league's under
    /// its own award, and the coach's page lists his.
    #[test]
    fn the_awards_show_in_history_and_on_the_coachs_page() {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        // Two programs of two leagues.
        let led = |w: &World, not: &str| {
            let fits = |c: &str| c != "Independent" && c != not;
            w.programs.iter().position(|p| p.head_coach.is_some() && fits(&p.conference)).unwrap()
        };
        let one = led(&w, "");
        let two = led(&w, &w.programs[one].conference);
        let leagues = [one, two].map(|p| w.programs[p].conference.clone());
        let year = w.year as i16;
        let mut give = |prize, p: usize| {
            let c = w.programs[p].head_coach.unwrap();
            let (who, name) = (Who::Coach(c as u32), w.coaches[c].name.clone());
            let (day, at) = (Date::ymd(year as i32, 12, 14), Employer::College(p));
            w.prizes.won.push(Won { year, day, prize, who, name, at, class: 0 });
            c
        };
        let c = give(Prize::ApCoach, one);
        give(Prize::LeagueCoach, one);
        give(Prize::LeagueCoach, two);
        // With no seat the year's list holds the national award alone.
        let v = super::super::pages::history(&w, &json!({ "tab": "awards", "year": year }));
        let rows = v["body"]["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 1, "{v}");
        assert_eq!((&rows[0]["award"], &rows[0]["coachId"]), (&json!("AP Coach of the Year"), &json!(c)));
        let args = json!({ "tab": "award", "award_level": "College", "award": "Conference Coach of the Year", "field": leagues[1] });
        let v = crate::lane_data::champs::more(&w, &args);
        assert_eq!(v["fields"].as_array().unwrap().len(), 2);
        assert_eq!((&v["field"], v["rows"].as_array().unwrap().len()), (&json!(leagues[1]), 1));
        assert_eq!(v["rows"][0]["award"], json!(format!("{} Coach of the Year", leagues[1])));
        let page = super::super::pages::coach_page(&w, c).unwrap();
        assert_eq!(page["awards"].as_array().unwrap().len(), 2);
    }
}
