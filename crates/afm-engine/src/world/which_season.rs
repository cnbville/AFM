//! Which season is this (sanity check O2): the one answer the engine and
//! every screen read, in place of a rule in each place (`w.year`,
//! `w.year - 1`, the tallies' open season, the last year with data, the
//! calendar year, and cutovers in January, February or June).
//!
//! The world runs on football years. One begins the day after a Super Bowl
//! and ends with the next (`YearDates::start`, `YearDates::super_bowl`),
//! and `World::year` is the one under way: it turns the day after the Super
//! Bowl (`clock.rs`, `year_end`). Every game at every level falls inside
//! its season's football year: college and high school from late August
//! into January, the NFL from September to the Super Bowl, the CFL from
//! June to November, the spring leagues from after the Super Bowl to June.
//! So one rule names the season of any day and of any game.
//!
//! - `season_now`: the season today belongs to, the one under way.
//! - `season_of`: the season a day or a game belongs to.
//! - `season_begun`: whether the season under way has begun at a level,
//!   a game of it played there.
//! - `season_shown`: the season a screen opens on at a level: the one under
//!   way once its first game there is played, else the one before, so a
//!   screen never opens on a season with nothing in it yet.
//! - `seat_season_played`: the season of your own games at a level: the one
//!   under way once you have played in it, else your newest before it (the
//!   tape your boards and a negotiation's points read).
//! - `seat_season_ahead`: the season your team's next game belongs to: the
//!   one under way while your team still has a game of it to play, then the
//!   next (what a deal made today is judged on, and what Game day waits for).

use super::World;
use crate::calendar::{Date, Level, anchors};

impl World {
    /// The season today belongs to: the one under way (`World::year`). A
    /// page of what is coming (a schedule, a cap, a depth chart) opens on
    /// it; a page of what has been played opens on `season_shown`.
    pub fn season_now(&self) -> i32 {
        self.year
    }

    /// The season a day belongs to: the football year from the day after
    /// one Super Bowl to the next, on the world's own rule books. On any
    /// day it agrees with `World::year`.
    pub fn season_of(&self, d: Date) -> i32 {
        let y = d.year();
        // Every Super Bowl is played by the end of February.
        if d.month() >= 3 || d >= self.football_year_start(y) { y } else { y - 1 }
    }

    /// A football year's dates on the world's own rule books: this year's
    /// and last year's as the world keeps them, any other as its rules
    /// would draw them (the NFL's weeks, T11 change 1).
    pub fn season_dates(&self, s: i32) -> crate::calendar::YearDates {
        if s == self.dates.season {
            return self.dates.clone();
        }
        if let Some(p) = self.prev_dates.as_ref().filter(|p| p.season == s) {
            return p.clone();
        }
        let weeks = |y: i32| self.changes.rules(y).nfl_weeks as usize;
        crate::calendar::YearDates::with_weeks(s, weeks(s), weeks(s - 1))
    }

    /// The days of a football year, from its first to the next one's first.
    pub fn season_days(&self, s: i32) -> std::ops::Range<Date> {
        self.football_year_start(s)..self.football_year_start(s + 1)
    }

    /// The first day of a football year: the day after the Super Bowl that
    /// closed the one before.
    pub fn football_year_start(&self, y: i32) -> Date {
        if y == self.dates.season {
            return self.dates.start;
        }
        if y == self.dates.season + 1 {
            return self.dates.super_bowl.add(1);
        }
        if let Some(p) = self.prev_dates.as_ref().filter(|p| p.season == y) {
            return p.start;
        }
        anchors::football_year_start(y, self.changes.rules(y - 1).nfl_weeks as usize)
    }

    /// Whether the season under way has begun at a level: a game of this
    /// football year played there. `state`: one state's high schools, or
    /// all of them when none. Recruiting reads college's, the world the
    /// NFL's.
    pub fn season_begun(&self, level: Level, state: Option<usize>) -> bool {
        let year = self.year;
        match level {
            Level::College | Level::Recruiting => self
                .college
                .as_ref()
                .is_some_and(|c| c.year == year && c.games.iter().any(|g| g.played.is_some_and(|p| !p.cancelled))),
            Level::Nfl | Level::World => {
                self.nfl_season.as_ref().is_some_and(|s| s.year == year && s.slots.iter().flatten().any(|x| x.played))
            }
            Level::HighSchool => self.hs_season.as_ref().is_some_and(|hs| {
                hs.results.iter().enumerate().any(|(h, r)| {
                    r.games() > 0 && state.is_none_or(|st| self.high_schools.get(h).is_some_and(|s| s.state == st))
                })
            }),
            Level::Other => {
                // Your league's season when you coach there, else any.
                let mine = self
                    .seat
                    .and_then(|s| s.other.filter(|_| s.level == Level::Other))
                    .map(super::pro::other::league_of);
                let o = &self.others;
                o.live.iter().any(|l| l.year == year && l.week > 0 && mine.is_none_or(|k| l.league == k))
                    || o.seasons.iter().any(|s| s.year == year && mine.is_none_or(|k| s.league == k))
            }
        }
    }

    /// The season a screen opens on at a level: the one under way once its
    /// first game there is played, else the one before. A high school seat
    /// reads its own state's schools.
    pub fn season_shown(&self, level: Level) -> i32 {
        let state = match level {
            Level::HighSchool => self.seat_school().and_then(|h| self.high_schools.get(h)).map(|s| s.state),
            _ => None,
        };
        self.season_shown_in(level, state)
    }

    /// `season_shown` in one state's high schools (all when none).
    pub fn season_shown_in(&self, level: Level, state: Option<usize>) -> i32 {
        if self.season_begun(level, state) { self.year } else { self.year - 1 }
    }

    /// The season of your own games at a level (your team's there when
    /// given): the one your newest game there belongs to, so the season
    /// under way once you have played in it, else your newest before it.
    /// With no game there, the season the level shows. A staff studies its
    /// own tape: in the offseason and in camp that is last season's.
    pub fn seat_season_played(&self, level: Level, team: Option<usize>) -> i32 {
        self.seat_games
            .iter()
            .filter(|g| g.level == level && team.is_none_or(|t| g.teams.contains(&t)))
            .map(|g| self.season_of(g.date))
            .max()
            .unwrap_or_else(|| self.season_shown(level))
    }

    /// The season your team's next game belongs to: the one under way while
    /// your team still has a game of it to play (a playoff game it is alive
    /// for included), then the next. Without a team, the one under way.
    pub fn seat_season_ahead(&self) -> i32 {
        let Some((level, t)) = self.seat_team() else { return self.year };
        let left = match level {
            Level::College => {
                self.college.as_ref().is_some_and(|c| c.year == self.year)
                    && (self.college_fixtures(Some(t)).iter().any(|f| f.score.is_none() && !f.cancelled)
                        || self.playoff_road(t).is_some())
            }
            Level::Nfl => self.nfl_season.as_ref().is_some_and(|s| {
                s.year == self.year
                    && (self.nfl_fixtures(Some(t)).iter().any(|f| !f.played)
                        || (self.today <= self.dates.super_bowl && s.alive.iter().any(|a| a.contains(&t))))
            }),
            Level::HighSchool => {
                self.hs_fixtures(t).iter().any(|f| f.date >= self.today) || self.hs_playoff_next(t).is_some()
            }
            Level::Other => !super::pro::other::seat_fixtures(self).is_empty(),
            _ => true,
        };
        if left { self.year } else { self.year + 1 }
    }
}

#[cfg(test)]
mod tests {
    use crate::calendar::{Date, Level};
    use crate::world::{World, WorldOptions};

    fn world(season: i32) -> World {
        let w = World::empty(WorldOptions {
            scale: 0.002,
            history_years: 0,
            start_year: season + crate::world::SPIN_UP_YEARS as i32,
            names: crate::world::names::NameMode::Fictional,
            ..Default::default()
        });
        assert_eq!(w.year, season);
        w
    }

    #[test]
    fn every_day_belongs_to_its_football_year() {
        let w = world(2026);
        let mut d = w.dates.start;
        while d <= w.dates.super_bowl {
            assert_eq!(w.season_of(d), w.year, "{d:?}");
            d = d.add(1);
        }
        assert_eq!(w.season_of(w.dates.start.add(-1)), w.year - 1);
        assert_eq!(w.season_of(w.dates.super_bowl.add(1)), w.year + 1);
        // A January bowl and February's signing day close the season
        // before; a June CFL game and an April spring league game open it.
        assert_eq!(w.season_of(Date::ymd(2027, 1, 10)), 2026);
        assert_eq!(w.season_of(Date::ymd(2026, 6, 20)), 2026);
        assert_eq!(w.season_of(Date::ymd(2026, 4, 11)), 2026);
        assert_eq!(w.season_of(Date::ymd(2025, 12, 20)), 2025);
        assert_eq!(w.season_days(2026), w.dates.start..w.dates.super_bowl.add(1));
        assert_eq!(w.season_dates(2026).start, w.dates.start);
        assert_eq!(w.season_dates(2027).start, w.dates.super_bowl.add(1));
        assert_eq!(w.season_now(), 2026);
    }

    #[test]
    fn a_screen_opens_on_the_season_before_until_its_first_game() {
        let w = world(2026);
        for level in [Level::College, Level::Nfl, Level::HighSchool, Level::Other] {
            assert!(!w.season_begun(level, None));
            assert_eq!(w.season_shown(level), 2025);
        }
        // No team of yours: the season under way is the one ahead.
        assert_eq!(w.seat_season_ahead(), 2026);
    }

    #[test]
    fn your_own_tape_is_the_season_of_your_newest_game() {
        let mut w = world(2026);
        let game = |d: Date, team: usize| -> crate::world::seat::SeatGame {
            serde_json::from_value(serde_json::json!({
                "date": d, "level": Level::College, "teams": [team, 9], "names": ["Us", "Them"],
                "stats": crate::game::stats::GameStats::default(),
            }))
            .unwrap()
        };
        // No game of yours: the season the level shows.
        assert_eq!(w.seat_season_played(Level::College, None), 2025);
        // Last season's games, a January bowl among them, until your first
        // game of this one, whatever the level's own books hold.
        w.seat_games.push(game(Date::ymd(2025, 11, 29), 3));
        w.seat_games.push(game(Date::ymd(2026, 1, 2), 3));
        assert_eq!(w.seat_season_played(Level::College, Some(3)), 2025);
        w.seat_games.push(game(Date::ymd(2026, 9, 5), 4));
        assert_eq!(w.seat_season_played(Level::College, None), 2026);
        // Another team's game is not your team's tape.
        assert_eq!(w.seat_season_played(Level::College, Some(3)), 2025);
        assert_eq!(w.seat_season_played(Level::Nfl, None), w.season_shown(Level::Nfl));
    }
}
