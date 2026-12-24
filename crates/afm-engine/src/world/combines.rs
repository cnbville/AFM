//! The open combine circuit (national recruiting NR11,
//! `docs/design/national-recruiting.md`, "NR11: the open combine circuit"):
//! fourteen Sundays from February to June, each in a big football city, a
//! regional combine any high school kid may pay his way into, no invitation
//! asked. Everyone who comes is measured and tested, and the results are
//! public that night: every staff, every service and Find read them.
//!
//! Real: the Rivals combines of 2018 and 2019 ran 14 stops from Las Vegas
//! in February to St. Louis at the end of May with more than 18,000 kids
//! (Dallas 1,530 in 2018, Chicago more than 1,200, Miami nearly 1,000,
//! Charlotte more than 700), free or about $50, open to all; Nike's 2009
//! combines tested 14,000 at 17. The dates here follow the 2019 order
//! (proposed, not confirmed). The one circuit stands for every series of
//! its kind, so it runs every year.
//!
//! Who may be there from a college staff (`rule`): the NCAA took football
//! staffs out of testing events on 1 August 2006 (Proposal 2005-151). FBS
//! coaches have stayed out since. The FCS came back under its own bylaw
//! (13.1.7.4.3; read here from 2008, proposed, not confirmed), and Division
//! II and III, NAIA and junior college coaches do attend. A staff kept away
//! works from the results sheet and the film instead (`scouting::combines`).
//!
//! Every size without a source is the build's pick, proposed, not confirmed.

use serde::{Deserialize, Serialize};

use super::data::Division;
use super::season::key_uniform;
use super::{Person, World, geo};
use crate::calendar::{Date, Period, Weekday, recruiting_period};
use crate::rng::Rng;

/// One stop of the circuit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub date: Date,
    /// The city it is named for.
    pub city: &'static str,
    /// Its state's code, and the town its miles are counted from.
    pub state: &'static str,
    town: &'static str,
}

/// The circuit's stops as (month, which Sunday, city, state, town).
const STOPS: [(u32, u32, &str, &str, &str); 14] = [
    (2, 2, "Las Vegas", "NV", "Las Vegas"),
    (2, 4, "Los Angeles", "CA", "Los Angeles"),
    (3, 1, "Houston", "TX", "Houston"),
    (3, 2, "Miami", "FL", "Miami"),
    (3, 3, "Tampa", "FL", "Tampa"),
    (3, 4, "New Orleans", "LA", "New Orleans"),
    (4, 1, "Dallas", "TX", "Dallas"),
    (4, 3, "Atlanta", "GA", "Atlanta"),
    (4, 4, "Charlotte", "NC", "Charlotte"),
    (5, 1, "Washington", "DC", "Washington"),
    (5, 2, "Cincinnati", "OH", "Cincinnati"),
    (5, 3, "New Jersey", "NJ", "Piscataway"),
    (5, 4, "Chicago", "IL", "Chicago"),
    (6, 1, "St. Louis", "MO", "Saint Louis"),
];

/// How many stops the circuit has.
pub const COUNT: usize = STOPS.len();

/// The cities, in the circuit's order (Find's list).
pub const CITIES: [&str; COUNT] = [
    "Las Vegas",
    "Los Angeles",
    "Houston",
    "Miami",
    "Tampa",
    "New Orleans",
    "Dallas",
    "Atlanta",
    "Charlotte",
    "Washington",
    "Cincinnati",
    "New Jersey",
    "Chicago",
    "St. Louis",
];

/// A spring's stops, first to last.
pub fn stops(year: i32) -> [Stop; COUNT] {
    STOPS.map(|(m, n, city, state, town)| Stop { date: Date::nth_weekday(year, m, Weekday::Sun, n), city, state, town })
}

/// The stop held on a day, if any.
pub fn stop_on(d: Date) -> Option<Stop> {
    (d.weekday() == Weekday::Sun && (2..=6).contains(&d.month()))
        .then(|| stops(d.year()).into_iter().find(|s| s.date == d))
        .flatten()
}

impl Stop {
    /// Its place in the circuit's order.
    pub fn index(&self) -> usize {
        CITIES.iter().position(|&c| c == self.city).unwrap_or(0)
    }

    /// Its state, by index.
    pub fn state_index(&self) -> usize {
        geo::state_index(self.state).unwrap_or(0)
    }

    /// Where it is held.
    pub fn place(&self) -> (f64, f64) {
        geo::place(self.state_index(), self.town)
    }

    /// "the Dallas open combine".
    pub fn name(&self) -> String {
        format!("the {} open combine", self.city)
    }
}

// --- Who goes ----------------------------------------------------------------------------

/// How many combines a spring a kid the colleges already know goes to when
/// one is next door (stars, a Division I offer or a fast track time): he mostly
/// wants the invitation events, and one good test day is enough.
const KNOWN: f64 = 0.7;
/// The same for a kid nobody knows, at a typical drive: most never go, and
/// the ones who do go to be found. Sized on a full world to the real
/// circuit's 700 to 1,530 a stop (about 1,050 on average).
const UNKNOWN: f64 = 0.04;
/// How his ambition moves it: this much at 1, about 1 at the typical 10,
/// and as far up at 20.
const DRIVE: f64 = 0.3;
/// How strongly his state's football culture (7v7, spring ball, coaches who
/// push kids to be seen; `StateInfo::culture`) moves it: a kid in Florida
/// goes about twice as readily as one at the average, one in New York less
/// than half.
const CULTURE: f64 = 2.0;
/// A boy who hasn't made his varsity seldom tests for colleges.
const NO_VARSITY: f64 = 0.3;
/// Miles at which his wish to go has halved: a known kid travels further.
const HALF: (f64, f64) = (120.0, 200.0);
/// A trip up to this many miles is a day's drive any family can make; past
/// the second it is a flight, which only money pays for (as a camp's).
const TRIP: (f64, f64) = (250.0, 600.0);

/// Miles from where he plays to a stop.
pub fn miles(w: &World, p: &Person, stop: &Stop) -> f64 {
    let home = match w.high_schools.get(p.hs) {
        Some(h) => geo::place(h.state, &h.town),
        None => geo::place(p.home_state, ""),
    };
    geo::miles_between(home, stop.place())
}

/// How likely he is to go to a stop: how much he wants to be tested (his
/// ambition, his place on a varsity, or what the colleges know already),
/// how old he is, how far it is and what the trip costs his family.
/// `known` is a kid with stars, a Division I offer or a fast track time; `culture` is
/// his state's football culture (`StateInfo::culture`).
pub fn odds(p: &Person, age: f64, known: bool, miles: f64, culture: f64) -> f64 {
    let ambition = f64::from(p.player.personality.traits.ambition.clamp(1, 20));
    let want = if known {
        KNOWN
    } else {
        let varsity = if p.hs_lines.is_empty() { NO_VARSITY } else { 1.0 };
        UNKNOWN * varsity * (DRIVE + (1.0 - DRIVE) * ambition / 10.0) * (CULTURE * culture).exp()
    };
    let half = if known { HALF.1 } else { HALF.0 };
    let near = 1.0 / (1.0 + (miles / half).powi(3));
    let money = p.bg.money.clamp(0.0, 1.0);
    let fly = ((miles - TRIP.0) / (TRIP.1 - TRIP.0)).clamp(0.0, 1.0);
    // The fee and the drive are small money, a flight isn't.
    let pays = (0.6 + 0.4 * money) * (1.0 - fly) + money * fly;
    1.0 - (-want * age * near * pays).exp()
}

// --- What the day writes -------------------------------------------------------------------

/// One kid's posted results from a combine (his forty and split are in
/// `Times` with the same date): height, arm and hand to the eighth of an
/// inch, the vertical to the half inch, the drills to the hundredth.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub date: Date,
    /// Eighths of an inch.
    ht: u16,
    arm: u16,
    hand: u16,
    wing: u16,
    /// Pounds.
    lb: u16,
    /// Half inches.
    vertical: u16,
    /// Inches.
    broad: u16,
    /// Hundredths of a second.
    shuttle: u16,
    cone: u16,
}

impl Mark {
    /// His test day, measured and drilled as he is that day.
    pub fn take(p: &Person, d: Date, key: u64) -> Mark {
        let b = crate::body::body_now(&p.player);
        let seed = (key_uniform(key, u64::from(p.player.id)) * f64::from(u32::MAX)) as u32;
        let c = crate::body::combine(&p.player, &mut Rng::new(seed));
        let n = |x: f64, k: f64| (x * k).round() as u16;
        Mark {
            date: d,
            ht: n(b.height, 8.0),
            arm: n(b.arm, 8.0),
            hand: n(b.hand, 8.0),
            wing: n(b.wingspan, 8.0),
            lb: n(b.weight, 1.0),
            vertical: n(c.vertical, 2.0),
            broad: n(c.broad, 1.0),
            shuttle: n(c.shuttle, 100.0),
            cone: n(c.cone, 100.0),
        }
    }

    pub fn height(&self) -> f64 {
        f64::from(self.ht) / 8.0
    }
    pub fn weight(&self) -> f64 {
        f64::from(self.lb)
    }
    pub fn arm(&self) -> f64 {
        f64::from(self.arm) / 8.0
    }
    pub fn hand(&self) -> f64 {
        f64::from(self.hand) / 8.0
    }
    pub fn wingspan(&self) -> f64 {
        f64::from(self.wing) / 8.0
    }
    pub fn vertical(&self) -> f64 {
        f64::from(self.vertical) / 2.0
    }
    pub fn broad(&self) -> f64 {
        f64::from(self.broad)
    }
    pub fn shuttle(&self) -> f64 {
        f64::from(self.shuttle) / 100.0
    }
    pub fn cone(&self) -> f64 {
        f64::from(self.cone) / 100.0
    }
}

/// The name of the event a posted result is from: "the Dallas open
/// combine", "the national showcase". A regional time from before the open
/// circuit has no posted sheet, and stays "a regional showcase".
pub fn event_name(w: &World, id: u32, d: Date) -> String {
    match stop_on(d) {
        Some(s) if w.times.mark_on(id, d).is_some() => s.name(),
        _ if d == super::times::finals_day(d.year()) => "the national showcase".to_string(),
        _ => "a regional showcase".to_string(),
    }
}

// --- Who may be there ----------------------------------------------------------------------

/// The day football staffs were kept out of testing events.
fn closed() -> Date {
    Date::ymd(2006, 8, 1)
}

/// Whether the rule book lets a program's staff attend a combine on a day
/// (the module's notes).
pub fn rule(division: Division, d: Date) -> bool {
    match division {
        _ if d < closed() => true,
        Division::FBS => false,
        Division::FCS => d.year() >= 2008,
        _ => true,
    }
}

/// Whether your men may be at a combine on a day: the rule book, and a
/// recruiting period that lets them watch a kid off campus. Division I
/// keeps the calendar's contact and evaluation periods; below it only a
/// dead period shuts the road.
pub fn may_attend(w: &World, prog: usize, d: Date) -> bool {
    let div = w.programs[prog].division;
    let period = recruiting_period(&super::ground::week::beat::dates_for(w, d), d);
    rule(div, d)
        && match div {
            Division::FBS | Division::FCS => matches!(period, Period::Contact | Period::Evaluation),
            _ => period != Period::Dead,
        }
}
