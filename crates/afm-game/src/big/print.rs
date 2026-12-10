//! The watch's fingerprints (big actions, lane A1): one number each for
//! every roster, every staff, every contract and every offer in the world,
//! read before and after a command. A command that changes one and is not
//! in the table made a move nobody was asked about.
//!
//! Only what a move changes is read: who is on which team and in which
//! job, the deals that bind them and the offers out. Ratings, moods, notes
//! and plans are left out, so a screen that reads or plans never trips it.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io;
use std::mem::discriminant;

use afm_engine::world::World;
use serde::Serialize;

use super::Kind;

/// The four fingerprints, in `Kind::ALL`'s order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Print([u64; 4]);

impl Print {
    /// The first part that differs between two prints.
    pub fn changed(&self, now: &Print) -> Option<Kind> {
        Kind::ALL.iter().zip(self.0.iter().zip(now.0.iter())).find(|(_, (a, b))| a != b).map(|(k, _)| *k)
    }
}

/// A writer that feeds a hasher, for the parts that are easiest read whole.
struct Feed<'a>(&'a mut DefaultHasher);

impl io::Write for Feed<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn whole<T: Serialize>(h: &mut DefaultHasher, v: &T) {
    let _ = serde_json::to_writer(Feed(h), v);
}

/// A list read as who is in it, not in what order: a depth chart or a
/// board moved around is no move.
fn sorted<T: Ord + Clone>(v: &[T]) -> Vec<T> {
    let mut v = v.to_vec();
    v.sort();
    v
}

/// The world's four fingerprints.
pub fn of(w: &World) -> Print {
    let (mut roster, mut staff, mut contract, mut offer) =
        (DefaultHasher::new(), DefaultHasher::new(), DefaultHasher::new(), DefaultHasher::new());
    w.people.len().hash(&mut roster);
    for p in &w.people {
        // Who he plays for, at every level.
        discriminant(&p.stage).hash(&mut roster);
        p.college.hash(&mut roster);
        p.hs.hash(&mut roster);
        p.cal.cut.is_some().hash(&mut roster);
        p.cal.portal.is_some().hash(&mut roster);
        // The offers out to him and his word.
        p.cal.offers.hash(&mut offer);
        p.cal.early_offers.len().hash(&mut offer);
        whole(&mut offer, &p.cal.commit);
        // What binds him: his signing, his scholarship, his pro deal.
        whole(&mut contract, &p.cal.signed);
        // His NIL deal: a multi-year deal signed binds him as a pro deal
        // does (lane L6; the yearly numbers on your desk are plans, paid
        // on 1 July).
        whole(&mut contract, &p.cal.nil_deal);
        p.later.walk_on.hash(&mut contract);
        if let Some(c) = p.pro.as_ref() {
            c.team.hash(&mut roster);
            discriminant(&c.status).hash(&mut roster);
            c.on_waivers.hash(&mut roster);
            whole(&mut contract, &c.contract);
            whole(&mut contract, &c.rfa);
        }
    }
    for pr in &w.programs {
        sorted(&pr.roster).hash(&mut roster);
        (pr.head_coach, pr.oc, pr.dc, pr.sideline, pr.position_coaches).hash(&mut staff);
        let s = &pr.support;
        for head in [&s.strength, &s.medical, &s.analytics, &s.academic, &s.engagement] {
            (&head.name, head.since).hash(&mut staff);
        }
        (s.boss, s.people.len()).hash(&mut staff);
    }
    for c in &w.clubs {
        sorted(&c.roster).hash(&mut roster);
        for s in &c.scouts {
            (&s.name, s.key, s.since).hash(&mut staff);
        }
    }
    w.coaches.len().hash(&mut staff);
    for c in &w.coaches {
        whole(&mut staff, &c.job);
        whole(&mut staff, &c.junior);
        c.retired.hash(&mut staff);
    }
    for h in &w.scouting.own.personnel {
        h.is_some().hash(&mut staff);
    }
    // Draft picks change hands in trades; the live draft's board is whose
    // pick each slot is and how far it has run.
    let picks = &w.market.picks;
    let mut owners: Vec<_> = picks.owner.iter().collect();
    owners.sort();
    owners.hash(&mut roster);
    (picks.trades.len(), picks.comp.len(), &picks.forfeited).hash(&mut roster);
    if let Some(l) = w.scouting.live.as_ref() {
        (l.run.next, l.run.swaps.len()).hash(&mut roster);
        for b in &l.run.board {
            b.0.hash(&mut roster);
        }
    }
    // Your portal offers live on your desk alone (a recruit's are on his
    // own list above; the board only mirrors them, and fills itself from
    // them the first time you open it). A desk left from an old job holds
    // nothing live: it starts over when you next open it.
    let fo = &w.front_office.college;
    let mine = fo.program.is_some() && fo.program == w.seat.and_then(|s| s.program);
    let portal: Vec<_> = fo.portal.iter().filter(|t| mine && t.offered.is_some()).map(|t| (t.id, t.offered)).collect();
    sorted(&portal).hash(&mut offer);
    Print([roster.finish(), staff.finish(), contract.finish(), offer.finish()])
}
