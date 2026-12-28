//! What last season left on a man's log, for the day an open career starts.
//! No world keeps logs before that day, but its books keep every college and
//! NFL player's season (`world::tally`): his carries by gap, his routes and
//! his targets by depth, his blocks, his rushes, his coverage snaps and where
//! he lined up for them, and what his team called and saw. So a power back is
//! one on your first morning, and his first spring follows the seasons he
//! just had. What no book keeps, such as how often a tackle met a bull rush,
//! stays the usual man's share. A book holds his games and none of his
//! practices, and the world's games may have been played on an older engine
//! than today's, so his season is read beside the men who played his spot
//! that year (`beside`): their average man starts as today's usual one, and
//! he starts as far from it as he stood from them. A high school's book is
//! only a box score, so a boy starts with what his school's system asks of
//! him and logs his own plays from his next game on.

use super::Job::*;
use super::*;
use crate::calendar::Date;
use crate::game::playbook::{Family, PASS_CONCEPTS, PassDepth, RUN_CONCEPTS};
use crate::same::Same;
use crate::world::division_level;
use crate::world::tally::depth::{self, Dc, dslot};
use crate::world::tally::expect::run_gap;
use crate::world::tally::{players, teams};
use std::collections::HashMap;

/// What a team called in a season and what it saw: the part of its plays
/// that were dropbacks, the parts of its runs that were gap runs, reads and
/// runs to the outside, the parts of its dropbacks that were screens and
/// throws off a run-pass option, and the parts of its dropbacks, and of
/// those against it, that came with man coverage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Called {
    passes: f64,
    gap: f64,
    reads: f64,
    outside: f64,
    screens: f64,
    rpo: f64,
    saw_man: f64,
    played_man: f64,
}

impl Called {
    pub(super) fn of(t: &teams::Season) -> Called {
        let plays = |k: &str| t.cells.get(k).map_or(0.0, |v| f64::from(v[0]));
        let man = |side: char| {
            let [man, zone] = ["man", "zone"].map(|c| plays(&format!("{side}|coverage|{c}")));
            man / (man + zone).max(1.0)
        };
        let mut c = Called {
            reads: plays("o|rpo|run"),
            rpo: plays("o|rpo|pass"),
            saw_man: man('o'),
            played_man: man('d'),
            ..Default::default()
        };
        let (mut runs, mut drops) = (0.0, 0.0);
        for (key, v) in t.cells.under("o|cc|") {
            let name = key.split('|').nth(2).unwrap_or_default();
            let n = f64::from(v[0]);
            let Some(run) = RUN_CONCEPTS.into_iter().find(|r| r.name() == name) else {
                let pass = PASS_CONCEPTS.iter().find(|p| p.name == name);
                drops += n;
                c.screens += if pass.is_some_and(|p| p.depth == PassDepth::Screen) { n } else { 0.0 };
                continue;
            };
            runs += n;
            match run.family() {
                Family::Gap => c.gap += n,
                Family::Option => c.reads += n,
                _ => {}
            }
            if run_gap(&format!("{name} left")) == 0 {
                c.outside += n;
            }
        }
        c.passes = drops;
        for (part, of) in [
            (&mut c.passes, runs + drops),
            (&mut c.gap, runs),
            (&mut c.reads, runs),
            (&mut c.outside, runs),
            (&mut c.screens, drops),
            (&mut c.rpo, drops),
        ] {
            *part = (*part / f64::max(of, 1.0)).min(1.0);
        }
        c
    }

    /// The average team, whose men the usual man's shares stand for.
    pub(super) fn mean(all: &[Called]) -> Called {
        let of = |f: fn(&Called) -> f64| all.iter().map(f).sum::<f64>() / all.len().max(1) as f64;
        Called {
            passes: of(|c| c.passes),
            gap: of(|c| c.gap),
            reads: of(|c| c.reads),
            outside: of(|c| c.outside),
            screens: of(|c| c.screens),
            rpo: of(|c| c.rpo),
            saw_man: of(|c| c.saw_man),
            played_man: of(|c| c.played_man),
        }
    }
}

// The four below were read on seasons of the engine's games where the plays
// themselves say it too (`last_seasons_book_tells_what_he_did`).
/// How many of a back's runs with three yards or less to go were short
/// yardage: two or less.
const SHORT: f64 = 0.72;
/// How often a rusher wins with power, and with speed or finesse: the book
/// keeps the moves he won with, not the ones he tried.
const WINS: [f64; 2] = [0.07, 0.04];
/// The moves of the usual man a rusher's own count beside.
const MOVES: f64 = 60.0;
/// How often a back in the pattern blocks on a screen to someone else, and a
/// receiver or a tight end.
const SCREENS: [f64; 2] = [0.4, 0.75];

/// How often the man at each spot of the defense (`dslot`) has a man of his
/// own when he covers: the Mike and the Will share the back, whoever's side
/// he is on, the Sam has the tight end, the strong safety takes a man and
/// the free safety is the one behind them. Read on 9,000 of the engine's NFL
/// and FBS games, where the two levels agree; the linemen's spots are never
/// read.
const HAS_A_MAN: [f64; dslot::N] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.395, 0.29, 0.315, 0.39, 0.39, 0.385, 0.415, 0.044, 0.23];
/// The same for the usual linebacker, corner and safety, over the spots he
/// plays.
const USUAL_HAS_A_MAN: [f64; 3] = [0.31, 0.39, 0.176];

/// A man's work in a season, from his book: what his plays would have given
/// him (`read`). None for a spot whose book says nothing of it.
pub(super) fn work(s: &players::Season, team: &Called, mean: &Called, usual: &[f64; JOBS]) -> Option<Count> {
    use Position as P;
    let pos = s.pos?;
    let code = |c: u16| depth::get(&s.depth, c);
    let n = |c: Dc| code(c as u16);
    let throws =
        |role: usize, row: usize| (0..3).map(|third| code(depth::throw_code(role, row, third, 0))).sum::<f64>();
    let runs_at = |gaps: &[usize]| gaps.iter().map(|&g| code(depth::gap_code(g, 0))).sum::<f64>();
    let tries = |bands: [u16; 2]| bands.iter().map(|b| code(depth::FG + 2 * b)).sum::<f64>();
    // The usual man's share of a job, and how often he does one for each
    // time he does another.
    let us = |job: Job| jobs_at(pos).iter().position(|&x| x == job).map_or(0.0, |k| usual[k]);
    let per = |a: Job, b: Job| if us(b) > 0.0 { us(a) / us(b) } else { 0.0 };
    // Where he lined up counts the snaps a flag didn't wipe out.
    let off: f64 = (0..20).map(|k| code(depth::ALIGN_O + k)).sum();
    let def = n(Dc::DefDbSnaps) + n(Dc::DefRunSnaps);
    let (set, rushed, run_snaps) = (n(Dc::PbSnaps), n(Dc::PrSnaps), n(Dc::DefRunSnaps));
    let cover = (n(Dc::DefDbSnaps) - rushed).max(0.0);
    let caught = n(Dc::Rec) + n(Dc::Kr) + n(Dc::Pr);
    let screened = (n(Dc::Routes) - n(Dc::Tgt)).max(0.0) * team.screens * SCREENS[usize::from(pos != P::RB)];
    let (snaps, mut did): (f64, Vec<(Job, f64)>) = match pos {
        P::QB => {
            let runs = (off - n(Dc::Db)).max(0.0);
            let did = vec![
                (Dropback, n(Dc::Db)),
                (ShortThrow, throws(0, 0) + throws(0, 1)),
                (MediumThrow, throws(0, 2)),
                (DeepThrow, throws(0, 3)),
                (PlayAction, n(Dc::PaDb)),
                (Pressured, n(Dc::PrsDb)),
                (OnTheMove, n(Dc::Db) * per(OnTheMove, Dropback)),
                (OwnRun, n(Dc::Scr) + n(Dc::RAtt)),
                (OptionRead, runs * team.reads),
                (Handoff, (runs - n(Dc::RAtt)).max(0.0)),
            ];
            (off, did)
        }
        P::RB => {
            let short: f64 = s.splits.rush.iter().filter(|x| x.0 == 4).map(|x| f64::from(x.1[0])).sum();
            let did = vec![
                (InsideRun, runs_at(&[1, 2, 3])),
                (OutsideRun, runs_at(&[0, 4])),
                (ShortYardage, short * SHORT),
                (OpenField, caught),
                (PassSet, set),
            ];
            (off, did)
        }
        P::WR | P::TE => {
            let blocked = if pos == P::WR { n(Dc::RbSnaps) } else { screened };
            let did = vec![
                (DeepTarget, throws(1, 3)),
                (Contested, n(Dc::ContTgt)),
                (OpenField, caught + n(Dc::RAtt)),
                (SpaceBlock, blocked),
                (InlineBlock, (off - n(Dc::Routes) - set - n(Dc::RAtt)).max(0.0)),
                (PassSet, set),
                (MetPower, set * per(MetPower, PassSet)),
            ];
            (off, did)
        }
        P::OT | P::IOL => {
            // A lineman nobody came at has no block in the book, and he
            // plays every down: his snaps are his team's calls.
            let passes = off * team.passes;
            let runs = off - passes;
            let did = vec![
                (PassSet, passes),
                (MetPower, passes * per(MetPower, PassSet)),
                (MetSpeed, passes * per(MetSpeed, PassSet)),
                (ZoneBlock, runs * (1.0 - team.gap)),
                (GapBlock, runs * team.gap),
                (SpaceBlock, passes * (team.screens + team.rpo) + runs * team.outside),
            ];
            (off, did)
        }
        P::EDGE | P::DT => {
            let usual = [per(PowerMove, Rush), per(SpeedMove, Rush)];
            let won = [n(Dc::WinPower), n(Dc::WinSpeed) + n(Dc::WinFinesse)];
            let tried = [0, 1].map(|k| won[k] / WINS[k] + MOVES * usual[k]);
            let moves = rushed * (usual[0] + usual[1]) / (tried[0] + tried[1]).max(1e-6);
            let did = vec![
                (Rush, rushed),
                (PowerMove, moves * tried[0]),
                (SpeedMove, moves * tried[1]),
                (Doubled, n(Dc::RushDbl)),
                (Drop, cover),
            ];
            (def, did)
        }
        P::LB | P::CB | P::S => {
            let man = us(ManCover) / (us(ManCover) + us(ZoneCover)).max(1e-6);
            // Where he lined up says whether he was the one with a man.
            let at = |k: usize| code(depth::ALIGN_D + k as u16);
            let lined: f64 = (0..dslot::N).map(at).sum();
            let his: f64 = (0..dslot::N).map(|k| at(k) * HAS_A_MAN[k]).sum();
            let most = USUAL_HAS_A_MAN[usize::from(pos != P::LB) + usize::from(pos == P::S)];
            let man = if lined > 0.0 { man * his / lined / most } else { man };
            let man = cover * (man * team.played_man / mean.played_man.max(1e-3)).min(1.0);
            (def, vec![(ManCover, man), (ZoneCover, cover - man), (Blitz, rushed), (BallInAir, n(Dc::TgtA))])
        }
        P::K => {
            let did = vec![(ShortKick, n(Dc::XpAtt) + tries([0, 1])), (LongKick, tries([2, 3])), (Kickoff, n(Dc::Ko))];
            (did.iter().map(|x| x.1).sum(), did)
        }
        P::P | P::LS => return None,
    };
    match pos {
        P::RB | P::WR | P::TE => {
            let routes = n(Dc::Routes) - screened;
            let man = routes * team.saw_man;
            did.extend([(ManRoute, man), (ZoneRoute, routes - man), (Target, n(Dc::Tgt))]);
        }
        P::EDGE | P::DT | P::LB | P::CB | P::S => {
            let taken_on = run_snaps * per(TakeOn, RunSnap);
            did.extend([(RunSnap, run_snaps), (TakeOn, taken_on), (Tackle, n(Dc::Tkl) + n(Dc::Miss))]);
        }
        _ => {}
    }
    let mut c = Count { snaps: snaps as f32, ..Default::default() };
    for (job, x) in did {
        if let Some(k) = jobs_at(pos).iter().position(|&j| j == job) {
            c.done[k] = x as f32;
        }
    }
    (snaps > 0.0).then_some(c)
}

/// His season beside those of the men at his spot (`all`, their books put
/// together): of each kind of work what the usual man does, times how much
/// more or less of it he did than they. What none of their books holds he
/// did as often as the usual man. A back who mostly returns kicks has more
/// returns than snaps, as he has in the log his own plays write.
pub(super) fn beside(c: &Count, all: &Count, usual: &[f64; JOBS]) -> Count {
    let mut out = *c;
    for ((x, theirs), usual) in out.done.iter_mut().zip(all.done).zip(usual) {
        let theirs = f64::from(theirs) / f64::from(all.snaps);
        let times = if theirs > 0.0 { f64::from(*x) / f64::from(c.snaps) / theirs } else { 1.0 };
        *x = (times * usual) as f32 * c.snaps;
    }
    out
}

/// Gives every college and NFL player his work from the last two seasons'
/// books, as old as it is today: a season counts as if he had played it all
/// at its middle (`FADES` a week since). A man at a new spot brings none of
/// what he did at the old one.
pub(crate) fn remember(w: &mut World) {
    let mut seasons = w.tally_seasons();
    seasons.sort_unstable();
    let here: HashMap<u32, Position> = w
        .people
        .iter()
        .filter(|p| level_now(&p.player).is_some_and(|l| l != Level::HS))
        .map(|p| (p.player.id, p.player.position))
        .collect();
    let mut had: HashMap<u32, Count> = HashMap::new();
    for season in seasons.into_iter().rev().take(2) {
        let mut called: [HashMap<u32, Called>; 2] = Default::default();
        w.tally_teams(season, |t| {
            called[usize::from(t.level.min(1))].insert(t.team, Called::of(t));
        });
        let mean = called.each_ref().map(|c| {
            let mut all: Vec<_> = c.iter().map(|(&team, &c)| (team, c)).collect();
            all.sort_unstable_by_key(|x| x.0);
            Called::mean(&all.into_iter().map(|x| x.1).collect::<Vec<_>>())
        });
        // Everybody who played a spot at a level that season, the ones who
        // have left since too, and the seasons of the men still here.
        let mut all: HashMap<(Level, Position), Count> = HashMap::new();
        let mut read: Vec<(u32, Level, Position, Count)> = Vec::new();
        w.tally_players(season, |s| {
            let k = usize::from(s.level.min(1));
            let college = || Some(division_level(w.programs.get(s.team as usize)?.division));
            let (Some(at), Some(pos)) = (if k == 1 { Some(Level::NFL) } else { college() }, s.pos) else { return };
            let team = called[k].get(&s.team).unwrap_or(&mean[k]);
            if let Some(c) = work(s, team, &mean[k], usual(at, pos)) {
                all.entry((at, pos)).or_default().add(&c, 1.0);
                if here.get(&s.id) == Some(&pos) {
                    read.push((s.id, at, pos, c));
                }
            }
        });
        let weeks = (w.today.0 - Date::ymd(season, 11, 1).0).max(0) as f32 / 7.0;
        for (id, at, pos, c) in read {
            had.entry(id).or_default().add(&beside(&c, &all[&(at, pos)], usual(at, pos)), FADES.same_powf(weeks));
        }
    }
    w.people.par_iter_mut().for_each(|p| {
        let p = &mut p.player;
        if let Some(c) = had.get(&p.id) {
            p.jobs = None;
            Log::book(&mut p.jobs, p.position, c);
        }
    });
    if let Some(career) = &mut w.career {
        career.logs_begun = true;
    }
}
