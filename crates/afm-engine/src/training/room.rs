//! What the men beside him do to the work a man does on his own (open
//! careers, Cain 2026-12-26). The best worker in a room lifts it: he is there
//! first, the others see it and stay. A starter who coasts pulls it down: he
//! has the job without the work. How far he pulls it "depends on the level of
//! the teammates", in Cain's words: a contender picks up the slack, a bad team
//! can't. Nobody's nature moves, only his hours, and only while they share a
//! room.
//!
//! Real people do both. Supermarket cashiers work faster on a shift with a
//! fast one, most of all the slow ones, and only when he can see them (Mas and
//! Moretti, American Economic Review 2009). Football players run more beside
//! teammates who run more (Cohen-Zada, Dayag and Gershoni, Management Science
//! 2024). Air Force cadets in squadrons drawn by lot got fitter or less fit
//! with their friends, and the least fit moved them most (Carrell, Hoekstra
//! and West, Journal of Public Economics 2011), so a full pull is stronger
//! than a full lift here. No study sizes it for a position room: every size
//! is proposed, not confirmed.

#[cfg(test)]
mod tests;

use super::across::over;
use super::hours::{Row, Usual, drive, level, place, reach, spot_of, team_of, tier_of};
use crate::league::depth_slots;
use crate::player::{Level, Player, Trait};
use crate::same::Same;
use crate::world::World;
use std::collections::BTreeMap;

/// 0 up to `from`, 1 past `to`, and a smooth step between them.
pub(super) fn smooth(x: f64, from: f64, to: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What the best worker there is does to the hours of the man beside him,
/// as a logarithm: five hours become six.
const LIFT: f64 = 0.18;
/// What a starter who coasts takes from them when nobody carries his slack.
const PULL: f64 = 0.25;
/// How fast a better team around him carries it: half of it in the usual
/// team of a league, four fifths one spread of its teams above that.
const CARRIED: f64 = 1.5;

/// What a man brings to his room, 0 to 1 each way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Brings {
    /// His drive over the level's usual man's (`hours::drive`).
    drive: f64,
    lift: f64,
    pull: f64,
}

/// What the `k`th man of a room with `jobs` starters brings: how far his
/// drive is from the usual man's, how he is heard and where he stands on the
/// chart. A backup who coasts costs his room nothing: nobody looks to him.
fn brings(p: &Player, usual: f64, k: usize, jobs: usize) -> Brings {
    let drive = drive(&p.personality) - usual;
    let heard = smooth(p.personality.traits.get(Trait::Leadership), 6.0, 16.0);
    let stands = (1.0 - k as f64 / (jobs + 1) as f64).max(0.0);
    let pull = if k < jobs { smooth(-drive, 0.2, 0.9) * stands } else { 0.0 };
    Brings { drive, lift: smooth(drive, 0.25, 0.95) * heard * stands, pull }
}

/// How much of what a man does gets to one who is `apart` further the other
/// way: all of it from half a point of drive on, a third to one who works as
/// he does, none to one who already goes further.
fn gets_to(apart: f64) -> f64 {
    smooth(apart, -0.3, 0.5)
}

/// How much of it lands on this man. A veteran's habits are his own; a
/// professional minds a coaster less.
fn lands(p: &Player, level: Level) -> (f64, f64) {
    let open = reach(tier_of(level)) * (1.0 - 0.4 * smooth(f64::from(p.age), 22.0, 32.0));
    (open, open * (1.3 - 0.6 * smooth(p.personality.traits.get(Trait::Professionalism), 4.0, 18.0)))
}

/// What his room does to a man's own hours, as logarithms, and who does it,
/// by his place in `World::people`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub lift: f32,
    pub lifter: Option<u32>,
    pub pull: f32,
    pub puller: Option<u32>,
}

impl Room {
    pub fn moves(self) -> f64 {
        f64::from(self.lift) - f64::from(self.pull)
    }
}

/// The rooms of every level as they stand this week. Yours is read between
/// Mondays from the one the week was dealt with.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rooms {
    /// What his room does to the usual man's hours at each level, by
    /// `Level`. His level's pace has it already, so it counts as where
    /// everybody starts (`hours::read`) and no level speeds up or slows
    /// down.
    pub felt: Usual,
    /// How far teams' starters stand apart inside their leagues, by `Level`.
    spread: Usual,
    /// How good the usual team is that each high school, program and club
    /// plays, by its place in the world: its starters over the level's
    /// typical ones.
    around: [Vec<f32>; 3],
}

/// Fewer teams than this are no league to stand in: they play the teams
/// around it.
const LEAGUE: usize = 4;

/// The league a team plays in (a program's conference, a high school's
/// class in its state, all 32 clubs) and everybody around that.
fn leagues(w: &World, (kind, k): (u32, usize)) -> [(u32, u32, &str); 2] {
    match kind {
        0 => {
            let s = &w.high_schools[k];
            let state = s.state as u32;
            [(0, state << 8 | s.classification, ""), (1, state, "")]
        }
        1 => {
            let p = &w.programs[k];
            let own = if p.conference == "Independent" { "" } else { p.conference.as_str() };
            [(2, p.division as u32, own), (3, p.division as u32, "")]
        }
        _ => [(4, 0, ""); 2],
    }
}

/// A team's starters over the level's typical ones: their points together
/// and how many they are. `team` is its men by spot, the best first.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Side {
    sum: f64,
    men: f64,
}

impl Side {
    pub(super) fn read(level: Level, team: &[Row]) -> Side {
        let mut side = Side::default();
        for men in team.chunk_by(|a, b| a.0 == b.0) {
            let pos = spot_of(&men[0]);
            for m in men.iter().take(if pos.is_specialist() { 0 } else { depth_slots(pos).starters }) {
                side.sum += over(level, pos, m.1);
                side.men += 1.0;
            }
        }
        side
    }

    fn mean(self) -> f64 {
        self.sum / self.men.max(1.0)
    }
}

impl Rooms {
    /// How good each team's opponents are, from every man in the world by
    /// team and spot (`felt` waits for the rooms themselves).
    pub(super) fn read(w: &World, rows: &[Row]) -> Rooms {
        let mut out = Rooms {
            around: [w.high_schools.len(), w.programs.len(), w.clubs.len()].map(|n| vec![0.0; n]),
            ..Default::default()
        };
        let mut sides = Vec::new();
        let mut sums: BTreeMap<_, (f64, usize)> = BTreeMap::new();
        for team in rows.chunk_by(|a, b| team_of(a) == team_of(b)) {
            let p = &w.people[team[0].2 as usize];
            let Some((level, at)) = level(p, &w.programs).zip(super::hours::team(p).map(place)) else { continue };
            let mean = Side::read(level, team).mean();
            let [own, around] = leagues(w, at);
            for league in [Some(own), (around != own).then_some(around)].into_iter().flatten() {
                let all = sums.entry(league).or_default();
                *all = (all.0 + mean, all.1 + 1);
            }
            sides.push((level, at, mean));
        }
        let mut apart = [(0.0, 0.0); 5];
        for (level, at, mean) in sides {
            let [own, around] = leagues(w, at);
            let league = if sums[&own].1 >= LEAGUE { sums[&own] } else { sums[&around] };
            let usual = league.0 / league.1 as f64;
            if let Some(x) = out.around[at.0 as usize].get_mut(at.1) {
                *x = usual as f32;
            }
            let (sum, teams) = &mut apart[level as usize];
            *sum += (mean - usual).same_powi(2);
            *teams += 1.0;
        }
        out.spread = apart.map(|(sum, teams)| if teams > 0.0 { f64::sqrt(sum / teams) as f32 } else { 0.0 });
        out
    }

    /// How much of a coaster's slack nobody carries, 0 to 1: `him` over the
    /// typical starter of his spot, in a team with these starters. An
    /// average man takes his place, so a team isn't weak for being without
    /// him.
    fn slack(&self, level: Level, at: (u32, usize), side: Side, him: f64) -> f64 {
        let usual = self.around[at.0 as usize].get(at.1).copied().unwrap_or(0.0);
        let spread = f64::from(self.spread[level as usize]);
        if side.men < 2.0 || spread < 0.1 {
            return 0.5;
        }
        let rest = (side.sum - him - (side.men - 1.0) * f64::from(usual)) / side.men;
        1.0 / (1.0 + (CARRIED * rest / spread).same_exp())
    }

    /// What his room does to each man of one spot on a team, `men` the best
    /// first, beside the level's usual drive (`hours::drive`).
    pub(super) fn of(&self, w: &World, usual: f64, level: Level, side: Side, men: &[Row]) -> Vec<Room> {
        let pos = spot_of(&men[0]);
        let jobs = depth_slots(pos).starters;
        let man = |m: &Row| &w.people[m.2 as usize].player;
        let at = super::hours::team(&w.people[men[0].2 as usize]).map_or((2, usize::MAX), place);
        let all: Vec<Brings> = men
            .iter()
            .enumerate()
            .map(|(k, m)| {
                let mut b = brings(man(m), usual, k, jobs);
                if b.pull > 0.0 {
                    b.pull *= self.slack(level, at, side, over(level, pos, m.1));
                }
                b
            })
            .collect();
        // The one of the others who gets to him most.
        let most = |i: usize, size: fn(&Brings, f64) -> f64| {
            let mut best = (0.0, None);
            for (k, b) in all.iter().enumerate().filter(|&(k, _)| k != i) {
                let v = size(b, all[i].drive);
                if v > best.0 {
                    best = (v, Some(men[k].2));
                }
            }
            best
        };
        men.iter()
            .enumerate()
            .map(|(i, m)| {
                let (lift, lifter) = most(i, |b, own| b.lift * gets_to(b.drive - own));
                let (pull, puller) = most(i, |b, own| b.pull * gets_to(own - b.drive));
                let (up, down) = lands(man(m), level);
                Room { lift: (LIFT * lift * up) as f32, lifter, pull: (PULL * pull * down) as f32, puller }
            })
            .collect()
    }
}

/// Weeks a coach of yours has worked with a man before the staff can say how
/// he goes about it when nobody tells him to.
const SEEN: u16 = 4;

/// Whether your staff has seen enough of how man `i` works.
fn seen(w: &World, i: usize) -> bool {
    use crate::world::folk::bonds;
    let id = w.people[i].player.id;
    bonds::coaches_of(w, i).into_iter().any(|(c, _)| bonds::bond(w, id, c).is_some_and(|b| b.weeks >= SEEN))
}

/// What his room does to a man's hours, as his page says it. It names the
/// other man once your staff has seen how he works.
pub(super) fn words(w: &World, room: Room) -> String {
    let who = |k: Option<u32>| {
        k.map(|k| k as usize).filter(|&k| k < w.people.len() && seen(w, k)).map(|k| w.people[k].name.as_str())
    };
    let (lifter, puller) = (who(room.lifter), who(room.puller));
    if room.moves() > 0.0 {
        let first = match lifter {
            Some(n) => format!("He works beside {n}, who is always there first."),
            None => "Somebody in his room is always there first. Your staff hasn't seen enough to say who.".into(),
        };
        return match puller.filter(|_| f64::from(room.pull) > SHOWN) {
            Some(n) => format!("{first} {n}, who starts without the work, takes some of it back."),
            None => first,
        };
    }
    let first = match puller {
        Some(n) => format!("{n} starts without putting in the work, and he sees it."),
        None => {
            "Somebody in his room starts without putting in the work. Your staff hasn't seen enough to say who.".into()
        }
    };
    match lifter.filter(|_| f64::from(room.lift) > SHOWN) {
        Some(n) => format!("{first} {n} makes up for some of it."),
        None => first,
    }
}

/// What a man does to another's hours counts for the screens from here on (a
/// logarithm: a tenth of an hour in five).
const SHOWN: f64 = 0.02;

/// One man your staff sees move his room: which way, and how many of the
/// others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mover {
    pub man: usize,
    pub lifts: bool,
    pub others: usize,
}

/// Who lifts and who pulls each room of your team, as far as your staff has
/// seen (open careers): at most one each way a room, the one who moves the
/// most men.
pub fn movers(w: &World) -> Vec<Mover> {
    let Some(st) = w.training_team().filter(|_| w.open_development()) else { return Vec::new() };
    let mut counts: BTreeMap<(usize, bool), usize> = BTreeMap::new();
    for spot in super::hours::team_spots(w, &st.roster).into_values() {
        let r = spot.room;
        for (size, who, lifts) in [(r.lift, r.lifter, true), (r.pull, r.puller, false)] {
            if let Some(k) = who.filter(|_| f64::from(size) >= SHOWN) {
                *counts.entry((k as usize, lifts)).or_default() += 1;
            }
        }
    }
    let mut out: Vec<Mover> = Vec::new();
    for ((man, lifts), others) in counts {
        let pos = w.people[man].player.position;
        match out.iter_mut().find(|m| m.lifts == lifts && w.people[m.man].player.position == pos) {
            Some(m) if m.others >= others => {}
            Some(m) => *m = Mover { man, lifts, others },
            None => out.push(Mover { man, lifts, others }),
        }
    }
    out.retain(|m| seen(w, m.man));
    out
}
