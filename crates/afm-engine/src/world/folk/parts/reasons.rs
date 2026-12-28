//! Reasons: a broken promise judged person by person (custom promises,
//! section 9; Cain: "it depedns on the reasoing").
//!
//! A reason is something he did between your word and your act: his
//! conduct (team rules broken, suspensions, arrests and court cases), his
//! effort (your position coach's flag), his progress (your staff's roster
//! call on him) and his grades (academically ineligible). Each person who
//! hears of the break weighs it by what they can see and by who they are:
//! him by how he owns his trouble (`talk_points::stance`'s weights, read
//! as an expected share), his family by what is public, what you told them
//! and what his side tells them, the room by what happens in practice, and
//! the trail as his family tells it. A good reason shrinks the cost, never
//! to nothing: cost x (1 - 0.8 x how justified it looks). Sizes proposed,
//! not confirmed.

use super::{TOLD_FAMILY, TOLD_HIM};
use crate::calendar::{Date, date_text};
use crate::player::Trait;
use crate::same::Same;
use crate::world::World;
use crate::world::folk::persona::{self, Them};
use crate::world::folk::roster_call::Move;
use crate::world::folk::rules::Response;
use crate::world::folk::talks::{Promise, PromiseTo};

/// A good reason takes off at most this share of the cost.
pub const REASON_MAX: f64 = 0.8;

/// How a broken promise lands on each person who hears of it: each a
/// share of the cost (1 is all of it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weigh {
    pub him: f32,
    pub family: f32,
    pub room: f32,
    pub trail: f32,
    /// A kept part pays this share of a kept promise.
    pub kept: f32,
    /// His family heard it, so it is their promise too: their key in
    /// `folk.mine`.
    pub family_key: Option<u64>,
}

impl Weigh {
    pub const FULL: Weigh = Weigh { him: 1.0, family: 1.0, room: 1.0, trail: 1.0, kept: 1.0, family_key: None };
}

/// One thing he did, with its strength 0-1 and whether anyone can see it.
#[derive(Clone, Debug, PartialEq)]
pub struct Did {
    pub date: Date,
    pub strength: f64,
    pub public: bool,
    pub words: String,
}

/// His conduct between two days: your rulings on team rules (public once
/// he sat a game for it), your rulings on his arrests and his court cases
/// (public).
pub fn conduct(w: &World, i: usize, from: Date, to: Date) -> Vec<Did> {
    let id = w.people[i].player.id;
    let within = |d: Date| d >= from && d <= to;
    let mut v = Vec::new();
    for r in w.folk.rules.rulings.iter().filter(|r| r.id == id && within(r.date)) {
        let s = r.response.severity();
        let strength = match s {
            0 => 0.1,
            1 => 0.25,
            2 => 0.35,
            3 => 0.5,
            4 | 5 => 0.7,
            _ => 1.0,
        };
        let sat =
            matches!(r.response, Response::BenchGame | Response::Suspend(_) | Response::Indefinite | Response::Dismiss);
        v.push(Did {
            date: r.date,
            strength,
            public: sat,
            words: format!("a team rule broken on {}", date_text(r.date)),
        });
    }
    // Once a case, however often you ruled on it.
    let mut cases = Vec::new();
    for a in w.folk.rules.arrests.iter().filter(|a| a.id == id && within(a.case)) {
        if cases.contains(&a.case) {
            continue;
        }
        cases.push(a.case);
        v.push(Did {
            date: a.case,
            strength: 0.9,
            public: true,
            words: format!("{} on {}", a.charge, date_text(a.case)),
        });
    }
    let courts = w.folk.courts.open.iter().chain(w.folk.courts.closed.iter());
    for c in courts.filter(|c| c.id == id && within(c.opened)) {
        if v.iter().any(|x| x.date == c.opened) {
            continue;
        }
        v.push(Did {
            date: c.opened,
            strength: 0.9,
            public: true,
            words: format!("{} on {}", c.what, date_text(c.opened)),
        });
    }
    v
}

/// The reasons found on him between your word and your act.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// Conduct everyone can see (an arrest, a case, a game he sat).
    pub public: f64,
    /// Team rules broken that only the room saw.
    pub rules: f64,
    /// Your position coach's flag on his effort (the room sees practice).
    pub effort: f64,
    /// Your staff's read that he isn't getting there (your staff only).
    pub progress: f64,
    /// Academically ineligible.
    pub grades: f64,
    pub words: Vec<String>,
}

impl Found {
    pub fn any(&self) -> bool {
        self.public + self.rules + self.effort + self.progress + self.grades > 0.0
    }
}

/// What he did between two days, by kind and strength.
pub fn found(w: &World, i: usize, from: Date, to: Date) -> Found {
    let mut f = Found::default();
    let id = w.people[i].player.id;
    for d in conduct(w, i, from, to) {
        if d.public {
            f.public = (f.public + d.strength).min(1.0);
        } else {
            f.rules = (f.rules + d.strength).min(1.0);
        }
        f.words.push(d.words);
    }
    let flags = w
        .training
        .notes
        .iter()
        .filter(|n| n.id == id && n.dept == "position" && n.text.contains("prepared two weeks running"))
        .filter(|n| n.date >= from && n.date <= to)
        .count();
    if flags > 0 {
        f.effort = (0.4 * flags as f64).min(0.8);
        f.words.push(format!(
            "your position coach flagged his effort {}",
            if flags == 1 { "once".into() } else { format!("{flags} times") }
        ));
    }
    if let Some(c) = w.career.as_ref().map(|k| k.coach)
        && let Some(call) = crate::world::folk::roster_call::seat_call(w, i, c)
    {
        f.progress = match call.mv {
            Move::MoveOn => 0.6,
            Move::Over => 0.3,
            Move::Keep => 0.0,
        };
        if f.progress > 0.0 {
            f.words.push("your staff's read: he won't reach the bar for his spot in his time".into());
        }
    }
    let q = &w.people[i];
    if q.cal.spring_ineligible || q.cal.fall_ineligible {
        f.grades = 0.8;
        f.words.push("he's academically ineligible".into());
    }
    f
}

/// How far he owns his own trouble, 0-1: the share of the time his stance
/// would be to own it (half for playing it down), from the weights
/// `talk_points::stance` draws with, read as a softmax over its noise.
pub fn owns(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    let tr = &p.player.personality.traits;
    let z = |t: Trait| tr.z(t);
    let trust = p.trust as f64 - 0.5;
    let weights = [
        (1.0, 0.4 + 0.5 * z(Trait::Professionalism) + 0.6 * trust - 0.3 * z(Trait::Ego) + 0.3),
        (0.5, 0.2 + 0.3 * z(Trait::Ego) - 0.2 * z(Trait::Professionalism)),
        (0.1, -0.1 + 0.3 * z(Trait::Ego) - 0.4 * z(Trait::Professionalism) - 0.4 * trust),
        (0.0, -0.1 + 0.5 * z(Trait::Temper) + 0.3 * z(Trait::Ego) - 0.3 * trust),
    ];
    let t = 0.3;
    let top = weights.iter().map(|x| x.1).fold(f64::MIN, f64::max);
    let ex: Vec<(f64, f64)> = weights.iter().map(|&(a, x)| (a, ((x - top) / t).same_exp())).collect();
    let sum: f64 = ex.iter().map(|x| x.1).sum();
    (ex.iter().map(|x| x.0 * x.1).sum::<f64>() / sum).clamp(0.0, 1.0)
}

/// The share of the cost a reason takes off for a person who finds it
/// justified `j` (0-1).
fn share(j: f64) -> f32 {
    (1.0 - REASON_MAX * j.clamp(0.0, 1.0)) as f32
}

/// How a broken promise to him lands on each person, from the reasons
/// between your word and your act (`act`). `heard`: his family heard it
/// (a promise of parts made in front of them), so it is theirs too.
pub fn weigh(w: &World, p: &Promise, i: usize, act: Date) -> Weigh {
    let PromiseTo::Player(id) = p.to else { return Weigh::FULL };
    let f = found(w, i, p.made, act);
    let shape = p.shape.as_deref();
    let told = shape.map_or(0, |s| s.told);
    let told_him =
        told & TOLD_HIM != 0 || w.folk.mine.told_straight.iter().any(|x| x.0 == id && x.1 >= p.made && x.1 <= act);
    let told_family = told & TOLD_FAMILY != 0;
    let heard = shape.is_some_and(|s| s.family);
    let parent = persona::meetings::parent(w, id);
    let key = persona::makeup::key(parent);
    let mut weigh = Weigh { family_key: heard.then_some(key), ..Weigh::FULL };
    if !f.any() {
        return weigh;
    }
    let own = owns(w, i);
    // Him: he knows what he did; your staff's read only as far as you told
    // him, and he doubts it.
    let him = f.public.max(f.rules).max(f.effort).max(f.grades).max(f.progress * if told_him { 0.7 } else { 0.35 });
    // His family: what is public, what you told them, and his side of the
    // rest as far as he owns it.
    let side = if told_family { 1.0 } else { own };
    let fam_seen =
        f.public.max(f.rules.max(f.effort).max(f.grades) * side).max(f.progress * if told_family { 1.0 } else { 0.0 });
    let fam_trust = persona::makeup::trust(w, parent);
    let fam = fam_seen * (0.8 + 0.4 * (fam_trust - 0.5)).clamp(0.5, 1.0);
    // The room: what happens in the building, some of a slow climb.
    let room = f.public.max(f.rules).max(f.effort).max(f.grades).max(0.5 * f.progress) * 0.9;
    weigh.him = share(him * own);
    weigh.family = share(fam);
    weigh.room = share(room);
    weigh.trail = share(fam);
    weigh
}

/// The real reason, in words, for a person told it: what was found.
pub fn words(w: &World, i: usize, from: Date, to: Date) -> Vec<String> {
    found(w, i, from, to).words
}

/// His family's key and trust read (for a promise his family heard).
pub fn family_of(w: &World, id: u32) -> (Them, u64) {
    let parent = persona::meetings::parent(w, id);
    (parent, persona::makeup::key(parent))
}
