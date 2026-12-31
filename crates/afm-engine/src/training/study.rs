//! What summer classes take from a man's own football work, and what a
//! summer without them leaves him.
//!
//! Until 2026-12-31 a summer class cost him nothing: his own hours
//! (`hours`) never asked what else was in his week, so in June the man with
//! class every morning worked as much on his own as the man with none.
//!
//! His week decides it. The NCAA lets a staff have him for 8 hours a week
//! over 8 weeks of summer, class or no class, and the lifts are set around
//! class, so nothing the staff runs is lost. What gives is the rest of his
//! week, and his own football is one part of that:
//!
//! - **What a class takes** (`CLASS_WEEK`): FBS players spend 32 hours a week
//!   on school in season (NCAA GOALS study 2025) and carry 12 credits in the
//!   fall, so a 3-credit class is about 120 hours of work. In a session of
//!   four weeks that is 30 a week, a fall's whole load; colleges say so
//!   themselves (Colorado State: "3 credits in a four-week term can feel like
//!   12"). The days he skips he doesn't work either (`classes::Going`).
//! - **What is left** (`FREE`): 168 hours less 45 asleep (FBS players: 6.24 a
//!   weeknight), about 23 to eat, wash and get around (the American Time Use
//!   Survey's full-time students), and the staff's 8.
//! - **What his own football gives up**: the same share of what is left as
//!   everything else does, for the usual man. A class takes about a third of
//!   the free hours, so a third of the film and the extra work: some two
//!   hours of the thirty. The other twenty-eight come from friends, rest and
//!   a job, as real people's do when their weeks fill up (half from leisure:
//!   Aguiar, Hurst and Karabarbounis 2013).
//! - **Himself** (`holds`): a driven man protects his football and gives up
//!   more of the rest, one who does what's asked lets it go first.
//!
//! How fast a level learns was set on whole levels, class or no class, so
//! each man counts beside the usual man of his level that week (`usual`):
//! the ones with a free summer gain what the ones in class lose, and a level
//! learns what it did. A cadet's summer is military training, which isn't in
//! the game: his hours stay as they are.
//!
//! The sizes are Claude's, proposed, not confirmed.

#[cfg(test)]
mod tests;

use super::{FAMILIES, hours, prep};
use crate::calendar::{Date, Weekday};
use crate::development::own_work;
use crate::player::Personality;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::classes::WEEK;
use crate::world::grades::{self, SESSIONS, TermKind};
use crate::world::ncaa::{self, Aid};
use crate::world::program::Program;
use crate::world::{Person, Stage, World};

/// Hours a week of one summer class, in the room and at his desk.
const CLASS_WEEK: f64 = 30.0;
/// The hours of a summer week that are his before class.
const FREE: f64 = 92.0;
/// The least of them he has left, whatever he signed up for.
const LEFT: f64 = 15.0;
/// How far a man's drive changes what his own football gives up, and the
/// usual college man's drive (`hours::drive`).
const HOLDS: f64 = 1.2;
const DRIVE: f64 = 0.13;

/// The measure's switch: `AFM_SUMMER_HOURS=off` plays summer classes that
/// take no time, as they did before. Tooling only.
fn counts() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("AFM_SUMMER_HOURS").map_or(true, |v| v != "off"));
    *ON
}

/// The hours of the week from `monday` that go to summer school: his
/// classes, as far as he goes to them.
pub fn class_hours(p: &Person, prog: &Program, monday: Date) -> f64 {
    let Some(k) = grades::session_on(monday).filter(|_| p.stage == Stage::College) else { return 0.0 };
    let season = monday.year() - 1;
    // A man short for the fall takes what he needs over the whole summer,
    // and keeps no record of his days.
    if let Some(n) = grades::to_make_up(p, prog.division, season) {
        return CLASS_WEEK * f64::from(n) / f64::from(SESSIONS);
    }
    let going = p.cal.going.filter(|g| i32::from(g.season) == season && g.kind == TermKind::Summer);
    going.filter(|g| g.monday == monday && g.sessions & (1 << k) != 0).map_or(0.0, |g| {
        let skipped = f64::from(g.class[0].count_ones()) / f64::from(WEEK);
        CLASS_WEEK * (1.0 - skipped)
    })
}

/// How much of the squeeze his own football takes: 1 the usual man's part.
fn holds(p: &Personality) -> f64 {
    clamp(1.0 - HOLDS * (hours::drive(p) - DRIVE), 0.4, 1.6)
}

/// What `class` hours a week do to his own hours, as a logarithm.
fn squeeze(p: &Personality, class: f64) -> f64 {
    holds(p) * ((FREE - class).max(LEFT) / FREE).same_ln()
}

/// One week of summer school at every college.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Study {
    monday: Option<Date>,
    /// What it does to the usual man's hours at each level, by `Level`.
    usual: [f64; 5],
}

impl Study {
    /// The week day `d` is in; nothing outside summer school.
    pub fn read(w: &World, d: Date) -> Study {
        let monday = d.on_or_before(Weekday::Mon);
        if grades::session_on(monday).is_none() || !counts() {
            return Study::default();
        }
        let mut sums = [(0.0, 0.0); 5];
        for p in &w.people {
            let Some(prog) = student(p, &w.programs, monday) else { continue };
            let (sum, men) = &mut sums[crate::world::division_level(prog.division) as usize];
            *sum += squeeze(&p.player.personality, class_hours(p, prog, monday));
            *men += 1.0;
        }
        Study { monday: Some(monday), usual: sums.map(|(sum, men)| if men > 0.0 { sum / men } else { 0.0 }) }
    }

    /// What his summer does to his own hours beside the usual man of his
    /// level, as a logarithm: less in class, a little more with none.
    pub fn of(&self, p: &Person, programs: &[Program]) -> f64 {
        let Some((monday, prog)) = self.monday.and_then(|m| Some((m, student(p, programs, m)?))) else { return 0.0 };
        squeeze(&p.player.personality, class_hours(p, prog, monday))
            - self.usual[crate::world::division_level(prog.division) as usize]
    }

    /// The same for a standard career, whose yearly rate has a man's own work
    /// in it as his work ethic's part (`development::own_work`): the film and the
    /// skills his week lands, not the weight room, which the staff runs.
    pub fn charge(&self, p: &Person, programs: &[Program], s: &mut [f64; FAMILIES]) {
        let x = self.of(p, programs);
        if x == 0.0 {
            return;
        }
        let ethic = p.player.personality.work_ethic;
        let by = own_work(ethic, x.same_exp()) / own_work(ethic, 1.0);
        for (_, x) in s.iter_mut().enumerate().filter(|(f, _)| prep::slows(*f)) {
            *x *= by;
        }
    }
}

/// His college, when his summers are his own.
fn student<'a>(p: &Person, programs: &'a [Program], monday: Date) -> Option<&'a Program> {
    let prog = &programs[p.college.filter(|_| p.stage == Stage::College)?];
    (ncaa::aid(prog, monday.year() - 1) != Aid::Academy).then_some(prog)
}

/// In words, what his classes take this week; none for a man in none.
pub fn words(w: &World, p: &Person) -> Option<String> {
    let monday = w.today.on_or_before(Weekday::Mon);
    let hours = class_hours(p, student(p, &w.programs, monday)?, monday);
    (hours > 0.0).then(|| format!("about {hours:.0} hours of his week"))
}
