//! The pro league a class plays into: 32 teams with front offices, coaching
//! staffs and full depth charts. Only one high school class is simulated, so
//! everyone else on a roster is a background player: a rating and an age that
//! develop, age and leave like real veterans and are replaced by other classes'
//! draft picks and free agents. A class's players win and lose real depth chart
//! spots against them.

use crate::player::PlayingTime;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::{Rng, clamp, round_half_up};
use crate::same::Same;

pub const NFL_TEAM_NAMES: [&str; 32] = [
    "Arizona Cardinals",
    "Atlanta Falcons",
    "Baltimore Ravens",
    "Buffalo Bills",
    "Carolina Panthers",
    "Chicago Bears",
    "Cincinnati Bengals",
    "Cleveland Browns",
    "Dallas Cowboys",
    "Denver Broncos",
    "Detroit Lions",
    "Green Bay Packers",
    "Houston Texans",
    "Indianapolis Colts",
    "Jacksonville Jaguars",
    "Kansas City Chiefs",
    "Las Vegas Raiders",
    "Los Angeles Chargers",
    "Los Angeles Rams",
    "Miami Dolphins",
    "Minnesota Vikings",
    "New England Patriots",
    "New Orleans Saints",
    "New York Giants",
    "New York Jets",
    "Philadelphia Eagles",
    "Pittsburgh Steelers",
    "San Francisco 49ers",
    "Seattle Seahawks",
    "Tampa Bay Buccaneers",
    "Tennessee Titans",
    "Washington Commanders",
];

/// Depth chart slots per position on a 53-man roster: starters, the extra
/// players who rotate in on most snaps (third receiver, nickel corner, a
/// rotational pass rusher), and the total kept on the roster. One kicker,
/// one punter and one long snapper (fix list 1.11).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct DepthSlots {
    pub starters: usize,
    pub rotation: usize,
    pub roster: usize,
}

/// The most men who start at one position: three receivers, three inside.
const MOST_STARTERS: usize = 3;

pub fn depth_slots(pos: Position) -> DepthSlots {
    let (starters, rotation, roster) = match pos {
        Position::QB => (1, 0, 3),
        Position::RB => (1, 1, 4),
        Position::WR => (3, 1, 6),
        Position::TE => (1, 1, 3),
        Position::OT => (2, 0, 4),
        Position::IOL => (3, 0, 5),
        Position::EDGE => (2, 1, 5),
        Position::DT => (2, 1, 5),
        Position::LB => (2, 1, 5),
        Position::CB => (2, 1, 6),
        Position::S => (2, 0, 4),
        Position::K | Position::P | Position::LS => (1, 0, 1),
    };
    DepthSlots { starters, rotation, roster }
}

/// The same places in an offense that runs the option from the flexbone:
/// the fullback and two slotbacks start, with a man behind each, beside two
/// split ends. Every other spot, and every other offense, has the typical
/// places (`depth_slots`). `world::systems::Installed::places` and
/// `game::roster::GameTeam::places` pick between the two.
pub fn option_slots(pos: Position) -> DepthSlots {
    let typical = depth_slots(pos);
    match pos {
        Position::RB => DepthSlots { starters: 3, rotation: 3, ..typical },
        Position::WR => DepthSlots { starters: 2, rotation: 2, ..typical },
        _ => typical,
    }
}

/// The chance a man on a 53 in September is on no club's the next September,
/// by his age against the age men at his position walk away
/// (`career::retire_age`): about one in five until two years short of it,
/// then climbing to two in five. Fitted on every opening-week roster of
/// 2013-2025 (`data/real-world/draft_demand.json`, `leave_by_age`): one curve
/// serves every position, since a back's falls at 27 where a tackle's does at
/// 31.
pub fn leave_chance(pos: Position, age: f64) -> f64 {
    let past = age - crate::career::retire_age(pos);
    0.19 + 0.22 / (1.0 + (-(past + 0.7) / 0.8).same_exp())
}

/// The men a real club keeps at a position on its 53. A club dresses two
/// quarterbacks and fewer than half keep a third: 2.47 a club on opening day,
/// 2017-2025 (`data/real-world/draft_demand.json`, `places`). Counting three
/// jobs a club put quarterbacks at 6.4% of the places clubs draft for, against
/// 4.5% on the real rosters, and lifted every quarterback in a class. The
/// other positions keep about the places of a depth chart ([`depth_slots`]).
fn places_kept(pos: Position) -> f64 {
    if pos == Position::QB { 2.47 } else { depth_slots(pos).roster as f64 }
}

/// Practice squad places per team.
pub const PRACTICE_SQUAD: usize = 16;

/// A player on a depth chart: a background veteran, or one of the class (with its record index).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Member {
    pub rating: f64,
    pub age: u32,
    /// Set for a player from the simulated class: his record index.
    pub id: Option<u32>,
    /// Role and depth chart spot from the last camp.
    pub role: Option<PlayingTime>,
    pub depth: Option<String>,
}

impl Member {
    pub fn background(rating: f64, age: u32) -> Self {
        Member { rating, age, id: None, role: None, depth: None }
    }
    #[inline]
    pub(crate) fn on_roster(&self) -> bool {
        self.role != Some(PlayingTime::PracticeSquad)
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Team {
    pub id: usize,
    #[serde(deserialize_with = "crate::save::leaked")]
    pub name: crate::save::Text,
    /// Front office judgment (the GM), 1-20: how clearly the team sees players.
    pub draft_skill: f64,
    /// Owner, 1-20: patience, spending and stability.
    pub owner: f64,
    /// Head coach and staff, 1-20: how well players develop there.
    pub coaching: f64,
    pub depth: [Vec<Member>; POSITION_COUNT],
    /// Years the current coaching staff has been in place.
    pub staff_years: u32,
    /// In the world, the named head coach and coordinators (ids into the
    /// world's coaches; dynasty item 11.12). The class sim leaves them empty
    /// and keeps its own rough staff changes.
    pub head_coach: Option<usize>,
    pub oc: Option<usize>,
    pub dc: Option<usize>,
    /// Win shares of the world's NFL seasons, most recent last (11.12).
    pub win_share: Vec<f64>,
}

impl Team {
    /// How well run a team is, 1-20: GM, owner and coaching staff together.
    pub fn organisation(&self) -> f64 {
        (self.draft_skill + self.owner + self.coaching) / 3.0
    }

    /// Ratings of the roster (not practice squad) at a position, best first.
    pub(crate) fn roster_ratings(&self, pos: Position) -> Vec<(f64, u32)> {
        let mut v: Vec<(f64, u32)> =
            self.depth[pos.index()].iter().filter(|m| m.on_roster()).map(|m| (m.rating, m.age)).collect();
        v.sort_by(|a, b| b.0.same_cmp(&a.0));
        v
    }

    /// Average rating of the team's starters: roughly how good the team is this
    /// year. The long snapper is left out: he barely moves a team's strength,
    /// and leaving him out keeps the calibrated class sim as it was.
    pub fn strength(&self) -> f64 {
        let mut sum = 0.0;
        let mut n = 0;
        for pos in Position::ALL.into_iter().filter(|&p| p != Position::LS) {
            // The best of the room, without a list of it: every pick in every
            // trade reads this (`world::pro::pick_place`).
            let mut best = [f64::NEG_INFINITY; MOST_STARTERS];
            let jobs = &mut best[..depth_slots(pos).starters.min(MOST_STARTERS)];
            for m in self.depth[pos.index()].iter().filter(|m| m.on_roster()) {
                let mut r = m.rating;
                for b in jobs.iter_mut().filter(|b| **b < m.rating) {
                    std::mem::swap(b, &mut r);
                }
            }
            for &r in jobs.iter().filter(|r| r.is_finite()) {
                sum += r;
                n += 1;
            }
        }
        if n > 0 { sum / n as f64 } else { 0.0 }
    }

    /// The club's places at a position with nobody in them.
    fn empty_places(&self, pos: Position) -> f64 {
        let held = self.depth[pos.index()].iter().filter(|m| m.on_roster()).count();
        (places_kept(pos) - held as f64).max(0.0)
    }

    /// How many of the club's places at a position it has to fill in a year:
    /// those that stand empty, and the chance each man holding one is gone
    /// ([`leave_chance`]).
    pub fn openings(&self, pos: Position) -> f64 {
        let places = places_kept(pos);
        let held = self.roster_ratings(pos);
        // A place half the clubs keep counts half.
        let counts = |k: usize| (places - k as f64).clamp(0.0, 1.0);
        self.empty_places(pos)
            + held.iter().enumerate().map(|(k, &(_, age))| counts(k) * leave_chance(pos, age as f64)).sum::<f64>()
    }

    /// Weakest starter at a position (the spot a team most wants to fill): his rating and age.
    pub fn weakest_starter(&self, pos: Position) -> Option<(f64, u32)> {
        let best = self.roster_ratings(pos);
        let n = best.len().min(depth_slots(pos).starters);
        if n == 0 { None } else { Some(best[n - 1]) }
    }
}

/// What the league's clubs draft for: each position's share of the places
/// they have to fill ([`Team::openings`]), kickers, punters and long snappers
/// left out (a draft takes them on a scale of their own).
pub fn demand(teams: &[Team]) -> [f64; POSITION_COUNT] {
    demand_past(teams, &[])
}

/// [`demand`] with the men on no club's books counted, each as (position,
/// rating, age). A place that stands empty in the spring is no job for the
/// draft while a man who can hold it is on the market: clubs carry eight
/// receivers and five corners into April with corners enough unsigned, and
/// counted as a whole job each, the empty corner's places took the draft from
/// receivers. The best free men fill the empty places, those at least as good
/// as the last man there at the middle club of those deep enough to have one,
/// and a place one of them fills opens as often as one a club's own man holds
/// ([`leave_chance`]; proposed, not confirmed: he may be gone sooner).
pub fn demand_past(teams: &[Team], free: &[(Position, f64, u32)]) -> [f64; POSITION_COUNT] {
    let lines = if free.is_empty() { Vec::new() } else { depth_lines(teams) };
    let mut out = Position::ALL.map(|pos| {
        if pos.is_specialist() {
            return 0.0;
        }
        let open = teams.iter().map(|t| t.openings(pos)).sum::<f64>();
        let empty = teams.iter().map(|t| t.empty_places(pos)).sum::<f64>();
        // The deepest place any club holds: one nobody holds has no man to read (0).
        let line = lines.get(pos.index()).and_then(|l| l.iter().rfind(|&&x| x > 0.0)).copied().unwrap_or(f64::MAX);
        let mut men: Vec<(f64, u32)> = free.iter().filter(|m| m.0 == pos && m.1 >= line).map(|m| (m.1, m.2)).collect();
        men.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        open - men
            .iter()
            .enumerate()
            .map(|(k, &(_, age))| (empty - k as f64).clamp(0.0, 1.0) * (1.0 - leave_chance(pos, age as f64)))
            .sum::<f64>()
    });
    let all: f64 = out.iter().sum();
    if all > 0.0 {
        out.iter_mut().for_each(|x| *x /= all);
    }
    out
}

/// The league's middle weakest starter at each position: the line a club
/// reads its own against. Three men start at guard and center and one at
/// tight end, so the weakest of them is a lower number at every club, and on
/// one line for all positions every club would read a hole inside.
pub fn starter_lines(teams: &[Team]) -> [f64; POSITION_COUNT] {
    Position::ALL.map(|pos| {
        let mut v: Vec<f64> = teams.iter().filter_map(|t| t.weakest_starter(pos)).map(|x| x.0).collect();
        v.sort_by(f64::same_cmp);
        v.get(v.len() / 2).copied().unwrap_or(crate::career::STARTER_LINE)
    })
}

/// The league's middle man at each backup place at each position, best
/// first: the lines a club reads its own depth against
/// (`career::depth_need`).
pub fn depth_lines(teams: &[Team]) -> Vec<Vec<f64>> {
    Position::ALL
        .map(|pos| {
            let slots = depth_slots(pos);
            let held: Vec<Vec<(f64, u32)>> = teams.iter().map(|t| t.roster_ratings(pos)).collect();
            (slots.starters..slots.roster)
                .map(|k| {
                    let mut v: Vec<f64> = held.iter().filter_map(|h| h.get(k)).map(|x| x.0).collect();
                    v.sort_by(f64::same_cmp);
                    v.get(v.len() / 2).copied().unwrap_or(0.0)
                })
                .collect()
        })
        .to_vec()
}

/// Age at which a background veteran at a position typically leaves the game.
fn background_exit_age(pos: Position) -> f64 {
    match pos {
        Position::QB => 36.0,
        Position::RB => 29.0,
        Position::WR | Position::LB | Position::CB | Position::S => 31.0,
        Position::TE | Position::EDGE | Position::DT => 32.0,
        Position::OT | Position::IOL => 33.0,
        Position::K | Position::P | Position::LS => 38.0,
    }
}

/// Yearly rating change of a background player with age: what the years take
/// from the class's own men on average (`development`, "Ageing"), so a back
/// goes a year before a receiver and nobody falls faster every year forever.
fn background_ageing(pos: Position, age: u32) -> f64 {
    let shift = match pos {
        Position::CB | Position::S => -1.0,
        Position::QB => 3.0,
        Position::K | Position::P | Position::LS => 5.0,
        _ => 0.0,
    };
    let a = age as f64 - shift;
    if a < 25.0 {
        2.0
    } else if a < 28.0 {
        0.6
    } else if a < 30.0 {
        -0.6
    } else {
        -(1.4 + 0.7 * (a - 30.0).min(1.5))
    }
}

pub(crate) fn new_background(rng: &mut Rng, pos: Position, slot: usize, talent: f64, young: bool) -> Member {
    let DepthSlots { starters, rotation, .. } = depth_slots(pos);
    let mean = if slot < starters {
        78.0 + 3.0 * talent
    } else if slot < starters + rotation {
        73.0 + 2.0 * talent
    } else {
        69.0 + 1.5 * talent
    };
    let sd = if slot < starters { 4.5 } else { 3.5 };
    let age = if young {
        rng.normal(23.5, 1.5)
    } else if pos.is_specialist() {
        rng.normal(30.0, 4.0)
    } else {
        rng.normal(27.0, 3.0)
    };
    let rating = clamp(rng.normal(mean - if young { 2.0 } else { 0.0 }, sd), 55.0, 97.0);
    Member::background(rating, round_half_up(clamp(age, 21.0, 38.0)) as u32)
}

fn staff_rating(rng: &mut Rng, mean: f64, sd: f64) -> f64 {
    clamp(round_half_up(rng.normal(mean, sd)), 1.0, 20.0)
}

pub fn make_league(rng: &mut Rng) -> Vec<Team> {
    NFL_TEAM_NAMES
        .iter()
        .enumerate()
        .map(|(id, &name)| {
            let draft_skill = staff_rating(rng, 10.5, 3.5);
            let owner = staff_rating(rng, 10.5, 3.5);
            let coaching = staff_rating(rng, 13.0, 3.0);
            let staff_years = rng.int(0, 5) as u32;
            let mut team = Team {
                id,
                name,
                draft_skill,
                owner,
                coaching,
                depth: Default::default(),
                staff_years,
                head_coach: None,
                oc: None,
                dc: None,
                win_share: Vec::new(),
            };
            let talent = talent_of(&team, rng);
            // The long snapper draws from his own stream, so every other
            // player is the same as before he was added (fix list 1.11).
            let mut ls_rng = Rng::new(format!("nfl-long-snapper-{id}"));
            for pos in Position::ALL {
                let r: &mut Rng = if pos == Position::LS { &mut ls_rng } else { &mut *rng };
                team.depth[pos.index()] =
                    (0..depth_slots(pos).roster).map(|slot| new_background(r, pos, slot, talent, false)).collect();
            }
            team
        })
        .collect()
}

/// A new owner or general manager's rating, 1-20.
pub fn new_staff_rating(rng: &mut Rng) -> f64 {
    staff_rating(rng, 10.5, 3.5)
}

/// Roster talent a team tends to acquire: well-run teams find better players, with plenty of luck.
pub(crate) fn talent_of(team: &Team, rng: &mut Rng) -> f64 {
    0.5 * rng.normal(0.0, 1.0) + 0.5 * ((team.organisation() - 11.0) / 3.0)
}

/// One offseason for the background players: they age, develop or decline,
/// and leave (retirement, released, signed elsewhere); their places are filled
/// by other classes' rookies and free agents. Staffs get fired, more often
/// after bad years.
pub fn advance_league(teams: &mut [Team], rng: &mut Rng) {
    let mut strengths: Vec<f64> = teams.iter().map(Team::strength).collect();
    strengths.sort_by(f64::same_cmp);
    let bottom = strengths[7];
    for team in teams.iter_mut() {
        let weak = team.strength() <= bottom;
        team.staff_years += 1;
        // A world team with named coaches changes staff in the coaching carousel.
        let new_staff = rng.chance(if weak { 0.3 } else { 0.1 });
        if new_staff && team.head_coach.is_none() {
            team.coaching = staff_rating(rng, 13.0, 3.0);
            team.staff_years = 0;
        }
        if rng.chance(if weak { 0.15 } else { 0.05 }) {
            team.draft_skill = staff_rating(rng, 10.5, 3.5);
        }
        let talent = talent_of(team, rng);
        // The long snapper's own stream, seeded from the team as it stands.
        let state = team.depth.iter().flatten().map(|m| m.rating + m.age as f64).sum::<f64>();
        let mut ls_rng = Rng::new(format!("nfl-long-snapper-{}-{}", team.id, state.same_bits()));
        for pos in Position::ALL {
            let r: &mut Rng = if pos == Position::LS { &mut ls_rng } else { &mut *rng };
            let mut ranked = std::mem::take(&mut team.depth[pos.index()]);
            ranked.sort_by(|x, y| y.rating.same_cmp(&x.rating));
            let mut kept: Vec<Member> = Vec::with_capacity(ranked.len() + 2);
            let mut open: Vec<usize> = Vec::new();
            for (slot, mut m) in ranked.into_iter().enumerate() {
                if m.id.is_some() {
                    kept.push(m);
                    continue;
                }
                m.age += 1;
                m.rating = clamp(m.rating + background_ageing(pos, m.age) + r.normal(0.0, 2.0), 40.0, 97.0);
                let leaves =
                    m.age as f64 > background_exit_age(pos) + r.normal(0.0, 2.0) || m.rating < 60.0 || r.chance(0.12);
                if leaves {
                    open.push(slot);
                } else {
                    kept.push(m);
                }
            }
            // Fill back to a full depth chart. A team that loses a starter often
            // replaces him with someone a level down.
            let roster = depth_slots(pos).roster;
            // Practice squad players don't hold a place on the 53.
            let mut on_roster = kept.iter().filter(|m| m.on_roster()).count();
            let mut i = 0;
            while on_roster < roster {
                let slot = open.get(i).copied().unwrap_or(roster - 1);
                let s = if r.chance(0.65) { slot } else { (slot + 1).min(roster - 1) };
                let young = r.chance(0.6);
                kept.push(new_background(r, pos, s, talent, young));
                on_roster += 1;
                i += 1;
            }
            team.depth[pos.index()] = kept;
        }
    }
}
