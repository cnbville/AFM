//! The recruiting calendar as the world reads it: a program's own period on
//! a day (`calendar::periods` by its division), with what only the world
//! knows, its home games. Division I's August is dead except from 48 hours
//! before a home game to 48 hours after it.

use super::World;
use super::data::Division;
use crate::calendar::{Date, Period, counts_road_days, has_calendar, recruiting_period, transfer_period};

impl World {
    /// The recruiting period on a day for college program `prog`.
    pub fn period(&self, prog: usize, d: Date) -> Period {
        self.home_window(prog, d, recruiting_period(self.programs[prog].division, d))
    }

    /// The period on a day for a transfer program `prog` recruits: in early
    /// January Division I's dead period opens some days for the men who
    /// would enroll at midyear.
    pub fn transfer_period(&self, prog: usize, d: Date) -> Period {
        self.home_window(prog, d, transfer_period(self.programs[prog].division, d))
    }

    /// The division whose recruiting calendar your screens show: your
    /// program's, else FBS's (a high school coach's callers).
    pub fn calendar_division(&self) -> Division {
        self.seat_college().map_or(Division::FBS, |p| self.programs[p].division)
    }

    /// The period on a day on your own calendar.
    pub fn your_period(&self, d: Date) -> Period {
        match self.seat_college() {
            Some(p) => self.period(p, d),
            None => recruiting_period(Division::FBS, d),
        }
    }

    /// The same, or none where your division keeps no recruiting calendar
    /// (Division III, the NAIA and the junior colleges).
    pub fn your_calendar(&self, d: Date) -> Option<Period> {
        has_calendar(self.calendar_division()).then(|| self.your_period(d))
    }

    /// A dead August day around a home game (in August, or on September 1
    /// or 2) is quiet.
    fn home_window(&self, prog: usize, d: Date, p: Period) -> Period {
        if p != Period::Dead || d.month() != 8 || !counts_road_days(self.programs[prog].division) {
            return p;
        }
        let home = self.college.as_ref().is_some_and(|c| {
            c.games.iter().any(|g| {
                g.home == prog
                    && g.site.is_none()
                    && (-2..=2).contains(&g.date.days_to(d))
                    && (g.date.month() == 8 || g.date.day() <= 2)
            })
        });
        if home { Period::Quiet } else { p }
    }
}
