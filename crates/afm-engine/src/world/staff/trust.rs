//! An assistant's trust in his head coach, and what it does when a job
//! comes up (people gap 7): another job he weighs (`staff::weigh_offer`),
//! a longer deal ([`signs`]) and following a head coach to a new team
//! (`staff::bring_his_staff`, your own offer in `folk::hiring::weigh`). One
//! read for every staff at every level: yours from the trust the world
//! keeps (`Mine.trust`, which your promises, talks, rulings and overrules
//! move), any other head coach's from what the world keeps of the two men:
//! the years they've worked together, whose tree he came up in, how the
//! head coach treats his people and how the two get on. Nothing new is
//! stored.
//!
//! Before, your assistants' trust was moved by some forty actions and read
//! by none of the three. Trust is one part of a job among many: a clear
//! promotion, a much bigger program or real money still wins.
//!
//! Every size here is proposed, not confirmed.

use super::holder;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::folk::coach_key;
use crate::world::folk::persona::manner;
use crate::world::season::key_normal;

/// The trust a typical assistant has in his head coach: no pull either way,
/// so a staff that gets on as most do loses men as before.
pub(crate) const TYPICAL: f64 = 0.6;

/// What trust is worth on a move, in the prestige points an offer is
/// weighed in, from none (0) to all of it (1): a man who has lost faith
/// (0.2) reads a job 0.028 better, about a hot seat's push or a trip home;
/// one who'd go through a wall for him (0.95) reads it 0.025 worse. A
/// step up to coordinator is 0.05 and a first head job 0.12.
pub(crate) const PULL: f64 = 0.07;

/// What trust is worth on the chance he follows his head coach to a new
/// college (`bring_his_staff`: 55% for the typical man, five of nine on
/// the 20 real staffs in `staff-and-coaches.md`).
pub(crate) const FOLLOW: f64 = 1.0;

/// What an assistant's trust in a head coach who isn't you starts from the
/// day they first work together, set so the world's assistants read
/// [`TYPICAL`] on average.
const START: f64 = 0.4;

/// How much of his manner's landing on a man shows in his trust: the same
/// push out the door (up to 0.03 of pull) and hold (0.015) as when it was
/// weighed on its own (coach voice).
const MANNER: f64 = 0.6 / PULL;

/// The measure's switch: `AFM_STAFF_TRUST=off` weighs every job as it was
/// before (the before arm of the world measure).
pub(crate) fn on() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("AFM_STAFF_TRUST").map_or(true, |v| v != "off"));
    *ON
}

/// His head coach today, when he is an assistant with one.
pub(crate) fn his_head(w: &World, c: usize) -> Option<usize> {
    let job = w.coaches.get(c)?.job?;
    if job.role == Role::HeadCoach {
        return None;
    }
    holder(w, job.employer, Role::HeadCoach).filter(|&h| h != c)
}

/// The years `c` has worked as an assistant under `head`, over every staff
/// they shared, the one today included.
pub(crate) fn years_under(w: &World, c: usize, head: usize) -> f64 {
    let spans = |k: usize, as_head: bool| -> Vec<(Employer, i32, i32)> {
        let Some(co) = w.coaches.get(k) else { return Vec::new() };
        let mut v: Vec<(Employer, i32, i32)> = co
            .history
            .iter()
            .filter(|s| (s.role == Role::HeadCoach) == as_head)
            .map(|s| (s.employer, s.from, s.to))
            .collect();
        if let Some(j) = co.job.filter(|j| (j.role == Role::HeadCoach) == as_head) {
            v.push((j.employer, j.since, w.year));
        }
        v
    };
    let (his, theirs) = (spans(c, false), spans(head, true));
    let mut n = 0;
    for a in &his {
        for b in theirs.iter().filter(|b| b.0 == a.0) {
            n += (a.2.min(b.2) - a.1.max(b.1)).max(0);
        }
    }
    f64::from(n)
}

/// His trust in head coach `head`, 0-1. In you, the trust the world keeps
/// from everything you've done; in anyone else, and in you before the world
/// keeps any, what the two men's records and makeup say.
pub(crate) fn in_head(w: &World, c: usize, head: usize) -> f64 {
    let you = w.career.as_ref().is_some_and(|k| k.coach == head);
    if you && let Some(t) = w.folk.mine.trust_of(coach_key(c)) {
        return f64::from(t);
    }
    // Time together builds it, most of it in the first few years.
    let years = 0.2 * (1.0 - (-years_under(w, c, head) / 3.0).same_exp());
    let tree = if w.coaches[c].mentor == Some(head) { 0.05 } else { 0.0 };
    // How the two get on: what no record shows, the same every time it's
    // asked.
    let pair = 0.1 * key_normal(w.options.seed as u64 ^ 0x57AF_7257, (c as u64) << 32 ^ head as u64);
    let talks = if you { 0.0 } else { clamp(MANNER * f64::from(manner::head_lands(w, c, head)), -0.43, 0.21) };
    clamp(START + years + tree + pair + talks, 0.05, 0.95)
}

/// What trust adds to the pull of a job with `to` for a man in his: his
/// trust in the head coach there, when he has worked for him, against his
/// trust in the one he has. With why, when it pushes him out. A job on his
/// own staff leaves nobody.
pub(crate) fn pull(w: &World, c: usize, to: Employer) -> Vec<(f64, String)> {
    let mut out = Vec::new();
    let Some(job) = w.coaches[c].job.filter(|j| j.employer != to) else { return out };
    if let Some(h) = his_head(w, c) {
        let by = PULL * (TYPICAL - in_head(w, c, h));
        let why = if by <= 0.0 {
            String::new()
        } else if manner::offer_pull(w, c).is_some_and(|m| m.0 > 0.0) {
            "a head coach who goes at him and his guys".to_string()
        } else {
            "a head coach he doesn't trust".to_string()
        };
        out.push((by, why));
    }
    // An old boss calls (the invitation to come with him, wherever he is
    // now).
    if let Some(h) = holder(w, to, Role::HeadCoach)
        && h != c
        && Some(h) != holder(w, job.employer, Role::HeadCoach)
        && years_under(w, c, h) > 0.0
    {
        out.push((PULL * (in_head(w, c, h) - TYPICAL), format!("a chance to work for {} again", w.coaches[h].name)));
    }
    out
}

/// How far a man is from signing a longer deal with his head coach at
/// `raise` (the new pay over the old): over 0 he signs. The typical man
/// does; one who has stopped trusting his head coach wants to stay free to
/// go, unless he is a loyal man or the money is good. A man past 50 wants
/// the years.
fn sign_lean(w: &World, c: usize, raise: f64) -> f64 {
    let Some(h) = his_head(w, c) else { return 1.0 };
    let co = &w.coaches[c];
    let wary = 0.1 * key_normal(w.options.seed as u64 ^ 0x51_67ED ^ ((w.year as u64) << 24), c as u64);
    0.35 + 1.5 * (in_head(w, c, h) - TYPICAL)
        + 0.02 * (co.personality.loyalty - 10.0)
        + 0.6 * raise.max(0.1).same_ln()
        + if co.age >= 50 { 0.05 } else { 0.0 }
        + wary
}

/// Whether he signs for more years at `raise` (the new pay over the old).
pub(crate) fn signs(w: &World, c: usize, raise: f64) -> bool {
    !on() || sign_lean(w, c, raise) > 0.0
}

/// The raise that would get him to sign for more years, when one within
/// reason (half again his pay) would.
pub(crate) fn sign_price(w: &World, c: usize) -> Option<f64> {
    let short = -sign_lean(w, c, 1.0);
    let raise = ((short.max(0.0) + 0.01) / 0.6).same_exp();
    (raise <= 1.5).then_some(raise)
}
