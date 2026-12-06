//! The tape against the engine (developer's loop lane DL11): each kind of
//! snap's cue list (`tape::cues_of`) beside the ratings the match engine
//! really read for that man on that snap (`game::reads`), for every position
//! and every job on the tape. The test (`tests::tape_cues`) and the tool
//! (`tape_check`) read the same table.
//!
//! Only test builds and the `engine-reads` feature have it.

use rayon::prelude::*;

use crate::attributes::{ATTRIBUTE_COUNT, Attr};
use crate::game::stats::PlayType;
use crate::game::synthetic::synthetic_league;
use crate::game::{GameSetup, play_game, reads};
use crate::player::Level;
use crate::positions::Position;

use super::tape::{Role, job_on};

/// One position's job on the tape: how many snaps, and on how many the
/// engine read each rating for him, the tape showed it, and both.
#[derive(Clone, Debug)]
pub struct Row {
    pub pos: Position,
    pub role: Role,
    pub snaps: u32,
    pub read: [u32; ATTRIBUTE_COUNT],
    pub shown: [u32; ATTRIBUTE_COUNT],
    pub both: [u32; ATTRIBUTE_COUNT],
    /// On how many moving it changed the play (`reads::probe`).
    pub moved: [u32; ATTRIBUTE_COUNT],
    /// On how many it changed the play and the tape showed it.
    pub moved_shown: [u32; ATTRIBUTE_COUNT],
    /// On how many the engine read it before the snap (the call, the
    /// alignment, his assignment).
    pub before: [u32; ATTRIBUTE_COUNT],
    /// Where the engine read each rating in the play (the tool's
    /// read-out): the rating, the line of code and on how many snaps.
    pub sites: Vec<(Attr, String, u32)>,
}

impl Row {
    fn new(pos: Position, role: Role) -> Row {
        Row {
            pos,
            role,
            snaps: 0,
            read: [0; ATTRIBUTE_COUNT],
            shown: [0; ATTRIBUTE_COUNT],
            both: [0; ATTRIBUTE_COUNT],
            before: [0; ATTRIBUTE_COUNT],
            moved: [0; ATTRIBUTE_COUNT],
            moved_shown: [0; ATTRIBUTE_COUNT],
            sites: Vec::new(),
        }
    }
    fn add(&mut self, o: &Row) {
        self.snaps += o.snaps;
        for i in 0..ATTRIBUTE_COUNT {
            self.read[i] += o.read[i];
            self.shown[i] += o.shown[i];
            self.both[i] += o.both[i];
            self.before[i] += o.before[i];
            self.moved[i] += o.moved[i];
            self.moved_shown[i] += o.moved_shown[i];
        }
        for (a, at, k) in &o.sites {
            match self.sites.iter_mut().find(|x| x.0 == *a && x.1 == *at) {
                Some(x) => x.2 += k,
                None => self.sites.push((*a, at.clone(), *k)),
            }
        }
    }
}

/// Every position's every job on `games` games of a test league at a level
/// (the league's teams paired in turn, a seed a game), with the tape's own
/// rule for whose snaps they are: his side of the ball, kicks for everyone.
pub fn table(level: Level, games: usize, seed: u32, sites: bool, probe: bool) -> Vec<Row> {
    let league = synthetic_league(level, 16, seed);
    let n = league.len();
    let parts: Vec<Vec<Row>> = (0..games)
        .into_par_iter()
        .map(|g| {
            let (h, a) = (&league[g % n], &league[(g + 1 + g / n) % n]);
            let mut s = GameSetup::new(h, a, level, (seed as u64) << 20 ^ g as u64);
            s.record = true;
            reads::arm(true, sites, probe);
            let res = play_game(&s);
            let book = reads::take();
            reads::arm(false, false, false);
            let teams = [h, a];
            let pos_of = |id: u32| -> Option<(usize, Position)> {
                for (k, t) in teams.iter().enumerate() {
                    if let Some(p) = t.players.iter().find(|p| p.id == id) {
                        return Some((k, p.position));
                    }
                }
                None
            };
            let mut rows: Vec<Row> = Vec::new();
            for r in &res.stats.plays {
                if r.nullified || matches!(r.kind, PlayType::Kneel | PlayType::Spike | PlayType::NoPlay) {
                    continue;
                }
                let Some((_, fr)) = res.frames.iter().find(|x| x.0 == r.n) else { continue };
                if fr.len() < 6 {
                    continue;
                }
                let Some(read) = book.iter().rev().find(|b| b.n == r.n) else { continue };
                let kick =
                    matches!(r.kind, PlayType::Punt | PlayType::Kickoff | PlayType::FieldGoal | PlayType::ExtraPoint);
                for (mi, &(me, _, _)) in fr[0].players.iter().enumerate() {
                    let Some((side, pos)) = pos_of(me) else { continue };
                    let offense = matches!(
                        pos,
                        Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL
                    );
                    if !kick && !pos.is_specialist() && (r.offense == side) != offense {
                        continue;
                    }
                    let vmax = teams[side].players.iter().find(|p| p.id == me).map_or(0.0, |p| p.top_speed() as f32);
                    let job = job_on(r, fr, mi, me, side, &pos_of, pos, vmax);
                    let man = read.men.iter().find(|x| x.id == me).copied().unwrap_or_default();
                    let bits = man.before | man.play;
                    let row = match rows.iter_mut().position(|x| x.pos == pos && x.role == job.role) {
                        Some(k) => &mut rows[k],
                        None => {
                            rows.push(Row::new(pos, job.role));
                            rows.last_mut().unwrap()
                        }
                    };
                    row.snaps += 1;
                    for &(_, a, at, pre) in read.sites.iter().filter(|x| x.0 == me) {
                        let at = format!(
                            "{}{}:{}",
                            if pre { "pre " } else { "" },
                            at.file().rsplit('/').next().unwrap_or(""),
                            at.line()
                        );
                        match row.sites.iter_mut().find(|x| x.0 == a && x.1 == at) {
                            Some(x) => x.2 += 1,
                            None => row.sites.push((a, at, 1)),
                        }
                    }
                    let mut shown = 0u128;
                    for a in &job.cues {
                        shown |= 1 << a.index();
                    }
                    for i in 0..ATTRIBUTE_COUNT {
                        let (rd, sh) = (bits >> i & 1 == 1, shown >> i & 1 == 1);
                        row.read[i] += rd as u32;
                        row.shown[i] += sh as u32;
                        row.both[i] += (rd && sh) as u32;
                        row.before[i] += (man.before >> i & 1) as u32;
                        let mv = man.moved >> i & 1 == 1;
                        row.moved[i] += mv as u32;
                        row.moved_shown[i] += (mv && sh) as u32;
                    }
                }
            }
            rows
        })
        .collect();
    let mut out: Vec<Row> = Vec::new();
    for rows in parts {
        for r in rows {
            match out.iter_mut().find(|x| x.pos == r.pos && x.role == r.role) {
                Some(x) => x.add(&r),
                None => out.push(r),
            }
        }
    }
    out.sort_by_key(|r| (r.pos as u8, r.role as u8));
    out
}

/// A job with fewer snaps than this is too thin to judge.
pub const ROW_MIN: u32 = 40;
/// A rating that changes the play on at least this share of a job's snaps
/// when it moves (`reads::probe`) is one the job is about (proposed, not
/// confirmed) ...
pub const MOVED_MIN: f64 = 0.2;
/// ... when it does so this many points of the share more often than on
/// the position's quietest job, so a read every job of his has (his top
/// speed carrying him anywhere) isn't one job's (proposed, not confirmed).
pub const LIFT_MIN: f64 = 0.15;
/// The tape must show such a rating on at least this share of the snaps it
/// changed (proposed, not confirmed).
pub const SHOWN_WHEN_MOVED: f64 = 0.5;
/// A rating the tape shows on at least `MOVED_MIN` of a job's snaps must be
/// one the engine read for him, before the snap or in the play, on at least
/// this share of them (proposed, not confirmed). Presence, not the probe:
/// a catch reads his hands on every ball, though a nudge flips few catches.
pub const READ_WHEN_SHOWN: f64 = 0.5;

/// The reads that stay off the cue lists, each for its reason: layers over
/// every man's every snap, not one job's battle.
pub const LAYERS: [(Attr, &str); 7] = [
    (Attr::Speed, "his top speed carries him on every snap; the tape shows it when he runs flat out"),
    (Attr::Composure, "his nerve weighs every skill and habit under stress (craft, tendencies)"),
    (Attr::Concentration, "his focus through the crowd's noise and his tiredness on every snap"),
    (Attr::Discipline, "whether he does what the call asks (`Sim::obeys`); shown when he draws a flag"),
    (Attr::Competitiveness, "his fight in a close game on every snap"),
    (Attr::Physicality, "his edge on every collision; the film question reads it from his hits"),
    (Attr::Traffic, "the push between teammates' bodies on every step; shown where his job is in a crowd"),
];

/// Whether a rating is one of `LAYERS` or one film can't see at all
/// (`file::sees`): neither belongs on a cue list.
pub fn off_list(a: Attr) -> bool {
    LAYERS.iter().any(|x| x.0 == a) || super::super::file::sees(super::super::Kind::Film, a).is_none()
}

/// What is wrong with a job's list: a rating that decides the job's snaps
/// that the tape doesn't show, or one the tape shows that the engine doesn't
/// read for him.
#[derive(Clone, Debug, PartialEq)]
pub enum Miss {
    Unseen { pos: Position, role: Role, attr: Attr, moved: f64, lift: f64, shown_when_moved: f64 },
    Unread { pos: Position, role: Role, attr: Attr, shown: f64, read_when_shown: f64 },
}

impl std::fmt::Display for Miss {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Miss::Unseen { pos, role, attr, moved, lift, shown_when_moved } => write!(
                f,
                "{} {:?}: {} changes {:.0}% of snaps ({:+.0} over his quietest job), shown on {:.0}% of them",
                pos.name(),
                role,
                attr.label(),
                100.0 * moved,
                100.0 * lift,
                100.0 * shown_when_moved
            ),
            Miss::Unread { pos, role, attr, shown, read_when_shown } => write!(
                f,
                "{} {:?}: {} shown on {:.0}% of snaps, read on {:.0}% of them",
                pos.name(),
                role,
                attr.label(),
                100.0 * shown,
                100.0 * read_when_shown
            ),
        }
    }
}

/// The mismatches in a table.
pub fn misses(rows: &[Row]) -> Vec<Miss> {
    let mut out = Vec::new();
    let judged: Vec<&Row> = rows.iter().filter(|r| r.snaps >= ROW_MIN).collect();
    for r in &judged {
        let n = r.snaps as f64;
        for a in Attr::ALL {
            let i = a.index();
            let (mv, sh) = (r.moved[i] as f64, r.shown[i] as f64);
            // His quietest job: the floor every job of his shares.
            let floor = judged
                .iter()
                .filter(|x| x.pos == r.pos && x.role != r.role)
                .map(|x| x.moved[i] as f64 / x.snaps as f64)
                .fold(f64::INFINITY, f64::min);
            let lift = mv / n - if floor.is_finite() { floor.min(mv / n) } else { 0.0 };
            if !off_list(a)
                && mv / n >= MOVED_MIN
                && lift >= LIFT_MIN
                && (r.moved_shown[i] as f64) / mv < SHOWN_WHEN_MOVED
            {
                out.push(Miss::Unseen {
                    pos: r.pos,
                    role: r.role,
                    attr: a,
                    moved: mv / n,
                    lift,
                    shown_when_moved: r.moved_shown[i] as f64 / mv,
                });
            }
            if sh / n >= MOVED_MIN && (r.both[i] as f64) / sh < READ_WHEN_SHOWN {
                out.push(Miss::Unread {
                    pos: r.pos,
                    role: r.role,
                    attr: a,
                    shown: sh / n,
                    read_when_shown: r.both[i] as f64 / sh,
                });
            }
        }
    }
    out
}

/// The table as text: each job, then every rating the engine read or the
/// tape showed on a tenth of its snaps, with the three shares.
pub fn text(rows: &[Row]) -> String {
    let mut s = String::new();
    for r in rows {
        let n = r.snaps.max(1) as f64;
        s += &format!("\n{} {:?}: {} snaps\n", r.pos.name(), r.role, r.snaps);
        let mut list: Vec<Attr> = Attr::ALL
            .into_iter()
            .filter(|a| (r.read[a.index()].max(r.shown[a.index()]).max(r.moved[a.index()])) as f64 / n >= 0.1)
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse((r.moved[a.index()], r.read[a.index()])));
        for a in list {
            let i = a.index();
            s += &format!(
                "  {:<22} read {:>3.0}%  moved {:>3.0}%  shown {:>3.0}%  moved+shown {:>3.0}%",
                a.label(),
                100.0 * r.read[i] as f64 / n,
                100.0 * r.moved[i] as f64 / n,
                100.0 * r.shown[i] as f64 / n,
                100.0 * r.moved_shown[i] as f64 / n
            );
            // The lines of code that read it most, on a tenth of the snaps.
            let mut at: Vec<&(Attr, String, u32)> =
                r.sites.iter().filter(|x| x.0 == a && !x.1.starts_with("pre ") && x.2 as f64 / n >= 0.1).collect();
            at.sort_by_key(|x| std::cmp::Reverse(x.2));
            for x in at.iter().take(4) {
                s += &format!("  {} {:.0}%", x.1, 100.0 * x.2 as f64 / n);
            }
            s += "\n";
        }
        // Before the snap: what the call and the alignment read of him.
        let pre: Vec<Attr> = Attr::ALL.into_iter().filter(|a| r.before[a.index()] as f64 / n >= 0.1).collect();
        if !pre.is_empty() {
            s += "  before the snap:";
            for a in pre {
                s += &format!(" {} {:.0}%", a.label(), 100.0 * r.before[a.index()] as f64 / n);
                let mut at: Vec<&(Attr, String, u32)> =
                    r.sites.iter().filter(|x| x.0 == a && x.1.starts_with("pre ") && x.2 as f64 / n >= 0.1).collect();
                at.sort_by_key(|x| std::cmp::Reverse(x.2));
                for x in at.iter().take(2) {
                    s += &format!(" [{}]", &x.1[4..]);
                }
                s += ";";
            }
            s += "\n";
        }
    }
    s
}
