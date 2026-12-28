//! The weather during a game (match rules gap 11): `weather::weather_in`
//! says what the day brings, this says when. Rain and snow start and stop,
//! a front turns the wind, and lightning stops play until the storm has
//! passed.
//!
//! A day's rain is "about 55% chance of rain in a 3-hour window": it rains
//! at some time in the game, not all through it. Everything here draws from
//! its own keys, so a game whose weather never turns is the game it was.
//!
//! The lightning rules: the NCAA stops play for a strike within 8 miles, the
//! NFHS when thunder is heard or lightning seen, the NFL on the same
//! 30-minute clock; all three start the 30 minutes again with every new
//! strike. A college or high school game that can't finish the same night is
//! finished the next day, unless both teams agree to end it (NCAA 3-3-3,
//! NFHS 3-1-4), or it can't be: a visitor from another league who flies home,
//! a bowl. The NFL and the playoffs wait and finish the same night.
//!
//! Proposed, not confirmed: every size below.

use super::date::Date;
use super::weather::{Weather, uniform, weather_at, weather_in};
use crate::game::Conditions;
use crate::player::Level;
use crate::same::Same;

/// Where the rest of a game held for lightning is played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Resume {
    #[default]
    Tonight,
    /// Too late to go on: the next day, or not at all when both teams agree
    /// that the game is decided.
    Tomorrow,
    /// Too late, and nobody can come back: the score stands from halftime
    /// on, and before it the game is a no contest.
    Never,
}

/// The weather from one point of a game on.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Turn {
    /// The share of regulation played: 0 the kickoff, 0.5 halftime, over 1
    /// overtime.
    pub at: f64,
    pub temperature: f64,
    pub wind: f64,
    pub wind_along: f64,
    pub rain: bool,
    pub snow: bool,
    /// Minutes play is held for lightning before it goes on in this weather.
    pub hold: u16,
    pub resume: Resume,
}

/// How a game's weather turns, in order; empty when it holds all game.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sky {
    pub turns: [Option<Turn>; 4],
}

impl Sky {
    pub fn is_steady(&self) -> bool {
        self.turns[0].is_none()
    }

    /// Minutes of lightning delay in the whole game.
    pub fn delay(&self) -> u32 {
        self.turns.iter().flatten().map(|t| t.hold as u32).sum()
    }

    /// Whether a hold runs too late to finish the same night.
    pub fn suspended(&self) -> bool {
        self.turns.iter().flatten().any(|t| t.resume != Resume::Tonight)
    }

    fn push(&mut self, t: Turn) {
        if let Some(slot) = self.turns.iter_mut().find(|x| x.is_none()) {
            *slot = Some(t);
        }
    }
}

/// The game whose sky is drawn: the world's seed, the game's own key, and
/// where and when it kicks off (local hour).
pub struct Slot<'a> {
    pub seed: u64,
    pub key: u64,
    pub level: Level,
    pub state: usize,
    pub code: &'a str,
    /// None: the state's main town (`weather_at`).
    pub town: Option<&'a str>,
    pub date: Date,
    pub hour: f64,
    /// What happens to a game that would run past its level's curfew:
    /// `Tonight` when it plays on whatever the hour.
    pub if_late: Resume,
}

/// How long a spell of rain lasts on average, in hours: a warm day's
/// showers and storms, a cool day's steady rain, and snow.
const SHOWER: f64 = 1.25;
const STEADY_RAIN: f64 = 4.0;
const SNOWFALL: f64 = 5.0;
/// Degrees the air falls when the rain comes: a storm, a shower, a cool
/// rain; never below about its dew point.
const STORM_COOLS: f64 = 10.0;
const RAIN_COOLS: f64 = 4.0;
/// Rain blows a fifth harder than the day around it (`weather::draw`).
const RAIN_WIND: f64 = 1.2;
/// A cold front passes about every six days: the chance of one in an hour.
/// It lifts the wind by half, turns it and drops the temperature.
const FRONT_AN_HOUR: f64 = 1.0 / 144.0;
const FRONT_WIND: f64 = 1.5;
const FRONT_COOLS: f64 = 6.0;
/// How often a cool rain comes on such a front.
const RAIN_ON_FRONT: f64 = 0.25;
/// The 30 minutes after the last strike, and how long the strikes go on
/// before it on average (real delays: 21 minutes to 5:48, most of them under
/// an hour and a half), and the longest.
const CLEAR: f64 = 30.0;
const STRIKES: f64 = 65.0;
const LONGEST: f64 = 330.0;

/// The hours a game takes, and its halftime.
fn length(level: Level) -> (f64, f64) {
    match level {
        Level::NFL => (3.2, 0.22),
        Level::HS => (2.6, 0.25),
        _ => (3.4, 0.33),
    }
}

/// The local hour by which a game has to be over (24 is midnight); the NFL
/// has none.
fn curfew(level: Level) -> f64 {
    match level {
        Level::NFL => f64::INFINITY,
        Level::HS => 24.0,
        _ => 24.5,
    }
}

/// The share of regulation played `t` hours after the kickoff.
fn share(level: Level, t: f64) -> f64 {
    let (all, half) = length(level);
    let one = (all - half) / 2.0;
    if t < one {
        0.5 * t / one
    } else if t < one + half {
        0.5
    } else {
        0.5 + 0.5 * (t - one - half) / one
    }
}

/// How the weather turns during a game that `wx` was drawn for. `along` is
/// the wind's way along the field at kickoff (`Conditions::wind_along`).
pub fn game_sky(slot: &Slot, wx: &Weather, along: f64) -> Sky {
    let mut sky = Sky::default();
    // A hurricane or a blizzard is there all day.
    if wx.severe.is_some() {
        return sky;
    }
    let key = slot.key ^ (slot.date.0 as u64) << 44;
    let u = |salt: u64| uniform(slot.seed ^ 0x5C1_0000 ^ salt, key);
    let (hours, _) = length(slot.level);
    // The day's rain runs on into a late overtime.
    let close = hours + 0.5;
    let at = |t: f64| share(slot.level, t);
    let turned = u(1) * 2.0 - 1.0;
    let now = Turn {
        temperature: wx.temperature,
        wind: wx.wind,
        wind_along: along,
        rain: wx.rain,
        snow: wx.snow,
        ..Turn::default()
    };
    if !(wx.rain || wx.snow) {
        let start = u(2) / FRONT_AN_HOUR;
        if start < hours && !matches!(slot.date.parts().1, 6..=8) {
            sky.push(Turn {
                at: at(start),
                temperature: wx.temperature - FRONT_COOLS,
                wind: (wx.wind * FRONT_WIND).max(wx.wind + 4.0),
                wind_along: turned,
                ..now
            });
        }
        return sky;
    }
    let warm = wx.temperature >= 60.0 && wx.dew_point >= 55.0;
    let mean = if wx.snow {
        SNOWFALL
    } else if warm {
        SHOWER
    } else {
        STEADY_RAIN
    };
    // A spell that meets the game is on at its kickoff or starts in it.
    let on = u(3) < mean / (mean + hours);
    let start = if on { 0.0 } else { u(4) * hours };
    let end = start - mean * u(5).max(1e-9).same_ln();
    let storm = wx.lightning;
    let dry = Turn { wind: wx.wind / RAIN_WIND, rain: false, snow: false, ..now };
    let mut wet = now;
    if !on {
        sky.push(dry);
        let falls = if storm {
            STORM_COOLS
        } else if wx.snow {
            0.0
        } else {
            RAIN_COOLS
        };
        wet.temperature = (wx.temperature - falls).max(wx.dew_point.min(wx.temperature));
        if storm || !warm && u(6) < RAIN_ON_FRONT {
            wet.wind_along = turned;
        }
    }
    let after = Turn { rain: false, snow: false, wind: dry.wind, ..wet };
    let mut lost = 0.0;
    if storm {
        let hold = (CLEAR - STRIKES * u(7).max(1e-9).same_ln()).min(LONGEST);
        lost = hold / 60.0;
        let mut back = if end <= start + lost { after } else { wet };
        back.at = at(start);
        back.hold = hold.round() as u16;
        // What is left has to fit before the night is over.
        let late = slot.hour + start + lost + (hours - start) > curfew(slot.level);
        if late && slot.if_late != Resume::Tonight {
            let d = slot.date.add(1);
            let noon = match slot.town {
                Some(town) => weather_in(slot.seed, slot.state, slot.code, town, d, 12),
                None => weather_at(slot.seed, slot.state, slot.code, d, 12),
            };
            sky.push(Turn {
                at: back.at,
                temperature: noon.temperature,
                wind: noon.wind,
                wind_along: u(8) * 2.0 - 1.0,
                rain: noon.rain,
                snow: noon.snow,
                hold: back.hold,
                // No game goes on under a hurricane or a blizzard either.
                resume: if noon.severe.is_some() { Resume::Never } else { slot.if_late },
            });
            return sky;
        }
        sky.push(back);
        if end <= start + lost {
            return sky;
        }
    } else if !on {
        sky.push(Turn { at: at(start), ..wet });
    }
    if end - lost < close {
        sky.push(Turn { at: at(end - lost), ..after });
    }
    sky
}

impl Turn {
    /// The field's conditions once the weather has turned.
    pub fn over(&self, c: Conditions) -> Conditions {
        Conditions {
            temperature: self.temperature,
            wind: self.wind,
            wind_along: self.wind_along,
            rain: self.rain,
            snow: self.snow,
            ..c
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One autumn Saturday or Friday in a football town.
    fn slot<'a>(key: u64, level: Level, code: &'a str, town: Option<&'a str>, date: Date, hour: f64) -> Slot<'a> {
        let state = crate::world::geo::state_index(code).unwrap();
        let if_late = if level == Level::NFL { Resume::Tonight } else { Resume::Tomorrow };
        Slot { seed: 7, key, level, state, code, town, date, hour, if_late }
    }

    fn drawn(s: &Slot) -> (Weather, Sky) {
        let wx = match s.town {
            Some(t) => weather_in(s.seed, s.state, s.code, t, s.date, s.hour as u32),
            None => weather_at(s.seed, s.state, s.code, s.date, s.hour as u32),
        };
        (wx, game_sky(s, &wx, 0.5))
    }

    /// The autumn games of 24 seasons in 24 states.
    fn sweep(level: Level, hours: &[f64]) -> Vec<(Weather, Sky)> {
        let states = [
            "AL", "AR", "CA", "CO", "FL", "GA", "IL", "IA", "KS", "KY", "LA", "MI", "MS", "MO", "NC", "NE", "OH", "OK",
            "PA", "SC", "TN", "TX", "VA", "WI",
        ];
        let mut out = Vec::new();
        for year in 2000..2024 {
            for week in 0..13 {
                for (i, code) in states.iter().enumerate() {
                    let hour = hours[(i + week as usize) % hours.len()];
                    let d = Date::ymd(year, 9, 2).add(week * 7);
                    // Six games in the state that day.
                    for game in 0..6u64 {
                        let key = game << 40 | (year as u64) << 16 | (week as u64) << 8 | i as u64;
                        out.push(drawn(&slot(key, level, code, None, d, hour)));
                    }
                }
            }
        }
        out
    }

    #[test]
    fn rain_comes_and_goes_and_dry_games_mostly_hold() {
        let all = sweep(Level::FBS, &[12.0, 15.5, 19.0]);
        let dry: Vec<_> = all.iter().filter(|x| !x.0.rain && !x.0.snow).collect();
        let fronts = dry.iter().filter(|x| !x.1.is_steady()).count() as f64 / dry.len() as f64;
        assert!((0.01..0.04).contains(&fronts), "a front in {:.1}% of dry games", 100.0 * fronts);
        let wet: Vec<_> = all.iter().filter(|x| x.0.rain && x.0.severe.is_none()).collect();
        // Dry at the kickoff, and rain that ends before the game does.
        let later = wet.iter().filter(|x| x.1.turns[0].is_some_and(|t| t.at == 0.0 && !t.rain && t.hold == 0)).count();
        let stops = wet
            .iter()
            .filter(|x| {
                let turns: Vec<_> = x.1.turns.iter().flatten().collect();
                turns.last().is_some_and(|t| !t.rain)
            })
            .count();
        let share = |n: usize| n as f64 / wet.len() as f64;
        println!("wet {} of {}, later {:.2}, stops {:.2}", wet.len(), all.len(), share(later), share(stops));
        assert!((0.4..0.75).contains(&share(later)), "{:.2} start dry", share(later));
        assert!((0.3..0.85).contains(&share(stops)), "{:.2} stop", share(stops));
        for (wx, sky) in &all {
            let turns: Vec<_> = sky.turns.iter().flatten().collect();
            assert!(turns.windows(2).all(|t| t[0].at <= t[1].at), "in order: {sky:?}");
            assert!(turns.iter().all(|t| t.wind >= 0.0 && t.temperature <= wx.temperature + 40.0));
        }
    }

    #[test]
    fn lightning_stops_games_as_often_and_as_long_as_real() {
        let read = |level, hours: &[f64]| {
            let all = sweep(level, hours);
            let mut held: Vec<u32> = all.iter().map(|x| x.1.delay()).filter(|&m| m > 0).collect();
            held.sort_unstable();
            let n = held.len() as f64;
            let late = all.iter().filter(|x| x.1.suspended()).count() as f64 / n;
            let short = held.iter().filter(|&&m| m < 90).count() as f64 / n;
            let kickoff =
                all.iter().filter(|x| x.1.turns[0].is_some_and(|t| t.hold > 0 && t.at == 0.0)).count() as f64 / n;
            println!(
                "{level:?}: held {:.2}% of games, median {} min, longest {}, under 90 {:.0}%, late starts {:.0}%, not finished that night {:.0}%",
                100.0 * n / all.len() as f64,
                held[held.len() / 2],
                held[held.len() - 1],
                100.0 * short,
                100.0 * kickoff,
                100.0 * late
            );
            assert!(held[0] >= 30 && short > 0.5);
            (n / all.len() as f64, late)
        };
        // About 23 a year, mostly college games (Holle and Flanagan,
        // 2010-2015): 2.7% of FBS's 850, 1.5% of FBS's and FCS's together.
        let (fbs, late) = read(Level::FBS, &[12.0, 15.5, 19.0]);
        assert!((0.014..0.030).contains(&fbs), "{:.1}% of FBS games", 100.0 * fbs);
        assert!(late < 0.2);
        let (_, late) = read(Level::HS, &[19.0]);
        assert!(late > 0.05);
        let (_, late) = read(Level::NFL, &[13.0, 16.0, 20.0]);
        assert_eq!(late, 0.0, "the NFL finishes the same night");
    }
}
