//! Whether a senior plays his fifth season (2026-12-24, "Let more players
//! leave Power 4 rosters"). From 2026-27 Division I and Division II give
//! five seasons in five years, and the NAIA from 2027-28
//! (`eligibility::five_in_five`), so a man who has finished his fourth year
//! in school always has one more to play. Until this the game asked that question of one
//! class only, the men with the 2020 COVID year in hand
//! (`eligibility::covid_return_chance`); under five-in-five nobody was
//! asked and every one of them came back.
//!
//! Real rosters show what men in that place do: of the fourth-year men of
//! 2023, who all had the COVID year still to use and an open portal, 29% at a
//! Power 4 school and 34% at the rest of FBS were on no Division I roster a
//! year later (`roster_flow.json`). Some of those went to the NFL, found no
//! school in the portal or moved below Division I; the rest, about one in
//! six at a Power 4 school and one in five elsewhere, had their degree and
//! stopped.
//!
//! He weighs, each a term on the log-odds of playing on: his role (a starter
//! has a season to play for, a man who never got on the field has given it
//! four years), his love of the game, what he is paid, the seasons injuries
//! took, and whether he pays his own way. He decides once his team's season
//! is over, before the winter window opens for him, so his staff knows the
//! place is open. A man headed for the draft or the portal has made his own
//! choice already. Sizes proposed, not confirmed.

use crate::player::PlayingTime;
use crate::rng::clamp;
use crate::same::Same;

use super::Person;
use super::data::Division;
use super::eligibility as el;

/// Whether the season after `season` would be his fifth year in a school
/// under five-in-five, or a later one: the year he can take or leave.
pub(crate) fn has_choice(p: &Person, division: Division, season: i32) -> bool {
    el::five_in_five(season + 1, division)
        && el::school_year(p, season) >= 4
        && !el::cadet(p)
        && !el::exhausted_after(p, division, season)
        // The COVID year asks its own question (`on_covid_year`).
        && !el::on_covid_year(p, division, season)
}

/// The log-odds of playing on by the role he just had, for the typical man
/// in it.
fn by_role(role: Option<PlayingTime>) -> f64 {
    match role {
        Some(PlayingTime::Starter) => 1.9,
        Some(PlayingTime::Rotation) => 1.0,
        Some(PlayingTime::Backup) => 0.1,
        _ => -0.4,
    }
}

fn share(logit: f64) -> f64 {
    1.0 / (1.0 + (-logit).same_exp())
}

/// What a class plan expects of a senior nobody has asked yet: how often men
/// in his role play on.
pub(crate) fn expected(role: Option<PlayingTime>) -> f64 {
    share(by_role(role))
}

/// The pay that weighs half as much as pay can.
const PAY_HALF: f64 = 60_000.0;

/// His chance of playing on.
pub(crate) fn chance(p: &Person) -> f64 {
    let love = p.player.personality.love_of_game;
    let pay = p.nil_paid();
    let logit = by_role(p.last_role) + clamp(0.12 * (love - 10.0), -0.8, 0.8) + 0.8 * pay / (pay + PAY_HALF)
        - 0.4 * (p.roads.injury_seasons as f64).min(2.0)
        - if p.walk_on { 0.5 } else { 0.0 };
    share(logit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_man_who_plays_is_the_likeliest_to_play_his_fifth_season() {
        let at = |r| expected(Some(r));
        assert!(at(PlayingTime::Starter) > at(PlayingTime::Rotation));
        assert!(at(PlayingTime::Rotation) > at(PlayingTime::Backup));
        assert!(at(PlayingTime::Backup) > at(PlayingTime::Redshirt));
        // Never sure either way.
        assert!(at(PlayingTime::Starter) < 0.95 && at(PlayingTime::Redshirt) > 0.3);
    }

    /// Five-in-five asks a man after his fourth year in school, whether he
    /// played every season or sat one, and nobody else.
    #[test]
    fn only_a_man_done_with_his_fourth_year_is_asked() {
        use crate::world::{Stage, World, WorldOptions};
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2026, ..Default::default() });
        w.add_class_aged(19);
        let mut p = w.people.pop().expect("a boy");
        p.stage = Stage::College;
        p.roads = Default::default();
        p.college_seasons = 3;
        p.cal.count_pending = true;
        p.class_of = 2023;
        assert!(has_choice(&p, Division::FBS, 2026) && has_choice(&p, Division::FCS, 2026));
        // Division II took the same rule for 2026-27, the NAIA for 2027-28;
        // four seasons are all he gets in Division III.
        assert!(has_choice(&p, Division::D2, 2026) && has_choice(&p, Division::NAIA, 2026));
        assert!(!has_choice(&p, Division::D3, 2026));
        p.class_of = 2024;
        p.college_seasons = 2;
        assert!(!has_choice(&p, Division::FBS, 2026), "a third-year man has his fourth to play");
        p.class_of = 2022;
        p.college_seasons = 4;
        assert!(!has_choice(&p, Division::FBS, 2026), "his fifth year is played");
        // The rule before it.
        p.class_of = 2020;
        p.college_seasons = 3;
        assert!(!has_choice(&p, Division::FBS, 2023));
    }
}
