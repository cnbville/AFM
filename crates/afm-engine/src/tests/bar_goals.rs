//! The program's bar lane PB3: the boss's goals from the bar, what a season
//! over it earns, and who reads the heat a season under it leaves.

use super::legacy::seat;
use super::program_heat::season;
use crate::world::World;
use crate::world::bar::{self, Level, RUNG_COUNT, Rung};
use crate::world::coach::Contract;
use crate::world::data::Division;
use crate::world::folk::bar_goals::{self, EXPECTED, GOOD, SPECIAL};
use crate::world::folk::boss::{self, Goal, GoalKind};
use crate::world::folk::scene::{Kind, Scene};
use crate::world::folk::{Team, scene};
use crate::world::front_office::your_deal::{self, Which};
use crate::world::program::Post;
use crate::world::staff::{hot_seat, pay};

/// Four seasons of an FBS shaped like the real one (about 12 playoff teams,
/// 10 conference champions, three in five in a bowl), booked, the last one
/// the season before the one your boss sets goals for. Your program is at
/// the bottom of each.
fn league(w: &mut World) -> usize {
    let me = w.seat.and_then(|s| s.program).unwrap();
    let team = Team::seat(w).unwrap();
    let next = boss::goal_season(w, team);
    let fbs: Vec<usize> =
        (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS && p != me).collect();
    let n = fbs.len();
    for year in next - 4..next {
        for (k, &p) in fbs.iter().chain([&me]).enumerate() {
            let r = if p == me { n } else { (k * 37 + (year as usize) * 11) % n };
            let wins = match r {
                0..3 => 12,
                3..8 => 11,
                8..18 => 10,
                18..34 => 9,
                34..60 => 7,
                60..84 => 6,
                _ => 4,
            };
            let playoff = (r < 12).then_some(match r {
                0 | 1 => 4,
                2 | 3 => 3,
                _ => 1,
            });
            let post = Post { bowl: wins >= 6, title_game: r < 20, playoff, closed: false };
            let mut s = season(year, wins, 12 - wins, 900 + k, post);
            s.conference_title = r < 10;
            s.national_title = r == 0;
            w.programs[p].seasons.push(s);
        }
        bar::book_college(w, year);
    }
    me
}

/// Your last four seasons here at `wins` a year, yours, the last booked
/// with the given mark and heat; the bar at `bar`.
fn yours(w: &mut World, p: usize, bar: f32, mark: f32, heat: f32) {
    let you = w.career.as_ref().unwrap().coach;
    let first = w.programs[p].seasons[0].year;
    for s in &mut w.programs[p].seasons {
        s.coach = Some(you);
        s.wins = 7;
        s.losses = 5;
    }
    if let Some(j) = &mut w.coaches[you].job {
        j.since = first - 1;
        j.first = first;
    }
    let b = &mut w.bars.college[p];
    b.bar = Some(bar);
    for m in &mut b.seasons {
        m.coach = Some(you as u32);
        m.bar = Some(bar);
        m.mark = bar;
        m.heat = Some(0.0);
    }
    let last = b.seasons.last_mut().unwrap();
    last.mark = mark;
    last.heat = Some(heat);
}

fn stretch(w: &World, team: Team) -> Vec<(GoalKind, u8)> {
    boss::draft_all(w, team).into_iter().filter(|g| g.1 > 0).collect()
}

#[test]
fn the_goals_are_the_next_rungs_from_where_the_bar_sits() {
    let mut worths = [None; RUNG_COUNT];
    for (r, x) in [
        (Rung::Bowl, 0.7),
        (Rung::Winning, 1.0),
        (Rung::Wins9, 1.9),
        (Rung::TitleGame, 2.8),
        (Rung::ConferenceTitle, 3.7),
        (Rung::Playoffs, 3.5),
        (Rung::Title, 7.0),
    ] {
        worths[r.index()] = Some(x);
    }
    let at = |bar: f64| bar_goals::milestones(&worths, bar, |_| true);
    assert_eq!(at(0.2), [None, Some(Rung::Bowl), Some(Rung::Wins9)]);
    assert_eq!(at(1.0), [Some(Rung::Bowl), Some(Rung::Wins9), Some(Rung::TitleGame)]);
    assert_eq!(at(3.5), [Some(Rung::Playoffs), Some(Rung::Title), None]);
    // A milestone the team can't reach isn't asked for.
    assert_eq!(bar_goals::milestones(&worths, 3.0, |r| r != Rung::Playoffs)[1], Some(Rung::ConferenceTitle));
}

#[test]
fn a_boss_asks_by_the_program_and_a_top_one_still_has_a_next_step() {
    let mut w = seat("scholarship");
    let p = league(&mut w);
    let team = Team::College(p);
    let wins = |w: &World| {
        boss::draft_goals(w, team).iter().find_map(|g| if let GoalKind::Wins(n) = g { Some(*n) } else { None })
    };
    // The same coach, the same seasons, another program's bar.
    yours(&mut w, p, 0.7, 0.7, 0.0);
    let (low, low_more) = (wins(&w).unwrap(), stretch(&w, team));
    yours(&mut w, p, 3.6, 3.6, 0.0);
    let (high, high_more) = (wins(&w).unwrap(), stretch(&w, team));
    assert!(high >= low + 2, "{low} wins at a bowl bar, {high} at a playoff bar");
    assert_ne!(low_more, high_more);
    assert_eq!(low_more.iter().map(|g| g.1).collect::<Vec<_>>(), [GOOD, SPECIAL], "{low_more:?}");
    yours(&mut w, p, 7.4, 7.4, 0.0);
    let top = stretch(&w, team);
    assert!(top.iter().any(|g| g.0 == GoalKind::Unbeaten), "{top:?}");
    // The words before he sits down with you read the same bar.
    let text = bar_goals::expectation(&w, team).unwrap();
    assert!(text.starts_with("The school expects you to ") && !text.contains("7.4"), "{text}");
}

fn goal(w: &mut World, kind: GoalKind, season: i32, tier: u8) {
    let set_on = w.today;
    w.folk.goals.push(Goal { kind, season, deal: 0, met: None, set_on, talk: false, tier });
}

#[test]
fn a_good_or_special_year_missed_costs_nothing_and_one_met_earns_a_talk() {
    let mut w = seat("scholarship");
    let p = league(&mut w);
    let team = Team::College(p);
    yours(&mut w, p, 0.7, 1.0, 0.0);
    let year = w.programs[p].seasons.last().unwrap().year;
    w.today = crate::world::folk::standing::review_day(&w, team, year).unwrap();
    let trust = |w: &World| boss::trust(w, team);
    let t0 = trust(&w);
    goal(&mut w, GoalKind::Wins(7), year, EXPECTED);
    goal(&mut w, GoalKind::Wins(9), year, GOOD);
    goal(&mut w, GoalKind::Wins(11), year, SPECIAL);
    boss::judge(&mut w, team, year);
    let missed = trust(&w) - t0;
    assert!(missed > 0.0, "what he expected was met: {missed}");
    assert_eq!(boss::earned(&w, team, year), 1, "a bowl year at a bowl bar, a rung over it");
    // The same season with the good year had.
    let mut v = seat("scholarship");
    let p = league(&mut v);
    yours(&mut v, p, 0.7, 1.9, 0.0);
    v.programs[p].seasons.last_mut().unwrap().wins = 9;
    v.today = w.today;
    let t0 = trust(&v);
    goal(&mut v, GoalKind::Wins(7), year, EXPECTED);
    goal(&mut v, GoalKind::Wins(9), year, GOOD);
    goal(&mut v, GoalKind::Wins(11), year, SPECIAL);
    boss::judge(&mut v, team, year);
    assert!(trust(&v) - t0 > missed + 0.02);
    assert_eq!(boss::earned(&v, team, year), 1);
}

#[test]
fn he_puts_one_thing_behind_a_good_year() {
    let mut w = seat("scholarship");
    let p = league(&mut w);
    let team = Team::College(p);
    yours(&mut w, p, 0.7, 1.9, 0.0);
    let you = w.career.as_ref().unwrap().coach;
    let year = w.programs[p].seasons.last().unwrap().year;
    goal(&mut w, GoalKind::Wins(7), year, GOOD);
    w.folk.goals[0].met = Some(true);
    w.coaches[you].contract = Some(Contract::new(year + 2, 1.0e6, 0.5));
    let mut s = Scene::new(Kind::BossMeeting, w.today, "After the season you gave them");
    s.c = boss::REWARD;
    s.b = year as u64;
    s.team = Some(team);
    let id = scene::add(&mut w, s);
    scene::open(&mut w, id).unwrap();
    let here = |w: &World| w.folk.scenes.iter().find(|s| s.id == id).cloned().unwrap();
    let picks: Vec<u32> = here(&w).picks.iter().map(|x| x.code).collect();
    assert!(picks.len() >= 3, "a choice: {picks:?}");
    scene::answer(&mut w, id, 85).unwrap();
    assert!(here(&w).done, "one thing for a good year");
    assert_eq!(w.coaches[you].contract.unwrap().through, year + 2, "nothing is signed yet");
    let t = your_deal::table(&w, Which::Home).unwrap();
    assert_eq!(your_deal::through(&w, &t, t.now.years), year + 4, "two more years on the table");
    your_deal::sign(&mut w, Which::Home).unwrap();
    let k = w.coaches[you].contract.unwrap();
    assert!(k.through == year + 4 && k.salary >= 1.0e6, "{k:?}");
}

#[test]
fn people_talk_about_a_job_the_program_fell_short_of() {
    let mut w = seat("scholarship");
    let p = league(&mut w);
    let you = w.career.as_ref().unwrap().coach;
    yours(&mut w, p, 3.0, 0.7, 2.3);
    assert_eq!(hot_seat::heat(&w, you), Some(f64::from(2.3f32)));
    assert!(!hot_seat::on(&w, you), "his boss hasn't said a word");
    assert!(hot_seat::talked(&w, you) && hot_seat::unsure(&w, you));
    assert!(hot_seat::feel(&w, you) > 0.9);
    // His goodwill covered the same season: nobody talks.
    yours(&mut w, p, 3.0, 0.7, 0.0);
    assert!(!hot_seat::talked(&w, you) && hot_seat::feel(&w, you) == 0.0);
    // A title here three years ago protects him.
    yours(&mut w, p, 3.0, 0.7, 2.3);
    w.programs[p].seasons[2].national_title = true;
    assert!(!hot_seat::talked(&w, you) && hot_seat::feel(&w, you) < 0.3);
}

#[test]
fn donors_take_the_season_against_the_bar() {
    use crate::world::capital::gifts;
    let mut w = seat("scholarship");
    let p = league(&mut w);
    let you = w.career.as_ref().unwrap().coach;
    let year = w.programs[p].seasons.last().unwrap().year;
    // Seven wins both times: a good year at one bar, a bad one at another.
    yours(&mut w, p, 0.7, 1.4, 0.0);
    let good = gifts::results(&w, p);
    yours(&mut w, p, 3.0, 0.7, 2.3);
    let bad = gifts::results(&w, p);
    assert!(good > 0.0 && bad < 0.0, "{good} {bad}");
    let k = w.capital.donors.len();
    let donor = crate::world::capital::donors::draw_donor(&w, p, w.year, w.year, 1);
    w.capital.donors.push(donor);
    w.capital.donors[k].bond_mut(you as u32).warmth = 0.6;
    gifts::after_season(&mut w, year);
    let cooled = w.capital.donors[k].warmth_to(you as u32);
    assert!(cooled < 0.55 && cooled > 0.45, "{cooled}");
}

#[test]
fn an_owner_extends_the_coach_who_beat_the_bar() {
    let mut w = seat("nfl");
    let c = (0..w.nfl.len()).filter_map(|t| w.nfl[t].head_coach).find(|&c| w.coaches[c].titles == 0).unwrap();
    let k = Contract::new(w.year + 3, 8.0e6, 0.5);
    let through = |w: &mut World, share: f64, over: Option<f64>, left: i32| {
        w.coaches[c].contract = Some(Contract { through: w.year + left, ..k });
        pay::nfl_kept(w, c, share, over);
        w.coaches[c].contract.unwrap().through - w.year
    };
    // Ten wins under a Super Bowl bar earn nothing; nine over a losing one do.
    assert_eq!(through(&mut w, 0.62, Some(-0.4), 1), 1);
    assert_eq!(through(&mut w, 0.53, Some(0.5), 1), 3);
    // A breakthrough is extended with years left.
    assert_eq!(through(&mut w, 0.7, Some(1.4), 2), 3);
}

#[test]
fn next_seasons_ladder_reads_the_new_playoff_field() {
    let mut w = seat("scholarship");
    league(&mut w);
    let next = boss::goal_season(&w, Team::seat(&w).unwrap());
    let level = Level::College(Division::FBS);
    let was = w.bars.worths(level, next - 1)[Rung::Playoffs.index()].unwrap();
    let now = bar::ahead(&w, level, next)[Rung::Playoffs.index()].unwrap();
    let field = w.changes.rules(next).cfp_teams;
    assert!(if field > 12 { now < was } else { (now - was).abs() < 0.2 }, "{field} teams: {was} to {now}");
}
