//! What a man knows of his team's playbook: his years in it. A playbook is
//! the system its caller installed, as he calls it: a new caller from
//! outside brings his own words and calls even in the same system, and a
//! new system is known only as far as it shares the old one (S5). A man's
//! years on the team before the playbook changed count at what carried
//! over, so a new staff's playbook is new to the veterans too, and a
//! transfer, at any level, starts again at his new school.

use super::Person;
use super::Stage;
use super::coach::Employer;
use super::systems::{Installed, Kind, overlap};

/// What carries over when a new caller from outside the staff keeps the
/// system: the scheme's concepts stay, his words, checks and calls are
/// new (proposed, not confirmed). A man promoted from the staff keeps the
/// playbook's words, so all of it carries.
pub const NEW_CALLER_CARRY: f64 = 0.75;

/// What carries over at a high school when a new head coach arrives: he
/// brings his own system and words, and the old one's is not kept (the
/// systems' typical overlap; proposed, not confirmed).
pub const HS_NEW_COACH_CARRY: f64 = 0.5;

/// A side's playbook changing (offense or defense): the first season of
/// the new one and the share of the one before it that carried over.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Change {
    pub season: i16,
    pub carry: f32,
}

impl Default for Change {
    fn default() -> Self {
        Change { season: i16::MIN, carry: 1.0 }
    }
}

/// Each side's last three changes (offense, defense), newest first. A
/// college career is five years at most, so three changes cover it; the
/// years before the third carry at all three.
pub type Changes = [[Change; 3]; 2];

/// Whether coach `c` coached for `employer` in the season before `season`
/// (on its staff in any role), so he knows its playbook's words.
fn coached_here(w: &super::World, c: usize, employer: Employer, season: i32) -> bool {
    let coach = &w.coaches[c];
    let before = season - 1;
    coach.job.as_ref().is_some_and(|j| j.employer == employer && j.first_season() <= before)
        || coach.history.iter().any(|s| s.employer == employer && s.from <= before && s.to >= before)
}

/// What of each side's playbook (offense, defense) carries from `old` into
/// `new` for `employer`'s season `season`: 1 with the same system and
/// caller (or a caller from the staff), `NEW_CALLER_CARRY` with the same
/// system and a new caller from outside, the systems' overlap with a new
/// system. The defense is its front's and coverage's lower.
pub fn carry(w: &super::World, old: &Installed, new: &Installed, employer: Employer, season: i32) -> [f64; 2] {
    let mut known = [1.0f64, 1.0];
    for kind in [Kind::Offense, Kind::Front, Kind::Shell] {
        let k = kind as usize;
        let Some(was) = old.by[k] else { continue };
        let start = kind.range().start;
        let (cur, pick) = (old.slot(kind) - start, new.slot(kind) - start);
        let c = if cur != pick {
            overlap(kind, cur, pick)
        } else {
            match new.by[k] {
                Some(by) if by != was && !coached_here(w, by, employer, season) => NEW_CALLER_CARRY,
                _ => 1.0,
            }
        };
        let side = if kind == Kind::Offense { 0 } else { 1 };
        known[side] = known[side].min(c);
    }
    known
}

/// Puts the install from `old` to `new` on the books: each side's share
/// known this season (`off_known`, `def_known`) and, when it changed, the
/// change in the side's history.
pub fn record(w: &super::World, old: &Installed, new: &mut Installed, employer: Employer, season: i32) {
    let known = carry(w, old, new, employer, season);
    put(old, new, known, season);
}

/// Puts each side's share known (`known`, offense and defense) on `new`
/// and, where it is under 1, the change in the side's history after
/// `old`'s.
pub fn put(old: &Installed, new: &mut Installed, known: [f64; 2], season: i32) {
    (new.off_known, new.def_known) = (known[0], known[1]);
    new.changes = old.changes;
    for (side, &c) in known.iter().enumerate() {
        if c < 1.0 {
            push(&mut new.changes[side], Change { season: season as i16, carry: c as f32 });
        }
    }
}

fn push(h: &mut [Change; 3], c: Change) {
    if h[0].season == c.season {
        // Changed twice before one season (your call at the meeting): the
        // season's carry is the lower.
        h[0].carry = h[0].carry.min(c.carry);
        return;
    }
    h.rotate_right(1);
    h[0] = c;
}

/// How much of a season `s` on the team counts toward today's playbook:
/// what carried over at each change after it.
pub fn weight(h: &[Change; 3], s: i32) -> f64 {
    h.iter().filter(|c| c.season as i32 > s).map(|c| c.carry as f64).product()
}

/// His years in his team's playbook on his side of the ball before
/// `season`: each of his seasons on the team (a year he practised and sat
/// counts) weighed by what carried over of the playbook since. A college
/// player's college roster rows, a pro's seasons with his club, a high
/// schooler's seasons at his school; 0 for anyone else.
pub fn years(w: &super::World, p: &Person, season: i32) -> f64 {
    let side = if super::systems::offense(p.player.position) { 0 } else { 1 };
    match p.stage {
        Stage::College => {
            let Some(c) = p.college else { return 0.0 };
            let Some(prog) = w.programs.get(c) else { return 0.0 };
            let mut seen: Vec<i32> = p.college_staff.iter().filter(|s| s.1 == c && s.0 < season).map(|s| s.0).collect();
            seen.dedup();
            seen.iter().map(|&s| weight(&prog.installed.changes[side], s)).sum()
        }
        Stage::Pro => {
            let Some(c) = p.pro.as_ref() else { return 0.0 };
            let Some(t) = c.team else { return 0.0 };
            let Some(club) = w.clubs.get(t) else { return 0.0 };
            let mut seen: Vec<i32> =
                c.seasons.iter().filter(|s| s.team == Some(t) && s.year < season).map(|s| s.year).collect();
            seen.dedup();
            seen.iter().map(|&s| weight(&club.installed.changes[side], s)).sum()
        }
        Stage::HighSchool | Stage::PrepSchool => {
            let h = p.hs;
            let n = school_years(p, season);
            let hist = hs_changes(w, h, side);
            (season - n as i32..season).map(|s| hist.iter().map(|h| weight(h, s)).product::<f64>()).sum()
        }
        _ => 0.0,
    }
}

/// His seasons at his high school before `season`: since he enrolled
/// there (`Person::hs_since`), else since he was 14.
pub fn school_years(p: &Person, season: i32) -> u32 {
    let from_14 = p.player.age.saturating_sub(14);
    if p.hs_since > 0 { (season - p.hs_since as i32).clamp(0, from_14 as i32) as u32 } else { from_14 }
}

/// A high school's playbook changes on one side: its head coach's arrival
/// (`HS_NEW_COACH_CARRY` for the years before him) and, at your school,
/// the system changes your camps put in.
fn hs_changes(w: &super::World, h: usize, side: usize) -> Vec<[Change; 3]> {
    let mut out = Vec::with_capacity(2);
    let school = w.high_schools.get(h);
    if let Some(c) = school.and_then(|s| s.coach)
        && let Some(j) = w.coaches[c].job.as_ref().filter(|j| j.employer == Employer::HighSchool(h))
    {
        let mut a = [Change::default(); 3];
        a[0] = Change { season: j.first_season() as i16, carry: HS_NEW_COACH_CARRY as f32 };
        out.push(a);
    }
    if w.seat_school() == Some(h)
        && let Some((_, inst)) = w.plans.hs_install
    {
        out.push(inst.changes[side]);
    }
    out
}

/// What he knows of his team's playbook going into a game, 0 to the cap:
/// `base` plus `per` for each year in it, this season counting as `now`.
pub fn known(years: f64, now: f64, base: f64, per: f64, cap: f64) -> f64 {
    (base + per * (years + now)).clamp(0.0, cap)
}
