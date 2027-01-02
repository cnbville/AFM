//! Where an offer stands with a recruit or a transfer (recruit negotiation,
//! `docs/design/recruit-negotiation.md`, items 1, 2 and 9).
//!
//! One read for every place that asks "how does my offer stand with him":
//! the talk's offer and its confirm card, the recruit's file and the portal
//! file, his family's answer on its day and the commit rule itself. It
//! weighs your program with the money you put in (and any give the talk
//! adds, as appeal) against every other school on his list, the same sums
//! his signing day and the portal's decision day weigh:
//!
//! - **The lead**: your appeal less the best other school's (behind the
//!   leader it is negative). With nobody else after him, he weighs your
//!   offer against waiting for one: the old fixed lead (`HS_ALONE`) at the
//!   money a school of yours usually offers him, plus what your offer adds
//!   above it and what you've done that a visit or a promise adds. Before,
//!   a sole offer's lead was the fixed number whatever you put in, so no
//!   money and no visit could ever bring a kid with one offer to commit.
//!   A transfer with nobody else after him is read the same way, against
//!   what a school of your level usually offers a man like him in the
//!   portal (`portal::ALONE` at `recruiting::portal_usual`).
//! - **His bar**: how far he must lead before he commits to you on the spot
//!   (`college::hs_bar`, a transfer's `portal::bar`). Clearing it is the
//!   same-day yes; under it the talk stays open.
//! - **Your staff's read** of it, in words and as a meter: coarse, honest
//!   and at times a notch off (a staff hears the race, it doesn't see the
//!   sums). Four bands: well short, in the mix, close, clearly ahead.
//!
//! Every size here is Claude's (proposed, not confirmed).

use super::{college, portal};
use crate::same::Same;
use crate::world::recruiting as rec;
use crate::world::season::key_normal;
use crate::world::{Stage, World};

/// Behind the leader by this much or more, in appeal points: well short.
/// About a sold official visit and a half. Proposed, not confirmed.
pub const WELL_SHORT: f64 = 0.03;
/// Ahead of the next school by this much or more: clearly ahead (a sold
/// official visit and a bit). Under it, ahead is close: it's between you
/// and them. Proposed, not confirmed.
pub const CLEAR: f64 = 0.025;
/// How far off your staff's read of the lead can be, one spread of it in
/// appeal points, drawn once a week for each kid: enough to put the words
/// a notch off near a band's edge, never far. Proposed, not confirmed.
pub const READ_NOISE: f64 = 0.006;

/// Your staff's read of where an offer stands, worst to best.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    WellShort,
    InTheMix,
    Close,
    ClearlyAhead,
}

impl Band {
    /// The read in words, with the next school's name when it helps.
    pub fn words(self, next: Option<&str>) -> String {
        match (self, next) {
            (Band::WellShort, Some(n)) => format!("Well short: {n} is well ahead for him"),
            (Band::WellShort, None) => "Well short of what he wants".into(),
            (Band::InTheMix, Some(n)) => format!("In the mix, behind {n}"),
            (Band::InTheMix, None) => "In the mix".into(),
            (Band::Close, Some(n)) => format!("Close: it's between you and {n}"),
            (Band::Close, None) => "Close".into(),
            (Band::ClearlyAhead, _) => "Clearly ahead of the others".into(),
        }
    }

    /// The meter's colour: good, warn or bad.
    pub fn tone(self) -> &'static str {
        match self {
            Band::ClearlyAhead | Band::Close => "good",
            Band::InTheMix => "warn",
            Band::WellShort => "bad",
        }
    }
}

/// Where an offer stands with him.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OfferRead {
    /// Your appeal less the best other school's (negative behind the
    /// leader), in appeal points; alone, your lead over waiting.
    pub lead: f64,
    /// How far he must lead to commit to you on the spot.
    pub bar: f64,
    /// The best other school on his list, and the money it offers him.
    pub next: Option<usize>,
    pub next_money: f64,
    /// A transfer (the portal's race and bar).
    pub transfer: bool,
}

impl OfferRead {
    /// He'd commit to you today on this (a place in your class aside).
    pub fn commits(&self) -> bool {
        self.lead >= self.bar
    }

    /// Your offer leads his list by at least `margin` (alone, it always
    /// does: nobody else is after him).
    pub fn leads(&self, margin: f64) -> bool {
        self.next.is_none() || self.lead >= margin
    }

    /// The band a lead reads as.
    pub fn band_of(lead: f64, alone: bool) -> Band {
        match lead {
            _ if alone => Band::ClearlyAhead,
            l if l >= CLEAR => Band::ClearlyAhead,
            l if l >= 0.0 => Band::Close,
            l if l > -WELL_SHORT => Band::InTheMix,
            _ => Band::WellShort,
        }
    }
}

/// Whether he is a transfer (in the portal from a college), as the read
/// weighs him.
pub fn is_transfer(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    p.cal.portal.is_some() && p.stage != Stage::HighSchool
}

/// Where an offer from program `j` stands with recruit or transfer `i`,
/// with `money` his yearly money from you (None: what you offer him today)
/// and `lift` what the rest of the offer adds, in appeal points. None when
/// your program isn't in a transfer's race.
pub fn read(w: &World, i: usize, j: usize, money: Option<f64>, lift: f64) -> Option<OfferRead> {
    let mut r = plain(w, i, j, money, lift)?;
    // A date you put on his offer: from the day he answers it, what waiting
    // would cost him counts (`deadlines`, exploding offers).
    if !r.transfer {
        r.bar = crate::world::deadlines::yours::bar_today(w, i, j, r.bar, r.next);
    }
    Some(r)
}

/// [`read`] against his own bar alone, whatever day is on the offer.
pub(crate) fn plain(w: &World, i: usize, j: usize, money: Option<f64>, lift: f64) -> Option<OfferRead> {
    if is_transfer(w, i) { transfer(w, i, j, money, lift, false) } else { recruit(w, i, j, money, lift) }
}

/// A high school recruit: his list with your program on it.
fn recruit(w: &World, i: usize, j: usize, money: Option<f64>, lift: f64) -> Option<OfferRead> {
    let p = &w.people[i];
    let mut schools: Vec<usize> = p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).collect();
    schools.extend(p.cal.commit.map(|c| c.0));
    schools.extend(p.cal.signed.map(|s| s.program));
    schools.push(j);
    schools.sort_unstable();
    schools.dedup();
    let a = rec::appeals(w, i, &schools, money.map(|m| (j, m)));
    let k = schools.iter().position(|&x| x == j)?;
    let mine = a[k] + lift;
    let next = schools.iter().zip(&a).filter(|(x, _)| **x != j).max_by(|x, y| x.1.same_cmp(y.1).then(y.0.cmp(x.0)));
    let lead = match next {
        Some((_, best)) => mine - best,
        None => {
            // Waiting for another offer: what a school of yours usually
            // offers him, with the visit he took counted on your side
            // (it's yours, not his wait's).
            // It would come from another staff, so what you or a coach you
            // sent make of your own dollar (`dealing::said`) isn't in it.
            let usual = rec::usual_nil_offer(w, j, i) / crate::world::dealing::said(w, j, i);
            let mut wait = rec::appeals(w, i, &[j], Some((j, usual)))[0];
            if p.cal.visits.iter().any(|v| v.0 == j && v.2 == crate::world::Visit::Official) {
                wait -= rec::official_lift(w, i, j);
            }
            college::HS_ALONE + mine - wait
        }
    };
    let next_school = next.map(|x| *x.0);
    Some(OfferRead {
        lead,
        bar: college::hs_bar(w, i),
        next: next_school,
        next_money: next_school.map_or(0.0, |x| rec::offer_money(w, x, i)),
        transfer: false,
    })
}

/// Where your offer stands with a transfer once there is a place for him,
/// whatever your roster holds today: what forcing his signing reads
/// (`portal::take_yes`).
pub fn with_a_place(w: &World, i: usize, j: usize) -> Option<OfferRead> {
    transfer(w, i, j, None, 0.0, true)
}

/// A transfer: the portal's race with your money in it, against his bar.
fn transfer(w: &World, i: usize, j: usize, money: Option<f64>, lift: f64, place: bool) -> Option<OfferRead> {
    let race = rec::portal_race_at(w, i, j, money, place);
    let mine = race.iter().find(|r| r.0 == j)?.1 + lift;
    let next = race.iter().filter(|r| r.0 != j).max_by(|x, y| x.1.same_cmp(&y.1).then(y.0.cmp(&x.0)));
    // Alone: your offer against waiting in the portal for another one,
    // what a school of your level usually offers a man like him there with
    // the visit he took counted on your side, as a recruit's wait is read.
    // Before, the lead was the fixed number whatever you put in, so your
    // money never moved a transfer nobody else was after.
    let lead = match next {
        Some(n) => mine - n.1,
        None => portal::ALONE + mine - rec::portal_wait(w, i, j, place)?,
    };
    Some(OfferRead {
        lead,
        bar: portal::bar(w, i),
        next: next.map(|n| n.0),
        // What it pays him, not what its coaches make of it (`dealing`).
        next_money: next.map_or(0.0, |n| n.2 / crate::world::dealing::said(w, n.0, i)),
        transfer: true,
    })
}

/// Your staff's read of the lead: the true one, a notch off at times (one
/// draw a week for each kid, so it doesn't change line to line).
pub fn staff_lead(w: &World, i: usize, r: &OfferRead) -> f64 {
    let week = (w.today.0 / 7) as u64;
    let id = w.people[i].player.id as u64;
    r.lead + READ_NOISE * key_normal(w.options.seed as u64 ^ 0x0FFE_4EAD ^ week << 24, id)
}

/// Your staff's read: its band, and the meter (0 far off, 1 at his number
/// to commit today). The meter is full only when he would commit: the
/// staff's notch off moves the words and the fill, never his answer.
pub fn staff_read(w: &World, i: usize, r: &OfferRead) -> (Band, f64) {
    let lead = staff_lead(w, i, r);
    let b = r.bar.max(1e-6);
    let m = ((lead + b) / (2.0 * b)).clamp(0.0, 1.0);
    let m = if r.commits() { 1.0 } else { m.min(0.95) };
    let band = if r.commits() { Band::ClearlyAhead } else { OfferRead::band_of(lead, r.next.is_none()) };
    (band, m)
}

/// The read for the screens: the band's words, its tone, the meter and
/// whether he'd commit today on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub band: Band,
    pub words: String,
    pub tone: &'static str,
    pub meter: f64,
    pub commits: bool,
}

/// [`staff_read`] in words for a screen or a card.
pub fn shown(w: &World, i: usize, r: &OfferRead) -> Shown {
    let (band, meter) = staff_read(w, i, r);
    let next = r.next.map(|k| w.program_name(k).to_string());
    let mut words = band.words(next.as_deref());
    if r.commits() {
        words = "There: he'd commit to you today".into();
    } else if band == Band::ClearlyAhead {
        words.push_str(", short of what he needs to commit today");
    }
    Shown { band, words, tone: if r.commits() { "good" } else { band.tone() }, meter, commits: r.commits() }
}
